//! The operation `about`, which the command of the interface calls as it is (`commands/about.rs`):
//! what it answers on a station in memory is what the interface receives.

use comptoir_journal::StationId;
use comptoir_lib::commands::{StationSource, about_inner};
use comptoir_lib::contract::{About, DATABASE_MESSAGE, ErrorDto};
use comptoir_sqlite::Database;
use uuid::Uuid;

/// An example of a station, in memory.
const STATION: &str = "01936f3e-8a4b-7c2d-9e1f-0a1b2c3d4e5f";

/// A station in memory: its identifier, or the failure of the database it stands for.
struct StationInMemory(Result<StationId, ErrorDto>);

impl StationSource for StationInMemory {
    async fn read_station(&self) -> Result<StationId, ErrorDto> {
        self.0.clone()
    }
}

fn a_station() -> StationId {
    StationId::new(Uuid::parse_str(STATION).expect("an example of a UUID"))
}

/// The version `Cargo.toml` declares, read from the file.
fn version_of_the_manifest() -> String {
    let manifest = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .expect("the manifest of the app crate");
    manifest
        .lines()
        .find_map(|line| line.strip_prefix("version = \""))
        .and_then(|rest| rest.strip_suffix('"'))
        .expect("the version of the package")
        .to_string()
}

#[tokio::test]
async fn ac4_about_answers_the_version_of_cargo_toml_and_the_station() {
    let answer = about_inner(&StationInMemory(Ok(a_station()))).await;

    assert_eq!(
        answer,
        Ok(About {
            version: version_of_the_manifest(),
            station: STATION.to_string(),
        })
    );
}

#[tokio::test]
async fn ac4_about_answers_the_failure_of_the_station_as_it_is() {
    let failure = ErrorDto::database("an example of a failure");

    let answer = about_inner(&StationInMemory(Err(failure.clone()))).await;

    assert_eq!(answer, Err(failure));
}

#[tokio::test]
async fn ac4_about_on_the_database_answers_the_station_it_keeps() {
    let folder = tempfile::TempDir::new().expect("a temporary folder");
    let database = Database::open(folder.path()).await.expect("the database");

    let first = about_inner(&database).await.expect("the first answer");
    let again = about_inner(&database).await.expect("the second answer");

    assert_eq!(
        Uuid::parse_str(&first.station).map(|id| id.get_version_num()),
        Ok(7)
    );
    assert_eq!(again, first);
}

#[test]
fn ac3_a_failure_crosses_as_its_kind_and_its_message() {
    let failure = ErrorDto::Database {
        message: "An example of a message.".to_string(),
    };

    assert_eq!(
        serde_json::to_value(&failure).expect("the failure as JSON"),
        serde_json::json!({ "kind": "database", "message": "An example of a message." })
    );
}

#[test]
fn a_failure_of_the_database_says_the_interfaces_message_not_what_the_database_said() {
    let said = "error returned from database: (code: 14) unable to open database file";

    let failure = ErrorDto::database(said);

    assert_eq!(
        failure,
        ErrorDto::Database {
            message: DATABASE_MESSAGE.to_string(),
        }
    );
}
