// Dale
// Copyright (C) 2026  bjacotg@gmail.com

// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.

// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <http://www.gnu.org/licenses/>.

use serde::Deserialize;
use toasty::Db;
use topcoat::{
    Result,
    asset::{AssetBundle, RouterBuilderAssetExt},
    context::{Cx, app_context},
    router::{
        Router, RouterBuilderDiscoverExt, Slot,
        content::Form,
        error::{RouterErrorExt, SeeOther, see_other},
        layout, page, path_param, route,
    },
    runtime::{Event, RouterBuilderRuntimeExt, Signal, shard, signal},
    view::{Child, View, component, view},
};

#[tokio::main]
async fn main() {
    // An in-memory database keeps the example self-contained; point the URL at
    // a file (e.g. "sqlite:todos.db") to persist todos across restarts.
    let mut db = Db::builder()
        .models(toasty::models!(crate::*))
        .connect("sqlite::memory:")
        .await
        .unwrap();
    db.push_schema().await.unwrap();

    // Set up a few values in the db
    toasty::create!(Friend {
        first_name: "Bastien",
        nickname: "BJG",
        last_name: "Jacot-Guillarmod"
    })
    .exec(&mut db)
    .await
    .unwrap();

    topcoat::start(
        Router::builder()
            .discover()
            .runtime()
            .app_context(db)
            .assets(AssetBundle::load().unwrap())
            .build(),
    )
    .await
    .unwrap();
}

// Toasty statements borrow the handle mutably, so each handler clones the
// shared `Db` (a cheap handle to the underlying connection pool) out of app
// context.
fn db(cx: &Cx) -> Db {
    app_context::<Db>(cx).clone()
}

#[derive(Debug, toasty::Model)]
struct Friend {
    #[key]
    #[auto]
    id: u64,

    first_name: String,
    nickname: String,
    last_name: String,
}

impl Friend {
    fn full_name(&self) -> String {
        format!(
            "{} \"{}\" {}",
            self.first_name, self.nickname, self.last_name
        )
    }
}

#[layout("/")]
async fn root(slot: Slot<'_>) -> Result<impl View> {
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head>
                <title>"Dale"</title>
                topcoat::runtime::script()
                topcoat::dev::script()
                <link
                    rel="stylesheet"
                    href="https://cdn.jsdelivr.net/npm/bulma@1.0.4/css/bulma.min.css"
                >
            </head>
            <body class="">navbar((slot))</body>
        </html>
    })
}

#[component]
async fn new_friend_form(active_signal: Signal<bool>) -> Result<impl View> {
    Ok(view! {
        <div :class=$(if active_signal.get() { "modal is-active" } else { "modal" })>
            <div class="modal-background"></div>
            <header class="modal-card-head">
                <p class="modal-card-title">"Add new friend"</p>
                <button
                    class="delete is-large"
                    aria-label="close"
                    @click=$(|_e| active_signal.set(false))
                ></button>
            </header>
            <div class="modal-card">
                <form method="post" action="/add_friend">
                    <section class="modal-card-body">
                        <div class="field">
                            <label for="first_name" class="label">"First name:"</label>
                            <div class="control">
                                <input type="text" name="first_name" class="input">
                            </div>
                        </div>
                        <div class="field">
                            <label for="nickname" class="label">"Nickname:"</label>
                            <div class="control">
                                <input type="text" name="nickname" class="input">
                            </div>
                        </div>
                        <div class="field">
                            <label for="last_name" class="label">"Last name:"</label>
                            <div class="control">
                                <input type="text" name="last_name" class="input">
                            </div>
                        </div>
                    </section>
                    <footer class="modal-card-foot">
                        <button class="button is-primary" type="submit">"Add"</button>
                    </footer>
                </form>
            </div>
        </div>
    })
}

#[component]
async fn search(cx: &Cx, active_signal: Signal<bool>) -> Result<impl View> {
    let search_query = signal(cx, String::new);
    Ok(view! {
        <div :class=$(if active_signal.get() { "modal is-active" } else { "modal" })>
            <div class="modal-background"></div>
            <header class="modal-card-head">
                <p class="modal-card-title">"Search"</p>
                <button
                    class="delete is-large"
                    aria-label="close"
                    @click=$(|_e| active_signal.set(false))
                ></button>
            </header>
            <div class="modal-card">
                <section class="modal-card-body">
                    <div class="control">
                        <input
                            @input=$(|e: Event| search_query.set(e.target.value))
                            class="input is-primary"
                            type="text"
                            placeholder="Primary input"
                        />
                    </div>
                    friends_list(query: $(search_query.get()))
                </section>
            </div>
        </div>
    })
}

#[component]
async fn navbar(cx: &Cx, child: Child<'_>) -> Result<impl View> {
    let new_friend_active = signal(cx, || false);
    let search_active = signal(cx, || false);
    Ok(view! {
        <nav class="navbar" role="navigation" aria-label="main navigation">
            <div class="navbar-brand">
                <a class="navbar-item has-text-primary is-large" href="/">"DALE"</a>
            </div>

            <div class="navbar-menu">
                <div class="navbar-start">
                    <a class="navbar-item" @click=$(|_e| search_active.set(true))>
                        "Search"
                    </a>

                    <a class="navbar-item" @click=$(|_e| new_friend_active.set(true))>
                        "New"
                    </a>
                </div>
            </div>
        </nav>

        <main class="section">
            (child)
            new_friend_form(active_signal: new_friend_active)
            search(active_signal: search_active)
        </main>
    })
}

#[shard]
async fn friends_list(cx: &Cx, query: String) -> Result<impl View> {
    let like_pattern = format!("%{query}%");
    let friends = Friend::all()
        .filter(
            Friend::fields()
                .first_name()
                .like(&like_pattern)
                .or(Friend::fields().nickname().like(&like_pattern))
                .or(Friend::fields().last_name().like(&like_pattern)),
        )
        .order_by(Friend::fields().id().asc())
        .exec(&mut db(cx))
        .await?;
    Ok(view! {
        <div class="panel">
            for p in friends {
                <div class="panel-block py-3">
                    <a class="" href=(format!("/friend/{}", p.id))>
                        <strong>(p.full_name())</strong>
                    </a>
                </div>
            }
        </div>
    })
}

#[page("/")]
async fn home() -> Result<impl View> {
    Ok(view! { <p>"TODO dashboard"</p> })
}

path_param!(friend_id: u64);

#[page("/friend/{friend_id}")]
async fn friend(cx: &Cx) -> Result<impl View> {
    let friend_id = path_param::<FriendId>(cx).ok_or_not_found()?;

    let friend = Friend::get_by_id(&mut db(cx), friend_id).await?;
    Ok(view! { <p>(friend.full_name())</p> })
}
// -----------------------
// API routes

#[derive(Deserialize)]
struct NewFriend {
    first_name: String,
    nickname: String,
    last_name: String,
}

#[route(POST "/add_friend")]
async fn create(
    cx: &Cx,
    Form(NewFriend {
        first_name,
        nickname,
        last_name,
    }): Form<NewFriend>,
) -> Result<SeeOther> {
    toasty::create!(Friend {
        first_name,
        nickname,
        last_name
    })
    .exec(&mut db(cx))
    .await?;

    Ok(see_other("/"))
}
