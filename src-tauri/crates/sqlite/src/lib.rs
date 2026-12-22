//! Where Comptoir keeps its data: `comptoir.db`, a SQLite file in the folder the application is
//! given for its data, opened through sqlx with the migrations of `migrations/`; the station it
//! belongs to; the write unit of a change with its entries of the change journal, and the read
//! unit of reads that span several stores, which reads the change journal too; the stores of
//! Purchasing, Recipes and Profitability (the venue, the fixed charges, the settings of the work,
//! the appliances, the price of the kWh, the channels and the sales on them with their packaging);
//! the forecast with its sales, its charges, its staff, its investments, its loans and aids and its
//! scenarios; the ledger of the readings by AI; the requests to validate; the export of the data to
//! a file, and its import.
//!
//! The database runs in WAL mode with foreign keys on and `synchronous` at `FULL`: in WAL mode the
//! default `NORMAL` may lose the last commits on a power cut, and a change the person saw saved
//! must survive one. `FULL` alone does not give it on macOS, whose `fsync` leaves the writes in the
//! drive's cache: `fullfsync` and `checkpoint_fullfsync` make SQLite flush that cache too
//! (`F_FULLFSYNC`), at each commit and each checkpoint. Elsewhere they change nothing. The tests
//! alone may open it without that flush of the drive's cache (see [`Durability`]).
//!
//! A migration never changes once shipped: sqlx records the checksum of each migration it applies
//! and refuses to start when a file no longer matches it (scripts/check-migrations-unchanged.sh
//! guards it in CI). Before pending migrations run, the database is copied beside itself, since a
//! migration may not be undone. A database written by a newer Comptoir is refused and left as it
//! was. The database, its journal and its backups are readable by their owner alone: other
//! accounts of the machine have no business reading the tea room's data.

mod appliances;
mod channels;
mod data_watch;
mod deletion_reading;
mod export;
mod fixed_charges;
mod forecast;
mod held;
mod import;
mod journal_reading;
mod kwh_prices;
mod purchasing;
mod read_unit;
mod readings;
mod recipes;
mod requests;
mod rows;
mod sales;
mod station;
#[cfg(feature = "test-support")]
pub mod test_database;
#[cfg(feature = "test-support")]
pub mod testing;
mod venue;
mod work_settings;
mod write_reading;
mod write_to_undo_reading;
mod write_unit;

pub use data_watch::DataWatch;
pub use export::{EXPORT_FORMAT, ExportError};
pub use held::{HeldAt, HeldData, HeldRow};
pub use import::{CheckedExport, HeldCounts, ImportError, Replaced, SchemaObject};
pub use read_unit::SqliteReadUnit;
pub use readings::SqliteReadingLedger;
pub use station::ImportedStation;
pub use write_unit::{SqliteStores, SqliteWriteUnit};

use std::ffi::OsString;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use sqlx::SqlitePool;
use sqlx::migrate::{MigrateError, Migrator};
use sqlx::sqlite::{SqliteConnectOptions, SqliteSynchronous};
use sqlx::{ConnectOptions, Connection};

/// How long a connection waits for the lock of writing that another holds (a unit of the
/// application or of the MCP server, two processes on one file) before it fails: far longer than a
/// unit holds it, since a unit does nothing slow and waits on nothing inside it.
pub const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

/// The name of the database file, in the folder of the application's data.
pub const DATABASE_FILE: &str = "comptoir.db";

/// The migrations of Comptoir, embedded at build.
pub static MIGRATIONS: Migrator = sqlx::migrate!("./migrations");

/// The variable of the environment that opens a database of a debug build without the flush of
/// the drive's cache, when it holds `1`: set by `scripts/rust-tests.sh` alone, for the tests,
/// whose thousands of commits each waited on that flush on macOS. A release build never reads it.
pub const WITHOUT_DRIVE_CACHE_FLUSH_VARIABLE: &str = "COMPTOIR_TESTS_WITHOUT_DRIVE_CACHE_FLUSH";

