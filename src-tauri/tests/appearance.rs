//! The appearance of the window, a preference of the station kept by the shell in the folder of
//! the data: chosen, read back at the next start, applied whatever the system, never exported. The
//! window in both appearances is seen once on the Mac, and on macOS 10.13 by a person
//! (`evidence/25.26.md`).

use std::path::{Path, PathBuf};

use chrono::{DateTime, FixedOffset, Utc};
use comptoir_kernel::{CalendarDay, Clock, StationTime, TimeAtTheStation};
use comptoir_lib::appearance::{
    APPEARANCE_FILE, DARK_GROUND, LIGHT_GROUND, Theme, appearance_is_choosable_on_macos, theme_of,
};
use comptoir_lib::commands::{choose_appearance_inner, read_appearance_inner};
use comptoir_lib::contract::{Appearance, AppearanceSetting, ErrorDto, PREFERENCE_MESSAGE};
use comptoir_lib::export::{
    ExportDialogs, ExportPorts, ExportSaid, SavedFile, export_from_the_menu, folder_of_the_data,
};
use comptoir_sqlite::Database;
use sqlx::sqlite::SqliteConnectOptions;
use sqlx::{Connection, SqliteConnection};
use tempfile::TempDir;

fn read_at_start(folder: &Path) -> AppearanceSetting {
    read_appearance_inner(folder, true).expect("the read")
}

#[test]
fn cpt_25_26_ac2_before_any_choice_the_window_follows_the_system() {
    let data = TempDir::new().expect("a data folder");

    assert_eq!(
        read_at_start(data.path()),
        AppearanceSetting {
            chosen: Appearance::Automatic,
            choosable: true,
        }
    );
    assert_eq!(theme_of(Appearance::Automatic, true), None);
}

#[test]
fn cpt_25_26_ac2_clair_or_sombre_chosen_holds_the_window_whatever_the_system_and_is_read_back_at_the_next_start()
 {
    let data = TempDir::new().expect("a data folder");
    for (chosen, held) in [
        (Appearance::Dark, Theme::Dark),
        (Appearance::Light, Theme::Light),
    ] {
        choose_appearance_inner(data.path(), chosen).expect("the choice kept");

        assert_eq!(read_at_start(data.path()).chosen, chosen);
        assert_eq!(
            theme_of(read_at_start(data.path()).chosen, true),
            Some(held)
        );
    }
    choose_appearance_inner(data.path(), Appearance::Automatic).expect("the choice kept");
    assert_eq!(read_at_start(data.path()).chosen, Appearance::Automatic);
}

#[test]
fn cpt_25_26_ac2_the_choice_is_kept_beside_the_database_as_one_word() {
    let data = TempDir::new().expect("a data folder");

    choose_appearance_inner(data.path(), Appearance::Dark).expect("the choice kept");

    assert_eq!(
        std::fs::read_to_string(data.path().join(APPEARANCE_FILE)).expect("the file"),
        "dark\n"
    );
}

#[test]
fn cpt_25_26_ac2_a_choice_that_cannot_be_kept_is_said() {
    let data = TempDir::new().expect("a data folder");
    let missing = data.path().join("Example: a folder removed");

    assert_eq!(
        choose_appearance_inner(&missing, Appearance::Dark),
        Err(ErrorDto::PreferenceNotKept {
            message: PREFERENCE_MESSAGE.to_string()
        })
    );
}

#[test]
fn cpt_25_26_ac4_on_macos_10_13_the_window_stays_light_whatever_was_kept() {
    let data = TempDir::new().expect("a data folder");
    choose_appearance_inner(data.path(), Appearance::Dark).expect("the choice kept");
    let choosable = appearance_is_choosable_on_macos(10, 13);

    assert!(!choosable);
    assert!(
        !read_appearance_inner(data.path(), choosable)
            .expect("the read")
            .choosable
    );
    // The window follows the system, which has no dark appearance there.
    assert_eq!(theme_of(Appearance::Dark, choosable), None);
}

