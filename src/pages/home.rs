use topcoat::{
    Result,
    context::Cx,
    router::page,
    view::{View, attributes, class, view},
};

use crate::{
    components::{
        button::{ButtonSize, ButtonVariant, button_variants},
        card::{card, card_content, card_description, card_header, card_title},
    },
    db,
    models::friend::Friend,
};

#[page("/")]
pub async fn home(cx: &Cx) -> Result<impl View> {
    let friends = Friend::list_all(&mut db::from_cx(cx)).await?;
    let summary = match friends.len() {
        0 => "No friends yet.".to_owned(),
        1 => "1 friend".to_owned(),
        n => format!("{n} friends"),
    };

    Ok(view! {
        <div class="flex flex-col gap-6">
            card(
                card_header(
                    card_title("Friends")
                    card_description((summary))
                )
                card_content(
                    attrs: attributes! { class="flex flex-col gap-1" },
                    if friends.is_empty() {
                        <p class="py-4 text-sm text-muted-foreground">
                            "Use New in the navigation bar to add your first friend."
                        </p>
                    } else {
                        for friend in friends {
                            <a
                                href=(format!("/friend/{}", friend.id))
                                class=(class!(
                                    button_variants(ButtonVariant::Ghost, ButtonSize::Md),
                                    "w-full justify-start",
                                ))
                            >
                                (friend.full_name())
                            </a>
                        }
                    }
                )
            )
        </div>
    })
}
