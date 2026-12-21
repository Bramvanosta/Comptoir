use std::fmt;

use comptoir_kernel::{CalendarDay, Ratio};

/// The months of a year.
pub const MONTHS_IN_A_YEAR: usize = 12;

const FIRST_YEAR: i32 = 1;
const LAST_YEAR: i32 = 9999;
const JANUARY: u32 = 1;
const DECEMBER: u32 = 12;
const MONTHS: i32 = 12;
const DAYS_IN_A_WEEK: i32 = 7;
/// 1 January 1970, the day `CalendarDay::days_since_1970` counts from, was a Thursday: three days
/// after a Monday.
const DAYS_FROM_A_MONDAY_IN_1970: i32 = 3;
/// Monday to Friday, the days of a week a forecast started proposes open.
const WORKING_DAYS_OF_A_WEEK: i32 = 5;
/// The text of a month: four digits of the year, a hyphen, two of the month.
const LENGTH_OF_A_MONTH: usize = "0000-00".len();
const END_OF_THE_YEAR: usize = "0000".len();

/// A month of the calendar: a year from 1 to 9999, as a calendar day's, and its month, 1 for
/// January. Two months compare by when they are. Never changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Month {
    year: i32,
    month: u32,
}

impl Month {
    /// The month of a year, or none for a year outside 1 to 9999 or a month outside 1 to 12.
    pub fn of(year: i32, month: u32) -> Option<Self> {
        let is_one =
            (FIRST_YEAR..=LAST_YEAR).contains(&year) && (JANUARY..=DECEMBER).contains(&month);
        is_one.then_some(Self { year, month })
    }

    /// January of the year after the day's: the first month a forecast proposes, January 2027 for
    /// any day of 2026. A day of the year 9999, the last a calendar day has, gives its December.
    pub fn january_after(day: CalendarDay) -> Self {
        Self::of(day.year() + 1, JANUARY).unwrap_or(Self {
            year: LAST_YEAR,
            month: DECEMBER,
        })
    }

    /// The month a text holds, written `YYYY-MM` as it travels and as the journal keeps it, or
    /// none for a text of another shape.
    pub fn parse(text: &str) -> Option<Self> {
        let bytes = text.as_bytes();
        let is_of_the_shape = bytes.len() == LENGTH_OF_A_MONTH
            && bytes.iter().enumerate().all(|(at, byte)| match at {
                END_OF_THE_YEAR => *byte == b'-',
                _ => byte.is_ascii_digit(),
            });
        if !is_of_the_shape {
            return None;
        }
        let year = text[..END_OF_THE_YEAR].parse::<i32>().ok()?;
        let month = text[END_OF_THE_YEAR + 1..].parse::<u32>().ok()?;
        Self::of(year, month)
    }

    /// The month so many months after this one, this one for none; none past December 9999.
    pub fn after(&self, months: usize) -> Option<Self> {
        let months = i32::try_from(months).ok()?;
        let from_the_year_0 = self.year.checked_mul(MONTHS)? + i32::try_from(self.month).ok()? - 1;
        let later = from_the_year_0.checked_add(months)?;
        let month = u32::try_from(later.rem_euclid(MONTHS) + 1).ok()?;
        Self::of(later.div_euclid(MONTHS), month)
    }

    /// The months from this one to the one before it, a year later: the twelve months of a year
    /// that starts with this one, those past December 9999 left out.
    pub fn twelve(&self) -> Vec<Self> {
        (0..MONTHS_IN_A_YEAR)
            .filter_map(|months| self.after(months))
            .collect()
    }

    /// The days of the month: 28 to 31, 29 in a February of a leap year.
    pub fn days(&self) -> u32 {
        let leap = (self.year % 4 == 0 && self.year % 100 != 0) || self.year % 400 == 0;
        match self.month {
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            _ => 31,
        }
    }

    /// The first day of the month: 1 January 2027 for January 2027.
    pub fn first_day(&self) -> Option<CalendarDay> {
        CalendarDay::parse(&format!("{self}-01")).ok()
    }

    /// The days of the month from Monday to Friday: 21 in January 2027, 20 in February 2027.
    pub fn working_days(&self) -> Ratio {
        let Some(first) = self.first_day() else {
            return Ratio::zero();
        };
        let monday_is_0 =
            (first.days_since_1970() + DAYS_FROM_A_MONDAY_IN_1970).rem_euclid(DAYS_IN_A_WEEK);
        let working = (0..self.days())
            .filter(|&day| {
                let day = i32::try_from(day).unwrap_or(0);
                (monday_is_0 + day).rem_euclid(DAYS_IN_A_WEEK) < WORKING_DAYS_OF_A_WEEK
            })
            .count();
        Ratio::from(working)
    }

    pub fn year(&self) -> i32 {
        self.year
    }

    /// The month of its year, 1 for January.
    pub fn month(&self) -> u32 {
        self.month
    }
}

/// The month as it travels and as the journal keeps it: `2027-01`.
impl fmt::Display for Month {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:04}-{:02}", self.year, self.month)
    }
}
