//! The updates in the desktop shell: Tauri's updater plugin behind the port [`Updater`], the
//! updates in the background kept as the application's state ([`DesktopUpdates`]), the windows told
//! of each change, the install when the application quits, the dialog that says an install failed,
//! and the start again under the same Dock tile.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use comptoir_kernel::{Clock, StationTime, TimeAtTheStation};
use semver::Version;
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};
use tauri_plugin_updater::UpdaterExt;

use super::{
    Archive, AutomaticCheckFile, CheckRecordFile, DownloadFailure, FAILED_TITLE, Relaunch, Release,
    RunningPlace, UPDATES_EVENT, Update, UpdateRefusal, Updater, UpdatesInBackground,
    on_read_only_volume, relaunch_arguments,
};
use crate::adapters::SystemClock;
use crate::commands::read_updates_inner;
use crate::contract::{ErrorDto, UpdatesShown};
use crate::startup::Build;

/// The label of the window the dialogs are attached to.
const MAIN_WINDOW: &str = "main";

/// How long the read of the feed may take, a small JSON file: past it, the check failed.
const FEED_TIMEOUT: Duration = Duration::from_secs(30);

/// How long the download of the archive may take, some tens of megabytes on a slow line, in the
/// background: past it, the check failed.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(10 * 60);

/// The updates of the application, its state: where they stand, the updater that reads the feed and
/// keeps the update it found, the folder of the data, where the last check and "Rechercher
/// automatiquement" are kept, and the time at the venue, which says the day of a check.
pub struct DesktopUpdates {
    in_background: UpdatesInBackground,
    updater: PluginUpdater,
    folder: PathBuf,
    station_time: Arc<dyn StationTime>,
}

impl DesktopUpdates {
    /// The updates of the application at its version, each change told to its windows.
    fn new(app: &AppHandle, folder: PathBuf, station_time: Arc<dyn StationTime>) -> Self {
        let running = app.package_info().version.clone();
        let told = app.clone();
        Self {
            in_background: UpdatesInBackground::new(running)
                .telling(move || tell_the_windows(&told)),
            updater: PluginUpdater::new(app.clone()),
            folder,
            station_time,
        }
    }

    /// Where the updates stand, in the background.
    pub fn in_background(&self) -> &UpdatesInBackground {
        &self.in_background
    }

    /// Where the updates stand, written for the windows, today at the venue, in the time zone last
    /// read for it.
    pub fn shown(&self) -> Result<UpdatesShown, ErrorDto> {
        read_updates_inner(
            &self.in_background,
            AutomaticCheckFile::in_folder(&self.folder).read(),
            self.station_time.today(),
        )
    }

    /// A check now, asked by a person: the feed read whatever the day and the setting, an update
    /// found downloaded.
    pub async fn check_now(&self) {
        self.in_background
            .check(
                Build::CURRENT,
                self.now_at_the_venue().await,
                &CheckRecordFile::in_folder(&self.folder),
                &self.updater,
                &running_place(),
            )
            .await;
    }

    /// The day and the time it is now at the venue, its time zone read again.
    async fn now_at_the_venue(&self) -> TimeAtTheStation {
        self.station_time.read_again().await;
        self.station_time.at_the_station(SystemClock.now())
    }

    /// Installs the update now, then starts the application again; a failure is said in the dialog
    /// of CPT-18.8 and becomes where the updates stand.
    pub async fn restart(&self, app: &AppHandle) {
        let place = running_place();
        match self.in_background.install_now(&self.updater, &place).await {
            Ok(()) => relaunch(app, place.bundle),
            Err(refusal) => say_the_failure(app, &refusal),
        }
    }

    /// Installs the update downloaded as the application quits, waiting for it: nothing when none
    /// is. A failure goes to the standard error, no window being left to say it.
    pub fn install_at_quit(&self) {
        let installed =
            tauri::async_runtime::block_on(self.in_background.install_at_quit(&self.updater));
        if let Some(Err(refusal)) = installed {
            eprintln!("The update was not installed at quit: {}", refusal.detail());
        }
    }
}

/// At the start of the application, once its data are open: the updates kept as its state, then,
/// off the main thread and with nothing waiting for it, the check of the feed, at most once a day
/// and only while "Rechercher automatiquement" is on, and the download of an update found, without
/// a word.
pub fn start_the_updates(app: &AppHandle, folder: PathBuf, station_time: Arc<dyn StationTime>) {
    app.manage(DesktopUpdates::new(app, folder, station_time));
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let updates = app.state::<DesktopUpdates>();
        let automatic = AutomaticCheckFile::in_folder(&updates.folder).read();
        let records = CheckRecordFile::in_folder(&updates.folder);
        let at_start = updates
            .in_background
            .at_start(
                Build::CURRENT,
                automatic,
                updates.now_at_the_venue().await,
                &records,
                &updates.updater,
                &running_place(),
            )
            .await;
        if let super::AtStart::Checked(super::UpdateStatus::Failed(refusal)) = at_start {
            eprintln!("No update at start: {}", refusal.detail());
        }
    });
}

