//! The wire types of the venue and its settings: the venue with its time zone and its VAT, the
//! zones it chooses among, the target hourly rate and the production hours with their histories,
//! the hourly cost of the workshop, and the fixed charges with their amounts. What a screen shows
//! is written by the core in French (`20,00 €`, `depuis le 1er nov. 2026`, `115 h`); what a person
//! types is sent as typed, and read by the operation. A date is also sent as the wire writes a day
//! (`2026-11-01`), the identifier of what is shown.

use rmcp::schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::reading::present;

/// The venue as Établissement shows it: its name, `null` until one is typed, the IANA name of its
/// time zone and the zone written (`Europe/Paris, heure de Paris`), whether it is subject to VAT,
/// the key of its logo in the catalogue of the icons and of its colour, each `null` until one is
/// chosen, how it shows where its logo goes, and the colours it chooses among.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownVenue {
    pub id: String,
    pub name: Option<String>,
    pub time_zone: String,
    pub time_zone_shown: String,
    pub subject_to_vat: bool,
    pub logo: Option<String>,
    pub colour: Option<String>,
    pub mark: ShownVenueMark,
    pub colours: Vec<ShownVenueColour>,
}

/// How the venue shows where its logo goes, in white on its colour: the key of the icon drawn
/// (its logo, or `store` when it has neither a logo nor a name), or else the first letter of its
/// name as a capital (`P`); the key of its colour, `plum` when it has none, its value (`#5b2350`)
/// and what is said of the mark (`Logo : Cupcake, sur Prune`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ShownVenueMark {
    pub icon: Option<String>,
    pub letter: Option<String>,
    pub colour: String,
    pub hex: String,
    pub said: String,
}

/// A colour of the set a venue chooses among, in the order it is offered: its key, its name
/// (`Prune`) and its value (`#5b2350`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ShownVenueColour {
    pub key: String,
    pub name: String,
    pub hex: String,
}

/// What changes the venue: only the fields given change. A name is typed (`Pâtisserie exemple`),
/// never removed; a time zone is the IANA name of one of the zones listed; the VAT is chosen; the
/// logo is the key of an icon of the catalogue (`cupcake`) and the colour the key of one of the
/// set (`plum`), each chosen, never removed.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct VenueChange {
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub time_zone: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = bool, optional)]
    pub subject_to_vat: Option<bool>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub logo: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub colour: Option<String>,
}

/// A time zone the venue may choose: its IANA name, which a change sends, and the zone written
/// (`Europe/Paris, heure de Paris`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ShownTimeZone {
    pub name: String,
    pub shown: String,
}

/// Where a dated value stands on the day it is read for: past, the one of that day, or waiting
/// for its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum HeldStanding {
    Past,
    Current,
    Waiting,
}

/// A dated value of the target hourly rate as its history shows it: its amount written
/// (`20,00 €`), as its field holds it (`20,00`) and on its line (`20,00 € de l'heure`), and the
/// days it holds (`depuis le 1er nov. 2026`, `du 1er sept. au 31 oct.`, `à partir du 1er janv.
/// 2027`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownRate {
    pub id: String,
    pub date: String,
    pub amount: String,
    pub value: String,
    pub label: String,
    pub held: String,
    pub standing: HeldStanding,
}

/// The target hourly rate as Établissement shows it: the rate of the day read (`20,00 €`), `null`
/// without one, then what is said in its place (`Saisis un taux horaire cible…`), and its history,
/// from the latest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ShownTargetHourlyRate {
    pub amount: Option<String>,
    pub missing: Option<String>,
    pub values: Vec<ShownRate>,
}

/// Dated production hours as their history shows them: their hours per week and their weeks
/// per year as their fields hold them (`30`, `46`), their line (`30 h par semaine, 46 semaines par
/// an`), and the days they hold.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownHours {
    pub id: String,
    pub date: String,
    pub hours_per_week: String,
    pub weeks_per_year: String,
    pub label: String,
    pub held: String,
    pub standing: HeldStanding,
}

/// The production hours as Établissement shows them: the hours of a month on the day read
/// (`115 h`) with how they are counted (`30 h par semaine × 46 semaines travaillées ÷ 12 mois…`),
/// or, without production hours that day, both `null` and what is said in their place; and their
/// history, from the latest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownProductionHours {
    pub per_month: Option<String>,
    pub explanation: Option<String>,
    pub missing: Option<String>,
    pub values: Vec<ShownHours>,
}

/// The hourly cost of the workshop on a day: that day as the wire writes it and as a sentence says
/// it (`1er déc. 2026`); the cost per hour (`9,00 €`) and its two parts, the fixed charges per
/// month (`1 035 €`) and the production hours of a month (`115 h`), with the sentence that says
/// them (`1 035 € de charges fixes par mois ÷ 115 h de production`); or, without production hours
/// that day, the cost, the hours and the sentence `null`, and what is missing said.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownWorkshopHourlyCost {
    pub day: String,
    pub day_shown: String,
    pub per_hour: Option<String>,
    pub fixed_charges_per_month: String,
    pub production_hours_per_month: Option<String>,
    pub explanation: Option<String>,
    pub missing: Option<String>,
}

