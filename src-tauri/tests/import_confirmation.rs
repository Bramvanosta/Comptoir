//! The import chosen in the application's menu onto a station that has data, without a window: a
//! stand-in of the dialogs answers the open dialog and the confirmation, and records what the
//! application asks, says and whether it reloads the window (AC1). The native dialog of the
//! confirmation is checked once by a person (`evidence/21.3.md`).

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use comptoir_journal::testing::FixedClock;
use comptoir_journal::testing::contract::time;
use comptoir_kernel::testing::FixedStationTime;
use comptoir_lib::commands::create_article_inner;
use comptoir_lib::import::{
    ImportDialogs, OneImportAtATime, import_from_the_menu, replacing_asked,
};
use comptoir_sqlite::{DATABASE_FILE, Database};
use serde_json::json;
use support::{NOW, OnSqlite, arguments, the_systems_zone, venue_making};
use tempfile::TempDir;

/// The dialogs as a person would answer them: the open dialog gives `file`, the confirmation
/// `confirms`.
struct DialogsStandIn {
    file: PathBuf,
    confirms: bool,
    asked: Mutex<Vec<String>>,
    refused: Mutex<Vec<String>>,
    reloads: Mutex<usize>,
}

impl DialogsStandIn {
    fn answering(file: PathBuf, confirms: bool) -> Self {
        Self {
            file,
            confirms,
            asked: Mutex::new(Vec::new()),
            refused: Mutex::new(Vec::new()),
            reloads: Mutex::new(0),
        }
    }

    fn asked(&self) -> Vec<String> {
        self.asked.lock().expect("what was asked").clone()
    }

    fn refused(&self) -> Vec<String> {
        self.refused.lock().expect("what was said").clone()
    }

    fn reloads(&self) -> usize {
        *self.reloads.lock().expect("the reloads")
    }
}

impl ImportDialogs for DialogsStandIn {
    async fn ask_file(&self) -> Option<PathBuf> {
        Some(self.file.clone())
    }

    async fn confirm_replacing(&self, asked: &str) -> bool {
        self.asked
            .lock()
            .expect("what was asked")
            .push(asked.to_string());
        self.confirms
    }

    fn say_refused(&self, reason: &str) {
        self.refused
            .lock()
            .expect("what was said")
            .push(reason.to_string());
    }

    fn reload(&self) {
        *self.reloads.lock().expect("the reloads") += 1;
    }
}

/// A station holding articles named `names`, each written by Purchasing as the window writes it.
async fn a_station_holding(names: &[&str]) -> OnSqlite {
    let station = OnSqlite::new().await;
    for name in names {
        create_article_inner(
            &station.ports().await,
            arguments(json!({ "name": name, "type": "ingredient", "unit": "gram" })),
        )
        .await
        .expect("the article");
    }
    station
}

/// An export of a station holding one article, in `folder`.
async fn an_export(folder: &Path) -> PathBuf {
    let exported = a_station_holding(&["Miel exemple"]).await;
    let file = folder.join("Comptoir 2026-03-01.comptoir");
    exported
        .database
        .export(&file, &FixedClock::at(time(NOW)), "1.2.3-exemple")
        .await
        .expect("the export");
    file
}

/// Every row of the station, table by table, as text: what "nothing changes" compares.
async fn every_row(database: &Database) -> Vec<String> {
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM sqlite_schema WHERE type = 'table' AND name <> '_sqlx_migrations' \
         ORDER BY name",
    )
    .fetch_all(database.pool())
    .await
    .expect("the tables");
    let mut rows = Vec::new();
    for table in tables {
        // The names of the tables come from the database itself; each row read as one JSON text.
        let columns: Vec<String> =
            sqlx::query_scalar("SELECT name FROM pragma_table_info(?1) ORDER BY cid")
                .bind(&table)
                .fetch_all(database.pool())
                .await
                .expect("the columns");
        let pairs = columns
            .iter()
            .map(|column| format!("'{column}', \"{column}\""))
            .collect::<Vec<_>>()
            .join(", ");
        let texts: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT '{table} ' || json_object({pairs}) FROM \"{table}\" ORDER BY 1"
        )))
        .fetch_all(database.pool())
        .await
        .expect("the rows");
        rows.extend(texts);
    }
    rows
}

