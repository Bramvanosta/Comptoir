//! The import chosen in the application's menu, without a window: a stand-in of the dialogs
//! answers the open dialog and records what the application says and whether it reloads the
//! window. The native menu, dialogs and reload are checked once by a person (`evidence/21.2.md`,
//! AC5).

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::Mutex;

use comptoir_journal::testing::FixedClock;
use comptoir_journal::testing::contract::time;
use comptoir_journal::{
    Actor, ChangeAction, ChangeRecorder, Entries, FieldChange, ObjectChange, Outcome, Source,
    StationId, WriteReading, WriteUnit,
};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_lib::adapters::UuidV7Generator;
use comptoir_lib::commands::create_article_inner;
use comptoir_lib::import::{ImportDialogs, import_from_the_menu, reason_of};
use comptoir_lib::purchasing::Purchasing;
use comptoir_sqlite::{Database, ImportError, SchemaObject, SqliteReadUnit, SqliteWriteUnit};
use serde_json::json;
use support::{
    NOW, OLDER_ENTRIES, OnSqlite, arguments, channels_and_sales_of,
    entries_before_and_after_writes_were_kept, requests_of, settings_of_the_venue,
    the_channels_and_sales_of_a_venue, the_requests_of_a_station, the_settings_of_a_venue,
    the_systems_zone, venue_making, writes_of_the_entries,
};
use tempfile::TempDir;
use uuid::Uuid;

/// The dialogs as a person would answer them: the open dialog gives `answer`.
struct DialogsStandIn {
    answer: Option<PathBuf>,
    refused: Mutex<Vec<String>>,
    reloads: Mutex<usize>,
}

impl DialogsStandIn {
    fn answering(answer: Option<PathBuf>) -> Self {
        Self {
            answer,
            refused: Mutex::new(Vec::new()),
            reloads: Mutex::new(0),
        }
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
        self.answer.clone()
    }