/// The work of the venue as Établissement shows it on a day, today at the venue, as the wire writes
/// it and as a field of a day holds it (`1er déc. 2026`): the target hourly rate, the production
/// hours and the hourly cost of the workshop they give with the fixed charges. Each write of the
/// rate or of the hours answers it read again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownWorkSettings {
    pub day: String,
    pub day_shown: String,
    pub target_hourly_rate: ShownTargetHourlyRate,
    pub production_hours: ShownProductionHours,
    pub workshop_hourly_cost: ShownWorkshopHourlyCost,
}

/// What sets the target hourly rate from a day: the day as typed in French (`1er janv. 2027`) or
/// as the wire writes it, and the amount as typed, above zero (`21,00`, `21,00 €`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct RateSetting {
    pub date: String,
    pub amount: String,
}

/// What corrects a dated rate: its amount as typed. Its date does not change.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct RateCorrection {
    pub amount: String,
}

/// What sets the production hours from a day: the day as typed, the hours per week as typed,
/// above zero and 168 at most (`30`, `37,5`), and the weeks worked per year, a whole number from 1
/// to 52 (`46`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct HoursSetting {
    pub date: String,
    pub hours_per_week: String,
    pub weeks_per_year: String,
}

/// What corrects dated production hours: their hours per week and their weeks per year as typed.
/// Their date does not change.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct HoursCorrection {
    pub hours_per_week: String,
    pub weeks_per_year: String,
}

/// What an amount of a fixed charge is typed for: a month or a year.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(crate = "rmcp::schemars")]
pub enum ChargePeriod {
    Month,
    Year,
}

/// A dated amount of a fixed charge as its charge shows it: its day said (`1er sept. 2026`), its
/// amount as typed written (`576,00 €`) and as its field holds it (`576,00`), its period, its line
/// with its period said (`576,00 € par an`), its amount per month (`48,00 €`), and the days it
/// holds (`depuis le 1er nov. 2026`, `du 1er sept. au 31 oct.`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownFixedChargeAmount {
    pub id: String,
    pub date: String,
    pub day: String,
    pub amount: String,
    pub value: String,
    pub period: ChargePeriod,
    pub label: String,
    pub per_month: String,
    pub held: String,
    pub standing: HeldStanding,
}

/// A fixed charge as the list of the charges shows it: its name, its amount per month on the day
/// read (`48,00 €`, `0,00 €` before its first amount), what its line says beneath its name
/// (`576,00 € par an` for a yearly amount, `depuis le 1er nov., 90 € avant` for a monthly amount
/// after another, `depuis le 1er sept. 2026` for its first, `à partir du 1er janv. 2027` for one
/// that waits), and its amounts from the latest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownFixedCharge {
    pub id: String,
    pub name: String,
    pub per_month: String,
    pub said: String,
    pub amounts: Vec<ShownFixedChargeAmount>,
}

/// The fixed charges as Établissement shows them on a day, today at the venue: that day, their
/// total per month (`1 035 €`) and said (`1 035 € par mois`), each charge in the order of their
/// names, and the hourly cost of the workshop they give. Each write of a charge or of an amount
/// answers it read again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownFixedCharges {
    pub day: String,
    pub total_per_month: String,
    pub total_said: String,
    pub charges: Vec<ShownFixedCharge>,
    pub workshop_hourly_cost: ShownWorkshopHourlyCost,
}

/// What creates a fixed charge: its name as typed, and its first amount as typed, zero or more
/// (`420,00`, `420,00 €`), with its period and the day it counts from as typed (`1er déc. 2026`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct FixedChargeCreation {
    pub name: String,
    pub amount: String,
    pub period: ChargePeriod,
    pub date: String,
}

/// What renames a fixed charge: its name as typed.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct FixedChargeRenaming {
    pub name: String,
}

/// What adds an amount to a fixed charge: the amount as typed, its period and the day it counts
/// from as typed.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct FixedChargeAmountAddition {
    pub amount: String,
    pub period: ChargePeriod,
    pub date: String,
}

/// What corrects an amount of a fixed charge, or an amount being typed that is checked: the amount
/// as typed and its period. The date of an amount does not change.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct TypedChargeAmount {
    pub amount: String,
    pub period: ChargePeriod,
}

/// An amount being typed, checked: its amount per month (`35,00 €`) and what the field says
/// beneath it (`35,00 € par mois`). Nothing is written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CheckedChargeAmount {
    pub per_month: String,
    pub said: String,
}

/// The field a refusal of a rule is on, which the screen shows it beside.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct RefusedField {
    pub field: String,
}

/// The day that already has a value, on the field of the date: as the wire writes it and as a
/// sentence says it (`1er nov. 2026`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct DateTaken {
    pub field: String,
    pub date: String,
    pub day: String,
}
