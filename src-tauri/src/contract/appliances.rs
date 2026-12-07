//! The wire types of the appliances of the venue and of the price of the kWh: an appliance with
//! its power and its utilisation, and the price of the kWh with its history. What a screen shows
//! is written by the core in French (`6 kW`, `60 %`, `0,25 €`, `depuis le 1er août 2026`); what a
//! person types is sent as typed (`3,5 kW`, `60 %`, `0,25 €`, `1er août 2026`), and read by the
//! operation. The screen Appareils, its counts and its sentences are CPT-11.10's.

use serde::{Deserialize, Serialize};
use specta::Type;

use super::reading::present;
use super::venue::HeldStanding;

/// An appliance of the venue: its name, its rated power written (`6 kW`) and as its field holds it
/// (`6`), and its utilisation written (`60 %`) and as its field holds it (`60`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownAppliance {
    pub id: String,
    pub name: String,
    pub power: String,
    pub power_value: String,
    pub utilisation: String,
    pub utilisation_value: String,
}

/// What creates an appliance: its name, its rated power in kW (`6`, `3,5 kW`) and its utilisation
/// in percent (`60`, `60 %`), each as typed; a utilisation left blank is 100 %.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct ApplianceCreation {
    pub name: String,
    pub power: String,
    pub utilisation: String,
}

/// What renames an appliance: its name as typed.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct ApplianceRenaming {
    pub name: String,
}

/// What changes the power or the utilisation of an appliance, as typed: only the fields given
/// change, its name has its own command.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct ApplianceChange {
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub power: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub utilisation: Option<String>,
}

/// A dated price of the kWh as its history shows it: its amount written as the bill gives it
/// (`0,25 €`, `0,2516 €`) and as its field holds it (`0,25`), and the days it holds (`depuis le 1er
/// août 2026`, `du 1er mars au 31 juil.`, `à partir du 1er janv. 2027`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownKwhPriceValue {
    pub id: String,
    pub date: String,
    pub amount: String,
    pub value: String,
    pub held: String,
    pub standing: HeldStanding,
}

/// The price of the kWh, excluding tax, on a day, today at the venue: that day as the wire writes
/// it, the price of that day (`0,25 €`), `null` without one, and its history, from the latest.
/// Each write of the price answers it read again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ShownKwhPrice {
    pub day: String,
    pub amount: Option<String>,
    pub values: Vec<ShownKwhPriceValue>,
}

/// What sets the price of the kWh from a day: the day as typed in French (`1er août 2026`) or as
/// the wire writes it, and the amount as typed, above zero (`0,25`, `0,2516 €`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct KwhPriceSetting {
    pub date: String,
    pub amount: String,
}

/// What corrects a dated price of the kWh: its amount as typed. Its date does not change.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct KwhPriceCorrection {
    pub amount: String,
}
