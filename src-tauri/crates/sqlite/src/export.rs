//! The export of the data: a copy of the database in a file of its own, which an import reads back.
//!
//! The file is a SQLite database made by `VACUUM INTO`, which copies every table, the journal and
//! the migrations applied included, as one read transaction sees them: a consistent state, also
//! while another connection writes (a unit of the application or of the MCP server). Into the copy
//! goes one more table, `export`, which no migration creates: the version of the format, the
//! version of the application, the time of the clock and the station. The copy is written beside
//! the destination under a hidden temporary name, readable by its owner alone from its creation,
//! then renamed once complete and its folder flushed to the drive, so a failure, also a crash, never leaves a file that looks like an
//! export; on a failure the temporary file is removed.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use chrono::SecondsFormat;
use comptoir_kernel::Clock;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqliteSynchronous};
use sqlx::{Connection, SqliteConnection};
use tempfile::TempPath;

use crate::Database;

/// The version of the format of an export, kept in its table `export`. An import knows the formats
/// up to its own.
pub const EXPORT_FORMAT: i64 = 1;

/// The table that marks a file as an export, created in the copy alone, never in the database:
/// one row, the version of the format, the version of the application that wrote it, the time of
/// its clock in UTC (RFC 3339 with nine digits, as the journal writes it) and the station, a UUID
/// in lower case with hyphens, or null when the database never made one.
pub(crate) const CREATE_EXPORT: &str = "CREATE TABLE export (
  only_row INTEGER PRIMARY KEY CHECK (only_row = 1),
  format INTEGER NOT NULL,
  application_version TEXT NOT NULL,
  exported_at TEXT NOT NULL,
  station_id TEXT
) STRICT";

/// The station is read from the copy, in the transaction that writes the row, so the row names the
/// station the copy holds. A database whose station was never made (it is made at the first
/// reading of `about`) holds no station: the row then holds none either (null), which is what the
/// copy is.
const INSERT_EXPORT: &str = "INSERT INTO export (only_row, format, application_version, \
     exported_at, station_id) SELECT 1, ?, ?, ?, (SELECT id FROM station)";

/// Why an export failed. Whatever the step, nothing is left at the destination nor under the
/// temporary name.
#[derive(Debug)]
pub enum ExportError {
    /// The destination names no file in a folder.
    NoFileName { destination: PathBuf },
    /// The destination is the database file or its journal, which the export would replace.
    DatabaseFile { destination: PathBuf },
    /// The temporary file could not be created in the folder of the destination: a folder missing,
    /// or one the system refuses to write.
    Folder { folder: PathBuf, source: io::Error },
    /// SQLite could not copy the database into the temporary file.
    Copy(sqlx::Error),
    /// The table `export` could not be written into the copy.
    Stamp(sqlx::Error),
    /// The complete copy could not be renamed to the destination.
    Rename {
        destination: PathBuf,
        source: io::Error,
    },
    /// The file is at its destination, complete, but the system did not confirm that its folder
    /// reached the drive: a power cut could still lose its name.
    Flush {
        destination: PathBuf,
        source: io::Error,
    },
}

impl fmt::Display for ExportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoFileName { destination } => {
                write!(f, "{} names no file", destination.display())
            }
            Self::Folder { folder, source } => {
                write!(
                    f,
                    "no file can be written in {}: {source}",
                    folder.display()
                )
            }
            Self::DatabaseFile { destination } => write!(
                f,
                "{} is a file of the database in use",
                destination.display()
            ),
            Self::Copy(e) => write!(f, "the database could not be copied: {e}"),
            Self::Stamp(e) => write!(f, "the copy could not be marked as an export: {e}"),
            Self::Rename {
                destination,
                source,
            } => write!(
                f,
                "the copy could not be renamed to {}: {source}",
                destination.display()
            ),
            Self::Flush {
                destination,
                source,
            } => write!(
                f,
                "{} is written but its folder was not flushed to the drive: {source}",
                destination.display()
            ),
        }
    }
}

impl std::error::Error for ExportError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::NoFileName { .. } | Self::DatabaseFile { .. } => None,
            Self::Folder { source, .. }
            | Self::Rename { source, .. }
            | Self::Flush { source, .. } => Some(source),
            Self::Copy(e) | Self::Stamp(e) => Some(e),
        }
    }
}

