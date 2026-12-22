//! The charges of the forecast, in `forecast_charge`, with their dated changes and the sales a share
//! is taken on, in `forecast_charge_change` and `forecast_charge_sale`; and its staff, in
//! `forecast_staff_member`, with their hours, in `forecast_staff_month`.

use comptoir_forecast::{
    Charge, ChargeDescription, ChargeId, ChargeKind, ChargeKindKey, ChargeReading,
    ChargeRepository, DatedChange, Estimate, NamedAddition, SharedSales, StaffMember,
    StaffMemberDescription, StaffMemberId, StaffReading, StaffRepository,
};
use comptoir_kernel::Amount;
use sqlx::SqliteConnection;
use sqlx::sqlite::SqliteRow;

use super::{ARow, ByObject, all_months_of, place, with_optional_ratio, with_ratio};
use crate::{SqliteReadUnit, SqliteStores, SqliteWriteUnit};

const CHARGE: &str = "charge of the forecast";
const STAFF_MEMBER: &str = "person of the staff of the forecast";

/// The charges of the forecast in the order they were added, in three statements whatever their
/// number.
async fn charges_in(connection: &mut SqliteConnection) -> Result<Vec<Charge>, sqlx::Error> {
    let charges = sqlx::query("SELECT * FROM forecast_charge ORDER BY position")
        .fetch_all(&mut *connection)
        .await?;
    let changes =
        sqlx::query("SELECT * FROM forecast_charge_change ORDER BY charge_id, from_month")
            .fetch_all(&mut *connection)
            .await?;
    let sales = sqlx::query("SELECT * FROM forecast_charge_sale ORDER BY id, position")
        .fetch_all(&mut *connection)
        .await?;
    let mut changes = ByObject::of(changes, "charge_id")?;
    let mut sales = ByObject::of(sales, "id")?;
    charges
        .iter()
        .map(|row| {
            let charge = ARow::of(row, CHARGE, "id")?;
            let held = (changes.take(charge.id()), sales.take(charge.id()));
            charge_of(&charge, &held)
        })
        .collect()
}

fn estimate_of(charge: &ARow<'_>) -> Result<Estimate, sqlx::Error> {
    Ok(Estimate {
        low: charge.amount("low")?,
        kept: charge.amount("kept")?,
        high: charge.amount("high")?,
    })
}

fn charge_of(
    charge: &ARow<'_>,
    (changes, sales): &(Vec<SqliteRow>, Vec<SqliteRow>),
) -> Result<Charge, sqlx::Error> {
    let key = charge.text("kind")?;
    let kind = ChargeKindKey::of_key(&key)
        .ok_or_else(|| charge.corrupted("its kind is not one of the domain"))?;
    let kind = match kind {
        ChargeKindKey::EachMonth => ChargeKind::EachMonth {
            estimate: estimate_of(charge)?,
            changes: (changes.iter())
                .map(|row| {
                    let change = charge.on(row);
                    Ok(DatedChange {
                        id: change.uuid("id")?.into(),
                        from: change.month("from_month")?,
                        amount: change.amount("amount")?,
                    })
                })
                .collect::<Result<_, sqlx::Error>>()?,
        },
        ChargeKindKey::EachYear => ChargeKind::EachYear {
            estimate: estimate_of(charge)?,
            month: charge.count("month")?,
            is_a_tax: charge.boolean("is_a_tax")?,
        },
        ChargeKindKey::ShareOfSales => ChargeKind::ShareOfSales {
            rate: charge.ratio("rate")?,
            sales: if charge.boolean("every_sale")? {
                SharedSales::Every
            } else {
                SharedSales::Named(
                    (sales.iter())
                        .map(|row| charge.on(row).uuid("sale_id").map(Into::into))
                        .collect::<Result<_, sqlx::Error>>()?,
                )
            },
        },
        ChargeKindKey::Start => ChargeKind::Start {
            amount: charge.amount("amount")?,
            is_a_charge: charge.boolean("is_a_charge")?,
        },
    };
    let description = ChargeDescription {
        id: charge.id().into(),
        forecast_id: charge.uuid("forecast_id")?.into(),
        name: charge.text("name")?,
        kind,
        source: charge.source()?,
        note: charge.optional_text("note")?,
        vat_rate: charge.ratio("vat_rate")?,
    };
    Charge::define(description).map_err(|refusal| charge.corrupted(&refusal.message))
}

