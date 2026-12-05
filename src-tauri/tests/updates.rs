//! The operations of the updates on the stand-in of the updater: which release of the feed is an
//! update, an archive whose signature does not verify is never installed (CPT-18.8), and the
//! updates in the background of CPT-25.29: an update found downloaded without a word and installed
//! when the application quits (AC1), at once on "Redémarrer" (AC2), the check asked now with its
//! outcome and its time written (AC3).

use std::path::PathBuf;

use comptoir_kernel::{CalendarDay, TimeAtTheStation};
use comptoir_lib::commands::{checked_shown, read_update_ready_inner, read_updates_inner};
use comptoir_lib::contract::{ReadyUpdate, UpdateStatusShown, UpdatesShown};
use comptoir_lib::startup::Build;
use comptoir_lib::updates::testing::{Asked, UpdaterStandIn};
use comptoir_lib::updates::{
    Archive, CheckRecord, CheckRecordFile, CheckRecords, DownloadFailure, FAILED_TITLE,
    RunningPlace, Update, UpdateRefusal, UpdateStatus, UpdatesInBackground, check_for_update,
    install_update, notes_of,
};
use semver::Version;
use tempfile::TempDir;

fn version(text: &str) -> Version {
    Version::parse(text).unwrap_or_else(|e| panic!("{text}: {e}"))
}

fn in_applications() -> RunningPlace {
    RunningPlace {
        bundle: PathBuf::from("/Applications/Comptoir.app"),
        on_read_only_volume: false,
    }
}

#[tokio::test]
async fn ac1_a_feed_newer_than_the_application_answers_its_version_and_its_notes() {
    for (running, announced) in [
        ("0.1.0-rc.1", "0.1.0-rc.2"),
        ("0.1.0-rc.2", "0.1.0"),
        ("0.1.0", "0.1.1"),
        ("0.1.9", "0.2.0"),
    ] {
        let updater = UpdaterStandIn::announcing(announced, Some("Comptoir (an example of notes)"));
        assert_eq!(
            check_for_update(&updater, &version(running)).await,
            Ok(Update {
                version: version(announced),
                notes: Some("Comptoir (an example of notes)".to_string()),
            }),
            "{running} offered {announced}"
        );
    }
}

#[tokio::test]
async fn ac1_a_feed_as_old_or_older_than_the_application_answers_that_none_is_available() {
    for (running, announced) in [
        ("0.1.0-rc.2", "0.1.0-rc.2"),
        ("0.1.0-rc.2", "0.1.0-rc.1"),
        ("0.1.0", "0.1.0-rc.2"),
        ("0.2.0", "0.1.9"),
    ] {
        let updater = UpdaterStandIn::announcing(announced, None);
        assert_eq!(
            check_for_update(&updater, &version(running)).await,
            Err(UpdateRefusal::NoUpdate),
            "{running} offered {announced}"
        );
    }
}

#[tokio::test]
async fn a_feed_with_no_notes_or_blank_notes_answers_none_and_a_version_written_with_v_is_read() {
    let updater = UpdaterStandIn::announcing("v0.1.0-rc.2", Some("  "));
    assert_eq!(
        check_for_update(&updater, &version("0.1.0-rc.1")).await,
        Ok(Update {
            version: version("0.1.0-rc.2"),
            notes: None,
        })
    );
}

#[tokio::test]
async fn a_feed_that_cannot_be_read_or_writes_no_version_is_refused_as_unreadable() {
    let running = version("0.1.0-rc.1");
    let unreadable = check_for_update(&UpdaterStandIn::unreadable(), &running).await;
    assert!(
        matches!(unreadable, Err(UpdateRefusal::FeedUnreadable(_))),
        "{unreadable:?}"
    );
    let no_version = check_for_update(
        &UpdaterStandIn::announcing("an example of no version", None),
        &running,
    )
    .await;
    assert!(
        matches!(no_version, Err(UpdateRefusal::FeedUnreadable(_))),
        "{no_version:?}"
    );
}

#[tokio::test]
async fn ac2_an_archive_whose_signature_does_not_verify_is_refused_and_nothing_is_installed() {
    let running = version("0.1.0-rc.1");
    let updater = UpdaterStandIn::announcing("0.1.0-rc.2", None).downloading(Err(
        DownloadFailure::SignatureRefused("an example of a signature refused".to_string()),
    ));
    let update = check_for_update(&updater, &running)
        .await
        .expect("an update");
    let answered = install_update(&updater, &running, &in_applications(), &update).await;
    assert_eq!(
        answered,
        Err(UpdateRefusal::SignatureRefused(
            "an example of a signature refused".to_string()
        ))
    );
    assert!(!updater.installed());
    assert_eq!(
        updater.asked(),
        [Asked::Feed, Asked::Download("0.1.0-rc.2".to_string())]
    );
}

