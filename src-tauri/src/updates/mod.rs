//! The updates of the application from its signed feed (`docs/releasing.md`, "Updates"), after
//! Ranch's `commands/updater.rs`. The core decides: whether the feed's release is an update, what
//! refuses an install, when the check runs and what the dialogs say. The feed, the download, the
//! verification of the signature and the replacement of the application are the updater's, a port
//! ([`Updater`]) that Tauri's updater plugin implements in the desktop shell (`shell.rs`) and a
//! stand-in in the tests.
//!
//! The check runs at the start of the application, once a day at most and only while "Rechercher
//! automatiquement" is on, or when a person asks for it ([`UpdatesInBackground`]): an update found
//! is downloaded without a word, its signature verified, and installed when the application quits,
//! or at once on "Redémarrer" or "Installer et redémarrer".

mod app_bundle;
mod background;
mod schedule;
#[cfg(feature = "desktop")]
mod shell;
#[cfg(any(test, feature = "test-support"))]
pub mod testing;

use std::future::Future;

use semver::Version;

pub use app_bundle::{
    ReadOnlyPlace, Relaunch, RunningPlace, on_read_only_volume, relaunch_arguments,
};
pub use background::{AtStart, UpdateStatus, UpdatesInBackground};
pub use schedule::{
    AUTOMATIC_CHECK_FILE, AutomaticCheckFile, CheckRecord, CheckRecordFile, CheckRecords,
    LAST_CHECK_FILE,
};
#[cfg(feature = "desktop")]
pub use shell::{DesktopUpdates, check_for_updates_from_the_menu, start_the_updates};

use crate::PRODUCT_NAME;

/// The newest release the feed announces, whatever its version: its version as the feed writes it
/// and its notes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    pub notes: Option<String>,
}

/// A release newer than the application: an update it may install.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Update {
    pub version: Version,
    pub notes: Option<String>,
}

/// The archive of an update, downloaded and its signature verified.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Archive(pub Vec<u8>);

/// Why the archive of an update could not be had, with what the updater said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DownloadFailure {
    /// The archive could not be downloaded.
    Failed(String),
    /// The archive was downloaded, and its signature is not one of the key the application trusts.
    SignatureRefused(String),
}

/// The updater: the feed, the download of an archive with the verification of its signature, and
/// the replacement of the application. What it says of a failure is for the standard error alone.
pub trait Updater: Send + Sync {
    /// The newest release of the feed, `None` when it has none for this Mac.
    fn newest_release(&self) -> impl Future<Output = Result<Option<Release>, String>> + Send;

    /// The archive of `update`, its signature verified.
    fn download(
        &self,
        update: &Update,
    ) -> impl Future<Output = Result<Archive, DownloadFailure>> + Send;

    /// The application replaced by the archive of `update`, at the place it runs from.
    fn install(
        &self,
        update: &Update,
        archive: Archive,
    ) -> impl Future<Output = Result<(), String>> + Send;
}

/// Why no update was found or installed. What the updater said is kept for the standard error;
/// the dialog says [`UpdateRefusal::reason`], a fixed sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateRefusal {
    /// The feed's release is not newer than the application.
    NoUpdate,
    /// The feed could not be read, or wrote no version.
    FeedUnreadable(String),
    /// The application runs from a place an update cannot replace.
    ReadOnlyPlace(ReadOnlyPlace),
    /// The archive could not be downloaded.
    DownloadFailed(String),
    /// The archive's signature is not one of the key the application trusts.
    SignatureRefused(String),
    /// The archive could not replace the application.
    InstallFailed(String),
}

impl UpdateRefusal {
    /// Why, in the words of the dialog that says the update could not be installed.
    pub fn reason(&self) -> String {
        match self {
            Self::NoUpdate => format!("{PRODUCT_NAME} est déjà à jour."),
            Self::FeedUnreadable(_) => "Les mises à jour n'ont pas pu être lues.".to_string(),
            Self::ReadOnlyPlace(_) => format!(
                "Pour être mis à jour, {PRODUCT_NAME} doit être dans le dossier Applications."
            ),
            Self::DownloadFailed(_) => "Le téléchargement n'a pas abouti.".to_string(),
            Self::SignatureRefused(_) => {
                format!("Sa signature n'est pas celle de {PRODUCT_NAME}.")
            }
            Self::InstallFailed(_) => {
                format!("{PRODUCT_NAME} n'a pas pu être remplacé.")
            }
        }
    }

