//! How the change journal keeps a charge and a person of the staff of the forecast. A charge is
//! one object `forecast-charge`, with the fields every charge has (`forecastId`, `name`, `kind`,
//! `source`, `note`, `vatRate`) and those of its kind, each `null` on a charge of another kind;
//! its dated changes are a field of it, each with its identifier, so that the undo of a write brings them
//! back under their identifiers. A person of the staff is one object `forecast-staff-member`. An
//! amount is in euros and a number in the exact wire form of a ratio, a month as `2029-01`, the
//! hours the list of the twelve months.

use comptoir_journal::{Journaled, journaled_ratio};
use comptoir_kernel::{Amount, Ratio};
use serde_json::{Value, json};
use uuid::Uuid;

use super::sale_journal::{months_of, ratio_of};
use crate::domain::assumption::AssumptionSource;
use crate::domain::charge::{
    Charge, ChargeDescription, ChargeField, ChargeId, ChargeKind, ChargeKindKey, DatedChange,
    Estimate, SharedSales,
};
use crate::domain::forecast::ForecastId;
use crate::domain::month::Month;
use crate::domain::sale::OfTheMonths;
use crate::domain::staff::{StaffField, StaffMember, StaffMemberDescription, StaffMemberId};

/// The kind of object a charge of the forecast is in the change journal.
pub const CHARGE_OBJECT_KIND: &str = "forecast-charge";

/// The kind of object a person of the staff of the forecast is in the change journal.
pub const STAFF_MEMBER_OBJECT_KIND: &str = "forecast-staff-member";

/// What `sales` holds for a share of every sale.
const EVERY_SALE: &str = "every";

pub(super) fn charge_field_name(field: ChargeField) -> &'static str {
    match field {
        ChargeField::ForecastId => "forecastId",
        ChargeField::Name => "name",
        ChargeField::Kind => "kind",
        ChargeField::Source => "source",
        ChargeField::Note => "note",
        ChargeField::VatRate => "vatRate",
        ChargeField::Low => "low",
        ChargeField::High => "high",
        ChargeField::Kept => "kept",
        ChargeField::Changes => "changes",
        ChargeField::Month => "month",
        ChargeField::IsATax => "isATax",
        ChargeField::Rate => "rate",
        ChargeField::Sales => "sales",
        ChargeField::Amount => "amount",
        ChargeField::IsACharge => "isACharge",
    }
}

fn charge_value_of(charge: &Charge, field: ChargeField) -> Value {
    FlatCharge::of(charge).value(field)
}

/// How the change journal tells the changes of the charges of the forecast.
pub const JOURNALED_CHARGE: Journaled<Charge, ChargeField> = Journaled {
    object_kind: CHARGE_OBJECT_KIND,
    name_of: charge_field_name,
    value_of: charge_value_of,
};

pub(super) fn staff_field_name(field: StaffField) -> &'static str {
    match field {
        StaffField::ForecastId => "forecastId",
        StaffField::Name => "name",
        StaffField::Description => "description",
        StaffField::HourlyCost => "hourlyCost",
        StaffField::Hours => "hours",
        StaffField::Source => "source",
        StaffField::Note => "note",
    }
}

fn staff_value_of(member: &StaffMember, field: StaffField) -> Value {
    FlatStaffMember::of(member).value(field)
}

/// How the change journal tells the changes of the staff of the forecast.
pub const JOURNALED_STAFF_MEMBER: Journaled<StaffMember, StaffField> = Journaled {
    object_kind: STAFF_MEMBER_OBJECT_KIND,
    name_of: staff_field_name,
    value_of: staff_value_of,
};

/// A charge field by field, each none when the charge has no value for it: what a charge is
/// journaled from, and what the undo of a write puts back together from the values its entries
/// hold.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct FlatCharge {
    forecast_id: Option<ForecastId>,
    name: Option<String>,
    kind: Option<ChargeKindKey>,
    source: Option<AssumptionSource>,
    note: Option<String>,
    vat_rate: Option<Ratio>,
    low: Option<Amount>,
    high: Option<Amount>,
    kept: Option<Amount>,
    changes: Option<Vec<DatedChange>>,
    month: Option<u32>,
    is_a_tax: Option<bool>,
    rate: Option<Ratio>,
    sales: Option<SharedSales>,
    amount: Option<Amount>,
    is_a_charge: Option<bool>,
}

