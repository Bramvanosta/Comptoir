//! The updates in the desktop shell: Tauri's updater plugin behind the port [`Updater`], the dialog
//! that offers an update and the one that says it failed, and the start again under the same Dock
//! tile.

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

use semver::Version;
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};
use tauri_plugin_updater::UpdaterExt;

use super::{
    Archive, AtStart, CheckDayFile, DownloadFailure, FAILED_TITLE, INSTALL_BUTTON, LATER_BUTTON,
    OFFER_TITLE, Relaunch, Release, RunningPlace, Update, Updater, check_at_start, install_update,
    offer_message, on_read_only_volume, relaunch_arguments,
};
use crate::adapters::{SystemClock, SystemStationTime};
use crate::startup::Build;

/// The label of the window the dialogs are attached to.
const MAIN_WINDOW: &str = "main";

/// How long the read of the feed may take, a small JSON file: past it, the next start asks again.
const FEED_TIMEOUT: Duration = Duration::from_secs(30);

/// How long the download of the archive may take, some tens of megabytes on a slow line. No
/// progress is shown meanwhile (D0 has no screen for it): past it, the dialog says it failed.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(10 * 60);

/// At the start of the application, once its data are open: the check of the feed, at most once a
/// day, and the dialog that offers an update found. Off the main thread; nothing waits for it.
pub fn check_for_an_update_at_start(app: AppHandle, data_folder: PathBuf) {
    tauri::async_runtime::spawn(async move {
        let updater = PluginUpdater::new(app.clone());
        let running = app.package_info().version.clone();
        let station_time = SystemStationTime::new(SystemClock);
        let days = CheckDayFile::in_folder(&data_folder);
        match check_at_start(Build::CURRENT, &station_time, &days, &updater, &running).await {
            AtStart::Offer(update) => offer(&app, &updater, &running, &update).await,
            AtStart::FeedUnreadable(said) => eprintln!("No update check: {said}"),
            AtStart::Off | AtStart::CheckedToday | AtStart::UpToDate => {}
        }
    });
}

/// The dialog that offers `update`; on a press on "Installer et redémarrer", the install, then the
/// start again, or the dialog that says why it failed.
async fn offer(app: &AppHandle, updater: &PluginUpdater, running: &Version, update: &Update) {
    if !install_confirmed(app, offer_message(update)).await {
        return;
    }
    let place = running_place();
    match install_update(updater, running, &place, update).await {
        Ok(()) => relaunch(app, place.bundle),
        Err(refusal) => {
            eprintln!(
                "The update to {} failed: {}",
                update.version,
                refusal.detail()
            );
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
    }
}

/// Whether the alert that offers the update was answered by a press on "Installer et redémarrer".
/// Through rfd rather than the dialog plugin, which maps an outcome that is no click to its second
/// button: only a press on that button installs. "Plus tard" is given first, the default button of
/// an alert of macOS (Return), so that a key pressed in the window as the alert opens installs
/// nothing.
async fn install_confirmed(app: &AppHandle, message: String) -> bool {
    let (answer, answered) = tokio::sync::oneshot::channel();
    let handle = app.clone();
    let shown = app.run_on_main_thread(move || {
        let mut dialog = rfd::AsyncMessageDialog::new()
            .set_level(rfd::MessageLevel::Info)
            .set_title(OFFER_TITLE)
            .set_description(message)
            .set_buttons(rfd::MessageButtons::OkCancelCustom(
                LATER_BUTTON.to_string(),
                INSTALL_BUTTON.to_string(),
            ));
        if let Some(window) = handle.get_webview_window(MAIN_WINDOW) {
            dialog = dialog.set_parent(&window);
        }
        let pressed = dialog.show();
        std::thread::spawn(move || {
            let _ = answer.send(tauri::async_runtime::block_on(pressed));
        });
    });
    shown.is_ok()
        && answered
            .await
            .is_ok_and(|pressed| install_pressed(&pressed))
}

/// Whether the alert was answered by a press on "Installer et redémarrer": any other outcome, the
/// other button or a result rfd gives for no click, leaves the update.
fn install_pressed(pressed: &rfd::MessageDialogResult) -> bool {
    matches!(pressed, rfd::MessageDialogResult::Custom(label) if label == INSTALL_BUTTON)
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
    fn only_a_press_on_installer_et_redemarrer_installs() {
        use rfd::MessageDialogResult::{Cancel, Custom, No, Ok, Yes};
        assert!(install_pressed(&Custom(
            "Installer et redémarrer".to_string()
        )));
        for pressed in [
            Custom("Plus tard".to_string()),
            Custom("Example: another label".to_string()),
            Custom(String::new()),
            Cancel,
            Ok,
            Yes,
            No,
        ] {
            assert!(!install_pressed(&pressed), "{pressed:?} installs");
        }
    }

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