impl Database {
    /// Exports the database to `destination`, replacing the file there: a copy of every table,
    /// with the table `export` holding the format, `version`, the time of `clock` and the station
    /// the copy holds. The file is readable by its owner alone. The export only reads the database:
    /// it never waits for the lock of writing nor takes it.
    pub async fn export(
        &self,
        destination: &Path,
        clock: &dyn Clock,
        version: &str,
    ) -> Result<(), ExportError> {
        let exported_at = clock.now();
        let Some(name) = destination.file_name() else {
            return Err(ExportError::NoFileName {
                destination: destination.to_path_buf(),
            });
        };
        let folder = match destination.parent() {
            Some(folder) if !folder.as_os_str().is_empty() => folder,
            _ => Path::new("."),
        };
        if self.is_one_of_its_files(folder, name) {
            return Err(ExportError::DatabaseFile {
                destination: destination.to_path_buf(),
            });
        }
        let folder_failed = |source| ExportError::Folder {
            folder: folder.to_path_buf(),
            source,
        };
        // Hidden, beside the destination so the rename stays in one volume, and created empty,
        // readable by its owner alone: VACUUM INTO writes into an empty file, which keeps its mode.
        // Dropped before its rename, it is removed.
        let mut prefix = std::ffi::OsString::from(".");
        prefix.push(name);
        prefix.push(".");
        let partial = tempfile::Builder::new()
            .prefix(&prefix)
            .suffix(".partial")
            .tempfile_in(folder)
            .map_err(folder_failed)?
            .into_temp_path();
        let Some(partial_text) = partial.to_str() else {
            return Err(folder_failed(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the path is not valid UTF-8",
            )));
        };
        sqlx::query("VACUUM INTO ?")
            .bind(partial_text)
            .execute(self.pool())
            .await
            .map_err(ExportError::Copy)?;
        let stamp = Stamp {
            version,
            exported_at: exported_at.to_rfc3339_opts(SecondsFormat::Nanos, true),
        };
        stamp_the_copy(&partial, &stamp)
            .await
            .map_err(ExportError::Stamp)?;
        partial
            .persist(destination)
            .map_err(|e| ExportError::Rename {
                destination: destination.to_path_buf(),
                source: e.error,
            })?;
        crate::sync_folder_of(destination).map_err(|source| ExportError::Flush {
            destination: destination.to_path_buf(),
            source,
        })
    }

    /// Whether `name` in `folder` is the database file or its journal: the folders compared once
    /// resolved, the names whatever the case of their letters, as the file system of macOS
    /// compares them. A folder that cannot be resolved does not exist, and holds none of them.
    fn is_one_of_its_files(&self, folder: &Path, name: &std::ffi::OsStr) -> bool {
        let (Some(own_folder), Some(own_name)) = (self.path().parent(), self.path().file_name())
        else {
            return false;
        };
        let (Ok(folder), Ok(own_folder)) = (folder.canonicalize(), own_folder.canonicalize())
        else {
            return false;
        };
        let name = name.to_string_lossy().to_lowercase();
        let own_name = own_name.to_string_lossy().to_lowercase();
        folder == own_folder
            && ["", "-wal", "-shm", "-journal"]
                .iter()
                .any(|suffix| name == format!("{own_name}{suffix}"))
    }
}

/// What the table `export` holds.
struct Stamp<'a> {
    version: &'a str,
    exported_at: String,
}

/// Writes the table `export` into the copy, in one transaction flushed to the drive. The copy is
/// left in the mode of a rollback journal, one file with nothing beside it, and its connection is
/// closed before this returns, also on a failure, so the copy can be renamed or removed.
async fn stamp_the_copy(copy: &TempPath, stamp: &Stamp<'_>) -> Result<(), sqlx::Error> {
    let options = SqliteConnectOptions::new()
        .filename(copy)
        .journal_mode(SqliteJournalMode::Delete)
        .synchronous(SqliteSynchronous::Full)
        .pragma("fullfsync", "ON");
    let mut connection = SqliteConnection::connect_with(&options).await?;
    let written = write_stamp(&mut connection, stamp).await;
    let closed = connection.close().await;
    written.and(closed)
}

async fn write_stamp(
    connection: &mut SqliteConnection,
    stamp: &Stamp<'_>,
) -> Result<(), sqlx::Error> {
    let mut transaction = connection.begin().await?;
    sqlx::query(CREATE_EXPORT)
        .execute(&mut *transaction)
        .await?;
    sqlx::query(INSERT_EXPORT)
        .bind(EXPORT_FORMAT)
        .bind(stamp.version)
        .bind(&stamp.exported_at)
        .execute(&mut *transaction)
        .await?;
    transaction.commit().await
}
