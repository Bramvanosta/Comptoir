//! The cases of `calendar-day.test.ts` of the TypeScript kernel (removed in CPT-05.9), but the day
//! of the venue in its time zone, which comes with the port of Purchasing (Q-908).

use comptoir_kernel::{CalendarDay, CalendarDayOutcome, Refusal, Sign};

/// The day a text holds, which the test gives right.
fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).unwrap_or_else(|refusal| panic!("{text}: {}", refusal.message))
}

const SAID_OF_NOT_A_CALENDAR_DAY: &str = "a date is a day of the calendar written as the year, the month and the day, such as 2026-11-12";

#[test]
fn is_read_from_the_text_of_its_year_its_month_and_its_day_and_written_back_the_same() {
    let read = day("2025-11-12");

    assert_eq!((read.year(), read.month(), read.day()), (2025, 11, 12));
    assert_eq!(read.to_string(), "2025-11-12");
    assert_eq!(day("0987-01-02").to_string(), "0987-01-02");
}

#[test]
fn reads_the_last_days_of_the_months_and_the_29_february_of_a_leap_year() {
    for (what, text) in [
        ("the last day of a month of 31 days", "2025-01-31"),
        ("the last day of a month of 30 days", "2025-04-30"),
        (
            "the 28 February of a year that is not a leap year",
            "2025-02-28",
        ),
        ("the 29 February of a leap year", "2024-02-29"),
        (
            "the 29 February of a century that four hundred divides",
            "2000-02-29",
        ),
    ] {
        assert_eq!(day(text).to_string(), text, "{what}");
    }
}

#[test]
fn refuses_a_day_the_calendar_does_not_have_or_a_text_of_another_shape_with_a_message_that_repeats_nothing_of_the_text()
 {
    for (what, text) in [
        ("the 30 February", "2026-02-30"),
        (
            "the 29 February of a year that is not a leap year",
            "2025-02-29",
        ),
        (
            "the 29 February of a century that four hundred does not divide",
            "1900-02-29",
        ),
        ("the 31 of a month of 30 days", "2025-04-31"),
        ("a day zero", "2025-04-00"),
        ("a month zero", "2025-00-10"),
        ("a thirteenth month", "2025-13-01"),
        ("a year zero", "0000-01-01"),
        // Two examples of a text of another shape: every other one is calendar_day_properties.rs.
        ("a day written the French way", "12/11/2025"),
        ("a day with a time", "2025-11-12T00:00:00Z"),
        ("a day of three digits", "2025-11-123"),
    ] {
        assert_eq!(
            CalendarDay::parse(text),
            Err(Refusal {
                outcome: CalendarDayOutcome::NotACalendarDay,
                message: SAID_OF_NOT_A_CALENDAR_DAY.to_string(),
            }),
            "{what}"
        );
    }
}

#[test]
fn compares_two_days_by_the_day_they_are() {
    for (what, first, second, sign) in [
        (
            "an earlier year",
            "2024-12-31",
            "2025-01-01",
            Sign::Negative,
        ),
        (
            "an earlier month",
            "2025-09-30",
            "2025-10-01",
            Sign::Negative,
        ),
        ("an earlier day", "2025-10-02", "2025-10-12", Sign::Negative),
        ("a later day", "2025-11-12", "2025-10-02", Sign::Positive),
        ("the same day", "2025-11-12", "2025-11-12", Sign::Zero),
    ] {
        assert_eq!(day(first).compare(&day(second)), sign, "{what}");
        assert_eq!(day(first) == day(second), sign == Sign::Zero, "{what}");
    }
}

#[test]
fn gives_the_day_after() {
    for (what, text, next) in [
        ("a day inside a month", "2025-11-12", "2025-11-13"),
        ("the last day of a month", "2025-04-30", "2025-05-01"),
        ("the 28 February of a leap year", "2024-02-28", "2024-02-29"),
        (
            "the 28 February of another year",
            "2025-02-28",
            "2025-03-01",
        ),
        ("the last day of a year", "2025-12-31", "2026-01-01"),
    ] {
        assert_eq!(day(text).next().to_string(), next, "{what}");
    }
}

#[test]
fn gives_the_day_before() {
    for (what, text, previous) in [
        ("a day inside a month", "2025-11-13", "2025-11-12"),
        ("the first day of a month", "2025-05-01", "2025-04-30"),
        ("the 1 March of a leap year", "2024-03-01", "2024-02-29"),
        ("the 1 March of another year", "2025-03-01", "2025-02-28"),
        ("the first day of a year", "2026-01-01", "2025-12-31"),
    ] {
        assert_eq!(day(text).previous().to_string(), previous, "{what}");
    }
}

#[test]
fn gives_the_first_day_of_the_month_so_many_months_before_none_before_the_year_1() {
    for (what, text, months, first) in [
        ("the month itself", "2026-11-30", 0, "2026-11-01"),
        ("two months before", "2026-11-30", 2, "2026-09-01"),
        ("from the last day of March", "2026-03-31", 1, "2026-02-01"),
        ("across a year", "2027-01-15", 2, "2026-11-01"),
        ("twelve months before", "2026-11-30", 12, "2025-11-01"),
        (
            "the first month of the year 1",
            "0001-03-10",
            2,
            "0001-01-01",
        ),
    ] {
        let seen = day(text).first_day_of_the_month_before(months);
        assert_eq!(seen, Some(day(first)), "{what}");
    }
    assert_eq!(day("0001-02-10").first_day_of_the_month_before(2), None);
    assert_eq!(
        day("2026-11-30").first_day_of_the_month_before(u32::MAX),
        None
    );
}

#[test]
fn counts_the_days_from_1_january_1970_below_zero_before_it() {
    assert_eq!(day("1970-01-01").days_since_1970(), 0);
    assert_eq!(day("1970-01-02").days_since_1970(), 1);
    assert_eq!(day("1969-12-31").days_since_1970(), -1);
    // The days the prices of an offer are drawn at in prices_operations.rs.
    assert_eq!(day("2025-10-02").days_since_1970(), 20363);
    assert_eq!(day("2026-03-02").days_since_1970(), 20514);
    assert_eq!(day("2026-03-03").days_since_1970(), 20515);
    assert_eq!(day("0001-01-01").days_since_1970(), -719_162);
    assert_eq!(day("9999-12-31").days_since_1970(), 2_932_896);
}

#[test]
fn counts_the_days_a_day_is_before_another_none_for_that_day_or_one_after_it() {
    assert_eq!(day("2026-07-28").days_before(&day("2026-12-05")), 130);
    assert_eq!(day("2025-12-31").days_before(&day("2026-01-01")), 1);
    assert_eq!(day("2026-12-05").days_before(&day("2026-12-05")), 0);
    assert_eq!(day("2026-12-06").days_before(&day("2026-12-05")), 0);
}
