//! The wire types of the export of the forecast as a workbook (CPT-27.15) and as a PDF dossier
//! (CPT-27.16): the sheet that opens on "Exporter" (`Previsionnel-export`, `Previsionnel-export-pdf`,
//! with a cost missing `Previsionnel-export-incomplet`), what the person chooses on it, and how the
//! export ended.

use rmcp::schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::forecast_figures::IncompleteCallout;

/// A part of the forecast, a sheet of the workbook (the cash plan its three sheets).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Type, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(crate = "rmcp::schemars")]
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

/// A page of the dossier, or the pages that go together under one check: the sales one by one and
/// month by month, the assumptions of the sales and those of the calendar and the charges, the
/// cash plan of the first year, the curve of its account and the years after it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Type, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(crate = "rmcp::schemars")]
pub enum ForecastPageKey {
    Cover,
    Project,
    Sales,
    Assumptions,
    Charges,
    IncomeStatement,
    CashPlan,
    Financing,
    Scenarios,
}

/// A page offered on the tab "Dossier PDF": its name, what it holds, and whether it is checked when
/// the sheet opens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ForecastPageShown {
    pub key: ForecastPageKey,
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

/// What the dossier says of the project, as the tab "Dossier PDF" offers it under "Ta
/// présentation" (`Previsionnel-export-pdf`): the presentation and the four facts as kept, none
/// until written, and what the dossier writes for the activity and the opening without them, which
/// their empty fields say: the sales of the forecast, `salon de thé, marché du samedi`, and its
/// first month open, `février 2027`, none when every month is closed. The labels and the other
/// placeholders are the interface's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ForecastProjectShown {
    pub presentation: Option<String>,
    pub activity: Option<String>,
    pub activity_by_default: String,
    pub place: Option<String>,
    pub opening: Option<String>,
    pub opening_by_default: Option<String>,
    pub status: Option<String>,
}

/// What the sheet "Exporter le prévisionnel" offers: what a cost missing leaves out, said for the
/// workbook and for the dossier, the parts, the pages and the scenarios to check, and what the
/// dossier says of the project. Its title, its text and its buttons are the interface's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownForecastExport {
    pub incomplete: Option<IncompleteCallout>,
    pub incomplete_in_the_dossier: Option<IncompleteCallout>,
    pub project: ForecastProjectShown,
    pub parts: Vec<ForecastPartShown>,
    pub pages: Vec<ForecastPageShown>,
    pub scenarios: Vec<ForecastScenarioShown>,
}

/// What the person checked: the parts, in any order, and the scenarios, none for the base.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ForecastExportChoice {
    pub parts: Vec<ForecastPartKey>,
    pub scenarios: Vec<Option<String>>,
}

/// What the person checked on the tab "Dossier PDF": the pages, in any order, and the scenarios,
/// none for the base, one choice with the workbook's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ForecastDossierChoice {
    pub pages: Vec<ForecastPageKey>,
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
