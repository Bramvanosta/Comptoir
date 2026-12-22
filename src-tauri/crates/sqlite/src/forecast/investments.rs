//! The investments of the forecast, in `forecast_investment`, and its loans and aids, one list, in
//! `forecast_financing`.

use comptoir_forecast::{
    Estimate, Financing, FinancingDescription, FinancingId, FinancingKind, FinancingKindKey,
    FinancingReading, FinancingRepository, Investment, InvestmentDescription, InvestmentId,
    InvestmentReading, InvestmentRepository, NamedAddition,
};
use sqlx::SqliteConnection;

use super::{ARow, with_optional_ratio, with_ratio};
use crate::{SqliteReadUnit, SqliteStores, SqliteWriteUnit};

const INVESTMENT: &str = "investment of the forecast";
const FINANCING: &str = "loan or aid of the forecast";

/// The investments of the forecast in the order they were added, in one statement.
async fn investments_in(connection: &mut SqliteConnection) -> Result<Vec<Investment>, sqlx::Error> {
    let rows = sqlx::query("SELECT * FROM forecast_investment ORDER BY position")
        .fetch_all(&mut *connection)
        .await?;
    rows.iter()
        .map(|row| {
            let investment = ARow::of(row, INVESTMENT, "id")?;
            let years = investment
                .optional_whole("depreciation_years")?
                .map(|years| {
                    u32::try_from(years)
                        .map_err(|_| investment.corrupted("its depreciation years are no count"))
                })
                .transpose()?;
            let description = InvestmentDescription {
                id: investment.id().into(),
                forecast_id: investment.uuid("forecast_id")?.into(),
                name: investment.text("name")?,
                category: investment.text("category")?,
                estimate: Estimate {
                    low: investment.amount("low")?,
                    kept: investment.amount("kept")?,
                    high: investment.amount("high")?,
                },
                source: investment.source()?,
                note: investment.optional_text("note")?,
                depreciation_years: years,
                vat_rate: investment.ratio("vat_rate")?,
            };
            Investment::define(description)
                .map_err(|refusal| investment.corrupted(&refusal.message))
        })
        .collect()
}

