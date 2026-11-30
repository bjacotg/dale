use topcoat::{
    Result,
    context::Cx,
    router::{
        content::Form,
        error::{RouterErrorExt, SeeOther, bad_request, see_other},
        page, route,
    },
    view::{View, attributes, element_id, view},
};

use crate::{
    components::{
        badge::{BadgeVariant, badge},
        button::{ButtonSize, ButtonVariant, button, button_variants},
        card::{card, card_content, card_description, card_footer, card_header, card_title},
        checkbox::checkbox,
        field,
        input::input,
        label::label,
        select::select,
    },
    db,
    models::{
        event::{EVENT_KINDS, FriendEvent, GlobalEventInput},
        friend::Friend,
    },
};

#[page("/events")]
pub async fn list(cx: &Cx) -> Result<impl View> {
    let mut db = db::from_cx(cx);
    let events = FriendEvent::list_all_with_friends(&mut db).await?;

    let summary = match events.len() {
        0 => "No events recorded yet.".to_owned(),
        1 => "1 event".to_owned(),
        n => format!("{n} events"),
    };

    Ok(view! {
        <div class="flex flex-col gap-6">
            card(
                card_header(
                    <div class="flex flex-wrap items-center justify-between gap-2">
                        <div class="flex flex-col gap-1.5">
                            card_title("Events")
                            card_description((summary))
                        </div>
                        <a
                            href="/events/new"
                            class=(button_variants(
                                ButtonVariant::Primary,
                                ButtonSize::Sm,
                            ))
                        >
                            "New event"
                        </a>
                    </div>
                )
                card_content(
                    attrs: attributes! { class="flex flex-col gap-2" },
                    if events.is_empty() {
                        <p class="py-2 text-sm text-muted-foreground">
                            "Events logged for any friend will show up here."
                        </p>
                    } else {
                        for (event, friend) in events {
                            <div
                                class="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-border px-3 py-2"
                            >
                                <div class="flex flex-col gap-1">
                                    <div class="flex flex-wrap items-center gap-2">
                                        <span class="text-sm font-medium">(event.title)</span>
                                        badge(variant: BadgeVariant::Secondary, (event.kind))
                                        if event.recurring {
                                            badge(variant: BadgeVariant::Outline, "Annual")
                                        }
                                    </div>
                                    <div
                                        class="flex flex-wrap items-center gap-2 text-xs text-muted-foreground"
                                    >
                                        <span>(event.date.to_string())</span>
                                        <span>"-"</span>
                                        <a
                                            href=(format!("/friend/{}", friend.id))
                                            class="font-medium text-foreground hover:underline"
                                        >
                                            (friend.full_name())
                                        </a>
                                        if !event.notes.is_empty() {
                                            <span>"-"</span>
                                            <span>(event.notes)</span>
                                        }
                                    </div>
                                </div>
                                <form
                                    method="post"
                                    action=(format!(
                                        "/friend/{}/events/{}/delete",
                                        friend.id,
                                        event.id,
                                    ))
                                >
                                    button(
                                        variant: ButtonVariant::Ghost,
                                        size: ButtonSize::Sm,
                                        attrs: attributes! { type="submit" },
                                        "Delete"
                                    )
                                </form>
                            </div>
                        }
                    }
                )
            )
        </div>
    })
}

