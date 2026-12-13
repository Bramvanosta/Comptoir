//! The write of an entry on SQLite (CPT-16.6): the contract of the reading of a write
//! (`comptoir_journal::testing::writes_contract`, AC2), each case on a database of its own, then
//! what holds on SQLite alone: the table refuses that an entry holding its write is changed or
//! removed (AC4), and that an entry undoes its own write or undoes one without a write of its own;
//! the write to undo, read inside a unit (CPT-16.1).

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::writes_contract::{JournalWritesHarness, entry_id};
use comptoir_journal::testing::{FixedClock, IdsInOrder, a_change_entry};
use comptoir_journal::{
    Actor, ChangeEntry, ChangeRecorder, Entries, Outcome, RecordedEntry, UndoOutcome, WriteId,
    WriteToUndo, WriteToUndoReading, WriteUnit,
};
use comptoir_sqlite::test_database::TestDatabase;
use comptoir_sqlite::{SqliteReadUnit, SqliteStores, SqliteWriteUnit};

/// The message of the journal's refusal.
const NEVER_CHANGED_OR_REMOVED: &str =
    "An entry of the change journal is never changed or removed.";

/// A database of its own, holding the entries of a case, read through the read unit on its pool.
struct Sqlite {
    reading: SqliteReadUnit,
    database: TestDatabase,
}

impl JournalWritesHarness for Sqlite {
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