/// "Rechercher les mises à jour…" in the menu of the application: the window of the notes, which
/// says the check under way and then its outcome, and the check itself.
pub fn check_for_updates_from_the_menu(app: &AppHandle) {
    if let Err(e) = crate::desktop::open_update_window(app) {
        eprintln!("The window of the notes of an update could not open: {e}");
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Some(updates) = app.try_state::<DesktopUpdates>() {
            updates.check_now().await;
        }
    });
}

/// Sends every window the event of the updates, so that what it shows of them is read again.
fn tell_the_windows(app: &AppHandle) {
    let script = format!("window.dispatchEvent(new Event({UPDATES_EVENT:?}))");
    for window in app.webview_windows().into_values() {
        let _ = window.eval(&script);
    }
}

/// The dialog of CPT-18.8 that says an update could not be installed, and why; what the updater
/// said goes to the standard error.
fn say_the_failure(app: &AppHandle, refusal: &UpdateRefusal) {
    eprintln!("The update failed: {}", refusal.detail());
    let mut dialog = app
        .dialog()
        .message(refusal.reason())
        .title(FAILED_TITLE)
        .kind(MessageDialogKind::Error);
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        dialog = dialog.parent(&window);
    }
    dialog.show(|_| {});
}

/// The bundle this process runs from, found as the updater finds the one it replaces, so that the
/// start again opens exactly what was replaced; the executable itself when it is in none.
fn running_place() -> RunningPlace {
    let executable = tauri::utils::platform::current_exe().unwrap_or_default();
    let bundle =
        tauri_plugin_updater::extract_path_from_executable(&executable).unwrap_or(executable);
    RunningPlace {
        on_read_only_volume: on_read_only_volume(&bundle),
        bundle,
    }
}

/// Starts the updated application once this process is gone, from the bundle the updater replaced
/// (`Relaunch`): Tauri's `restart` would open it while this one still runs, under a second Dock
/// tile. Tauri's `restart` when the bundle is no `.app` or the start cannot be handed over.
fn relaunch(app: &AppHandle, bundle: PathBuf) {
    if bundle.extension() == Some("app".as_ref()) {
        let args = relaunch_arguments(std::env::args_os().skip(1));
        match Relaunch::after_this_process(bundle, args).spawn() {
            Ok(_waiting) => {
                app.exit(0);
                return;
            }
            Err(e) => eprintln!("The start after the update could not be handed over: {e}"),
        }
    }
    app.restart();
}

/// Tauri's updater plugin, its feed and its public key read from `plugins.updater` of
/// `tauri.conf.json`. It answers the feed's release whatever its version, so that the core compares
/// it, and keeps the update it found for the download and the install that follow.
struct PluginUpdater {
    app: AppHandle,
    found: Mutex<Option<tauri_plugin_updater::Update>>,
}

impl PluginUpdater {
    fn new(app: AppHandle) -> Self {
        Self {
            app,
            found: Mutex::new(None),
        }
    }

    /// The update found by the last read of the feed, when it is of the version of `update`.
    fn found(&self, update: &Update) -> Option<tauri_plugin_updater::Update> {
        self.found
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
            .filter(|found| found.version == update.version.to_string())
    }
}

/// The client of the updater, which trusts the roots of `webpki-root-certs` alone: the verifier of
/// the system that reqwest takes otherwise, rustls-platform-verifier, calls
/// `SecTrustEvaluateWithError`, which macOS 10.13 does not have.
/// The provider of rustls's cryptography is ring's, the one the plugin installs when it reads the
/// feed, installed here too so that the client builds whatever ran before it. rustls is named:
/// the assistant's client turns on reqwest's `native-tls`, which would otherwise be the default
/// of every client of the application.
fn with_the_bundled_roots(client: reqwest::ClientBuilder) -> reqwest::ClientBuilder {
    let _ = rustls::crypto::ring::default_provider().install_default();
    client.tls_backend_rustls().tls_certs_only(bundled_roots())
}

/// The release the feed announces is answered whatever its version: `check_for_update` compares.
fn any_version(_running: Version, _announced: tauri_plugin_updater::RemoteRelease) -> bool {
    true
}

fn bundled_roots() -> Vec<reqwest::Certificate> {
    webpki_root_certs::TLS_SERVER_ROOT_CERTS
        .iter()
        .filter_map(|der| reqwest::Certificate::from_der(der).ok())
        .collect()
}

