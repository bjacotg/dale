use topcoat::{
    Result,
    context::Cx,
    runtime::{Event, signal},
    view::{Child, View, attributes, component, view},
};

use crate::{
    components::navigation_menu::{
        NavigationMenuLinkVariant, navigation_menu, navigation_menu_item, navigation_menu_link,
        navigation_menu_link_variants, navigation_menu_list,
    },
    ui::{new_friend_form::new_friend_form, search::search},
};

#[component]
pub async fn navbar(cx: &Cx, child: Child<'_>) -> Result<impl View> {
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
