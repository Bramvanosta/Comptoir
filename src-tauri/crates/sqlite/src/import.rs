//! The import of an export into a station: the file is never adopted as it is.
//!
//! A file chosen by a person may come from an older version of Comptoir, from a newer one, or be no
//! export at all, and a SQLite file can hold what runs when it is read: triggers, views, generated
//! columns, virtual tables whose module reads its own data. So only a regular file is taken, copied
//! into a temporary folder of its own, and the copy opened with `trusted_schema` off and
//! `cell_size_check` on. Before any row of it is read, only its schema is: a virtual table is
//! refused, the database must be written in UTF-8 and pass `PRAGMA quick_check` (a row that only
//! breaks a constraint of its table is left to the rows' copy, which names its table), its table
//! `export` must be a table and its table of the migrations must be the one sqlx writes. Then the table
//! `export` and the migrations are read: the format must be known and the migrations a prefix of
//! the application's (each by its version, its checksum and its success); then the whole schema is
//! compared with the one those migrations make, every object by its type, its name, its table and
//! its SQL, in both directions, and the station the file names must be an identifier. The copy is
//! then brought to the current schema by the application's migrations, each article it holds
//! without an icon given the one its name suggests, and a new database is built
//! from those migrations alone, into which the rows of each table are copied in the order of their
//! foreign keys: every constraint of the current schema judges every row.
//!
//! The comparison is by the text SQLite keeps of each object, which holds two risks the tests pin:
//! the text `ALTER TABLE … ADD COLUMN` writes back into a table's definition is SQLite's, so a
//! release of SQLite that wrote it otherwise would refuse the exports of an older one; and a table
//! SQLite makes itself, as `sqlite_stat1` after `ANALYZE` or `PRAGMA optimize`, is refused as an
//! object the migrations did not create, so the application must not run them on its database
//! without the import learning that table.
//!
//! The live database is never swapped for a file, which would break the pairing of the database and
//! its WAL under a connection that holds it (the MCP server's among them): the checked database is
//! attached to one connection of the pool, then one unit begun with `BEGIN IMMEDIATE` copies its
//! rows into the live tables, the row of `station` taking the file's when the file holds one. The
//! connection is closed after, never given back to the pool with the file attached. Every unit
//! after reads the station from the database, in whichever process it runs.
//!
//! An import onto a station that has data replaces it, never merges: the person is asked first
//! about what `held_counts` counts, a copy of the database is kept beside it by `VACUUM INTO`, then
//! one unit deletes the station's rows in the reverse order of their foreign keys and inserts the
//! file's, the triggers that refuse a deletion (those of the journal and of the requests) dropped
//! and created again inside it.
//! The station keeps its own row, never the file's, and a station with data that never made one is
//! refused; the entries keep the stations that wrote them. The import refuses when the journal
//! gained an entry since the count, every write recording one, before the copy and again inside the
//! unit, so that nothing is replaced that the person was not asked about or the copy does not hold.
//!
//! The venue the core made and the entries the system journaled of it are not data (CPT-12.5): a
//! station that holds nothing else imports as one without data, its venue and those entries
//! deleted, those triggers dropped and created again, before the file's rows are copied.
//! Either way the station then holds the file's venue, or none, which the application makes, and
//! the unit records in `imported_station`, after the rows the file holds there, each station its
//! journal brings but the station's own, with the day of the import, by which Activité names it.
//!
//! Each file of the work is reached through a pool of one connection, so that the migrations run
//! through sqlx's documented `Migrator::run` and `run_to`; the file system is touched on the
//! blocking threads of the runtime.

use std::fmt;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use comptoir_journal::StationId;
use comptoir_kernel::CalendarDay;
use sqlx::migrate::MigrateError;
use sqlx::pool::PoolConnection;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use sqlx::{AssertSqlSafe, Connection, Sqlite, SqliteConnection, SqlitePool};
use tempfile::TempDir;

use crate::export::{CREATE_EXPORT, EXPORT_FORMAT};
use crate::{DATABASE_FILE, Database, MIGRATIONS};

/// The first bytes of every SQLite database file.
const SQLITE_HEADER: &[u8; 16] = b"SQLite format 3\0";

/// The beginning of the definition of the table `export` of any format: format 1 writes
/// `CREATE_EXPORT`, a later one may add to it.
const EXPORT_TABLE: &str = "CREATE TABLE export (";

/// The table of the migrations sqlx keeps.
const MIGRATIONS_TABLE: &str = "_sqlx_migrations";

/// The names of the files of the work, in its temporary folder.
const COPY: &str = "copy.db";
const REFERENCE: &str = "reference.db";
const CHECKED: &str = "checked.db";

/// The objects of the schema of the file, read before anything else of it.
const SCHEMA: &str = "SELECT type, name, sql FROM main.sqlite_schema";

/// An object of the file that the migrations it was written at did not create, or created
/// otherwise: the first by name. The table `export`, read apart, is left out.
const AN_OBJECT_NOT_CREATED: &str = concat!(
    "SELECT type, name FROM (",
    "SELECT type, name, tbl_name, sql FROM main.sqlite_schema ",
    "WHERE NOT (type = 'table' AND name = 'export') ",
    "EXCEPT SELECT type, name, tbl_name, sql FROM reference.sqlite_schema",
    ") ORDER BY name LIMIT 1"
);

/// An object the migrations the file was written at create, which the file lacks: the first by
/// name.
const AN_OBJECT_MISSING: &str = concat!(
    "SELECT type, name FROM (",
    "SELECT type, name, tbl_name, sql FROM reference.sqlite_schema ",
    "EXCEPT SELECT type, name, tbl_name, sql FROM main.sqlite_schema",
    ") ORDER BY name LIMIT 1"
);

/// The tables of the data, those whose rows an import copies: every table of the database but
/// SQLite's own and the migrations sqlx keeps, which each database keeps for itself.
const TABLES_OF_THE_DATA: &str = "SELECT name FROM main.sqlite_schema WHERE type = 'table' \
     AND name NOT LIKE 'sqlite\\_%' ESCAPE '\\' AND name <> '_sqlx_migrations' ORDER BY name";

/// The tables a table refers to by its foreign keys.
const REFERRED_TABLES: &str =
    "SELECT DISTINCT \"table\" FROM pragma_foreign_key_list(?1, 'main') ORDER BY 1";

