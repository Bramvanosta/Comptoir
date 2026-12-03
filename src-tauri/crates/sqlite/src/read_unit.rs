//! The reads that span several stores outside any write unit: one read transaction, so that what
//! they read is the database at one time, without the lock of writing.

use sqlx::SqlitePool;

use crate::SqliteStores;

/// Reads through the stores of SQLite in one read transaction (a deferred `BEGIN`): in WAL mode
/// every read of the work sees the database as it was at its first read, and no write unit waits
/// for it, since it never takes the lock of writing a write unit takes (`BEGIN IMMEDIATE`). The
/// transaction is always rolled back: a read keeps nothing. The reading ports of the contexts that
/// a single statement cannot answer are written on it.
#[derive(Clone)]
pub struct SqliteReadUnit {
    pool: SqlitePool,
}

impl SqliteReadUnit {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    /// The pool the reads of a single statement go through, each its own read transaction.
    pub(crate) fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    /// Runs the reads of `work` in one read transaction, and gives what it read.
    pub async fn read<R, W>(&self, work: W) -> Result<R, sqlx::Error>
    where
        W: AsyncFnOnce(&mut SqliteStores) -> Result<R, sqlx::Error>,
    {
        let mut stores = SqliteStores::of(self.pool.begin().await?);
        let read = work(&mut stores).await;
        // A rollback that fails leaves the transaction to be rolled back when it is dropped.
        let _ = stores.into_transaction().rollback().await;
        read
    }
}
