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

use jiff::{Zoned, civil::Date};

pub fn today() -> Date {
    Zoned::now().date()
}

pub fn parse_iso(input: &str) -> Option<Date> {
    input.parse::<Date>().ok()
}

/// Returns days until the next occurrence on or after `today`.
/// For non-annual dates in the past, returns `None`.
pub fn days_until_next(date: Date, today: Date, annual: bool) -> Option<i64> {
    if !annual {
        let delta = i64::from(today.until(date).ok()?.get_days());
        return (delta >= 0).then_some(delta);
    }

    let this_year = annual_occurrence(today.year(), date.month(), date.day());
    let target = if this_year >= today {
        this_year
    } else {
        annual_occurrence(today.year() + 1, date.month(), date.day())
    };
    Some(i64::from(today.until(target).ok()?.get_days()))
}

fn annual_occurrence(year: i16, month: i8, day: i8) -> Date {
    let first = Date::new(year, month, 1).expect("valid year/month");
    let clamped_day = day.min(first.days_in_month());
    Date::new(year, month, clamped_day).expect("clamped day is valid")
}

pub fn format_countdown(days: i64) -> String {
    match days {
        0 => "Today".to_owned(),
        1 => "Tomorrow".to_owned(),
        n => format!("In {n} days"),
    }
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::*;

    #[test]
    fn parses_valid_and_rejects_invalid_iso_dates() {
        assert_eq!(parse_iso("2024-02-29"), Some(date(2024, 2, 29)));
        assert_eq!(parse_iso("2025-02-29"), None);
        assert_eq!(parse_iso("2025-13-01"), None);
        assert_eq!(parse_iso("2025-4-1"), None);
        assert_eq!(parse_iso("not-a-date"), None);
    }

    #[test]
    fn days_until_next_handles_annual_and_one_off() {
        let today = date(2026, 11, 30);

        assert_eq!(days_until_next(date(1995, 11, 30), today, true), Some(0));
        assert_eq!(days_until_next(date(1990, 12, 10), today, true), Some(10));
        assert_eq!(days_until_next(date(1990, 1, 5), today, true), Some(36));
        assert_eq!(
            days_until_next(date(2000, 2, 29), date(2026, 2, 27), true),
            Some(1)
        );
        assert_eq!(days_until_next(date(2026, 11, 1), today, false), None);
        assert_eq!(days_until_next(date(2026, 12, 5), today, false), Some(5));
    }

    #[test]
    fn countdown_formatting() {
        assert_eq!(format_countdown(0), "Today");
        assert_eq!(format_countdown(1), "Tomorrow");
        assert_eq!(format_countdown(12), "In 12 days");
    }
}
