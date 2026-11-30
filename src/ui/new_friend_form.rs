use topcoat::{
    Result,
    context::Cx,
    runtime::{Event, Signal},
    view::{View, attributes, component, element_id, view},
};

use crate::components::{
    button::{ButtonVariant, button},
    dialog::{
        dialog, dialog_content, dialog_description, dialog_footer, dialog_header, dialog_title,
    },
    field,
    input::input,
};

#[component]
pub async fn new_friend_form(cx: &Cx, active_signal: Signal<bool>) -> Result<impl View> {
    Ok(view! {
        let title_id = element_id(cx);
        let form = element_id(cx);
        let first_name = element_id(cx);
        let nickname = element_id(cx);
        let last_name = element_id(cx);
        let birthday = element_id(cx);
        let email = element_id(cx);
        let location = element_id(cx);
        dialog(
            open: $(active_signal.get()),
            attrs: attributes! { aria-labelledby=(&title_id) },
            dialog_content(
                dialog_header(
                    dialog_title(attrs: attributes! { id=(&title_id) }, "New friend")
                    dialog_description("Fill in at least one name field.")
                )

                <form id=(&form) method="post" action="/add_friend">
                    field::field_group(
                        <div class="grid gap-4 sm:grid-cols-2">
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
                                    attrs: attributes! { for=(&last_name) },
                                    "Last name"
                                )
                                input(
                                    attrs: attributes! { id=(&last_name) name="last_name" type="text" }
                                )
                            )
                        </div>
                        <div class="grid gap-4 sm:grid-cols-2">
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
                                    attrs: attributes! { for=(&birthday) },
                                    "Birthday"
                                )
                                input(
                                    attrs: attributes! { id=(&birthday) name="birthday" type="date" }
                                )
                            )
                        </div>
                        <div class="grid gap-4 sm:grid-cols-2">
                            field::field(
                                field::field_label(
                                    attrs: attributes! { for=(&email) },
                                    "Email"
                                )
                                input(
                                    attrs: attributes! { id=(&email) name="email" type="email" }
                                )
                            )
                            field::field(
                                field::field_label(
                                    attrs: attributes! { for=(&location) },
                                    "Location"
                                )
                                input(
                                    attrs: attributes! { id=(&location) name="location" type="text" }
                                )
                            )
                        </div>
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
                        "Add"
                    )
                )
            )
        )
    })
}