    async fn confirm_replacing(&self, asked: &str) -> bool {
        panic!("an import into an empty station asks nothing: {asked}")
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

/// An empty station as the application composes it: its database, the station it opened with, and
/// Purchasing composed with it.
struct EmptyStation {
    database: Database,
    station: StationId,
    purchasing: Purchasing,
    _folder: TempDir,
}

async fn an_empty_station() -> EmptyStation {
    let folder = TempDir::new().expect("a data folder");
    let database = Database::open(folder.path()).await.expect("the database");
    let station = database
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    let purchasing = Purchasing::of_the_person_at_the_station(
        &database,
        station,
        Arc::new(FixedClock::at(time(NOW))),
        Arc::new(UuidV7Generator),
        Arc::new(FixedStationTime::at(time(NOW), 1)),
    );
    EmptyStation {
        database,
        station,
        purchasing,
        _folder: folder,
    }
}

/// An export of a station holding an article, and the station it names.
async fn an_export(folder: &Path) -> (PathBuf, StationId) {
    let exported = OnSqlite::new().await;
    create_article_inner(
        &exported.ports().await,
        arguments(json!({ "name": "Farine exemple", "type": "ingredient", "unit": "gram" })),
    )
    .await
    .expect("the article");
    let file = folder.join("Comptoir 2026-03-02.comptoir");
    exported
        .database
        .export(&file, &FixedClock::at(time(NOW)), "1.2.3-exemple")
        .await
        .expect("the export");
    let station = exported
        .database
        .kept_station()
        .await
        .expect("the station")
        .expect("a station made");
    (file, station)
}

/// The stations the entries of the database name, in their order.
async fn stations_of_the_entries(database: &Database) -> Vec<String> {
    sqlx::query_scalar("SELECT station_id FROM change_entry ORDER BY recording_number")
        .fetch_all(database.pool())
        .await
        .expect("the entries")
}

#[tokio::test]
async fn a_file_chosen_is_imported_the_window_reloaded_and_the_station_goes_on_as_the_files() {
    let elsewhere = TempDir::new().expect("a folder");
    let (file, exported_station) = an_export(elsewhere.path()).await;
    let empty = an_empty_station().await;
    assert_ne!(empty.station, exported_station);
    let dialogs = DialogsStandIn::answering(Some(file));

    import_from_the_menu(
        &empty.database,
        &dialogs,
        &FixedStationTime::at(time(NOW), 1),
        venue_making(&the_systems_zone()),
    )
    .await;

    assert_eq!(dialogs.refused(), Vec::<String>::new());
    assert_eq!(dialogs.reloads(), 1);
    assert_eq!(
        empty.database.kept_station().await.expect("the station"),
        Some(exported_station)
    );
    create_article_inner(
        &empty.purchasing.ports().await,
        arguments(json!({ "name": "Miel exemple", "type": "ingredient", "unit": "gram" })),
    )
    .await
    .expect("an article written after the import, by Purchasing composed before it");
    // The article of the file, the venue the core made after the import of a file that held
    // none, the article written after it: each on the file's station.
    let station = exported_station.uuid().hyphenated().to_string();
    assert_eq!(
        stations_of_the_entries(&empty.database).await,
        [station.clone(), station.clone(), station]
    );
}

#[tokio::test]
async fn an_open_dialog_cancelled_imports_and_says_nothing() {
    let empty = an_empty_station().await;
    let dialogs = DialogsStandIn::answering(None);

    import_from_the_menu(
        &empty.database,
        &dialogs,
        &FixedStationTime::at(time(NOW), 1),
        venue_making(&the_systems_zone()),
    )
    .await;

    assert_eq!(dialogs.refused(), Vec::<String>::new());
    assert_eq!(dialogs.reloads(), 0);
    assert_eq!(
        empty.database.kept_station().await.expect("the station"),
        Some(empty.station)
    );
}

#[tokio::test]
async fn a_file_refused_is_said_and_the_window_is_not_reloaded() {
    let elsewhere = TempDir::new().expect("a folder");
    let file = elsewhere.path().join("Notes exemple.comptoir");
    std::fs::write(&file, "Example: a text file, no export.").expect("the file");
    let empty = an_empty_station().await;
    let dialogs = DialogsStandIn::answering(Some(file));

    import_from_the_menu(
        &empty.database,
        &dialogs,
        &FixedStationTime::at(time(NOW), 1),
        venue_making(&the_systems_zone()),
    )
    .await;

    assert_eq!(
        dialogs.refused(),
        [
            "Ce fichier n'est pas un export de Comptoir : ce n'est pas une base SQLite.\n\n\
          Tes données n'ont pas changé."
        ]
    );
    assert_eq!(dialogs.reloads(), 0);
    assert_eq!(
        empty.database.kept_station().await.expect("the station"),
        Some(empty.station)
    );
    assert_eq!(
        stations_of_the_entries(&empty.database).await,
        Vec::<String>::new()
    );
}

/// What the dialog says of each refusal, each followed by what it left.
#[test]
fn each_refusal_says_which() {
    let file = Path::new("/example/Comptoir 2026-03-02.comptoir");
    let said = |error: ImportError| {
        let reason = reason_of(&error, file);
        reason
            .strip_suffix("\n\nTes données n'ont pas changé.")
            .unwrap_or_else(|| panic!("the reason does not end with what it left: {reason}"))
            .to_string()
    };
    let not_found = std::io::Error::from(std::io::ErrorKind::NotFound);

    assert_eq!(
        said(ImportError::Unreadable(not_found)),
        "Le fichier /example/Comptoir 2026-03-02.comptoir n'existe plus."
    );
    assert_eq!(
        said(ImportError::NotAnExport),
        "Ce fichier est une base SQLite, mais pas un export de Comptoir."
    );
    assert_eq!(
        said(ImportError::NewerFormat { found: 2, known: 1 }),
        "Ce fichier a été exporté par une version plus récente de Comptoir (format 2, cette \
         version lit jusqu'au format 1). Mets Comptoir à jour pour l'importer."
    );
    assert_eq!(
        said(ImportError::NewerSchema {
            found: 14,
            known: 11
        }),
        "Ce fichier a été exporté par une version plus récente de Comptoir (schéma 14, cette \
         version connaît jusqu'au schéma 11). Mets Comptoir à jour pour l'importer."
    );
    assert_eq!(
        said(ImportError::OtherMigration { version: 3 }),
        "Ce fichier n'a pas été écrit par Comptoir : sa migration 3 n'est pas celle de \
         l'application."
    );
    assert_eq!(
        said(ImportError::NotCreatedByTheMigrations {
            kind: SchemaObject::Trigger,
            name: "exemple_vidage".to_string(),
        }),
        "Ce fichier contient un déclencheur «\u{202f}exemple_vidage\u{202f}» que Comptoir n'a \
         pas créé."
    );
    assert_eq!(
        said(ImportError::NotCreatedByTheMigrations {
            kind: SchemaObject::View,
            name: "exemple\nsur deux lignes".to_string(),
        }),
        "Ce fichier contient une vue «\u{202f}exemple sur deux lignes\u{202f}» que Comptoir n'a \
         pas créée."
    );
    assert_eq!(
        said(ImportError::Missing {
            kind: SchemaObject::Index,
            name: "offer_supplier".to_string(),
        }),
        "Il manque à ce fichier l'index «\u{202f}offer_supplier\u{202f}» que Comptoir crée."
    );
    assert_eq!(
        said(ImportError::RowRefused {
            table: "article".to_string(),
            source: sqlx::Error::RowNotFound,
        }),
        "Une ligne de la table «\u{202f}article\u{202f}» de ce fichier ne respecte pas les \
         règles de cette version de Comptoir."
    );
    assert_eq!(
        said(ImportError::NotCreatedByTheMigrations {
            kind: SchemaObject::Table,
            name: "\n".to_string(),
        }),
        "Ce fichier contient une table sans nom que Comptoir n'a pas créée."
    );
    assert_eq!(
        said(ImportError::StationNotAnIdentifier),
        "L'identifiant du poste que nomme ce fichier n'est pas valide."
    );
    assert_eq!(
        said(ImportError::NotAFile),
        "/example/Comptoir 2026-03-02.comptoir n'est pas un fichier."
    );
    let meanwhile = "Des modifications ont été enregistrées sur ce poste pendant l'import, qui \
                     s'est arrêté. Recommence-le pour les remplacer.";
    assert_eq!(said(ImportError::StationHasData), meanwhile);
    assert_eq!(said(ImportError::ChangedMeanwhile), meanwhile);
    assert_eq!(
        said(ImportError::NoStation),
        "Ce poste n'a pas d'identifiant, que l'import garde. Redémarre Comptoir pour qu'il en \
         ait un, puis recommence l'import."
    );
    assert_eq!(
        said(ImportError::CopyNotKept(std::io::Error::from(
            std::io::ErrorKind::StorageFull
        ))),
        "La copie de la base actuelle n'a pas pu être écrite à côté d'elle."
    );
}

/// CPT-24.5 AC4: an entry from a photo, exported and imported into an empty station, keeps its
/// source; an entry from nowhere else keeps none.
#[tokio::test]
async fn the_source_of_an_entry_is_kept_through_an_export_and_an_import() {
    let elsewhere = TempDir::new().expect("a folder");
    let exported = OnSqlite::new().await;
    create_article_inner(
        &exported.ports().await,
        arguments(json!({ "name": "Farine exemple", "type": "ingredient", "unit": "gram" })),
    )
    .await
    .expect("the article");
    let recorder = ChangeRecorder::new(
        Arc::new(FixedClock::at(time(NOW))),
        Arc::new(UuidV7Generator),
        exported
            .database
            .kept_station()
            .await
            .expect("the station")
            .expect("a station made"),
    )
    .from_source(Source::Photo);
    SqliteWriteUnit::new(exported.database.pool().clone(), recorder)
        .run(&Actor::Person, async |_, entries: &mut Entries| {
            entries.record(ObjectChange {
                object_kind: "recipe".to_string(),
                object_id: "recette-exemple".to_string(),
                action: ChangeAction::Created,
                fields: vec![FieldChange::created("name", json!("Cake exemple"))],
            });
            Ok(Outcome::Commit(()))
        })
        .await
        .expect("an entry from a photo");
    let file = elsewhere.path().join("Comptoir 2026-03-02.comptoir");
    exported
        .database
        .export(&file, &FixedClock::at(time(NOW)), "1.2.3-exemple")
        .await
        .expect("the export");
    let empty = an_empty_station().await;
    let dialogs = DialogsStandIn::answering(Some(file));

    import_from_the_menu(
        &empty.database,
        &dialogs,
        &FixedStationTime::at(time(NOW), 1),
        venue_making(&the_systems_zone()),
    )
    .await;

    assert_eq!(dialogs.refused(), Vec::<String>::new());
    let sources: Vec<(String, Option<String>)> =
        sqlx::query_as("SELECT object_kind, source FROM change_entry ORDER BY recording_number")
            .fetch_all(empty.database.pool())
            .await
            .expect("the entries");
    assert_eq!(
        sources,
        [
            ("article".to_string(), None),
            ("recipe".to_string(), Some("photo".to_string())),
            ("venue".to_string(), None)
        ]
    );
}

/// CPT-16.6 AC5: a station with entries before and after writes were kept, exported and imported
/// into an empty station, reads every entry back with its write and the write it undoes: the
/// write of an entry written before is still read by its time, its station and its actor.
#[tokio::test]
async fn cpt_16_6_ac5_each_entry_reads_back_with_its_write_and_what_it_undoes() {
    let elsewhere = TempDir::new().expect("a folder");
    let exported = OnSqlite::new().await;
    let writes = entries_before_and_after_writes_were_kept(&exported.database).await;
    let file = elsewhere.path().join("Comptoir 2026-12-13.comptoir");
    exported
        .database
        .export(&file, &FixedClock::at(time(NOW)), "1.2.3-exemple")
        .await
        .expect("the export");
    let empty = an_empty_station().await;
    let dialogs = DialogsStandIn::answering(Some(file));

    import_from_the_menu(
        &empty.database,
        &dialogs,
        &FixedStationTime::at(time(NOW), 1),
        venue_making(&the_systems_zone()),
    )
    .await;

    assert_eq!(dialogs.refused(), Vec::<String>::new());
    let imported = writes_of_the_entries(&empty.database).await;
    assert_eq!(imported[..writes.len()], writes[..]);
    let reading = SqliteReadUnit::new(empty.database.pool().clone());
    let older = Uuid::parse_str(OLDER_ENTRIES[1]).expect("an id");
    let write = reading
        .write_of_the_entry(older)
        .await
        .expect("the write read")
        .expect("its write");
    let ids: Vec<String> = write
        .entries()
        .iter()
        .map(|r| r.entry.id().to_string())
        .collect();
    assert_eq!(ids, OLDER_ENTRIES);
    let undo = Uuid::parse_str(&writes[3].0).expect("an id");
    let undo = reading
        .write_of_the_entry(undo)
        .await
        .expect("the write read")
        .expect("its write");
    assert_eq!(undo.entries()[0].entry.undoes(), Some(write.id()));
}

/// CPT-12.7 AC4: a station with fixed charges, target hourly rates and production hours,
/// exported and imported into an empty station, reads them back as they were, each charge with
/// its amounts and each setting with its history; its appliances and its prices of the kWh too
/// (CPT-11.8).
#[tokio::test]
async fn cpt_12_7_ac4_the_charges_the_rates_and_the_production_hours_exported_and_imported_read_back_as_they_were()
 {
    let elsewhere = TempDir::new().expect("a folder");
    let exported = OnSqlite::new().await;
    the_settings_of_a_venue(&exported.database).await;
    let settings = settings_of_the_venue(&exported.database).await;
    assert_eq!(
        (
            settings.fixed_charges.len(),
            settings.target_hourly_rate.values().len(),
            settings.production_hours.values().len(),
            settings.appliances.len(),
            settings.kwh_price.values().len()
        ),
        (2, 2, 1, 2, 2)
    );
    let file = elsewhere.path().join("Comptoir 2026-03-02.comptoir");
    exported
        .database
        .export(&file, &FixedClock::at(time(NOW)), "1.2.3-exemple")
        .await
        .expect("the export");
    let empty = an_empty_station().await;
    assert_eq!(
        settings_of_the_venue(&empty.database)
            .await
            .fixed_charges
            .len(),
        0
    );
    let dialogs = DialogsStandIn::answering(Some(file));

    import_from_the_menu(
        &empty.database,
        &dialogs,
        &FixedStationTime::at(time(NOW), 1),
        venue_making(&the_systems_zone()),
    )
    .await;

    assert_eq!(dialogs.refused(), Vec::<String>::new());
    assert_eq!(settings_of_the_venue(&empty.database).await, settings);
}

/// CPT-13.7 AC4: a station with channels, sales and packaging, exported and imported into an empty
/// station, reads the same channels in the order they were created, and the same sales, each with
/// its rate of its own and its packaging.
#[tokio::test]
async fn cpt_13_7_ac4_the_channels_the_sales_and_their_packaging_exported_and_imported_read_back_as_they_were()
 {
    let elsewhere = TempDir::new().expect("a folder");
    let exported = OnSqlite::new().await;
    the_channels_and_sales_of_a_venue(&exported.database).await;
    let held = channels_and_sales_of(&exported.database).await;
    let names: Vec<&str> = held
        .channels
        .iter()
        .map(|channel| channel.name().value())
        .collect();
    assert_eq!(names, ["Salon de thé", "Marché"]);
    let packed: usize = held.sales.iter().map(|sale| sale.packaging().len()).sum();
    let with_a_rate = held.sales.iter().filter(|sale| sale.vat_rate().is_some());
    assert_eq!((held.sales.len(), with_a_rate.count(), packed), (3, 1, 1));
    let file = elsewhere.path().join("Comptoir 2026-12-05.comptoir");
    exported
        .database
        .export(&file, &FixedClock::at(time(NOW)), "1.2.3-exemple")
        .await
        .expect("the export");
    let empty = an_empty_station().await;
    assert_eq!(
        channels_and_sales_of(&empty.database).await.channels,
        Vec::new()
    );
    let dialogs = DialogsStandIn::answering(Some(file));

    import_from_the_menu(
        &empty.database,
        &dialogs,
        &FixedStationTime::at(time(NOW), 1),
        venue_making(&the_systems_zone()),
    )
    .await;

    assert_eq!(dialogs.refused(), Vec::<String>::new());
    assert_eq!(channels_and_sales_of(&empty.database).await, held);
}

/// CPT-16.10 AC4: a station with a waiting, an accepted and a refused request, exported and
/// imported into an empty station, reads the same requests there, each in its state, the waiting
/// one among those waiting.
#[tokio::test]
async fn cpt_16_10_ac4_the_requests_exported_and_imported_read_back_in_their_states() {
    let elsewhere = TempDir::new().expect("a folder");
    let exported = OnSqlite::new().await;
    let kept = the_requests_of_a_station(&exported.database).await;
    let held = requests_of(&exported.database).await;
    assert_eq!(
        held,
        (
            vec![kept[0].clone()],
            kept.iter().cloned().map(Some).collect()
        )
    );
    let file = elsewhere.path().join("Comptoir 2026-12-14.comptoir");
    exported
        .database
        .export(&file, &FixedClock::at(time(NOW)), "1.2.3-exemple")
        .await
        .expect("the export");
    let empty = an_empty_station().await;
    assert_eq!(
        requests_of(&empty.database).await,
        (vec![], vec![None, None, None])
    );
    let dialogs = DialogsStandIn::answering(Some(file));

    import_from_the_menu(
        &empty.database,
        &dialogs,
        &FixedStationTime::at(time(NOW), 1),
        venue_making(&the_systems_zone()),
    )
    .await;

    assert_eq!(dialogs.refused(), Vec::<String>::new());
    assert_eq!(requests_of(&empty.database).await, held);
}