/// The value the tokens file gives `--bg` first in the block that opens with `opening`.
fn ground_in_the_tokens(opening: &str) -> String {
    let tokens = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/ui/src/tokens.css"),
    )
    .expect("the tokens");
    let block = &tokens[tokens.find(opening).expect("the block of the theme")..];
    let at = block.find("--bg: ").expect("a --bg in the block") + "--bg: ".len();
    block[at..]
        .split(';')
        .next()
        .expect("its value")
        .to_string()
}

#[test]
fn cpt_25_26_ac1_the_ground_of_the_window_is_the_ground_of_the_page_in_each_theme() {
    assert_eq!(Theme::Light.ground(), LIGHT_GROUND);
    assert_eq!(Theme::Dark.ground(), DARK_GROUND);
    assert_eq!(
        ground_in_the_tokens(":root, [data-theme=\"light\"] {"),
        LIGHT_GROUND
    );
    assert_eq!(
        ground_in_the_tokens("\n[data-theme=\"dark\"] {"),
        DARK_GROUND
    );
    let configuration: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tauri.conf.json"))
            .expect("the configuration"),
    )
    .expect("the configuration as JSON");
    assert_eq!(
        configuration["app"]["windows"][0]["backgroundColor"],
        LIGHT_GROUND
    );
}

/// The instant of the examples.
const NOW: &str = "2026-12-04T10:00:00Z";

struct At(DateTime<Utc>);

impl Clock for At {
    fn now(&self) -> DateTime<Utc> {
        self.0
    }
}

struct InUtc(DateTime<Utc>);

impl StationTime for InUtc {
    fn at_the_station(&self, instant: DateTime<Utc>) -> TimeAtTheStation {
        let offset = FixedOffset::east_opt(0).expect("an offset");
        TimeAtTheStation::of(instant.with_timezone(&offset).naive_local())
    }

    fn today(&self) -> CalendarDay {
        self.at_the_station(self.0).day
    }
}

/// The save dialog answered with `destination`.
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

#[tokio::test]
async fn cpt_25_26_ac3_an_export_holds_no_appearance() {
    let data = TempDir::new().expect("a data folder");
    let database = Database::open(data.path()).await.expect("the database");
    choose_appearance_inner(folder_of_the_data(&database), Appearance::Dark)
        .expect("the choice kept");
    let elsewhere = TempDir::new().expect("a folder for the export");
    let destination = elsewhere.path().join("Comptoir 2026-12-04.comptoir");
    let instant = DateTime::parse_from_rfc3339(NOW)
        .expect("an instant")
        .to_utc();

    export_from_the_menu(
        &database,
        &SavedTo(destination.clone()),
        ExportPorts {
            clock: &At(instant),
            station_time: &InUtc(instant),
        },
    )
    .await;

    let options = SqliteConnectOptions::new()
        .filename(&destination)
        .read_only(true);
    let mut file = SqliteConnection::connect_with(&options)
        .await
        .expect("the file opens");
    let schema: Vec<(String,)> =
        sqlx::query_as("SELECT sql FROM sqlite_master WHERE sql IS NOT NULL")
            .fetch_all(&mut file)
            .await
            .expect("the schema");
    file.close().await.expect("the file closes");
    assert!(!schema.is_empty(), "the export holds no table");
    for (sql,) in schema {
        assert!(
            !sql.to_lowercase().contains("appearance") && !sql.to_lowercase().contains("theme"),
            "the export holds an appearance: {sql}"
        );
    }
    let bytes = std::fs::read(&destination).expect("the file");
    assert!(
        !bytes
            .windows(b"appearance".len())
            .any(|at| at == b"appearance"),
        "the export holds the word appearance"
    );
    // The choice stays in the folder of the data, beside the database.
    assert_eq!(read_at_start(data.path()).chosen, Appearance::Dark);
}
