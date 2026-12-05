//! The wire types of the list of recipes as the screen shows it: the filter it sends, and the lines
//! the core answers, ordered, kept and written.

use serde::{Deserialize, Serialize};
use specta::Type;
use uuid::Uuid;

use super::categories::Category;

/// What the list of the recipes keeps: the recipes whose name holds `search`, whatever its
/// accents, its ligatures and the case of its letters, empty for every name; with `toComplete`,
/// only those whose material cost is incomplete; and those of the category `categoryId`, `null`
/// for every category and none. Each is always sent.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RecipeFilter {
    pub search: String,
    pub to_complete: bool,
    // Given, `null` or a category: never left out.
    #[serde(deserialize_with = "Option::deserialize")]
    #[specta(type = Option<Uuid>)]
    pub category_id: Option<Uuid>,
}

/// The material cost per unit of a recipe as its tile shows it: the amount for the reference
/// quantity of its yield (`0,77 €`), that quantity (`/ pièce`), and what the cost misses, the
/// articles without a price then the conversions missing, each counted (`1 ingrédient sans prix,
/// 1 conversion manquante`), `null` for a cost that misses nothing, and the words written before
/// the amount of such a cost (`au moins`), `null` for one that misses nothing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownCostPerUnit {
    pub amount_shown: String,
    pub per_shown: String,
    pub missing_shown: Option<String>,
    pub at_least_shown: Option<String>,
}

/// A recipe as its tile shows it: its name, its batch written (`12 pièces`, `8 parts`, `1,2 kg`),
/// and its material cost per unit, `null` for a recipe created between the read of the recipes and
/// that of their costs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownRecipe {
    pub id: String,
    pub name: String,
    /// The key of its icon, `layers` or one of the catalogue of the icons.
    pub icon: String,
    pub batch_shown: String,
    pub cost: Option<ShownCostPerUnit>,
}

/// A line of the list: a category, `null` for the recipes in no category, the number of the
/// recipes it keeps written (`2 recettes`), and those recipes in the order of French.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LineOfRecipes {
    pub category: Option<Category>,
    pub count_shown: String,
    pub recipes: Vec<ShownRecipe>,
}

/// The chip of a category that holds a recipe, with the number of its recipes written (`4`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CategoryChip {
    pub category: Category,
    pub count_shown: String,
}

/// The chips of the list, whatever the filter keeps: the number of every recipe written (`10`),
/// of the recipes whose cost is incomplete (`1`), and each category that holds a recipe, in the
/// order of the categories.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RecipeChips {
    pub every_shown: String,
    pub to_complete_shown: String,
    pub categories: Vec<CategoryChip>,
}

/// The list of the recipes as a person reads it: the lines its filter keeps, in the order of the
/// categories then the recipes in none, a line kept only with a recipe; `count` the number of every
/// recipe whatever the filter keeps, and written (`10 recettes`); `toCompleteShown` the number of
/// the recipes whose cost is incomplete written (`1`), `null` when none is; `keptShown` the number
/// of the recipes kept written (`4 recettes`), `null` when no filter is used, a search of spaces
/// alone being none; and the chips.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownRecipes {
    pub lines: Vec<LineOfRecipes>,
    pub count: u32,
    pub count_shown: String,
    pub to_complete_shown: Option<String>,
    pub kept_shown: Option<String>,
    pub chips: RecipeChips,
}
