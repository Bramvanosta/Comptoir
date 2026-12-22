//! The scenarios of the forecast, in `forecast_scenario`, with their changes, in
//! `forecast_scenario_change`, and the months a change sets, in `forecast_scenario_change_month`.

use comptoir_forecast::{
    ChangeOfAScenario, NamedAddition, OfTheMonths, SaleValue, Scenario, ScenarioChange,
    ScenarioDescription, ScenarioId, ScenarioReading, ScenarioRepository,
};
use comptoir_kernel::{Amount, Ratio};
use sqlx::SqliteConnection;
use uuid::Uuid;

use super::{ARow, ByObject, all_months_of, place, with_optional_ratio, with_ratio};
use crate::{SqliteReadUnit, SqliteStores, SqliteWriteUnit};

const OBJECT: &str = "scenario of the forecast";

/// The scenarios of the forecast in the order they were created, in three statements whatever
/// their number.
async fn scenarios_in(connection: &mut SqliteConnection) -> Result<Vec<Scenario>, sqlx::Error> {
    let scenarios = sqlx::query("SELECT * FROM forecast_scenario ORDER BY position")
        .fetch_all(&mut *connection)
        .await?;
    let changes =
        sqlx::query("SELECT * FROM forecast_scenario_change ORDER BY scenario_id, position")
            .fetch_all(&mut *connection)
            .await?;
    let months = sqlx::query("SELECT * FROM forecast_scenario_change_month ORDER BY id, place")
        .fetch_all(&mut *connection)
        .await?;
    let mut changes = ByObject::of(changes, "scenario_id")?;
    let mut months = ByObject::of(months, "id")?;
    scenarios
        .iter()
        .map(|row| {
            let scenario = ARow::of(row, OBJECT, "id")?;
            let changes = changes.take(scenario.id());
            let changes = (changes.iter())
                .map(|row| {
                    let change = scenario.on(row);
                    let id = change.uuid("id")?;
                    let set = months.take(id);
                    Ok(ChangeOfAScenario {
                        id: id.into(),
                        change: change_of(&change, || all_months_of(&change, &set, "value"))?,
                    })
                })
                .collect::<Result<Vec<_>, sqlx::Error>>()?;
            let description = ScenarioDescription {
                id: scenario.id().into(),
                forecast_id: scenario.uuid("forecast_id")?.into(),
                name: scenario.text("name")?,
                changes,
            };
            Scenario::define(description).map_err(|refusal| scenario.corrupted(&refusal.message))
        })
        .collect()
}

fn change_of(
    change: &ARow<'_>,
    months: impl Fn() -> Result<OfTheMonths, sqlx::Error>,
) -> Result<ScenarioChange, sqlx::Error> {
    let target = || change.uuid("target_id");
    let value = || change.ratio("value");
    let amount = || change.amount("value");
    Ok(match change.text("kind")?.as_str() {
        "every_sale" => ScenarioChange::EverySale {
            percentage: value()?,
        },
        "sale" => ScenarioChange::OfASale {
            sale: target()?.into(),
            value: sale_value_of(change, months)?,
        },
        "charge_kept" => ScenarioChange::ChargeKept {
            charge: target()?.into(),
            kept: amount()?,
        },
        "investment_kept" => ScenarioChange::InvestmentKept {
            investment: target()?.into(),
            kept: amount()?,
        },
        "loan_amount" => ScenarioChange::LoanAmount {
            loan: target()?.into(),
            amount: amount()?,
        },
        "net_pay_aimed_for" => ScenarioChange::NetPayAimedFor { pay: amount()? },
        _ => return Err(change.corrupted("a change of it is not one of the domain")),
    })
}