/// Writes a charge at a position, with its dated changes and the sales its share names.
async fn insert_charge(
    connection: &mut SqliteConnection,
    charge: &Charge,
    position: i64,
) -> Result<(), sqlx::Error> {
    let estimate = charge.estimate();
    let (month, is_a_tax, rate, every_sale, amount, is_a_charge) = match charge.kind() {
        ChargeKind::EachYear {
            month, is_a_tax, ..
        } => (
            Some(i64::from(*month)),
            Some(*is_a_tax),
            None,
            None,
            None,
            None,
        ),
        ChargeKind::ShareOfSales { rate, sales } => (
            None,
            None,
            Some(rate),
            Some(matches!(sales, SharedSales::Every)),
            None,
            None,
        ),
        ChargeKind::Start {
            amount,
            is_a_charge,
        } => (None, None, None, None, Some(amount), Some(*is_a_charge)),
        ChargeKind::EachMonth { .. } => (None, None, None, None, None, None),
    };
    let statement = sqlx::query(
        "INSERT INTO forecast_charge (id, forecast_id, name, folded_name, position, kind, source, \
         note, vat_rate_numerator, vat_rate_denominator, low_numerator, low_denominator, \
         kept_numerator, kept_denominator, high_numerator, high_denominator, month, is_a_tax, \
         rate_numerator, rate_denominator, every_sale, amount_numerator, amount_denominator, \
         is_a_charge) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(charge.id().to_string())
    .bind(charge.forecast_id().to_string())
    .bind(charge.name().value().to_string())
    .bind(charge.name().folded().to_string())
    .bind(position)
    .bind(charge.kind().key().key())
    .bind(charge.source().key())
    .bind(charge.note().map(|note| note.value().to_string()));
    let statement = with_ratio(statement, charge.vat_rate());
    let statement = with_optional_ratio(statement, estimate.map(|e| e.low.euros()));
    let statement = with_optional_ratio(statement, estimate.map(|e| e.kept.euros()));
    let statement = with_optional_ratio(statement, estimate.map(|e| e.high.euros()))
        .bind(month)
        .bind(is_a_tax);
    let statement = with_optional_ratio(statement, rate).bind(every_sale);
    with_optional_ratio(statement, amount.map(Amount::euros))
        .bind(is_a_charge)
        .execute(&mut *connection)
        .await?;
    for change in charge.changes() {
        let written = sqlx::query(
            "INSERT INTO forecast_charge_change (id, charge_id, from_month, amount_numerator, \
             amount_denominator) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(change.id.to_string())
        .bind(charge.id().to_string())
        .bind(change.from.to_string());
        with_ratio(written, change.amount.euros())
            .execute(&mut *connection)
            .await?;
    }
    if let ChargeKind::ShareOfSales {
        sales: SharedSales::Named(sales),
        ..
    } = charge.kind()
    {
        for (at, sale) in sales.iter().enumerate() {
            sqlx::query(
                "INSERT INTO forecast_charge_sale (id, position, sale_id) VALUES (?, ?, ?)",
            )
            .bind(charge.id().to_string())
            .bind(place(at) + 1)
            .bind(sale.to_string())
            .execute(&mut *connection)
            .await?;
        }
    }
    Ok(())
}

/// Removes a charge and its lists: its position, none when no charge has the identifier.
async fn delete_charge(
    connection: &mut SqliteConnection,
    id: ChargeId,
) -> Result<Option<i64>, sqlx::Error> {
    let position: Option<i64> =
        sqlx::query_scalar("SELECT position FROM forecast_charge WHERE id = ?")
            .bind(id.to_string())
            .fetch_optional(&mut *connection)
            .await?;
    if position.is_none() {
        return Ok(None);
    }
    for statement in [
        "DELETE FROM forecast_charge_change WHERE charge_id = ?",
        "DELETE FROM forecast_charge_sale WHERE id = ?",
        "DELETE FROM forecast_charge WHERE id = ?",
    ] {
        sqlx::query(statement)
            .bind(id.to_string())
            .execute(&mut *connection)
            .await?;
    }
    Ok(position)
}

impl ChargeRepository for SqliteStores {
    type Error = sqlx::Error;

    async fn find_charges_for_change(&mut self) -> Result<Vec<Charge>, sqlx::Error> {
        charges_in(self.connection()).await
    }

    async fn add_charge(&mut self, charge: &Charge) -> Result<NamedAddition, sqlx::Error> {
        let taken: Option<i64> =
            sqlx::query_scalar("SELECT 1 FROM forecast_charge WHERE folded_name = ?")
                .bind(charge.name().folded())
                .fetch_optional(self.connection())
                .await?;
        if taken.is_some() {
            return Ok(NamedAddition::NameTaken);
        }
        let position: i64 =
            sqlx::query_scalar("SELECT coalesce(max(position), 0) + 1 FROM forecast_charge")
                .fetch_one(self.connection())
                .await?;
        insert_charge(self.connection(), charge, position).await?;
        Ok(NamedAddition::Added)
    }

    async fn replace_charge(&mut self, charge: &Charge) -> Result<bool, sqlx::Error> {
        let Some(position) = delete_charge(self.connection(), charge.id()).await? else {
            return Ok(false);
        };
        insert_charge(self.connection(), charge, position).await?;
        Ok(true)
    }

    async fn remove_charge(&mut self, id: ChargeId) -> Result<bool, sqlx::Error> {
        Ok(delete_charge(self.connection(), id).await?.is_some())
    }
}

impl ChargeReading for SqliteWriteUnit {
    type Error = sqlx::Error;

    /// One read transaction, so one snapshot: the charges, then their lists.
    async fn list_charges(&self) -> Result<Vec<Charge>, sqlx::Error> {
        SqliteReadUnit::new(self.pool().clone())
            .list_charges()
            .await
    }
}

impl ChargeReading for SqliteReadUnit {
    type Error = sqlx::Error;

    async fn list_charges(&self) -> Result<Vec<Charge>, sqlx::Error> {
        self.read(async |stores| charges_in(stores.connection()).await)
            .await
    }
}

/// The staff of the forecast in the order they were added, in two statements whatever their
/// number.
async fn staff_in(connection: &mut SqliteConnection) -> Result<Vec<StaffMember>, sqlx::Error> {
    let staff = sqlx::query("SELECT * FROM forecast_staff_member ORDER BY position")
        .fetch_all(&mut *connection)
        .await?;
    let months = sqlx::query("SELECT * FROM forecast_staff_month ORDER BY id, place")
        .fetch_all(&mut *connection)
        .await?;
    let mut months = ByObject::of(months, "id")?;
    staff
        .iter()
        .map(|row| {
            let member = ARow::of(row, STAFF_MEMBER, "id")?;
            let hours = months.take(member.id());
            let description = StaffMemberDescription {
                id: member.id().into(),
                forecast_id: member.uuid("forecast_id")?.into(),
                name: member.text("name")?,
                description: member.optional_text("description")?,
                hourly_cost: member.amount("hourly_cost")?,
                hours: all_months_of(&member, &hours, "hours")?,
                source: member.source()?,
                note: member.optional_text("note")?,
            };
            StaffMember::define(description).map_err(|refusal| member.corrupted(&refusal.message))
        })
        .collect()
}

/// Writes a person of the staff at a position, with the hours of each month.
async fn insert_staff_member(
    connection: &mut SqliteConnection,
    member: &StaffMember,
    position: i64,
) -> Result<(), sqlx::Error> {
    let described = member.description();
    let statement = sqlx::query(
        "INSERT INTO forecast_staff_member (id, forecast_id, name, folded_name, position, \
         description, hourly_cost_numerator, hourly_cost_denominator, source, note) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(member.id().to_string())
    .bind(member.forecast_id().to_string())
    .bind(member.name().value().to_string())
    .bind(member.name().folded().to_string())
    .bind(position)
    .bind(described.description);
    with_ratio(statement, member.hourly_cost().euros())
        .bind(member.source().key())
        .bind(member.note().map(|note| note.value().to_string()))
        .execute(&mut *connection)
        .await?;
    for (at, hours) in member.hours().iter().enumerate() {
        let written = sqlx::query(
            "INSERT INTO forecast_staff_month (id, place, hours_numerator, hours_denominator) \
             VALUES (?, ?, ?, ?)",
        )
        .bind(member.id().to_string())
        .bind(place(at));
        with_ratio(written, hours).execute(&mut *connection).await?;
    }
    Ok(())
}

/// Removes a person of the staff and the hours: the position, none when no person has the
/// identifier.
async fn delete_staff_member(
    connection: &mut SqliteConnection,
    id: StaffMemberId,
) -> Result<Option<i64>, sqlx::Error> {
    let position: Option<i64> =
        sqlx::query_scalar("SELECT position FROM forecast_staff_member WHERE id = ?")
            .bind(id.to_string())
            .fetch_optional(&mut *connection)
            .await?;
    if position.is_none() {
        return Ok(None);
    }
    for statement in [
        "DELETE FROM forecast_staff_month WHERE id = ?",
        "DELETE FROM forecast_staff_member WHERE id = ?",
    ] {
        sqlx::query(statement)
            .bind(id.to_string())
            .execute(&mut *connection)
            .await?;
    }
    Ok(position)
}

impl StaffRepository for SqliteStores {
    type Error = sqlx::Error;

    async fn find_staff_for_change(&mut self) -> Result<Vec<StaffMember>, sqlx::Error> {
        staff_in(self.connection()).await
    }

    async fn add_staff_member(
        &mut self,
        member: &StaffMember,
    ) -> Result<NamedAddition, sqlx::Error> {
        let taken: Option<i64> =
            sqlx::query_scalar("SELECT 1 FROM forecast_staff_member WHERE folded_name = ?")
                .bind(member.name().folded())
                .fetch_optional(self.connection())
                .await?;
        if taken.is_some() {
            return Ok(NamedAddition::NameTaken);
        }
        let position: i64 =
            sqlx::query_scalar("SELECT coalesce(max(position), 0) + 1 FROM forecast_staff_member")
                .fetch_one(self.connection())
                .await?;
        insert_staff_member(self.connection(), member, position).await?;
        Ok(NamedAddition::Added)
    }

    async fn replace_staff_member(&mut self, member: &StaffMember) -> Result<bool, sqlx::Error> {
        let Some(position) = delete_staff_member(self.connection(), member.id()).await? else {
            return Ok(false);
        };
        insert_staff_member(self.connection(), member, position).await?;
        Ok(true)
    }

    async fn remove_staff_member(&mut self, id: StaffMemberId) -> Result<bool, sqlx::Error> {
        Ok(delete_staff_member(self.connection(), id).await?.is_some())
    }
}

impl StaffReading for SqliteWriteUnit {
    type Error = sqlx::Error;

    /// One read transaction, so one snapshot: the staff, then their hours.
    async fn list_staff(&self) -> Result<Vec<StaffMember>, sqlx::Error> {
        SqliteReadUnit::new(self.pool().clone()).list_staff().await
    }
}

impl StaffReading for SqliteReadUnit {
    type Error = sqlx::Error;

    async fn list_staff(&self) -> Result<Vec<StaffMember>, sqlx::Error> {
        self.read(async |stores| staff_in(stores.connection()).await)
            .await
    }
}
