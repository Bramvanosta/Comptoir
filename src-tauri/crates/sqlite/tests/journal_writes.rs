//! The write of an entry on SQLite (CPT-16.6): the contract of the reading of a write
//! (`comptoir_journal::testing::writes_contract`, AC2), each case on a database of its own, then
//! what holds on SQLite alone: the table refuses that an entry holding its write is changed or
//! removed (AC4), and that an entry undoes its own write or undoes one without a write of its own;
//! the contract runs the write to undo read inside a unit (CPT-16.1). Then the journal made again
//! for the source `invoice` (CPT-29.12, AC4).

use std::collections::BTreeMap;
use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::writes_contract::{JournalWritesHarness, entry_id};
use comptoir_journal::testing::{FixedClock, IdsInOrder, a_change_entry};
use comptoir_journal::{
    Actor, ChangeEntry, ChangeRecorder, Entries, Outcome, OwnedBy, RecordedEntry, WriteId,
    WriteToUndo, WriteToUndoReading, WriteUnit,
};
use comptoir_sqlite::test_database::TestDatabase;
use comptoir_sqlite::{Database, MIGRATIONS, SqliteReadUnit, SqliteStores, SqliteWriteUnit};
use sqlx::migrate::Migrator;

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

    /// Read inside a write unit on the database of the harness.
    async fn write_to_undo(&self, write: WriteId, owned: &[OwnedBy]) -> Option<WriteToUndo> {
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time("2026-03-02T09:00:00Z"))),
            Arc::new(IdsInOrder::default()),
            example_station(),
        );
        let unit = SqliteWriteUnit::new(self.database.pool().clone(), recorder);
        unit.run(
            &Actor::Person,
            async |stores: &mut SqliteStores, _: &mut Entries| {
                Ok(Outcome::Undo(stores.write_to_undo(write, owned).await?))
            },
        )
        .await
        .unwrap_or_else(|e| panic!("the write to undo: {e}"))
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

/// Each entry as its row holds it: its recording number, then its columns in the order of the
/// table as a JSON array.
async fn entry_rows(pool: &sqlx::SqlitePool) -> Vec<(i64, String)> {
    sqlx::query_as(
        "SELECT recording_number, json_array(id, happened_at, station_id, actor_kind, actor_name, \
         object_kind, object_id, action, fields, source, write_id, undoes_write_id) \
         FROM change_entry ORDER BY recording_number",
    )
    .fetch_all(pool)
    .await
    .expect("the rows of the journal")
}

/// The indexes and the triggers of the journal, each with its statement as SQLite keeps it (none
/// for the index of a constraint).
async fn indexes_and_triggers_of_the_journal(
    pool: &sqlx::SqlitePool,
) -> Vec<(String, String, Option<String>)> {
    sqlx::query_as(
        "SELECT type, name, sql FROM sqlite_master \
         WHERE tbl_name = 'change_entry' AND type IN ('index', 'trigger') ORDER BY type, name",
    )
    .fetch_all(pool)
    .await
    .expect("the indexes and triggers of the journal")
}

/// The columns of the journal as SQLite describes them: their place, name, type, whether they
/// may be null, their default, their place in the primary key and whether they are hidden.
async fn columns_of_the_journal(
    pool: &sqlx::SqlitePool,
) -> Vec<(i64, String, String, i64, Option<String>, i64, i64)> {
    sqlx::query_as(
        "SELECT cid, name, type, \"notnull\", dflt_value, pk, hidden \
         FROM pragma_table_xinfo('change_entry') ORDER BY cid",
    )
    .fetch_all(pool)
    .await
    .expect("the columns of the journal")
}

/// The number the next entry of the journal follows.
async fn sequence_of_the_journal(pool: &sqlx::SqlitePool) -> i64 {
    sqlx::query_scalar("SELECT seq FROM sqlite_sequence WHERE name = 'change_entry'")
        .fetch_one(pool)
        .await
        .expect("the sequence of the journal")
}

