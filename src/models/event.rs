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

use std::collections::HashMap;

use jiff::civil::Date;
use serde::Deserialize;
use toasty::Db;

use crate::{dates, models::friend::Friend};

pub const EVENT_KINDS: &[&str] = &[
    "Meeting",
    "Call",
    "Anniversary",
    "Milestone",
    "Gift",
    "Trip",
    "Other",
];

#[derive(Debug, PartialEq, Eq, toasty::Model)]
pub struct FriendEvent {
    #[key]
    #[auto]
    pub id: u64,

    #[index]
    pub friend_id: u64,

    pub title: String,
    pub date: Date,
    pub kind: String,
    pub recurring: bool,
    pub notes: String,
}

#[derive(Debug, Deserialize)]
pub struct EventInput {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub recurring: Option<String>,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Deserialize)]
pub struct GlobalEventInput {
    pub friend_id: u64,
    #[serde(flatten)]
    pub event: EventInput,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedEventInput {
    pub friend_id: u64,
    pub title: String,
    pub date: Date,
    pub kind: String,
    pub recurring: bool,
    pub notes: String,
}

impl EventInput {
    pub fn validate(self, friend_id: u64) -> Result<ValidatedEventInput, &'static str> {
        let title = self.title.trim().to_owned();
        if title.is_empty() {
            return Err("event title is required");
        }

        let date = dates::parse_iso(self.date.trim())
            .ok_or("event date must be a valid YYYY-MM-DD date")?;

        let kind = match self.kind.trim() {
            "" => "Other".to_owned(),
            k => k.to_owned(),
        };

        let recurring = self
            .recurring
            .as_deref()
            .is_some_and(|v| !matches!(v.trim(), "" | "0" | "false"));

        let notes = self.notes.trim().to_owned();

        Ok(ValidatedEventInput {
            friend_id,
            title,
            date,
            kind,
            recurring,
            notes,
        })
    }
}

impl FriendEvent {
    pub async fn insert(db: &mut Db, input: ValidatedEventInput) -> toasty::Result<Self> {
        toasty::create!(FriendEvent {
            friend_id: input.friend_id,
            title: input.title,
            date: input.date,
            kind: input.kind,
            recurring: input.recurring,
            notes: input.notes,
        })
        .exec(db)
        .await
    }

    pub async fn find_by_id(db: &mut Db, id: u64) -> toasty::Result<Option<Self>> {
        FriendEvent::filter_by_id(id).first().exec(db).await
    }

    pub async fn for_friend(db: &mut Db, friend_id: u64) -> toasty::Result<Vec<Self>> {
        let mut events = FriendEvent::all()
            .filter(FriendEvent::fields().friend_id().eq(friend_id))
            .exec(db)
            .await?;
        events.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| b.id.cmp(&a.id)));
        Ok(events)
    }

    pub async fn list_all(db: &mut Db) -> toasty::Result<Vec<Self>> {
        let mut events = FriendEvent::all().exec(db).await?;
        events.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| b.id.cmp(&a.id)));
        Ok(events)
    }

    pub async fn list_all_with_friends(db: &mut Db) -> toasty::Result<Vec<(Self, Friend)>> {
        let events = Self::list_all(db).await?;
        let friends = Friend::list_all(db).await?;
        let mut by_id: HashMap<u64, &Friend> = friends.iter().map(|f| (f.id, f)).collect();
        let mut resolved = Vec::with_capacity(events.len());

        for event in events {
            if let Some(friend) = by_id.get_mut(&event.friend_id) {
                resolved.push((
                    event,
                    Friend {
                        id: friend.id,
                        first_name: friend.first_name.clone(),
                        nickname: friend.nickname.clone(),
                        last_name: friend.last_name.clone(),
                        birthday: friend.birthday,
                        location: friend.location.clone(),
                        notes: friend.notes.clone(),
                    },
                ));
            }
        }

        Ok(resolved)
    }

    pub async fn delete_for_friend(db: &mut Db, friend_id: u64) -> toasty::Result<()> {
        FriendEvent::all()
            .filter(FriendEvent::fields().friend_id().eq(friend_id))
            .delete()
            .exec(db)
            .await
    }
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::*;
    use crate::{db, models::friend::FriendInput};

    #[test]
    fn validate_checks_title_date_and_recurring() {
        let no_title = EventInput {
            title: "  ".to_owned(),
            date: "2026-12-01".to_owned(),
            kind: "Meeting".to_owned(),
            recurring: None,
            notes: String::new(),
        };
        assert!(no_title.validate(1).is_err());

        let bad_date = EventInput {
            title: "Lunch".to_owned(),
            date: "not-a-date".to_owned(),
            kind: "Meeting".to_owned(),
            recurring: None,
            notes: String::new(),
        };
        assert!(bad_date.validate(1).is_err());

        let ok = EventInput {
            title: "  Wedding anniversary ".to_owned(),
            date: "2020-06-15".to_owned(),
            kind: "".to_owned(),
            recurring: Some("on".to_owned()),
            notes: " Send flowers ".to_owned(),
        }
        .validate(42)
        .unwrap();
        assert_eq!(ok.friend_id, 42);
        assert_eq!(ok.title, "Wedding anniversary");
        assert_eq!(ok.date, date(2020, 6, 15));
        assert_eq!(ok.kind, "Other");
        assert!(ok.recurring);
        assert_eq!(ok.notes, "Send flowers");
    }

    #[tokio::test]
    async fn event_crud_ordering_and_cleanup() {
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

        let e1 = FriendEvent::insert(
            &mut db,
            EventInput {
                title: "Coffee catch-up".to_owned(),
                date: "2026-10-05".to_owned(),
                kind: "Meeting".to_owned(),
                recurring: None,
                notes: "Downtown cafe".to_owned(),
            }
            .validate(alice.id)
            .unwrap(),
        )
        .await
        .unwrap();

        let e2 = FriendEvent::insert(
            &mut db,
            EventInput {
                title: "Work anniversary".to_owned(),
                date: "2026-12-02".to_owned(),
                kind: "Anniversary".to_owned(),
                recurring: Some("true".to_owned()),
                notes: String::new(),
            }
            .validate(alice.id)
            .unwrap(),
        )
        .await
        .unwrap();

        let events = FriendEvent::for_friend(&mut db, alice.id).await.unwrap();
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].id, e2.id);
        assert_eq!(events[1].id, e1.id);
        assert_eq!(events[0].date, date(2026, 12, 2));

        let with_friends = FriendEvent::list_all_with_friends(&mut db).await.unwrap();
        assert_eq!(with_friends.len(), 2);
        assert_eq!(with_friends[0].1.first_name, "Alice");

        FriendEvent::delete_for_friend(&mut db, alice.id)
            .await
            .unwrap();
        assert!(
            FriendEvent::for_friend(&mut db, alice.id)
                .await
                .unwrap()
                .is_empty()
        );
    }
}
