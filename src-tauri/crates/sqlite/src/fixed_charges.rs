//! The fixed charges of Profitability on SQLite, in the tables `fixed_charge` and
//! `fixed_charge_amount` (migration 0021), read back through the domain: a charge is read with its
//! amounts, and a row the domain refuses, a charge without an amount among them, is a corrupted one,
//! whose read fails rather than give a value half read. A unit holds the lock of writing from its
//! first statement (`BEGIN IMMEDIATE`), so a read for a change is a plain read.

use std::collections::HashMap;

use comptoir_kernel::{Amount, CalendarDay, RatioWireForm};
use comptoir_profitability::{
    ChargePeriod, FixedCharge, FixedChargeAddition, FixedChargeAmount, FixedChargeAmountAddition,
    FixedChargeAmountDescription, FixedChargeAmountId, FixedChargeDescription, FixedChargeId,
    FixedChargeReading, FixedChargeRenaming, FixedChargeRepository,
};
use sqlx::{Executor, Sqlite, SqliteConnection};

use crate::rows::{column_id_of, corrupted, id_of};
use crate::{SqliteReadUnit, SqliteStores, SqliteWriteUnit};

/// The columns of a charge: its identifier and its name.
type ChargeRow = (String, String);

/// The columns of an amount: its identifier, its charge, its date, the two of its amount and its
/// period.
type AmountRow = (String, String, String, String, String, String);

/// The statement that reads amounts, its columns in the order of `AmountRow`, followed by what it
/// is given: a literal, so that sqlx takes it as a statement written in the code.
macro_rules! select_amounts {
    ($rest:literal) => {
        concat!(
            "SELECT id, charge_id, date, amount_numerator, amount_denominator, period ",
            "FROM fixed_charge_amount ",
            $rest
        )
    };
}

/// The period a row keeps, as the change journal and the wire write it.
fn period_of(name: &str) -> Option<ChargePeriod> {
    [ChargePeriod::Month, ChargePeriod::Year]
        .into_iter()
        .find(|period| period.name() == name)
}

/// An amount a row holds, with the identifier of its charge, as the domain defines it.
fn amount_of(row: AmountRow) -> Result<(FixedChargeId, FixedChargeAmountDescription), sqlx::Error> {
    let (id, charge_id, date, numerator, denominator, period) = row;
    // The identifiers first: a failure that names the amount names an identifier the domain
    // takes, never the text of a row kept past the checks.
    let id: FixedChargeAmountId = id_of("fixed_charge_amount", &id)?.into();
    let charge_id = column_id_of("fixed_charge_amount", "charge_id", &charge_id)?.into();
    let said = |why: &str| corrupted("amount of a fixed charge", &id.to_string(), why);
    let date = CalendarDay::parse(&date).map_err(|_| said("its date is no calendar day"))?;
    let euros = RatioWireForm {
        numerator,
        denominator,
    }
    .read()
    .map_err(|refusal| said(&format!("its amount: {}", refusal.message)))?;
    let period = period_of(&period).ok_or_else(|| said("its period is neither month nor year"))?;
    let description = FixedChargeAmountDescription {
        id,
        date,
        amount: Amount::of_euros(euros),
        period,
    };
    Ok((charge_id, description))
}

/// The charge a row holds with its amounts, through the domain: a charge without an amount is
/// refused by it, so its read fails.
fn charge_of(
    (id, name): ChargeRow,
    amounts: Vec<FixedChargeAmountDescription>,
) -> Result<FixedCharge, sqlx::Error> {
    let id: FixedChargeId = id_of("fixed_charge", &id)?.into();
    let description = FixedChargeDescription { id, name, amounts };
    FixedCharge::define(description)
        .map_err(|refusal| corrupted("fixed charge", &id.to_string(), &refusal.message))
}

/// Every charge with its amounts, in two statements whatever their number.
async fn every_charge(connection: &mut SqliteConnection) -> Result<Vec<FixedCharge>, sqlx::Error> {
    let charges: Vec<ChargeRow> = sqlx::query_as("SELECT id, name FROM fixed_charge")
        .fetch_all(&mut *connection)
        .await?;
    let rows: Vec<AmountRow> = sqlx::query_as(select_amounts!(""))
        .fetch_all(&mut *connection)
        .await?;
    let mut amounts: HashMap<FixedChargeId, Vec<FixedChargeAmountDescription>> = HashMap::new();
    for row in rows {
        let (charge_id, amount) = amount_of(row)?;
        amounts.entry(charge_id).or_default().push(amount);
    }
    charges
        .into_iter()
        .map(|row| {
            let of_the_charge = id_of("fixed_charge", &row.0)
                .map(|id| amounts.remove(&FixedChargeId::from(id)).unwrap_or_default())?;
            charge_of(row, of_the_charge)
        })
        .collect()
}

