use comptoir_kernel::{Ratio, Sign};

use super::month::{MONTHS_IN_A_YEAR, Month};

/// The message of days open that are not a whole or half number from 0 to the days of the month.
pub const DAYS_MESSAGE: &str = "the days open of a month are a whole or half number from 0 to the days of the month, such as 22 or 22,5";

/// The last month of winter, April; summer runs from May to September.
const LAST_MONTH_OF_WINTER: u32 = 4;
/// The first month of winter again, October.
const FIRST_MONTH_OF_WINTER: u32 = 10;
const HALVES_IN_A_DAY: i64 = 2;

/// The season of a month, which sets the visitors and the participants a day (decisions.md, "The
/// forecast, redrawn from a spreadsheet", choice 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Season {
    /// `winter`: "hiver".
    Winter,
    /// `summer`: "été".
    Summer,
}

impl Season {
    /// The key of the season, as it travels and as the journal keeps it.
    pub fn key(self) -> &'static str {
        match self {
            Self::Winter => "winter",
            Self::Summer => "summer",
        }
    }

    /// The season of a key, none for a text that is not one.
    pub fn of_key(key: &str) -> Option<Self> {
        [Self::Winter, Self::Summer]
            .into_iter()
            .find(|season| season.key() == key)
    }

    /// The season a forecast started proposes for a month of the calendar: winter from October to
    /// April, summer from May to September (decisions.md, "The choices of the tickets of M4", 14).
    pub fn proposed_for(month: Month) -> Self {
        if (LAST_MONTH_OF_WINTER + 1..FIRST_MONTH_OF_WINTER).contains(&month.month()) {
            Self::Summer
        } else {
            Self::Winter
        }
    }
}

/// The days open of each month of the first year, from its first month, half days counted.
pub type DaysOfTheMonths = [Ratio; MONTHS_IN_A_YEAR];

/// The season of each month of the first year, from its first month: none for a month closed.
pub type SeasonsOfTheMonths = [Option<Season>; MONTHS_IN_A_YEAR];

/// The days a forecast started proposes open: Monday to Friday of each month of the first year
/// (decisions.md, "The choices of the tickets of M4", 14).
pub fn proposed_days(first_month: Month) -> DaysOfTheMonths {
    std::array::from_fn(|at| {
        first_month
            .after(at)
            .map_or_else(Ratio::zero, |month| month.working_days())
    })
}

/// The seasons a forecast started proposes: winter from October to April, summer from May to
/// September.
pub fn proposed_seasons(first_month: Month) -> SeasonsOfTheMonths {
    std::array::from_fn(|at| first_month.after(at).map(Season::proposed_for))
}

/// Whether days open are a whole or half number from 0 to the days of the month: 22,5 is, 22,3,
/// −1 and 29 in February 2027 are not.
pub fn are_days_of(days: &Ratio, month: Option<Month>) -> bool {
    let halves = days.times(&Ratio::from(HALVES_IN_A_DAY));
    let whole_halves = Ratio::of(halves.numerator().clone(), 1) == halves;
    let most = month.map_or_else(Ratio::zero, |month| Ratio::from(month.days()));
    whole_halves && days.sign() != Sign::Negative && days.compare(&most) != Sign::Positive
}
