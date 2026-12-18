//! The real spending per supplier (CPT-29.5): the month a period ends with, and the length of that
//! period, one month, three or twelve, ending with it (decisions.md, "The choices of the tickets of
//! M5", 13).

use std::fmt;

use comptoir_kernel::{CalendarDay, Sign};

const FIRST_YEAR: i32 = 1;
const LAST_YEAR: i32 = 9999;
const MONTHS_IN_A_YEAR: u32 = 12;

/// A month of the calendar, of the years 1 to 9999: November 2026. Never changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Month {
    year: i32,
    month: u32,
}

impl Month {
    /// The month of a year, from 1, January, to 12; none outside the years 1 to 9999 or for a
    /// month that is not one.
    pub fn of_the_year(year: i32, month: u32) -> Option<Self> {
        ((FIRST_YEAR..=LAST_YEAR).contains(&year) && (1..=MONTHS_IN_A_YEAR).contains(&month))
            .then_some(Self { year, month })
    }

    /// The month of a day.
    pub fn of(day: &CalendarDay) -> Self {
        Self {
            year: day.year(),
            month: day.month(),
        }
    }

    pub fn year(&self) -> i32 {
        self.year
    }

    /// From 1, January, to 12.
    pub fn month(&self) -> u32 {
        self.month
    }

    /// Its first day.
    pub fn first_day(&self) -> CalendarDay {
        CalendarDay::parse(&format!("{self}-01"))
            .unwrap_or_else(|_| panic!("the first day of {self} is a day of the calendar"))
    }

    /// Its last day: the day before the first of the next month, 31 December for December.
    pub fn last_day(&self) -> CalendarDay {
        if self.month == MONTHS_IN_A_YEAR {
            return CalendarDay::parse(&format!("{:04}-12-31", self.year))
                .unwrap_or_else(|_| panic!("31 December {} is a day of the calendar", self.year));
        }
        let next = Self {
            year: self.year,
            month: self.month + 1,
        };
        next.first_day().previous()
    }

    /// The month so many months before this one, this one for none; none before the year 1.
    pub fn before(&self, months: u32) -> Option<Self> {
        self.first_day()
            .first_day_of_the_month_before(months)
            .map(|first| Self::of(&first))
    }

    /// The sign of this month minus the other: negative when this one is the earlier.
    pub fn compare(&self, other: &Self) -> Sign {
        (self.year, self.month)
            .cmp(&(other.year, other.month))
            .into()
    }
}

/// The month as it travels: `2026-11`.
impl fmt::Display for Month {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}", self.year, self.month)
    }
}

/// How long the period of the spending is, ending with the month chosen: that month, the three
/// months that end with it, or the twelve.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpendingPeriod {
    /// `month`: the month chosen.
    Month,
    /// `three_months`: the month chosen and the two before it.
    ThreeMonths,
    /// `twelve_months`: the month chosen and the eleven before it.
    TwelveMonths,
}

impl SpendingPeriod {
    /// The word of the period as it travels.
    pub fn word(self) -> &'static str {
        match self {
            Self::Month => "month",
            Self::ThreeMonths => "three_months",
            Self::TwelveMonths => "twelve_months",
        }
    }

    /// How many months it holds.
    pub fn months(self) -> u32 {
        match self {
            Self::Month => 1,
            Self::ThreeMonths => 3,
            Self::TwelveMonths => MONTHS_IN_A_YEAR,
        }
    }

    /// The months of the period that ends with a month, the latest first: none of them before the
    /// year 1.
    pub fn months_ending_with(self, month: Month) -> Vec<Month> {
        (0..self.months())
            .map_while(|before| month.before(before))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(text: &str) -> CalendarDay {
        CalendarDay::parse(text).unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }

    fn month(year: i32, month: u32) -> Month {
        Month::of_the_year(year, month).unwrap_or_else(|| panic!("{year}-{month} is a month"))
    }

    #[test]
    fn a_month_has_its_first_and_its_last_day_february_of_a_leap_year_and_december_among_them() {
        let november = Month::of(&day("2026-11-17"));
        assert_eq!(november.to_string(), "2026-11");
        assert_eq!(november.first_day(), day("2026-11-01"));
        assert_eq!(november.last_day(), day("2026-11-30"));
        assert_eq!(month(2028, 2).last_day(), day("2028-02-29"));
        assert_eq!(month(2026, 12).last_day(), day("2026-12-31"));
    }

    #[test]
    fn a_month_is_a_month_of_the_years_1_to_9999() {
        assert_eq!(Month::of_the_year(2026, 0), None);
        assert_eq!(Month::of_the_year(2026, 13), None);
        assert_eq!(Month::of_the_year(0, 1), None);
        assert_eq!(Month::of_the_year(10_000, 1), None);
        assert_eq!(month(1, 1).before(1), None);
    }

    #[test]
    fn the_months_of_a_period_end_with_the_month_the_latest_first() {
        let november = month(2026, 11);
        assert_eq!(
            SpendingPeriod::Month.months_ending_with(november),
            [november]
        );
        assert_eq!(
            SpendingPeriod::ThreeMonths.months_ending_with(november),
            [november, month(2026, 10), month(2026, 9)]
        );
        let twelve = SpendingPeriod::TwelveMonths.months_ending_with(month(2026, 2));
        assert_eq!(twelve.len(), 12);
        assert_eq!(twelve.last(), Some(&month(2025, 3)));
        assert_eq!(
            month(2026, 1).compare(&month(2025, 12)),
            Sign::Positive,
            "January follows December"
        );
    }
}