/// The columns of a table, in their order.
const COLUMNS: &str = "SELECT name FROM pragma_table_info(?1, 'main') ORDER BY cid";

/// The table whose single row holds the station.
const STATION_TABLE: &str = "station";

/// The table whose single row holds the venue, which the core makes at the opening of a database
/// that has none: it is replaced by the file's, as the data is, but a station that holds only the
/// venue the core made, and its entries, holds no data (`held::an_entry_of_data`).
const VENUE_TABLE: &str = "venue";

/// The table of the change journal.
const JOURNAL_TABLE: &str = "change_entry";

/// The table of the stations an import brought, each with the day of that import, which names
/// their entries in Activité: an import records those its file brings (`STATIONS_BROUGHT`).
const IMPORTED_STATION_TABLE: &str = "imported_station";

/// Whether the rows of a table are data that make a station hold data by themselves: every table
/// but the station's, the venue's and the journal's, whose entries are data but those of the
/// system on the venue, and the stations an import brought, which only name entries of the
/// journal.
fn holds_data_by_its_rows(table: &str) -> bool {
    ![
        STATION_TABLE,
        VENUE_TABLE,
        JOURNAL_TABLE,
        IMPORTED_STATION_TABLE,
    ]
    .contains(&table)
}

/// Records the stations an import brings, on the day `?1` of that import: each station of the
/// journal that is neither the station's nor one recorded already, the file's own rows copied
/// before, so that a station an earlier import brought keeps its day. Placed after every station
/// recorded, in the order of their first entry.
const STATIONS_BROUGHT: &str = concat!(
    "INSERT INTO main.imported_station (id, imported_on, place) ",
    "SELECT station_id, ?1, ",
    "(SELECT coalesce(max(place), 0) FROM main.imported_station) ",
    "+ row_number() OVER (ORDER BY min(recording_number)) ",
    "FROM main.change_entry ",
    "WHERE station_id NOT IN (SELECT id FROM main.station) ",
    "AND station_id NOT IN (SELECT id FROM main.imported_station) ",
    "GROUP BY station_id"
);

/// Records the stations the import of `day` brought, inside its unit.
async fn stations_brought(
    unit: &mut SqliteConnection,
    day: CalendarDay,
) -> Result<(), ImportError> {
    sqlx::query(STATIONS_BROUGHT)
        .bind(day.to_string())
        .execute(&mut *unit)
        .await?;
    Ok(())
}

/// Whether the journal of `main` holds an entry that is data.
const AN_ENTRY_OF_DATA_IN_MAIN: &str = concat!(
    "EXISTS (SELECT 1 FROM main.change_entry WHERE ",
    crate::held::an_entry_of_data!(),
    ")"
);

/// The primary result codes of SQLite the import tells apart.
const SQLITE_CORRUPT: i64 = 11;
const SQLITE_CONSTRAINT: i64 = 19;
const SQLITE_NOTADB: i64 = 26;

/// A kind of object of a SQLite schema.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchemaObject {
    Table,
    Index,
    Trigger,
    View,
}

impl SchemaObject {
    fn of(kind: &str) -> Option<Self> {
        match kind {
            "table" => Some(Self::Table),
            "index" => Some(Self::Index),
            "trigger" => Some(Self::Trigger),
            "view" => Some(Self::View),
            _ => None,
        }
    }
}

impl fmt::Display for SchemaObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Table => "table",
            Self::Index => "index",
            Self::Trigger => "trigger",
            Self::View => "view",
        })
    }
}

/// Why an import was refused or failed. Whatever the reason, the station is as it was.
#[derive(Debug)]
pub enum ImportError {
    /// The file could not be read.
    Unreadable(io::Error),
    /// What was chosen is no regular file: a folder, a pipe, a device.
    NotAFile,
    /// The file is no SQLite database, or one SQLite finds damaged.
    NotSqlite,
    /// The file is a SQLite database, but no export of Comptoir: no table `export` with its one
    /// row of a known format, no migrations, or a text encoding other than UTF-8.
    NotAnExport,
    /// The file is an export of a format newer than the ones this version reads.
    NewerFormat { found: i64, known: i64 },
    /// The file was written at a schema newer than this version's.
    NewerSchema { found: i64, known: i64 },
    /// A migration of the file is not the application's of the same place: another version, or
    /// the same version with another checksum, or one that did not succeed.
    OtherMigration { version: i64 },
    /// The file holds an object that the migrations it was written at did not create, or created
    /// otherwise, a virtual table among them.
    NotCreatedByTheMigrations { kind: SchemaObject, name: String },
    /// The file lacks an object that the migrations it was written at create.
    Missing { kind: SchemaObject, name: String },
    /// The station the file names is no identifier.
    StationNotAnIdentifier,
    /// The copy of the file could not be brought to the current schema.
    Migration(MigrateError),
    /// A row of this table breaks a constraint of the current schema.
    RowRefused { table: String, source: sqlx::Error },
    /// The station has data, which an import into an empty station never replaces: it was given
    /// some while the file was checked.
    StationHasData,
    /// The station wrote after what it held was counted and the person asked: nothing replaced.
    ChangedMeanwhile,
    /// The station that has data never made its identifier, which an import onto it keeps:
    /// nothing replaced.
    NoStation,
    /// The copy of the database kept before an import replaces its data could not be written:
    /// nothing replaced.
    CopyNotKept(io::Error),
    /// The temporary folder of the import could not be made.
    WorkFolder(io::Error),
    /// SQLite failed.
    Database(sqlx::Error),
}

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable(e) => write!(f, "the file could not be read: {e}"),
            Self::NotAFile => f.write_str("what was chosen is no regular file"),
            Self::NotSqlite => f.write_str("the file is no SQLite database, or a damaged one"),
            Self::NotAnExport => f.write_str("the file is no export of Comptoir"),
            Self::NewerFormat { found, known } => write!(
                f,
                "the export is of format {found}, this version reads up to {known}"
            ),
            Self::NewerSchema { found, known } => write!(
                f,
                "the export is at schema {found}, this version knows up to {known}"
            ),
            Self::OtherMigration { version } => write!(
                f,
                "the migration {version} of the export is not the application's"
            ),
            Self::NotCreatedByTheMigrations { kind, name } => write!(
                f,
                "the export holds the {kind} {name}, which its migrations did not create"
            ),
            Self::Missing { kind, name } => write!(
                f,
                "the export lacks the {kind} {name}, which its migrations create"
            ),
            Self::StationNotAnIdentifier => {
                f.write_str("the station the export names is no identifier")
            }
            Self::Migration(e) => {
                write!(
                    f,
                    "the export could not be brought to the current schema: {e}"
                )
            }
            Self::RowRefused { table, source } => {
                write!(f, "a row of the table {table} is refused: {source}")
            }
            Self::StationHasData => f.write_str("the station already has data"),
            Self::ChangedMeanwhile => {
                f.write_str("the station wrote after what it held was counted")
            }
            Self::NoStation => f.write_str("the station that has data never made its identifier"),
            Self::CopyNotKept(e) => write!(
                f,
                "the copy of the database to keep before replacing it could not be written: {e}"
            ),
            Self::WorkFolder(e) => write!(f, "the temporary folder could not be made: {e}"),
            Self::Database(e) => write!(f, "the import failed: {e}"),
        }
    }
}

