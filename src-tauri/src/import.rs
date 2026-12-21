//! "Importer des données", the item of the application's menu that imports an export: it asks for
//! the file in the open dialog of the system, on the files of an export, and checks it
//! (`comptoir_sqlite`, `CheckedExport::of`). Into a station without data the import adopts the
//! file's station; onto a station that has data it first asks to confirm, saying how many articles,
//! recipes and entries of the journal it replaces, the cancel button the default, and keeps a copy
//! of the database beside it. It then either says in a dialog why the file is refused or reloads the
//! window on the imported data. A file that holds no venue (an export of M1) leaves the station
//! with the venue the core makes, in the time zone of the system (`venue.rs`). The dialogs and the window are a port, given by the desktop shell
//! (`desktop.rs`) and by the tests (`tests/import.rs`, `tests/import_confirmation.rs`).

use std::future::Future;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use comptoir_journal::StationId;
use comptoir_kernel::{
    StationTime, fitted_line_of, joined_in_french, listed_in_french, shown_count,
};
use comptoir_sqlite::{CheckedExport, Database, HeldCounts, ImportError, SchemaObject};

use crate::PRODUCT_NAME;
use crate::venue::{MADE_AFTER_AN_IMPORT, VenueMakingPorts, venue_made_when_none};

/// The identifier of the item of the menu, which its event carries.
pub const IMPORT_MENU_ITEM: &str = "import-data";

/// The item of the menu.
pub const IMPORT_MENU_LABEL: &str = "Importer des données";

/// The title of the open dialog.
pub const OPEN_DIALOG_TITLE: &str = "Importer des données";

/// The title of the dialog of a file refused.
pub const REFUSED_TITLE: &str = "Ce fichier n'a pas été importé.";

/// The title of the dialog that asks to confirm replacing the data of the station.
pub const REPLACING_TITLE: &str = "Remplacer les données de ce poste ?";

/// The button that confirms replacing the data.
pub const REPLACE_BUTTON: &str = "Remplacer";

/// The button that cancels the import, the default one.
pub const CANCEL_BUTTON: &str = "Annuler";

/// What every refusal adds: the station is as it was.
const NOTHING_CHANGED: &str = "Tes données n'ont pas changé.";

/// The most characters of a name read from the file that a refusal repeats.
const NAME_LENGTH: usize = 60;

/// The dialogs and the window of an import: the open dialog of the system, the dialog that asks to
/// confirm replacing the data, the dialog that says why a file is refused, and the reload of the
/// window.
pub trait ImportDialogs: Sync {
    /// Asks for the file to import: the path chosen, or nothing when the person cancelled.
    fn ask_file(&self) -> impl Future<Output = Option<PathBuf>> + Send;

    /// Asks, under `REPLACING_TITLE`, whether to replace the data `asked` says, with the buttons
    /// `REPLACE_BUTTON` and `CANCEL_BUTTON`, the latter the default: whether the person confirmed.
    fn confirm_replacing(&self, asked: &str) -> impl Future<Output = bool> + Send;

    /// Says why the file is refused, under `REFUSED_TITLE`.
    fn say_refused(&self, reason: &str);

    /// Reloads the window, which then reads the imported data.
    fn reload(&self);
}

/// One import at a time: the item of the menu chosen again while an import runs, its dialogs
/// included, does nothing.
pub struct OneImportAtATime(AtomicBool);

impl OneImportAtATime {
    pub const fn new() -> Self {
        Self(AtomicBool::new(false))
    }

    /// The import begun, held until it is dropped, or nothing when one runs already.
    pub fn begun(&self) -> Option<ImportRunning<'_>> {
        self.0
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .ok()
            .map(|_| ImportRunning(&self.0))
    }
}

impl Default for OneImportAtATime {
    fn default() -> Self {
        Self::new()
    }
}

/// An import running: the next may begin once it is dropped.
pub struct ImportRunning<'a>(&'a AtomicBool);

impl Drop for ImportRunning<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

