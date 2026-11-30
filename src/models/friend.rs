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

pub const SEARCH_LIMIT: usize = 20;

#[derive(Debug, PartialEq, Eq, toasty::Model)]
pub struct Friend {
    #[key]
    #[auto]
    pub id: u64,

    pub first_name: String,
    pub nickname: String,
    pub last_name: String,
}

#[derive(Debug, Deserialize)]
pub struct FriendInput {
    #[serde(default)]
    pub first_name: String,
    #[serde(default)]
    pub nickname: String,
    #[serde(default)]
    pub last_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedFriendInput {
    pub first_name: String,
    pub nickname: String,
    pub last_name: String,
}

impl FriendInput {
    pub fn validate(self) -> Result<ValidatedFriendInput, &'static str> {
        let first_name = self.first_name.trim().to_owned();
        let nickname = self.nickname.trim().to_owned();
        let last_name = self.last_name.trim().to_owned();

        if first_name.is_empty() && nickname.is_empty() && last_name.is_empty() {
            return Err("at least one name field is required");
        }

        Ok(ValidatedFriendInput {
            first_name,
            nickname,
            last_name,
        })
    }
}

pub fn escape_like(query: &str) -> String {
    let mut escaped = String::with_capacity(query.len());
    for ch in query.chars() {
        match ch {
            '\\' | '%' | '_' => {
                escaped.push('\\');
                escaped.push(ch);
            }
            _ => escaped.push(ch),
        }
    }
    escaped
}

impl Friend {
    pub fn full_name(&self) -> String {
        let mut parts = Vec::with_capacity(3);
        let first = self.first_name.trim();
        let nick = self.nickname.trim();
        let last = self.last_name.trim();

        if !first.is_empty() {
            parts.push(first.to_owned());
        }
        if !nick.is_empty() {
            parts.push(format!("\"{nick}\""));
        }
        if !last.is_empty() {
            parts.push(last.to_owned());
        }

        parts.join(" ")
    }

    pub async fn list_all(db: &mut Db) -> toasty::Result<Vec<Self>> {
        Friend::all()
            .order_by(Friend::fields().id().asc())
            .exec(db)
            .await
    }

    pub async fn search(db: &mut Db, query: &str, limit: usize) -> toasty::Result<Vec<Self>> {
        let trimmed = query.trim();
        let mut stmt = Friend::all();

        if !trimmed.is_empty() {
            let pattern = format!("%{}%", escape_like(trimmed));
            stmt = stmt.filter(
                Friend::fields()
                    .first_name()
                    .like_with_escape(&pattern, '\\')
                    .or(Friend::fields().nickname().like_with_escape(&pattern, '\\'))
                    .or(Friend::fields()
                        .last_name()
                        .like_with_escape(&pattern, '\\')),
            );
        }

        stmt.order_by(Friend::fields().id().asc())
            .limit(limit)
            .exec(db)
            .await
    }

    pub async fn find_by_id(db: &mut Db, id: u64) -> toasty::Result<Option<Self>> {
        Friend::filter_by_id(id).first().exec(db).await
    }

    pub async fn insert(db: &mut Db, input: ValidatedFriendInput) -> toasty::Result<Self> {
        toasty::create!(Friend {
            first_name: input.first_name,
            nickname: input.nickname,
            last_name: input.last_name,
        })
        .exec(db)
        .await
    }