impl std::error::Error for ImportError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Unreadable(e) | Self::WorkFolder(e) | Self::CopyNotKept(e) => Some(e),
            Self::Migration(e) => Some(e),
            Self::RowRefused { source, .. } => Some(source),
            Self::Database(e) => Some(e),
            Self::NotAFile
            | Self::NotSqlite
            | Self::NotAnExport
            | Self::NewerFormat { .. }
            | Self::NewerSchema { .. }
            | Self::OtherMigration { .. }
            | Self::NotCreatedByTheMigrations { .. }
            | Self::Missing { .. }
            | Self::StationNotAnIdentifier
            | Self::StationHasData
            | Self::ChangedMeanwhile
            | Self::NoStation => None,
        }
    }
}

impl From<sqlx::Error> for ImportError {
    fn from(e: sqlx::Error) -> Self {
        Self::Database(e)
    }
}

impl Database {
    /// Imports the export `file` into this database, which holds no data: every row of the file,
    /// checked by the current schema, in one unit. The station takes the file's identifier when
    /// the file holds one, and keeps its own otherwise (an export of a database that never made its
    /// station). The stations the file's journal brings are recorded with `day`, the day of the
    /// import at the station. Answers the station the database holds after, if any. Refused,
    /// nothing changes.
    pub async fn import_into_empty(
        &self,
        file: &Path,
        day: CalendarDay,
    ) -> Result<Option<StationId>, ImportError> {
        CheckedExport::of(file).await?.into_empty(self, day).await
    }

    /// What the station holds that an import would replace, read in one statement: the counts it
    /// says, whether any table of the data holds a row, and the last entry of its journal, which
    /// every write records.
    pub async fn held_counts(&self) -> Result<HeldCounts, sqlx::Error> {
        let mut connection = self.pool().acquire().await?;
        let tables = tables_in_foreign_key_order(&mut connection).await?;
        let any = tables
            .iter()
            .filter(|table| holds_data_by_its_rows(table))
            .map(|table| format!("EXISTS (SELECT 1 FROM main.{})", quoted(table)))
            .chain([AN_ENTRY_OF_DATA_IN_MAIN.to_string()])
            .collect::<Vec<_>>()
            .join(" OR ");
        // The names come from the schema of `main`, which the application's migrations made.
        let (articles, recipes, entries, last_entry, any): (i64, i64, i64, i64, bool) =
            sqlx::query_as(AssertSqlSafe(format!(
                "SELECT (SELECT count(*) FROM main.article), (SELECT count(*) FROM main.recipe), \
                 (SELECT count(*) FROM main.change_entry), {LAST_ENTRY}, {any}"
            )))
            .fetch_one(&mut *connection)
            .await?;
        let count = |n: i64| u64::try_from(n).unwrap_or_default();
        Ok(HeldCounts {
            articles: count(articles),
            recipes: count(recipes),
            entries: count(entries),
            any,
            last_entry,
        })
    }

    /// Copies the database beside itself, before an import replaces its data, as
    /// `comptoir.db.bak-import-<day>`, followed by `-2`, `-3`… when a copy of that day is kept
    /// already: a copy is never replaced. Made by `VACUUM INTO` into a hidden file readable by its
    /// owner alone, renamed once whole, its folder then flushed.
    async fn kept_copy(&self, day: CalendarDay) -> Result<PathBuf, ImportError> {
        let failed = ImportError::CopyNotKept;
        let folder = match self.path().parent() {
            Some(folder) if !folder.as_os_str().is_empty() => folder,
            _ => Path::new("."),
        };
        let named = format!("{DATABASE_FILE}.bak-import-{day}");
        let mut partial = tempfile::Builder::new()
            .prefix(&format!(".{named}."))
            .suffix(".partial")
            .tempfile_in(folder)
            .map_err(failed)?
            .into_temp_path();
        let partial_text = partial.to_str().ok_or_else(|| {
            failed(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the path is not valid UTF-8",
            ))
        })?;
        sqlx::query("VACUUM INTO ?")
            .bind(partial_text)
            .execute(self.pool())
            .await
            .map_err(|e| failed(io::Error::other(e)))?;
        // The copy reaches the drive before its name does.
        std::fs::File::open(&partial)
            .and_then(|written| written.sync_all())
            .map_err(failed)?;
        let mut place = 1_u32;
        let kept = loop {
            let target = if place == 1 {
                folder.join(&named)
            } else {
                folder.join(format!("{named}-{place}"))
            };
            match partial.persist_noclobber(&target) {
                Ok(()) => break target,
                Err(e) if e.error.kind() == io::ErrorKind::AlreadyExists => {
                    partial = e.path;
                    place += 1;
                }
                Err(e) => return Err(failed(e.error)),
            }
        };
        crate::sync_folder_of(&kept).map_err(failed)?;
        Ok(kept)
    }

    /// Attaches the checked database to a connection of the pool closed after: never given back to
    /// the pool with the file attached, so it needs no `DETACH`, whose failure after the commit
    /// would be taken for a refusal.
    async fn attached(&self, checked: &Path) -> Result<PoolConnection<Sqlite>, ImportError> {
        let mut connection = self.pool().acquire().await?;
        connection.close_on_drop();
        // SQLite refuses ATTACH inside a transaction: attached first, then the unit.
        sqlx::query("ATTACH DATABASE ? AS import")
            .bind(text_of(checked)?)
            .execute(&mut *connection)
            .await?;
        Ok(connection)
    }
}

