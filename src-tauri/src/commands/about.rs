//! `about`: the version of the application and the identifier of the station.

use std::future::Future;

use comptoir_journal::StationId;
use comptoir_sqlite::Database;

use crate::adapters::UuidV7Generator;
use crate::contract::{About, ErrorDto};

/// Where `about` reads the identifier of the station: its database, or a station in memory in the
/// tests.
pub trait StationSource: Sync {
    fn read_station(&self) -> impl Future<Output = Result<StationId, ErrorDto>> + Send;
}

impl StationSource for Database {
    /// The station kept in the database, made at its first reading.
    async fn read_station(&self) -> Result<StationId, ErrorDto> {
        self.station(&UuidV7Generator)
            .await
            .map_err(ErrorDto::database)
    }
}

/// The operation `about`, which every shell calls: the version of `Cargo.toml` and the station.
pub async fn about_inner(stations: &impl StationSource) -> Result<About, ErrorDto> {
    let station = stations.read_station().await?;
    Ok(About {
        version: env!("CARGO_PKG_VERSION").to_string(),
        station: station.uuid().hyphenated().to_string(),
    })
}

/// The version of the application and the identifier of the station: `about_inner` on the
/// database of the application.
#[cfg(feature = "desktop")]
#[tauri::command]
#[specta::specta]
pub async fn about(database: tauri::State<'_, Database>) -> Result<About, ErrorDto> {
    about_inner(database.inner()).await
}
