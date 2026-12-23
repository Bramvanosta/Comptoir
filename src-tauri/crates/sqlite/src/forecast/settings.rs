//! The forecast and its settings, what the dossier says of the project with them, in `forecast`,
//! and its calendar and the person's hours, in
//! `forecast_month`.

use comptoir_forecast::{
    ContributionBase, Forecast, ForecastAddition, ForecastDescription, ForecastId, ForecastReading,
    ForecastRepository, ProjectOfTheDossier, Season, VatPeriod,
};
use sqlx::SqliteConnection;

use super::{ARow, optional_months, place, with_optional_ratio, with_ratio};
use crate::{SqliteReadUnit, SqliteStores, SqliteWriteUnit};

const OBJECT: &str = "forecast";

/// The forecast of the station, none before it starts.
async fn forecast_in(connection: &mut SqliteConnection) -> Result<Option<Forecast>, sqlx::Error> {
    let Some(row) = sqlx::query("SELECT * FROM forecast")
        .fetch_optional(&mut *connection)
        .await?
    else {
        return Ok(None);
    };
    let forecast = ARow::of(&row, OBJECT, "id")?;
    let months = sqlx::query("SELECT * FROM forecast_month WHERE id = ? ORDER BY place")
        .bind(forecast.id().to_string())
        .fetch_all(&mut *connection)
        .await?;
    let days = super::months_of(&forecast, &months, |month| month.ratio("days_open"))?
        .ok_or_else(|| forecast.corrupted("it holds none of its twelve months"))?;
    let seasons = super::months_of(&forecast, &months, |month| {
        month
            .optional_text("season")?
            .map(|key| {
                Season::of_key(&key)
                    .ok_or_else(|| month.corrupted("a season is not one of the domain"))
            })
            .transpose()
    })?
    .ok_or_else(|| forecast.corrupted("it holds none of its twelve months"))?;
    let hours = super::months_of(&forecast, &months, |month| month.optional_ratio("hours"))?
        .ok_or_else(|| forecast.corrupted("it holds none of its twelve months"))?;
    let description = ForecastDescription {
        id: forecast.id().into(),
        first_month: forecast.month("first_month")?,
        contribution_rate: forecast.optional_ratio("contribution_rate")?,
        contribution_base: ContributionBase::of_key(&forecast.text("contribution_base")?)
            .ok_or_else(|| forecast.corrupted("its contribution base is not one of the domain"))?,
        net_pay_aimed_for: forecast.optional_amount("net_pay_aimed_for")?,
        hours: optional_months(&forecast, hours, "hours")?,
        change_of_the_second_year: forecast.ratio("change_of_the_second_year")?,
        change_of_the_third_year: forecast.ratio("change_of_the_third_year")?,
        days_open: days,
        seasons,
        own_contribution: forecast.amount("own_contribution")?,
        purchases_vat_rate: forecast.ratio("purchases_vat_rate")?,
        vat_period: VatPeriod::of_key(&forecast.text("vat_period")?)
            .ok_or_else(|| forecast.corrupted("its VAT period is not one of the domain"))?,
        project: ProjectOfTheDossier {
            presentation: forecast.optional_text("presentation")?,
            activity: forecast.optional_text("activity")?,
            place: forecast.optional_text("place")?,
            opening: forecast.optional_text("opening")?,
            status: forecast.optional_text("status")?,
        },
    };
    Forecast::define(description)
        .map(Some)
        .map_err(|refusal| forecast.corrupted(&refusal.message))
}