/// Every charge read in one transaction, so that a unit committing between the two statements is
/// seen whole or not at all.
async fn every_charge_at_one_time<'c>(
    executor: impl sqlx::Acquire<'c, Database = Sqlite>,
) -> Result<Vec<FixedCharge>, sqlx::Error> {
    let mut reading = executor.begin().await?;
    let charges = every_charge(&mut reading).await;
    reading.rollback().await?;
    charges
}

async fn find_by_id(
    connection: &mut SqliteConnection,
    id: FixedChargeId,
) -> Result<Option<FixedCharge>, sqlx::Error> {
    let row: Option<ChargeRow> = sqlx::query_as("SELECT id, name FROM fixed_charge WHERE id = ?")
        .bind(id.to_string())
        .fetch_optional(&mut *connection)
        .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let rows: Vec<AmountRow> = sqlx::query_as(select_amounts!("WHERE charge_id = ?"))
        .bind(id.to_string())
        .fetch_all(&mut *connection)
        .await?;
    let amounts = rows
        .into_iter()
        .map(|row| amount_of(row).map(|(_, amount)| amount))
        .collect::<Result<_, _>>()?;
    charge_of(row, amounts).map(Some)
}

/// Keeps an amount unless its charge has one for its date: the unique constraint answers it as a
/// value, the statement doing nothing (`ON CONFLICT (charge_id, date) DO NOTHING`), so the unit
/// goes on. An identifier another amount has, or a charge that is not kept, is a failure.
async fn insert_amount<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
    amount: &FixedChargeAmount,
) -> Result<bool, sqlx::Error> {
    let RatioWireForm {
        numerator,
        denominator,
    } = RatioWireForm::of(amount.amount().euros());
    let done = sqlx::query(
        "INSERT INTO fixed_charge_amount \
         (id, charge_id, date, amount_numerator, amount_denominator, period) \
         VALUES (?, ?, ?, ?, ?, ?) ON CONFLICT (charge_id, date) DO NOTHING",
    )
    .bind(amount.id().to_string())
    .bind(amount.charge_id().to_string())
    .bind(amount.date().to_string())
    .bind(numerator)
    .bind(denominator)
    .bind(amount.period().name())
    .execute(executor)
    .await?;
    Ok(done.rows_affected() == 1)
}

impl FixedChargeReading for SqliteWriteUnit {
    type Error = sqlx::Error;

    async fn list_fixed_charges(&self) -> Result<Vec<FixedCharge>, sqlx::Error> {
        every_charge_at_one_time(self.pool()).await
    }
}

/// The charges read at each call, outside any unit.
impl FixedChargeReading for SqliteReadUnit {
    type Error = sqlx::Error;

    async fn list_fixed_charges(&self) -> Result<Vec<FixedCharge>, sqlx::Error> {
        every_charge_at_one_time(self.pool()).await
    }
}

/// The write lock of the unit keeps the charges and their amounts from any other change.
impl FixedChargeRepository for SqliteStores {
    type Error = sqlx::Error;

    async fn find_fixed_charge_for_change(
        &mut self,
        id: FixedChargeId,
    ) -> Result<Option<FixedCharge>, sqlx::Error> {
        find_by_id(self.connection(), id).await
    }

    async fn charge_of_amount_for_change(
        &mut self,
        id: FixedChargeAmountId,
    ) -> Result<Option<FixedChargeId>, sqlx::Error> {
        let row: Option<(String,)> =
            sqlx::query_as("SELECT charge_id FROM fixed_charge_amount WHERE id = ?")
                .bind(id.to_string())
                .fetch_optional(self.connection())
                .await?;
        row.map(|(charge,)| {
            column_id_of("fixed_charge_amount", "charge_id", &charge).map(FixedChargeId::from)
        })
        .transpose()
    }