/// The checks of the table of the journal by their name, each condition with its spaces made one.
async fn checks_of_the_journal(pool: &sqlx::SqlitePool) -> BTreeMap<String, String> {
    let sql: String = sqlx::query_scalar(
        "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = 'change_entry'",
    )
    .fetch_one(pool)
    .await
    .expect("the statement of the journal");
    let mut checks = BTreeMap::new();
    let mut rest = sql.as_str();
    while let Some(at) = rest.find("CONSTRAINT ") {
        rest = &rest[at + "CONSTRAINT ".len()..];
        let name_end = rest.find(char::is_whitespace).expect("a name");
        let name = rest[..name_end].to_string();
        let open = rest.find('(').expect("a condition");
        let mut depth = 0;
        let mut close = open;
        for (offset, c) in rest[open..].char_indices() {
            match c {
                '(' => depth += 1,
                ')' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                close = open + offset;
                break;
            }
        }
        let condition = rest[open..=close]
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        checks.insert(name, condition);
        rest = &rest[close..];
    }
    checks
}

/// An entry of every shape the journal has held up to migration 0033: of a person, of the
/// assistant from a photo, of the system, in a write, undoing a write; numbered with gaps, as
/// SQLite numbers them when entries were set aside by a rollback.
const ENTRIES_OF_EVERY_SHAPE: &str = "INSERT INTO change_entry (recording_number, id, happened_at, \
     station_id, actor_kind, actor_name, object_kind, object_id, action, fields, source, write_id, \
     undoes_write_id) VALUES \
     (1, '00000000-0000-4000-8000-0000000000a1', '2026-03-02T08:30:00.000000000Z', \
      '01930000-0000-7000-8000-000000000001', 'person', NULL, 'recipe', 'recette-exemple', \
      'created', '[{\"name\":\"name\",\"after\":\"Cake exemple\"}]', NULL, NULL, NULL), \
     (2, '00000000-0000-4000-8000-0000000000a2', '2026-03-02T08:31:00.000000000Z', \
      '01930000-0000-7000-8000-000000000001', 'assistant', 'Assistant exemple', 'recipe', \
      'recette-exemple', 'changed', '[]', 'photo', NULL, NULL), \
     (5, '00000000-0000-4000-8000-0000000000a3', '2026-03-02T08:32:00.000000000Z', \
      '01930000-0000-7000-8000-000000000001', 'system', 'example-data', 'article', \
      '00000000-0000-4000-8000-0000000000b1', 'created', '[]', NULL, \
      '00000000-0000-4000-8000-0000000000c1', NULL), \
     (9, '00000000-0000-4000-8000-0000000000a4', '2026-03-02T08:33:00.000000000Z', \
      '01930000-0000-7000-8000-000000000001', 'person', NULL, 'article', \
      '00000000-0000-4000-8000-0000000000b1', 'deleted', '[]', NULL, \
      '00000000-0000-4000-8000-0000000000c2', '00000000-0000-4000-8000-0000000000c1')";

/// An entry of an invoice with this source, its identifier ending in `last`.
async fn entry_with_source(
    pool: &sqlx::SqlitePool,
    last: &str,
    source: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO change_entry (id, happened_at, station_id, actor_kind, actor_name, \
         object_kind, object_id, action, fields, source) VALUES \
         (?, '2026-03-02T08:40:00.000000000Z', '01930000-0000-7000-8000-000000000001', \
         'person', NULL, 'invoice', '00000000-0000-4000-8000-0000000000d1', 'changed', '[]', ?)",
    )
    .bind(format!("00000000-0000-4000-8000-0000000000{last}"))
    .bind(source)
    .execute(pool)
    .await
    .map(|_| ())
}

