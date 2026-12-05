//! The check of the feed at the start of the application: at most once a day by the time at the
//! station, only while "Rechercher automatiquement" is on (CPT-25.29 AC4), never in a development
//! build, the update found downloaded without a word (AC1); the last check kept in its file in a
//! temporary folder of the data.

use std::path::PathBuf;

use chrono::NaiveTime;
use comptoir_kernel::{CalendarDay, TimeAtTheStation};
use comptoir_lib::commands::choose_automatic_update_check_inner;
use comptoir_lib::startup::Build;
use comptoir_lib::updates::testing::{Asked, UpdaterStandIn};
use comptoir_lib::updates::{
    AtStart, AutomaticCheckFile, CheckRecordFile, RunningPlace, Update, UpdateStatus,
    UpdatesInBackground,
};
use semver::Version;
use tempfile::TempDir;

fn version(text: &str) -> Version {
    Version::parse(text).unwrap_or_else(|e| panic!("{text}: {e}"))
}

fn at(day: &str, time: &str) -> TimeAtTheStation {
    TimeAtTheStation {
        day: CalendarDay::parse(day).unwrap_or_else(|refusal| panic!("{}", refusal.message)),
        time: NaiveTime::parse_from_str(time, "%H:%M").expect("a time"),
    }
}

fn in_applications() -> RunningPlace {
    RunningPlace {
        bundle: PathBuf::from("/Applications/Comptoir.app"),
        on_read_only_volume: false,
    }
}

fn ready(text: &str) -> AtStart {
    AtStart::Checked(UpdateStatus::Ready(Update {
        version: version(text),
        notes: None,
    }))
}

#[tokio::test]
async fn cpt_25_29_ac1_at_start_an_update_is_downloaded_without_a_dialog_once_a_day() {
    let folder = TempDir::new().expect("a temporary folder");
    let records = CheckRecordFile::in_folder(folder.path());
    let updater = UpdaterStandIn::announcing("0.1.0", None);
    let first = UpdatesInBackground::new(version("0.1.0-rc.2"));
    assert_eq!(
        first
            .at_start(
                Build::Release,
                true,
                at("2026-12-03", "09:00"),
                &records,
                &updater,
                &in_applications()
            )
            .await,
        ready("0.1.0")
    );
    assert_eq!(
        updater.asked(),
        [Asked::Feed, Asked::Download("0.1.0".to_string())]
    );

    // Started again the same day, the update not installed yet: it is downloaded again.
    let again = UpdatesInBackground::new(version("0.1.0-rc.2"));
    assert_eq!(
        again
            .at_start(
                Build::Release,
                true,
                at("2026-12-03", "11:00"),
                &records,
                &updater,
                &in_applications()
            )
            .await,
        ready("0.1.0")
    );
    assert_eq!(updater.feed_reads(), 2);

    // Installed at quit: the same day, at its new version, the feed is not read again.
    let updated = UpdatesInBackground::new(version("0.1.0"));
    assert_eq!(
        updated
            .at_start(
                Build::Release,
                true,
                at("2026-12-03", "18:00"),
                &records,
                &updater,
                &in_applications()
            )
            .await,
        AtStart::CheckedToday
    );
    assert_eq!(updated.status(), UpdateStatus::UpToDate);
    assert_eq!(updated.checked(), Some(at("2026-12-03", "11:00")));
    assert_eq!(updater.feed_reads(), 2);
}

#[tokio::test]
async fn a_feed_with_no_update_counts_as_the_check_of_the_day_and_the_next_day_reads_it_again() {
    let folder = TempDir::new().expect("a temporary folder");
    let records = CheckRecordFile::in_folder(folder.path());
    let updater = UpdaterStandIn::announcing("0.1.0-rc.2", None);
    for (now, expected) in [
        (
            at("2026-12-03", "09:00"),
            AtStart::Checked(UpdateStatus::UpToDate),
        ),
        (at("2026-12-03", "23:59"), AtStart::CheckedToday),
        (
            at("2026-12-04", "00:00"),
            AtStart::Checked(UpdateStatus::UpToDate),
        ),
    ] {
        let updates = UpdatesInBackground::new(version("0.1.0-rc.2"));
        assert_eq!(
            updates
                .at_start(
                    Build::Release,
                    true,
                    now,
                    &records,
                    &updater,
                    &in_applications()
                )
                .await,
            expected,
            "{now:?}"
        );
    }
    assert_eq!(updater.feed_reads(), 2);
}

#[tokio::test]
async fn a_feed_out_of_reach_is_read_again_at_the_next_start() {
    let folder = TempDir::new().expect("a temporary folder");
    let records = CheckRecordFile::in_folder(folder.path());
    let updater = UpdaterStandIn::unreadable();
    for _ in 0..2 {
        let updates = UpdatesInBackground::new(version("0.1.0-rc.2"));
        let answered = updates
            .at_start(
                Build::Release,
                true,
                at("2026-12-03", "09:00"),
                &records,
                &updater,
                &in_applications(),
            )
            .await;
        assert!(
            matches!(answered, AtStart::Checked(UpdateStatus::Failed(_))),
            "{answered:?}"
        );
    }
    assert_eq!(updater.feed_reads(), 2);
}

#[tokio::test]
async fn cpt_25_29_ac4_with_rechercher_automatiquement_off_no_check_runs_at_start() {
    let folder = TempDir::new().expect("a temporary folder");
    choose_automatic_update_check_inner(folder.path(), false).expect("kept");
    let automatic = AutomaticCheckFile::in_folder(folder.path()).read();
    assert!(!automatic);
    let updater = UpdaterStandIn::announcing("0.1.0", None);
    let updates = UpdatesInBackground::new(version("0.1.0-rc.2"));
    assert_eq!(
        updates
            .at_start(
                Build::Release,
                automatic,
                at("2026-12-03", "09:00"),
                &CheckRecordFile::in_folder(folder.path()),
                &updater,
                &in_applications(),
            )
            .await,
        AtStart::NotAutomatic
    );
    assert_eq!(updater.asked(), []);
    assert_eq!(updates.status(), UpdateStatus::NotChecked);

    // Turned on again, the next start checks.
    choose_automatic_update_check_inner(folder.path(), true).expect("kept");
    assert!(AutomaticCheckFile::in_folder(folder.path()).read());
}

#[tokio::test]
async fn a_development_build_never_reads_the_feed() {
    let folder = TempDir::new().expect("a temporary folder");
    let updater = UpdaterStandIn::announcing("0.1.0", None);
    let updates = UpdatesInBackground::new(version("0.1.0-rc.2"));
    assert_eq!(
        updates
            .at_start(
                Build::Development,
                true,
                at("2026-12-03", "09:00"),
                &CheckRecordFile::in_folder(folder.path()),
                &updater,
                &in_applications(),
            )
            .await,
        AtStart::Off
    );
    assert_eq!(updater.feed_reads(), 0);
}