/// Removes a copy kept for an import that replaced nothing, on the blocking threads: a copy the
/// system cannot remove is left beside the database, where it harms nothing.
async fn removed(copy: &Path) {
    let copy = copy.to_path_buf();
    let _ = tokio::task::spawn_blocking(move || {
        std::fs::remove_file(&copy)?;
        crate::sync_folder_of(&copy)
    })
    .await;
}

/// The last entry of the journal of `main`, by its recording number, 0 for none.
const LAST_ENTRY: &str = "(SELECT coalesce(max(recording_number), 0) FROM main.change_entry)";

/// What a station holds that an import replaces, counted for the person to be asked: the articles,
/// the recipes and the entries of its journal, and what tells whether it changed after they were
/// counted. Not `HeldData` (`held.rs`), which names every row, for a tool that writes only into a
/// database holding nothing or only what it wrote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeldCounts {
    pub articles: u64,
    pub recipes: u64,
    pub entries: u64,
    /// Whether any table of the data holds a row, `station` and the venue as the core made it left
    /// out.
    any: bool,
    /// The recording number of the last entry: every write records one, so the data are those
    /// counted as long as it stays.
    last_entry: i64,
}

impl HeldCounts {
    /// Whether the station holds no data: an import then adopts the file's station.
    pub fn is_empty(&self) -> bool {
        !self.any
    }
}

/// An import onto a station that had data, done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Replaced {
    /// The copy of the database as it was before, kept beside it.
    pub copy: PathBuf,
    /// The station the database holds, its own.
    pub station: Option<StationId>,
}

/// An export checked and its rows taken into a database the application's migrations alone made,
/// in a temporary folder of its own, removed when it is done with or dropped: what an import copies
/// into the station.
pub struct CheckedExport {
    work: TempDir,
}

impl CheckedExport {
    /// Checks the export `file` and builds the database an import copies from. Refused, nothing of
    /// the station is read or changed.
    pub async fn of(file: &Path) -> Result<Self, ImportError> {
        let file = file.to_path_buf();
        let work = blocking(move || copied_into_a_work_folder(&file)).await?;
        let checked = Self { work };
        match checked_database(checked.work.path()).await {
            Ok(_) => Ok(checked),
            Err(e) => {
                checked.discard().await;
                Err(e)
            }
        }
    }

    /// Copies the rows into `database`, which holds no data, in one unit: refused when it has some.
    /// The station takes the file's identifier when the file holds one, and the stations the
    /// file's journal brings are recorded with `day`, the day of the import at the station.
    /// Answers the station the database holds after, if any.
    pub async fn into_empty(
        self,
        database: &Database,
        day: CalendarDay,
    ) -> Result<Option<StationId>, ImportError> {
        let imported = async {
            let mut connection = database.attached(&self.checked()).await?;
            into_empty_in_one_unit(&mut connection, day).await
        }
        .await;
        self.discard().await;
        imported
    }

    /// Replaces the data of `database` by the rows of the export: a copy of the database is kept
    /// beside it first (`comptoir.db.bak-import-<day>`), then one unit deletes its rows and inserts
    /// the file's, the triggers that refuse a deletion dropped and created again from the schema
    /// the migrations made, the row of `station` kept and never replaced (a station that never made one is refused
    /// as `NoStation`). Refused, as `ChangedMeanwhile`, when the station wrote after `held` was
    /// read, the person having been asked about what `held` says: checked before the copy, then
    /// again inside the unit, which then removes the copy it no longer needs. The stations the
    /// file's journal brings are recorded with `day`, the day of the import at the station.
    pub async fn replacing(
        self,
        database: &Database,
        held: &HeldCounts,
        day: CalendarDay,
    ) -> Result<Replaced, ImportError> {
        let replaced = async {
            let last: i64 = sqlx::query_scalar(AssertSqlSafe(format!("SELECT {LAST_ENTRY}")))
                .fetch_one(database.pool())
                .await?;
            if last != held.last_entry {
                return Err(ImportError::ChangedMeanwhile);
            }
            let copy = database.kept_copy(day).await?;
            let mut connection = database.attached(&self.checked()).await?;
            match replacing_in_one_unit(&mut connection, held.last_entry, day).await {
                Ok(station) => Ok(Replaced { copy, station }),
                Err(ImportError::ChangedMeanwhile) => {
                    // Rolled back before any deletion: the copy holds nothing the station lost.
                    drop(connection);
                    removed(&copy).await;
                    Err(ImportError::ChangedMeanwhile)
                }
                Err(e) => Err(e),
            }
        }
        .await;
        self.discard().await;
        replaced
    }

    /// Removes the temporary folder, on the blocking threads: a folder the system cannot remove is
    /// left to it.
    pub async fn discard(self) {
        let work = self.work;
        let _ = tokio::task::spawn_blocking(move || drop(work)).await;
    }

    fn checked(&self) -> PathBuf {
        self.work.path().join(CHECKED)
    }
}

/// Runs work of the file system on the blocking threads of the runtime.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, ImportError> + Send + 'static,
) -> Result<T, ImportError> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|e| ImportError::WorkFolder(io::Error::other(e)))?
}

/// The work folder of an import, holding a copy of `file`, readable and writable by its owner
/// alone, once `file` is known to be a regular file beginning as SQLite does.
fn copied_into_a_work_folder(file: &Path) -> Result<TempDir, ImportError> {
    let metadata = std::fs::metadata(file).map_err(ImportError::Unreadable)?;
    if !metadata.is_file() {
        return Err(ImportError::NotAFile);
    }
    let work = TempDir::with_prefix("comptoir-import-").map_err(ImportError::WorkFolder)?;
    let copy = work.path().join(COPY);
    std::fs::copy(file, &copy).map_err(ImportError::Unreadable)?;
    owner_only(&copy).map_err(ImportError::WorkFolder)?;
    if !holds_the_sqlite_header(&copy).map_err(ImportError::Unreadable)? {
        return Err(ImportError::NotSqlite);
    }
    Ok(work)
}

/// The copy keeps the mode of the file, which may be read only: the copy is migrated.
#[cfg(unix)]
fn owner_only(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
}