/// Asks for a file, checks it, imports it into the station and reloads the window, or says why it
/// is refused. Onto a station that has data, it asks first and keeps a copy of the database, named
/// after the day at the venue. Cancelled, at either dialog, it changes and says nothing. Imported
/// from a file that holds no venue, the station gets the venue the core makes with `venue`, its
/// entry naming the import; a venue that could not be made then is made at the next opening.
/// Whether the data was imported: the shell then reads the invoices still to read of the data
/// imported (`InvoiceReadings::read_again_after_an_import`).
pub async fn import_from_the_menu(
    database: &Database,
    dialogs: &impl ImportDialogs,
    station_time: &dyn StationTime,
    venue: VenueMakingPorts<'_>,
) -> bool {
    let Some(file) = dialogs.ask_file().await else {
        return false;
    };
    match imported(database, dialogs, station_time, &file).await {
        Ok(Imported::Done(station)) => {
            if let Err(e) = venue_made_after(database, station, venue).await {
                // What SQLite said goes to the standard error alone: the import is done.
                eprintln!("the venue was not made after the import: {e}");
            }
            dialogs.reload();
            true
        }
        Ok(Imported::Cancelled) => false,
        Err(e) => {
            // What SQLite or the system said goes to the standard error alone.
            eprintln!("the import of {} was refused: {e}", file.display());
            dialogs.say_refused(&reason_of(&e, &file));
            false
        }
    }
}

/// How an import asked from the menu ended, when it was not refused.
enum Imported {
    /// Done, the station the database holds after, if any.
    Done(Option<StationId>),
    Cancelled,
}

/// Makes the venue of the station imported when the file held none: on the station the database
/// holds after the import, made when it held none.
async fn venue_made_after(
    database: &Database,
    station: Option<StationId>,
    venue: VenueMakingPorts<'_>,
) -> Result<(), String> {
    let station = match station {
        Some(station) => station,
        None => database
            .station(&*venue.ids)
            .await
            .map_err(|e| e.to_string())?,
    };
    venue_made_when_none(database, station, MADE_AFTER_AN_IMPORT, venue)
        .await
        .map(|_| ())
        .map_err(|e| e.to_string())
}

async fn imported(
    database: &Database,
    dialogs: &impl ImportDialogs,
    station_time: &dyn StationTime,
    file: &Path,
) -> Result<Imported, ImportError> {
    let checked = CheckedExport::of(file).await?;
    let held = match database.held_counts().await {
        Ok(held) => held,
        Err(e) => {
            checked.discard().await;
            return Err(ImportError::Database(e));
        }
    };
    if held.is_empty() {
        let station = checked.into_empty(database, station_time.today()).await?;
        return Ok(Imported::Done(station));
    }
    if !dialogs.confirm_replacing(&replacing_asked(&held)).await {
        checked.discard().await;
        return Ok(Imported::Cancelled);
    }
    let replaced = checked
        .replacing(database, &held, station_time.today())
        .await?;
    Ok(Imported::Done(replaced.station))
}

/// What the dialog that asks to confirm says: what the station holds that the import replaces, that
/// nothing is merged, and that a copy is kept.
pub fn replacing_asked(held: &HeldCounts) -> String {
    let replaced = joined_in_french(&[
        shown_count(held.articles, "article", "articles"),
        shown_count(held.recipes, "recette", "recettes"),
        shown_count(held.entries, "modification", "modifications"),
    ]);
    format!(
        "Ce poste a déjà des données : {replaced}. L'import les remplace par celles du fichier, \
         sans les fusionner. Une copie de la base actuelle est gardée à côté d'elle, dans le \
         dossier des données de {PRODUCT_NAME}."
    )
}