#[tokio::test]
async fn an_archive_that_could_not_be_downloaded_is_refused_and_nothing_is_installed() {
    let running = version("0.1.0-rc.1");
    let updater = UpdaterStandIn::announcing("0.1.0-rc.2", None).downloading(Err(
        DownloadFailure::Failed("an example of a network failure".to_string()),
    ));
    let update = check_for_update(&updater, &running)
        .await
        .expect("an update");
    let answered = install_update(&updater, &running, &in_applications(), &update).await;
    assert_eq!(
        answered,
        Err(UpdateRefusal::DownloadFailed(
            "an example of a network failure".to_string()
        ))
    );
    assert!(!updater.installed());
}

#[tokio::test]
async fn an_archive_whose_signature_verifies_is_installed() {
    let running = version("0.1.0-rc.1");
    let updater = UpdaterStandIn::announcing("0.1.0-rc.2", None)
        .downloading(Ok(Archive(b"an example of an archive".to_vec())));
    let update = check_for_update(&updater, &running)
        .await
        .expect("an update");
    assert_eq!(
        install_update(&updater, &running, &in_applications(), &update).await,
        Ok(())
    );
    assert_eq!(
        updater.asked(),
        [
            Asked::Feed,
            Asked::Download("0.1.0-rc.2".to_string()),
            Asked::Install("0.1.0-rc.2".to_string())
        ]
    );
}

#[tokio::test]
async fn an_update_not_newer_than_the_application_is_not_downloaded() {
    let updater = UpdaterStandIn::announcing("0.1.0-rc.2", None);
    let update = Update {
        version: version("0.1.0-rc.2"),
        notes: None,
    };
    assert_eq!(
        install_update(
            &updater,
            &version("0.1.0-rc.2"),
            &in_applications(),
            &update
        )
        .await,
        Err(UpdateRefusal::NoUpdate)
    );
    assert_eq!(updater.asked(), []);
}

#[test]
fn the_dialog_of_a_failure_says_the_texts_of_cpt_18_8() {
    assert_eq!(FAILED_TITLE, "La mise à jour n'a pas pu être installée.");
    assert_eq!(
        UpdateRefusal::ReadOnlyPlace(comptoir_lib::updates::ReadOnlyPlace::ReadOnlyVolume).reason(),
        "Pour être mis à jour, Comptoir doit être dans le dossier Applications."
    );
    // A reason is a fixed sentence: what the updater said goes to the standard error alone.
    let refused = UpdateRefusal::DownloadFailed("an example of what the system said".to_string());
    assert!(!refused.reason().contains("an example"));
    assert!(
        refused
            .detail()
            .contains("an example of what the system said")
    );
}

/// The notes of a fictional release, in French, as the feed writes them.
const NOTES: &str = "- Imprimer la fiche technique d'une recette.\n\n* Chercher un article par le nom de son fournisseur.\n  Le prix d'une offre à la pièce s'arrondit au centime.  \n";

fn at(day: &str, time: &str) -> TimeAtTheStation {
    TimeAtTheStation {
        day: CalendarDay::parse(day).unwrap_or_else(|refusal| panic!("{}", refusal.message)),
        time: chrono::NaiveTime::parse_from_str(time, "%H:%M").expect("a time"),
    }
}

#[test]
fn the_notes_of_the_feed_are_one_news_a_line_without_the_marks_of_a_list() {
    assert_eq!(
        notes_of(NOTES),
        [
            "Imprimer la fiche technique d'une recette.",
            "Chercher un article par le nom de son fournisseur.",
            "Le prix d'une offre à la pièce s'arrondit au centime.",
        ]
    );
    assert!(notes_of(" \n\n").is_empty());
}