    comptoir_journal::journal_writes_contract!(Sqlite, #[tokio::test] async);
}

/// A journal holding one write and its undo.
async fn with_a_write_and_its_undo() -> (Sqlite, Vec<RecordedEntry>) {
    let deletion = WriteId::new(entry_id(0x71));
    let undo = WriteId::new(entry_id(0x72));
    let harness = Sqlite::holding(vec![
        a_change_entry()
            .with_id(entry_id(0x71))
            .in_write(deletion)
            .build(),
        a_change_entry()
            .with_id(entry_id(0x72))
            .in_write(undo)
            .undoing(deletion)
            .build(),
    ])
    .await;
    let recorded = harness.database.recorded().await;
    (harness, recorded)
}

/// Runs a statement and expects SQLite to refuse it with `message`, the entries as they were.
async fn assert_refused(
    harness: &Sqlite,
    recorded: &[RecordedEntry],
    statement: &'static str,
    message: &str,
) {
    match sqlx::query(statement)
        .execute(harness.database.pool())
        .await
    {
        Ok(done) => panic!("{statement} was let through: {done:?}"),
        Err(e) => assert!(
            e.as_database_error()
                .is_some_and(|e| e.message() == message),
            "{statement} is refused with another message: {e}"
        ),
    }
    assert_eq!(harness.database.recorded().await, recorded, "{statement}");
}

/// AC4: an entry holding the identifier of its write, or of the write it undoes, is never changed
/// nor removed, its write and what it undoes included, as every entry.
#[tokio::test]
async fn ac4_an_entry_with_its_write_is_never_changed_or_removed() {
    let (harness, recorded) = with_a_write_and_its_undo().await;
    assert_eq!(recorded.len(), 2);

    for statement in [
        "UPDATE change_entry SET write_id = NULL",
        "UPDATE change_entry SET write_id = '00000000-0000-4000-8000-0000000000ff'",
        "UPDATE change_entry SET undoes_write_id = NULL WHERE undoes_write_id IS NOT NULL",
        "DELETE FROM change_entry WHERE write_id IS NOT NULL",
        "DELETE FROM change_entry",
    ] {
        assert_refused(&harness, &recorded, statement, NEVER_CHANGED_OR_REMOVED).await;
    }
}

/// An entry undoes another write than its own, and only an entry of a write undoes one: a row
/// otherwise is refused.
#[tokio::test]
async fn an_entry_undoes_another_write_and_only_from_a_write() {
    let (harness, recorded) = with_a_write_and_its_undo().await;
    let constraint = "CHECK constraint failed: change_entry_undoes_another_write";

    for statement in [
        "INSERT INTO change_entry (id, happened_at, station_id, actor_kind, actor_name, \
         object_kind, object_id, action, fields, write_id, undoes_write_id) VALUES \
         ('00000000-0000-4000-8000-0000000000e1', '2026-03-02T08:30:00.000000000Z', \
         '01930000-0000-7000-8000-000000000001', 'person', NULL, 'recipe', 'recette-exemple', \
         'created', '[]', '00000000-0000-4000-8000-0000000000e1', \
         '00000000-0000-4000-8000-0000000000e1')",
        "INSERT INTO change_entry (id, happened_at, station_id, actor_kind, actor_name, \
         object_kind, object_id, action, fields, write_id, undoes_write_id) VALUES \
         ('00000000-0000-4000-8000-0000000000e2', '2026-03-02T08:30:00.000000000Z', \
         '01930000-0000-7000-8000-000000000001', 'person', NULL, 'recipe', 'recette-exemple', \
         'created', '[]', NULL, '00000000-0000-4000-8000-000000000071')",
    ] {
        assert_refused(&harness, &recorded, statement, constraint).await;
    }
}

/// A write identifier that is no UUID, written past the application, fails the read of its entry,
/// naming the column and not its value.
#[tokio::test]
async fn a_write_that_is_no_identifier_fails_the_read() {
    let harness = Sqlite::holding(Vec::new()).await;
    sqlx::query(
        "INSERT INTO change_entry (id, happened_at, station_id, actor_kind, actor_name, \
         object_kind, object_id, action, fields, write_id) VALUES \
         ('00000000-0000-4000-8000-0000000000e3', '2026-03-02T08:30:00.000000000Z', \
         '01930000-0000-7000-8000-000000000001', 'person', NULL, 'recipe', 'recette-exemple', \
         'created', '[{\"name\":\"name\",\"after\":\"Cake exemple\"}]', 'Secret exemple')",
    )
    .execute(harness.database.pool())
    .await
    .expect("the row");

    let failure =
        comptoir_journal::WriteReading::write_of_the_entry(harness.reading(), entry_id(0xe3))
            .await
            .expect_err("a write that is no identifier")
            .to_string();

    assert!(
        failure.contains("write_id") && !failure.contains("Secret exemple"),
        "{failure}"
    );
}

/// The write to undo of an identifier, read inside a write unit on the database of the harness.
async fn write_to_undo(harness: &Sqlite, write: WriteId) -> Option<WriteToUndo> {
    let recorder = ChangeRecorder::new(
        Arc::new(FixedClock::at(time("2026-03-02T09:00:00Z"))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    );
    let unit = SqliteWriteUnit::new(harness.database.pool().clone(), recorder);
    unit.run(
        &Actor::Person,
        async |stores: &mut SqliteStores, _: &mut Entries| {
            Ok(Outcome::Undo(stores.write_to_undo(write).await?))
        },
    )
    .await
    .unwrap_or_else(|e| panic!("the write to undo: {e}"))
}

/// CPT-16.1: the write to undo is the write of its identifier with the entries recorded after it
/// about its objects alone, so that a later change of its price stops its undo, the latest named;
/// a write recorded before writes were kept is named by its first entry; an identifier of no
/// write reads nothing.
#[tokio::test]
async fn the_write_to_undo_holds_the_later_entries_of_its_objects() {
    let added = WriteId::new(entry_id(0xa1));
    let price = |entry| {
        a_change_entry()
            .with_id(entry_id(entry))
            .of_object("purchase-price", "00000000-0000-4000-8000-0000000000d1")
    };
    let other = WriteId::new(entry_id(0xa2));
    let harness = Sqlite::holding(vec![
        price(0xa1).in_write(added).build(),
        a_change_entry()
            .with_id(entry_id(0xa2))
            .in_write(other)
            .build(),
        price(0xa3)
            .in_write(WriteId::new(entry_id(0xa3)))
            .at(time("2026-03-02T09:15:00Z"))
            .build(),
        price(0xa4).at(time("2026-03-02T10:00:00Z")).build(),
    ])
    .await;

    let to_undo = write_to_undo(&harness, added).await.expect("the write");
    let older = write_to_undo(&harness, WriteId::new(entry_id(0xa4)))
        .await
        .expect("the older write");
    let unknown = write_to_undo(&harness, WriteId::new(entry_id(0xff))).await;

    assert_eq!(to_undo.id(), added);
    let refusal = to_undo.undoable().expect_err("changed since");
    let UndoOutcome::ChangedSince(later) = refusal.outcome else {
        panic!("changed since: {refusal:?}");
    };
    assert_eq!(later.write, WriteId::new(entry_id(0xa4)));
    assert_eq!(later.happened_at, time("2026-03-02T10:00:00Z"));
    assert_eq!(
        older.undoable().map(|write| write.id()),
        Ok(WriteId::new(entry_id(0xa4)))
    );
    assert_eq!(unknown, None);
}
