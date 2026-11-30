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