fn sale_value_of(
    change: &ARow<'_>,
    months: impl Fn() -> Result<OfTheMonths, sqlx::Error>,
) -> Result<SaleValue, sqlx::Error> {
    let value = || change.ratio("value");
    let line = || change.uuid("line_id");
    let key = change.optional_text("sale_value")?.unwrap_or_default();
    Ok(match key.as_str() {
        "visitors_in_winter" => SaleValue::VisitorsInWinter(value()?),
        "visitors_in_summer" => SaleValue::VisitorsInSummer(value()?),
        "basket_line" => SaleValue::BasketLine {
            line: line()?.into(),
            quantity: value()?,
        },
        "market_pieces" => SaleValue::MarketPieces {
            line: line()?.into(),
            pieces: value()?,
        },
        "markets" => SaleValue::Markets(Box::new(months()?)),
        "people_in_winter" => SaleValue::PeopleInWinter(value()?),
        "people_in_summer" => SaleValue::PeopleInSummer(value()?),
        "dates" => SaleValue::Dates(Box::new(months()?)),
        "amount" => SaleValue::Amount(Amount::of_euros(value()?)),
        _ => return Err(change.corrupted("a value a change of it sets is not one of the domain")),
    })
}

/// The columns of a change: its kind, what it targets, the value of a sale it sets and its line,
/// and its value, or the months it sets.
struct ChangeColumns<'c> {
    kind: &'static str,
    target: Option<String>,
    sale_value: Option<&'static str>,
    line: Option<Uuid>,
    value: Option<&'c Ratio>,
    months: Option<&'c OfTheMonths>,
}

fn columns_of(change: &ScenarioChange) -> ChangeColumns<'_> {
    let of = |kind, target: Option<Uuid>, value| ChangeColumns {
        kind,
        target: target.map(|id| id.to_string()),
        sale_value: None,
        line: None,
        value: Some(value),
        months: None,
    };
    match change {
        ScenarioChange::EverySale { percentage } => of("every_sale", None, percentage),
        ScenarioChange::OfASale { sale, value } => {
            let (key, line, set, months) = match value {
                SaleValue::VisitorsInWinter(set) => ("visitors_in_winter", None, Some(set), None),
                SaleValue::VisitorsInSummer(set) => ("visitors_in_summer", None, Some(set), None),
                SaleValue::BasketLine { line, quantity } => {
                    ("basket_line", Some(Uuid::from(*line)), Some(quantity), None)
                }
                SaleValue::MarketPieces { line, pieces } => {
                    ("market_pieces", Some(Uuid::from(*line)), Some(pieces), None)
                }
                SaleValue::Markets(set) => ("markets", None, None, Some(&**set)),
                SaleValue::PeopleInWinter(set) => ("people_in_winter", None, Some(set), None),
                SaleValue::PeopleInSummer(set) => ("people_in_summer", None, Some(set), None),
                SaleValue::Dates(set) => ("dates", None, None, Some(&**set)),
                SaleValue::Amount(set) => ("amount", None, Some(set.euros()), None),
            };
            ChangeColumns {
                kind: "sale",
                target: Some(sale.to_string()),
                sale_value: Some(key),
                line,
                value: set,
                months,
            }
        }
        ScenarioChange::ChargeKept { charge, kept } => {
            of("charge_kept", Some((*charge).into()), kept.euros())
        }
        ScenarioChange::InvestmentKept { investment, kept } => {
            of("investment_kept", Some((*investment).into()), kept.euros())
        }
        ScenarioChange::LoanAmount { loan, amount } => {
            of("loan_amount", Some((*loan).into()), amount.euros())
        }
        ScenarioChange::NetPayAimedFor { pay } => of("net_pay_aimed_for", None, pay.euros()),
    }
}

