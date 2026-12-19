//! The purchase prices on SQLite, in the table `purchase_price` (migration 0006), each with the
//! invoice whose recording wrote or corrected it, its source (migration 0034).

use comptoir_kernel::{Amount, CalendarDay, RatioWireForm};
use comptoir_purchasing::{
    EveryPurchasePrice, OfferId, PurchasePrice, PurchasePriceAddition, PurchasePriceDescription,
    PurchasePriceFault, PurchasePriceId, PurchasePriceReading, PurchasePriceRepository,
};
use sqlx::{Executor, Sqlite};

use super::{corrupted, id_of};
use crate::rows::column_id_of;
use crate::{SqliteStores, SqliteWriteUnit};

/// The statement that reads prices, its columns in the order of `PriceRow`, followed by what it is
/// given: a literal, so that sqlx takes it as a statement written in the code.
macro_rules! select_prices {
    ($rest:literal) => {
        concat!(
            "SELECT id, offer_id, date, amount_numerator, amount_denominator, invoice_id ",
            "FROM purchase_price ",
            $rest
        )
    };
}

/// The columns of a price: its identifier, its offer, its date, the two of its amount and its
/// source.
pub(super) type PriceRow = (String, String, String, String, String, Option<String>);

/// The price a row holds, through the domain.
pub(super) fn price_of(row: PriceRow) -> Result<PurchasePrice, sqlx::Error> {
    let (id, offer_id, date, numerator, denominator, invoice_id) = row;
    // The identifiers first: a failure that names the price names an identifier the domain takes,
    // never the text of a row kept past the checks.
    let id: PurchasePriceId = id_of("purchase_price", &id)?.into();
    let offer_id = id_of("purchase_price", &offer_id)?.into();
    let invoice_id = invoice_id
        .map(|id| column_id_of("purchase_price", "invoice_id", &id))
        .transpose()?
        .map(Into::into);
    let said = |why: &str| corrupted("purchase price", &id.to_string(), why);
    let date = CalendarDay::parse(&date).map_err(|_| said("its date is no calendar day"))?;
    let euros = RatioWireForm {
        numerator,
        denominator,
    }
    .read()
    .map_err(|refusal| said(&format!("its amount: {}", refusal.message)))?;
    let description = PurchasePriceDescription {
        id,
        offer_id,
        date,
        amount: Amount::of_euros(euros),
        invoice_id,
    };
    PurchasePrice::define(description).map_err(|refusal| said(&refusal.message))
}

fn prices_of(rows: Vec<PriceRow>) -> Result<Vec<PurchasePrice>, sqlx::Error> {
    rows.into_iter().map(price_of).collect()
}

async fn of_offer<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
    offer_id: OfferId,
) -> Result<Vec<PurchasePrice>, sqlx::Error> {
    let rows = sqlx::query_as(select_prices!("WHERE offer_id = ?"))
        .bind(offer_id.to_string())
        .fetch_all(executor)
        .await?;
    prices_of(rows)
}

impl PurchasePriceReading for SqliteWriteUnit {
    type Error = sqlx::Error;

    async fn purchase_prices_of_offer(
        &self,
        offer_id: OfferId,
    ) -> Result<Vec<PurchasePrice>, sqlx::Error> {
        of_offer(self.pool(), offer_id).await
    }

    async fn find_purchase_price(
        &self,
        id: PurchasePriceId,
    ) -> Result<Option<PurchasePrice>, sqlx::Error> {
        let row: Option<PriceRow> = sqlx::query_as(select_prices!("WHERE id = ?"))
            .bind(id.to_string())
            .fetch_optional(self.pool())
            .await?;
        row.map(price_of).transpose()
    }
}

/// One statement whatever the number of offers and of their prices.
impl EveryPurchasePrice for SqliteWriteUnit {
    type Error = sqlx::Error;

    async fn every_purchase_price(&self) -> Result<Vec<PurchasePrice>, sqlx::Error> {
        let rows = sqlx::query_as(select_prices!(""))
            .fetch_all(self.pool())
            .await?;
        prices_of(rows)
    }
}

/// The unit has read the article of the offer for a change: its write lock keeps the prices of
/// the offer from any other change.
impl PurchasePriceRepository for SqliteStores {
    type Error = sqlx::Error;

    async fn find_purchase_price_for_change(
        &mut self,
        id: PurchasePriceId,
    ) -> Result<Option<PurchasePrice>, sqlx::Error> {
        let row: Option<PriceRow> = sqlx::query_as(select_prices!("WHERE id = ?"))
            .bind(id.to_string())
            .fetch_optional(self.connection())
            .await?;
        row.map(price_of).transpose()
    }

    async fn list_purchase_prices_of_offer(
        &mut self,
        offer_id: OfferId,
    ) -> Result<Vec<PurchasePrice>, sqlx::Error> {
        of_offer(self.connection(), offer_id).await
    }

    /// A date the offer has a price for is answered by the unique constraint as a value, the
    /// statement doing nothing (`ON CONFLICT (offer_id, date) DO NOTHING`), so the unit goes on.
    /// SQLite looks at that constraint before the primary key: a price under an identifier another
    /// has is a failure only when its date is free.
    async fn add_purchase_price(
        &mut self,
        price: &PurchasePrice,
    ) -> Result<PurchasePriceAddition, sqlx::Error> {
        let RatioWireForm {
            numerator,
            denominator,
        } = RatioWireForm::of(price.amount().euros());
        let done = sqlx::query(
            "INSERT INTO purchase_price (id, offer_id, date, amount_numerator, amount_denominator, \
             invoice_id) VALUES (?, ?, ?, ?, ?, ?) ON CONFLICT (offer_id, date) DO NOTHING",
        )
        .bind(price.id().to_string())
        .bind(price.offer_id().to_string())
        .bind(price.date().to_string())
        .bind(numerator)
        .bind(denominator)
        .bind(price.invoice_id().map(|id| id.to_string()))
        .execute(self.connection())
        .await?;
        Ok(if done.rows_affected() == 1 {
            PurchasePriceAddition::Added
        } else {
            PurchasePriceAddition::DateAlreadyPriced
        })
    }

    /// A correction changes the amount and the source: the offer and the date of a price never
    /// change.
    async fn replace_purchase_price(&mut self, price: &PurchasePrice) -> Result<bool, sqlx::Error> {
        let RatioWireForm {
            numerator,
            denominator,
        } = RatioWireForm::of(price.amount().euros());
        let done = sqlx::query(
            "UPDATE purchase_price SET amount_numerator = ?, amount_denominator = ?, \
             invoice_id = ? WHERE id = ?",
        )
        .bind(numerator)
        .bind(denominator)
        .bind(price.invoice_id().map(|id| id.to_string()))
        .bind(price.id().to_string())
        .execute(self.connection())
        .await?;
        Ok(done.rows_affected() == 1)
    }

    async fn remove_purchase_price(&mut self, id: PurchasePriceId) -> Result<bool, sqlx::Error> {
        let done = sqlx::query("DELETE FROM purchase_price WHERE id = ?")
            .bind(id.to_string())
            .execute(self.connection())
            .await?;
        Ok(done.rows_affected() == 1)
    }

    /// A fault of the code, not of the driver: a `Decode` error, so that it is never taken for a
    /// broken connection.
    fn purchase_price_fault(&self, fault: PurchasePriceFault) -> sqlx::Error {
        sqlx::Error::Decode(Box::new(fault))
    }
}