    /// What the updater said, for the standard error: the kind and its detail.
    pub fn detail(&self) -> String {
        match self {
            Self::NoUpdate => "no update".to_string(),
            Self::FeedUnreadable(said) => format!("the feed could not be read: {said}"),
            Self::ReadOnlyPlace(place) => format!("the application runs from {place:?}"),
            Self::DownloadFailed(said) => format!("the download failed: {said}"),
            Self::SignatureRefused(said) => format!("the signature was refused: {said}"),
            Self::InstallFailed(said) => format!("the install failed: {said}"),
        }
    }
}

/// The event every window is sent when where the updates stand changes: it reads them again.
pub const UPDATES_EVENT: &str = "comptoir:updates";

/// The title of the dialog that says an update could not be installed, above its reason.
pub const FAILED_TITLE: &str = "La mise à jour n'a pas pu être installée.";

/// The update the feed offers an application at the version `running`: its newest release when it
/// is newer, compared as semantic versions (`0.1.0-rc.2` is newer than `0.1.0-rc.1`, `0.1.0` than
/// both); [`UpdateRefusal::NoUpdate`] for a release as old or older, or none.
pub async fn check_for_update(
    updater: &impl Updater,
    running: &Version,
) -> Result<Update, UpdateRefusal> {
    let release = updater
        .newest_release()
        .await
        .map_err(UpdateRefusal::FeedUnreadable)?
        .ok_or(UpdateRefusal::NoUpdate)?;
    let version = Version::parse(release.version.trim_start_matches('v')).map_err(|e| {
        UpdateRefusal::FeedUnreadable(format!("the version {:?}: {e}", release.version))
    })?;
    if version <= *running {
        return Err(UpdateRefusal::NoUpdate);
    }
    Ok(Update {
        version,
        notes: release.notes.filter(|notes| !notes.trim().is_empty()),
    })
}

/// The archive of `update` for the application at the version `running`, which runs from `place`,
/// its signature verified: refused before anything is downloaded when the place cannot be replaced
/// or the update is not newer.
pub async fn download_update(
    updater: &impl Updater,
    running: &Version,
    place: &RunningPlace,
    update: &Update,
) -> Result<Archive, UpdateRefusal> {
    if let Some(read_only) = place.read_only() {
        return Err(UpdateRefusal::ReadOnlyPlace(read_only));
    }
    if update.version <= *running {
        return Err(UpdateRefusal::NoUpdate);
    }
    updater
        .download(update)
        .await
        .map_err(|failure| match failure {
            DownloadFailure::Failed(said) => UpdateRefusal::DownloadFailed(said),
            DownloadFailure::SignatureRefused(said) => UpdateRefusal::SignatureRefused(said),
        })
}

/// Installs `update` over the application at the version `running`, which runs from `place`: its
/// archive downloaded and its signature verified first ([`download_update`]), so that an archive
/// whose signature does not verify is never installed. Once it answers `Ok`, the caller starts the
/// application again.
pub async fn install_update(
    updater: &impl Updater,
    running: &Version,
    place: &RunningPlace,
    update: &Update,
) -> Result<(), UpdateRefusal> {
    let archive = download_update(updater, running, place, update).await?;
    updater
        .install(update, archive)
        .await
        .map_err(UpdateRefusal::InstallFailed)
}

/// The notes of a release as the feed writes them, one news a line: each line that holds a text,
/// without the mark of a list it may start with (`-`, `*` or `•`).
pub fn notes_of(notes: &str) -> Vec<String> {
    notes
        .lines()
        .map(|line| {
            let line = line.trim();
            line.strip_prefix(['-', '*', '•'])
                .map_or(line, str::trim_start)
                .to_string()
        })
        .filter(|line| !line.is_empty())
        .collect()
}
