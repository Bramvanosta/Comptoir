//! The write unit against a real SQLite: the contract of the write unit (AC1, AC2 and the unit's
//! other cases), the rows read back with SQL; the journal's refusal of a change or a removal of an
//! entry (AC3) and of a row that is not an entry; two units at once on two connections.

use std::sync::Arc;
use std::time::Duration;

use comptoir_journal::testing::contract::{
    self, ExampleNote, ExampleNotes, WriteUnitHarness, example_note, example_station, note_created,
    time, write_notes,
};
use comptoir_journal::testing::{FixedClock, IdsInOrder};
use comptoir_journal::{
    Actor, ChangeAction, ChangeJournalReading, ChangeRecorder, Entries, EntriesAsked, FieldChange,
    ObjectChange, Outcome, RecordedEntry, WriteUnit,
};
use comptoir_sqlite::test_database::TestDatabase;
use comptoir_sqlite::{SqliteReadUnit, SqliteStores, SqliteWriteUnit};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use tokio::sync::oneshot;

/// The message of the journal's refusal.
const NEVER_CHANGED_OR_REMOVED: &str =
    "An entry of the change journal is never changed or removed.";

struct Sqlite {
    unit: Arc<SqliteWriteUnit>,
    database: TestDatabase,
}

impl Sqlite {
    fn pool(&self) -> &SqlitePool {
        self.database.pool()
    }
}

impl WriteUnitHarness for Sqlite {
    type Error = sqlx::Error;
    type Notes = SqliteStores;
    type Unit = SqliteWriteUnit;

    async fn new(recorder: ChangeRecorder) -> Self {
        let database = TestDatabase::new().await;
        // An example table, written by the example store.
        sqlx::query("CREATE TABLE example_note (id TEXT PRIMARY KEY, text TEXT NOT NULL) STRICT")
            .execute(database.pool())
            .await
            .expect("the example table");
        sqlx::query("CREATE TABLE example_invoice (id TEXT PRIMARY KEY) STRICT")
            .execute(database.pool())
            .await
            .expect("the example table of invoices");
        let unit = Arc::new(SqliteWriteUnit::new(database.pool().clone(), recorder));
        Self { unit, database }
    }

    fn unit(&self) -> &SqliteWriteUnit {
        &self.unit
    }

    async fn notes(&self) -> Vec<ExampleNote> {
        sqlx::query_as("SELECT id, text FROM example_note ORDER BY id")
            .fetch_all(self.pool())
            .await
            .expect("the notes")
            .into_iter()
            .map(|(id, text)| ExampleNote { id, text })
            .collect()
    }

    async fn invoices(&self) -> Vec<String> {
        sqlx::query_scalar("SELECT id FROM example_invoice ORDER BY id")
            .fetch_all(self.pool())
            .await
            .expect("the invoices")
    }

    async fn recorded(&self) -> Vec<RecordedEntry> {
        self.database.recorded().await
    }
}

macro_rules! contract_cases {
    ($($case:ident),* $(,)?) => {
        $(
            #[tokio::test]
            async fn $case() {
                contract::$case::<Sqlite>().await;
            }
        )*
    };
}

contract_cases!(
    ac1_the_change_and_its_entries_are_committed_together,
    ac2_a_change_that_fails_keeps_neither_the_change_nor_any_entry,
    ac2_an_entry_that_fails_keeps_neither_the_change_nor_any_entry,
    ac2_an_entry_refused_keeps_neither_the_change_nor_any_entry,
    a_refusal_given_as_a_value_undoes_the_unit_and_is_not_a_failure,
    a_work_that_writes_without_recording_keeps_nothing_and_fails,
    an_invoice_kept_outside_the_journal_is_kept_without_an_entry,
    a_write_beside_an_invoice_without_its_entry_keeps_nothing_and_fails,
    an_invoice_written_without_the_mark_keeps_nothing_and_fails,
    an_invoice_kept_outside_the_journal_is_undone_with_its_unit,
    an_invoice_kept_outside_the_journal_beside_an_entry_refused_keeps_nothing,
    an_invoice_kept_outside_the_journal_beside_a_recorded_write_keeps_both,
    a_work_that_changes_nothing_gives_its_value,
    a_unit_reads_what_a_unit_before_it_committed,
    the_entries_of_one_unit_share_one_time,
    every_actor_action_and_value_is_kept_as_recorded,
    a_unit_composed_with_a_source_records_it_on_each_entry,
    ac1_the_entries_of_one_unit_hold_one_write_and_the_next_unit_another,
    a_unit_that_undoes_a_write_names_it_on_each_entry,
    a_unit_is_named_by_the_lead_its_work_names,
);

