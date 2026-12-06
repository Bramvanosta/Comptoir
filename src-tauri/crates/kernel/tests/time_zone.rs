//! A time zone of the tz database: its IANA name read and refused (CPT-12.5 AC2 and AC3), and the
//! day and the time an instant is in it, either side of its midnights and of its changes of hour
//! (AC4, and the cases the system's zone was tested on until CPT-12.5). Examples of fictional
//! venues.

use chrono::{DateTime, NaiveTime, TimeDelta, Utc};
use comptoir_kernel::{CalendarDay, TimeAtTheStation, TimeZone, TimeZoneOutcome};

const SAID_OF_AN_INVALID_TIME_ZONE: &str =
    "a time zone is the IANA name of a zone the tz database knows, such as Europe/Paris";

fn zone(name: &str) -> TimeZone {
    TimeZone::parse(name).unwrap_or_else(|refusal| panic!("{name}: {}", refusal.message))
}

fn instant(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .unwrap_or_else(|e| panic!("{text}: {e}"))
        .to_utc()
}

fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

fn at(hour: u32, minute: u32, second: u32, milli: u32) -> NaiveTime {
    NaiveTime::from_hms_milli_opt(hour, minute, second, milli).expect("a time of the day")
}

/// AC2 and AC3: an IANA name the tz database knows is a zone, kept as the database writes it.
#[test]
fn takes_an_iana_name_the_tz_database_knows_as_the_database_writes_it() {
    for (typed, kept) in [
        ("Europe/Paris", "Europe/Paris"),
        ("America/Montreal", "America/Montreal"),
        ("Pacific/Kiritimati", "Pacific/Kiritimati"),
        ("UTC", "UTC"),
        ("europe/PARIS", "Europe/Paris"),
    ] {
        assert_eq!(zone(typed).name(), kept, "{typed}");
    }
    assert_eq!(zone("europe/paris"), zone("Europe/Paris"));
    assert_ne!(zone("America/Montreal"), zone("America/Toronto"));
}

/// AC3: a name the database does not know, an offset, a rule of POSIX or an empty text is refused,
/// and the refusal repeats nothing of it.
#[test]
fn refuses_a_name_the_tz_database_does_not_know_an_offset_or_a_rule_and_repeats_none() {
    for typed in [
        "Europe/Pariss",
        "CET+1",
        "+01:00",
        "UTC+1",
        "CET-1CEST,M3.5.0,M10.5.0/3",
        "Europe/Paris ",
        "",
        "../../etc/passwd",
    ] {
        let refusal = TimeZone::parse(typed).expect_err(typed);

        assert_eq!(refusal.outcome, TimeZoneOutcome::InvalidTimeZone, "{typed}");
        assert_eq!(refusal.message, SAID_OF_AN_INVALID_TIME_ZONE, "{typed}");
    }
}

/// AC4: 01:00 on 2 December 2026 in Paris is 19:00 on 1 December in Montreal: the same instant is
/// another day there, and 2 December starts at midnight in Montreal, six hours later.
#[test]
fn reads_one_instant_on_another_day_in_montreal_than_in_paris() {
    let one_in_the_night = instant("2026-12-02T00:00:00Z");
    let midnight_in_montreal = instant("2026-12-02T05:00:00Z");
    let paris = zone("Europe/Paris");
    let montreal = zone("America/Montreal");

    assert_eq!(
        paris.at(one_in_the_night),
        TimeAtTheStation {
            day: day("2026-12-02"),
            time: at(1, 0, 0, 0),
        }
    );
    assert_eq!(
        montreal.at(one_in_the_night),
        TimeAtTheStation {
            day: day("2026-12-01"),
            time: at(19, 0, 0, 0),
        }
    );
    assert_eq!(
        montreal
            .at(midnight_in_montreal - TimeDelta::milliseconds(1))
            .day,
        day("2026-12-01")
    );
    assert_eq!(
        montreal.at(midnight_in_montreal),
        TimeAtTheStation {
            day: day("2026-12-02"),
            time: at(0, 0, 0, 0),
        }
    );
}

