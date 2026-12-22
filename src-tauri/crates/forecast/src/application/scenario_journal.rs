//! How the change journal keeps a scenario of the forecast: one object `forecast-scenario`, with
//! its fields `forecastId`, `name` and `changes`, the list of its changes in the order they were
//! made, each with its identifier, so that the undo of a write brings them back under their
//! identifiers, as the dated changes of a charge are. A change is an object with its `id` and its
//! `kind`: `every_sale` with its `percentage`; `sale` with its `saleId`, the `value` it sets
//! (`visitorsInWinter`, `visitorsInSummer`, `basketLine`, `marketPieces`, `markets`,
//! `peopleInWinter`, `peopleInSummer`, `dates`, `amount`), the `lineId` of a line, `null`
//! otherwise, and what it is `set` to, a number, the list of the twelve months or an amount in
//! euros; `charge_kept` with its `chargeId`, `investment_kept` with its `investmentId` and
//! `loan_amount` with its `loanId`, each with its `amount`; and `net_pay_aimed_for` with its
//! `amount`. A number is in the exact wire form of a ratio.

use comptoir_journal::{Journaled, journaled_ratio};
use comptoir_kernel::Amount;
use serde_json::{Map, Value, json};

use super::charge_journal::{optional, text, text_of, uuid_of};
use super::sale_journal::{months_of, ratio_of};
use crate::domain::forecast::ForecastId;
use crate::domain::sale::OfTheMonths;
use crate::domain::scenario::{
    ChangeOfAScenario, SaleValue, Scenario, ScenarioChange, ScenarioDescription, ScenarioField,
    ScenarioId,
};

/// The kind of object a scenario of the forecast is in the change journal.
pub const SCENARIO_OBJECT_KIND: &str = "forecast-scenario";

pub(super) fn scenario_field_name(field: ScenarioField) -> &'static str {
    match field {
        ScenarioField::ForecastId => "forecastId",
        ScenarioField::Name => "name",
        ScenarioField::Changes => "changes",
    }
}

fn scenario_value_of(scenario: &Scenario, field: ScenarioField) -> Value {
    FlatScenario::of(scenario).value(field)
}

/// How the change journal tells the changes of the scenarios of the forecast.
pub const JOURNALED_SCENARIO: Journaled<Scenario, ScenarioField> = Journaled {
    object_kind: SCENARIO_OBJECT_KIND,
    name_of: scenario_field_name,
    value_of: scenario_value_of,
};

/// A scenario field by field, each none when it has no value: what a scenario is journaled from,
/// and what the undo of a write puts back together from the values its entries hold.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct FlatScenario {
    forecast_id: Option<ForecastId>,
    name: Option<String>,
    changes: Option<Vec<ChangeOfAScenario>>,
}

impl FlatScenario {
    pub(super) fn of(scenario: &Scenario) -> Self {
        let description = scenario.description();
        Self {
            forecast_id: Some(description.forecast_id),
            name: Some(description.name),
            changes: Some(description.changes),
        }
    }

    fn value(&self, field: ScenarioField) -> Value {
        match field {
            ScenarioField::ForecastId => text(self.forecast_id.map(|id| id.to_string())),
            ScenarioField::Name => text(self.name.clone()),
            ScenarioField::Changes => self.changes.as_ref().map_or(Value::Null, |changes| {
                Value::Array(changes.iter().map(change_value).collect())
            }),
        }
    }

    /// Sets a field to the value the journal keeps, `null` taking it away; nothing when the value
    /// is of another shape.
    pub(super) fn set(&mut self, field: ScenarioField, value: &Value) -> Option<()> {
        let is_null = value.is_null();
        match field {
            ScenarioField::ForecastId => {
                self.forecast_id = optional(is_null, || uuid_of(value).map(ForecastId::from))?;
            }
            ScenarioField::Name => self.name = optional(is_null, || text_of(value))?,
            ScenarioField::Changes => self.changes = optional(is_null, || changes_of(value))?,
        }
        Some(())
    }

    /// The description of the scenario the fields hold, under its identifier; nothing when a
    /// field a scenario needs is none.
    pub(super) fn description(self, id: ScenarioId) -> Option<ScenarioDescription> {
        Some(ScenarioDescription {
            id,
            forecast_id: self.forecast_id?,
            name: self.name?,
            changes: self.changes?,
        })
    }
}

fn amount_value(amount: &Amount) -> Value {
    journaled_ratio(Some(amount.euros()))
}

fn months_value(months: &OfTheMonths) -> Value {
    Value::Array(months.iter().map(|m| journaled_ratio(Some(m))).collect())
}

