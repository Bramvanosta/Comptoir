//! The station of a database: its identifier, made at the first opening and kept (AC4).

use comptoir_journal::StationId;
use comptoir_kernel::IdGenerator;
use comptoir_sqlite::{Database, ImportedStation, MIGRATIONS, SqliteReadUnit};
use sqlx::AssertSqlSafe;
use sqlx::migrate::Migrator;
use tempfile::TempDir;
use uuid::Uuid;

/// A generator that gives one identifier, a UUID v7 written for the example.
struct Gives(Uuid);

impl IdGenerator for Gives {
    fn new_id(&self) -> Uuid {
        self.0
    }
}

fn example_v7(text: &str) -> Uuid {
    let id = Uuid::parse_str(text).expect("an example UUID");
    assert_eq!(id.get_version_num(), 7, "{text} is a UUID v7");
    id
}

#[tokio::test]
async fn ac4_a_database_opened_again_keeps_the_station_made_the_first_time() {
    let folder = TempDir::new().expect("a temporary folder");
    let first_made = example_v7("0193a1b2-c3d4-7e5f-8a6b-7c8d9e0f1a2b");
    let database = Database::open(folder.path())
        .await
        .expect("the first opening");
    let first = database
        .station(&Gives(first_made))
        .await
        .expect("the station");
    database.close().await;

    let database = Database::open(folder.path())
        .await
        .expect("the second opening");
    let again = database
        .station(&Gives(example_v7("0193a1b2-c3d4-7e5f-8a6b-000000000000")))
        .await
        .expect("the station");
    assert_eq!(first.uuid(), first_made);
    assert_eq!(again, first);
    assert_eq!(again.uuid().get_version_num(), 7);
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM station")
        .fetch_one(database.pool())
        .await
        .expect("the rows of the station");
    assert_eq!(rows, 1);
}

#[tokio::test]
async fn the_station_kept_is_read_without_making_one() {
    let folder = TempDir::new().expect("a temporary folder");
    let database = Database::open(folder.path()).await.expect("the opening");

    let before = database.kept_station().await.expect("the read");
    let made = database
        .station(&Gives(example_v7("0193a1b2-c3d4-7e5f-8a6b-7c8d9e0f1a2b")))
        .await
        .expect("the station");
    let after = database.kept_station().await.expect("the read");

    assert_eq!(before, None);
    assert_eq!(after, Some(made));
}

/// CPT-33 of the acceptance of 0.3.0-rc.2: migration 0039 records each station of the journal
/// other than this one, brought by an import before the day of an import was recorded, without a
/// day, in the order of its first entry, not of its identifier; and refuses a day that is no day.
#[tokio::test]
async fn the_stations_brought_before_the_migration_are_recorded_without_a_day_in_the_order_of_their_first_entry()
 {
    let folder = TempDir::new().expect("a temporary folder");
    let at_0038 = Migrator::with_migrations(
        MIGRATIONS
            .iter()
            .filter(|migration| migration.version <= 38)
            .cloned()
            .collect(),
    );
    let before = Database::open_with(folder.path(), &at_0038)
        .await
        .expect("the database at migration 0038");
    before
        .station(&Gives(example_v7("01930000-0000-7000-8000-000000000001")))
        .await
        .expect("the station");
    let entry = |number: u32, station: u32| {
        format!(
            "({number}, '00000000-0000-4000-8000-0000000000{number:02x}', \
             '2026-03-02T08:30:00.000000000Z', '01930000-0000-7000-8000-00000000000{station}', \
             'person', NULL, 'recipe', 'recette-exemple', 'changed', '[]')"
        )
    };
    sqlx::query(AssertSqlSafe(format!(
        "INSERT INTO change_entry (recording_number, id, happened_at, station_id, actor_kind, \
         actor_name, object_kind, object_id, action, fields) VALUES {}, {}, {}, {}",
        entry(1, 1),
        entry(2, 3),
        entry(3, 2),
        entry(4, 3),
    )))
    .execute(before.pool())
    .await
    .expect("the entries at 0038");
    before.close().await;

    let after = Database::open(folder.path())
        .await
        .expect("the database migrated");
    let imported = SqliteReadUnit::new(after.pool().clone())
        .imported_stations()
        .await
        .expect("the stations imported");
    let refused = sqlx::query("UPDATE imported_station SET imported_on = '2026-02-30'")
        .execute(after.pool())
        .await
        .map_err(|error| error.to_string());

    let station = |text: &str| StationId::new(Uuid::parse_str(text).expect("a station"));
    assert_eq!(
        imported,
        [
            ImportedStation {
                station: station("01930000-0000-7000-8000-000000000003"),
                imported_on: None,
            },
            ImportedStation {
                station: station("01930000-0000-7000-8000-000000000002"),
                imported_on: None,
            },
        ]
    );
    assert!(
        refused
            .as_ref()
            .is_err_and(|error| error.contains("imported_station_imported_on_a_day")),
        "{refused:?}"
    );
}