/// How far a commit goes before SQLite says it is done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Durability {
    /// The application's: `synchronous` at `FULL`, `fullfsync` and `checkpoint_fullfsync` on, so a
    /// commit is in the drive itself, out of its cache, when it returns.
    Full,
    /// The tests': as [`Durability::Full`], WAL and real files included, but with `fullfsync` and
    /// `checkpoint_fullfsync` off, so a commit waits on `fsync` alone. A release build does not
    /// have it.
    #[cfg(debug_assertions)]
    WithoutDriveCacheFlush,
}

impl Durability {
    /// The durability this process opens a database with: [`Durability::Full`] in a release
    /// build, whatever its environment; in a debug build too, unless
    /// [`WITHOUT_DRIVE_CACHE_FLUSH_VARIABLE`] holds `1`.
    pub fn of_this_process() -> Self {
        Self::of_variable(std::env::var_os(WITHOUT_DRIVE_CACHE_FLUSH_VARIABLE).as_deref())
    }

    /// The durability the value of [`WITHOUT_DRIVE_CACHE_FLUSH_VARIABLE`] asks: without the flush
    /// for `1` alone, in a debug build alone.
    #[cfg_attr(not(debug_assertions), allow(unused_variables))]
    fn of_variable(value: Option<&std::ffi::OsStr>) -> Self {
        #[cfg(debug_assertions)]
        if value.is_some_and(|value| value == "1") {
            return Self::WithoutDriveCacheFlush;
        }
        Self::Full
    }

    /// `options` with the syncs of this durability.
    fn applied_to(self, options: SqliteConnectOptions) -> SqliteConnectOptions {
        let flush = match self {
            Self::Full => "ON",
            #[cfg(debug_assertions)]
            Self::WithoutDriveCacheFlush => "OFF",
        };
        options
            .synchronous(SqliteSynchronous::Full)
            .pragma("fullfsync", flush)
            .pragma("checkpoint_fullfsync", flush)
    }
}

/// Why the database could not be opened.
#[derive(Debug)]
pub enum OpenError {
    /// A newer Comptoir migrated it: this version does not know its schema. The file is left as
    /// it was.
    NewerSchema { found: i64, known: i64 },
    /// SQLite refused to open, read or copy it.
    Database(sqlx::Error),
    /// A migration failed, or an applied migration no longer matches its file.
    Migration(MigrateError),
    /// The copy made before migrating could not be written or kept: nothing was migrated.
    Backup { path: PathBuf, source: io::Error },
    /// A file of the database could not be made readable by its owner alone.
    Private { path: PathBuf, source: io::Error },
}

impl fmt::Display for OpenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NewerSchema { found, known } => write!(
                f,
                "{DATABASE_FILE} was written by a newer version of Comptoir (its schema is {found}, \
                 this version knows up to {known}): update Comptoir to open it"
            ),
            Self::Database(e) => write!(f, "{DATABASE_FILE} could not be opened: {e}"),
            Self::Migration(e) => write!(f, "{DATABASE_FILE} could not be migrated: {e}"),
            Self::Backup { path, source } => write!(
                f,
                "{DATABASE_FILE} could not be copied to {} before migrating: {source}",
                path.display()
            ),
            Self::Private { path, source } => write!(
                f,
                "{} could not be made readable by its owner alone: {source}",
                path.display()
            ),
        }
    }
}

impl std::error::Error for OpenError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::NewerSchema { .. } => None,
            Self::Database(e) => Some(e),
            Self::Migration(e) => Some(e),
            Self::Backup { source, .. } | Self::Private { source, .. } => Some(source),
        }
    }
}

impl From<sqlx::Error> for OpenError {
    fn from(e: sqlx::Error) -> Self {
        Self::Database(e)
    }
}

/// The schema of a database, against the migrations a build of Comptoir knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Schema {
    /// Every migration the build knows is applied, and no other.
    Current,
    /// A migration the build knows is not applied: the application of this build migrates it.
    Older { found: i64, known: i64 },
    /// A migration the build does not know is applied: a newer Comptoir migrated it.
    Newer { found: i64, known: i64 },
}

/// Why a database could not be opened at the schema a build knows, without migrating it.
#[derive(Debug)]
pub enum OpenCurrentError {
    /// The folder holds no `comptoir.db`: nothing was created.
    Missing,
    /// The database is older than the build (see [`Schema::Older`]): it was left as it was.
    Older { found: i64, known: i64 },
    /// The database is newer than the build (see [`Schema::Newer`]): it was left as it was.
    Newer { found: i64, known: i64 },
    /// SQLite refused to open or read it.
    Database(sqlx::Error),
}

