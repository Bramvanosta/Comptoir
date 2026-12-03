//! The read unit against a real SQLite: its reads run while a write unit holds the lock of writing,
//! see the database as it was committed, and keep nothing.

use std::time::Duration;

use comptoir_sqlite::test_database::TestDatabase;
use comptoir_sqlite::{SqliteReadUnit, SqliteStores};

/// Far shorter than `BUSY_TIMEOUT`: a read that waited for the lock of writing would outlast it.
const AT_ONCE: Duration = Duration::from_secs(1);

async fn with_an_example_table() -> TestDatabase {
    let database = TestDatabase::new().await;
    sqlx::query("CREATE TABLE example_note (id TEXT PRIMARY KEY) STRICT")
        .execute(database.pool())
        .await
        .expect("the example table");
    sqlx::query("INSERT INTO example_note (id) VALUES ('kept')")
        .execute(database.pool())
        .await
        .expect("an example note");
    database
}

async fn notes_in(stores: &mut SqliteStores) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT COUNT(*) FROM example_note")
        .fetch_one(stores.connection())
        .await
}

#[tokio::test]
async fn reads_at_once_while_another_connection_holds_the_lock_of_writing_and_sees_what_was_committed()
 {
    let database = with_an_example_table().await;
    let reads = SqliteReadUnit::new(database.pool().clone());
    let mut writing = database
        .pool()
        .begin_with("BEGIN IMMEDIATE")
        .await
        .expect("the lock of writing");
    sqlx::query("INSERT INTO example_note (id) VALUES ('not committed')")
        .execute(&mut *writing)
        .await
        .expect("a note not committed");

    let read =
        tokio::time::timeout(AT_ONCE, reads.read(async |stores| notes_in(stores).await)).await;

    writing.rollback().await.expect("the rollback");
    assert_eq!(
        read.expect("a read that does not wait").expect("the read"),
        1
    );
}

#[tokio::test]
async fn keeps_nothing_its_work_writes() {
    let database = with_an_example_table().await;
    let reads = SqliteReadUnit::new(database.pool().clone());

    let written = reads
        .read(async |stores| {
            sqlx::query("INSERT INTO example_note (id) VALUES ('written')")
                .execute(stores.connection())
                .await?;
            notes_in(stores).await
        })
        .await;

    let kept: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM example_note")
        .fetch_one(database.pool())
        .await
        .expect("the notes");
    assert_eq!((written.expect("the read"), kept), (2, 1));
}