/// A database with one note and its entry, by the person at the station.
async fn with_one_entry() -> (Sqlite, Vec<RecordedEntry>) {
    let harness = Sqlite::new(ChangeRecorder::new(
        Arc::new(FixedClock::at(time("2026-01-15T09:30:00Z"))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    ))
    .await;
    write_notes(harness.unit(), &Actor::Person, &[example_note("note-1")])
        .await
        .unwrap_or_else(|e| panic!("the unit: {e}"));
    let recorded = harness.recorded().await;
    (harness, recorded)
}

/// Runs a statement, binding `id` to its parameter when it has one, and expects SQLite to refuse
/// it with `message`, leaving the entries as they were.
async fn assert_refused(
    harness: &Sqlite,
    recorded: &[RecordedEntry],
    attempt: &str,
    statement: &'static str,
    id: &str,
    message: &str,
) {
    let query = sqlx::query(statement);
    let query = if statement.contains('?') {
        query.bind(id)
    } else {
        query
    };
    match query.execute(harness.pool()).await {
        Ok(done) => panic!("{attempt} was let through: {done:?}"),
        Err(e) => assert!(
            e.as_database_error()
                .is_some_and(|e| e.message() == message),
            "{attempt} is refused with another message: {e}"
        ),
    }
    assert_eq!(harness.recorded().await, recorded, "after {attempt}");
}

#[tokio::test]
async fn ac3_an_entry_recorded_is_never_updated_deleted_emptied_or_replaced() {
    let (harness, recorded) = with_one_entry().await;
    let id = recorded[0].entry.id().hyphenated().to_string();
    let attempts = [
        ("an update", "UPDATE change_entry SET object_id = 'note-2'"),
        (
            "a deletion of the row",
            "DELETE FROM change_entry WHERE id = ?",
        ),
        ("a deletion of every row", "DELETE FROM change_entry"),
        (
            "a replacement of the identifier",
            "INSERT OR REPLACE INTO change_entry (id, happened_at, station_id, actor_kind, \
             object_kind, object_id, action, fields) SELECT id, happened_at, station_id, \
             actor_kind, object_kind, 'note-2', action, fields FROM change_entry WHERE id = ?",
        ),
        (
            "a replacement of the recording number",
            "INSERT OR REPLACE INTO change_entry (recording_number, id, happened_at, station_id, \
             actor_kind, object_kind, object_id, action, fields) SELECT recording_number, \
             '00000000-0000-0000-0000-0000000000ff', happened_at, station_id, actor_kind, \
             object_kind, 'note-2', action, fields FROM change_entry WHERE id = ?",
        ),
    ];
    for (attempt, statement) in attempts {
        assert_refused(
            &harness,
            &recorded,
            attempt,
            statement,
            &id,
            NEVER_CHANGED_OR_REMOVED,
        )
        .await;
    }
}

#[tokio::test]
async fn a_row_that_is_not_an_entry_is_refused() {
    let (harness, recorded) = with_one_entry().await;
    // A row is the actor's kind and name, the action and the fields.
    let rows = [
        (
            "an unknown action",
            ("person", None, "renamed", "[]"),
            "CHECK constraint failed: change_entry_action_known",
        ),
        (
            "a person with a name",
            ("person", Some("Personne exemple"), "created", "[]"),
            "CHECK constraint failed: change_entry_actor_whole",
        ),
        (
            "an assistant without a name",
            ("assistant", None, "created", "[]"),
            "CHECK constraint failed: change_entry_actor_whole",
        ),
        (
            "an unknown actor",
            ("account", Some("Compte exemple"), "created", "[]"),
            "CHECK constraint failed: change_entry_actor_whole",
        ),
        (
            "fields that are not JSON",
            ("person", None, "created", "not json"),
            "CHECK constraint failed: change_entry_fields_a_list",
        ),
        (
            "fields that are not a list",
            ("person", None, "created", "{}"),
            "CHECK constraint failed: change_entry_fields_a_list",
        ),
    ];
    for (attempt, (actor_kind, actor_name, action, fields), message) in rows {
        let inserted = sqlx::query(
            "INSERT INTO change_entry (id, happened_at, station_id, actor_kind, actor_name, \
             object_kind, object_id, action, fields) VALUES ('00000000-0000-0000-0000-0000000000ee', \
             '2026-01-15T09:30:00.000000000Z', '01930000-0000-7000-8000-000000000001', ?, ?, \
             'example-note', 'note-2', ?, ?)",
        )
        .bind(actor_kind)
        .bind(actor_name)
        .bind(action)
        .bind(fields)
        .execute(harness.pool())
        .await;
        match inserted {
            Ok(done) => panic!("{attempt} was let through: {done:?}"),
            Err(e) => assert!(
                e.as_database_error()
                    .is_some_and(|e| e.message() == message),
                "{attempt} is refused with another message: {e}"
            ),
        }
        assert_eq!(harness.recorded().await, recorded, "after {attempt}");
    }
}

#[tokio::test]
async fn a_unit_on_another_connection_waits_for_the_first_and_reads_what_it_committed() {
    let (harness, _) = with_one_entry().await;
    let (started, has_started) = oneshot::channel();
    let first_unit = Arc::clone(&harness.unit);
    // Spawned, so the unit runs on any thread of the runtime: its future is `Send`.
    let first = tokio::spawn(async move {
        first_unit
            .run(
                &Actor::Person,
                async |stores: &mut SqliteStores, entries: &mut Entries| {
                    let note = example_note("note-2");
                    stores.write(&note).await?;
                    entries.record(note_created(&note));
                    let _ = started.send(());
                    // The second unit asks for the lock meanwhile.
                    tokio::time::sleep(Duration::from_millis(300)).await;
                    Ok(Outcome::Commit(()))
                },
            )
            .await
    });
    has_started.await.expect("the first unit holds the lock");
    let read = harness
        .unit()
        .run(
            &Actor::Person,
            async |stores: &mut SqliteStores, entries: &mut Entries| {
                let read = stores.all().await?;
                let note = example_note("note-3");
                stores.write(&note).await?;
                entries.record(note_created(&note));
                Ok(Outcome::Commit(read))
            },
        )
        .await
        .unwrap_or_else(|e| panic!("the second unit: {e}"));
    first
        .await
        .expect("the first unit ends")
        .unwrap_or_else(|e| panic!("the first unit: {e}"));
    assert_eq!(read, [example_note("note-1"), example_note("note-2")]);
}

#[tokio::test]
async fn a_number_comes_back_to_the_same_bits() {
    let harness = Sqlite::new(ChangeRecorder::new(
        Arc::new(FixedClock::at(time("2026-01-15T09:30:00Z"))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    ))
    .await;
    // Example numbers spread over the doubles, with the bits of a simple generator.
    let mut bits: u64 = 0x2545_f491_4f6c_dd1d;
    let numbers: Vec<f64> = (0..2000)
        .filter_map(|_| {
            bits ^= bits << 13;
            bits ^= bits >> 7;
            bits ^= bits << 17;
            Some(f64::from_bits(bits)).filter(|n| n.is_finite())
        })
        .chain([
            0.1,
            1.0 / 3.0,
            2.638_344_616_030_823e-256,
            f64::MAX,
            f64::MIN_POSITIVE,
        ])
        .collect();
    let values: Vec<Value> = numbers.iter().map(|n| json!(n)).collect();
    harness
        .unit()
        .run(
            &Actor::Person,
            async |_: &mut SqliteStores, entries: &mut Entries| {
                entries.record(ObjectChange {
                    object_kind: "example-note".to_string(),
                    object_id: "note-1".to_string(),
                    action: ChangeAction::Created,
                    fields: vec![FieldChange::created("numbers", Value::Array(values))],
                });
                Ok(Outcome::Commit(()))
            },
        )
        .await
        .unwrap_or_else(|e| panic!("the unit: {e}"));
    let recorded = harness.recorded().await;
    let read: Vec<u64> = recorded[0].entry.fields()[0]
        .after()
        .and_then(Value::as_array)
        .expect("the numbers")
        .iter()
        .map(|n| n.as_f64().expect("a number").to_bits())
        .collect();
    let changed: Vec<(f64, f64)> = numbers
        .iter()
        .zip(&read)
        .filter(|(given, read)| given.to_bits() != **read)
        .map(|(given, read)| (*given, f64::from_bits(*read)))
        .collect();
    assert_eq!(read.len(), numbers.len());
    assert!(changed.is_empty(), "numbers read back changed: {changed:?}");
}

/// A row holding a source outside the closed list (CPT-24.5 AC2): the table refuses it, and one
/// written past its checks, as a tool that ignores them would, fails the read as corrupted, naming
/// its entry.
#[tokio::test]
async fn a_source_outside_the_list_is_refused_and_fails_the_read() {
    let (harness, recorded) = with_one_entry().await;
    let row = "INSERT INTO change_entry (id, happened_at, station_id, actor_kind, actor_name, \
               object_kind, object_id, action, fields, source) VALUES \
               ('00000000-0000-0000-0000-0000000000ef', '2026-01-15T09:30:00.000000000Z', \
               '01930000-0000-7000-8000-000000000001', 'person', NULL, 'example-note', 'note-2', \
               'created', '[{\"name\":\"text\",\"after\":\"Note exemple\"}]', 'radio')";
    assert_refused(
        &harness,
        &recorded,
        "a source outside the list",
        row,
        "",
        "CHECK constraint failed: change_entry_source_known",
    )
    .await;

    let mut connection = harness.pool().acquire().await.expect("a connection");
    for statement in [
        "PRAGMA ignore_check_constraints = ON",
        row,
        "PRAGMA ignore_check_constraints = OFF",
    ] {
        sqlx::query(statement)
            .execute(&mut *connection)
            .await
            .expect(statement);
    }
    drop(connection);
    let read = SqliteReadUnit::new(harness.pool().clone())
        .latest_entries(EntriesAsked {
            count: 2,
            before: None,
            actor: None,
        })
        .await;

    let failure = read.expect_err("a source outside the list").to_string();
    assert!(
        failure.contains("entry of the change journal 00000000-0000-0000-0000-0000000000ef")
            && failure.contains("its source is none the journal knows"),
        "{failure}"
    );
}
