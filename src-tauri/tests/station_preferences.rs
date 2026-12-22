//! The preferences of the station that the costs and the margins read (CPT-14.8 AC1 and AC2):
//! the parts of a cost the figures count and the channel last chosen, kept by the shell in the folder of
//! the data, read back at the next start, never journaled nor exported; a channel the core no
//! longer lists after an import read as none. Présentation, which says them, is held by
//! `tests/menu.rs`. Examples of a fictional tea room.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use comptoir_journal::testing::FixedClock;
use comptoir_journal::testing::contract::time;
use comptoir_kernel::testing::FixedStationTime;
use comptoir_lib::adapters::UuidV7Generator;
use comptoir_lib::commands::{
    choose_channel_inner, choose_counted_parts_inner, create_channel_inner,
    read_station_preferences_inner,
};
use comptoir_lib::contract::{ChannelCreation, CountedParts, ErrorDto, StationPreferences};
use comptoir_lib::export::{
    ExportDialogs, ExportPorts, ExportSaid, SavedFile, export_from_the_menu, folder_of_the_data,
};
use comptoir_lib::import::{ImportDialogs, import_from_the_menu};
use comptoir_lib::station_preferences::{CHANNEL_FILE, COUNTED_PARTS_FILE, LABOUR_FILE};
use comptoir_lib::venue::VenueSettings;
use sqlx::sqlite::SqliteConnectOptions;
use sqlx::{Connection, SqliteConnection};
use support::{
    FIRST_OF_DECEMBER, VenueInMemory, VenueOnSqlite, id_of, the_systems_zone, venue_making,
};
use tempfile::TempDir;

/// A channel created by its name on the venue: its identifier.
async fn a_channel(station: &VenueOnSqlite, name: &str) -> String {
    create_channel_inner(
        &station.ports().await,
        ChannelCreation {
            name: name.to_string(),
        },
    )
    .await
    .unwrap_or_else(|e| panic!("the channel {name}: {e:?}"))
    .id
}

/// The venue settings composed again on the database of the station, as the application composes
/// them at its next start.
async fn composed_again(station: &VenueOnSqlite) -> VenueSettings {
    let kept = station
        .database
        .kept_station()
        .await
        .expect("the station")
        .expect("a station made");
    VenueSettings::of_the_person_at_the_station(
        &station.database,
        kept,
        Arc::new(FixedClock::at(time(FIRST_OF_DECEMBER))),
        Arc::new(UuidV7Generator),
        Arc::new(FixedStationTime::at(time(FIRST_OF_DECEMBER), 1)),
    )
}

/// The save dialog answered with a file.
struct SavedTo(PathBuf);

impl ExportDialogs for SavedTo {
    async fn ask_destination(&self, _file: &SavedFile, _suggested: &str) -> Option<PathBuf> {
        Some(self.0.clone())
    }

    fn say(&self, _file: &SavedFile, said: &ExportSaid) {
        assert!(
            matches!(said, ExportSaid::Done { .. }),
            "the export said {said:?}"
        );
    }
}

/// The open dialog answered with a file, the replacement of the data confirmed.
struct OpenedAndConfirmed(PathBuf);

impl ImportDialogs for OpenedAndConfirmed {
    async fn ask_file(&self) -> Option<PathBuf> {
        Some(self.0.clone())
    }

    async fn confirm_replacing(&self, _asked: &str) -> bool {
        true
    }

    fn say_refused(&self, reason: &str) {
        panic!("the import was refused: {reason}");
    }

    fn reload(&self) {}
}

/// Exports the station to `file`, as "Exporter les données" does.
async fn exported(station: &VenueOnSqlite, file: &Path) {
    let instant = time(FIRST_OF_DECEMBER);
    export_from_the_menu(
        &station.database,
        &SavedTo(file.to_path_buf()),
        ExportPorts {
            clock: &FixedClock::at(instant),
            station_time: &FixedStationTime::at(instant, 1),
        },
    )
    .await;
}

#[tokio::test]
async fn cpt_14_8_ac1_a_station_that_never_touched_them_counts_labour_and_has_no_channel_chosen() {
    let data = TempDir::new().expect("a data folder");
    let venue = VenueInMemory::at(FIRST_OF_DECEMBER);

    let read = read_station_preferences_inner(data.path(), &venue.ports()).await;

    assert_eq!(
        read,
        Ok(StationPreferences {
            counted_parts: CountedParts::ALL,
            channel_id: None,
        })
    );
}

#[tokio::test]
async fn cpt_14_8_ac1_a_channel_chosen_then_absent_after_an_import_reads_as_none() {
    let station = VenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let market = a_channel(&station, "Marché").await;
    let folder = folder_of_the_data(&station.database).to_path_buf();
    choose_channel_inner(&folder, &station.ports().await, id_of(&market))
        .await
        .expect("Marché chosen");
    let elsewhere = TempDir::new().expect("a folder for the export");
    let file = elsewhere.path().join("Comptoir 2026-12-01.comptoir");
    let without_a_channel = VenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    exported(&without_a_channel, &file).await;

    import_from_the_menu(
        &station.database,
        &OpenedAndConfirmed(file),
        &FixedStationTime::at(time(FIRST_OF_DECEMBER), 1),
        venue_making(&the_systems_zone()),
    )
    .await;

    assert_eq!(
        read_station_preferences_inner(&folder, &station.ports().await).await,
        Ok(StationPreferences {
            counted_parts: CountedParts::ALL,
            channel_id: None,
        })
    );
}