impl fmt::Display for OpenCurrentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing => write!(f, "there is no {DATABASE_FILE}"),
            Self::Older { found, known } => write!(
                f,
                "{DATABASE_FILE} is at schema {found}, older than this version's {known}"
            ),
            Self::Newer { found, known } => write!(
                f,
                "{DATABASE_FILE} is at schema {found}, newer than this version's {known}"
            ),
            Self::Database(e) => write!(f, "{DATABASE_FILE} could not be opened: {e}"),
        }
    }
}

impl std::error::Error for OpenCurrentError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Database(e) => Some(e),
            Self::Missing | Self::Older { .. } | Self::Newer { .. } => None,
        }
    }
}

/// The database of Comptoir, open and migrated.
pub struct Database {
    pool: SqlitePool,
    /// The database file, `comptoir.db` in the folder it was opened in.
    path: PathBuf,
}

impl Database {
    /// Opens `comptoir.db` in `folder`, creating it when missing, and applies the migrations of
    /// Comptoir. Opened again, nothing changes.
    pub async fn open(folder: &Path) -> Result<Self, OpenError> {
        Self::open_with(folder, &MIGRATIONS).await
    }

    /// [`Database::open`] with other migrations than Comptoir's: those of a test.
    pub async fn open_with(folder: &Path, migrations: &Migrator) -> Result<Self, OpenError> {
        Self::open_durably(folder, migrations, Durability::of_this_process()).await
    }

    /// [`Database::open_with`] with the durability given rather than the process's. A database it
    /// refuses is closed as [`Database::close`] closes it: closed by the pool alone, it could keep
    /// its `-wal` and `-shm` beside it, and a refused database is left as it was.
    pub async fn open_durably(
        folder: &Path,
        migrations: &Migrator,
        durability: Durability,
    ) -> Result<Self, OpenError> {
        let path = folder.join(DATABASE_FILE);
        create_private(&path).map_err(|source| OpenError::Private {
            path: path.clone(),
            source,
        })?;
        let options = durability.applied_to(
            SqliteConnectOptions::new()
                .filename(&path)
                .create_if_missing(true)
                .foreign_keys(true)
                .busy_timeout(BUSY_TIMEOUT),
        );
        let pool = SqlitePool::connect_with(options).await?;
        let database = Self { pool, path };
        if let Err(e) = into_wal(&database.pool).await {
            database.close().await;
            return Err(e.into());
        }
        let journal = ["", "-wal", "-shm"].map(|suffix| with_suffix(&database.path, suffix));
        for file in &journal {
            if let Err(source) = restrict_permissions(file) {
                database.close().await;
                return Err(OpenError::Private {
                    path: file.clone(),
                    source,
                });
            }
        }
        match prepare(&database.pool, &database.path, migrations).await {
            Ok(()) => Ok(database),
            Err(e) => {
                database.close().await;
                Err(e)
            }
        }
    }

    /// Opens `comptoir.db` in `folder` only when it is at the schema of `migrations`, as a process
    /// that shares it with the application does (the MCP server): it creates nothing, migrates
    /// nothing and changes no setting kept in the file, so a database it refuses is left as it was.
    /// Each connection takes the settings of [`Database::open`] that live with it: foreign keys,
    /// the busy timeout, the full syncs.
    pub async fn open_current(
        folder: &Path,
        migrations: &Migrator,
    ) -> Result<Self, OpenCurrentError> {
        Self::open_current_durably(folder, migrations, Durability::of_this_process()).await
    }

