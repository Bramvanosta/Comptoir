//! "Exporter les données", the item of the application's menu that exports the data: it asks
//! where to write the file in the save dialog of the system, on a name made of the product and of
//! the day at the station, runs the export of the database (`comptoir_sqlite`, `Database::export`)
//! and says in a dialog that it is done or why it failed. The dialogs are a port, given by the
//! desktop shell (`desktop.rs`) and by the tests (`tests/export.rs`); the clock and the time at
//! the station are given too.

use std::future::Future;
use std::io;
use std::path::{Path, PathBuf};

use comptoir_kernel::{CalendarDay, Clock, StationTime};
use comptoir_sqlite::{Database, ExportError};

/// The identifier of the item of the menu, which its event carries.
pub const EXPORT_MENU_ITEM: &str = "export-data";

/// The item of the menu.
pub const EXPORT_MENU_LABEL: &str = "Exporter les données";

/// The extension of an export.
pub const EXPORT_EXTENSION: &str = "comptoir";

/// The title of the save dialog.
pub const SAVE_DIALOG_TITLE: &str = "Exporter les données";

/// The name of the kind of file the save dialog offers.
pub const EXPORT_FILE_KIND: &str = concat!("Données de ", env!("COMPTOIR_PRODUCT_NAME"));

/// The title of the dialog of an export done.
pub const DONE_TITLE: &str = "Les données sont exportées.";

/// The title of the dialog of an export that failed.
pub const FAILED_TITLE: &str = "L'export des données a échoué.";

/// A file an export writes, as its dialogs say it: the title of the save dialog, the kind of file
/// and the extension it offers, and the titles of the dialog that says how the export ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SavedFile {
    pub dialog_title: &'static str,
    pub kind: &'static str,
    pub extension: &'static str,
    pub done_title: &'static str,
    pub failed_title: &'static str,
}

/// The data, "Exporter les données".
pub const THE_DATA: SavedFile = SavedFile {
    dialog_title: SAVE_DIALOG_TITLE,
    kind: EXPORT_FILE_KIND,
    extension: EXPORT_EXTENSION,
    done_title: DONE_TITLE,
    failed_title: FAILED_TITLE,
};

/// The workbook of the forecast, "Exporter le prévisionnel" (CPT-27.15).
pub const THE_FORECAST_WORKBOOK: SavedFile = SavedFile {
    dialog_title: "Exporter le prévisionnel",
    kind: "Classeur Excel",
    extension: "xlsx",
    done_title: "Le prévisionnel est exporté.",
    failed_title: "L'export du prévisionnel a échoué.",
};

/// The dossier of the forecast, "Exporter le prévisionnel" on its tab "Dossier PDF" (CPT-27.16).
pub const THE_FORECAST_DOSSIER: SavedFile = SavedFile {
    dialog_title: "Exporter le prévisionnel",
    kind: "Document PDF",
    extension: "pdf",
    done_title: "Le dossier est export\u{E9}.",
    failed_title: "L'export du dossier a \u{E9}chou\u{E9}.",
};

/// The version of the application, which the file keeps.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The name the save dialog offers: the product name, the day at the station and the extension,
/// for example `<product> 2026-12-02.comptoir`.
pub fn suggested_file_name(today: CalendarDay) -> String {
    format!("{} {today}.{EXPORT_EXTENSION}", crate::PRODUCT_NAME)
}

/// What the dialog at the end of an export says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportSaid {
    /// The file is written at its destination.
    Done { destination: PathBuf },
    /// The export failed, for this reason, which says what was left.
    Failed { reason: String },
}

impl ExportSaid {
    /// The title of the dialog, for the file exported.
    pub fn title(&self, file: &SavedFile) -> &'static str {
        match self {
            Self::Done { .. } => file.done_title,
            Self::Failed { .. } => file.failed_title,
        }
    }

    /// The text under the title.
    pub fn message(&self) -> String {
        match self {
            Self::Done { destination } => {
                format!("Le fichier est enregistré :\n{}", destination.display())
            }
            Self::Failed { reason } => reason.clone(),
        }
    }
}

/// The dialogs of an export: the save dialog of the system, and the dialog that says how it ended.
pub trait ExportDialogs: Sync {
    /// Asks where to write a file of this kind, offering `suggested` as its name: the path
    /// chosen, or nothing when the person cancelled.
    fn ask_destination(
        &self,
        file: &SavedFile,
        suggested: &str,
    ) -> impl Future<Output = Option<PathBuf>> + Send;

    /// Says how the export of a file of this kind ended.
    fn say(&self, file: &SavedFile, said: &ExportSaid);
}

/// What an export reads from the machine.
pub struct ExportPorts<'a> {
    pub clock: &'a dyn Clock,
    pub station_time: &'a dyn StationTime,
}

