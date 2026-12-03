//! The start of the application on data it cannot open: a database a newer version wrote, a
//! folder the system refuses to write. Stand-ins of the dialog and of the exit record what the
//! application shows and asks; the files are compared before and after.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use comptoir_journal::StationId;
use comptoir_lib::PRODUCT_NAME;
use comptoir_lib::startup::{
    self, Build, DataFolderRefusal, Exit, REFUSAL_EXIT_CODE, Refusal, RefusalDialog,
};
use comptoir_sqlite::{DATABASE_FILE, Database};
use tempfile::TempDir;

/// A migration version far above any Comptoir will ship: the mark of a newer version.
const NEWER_SCHEMA: i64 = 99_999_999_999_999;

/// The dialog as a person would close it at once, recording what it was given.
#[derive(Default)]
struct DialogStandIn {
    shown: Mutex<Vec<Refusal>>,
}

impl RefusalDialog for DialogStandIn {
    fn show(&self, refusal: &Refusal, closed: Box<dyn FnOnce() + Send>) {
        self.shown.lock().expect("the dialog").push(refusal.clone());
        closed();
    }
}

/// The exit, recording the status asked.
#[derive(Clone, Default)]
struct ExitStandIn {
    asked: Arc<Mutex<Vec<i32>>>,
}

impl Exit for ExitStandIn {
    fn exit(&self, code: i32) {
        self.asked.lock().expect("the exit").push(code);
    }
}

/// Every file under a folder, with its bytes, sorted by path.
fn contents_of(folder: &Path) -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<(String, Vec<u8>)> = std::fs::read_dir(folder)
        .expect("the folder of the test")
        .map(|entry| {
            let entry = entry.expect("a file of the folder");
            let bytes = std::fs::read(entry.path()).expect("the file");
            (entry.file_name().to_string_lossy().into_owned(), bytes)
        })
        .collect();
    files.sort();
    files
}

/// A database whose applied migrations include one this version does not know.
async fn database_of_a_newer_version(folder: &Path) {
    let database = Database::open(folder).await.expect("the database opens");
    sqlx::query(
        "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time) \
         VALUES (?, 'an example of a newer migration', 1, x'00', 0)",
    )
    .bind(NEWER_SCHEMA)
    .execute(database.pool())
    .await
    .expect("the newer migration is recorded");
    database.close().await;
}

#[tokio::test]
async fn ac4_a_database_a_newer_version_wrote_is_refused_in_the_dialog_the_exit_asked_and_the_file_unchanged()
 {
    let folder = TempDir::new().expect("a temporary folder");
    database_of_a_newer_version(folder.path()).await;
    let before = contents_of(folder.path());
    let dialog = DialogStandIn::default();
    let exit = ExitStandIn::default();

    let opened = startup::open_data(folder.path(), &dialog, exit.clone()).await;

    assert!(opened.is_none(), "the database of a newer version opened");
    let shown = dialog.shown.lock().expect("the dialog").clone();
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert!(
        shown[0].reason.contains(&format!(
            "Une version plus récente de {PRODUCT_NAME} les a écrites"
        )),
        "{}",
        shown[0].reason
    );
    assert!(
        shown[0]
            .reason
            .contains(&folder.path().display().to_string()),
        "{}",
        shown[0].reason
    );
    assert_eq!(
        *exit.asked.lock().expect("the exit"),
        vec![REFUSAL_EXIT_CODE]
    );
    assert_eq!(contents_of(folder.path()), before);
    assert!(before.iter().any(|(name, _)| name == DATABASE_FILE));
}