impl FlatCharge {
    pub(super) fn of(charge: &Charge) -> Self {
        let description = charge.description();
        let mut flat = Self {
            forecast_id: Some(description.forecast_id),
            name: Some(description.name),
            kind: Some(description.kind.key()),
            source: Some(description.source),
            note: description.note,
            vat_rate: Some(description.vat_rate),
            ..Self::default()
        };
        let mut estimated = |estimate: Estimate| {
            flat.low = Some(estimate.low);
            flat.high = Some(estimate.high);
            flat.kept = Some(estimate.kept);
        };
        match description.kind {
            ChargeKind::EachMonth { estimate, changes } => {
                estimated(estimate);
                flat.changes = Some(changes);
            }
            ChargeKind::EachYear {
                estimate,
                month,
                is_a_tax,
            } => {
                estimated(estimate);
                flat.month = Some(month);
                flat.is_a_tax = Some(is_a_tax);
            }
            ChargeKind::ShareOfSales { rate, sales } => {
                flat.rate = Some(rate);
                flat.sales = Some(sales);
            }
            ChargeKind::Start {
                amount,
                is_a_charge,
            } => {
                flat.amount = Some(amount);
                flat.is_a_charge = Some(is_a_charge);
            }
        }
        flat
    }

    /// The value of a field as the change journal keeps it, `null` for none.
    fn value(&self, field: ChargeField) -> Value {
        let amount = |amount: &Option<Amount>| journaled_ratio(amount.as_ref().map(Amount::euros));
        match field {
            ChargeField::ForecastId => text(self.forecast_id.map(|id| id.to_string())),
            ChargeField::Name => text(self.name.clone()),
            ChargeField::Kind => text(self.kind.map(|kind| kind.key().to_string())),
            ChargeField::Source => text(self.source.map(|source| source.key().to_string())),
            ChargeField::Note => text(self.note.clone()),
            ChargeField::VatRate => journaled_ratio(self.vat_rate.as_ref()),
            ChargeField::Low => amount(&self.low),
            ChargeField::High => amount(&self.high),
            ChargeField::Kept => amount(&self.kept),
            ChargeField::Changes => self.changes.as_ref().map_or(Value::Null, |changes| {
                let told = changes.iter().map(|change| {
                    json!({
                        "id": change.id.to_string(),
                        "from": change.from.to_string(),
                        "amount": journaled_ratio(Some(change.amount.euros())),
                    })
                });
                Value::Array(told.collect())
            }),
            ChargeField::Month => self.month.map_or(Value::Null, |month| json!(month)),
            ChargeField::IsATax => self.is_a_tax.map_or(Value::Null, Value::Bool),
            ChargeField::Rate => journaled_ratio(self.rate.as_ref()),
            ChargeField::Sales => match &self.sales {
                None => Value::Null,
                Some(SharedSales::Every) => json!(EVERY_SALE),
                Some(SharedSales::Named(named)) => {
                    Value::Array(named.iter().map(|id| json!(id.to_string())).collect())
                }
            },
            ChargeField::Amount => amount(&self.amount),
            ChargeField::IsACharge => self.is_a_charge.map_or(Value::Null, Value::Bool),
        }
    }

    /// Sets a field to the value the journal keeps, `null` taking it away; nothing when the value
    /// is of another shape.
    pub(super) fn set(&mut self, field: ChargeField, value: &Value) -> Option<()> {
        let is_null = value.is_null();
        let amount = || ratio_of(value).map(Amount::of_euros);
        match field {
            ChargeField::ForecastId => {
                self.forecast_id = optional(is_null, || uuid_of(value).map(ForecastId::from))?;
            }
            ChargeField::Name => self.name = optional(is_null, || text_of(value))?,
            ChargeField::Kind => {
                self.kind = optional(is_null, || ChargeKindKey::of_key(value.as_str()?))?;
            }
            ChargeField::Source => {
                self.source = optional(is_null, || AssumptionSource::of_key(value.as_str()?))?;
            }
            ChargeField::Note => self.note = optional(is_null, || text_of(value))?,
            ChargeField::VatRate => self.vat_rate = optional(is_null, || ratio_of(value))?,
            ChargeField::Low => self.low = optional(is_null, amount)?,
            ChargeField::High => self.high = optional(is_null, amount)?,
            ChargeField::Kept => self.kept = optional(is_null, amount)?,
            ChargeField::Changes => self.changes = optional(is_null, || changes_of(value))?,
            ChargeField::Month => {
                self.month = optional(is_null, || u32::try_from(value.as_u64()?).ok())?;
            }
            ChargeField::IsATax => self.is_a_tax = optional(is_null, || value.as_bool())?,
            ChargeField::Rate => self.rate = optional(is_null, || ratio_of(value))?,
            ChargeField::Sales => self.sales = optional(is_null, || sales_of(value))?,
            ChargeField::Amount => self.amount = optional(is_null, amount)?,
            ChargeField::IsACharge => self.is_a_charge = optional(is_null, || value.as_bool())?,
        }
        Some(())
    }

