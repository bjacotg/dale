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

#[allow(dead_code)]
mod components;

use serde::Deserialize;
use toasty::Db;
use topcoat::{
    Result,
    asset::{AssetBundle, RouterBuilderAssetExt},
    context::{Cx, app_context},
    font::fontsource::fontsource_font,
    router::{
        Router, RouterBuilderDiscoverExt, Slot,
        content::Form,
        error::{RouterErrorExt, SeeOther, see_other},
        layout, page, path_param, route,
    },
    runtime::{Event, RouterBuilderRuntimeExt, Signal, shard, signal},
    tailwind,
    view::{Child, View, attributes, class, component, element_id, view},
};

use crate::components::{button::*, dialog::*, field, input::*, navigation_menu::*};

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

    toasty::create!(Friend {
        first_name: "Georges",
        nickname: "LHLPCDM",
        last_name: "Abitbol"
    })
    .exec(&mut db)
    .await
    .unwrap();

    toasty::create!(Friend {
        first_name: "Peter",
        nickname: "et",
        last_name: "Steven"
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
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                <title>"Dale"</title>
                topcoat::runtime::script()
                topcoat::dev::script()
                topcoat::font::link(font: fontsource_font!(GEIST))
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
            </head>
            <body>navbar((slot))</body>
        </html>
    })
}

#[component]
async fn new_friend_form(cx: &Cx, active_signal: Signal<bool>) -> Result<impl View> {
    Ok(view! {
        let title_id = element_id(cx);
        let form = element_id(cx);
        let first_name = element_id(cx);
        let nickname = element_id(cx);
        let last_name = element_id(cx);
        dialog(
            open: $(active_signal.get()),
            attrs: attributes! { aria-labelledby=(&title_id) },
            dialog_content(
                dialog_header(
                    dialog_title(attrs: attributes! { id=(&title_id) }, "New friend")
                )

                <form id=(&form) method="post" action="/add_friend">
                    field::field_group(
                        field::field(
                            field::field_label(
                                attrs: attributes! { for=(&first_name) },
                                "First name"
                            )
                            input(
                                attrs: attributes! { id=(&first_name) name="first_name" type="text" }
                            )
                        )
                        field::field(
                            field::field_label(
                                attrs: attributes! { for=(&nickname) },
                                "Nickname"
                            )
                            input(
                                attrs: attributes! { id=(&nickname) name="nickname" type="text" }
                            )
                        )
                        field::field(
                            field::field_label(
                                attrs: attributes! { for=(&last_name) },
                                "Last name"
                            )
                            input(
                                attrs: attributes! { id=(&last_name) name="last_name" type="text" }
                            )
                        )
                    )
                </form>
                dialog_footer(
                    button(
                        variant: ButtonVariant::Ghost,
                        attrs: attributes! {
                            type="button"
                            @click=$(|_e: Event| active_signal.set(false))
                        },
                        "Cancel"
                    )
                    button(
                        variant: ButtonVariant::Primary,
                        attrs: attributes! { type="submit" form=(&form) },
                        "New"
                    )
                )
            )
        )
    })
}

#[component]
async fn search(cx: &Cx, active_signal: Signal<bool>) -> Result<impl View> {
    let search_query = signal(cx, String::new);
    Ok(view! {
        let title_id = element_id(cx);
        dialog(
            open: $(active_signal.get()),
            attrs: attributes! { aria-labelledby=(&title_id) },
            dialog_content(
                dialog_header(
                    dialog_title(attrs: attributes! { id=(&title_id) }, "Search")
                )
                input(
                    attrs: attributes! {
                        @input=$(|e: Event| search_query.set(e.target.value))
                        name="search"
                        type="search"
                        placeholder="Search friends..."
                        aria-label="Search friends"
                    }
                )
                friends_list(query: $(search_query.get()))
                dialog_footer(
                    button(
                        variant: ButtonVariant::Ghost,
                        attrs: attributes! {
                            type="button"
                            @click=$(|_e: Event| active_signal.set(false))
                        },
                        "Close"
                    )
                )
            )
        )
    })
}

#[component]
async fn navbar(cx: &Cx, child: Child<'_>) -> Result<impl View> {
    let new_friend_active = signal(cx, || false);
    let search_active = signal(cx, || false);

    Ok(view! {
        <div
            @keydown=$(move |e: Event| {
                if e.key == "Escape" {
                    search_active.set(false);
                    new_friend_active.set(false);
                }
            })
        >
            <header class="border-b border-border px-6 py-2">
                navigation_menu(
                    attrs: attributes! { aria-label="Main navigation" },
                    navigation_menu_list(
                        navigation_menu_item(
                            navigation_menu_link(
                                variant: NavigationMenuLinkVariant::Trigger,
                                attrs: attributes! { href="/" class="font-semibold text-foreground" },
                                "DALE"
                            )
                        )
                        navigation_menu_item(
                            <button
                                type="button"
                                class=(navigation_menu_link_variants(
                                    NavigationMenuLinkVariant::Trigger,
                                ))
                                @click=$(|_e: Event| new_friend_active.set(true))
                            >
                                "New"
                            </button>
                        )
                        navigation_menu_item(
                            <button
                                type="button"
                                class=(navigation_menu_link_variants(
                                    NavigationMenuLinkVariant::Trigger,
                                ))
                                @click=$(|_e: Event| search_active.set(true))
                            >
                                "Search"
                            </button>
                        )
                    )
                )
            </header>
            new_friend_form(active_signal: new_friend_active.clone())
            search(active_signal: search_active.clone())
            <main class="mx-auto max-w-5xl p-6">(child)</main>
        </div>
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
        <div class="flex max-h-80 flex-col gap-1 overflow-y-auto">
            if friends.is_empty() {
                <p class="px-2 py-4 text-center text-sm text-muted-foreground">
                    "No friends found."
                </p>
            } else {
                for p in friends {
                    <a
                        href=(format!("/friend/{}", p.id))
                        class=(class!(
                            button_variants(ButtonVariant::Ghost, ButtonSize::Md),
                            "w-full justify-start",
                        ))
                    >
                        (p.full_name())
                    </a>
                }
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
