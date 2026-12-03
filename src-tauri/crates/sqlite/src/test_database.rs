//! The database of a contract test: `comptoir.db` in a temporary folder of its own, migrated with
//! the migrations of Comptoir, removed with the folder when the test ends, also when it fails. So
//! the contract tests run side by side with no service to start. Its entries of the change journal
//! are read back from their rows by the reading of the journal.

use std::path::Path;

use comptoir_journal::{ChangeEntry, RecordedEntry};
use sqlx::SqlitePool;
use tempfile::TempDir;

use crate::Database;
use crate::journal_reading::{ALL_ENTRIES, EntryRow, recorded_of};

/// A migrated database, alone in its temporary folder until it is dropped.
pub struct TestDatabase {
    // Dropped in this order: the connections, then the folder.
    database: Database,
    folder: TempDir,
}

impl TestDatabase {
    /// A new database, migrated. Panics when it cannot be made: the test cannot run.
    pub async fn new() -> Self {
        let folder = TempDir::with_prefix("comptoir-test-")
            .unwrap_or_else(|e| panic!("a temporary folder for a test database: {e}"));
        let database = Database::open(folder.path())
            .await
            .unwrap_or_else(|e| panic!("the test database in {}: {e}", folder.path().display()));
        Self { database, folder }
    }

    /// The pool the adapter under test queries through.
    pub fn pool(&self) -> &SqlitePool {
        self.database.pool()
    }

    /// The database itself, for the operations of the whole database.
    pub fn database(&self) -> &Database {
        &self.database
    }

    /// The folder that holds the database.
    pub fn folder(&self) -> &Path {
        self.folder.path()
    }

    /// The database with these entries recorded after those it holds, in their order, each
    /// numbered by SQLite as a write unit records it: entries of any actor, station and time.
    pub async fn holding_entries(self, entries: impl IntoIterator<Item = ChangeEntry>) -> Self {
        let mut connection = self.pool().acquire().await.expect("a connection");
        for entry in entries {
            crate::write_unit::insert(&mut connection, &entry)
                .await
                .unwrap_or_else(|e| panic!("the entry {}: {e}", entry.id()));
        }
        drop(connection);
        self
    }

    /// The entries of the change journal, in the order of their recording, read back from their
    /// rows as the reading of the journal reads them. Panics on a row that is no entry: the test
    /// cannot go on.
    pub async fn recorded(&self) -> Vec<RecordedEntry> {
        sqlx::query_as::<_, EntryRow>(ALL_ENTRIES)
            .fetch_all(self.pool())
            .await
            .expect("the entries")
            .into_iter()
            .map(|row| recorded_of(row).unwrap_or_else(|e| panic!("an entry read back: {e}")))
            .collect()
    }
}