    /// The description of the charge the fields hold, under its identifier; nothing when a field
    /// its kind needs is none.
    pub(super) fn description(self, id: ChargeId) -> Option<ChargeDescription> {
        let estimate = || {
            Some(Estimate {
                low: self.low.clone()?,
                kept: self.kept.clone()?,
                high: self.high.clone()?,
            })
        };
        let kind = match self.kind? {
            ChargeKindKey::EachMonth => ChargeKind::EachMonth {
                estimate: estimate()?,
                changes: self.changes?,
            },
            ChargeKindKey::EachYear => ChargeKind::EachYear {
                estimate: estimate()?,
                month: self.month?,
                is_a_tax: self.is_a_tax?,
            },
            ChargeKindKey::ShareOfSales => ChargeKind::ShareOfSales {
                rate: self.rate?,
                sales: self.sales?,
            },
            ChargeKindKey::Start => ChargeKind::Start {
                amount: self.amount?,
                is_a_charge: self.is_a_charge?,
            },
        };
        Some(ChargeDescription {
            id,
            forecast_id: self.forecast_id?,
            name: self.name?,
            kind,
            source: self.source?,
            note: self.note,
            vat_rate: self.vat_rate?,
        })
    }
}

/// A person of the staff field by field, as `FlatCharge` is a charge.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct FlatStaffMember {
    forecast_id: Option<ForecastId>,
    name: Option<String>,
    description: Option<String>,
    hourly_cost: Option<Amount>,
    hours: Option<OfTheMonths>,
    source: Option<AssumptionSource>,
    note: Option<String>,
}

impl FlatStaffMember {
    pub(super) fn of(member: &StaffMember) -> Self {
        let description = member.description();
        Self {
            forecast_id: Some(description.forecast_id),
            name: Some(description.name),
            description: description.description,
            hourly_cost: Some(description.hourly_cost),
            hours: Some(description.hours),
            source: Some(description.source),
            note: description.note,
        }
    }

    fn value(&self, field: StaffField) -> Value {
        match field {
            StaffField::ForecastId => text(self.forecast_id.map(|id| id.to_string())),
            StaffField::Name => text(self.name.clone()),
            StaffField::Description => text(self.description.clone()),
            StaffField::HourlyCost => journaled_ratio(self.hourly_cost.as_ref().map(Amount::euros)),
            StaffField::Hours => self.hours.as_ref().map_or(Value::Null, |hours| {
                Value::Array(hours.iter().map(|h| journaled_ratio(Some(h))).collect())
            }),
            StaffField::Source => text(self.source.map(|source| source.key().to_string())),
            StaffField::Note => text(self.note.clone()),
        }
    }

    /// Sets a field to the value the journal keeps, `null` taking it away; nothing when the value
    /// is of another shape.
    pub(super) fn set(&mut self, field: StaffField, value: &Value) -> Option<()> {
        let is_null = value.is_null();
        match field {
            StaffField::ForecastId => {
                self.forecast_id = optional(is_null, || uuid_of(value).map(ForecastId::from))?;
            }
            StaffField::Name => self.name = optional(is_null, || text_of(value))?,
            StaffField::Description => self.description = optional(is_null, || text_of(value))?,
            StaffField::HourlyCost => {
                self.hourly_cost = optional(is_null, || ratio_of(value).map(Amount::of_euros))?;
            }
            StaffField::Hours => self.hours = optional(is_null, || months_of(value))?,
            StaffField::Source => {
                self.source = optional(is_null, || AssumptionSource::of_key(value.as_str()?))?;
            }
            StaffField::Note => self.note = optional(is_null, || text_of(value))?,
        }
        Some(())
    }

    /// The description of the person the fields hold, under their identifier; nothing when a
    /// field a person needs is none.
    pub(super) fn description(self, id: StaffMemberId) -> Option<StaffMemberDescription> {
        Some(StaffMemberDescription {
            id,
            forecast_id: self.forecast_id?,
            name: self.name?,
            description: self.description,
            hourly_cost: self.hourly_cost?,
            hours: self.hours?,
            source: self.source?,
            note: self.note,
        })
    }
}

/// None for `null`, the value read otherwise, nothing when it is of another shape.
pub(super) fn optional<T>(is_null: bool, read: impl FnOnce() -> Option<T>) -> Option<Option<T>> {
    if is_null {
        return Some(None);
    }
    read().map(Some)
}

pub(super) fn text(value: Option<String>) -> Value {
    value.map_or(Value::Null, Value::String)
}

pub(super) fn text_of(value: &Value) -> Option<String> {
    value.as_str().map(str::to_string)
}

pub(super) fn uuid_of(value: &Value) -> Option<Uuid> {
    Uuid::parse_str(value.as_str()?).ok()
}

fn changes_of(value: &Value) -> Option<Vec<DatedChange>> {
    (value.as_array()?.iter())
        .map(|told| {
            Some(DatedChange {
                id: uuid_of(told.get("id")?)?.into(),
                from: Month::parse(told.get("from")?.as_str()?)?,
                amount: Amount::of_euros(ratio_of(told.get("amount")?)?),
            })
        })
        .collect()
}

fn sales_of(value: &Value) -> Option<SharedSales> {
    if value.as_str() == Some(EVERY_SALE) {
        return Some(SharedSales::Every);
    }
    let named: Option<Vec<_>> = (value.as_array()?.iter())
        .map(|id| uuid_of(id).map(Into::into))
        .collect();
    named.map(SharedSales::Named)
}
