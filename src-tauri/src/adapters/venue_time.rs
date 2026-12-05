//! The time at the venue: an instant read in the time zone of the venue, which the database keeps
//! and which is read again before each operation, so that the application, the journeys' shell
//! and the MCP server read the zone the venue has now, whichever of them changed it, without a
//! restart (CPT-12.5); and the time zone of the system, which the venue is made in.

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, PoisonError, RwLock};

use chrono::{DateTime, Utc};
use comptoir_kernel::{CalendarDay, Clock, StationTime, TimeAtTheStation, TimeZone};
use comptoir_profitability::VenueReading;
use comptoir_sqlite::{Database, SqliteReadUnit};

/// The variable of the environment that names the time zone of the process, which the system's
/// own zone gives way to, as chrono's `Local` reads it.
const TIME_ZONE_VARIABLE: &str = "TZ";

/// The zone the venue is made in when the system names none the tz database knows.
const WHEN_THE_SYSTEM_NAMES_NONE: &str = "UTC";

/// The time zone of the system: the one `TZ` names when it names a zone the tz database knows
/// (`Europe/Paris`, `:Europe/Paris`, or a path ending in `zoneinfo/Europe/Paris`), else the zone
/// the system is set to, as `iana-time-zone` reads it, else UTC. Read only to make the venue, and
/// for the time at the venue of a database that has none yet.
pub fn system_time_zone() -> TimeZone {
    let named = std::env::var(TIME_ZONE_VARIABLE).ok().and_then(|tz| {
        let name = tz.trim_start_matches(':');
        let name = name.rsplit_once("zoneinfo/").map_or(name, |(_, name)| name);
        TimeZone::parse(name).ok()
    });
    named
        .or_else(|| {
            iana_time_zone::get_timezone()
                .ok()
                .and_then(|name| TimeZone::parse(&name).ok())
        })
        .or_else(|| TimeZone::parse(WHEN_THE_SYSTEM_NAMES_NONE).ok())
        .expect("the tz database knows UTC")
}

/// The time at the venue of a database, at the instant its clock reads: the venue's time zone,
/// read when it is made and again at each `read_again`, which the shells ask before each
/// operation (`Purchasing::ports`, `Journal::ports`). A database that has no venue yet, as one the
/// MCP server reads before the application first opened it after an update, is read in the time
/// zone of the system. A reading that fails keeps the zone read last: the operation that follows
/// reads the database too, and says its failure.
pub struct VenueTime {
    clock: Arc<dyn Clock>,
    venue: SqliteReadUnit,
    zone: RwLock<TimeZone>,
}

impl VenueTime {
    /// The time at the venue of `database`, its zone read now.
    pub async fn of(database: &Database, clock: Arc<dyn Clock>) -> Self {
        let time = Self::reading(database, clock);
        time.read_the_zone().await;
        time
    }

    /// The time at the venue of `database`, its zone read at the first `read_again`, the time zone
    /// of the system until then: for a shell that reads it again before any operation.
    pub fn reading(database: &Database, clock: Arc<dyn Clock>) -> Self {
        Self {
            clock,
            venue: SqliteReadUnit::new(database.pool().clone()),
            zone: RwLock::new(system_time_zone()),
        }
    }

    async fn read_the_zone(&self) {
        if let Ok(Some(venue)) = self.venue.find_venue().await {
            *self.zone.write().unwrap_or_else(PoisonError::into_inner) = venue.time_zone().clone();
        }
    }

    fn zone(&self) -> TimeZone {
        self.zone
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl StationTime for VenueTime {
    fn at_the_station(&self, instant: DateTime<Utc>) -> TimeAtTheStation {
        self.zone().at(instant)
    }

    fn today(&self) -> CalendarDay {
        self.at_the_station(self.clock.now()).day
    }

    fn read_again(&self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        Box::pin(self.read_the_zone())
    }
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::*;

    /// The variable that tells a test run in a child process that it is that child.
    const CHILD: &str = "COMPTOIR_SYSTEM_TIME_ZONE_CHILD";

    /// What the test named says when it runs in a child process of this test binary, with `TZ`
    /// set to `tz`: `1 passed` or `1 failed`, with its output. The zone of the process that runs
    /// the other tests is never changed.
    fn in_a_child_process_with(tz: &str, test: &str) -> (bool, String) {
        let binary = std::env::current_exe().expect("the test binary");
        let output = Command::new(binary)
            .args([
                test,
                "--exact",
                "--ignored",
                "--nocapture",
                "--test-threads=1",
            ])
            .env(TIME_ZONE_VARIABLE, tz)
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
            "{test} did not run with TZ={tz}:\n{said}"
        );
        (passed, said)
    }

    /// The system's zone is the one `TZ` names, in each of the ways it names it, and the child
    /// that expects Paris fails in Montreal: the zone read is the one the process is given,
    /// whatever the zone of the machine that runs the tests.
    #[test]
    fn the_system_s_zone_is_the_one_tz_names() {
        let test = "adapters::venue_time::tests::in_paris";
        for tz in [
            "Europe/Paris",
            ":Europe/Paris",
            "/usr/share/zoneinfo/Europe/Paris",
        ] {
            let (passed, said) = in_a_child_process_with(tz, test);
            assert!(passed, "TZ={tz}:\n{said}");
        }
        let (passed_elsewhere, _) = in_a_child_process_with("America/Montreal", test);
        assert!(
            !passed_elsewhere,
            "the child passes in Montreal too: it does not read the zone it is given"
        );
    }

    #[test]
    #[ignore = "run in a child process, with TZ set, by the test above"]
    fn in_paris() {
        // Run without its zone, by `--include-ignored`, it has nothing to read.
        if std::env::var_os(CHILD).is_none() {
            return;
        }
        assert_eq!(system_time_zone().name(), "Europe/Paris");
    }
}
