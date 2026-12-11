use std::fmt;

use chrono::{Datelike, Months, NaiveDate};

use crate::ratio::{Refusal, Sign};

/// The text of a calendar day: four digits of the year, two of the month, two of the day.
const LENGTH_OF_A_CALENDAR_DAY: usize = "0000-00-00".len();
const END_OF_THE_YEAR: usize = "0000".len();
const START_OF_THE_MONTH: usize = "0000-".len();
const END_OF_THE_MONTH: usize = "0000-00".len();
const START_OF_THE_DAY: usize = "0000-00-".len();
const FIRST_YEAR: i32 = 1;
const LAST_YEAR: i32 = 9999;

/// A day of the calendar, with no time and no time zone: a year from 1 to 9999, a month and a day
/// of that month. Two days are compared by what they are, never through an instant, so nothing
/// here depends on the time zone of a machine. Never changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CalendarDay(NaiveDate);

/// Why a text is refused as a calendar day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CalendarDayOutcome {
    /// `not_a_calendar_day`: the text is of another shape, or a day the calendar does not have.
    NotACalendarDay,
}

/// The refusal of a text that is not a calendar day, with a message that repeats nothing of it.
fn not_a_calendar_day() -> Refusal<CalendarDayOutcome> {
    Refusal::new(
        CalendarDayOutcome::NotACalendarDay,
        "a date is a day of the calendar written as the year, the month and the day, such as 2026-11-12"
            .to_string(),
    )
}

impl CalendarDay {
    /// The day a text holds, written `YYYY-MM-DD`, or the refusal of a text of another shape or of
    /// a day the calendar does not have (2026-02-30). Never panics.
    pub fn parse(text: &str) -> Result<Self, Refusal<CalendarDayOutcome>> {
        // The length is looked at first: a long text costs nothing.
        let bytes = text.as_bytes();
        let is_of_the_shape = bytes.len() == LENGTH_OF_A_CALENDAR_DAY
            && bytes.iter().enumerate().all(|(at, byte)| match at {
                END_OF_THE_YEAR | END_OF_THE_MONTH => *byte == b'-',
                _ => byte.is_ascii_digit(),
            });
        if !is_of_the_shape {
            return Err(not_a_calendar_day());
        }
        let number = |from: usize, to: usize| text[from..to].parse::<u32>().ok();
        let (Some(year), Some(month), Some(day)) = (
            number(0, END_OF_THE_YEAR),
            number(START_OF_THE_MONTH, END_OF_THE_MONTH),
            number(START_OF_THE_DAY, LENGTH_OF_A_CALENDAR_DAY),
        ) else {
            return Err(not_a_calendar_day());
        };
        let year = i32::try_from(year).map_err(|_| not_a_calendar_day())?;
        NaiveDate::from_ymd_opt(year, month, day)
            .filter(|_| year >= FIRST_YEAR)
            .map(Self)
            .ok_or_else(not_a_calendar_day)
    }

    /// The day a date of chrono is, as the time at the station reads it from an instant of its
    /// clock, a day of the years 1 to 9999 as every calendar day: a clock outside them is a fault
    /// of the machine, held by a debug assertion rather than a refusal no person could answer.
    pub(crate) fn of_date(date: NaiveDate) -> Self {
        debug_assert!(
            (FIRST_YEAR..=LAST_YEAR).contains(&date.year()),
            "the station reads the day {date}, outside the years 1 to 9999"
        );
        Self(date)
    }

    /// The year, from 1 to 9999 for a day read from a text.
    pub fn year(&self) -> i32 {
        self.0.year()
    }

    /// The month, from 1, January, to 12.
    pub fn month(&self) -> u32 {
        self.0.month()
    }

    /// The day of the month, from 1 to the last day of the month.
    pub fn day(&self) -> u32 {
        self.0.day()
    }

    /// The day after this one: the first of the next month after the last of a month.
    pub fn next(&self) -> Self {
        Self(
            self.0
                .succ_opt()
                .expect("a calendar day is thousands of years before the last day chrono has"),
        )
    }

    /// The sign of this day minus the other: negative when this one is the earlier.
    pub fn compare(&self, other: &Self) -> Sign {
        self.0.cmp(&other.0).into()
    }

    /// The number of days from 1 January 1970 to this day, below zero before it: what a day is
    /// drawn at along a line of time. Every calendar day, of the years 1 to 9999, is within an
    /// `i32` of 1970.
    pub fn days_since_1970(&self) -> i32 {
        let first = NaiveDate::from_ymd_opt(1970, 1, 1).expect("1 January 1970 is a day");
        i32::try_from(self.0.signed_duration_since(first).num_days())
            .expect("the days from 1970 to a day of the years 1 to 9999 fit an i32")
    }

    /// How many days the day is before another, as the age of a price on the day it is read:
    /// none for that day or one after it.
    #[must_use]
    pub fn days_before(&self, later: &Self) -> u32 {
        u32::try_from(later.days_since_1970() - self.days_since_1970()).unwrap_or(0)
    }

    /// The first day of the month so many months before this day's, of this day's month for none:
    /// 1 September 2026 two months before 30 November 2026. None when that month is before the
    /// year 1.
    pub fn first_day_of_the_month_before(&self, months: u32) -> Option<Self> {
        self.0
            .with_day(1)
            .and_then(|first| first.checked_sub_months(Months::new(months)))
            .filter(|first| first.year() >= FIRST_YEAR)
            .map(Self)
    }

    /// The day before this one: the last of the previous month before the first of a month.
    pub fn previous(&self) -> Self {
        Self(
            self.0
                .pred_opt()
                .expect("a calendar day is thousands of years after the first day chrono has"),
        )
    }
}

/// The day as it travels, in the interface and in the change journal, and as it is kept:
/// `2026-11-12`.
impl fmt::Display for CalendarDay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:04}-{:02}-{:02}",
            self.year(),
            self.month(),
            self.day()
        )
    }
}