/// Why a file is refused, in the words of the interface, followed by what it left.
pub fn reason_of(error: &ImportError, file: &Path) -> String {
    let why = match error {
        ImportError::Unreadable(e) => match e.kind() {
            io::ErrorKind::NotFound => format!("Le fichier {} n'existe plus.", file.display()),
            io::ErrorKind::PermissionDenied => {
                format!("Le système refuse de lire le fichier {}.", file.display())
            }
            _ => format!("Le fichier {} n'a pas pu être lu.", file.display()),
        },
        ImportError::NotSqlite => {
            format!(
                "Ce fichier n'est pas un export de {PRODUCT_NAME} : ce n'est pas une base SQLite."
            )
        }
        ImportError::NotAnExport => {
            format!("Ce fichier est une base SQLite, mais pas un export de {PRODUCT_NAME}.")
        }
        ImportError::NewerFormat { found, known } => format!(
            "Ce fichier a été exporté par une version plus récente de {PRODUCT_NAME} (format \
             {found}, cette version lit jusqu'au format {known}). Mets {PRODUCT_NAME} à jour pour \
             l'importer."
        ),
        ImportError::NewerSchema { found, known } => format!(
            "Ce fichier a été exporté par une version plus récente de {PRODUCT_NAME} (schéma \
             {found}, cette version connaît jusqu'au schéma {known}). Mets {PRODUCT_NAME} à jour \
             pour l'importer."
        ),
        ImportError::OtherMigration { version } => format!(
            "Ce fichier n'a pas été écrit par {PRODUCT_NAME} : sa migration {version} n'est pas \
             celle de l'application."
        ),
        ImportError::NotCreatedByTheMigrations { kind, name } => {
            let (object, made) = match kind {
                SchemaObject::Table => ("une table", "créée"),
                SchemaObject::Index => ("un index", "créé"),
                SchemaObject::Trigger => ("un déclencheur", "créé"),
                SchemaObject::View => ("une vue", "créée"),
            };
            format!(
                "Ce fichier contient {object} {} que {PRODUCT_NAME} n'a pas {made}.",
                quoted(name)
            )
        }
        ImportError::Missing { kind, name } => {
            let object = match kind {
                SchemaObject::Table => "la table",
                SchemaObject::Index => "l'index",
                SchemaObject::Trigger => "le déclencheur",
                SchemaObject::View => "la vue",
            };
            format!(
                "Il manque à ce fichier {object} {} que {PRODUCT_NAME} crée.",
                quoted(name)
            )
        }
        ImportError::Migration(_) => {
            format!("Ce fichier n'a pas pu être mis au schéma de cette version de {PRODUCT_NAME}.")
        }
        ImportError::RowRefused { table, .. } => format!(
            "Une ligne de la table {} de ce fichier ne respecte pas les règles de cette version \
             de {PRODUCT_NAME}.",
            quoted(table)
        ),
        ImportError::StationNotAnIdentifier => {
            "L'identifiant du poste que nomme ce fichier n'est pas valide.".to_string()
        }
        ImportError::NotAFile => format!("{} n'est pas un fichier.", file.display()),
        ImportError::StationHasData | ImportError::ChangedMeanwhile => {
            "Des modifications ont été enregistrées sur ce poste pendant l'import, qui s'est \
             arrêté. Recommence-le pour les remplacer."
                .to_string()
        }
        ImportError::NoStation => format!(
            "Ce poste n'a pas d'identifiant, que l'import garde. Redémarre {PRODUCT_NAME} pour \
             qu'il en ait un, puis recommence l'import."
        ),
        ImportError::CopyNotKept(_) => {
            "La copie de la base actuelle n'a pas pu être écrite à côté d'elle.".to_string()
        }
        ImportError::WorkFolder(_) => {
            "Le dossier temporaire du système n'a pas pu servir à l'import.".to_string()
        }
        ImportError::Database(_) => "L'import a échoué sur la base de données.".to_string(),
    };
    format!("{why}\n\n{NOTHING_CHANGED}")
}

/// A name read from the file, in guillemets, made one line and cut: the file may hold any text. A
/// name left empty once made one line is said to have none.
fn quoted(name: &str) -> String {
    match fitted_line_of(name, NAME_LENGTH) {
        Some(line) => listed_in_french(&[line]),
        None => "sans nom".to_string(),
    }
}
