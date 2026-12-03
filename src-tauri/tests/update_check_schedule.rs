//! The check of the feed at the start of the application, at most once a day by the time at the
//! station (AC4), on a fixed clock, the day kept in its file in a temporary folder of the data.

use chrono::{DateTime, Utc};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_lib::startup::Build;
use comptoir_lib::updates::testing::UpdaterStandIn;
use comptoir_lib::updates::{AtStart, CheckDayFile, Update, check_at_start};
use semver::Version;
use tempfile::TempDir;

fn instant(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .unwrap_or_else(|e| panic!("{text}: {e}"))
        .to_utc()
}

fn running() -> Version {
    Version::parse("0.1.0-rc.1").expect("a version")
}

#[tokio::test]
async fn ac4_the_feed_is_read_once_on_a_day_and_again_the_next_day() {
    let folder = TempDir::new().expect("a temporary folder");
    let days = CheckDayFile::in_folder(folder.path());
    // The example venue, one hour ahead of UTC, in the morning.
    let station = FixedStationTime::at(instant("2026-12-03T08:00:00Z"), 1);
    let updater = UpdaterStandIn::announcing("0.1.0-rc.2", None);
    let offer = AtStart::Offer(Update {
        version: Version::parse("0.1.0-rc.2").expect("a version"),
        notes: None,
    });

    let first = check_at_start(Build::Release, &station, &days, &updater, &running()).await;
    assert_eq!(first, offer);
    assert_eq!(updater.feed_reads(), 1);

    // Started again the same day, "Plus tard" answered or not: the feed is not read.
    station.set(instant("2026-12-03T22:59:59Z"));
    let again = check_at_start(Build::Release, &station, &days, &updater, &running()).await;
    assert_eq!(again, AtStart::CheckedToday);
    assert_eq!(updater.feed_reads(), 1);

    // Midnight at the station: the next day, it is.
    station.set(instant("2026-12-03T23:00:00Z"));
    let next_day = check_at_start(Build::Release, &station, &days, &updater, &running()).await;
    assert_eq!(next_day, offer);
    assert_eq!(updater.feed_reads(), 2);
}

#[tokio::test]
async fn a_feed_with_no_update_counts_as_the_check_of_the_day() {
    let folder = TempDir::new().expect("a temporary folder");
    let days = CheckDayFile::in_folder(folder.path());
    let station = FixedStationTime::at(instant("2026-12-03T08:00:00Z"), 1);
    let updater = UpdaterStandIn::announcing("0.1.0-rc.1", None);
    assert_eq!(
        check_at_start(Build::Release, &station, &days, &updater, &running()).await,
        AtStart::UpToDate
    );
    assert_eq!(
        check_at_start(Build::Release, &station, &days, &updater, &running()).await,
        AtStart::CheckedToday
    );
    assert_eq!(updater.feed_reads(), 1);
}

#[tokio::test]
async fn a_feed_out_of_reach_is_read_again_at_the_next_start() {
    let folder = TempDir::new().expect("a temporary folder");
    let days = CheckDayFile::in_folder(folder.path());
    let station = FixedStationTime::at(instant("2026-12-03T08:00:00Z"), 1);
    let updater = UpdaterStandIn::unreadable();
    for _ in 0..2 {
        let answered = check_at_start(Build::Release, &station, &days, &updater, &running()).await;
        assert!(
            matches!(answered, AtStart::FeedUnreadable(_)),
            "{answered:?}"
        );
    }
    assert_eq!(updater.feed_reads(), 2);
}

#[tokio::test]
async fn a_development_build_never_reads_the_feed() {
    let folder = TempDir::new().expect("a temporary folder");
    let days = CheckDayFile::in_folder(folder.path());
    let station = FixedStationTime::at(instant("2026-12-03T08:00:00Z"), 1);
    let updater = UpdaterStandIn::announcing("0.1.0-rc.2", None);
    assert_eq!(
        check_at_start(Build::Development, &station, &days, &updater, &running()).await,
        AtStart::Off
    );
    assert_eq!(updater.feed_reads(), 0);
}
