use topcoat::{
    Result,
    context::Cx,
    router::page,
    view::{View, attributes, class, view},
};

use crate::{
    components::{
        badge::{BadgeVariant, badge},
        button::{ButtonSize, ButtonVariant, button_variants},
        card::{card, card_content, card_description, card_header, card_title},
    },
    config,
    dates::{self, format_countdown},
    db,
    models::{
        dashboard::{collect_missing_info, collect_reminders},
        event::FriendEvent,
        friend::Friend,
    },
};

#[page("/")]
pub async fn home(cx: &Cx) -> Result<impl View> {
    let mut db = db::from_cx(cx);
    let reminder_window_days = config::from_cx(cx).reminders.window_days;
    let friends = Friend::list_all(&mut db).await?;
    let events = FriendEvent::list_all_with_friends(&mut db).await?;
    let today = dates::today();

    let reminders = collect_reminders(&friends, &events, today, reminder_window_days);
    let missing_info = collect_missing_info(&friends);

    let summary = match friends.len() {
        0 => "No friends yet.".to_owned(),
        1 => "1 friend".to_owned(),
        n => format!("{n} friends"),
    };

    Ok(view! {
        <div class="flex flex-col gap-6">
            <div class="grid gap-6 md:grid-cols-2">
                card(
                    card_header(
                        card_title("Upcoming reminders")
                        card_description((format!("Next {reminder_window_days} days")))
                    )
                    card_content(
                        attrs: attributes! { class="flex flex-col gap-2" },
                        if reminders.is_empty() {
                            <p class="py-2 text-sm text-muted-foreground">
                                (format!(
                                    "No upcoming birthdays or events in the next {reminder_window_days} days.",
                                ))
                            </p>
                        } else {
                            for reminder in reminders {
                                <a
                                    href=(format!("/friend/{}", reminder.friend_id))
                                    class="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-border px-3 py-2 transition-colors hover:bg-foreground/5"
                                >
                                    <div class="flex flex-col gap-0.5">
                                        <span class="text-sm font-medium">
                                            (reminder.friend_name)
                                        </span>
                                        <span class="text-xs text-muted-foreground">
                                            (format!("{} - {}", reminder.title, reminder.date))
                                        </span>
                                    </div>
                                    <div class="flex items-center gap-1.5">
                                        badge(variant: BadgeVariant::Outline, (reminder.kind))
                                        badge(
                                            variant: if reminder.days_until <= 7 {
                                                BadgeVariant::Primary
                                            } else {
                                                BadgeVariant::Secondary
                                            },
                                            (format_countdown(reminder.days_until))
                                        )
                                    </div>
                                </a>
                            }
                        }
                    )
                )

                card(
                    card_header(
                        card_title("Missing information")
                        card_description("Profiles with empty details to fill in.")
                    )
                    card_content(
                        attrs: attributes! { class="flex flex-col gap-2" },
                        if missing_info.is_empty() {
                            <p class="py-2 text-sm text-muted-foreground">
                                "Every friend profile is complete."
                            </p>
                        } else {
                            for entry in missing_info {
                                <a
                                    href=(format!("/friend/{}", entry.friend_id))
                                    class="flex flex-col gap-1.5 rounded-lg border border-border px-3 py-2 transition-colors hover:bg-foreground/5"
                                >
                                    <span class="text-sm font-medium">
                                        (entry.friend_name)
                                    </span>
                                    <div class="flex flex-wrap gap-1.5">
                                        for field in entry.missing_fields {
                                            badge(variant: BadgeVariant::Outline, (field))
                                        }
                                    </div>
                                </a>
                            }
                        }
                    )
                )
            </div>

            card(
                card_header(
                    <div class="flex flex-wrap items-center justify-between gap-2">
                        <div class="flex flex-col gap-1.5">
                            card_title("Friends")
                            card_description((summary))
                        </div>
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
                )
                card_content(
                    attrs: attributes! { class="flex flex-col gap-1" },
                    if friends.is_empty() {
                        <p class="py-4 text-sm text-muted-foreground">
                            "No friends yet. Add your first friend to get started."
                        </p>
                    } else {
                        for friend in friends {
                            <a
                                href=(format!("/friend/{}", friend.id))
                                class=(class!(
                                    button_variants(ButtonVariant::Ghost, ButtonSize::Md),
                                    "w-full justify-between",
                                ))
                            >
                                <span>(friend.full_name())</span>
                                if !friend.location.is_empty() {
                                    <span class="text-xs font-normal text-muted-foreground">
                                        (friend.location)
                                    </span>
                                }
                            </a>
                        }
                    }
                )
            )
        </div>
    })
}
