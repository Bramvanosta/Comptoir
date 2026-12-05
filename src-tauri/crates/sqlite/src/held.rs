//! What a database holds of data, read at one time: the entries of its change journal, counted, and
//! the identifier of every row of every other table; and, for a database not opened yet, the same
//! with its schema, read without migrating it. The row of `station`, which every opened
//! database holds, is no data, nor are the tables SQLite and sqlx keep for themselves, nor the
//! venue as the core makes it (CPT-12.5): its row and the entries of the system on it. A tool that
//! writes into a database only when it holds nothing, or only what that tool wrote, reads it here
//! (the loading of the example data, CPT-05.2).

use std::path::Path;

use sqlx::migrate::Migrator;
use sqlx::sqlite::SqliteConnectOptions;
use sqlx::{AssertSqlSafe, Connection, SqlitePool};

use crate::{BUSY_TIMEOUT, DATABASE_FILE, Database, Schema};

/// The tables of a database that hold no data: the row of the station, the row of the venue, which
/// the core makes at the opening of a database that has none, and the migrations applied. Those
/// SQLite keeps (`sqlite_sequence`, `sqlite_stat1`) are left out by their prefix.
const NOT_DATA: [&str; 3] = ["station", "venue", "_sqlx_migrations"];

/// The condition on an entry of the change journal that it is data: every entry but those of the
/// system on the venue, which the core writes as it makes the venue of a database that has none,
/// so that a database the application only opened holds no data. An entry of a person or of an
/// assistant on the venue is data.
macro_rules! an_entry_of_data {
    () => {
        "NOT (object_kind = 'venue' AND actor_kind = 'system')"
    };
}
pub(crate) use an_entry_of_data;

/// The change journal, whose entries are counted rather than named.
const JOURNAL: &str = "change_entry";

/// What a database holds of data.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HeldData {
    /// The entries of the change journal, but those of the system on the venue.
    pub entries: i64,
    /// Every row of every other table, in the order of the tables' names, then of the identifiers.
    pub rows: Vec<HeldRow>,
}

impl HeldData {
    /// Whether the database holds no data at all: no entry, no row.
    pub fn is_empty(&self) -> bool {
        self.entries == 0 && self.rows.is_empty()
    }
}

/// A row of a table of data, named by its table and its identifier as the table keeps it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct HeldRow {
    pub table: String,
    pub id: String,
}

impl Database {
    /// What the database holds of data, read in one read transaction, which never takes the lock
    /// of writing: every table but those that hold no data, each read by its `id`, a table added by
    /// a later migration included.
    pub async fn held_data(&self) -> Result<HeldData, sqlx::Error> {
        let mut connection = self.pool().acquire().await?;
        let mut reading = connection.begin().await?;
        let tables: Vec<String> = sqlx::query_scalar(
            "SELECT name FROM sqlite_schema WHERE type = 'table' \
             AND name NOT LIKE 'sqlite\\_%' ESCAPE '\\' ORDER BY name",
        )
        .fetch_all(&mut *reading)
        .await?;
        let mut held = HeldData::default();
        for table in tables
            .iter()
            .filter(|table| !NOT_DATA.contains(&table.as_str()))
        {
            if table == JOURNAL {
                held.entries = sqlx::query_scalar(concat!(
                    "SELECT count(*) FROM change_entry WHERE ",
                    an_entry_of_data!()
                ))
                .fetch_one(&mut *reading)
                .await?;
                continue;
            }
            let ids: Vec<String> = sqlx::query_scalar(AssertSqlSafe(format!(
                "SELECT CAST(id AS TEXT) FROM {} ORDER BY id",
                quoted(table)
            )))
            .fetch_all(&mut *reading)
            .await?;
            held.rows.extend(ids.into_iter().map(|id| HeldRow {
                table: table.clone(),
                id,
            }));
        }
        reading.rollback().await?;
        Ok(held)
    }
}

/// A name of SQLite between double quotes, its own double quotes doubled.
fn quoted(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

/// What the database of a folder holds, and its schema, read before anything opens it for writing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldAt {
    pub schema: Schema,
    pub data: HeldData,
}

impl Database {
    /// What `comptoir.db` in `folder` holds and its schema against `migrations`, read without
    /// creating, migrating or changing anything, so that a tool decides before it opens the
    /// database with [`Database::open`], which migrates it: none when the folder holds no
    /// database. A database of any schema is read, its tables of data each by its `id`.
    pub async fn held_in(
        folder: &Path,
        migrations: &Migrator,
    ) -> Result<Option<HeldAt>, sqlx::Error> {
        let path = folder.join(DATABASE_FILE);
        if !path.is_file() {
            return Ok(None);
        }
        let options = SqliteConnectOptions::new()
            .filename(&path)
            .create_if_missing(false)
            .busy_timeout(BUSY_TIMEOUT);
        let pool = SqlitePool::connect_with(options).await?;
        let database = Self { pool, path };
        let read = async {
            Ok(HeldAt {
                schema: database.schema(migrations).await?,
                data: database.held_data().await?,
            })
        }
        .await;
        database.close().await;
        read.map(Some)
    }
}
