//! The wire types of the sidebar: under each area its sub-entries with their counts, written by
//! the core whichever area is open.

use serde::Serialize;
use specta::Type;

use super::recipe_list::CategoryChip;

/// The sub-entries of Recettes and of Achats with their counts written, read together.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Sidebar {
    pub recipes: RecipesInTheSidebar,
    pub purchasing: PurchasingInTheSidebar,
}

/// Under Recettes: "À compléter" with the number of the recipes whose material cost is incomplete
/// written (`0` for none), then each category, in its order, with its hue, its icon and the number
/// of its recipes written, a category without a recipe included (`0`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RecipesInTheSidebar {
    pub to_complete_shown: String,
    pub categories: Vec<CategoryChip>,
}

/// Under Achats: the number of the articles and of the suppliers, each written (`15`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PurchasingInTheSidebar {
    pub articles_shown: String,
    pub suppliers_shown: String,
}
