//! For tests only (feature `test-support`): the time at the station a test fixes.

use std::sync::Mutex;

use chrono::{DateTime, FixedOffset, Utc};

use crate::calendar_day::CalendarDay;
use crate::station_time::{StationTime, TimeAtTheStation};

/// The time at a station whose zone is a whole number of hours ahead of UTC, at an instant a test
/// sets: the example venue in Paris is one hour ahead in winter, `FixedStationTime::at(now, 1)`. A
/// test moves the instant with `set`, so that it reads the same use case before and after midnight
/// there, with no write between.
pub struct FixedStationTime {
    now: Mutex<DateTime<Utc>>,
    offset: FixedOffset,
}

impl FixedStationTime {
    /// The station at `now`, `hours_ahead_of_utc` hours ahead of UTC, from -23 to 23.
    pub fn at(now: DateTime<Utc>, hours_ahead_of_utc: i32) -> Self {
        let offset = FixedOffset::east_opt(hours_ahead_of_utc * 3600)
            .unwrap_or_else(|| panic!("{hours_ahead_of_utc} hours is no offset from UTC"));
        Self {
            now: Mutex::new(now),
            offset,
        }
    }

    /// The station now at another instant.
    pub fn set(&self, now: DateTime<Utc>) {
        *self.now.lock().unwrap_or_else(|e| e.into_inner()) = now;
    }
}

impl StationTime for FixedStationTime {
    fn at_the_station(&self, instant: DateTime<Utc>) -> TimeAtTheStation {
        TimeAtTheStation::of(instant.with_timezone(&self.offset).naive_local())
    }

    fn today(&self) -> CalendarDay {
        let now = *self.now.lock().unwrap_or_else(|e| e.into_inner());
        self.at_the_station(now).day
    }
}
