//! The time of a tool that never ships: the system's, or that of a day it is started with, taken at
//! noon at the venue, so that the journeys' shell reads a known today whatever the day they run,
//! and the loading of the example data writes the set at its own today (`example_data`).

use std::sync::Arc;

use chrono::{DateTime, NaiveDate, NaiveDateTime, NaiveTime, TimeDelta, Utc};
use comptoir_kernel::{CalendarDay, Clock, StationTime};
use comptoir_sqlite::Database;

use crate::adapters::VenueTime;

/// A day the venue's calendar has no noon of: a day its time zone skipped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DayWithoutNoon(pub CalendarDay);

impl std::fmt::Display for DayWithoutNoon {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let day = self.0;
        write!(
            f,
            "{:04}-{:02}-{:02} has no noon in the time zone of the venue",
            day.year(),
            day.month(),
            day.day()
        )
    }
}

impl std::error::Error for DayWithoutNoon {}

/// The clock and the time at the venue the shell's operations are given.
pub struct ShellTime {
    pub clock: Arc<dyn Clock>,
    pub station_time: Arc<dyn StationTime>,
}

impl ShellTime {
    /// Without a day, `clock` and the time at the venue of `database` read from it. Given a day, a
    /// clock that starts at noon of that day at the venue, in the zone the venue has as the shell
    /// starts, and runs on as `clock` runs, and the time at the venue read from that clock: the
    /// clock's day and today at the venue both answer that day, for twelve hours.
    pub async fn starting<C: Clock + Clone + 'static>(
        day: Option<CalendarDay>,
        clock: C,
        database: &Database,
    ) -> Result<Self, DayWithoutNoon> {
        let Some(day) = day else {
            let clock: Arc<dyn Clock> = Arc::new(clock);
            let station_time = VenueTime::of(database, Arc::clone(&clock)).await;
            return Ok(Self {
                clock,
                station_time: Arc::new(station_time),
            });
        };
        let at_the_venue = VenueTime::of(database, Arc::new(clock.clone())).await;
        let noon = noon_at_the_station(day, &at_the_venue)?;
        let shifted: Arc<dyn Clock> = Arc::new(Shifted {
            offset: noon - clock.now(),
            clock,
        });
        let station_time = VenueTime::of(database, Arc::clone(&shifted)).await;
        Ok(Self {
            clock: shifted,
            station_time: Arc::new(station_time),
        })
    }
}

/// A clock `offset` after another.
#[derive(Clone)]
struct Shifted<C> {
    clock: C,
    offset: TimeDelta,
}

impl<C: Clock> Clock for Shifted<C> {
    fn now(&self) -> DateTime<Utc> {
        self.clock.now() + self.offset
    }
}

/// The instant it is noon of `day` at the venue, found through the venue's own reading of an
/// instant, so that no other code reads its time zone. Noon in UTC read at the
/// station tells how far the station is ahead of UTC; a second reading, at the instant that first
/// offset gives, takes the offset of that instant, so a zone whose offset changes between noon in
/// UTC and its own noon still finds it. Refused when the station's calendar has no such noon.
fn noon_at_the_station(
    day: CalendarDay,
    station: &impl StationTime,
) -> Result<DateTime<Utc>, DayWithoutNoon> {
    let without_noon = DayWithoutNoon(day);
    let noon = NaiveDate::from_ymd_opt(day.year(), day.month(), day.day())
        .and_then(|date| Some(date.and_time(NaiveTime::from_hms_opt(12, 0, 0)?)))
        .ok_or(without_noon)?;
    let mut instant = noon.and_utc();
    for _ in 0..2 {
        let ahead =
            read_at_the_station(station, instant).ok_or(without_noon)? - instant.naive_utc();
        instant = noon.and_utc() - ahead;
    }
    (read_at_the_station(station, instant) == Some(noon))
        .then_some(instant)
        .ok_or(without_noon)
}

/// The date and the time an instant is at the station.
fn read_at_the_station(
    station: &impl StationTime,
    instant: DateTime<Utc>,
) -> Option<NaiveDateTime> {
    let read = station.at_the_station(instant);
    Some(NaiveDateTime::new(
        NaiveDate::from_ymd_opt(read.day.year(), read.day.month(), read.day.day())?,
        read.time,
    ))
}

#[cfg(test)]
mod tests {
    use chrono::FixedOffset;
    use comptoir_kernel::TimeAtTheStation;

    use super::*;

    fn day(text: &str) -> CalendarDay {
        CalendarDay::parse(text).unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }

    fn instant(text: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(text)
            .unwrap_or_else(|e| panic!("{text}: {e}"))
            .to_utc()
    }

    /// An example of a station whose zone is `before` hours ahead of UTC until `change`, and
    /// `after` hours from then on. Today is never asked here.
    struct Zone {
        before: i32,
        change: DateTime<Utc>,
        after: i32,
    }

    impl Zone {
        fn fixed(hours: i32) -> Self {
            Self {
                before: hours,
                change: DateTime::<Utc>::MAX_UTC,
                after: hours,
            }
        }
    }

    impl StationTime for Zone {
        fn at_the_station(&self, instant: DateTime<Utc>) -> TimeAtTheStation {
            let hours = if instant < self.change {
                self.before
            } else {
                self.after
            };
            let offset = FixedOffset::east_opt(hours * 3600).expect("an offset");
            TimeAtTheStation::of(instant.with_timezone(&offset).naive_local())
        }

        fn today(&self) -> CalendarDay {
            unreachable!("the noon of a day never asks today")
        }
    }

    #[test]
    fn noon_in_a_zone_far_ahead_of_utc_is_the_evening_before_in_utc() {
        assert_eq!(
            noon_at_the_station(day("2027-03-28"), &Zone::fixed(14)),
            Ok(instant("2027-03-27T22:00:00Z"))
        );
    }

    #[test]
    fn noon_in_a_zone_far_behind_utc_is_the_night_after_in_utc() {
        assert_eq!(
            noon_at_the_station(day("2027-03-28"), &Zone::fixed(-11)),
            Ok(instant("2027-03-28T23:00:00Z"))
        );
    }

    #[test]
    fn noon_in_a_zone_whose_offset_changes_between_noon_in_utc_and_its_own_noon() {
        // An example: 12 hours ahead until 06:00 in UTC, 13 from then on. Noon in UTC reads 13
        // hours ahead, the noon of the station is under the 12 hours before the change.
        let zone = Zone {
            before: 12,
            change: instant("2027-03-28T06:00:00Z"),
            after: 13,
        };

        assert_eq!(
            noon_at_the_station(day("2027-03-28"), &zone),
            Ok(instant("2027-03-28T00:00:00Z"))
        );
    }

    #[test]
    fn a_day_the_zone_skips_has_no_noon() {
        // An example of a zone that moves from 10 hours behind UTC to 14 ahead at the start of a
        // day, which its calendar then never has.
        let zone = Zone {
            before: -10,
            change: instant("2027-05-10T10:00:00Z"),
            after: 14,
        };

        assert_eq!(
            noon_at_the_station(day("2027-05-10"), &zone),
            Err(DayWithoutNoon(day("2027-05-10")))
        );
        assert_eq!(
            noon_at_the_station(day("2027-05-11"), &zone),
            Ok(instant("2027-05-10T22:00:00Z"))
        );
    }
}