    /// A name already used, whatever its accents and case, is answered by the unique constraint
    /// on the folded name as a value, the statement doing nothing (`ON CONFLICT (folded_name) DO
    /// NOTHING`), so the unit goes on; the amounts are kept after their charge.
    async fn add_fixed_charge(
        &mut self,
        charge: &FixedCharge,
    ) -> Result<FixedChargeAddition, sqlx::Error> {
        let done = sqlx::query(
            "INSERT INTO fixed_charge (id, name, folded_name) VALUES (?, ?, ?) \
             ON CONFLICT (folded_name) DO NOTHING",
        )
        .bind(charge.id().to_string())
        .bind(charge.name().value())
        .bind(charge.folded_name())
        .execute(self.connection())
        .await?;
        if done.rows_affected() == 0 {
            return Ok(FixedChargeAddition::NameAlreadyUsed);
        }
        for amount in charge.amounts() {
            // The domain holds one amount per day: a date held twice is a fault of the code.
            if !insert_amount(self.connection(), amount).await? {
                return Err(sqlx::Error::Protocol(format!(
                    "the fixed charge {} was given two amounts on one day",
                    charge.id()
                )));
            }
        }
        Ok(FixedChargeAddition::Added)
    }

    /// The update is guarded by the name being free, and the write lock of the unit holds it free
    /// until the unit ends, so a name used is answered as a value. The unique constraint stays the
    /// last word, as an error: it fails the unit only when the guard is at fault.
    async fn rename_fixed_charge(
        &mut self,
        charge: &FixedCharge,
    ) -> Result<FixedChargeRenaming, sqlx::Error> {
        let id = charge.id().to_string();
        let folded_name = charge.folded_name();
        let done = sqlx::query(
            "UPDATE fixed_charge SET name = ?, folded_name = ? WHERE id = ? AND NOT EXISTS \
             (SELECT 1 FROM fixed_charge AS other WHERE other.folded_name = ? AND other.id <> ?)",
        )
        .bind(charge.name().value())
        .bind(&folded_name)
        .bind(&id)
        .bind(&folded_name)
        .bind(&id)
        .execute(self.connection())
        .await?;
        if done.rows_affected() == 1 {
            return Ok(FixedChargeRenaming::Renamed);
        }
        let (exists,): (bool,) =
            sqlx::query_as("SELECT EXISTS (SELECT 1 FROM fixed_charge WHERE id = ?)")
                .bind(&id)
                .fetch_one(self.connection())
                .await?;
        Ok(if exists {
            FixedChargeRenaming::NameAlreadyUsed
        } else {
            FixedChargeRenaming::UnknownFixedCharge
        })
    }

    /// The amounts first, then the charge: the foreign key of an amount has no cascade.
    async fn remove_fixed_charge(&mut self, id: FixedChargeId) -> Result<bool, sqlx::Error> {
        sqlx::query("DELETE FROM fixed_charge_amount WHERE charge_id = ?")
            .bind(id.to_string())
            .execute(self.connection())
            .await?;
        let done = sqlx::query("DELETE FROM fixed_charge WHERE id = ?")
            .bind(id.to_string())
            .execute(self.connection())
            .await?;
        Ok(done.rows_affected() == 1)
    }

    async fn add_fixed_charge_amount(
        &mut self,
        amount: &FixedChargeAmount,
    ) -> Result<FixedChargeAmountAddition, sqlx::Error> {
        Ok(if insert_amount(self.connection(), amount).await? {
            FixedChargeAmountAddition::Added
        } else {
            FixedChargeAmountAddition::DateAlreadyHasAnAmount
        })
    }

    /// A correction changes the amount and the period alone: the charge and the date of an amount
    /// never change.
    async fn replace_fixed_charge_amount(
        &mut self,
        amount: &FixedChargeAmount,
    ) -> Result<bool, sqlx::Error> {
        let RatioWireForm {
            numerator,
            denominator,
        } = RatioWireForm::of(amount.amount().euros());
        let done = sqlx::query(
            "UPDATE fixed_charge_amount \
             SET amount_numerator = ?, amount_denominator = ?, period = ? WHERE id = ?",
        )
        .bind(numerator)
        .bind(denominator)
        .bind(amount.period().name())
        .bind(amount.id().to_string())
        .execute(self.connection())
        .await?;
        Ok(done.rows_affected() == 1)
    }

    async fn remove_fixed_charge_amount(
        &mut self,
        id: FixedChargeAmountId,
    ) -> Result<bool, sqlx::Error> {
        let done = sqlx::query("DELETE FROM fixed_charge_amount WHERE id = ?")
            .bind(id.to_string())
            .execute(self.connection())
            .await?;
        Ok(done.rows_affected() == 1)
    }
}