#[cfg(not(unix))]
fn owner_only(_path: &Path) -> io::Result<()> {
    Ok(())
}

/// The unit of the import on the live database: refused when the station has data, else the rows
/// of every table of the attached database, the station's row replaced when the file holds one.
/// The venue the core made and its entries, which are no data, are replaced too: the triggers of
/// the tables kept for good, which refuse a deletion, are dropped and created again inside the unit.
/// The stations the file brings are then recorded on `day`.
async fn into_empty_in_one_unit(
    connection: &mut SqliteConnection,
    day: CalendarDay,
) -> Result<Option<StationId>, ImportError> {
    let tables = tables_in_foreign_key_order(connection).await?;
    in_one_unit(connection, async |unit: &mut SqliteConnection| {
        for table in tables.iter().filter(|table| holds_data_by_its_rows(table)) {
            let held: bool = sqlx::query_scalar(AssertSqlSafe(format!(
                "SELECT EXISTS (SELECT 1 FROM main.{})",
                quoted(table)
            )))
            .fetch_one(&mut *unit)
            .await?;
            if held {
                return Err(ImportError::StationHasData);
            }
        }
        let journal_held: bool =
            sqlx::query_scalar(AssertSqlSafe(format!("SELECT {AN_ENTRY_OF_DATA_IN_MAIN}")))
                .fetch_one(&mut *unit)
                .await?;
        if journal_held {
            return Err(ImportError::StationHasData);
        }
        without_the_kept_triggers(unit).await?;
        for table in [JOURNAL_TABLE, VENUE_TABLE, IMPORTED_STATION_TABLE] {
            sqlx::query(AssertSqlSafe(format!("DELETE FROM main.{}", quoted(table))))
                .execute(&mut *unit)
                .await?;
        }
        sqlx::query("DELETE FROM main.sqlite_sequence")
            .execute(&mut *unit)
            .await?;
        sqlx::query("DELETE FROM main.station WHERE EXISTS (SELECT 1 FROM import.station)")
            .execute(&mut *unit)
            .await?;
        for table in &tables {
            copy_rows(unit, table, "import").await?;
        }
        stations_brought(unit, day).await?;
        with_the_kept_triggers_again(unit).await
    })
    .await
}

/// Drops the triggers of `main` on the tables whose rows are kept for good, which refuse that a row
/// is removed: an entry of the journal, a request.
async fn without_the_kept_triggers(unit: &mut SqliteConnection) -> Result<(), ImportError> {
    let triggers: Vec<String> = sqlx::query_scalar(KEPT_TRIGGERS_OF_MAIN)
        .fetch_all(&mut *unit)
        .await?;
    for trigger in &triggers {
        sqlx::query(AssertSqlSafe(format!(
            "DROP TRIGGER main.{}",
            quoted(trigger)
        )))
        .execute(&mut *unit)
        .await?;
    }
    Ok(())
}

/// Creates the triggers of the tables kept for good again as the migrations made them, which the
/// attached database holds. SQLite's schema changes are part of the transaction: a failure leaves the
/// triggers as they were.
async fn with_the_kept_triggers_again(unit: &mut SqliteConnection) -> Result<(), ImportError> {
    let definitions: Vec<String> = sqlx::query_scalar(KEPT_TRIGGERS_OF_THE_MIGRATIONS)
        .fetch_all(&mut *unit)
        .await?;
    for definition in definitions {
        // The definitions of the database the application's migrations made in the work folder.
        sqlx::query(AssertSqlSafe(definition))
            .execute(&mut *unit)
            .await?;
    }
    Ok(())
}

/// The unit of the import onto a station that has data: refused when its journal holds an entry
/// after `last_entry`, else the triggers of the tables kept for good dropped, the rows of every
/// table deleted in the reverse order of their foreign keys and those of the attached database
/// inserted, the station's own row kept and never replaced (a station that never made one is
/// refused), the stations the file brings recorded on `day`, and the triggers created again as the
/// migrations made them, which the attached database holds. SQLite's schema changes are part of
/// the transaction: a failure leaves the triggers as they were.
async fn replacing_in_one_unit(
    connection: &mut SqliteConnection,
    last_entry: i64,
    day: CalendarDay,
) -> Result<Option<StationId>, ImportError> {
    let tables = tables_in_foreign_key_order(connection).await?;
    in_one_unit(connection, async |unit: &mut SqliteConnection| {
        let last: i64 = sqlx::query_scalar(AssertSqlSafe(format!("SELECT {LAST_ENTRY}")))
            .fetch_one(&mut *unit)
            .await?;
        if last != last_entry {
            return Err(ImportError::ChangedMeanwhile);
        }
        without_the_kept_triggers(unit).await?;
        let station_made: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM main.station)")
            .fetch_one(&mut *unit)
            .await?;
        if !station_made {
            return Err(ImportError::NoStation);
        }
        let replaced = |table: &&String| *table != STATION_TABLE;
        for table in tables.iter().rev().filter(replaced) {
            sqlx::query(AssertSqlSafe(format!("DELETE FROM main.{}", quoted(table))))
                .execute(&mut *unit)
                .await?;
        }
        // The numbers SQLite gives the entries start again from those of the file.
        sqlx::query("DELETE FROM main.sqlite_sequence")
            .execute(&mut *unit)
            .await?;
        for table in tables.iter().filter(replaced) {
            copy_rows(unit, table, "import").await?;
        }
        stations_brought(unit, day).await?;
        with_the_kept_triggers_again(unit).await
    })
    .await
}

/// The tables whose rows are kept for good, each refusing by its triggers that a row is removed: the
/// change journal and the requests. The import drops their triggers and creates them again, and a
/// test holds that the migrations make no trigger on another table.
macro_rules! kept_tables {
    () => {
        "('change_entry', 'request')"
    };
}

/// The triggers of the tables kept for good in the live database, by name.
const KEPT_TRIGGERS_OF_MAIN: &str = concat!(
    "SELECT name FROM main.sqlite_schema WHERE type = 'trigger' AND tbl_name IN ",
    kept_tables!(),
    " ORDER BY name"
);

/// The definitions of the triggers of the tables kept for good the migrations made, held by the
/// checked database: unqualified, each is created in `main`, on its table.
const KEPT_TRIGGERS_OF_THE_MIGRATIONS: &str = concat!(
    "SELECT sql FROM import.sqlite_schema WHERE type = 'trigger' AND tbl_name IN ",
    kept_tables!(),
    " ORDER BY name"
);