#[tokio::test]
async fn cpt_25_29_ac1_an_update_found_is_downloaded_without_a_word_and_installed_at_quit() {
    let folder = TempDir::new().expect("a temporary folder");
    let records = CheckRecordFile::in_folder(folder.path());
    let updater = UpdaterStandIn::announcing("0.1.0", Some(NOTES));
    let updates = UpdatesInBackground::new(version("0.1.0-rc.2"));

    let status = updates
        .check(
            Build::Release,
            at("2026-12-03", "09:00"),
            &records,
            &updater,
            &in_applications(),
        )
        .await;

    let update = Update {
        version: version("0.1.0"),
        notes: Some(NOTES.to_string()),
    };
    assert_eq!(status, UpdateStatus::Ready(update.clone()));
    assert_eq!(
        updater.asked(),
        [Asked::Feed, Asked::Download("0.1.0".to_string())]
    );
    assert_eq!(
        read_update_ready_inner(&updates),
        Ok(Some(ReadyUpdate {
            version: "0.1.0".to_string()
        }))
    );
    assert_eq!(
        records.last(),
        Some(CheckRecord {
            at: at("2026-12-03", "09:00"),
            newest: version("0.1.0")
        })
    );

    // Comptoir quits: the archive is installed, once.
    assert_eq!(updates.install_at_quit(&updater).await, Some(Ok(())));
    assert_eq!(updates.install_at_quit(&updater).await, None);
    assert_eq!(
        updater.asked(),
        [
            Asked::Feed,
            Asked::Download("0.1.0".to_string()),
            Asked::Install("0.1.0".to_string())
        ]
    );
}

#[tokio::test]
async fn cpt_25_29_ac1_nothing_is_installed_at_quit_without_an_update_downloaded() {
    let folder = TempDir::new().expect("a temporary folder");
    let records = CheckRecordFile::in_folder(folder.path());
    let updates = UpdatesInBackground::new(version("0.1.0-rc.2"));
    let refused = UpdaterStandIn::announcing("0.1.0", None).downloading(Err(
        DownloadFailure::SignatureRefused("an example of a signature refused".to_string()),
    ));

    let status = updates
        .check(
            Build::Release,
            at("2026-12-03", "09:00"),
            &records,
            &refused,
            &in_applications(),
        )
        .await;

    assert!(
        matches!(
            status,
            UpdateStatus::Failed(UpdateRefusal::SignatureRefused(_))
        ),
        "{status:?}"
    );
    assert_eq!(read_update_ready_inner(&updates), Ok(None));
    assert_eq!(updates.install_at_quit(&refused).await, None);
    assert!(!refused.installed());
    // A check that did not end with the update downloaded is asked again at the next start.
    assert_eq!(records.last(), None);
}

#[tokio::test]
async fn cpt_25_29_an_application_out_of_the_folder_applications_downloads_nothing() {
    let folder = TempDir::new().expect("a temporary folder");
    let updater = UpdaterStandIn::announcing("0.1.0", None);
    let updates = UpdatesInBackground::new(version("0.1.0-rc.2"));
    let on_its_disk_image = RunningPlace {
        bundle: PathBuf::from("/Volumes/Comptoir/Comptoir.app"),
        on_read_only_volume: true,
    };
    let status = updates
        .check(
            Build::Release,
            at("2026-12-03", "09:00"),
            &CheckRecordFile::in_folder(folder.path()),
            &updater,
            &on_its_disk_image,
        )
        .await;
    assert!(
        matches!(
            status,
            UpdateStatus::Failed(UpdateRefusal::ReadOnlyPlace(_))
        ),
        "{status:?}"
    );
    assert_eq!(updater.asked(), [Asked::Feed]);
}

#[tokio::test]
async fn cpt_25_29_ac2_redemarrer_installs_the_update_downloaded_once() {
    let folder = TempDir::new().expect("a temporary folder");
    let records = CheckRecordFile::in_folder(folder.path());
    let updater = UpdaterStandIn::announcing("0.1.0", None);
    let updates = UpdatesInBackground::new(version("0.1.0-rc.2"));
    updates
        .check(
            Build::Release,
            at("2026-12-03", "09:00"),
            &records,
            &updater,
            &in_applications(),
        )
        .await;

    assert_eq!(
        updates.install_now(&updater, &in_applications()).await,
        Ok(())
    );
    // The application starts again: nothing is left to install as it quits.
    assert_eq!(updates.install_at_quit(&updater).await, None);
    assert_eq!(
        updater.asked(),
        [
            Asked::Feed,
            Asked::Download("0.1.0".to_string()),
            Asked::Install("0.1.0".to_string())
        ]
    );
}

#[tokio::test]
async fn cpt_25_29_ac2_with_no_update_found_nothing_installs_and_the_reason_is_said() {
    let updater = UpdaterStandIn::announcing("0.1.0", None);
    let updates = UpdatesInBackground::new(version("0.1.0-rc.2"));
    assert_eq!(
        updates.install_now(&updater, &in_applications()).await,
        Err(UpdateRefusal::NoUpdate)
    );
    assert_eq!(
        updates.status(),
        UpdateStatus::Failed(UpdateRefusal::NoUpdate)
    );
    assert_eq!(updater.asked(), []);
}

