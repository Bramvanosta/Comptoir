use std::future::Future;
use std::pin::Pin;

use chrono::{DateTime, NaiveDateTime, NaiveTime, Utc};

use crate::calendar_day::CalendarDay;

/// An instant as it is read at the station: the day it is there, and the time on its clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TimeAtTheStation {
    pub day: CalendarDay,
    pub time: NaiveTime,
}

impl TimeAtTheStation {
    /// The day and the time a date and a time of the station's calendar give, such as an adapter
    /// reads them from an instant in the time zone of the station.
    pub fn of(local: NaiveDateTime) -> Self {
        Self {
            day: CalendarDay::of_date(local.date()),
            time: local.time(),
        }
    }
}

/// What tells the time at the venue: an instant to its day and its time there, and today there,
/// in the time zone of the venue (CPT-12.5). A use case that reads today, or the day of an
/// instant, is given this port; a test fixes it.
pub trait StationTime: Send + Sync {
    /// The day and the time an instant is at the venue.
    fn at_the_station(&self, instant: DateTime<Utc>) -> TimeAtTheStation;

    /// The day it is now at the venue: today, as a purchase price and its date understand it.
    fn today(&self) -> CalendarDay;

    /// Reads again what the time at the venue depends on and may change while a shell runs, the
    /// time zone of the venue, which another process may have changed: a shell asks it before
    /// each operation, so that the operation reads the venue as it is then. A time that cannot
    /// change reads nothing, which is what is given.
    fn read_again(&self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        Box::pin(std::future::ready(()))
    }
}
