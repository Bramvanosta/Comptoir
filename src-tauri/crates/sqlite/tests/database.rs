//! The opening of `comptoir.db` against a real SQLite file: its settings, the copy kept before
//! migrations run, the refusal of a database a newer version wrote. The migrations are the
//! example ones of tests/fixtures/migrations, taken whole or in part to stand for a version of
//! Comptoir.

use std::path::Path;

use comptoir_sqlite::{
    DATABASE_FILE, Database, Durability, MIGRATIONS, OpenCurrentError, OpenError, Schema,
};
use sqlx::SqlitePool;
use sqlx::migrate::Migrator;
use sqlx::sqlite::SqliteConnectOptions;
use tempfile::TempDir;

/// Three example migrations: an example table, a column added to it, a second table.
static EXAMPLE_MIGRATIONS: Migrator = sqlx::migrate!("./tests/fixtures/migrations");

/// A version of Comptoir that knows the first `count` example migrations.
fn version_knowing(count: usize) -> Migrator {
    Migrator::with_migrations(EXAMPLE_MIGRATIONS.iter().take(count).cloned().collect())
}

/// A version of Comptoir that knows the example migrations of these versions alone.
fn version_with(versions: &[i64]) -> Migrator {
    Migrator::with_migrations(
        EXAMPLE_MIGRATIONS
            .iter()
            .filter(|m| versions.contains(&m.version))
            .cloned()
            .collect(),
    )
}

