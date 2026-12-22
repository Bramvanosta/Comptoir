//! The wire types of the investments and the financing of the forecast (CPT-27.32): the
//! investments as `Previsionnel-investissements` lists them and one investment's inspector; the
//! own contribution, the loans and the aids and the start as `Previsionnel-financement` draws
//! them, and one loan's inspector with what it costs, each figure and sentence written by the
//! core; and what a person sends, as typed.

use serde::{Deserialize, Serialize};
use specta::Type;

use super::forecast::{AssumptionSourceKey, ForecastLine};
use super::forecast_charges::ChargeValueTone;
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
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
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
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct InvestmentChangeGiven {
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub category: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub low: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub kept: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub high: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = AssumptionSourceKey, optional)]
    pub source: Option<AssumptionSourceKey>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<String>, optional)]
    pub note: Option<Option<String>>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<u32>, optional)]
    pub depreciation_years: Option<Option<u32>>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub vat_rate: Option<String>,
}
