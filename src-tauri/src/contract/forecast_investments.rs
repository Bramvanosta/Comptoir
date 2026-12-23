//! The wire types of the investments and the financing of the forecast (CPT-27.32): the
//! investments as `Previsionnel-investissements` lists them and one investment's inspector; the
//! own contribution, the loans and the aids and the start as `Previsionnel-financement` draws
//! them, and one loan's inspector with what it costs, each figure and sentence written by the
//! core; and what a person sends, as typed.

use rmcp::schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::forecast::{AssumptionSourceKey, ForecastLine};
use super::forecast_charges::{ChangeMonthShown, ChargeValueTone};
use super::reading::{given, present};

/// A row of the investments, as the mockup writes it: the identifier of its investment, its title
/// (its name), its subtitle, its category then its source (`Matériel, devis`), its category alone,
/// its range (`1 500 à 4 500 €`, `null` when its low and its high amounts are the same), the amount
/// kept (`2 400 €`) and the tone of it, the warn tone while its source is to estimate, its
/// depreciation (`5 ans`, `non amorti`), its note, and the rate of VAT it carries at a venue subject
/// to VAT (`20 %`, `null` otherwise).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct InvestmentRow {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub category: String,
    pub range: Option<String>,
    pub value: String,
    pub value_tone: ChargeValueTone,
    pub depreciation_shown: String,
    pub note: Option<String>,
    pub vat_rate_shown: Option<String>,
}

/// The investments of the forecast: the toolbar's subtitle (`12 500 € retenus, entre 7 250 € et
/// 20 800 €`), the section's title and subtitle (`Ce que tu achètes`, `9 postes, 1 à estimer`), and
/// the rows by category, the categories in the order the first investment of each was added.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownInvestments {
    pub toolbar_subtitle: String,
    pub title: String,
    pub subtitle: String,
    pub rows: Vec<InvestmentRow>,
}

/// One investment's inspector: its name, its category, which its header says under it, its low,
/// high and kept amounts as their fields hold them, its source, the years it is depreciated over
/// (`null` for none) and what it depreciates a year (`Par an`, `480 €`, `null` for none), its note,
/// and its rate of VAT as its field holds it and written, `null` at a venue not subject to VAT.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownInvestment {
    pub id: String,
    pub name: String,
    pub category: String,
    pub low: String,
    pub high: String,
    pub kept: String,
    pub source: AssumptionSourceKey,
    pub source_shown: String,
    pub depreciation_years: Option<u32>,
    pub per_year: Option<ForecastLine>,
    pub note: Option<String>,
    pub vat_rate: Option<String>,
    pub vat_rate_shown: Option<String>,
}

/// What a write of an investment answers: the investments listed again, and the investment's
/// inspector.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct InvestmentWritten {
    pub investments: ShownInvestments,
    pub investment: ShownInvestment,
}

/// What adds an investment, as typed: its name, its category, its low, kept and high amounts, its
/// source, its note, the years it is depreciated over (`null` for none) and its rate of VAT, 20 %
/// when `null`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct InvestmentAddition {
    pub name: String,
    pub category: String,
    pub low: String,
    pub kept: String,
    pub high: String,
    pub source: AssumptionSourceKey,
    pub note: Option<String>,
    pub depreciation_years: Option<u32>,
    pub vat_rate: Option<String>,
}

/// What changes an investment: only the fields given change; a note given as `null` is taken away,
/// and a depreciation given as `null` makes the investment not depreciated.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct InvestmentChangeGiven {
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    #[schemars(with = "String")]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    #[schemars(with = "String")]
    pub category: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    #[schemars(with = "String")]
    pub low: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    #[schemars(with = "String")]
    pub kept: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    #[schemars(with = "String")]
    pub high: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = AssumptionSourceKey, optional)]
    #[schemars(with = "AssumptionSourceKey")]
    pub source: Option<AssumptionSourceKey>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<String>, optional)]
    pub note: Option<Option<String>>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<u32>, optional)]
    pub depreciation_years: Option<Option<u32>>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    #[schemars(with = "String")]
    pub vat_rate: Option<String>,
}

/// What a row of the financing is: the own contribution, a loan or an aid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum FinancingRowOf {
    OwnContribution,
    Loan,
    Aid,
}

/// A row of what pays the start, as the mockup writes it: what it is, the identifier of its loan
/// or its aid (`null` for the own contribution), its title, its subtitle (`4 % sur 5 ans, 184 € par
/// mois`), its amount (`10 000 €`), and whether it is a loan without interest, which the screen
/// draws apart from a loan with interest (CPT-27.13).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FinancingRow {
    pub of: FinancingRowOf,
    pub id: Option<String>,
    pub title: String,
    pub subtitle: String,
    pub value: String,
    pub interest_free: bool,
}