/// Runs `work` in one unit begun with `BEGIN IMMEDIATE`, which holds the lock of writing, then
/// answers the station the database holds: committed when the work and that read succeed, rolled
/// back otherwise.
async fn in_one_unit(
    connection: &mut SqliteConnection,
    work: impl AsyncFnOnce(&mut SqliteConnection) -> Result<(), ImportError>,
) -> Result<Option<StationId>, ImportError> {
    let mut unit = connection.begin_with("BEGIN IMMEDIATE").await?;
    let done = async {
        work(&mut unit).await?;
        let station: Option<String> = sqlx::query_scalar("SELECT id FROM main.station")
            .fetch_optional(&mut *unit)
            .await?;
        station
            .map(|id| crate::rows::id_of("station", &id).map(StationId::new))
            .transpose()
            .map_err(ImportError::Database)
    }
    .await;
    match done {
        Ok(station) => {
            unit.commit().await?;
            Ok(station)
        }
        Err(e) => {
            let _ = unit.rollback().await;
            Err(e)
        }
    }
}

/// Builds the checked database in `folder` from the copy there: the copy checked, brought to the
/// current schema, then its rows copied into a database the migrations alone made. Answers its
/// path.
async fn checked_database(folder: &Path) -> Result<PathBuf, ImportError> {
    let copy = folder.join(COPY);
    let copy_pool = untrusted(&copy, false).await.map_err(unreadable)?;
    let migrated = async {
        checked_against_its_migrations(&copy_pool, folder).await?;
        MIGRATIONS
            .run(&copy_pool)
            .await
            .map_err(ImportError::Migration)?;
        let mut connection = the_connection(&copy_pool).await?;
        crate::purchasing::give_each_article_its_icon(&mut connection).await?;
        crate::recipes::give_each_recipe_its_icon(&mut connection).await?;
        crate::appliances::give_each_appliance_its_icon(&mut connection).await?;
        Ok::<(), ImportError>(())
    }
    .await;
    copy_pool.close().await;
    migrated?;
    let checked = folder.join(CHECKED);
    let pool = untrusted(&checked, true).await?;
    let built = built_from(&pool, &copy).await;
    pool.close().await;
    built?;
    Ok(checked)
}

/// Whether the file begins as every SQLite database does: a file too short to hold the header is
/// none.
fn holds_the_sqlite_header(file: &Path) -> io::Result<bool> {
    let mut header = [0_u8; 16];
    match std::fs::File::open(file)?.read_exact(&mut header) {
        Ok(()) => Ok(&header == SQLITE_HEADER),
        Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => Ok(false),
        Err(e) => Err(e),
    }
}

/// A pool of one connection on a file of the import, in the mode of a rollback journal, foreign
/// keys on, no function of the file's schema run unless SQLite holds it harmless
/// (`trusted_schema` off), and the size of every cell checked as it is read (`cell_size_check`),
/// as SQLite advises for a database of unknown origin.
async fn untrusted(path: &Path, create: bool) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(create)
        .journal_mode(SqliteJournalMode::Delete)
        .foreign_keys(true)
        .pragma("trusted_schema", "OFF")
        .pragma("cell_size_check", "ON");
    SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
}

/// The one connection of a pool of the work, closed rather than given back, so that what it
/// attached never outlives it.
async fn the_connection(pool: &SqlitePool) -> Result<PoolConnection<Sqlite>, sqlx::Error> {
    let mut connection = pool.acquire().await?;
    connection.close_on_drop();
    Ok(connection)
}

/// The primary result code of a failure of SQLite.
fn primary_code(e: &sqlx::Error) -> Option<i64> {
    match e {
        sqlx::Error::Database(database) => database
            .code()
            .and_then(|code| code.parse::<i64>().ok())
            .map(|code| code & 0xff),
        _ => None,
    }
}

/// A failure of SQLite on the file it was given: a file SQLite says is no database, or a damaged
/// one, is no SQLite it can read.
fn unreadable(e: sqlx::Error) -> ImportError {
    match primary_code(&e) {
        Some(SQLITE_CORRUPT | SQLITE_NOTADB) => ImportError::NotSqlite,
        _ => ImportError::Database(e),
    }
}

/// A failure of the copy of the rows of `table` into the checked database: a constraint of the
/// current schema refuses a row; a damaged file is no SQLite it can read; anything else is a
/// failure of SQLite.
fn refused_row(table: &str, e: sqlx::Error) -> ImportError {
    match primary_code(&e) {
        Some(SQLITE_CONSTRAINT) => ImportError::RowRefused {
            table: table.to_string(),
            source: e,
        },
        _ => unreadable(e),
    }
}

