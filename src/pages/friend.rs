use topcoat::{
    Result,
    context::Cx,
    router::{
        content::Form,
        error::{RouterErrorExt, SeeOther, bad_request, see_other},
        page, path_param, route,
    },
    runtime::{Event, signal},
    view::{View, attributes, element_id, view},
};

use crate::{
    components::{
        badge::{BadgeVariant, badge},
        button::{ButtonSize, ButtonVariant, button, button_variants},
        card::{card, card_content, card_description, card_footer, card_header, card_title},
        checkbox::checkbox,
        dialog::{
            dialog, dialog_content, dialog_description, dialog_footer, dialog_header, dialog_title,
        },
        field,
        input::input,
        label::label,
        select::select,
        textarea::textarea,
    },
    dates::{self, format_countdown},
    db,
    models::{
        event::{EVENT_KINDS, EventInput, FriendEvent},
        friend::{Friend, FriendInput},
        relationship::{RELATIONSHIP_KINDS, Relationship, RelationshipInput},
    },
};

path_param!(friend_id: u64);
path_param!(relationship_id: u64);
path_param!(event_id: u64);

#[page("/friends/new")]
pub async fn new_form(cx: &Cx) -> Result<impl View> {
    let form_id = element_id(cx);
    let first_name_id = element_id(cx);
    let nickname_id = element_id(cx);
    let last_name_id = element_id(cx);
    let birthday_id = element_id(cx);
    let location_id = element_id(cx);
    let notes_id = element_id(cx);

    Ok(view! {
        <div class="flex flex-col gap-6">
            <div>
                <a
                    href="/"
                    class=(button_variants(ButtonVariant::Ghost, ButtonSize::Sm))
                >
                    "<- All friends"
                </a>
            </div>

            card(
                card_header(
                    card_title("New friend")
                    card_description("Fill in at least one name field.")
                )
                card_content(
                    <form id=(&form_id) method="post" action="/friends">
                        field::field_group(
                            <div class="grid gap-4 sm:grid-cols-3">
                                field::field(
                                    field::field_label(
                                        attrs: attributes! { for=(&first_name_id) },
                                        "First name"
                                    )
                                    input(
                                        attrs: attributes! { id=(&first_name_id) name="first_name" type="text" }
                                    )
                                )
                                field::field(
                                    field::field_label(
                                        attrs: attributes! { for=(&nickname_id) },
                                        "Nickname"
                                    )
                                    input(
                                        attrs: attributes! { id=(&nickname_id) name="nickname" type="text" }
                                    )
                                )
                                field::field(
                                    field::field_label(
                                        attrs: attributes! { for=(&last_name_id) },
                                        "Last name"
                                    )
                                    input(
                                        attrs: attributes! { id=(&last_name_id) name="last_name" type="text" }
                                    )
                                )
                            </div>
                            <div class="grid gap-4 sm:grid-cols-2">
                                field::field(
                                    field::field_label(
                                        attrs: attributes! { for=(&birthday_id) },
                                        "Birthday"
                                    )
                                    input(
                                        attrs: attributes! { id=(&birthday_id) name="birthday" type="date" }
                                    )
                                )
                                field::field(
                                    field::field_label(
                                        attrs: attributes! { for=(&location_id) },
                                        "Location"
                                    )
                                    input(
                                        attrs: attributes! {
                                            id=(&location_id)
                                            name="location"
                                            type="text"
                                            placeholder="City, Country"
                                        }
                                    )
                                )
                            </div>
                            field::field(
                                field::field_label(
                                    attrs: attributes! { for=(&notes_id) },
                                    "Notes"
                                )
                                textarea(
                                    attrs: attributes! {
                                        id=(&notes_id)
                                        name="notes"
                                        placeholder="How you met, interests, gift ideas..."
                                    }
                                )
                            )
                        )
                    </form>
                )
                card_footer(
                    attrs: attributes! { class="justify-end" },
                    <a
                        href="/"
                        class=(button_variants(ButtonVariant::Ghost, ButtonSize::Md))
                    >
                        "Cancel"
                    </a>
                    button(
                        variant: ButtonVariant::Primary,
                        attrs: attributes! { type="submit" form=(&form_id) },
                        "Add friend"
                    )
                )
            )
        </div>
    })
}

