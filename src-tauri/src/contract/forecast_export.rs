//! The wire types of the export of the forecast as a workbook (CPT-27.15): the sheet that opens on
//! "Exporter" (`Previsionnel-export`, with a cost missing `Previsionnel-export-incomplet`), what the
//! person chooses on it, and how the export ended.

use serde::{Deserialize, Serialize};
use specta::Type;

use super::forecast_figures::IncompleteCallout;

/// A part of the forecast, a sheet of the workbook (the cash plan its three sheets).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ForecastPartKey {
    Summary,
    Assumptions,
    IncomeStatement,
    CashPlan,
    FinancingPlan,
    BreakEven,
    Investments,
    Loans,
    FullCosts,
}

/// A part offered on the sheet: its name, what it holds, and whether it is checked when the sheet
/// opens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ForecastPartShown {
    pub key: ForecastPartKey,
    pub label: String,
    pub detail: Option<String>,
    pub checked: bool,
}

/// A scenario offered on the sheet, none for the base scenario, checked when the sheet opens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ForecastScenarioShown {
    pub id: Option<String>,
    pub name: String,
    pub checked: bool,
}

/// What the sheet "Exporter le prévisionnel" offers: what a cost missing leaves out, the parts and
/// the scenarios to check. Its title, its text and its buttons are the interface's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownForecastExport {
    pub incomplete: Option<IncompleteCallout>,
    pub parts: Vec<ForecastPartShown>,
    pub scenarios: Vec<ForecastScenarioShown>,
}

/// What the person checked: the parts, in any order, and the scenarios, none for the base.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ForecastExportChoice {
    pub parts: Vec<ForecastPartKey>,
    pub scenarios: Vec<Option<String>>,
}

/// How the export ended: the file written, the save dialog cancelled, nothing written; or the
/// writing failed, which the dialog of the system has said.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum ForecastExported {
    Written { file: String },
    Cancelled,
    Failed { reason: String },
}