/// Refuses the copy unless it is an export of a known format, written at a prefix of the
/// application's migrations, holding exactly what those migrations create besides the table
/// `export`, and naming a station that is an identifier. The schema is read and checked before any
/// row, and only rows of tables whose definition is known are read.
async fn checked_against_its_migrations(
    copy: &SqlitePool,
    folder: &Path,
) -> Result<(), ImportError> {
    let mut connection = the_connection(copy).await.map_err(unreadable)?;
    let encoding: String = sqlx::query_scalar("PRAGMA encoding")
        .fetch_one(&mut *connection)
        .await
        .map_err(unreadable)?;
    if encoding != "UTF-8" {
        return Err(ImportError::NotAnExport);
    }
    let objects: Vec<(String, String, Option<String>)> = sqlx::query_as(SCHEMA)
        .fetch_all(&mut *connection)
        .await
        .map_err(unreadable)?;
    // A virtual table answers its reads through its module, from data the file holds: none is
    // read, nor checked by `quick_check`, which may call its module too.
    if let Some((_, name, _)) = objects.iter().find(|(_, _, sql)| {
        sql.as_deref().is_some_and(|sql| {
            sql.trim_start()
                .to_ascii_uppercase()
                .starts_with("CREATE VIRTUAL TABLE")
        })
    }) {
        return Err(ImportError::NotCreatedByTheMigrations {
            kind: SchemaObject::Table,
            name: name.clone(),
        });
    }
    let findings: Vec<String> = sqlx::query_scalar("PRAGMA quick_check")
        .fetch_all(&mut *connection)
        .await
        .map_err(unreadable)?;
    if findings != ["ok"] && findings.iter().any(|finding| is_damage(finding)) {
        return Err(ImportError::NotSqlite);
    }
    let table = |name: &str| {
        objects
            .iter()
            .find(|(kind, n, _)| kind == "table" && n == name)
            .map(|(_, _, sql)| sql.as_deref().unwrap_or_default())
    };
    let Some(export_definition) = table("export") else {
        return Err(ImportError::NotAnExport);
    };
    if !export_definition.starts_with(EXPORT_TABLE) {
        return Err(ImportError::NotAnExport);
    }
    let Some(migrations_definition) = table(MIGRATIONS_TABLE) else {
        return Err(ImportError::NotAnExport);
    };
    // The reference: a database the migrations make, at first with none applied, which holds the
    // table of the migrations as sqlx writes it.
    let reference = untrusted(&folder.join(REFERENCE), true).await?;
    let compared = async {
        MIGRATIONS
            .run_to(0, &reference)
            .await
            .map_err(ImportError::Migration)?;
        let written: Option<String> = sqlx::query_scalar(
            "SELECT sql FROM sqlite_schema WHERE type = 'table' AND name = '_sqlx_migrations'",
        )
        .fetch_optional(&reference)
        .await?;
        if written.as_deref() != Some(migrations_definition) {
            return Err(ImportError::NotCreatedByTheMigrations {
                kind: SchemaObject::Table,
                name: MIGRATIONS_TABLE.to_string(),
            });
        }
        let found = checked_migrations(&mut connection, export_definition).await?;
        MIGRATIONS
            .run_to(found, &reference)
            .await
            .map_err(ImportError::Migration)
    }
    .await;
    reference.close().await;
    compared?;
    sqlx::query("ATTACH DATABASE ? AS reference")
        .bind(text_of(&folder.join(REFERENCE))?)
        .execute(&mut *connection)
        .await?;
    differences(&mut connection).await?;
    if table(STATION_TABLE).is_some() {
        let stations: Vec<String> = sqlx::query_scalar("SELECT id FROM main.station")
            .fetch_all(&mut *connection)
            .await
            .map_err(|_| ImportError::StationNotAnIdentifier)?;
        if stations
            .iter()
            .any(|id| crate::rows::id_of("station", id).is_err())
        {
            return Err(ImportError::StationNotAnIdentifier);
        }
    }
    Ok(())
}

/// Whether a finding of `PRAGMA quick_check` is a damage of the file. A row that breaks a
/// constraint of its table (a CHECK, a NOT NULL, the type of a column of a STRICT table) is no
/// damage: the copy into the checked database refuses it, naming its table.
fn is_damage(finding: &str) -> bool {
    let breaks_a_constraint = finding.starts_with("CHECK constraint failed in ")
        || finding.starts_with("NULL value in ")
        || (finding.starts_with("non-") && finding.contains(" value in "));
    !breaks_a_constraint
}

/// The format of the table `export`, whose definition begins as every format's, then the
/// migrations of the file, both tables now known: answers the last migration applied.
async fn checked_migrations(
    connection: &mut SqliteConnection,
    export_definition: &str,
) -> Result<i64, ImportError> {
    let formats: Vec<i64> = sqlx::query_scalar("SELECT format FROM export")
        .fetch_all(&mut *connection)
        .await
        .map_err(|_| ImportError::NotAnExport)?;
    let [format] = formats[..] else {
        return Err(ImportError::NotAnExport);
    };
    if format > EXPORT_FORMAT {
        return Err(ImportError::NewerFormat {
            found: format,
            known: EXPORT_FORMAT,
        });
    }
    if format < 1 || export_definition != CREATE_EXPORT {
        return Err(ImportError::NotAnExport);
    }
    let applied: Vec<(i64, Vec<u8>, bool)> =
        sqlx::query_as("SELECT version, checksum, success FROM _sqlx_migrations ORDER BY version")
            .fetch_all(&mut *connection)
            .await
            .map_err(|_| ImportError::NotAnExport)?;
    if applied.is_empty() {
        return Err(ImportError::NotAnExport);
    }
    let ours: Vec<_> = MIGRATIONS
        .iter()
        .filter(|migration| migration.migration_type.is_up_migration())
        .collect();
    let known = ours.iter().map(|m| m.version).max().unwrap_or(0);
    let found = applied.iter().map(|(v, _, _)| *v).max().unwrap_or(0);
    if found > known {
        return Err(ImportError::NewerSchema { found, known });
    }
    for (place, (version, checksum, success)) in applied.iter().enumerate() {
        let same = ours.get(place).is_some_and(|migration| {
            migration.version == *version && *migration.checksum == checksum[..] && *success
        });
        if !same {
            return Err(ImportError::OtherMigration { version: *version });
        }
    }
    Ok(found)
}

/// The first object of the file the reference did not create, then the first the file lacks.
async fn differences(connection: &mut SqliteConnection) -> Result<(), ImportError> {
    let not_created: Option<(String, String)> = sqlx::query_as(AN_OBJECT_NOT_CREATED)
        .fetch_optional(&mut *connection)
        .await?;
    if let Some((kind, name)) = not_created {
        let kind = SchemaObject::of(&kind).ok_or(ImportError::NotAnExport)?;
        return Err(ImportError::NotCreatedByTheMigrations { kind, name });
    }
    let missing: Option<(String, String)> = sqlx::query_as(AN_OBJECT_MISSING)
        .fetch_optional(&mut *connection)
        .await?;
    if let Some((kind, name)) = missing {
        let kind = SchemaObject::of(&kind).ok_or(ImportError::NotAnExport)?;
        return Err(ImportError::Missing { kind, name });
    }
    Ok(())
}

/// Makes the checked database: the application's migrations, then the rows of the migrated copy,
/// table by table in the order of their foreign keys, in one transaction. A row a constraint
/// refuses fails the import, naming its table.
async fn built_from(checked: &SqlitePool, copy: &Path) -> Result<(), ImportError> {
    MIGRATIONS
        .run(checked)
        .await
        .map_err(ImportError::Migration)?;
    let mut connection = the_connection(checked).await?;
    sqlx::query("ATTACH DATABASE ? AS source")
        .bind(text_of(copy)?)
        .execute(&mut *connection)
        .await?;
    let tables = tables_in_foreign_key_order(&mut connection).await?;
    let mut transaction = connection.begin().await?;
    for table in &tables {
        copy_rows(&mut transaction, table, "source")
            .await
            .map_err(|e| refused_row(table, e))?;
    }
    transaction.commit().await?;
    Ok(())
}