/// The files of a folder, sorted.
fn files_of(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .expect("the folder of the test")
        .map(|entry| {
            entry
                .expect("a file of the folder")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

/// A setting of a connection of the pool, as SQLite answers it.
async fn setting(database: &Database, query: &'static str) -> String {
    let (value,): (String,) = sqlx::query_as(query)
        .fetch_one(database.pool())
        .await
        .expect("the setting");
    value
}

async fn applied_versions(database: &Database) -> Vec<i64> {
    sqlx::query_scalar("SELECT version FROM _sqlx_migrations ORDER BY version")
        .fetch_all(database.pool())
        .await
        .expect("the migrations applied")
}

async fn tables(database: &Database) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name LIKE 'example_%' ORDER BY name",
    )
    .fetch_all(database.pool())
    .await
    .expect("the tables")
}

// The application opens its database with `Durability::Full`, which a release build always takes
// (src/lib.rs tests `Durability::of_this_process`); the tests of the settings ask it explicitly, so
// they hold whatever durability the tests run with.
#[tokio::test]
async fn ac1_an_empty_folder_gets_comptoir_db_in_wal_with_foreign_keys_and_full_syncs() {
    let folder = TempDir::new().expect("a temporary folder");
    let database = Database::open_durably(folder.path(), &version_knowing(3), Durability::Full)
        .await
        .expect("the database opens");

    assert!(folder.path().join(DATABASE_FILE).is_file());
    let journal_mode = "SELECT journal_mode FROM pragma_journal_mode()";
    let foreign_keys = "SELECT CAST(foreign_keys AS TEXT) FROM pragma_foreign_keys()";
    let synchronous = "SELECT CAST(synchronous AS TEXT) FROM pragma_synchronous()";
    assert_eq!(setting(&database, journal_mode).await, "wal");
    assert_eq!(setting(&database, foreign_keys).await, "1");
    // 2 is FULL.
    assert_eq!(setting(&database, synchronous).await, "2");
    // On macOS, fsync leaves the writes in the drive's cache: F_FULLFSYNC flushes it.
    let fullfsync = "SELECT CAST(fullfsync AS TEXT) FROM pragma_fullfsync()";
    let checkpoint_fullfsync =
        "SELECT CAST(checkpoint_fullfsync AS TEXT) FROM pragma_checkpoint_fullfsync()";
    assert_eq!(setting(&database, fullfsync).await, "1");
    assert_eq!(setting(&database, checkpoint_fullfsync).await, "1");
    assert_eq!(applied_versions(&database).await, [1, 2, 3]);
    assert_eq!(tables(&database).await, ["example_note", "example_tag"]);
}

#[cfg(debug_assertions)]
#[tokio::test]
async fn without_the_flush_of_the_drives_cache_a_test_database_keeps_every_other_setting() {
    let folder = TempDir::new().expect("a temporary folder");
    let database = Database::open_durably(
        folder.path(),
        &version_knowing(3),
        Durability::WithoutDriveCacheFlush,
    )
    .await
    .expect("the database opens");

    add_note(&database, "An example note").await;
    let settings = [
        ("SELECT journal_mode FROM pragma_journal_mode()", "wal"),
        (
            "SELECT CAST(foreign_keys AS TEXT) FROM pragma_foreign_keys()",
            "1",
        ),
        (
            "SELECT CAST(synchronous AS TEXT) FROM pragma_synchronous()",
            "2",
        ),
        (
            "SELECT CAST(fullfsync AS TEXT) FROM pragma_fullfsync()",
            "0",
        ),
        (
            "SELECT CAST(checkpoint_fullfsync AS TEXT) FROM pragma_checkpoint_fullfsync()",
            "0",
        ),
    ];
    for (query, value) in settings {
        assert_eq!(setting(&database, query).await, value, "{query}");
    }
    // The journal is a real file beside the database.
    assert!(files_of(folder.path()).contains(&format!("{DATABASE_FILE}-wal")));
}

#[tokio::test]
async fn ac1_opened_again_nothing_changes() {
    let folder = TempDir::new().expect("a temporary folder");
    let migrations = version_knowing(3);
    let database = Database::open_with(folder.path(), &migrations)
        .await
        .expect("the database opens");
    add_note(&database, "An example note").await;
    let migrated = migration_rows(&database).await;
    database.close().await;
    let files = files_of(folder.path());

    let database = Database::open_with(folder.path(), &migrations)
        .await
        .expect("the database opens again");

    assert_eq!(migration_rows(&database).await, migrated);
    assert_eq!(notes(&database).await, ["An example note"]);
    database.close().await;
    assert_eq!(files_of(folder.path()), files);
}

#[tokio::test]
async fn ac1_the_migrations_of_comptoir_apply_to_an_empty_folder() {
    let folder = TempDir::new().expect("a temporary folder");
    let database = Database::open(folder.path())
        .await
        .expect("the database opens");

    let known: Vec<i64> = MIGRATIONS.iter().map(|m| m.version).collect();
    assert_eq!(applied_versions(&database).await, known);
}

#[tokio::test]
async fn ac2_a_database_with_migrations_pending_is_copied_as_it_was_before_they_run() {
    let folder = TempDir::new().expect("a temporary folder");
    let database = Database::open_with(folder.path(), &version_knowing(1))
        .await
        .expect("the database opens at schema 1");
    add_note(&database, "An example note").await;
    database.close().await;

    let database = Database::open_with(folder.path(), &version_knowing(3))
        .await
        .expect("the database opens at schema 3");
    database.close().await;

    let backup = format!("{DATABASE_FILE}.bak-schema-1");
    assert!(files_of(folder.path()).contains(&backup));
    assert!(
        !files_of(folder.path())
            .iter()
            .any(|f| f.ends_with(".partial"))
    );
    let copy = SqlitePool::connect_with(
        SqliteConnectOptions::new()
            .filename(folder.path().join(&backup))
            .read_only(true),
    )
    .await
    .expect("the backup opens");
    let versions: Vec<i64> = sqlx::query_scalar("SELECT version FROM _sqlx_migrations")
        .fetch_all(&copy)
        .await
        .expect("the migrations of the backup");
    assert_eq!(versions, [1]);
    let columns: Vec<String> =
        sqlx::query_scalar("SELECT name FROM pragma_table_info('example_note') ORDER BY cid")
            .fetch_all(&copy)
            .await
            .expect("the columns of the backup");
    assert_eq!(columns, ["id", "text"]);
    let texts: Vec<String> = sqlx::query_scalar("SELECT text FROM example_note")
        .fetch_all(&copy)
        .await
        .expect("the notes of the backup");
    assert_eq!(texts, ["An example note"]);
    copy.close().await;
}

#[tokio::test]
async fn ac2_a_migration_pending_below_the_newest_applied_is_also_backed_up_before_it_runs() {
    let folder = TempDir::new().expect("a temporary folder");
    let database = Database::open_with(folder.path(), &version_with(&[1, 3]))
        .await
        .expect("the database opens with the migrations 1 and 3");
    database.close().await;

    let database = Database::open_with(folder.path(), &version_knowing(3))
        .await
        .expect("the database opens with the migrations 1, 2 and 3");
    assert_eq!(applied_versions(&database).await, [1, 2, 3]);
    database.close().await;

    assert!(
        files_of(folder.path()).contains(&format!("{DATABASE_FILE}.bak-schema-3")),
        "{:?}",
        files_of(folder.path())
    );
}

#[tokio::test]
async fn ac2_a_copy_a_crash_cut_short_is_replaced_by_a_whole_backup() {
    let folder = TempDir::new().expect("a temporary folder");
    let database = Database::open_with(folder.path(), &version_knowing(1))
        .await
        .expect("the database opens at schema 1");
    add_note(&database, "An example note").await;
    database.close().await;
    let partial = format!("{DATABASE_FILE}.bak-schema-1.partial");
    // An example of a copy cut short, left by an earlier attempt.
    std::fs::write(folder.path().join(&partial), "a copy cut short").expect("the copy cut short");

    let database = Database::open_with(folder.path(), &version_knowing(3))
        .await
        .expect("the database opens at schema 3");
    database.close().await;

    let files = files_of(folder.path());
    assert!(!files.contains(&partial), "{files:?}");
    let backup = format!("{DATABASE_FILE}.bak-schema-1");
    let copy = SqlitePool::connect_with(
        SqliteConnectOptions::new()
            .filename(folder.path().join(&backup))
            .read_only(true),
    )
    .await
    .expect("the backup opens");
    let texts: Vec<String> = sqlx::query_scalar("SELECT text FROM example_note")
        .fetch_all(&copy)
        .await
        .expect("the notes of the backup");
    assert_eq!(texts, ["An example note"]);
    copy.close().await;
}

#[tokio::test]
async fn ac2_an_existing_backup_of_that_schema_is_kept_and_not_replaced() {
    let folder = TempDir::new().expect("a temporary folder");
    let database = Database::open_with(folder.path(), &version_knowing(1))
        .await
        .expect("the database opens at schema 1");
    database.close().await;
    let backup = folder.path().join(format!("{DATABASE_FILE}.bak-schema-1"));
    // An example backup left by an earlier attempt.
    std::fs::write(&backup, "an earlier backup").expect("the earlier backup");

    let database = Database::open_with(folder.path(), &version_knowing(3))
        .await
        .expect("the database opens at schema 3");
    database.close().await;

    assert_eq!(
        std::fs::read_to_string(&backup).expect("the backup"),
        "an earlier backup"
    );
}

#[tokio::test]
async fn ac2_a_copy_that_fails_refuses_to_migrate_and_leaves_no_backup_under_its_name() {
    let root = TempDir::new().expect("a temporary folder");
    // SQLite opens no database whose full path, with the 8 bytes of `-journal`, is longer than
    // 512 bytes. In a folder whose path is 476 bytes long, `comptoir.db` takes 496 and the backup
    // would take 509, but the copy written first under a temporary name takes 517: it fails.
    let resolved = root
        .path()
        .canonicalize()
        .expect("the resolved temporary folder");
    let mut folder = resolved.clone();
    let mut length = resolved.as_os_str().len();
    while length < 476 {
        let name = "x".repeat((476 - length - 1).min(200));
        length += 1 + name.len();
        folder.push(name);
    }
    assert_eq!(folder.as_os_str().len(), 476);
    std::fs::create_dir_all(&folder).expect("the long folder");
    let database = Database::open_with(&folder, &version_knowing(1))
        .await
        .expect("the database opens at schema 1");
    database.close().await;

    let refused = Database::open_with(&folder, &version_knowing(3)).await;

    let Err(error) = refused else {
        panic!("the database was migrated without its backup");
    };
    assert!(matches!(error, OpenError::Backup { .. }), "{error:?}");
    assert!(
        !files_of(&folder).contains(&format!("{DATABASE_FILE}.bak-schema-1")),
        "{:?}",
        files_of(&folder)
    );
}

/// The permissions of a file of the folder, as `ls` shows them in octal.
#[cfg(unix)]
fn mode_of(folder: &Path, name: &str) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(folder.join(name))
        .unwrap_or_else(|e| panic!("{name}: {e}"))
        .permissions()
        .mode()
        & 0o777
}

