//! The station of a database: its identifier, made at the first opening and kept (AC4).

use comptoir_kernel::IdGenerator;
use comptoir_sqlite::Database;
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
