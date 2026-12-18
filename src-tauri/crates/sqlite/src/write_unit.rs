//! The write unit on SQLite: a piece of work and the entries of the change journal it records, in
//! one transaction, all or nothing.

use chrono::SecondsFormat;
use comptoir_journal::{
    Actor, ChangeEntry, ChangeRecorder, Entries, FieldChange, Outcome, Source, StationId,
};
use comptoir_journal::{WriteFailure, WriteUnit};
use serde_json::{Map, Value};
use sqlx::{Sqlite, SqliteConnection, SqlitePool, Transaction};

/// The stores of a unit on SQLite: its transaction, through which the stores a context declares
/// read and write. The trait of a context's stores and this type are each of another crate than
/// the context's tests, so the orphan rule leaves one place for their implementation: this crate,
/// the SQLite adapter, writes the implementation of each context's stores for this type.
pub struct SqliteStores {
    transaction: Transaction<'static, Sqlite>,
    invoice_rows: u64,
}

impl SqliteStores {
    /// The connection of the unit's transaction.
    pub fn connection(&mut self) -> &mut SqliteConnection {
        &mut self.transaction
    }

    /// Counts the rows an invoice store changed by one statement (its `rows_affected()`,
    /// SQLite's `changes()`): a write the change journal does not tell, which the unit keeps
    /// when its work marks it (`Entries::keep_invoice_outside_the_journal`) and every other row
    /// it changed went with an entry. An invoice store calls it after each statement that
    /// writes.
    pub fn changed_invoice_rows(&mut self, rows: u64) {
        self.invoice_rows += rows;
    }

    pub(crate) fn of(transaction: Transaction<'static, Sqlite>) -> Self {
        Self {
            transaction,
            invoice_rows: 0,
        }
    }

    pub(crate) fn into_transaction(self) -> Transaction<'static, Sqlite> {
        self.transaction
    }
}

/// The write unit of a database. It opens a transaction that takes the lock of writing as it
/// begins (`BEGIN IMMEDIATE`): another unit waits for it to end, and what the work reads stays
/// as it read it until then. A deferred transaction would read first, and its first write would
/// fail when another unit wrote in between. The work runs inside; on `Outcome::Commit` the
/// entries it recorded are inserted and the transaction committed. On `Outcome::Undo`, on any
/// failure, and when no entry was recorded, the transaction is rolled back; a work that changed
/// rows (SQLite's `total_changes()` on the unit's connection, counted before and after it) but
/// recorded no entry fails with `WriteFailure::Unrecorded`, unless it marked an invoice as kept
/// outside the journal (`Entries::keep_invoice_outside_the_journal`) and every row it changed is
/// one the invoice store counted (`SqliteStores::changed_invoice_rows`): it is committed then
/// without an entry. SQLite's `total_changes()` counts the rows a trigger changes too, which
/// `changes()` leaves out: an invoice store whose statement fires a trigger fails `Unrecorded`,
/// never commits more than its invoice.
pub struct SqliteWriteUnit {
    pool: SqlitePool,
    recorder: ChangeRecorder,
}

impl SqliteWriteUnit {
    pub fn new(pool: SqlitePool, recorder: ChangeRecorder) -> Self {
        Self { pool, recorder }
    }

    /// The unit on the same database whose writes start from `source`: each of its entries holds
    /// it, as the composition of a command gives it.
    #[must_use]
    pub fn from_source(&self, source: Source) -> Self {
        Self {
            pool: self.pool.clone(),
            recorder: self.recorder.clone().from_source(source),
        }
    }

    /// The pool the reads outside any unit go through.
    pub(crate) fn pool(&self) -> &SqlitePool {
        &self.pool
    }
}

impl WriteUnit for SqliteWriteUnit {
    type Stores = SqliteStores;
    type Error = sqlx::Error;

