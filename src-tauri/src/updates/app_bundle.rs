//! The place the application runs from, after Ranch's `core/app_bundle.rs`: whether an update can
//! replace it, and how the updated application starts again under the same Dock tile.
//!
//! The updater swaps the new bundle in at the path of the running one. Tauri's `restart` then runs
//! `open -n` on it while this process is still alive, so LaunchServices starts a second instance
//! and the Dock gives it a tile of its own beside the one kept in the Dock. [`Relaunch`] hands the
//! start to a detached shell instead: it waits until this process is gone, from the kernel and from
//! LaunchServices, then opens the bundle as a click on its Dock tile would.
//!
//! A bundle on a read-only volume (the disk image) or under App Translocation (the read-only copy
//! macOS runs a quarantined application from) cannot be replaced: [`RunningPlace::read_only`] says
//! so, and `install_update` refuses before anything is downloaded.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

/// Why the place the application runs from cannot be replaced by an update.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadOnlyPlace {
    /// The application runs from a volume mounted read-only: its disk image.
    ReadOnlyVolume,
    /// macOS runs a read-only copy of it (App Translocation), until it is moved out of the folder
    /// it was downloaded to.
    Translocated,
}

/// The bundle the application runs from, and whether the volume that holds it is mounted read-only
/// (`on_read_only_volume`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunningPlace {
    pub bundle: PathBuf,
    pub on_read_only_volume: bool,
}

impl RunningPlace {
    /// Why an update cannot replace the bundle, `None` when it can. Translocation is named first:
    /// its copy is read-only too, but moving the application is what ends it.
    pub fn read_only(&self) -> Option<ReadOnlyPlace> {
        if self
            .bundle
            .components()
            .any(|part| part.as_os_str() == "AppTranslocation")
        {
            return Some(ReadOnlyPlace::Translocated);
        }
        self.on_read_only_volume
            .then_some(ReadOnlyPlace::ReadOnlyVolume)
    }
}

/// Whether the volume holding `path` is mounted read-only. `false` when it cannot be told: the
/// updater then says the failure itself. `statfs` and `MNT_RDONLY` are in every macOS.
#[cfg(target_os = "macos")]
pub fn on_read_only_volume(path: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt;
    let Ok(c_path) = std::ffi::CString::new(path.as_os_str().as_bytes()) else {
        return false;
    };
    let mut volume = std::mem::MaybeUninit::<libc::statfs>::uninit();
    // SAFETY: `c_path` ends with its NUL and outlives the call; `volume` is read only once
    // `statfs` has filled it.
    if unsafe { libc::statfs(c_path.as_ptr(), volume.as_mut_ptr()) } != 0 {
        return false;
    }
    // SAFETY: `statfs` answered 0, so it filled `volume`.
    let volume = unsafe { volume.assume_init() };
    mounted_read_only(volume.f_flags)
}

/// Whether the flags of a mount, as `statfs` gives them, say it read-only.
#[cfg(target_os = "macos")]
fn mounted_read_only(flags: u32) -> bool {
    u64::from(flags) & libc::MNT_RDONLY as u64 != 0
}

/// Off macOS the application is never installed: no volume is said read-only.
#[cfg(not(target_os = "macos"))]
pub fn on_read_only_volume(_path: &Path) -> bool {
    false
}

/// The arguments the application is opened again with: its own, without a `-psn_...`, the serial
/// number of the process that LaunchServices may give an application it starts, and gives anew.
pub fn relaunch_arguments(arguments: impl IntoIterator<Item = OsString>) -> Vec<OsString> {
    arguments
        .into_iter()
        .filter(|argument| !argument.to_string_lossy().starts_with("-psn_"))
        .collect()
}

/// `$1` the process to outlive, `$2` how many tenths of a second to wait for it at most, `$3` the
/// opener, `$4` the bundle, the rest the application's arguments.
///
/// The process must be gone from LaunchServices too (`lsappinfo` lists the applications it knows;
/// absent, it reads as gone): until then the Dock still holds its tile for the old process. A plain
/// `open` then starts the application as a click on that tile does. If the old process outlives the
/// wait, `open -n` starts the update anyway rather than only bringing the old one forward: two
/// tiles beat no application.
const RELAUNCH_SCRIPT: &str = r#"pid=$1 tenths=$2 opener=$3 bundle=$4
shift 4
while [ "$tenths" -gt 0 ]; do
  if ! kill -0 "$pid" 2>/dev/null && [ -z "$(/usr/bin/lsappinfo find pid="$pid" 2>/dev/null)" ]; then
    exec "$opener" "$bundle" --args "$@"
  fi
  /bin/sleep 0.1
  tenths=$((tenths - 1))
done
exec "$opener" -n "$bundle" --args "$@"
"#;

/// Starting the application at `bundle` again once the process `pid` has exited.
#[derive(Debug, Clone)]
pub struct Relaunch {
    pub pid: u32,
    pub bundle: PathBuf,
    pub args: Vec<OsString>,
    pub opener: PathBuf,
    pub max_wait: Duration,
}

