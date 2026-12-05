//! The price of the kWh of Profitability on SQLite, a history of dated values in the table
//! `kwh_price` (migration 0020), kept and read as the settings of the work are
//! (`work_settings.rs`): a row the domain refuses is a corrupted one, whose read fails rather than
//! give a value half read. A unit holds the lock of writing from its first statement (`BEGIN
//! IMMEDIATE`), so a read for a change is a plain read.

use comptoir_kernel::{Amount, RatioWireForm};
use comptoir_profitability::{
    Dated, DatedValueAddition, History, KwhPrice, KwhPriceId, KwhPriceReading, KwhPriceRepository,
};
use sqlx::{Executor, Sqlite};

use crate::work_settings::{addition, dated_parts, history_of, ratio_of};
use crate::{SqliteReadUnit, SqliteStores, SqliteWriteUnit};

/// The columns of a dated price: its identifier, its date and the two of its amount.
type PriceRow = (String, String, String, String);

const EVERY_PRICE: &str = "SELECT id, date, amount_numerator, amount_denominator FROM kwh_price";

/// The dated price a row holds, through the domain.
fn price_of(row: PriceRow) -> Result<Dated<KwhPrice>, sqlx::Error> {
    let (id, date, numerator, denominator) = row;
    let (id, date, said): (KwhPriceId, _, _) =
        dated_parts("kwh_price", "price of the kWh", &id, &date)?;
    let euros = ratio_of(numerator, denominator, &said, "its amount")?;
    let price = KwhPrice::of(Amount::of_euros(euros)).map_err(|refusal| said(&refusal.message))?;
    Ok(Dated::new(id, date, price))
}

async fn price_history<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
) -> Result<History<KwhPrice>, sqlx::Error> {
    let rows: Vec<PriceRow> = sqlx::query_as(EVERY_PRICE).fetch_all(executor).await?;
    history_of(rows.into_iter().map(price_of).collect(), "price of the kWh")
}

impl KwhPriceReading for SqliteWriteUnit {
    type Error = sqlx::Error;

    async fn kwh_price_history(&self) -> Result<History<KwhPrice>, sqlx::Error> {
        price_history(self.pool()).await
    }
}

/// The price read at each call, outside any unit.
impl KwhPriceReading for SqliteReadUnit {
    type Error = sqlx::Error;

    async fn kwh_price_history(&self) -> Result<History<KwhPrice>, sqlx::Error> {
        price_history(self.pool()).await
    }
}

/// The write lock of the unit keeps the price from any other change. A correction changes the
/// amount alone: the date of a dated price never changes.
impl KwhPriceRepository for SqliteStores {
    type Error = sqlx::Error;

    async fn find_kwh_price_history_for_change(
        &mut self,
    ) -> Result<History<KwhPrice>, sqlx::Error> {
        price_history(self.connection()).await
    }

    /// A date the price has a value from is answered by the unique constraint as a value, the
    /// statement doing nothing (`ON CONFLICT (date) DO NOTHING`), so the unit goes on.
    async fn add_kwh_price(
        &mut self,
        price: &Dated<KwhPrice>,
    ) -> Result<DatedValueAddition, sqlx::Error> {
        let RatioWireForm {
            numerator,
            denominator,
        } = RatioWireForm::of(price.value().amount().euros());
        let done = sqlx::query(
            "INSERT INTO kwh_price (id, date, amount_numerator, amount_denominator) \
             VALUES (?, ?, ?, ?) ON CONFLICT (date) DO NOTHING",
        )
        .bind(price.id().to_string())
        .bind(price.date().to_string())
        .bind(numerator)
        .bind(denominator)
        .execute(self.connection())
        .await?;
        Ok(addition(done.rows_affected()))
    }

    async fn replace_kwh_price(&mut self, price: &Dated<KwhPrice>) -> Result<bool, sqlx::Error> {
        let RatioWireForm {
            numerator,
            denominator,
        } = RatioWireForm::of(price.value().amount().euros());
        let done = sqlx::query(
            "UPDATE kwh_price SET amount_numerator = ?, amount_denominator = ? WHERE id = ?",
        )
        .bind(numerator)
        .bind(denominator)
        .bind(price.id().to_string())
        .execute(self.connection())
        .await?;
        Ok(done.rows_affected() == 1)
    }

    async fn remove_kwh_price(&mut self, id: KwhPriceId) -> Result<bool, sqlx::Error> {
        let done = sqlx::query("DELETE FROM kwh_price WHERE id = ?")
            .bind(id.to_string())
            .execute(self.connection())
            .await?;
        Ok(done.rows_affected() == 1)
    }
}