#[page("/events/new")]
pub async fn new_form(cx: &Cx) -> Result<impl View> {
    let friends = Friend::list_all(&mut db::from_cx(cx)).await?;

    let form_id = element_id(cx);
    let friend_select_id = element_id(cx);
    let title_id = element_id(cx);
    let date_id = element_id(cx);
    let kind_id = element_id(cx);
    let recurring_id = element_id(cx);
    let notes_id = element_id(cx);

    Ok(view! {
        <div class="flex flex-col gap-6">
            <div>
                <a
                    href="/events"
                    class=(button_variants(ButtonVariant::Ghost, ButtonSize::Sm))
                >
                    "<- All events"
                </a>
            </div>

            card(
                card_header(
                    card_title("New event")
                    card_description(
                        "Record a meeting, milestone, or recurring anniversary."
                    )
                )
                if friends.is_empty() {
                    card_content(
                        <div class="flex flex-col gap-3">
                            <p class="text-sm text-muted-foreground">
                                "Add at least one friend before logging an event."
                            </p>
                            <div>
                                <a
                                    href="/friends/new"
                                    class=(button_variants(
                                        ButtonVariant::Primary,
                                        ButtonSize::Sm,
                                    ))
                                >
                                    "New friend"
                                </a>
                            </div>
                        </div>
                    )
                } else {
                    card_content(
                        <form id=(&form_id) method="post" action="/events">
                            field::field_group(
                                <div class="grid gap-4 sm:grid-cols-2">
                                    field::field(
                                        field::field_label(
                                            attrs: attributes! { for=(&friend_select_id) },
                                            "Friend"
                                        )
                                        select(
                                            attrs: attributes! { id=(&friend_select_id) name="friend_id" },
                                            for friend in friends {
                                                <option value=(friend.id.to_string())>
                                                    (friend.full_name())
                                                </option>
                                            }
                                        )
                                    )
                                    field::field(
                                        field::field_label(
                                            attrs: attributes! { for=(&title_id) },
                                            "Title"
                                        )
                                        input(
                                            attrs: attributes! {
                                                id=(&title_id)
                                                name="title"
                                                type="text"
                                                required=""
                                                placeholder="Dinner, Anniversary, Call..."
                                            }
                                        )
                                    )
                                </div>
                                <div class="grid gap-4 sm:grid-cols-3">
                                    field::field(
                                        field::field_label(
                                            attrs: attributes! { for=(&date_id) },
                                            "Date"
                                        )
                                        input(
                                            attrs: attributes! { id=(&date_id) name="date" type="date" required="" }
                                        )
                                    )
                                    field::field(
                                        field::field_label(
                                            attrs: attributes! { for=(&kind_id) },
                                            "Type"
                                        )
                                        select(
                                            attrs: attributes! { id=(&kind_id) name="kind" },
                                            for kind in EVENT_KINDS {
                                                <option value=(*kind)>(*kind)</option>
                                            }
                                        )
                                    )
                                    field::field(
                                        field::field_label(
                                            attrs: attributes! { for=(&notes_id) },
                                            "Notes"
                                        )
                                        input(
                                            attrs: attributes! {
                                                id=(&notes_id)
                                                name="notes"
                                                type="text"
                                                placeholder="Optional details"
                                            }
                                        )
                                    )
                                </div>
                                <div class="flex items-center gap-2">
                                    checkbox(
                                        attrs: attributes! { id=(&recurring_id) name="recurring" value="true" }
                                    )
                                    label(
                                        attrs: attributes! { for=(&recurring_id) },
                                        "Remind every year"
                                    )
                                </div>
                            )
                        </form>
                    )
                    card_footer(
                        attrs: attributes! { class="justify-end" },
                        <a
                            href="/events"
                            class=(button_variants(ButtonVariant::Ghost, ButtonSize::Md))
                        >
                            "Cancel"
                        </a>
                        button(
                            variant: ButtonVariant::Primary,
                            attrs: attributes! { type="submit" form=(&form_id) },
                            "Add event"
                        )
                    )
                }
            )
        </div>
    })
}

#[route(POST "/events")]
pub async fn create_global(cx: &Cx, Form(form_input): Form<GlobalEventInput>) -> Result<SeeOther> {
    let mut db = db::from_cx(cx);
    Friend::find_by_id(&mut db, form_input.friend_id)
        .await?
        .ok_or_not_found()?;

    let validated = form_input
        .event
        .validate(form_input.friend_id)
        .map_err(bad_request)?;
    FriendEvent::insert(&mut db, validated).await?;

    Ok(see_other("/events"))
}