/// The day and the time of an instant either side of a midnight in Paris, one hour ahead of UTC in
/// winter and two in summer. The summer hour starts there on 29 March 2026, so the midnight before
/// it is at 23:00 in UTC, the one after at 22:00.
#[test]
fn reads_the_day_and_the_time_either_side_of_a_midnight_in_paris_in_winter_and_in_summer() {
    let paris = zone("Europe/Paris");
    let rows = [
        (
            "at the turn of a year, in winter",
            "2025-12-31T22:59:59.999Z",
            "2025-12-31",
            "2026-01-01",
        ),
        (
            "before the change to the summer hour",
            "2026-03-28T22:59:59.999Z",
            "2026-03-28",
            "2026-03-29",
        ),
        (
            "after the change to the summer hour",
            "2026-03-29T21:59:59.999Z",
            "2026-03-29",
            "2026-03-30",
        ),
        (
            "before the change back to the winter hour",
            "2026-10-24T21:59:59.999Z",
            "2026-10-24",
            "2026-10-25",
        ),
        (
            "after the change back to the winter hour",
            "2026-10-25T22:59:59.999Z",
            "2026-10-25",
            "2026-10-26",
        ),
    ];
    for (when, last_instant, before, after) in rows {
        let last = instant(last_instant);
        let first = last + TimeDelta::milliseconds(1);

        assert_eq!(
            paris.at(last),
            TimeAtTheStation {
                day: day(before),
                time: at(23, 59, 59, 999),
            },
            "{when}"
        );
        assert_eq!(
            paris.at(first),
            TimeAtTheStation {
                day: day(after),
                time: at(0, 0, 0, 0),
            },
            "{when}"
        );
    }
}

/// A zone behind UTC: 23:30 on 31 December in Toronto is 1 January in UTC.
#[test]
fn reads_the_day_in_a_zone_behind_utc() {
    assert_eq!(
        zone("America/Toronto").at(instant("2026-01-01T04:30:00Z")),
        TimeAtTheStation {
            day: day("2025-12-31"),
            time: at(23, 30, 0, 0),
        }
    );
}

/// The hour the change to the summer hour skips in Paris, from 02:00 to 03:00 on 29 March 2026:
/// the instant that ends winter is read 01:59:59.999, the next 03:00.
#[test]
fn reads_the_hour_a_zone_skips_as_never_shown() {
    let paris = zone("Europe/Paris");
    let change = instant("2026-03-29T01:00:00Z");

    assert_eq!(
        paris.at(change - TimeDelta::milliseconds(1)).time,
        at(1, 59, 59, 999)
    );
    assert_eq!(paris.at(change).time, at(3, 0, 0, 0));
}

/// CPT-12.8: the zones a venue chooses among are those of a place, by region, and UTC, in the
/// order of their names, each read back as itself; those of a country, a rule or an offset are
/// left out of the list and still read.
#[test]
fn cpt_12_8_lists_the_zones_of_every_place_and_utc_in_the_order_of_their_names() {
    let zones = TimeZone::of_every_place();
    let names: Vec<&str> = zones.iter().map(TimeZone::name).collect();

    for listed in [
        "Europe/Paris",
        "America/Montreal",
        "Pacific/Kiritimati",
        "UTC",
    ] {
        assert!(names.contains(&listed), "{listed} is listed");
    }
    for left_out in ["US/Eastern", "CET", "Etc/GMT+1", "EST5EDT"] {
        assert!(!names.contains(&left_out), "{left_out} is left out");
        assert_eq!(zone(left_out).name(), left_out);
    }
    let mut sorted = names.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(names, sorted);
    for name in names {
        assert_eq!(zone(name).name(), name);
    }
}
