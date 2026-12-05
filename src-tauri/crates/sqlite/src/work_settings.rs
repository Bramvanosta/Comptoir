//! The settings of the work of Profitability on SQLite, the target hourly rate and the production
//! hours, each a history of dated values in a table of its own, `target_hourly_rate` and
//! `production_hours` (migration 0018), read back through the domain: a row the domain refuses is
//! a corrupted one, whose read fails rather than give a value half read. A unit holds the lock of
//! writing from its first statement (`BEGIN IMMEDIATE`), so a read for a change is a plain read.

use comptoir_kernel::{Amount, CalendarDay, Ratio, RatioWireForm};
use comptoir_profitability::{
    Dated, DatedValueAddition, History, ProductionHours, ProductionHoursId, TargetHourlyRate,
    TargetHourlyRateId, WorkSettingReading, WorkSettingRepository, WorkSettingValue,
};
use sqlx::{Executor, Sqlite};

use crate::rows::{corrupted, id_of};
use crate::{SqliteReadUnit, SqliteStores, SqliteWriteUnit};

/// The columns of a dated rate: its identifier, its date and the two of its amount.
type RateRow = (String, String, String, String);

/// The columns of dated production hours: their identifier, their date, the two of the hours per
/// week and the weeks worked per year.
type HoursRow = (String, String, String, String, i64);

const EVERY_RATE: &str =
    "SELECT id, date, amount_numerator, amount_denominator FROM target_hourly_rate";

const EVERY_HOURS: &str = "SELECT id, date, hours_per_week_numerator, \
     hours_per_week_denominator, weeks_per_year FROM production_hours";

/// The identifier and the date of a dated value a row holds, and the failure of a read of it,
/// naming the value by its identifier alone.
pub(crate) fn dated_parts<Id: From<uuid::Uuid> + std::fmt::Display>(
    table: &str,
    said_of_the_value: &'static str,
    id: &str,
    date: &str,
) -> Result<(Id, CalendarDay, impl Fn(&str) -> sqlx::Error), sqlx::Error> {
    let id: Id = id_of(table, id)?.into();
    let shown_id = id.to_string();
    let said = move |why: &str| corrupted(said_of_the_value, &shown_id, why);
    let date = CalendarDay::parse(date).map_err(|_| said("its date is no calendar day"))?;
    Ok((id, date, said))
}

pub(crate) fn ratio_of(
    numerator: String,
    denominator: String,
    said: impl Fn(&str) -> sqlx::Error,
    what: &str,
) -> Result<Ratio, sqlx::Error> {
    RatioWireForm {
        numerator,
        denominator,
    }
    .read()
    .map_err(|refusal| said(&format!("{what}: {}", refusal.message)))
}

/// The dated rate a row holds, through the domain.
fn rate_of(row: RateRow) -> Result<Dated<TargetHourlyRate>, sqlx::Error> {
    let (id, date, numerator, denominator) = row;
    let (id, date, said): (TargetHourlyRateId, _, _) =
        dated_parts("target_hourly_rate", "target hourly rate", &id, &date)?;
    let euros = ratio_of(numerator, denominator, &said, "its amount")?;
    let rate =
        TargetHourlyRate::of(Amount::of_euros(euros)).map_err(|refusal| said(&refusal.message))?;
    Ok(Dated::new(id, date, rate))
}

/// The dated production hours a row holds, through the domain.
fn hours_of(row: HoursRow) -> Result<Dated<ProductionHours>, sqlx::Error> {
    let (id, date, numerator, denominator, weeks_per_year) = row;
    let (id, date, said): (ProductionHoursId, _, _) =
        dated_parts("production_hours", "production hours", &id, &date)?;
    let hours_per_week = ratio_of(numerator, denominator, &said, "their hours per week")?;
    let weeks_per_year = u32::try_from(weeks_per_year)
        .map_err(|_| said("their weeks worked per year are no whole number from 1 to 52"))?;
    let hours = ProductionHours::of(hours_per_week, weeks_per_year)
        .map_err(|refusal| said(&refusal.message))?;
    Ok(Dated::new(id, date, hours))
}

/// The history of the values read, or the failure of two on one day, which the unique constraint
/// of the table never lets through.
pub(crate) fn history_of<V: WorkSettingValue>(
    values: Result<Vec<Dated<V>>, sqlx::Error>,
    said_of_the_setting: &str,
) -> Result<History<V>, sqlx::Error> {
    History::of(values?).map_err(|refusal| {
        sqlx::Error::Decode(
            format!(
                "the {said_of_the_setting} is kept in rows the domain refuses: {}",
                refusal.message
            )
            .into(),
        )
    })
}

async fn rate_history<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
) -> Result<History<TargetHourlyRate>, sqlx::Error> {
    let rows: Vec<RateRow> = sqlx::query_as(EVERY_RATE).fetch_all(executor).await?;
    history_of(
        rows.into_iter().map(rate_of).collect(),
        "target hourly rate",
    )
}

async fn hours_history<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
) -> Result<History<ProductionHours>, sqlx::Error> {
    let rows: Vec<HoursRow> = sqlx::query_as(EVERY_HOURS).fetch_all(executor).await?;
    history_of(rows.into_iter().map(hours_of).collect(), "production hours")
}

impl WorkSettingReading for SqliteWriteUnit {
    type Error = sqlx::Error;

