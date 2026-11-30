// Dale
// Copyright (C) 2026  bjacotg@gmail.com
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <http://www.gnu.org/licenses/>.

use jiff::civil::Date;

use crate::{
    dates,
    models::{event::FriendEvent, friend::Friend},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reminder {
    pub friend_id: u64,
    pub friend_name: String,
    pub title: String,
    pub kind: String,
    pub date: Date,
    pub days_until: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingInfoEntry {
    pub friend_id: u64,
    pub friend_name: String,
    pub missing_fields: Vec<&'static str>,
}

pub fn collect_reminders(
    friends: &[Friend],
    events: &[(FriendEvent, Friend)],
    today: Date,
    window_days: i64,
) -> Vec<Reminder> {
    let mut reminders = Vec::new();

    for friend in friends {
        if let Some(bday) = friend.birthday
            && let Some(days_until) = dates::days_until_next(bday, today, true)
            && days_until <= window_days
        {
            reminders.push(Reminder {
                friend_id: friend.id,
                friend_name: friend.full_name(),
                title: "Birthday".to_owned(),
                kind: "Birthday".to_owned(),
                date: bday,
                days_until,
            });
        }
    }

    for (event, friend) in events {
        if let Some(days_until) = dates::days_until_next(event.date, today, event.recurring)
            && days_until <= window_days
        {
            reminders.push(Reminder {
                friend_id: friend.id,
                friend_name: friend.full_name(),
                title: event.title.clone(),
                kind: event.kind.clone(),
                date: event.date,
                days_until,
            });
        }
    }

    reminders.sort_by(|a, b| {
        a.days_until
            .cmp(&b.days_until)
            .then_with(|| a.friend_name.cmp(&b.friend_name))
            .then_with(|| a.title.cmp(&b.title))
    });

    reminders
}

pub fn collect_missing_info(friends: &[Friend]) -> Vec<MissingInfoEntry> {
    let mut entries: Vec<MissingInfoEntry> = friends
        .iter()
        .filter_map(|friend| {
            let missing_fields = friend.missing_fields();
            (!missing_fields.is_empty()).then(|| MissingInfoEntry {
                friend_id: friend.id,
                friend_name: friend.full_name(),
                missing_fields,
            })
        })
        .collect();

    entries.sort_by(|a, b| {
        b.missing_fields
            .len()
            .cmp(&a.missing_fields.len())
            .then_with(|| a.friend_name.cmp(&b.friend_name))
    });

    entries
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::*;

    fn friend_with(id: u64, first_name: &str, birthday: Option<Date>, location: &str) -> Friend {
        Friend {
            id,
            first_name: first_name.to_owned(),
            nickname: String::new(),
            last_name: String::new(),
            birthday,
            location: location.to_owned(),
            notes: String::new(),
        }
    }

    #[test]
    fn reminders_merge_birthdays_and_events_sorted_by_proximity() {
        let today = date(2026, 11, 30);
        let alice = friend_with(1, "Alice", Some(date(1995, 12, 10)), "Geneva");
        let bob = friend_with(2, "Bob", Some(date(1990, 6, 1)), "");

        let events = vec![
            (
                FriendEvent {
                    id: 1,
                    friend_id: alice.id,
                    title: "Coffee".to_owned(),
                    date: date(2026, 12, 3),
                    kind: "Meeting".to_owned(),
                    recurring: false,
                    notes: String::new(),
                },
                friend_with(1, "Alice", Some(date(1995, 12, 10)), "Geneva"),
            ),
            (
                FriendEvent {
                    id: 2,
                    friend_id: bob.id,
                    title: "Past dinner".to_owned(),
                    date: date(2026, 11, 1),
                    kind: "Meeting".to_owned(),
                    recurring: false,
                    notes: String::new(),
                },
                friend_with(2, "Bob", Some(date(1990, 6, 1)), ""),
            ),
            (
                FriendEvent {
                    id: 3,
                    friend_id: bob.id,
                    title: "Annual trip".to_owned(),
                    date: date(2022, 12, 1),
                    kind: "Trip".to_owned(),
                    recurring: true,
                    notes: String::new(),
                },
                friend_with(2, "Bob", Some(date(1990, 6, 1)), ""),
            ),
        ];

        let reminders = collect_reminders(&[alice, bob], &events, today, 60);
        assert_eq!(reminders.len(), 3);
        assert_eq!(reminders[0].title, "Annual trip");
        assert_eq!(reminders[0].days_until, 1);
        assert_eq!(reminders[1].title, "Coffee");
        assert_eq!(reminders[1].days_until, 3);
        assert_eq!(reminders[2].title, "Birthday");
        assert_eq!(reminders[2].days_until, 10);
    }

    #[test]
    fn missing_info_sorts_most_incomplete_first() {
        let complete = Friend {
            id: 1,
            first_name: "Complete".to_owned(),
            nickname: String::new(),
            last_name: String::new(),
            birthday: Some(date(1990, 1, 1)),
            location: "Bern".to_owned(),
            notes: "Note".to_owned(),
        };
        let partial = friend_with(2, "Partial", Some(date(1995, 5, 5)), "Geneva");
        let sparse = friend_with(3, "Sparse", None, "");

        let entries = collect_missing_info(&[complete, partial, sparse]);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].friend_name, "Sparse");
        assert_eq!(entries[0].missing_fields.len(), 3);
        assert_eq!(entries[1].friend_name, "Partial");
        assert_eq!(entries[1].missing_fields.len(), 1);
    }
}
