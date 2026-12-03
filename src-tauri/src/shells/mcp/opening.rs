//! Where the MCP server finds the data of the station and how it opens it: the application's own
//! folder, found from the bundle identifier as Tauri finds it, its database opened only at the
//! schema this build knows and never migrated, and watched for the application migrating it.

use std::ffi::OsString;
use std::fmt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use comptoir_journal::StationId;
use comptoir_sqlite::{Database, MIGRATIONS, OpenCurrentError, Schema};

use crate::startup::{self, Build, DataFolderRefusal};
use crate::{IDENTIFIER, PRODUCT_NAME};

/// Why the MCP server stops, as its standard error says it to the person who reads the logs of
/// the assistant's client: each says what to do.
#[derive(Debug)]
pub enum Stop {
    /// The folder of the application's data could not be found: the system names no home.
    NoHome,
    /// `COMPTOIR_DATA_FOLDER` names a folder a development build refuses.
    Folder(DataFolderRefusal),
    /// The folder holds no database, or one without its station: the application never opened
    /// it.
    NoDatabase { folder: PathBuf },
    /// The database is older than this build: the application migrates it at its opening.
    Older { found: i64, known: i64 },
    /// The database is newer than this build: the application was updated, its server not
    /// restarted.
    Newer { found: i64, known: i64 },
    /// SQLite refused to open or read the database.
    Unreadable { folder: PathBuf, reason: String },
    /// The application migrated the database while the server ran.
    Migrated,
    /// The session with the client failed.
    Session { reason: String },
}

/// What every message that ends with a restart asks.
const RESTART: &str = "redémarre le client de ton assistant";

impl fmt::Display for Stop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoHome => write!(
                f,
                "le dossier personnel est inconnu (HOME n'est pas défini) : le dossier des \
                 données de {PRODUCT_NAME} ne peut pas être trouvé."
            ),
            Self::Folder(DataFolderRefusal::Relative(path)) => write!(
                f,
                "{} doit nommer un chemin absolu, pas {}.",
                startup::DATA_FOLDER_VARIABLE,
                path.display()
            ),
            Self::NoDatabase { folder } => write!(
                f,
                "aucune donnée de {PRODUCT_NAME} dans {} : ouvre {PRODUCT_NAME} une première \
                 fois, puis {RESTART}.",
                folder.display()
            ),
            Self::Older { found, known } => write!(
                f,
                "les données de {PRODUCT_NAME} sont plus anciennes que ce serveur (schéma \
                 {found}, il connaît le schéma {known}) : ouvre {PRODUCT_NAME} pour les mettre à \
                 jour, puis {RESTART}."
            ),
            Self::Newer { found, known } => write!(
                f,
                "les données de {PRODUCT_NAME} ont été mises à jour par une version plus récente \
                 (schéma {found}, ce serveur connaît le schéma {known}) : après la mise à jour de \
                 {PRODUCT_NAME}, {RESTART}, qui démarrera le serveur de la nouvelle version."
            ),
            Self::Unreadable { folder, reason } => write!(
                f,
                "le système refuse d'ouvrir ou de lire les données de {PRODUCT_NAME} dans {} : \
                 {reason}.",
                folder.display()
            ),
            Self::Migrated => write!(
                f,
                "{PRODUCT_NAME} a mis ses données à jour pendant que ce serveur tournait : il \
                 s'arrête. Pour retrouver ses outils, {RESTART}."
            ),
            Self::Session { reason } => {
                write!(
                    f,
                    "la session avec le client a échoué : {reason} ; {RESTART}."
                )
            }
        }
    }
}

impl std::error::Error for Stop {}

/// The application's own folder of data, `<identifier>` in the folder of the applications' data
/// of the system, as Tauri's `app_data_dir` gives it: `~/Library/Application Support` on macOS,
/// `$XDG_DATA_HOME` or else `~/.local/share` elsewhere. `home` and `xdg_data_home` are the
/// variables of the environment.
pub fn own_data_folder(
    home: Option<OsString>,
    xdg_data_home: Option<OsString>,
) -> Result<PathBuf, Stop> {
    let absolute =
        |value: Option<OsString>| value.map(PathBuf::from).filter(|path| path.is_absolute());
    let base = if cfg!(target_os = "macos") {
        absolute(home)
            .ok_or(Stop::NoHome)?
            .join("Library")
            .join("Application Support")
    } else {
        match absolute(xdg_data_home) {
            Some(folder) => folder,
            None => absolute(home)
                .ok_or(Stop::NoHome)?
                .join(".local")
                .join("share"),
        }
    };
    Ok(base.join(IDENTIFIER))
}

