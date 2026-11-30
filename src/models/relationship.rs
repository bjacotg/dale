// Dale
// Copyright (C) 2026  bjacotg@gmail.com
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <http://www.gnu.org/licenses/>.

use serde::Deserialize;
use toasty::Db;

use crate::models::friend::Friend;

pub const RELATIONSHIP_KINDS: &[&str] = &[
    "Friend",
    "Partner",
    "Spouse",
    "Sibling",
    "Parent",
    "Child",
    "Colleague",
    "Roommate",
    "Met through",
];

#[derive(Debug, PartialEq, Eq, toasty::Model)]
pub struct Relationship {
    #[key]
    #[auto]
    pub id: u64,

    #[index]
    pub friend_a_id: u64,

    #[index]
    pub friend_b_id: u64,

    /// Relationship of `friend_b` relative to `friend_a` (e.g., "Parent" means
    /// `friend_b` is `friend_a`'s parent, and `friend_a` is `friend_b`'s child).
    pub kind: String,
    pub notes: String,
}

#[derive(Debug, Deserialize)]
pub struct RelationshipInput {
    pub other_friend_id: u64,
    pub kind: String,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedRelationshipInput {
    pub friend_a_id: u64,
    pub friend_b_id: u64,
    pub kind: String,
    pub notes: String,
}

impl RelationshipInput {
    pub fn validate(self, friend_id: u64) -> Result<ValidatedRelationshipInput, &'static str> {
        if self.other_friend_id == friend_id {
            return Err("a friend cannot have a relationship with themselves");
        }
        let kind = self.kind.trim().to_owned();
        if kind.is_empty() {
            return Err("relationship type is required");
        }
        let notes = self.notes.trim().to_owned();

        Ok(ValidatedRelationshipInput {
            friend_a_id: friend_id,
            friend_b_id: self.other_friend_id,
            kind,
            notes,
        })
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct FriendRelationship {
    pub id: u64,
    pub other_friend: Friend,
    pub label: String,
    pub notes: String,
}

pub fn inverse_kind(kind: &str) -> &str {
    match kind {
        "Parent" => "Child",
        "Child" => "Parent",
        other => other,
    }
}

impl Relationship {
    pub async fn insert(db: &mut Db, input: ValidatedRelationshipInput) -> toasty::Result<Self> {
        toasty::create!(Relationship {
            friend_a_id: input.friend_a_id,
            friend_b_id: input.friend_b_id,
            kind: input.kind,
            notes: input.notes,
        })
        .exec(db)
        .await
    }

    pub async fn find_by_id(db: &mut Db, id: u64) -> toasty::Result<Option<Self>> {
        Relationship::filter_by_id(id).first().exec(db).await
    }

    pub async fn for_friend(
        db: &mut Db,
        friend_id: u64,
    ) -> toasty::Result<Vec<FriendRelationship>> {
        let rows = Relationship::all()
            .filter(
                Relationship::fields()
                    .friend_a_id()
                    .eq(friend_id)
                    .or(Relationship::fields().friend_b_id().eq(friend_id)),
            )
            .order_by(Relationship::fields().id().asc())
            .exec(db)
            .await?;

        let mut resolved = Vec::with_capacity(rows.len());
        for rel in rows {
            let (other_id, label) = if rel.friend_a_id == friend_id {
                (rel.friend_b_id, rel.kind)
            } else {
                (rel.friend_a_id, inverse_kind(&rel.kind).to_owned())
            };

            if let Some(other_friend) = Friend::find_by_id(db, other_id).await? {
                resolved.push(FriendRelationship {
                    id: rel.id,
                    other_friend,
                    label,
                    notes: rel.notes,
                });
            }
        }

        Ok(resolved)
    }

    pub async fn delete_for_friend(db: &mut Db, friend_id: u64) -> toasty::Result<()> {
        Relationship::all()
            .filter(
                Relationship::fields()
                    .friend_a_id()
                    .eq(friend_id)
                    .or(Relationship::fields().friend_b_id().eq(friend_id)),
            )
            .delete()
            .exec(db)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{db, models::friend::FriendInput};

    #[test]
    fn inverse_kind_maps_asymmetric_labels() {
        assert_eq!(inverse_kind("Parent"), "Child");
        assert_eq!(inverse_kind("Child"), "Parent");
        assert_eq!(inverse_kind("Partner"), "Partner");
        assert_eq!(inverse_kind("Friend"), "Friend");
    }

    #[test]
    fn validate_rejects_self_relationship_and_empty_kind() {
        let self_rel = RelationshipInput {
            other_friend_id: 5,
            kind: "Friend".to_owned(),
            notes: String::new(),
        };
        assert!(self_rel.validate(5).is_err());

        let empty_kind = RelationshipInput {
            other_friend_id: 6,
            kind: "   ".to_owned(),
            notes: String::new(),
        };
        assert!(empty_kind.validate(5).is_err());
    }

    #[tokio::test]
    async fn relationship_crud_bidirectional_and_cleanup() {
        let mut db = db::connect(db::DEFAULT_DATABASE_URL).await.unwrap();

        let alice = Friend::insert(
            &mut db,
            FriendInput {
                first_name: "Alice".to_owned(),
                ..Default::default()
            }
            .validate()
            .unwrap(),
        )
        .await
        .unwrap();

        let bob = Friend::insert(
            &mut db,
            FriendInput {
                first_name: "Bob".to_owned(),
                ..Default::default()
            }
            .validate()
            .unwrap(),
        )
        .await
        .unwrap();

        // Bob is Alice's Parent -> Alice is Bob's Child
        let rel = Relationship::insert(
            &mut db,
            RelationshipInput {
                other_friend_id: bob.id,
                kind: "Parent".to_owned(),
                notes: "Adopted".to_owned(),
            }
            .validate(alice.id)
            .unwrap(),
        )
        .await
        .unwrap();

        let alice_rels = Relationship::for_friend(&mut db, alice.id).await.unwrap();
        assert_eq!(alice_rels.len(), 1);
        assert_eq!(alice_rels[0].other_friend.id, bob.id);
        assert_eq!(alice_rels[0].label, "Parent");
        assert_eq!(alice_rels[0].notes, "Adopted");

        let bob_rels = Relationship::for_friend(&mut db, bob.id).await.unwrap();
        assert_eq!(bob_rels.len(), 1);
        assert_eq!(bob_rels[0].other_friend.id, alice.id);
        assert_eq!(bob_rels[0].label, "Child");

        // Cleanup removes relationships from both sides
        assert!(
            Relationship::find_by_id(&mut db, rel.id)
                .await
                .unwrap()
                .is_some()
        );
        Relationship::delete_for_friend(&mut db, alice.id)
            .await
            .unwrap();
        assert!(
            Relationship::for_friend(&mut db, bob.id)
                .await
                .unwrap()
                .is_empty()
        );
    }
}
