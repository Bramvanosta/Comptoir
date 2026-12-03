//! The station: the identifier of this installation of Comptoir, made at the first opening of its
//! database and kept.

use comptoir_journal::StationId;
use comptoir_kernel::IdGenerator;
use sqlx::SqlitePool;
use uuid::fmt::Hyphenated;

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
}
