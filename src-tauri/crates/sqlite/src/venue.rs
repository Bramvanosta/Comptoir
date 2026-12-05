//! The venue of Profitability on SQLite, in the table `venue` of one row (migration 0016), read
//! back through the domain: a row the domain refuses is a corrupted one, and its read fails rather
//! than give a value half read.

use comptoir_profitability::{
    Venue, VenueAddition, VenueDescription, VenueReading, VenueRepository,
};
use sqlx::{Executor, Sqlite};

use crate::rows::{corrupted, id_of};
use crate::{SqliteReadUnit, SqliteStores, SqliteWriteUnit};

type VenueRow = (String, Option<String>, String, bool);

const THE_VENUE: &str = "SELECT id, name, time_zone, subject_to_vat FROM venue";

/// The venue a row holds, through the domain.
fn venue_of((id, name, time_zone, subject_to_vat): VenueRow) -> Result<Venue, sqlx::Error> {
    let description = VenueDescription {
        id: id_of("venue", &id)?.into(),
        name,
        time_zone,
        subject_to_vat,
    };
    Venue::define(description).map_err(|refusal| corrupted("venue", &id, &refusal.message))
}

async fn find<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
) -> Result<Option<Venue>, sqlx::Error> {
    let row: Option<VenueRow> = sqlx::query_as(THE_VENUE).fetch_optional(executor).await?;
    row.map(venue_of).transpose()
}

impl VenueReading for SqliteWriteUnit {
    type Error = sqlx::Error;

    async fn find_venue(&self) -> Result<Option<Venue>, sqlx::Error> {
        find(self.pool()).await
    }
}

/// The venue read at each call, outside any unit: what the time at the venue reads its zone from.
impl VenueReading for SqliteReadUnit {
    type Error = sqlx::Error;

    async fn find_venue(&self) -> Result<Option<Venue>, sqlx::Error> {
        find(self.pool()).await
    }
}

/// The write lock of the unit keeps the venue from any other change.
impl VenueRepository for SqliteStores {
    type Error = sqlx::Error;

    async fn find_venue_for_change(&mut self) -> Result<Option<Venue>, sqlx::Error> {
        find(self.connection()).await
    }

    /// A second venue is answered by the row's key as a value, the statement doing nothing
    /// (`ON CONFLICT DO NOTHING`), so the unit goes on.
    async fn add_venue(&mut self, venue: &Venue) -> Result<VenueAddition, sqlx::Error> {
        let done = sqlx::query(
            "INSERT INTO venue (only_row, id, name, time_zone, subject_to_vat) \
             VALUES (1, ?, ?, ?, ?) ON CONFLICT (only_row) DO NOTHING",
        )
        .bind(venue.id().to_string())
        .bind(venue.name().map(|name| name.value()))
        .bind(venue.time_zone().name())
        .bind(venue.is_subject_to_vat())
        .execute(self.connection())
        .await?;
        Ok(if done.rows_affected() == 1 {
            VenueAddition::Added
        } else {
            VenueAddition::AlreadyMade
        })
    }

    async fn replace_venue(&mut self, venue: &Venue) -> Result<bool, sqlx::Error> {
        let done = sqlx::query(
            "UPDATE venue SET name = ?, time_zone = ?, subject_to_vat = ? WHERE id = ?",
        )
        .bind(venue.name().map(|name| name.value()))
        .bind(venue.time_zone().name())
        .bind(venue.is_subject_to_vat())
        .bind(venue.id().to_string())
        .execute(self.connection())
        .await?;
        Ok(done.rows_affected() == 1)
    }
}
