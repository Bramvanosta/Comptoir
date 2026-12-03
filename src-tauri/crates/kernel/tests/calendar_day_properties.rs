//! The properties of `calendar-day.property.test.ts` of the TypeScript kernel (removed in
//! CPT-05.9). The oracle is the Gregorian rule written here again, and a count of days from the
//! first of the year 1, not chrono, on which the kernel rests.

use comptoir_kernel::{CalendarDay, Sign};
use proptest::prelude::*;

const LAST_YEAR: i64 = 9999;

// The Gregorian rule: every fourth year, but a century that four hundred does not divide.
fn is_leap_year(year: i64) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in(month: i64, year: i64) -> i64 {
    match month {
        2 if is_leap_year(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Whether the calendar has a year, a month and a day, from the year 1 on.
fn is_of_the_calendar(year: i64, month: i64, day: i64) -> bool {
    year >= 1 && (1..=12).contains(&month) && day >= 1 && day <= days_in(month, year)
}

/// The number of days from the first of the year 1 to a day of the calendar.
fn days_from_the_start(year: i64, month: i64, day: i64) -> i64 {
    let before_the_year = (year - 1) * 365 + (year - 1) / 4 - (year - 1) / 100 + (year - 1) / 400;
    let before_the_month: i64 = (1..month).map(|m| days_in(m, year)).sum();
    before_the_year + before_the_month + day - 1
}

fn text_of(year: i64, month: i64, day: i64) -> String {
    format!("{year:04}-{month:02}-{day:02}")
}

fn parsed(text: &str) -> CalendarDay {
    CalendarDay::parse(text).unwrap_or_else(|refusal| panic!("{text}: {}", refusal.message))
}

/// A year, a month and a day that may be none of the calendar: a year zero, a month zero or a
/// thirteenth, a day zero or past the end of its month. Half of the days are drawn around the end
/// of a month, where the months differ.
fn years_months_and_days() -> impl Strategy<Value = (i64, i64, i64)> {
    (
        0..=LAST_YEAR,
        0..=13_i64,
        prop_oneof![0..=33_i64, 27..=32_i64],
    )
}

/// A day the calendar has, as its year, its month and its day, from the year 1 to 9999.
fn calendar_days() -> impl Strategy<Value = (i64, i64, i64)> {
    (1..=LAST_YEAR, 1..=12_i64, 1..=31_i64)
        .prop_map(|(year, month, day)| (year, month, day.min(days_in(month, year))))
}

/// The text of a calendar day with one of its characters replaced by any other.
fn calendar_days_with_one_character_changed() -> impl Strategy<Value = String> {
    let others = prop_oneof![
        prop::sample::select(vec![
            "-", "/", ".", " ", "+", "e", "T", "\n", "\u{FF10}", "0", "9"
        ])
        .prop_map(str::to_string),
        any::<String>(),
    ];
    (calendar_days(), 0..10_usize, others).prop_map(|((year, month, day), place, other)| {
        let text = text_of(year, month, day);
        format!("{}{other}{}", &text[..place], &text[place + 1..])
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]

    #[test]
    fn is_read_from_a_year_a_month_and_a_day_exactly_when_the_calendar_has_that_day_from_the_year_1_on_and_is_written_back_the_same(
        (year, month, day) in years_months_and_days()
    ) {
        let text = text_of(year, month, day);

        let parsing = CalendarDay::parse(&text);

        prop_assert_eq!(parsing.is_ok(), is_of_the_calendar(year, month, day));
        if let Ok(read) = parsing {
            prop_assert_eq!(
                (i64::from(read.year()), i64::from(read.month()), i64::from(read.day())),
                (year, month, day)
            );
            prop_assert_eq!(read.to_string(), text);
        }
    }

    #[test]
    fn is_read_from_a_text_with_one_character_changed_only_if_the_text_is_still_a_day(
        text in calendar_days_with_one_character_changed()
    ) {
        let bytes = text.as_bytes();
        let is_written_as_a_day = bytes.len() == 10
            && bytes.iter().enumerate().all(|(at, byte)| match at {
                4 | 7 => *byte == b'-',
                _ => byte.is_ascii_digit(),
            })
            && is_of_the_calendar(
                text[0..4].parse().unwrap_or(0),
                text[5..7].parse().unwrap_or(0),
                text[8..10].parse().unwrap_or(0),
            );

        prop_assert_eq!(CalendarDay::parse(&text).is_ok(), is_written_as_a_day);
    }

    #[test]
    fn is_followed_by_the_day_that_is_one_day_later_which_comes_after_it_and_is_read_back_the_same(
        (year, month, day) in calendar_days().prop_filter("the last day of 9999", |d| *d != (LAST_YEAR, 12, 31))
    ) {
        let today = parsed(&text_of(year, month, day));

        let next = today.next();

        let days_of = |d: CalendarDay| {
            days_from_the_start(i64::from(d.year()), i64::from(d.month()), i64::from(d.day()))
        };
        prop_assert_eq!(days_of(next), days_of(today) + 1);
        prop_assert_eq!(next.compare(&today), Sign::Positive);
        prop_assert_eq!(today.compare(&next), Sign::Negative);
        prop_assert_eq!(next.previous(), today);
        prop_assert_eq!(parsed(&next.to_string()), next);
    }

    #[test]
    fn is_compared_with_another_as_their_texts_are_ordered_and_equals_it_exactly_when_their_texts_are_the_same(
        (first, second) in prop_oneof![
            (calendar_days(), calendar_days()),
            // Two days of one month or of one year are drawn as often as two of any.
            (calendar_days(), 1..=28_i64).prop_map(|((y, m, d), other)| ((y, m, d), (y, m, other))),
            (calendar_days(), 1..=12_i64).prop_map(|((y, m, d), other)| ((y, m, d), (y, other, 1))),
        ]
    ) {
        let (first, second) = (text_of(first.0, first.1, first.2), text_of(second.0, second.1, second.2));

        prop_assert_eq!(parsed(&first).compare(&parsed(&second)), Sign::from(first.cmp(&second)));
        prop_assert_eq!(parsed(&first) == parsed(&second), first == second);
    }
}