/// Whether an error of the plugin is the signature's: an archive it downloaded whose signature is
/// not of the key the application trusts, or not for the version the feed announced.
fn is_the_signature(error: &tauri_plugin_updater::Error) -> bool {
    use tauri_plugin_updater::Error;
    matches!(
        error,
        Error::Minisign(_)
            | Error::Base64(_)
            | Error::SignatureUtf8(_)
            | Error::SignedVersionMismatch { .. }
            | Error::MissingSignedVersion
    )
}

impl Updater for PluginUpdater {
    async fn newest_release(&self) -> Result<Option<Release>, String> {
        let updater = self
            .app
            .updater_builder()
            .version_comparator(any_version)
            .configure_client(with_the_bundled_roots)
            .timeout(FEED_TIMEOUT)
            .build()
            .map_err(|e| e.to_string())?;
        let found = updater.check().await.map_err(|e| e.to_string())?;
        let release = found.as_ref().map(|found| Release {
            version: found.version.clone(),
            notes: found.body.clone(),
        });
        *self.found.lock().unwrap_or_else(|e| e.into_inner()) = found;
        Ok(release)
    }

    async fn download(&self, update: &Update) -> Result<Archive, DownloadFailure> {
        let mut found = self.found(update).ok_or_else(|| {
            DownloadFailure::Failed(format!("the feed did not offer {}", update.version))
        })?;
        // The update the plugin answers carries no timeout of the check: its own.
        found.timeout = Some(DOWNLOAD_TIMEOUT);
        found
            .download(|_, _| {}, || {})
            .await
            .map(Archive)
            .map_err(|e| {
                if is_the_signature(&e) {
                    DownloadFailure::SignatureRefused(e.to_string())
                } else {
                    DownloadFailure::Failed(e.to_string())
                }
            })
    }

    async fn install(&self, update: &Update, archive: Archive) -> Result<(), String> {
        let found = self
            .found(update)
            .ok_or_else(|| format!("the feed did not offer {}", update.version))?;
        // The archive is unpacked and moved into place on a thread of its own: it may ask for the
        // password of an administrator when the folder of the application is not the person's.
        tauri::async_runtime::spawn_blocking(move || found.install(archive.0))
            .await
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_client_of_the_updater_builds_with_the_bundled_roots_alone() {
        let client = with_the_bundled_roots(reqwest::Client::builder()).build();
        assert!(client.is_ok(), "{client:?}");
    }

    #[test]
    fn the_signature_errors_of_the_plugin_are_a_signature_refused_and_the_others_a_download_failed()
    {
        use tauri_plugin_updater::Error;
        for error in [
            Error::Minisign(minisign_verify::Error::InvalidEncoding),
            Error::Base64(base64::DecodeError::InvalidByte(0, b'!')),
            Error::SignatureUtf8("an example".to_string()),
            Error::SignedVersionMismatch {
                signed: "0.1.0-rc.1".to_string(),
                announced: "0.1.0-rc.2".to_string(),
            },
            Error::MissingSignedVersion,
        ] {
            assert!(is_the_signature(&error), "{error:?}");
        }
        for error in [
            Error::Network("an example of a network failure".to_string()),
            Error::ReleaseNotFound,
            Error::Io(std::io::Error::other("an example")),
        ] {
            assert!(!is_the_signature(&error), "{error:?}");
        }
    }

    #[test]
    fn the_plugin_answers_the_release_whatever_its_version() {
        let release = |version: &str| tauri_plugin_updater::RemoteRelease {
            version: Version::parse(version).unwrap(),
            notes: None,
            pub_date: None,
            data: tauri_plugin_updater::RemoteReleaseInner::Static {
                platforms: Default::default(),
            },
        };
        let running = Version::parse("0.1.0-rc.2").unwrap();
        for announced in ["0.1.0-rc.1", "0.1.0-rc.2", "0.1.0"] {
            assert!(
                any_version(running.clone(), release(announced)),
                "{announced}"
            );
        }
    }

    #[test]
    fn the_feed_and_the_download_have_their_timeouts() {
        assert_eq!(FEED_TIMEOUT, Duration::from_secs(30));
        assert_eq!(DOWNLOAD_TIMEOUT, Duration::from_secs(600));
    }

    #[test]
    fn the_client_of_the_updater_trusts_the_bundled_roots() {
        assert!(bundled_roots().len() > 100);
        assert_eq!(
            bundled_roots().len(),
            webpki_root_certs::TLS_SERVER_ROOT_CERTS.len()
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn the_bundle_is_found_as_the_updater_finds_it() {
        use std::path::Path;
        let executable = Path::new("/Applications/Salon Exemple.app/Contents/MacOS/salon-exemple");
        assert_eq!(
            tauri_plugin_updater::extract_path_from_executable(executable).unwrap(),
            Path::new("/Applications/Salon Exemple.app")
        );
    }
}
