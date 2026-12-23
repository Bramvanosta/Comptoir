//! The wire types of the charges and the staff of the forecast (CPT-27.22): the charges by kind as
//! `Previsionnel-charges` and `Previsionnel-charges-personnel` list them, "Toi", the staff and the
//! helpers, one charge's and one person's inspector, each figure and sentence written by the core;
//! and what a person sends, as typed.

use rmcp::schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use specta::Type;
use uuid::Uuid;

use super::forecast::{AssumptionSourceKey, ForecastLine};
use super::reading::{given, present};

/// What a row of the charges is: a charge, a setting of "Toi", a person of the staff, or the helper
/// of a gathering, which opens its sale on Ventes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ChargeRowOf {
    Charge,
    Contributions,
    NetPayAimedFor,
    Hours,
    PurchasesVatRate,
    VatPeriod,
    StaffMember,
    Helper,
}

/// The tone of the amount of a row: as it is, or in the warn tone, a value to estimate or a setting
/// to give.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ChargeValueTone {
    Plain,
    Warn,
}

/// A row of a table of the charges, as the mockups write it: what it is and the identifier of its
/// charge, its person or the sale of its helper (`null` for a setting of "Toi"), its title, its
/// subtitle (`contrat, 450 € dès janv. 2029`), its range (`120 à 240 €`, `null` for none), its value
/// (`180 €`) and the tone of it, its note, and the rate of VAT it carries at a venue subject to VAT
/// (`20 %`, `null` otherwise and for a row that is not a charge).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ChargeRow {
    pub of: ChargeRowOf,
    pub id: Option<String>,
    pub title: String,
    pub subtitle: String,
    pub range: Option<String>,
    pub value: String,
    pub value_tone: ChargeValueTone,
    pub note: Option<String>,
    pub vat_rate_shown: Option<String>,
}

/// A section of the charges: its title, its subtitle (`celles de l'établissement`, `null` for
/// none) and its rows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ChargesSection {
    pub title: String,
    pub subtitle: Option<String>,
    pub rows: Vec<ChargeRow>,
}

/// The charges and the staff of the forecast, by section in the order of the mockups: "Chaque
/// mois", "Chaque année", "Toi", "Le personnel", "En part des ventes" and "Au démarrage", with
/// the toolbar's subtitle (`16 665 € par an, hors démarrage`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownForecastCharges {
    pub toolbar_subtitle: String,
    pub each_month: ChargesSection,
    pub each_year: ChargesSection,
    pub you: ChargesSection,
    pub staff: ChargesSection,
    pub shares_of_sales: ChargesSection,
    pub start: ChargesSection,
}

/// A dated change of a charge of each month: its identifier, the month it counts from as the wire
/// writes it (`2029-01`) and said (`janv. 2029`), and its amount as its field holds it and written
/// (`450 €`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DatedChangeShown {
    pub id: String,
    pub from: String,
    pub from_shown: String,
    pub amount: String,
    pub amount_shown: String,
}

/// A month a dated change may count from, as the wire writes it (`2029-01`) and said
/// (`janv. 2029`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ChangeMonthShown {
    pub month: String,
    pub shown: String,
}

/// A charge of each month in its inspector: its low, high and kept amounts as their fields hold
/// them, what an amount kept outside its range says (`Hors de la fourchette, 120 à 240 €.`,
/// `null` within it), its dated changes in the order of their months, and what they say
/// (`400 € jusque-là.`, `null` without a change); the months of the three years a change may count
/// from, and the one a change added proposes, the first of the second year not yet changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct EachMonthShown {
    pub low: String,
    pub high: String,
    pub kept: String,
    pub kept_said: Option<String>,
    pub changes: Vec<DatedChangeShown>,
    pub changes_said: Option<String>,
    pub from_choices: Vec<ChangeMonthShown>,
    pub from_proposed: String,
}

/// A charge of each year in its inspector: its amounts, what an amount kept outside its range
/// says, its month from 1, January, said (`décembre`), and whether it is a tax.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct EachYearShown {
    pub low: String,
    pub high: String,
    pub kept: String,
    pub kept_said: Option<String>,
    pub month: u32,
    pub month_shown: String,
    pub is_a_tax: bool,
}

/// A sale a share of sales is taken on, by its identifier and its name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SharedSaleShown {
    pub id: String,
    pub name: String,
}

/// A share of sales in its inspector: its rate in percent as its field holds it, whether it is
/// taken on every sale or on those named, those deleted since left out, and the sales of the
/// forecast to choose from, in their order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShareOfSalesShown {
    pub rate: String,
    pub on_every_sale: bool,
    pub sales: Vec<SharedSaleShown>,
    pub sale_choices: Vec<SharedSaleShown>,
}

/// A charge of the start in its inspector: its amount, and whether it is a charge of the first
/// year or in cash only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct StartShown {
    pub amount: String,
    pub is_a_charge: bool,
}