    async fn target_hourly_rate_history(&self) -> Result<History<TargetHourlyRate>, sqlx::Error> {
        rate_history(self.pool()).await
    }

    async fn production_hours_history(&self) -> Result<History<ProductionHours>, sqlx::Error> {
        hours_history(self.pool()).await
    }
}

/// The settings read at each call, outside any unit.
impl WorkSettingReading for SqliteReadUnit {
    type Error = sqlx::Error;

    async fn target_hourly_rate_history(&self) -> Result<History<TargetHourlyRate>, sqlx::Error> {
        rate_history(self.pool()).await
    }

    async fn production_hours_history(&self) -> Result<History<ProductionHours>, sqlx::Error> {
        hours_history(self.pool()).await
    }
}

/// What the insertion of a dated value gives: a date the setting has a value from is answered by
/// the unique constraint as a value, the statement doing nothing (`ON CONFLICT (date) DO
/// NOTHING`), so the unit goes on. An identifier another value has is a failure.
pub(crate) fn addition(rows_affected: u64) -> DatedValueAddition {
    if rows_affected == 1 {
        DatedValueAddition::Added
    } else {
        DatedValueAddition::DateAlreadyHasAValue
    }
}

/// The write lock of the unit keeps the settings from any other change. A correction changes the
/// value alone: the date of a dated value never changes.
impl WorkSettingRepository for SqliteStores {
    type Error = sqlx::Error;

    async fn find_target_hourly_rate_history_for_change(
        &mut self,
    ) -> Result<History<TargetHourlyRate>, sqlx::Error> {
        rate_history(self.connection()).await
    }

    async fn add_target_hourly_rate(
        &mut self,
        rate: &Dated<TargetHourlyRate>,
    ) -> Result<DatedValueAddition, sqlx::Error> {
        let RatioWireForm {
            numerator,
            denominator,
        } = RatioWireForm::of(rate.value().amount().euros());
        let done = sqlx::query(
            "INSERT INTO target_hourly_rate (id, date, amount_numerator, amount_denominator) \
             VALUES (?, ?, ?, ?) ON CONFLICT (date) DO NOTHING",
        )
        .bind(rate.id().to_string())
        .bind(rate.date().to_string())
        .bind(numerator)
        .bind(denominator)
        .execute(self.connection())
        .await?;
        Ok(addition(done.rows_affected()))
    }

    async fn replace_target_hourly_rate(
        &mut self,
        rate: &Dated<TargetHourlyRate>,
    ) -> Result<bool, sqlx::Error> {
        let RatioWireForm {
            numerator,
            denominator,
        } = RatioWireForm::of(rate.value().amount().euros());
        let done = sqlx::query(
            "UPDATE target_hourly_rate SET amount_numerator = ?, amount_denominator = ? \
             WHERE id = ?",
        )
        .bind(numerator)
        .bind(denominator)
        .bind(rate.id().to_string())
        .execute(self.connection())
        .await?;
        Ok(done.rows_affected() == 1)
    }

    async fn remove_target_hourly_rate(
        &mut self,
        id: TargetHourlyRateId,
    ) -> Result<bool, sqlx::Error> {
        let done = sqlx::query("DELETE FROM target_hourly_rate WHERE id = ?")
            .bind(id.to_string())
            .execute(self.connection())
            .await?;
        Ok(done.rows_affected() == 1)
    }

    async fn find_production_hours_history_for_change(
        &mut self,
    ) -> Result<History<ProductionHours>, sqlx::Error> {
        hours_history(self.connection()).await
    }

    async fn add_production_hours(
        &mut self,
        hours: &Dated<ProductionHours>,
    ) -> Result<DatedValueAddition, sqlx::Error> {
        let RatioWireForm {
            numerator,
            denominator,
        } = RatioWireForm::of(hours.value().hours_per_week());
        let done = sqlx::query(
            "INSERT INTO production_hours \
             (id, date, hours_per_week_numerator, hours_per_week_denominator, weeks_per_year) \
             VALUES (?, ?, ?, ?, ?) ON CONFLICT (date) DO NOTHING",
        )
        .bind(hours.id().to_string())
        .bind(hours.date().to_string())
        .bind(numerator)
        .bind(denominator)
        .bind(i64::from(hours.value().weeks_per_year()))
        .execute(self.connection())
        .await?;
        Ok(addition(done.rows_affected()))
    }

    async fn replace_production_hours(
        &mut self,
        hours: &Dated<ProductionHours>,
    ) -> Result<bool, sqlx::Error> {
        let RatioWireForm {
            numerator,
            denominator,
        } = RatioWireForm::of(hours.value().hours_per_week());
        let done = sqlx::query(
            "UPDATE production_hours SET hours_per_week_numerator = ?, \
             hours_per_week_denominator = ?, weeks_per_year = ? WHERE id = ?",
        )
        .bind(numerator)
        .bind(denominator)
        .bind(i64::from(hours.value().weeks_per_year()))
        .bind(hours.id().to_string())
        .execute(self.connection())
        .await?;
        Ok(done.rows_affected() == 1)
    }

    async fn remove_production_hours(
        &mut self,
        id: ProductionHoursId,
    ) -> Result<bool, sqlx::Error> {
        let done = sqlx::query("DELETE FROM production_hours WHERE id = ?")
            .bind(id.to_string())
            .execute(self.connection())
            .await?;
        Ok(done.rows_affected() == 1)
    }
}