impl Relaunch {
    /// This process, opened again from `bundle` with `args` by LaunchServices. Thirty seconds
    /// cover a slow quit with room to spare.
    pub fn after_this_process(bundle: PathBuf, args: Vec<OsString>) -> Self {
        Self {
            pid: std::process::id(),
            bundle,
            args,
            opener: PathBuf::from("/usr/bin/open"),
            max_wait: Duration::from_secs(30),
        }
    }

    /// The detached shell that waits, then opens. Its own process group and no standard input or
    /// output, so nothing of this process (a signal to its group, a closed pipe) stops it once this
    /// process has exited.
    pub fn command(&self) -> Command {
        let tenths = (self.max_wait.as_millis() / 100).max(1);
        let mut command = Command::new("/bin/sh");
        command
            .arg("-c")
            .arg(RELAUNCH_SCRIPT)
            .arg("comptoir-relaunch")
            .arg(self.pid.to_string())
            .arg(tenths.to_string())
            .arg(&self.opener)
            .arg(&self.bundle)
            .args(&self.args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            command.process_group(0);
        }
        command
    }

    /// Starts the shell. The caller exits right after, so the child is never waited for: launchd
    /// adopts it.
    pub fn spawn(&self) -> std::io::Result<Child> {
        self.command().spawn()
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::os::unix::fs::PermissionsExt;
    use std::time::Instant;

    use semver::Version;

    use super::*;
    use crate::updates::testing::{Asked, UpdaterStandIn};
    use crate::updates::{Update, UpdateRefusal, install_update};

    fn place(bundle: &str, on_read_only_volume: bool) -> RunningPlace {
        RunningPlace {
            bundle: PathBuf::from(bundle),
            on_read_only_volume,
        }
    }

    fn an_update() -> Update {
        Update {
            version: Version::parse("0.1.0-rc.2").unwrap(),
            notes: None,
        }
    }

    #[tokio::test]
    async fn ac3_from_the_disk_image_or_translocated_the_install_is_refused_before_any_download() {
        let running = Version::parse("0.1.0-rc.1").unwrap();
        for (from, read_only) in [
            (
                place("/Volumes/Salon Exemple/Salon Exemple.app", true),
                ReadOnlyPlace::ReadOnlyVolume,
            ),
            (
                place(
                    "/private/var/folders/x1/abc/T/AppTranslocation/0F2E-41C1/d/Salon Exemple.app",
                    true,
                ),
                ReadOnlyPlace::Translocated,
            ),
            (
                place(
                    "/private/var/folders/x1/abc/T/AppTranslocation/0F2E-41C1/d/Salon Exemple.app",
                    false,
                ),
                ReadOnlyPlace::Translocated,
            ),
        ] {
            let updater = UpdaterStandIn::announcing("0.1.0-rc.2", None);
            let answered = install_update(&updater, &running, &from, &an_update()).await;
            assert_eq!(
                answered,
                Err(UpdateRefusal::ReadOnlyPlace(read_only)),
                "{from:?}"
            );
            assert_eq!(updater.asked(), [], "{from:?}");
        }
    }

    #[tokio::test]
    async fn from_applications_the_install_downloads_then_installs() {
        let running = Version::parse("0.1.0-rc.1").unwrap();
        let updater = UpdaterStandIn::announcing("0.1.0-rc.2", None);
        let answered = install_update(
            &updater,
            &running,
            &place("/Applications/Salon Exemple.app", false),
            &an_update(),
        )
        .await;
        assert_eq!(answered, Ok(()));
        assert_eq!(
            updater.asked(),
            [
                Asked::Download("0.1.0-rc.2".to_string()),
                Asked::Install("0.1.0-rc.2".to_string())
            ]
        );
    }

    #[test]
    fn a_bundle_in_a_folder_of_applications_can_be_replaced() {
        assert_eq!(
            place("/Applications/Salon Exemple.app", false).read_only(),
            None
        );
        assert_eq!(
            place("/Users/example/Applications/Salon Exemple.app", false).read_only(),
            None
        );
        // An application kept on a writable external disk updates as any other.
        assert_eq!(
            place("/Volumes/Example/Applications/Salon Exemple.app", false).read_only(),
            None
        );
    }

    /// The flag is read from flags as `statfs` gives them, whatever the version of macOS: the
    /// system volume is mounted read-only only from macOS 10.15, so no folder is read-only on
    /// every Mac the application supports.
    #[cfg(target_os = "macos")]
    #[test]
    fn a_mount_is_read_only_by_its_flag_and_the_temporary_folder_is_not() {
        let read_only = libc::MNT_RDONLY as u32;
        let local = libc::MNT_LOCAL as u32;
        assert!(mounted_read_only(read_only));
        assert!(mounted_read_only(read_only | local));
        assert!(!mounted_read_only(local));
        assert!(!mounted_read_only(0));
        assert!(!on_read_only_volume(&std::env::temp_dir()));
        assert!(!on_read_only_volume(Path::new("/nowhere/at/all")));
    }

    #[test]
    fn the_application_is_opened_again_without_the_serial_number_launch_services_gave_it() {
        let arguments = ["-psn_0_12345", "an example", "-psn_example"].map(OsString::from);
        assert_eq!(
            relaunch_arguments(arguments),
            [OsString::from("an example")]
        );
        assert_eq!(relaunch_arguments(Vec::new()), Vec::<OsString>::new());
    }

    /// An opener that writes its arguments, one per line. `printf`, not `echo`: dash's `echo`
    /// takes the `-n` it is given for an option.
    fn fake_opener(folder: &Path) -> (PathBuf, PathBuf) {
        let log = folder.join("opened");
        let opener = folder.join("open");
        std::fs::write(
            &opener,
            format!(
                "#!/bin/sh\nfor a in \"$@\"; do printf '%s\\n' \"$a\"; done > '{log}.tmp'\nmv '{log}.tmp' '{log}'\n",
                log = log.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&opener, std::fs::Permissions::from_mode(0o755)).unwrap();
        (opener, log)
    }

    fn wait_for(path: &Path, limit: Duration) -> Option<String> {
        let start = Instant::now();
        while start.elapsed() < limit {
            if let Ok(text) = std::fs::read_to_string(path) {
                return Some(text);
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        None
    }

    #[test]
    fn the_application_is_opened_once_the_old_process_is_gone_without_a_new_instance() {
        let folder = tempfile::tempdir().unwrap();
        let (opener, log) = fake_opener(folder.path());
        // The old application: a process that lives a while, reaped by a thread as launchd would.
        let mut old = Command::new("/bin/sleep").arg("0.6").spawn().unwrap();
        let pid = old.id();
        let reaper = std::thread::spawn(move || {
            old.wait().unwrap();
            Instant::now()
        });
        let relaunch = Relaunch {
            pid,
            bundle: PathBuf::from("/Applications/Salon Exemple.app"),
            args: vec!["an example".into()],
            opener,
            max_wait: Duration::from_secs(20),
        };
        let mut shell = relaunch.spawn().unwrap();

        let opened = wait_for(&log, Duration::from_secs(10)).expect("the opener ran");
        let seen_at = Instant::now();
        let gone_at = reaper.join().unwrap();
        assert!(
            seen_at >= gone_at,
            "opened only after the old process exited"
        );
        assert_eq!(
            opened.lines().collect::<Vec<_>>(),
            ["/Applications/Salon Exemple.app", "--args", "an example"],
            "a plain open, so the Dock gives the application its own tile"
        );
        assert!(shell.wait().unwrap().success());
    }

    #[test]
    fn the_application_is_not_opened_while_the_old_process_runs() {
        let folder = tempfile::tempdir().unwrap();
        let (opener, log) = fake_opener(folder.path());
        let mut old = Command::new("/bin/sleep").arg("30").spawn().unwrap();
        let relaunch = Relaunch {
            pid: old.id(),
            bundle: PathBuf::from("/Applications/Salon Exemple.app"),
            args: vec![],
            opener,
            max_wait: Duration::from_secs(20),
        };
        let mut shell = relaunch.spawn().unwrap();
        assert_eq!(wait_for(&log, Duration::from_millis(800)), None);
        old.kill().unwrap();
        old.wait().unwrap();
        assert!(wait_for(&log, Duration::from_secs(10)).is_some());
        assert!(shell.wait().unwrap().success());
    }

    #[test]
    fn an_old_process_that_outlives_the_wait_still_gets_the_update_started() {
        let folder = tempfile::tempdir().unwrap();
        let (opener, log) = fake_opener(folder.path());
        let mut old = Command::new("/bin/sleep").arg("30").spawn().unwrap();
        let relaunch = Relaunch {
            pid: old.id(),
            bundle: PathBuf::from("/Applications/Salon Exemple.app"),
            args: vec![],
            opener,
            max_wait: Duration::from_millis(300),
        };
        let mut shell = relaunch.spawn().unwrap();
        let opened = wait_for(&log, Duration::from_secs(10)).expect("the opener ran");
        assert_eq!(
            opened.lines().collect::<Vec<_>>(),
            ["-n", "/Applications/Salon Exemple.app", "--args"]
        );
        assert!(shell.wait().unwrap().success());
        old.kill().unwrap();
        old.wait().unwrap();
    }

    #[test]
    fn this_process_is_opened_again_by_launch_services() {
        let relaunch =
            Relaunch::after_this_process(PathBuf::from("/Applications/Salon Exemple.app"), vec![]);
        assert_eq!(relaunch.pid, std::process::id());
        assert_eq!(relaunch.opener, Path::new("/usr/bin/open"));
        assert!(relaunch.max_wait >= Duration::from_secs(10));
    }
}