async fn insert_investment(
    connection: &mut SqliteConnection,
    investment: &Investment,
    position: i64,
) -> Result<(), sqlx::Error> {
    let statement = sqlx::query(
        "INSERT INTO forecast_investment (id, forecast_id, name, folded_name, position, category, \
         low_numerator, low_denominator, kept_numerator, kept_denominator, high_numerator, \
         high_denominator, source, note, depreciation_years, vat_rate_numerator, \
         vat_rate_denominator) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(investment.id().to_string())
    .bind(investment.forecast_id().to_string())
    .bind(investment.name().value().to_string())
    .bind(investment.name().folded().to_string())
    .bind(position)
    .bind(investment.category().value().to_string());
    let estimate = investment.estimate();
    let statement = with_ratio(statement, estimate.low.euros());
    let statement = with_ratio(statement, estimate.kept.euros());
    let statement = with_ratio(statement, estimate.high.euros())
        .bind(investment.source().key())
        .bind(investment.note().map(|note| note.value().to_string()))
        .bind(investment.depreciation_years().map(i64::from));
    with_ratio(statement, investment.vat_rate())
        .execute(&mut *connection)
        .await?;
    Ok(())
}

/// The position of the row of an identifier in a table of the forecast, removed: none when no row
/// has it.
async fn deleted_at(
    connection: &mut SqliteConnection,
    [select, delete]: [&'static str; 2],
    id: String,
) -> Result<Option<i64>, sqlx::Error> {
    let position: Option<i64> = sqlx::query_scalar(select)
        .bind(&id)
        .fetch_optional(&mut *connection)
        .await?;
    if position.is_some() {
        sqlx::query(delete)
            .bind(&id)
            .execute(&mut *connection)
            .await?;
    }
    Ok(position)
}

const INVESTMENT_DELETED: [&str; 2] = [
    "SELECT position FROM forecast_investment WHERE id = ?",
    "DELETE FROM forecast_investment WHERE id = ?",
];

impl InvestmentRepository for SqliteStores {
    type Error = sqlx::Error;

    async fn find_investments_for_change(&mut self) -> Result<Vec<Investment>, sqlx::Error> {
        investments_in(self.connection()).await
    }

    async fn add_investment(
        &mut self,
        investment: &Investment,
    ) -> Result<NamedAddition, sqlx::Error> {
        let taken: Option<i64> =
            sqlx::query_scalar("SELECT 1 FROM forecast_investment WHERE folded_name = ?")
                .bind(investment.name().folded())
                .fetch_optional(self.connection())
                .await?;
        if taken.is_some() {
            return Ok(NamedAddition::NameTaken);
        }
        let position: i64 =
            sqlx::query_scalar("SELECT coalesce(max(position), 0) + 1 FROM forecast_investment")
                .fetch_one(self.connection())
                .await?;
        insert_investment(self.connection(), investment, position).await?;
        Ok(NamedAddition::Added)
    }

    async fn replace_investment(&mut self, investment: &Investment) -> Result<bool, sqlx::Error> {
        let id = investment.id().to_string();
        let Some(position) = deleted_at(self.connection(), INVESTMENT_DELETED, id).await? else {
            return Ok(false);
        };
        insert_investment(self.connection(), investment, position).await?;
        Ok(true)
    }

    async fn remove_investment(&mut self, id: InvestmentId) -> Result<bool, sqlx::Error> {
        let deleted = deleted_at(self.connection(), INVESTMENT_DELETED, id.to_string()).await?;
        Ok(deleted.is_some())
    }
}

impl InvestmentReading for SqliteWriteUnit {
    type Error = sqlx::Error;

    async fn list_investments(&self) -> Result<Vec<Investment>, sqlx::Error> {
        SqliteReadUnit::new(self.pool().clone())
            .list_investments()
            .await
    }
}

impl InvestmentReading for SqliteReadUnit {
    type Error = sqlx::Error;

    async fn list_investments(&self) -> Result<Vec<Investment>, sqlx::Error> {
        self.read(async |stores| investments_in(stores.connection()).await)
            .await
    }
}

/// The loans and the aids of the forecast in the order they were added, in one statement.
async fn financing_in(connection: &mut SqliteConnection) -> Result<Vec<Financing>, sqlx::Error> {
    let rows = sqlx::query("SELECT * FROM forecast_financing ORDER BY position")
        .fetch_all(&mut *connection)
        .await?;
    rows.iter()
        .map(|row| {
            let financing = ARow::of(row, FINANCING, "id")?;
            let key = financing.text("kind")?;
            let kind = match FinancingKindKey::of_key(&key) {
                Some(FinancingKindKey::Loan) => FinancingKind::Loan {
                    amount: financing.amount("amount")?,
                    yearly_rate: financing.ratio("yearly_rate")?,
                    months: financing.count("months")?,
                    deferral: financing.count("deferral")?,
                },
                Some(FinancingKindKey::Aid) => FinancingKind::Aid {
                    amount: financing.amount("amount")?,
                    month: financing.month("month")?,
                },
                None => return Err(financing.corrupted("its kind is not one of the domain")),
            };
            let description = FinancingDescription {
                id: financing.id().into(),
                forecast_id: financing.uuid("forecast_id")?.into(),
                name: financing.text("name")?,
                kind,
                source: financing.source()?,
                note: financing.optional_text("note")?,
            };
            Financing::define(description).map_err(|refusal| financing.corrupted(&refusal.message))
        })
        .collect()
}

async fn insert_financing(
    connection: &mut SqliteConnection,
    financing: &Financing,
    position: i64,
) -> Result<(), sqlx::Error> {
    let (key, amount, yearly_rate, months, deferral, month) = match financing.kind() {
        FinancingKind::Loan {
            amount,
            yearly_rate,
            months,
            deferral,
        } => (
            FinancingKindKey::Loan,
            amount,
            Some(yearly_rate),
            Some(i64::from(*months)),
            Some(i64::from(*deferral)),
            None,
        ),
        FinancingKind::Aid { amount, month } => (
            FinancingKindKey::Aid,
            amount,
            None,
            None,
            None,
            Some(month.to_string()),
        ),
    };
    let statement = sqlx::query(
        "INSERT INTO forecast_financing (id, forecast_id, name, folded_name, position, kind, \
         source, note, amount_numerator, amount_denominator, yearly_rate_numerator, \
         yearly_rate_denominator, months, deferral, month) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(financing.id().to_string())
    .bind(financing.forecast_id().to_string())
    .bind(financing.name().value().to_string())
    .bind(financing.name().folded().to_string())
    .bind(position)
    .bind(key.key())
    .bind(financing.source().key())
    .bind(financing.note().map(|note| note.value().to_string()));
    let statement = with_ratio(statement, amount.euros());
    with_optional_ratio(statement, yearly_rate)
        .bind(months)
        .bind(deferral)
        .bind(month)
        .execute(&mut *connection)
        .await?;
    Ok(())
}

const FINANCING_DELETED: [&str; 2] = [
    "SELECT position FROM forecast_financing WHERE id = ?",
    "DELETE FROM forecast_financing WHERE id = ?",
];

impl FinancingRepository for SqliteStores {
    type Error = sqlx::Error;

    async fn find_financing_for_change(&mut self) -> Result<Vec<Financing>, sqlx::Error> {
        financing_in(self.connection()).await
    }

    async fn add_financing(&mut self, financing: &Financing) -> Result<NamedAddition, sqlx::Error> {
        let taken: Option<i64> =
            sqlx::query_scalar("SELECT 1 FROM forecast_financing WHERE folded_name = ?")
                .bind(financing.name().folded())
                .fetch_optional(self.connection())
                .await?;
        if taken.is_some() {
            return Ok(NamedAddition::NameTaken);
        }
        let position: i64 =
            sqlx::query_scalar("SELECT coalesce(max(position), 0) + 1 FROM forecast_financing")
                .fetch_one(self.connection())
                .await?;
        insert_financing(self.connection(), financing, position).await?;
        Ok(NamedAddition::Added)
    }

    async fn replace_financing(&mut self, financing: &Financing) -> Result<bool, sqlx::Error> {
        let id = financing.id().to_string();
        let Some(position) = deleted_at(self.connection(), FINANCING_DELETED, id).await? else {
            return Ok(false);
        };
        insert_financing(self.connection(), financing, position).await?;
        Ok(true)
    }

    async fn remove_financing(&mut self, id: FinancingId) -> Result<bool, sqlx::Error> {
        let deleted = deleted_at(self.connection(), FINANCING_DELETED, id.to_string()).await?;
        Ok(deleted.is_some())
    }
}

impl FinancingReading for SqliteWriteUnit {
    type Error = sqlx::Error;

    async fn list_financing(&self) -> Result<Vec<Financing>, sqlx::Error> {
        SqliteReadUnit::new(self.pool().clone())
            .list_financing()
            .await
    }
}

impl FinancingReading for SqliteReadUnit {
    type Error = sqlx::Error;

    async fn list_financing(&self) -> Result<Vec<Financing>, sqlx::Error> {
        self.read(async |stores| financing_in(stores.connection()).await)
            .await
    }
}
