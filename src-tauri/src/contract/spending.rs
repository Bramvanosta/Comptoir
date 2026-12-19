//! The wire types of the real spending per supplier (CPT-29.15): the spending of a period and of
//! one supplier, read from the invoices recorded, every figure, share, count and sentence written
//! by the core in the words of the mockup `M5-depenses`. A month travels as `2026-11`.

use rmcp::schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use specta::Type;
use uuid::Uuid;

/// How long the period of the spending is, ending with the month chosen: that month, the three
/// months that end with it, or the twelve.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(crate = "rmcp::schemars")]
pub enum SpendingPeriodGiven {
    Month,
    ThreeMonths,
    TwelveMonths,
}

/// A period as the segmented control "Période" offers it: the month chosen by its name
/// (`Novembre`), `3 mois`, `12 mois`, and whether it is the one read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SpendingPeriodChoice {
    pub period: SpendingPeriodGiven,
    pub shown: String,
    pub is_chosen: bool,
}

/// A month that has an invoice recorded, to choose from: as it travels (`2026-11`), as the first
/// item of "Période" names it (`Novembre`, with its year outside the year of today, `Décembre
/// 2025`), and whether it is the month the period ends with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SpendingMonthChoice {
    pub month: String,
    pub shown: String,
    pub is_chosen: bool,
}

/// A supplier as the list of the spending shows it: its name, its count of invoices in the period
/// (`2 factures`, `aucune facture`), whether it has none, which mutes it, and, with at least one,
/// its share of the period's total drawn on a bar of 100 as a number of SVG (`55.32`) and written
/// (`55,3 %`), `null` while the total is zero, and its amount (`310,50 €`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownSupplierSpending {
    pub supplier_id: Uuid,
    pub name: String,
    pub invoices_shown: String,
    pub has_no_invoice: bool,
    pub share_drawn: Option<String>,
    pub share_shown: Option<String>,
    pub amount_shown: Option<String>,
}

/// The spending of a period as Fournisseurs shows it: the month it ends with and its length, the
/// periods and the months to choose from, the subtitle of the toolbar (`6 fournisseurs, 561,30 €
/// d'achats en novembre`), the title of the section (`Achats de novembre`) and its meta (`hors
/// taxes, d'après 6 factures lues`, without `hors taxes` at a venue not subject to VAT), every
/// supplier, those bought from first, and the total under its heading (`Total`, `561,30 €`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownSpending {
    pub month: String,
    pub period: SpendingPeriodGiven,
    pub periods: Vec<SpendingPeriodChoice>,
    pub months: Vec<SpendingMonthChoice>,
    pub subtitle: String,
    pub title: String,
    pub meta: String,
    pub suppliers: Vec<ShownSupplierSpending>,
    pub total_heading: String,
    pub total_shown: String,
}

/// A line of the inspector of a supplier: its label (`Novembre`, `Beurre doux 82 %`, `Le reste`),
/// what it says beside it (`30 plaques`, `2 articles et PARTICIPATION LIVRAISON`), `null` for
/// nothing, and its amount (`282,00 €`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownSpendingLine {
    pub label: String,
    pub detail: Option<String>,
    pub amount_shown: String,
}

/// The spending of one supplier as its inspector shows it: its header, its name and its note
/// (`Minimum de commande : 60 €`, `null` without one); the title of its figure (`Achats de
/// novembre`), its amount (`310,50 €`) with its unit (`hors taxes`, `null` at a venue not subject
/// to VAT) and its sentence (`2 factures, 55,3 % des achats du mois.`); "Par mois", each month of
/// the period, the month and the two before it for a month, the latest first, and their total
/// (`Sur 3 mois`, `671,50 €`); "Ce qui s'y achète le plus" with its meta (`novembre`), the three
/// articles bought there most with their packs and their amounts, then the rest and the lines of
/// an article gone since, each a line, and what it says when nothing is bought there in the period.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownSpendingOfSupplier {
    pub supplier_id: Uuid,
    pub name: String,
    pub note: Option<String>,
    pub figure_title: String,
    pub amount_shown: String,
    pub unit_shown: Option<String>,
    pub sentence: String,
    pub months_title: String,
    pub months: Vec<ShownSpendingLine>,
    pub months_total: ShownSpendingLine,
    pub bought_most_title: String,
    pub bought_most_meta: String,
    pub bought_most: Vec<ShownSpendingLine>,
    pub nothing_bought_shown: Option<String>,
}