#[cfg(unix)]
#[tokio::test]
async fn ac4_a_folder_that_cannot_be_written_is_refused_in_the_dialog_the_exit_asked_and_nothing_written()
 {
    use std::os::unix::fs::PermissionsExt;
    let parent = TempDir::new().expect("a temporary folder");
    let folder = parent.path().join("data");
    std::fs::create_dir(&folder).expect("the folder of the data");
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o500))
        .expect("the folder read-only");
    // A process that may write anyway (root) is not stopped by the mode: the case cannot be made.
    let probe = folder.join("an-example-probe");
    if std::fs::write(&probe, b"").is_ok() {
        std::fs::remove_file(&probe).expect("the probe removed");
        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o700))
            .expect("the folder writable again, to be removed");
        eprintln!(
            "skipped: this process writes in a folder of mode 0500 (it runs as root), so the folder cannot be refused to it"
        );
        return;
    }
    let dialog = DialogStandIn::default();
    let exit = ExitStandIn::default();

    let opened = startup::open_data(&folder, &dialog, exit.clone()).await;

    let left = contents_of(&folder);
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o700))
        .expect("the folder writable again, to be removed");
    assert!(opened.is_none(), "a database opened in a read-only folder");
    let shown = dialog.shown.lock().expect("the dialog").clone();
    assert_eq!(shown.len(), 1, "{shown:?}");
    let database = folder.join(DATABASE_FILE);
    assert!(
        shown[0].reason.starts_with(&format!(
            "Le système refuse de créer {} ou de le réserver à ton seul compte : ",
            database.display()
        )),
        "{}",
        shown[0].reason
    );
    assert!(
        shown[0].reason.contains("Permission denied"),
        "{}",
        shown[0].reason
    );
    assert!(
        shown[0]
            .reason
            .ends_with(&format!("\n\nDossier : {}", folder.display())),
        "{}",
        shown[0].reason
    );
    assert_eq!(
        *exit.asked.lock().expect("the exit"),
        vec![REFUSAL_EXIT_CODE]
    );
    assert_eq!(left, Vec::new());
}

#[tokio::test]
async fn a_database_that_opens_shows_no_dialog_and_asks_no_exit() {
    let folder = TempDir::new().expect("a temporary folder");
    let dialog = DialogStandIn::default();
    let exit = ExitStandIn::default();

    let opened = startup::open_data(&folder.path().join("data"), &dialog, exit.clone()).await;

    let Some(opened) = opened else {
        panic!("the database did not open");
    };
    let kept: String = sqlx::query_scalar("SELECT id FROM station")
        .fetch_one(opened.database.pool())
        .await
        .expect("the station the database holds");
    opened.database.close().await;
    assert_eq!(
        opened.station,
        StationId::new(kept.parse().expect("an identifier"))
    );
    assert_eq!(dialog.shown.lock().expect("the dialog").len(), 0);
    assert_eq!(exit.asked.lock().expect("the exit").len(), 0);
}

/// An example of the application's own folder, as Tauri resolves it on macOS, for a fictional
/// identifier.
const OWN_FOLDER: &str = "/Users/example/Library/Application Support/com.example.comptoir-exemple";

#[test]
fn a_release_takes_the_folder_of_the_application_whatever_the_environment_names() {
    let own = Path::new(OWN_FOLDER);

    for named in [None, Some("/tmp/an-example-folder".into())] {
        assert_eq!(
            startup::data_folder(Build::Release, named, own),
            Ok(own.to_path_buf())
        );
    }
}

#[test]
fn a_development_build_without_a_named_folder_takes_the_development_folder_beside_the_application_s()
 {
    let own = Path::new(OWN_FOLDER);

    for named in [None, Some("".into())] {
        assert_eq!(
            startup::data_folder(Build::Development, named, own),
            Ok(PathBuf::from(
                "/Users/example/Library/Application Support/com.example.comptoir-exemple.dev"
            ))
        );
    }
}

#[test]
fn a_development_build_takes_the_absolute_folder_the_environment_names() {
    let named = TempDir::new().expect("a temporary folder");

    let folder = startup::data_folder(
        Build::Development,
        Some(named.path().into()),
        Path::new(OWN_FOLDER),
    );

    assert_eq!(folder, Ok(named.path().to_path_buf()));
}

#[test]
fn a_development_build_refuses_a_relative_folder_named_by_the_environment() {
    let folder = startup::data_folder(
        Build::Development,
        Some("an-example-folder".into()),
        Path::new(OWN_FOLDER),
    );

    assert_eq!(
        folder,
        Err(DataFolderRefusal::Relative(PathBuf::from(
            "an-example-folder"
        )))
    );
}
