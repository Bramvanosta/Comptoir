//! What the check of the feed keeps between two starts, in the folder of the data, beside the
//! database and outside it (no migration, no export, no import holds them): the last check that
//! ended, and whether the check runs on its own at start ("Rechercher automatiquement").

use std::io;
use std::path::{Path, PathBuf};

use chrono::NaiveTime;
use comptoir_kernel::{CalendarDay, TimeAtTheStation};
use semver::Version;

/// A check of the feed that ended: when, at the station, and the newest version it knew of, the
/// application's own when the feed had none newer, the update's once it was downloaded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckRecord {
    pub at: TimeAtTheStation,
    pub newest: Version,
}

/// The last check of the feed that ended.
pub trait CheckRecords: Send + Sync {
    /// The last check that ended, `None` when none did or it cannot be read.
    fn last(&self) -> Option<CheckRecord>;

    /// A check ended.
    fn record(&self, record: &CheckRecord);
}

/// The name of the file, in the folder of the data, that keeps the last check of the feed.
pub const LAST_CHECK_FILE: &str = "last-update-check";

/// The last check, kept as one line in [`LAST_CHECK_FILE`] of the folder of the data: its day, its
/// time at the station and the newest version, `2026-12-03 09:00 0.1.0` (an example). A file that
/// cannot be read or written, or that an older version wrote with its day alone, only makes the
/// feed read again.
pub struct CheckRecordFile {
    path: PathBuf,
}

impl CheckRecordFile {
    /// The file in the folder of the data.
    pub fn in_folder(folder: &Path) -> Self {
        Self {
            path: folder.join(LAST_CHECK_FILE),
        }
    }
}

impl CheckRecords for CheckRecordFile {
    fn last(&self) -> Option<CheckRecord> {
        let text = std::fs::read_to_string(&self.path).ok()?;
        let mut words = text.split_whitespace();
        let day = CalendarDay::parse(words.next()?).ok()?;
        let time = NaiveTime::parse_from_str(words.next()?, "%H:%M").ok()?;
        let newest = Version::parse(words.next()?).ok()?;
        if words.next().is_some() {
            return None;
        }
        Some(CheckRecord {
            at: TimeAtTheStation { day, time },
            newest,
        })
    }

    fn record(&self, record: &CheckRecord) {
        let line = format!(
            "{} {} {}\n",
            record.at.day,
            record.at.time.format("%H:%M"),
            record.newest
        );
        if let Err(e) = std::fs::write(&self.path, line) {
            eprintln!(
                "The last update check could not be written to {}: {e}",
                self.path.display()
            );
        }
    }
}

/// The name of the file, in the folder of the data, that keeps whether the feed is read at start.
pub const AUTOMATIC_CHECK_FILE: &str = "automatic-update-check";

/// "Rechercher automatiquement", kept as one word, `on` or `off`, in [`AUTOMATIC_CHECK_FILE`] of the
/// folder of the data, as the appearance is: a preference of the station, never journaled nor
/// exported. On until it is turned off, and when what is kept cannot be read.
pub struct AutomaticCheckFile {
    path: PathBuf,
}

impl AutomaticCheckFile {
    /// The file in the folder of the data.
    pub fn in_folder(folder: &Path) -> Self {
        Self {
            path: folder.join(AUTOMATIC_CHECK_FILE),
        }
    }

    /// Whether the feed is read at start.
    pub fn read(&self) -> bool {
        std::fs::read_to_string(&self.path)
            .map(|text| text.trim() != "off")
            .unwrap_or(true)
    }

    /// Keeps the choice, read at the next start.
    pub fn keep(&self, automatic: bool) -> io::Result<()> {
        std::fs::write(&self.path, if automatic { "on\n" } else { "off\n" })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(text: &str, newest: &str) -> CheckRecord {
        let (day, time) = text.split_once(' ').unwrap();
        CheckRecord {
            at: TimeAtTheStation {
                day: CalendarDay::parse(day)
                    .unwrap_or_else(|refusal| panic!("{}", refusal.message)),
                time: NaiveTime::parse_from_str(time, "%H:%M").unwrap(),
            },
            newest: Version::parse(newest).unwrap(),
        }
    }

    #[test]
    fn the_file_keeps_the_last_check_its_time_and_its_newest_version() {
        let folder = tempfile::tempdir().unwrap();
        let records = CheckRecordFile::in_folder(folder.path());
        assert_eq!(records.last(), None);
        records.record(&record("2026-12-03 09:00", "0.1.0-rc.2"));
        assert_eq!(
            records.last(),
            Some(record("2026-12-03 09:00", "0.1.0-rc.2"))
        );
        assert_eq!(
            std::fs::read_to_string(folder.path().join(LAST_CHECK_FILE)).unwrap(),
            "2026-12-03 09:00 0.1.0-rc.2\n"
        );
        records.record(&record("2026-12-04 18:30", "0.1.0"));
        assert_eq!(records.last(), Some(record("2026-12-04 18:30", "0.1.0")));
    }

    #[test]
    fn a_file_that_holds_no_check_or_a_day_alone_reads_as_no_check() {
        let folder = tempfile::tempdir().unwrap();
        for written in [
            "an example of no day",
            "2026-12-03\n",
            "2026-12-03 09:00\n",
            "2026-12-03 09:00 0.1.0 more",
        ] {
            std::fs::write(folder.path().join(LAST_CHECK_FILE), written).unwrap();
            assert_eq!(
                CheckRecordFile::in_folder(folder.path()).last(),
                None,
                "{written}"
            );
        }
    }

    #[test]
    fn a_folder_that_cannot_be_written_leaves_no_check() {
        let folder = tempfile::tempdir().unwrap();
        let records = CheckRecordFile::in_folder(&folder.path().join("missing"));
        records.record(&record("2026-12-03 09:00", "0.1.0"));
        assert_eq!(records.last(), None);
    }

    #[test]
    fn the_automatic_check_is_on_until_it_is_turned_off() {
        let folder = tempfile::tempdir().unwrap();
        let automatic = AutomaticCheckFile::in_folder(folder.path());
        assert!(automatic.read());
        automatic.keep(false).unwrap();
        assert!(!automatic.read());
        assert_eq!(
            std::fs::read_to_string(folder.path().join(AUTOMATIC_CHECK_FILE)).unwrap(),
            "off\n"
        );
        automatic.keep(true).unwrap();
        assert!(automatic.read());
        std::fs::write(folder.path().join(AUTOMATIC_CHECK_FILE), "an example").unwrap();
        assert!(automatic.read());
    }
}
