//! The wire types of the sidebar: the name of the venue under the product's, and under each area
//! its sub-entries with their counts, written by the core whichever area is open.

use serde::Serialize;
use specta::Type;

use super::forecast::ForecastInTheSidebar;
use super::recipe_list::CategoryChip;

/// The name of the venue, `null` while it has none, and the sub-entries of Recettes, of Achats, of
/// Rentabilité and of Prévisionnel with their counts written, read together.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Sidebar {
    pub venue_name: Option<String>,
    pub recipes: RecipesInTheSidebar,
    pub purchasing: PurchasingInTheSidebar,
    pub profitability: ProfitabilityInTheSidebar,
    pub activity: ActivityInTheSidebar,
    /// Under Prévisionnel, its entries once the forecast is started: `null` before.
    pub forecast: Option<ForecastInTheSidebar>,
}

/// Under Recettes: "À regarder" with the number of the recipes to look at on the channel the
/// station shows (under its target, incomplete, or without a VAT rate), or whose full cost is
/// incomplete at a station without a channel, written (`0` for none), then each category, in its order, with its hue, its icon and the number
/// of its recipes written, a category without a recipe included (`0`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RecipesInTheSidebar {
    pub to_look_at_shown: String,
    pub categories: Vec<CategoryChip>,
}

/// Under Achats: the number of the articles and of the suppliers, each written (`15`), and beside
/// "Factures" the number of the invoices to read or to review, written (`2`, `0` for none), where
/// the mockup counts every invoice (G-29.6-1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PurchasingInTheSidebar {
    pub articles_shown: String,
    pub suppliers_shown: String,
    pub invoices_shown: String,
}

/// Under Rentabilité: the number of the channels and of the appliances of the venue, each written
/// (`4`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProfitabilityInTheSidebar {
    pub channels_shown: String,
    pub appliances_shown: String,
}

/// Beside Activité: the number of the requests of the assistant waiting for the person, written
/// (`3`, `0` for none), the pill of the entry (CPT-16.11).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ActivityInTheSidebar {
    pub requests_shown: String,
}
