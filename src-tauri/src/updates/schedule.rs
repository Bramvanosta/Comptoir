//! When the check of the feed runs: at the start of the application, at most once a day by the
//! time at the station, never in a development build.

use std::path::{Path, PathBuf};

use comptoir_kernel::{CalendarDay, StationTime};
use semver::Version;

use super::{Update, UpdateRefusal, Updater, check_for_update};
use crate::startup::Build;

/// The day the feed last answered.
pub trait CheckDays: Send + Sync {
    /// The day the feed last answered, `None` when it never did or that day cannot be read.
    fn last(&self) -> Option<CalendarDay>;

    /// The feed answered on `day`.
    fn record(&self, day: CalendarDay);
}

/// What the start of the application does about updates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AtStart {
    /// A development build reads no feed: it is no bundle an update could replace.
    Off,
    /// The feed already answered today.
    CheckedToday,
    /// The feed answered with no update.
    UpToDate,
    /// The feed answered with an update, which the dialog offers.
    Offer(Update),
    /// The feed could not be read; the next start asks it again.
    FeedUnreadable(String),
}

/// The check at the start of the application at the version `running`. The feed is read when it
/// has not answered yet today, at the station, and the day is recorded once it answered, an update
/// or none: a person who answered "Plus tard" is asked again the next day, a feed out of reach at
/// the next start.
pub async fn check_at_start(
    build: Build,
    station_time: &impl StationTime,
    days: &impl CheckDays,
    updater: &impl Updater,
    running: &Version,
) -> AtStart {
    if build == Build::Development {
        return AtStart::Off;
    }
    let today = station_time.today();
    if days.last() == Some(today) {
        return AtStart::CheckedToday;
    }
    match check_for_update(updater, running).await {
        Ok(update) => {
            days.record(today);
            AtStart::Offer(update)
        }
        Err(UpdateRefusal::NoUpdate) => {
            days.record(today);
            AtStart::UpToDate
        }
        Err(refusal) => AtStart::FeedUnreadable(refusal.detail()),
    }
}

/// The name of the file, in the folder of the data, that keeps the day the feed last answered.
pub const LAST_CHECK_FILE: &str = "last-update-check";

/// The day the feed last answered, kept as `2026-12-03` (an example) in [`LAST_CHECK_FILE`] of the
/// folder of the data, beside the database and outside it: no migration, no export, no import holds
/// it. A file that cannot be read or written only makes the feed read again.
pub struct CheckDayFile {
    path: PathBuf,
}

impl CheckDayFile {
    /// The file in the folder of the data.
    pub fn in_folder(folder: &Path) -> Self {
        Self {
            path: folder.join(LAST_CHECK_FILE),
        }
    }
}

impl CheckDays for CheckDayFile {
    fn last(&self) -> Option<CalendarDay> {
        let text = std::fs::read_to_string(&self.path).ok()?;
        CalendarDay::parse(text.trim()).ok()
    }

    fn record(&self, day: CalendarDay) {
        if let Err(e) = std::fs::write(&self.path, format!("{day}\n")) {
            eprintln!(
                "The day of the update check could not be written to {}: {e}",
                self.path.display()
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(text: &str) -> CalendarDay {
        CalendarDay::parse(text).unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }

    #[test]
    fn the_file_keeps_the_day_the_feed_answered() {
        let folder = tempfile::tempdir().unwrap();
        let days = CheckDayFile::in_folder(folder.path());
        assert_eq!(days.last(), None);
        days.record(day("2026-12-03"));
        assert_eq!(days.last(), Some(day("2026-12-03")));
        assert_eq!(
            std::fs::read_to_string(folder.path().join(LAST_CHECK_FILE)).unwrap(),
            "2026-12-03\n"
        );
        days.record(day("2026-12-04"));
        assert_eq!(days.last(), Some(day("2026-12-04")));
    }

    #[test]
    fn a_file_that_holds_no_day_reads_as_no_check() {
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(folder.path().join(LAST_CHECK_FILE), "an example of no day").unwrap();
        assert_eq!(CheckDayFile::in_folder(folder.path()).last(), None);
    }

    #[test]
    fn a_folder_that_cannot_be_written_leaves_no_day() {
        let folder = tempfile::tempdir().unwrap();
        let days = CheckDayFile::in_folder(&folder.path().join("missing"));
        days.record(day("2026-12-03"));
        assert_eq!(days.last(), None);
    }
}
