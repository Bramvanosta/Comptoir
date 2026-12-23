//! The start of the application on data it cannot open: a database a newer version wrote, a
//! folder the system refuses to write. Stand-ins of the dialog and of the exit record what the
//! application shows and asks; the files are compared before and after. And the venue the core
//! makes at the opening of a database that has none (CPT-12.5 AC1), the system's time zone given.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use comptoir_journal::StationId;
use comptoir_kernel::TimeZone;
use comptoir_lib::PRODUCT_NAME;
use comptoir_lib::adapters::UuidV7Generator;
use comptoir_lib::startup::{
    self, Build, DataFolderRefusal, Exit, OpenedData, REFUSAL_EXIT_CODE, Refusal, RefusalDialog,
};
use comptoir_lib::venue::MADE_AT_THE_OPENING;
use comptoir_profitability::{Venue, VenueReading};
use comptoir_sqlite::{DATABASE_FILE, Database, SqliteReadUnit};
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

fn zone(name: &str) -> TimeZone {
    TimeZone::parse(name).expect("an example zone")
}

/// The data of `folder` opened as the application opens them, the system in `system_zone`.
async fn opened_in(folder: &Path, system_zone: &str) -> OpenedData {
    let dialog = DialogStandIn::default();
    let opened =
        startup::open_data_in(folder, &zone(system_zone), &dialog, ExitStandIn::default()).await;
    assert_eq!(dialog.shown.lock().expect("the dialog").len(), 0);
    opened.expect("the data open")
}

/// The venue the database holds.
async fn venue_of(database: &Database) -> Option<Venue> {
    SqliteReadUnit::new(database.pool().clone())
        .find_venue()
        .await
        .expect("the venue reads")
}

/// The entries of the venue: their action, actor kind and name, station, and fields.
async fn entries_of_the_venue(
    database: &Database,
) -> Vec<(String, String, Option<String>, String, String)> {
    sqlx::query_as(
        "SELECT action, actor_kind, actor_name, station_id, fields FROM change_entry \
         WHERE object_kind = 'venue' ORDER BY recording_number",
    )
    .fetch_all(database.pool())
    .await
    .expect("the entries")
}

#[tokio::test]
async fn ac1_a_database_without_a_venue_opened_in_paris_gets_one_there_subject_to_vat_without_a_name_its_entry_naming_the_system()
 {
    let folder = TempDir::new().expect("a temporary folder");
    // A database of M1: a station, no venue.
    let older = Database::open(folder.path()).await.expect("the database");
    let station = older.station(&UuidV7Generator).await.expect("the station");
    older.close().await;

    let opened = opened_in(folder.path(), "Europe/Paris").await;

    assert_eq!(opened.station, station);
    let venue = venue_of(&opened.database).await.expect("a venue made");
    assert_eq!(venue.time_zone().name(), "Europe/Paris");
    assert!(venue.is_subject_to_vat());
    assert_eq!(venue.name(), None);
    let entries = entries_of_the_venue(&opened.database).await;
    let station_id = station.uuid().hyphenated().to_string();
    assert_eq!(entries.len(), 1);
    let (action, actor_kind, actor_name, entry_station, fields) = &entries[0];
    assert_eq!(
        (
            action.as_str(),
            actor_kind.as_str(),
            actor_name.as_deref(),
            entry_station
        ),
        ("created", "system", Some(MADE_AT_THE_OPENING), &station_id)
    );
    let fields: serde_json::Value = serde_json::from_str(fields).expect("the fields");
    assert_eq!(
        fields,
        serde_json::json!([
            { "name": "name", "after": null },
            { "name": "timeZone", "after": "Europe/Paris" },
            { "name": "subjectToVat", "after": true },
            { "name": "logo", "after": null },
            { "name": "colour", "after": null }
        ])
    );
    opened.database.close().await;
}

#[tokio::test]
async fn ac1_a_second_opening_or_the_system_moved_to_another_zone_changes_nothing() {
    let folder = TempDir::new().expect("a temporary folder");
    let first = opened_in(folder.path(), "Europe/Paris").await;
    let venue = venue_of(&first.database).await;
    let entries = entries_of_the_venue(&first.database).await;
    first.database.close().await;

    let second = opened_in(folder.path(), "Europe/Paris").await;
    assert_eq!(venue_of(&second.database).await, venue);
    assert_eq!(entries_of_the_venue(&second.database).await, entries);
    second.database.close().await;

    let moved = opened_in(folder.path(), "America/Montreal").await;
    assert_eq!(venue_of(&moved.database).await, venue);
    assert_eq!(entries_of_the_venue(&moved.database).await, entries);
    moved.database.close().await;
}