#[cfg(unix)]
#[tokio::test]
async fn the_database_its_journal_and_its_backups_are_readable_by_their_owner_alone() {
    let folder = TempDir::new().expect("a temporary folder");
    let database = Database::open_with(folder.path(), &version_knowing(1))
        .await
        .expect("the database opens at schema 1");
    for name in ["", "-wal", "-shm"] {
        let file = format!("{DATABASE_FILE}{name}");
        assert_eq!(mode_of(folder.path(), &file), 0o600, "{file}");
    }
    database.close().await;

    let database = Database::open_with(folder.path(), &version_knowing(3))
        .await
        .expect("the database opens at schema 3");
    database.close().await;

    let backup = format!("{DATABASE_FILE}.bak-schema-1");
    assert_eq!(mode_of(folder.path(), &backup), 0o600, "{backup}");
}

#[cfg(unix)]
#[tokio::test]
async fn a_database_others_could_read_is_made_readable_by_its_owner_alone() {
    use std::os::unix::fs::PermissionsExt;
    let folder = TempDir::new().expect("a temporary folder");
    let database = Database::open_with(folder.path(), &version_knowing(1))
        .await
        .expect("the database opens");
    database.close().await;
    let path = folder.path().join(DATABASE_FILE);
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644))
        .expect("the database readable by others");

    let database = Database::open_with(folder.path(), &version_knowing(1))
        .await
        .expect("the database opens again");
    database.close().await;

    assert_eq!(mode_of(folder.path(), DATABASE_FILE), 0o600);
}

