//! What the application does at start before its window opens: it opens the database in the
//! folder of its data, and makes the venue when the database has none, in the time zone of the
//! system (CPT-12.5); when that database cannot be opened it says why in a native dialog and
//! quits, rather than open a window that would show nothing. The dialog and the exit are ports,
//! given by the desktop shell (`desktop.rs`) and by the tests (`tests/startup.rs`).

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use std::sync::Arc;

use comptoir_journal::{StationId, WriteFailure};
use comptoir_kernel::{CalendarDay, Clock, TimeZone};
use comptoir_sqlite::{Database, OpenError};

use crate::PRODUCT_NAME;
#[cfg(any(debug_assertions, feature = "journeys", feature = "example-data"))]
use crate::adapters::ShellTime;
use crate::adapters::{SystemClock, UuidV7Generator, system_time_zone};
use crate::purchasing::SqliteFailure;
use crate::venue::{MADE_AT_THE_OPENING, VenueMakingPorts, venue_made_when_none};

/// How the application was built: a developer's build (`debug_assertions`) or the one that ships.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Build {
    Development,
    Release,
}

impl Build {
    /// The build of this binary.
    pub const CURRENT: Build = if cfg!(debug_assertions) {
        Build::Development
    } else {
        Build::Release
    };
}

/// The variable of the environment that names another folder for the data, in a development
/// build alone: a developer's run of the application on a folder of its own.
pub const DATA_FOLDER_VARIABLE: &str = "COMPTOIR_DATA_FOLDER";

/// The suffix of the folder of a development build, beside the application's own.
const DEVELOPMENT_SUFFIX: &str = ".dev";

/// A folder for the data the application refuses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DataFolderRefusal {
    /// `COMPTOIR_DATA_FOLDER` names a relative path, which would depend on where the
    /// application was started.
    Relative(PathBuf),
}

impl std::fmt::Display for DataFolderRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Relative(path) => write!(
                f,
                "{DATA_FOLDER_VARIABLE} must name an absolute path, not {}",
                path.display()
            ),
        }
    }
}

impl std::error::Error for DataFolderRefusal {}

/// The folder of the data. A release takes the application's own (`own`, the folder of its
/// identifier) whatever the environment says. A development build never takes it, so a
/// developer's run never migrates the data of the venue: it takes the absolute folder
/// `COMPTOIR_DATA_FOLDER` names (`named`), or else the folder of the identifier followed by
/// `.dev`, beside the application's own.
pub fn data_folder(
    build: Build,
    named: Option<OsString>,
    own: &Path,
) -> Result<PathBuf, DataFolderRefusal> {
    match build {
        Build::Release => Ok(own.to_path_buf()),
        Build::Development => match named {
            Some(folder) if !folder.is_empty() => {
                let folder = PathBuf::from(folder);
                if folder.is_absolute() {
                    Ok(folder)
                } else {
                    Err(DataFolderRefusal::Relative(folder))
                }
            }
            _ => {
                let mut name = own.file_name().unwrap_or_default().to_os_string();
                name.push(DEVELOPMENT_SUFFIX);
                Ok(own.with_file_name(name))
            }
        },
    }
}

/// The title of the dialog of a refusal.
pub const REFUSAL_TITLE: &str = concat!(
    env!("COMPTOIR_PRODUCT_NAME"),
    " ne peut pas ouvrir ses données."
);

/// The one button of the dialog of a refusal, which quits the application.
pub const QUIT_BUTTON: &str = "Quitter";

/// The status the application quits with after a refusal.
pub const REFUSAL_EXIT_CODE: i32 = 1;

/// Why the data could not be opened, as the dialog says it under its title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub reason: String,
}

/// The native dialog that says a refusal, with its one button. `closed` is called once the
/// person has closed it.
pub trait RefusalDialog {
    fn show(&self, refusal: &Refusal, closed: Box<dyn FnOnce() + Send>);
}

/// The end of the application, with its status.
pub trait Exit: Send + 'static {
    fn exit(&self, code: i32);
}

/// The data of the station, open: its database and the station it belongs to, which every entry
/// of the change journal names.
pub struct OpenedData {
    pub database: Database,
    pub station: StationId,
}

/// Opens the database in `folder`, creating the folder when it is missing, reads its station,
/// made at the first opening, and makes its venue in the time zone of the system when it has none.
/// When it cannot be opened or read, shows why in the dialog, asks the exit once the dialog is
/// closed, and gives nothing: the caller opens no window. The database is left as it was (see
/// `comptoir_sqlite`).
pub async fn open_data(
    folder: &Path,
    dialog: &impl RefusalDialog,
    exit: impl Exit,
) -> Option<OpenedData> {
    open_data_in(folder, &system_time_zone(), dialog, exit).await
}