    /// [`Database::open_current`] with the durability given rather than the process's.
    pub async fn open_current_durably(
        folder: &Path,
        migrations: &Migrator,
        durability: Durability,
    ) -> Result<Self, OpenCurrentError> {
        let path = folder.join(DATABASE_FILE);
        if !path.is_file() {
            return Err(OpenCurrentError::Missing);
        }
        let options = durability.applied_to(
            SqliteConnectOptions::new()
                .filename(&path)
                .create_if_missing(false)
                .foreign_keys(true)
                .busy_timeout(BUSY_TIMEOUT),
        );
        let pool = SqlitePool::connect_with(options)
            .await
            .map_err(OpenCurrentError::Database)?;
        let database = Self { pool, path };
        match database.schema(migrations).await {
            Ok(Schema::Current) => Ok(database),
            Ok(Schema::Older { found, known }) => {
                database.close().await;
                Err(OpenCurrentError::Older { found, known })
            }
            Ok(Schema::Newer { found, known }) => {
                database.close().await;
                Err(OpenCurrentError::Newer { found, known })
            }
            Err(e) => {
                database.close().await;
                Err(OpenCurrentError::Database(e))
            }
        }
    }

    /// The schema of the database against `migrations`, read now: the application may migrate it
    /// while another process holds it open.
    pub async fn schema(&self, migrations: &Migrator) -> Result<Schema, sqlx::Error> {
        let known_versions: Vec<i64> = migrations.iter().map(|m| m.version).collect();
        let known = known_versions.iter().copied().max().unwrap_or(0);
        let applied = applied_versions(&self.pool).await?.unwrap_or_default();
        let found = applied.iter().copied().max().unwrap_or(0);
        Ok(if applied.iter().any(|v| !known_versions.contains(v)) {
            Schema::Newer { found, known }
        } else if known_versions.iter().any(|v| !applied.contains(v)) {
            Schema::Older { found, known }
        } else {
            Schema::Current
        })
    }

    /// The pool the adapters query through.
    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    /// The database file.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Closes every connection, the journal written back into the file first: SQLite writes it
    /// back as its last connection closes, and a connection of the pool may close on its thread
    /// after [`SqlitePool::close`] has returned, so the file would change after the close. Its
    /// files `-wal` and `-shm` are removed by SQLite on that thread, whenever it ends.
    pub async fn close(self) {
        // A checkpoint that fails leaves the journal to the last connection, as before.
        let _ = sqlx::query("PRAGMA wal_checkpoint(TRUNCATE)")
            .execute(&self.pool)
            .await;
        self.pool.close().await;
        // The connections of the pool may close at the same moment, each seeing another still
        // open, and leave the journal beside the file. One last connection, closed alone, writes
        // it back and removes it; it must read first, since SQLite opens the journal of a
        // connection at its first read, and a connection that read nothing leaves it as it is.
        if let Ok(mut connection) = SqliteConnectOptions::new()
            .filename(&self.path)
            .connect()
            .await
        {
            let _ = sqlx::query("SELECT count(*) FROM sqlite_master")
                .execute(&mut connection)
                .await;
            let _ = connection.close().await;
        }
    }
}

/// Puts the database in WAL mode as it is opened, when it is not yet: the mode is kept in the file,
/// so every connection opened later is in it. Never in the options of every connection, where each
/// new connection of the pool would set it again: setting it may need a lock no busy timeout waits
/// on, and a connection opened while another unit commits would fail at once with `database is
/// locked`. Reading the mode takes no lock.
async fn into_wal(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    let mode: String = sqlx::query_scalar("PRAGMA journal_mode")
        .fetch_one(pool)
        .await?;
    if mode != "wal" {
        sqlx::query("PRAGMA journal_mode = WAL")
            .execute(pool)
            .await?;
    }
    Ok(())
}

/// Refuses a newer schema, backs up a database with migrations pending, then migrates it and gives
/// each article, recipe and appliance kept without an icon the one its name suggests. A migration
/// is pending when it was never applied, also one numbered below the newest applied: sqlx applies
/// it too.
async fn prepare(pool: &SqlitePool, path: &Path, migrations: &Migrator) -> Result<(), OpenError> {
    let known = migrations.iter().map(|m| m.version).max().unwrap_or(0);
    if let Some(applied) = applied_versions(pool).await? {
        let found = applied.iter().copied().max().unwrap_or(0);
        if found > known {
            return Err(OpenError::NewerSchema { found, known });
        }
        let pending = migrations.iter().any(|m| !applied.contains(&m.version));
        if pending {
            back_up(pool, path, found).await?;
        }
    }
    migrations.run(pool).await.map_err(OpenError::Migration)?;
    let mut connection = pool.acquire().await?;
    purchasing::give_each_article_its_icon(&mut connection).await?;
    recipes::give_each_recipe_its_icon(&mut connection).await?;
    appliances::give_each_appliance_its_icon(&mut connection).await?;
    Ok(())
}

