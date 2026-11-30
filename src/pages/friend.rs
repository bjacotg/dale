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
        dialog::{
            dialog, dialog_content, dialog_description, dialog_footer, dialog_header, dialog_title,
        },
        field,
        input::input,
        textarea::textarea,
    },
    dates::{self, format_countdown},
    db,
    models::friend::{Friend, FriendInput},
};

path_param!(friend_id: u64);

#[page("/friend/{friend_id}")]
pub async fn show(cx: &Cx) -> Result<impl View> {
    let friend_id = path_param::<FriendId>(cx).ok_or_not_found()?;
    let friend = Friend::find_by_id(&mut db::from_cx(cx), *friend_id)
        .await?
        .ok_or_not_found()?;

    let confirm_delete = signal(cx, || false);
    let edit_form = element_id(cx);
    let first_name_id = element_id(cx);
    let nickname_id = element_id(cx);
    let last_name_id = element_id(cx);
    let birthday_id = element_id(cx);
    let location_id = element_id(cx);
    let notes_id = element_id(cx);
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
                            if let Some(label) = birthday_badge {
                                badge(variant: BadgeVariant::Secondary, (label))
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

#[route(POST "/add_friend")]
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

    Friend::delete_by_id(&mut db, *friend_id).await?;

    Ok(see_other("/"))
}