/// Asks where to write, then exports the database there and says how it ended; once written, the
/// day at the station and the file are kept as the last export, beside the database. Cancelled, it
/// writes and says nothing. The menu and the command of the window both start it.
pub async fn export_from_the_menu(
    database: &Database,
    dialogs: &impl ExportDialogs,
    ports: ExportPorts<'_>,
) {
    let today = ports.station_time.today();
    let suggested = suggested_file_name(today);
    let Some(destination) = dialogs.ask_destination(&THE_DATA, &suggested).await else {
        return;
    };
    let said = match exported(database, &destination, &ports).await {
        Ok(()) => {
            let last = LastExport {
                day: today,
                file: destination.clone(),
            };
            if let Err(e) = record_last_export(folder_of_the_data(database), &last) {
                // The file is written: the export is done, only its record is missing.
                eprintln!("the last export could not be kept: {e}");
            }
            ExportSaid::Done { destination }
        }
        Err(reason) => ExportSaid::Failed { reason },
    };
    dialogs.say(&THE_DATA, &said);
}

/// The file the last export is kept in, in the folder of the data, beside `comptoir.db`: a
/// preference of the station, never exported nor imported.
pub const LAST_EXPORT_FILE: &str = "last-export.json";

/// The last export written from this station: the day at the station it was written, and its file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LastExport {
    pub day: CalendarDay,
    pub file: PathBuf,
}

/// The folder of the data: the one `comptoir.db` is in.
pub fn folder_of_the_data(database: &Database) -> &Path {
    folder_of(database.path())
}

/// Keeps the last export in the folder of the data, in place of the one before.
pub fn record_last_export(folder: &Path, last: &LastExport) -> io::Result<()> {
    let kept = serde_json::json!({
        "day": last.day.to_string(),
        "file": last.file.to_string_lossy(),
    });
    std::fs::write(folder.join(LAST_EXPORT_FILE), kept.to_string())
}

/// The last export kept in the folder of the data; none before the first, or when what is kept
/// cannot be read.
pub fn read_last_export(folder: &Path) -> Option<LastExport> {
    let text = std::fs::read_to_string(folder.join(LAST_EXPORT_FILE)).ok()?;
    let kept: serde_json::Value = serde_json::from_str(&text).ok()?;
    Some(LastExport {
        day: CalendarDay::parse(kept["day"].as_str()?).ok()?,
        file: PathBuf::from(kept["file"].as_str()?),
    })
}

async fn exported(
    database: &Database,
    destination: &Path,
    ports: &ExportPorts<'_>,
) -> Result<(), String> {
    database
        .export(destination, ports.clock, VERSION)
        .await
        .map_err(|e| {
            // What the system said goes to the standard error alone; the dialog says it in its words.
            eprintln!("the export to {} failed: {e}", destination.display());
            reason_of(&e)
        })
}

/// What a dialog adds when the export left nothing.
const NOTHING_WRITTEN: &str = "Aucun fichier n'a été écrit.";

/// Why an export failed, in the words of the interface, naming the folder of the destination.
fn reason_of(error: &ExportError) -> String {
    match error {
        ExportError::NoFileName { destination } => format!(
            "L'emplacement choisi ne nomme aucun fichier : {}.\n\n{NOTHING_WRITTEN}",
            destination.display()
        ),
        ExportError::DatabaseFile { destination } => format!(
            "{} est un fichier de tes données en usage : choisis un autre emplacement.\n\n\
             {NOTHING_WRITTEN}",
            destination.display()
        ),
        ExportError::Folder { folder, source } => {
            format!(
                "{}\n\n{NOTHING_WRITTEN}",
                why_not_written(folder, source.kind())
            )
        }
        ExportError::Copy(_) => format!("La copie de tes données a échoué.\n\n{NOTHING_WRITTEN}"),
        ExportError::Stamp(_) => format!(
            "La copie de tes données n'a pas pu être marquée comme un export.\n\n{NOTHING_WRITTEN}"
        ),
        ExportError::Rename {
            destination,
            source,
        } => format!(
            "{}\n\n{NOTHING_WRITTEN}",
            why_not_written(folder_of(destination), source.kind())
        ),
        ExportError::Flush { destination, .. } => format!(
            "Le fichier est écrit ({}), mais le système n'a pas confirmé qu'il est enregistré sur \
             le disque : une coupure de courant pourrait le perdre. Exporte à nouveau pour en être \
             sûr.",
            destination.display()
        ),
    }
}

fn folder_of(destination: &Path) -> &Path {
    match destination.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => folder,
        _ => Path::new("."),
    }
}

/// Why no file could be written in `folder`, by the kind of the system's error alone: its message
/// would name the hidden temporary file.
fn why_not_written(folder: &Path, kind: io::ErrorKind) -> String {
    let folder = folder.display();
    match kind {
        io::ErrorKind::NotFound => format!("Le dossier {folder} n'existe plus."),
        io::ErrorKind::PermissionDenied | io::ErrorKind::ReadOnlyFilesystem => {
            format!("Le système refuse d'écrire dans le dossier {folder}.")
        }
        io::ErrorKind::InvalidFilename => {
            format!("Le nom du fichier est trop long pour le dossier {folder}.")
        }
        io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => {
            format!("Le disque du dossier {folder} est plein.")
        }
        _ => format!("Le fichier n'a pas pu être écrit dans le dossier {folder}."),
    }
}
