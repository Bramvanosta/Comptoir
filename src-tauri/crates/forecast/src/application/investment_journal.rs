//! How the change journal keeps an investment, a loan and an aid of the forecast. An investment
//! is one object `forecast-investment`, with its fields `forecastId`, `name`, `category`, `low`,
//! `high`, `kept`, `source`, `note`, `depreciationYears`, `null` for an investment not
//! depreciated, and `vatRate`. A loan and an aid are one object `forecast-financing`, with the fields each has
//! (`forecastId`, `name`, `kind`, `source`, `note`, `amount`) and those of its kind, each `null`
//! on the other kind: `yearlyRate`, `months` and `deferral` of a loan, `month` of an aid, as
//! `2027-04`. An amount and a rate are in the exact wire form of a ratio, an amount in euros.

use comptoir_journal::{Journaled, journaled_ratio};
use comptoir_kernel::{Amount, Ratio};
use serde_json::{Value, json};

use super::charge_journal::{optional, text, text_of, uuid_of};
use super::sale_journal::ratio_of;
use crate::domain::assumption::AssumptionSource;
use crate::domain::charge::Estimate;
use crate::domain::financing::{
    Financing, FinancingDescription, FinancingField, FinancingId, FinancingKind, FinancingKindKey,
};
use crate::domain::forecast::ForecastId;
use crate::domain::investment::{Investment, InvestmentDescription, InvestmentField, InvestmentId};
use crate::domain::month::Month;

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
        InvestmentField::VatRate => "vatRate",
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
    vat_rate: Option<Ratio>,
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
            vat_rate: Some(description.vat_rate),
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
            InvestmentField::VatRate => journaled_ratio(self.vat_rate.as_ref()),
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
            InvestmentField::VatRate => self.vat_rate = optional(is_null, || ratio_of(value))?,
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
            vat_rate: self.vat_rate?,
        })
    }
}

/// The kind of object a loan or an aid of the forecast is in the change journal.
pub const FINANCING_OBJECT_KIND: &str = "forecast-financing";

pub(super) fn financing_field_name(field: FinancingField) -> &'static str {
    match field {
        FinancingField::ForecastId => "forecastId",
        FinancingField::Name => "name",
        FinancingField::Kind => "kind",
        FinancingField::Source => "source",
        FinancingField::Note => "note",
        FinancingField::Amount => "amount",
        FinancingField::YearlyRate => "yearlyRate",
        FinancingField::Months => "months",
        FinancingField::Deferral => "deferral",
        FinancingField::Month => "month",
    }
}

fn financing_value_of(financing: &Financing, field: FinancingField) -> Value {
    FlatFinancing::of(financing).value(field)
}

/// How the change journal tells the changes of the loans and the aids of the forecast.
pub const JOURNALED_FINANCING: Journaled<Financing, FinancingField> = Journaled {
    object_kind: FINANCING_OBJECT_KIND,
    name_of: financing_field_name,
    value_of: financing_value_of,
};

/// A loan or an aid field by field, as `FlatInvestment` is an investment.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct FlatFinancing {
    forecast_id: Option<ForecastId>,
    name: Option<String>,
    kind: Option<FinancingKindKey>,
    source: Option<AssumptionSource>,
    note: Option<String>,
    amount: Option<Amount>,
    yearly_rate: Option<Ratio>,
    months: Option<u32>,
    deferral: Option<u32>,
    month: Option<Month>,
}

impl FlatFinancing {
    pub(super) fn of(financing: &Financing) -> Self {
        let description = financing.description();
        let mut flat = Self {
            forecast_id: Some(description.forecast_id),
            name: Some(description.name),
            kind: Some(description.kind.key()),
            source: Some(description.source),
            note: description.note,
            ..Self::default()
        };
        match description.kind {
            FinancingKind::Loan {
                amount,
                yearly_rate,
                months,
                deferral,
            } => {
                flat.amount = Some(amount);
                flat.yearly_rate = Some(yearly_rate);
                flat.months = Some(months);
                flat.deferral = Some(deferral);
            }
            FinancingKind::Aid { amount, month } => {
                flat.amount = Some(amount);
                flat.month = Some(month);
            }
        }
        flat
    }

    fn value(&self, field: FinancingField) -> Value {
        let count = |count: Option<u32>| count.map_or(Value::Null, |count| json!(count));
        match field {
            FinancingField::ForecastId => text(self.forecast_id.map(|id| id.to_string())),
            FinancingField::Name => text(self.name.clone()),
            FinancingField::Kind => text(self.kind.map(|kind| kind.key().to_string())),
            FinancingField::Source => text(self.source.map(|source| source.key().to_string())),
            FinancingField::Note => text(self.note.clone()),
            FinancingField::Amount => journaled_ratio(self.amount.as_ref().map(Amount::euros)),
            FinancingField::YearlyRate => journaled_ratio(self.yearly_rate.as_ref()),
            FinancingField::Months => count(self.months),
            FinancingField::Deferral => count(self.deferral),
            FinancingField::Month => text(self.month.map(|month| month.to_string())),
        }
    }

    /// Sets a field to the value the journal keeps, `null` taking it away; nothing when the value
    /// is of another shape.
    pub(super) fn set(&mut self, field: FinancingField, value: &Value) -> Option<()> {
        let is_null = value.is_null();
        let count = || u32::try_from(value.as_u64()?).ok();
        match field {
            FinancingField::ForecastId => {
                self.forecast_id = optional(is_null, || uuid_of(value).map(ForecastId::from))?;
            }
            FinancingField::Name => self.name = optional(is_null, || text_of(value))?,
            FinancingField::Kind => {
                self.kind = optional(is_null, || FinancingKindKey::of_key(value.as_str()?))?;
            }
            FinancingField::Source => {
                self.source = optional(is_null, || AssumptionSource::of_key(value.as_str()?))?;
            }
            FinancingField::Note => self.note = optional(is_null, || text_of(value))?,
            FinancingField::Amount => {
                self.amount = optional(is_null, || ratio_of(value).map(Amount::of_euros))?;
            }
            FinancingField::YearlyRate => self.yearly_rate = optional(is_null, || ratio_of(value))?,
            FinancingField::Months => self.months = optional(is_null, count)?,
            FinancingField::Deferral => self.deferral = optional(is_null, count)?,
            FinancingField::Month => {
                self.month = optional(is_null, || Month::parse(value.as_str()?))?;
            }
        }
        Some(())
    }

    /// The description of the loan or the aid the fields hold, under its identifier; nothing when
    /// a field its kind needs is none.
    pub(super) fn description(self, id: FinancingId) -> Option<FinancingDescription> {
        let kind = match self.kind? {
            FinancingKindKey::Loan => FinancingKind::Loan {
                amount: self.amount?,
                yearly_rate: self.yearly_rate?,
                months: self.months?,
                deferral: self.deferral?,
            },
            FinancingKindKey::Aid => FinancingKind::Aid {
                amount: self.amount?,
                month: self.month?,
            },
        };
        Some(FinancingDescription {
            id,
            forecast_id: self.forecast_id?,
            name: self.name?,
            kind,
            source: self.source?,
            note: self.note,
        })
    }
}
