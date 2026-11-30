use topcoat::{
    Result,
    context::Cx,
    runtime::{Event, Signal, shard, signal},
    view::{View, attributes, class, component, element_id, view},
};

use crate::{
    components::{
        button::{ButtonSize, ButtonVariant, button, button_variants},
        dialog::{dialog, dialog_content, dialog_footer, dialog_header, dialog_title},
        input::input,
    },
    db,
    models::friend::{Friend, SEARCH_LIMIT},
};

#[component]
pub async fn search(cx: &Cx, active_signal: Signal<bool>) -> Result<impl View> {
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

#[shard]
async fn friends_list(cx: &Cx, query: String) -> Result<impl View> {
    let friends = Friend::search(&mut db::from_cx(cx), &query, SEARCH_LIMIT).await?;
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