/// AC4 of CPT-29.12: migration 0035 makes the journal again to take the source `invoice`. On a
/// database at migration 0033 holding entries of every shape, every entry is as it was, numbered
/// as it was, the next one numbered after the last number given, above the last entry; its
/// columns are as they were, still numbered by AUTOINCREMENT in a STRICT table; the indexes and the triggers are those
/// of migrations 0001, 0009, 0030, 0031 and 0033, the checks those of 0001, 0012 and 0030 with
/// `invoice` among the sources; the journal still refuses a change, a removal and a replacement,
/// and a source outside `photo` and `invoice`.
#[tokio::test]
async fn ac4_the_journal_made_again_for_the_source_invoice_keeps_every_entry_and_its_guards() {
    let folder = tempfile::TempDir::new().expect("a temporary folder");
    let at_0033 = Migrator::with_migrations(
        MIGRATIONS
            .iter()
            .filter(|migration| migration.version <= 33)
            .cloned()
            .collect(),
    );
    let before = Database::open_with(folder.path(), &at_0033)
        .await
        .expect("the database at migration 0033");
    sqlx::query(ENTRIES_OF_EVERY_SHAPE)
        .execute(before.pool())
        .await
        .expect("the entries");
    // Entries numbered up to 12 were set aside by rollbacks: the next one is numbered 13.
    sqlx::query("UPDATE sqlite_sequence SET seq = 12 WHERE name = 'change_entry'")
        .execute(before.pool())
        .await
        .expect("the sequence above the last entry");
    let entries = entry_rows(before.pool()).await;
    let columns = columns_of_the_journal(before.pool()).await;
    let objects = indexes_and_triggers_of_the_journal(before.pool()).await;
    let sequence = sequence_of_the_journal(before.pool()).await;
    let mut checks = checks_of_the_journal(before.pool()).await;
    before.close().await;

    let after = Database::open(folder.path())
        .await
        .expect("the database migrated");
    let pool = after.pool();

    assert_eq!(entry_rows(pool).await, entries);
    assert_eq!(indexes_and_triggers_of_the_journal(pool).await, objects);
    assert_eq!((sequence, sequence_of_the_journal(pool).await), (12, 12));
    assert_eq!(columns_of_the_journal(pool).await, columns);
    let sql: String = sqlx::query_scalar(
        "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = 'change_entry'",
    )
    .fetch_one(pool)
    .await
    .expect("the statement of the journal");
    assert!(
        sql.contains("recording_number INTEGER PRIMARY KEY AUTOINCREMENT"),
        "{sql}"
    );
    assert!(sql.trim_end().ends_with(") STRICT"), "{sql}");
    checks.insert(
        "change_entry_source_known".to_string(),
        "(source IS NULL OR source IN ('photo', 'invoice'))".to_string(),
    );
    assert_eq!(checks_of_the_journal(pool).await, checks);
    for statement in [
        "UPDATE change_entry SET fields = '[]'",
        "DELETE FROM change_entry",
        "INSERT OR REPLACE INTO change_entry (recording_number, id, happened_at, station_id, \
         actor_kind, actor_name, object_kind, object_id, action, fields) VALUES \
         (1, '00000000-0000-4000-8000-0000000000a9', '2026-03-02T08:30:00.000000000Z', \
         '01930000-0000-7000-8000-000000000001', 'person', NULL, 'recipe', 'recette-exemple', \
         'created', '[]')",
    ] {
        let refused = sqlx::query(statement)
            .execute(pool)
            .await
            .expect_err(statement);
        assert_eq!(
            refused.as_database_error().map(|e| e.message().to_string()),
            Some(NEVER_CHANGED_OR_REMOVED.to_string()),
            "{statement}"
        );
    }
    let radio = entry_with_source(pool, "e1", "radio")
        .await
        .expect_err("a source outside the list");
    assert_eq!(
        radio.as_database_error().map(|e| e.message().to_string()),
        Some("CHECK constraint failed: change_entry_source_known".to_string())
    );
    entry_with_source(pool, "e2", "invoice")
        .await
        .expect("the source invoice");
    let rows = entry_rows(pool).await;
    assert_eq!(rows[..4], entries[..]);
    assert_eq!(rows.get(4).map(|row| row.0), Some(13));
    after.close().await;
}