    async fn run<R, W>(&self, actor: &Actor, work: W) -> Result<R, WriteFailure<sqlx::Error>>
    where
        W: AsyncFnOnce(&mut SqliteStores, &mut Entries) -> Result<Outcome<R>, sqlx::Error>,
    {
        let failed = WriteFailure::Failed;
        let transaction = self
            .pool
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(failed)?;
        let mut stores = SqliteStores::of(transaction);
        let changes_before = total_changes(stores.connection()).await.map_err(failed)?;
        // The station is read inside the unit, which holds the lock of writing: an import may
        // have replaced it since this unit was composed. A database that never made its station
        // takes the recorder's.
        let kept: Option<String> = sqlx::query_scalar("SELECT id FROM station")
            .fetch_optional(stores.connection())
            .await
            .map_err(failed)?;
        let station = match kept {
            Some(id) => StationId::new(crate::rows::id_of("station", &id).map_err(failed)?),
            None => self.recorder.station(),
        };
        let mut entries = self.recorder.entries_on(actor, station);
        let outcome = work(&mut stores, &mut entries).await;
        let outside_the_journal = entries.is_keeping_an_invoice_outside_the_journal();
        let invoice_rows = stores.invoice_rows;
        let mut transaction = stores.transaction;
        // Whatever ends the unit without a commit, the rollback's own failure is not what the
        // unit returns: a transaction whose rollback fails is rolled back when it is dropped.
        let (value, entries) = match (outcome, entries.into_entries()) {
            (Ok(Outcome::Commit(value)), Ok(entries)) if !entries.is_empty() => (value, entries),
            (Ok(Outcome::Commit(value)), Ok(_)) => {
                let changed =
                    total_changes(&mut transaction).await.map_err(failed)? - changes_before;
                // Kept without an entry only when every row it changed is a row of an invoice,
                // as the invoice store counted them.
                if outside_the_journal && i64::try_from(invoice_rows).ok() == Some(changed) {
                    transaction.commit().await.map_err(failed)?;
                    return Ok(value);
                }
                let _ = transaction.rollback().await;
                if changed != 0 {
                    return Err(WriteFailure::Unrecorded);
                }
                return Ok(value);
            }
            (Ok(Outcome::Undo(value)), Ok(_)) => {
                let _ = transaction.rollback().await;
                return Ok(value);
            }
            (Err(e), _) => {
                let _ = transaction.rollback().await;
                return Err(failed(e));
            }
            (Ok(_), Err(refusal)) => {
                let _ = transaction.rollback().await;
                return Err(WriteFailure::Refused(refusal));
            }
        };
        for entry in &entries {
            insert(&mut transaction, entry).await.map_err(failed)?;
        }
        transaction.commit().await.map_err(failed)?;
        Ok(value)
    }
}

/// The rows changed on the connection since it was opened, as SQLite counts them.
async fn total_changes(connection: &mut SqliteConnection) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT total_changes()")
        .fetch_one(connection)
        .await
}

/// The fields of an entry as the journal keeps them: a JSON list of `{"name", "before"?,
/// "after"?}`.
fn fields_as_json(fields: &[FieldChange]) -> String {
    let list = fields
        .iter()
        .map(|field| {
            let mut object = Map::new();
            object.insert("name".to_string(), Value::from(field.name()));
            if let Some(before) = field.before() {
                object.insert("before".to_string(), before.clone());
            }
            if let Some(after) = field.after() {
                object.insert("after".to_string(), after.clone());
            }
            Value::Object(object)
        })
        .collect();
    Value::Array(list).to_string()
}

/// Inserts an entry; SQLite gives it its recording number.
pub(crate) async fn insert(
    connection: &mut SqliteConnection,
    entry: &ChangeEntry,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO change_entry (id, happened_at, station_id, actor_kind, actor_name, \
         object_kind, object_id, action, fields, source, write_id, undoes_write_id) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(entry.id().hyphenated())
    .bind(
        entry
            .happened_at()
            .to_rfc3339_opts(SecondsFormat::Nanos, true),
    )
    .bind(entry.station().uuid().hyphenated())
    .bind(entry.actor().kind().as_str())
    .bind(entry.actor().name())
    .bind(entry.object_kind())
    .bind(entry.object_id())
    .bind(entry.action().as_str())
    .bind(fields_as_json(entry.fields()))
    .bind(entry.source().map(Source::as_str))
    .bind(entry.write().map(|write| write.to_string()))
    .bind(entry.undoes().map(|write| write.to_string()))
    .execute(connection)
    .await
    .map(|_| ())
}

/// The example store of the contract of the write unit, over the table `example_note` a test
/// creates.
#[cfg(feature = "test-support")]
impl comptoir_journal::testing::contract::ExampleNotes for SqliteStores {
    type Error = sqlx::Error;

    async fn write(
        &mut self,
        note: &comptoir_journal::testing::contract::ExampleNote,
    ) -> Result<(), sqlx::Error> {
        sqlx::query("INSERT INTO example_note (id, text) VALUES (?, ?)")
            .bind(&note.id)
            .bind(&note.text)
            .execute(self.connection())
            .await
            .map(|_| ())
    }

    async fn all(
        &mut self,
    ) -> Result<Vec<comptoir_journal::testing::contract::ExampleNote>, sqlx::Error> {
        let notes: Vec<(String, String)> =
            sqlx::query_as("SELECT id, text FROM example_note ORDER BY id")
                .fetch_all(self.connection())
                .await?;
        Ok(notes
            .into_iter()
            .map(|(id, text)| comptoir_journal::testing::contract::ExampleNote { id, text })
            .collect())
    }

    async fn write_invoice(&mut self, id: &str) -> Result<(), sqlx::Error> {
        let written = sqlx::query("INSERT INTO example_invoice (id) VALUES (?)")
            .bind(id)
            .execute(self.connection())
            .await?;
        self.changed_invoice_rows(written.rows_affected());
        Ok(())
    }
}
