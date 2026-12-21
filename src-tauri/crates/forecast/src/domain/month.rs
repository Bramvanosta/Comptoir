use std::fmt;

use comptoir_kernel::CalendarDay;

/// The months of a year.
pub const MONTHS_IN_A_YEAR: usize = 12;

const FIRST_YEAR: i32 = 1;
const LAST_YEAR: i32 = 9999;
const JANUARY: u32 = 1;
const DECEMBER: u32 = 12;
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