/// Copies every row of `table` of the attached database `from` into the same table of `main`, by
/// the columns of `main`.
async fn copy_rows(
    connection: &mut SqliteConnection,
    table: &str,
    from: &'static str,
) -> Result<(), sqlx::Error> {
    let columns: Vec<String> = sqlx::query_scalar(COLUMNS)
        .bind(table)
        .fetch_all(&mut *connection)
        .await?;
    let columns = columns
        .iter()
        .map(|column| quoted(column))
        .collect::<Vec<_>>()
        .join(", ");
    let table = quoted(table);
    // The names come from the schema of `main`, which the application's migrations made.
    sqlx::query(AssertSqlSafe(format!(
        "INSERT INTO main.{table} ({columns}) SELECT {columns} FROM {from}.{table}"
    )))
    .execute(&mut *connection)
    .await?;
    Ok(())
}

/// The tables of the data of `main`, each after the tables its foreign keys refer to, otherwise by
/// name.
async fn tables_in_foreign_key_order(
    connection: &mut SqliteConnection,
) -> Result<Vec<String>, sqlx::Error> {
    let names: Vec<String> = sqlx::query_scalar(TABLES_OF_THE_DATA)
        .fetch_all(&mut *connection)
        .await?;
    let mut referring = Vec::with_capacity(names.len());
    for name in &names {
        let referred: Vec<String> = sqlx::query_scalar(REFERRED_TABLES)
            .bind(name)
            .fetch_all(&mut *connection)
            .await?;
        let referred: Vec<String> = referred.into_iter().filter(|r| r != name).collect();
        referring.push((name.clone(), referred));
    }
    let mut ordered: Vec<String> = Vec::with_capacity(names.len());
    while !referring.is_empty() {
        let Some(place) = referring
            .iter()
            .position(|(_, referred)| referred.iter().all(|r| ordered.contains(r)))
        else {
            panic!(
                "the migrations of Comptoir hold a cycle of foreign keys between the tables {:?}",
                referring.iter().map(|(name, _)| name).collect::<Vec<_>>()
            );
        };
        ordered.push(referring.remove(place).0);
    }
    Ok(ordered)
}

/// A name of SQL quoted as an identifier.
fn quoted(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

/// A path as SQLite takes it in `ATTACH`.
fn text_of(path: &Path) -> Result<&str, ImportError> {
    path.to_str().ok_or_else(|| {
        ImportError::WorkFolder(io::Error::new(
            io::ErrorKind::InvalidInput,
            "the path is not valid UTF-8",
        ))
    })
}

#[cfg(test)]
mod tests {
    //! What a failure of SQLite is taken for, on failures a real SQLite gives.

    use super::*;

    /// A database of one table of a hundred rows, each of a hundred bytes, its pages past the
    /// first damaged when `damaged`, and the failure of reading them.
    async fn failure_reading(damaged: bool) -> sqlx::Error {
        let folder = TempDir::new().expect("a folder");
        let path = folder.path().join("exemple.db");
        let options = SqliteConnectOptions::new()
            .filename(&path)
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Delete);
        let mut connection = SqliteConnection::connect_with(&options)
            .await
            .expect("the database");
        sqlx::raw_sql(
            "CREATE TABLE example (text TEXT NOT NULL CHECK (text <> '')); \
             WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 100) \
             INSERT INTO example SELECT printf('%0100d', i) FROM n;",
        )
        .execute(&mut connection)
        .await
        .expect("the rows");
        connection.close().await.expect("closed");
        if damaged {
            let mut bytes = std::fs::read(&path).expect("the file");
            for byte in bytes.iter_mut().skip(4096) {
                *byte = 0xA5;
            }
            std::fs::write(&path, bytes).expect("the damaged file");
        }
        let mut connection = SqliteConnection::connect_with(&options)
            .await
            .expect("the database");
        let statement = if damaged {
            "SELECT count(*) FROM example WHERE text LIKE '%'"
        } else {
            "INSERT INTO example (text) VALUES ('')"
        };
        let failure = sqlx::query(statement)
            .execute(&mut connection)
            .await
            .expect_err("a failure");
        let _ = connection.close().await;
        failure
    }

    #[tokio::test]
    async fn a_constraint_refusing_a_row_is_a_row_refused_naming_its_table() {
        let failure = failure_reading(false).await;
        assert_eq!(primary_code(&failure), Some(SQLITE_CONSTRAINT), "{failure}");
        match refused_row("example", failure) {
            ImportError::RowRefused { table, .. } => assert_eq!(table, "example"),
            other => panic!("taken for {other:?}"),
        }
    }

    #[tokio::test]
    async fn a_damaged_page_is_no_sqlite_whether_read_or_copied() {
        let failure = failure_reading(true).await;
        assert_eq!(primary_code(&failure), Some(SQLITE_CORRUPT), "{failure}");
        let copied = refused_row("example", failure);
        assert!(matches!(copied, ImportError::NotSqlite), "{copied:?}");
        let read = unreadable(failure_reading(true).await);
        assert!(matches!(read, ImportError::NotSqlite), "{read:?}");
    }

    #[test]
    fn a_row_breaking_a_constraint_is_no_damage_of_the_file() {
        assert!(!is_damage("CHECK constraint failed in article"));
        assert!(!is_damage("NULL value in article.name"));
        assert!(!is_damage("non-INTEGER value in offer.pack_numerator"));
        assert!(is_damage(
            "*** in database main ***\nPage 5: btreeInitPage() returns error code 11"
        ));
        assert!(is_damage("row 3 missing from index offer_supplier"));
    }

    #[test]
    fn any_other_failure_is_a_failure_of_sqlite() {
        let copied = refused_row("example", sqlx::Error::RowNotFound);
        assert!(matches!(copied, ImportError::Database(_)), "{copied:?}");
        let read = unreadable(sqlx::Error::PoolTimedOut);
        assert!(matches!(read, ImportError::Database(_)), "{read:?}");
    }
}