#[tokio::test]
async fn ac3_a_database_a_newer_version_wrote_is_refused_and_left_as_it_was() {
    let folder = TempDir::new().expect("a temporary folder");
    let database = Database::open_with(folder.path(), &version_knowing(3))
        .await
        .expect("the database opens at schema 3");
    add_note(&database, "An example note").await;
    database.close().await;
    let path = folder.path().join(DATABASE_FILE);
    let bytes = std::fs::read(&path).expect("the database file");
    let files = files_of(folder.path());

    let refused = Database::open_with(folder.path(), &version_knowing(2)).await;

    let Err(error) = refused else {
        panic!("a database of schema 3 opened in a version that knows schema 2");
    };
    assert!(
        matches!(error, OpenError::NewerSchema { found: 3, known: 2 }),
        "{error:?}"
    );
    assert!(
        error
            .to_string()
            .contains("written by a newer version of Comptoir"),
        "{error}"
    );
    assert_eq!(std::fs::read(&path).expect("the database file"), bytes);
    assert_eq!(files_of(folder.path()), files);
}

async fn add_note(database: &Database, text: &'static str) {
    sqlx::query("INSERT INTO example_note (text) VALUES (?)")
        .bind(text)
        .execute(database.pool())
        .await
        .expect("the note is added");
}

async fn notes(database: &Database) -> Vec<String> {
    sqlx::query_scalar("SELECT text FROM example_note ORDER BY id")
        .fetch_all(database.pool())
        .await
        .expect("the notes")
}

/// What sqlx recorded of each migration: its version, when and its checksum.
async fn migration_rows(database: &Database) -> Vec<(i64, String, Vec<u8>)> {
    sqlx::query_as("SELECT version, installed_on, checksum FROM _sqlx_migrations ORDER BY version")
        .fetch_all(database.pool())
        .await
        .expect("the migrations applied")
}