/// What pays the start: its title and its subtitle (`Ce qui le paie`, `apport, prêts et aides`),
/// the own contribution, then the loans, then the aids.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct WhatPaysTheStart {
    pub title: String,
    pub subtitle: String,
    pub rows: Vec<FinancingRow>,
}

/// The start (`Au départ`): the own contribution and the loans, the investments and the start of
/// the charges, each a line; what is left on the account at the start, below zero when the needs
/// are more; and each aid in its month.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TheStartShown {
    pub title: String,
    pub lines: Vec<ForecastLine>,
    pub left: ForecastLine,
    pub left_below_zero: bool,
    pub aids: Vec<ForecastLine>,
}

/// One aid's inspector (CPT-27.13, gap G-27.32-1): its name, what it is (`Aide, rien à
/// rembourser`), its amount as its field holds it, the month it is paid in as the wire writes it
/// (`2027-04`) and said (`avr. 2027`), its source and its note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownAid {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub amount: String,
    pub month: String,
    pub month_shown: String,
    pub source: AssumptionSourceKey,
    pub source_shown: String,
    pub note: Option<String>,
}

/// The financing of the forecast: the toolbar's subtitle (`14 150 € de besoins au départ`), what
/// pays the start and the start; the own contribution as its field holds it (`8 000,00`), each
/// aid's inspector in the order of the rows, and the months an aid may be paid in, the 36 of the
/// three years (CPT-27.13).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownFinancing {
    pub toolbar_subtitle: String,
    pub what_pays: WhatPaysTheStart,
    pub start: TheStartShown,
    pub own_contribution: String,
    pub aids: Vec<ShownAid>,
    pub month_choices: Vec<ChangeMonthShown>,
}

/// One loan's inspector: its name, what it is (`Prêt avec intérêts`), its amount, its yearly rate
/// in percent, its months and its deferral as their fields hold them, what it costs as its
/// schedule gives it (`Par mois`, `dès février 2027`, `184,17 €`; `Intérêts sur la durée`,
/// `1 050 €`), its source and its note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownLoan {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub amount: String,
    pub yearly_rate: String,
    pub months: u32,
    pub deferral: u32,
    pub payment: ForecastLine,
    pub interest: ForecastLine,
    pub source: AssumptionSourceKey,
    pub source_shown: String,
    pub note: Option<String>,
}

/// What a write of a loan answers: the financing read again, and the loan's inspector.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LoanWritten {
    pub financing: ShownFinancing,
    pub loan: ShownLoan,
}

/// What adds a loan, as typed: its name, its amount, its yearly rate in percent, its months and
/// its deferral in months, its source and its note.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct LoanAddition {
    pub name: String,
    pub amount: String,
    pub yearly_rate: String,
    pub months: u32,
    pub deferral: u32,
    pub source: AssumptionSourceKey,
    pub note: Option<String>,
}

/// What changes a loan: only the fields given change; a note given as `null` is taken away.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct LoanChangeGiven {
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    #[schemars(with = "String")]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    #[schemars(with = "String")]
    pub amount: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    #[schemars(with = "String")]
    pub yearly_rate: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = u32, optional)]
    #[schemars(with = "u32")]
    pub months: Option<u32>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = u32, optional)]
    #[schemars(with = "u32")]
    pub deferral: Option<u32>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = AssumptionSourceKey, optional)]
    #[schemars(with = "AssumptionSourceKey")]
    pub source: Option<AssumptionSourceKey>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<String>, optional)]
    pub note: Option<Option<String>>,
}

/// What adds an aid, as typed: its name, its amount, the month it is paid in as the wire writes it
/// (`2027-04`), its source and its note.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct AidAddition {
    pub name: String,
    pub amount: String,
    pub month: String,
    pub source: AssumptionSourceKey,
    pub note: Option<String>,
}

/// What changes an aid: only the fields given change; a note given as `null` is taken away.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct AidChangeGiven {
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    #[schemars(with = "String")]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    #[schemars(with = "String")]
    pub amount: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    #[schemars(with = "String")]
    pub month: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = AssumptionSourceKey, optional)]
    #[schemars(with = "AssumptionSourceKey")]
    pub source: Option<AssumptionSourceKey>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<String>, optional)]
    pub note: Option<Option<String>>,
}
