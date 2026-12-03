use chrono::{DateTime, Local, Utc};
use comptoir_kernel::{CalendarDay, Clock, StationTime, TimeAtTheStation};

/// The time at the station in the time zone of its system, as chrono's `Local` reads it (the
/// variable `TZ`, else the zone the system is set to), at the instant the clock it is given reads.
/// Until the venue has its own time zone (CPT-12.5), the day of the venue is this day.
pub struct SystemStationTime<C> {
    clock: C,
}

impl<C: Clock> SystemStationTime<C> {
    pub fn new(clock: C) -> Self {
        Self { clock }
    }
}

impl<C: Clock> StationTime for SystemStationTime<C> {
    fn at_the_station(&self, instant: DateTime<Utc>) -> TimeAtTheStation {
        TimeAtTheStation::of(instant.with_timezone(&Local).naive_local())
    }

    fn today(&self) -> CalendarDay {
        self.at_the_station(self.clock.now()).day
    }
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use chrono::NaiveTime;
    use comptoir_kernel::Clock;

    use super::*;

    /// The variable that tells a test run in a child process that it is that child.
    const CHILD: &str = "COMPTOIR_STATION_TIME_CHILD";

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

    /// A clock that reads one instant.
    struct At(DateTime<Utc>);

    impl Clock for At {
        fn now(&self) -> DateTime<Utc> {
            self.0
        }
    }

    /// What the test named says when it runs in a child process of this test binary, with `TZ`
    /// set to the zone: `1 passed` or `1 failed`, with its output. The zone of the process that
    /// runs the other tests is never changed.
    fn in_a_child_process_in(zone: &str, test: &str) -> (bool, String) {
        let binary = std::env::current_exe().expect("the test binary");
        let output = Command::new(binary)
            .args([
                test,
                "--exact",
                "--ignored",
                "--nocapture",
                "--test-threads=1",
            ])
            .env("TZ", zone)
            .env(CHILD, "1")
            .output()
            .expect("the child process");
        let said = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let passed = output.status.success() && said.contains("1 passed");
        assert!(
            passed || said.contains("1 failed"),
            "{test} did not run in {zone}:\n{said}"
        );
        (passed, said)
    }

    /// The test named passes in a child process set to the zone, and fails in one set to the
    /// other: the zone the child reads is the one it is given, whatever the zone of the machine
    /// that runs the tests, Paris included.
    fn passes_in_its_zone_alone(zone: &str, other_zone: &str, test: &str) {
        let (passed, said) = in_a_child_process_in(zone, test);
        assert!(passed, "{test} in {zone}:\n{said}");
        let (passed_elsewhere, _) = in_a_child_process_in(other_zone, test);
        assert!(
            !passed_elsewhere,
            "{test} passes in {other_zone} too: the child does not read the zone it is given"
        );
    }

    /// AC4, and the cases of `calendar-day.test.ts` (removed in CPT-05.9) that read the day in the
    /// zone of the venue: the system set to Paris, which is not UTC, one hour ahead in winter and
    /// two in summer. The summer hour starts there on 29 March 2026, so the midnight before it is
    /// at 23:00 in UTC, the one after at 22:00. The same child set to Toronto fails.
    #[test]
    fn reads_the_day_and_the_time_of_an_instant_in_the_time_zone_of_the_system_each_side_of_its_midnight()
     {
        passes_in_its_zone_alone(
            "Europe/Paris",
            "America/Toronto",
            "adapters::station_time::tests::in_paris",
        );
    }

    /// A zone behind UTC: 23:30 on 31 December in Toronto is 1 January in UTC. The same child set
    /// to Paris fails.
    #[test]
    fn reads_the_day_in_a_zone_behind_utc() {
        passes_in_its_zone_alone(
            "America/Toronto",
            "Europe/Paris",
            "adapters::station_time::tests::in_toronto",
        );
    }

    #[test]
    #[ignore = "run in a child process, with TZ set, by the tests above"]
    fn in_paris() {
        // Run without its zone, by `--include-ignored`, it has nothing to read.
        if std::env::var_os(CHILD).is_none() {
            return;
        }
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
            let first = last + chrono::TimeDelta::milliseconds(1);
            let station = SystemStationTime::new(At(last));

            assert_eq!(
                station.at_the_station(last),
                TimeAtTheStation {
                    day: day(before),
                    time: at(23, 59, 59, 999),
                },
                "{when}"
            );
            assert_eq!(
                station.at_the_station(first),
                TimeAtTheStation {
                    day: day(after),
                    time: at(0, 0, 0, 0),
                },
                "{when}"
            );
            assert_eq!(station.today(), day(before), "{when}");
            assert_eq!(
                SystemStationTime::new(At(first)).today(),
                day(after),
                "{when}"
            );
        }
    }

    #[test]
    #[ignore = "run in a child process, with TZ set, by the tests above"]
    fn in_toronto() {
        // Run without its zone, by `--include-ignored`, it has nothing to read.
        if std::env::var_os(CHILD).is_none() {
            return;
        }
        let station = SystemStationTime::new(At(instant("2026-01-01T04:30:00Z")));

        assert_eq!(
            station.at_the_station(instant("2026-01-01T04:30:00Z")),
            TimeAtTheStation {
                day: day("2025-12-31"),
                time: at(23, 30, 0, 0),
            }
        );
        assert_eq!(station.today(), day("2025-12-31"));
    }
}