/// A database written by the version that knows `count` example migrations, with a note, closed.
async fn written_at_schema(folder: &Path, count: usize) {
    let database = Database::open_with(folder, &version_knowing(count))
        .await
        .expect("the database opens");
    add_note(&database, "An example note").await;
    database.close().await;
}

#[tokio::test]
async fn opened_at_its_current_schema_a_database_is_read_and_written_as_it_is() {
    let folder = TempDir::new().expect("a temporary folder");
    written_at_schema(folder.path(), 3).await;

    let database =
        Database::open_current_durably(folder.path(), &version_knowing(3), Durability::Full)
            .await
            .expect("a database at the current schema opens");

    add_note(&database, "A second example note").await;
    assert_eq!(
        notes(&database).await,
        ["An example note", "A second example note"]
    );
    let settings = [
        ("SELECT journal_mode FROM pragma_journal_mode()", "wal"),
        (
            "SELECT CAST(foreign_keys AS TEXT) FROM pragma_foreign_keys()",
            "1",
        ),
        (
            "SELECT CAST(synchronous AS TEXT) FROM pragma_synchronous()",
            "2",
        ),
        (
            "SELECT CAST(fullfsync AS TEXT) FROM pragma_fullfsync()",
            "1",
        ),
        (
            "SELECT CAST(checkpoint_fullfsync AS TEXT) FROM pragma_checkpoint_fullfsync()",
            "1",
        ),
    ];
    for (query, value) in settings {
        assert_eq!(setting(&database, query).await, value, "{query}");
    }
    assert_eq!(
        database
            .schema(&version_knowing(3))
            .await
            .expect("the schema"),
        Schema::Current
    );
}

#[tokio::test]
async fn opened_at_its_current_schema_a_folder_without_a_database_is_refused_and_left_empty() {
    let folder = TempDir::new().expect("a temporary folder");

    let refused = Database::open_current(folder.path(), &MIGRATIONS).await;

    assert!(
        matches!(refused, Err(OpenCurrentError::Missing)),
        "{:?}",
        refused.err()
    );
    assert!(files_of(folder.path()).is_empty());
}

#[tokio::test]
async fn opened_at_its_current_schema_an_older_or_a_newer_database_is_refused_and_left_as_it_was() {
    for (written, known) in [(2, 3), (3, 2)] {
        let folder = TempDir::new().expect("a temporary folder");
        written_at_schema(folder.path(), written).await;
        let path = folder.path().join(DATABASE_FILE);
        let bytes = std::fs::read(&path).expect("the database file");
        let files = files_of(folder.path());

        let refused = Database::open_current(folder.path(), &version_knowing(known)).await;

        match refused {
            Err(OpenCurrentError::Older { found: 2, known: 3 }) if written == 2 => {}
            Err(OpenCurrentError::Newer { found: 3, known: 2 }) if written == 3 => {}
            other => panic!(
                "schema {written} in a version of {known}: {:?}",
                other.err()
            ),
        }
        assert_eq!(std::fs::read(&path).expect("the database file"), bytes);
        assert_eq!(files_of(folder.path()), files);
    }
}

#[tokio::test]
async fn a_migration_known_and_missing_below_the_newest_makes_the_schema_older() {
    let folder = TempDir::new().expect("a temporary folder");
    let database = Database::open_with(folder.path(), &version_with(&[1, 3]))
        .await
        .expect("the database opens");

    assert_eq!(
        database
            .schema(&version_knowing(3))
            .await
            .expect("the schema"),
        Schema::Older { found: 3, known: 3 }
    );
}

#[tokio::test]
async fn the_schema_of_a_database_open_turns_newer_when_a_newer_version_migrates_it() {
    let folder = TempDir::new().expect("a temporary folder");
    written_at_schema(folder.path(), 2).await;
    let database = Database::open_current(folder.path(), &version_knowing(2))
        .await
        .expect("a database at the current schema opens");

    let newer = Database::open_with(folder.path(), &version_knowing(3))
        .await
        .expect("a newer version migrates it");

    assert_eq!(
        database
            .schema(&version_knowing(2))
            .await
            .expect("the schema"),
        Schema::Newer { found: 3, known: 2 }
    );
    newer.close().await;
}