/// Writes the forecast and its twelve months.
async fn insert(connection: &mut SqliteConnection, forecast: &Forecast) -> Result<(), sqlx::Error> {
    let statement = sqlx::query(
        "INSERT INTO forecast (id, first_month, contribution_rate_numerator, \
         contribution_rate_denominator, contribution_base, net_pay_aimed_for_numerator, \
         net_pay_aimed_for_denominator, change_of_the_second_year_numerator, \
         change_of_the_second_year_denominator, change_of_the_third_year_numerator, \
         change_of_the_third_year_denominator, own_contribution_numerator, \
         own_contribution_denominator, purchases_vat_rate_numerator, \
         purchases_vat_rate_denominator, vat_period, presentation, activity, place, opening, \
         status) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(forecast.id().to_string())
    .bind(forecast.first_month().to_string());
    let statement = with_optional_ratio(statement, forecast.contribution_rate())
        .bind(forecast.contribution_base().key());
    let statement = with_optional_ratio(
        statement,
        forecast.net_pay_aimed_for().map(|pay| pay.euros()),
    );
    let statement = with_ratio(statement, forecast.change_of_the_second_year());
    let statement = with_ratio(statement, forecast.change_of_the_third_year());
    let statement = with_ratio(statement, forecast.own_contribution().euros());
    let statement = with_ratio(statement, forecast.purchases_vat_rate());
    let project = forecast.project();
    statement
        .bind(forecast.vat_period().key())
        .bind(project.presentation.as_deref())
        .bind(project.activity.as_deref())
        .bind(project.place.as_deref())
        .bind(project.opening.as_deref())
        .bind(project.status.as_deref())
        .execute(&mut *connection)
        .await?;
    for (at, days) in forecast.days_open().iter().enumerate() {
        let statement = sqlx::query(
            "INSERT INTO forecast_month (id, place, days_open_numerator, days_open_denominator, \
             season, hours_numerator, hours_denominator) VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(forecast.id().to_string())
        .bind(place(at));
        let statement = with_ratio(statement, days).bind(forecast.seasons()[at].map(Season::key));
        let hours = forecast.hours().map(|hours| &hours[at]);
        with_optional_ratio(statement, hours)
            .execute(&mut *connection)
            .await?;
    }
    Ok(())
}

/// Removes the forecast of an identifier and its months: whether it held one.
async fn delete(connection: &mut SqliteConnection, id: ForecastId) -> Result<bool, sqlx::Error> {
    sqlx::query("DELETE FROM forecast_month WHERE id = ?")
        .bind(id.to_string())
        .execute(&mut *connection)
        .await?;
    let deleted = sqlx::query("DELETE FROM forecast WHERE id = ?")
        .bind(id.to_string())
        .execute(&mut *connection)
        .await?;
    Ok(deleted.rows_affected() > 0)
}

impl ForecastRepository for SqliteStores {
    type Error = sqlx::Error;

    async fn find_forecast_for_change(&mut self) -> Result<Option<Forecast>, sqlx::Error> {
        forecast_in(self.connection()).await
    }

    async fn add_forecast(&mut self, forecast: &Forecast) -> Result<ForecastAddition, sqlx::Error> {
        let started: Option<String> = sqlx::query_scalar("SELECT id FROM forecast")
            .fetch_optional(self.connection())
            .await?;
        if started.is_some() {
            return Ok(ForecastAddition::AlreadyStarted);
        }
        insert(self.connection(), forecast).await?;
        Ok(ForecastAddition::Added)
    }

    async fn replace_forecast(&mut self, forecast: &Forecast) -> Result<bool, sqlx::Error> {
        if !delete(self.connection(), forecast.id()).await? {
            return Ok(false);
        }
        insert(self.connection(), forecast).await?;
        Ok(true)
    }

    async fn remove_forecast(&mut self, id: ForecastId) -> Result<bool, sqlx::Error> {
        delete(self.connection(), id).await
    }
}

impl ForecastReading for SqliteWriteUnit {
    type Error = sqlx::Error;

    /// One read transaction, so one snapshot: the forecast, then its months.
    async fn find_forecast(&self) -> Result<Option<Forecast>, sqlx::Error> {
        SqliteReadUnit::new(self.pool().clone())
            .find_forecast()
            .await
    }
}

impl ForecastReading for SqliteReadUnit {
    type Error = sqlx::Error;

    async fn find_forecast(&self) -> Result<Option<Forecast>, sqlx::Error> {
        self.read(async |stores| forecast_in(stores.connection()).await)
            .await
    }
}
