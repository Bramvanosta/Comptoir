//! How the change journal keeps an investment of the forecast: one object `forecast-investment`,
//! with its fields `forecastId`, `name`, `category`, `low`, `high`, `kept`, `source`, `note` and
//! `depreciationYears`, `null` for an investment not depreciated. An amount is in euros in the
//! exact wire form of a ratio.

use comptoir_journal::{Journaled, journaled_ratio};
use comptoir_kernel::Amount;
use serde_json::{Value, json};

use super::charge_journal::{optional, text, text_of, uuid_of};
use super::sale_journal::ratio_of;
use crate::domain::assumption::AssumptionSource;
use crate::domain::charge::Estimate;
use crate::domain::forecast::ForecastId;
use crate::domain::investment::{Investment, InvestmentDescription, InvestmentField, InvestmentId};

/// The kind of object an investment of the forecast is in the change journal.
pub const INVESTMENT_OBJECT_KIND: &str = "forecast-investment";

pub(super) fn investment_field_name(field: InvestmentField) -> &'static str {
    match field {
        InvestmentField::ForecastId => "forecastId",
        InvestmentField::Name => "name",
        InvestmentField::Category => "category",
        InvestmentField::Low => "low",
        InvestmentField::High => "high",
        InvestmentField::Kept => "kept",
        InvestmentField::Source => "source",
        InvestmentField::Note => "note",
        InvestmentField::DepreciationYears => "depreciationYears",
    }
}

fn investment_value_of(investment: &Investment, field: InvestmentField) -> Value {
    FlatInvestment::of(investment).value(field)
}

/// How the change journal tells the changes of the investments of the forecast.
pub const JOURNALED_INVESTMENT: Journaled<Investment, InvestmentField> = Journaled {
    object_kind: INVESTMENT_OBJECT_KIND,
    name_of: investment_field_name,
    value_of: investment_value_of,
};

/// An investment field by field, each none when it has no value: what an investment is journaled
/// from, and what the undo of a write puts back together from the values its entries hold.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct FlatInvestment {
    forecast_id: Option<ForecastId>,
    name: Option<String>,
    category: Option<String>,
    low: Option<Amount>,
    high: Option<Amount>,
    kept: Option<Amount>,
    source: Option<AssumptionSource>,
    note: Option<String>,
    depreciation_years: Option<u32>,
}

impl FlatInvestment {
    pub(super) fn of(investment: &Investment) -> Self {
        let description = investment.description();
        Self {
            forecast_id: Some(description.forecast_id),
            name: Some(description.name),
            category: Some(description.category),
            low: Some(description.estimate.low),
            high: Some(description.estimate.high),
            kept: Some(description.estimate.kept),
            source: Some(description.source),
            note: description.note,
            depreciation_years: description.depreciation_years,
        }
    }

    fn value(&self, field: InvestmentField) -> Value {
        let amount = |amount: &Option<Amount>| journaled_ratio(amount.as_ref().map(Amount::euros));
        match field {
            InvestmentField::ForecastId => text(self.forecast_id.map(|id| id.to_string())),
            InvestmentField::Name => text(self.name.clone()),
            InvestmentField::Category => text(self.category.clone()),
            InvestmentField::Low => amount(&self.low),
            InvestmentField::High => amount(&self.high),
            InvestmentField::Kept => amount(&self.kept),
            InvestmentField::Source => text(self.source.map(|source| source.key().to_string())),
            InvestmentField::Note => text(self.note.clone()),
            InvestmentField::DepreciationYears => self
                .depreciation_years
                .map_or(Value::Null, |years| json!(years)),
        }
    }

    /// Sets a field to the value the journal keeps, `null` taking it away; nothing when the value
    /// is of another shape.
    pub(super) fn set(&mut self, field: InvestmentField, value: &Value) -> Option<()> {
        let is_null = value.is_null();
        let amount = || ratio_of(value).map(Amount::of_euros);
        match field {
            InvestmentField::ForecastId => {
                self.forecast_id = optional(is_null, || uuid_of(value).map(ForecastId::from))?;
            }
            InvestmentField::Name => self.name = optional(is_null, || text_of(value))?,
            InvestmentField::Category => self.category = optional(is_null, || text_of(value))?,
            InvestmentField::Low => self.low = optional(is_null, amount)?,
            InvestmentField::High => self.high = optional(is_null, amount)?,
            InvestmentField::Kept => self.kept = optional(is_null, amount)?,
            InvestmentField::Source => {
                self.source = optional(is_null, || AssumptionSource::of_key(value.as_str()?))?;
            }
            InvestmentField::Note => self.note = optional(is_null, || text_of(value))?,
            InvestmentField::DepreciationYears => {
                self.depreciation_years =
                    optional(is_null, || u32::try_from(value.as_u64()?).ok())?;
            }
        }
        Some(())
    }

    /// The description of the investment the fields hold, under its identifier; nothing when a
    /// field an investment needs is none.
    pub(super) fn description(self, id: InvestmentId) -> Option<InvestmentDescription> {
        Some(InvestmentDescription {
            id,
            forecast_id: self.forecast_id?,
            name: self.name?,
            category: self.category?,
            estimate: Estimate {
                low: self.low?,
                kept: self.kept?,
                high: self.high?,
            },
            source: self.source?,
            note: self.note,
            depreciation_years: self.depreciation_years,
        })
    }
}
