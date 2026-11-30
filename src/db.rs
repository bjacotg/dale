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

use jiff::civil::date;
use toasty::Db;
use topcoat::context::{Cx, app_context};

use crate::{
    config::DatabaseConfig,
    models::{event::FriendEvent, friend::Friend, relationship::Relationship},
};

pub const DEFAULT_DATABASE_URL: &str = "sqlite::memory:";

pub async fn connect(url: &str) -> toasty::Result<Db> {
    let db = Db::builder()
        .models(toasty::models!(crate::*))
        .connect(url)
        .await?;
    db.push_schema().await?;
    Ok(db)
}

pub async fn connect_with_config(cfg: &DatabaseConfig) -> toasty::Result<Db> {
    let mut db = connect(&cfg.url).await?;

    if cfg.seed && Friend::all().count().exec(&mut db).await? == 0 {
        seed_dev_data(&mut db).await?;
    }

    Ok(db)
}

async fn seed_dev_data(db: &mut Db) -> toasty::Result<()> {
    let samples = [
        (
            "Bastien",
            "BJG",
            "Jacot-Guillarmod",
            Some(date(1994, 12, 8)),
            "Geneva",
            "Likes Rust and self-hosting.",
        ),
        (
            "Georges",
            "LHLPCDM",
            "Abitbol",
            Some(date(1960, 12, 15)),
            "Atoll de Pom Pom Galli",
            "L'homme le plus classe du monde.",
        ),
        ("Peter", "et", "Steven", None, "", ""),
    ];

    let mut created = Vec::with_capacity(samples.len());
    for (first_name, nickname, last_name, birthday, location, notes) in samples {
        let friend = toasty::create!(Friend {
            first_name,
            nickname,
            last_name,
            birthday,
            location,
            notes,
        })
        .exec(db)
        .await?;
        created.push(friend);
    }

    if let [bastien, georges, peter] = created.as_slice() {
        toasty::create!(Relationship {
            friend_a_id: bastien.id,
            friend_b_id: georges.id,
            kind: "Friend",
            notes: "Met at the movies",
        })
        .exec(db)
        .await?;

        toasty::create!(Relationship {
            friend_a_id: georges.id,
            friend_b_id: peter.id,
            kind: "Colleague",
            notes: "",
        })
        .exec(db)
        .await?;

        toasty::create!(FriendEvent {
            friend_id: bastien.id,
            title: "Coffee catch-up",
            date: date(2026, 12, 4),
            kind: "Meeting",
            recurring: false,
            notes: "Talk about Rust and Dale.",
        })
        .exec(db)
        .await?;

        toasty::create!(FriendEvent {
            friend_id: georges.id,
            title: "Classiest day anniversary",
            date: date(1993, 12, 12),
            kind: "Anniversary",
            recurring: true,
            notes: "Send a classy card.",
        })
        .exec(db)
        .await?;
    }

    Ok(())
}

// Toasty statements borrow the handle mutably, so each handler clones the
// shared `Db` (a cheap handle to the underlying connection pool) out of app
// context.
pub fn from_cx(cx: &Cx) -> Db {
    app_context::<Db>(cx).clone()
}