/// The key of the value of a sale a change sets, its line and what it sets it to.
fn sale_value_parts(value: &SaleValue) -> (&'static str, Option<String>, Value) {
    let number = |ratio| journaled_ratio(Some(ratio));
    match value {
        SaleValue::VisitorsInWinter(set) => ("visitorsInWinter", None, number(set)),
        SaleValue::VisitorsInSummer(set) => ("visitorsInSummer", None, number(set)),
        SaleValue::BasketLine { line, quantity } => {
            ("basketLine", Some(line.to_string()), number(quantity))
        }
        SaleValue::MarketPieces { line, pieces } => {
            ("marketPieces", Some(line.to_string()), number(pieces))
        }
        SaleValue::Markets(set) => ("markets", None, months_value(set)),
        SaleValue::PeopleInWinter(set) => ("peopleInWinter", None, number(set)),
        SaleValue::PeopleInSummer(set) => ("peopleInSummer", None, number(set)),
        SaleValue::Dates(set) => ("dates", None, months_value(set)),
        SaleValue::Amount(set) => ("amount", None, amount_value(set)),
    }
}

fn change_value(one: &ChangeOfAScenario) -> Value {
    let id = one.id.to_string();
    match &one.change {
        ScenarioChange::EverySale { percentage } => json!({
            "id": id,
            "kind": "every_sale",
            "percentage": journaled_ratio(Some(percentage)),
        }),
        ScenarioChange::OfASale { sale, value } => {
            let (key, line, set) = sale_value_parts(value);
            json!({
                "id": id,
                "kind": "sale",
                "saleId": sale.to_string(),
                "value": key,
                "lineId": line,
                "set": set,
            })
        }
        ScenarioChange::ChargeKept { charge, kept } => json!({
            "id": id,
            "kind": "charge_kept",
            "chargeId": charge.to_string(),
            "amount": amount_value(kept),
        }),
        ScenarioChange::InvestmentKept { investment, kept } => json!({
            "id": id,
            "kind": "investment_kept",
            "investmentId": investment.to_string(),
            "amount": amount_value(kept),
        }),
        ScenarioChange::LoanAmount { loan, amount } => json!({
            "id": id,
            "kind": "loan_amount",
            "loanId": loan.to_string(),
            "amount": amount_value(amount),
        }),
        ScenarioChange::NetPayAimedFor { pay } => json!({
            "id": id,
            "kind": "net_pay_aimed_for",
            "amount": amount_value(pay),
        }),
    }
}

fn changes_of(value: &Value) -> Option<Vec<ChangeOfAScenario>> {
    (value.as_array()?.iter())
        .map(|told| {
            let told = told.as_object()?;
            Some(ChangeOfAScenario {
                id: uuid_of(told.get("id")?)?.into(),
                change: change_of(told)?,
            })
        })
        .collect()
}

fn change_of(told: &Map<String, Value>) -> Option<ScenarioChange> {
    let amount = || ratio_of(told.get("amount")?).map(Amount::of_euros);
    let id_of = |name: &str| uuid_of(told.get(name)?);
    Some(match told.get("kind")?.as_str()? {
        "every_sale" => ScenarioChange::EverySale {
            percentage: ratio_of(told.get("percentage")?)?,
        },
        "sale" => ScenarioChange::OfASale {
            sale: id_of("saleId")?.into(),
            value: sale_value_of(told)?,
        },
        "charge_kept" => ScenarioChange::ChargeKept {
            charge: id_of("chargeId")?.into(),
            kept: amount()?,
        },
        "investment_kept" => ScenarioChange::InvestmentKept {
            investment: id_of("investmentId")?.into(),
            kept: amount()?,
        },
        "loan_amount" => ScenarioChange::LoanAmount {
            loan: id_of("loanId")?.into(),
            amount: amount()?,
        },
        "net_pay_aimed_for" => ScenarioChange::NetPayAimedFor { pay: amount()? },
        _ => return None,
    })
}

fn sale_value_of(told: &Map<String, Value>) -> Option<SaleValue> {
    let set = told.get("set")?;
    let line = || uuid_of(told.get("lineId")?);
    Some(match told.get("value")?.as_str()? {
        "visitorsInWinter" => SaleValue::VisitorsInWinter(ratio_of(set)?),
        "visitorsInSummer" => SaleValue::VisitorsInSummer(ratio_of(set)?),
        "basketLine" => SaleValue::BasketLine {
            line: line()?.into(),
            quantity: ratio_of(set)?,
        },
        "marketPieces" => SaleValue::MarketPieces {
            line: line()?.into(),
            pieces: ratio_of(set)?,
        },
        "markets" => SaleValue::Markets(Box::new(months_of(set)?)),
        "peopleInWinter" => SaleValue::PeopleInWinter(ratio_of(set)?),
        "peopleInSummer" => SaleValue::PeopleInSummer(ratio_of(set)?),
        "dates" => SaleValue::Dates(Box::new(months_of(set)?)),
        "amount" => SaleValue::Amount(Amount::of_euros(ratio_of(set)?)),
        _ => return None,
    })
}
