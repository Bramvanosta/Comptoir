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

/// What tells the time at the station: an instant to its day and its time there, and today
/// there. Until the venue is an object of its own, with its time zone, the day of the venue is
/// the day at the station, in the time zone of its system: a use case that reads today, or the day
/// of an instant, is given this port, so that the venue replaces only its adapter. A test fixes it.
pub trait StationTime: Send + Sync {
    /// The day and the time an instant is at the station.
    fn at_the_station(&self, instant: DateTime<Utc>) -> TimeAtTheStation;

    /// The day it is now at the station: today, as a purchase price and its date understand it.
    fn today(&self) -> CalendarDay;
}