/// Writes a scenario at a position, with its changes in their order.
async fn insert(
    connection: &mut SqliteConnection,
    scenario: &Scenario,
    position: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO forecast_scenario (id, forecast_id, name, folded_name, position) \
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(scenario.id().to_string())
    .bind(scenario.forecast_id().to_string())
    .bind(scenario.name().value().to_string())
    .bind(scenario.name().folded().to_string())
    .bind(position)
    .execute(&mut *connection)
    .await?;
    for (at, one) in scenario.changes().iter().enumerate() {
        let columns = columns_of(&one.change);
        let statement = sqlx::query(
            "INSERT INTO forecast_scenario_change (id, scenario_id, position, kind, target_id, \
             sale_value, line_id, value_numerator, value_denominator) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(one.id.to_string())
        .bind(scenario.id().to_string())
        .bind(place(at) + 1)
        .bind(columns.kind)
        .bind(columns.target)
        .bind(columns.sale_value)
        .bind(columns.line.map(|line| line.to_string()));
        with_optional_ratio(statement, columns.value)
            .execute(&mut *connection)
            .await?;
        for (at, value) in columns.months.into_iter().flatten().enumerate() {
            let written = sqlx::query(
                "INSERT INTO forecast_scenario_change_month (id, place, value_numerator, \
                 value_denominator) VALUES (?, ?, ?, ?)",
            )
            .bind(one.id.to_string())
            .bind(place(at));
            with_ratio(written, value).execute(&mut *connection).await?;
        }
    }
    Ok(())
}

/// Removes a scenario and its changes: its position, none when no scenario has the identifier.
async fn delete(
    connection: &mut SqliteConnection,
    id: ScenarioId,
) -> Result<Option<i64>, sqlx::Error> {
    let position: Option<i64> =
        sqlx::query_scalar("SELECT position FROM forecast_scenario WHERE id = ?")
            .bind(id.to_string())
            .fetch_optional(&mut *connection)
            .await?;
    if position.is_none() {
        return Ok(None);
    }
    for statement in [
        "DELETE FROM forecast_scenario_change_month WHERE id IN \
         (SELECT id FROM forecast_scenario_change WHERE scenario_id = ?)",
        "DELETE FROM forecast_scenario_change WHERE scenario_id = ?",
        "DELETE FROM forecast_scenario WHERE id = ?",
    ] {
        sqlx::query(statement)
            .bind(id.to_string())
            .execute(&mut *connection)
            .await?;
    }
    Ok(position)
}

impl ScenarioRepository for SqliteStores {
    type Error = sqlx::Error;

    async fn find_scenarios_for_change(&mut self) -> Result<Vec<Scenario>, sqlx::Error> {
        scenarios_in(self.connection()).await
    }

    async fn add_scenario(&mut self, scenario: &Scenario) -> Result<NamedAddition, sqlx::Error> {
        let taken: Option<i64> =
            sqlx::query_scalar("SELECT 1 FROM forecast_scenario WHERE folded_name = ?")
                .bind(scenario.name().folded())
                .fetch_optional(self.connection())
                .await?;
        if taken.is_some() {
            return Ok(NamedAddition::NameTaken);
        }
        let position: i64 =
            sqlx::query_scalar("SELECT coalesce(max(position), 0) + 1 FROM forecast_scenario")
                .fetch_one(self.connection())
                .await?;
        insert(self.connection(), scenario, position).await?;
        Ok(NamedAddition::Added)
    }

    async fn replace_scenario(&mut self, scenario: &Scenario) -> Result<bool, sqlx::Error> {
        let Some(position) = delete(self.connection(), scenario.id()).await? else {
            return Ok(false);
        };
        insert(self.connection(), scenario, position).await?;
        Ok(true)
    }

    async fn remove_scenario(&mut self, id: ScenarioId) -> Result<bool, sqlx::Error> {
        Ok(delete(self.connection(), id).await?.is_some())
    }
}

impl ScenarioReading for SqliteWriteUnit {
    type Error = sqlx::Error;

    /// One read transaction, so one snapshot: the scenarios, then their changes.
    async fn list_scenarios(&self) -> Result<Vec<Scenario>, sqlx::Error> {
        SqliteReadUnit::new(self.pool().clone())
            .list_scenarios()
            .await
    }
}

impl ScenarioReading for SqliteReadUnit {
    type Error = sqlx::Error;

    async fn list_scenarios(&self) -> Result<Vec<Scenario>, sqlx::Error> {
        self.read(async |stores| scenarios_in(stores.connection()).await)
            .await
    }
}
