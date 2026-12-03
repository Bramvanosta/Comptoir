//! The operations of the updates on the stand-in of the updater: which release of the feed is an
//! update (AC1), and an archive whose signature does not verify is never installed (AC2).

use std::path::PathBuf;

use comptoir_lib::updates::testing::{Asked, UpdaterStandIn};
use comptoir_lib::updates::{
    Archive, DownloadFailure, FAILED_TITLE, INSTALL_BUTTON, LATER_BUTTON, OFFER_TITLE,
    RunningPlace, Update, UpdateRefusal, check_for_update, install_update, offer_message,
};
use semver::Version;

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
fn the_dialogs_say_the_texts_of_the_ticket() {
    let update = Update {
        version: version("0.1.0-rc.2"),
        notes: None,
    };
    assert_eq!(OFFER_TITLE, "Une mise à jour est disponible");
    assert_eq!(
        offer_message(&update),
        "Comptoir 0.1.0-rc.2 est prêt à être installé. L'application redémarrera."
    );
    assert_eq!(INSTALL_BUTTON, "Installer et redémarrer");
    assert_eq!(LATER_BUTTON, "Plus tard");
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