fn shown(updates: &UpdatesInBackground, today: &str) -> UpdatesShown {
    read_updates_inner(updates, true, CalendarDay::parse(today).expect("a day")).expect("shown")
}

#[tokio::test]
async fn cpt_25_29_ac3_the_check_asked_now_says_its_outcome_and_its_time_written() {
    let folder = TempDir::new().expect("a temporary folder");
    let records = CheckRecordFile::in_folder(folder.path());
    let updates = UpdatesInBackground::new(version("0.1.0"));
    assert_eq!(
        shown(&updates, "2026-12-03"),
        UpdatesShown {
            running: "0.1.0".to_string(),
            automatic: true,
            checked: None,
            status: UpdateStatusShown::NotChecked,
        }
    );

    let up_to_date = UpdaterStandIn::announcing("0.1.0", None);
    updates
        .check(
            Build::Release,
            at("2026-12-03", "09:00"),
            &records,
            &up_to_date,
            &in_applications(),
        )
        .await;
    assert_eq!(
        shown(&updates, "2026-12-03"),
        UpdatesShown {
            running: "0.1.0".to_string(),
            automatic: true,
            checked: Some("aujourd'hui à 09:00".to_string()),
            status: UpdateStatusShown::UpToDate,
        }
    );

    let newer = UpdaterStandIn::announcing("0.1.1", Some(NOTES));
    updates
        .check(
            Build::Release,
            at("2026-12-03", "14:05"),
            &records,
            &newer,
            &in_applications(),
        )
        .await;
    assert_eq!(
        shown(&updates, "2026-12-03"),
        UpdatesShown {
            running: "0.1.0".to_string(),
            automatic: true,
            checked: Some("aujourd'hui à 14:05".to_string()),
            status: UpdateStatusShown::Available {
                version: "0.1.1".to_string(),
                notes: notes_of(NOTES),
                ready: true,
            },
        }
    );

    updates
        .check(
            Build::Release,
            at("2026-12-04", "08:30"),
            &records,
            &UpdaterStandIn::unreadable(),
            &in_applications(),
        )
        .await;
    assert_eq!(
        shown(&updates, "2026-12-04").status,
        UpdateStatusShown::Failed {
            reason: "Les mises à jour n'ont pas pu être lues.".to_string()
        }
    );
    // The update downloaded before stays ready for the quit.
    assert_eq!(
        updates.ready().map(|update| update.version),
        Some(version("0.1.1"))
    );
}

#[tokio::test]
async fn cpt_25_29_ac3_a_development_build_reads_no_feed_when_asked() {
    let folder = TempDir::new().expect("a temporary folder");
    let updater = UpdaterStandIn::announcing("0.1.1", None);
    let updates = UpdatesInBackground::new(version("0.1.0"));
    let status = updates
        .check(
            Build::Development,
            at("2026-12-03", "09:00"),
            &CheckRecordFile::in_folder(folder.path()),
            &updater,
            &in_applications(),
        )
        .await;
    assert_eq!(status, UpdateStatus::NotChecked);
    assert_eq!(updater.feed_reads(), 0);
}

#[test]
fn cpt_25_29_ac3_the_time_of_a_check_is_written_from_today() {
    let today = CalendarDay::parse("2026-12-03").expect("a day");
    assert_eq!(
        checked_shown(at("2026-12-03", "09:00"), today),
        "aujourd'hui à 09:00"
    );
    assert_eq!(
        checked_shown(at("2026-12-02", "18:30"), today),
        "hier à 18:30"
    );
    assert_eq!(
        checked_shown(at("2026-11-28", "07:05"), today),
        "le 28 nov. à 07:05"
    );
    assert_eq!(
        checked_shown(at("2025-12-24", "10:00"), today),
        "le 24 déc. 2025 à 10:00"
    );
}

#[tokio::test]
async fn cpt_25_29_each_change_is_told_so_that_the_windows_read_it_again() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    let folder = TempDir::new().expect("a temporary folder");
    let told = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&told);
    let updates = UpdatesInBackground::new(version("0.1.0")).telling(move || {
        counted.fetch_add(1, Ordering::SeqCst);
    });
    updates
        .check(
            Build::Release,
            at("2026-12-03", "09:00"),
            &CheckRecordFile::in_folder(folder.path()),
            &UpdaterStandIn::announcing("0.1.1", None),
            &in_applications(),
        )
        .await;
    // Checking, the update found, then downloaded.
    assert_eq!(told.load(Ordering::SeqCst), 3);
}