/// The files of the folder of the database, by name.
fn files_of(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .expect("the folder")
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn the_day_at_the_station() -> FixedStationTime {
    FixedStationTime::at(time(NOW), 1)
}

#[tokio::test]
async fn ac1_the_confirmation_cancelled_changes_nothing() {
    let elsewhere = TempDir::new().expect("a folder");
    let file = an_export(elsewhere.path()).await;
    let station = a_station_holding(&["Farine exemple", "Sucre exemple"]).await;
    let folder = station
        .database
        .path()
        .parent()
        .expect("the folder of the database")
        .to_path_buf();
    let rows_before = every_row(&station.database).await;
    let files_before = files_of(&folder);
    let dialogs = DialogsStandIn::answering(file, false);

    import_from_the_menu(
        &station.database,
        &dialogs,
        &the_day_at_the_station(),
        venue_making(&the_systems_zone()),
    )
    .await;

    assert_eq!(
        dialogs.asked(),
        [
            "Ce poste a déjà des données : 2 articles, 0 recette et 2 modifications. L'import les \
             remplace par celles du fichier, sans les fusionner. Une copie de la base actuelle est \
             gardée à côté d'elle, dans le dossier des données de Comptoir."
        ]
    );
    assert_eq!(dialogs.refused(), Vec::<String>::new());
    assert_eq!(dialogs.reloads(), 0);
    assert_eq!(every_row(&station.database).await, rows_before);
    assert_eq!(files_of(&folder), files_before);
}

#[tokio::test]
async fn the_confirmation_given_replaces_the_data_keeps_a_copy_and_reloads_the_window() {
    let elsewhere = TempDir::new().expect("a folder");
    let file = an_export(elsewhere.path()).await;
    let station = a_station_holding(&["Farine exemple"]).await;
    let own = station
        .database
        .kept_station()
        .await
        .expect("the station")
        .expect("a station made");
    let dialogs = DialogsStandIn::answering(file, true);

    import_from_the_menu(
        &station.database,
        &dialogs,
        &the_day_at_the_station(),
        venue_making(&the_systems_zone()),
    )
    .await;

    assert_eq!(dialogs.asked().len(), 1);
    assert_eq!(dialogs.refused(), Vec::<String>::new());
    assert_eq!(dialogs.reloads(), 1);
    let names: Vec<String> = sqlx::query_scalar("SELECT name FROM article")
        .fetch_all(station.database.pool())
        .await
        .expect("the articles");
    assert_eq!(names, ["Miel exemple"]);
    assert_eq!(
        station.database.kept_station().await.expect("the station"),
        Some(own)
    );
    let folder = station.database.path().parent().expect("the folder");
    assert!(
        files_of(folder).contains(&format!("{DATABASE_FILE}.bak-import-2026-03-02")),
        "the copy named after the day at the station: {:?}",
        files_of(folder)
    );
}

/// What the confirmation says agrees with each count.
#[tokio::test]
async fn the_confirmation_says_each_count_in_the_singular_or_the_plural() {
    let station = a_station_holding(&["Farine exemple"]).await;
    let held = station.database.held_counts().await.expect("what it holds");

    assert_eq!(
        replacing_asked(&held),
        "Ce poste a déjà des données : 1 article, 0 recette et 1 modification. L'import les \
         remplace par celles du fichier, sans les fusionner. Une copie de la base actuelle est \
         gardée à côté d'elle, dans le dossier des données de Comptoir."
    );
}

/// The item of the menu chosen again while an import runs does nothing: one import at a time.
#[test]
fn one_import_runs_at_a_time() {
    let importing = OneImportAtATime::new();

    let first = importing.begun();
    assert!(first.is_some());
    assert!(
        importing.begun().is_none(),
        "a second import while the first runs"
    );
    drop(first);
    assert!(
        importing.begun().is_some(),
        "an import once the first has ended"
    );
}