/// The migrations applied to the database; `None` for a database never migrated.
async fn applied_versions(pool: &SqlitePool) -> Result<Option<Vec<i64>>, sqlx::Error> {
    let (tracked,): (i64,) = sqlx::query_as(
        "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = '_sqlx_migrations'",
    )
    .fetch_one(pool)
    .await?;
    if tracked == 0 {
        return Ok(None);
    }
    let versions = sqlx::query_scalar("SELECT version FROM _sqlx_migrations WHERE success = 1")
        .fetch_all(pool)
        .await?;
    Ok(Some(versions))
}

/// Copies the database beside itself as `comptoir.db.bak-schema-<schema>`. The first copy of a
/// schema is kept: a later attempt may start from a database a failed migration left half done.
/// The copy is written under a temporary name, then renamed, so a copy cut short by a crash is
/// never taken for the backup.
async fn back_up(pool: &SqlitePool, path: &Path, schema: i64) -> Result<(), OpenError> {
    let target = with_suffix(path, &format!(".bak-schema-{schema}"));
    if target.exists() {
        return Ok(());
    }
    let partial = with_suffix(&target, ".partial");
    let failed = |source: io::Error| OpenError::Backup {
        path: target.clone(),
        source,
    };
    match std::fs::remove_file(&partial) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(failed(e)),
    }
    let Some(partial_text) = partial.to_str() else {
        return Err(failed(io::Error::new(
            io::ErrorKind::InvalidInput,
            "the path is not valid UTF-8",
        )));
    };
    // VACUUM INTO writes into an empty file, which keeps the mode it was created with.
    create_private(&partial).map_err(failed)?;
    sqlx::query("VACUUM INTO ?")
        .bind(partial_text)
        .execute(pool)
        .await
        .map_err(|e| failed(io::Error::other(e)))?;
    std::fs::rename(&partial, &target).map_err(failed)?;
    sync_folder_of(&target).map_err(failed)
}

/// Flushes the folder of `path` to the drive, so that a file just renamed there keeps its name
/// after a power cut.
pub(crate) fn sync_folder_of(path: &Path) -> io::Result<()> {
    let folder = match path.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => folder,
        _ => Path::new("."),
    };
    std::fs::File::open(folder)?.sync_all()
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = OsString::from(path.as_os_str());
    name.push(suffix);
    PathBuf::from(name)
}

/// Creates the file readable by its owner alone when it does not exist yet, before SQLite creates
/// it with the default mode. The journal files SQLite creates take the mode of the database.
#[cfg(unix)]
fn create_private(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::OpenOptionsExt;
    match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
    {
        Ok(_) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        Err(e) => Err(e),
    }
}

#[cfg(not(unix))]
fn create_private(_path: &Path) -> io::Result<()> {
    Ok(())
}

/// Makes the file, when it exists, readable by its owner alone: a database an earlier version or
/// another tool left readable by others.
#[cfg(unix)]
fn restrict_permissions(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let metadata = match std::fs::metadata(path) {
        Ok(metadata) => metadata,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
    };
    if metadata.permissions().mode() & 0o077 == 0 {
        return Ok(());
    }
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
}

#[cfg(not(unix))]
fn restrict_permissions(_path: &Path) -> io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use super::Durability;

    #[test]
    fn without_the_variable_or_with_another_value_than_1_a_database_opens_with_full_durability() {
        for value in [None, Some(""), Some("0"), Some("true"), Some("1 ")] {
            assert_eq!(
                Durability::of_variable(value.map(OsStr::new)),
                Durability::Full,
                "{value:?}"
            );
        }
    }

    #[cfg(debug_assertions)]
    #[test]
    fn with_the_variable_at_1_a_debug_build_opens_without_the_flush_of_the_drives_cache() {
        assert_eq!(
            Durability::of_variable(Some(OsStr::new("1"))),
            Durability::WithoutDriveCacheFlush
        );
    }
}