/// What a charge holds, told apart by its kind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ForecastChargeKindShown {
    EachMonth(EachMonthShown),
    EachYear(EachYearShown),
    ShareOfSales(ShareOfSalesShown),
    Start(StartShown),
}

/// One charge's inspector: its name, its kind said (`Charge de chaque mois`), what its kind holds,
/// its source and its note, and its rate of VAT as its field holds it and written, `null` at a
/// venue not subject to VAT.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownForecastCharge {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub kind: ForecastChargeKindShown,
    pub source: AssumptionSourceKey,
    pub source_shown: String,
    pub note: Option<String>,
    pub vat_rate: Option<String>,
    pub vat_rate_shown: Option<String>,
}

/// What a write of a charge answers: the charges listed again, and the charge's inspector.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ForecastChargeWritten {
    pub charges: ShownForecastCharges,
    pub charge: ShownForecastCharge,
}

/// The sales a share of sales is taken on, as chosen: every sale, those added later too, or the
/// sales named.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schemars(crate = "rmcp::schemars")]
pub enum SharedSalesGiven {
    Every,
    Named {
        #[schemars(with = "Vec<String>")]
        sales: Vec<Uuid>,
    },
}

/// A charge of each month as typed: its low, kept and high amounts. Its dated changes are given
/// apart.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct EachMonthGiven {
    pub low: String,
    pub kept: String,
    pub high: String,
}

/// A charge of each year as typed: its amounts, its month from 1, January, and whether it is a
/// tax.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct EachYearGiven {
    pub low: String,
    pub kept: String,
    pub high: String,
    pub month: u32,
    pub is_a_tax: bool,
}

/// A share of sales as typed: its rate in percent and the sales it is taken on.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct ShareOfSalesGiven {
    pub rate: String,
    pub sales: SharedSalesGiven,
}

/// A charge of the start as typed: its amount, and whether it is a charge of the first year.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct StartGiven {
    pub amount: String,
    pub is_a_charge: bool,
}

/// What a charge holds by its kind, as typed, told apart by its kind.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schemars(crate = "rmcp::schemars")]
pub enum ChargeKindGiven {
    EachMonth(EachMonthGiven),
    EachYear(EachYearGiven),
    ShareOfSales(ShareOfSalesGiven),
    Start(StartGiven),
}

/// What adds a charge: its name, its kind, its source, its note and its rate of VAT, 20 % when
/// `null`, as typed.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct ForecastChargeAddition {
    pub name: String,
    pub kind: ChargeKindGiven,
    pub source: AssumptionSourceKey,
    pub note: Option<String>,
    pub vat_rate: Option<String>,
}

/// What changes a charge: only the fields given change; a note given as `null` is taken away. A
/// charge of each month given its kind again keeps its dated changes.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct ForecastChargeChange {
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    #[schemars(with = "String")]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = ChargeKindGiven, optional)]
    #[schemars(with = "ChargeKindGiven")]
    pub kind: Option<ChargeKindGiven>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = AssumptionSourceKey, optional)]
    #[schemars(with = "AssumptionSourceKey")]
    pub source: Option<AssumptionSourceKey>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<String>, optional)]
    pub note: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    #[schemars(with = "String")]
    pub vat_rate: Option<String>,
}

/// A dated change as typed: the month it counts from as the wire writes it (`2029-01`) and its
/// amount.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct DatedChangeGiven {
    pub from: String,
    pub amount: String,
}

/// One person's inspector: their name, their description, what they are (`Personnel, à
/// l'heure`), their hourly cost and their hours of each month of the first year as their fields
/// hold them, their year (`Sur l'année`, `130 h`, `2 275 €`), their source and their note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownStaffMember {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub subtitle: String,
    pub hourly_cost: String,
    pub hours: Vec<String>,
    pub year: ForecastLine,
    pub source: AssumptionSourceKey,
    pub source_shown: String,
    pub note: Option<String>,
}

/// What a write of a person of the staff answers: the charges listed again, and the person's
/// inspector.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct StaffMemberWritten {
    pub charges: ShownForecastCharges,
    pub member: ShownStaffMember,
}

/// What adds a person of the staff paid by the hour, as typed: their hours of each month of the
/// first year from its first month.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct StaffMemberAddition {
    pub name: String,
    pub description: Option<String>,
    pub hourly_cost: String,
    pub hours: Vec<String>,
    pub source: AssumptionSourceKey,
    pub note: Option<String>,
}

/// What changes a person of the staff: only the fields given change; a description or a note
/// given as `null` is taken away.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct StaffMemberChangeGiven {
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    #[schemars(with = "String")]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<String>, optional)]
    pub description: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    #[schemars(with = "String")]
    pub hourly_cost: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = Vec<String>, optional)]
    #[schemars(with = "Vec<String>")]
    pub hours: Option<Vec<String>>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = AssumptionSourceKey, optional)]
    #[schemars(with = "AssumptionSourceKey")]
    pub source: Option<AssumptionSourceKey>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<String>, optional)]
    pub note: Option<Option<String>>,
}
