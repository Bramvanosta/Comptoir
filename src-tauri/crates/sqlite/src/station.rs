//! The station: the identifier of this installation of Comptoir, made at the first opening of its
//! database and kept.

use comptoir_journal::StationId;
use comptoir_kernel::{CalendarDay, IdGenerator};
use sqlx::SqlitePool;
use uuid::fmt::Hyphenated;

use crate::rows::{corrupted, id_of};
use crate::{Database, SqliteReadUnit};

/// The station kept in the database of `pool`, read without writing.
async fn kept_on(pool: &SqlitePool) -> Result<Option<StationId>, sqlx::Error> {
    let id: Option<Hyphenated> = sqlx::query_scalar("SELECT id FROM station")
        .fetch_optional(pool)
        .await?;
    Ok(id.map(|id| StationId::new(id.into_uuid())))
}

impl Database {
    /// The station of the database: the identifier kept in it, or, at the first opening, a new
    /// one of `ids`, kept from then on.
    pub async fn station(&self, ids: &dyn IdGenerator) -> Result<StationId, sqlx::Error> {
        sqlx::query("INSERT INTO station (only_row, id) VALUES (1, ?) ON CONFLICT DO NOTHING")
            .bind(ids.new_id().hyphenated())
            .execute(self.pool())
            .await?;
        let id: Hyphenated = sqlx::query_scalar("SELECT id FROM station")
            .fetch_one(self.pool())
            .await?;
        Ok(StationId::new(id.into_uuid()))
    }

    /// The station kept in the database, read without writing: none before the application first
    /// opened it. What a process that shares the database reads (the MCP server), which never
    /// makes the station.
    pub async fn kept_station(&self) -> Result<Option<StationId>, sqlx::Error> {
        kept_on(self.pool()).await
    }
}

impl SqliteReadUnit {
    /// The station kept in the database, read without writing at each call, so that a reading
    /// follows the station an import gave the database (CPT-21.2); none before the application
    /// first opened it.
    pub async fn kept_station(&self) -> Result<Option<StationId>, sqlx::Error> {
        kept_on(self.pool()).await
    }

    /// The stations the imports brought, each with the day of its import, in the order they were
    /// brought: those of the first import first, the stations one import brought in the order of
    /// their first entry.
    pub async fn imported_stations(&self) -> Result<Vec<ImportedStation>, sqlx::Error> {
        let rows: Vec<(String, Option<String>)> = sqlx::query_as(IMPORTED_STATIONS)
            .fetch_all(self.pool())
            .await?;
        rows.into_iter()
            .map(|(id, imported_on)| {
                let station = StationId::new(id_of("imported station", &id)?);
                let imported_on = imported_on
                    .map(|day| {
                        CalendarDay::parse(&day).map_err(|_| {
                            corrupted("imported station", &id, "its day is no calendar day")
                        })
                    })
                    .transpose()?;
                Ok(ImportedStation {
                    station,
                    imported_on,
                })
            })
            .collect()
    }
}

/// A station an import brought, which the change journal names: its identifier and the day at the
/// station of the import that brought it, none for a station brought before that day was recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImportedStation {
    pub station: StationId,
    pub imported_on: Option<CalendarDay>,
}

/// The stations an import brought, in the order they were brought.
const IMPORTED_STATIONS: &str = "SELECT id, imported_on FROM imported_station ORDER BY place";