#[tokio::test]
async fn cpt_14_8_ac1_a_channel_none_has_is_refused_and_nothing_is_kept() {
    let station = VenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let folder = folder_of_the_data(&station.database).to_path_buf();
    let unknown = id_of("00000000-0000-4000-8000-000000009799");

    let chosen = choose_channel_inner(&folder, &station.ports().await, unknown).await;

    assert!(
        matches!(&chosen, Err(ErrorDto::UnknownChannel { data, .. }) if data.field == "channelId"),
        "{chosen:?}"
    );
    assert!(!folder.join(CHANNEL_FILE).exists());
}

#[tokio::test]
async fn cpt_14_8_ac2_labour_left_out_and_marche_chosen_are_read_back_at_the_next_start_unjournaled_and_never_exported()
 {
    let station = VenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    a_channel(&station, "Salon de thé").await;
    let market = a_channel(&station, "Marché").await;
    let folder = folder_of_the_data(&station.database).to_path_buf();
    let entries = station.entries().await;

    choose_counted_parts_inner(
        &folder,
        &station.ports().await,
        CountedParts {
            labour: false,
            ..CountedParts::ALL
        },
    )
    .await
    .expect("labour left out");
    let answered = choose_channel_inner(&folder, &station.ports().await, id_of(&market))
        .await
        .expect("Marché chosen");

    let both = StationPreferences {
        counted_parts: CountedParts {
            labour: false,
            ..CountedParts::ALL
        },
        channel_id: Some(market.clone()),
    };
    assert_eq!(answered, both);
    assert_eq!(
        station.entries().await,
        entries,
        "a preference was journaled"
    );
    // The next start: the venue settings composed again on the same folder read them back.
    let started_again = composed_again(&station).await;
    assert_eq!(
        read_station_preferences_inner(&folder, &started_again.ports().await).await,
        Ok(both)
    );
    assert_eq!(
        std::fs::read_to_string(folder.join(COUNTED_PARTS_FILE)).expect("the file"),
        "{\"labour\":false,\"energy\":true,\"workshop\":true}\n"
    );
    let elsewhere = TempDir::new().expect("a folder for the export");
    let file = elsewhere.path().join("Comptoir 2026-12-01.comptoir");
    exported(&station, &file).await;
    let options = SqliteConnectOptions::new().filename(&file).read_only(true);
    let mut export = SqliteConnection::connect_with(&options)
        .await
        .expect("the export opens");
    let schema: Vec<(String,)> =
        sqlx::query_as("SELECT sql FROM sqlite_master WHERE sql IS NOT NULL")
            .fetch_all(&mut export)
            .await
            .expect("the schema");
    export.close().await.expect("the export closes");
    assert!(!schema.is_empty(), "the export holds no table");
    for (sql,) in schema {
        let sql = sql.to_lowercase();
        assert!(
            !sql.contains("labour") && !sql.contains("preference") && !sql.contains("chosen"),
            "the export holds a preference of the station: {sql}"
        );
    }
    let bytes = std::fs::read(&file).expect("the export");
    assert!(
        !bytes
            .windows(b"\"labour\":false".len())
            .any(|at| at == b"\"labour\":false"),
        "the export holds labour left out"
    );
}

#[tokio::test]
async fn rc_2_counted_parts_the_labour_left_out_of_rc_1_reads_as_labour_off_until_the_parts_are_chosen()
 {
    let station = VenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let folder = folder_of_the_data(&station.database).to_path_buf();
    std::fs::write(folder.join(LABOUR_FILE), "left_out\n").expect("the file of 0.2.0-rc.1");
    let without_labour = CountedParts {
        labour: false,
        ..CountedParts::ALL
    };

    let read = read_station_preferences_inner(&folder, &station.ports().await).await;
    let chosen = CountedParts {
        labour: false,
        energy: false,
        workshop: true,
    };
    let answered = choose_counted_parts_inner(&folder, &station.ports().await, chosen)
        .await
        .expect("the parts chosen");

    assert_eq!(
        read,
        Ok(StationPreferences {
            counted_parts: without_labour,
            channel_id: None,
        })
    );
    assert_eq!(answered.counted_parts, chosen);
    assert!(
        !folder.join(LABOUR_FILE).exists(),
        "the file of 0.2.0-rc.1 stays"
    );
    let started_again = composed_again(&station).await;
    assert_eq!(
        read_station_preferences_inner(&folder, &started_again.ports().await)
            .await
            .map(|read| read.counted_parts),
        Ok(chosen)
    );
}