/// The folder of the data this build opens: the application's own in a release, found from the
/// home folder alone and never from a variable that names another, so that the configuration of
/// a client cannot point a release at a crafted database by that variable (a client that sets
/// `HOME` itself runs as the person already); in a development build the folder
/// `COMPTOIR_DATA_FOLDER` names, or the development folder beside the application's own, as the
/// application of that build takes it (`startup::data_folder`).
pub fn data_folder() -> Result<PathBuf, Stop> {
    let own = own_data_folder(std::env::var_os("HOME"), std::env::var_os("XDG_DATA_HOME"))?;
    startup::data_folder(
        Build::CURRENT,
        std::env::var_os(startup::DATA_FOLDER_VARIABLE),
        &own,
    )
    .map_err(Stop::Folder)
}

/// Opens the database of `folder` at the schema this build knows, and reads its station. It
/// writes nothing: the application creates, migrates and makes the station, and a database
/// without its station is one the application never opened.
pub async fn open_current(folder: &Path) -> Result<(Database, StationId), Stop> {
    let unreadable = |reason: String| Stop::Unreadable {
        folder: folder.to_path_buf(),
        reason,
    };
    let database = Database::open_current(folder, &MIGRATIONS)
        .await
        .map_err(|e| match e {
            OpenCurrentError::Missing => Stop::NoDatabase {
                folder: folder.to_path_buf(),
            },
            OpenCurrentError::Older { found, known } => Stop::Older { found, known },
            OpenCurrentError::Newer { found, known } => Stop::Newer { found, known },
            OpenCurrentError::Database(e) => unreadable(e.to_string()),
        })?;
    match database.kept_station().await {
        Ok(Some(station)) => Ok((database, station)),
        Ok(None) => {
            database.close().await;
            Err(Stop::NoDatabase {
                folder: folder.to_path_buf(),
            })
        }
        Err(e) => {
            database.close().await;
            Err(unreadable(e.to_string()))
        }
    }
}

/// How the server watches its database: how often it reads its schema, and how long the calls
/// under way may take to end once the application migrated it.
#[derive(Debug, Clone, Copy)]
pub struct Watch {
    pub every: Duration,
    pub grace: Duration,
}

/// The watch of the shipped server: a read of the schema every ten seconds, half a minute for
/// the calls under way.
pub const WATCH: Watch = Watch {
    every: Duration::from_secs(10),
    grace: Duration::from_secs(30),
};

/// Waits until the database is no longer at the schema this build knows, reading it every
/// `every`. A read that fails is said on the standard error and the watch goes on.
pub async fn until_migrated(database: &Database, every: Duration) {
    let mut interval = tokio::time::interval(every);
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        interval.tick().await;
        match database.schema(&MIGRATIONS).await {
            Ok(Schema::Current) => {}
            Ok(Schema::Older { .. } | Schema::Newer { .. }) => return,
            Err(e) => eprintln!(
                "comptoir-mcp: le schéma des données n'a pas pu être lu, la lecture sera \
                 refaite : {e}"
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "macos")]
    #[test]
    fn on_macos_the_own_folder_is_the_identifier_in_the_application_support_of_the_home() {
        let folder = own_data_folder(Some("/Users/example".into()), Some("/elsewhere".into()));

        assert_eq!(
            folder.expect("a folder"),
            Path::new("/Users/example/Library/Application Support").join(IDENTIFIER)
        );
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn elsewhere_the_own_folder_is_the_identifier_in_the_data_home_or_in_local_share() {
        let in_data_home = own_data_folder(Some("/home/example".into()), Some("/data".into()));
        let in_local_share = own_data_folder(Some("/home/example".into()), None);
        let relative_data_home = own_data_folder(Some("/home/example".into()), Some("data".into()));

        assert_eq!(
            in_data_home.expect("a folder"),
            Path::new("/data").join(IDENTIFIER)
        );
        for folder in [in_local_share, relative_data_home] {
            assert_eq!(
                folder.expect("a folder"),
                Path::new("/home/example/.local/share").join(IDENTIFIER)
            );
        }
    }

    #[test]
    fn a_home_missing_or_relative_finds_no_folder() {
        for home in [None, Some("example".into()), Some("".into())] {
            let found = own_data_folder(home.clone(), None);

            assert!(matches!(found, Err(Stop::NoHome)), "{home:?}: {found:?}");
        }
    }
}