#[page("/friend/{friend_id}")]
pub async fn show(cx: &Cx) -> Result<impl View> {
    let friend_id = path_param::<FriendId>(cx).ok_or_not_found()?;
    let mut db = db::from_cx(cx);
    let friend = Friend::find_by_id(&mut db, *friend_id)
        .await?
        .ok_or_not_found()?;
    let relationships = Relationship::for_friend(&mut db, friend.id).await?;
    let events = FriendEvent::for_friend(&mut db, friend.id).await?;
    let other_friends: Vec<Friend> = Friend::list_all(&mut db)
        .await?
        .into_iter()
        .filter(|other| other.id != friend.id)
        .collect();

    let confirm_delete = signal(cx, || false);
    let edit_form = element_id(cx);
    let first_name_id = element_id(cx);
    let nickname_id = element_id(cx);
    let last_name_id = element_id(cx);
    let birthday_id = element_id(cx);
    let location_id = element_id(cx);
    let notes_id = element_id(cx);
    let rel_friend_id = element_id(cx);
    let rel_kind_id = element_id(cx);
    let rel_notes_id = element_id(cx);
    let event_title_id = element_id(cx);
    let event_date_id = element_id(cx);
    let event_kind_id = element_id(cx);
    let event_recurring_id = element_id(cx);
    let event_notes_id = element_id(cx);
    let delete_title_id = element_id(cx);

    let full_name = friend.full_name();
    let birthday_value = friend.birthday_iso();
    let today = dates::today();
    let birthday_badge = friend.birthday.and_then(|bday| {
        dates::days_until_next(bday, today, true)
            .map(|days| format!("Birthday: {bday} ({})", format_countdown(days)))
    });
    let missing_fields = friend.missing_fields();

    Ok(view! {
        <div
            class="flex flex-col gap-6"
            @keydown=$(move |e: Event| {
                if e.key == "Escape" {
                    confirm_delete.set(false);
                }
            })
        >
            <div>
                <a
                    href="/"
                    class=(button_variants(ButtonVariant::Ghost, ButtonSize::Sm))
                >
                    "<- All friends"
                </a>
            </div>

            card(
                card_header(
                    <div class="flex flex-wrap items-center justify-between gap-2">
                        card_title((&full_name))
                        <div class="flex flex-wrap items-center gap-2">
                            if let Some(text) = birthday_badge {
                                badge(variant: BadgeVariant::Secondary, (text))
                            }
                            if !missing_fields.is_empty() {
                                badge(
                                    variant: BadgeVariant::Outline,
                                    (format!("{} missing", missing_fields.len()))
                                )
                            }
                        </div>
                    </div>
                    card_description("Update details or remove this friend.")
                )
                card_content(
                    <form
                        id=(&edit_form)
                        method="post"
                        action=(format!("/friend/{}/edit", friend.id))
                    >
                        field::field_group(
                            <div class="grid gap-4 sm:grid-cols-3">
                                field::field(
                                    field::field_label(
                                        attrs: attributes! { for=(&first_name_id) },
                                        "First name"
                                    )
                                    input(
                                        attrs: attributes! {
                                            id=(&first_name_id)
                                            name="first_name"
                                            type="text"
                                            value=(&friend.first_name)
                                        }
                                    )
                                )
                                field::field(
                                    field::field_label(
                                        attrs: attributes! { for=(&nickname_id) },
                                        "Nickname"
                                    )
                                    input(
                                        attrs: attributes! {
                                            id=(&nickname_id)
                                            name="nickname"
                                            type="text"
                                            value=(&friend.nickname)
                                        }
                                    )
                                )
                                field::field(
                                    field::field_label(
                                        attrs: attributes! { for=(&last_name_id) },
                                        "Last name"
                                    )
                                    input(
                                        attrs: attributes! {
                                            id=(&last_name_id)
                                            name="last_name"
                                            type="text"
                                            value=(&friend.last_name)
                                        }
                                    )
                                )
                            </div>
                            <div class="grid gap-4 sm:grid-cols-2">
                                field::field(
                                    field::field_label(
                                        attrs: attributes! { for=(&birthday_id) },
                                        "Birthday"
                                    )
                                    input(
                                        attrs: attributes! {
                                            id=(&birthday_id)
                                            name="birthday"
                                            type="date"
                                            value=(&birthday_value)
                                        }
                                    )
                                )
                                field::field(
                                    field::field_label(
                                        attrs: attributes! { for=(&location_id) },
                                        "Location"
                                    )
                                    input(
                                        attrs: attributes! {
                                            id=(&location_id)
                                            name="location"
                                            type="text"
                                            placeholder="City, Country"
                                            value=(&friend.location)
                                        }
                                    )
                                )
                            </div>
                            field::field(
                                field::field_label(
                                    attrs: attributes! { for=(&notes_id) },
                                    "Notes"
                                )
                                textarea(
                                    attrs: attributes! {
                                        id=(&notes_id)
                                        name="notes"
                                        placeholder="How you met, interests, gift ideas..."
                                    },
                                    (&friend.notes)
                                )
                            )
                        )
                    </form>
                )
                card_footer(
                    attrs: attributes! { class="justify-between" },
                    button(
                        variant: ButtonVariant::Destructive,
                        attrs: attributes! {
                            type="button"
                            @click=$(|_e: Event| confirm_delete.set(true))
                        },
                        "Delete"
                    )
                    button(
                        variant: ButtonVariant::Primary,
                        attrs: attributes! { type="submit" form=(&edit_form) },
                        "Save changes"
                    )
                )
            )

            card(
                card_header(
                    card_title("Relationships")
                    card_description(
                        "Track how this friend connects to other people in Dale."
                    )
                )
                card_content(
                    attrs: attributes! { class="flex flex-col gap-4" },
                    if relationships.is_empty() {
                        <p class="text-sm text-muted-foreground">
                            "No relationships recorded yet."
                        </p>
                    } else {
                        <div class="flex flex-col gap-2">
                            for rel in relationships {
                                <div
                                    class="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-border px-3 py-2"
                                >
                                    <div class="flex flex-wrap items-center gap-2">
                                        <a
                                            href=(format!("/friend/{}", rel.other_friend.id))
                                            class="text-sm font-medium hover:underline"
                                        >
                                            (rel.other_friend.full_name())
                                        </a>
                                        badge(variant: BadgeVariant::Secondary, (rel.label))
                                        if !rel.notes.is_empty() {
                                            <span class="text-xs text-muted-foreground">
                                                (rel.notes)
                                            </span>
                                        }
                                    </div>
                                    <form
                                        method="post"
                                        action=(format!(
                                            "/friend/{}/relationships/{}/delete",
                                            friend.id,
                                            rel.id,
                                        ))
                                    >
                                        button(
                                            variant: ButtonVariant::Ghost,
                                            size: ButtonSize::Sm,
                                            attrs: attributes! { type="submit" },
                                            "Remove"
                                        )
                                    </form>
                                </div>
                            }
                        </div>
                    }

                    if !other_friends.is_empty() {
                        <form
                            method="post"
                            action=(format!("/friend/{}/relationships", friend.id))
                            class="border-t border-border pt-4"
                        >
                            <div class="grid gap-3 sm:grid-cols-3">
                                field::field(
                                    field::field_label(
                                        attrs: attributes! { for=(&rel_friend_id) },
                                        "Person"
                                    )
                                    select(
                                        attrs: attributes! { id=(&rel_friend_id) name="other_friend_id" },
                                        for other in other_friends {
                                            <option value=(other.id.to_string())>
                                                (other.full_name())
                                            </option>
                                        }
                                    )
                                )
                                field::field(
                                    field::field_label(
                                        attrs: attributes! { for=(&rel_kind_id) },
                                        "Relationship"
                                    )
                                    select(
                                        attrs: attributes! { id=(&rel_kind_id) name="kind" },
                                        for kind in RELATIONSHIP_KINDS {
                                            <option value=(*kind)>(*kind)</option>
                                        }
                                    )
                                )
                                field::field(
                                    field::field_label(
                                        attrs: attributes! { for=(&rel_notes_id) },
                                        "Note"
                                    )
                                    input(
                                        attrs: attributes! {
                                            id=(&rel_notes_id)
                                            name="notes"
                                            type="text"
                                            placeholder="Optional context"
                                        }
                                    )
                                )
                            </div>
                            <div class="mt-3 flex justify-end">
                                button(
                                    variant: ButtonVariant::Secondary,
                                    size: ButtonSize::Sm,
                                    attrs: attributes! { type="submit" },
                                    "Add relationship"
                                )
                            </div>
                        </form>
                    }
                )
            )

            card(
                card_header(
                    card_title("Events")
                    card_description("Log catch-ups, milestones, and recurring dates.")
                )
                card_content(
                    attrs: attributes! { class="flex flex-col gap-4" },
                    if events.is_empty() {
                        <p class="text-sm text-muted-foreground">
                            "No events recorded yet."
                        </p>
                    } else {
                        <div class="flex flex-col gap-2">
                            for event in events {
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
                        </div>
                    }

                    <form
                        method="post"
                        action=(format!("/friend/{}/events", friend.id))
                        class="border-t border-border pt-4"
                    >
                        <div class="grid gap-3 sm:grid-cols-2">
                            field::field(
                                field::field_label(
                                    attrs: attributes! { for=(&event_title_id) },
                                    "Title"
                                )
                                input(
                                    attrs: attributes! {
                                        id=(&event_title_id)
                                        name="title"
                                        type="text"
                                        required=""
                                        placeholder="Lunch, Anniversary, Call..."
                                    }
                                )
                            )
                            field::field(
                                field::field_label(
                                    attrs: attributes! { for=(&event_date_id) },
                                    "Date"
                                )
                                input(
                                    attrs: attributes! { id=(&event_date_id) name="date" type="date" required="" }
                                )
                            )
                        </div>
                        <div class="mt-3 grid gap-3 sm:grid-cols-2">
                            field::field(
                                field::field_label(
                                    attrs: attributes! { for=(&event_kind_id) },
                                    "Type"
                                )
                                select(
                                    attrs: attributes! { id=(&event_kind_id) name="kind" },
                                    for kind in EVENT_KINDS {
                                        <option value=(*kind)>(*kind)</option>
                                    }
                                )
                            )
                            field::field(
                                field::field_label(
                                    attrs: attributes! { for=(&event_notes_id) },
                                    "Notes"
                                )
                                input(
                                    attrs: attributes! {
                                        id=(&event_notes_id)
                                        name="notes"
                                        type="text"
                                        placeholder="Optional context"
                                    }
                                )
                            )
                        </div>
                        <div
                            class="mt-3 flex flex-wrap items-center justify-between gap-3"
                        >
                            <div class="flex items-center gap-2">
                                checkbox(
                                    attrs: attributes! { id=(&event_recurring_id) name="recurring" value="true" }
                                )
                                label(
                                    attrs: attributes! { for=(&event_recurring_id) },
                                    "Remind every year"
                                )
                            </div>
                            button(
                                variant: ButtonVariant::Secondary,
                                size: ButtonSize::Sm,
                                attrs: attributes! { type="submit" },
                                "Add event"
                            )
                        </div>
                    </form>
                )
            )

            dialog(
                open: $(confirm_delete.get()),
                attrs: attributes! { aria-labelledby=(&delete_title_id) },
                dialog_content(
                    dialog_header(
                        dialog_title(
                            attrs: attributes! { id=(&delete_title_id) },
                            "Delete friend"
                        )
                        dialog_description(
                            (format!("Remove {full_name}? This cannot be undone."))
                        )
                    )
                    dialog_footer(
                        button(
                            variant: ButtonVariant::Ghost,
                            attrs: attributes! {
                                type="button"
                                @click=$(|_e: Event| confirm_delete.set(false))
                            },
                            "Cancel"
                        )
                        <form
                            method="post"
                            action=(format!("/friend/{}/delete", friend.id))
                        >
                            button(
                                variant: ButtonVariant::Destructive,
                                attrs: attributes! { type="submit" },
                                "Delete"
                            )
                        </form>
                    )
                )
            )
        </div>
    })
}

#[route(POST "/friends")]
pub async fn create(cx: &Cx, Form(form_input): Form<FriendInput>) -> Result<SeeOther> {
    let validated = form_input.validate().map_err(bad_request)?;
    let friend = Friend::insert(&mut db::from_cx(cx), validated).await?;

    Ok(see_other(format!("/friend/{}", friend.id)))
}

#[route(POST "/friend/{friend_id}/edit")]
pub async fn update(cx: &Cx, Form(form_input): Form<FriendInput>) -> Result<SeeOther> {
    let friend_id = path_param::<FriendId>(cx).ok_or_not_found()?;
    let validated = form_input.validate().map_err(bad_request)?;
    let mut db = db::from_cx(cx);
    let friend = Friend::find_by_id(&mut db, *friend_id)
        .await?
        .ok_or_not_found()?;

    friend.update_fields(&mut db, validated).await?;

    Ok(see_other(format!("/friend/{friend_id}")))
}

#[route(POST "/friend/{friend_id}/delete")]
pub async fn delete(cx: &Cx) -> Result<SeeOther> {
    let friend_id = path_param::<FriendId>(cx).ok_or_not_found()?;
    let mut db = db::from_cx(cx);
    Friend::find_by_id(&mut db, *friend_id)
        .await?
        .ok_or_not_found()?;

    Relationship::delete_for_friend(&mut db, *friend_id).await?;
    FriendEvent::delete_for_friend(&mut db, *friend_id).await?;
    Friend::delete_by_id(&mut db, *friend_id).await?;

    Ok(see_other("/"))
}

#[route(POST "/friend/{friend_id}/relationships")]
pub async fn add_relationship(
    cx: &Cx,
    Form(form_input): Form<RelationshipInput>,
) -> Result<SeeOther> {
    let friend_id = path_param::<FriendId>(cx).ok_or_not_found()?;
    let mut db = db::from_cx(cx);
    Friend::find_by_id(&mut db, *friend_id)
        .await?
        .ok_or_not_found()?;

    let validated = form_input.validate(*friend_id).map_err(bad_request)?;
    Friend::find_by_id(&mut db, validated.friend_b_id)
        .await?
        .ok_or_not_found()?;

    Relationship::insert(&mut db, validated).await?;

    Ok(see_other(format!("/friend/{friend_id}")))
}

#[route(POST "/friend/{friend_id}/relationships/{relationship_id}/delete")]
pub async fn delete_relationship(cx: &Cx) -> Result<SeeOther> {
    let friend_id = path_param::<FriendId>(cx).ok_or_not_found()?;
    let relationship_id = path_param::<RelationshipId>(cx).ok_or_not_found()?;
    let mut db = db::from_cx(cx);

    let rel = Relationship::find_by_id(&mut db, *relationship_id)
        .await?
        .ok_or_not_found()?;
    if rel.friend_a_id != *friend_id && rel.friend_b_id != *friend_id {
        return Err(bad_request("relationship does not belong to this friend").into());
    }

    Relationship::delete_by_id(&mut db, *relationship_id).await?;

    Ok(see_other(format!("/friend/{friend_id}")))
}

#[route(POST "/friend/{friend_id}/events")]
pub async fn add_event(cx: &Cx, Form(form_input): Form<EventInput>) -> Result<SeeOther> {
    let friend_id = path_param::<FriendId>(cx).ok_or_not_found()?;
    let mut db = db::from_cx(cx);
    Friend::find_by_id(&mut db, *friend_id)
        .await?
        .ok_or_not_found()?;

    let validated = form_input.validate(*friend_id).map_err(bad_request)?;
    FriendEvent::insert(&mut db, validated).await?;

    Ok(see_other(format!("/friend/{friend_id}")))
}

#[route(POST "/friend/{friend_id}/events/{event_id}/delete")]
pub async fn delete_event(cx: &Cx) -> Result<SeeOther> {
    let friend_id = path_param::<FriendId>(cx).ok_or_not_found()?;
    let event_id = path_param::<EventId>(cx).ok_or_not_found()?;
    let mut db = db::from_cx(cx);

    let event = FriendEvent::find_by_id(&mut db, *event_id)
        .await?
        .ok_or_not_found()?;
    if event.friend_id != *friend_id {
        return Err(bad_request("event does not belong to this friend").into());
    }

    FriendEvent::delete_by_id(&mut db, *event_id).await?;

    Ok(see_other(format!("/friend/{friend_id}")))
}
