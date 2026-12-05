use std::fmt;

use chrono::{DateTime, TimeDelta, Utc};

use crate::ratio::Refusal;
use crate::station_time::TimeAtTheStation;

/// A time zone of the tz database, by its IANA name (`Europe/Paris`, an example): what tells the
/// day and the time an instant is at a place. The database is the one the kernel is built with
/// (jiff's bundled copy), never the machine's, so an instant reads the same on every station.
/// Reading an instant in a zone reads no clock. Never changed.
#[derive(Clone)]
pub struct TimeZone {
    name: String,
    zone: jiff::tz::TimeZone,
}

/// The regions the tz database names the zone of a place under.
const REGIONS: [&str; 10] = [
    "Africa",
    "America",
    "Antarctica",
    "Arctic",
    "Asia",
    "Atlantic",
    "Australia",
    "Europe",
    "Indian",
    "Pacific",
];

/// The zone of no place, which a venue may choose.
const UTC: &str = "UTC";

/// Why a text is refused as a time zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TimeZoneOutcome {
    /// `invalid_time_zone`: the text is not the IANA name of a zone the tz database knows.
    InvalidTimeZone,
}

impl TimeZone {
    /// The zone a text names: an IANA name the tz database knows, `Europe/Paris` or `UTC`, its
    /// letters in any case, kept as the database writes it. A rule of POSIX (`CET-1CEST`), an
    /// offset (`CET+1`, `+01:00`) and a name the database does not know (`Europe/Pariss`) are
    /// refused, with a message that repeats nothing of the text. Never panics.
    pub fn parse(text: &str) -> Result<Self, Refusal<TimeZoneOutcome>> {
        let refused = || {
            Refusal::new(
                TimeZoneOutcome::InvalidTimeZone,
                "a time zone is the IANA name of a zone the tz database knows, such as \
                 Europe/Paris"
                    .to_string(),
            )
        };
        let zone = jiff::tz::db().get(text).map_err(|_| refused())?;
        let name = zone.iana_name().ok_or_else(refused)?.to_string();
        Ok(Self { name, zone })
    }

    /// The zones a venue chooses among, in the order of their names: those of a place the tz
    /// database names by its region (`Europe/Paris`, `America/Montreal`), and `UTC`. The names of
    /// a country, a rule or an offset (`US/Eastern`, `CET`, `Etc/GMT+1`), which the database keeps
    /// for older systems, are left out; each is still read by `parse`.
    pub fn of_every_place() -> Vec<Self> {
        let mut names: Vec<String> = jiff::tz::db()
            .available()
            .map(|name| name.as_str().to_string())
            .filter(|name| {
                name == UTC
                    || name
                        .split_once('/')
                        .is_some_and(|(region, _)| REGIONS.contains(&region))
            })
            .collect();
        names.sort();
        names.dedup();
        names
            .iter()
            .filter_map(|name| Self::parse(name).ok())
            .collect()
    }

    /// The IANA name of the zone, as the tz database writes it.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The day and the time an instant is in the zone, under the offset the zone has at that
    /// instant, its summer time included.
    pub fn at(&self, instant: DateTime<Utc>) -> TimeAtTheStation {
        let utc = instant.naive_utc();
        let local = utc
            .checked_add_signed(TimeDelta::seconds(self.seconds_ahead_of_utc(instant)))
            .unwrap_or(utc);
        TimeAtTheStation::of(local)
    }

    /// How many seconds the zone is ahead of UTC at an instant: its offset then. An instant beyond
    /// the years the database covers takes the offset of the nearest it covers.
    fn seconds_ahead_of_utc(&self, instant: DateTime<Utc>) -> i64 {
        let second = instant.timestamp().clamp(
            jiff::Timestamp::MIN.as_second(),
            jiff::Timestamp::MAX.as_second(),
        );
        let timestamp = jiff::Timestamp::from_second(second).unwrap_or(jiff::Timestamp::UNIX_EPOCH);
        i64::from(self.zone.to_offset(timestamp).seconds())
    }
}

/// Two zones are equal when they have the same name.
impl PartialEq for TimeZone {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl Eq for TimeZone {}

impl fmt::Debug for TimeZone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("TimeZone").field(&self.name).finish()
    }
}