    pub async fn update_fields(
        mut self,
        db: &mut Db,
        input: ValidatedFriendInput,
    ) -> toasty::Result<Self> {
        toasty::update!(self {
            first_name: input.first_name,
            nickname: input.nickname,
            last_name: input.last_name,
        })
        .exec(db)
        .await?;
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    fn sample_friend(first_name: &str, nickname: &str, last_name: &str) -> Friend {
        Friend {
            id: 1,
            first_name: first_name.to_owned(),
            nickname: nickname.to_owned(),
            last_name: last_name.to_owned(),
        }
    }

    #[test]
    fn full_name_formats_non_empty_parts() {
        assert_eq!(
            sample_friend("Bastien", "BJG", "Jacot-Guillarmod").full_name(),
            "Bastien \"BJG\" Jacot-Guillarmod"
        );
        assert_eq!(
            sample_friend("Alice", "", "Smith").full_name(),
            "Alice Smith"
        );
        assert_eq!(sample_friend("Alice", "", "").full_name(), "Alice");
        assert_eq!(sample_friend("", "Ace", "").full_name(), "\"Ace\"");
        assert_eq!(sample_friend("", "", "Smith").full_name(), "Smith");
        assert_eq!(
            sample_friend("  Alice ", "  ", " Smith  ").full_name(),
            "Alice Smith"
        );
    }

    #[test]
    fn validate_trims_and_rejects_blank_input() {
        let blank = FriendInput {
            first_name: "   ".to_owned(),
            nickname: String::new(),
            last_name: "\t\n".to_owned(),
        };
        assert!(blank.validate().is_err());

        let valid = FriendInput {
            first_name: "  Alice ".to_owned(),
            nickname: " ".to_owned(),
            last_name: " Smith ".to_owned(),
        }
        .validate()
        .unwrap();
        assert_eq!(
            valid,
            ValidatedFriendInput {
                first_name: "Alice".to_owned(),
                nickname: String::new(),
                last_name: "Smith".to_owned(),
            }
        );
    }

    #[test]
    fn escape_like_escapes_wildcards_and_backslash() {
        assert_eq!(escape_like("100%_test\\x"), r"100\%\_test\\x");
        assert_eq!(escape_like("alice"), "alice");
    }

    #[tokio::test]
    async fn crud_and_search_against_sqlite_memory() {
        let mut db = db::connect(db::DEFAULT_DATABASE_URL).await.unwrap();

        let alice = Friend::insert(
            &mut db,
            FriendInput {
                first_name: "Alice".to_owned(),
                nickname: "Ace".to_owned(),
                last_name: "Smith".to_owned(),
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
                nickname: "100%".to_owned(),
                last_name: "Jones".to_owned(),
            }
            .validate()
            .unwrap(),
        )
        .await
        .unwrap();

        // list_all & find_by_id
        let all = Friend::list_all(&mut db).await.unwrap();
        assert_eq!(all, vec![alice, bob]);
        assert!(
            Friend::find_by_id(&mut db, 999_999)
                .await
                .unwrap()
                .is_none()
        );

        // search matches fields, respects limit, and escapes `%`
        let by_nick = Friend::search(&mut db, "Ace", 10).await.unwrap();
        assert_eq!(by_nick.len(), 1);
        assert_eq!(by_nick[0].first_name, "Alice");

        let literal_percent = Friend::search(&mut db, "%", 10).await.unwrap();
        assert_eq!(literal_percent.len(), 1);
        assert_eq!(literal_percent[0].first_name, "Bob");

        let limited = Friend::search(&mut db, "", 1).await.unwrap();
        assert_eq!(limited.len(), 1);

        // update_fields
        let found = Friend::find_by_id(&mut db, literal_percent[0].id)
            .await
            .unwrap()
            .unwrap();
        let updated = found
            .update_fields(
                &mut db,
                FriendInput {
                    first_name: "Robert".to_owned(),
                    nickname: "Bobby".to_owned(),
                    last_name: "Jones".to_owned(),
                }
                .validate()
                .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(updated.full_name(), "Robert \"Bobby\" Jones");

        // delete_by_id
        Friend::delete_by_id(&mut db, updated.id).await.unwrap();
        assert!(
            Friend::find_by_id(&mut db, updated.id)
                .await
                .unwrap()
                .is_none()
        );
        assert_eq!(Friend::list_all(&mut db).await.unwrap().len(), 1);
    }
}
