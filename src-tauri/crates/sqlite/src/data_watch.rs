//! Whether another connection has written to the database since it was last asked: `PRAGMA
//! data_version` on a connection of its own, which SQLite changes when another connection commits
//! a change, without reading any data (<https://sqlite.org/pragma.html#pragma_data_version>).

use sqlx::{Connection, SqliteConnection};

use crate::Database;

/// A connection of its own that tells whether the database changed since it was last asked: a
/// write of the assistant's server, another process, or the application's own connections.
pub struct DataWatch {
    connection: SqliteConnection,
    version: i64,
}

impl Database {
    /// A watch of the changes written to the database from now on, on a connection taken out of
    /// the pool.
    pub async fn watch_the_changes(&self) -> Result<DataWatch, sqlx::Error> {
        let mut connection = self.pool().acquire().await?.detach();
        let version = data_version(&mut connection).await?;
        Ok(DataWatch {
            connection,
            version,
        })
    }
}

impl DataWatch {
    /// Whether another connection committed a change since the watch began or was last asked.
    pub async fn has_changed(&mut self) -> Result<bool, sqlx::Error> {
        let version = data_version(&mut self.connection).await?;
        let has_changed = version != self.version;
        self.version = version;
        Ok(has_changed)
    }

    /// Closes the connection of the watch.
    pub async fn close(self) -> Result<(), sqlx::Error> {
        self.connection.close().await
    }
}

async fn data_version(connection: &mut SqliteConnection) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("PRAGMA data_version")
        .fetch_one(connection)
        .await
}
