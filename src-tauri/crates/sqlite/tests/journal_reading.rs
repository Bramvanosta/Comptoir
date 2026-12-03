//! The reading of the change journal on SQLite: the contract of the reading
//! (`comptoir_journal::testing::reading_contract`, CPT-09.5 AC1), each case on a database of its
//! own, then what holds on SQLite alone: a row the domain refuses, whose read fails. The page in a
//! number of statements that does not depend on its entries (AC2) is counted in
//! `journal_reading_queries.rs`, alone in its binary.

use comptoir_journal::testing::reading_contract::JournalReadingHarness;
use comptoir_journal::{ChangeEntry, ChangeJournalReading, EntriesAsked};
use comptoir_sqlite::SqliteReadUnit;
use comptoir_sqlite::test_database::TestDatabase;
use uuid::Uuid;

/// A database of its own, holding the entries of a case, read through the read unit on its pool.
struct Sqlite {
    reading: SqliteReadUnit,
    database: TestDatabase,
}

impl JournalReadingHarness for Sqlite {
    type Reading = SqliteReadUnit;

    async fn holding(entries: Vec<ChangeEntry>) -> Self {
        let database = TestDatabase::new().await.holding_entries(entries).await;
        Self {
            reading: SqliteReadUnit::new(database.pool().clone()),
            database,
        }
    }

    fn reading(&self) -> &SqliteReadUnit {
        &self.reading
    }
}

mod contract {
    use super::Sqlite;

    comptoir_journal::journal_reading_contract!(Sqlite, #[tokio::test] async);
}

/// A row the domain refuses (here an object of no kind of the glossary, written by hand) fails
/// the read of a page that holds it, naming its entry and none of its values.
#[tokio::test]
async fn a_row_the_domain_refuses_fails_the_read_naming_its_entry() {
    let harness = Sqlite::holding(Vec::new()).await;
    let id = example_id(0x9e1);
    sqlx::query(
        "INSERT INTO change_entry (id, happened_at, station_id, actor_kind, actor_name, \
         object_kind, object_id, action, fields) VALUES (?, '2026-03-02T08:30:00.000000000Z', \
         '01930000-0000-7000-8000-000000000001', 'person', NULL, 'Not A Kind', 'Secret exemple', \
         'created', '[{\"name\":\"name\",\"after\":\"Valeur exemple\"}]')",
    )
    .bind(&id)
    .execute(harness.database.pool())
    .await
    .expect("the row");

    let read = harness
        .reading()
        .latest_entries(EntriesAsked {
            count: 1,
            before: None,
            actor: None,
        })
        .await;

    let failure = read.expect_err("a row the domain refuses").to_string();
    assert!(
        failure.contains(&format!("entry of the change journal {id}"))
            && !failure.contains("Secret exemple")
            && !failure.contains("Valeur exemple"),
        "{failure}"
    );
}

/// An actor whose name the domain refuses (here an assistant whose name holds a line break, written
/// by hand) fails the read of the actors, with a message that repeats none of the row.
#[tokio::test]
async fn an_actor_the_domain_refuses_fails_the_read_of_the_actors() {
    let harness = Sqlite::holding(Vec::new()).await;
    sqlx::query(
        "INSERT INTO change_entry (id, happened_at, station_id, actor_kind, actor_name, \
         object_kind, object_id, action, fields) VALUES (?, '2026-03-02T08:30:00.000000000Z', \
         '01930000-0000-7000-8000-000000000001', 'assistant', 'Assistant\nexemple', 'article', \
         '00000000-0000-4000-8000-0000000000a1', 'created', '[{\"name\":\"name\",\"after\":\"Beurre exemple\"}]')",
    )
    .bind(example_id(0x9e2))
    .execute(harness.database.pool())
    .await
    .expect("the row");

    let read = harness.reading().entry_actors().await;

    assert_eq!(
        read.expect_err("an actor the domain refuses").to_string(),
        "error occurred while decoding: an actor of the change journal is kept with no actor it knows"
    );
}

fn example_id(last: u128) -> String {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last).to_string()
}
