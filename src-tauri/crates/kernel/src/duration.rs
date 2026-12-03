use crate::ratio::Refusal;

const MINUTES_IN_A_DAY: u32 = 24 * 60;
const MOST_DAYS: u32 = 30;

/// The longest time a person types, in minutes: 30 days, 43 200 minutes, so that a resting time of
/// several days (a maturing, for one) fits, and a figure typed in seconds by mistake does not.
pub const MAXIMUM_DURATION_MINUTES: u32 = MOST_DAYS * MINUTES_IN_A_DAY;

/// A length of time in whole minutes, exact, the unit a person types and reads (25 min, 2 h). A
/// duration typed is above zero and at most 30 days; a sum of durations, such as the total of the
/// working times of a recipe, may be zero and has no upper bound. Never changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Duration {
    minutes: u64,
}

/// Why a number of minutes is refused as a duration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DurationOutcome {
    /// `invalid_duration`: the number is not one a person types.
    InvalidDuration,
}

impl Duration {
    /// No time at all: what a sum of no duration is.
    pub const ZERO: Self = Self { minutes: 0 };

    /// The duration of a number of minutes a person typed: a whole number from 1 to 43 200 (30
    /// days). A number that is not whole is refused where the interface's number is decoded, since
    /// no figure of the kernel goes through a floating-point type. Its caller says how the time is
    /// called in a refusal, such as `the working time of a step`: the refusal starts with it. Never
    /// panics.
    pub fn of_minutes(
        minutes: i64,
        said_of_the_time: &str,
    ) -> Result<Self, Refusal<DurationOutcome>> {
        let Some(minutes) = u64::try_from(minutes)
            .ok()
            .filter(|minutes| (1..=u64::from(MAXIMUM_DURATION_MINUTES)).contains(minutes))
        else {
            return Err(Refusal::new(
                DurationOutcome::InvalidDuration,
                format!(
                    "{said_of_the_time} is a whole number of minutes from 1 to {MAXIMUM_DURATION_MINUTES} ({MOST_DAYS} days), such as 25"
                ),
            ));
        };
        Ok(Self { minutes })
    }

    /// The duration in minutes, a whole number.
    pub fn minutes(&self) -> u64 {
        self.minutes
    }

    /// This duration and the other, exact and without an upper bound a sum of durations reaches.
    #[must_use]
    pub fn plus(&self, other: Self) -> Self {
        Self {
            minutes: self.minutes + other.minutes,
        }
    }
}