/// `open_data` with the system in the time zone given, which a venue made at this opening takes.
pub async fn open_data_in(
    folder: &Path,
    system_zone: &TimeZone,
    dialog: &impl RefusalDialog,
    exit: impl Exit,
) -> Option<OpenedData> {
    let opened = match std::fs::create_dir_all(folder) {
        Ok(()) => opened_with_its_station(folder, system_zone, None).await,
        Err(e) => Err(format!(
            "Le dossier de tes données n'a pas pu être créé : {e}."
        )),
    };
    match opened {
        Ok(data) => Some(data),
        Err(reason) => {
            let refusal = Refusal {
                reason: format!("{reason}\n\nDossier : {}", folder.display()),
            };
            dialog.show(&refusal, Box::new(move || exit.exit(REFUSAL_EXIT_CODE)));
            None
        }
    }
}

/// The database of `folder` and its station, its venue made in `system_zone` when it has none, or
/// why they could not be read, in the words of the interface: the opening of the application, and
/// of the journeys' shell, which opens its data as the application does. The venue is made on the
/// clock the shell then writes on: the system's, or, given a day (the journeys' shell's `--day`),
/// the one that starts at noon of that day at the venue (`ShellTime`), so that its creation is
/// dated on the day of everything else (G-16.14-2).
pub async fn opened_with_its_station(
    folder: &Path,
    system_zone: &TimeZone,
    day: Option<CalendarDay>,
) -> Result<OpenedData, String> {
    let database = Database::open(folder).await.map_err(|e| reason_of(&e))?;
    let station = async {
        let station = database
            .station(&UuidV7Generator)
            .await
            .map_err(|e| reason_of(&OpenError::Database(e)))?;
        let clock = clock_of_the_opening(day, &database).await?;
        let ports = VenueMakingPorts {
            clock,
            ids: Arc::new(UuidV7Generator),
            time_zone: system_zone,
        };
        venue_made_when_none(&database, station, MADE_AT_THE_OPENING, ports)
            .await
            .map_err(|e| reason_of_the_venue(&e))?;
        Ok(station)
    }
    .await;
    match station {
        Ok(station) => Ok(OpenedData { database, station }),
        Err(reason) => {
            database.close().await;
            Err(reason)
        }
    }
}

/// The clock the venue is made on: the system's, or, given a day, the one that starts at noon of
/// that day at the venue (`ShellTime`), which only the builds that carry `ShellTime` know: the
/// development builds, the journeys' shell and the loader of the example data.
#[cfg(any(debug_assertions, feature = "journeys", feature = "example-data"))]
async fn clock_of_the_opening(
    day: Option<CalendarDay>,
    database: &Database,
) -> Result<Arc<dyn Clock>, String> {
    ShellTime::starting(day, SystemClock, database)
        .await
        .map(|time| time.clock)
        .map_err(|e| e.to_string())
}

/// The clock the venue is made on in a release: the system's, a release never being given a day.
#[cfg(not(any(debug_assertions, feature = "journeys", feature = "example-data")))]
async fn clock_of_the_opening(
    _day: Option<CalendarDay>,
    _database: &Database,
) -> Result<Arc<dyn Clock>, String> {
    Ok(Arc::new(SystemClock))
}

/// Why the venue could not be made, in the words of the interface.
fn reason_of_the_venue(error: &WriteFailure<SqliteFailure>) -> String {
    match error {
        WriteFailure::Failed(e) => format!("Le système refuse de les ouvrir ou de les lire : {e}."),
        WriteFailure::Refused(_) | WriteFailure::Unrecorded => {
            "L'établissement n'a pas pu être créé.".to_string()
        }
    }
}

/// Why the database could not be opened, in the words of the interface.
fn reason_of(error: &OpenError) -> String {
    match error {
        OpenError::NewerSchema { found, known } => format!(
            "Une version plus récente de {PRODUCT_NAME} les a écrites (schéma {found}, cette \
             version connaît jusqu'au schéma {known}). Mets {PRODUCT_NAME} à jour pour les ouvrir."
        ),
        OpenError::Database(e) => format!("Le système refuse de les ouvrir ou de les lire : {e}."),
        OpenError::Migration(e) => format!("Leur mise à jour a échoué : {e}."),
        OpenError::Backup { path, source } => format!(
            "La copie faite avant leur mise à jour n'a pas pu être écrite ({}) : {source}.",
            path.display()
        ),
        OpenError::Private { path, source } => format!(
            "Le système refuse de créer {} ou de le réserver à ton seul compte : {source}.",
            path.display()
        ),
    }
}
