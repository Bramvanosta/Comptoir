//! The wire types of the list of recipes as the screen shows it: the filter it sends, and the lines
//! the core answers, ordered, kept and written.

use serde::{Deserialize, Serialize};
use specta::Type;
use uuid::Uuid;

use super::categories::Category;
use super::full_costs::{ShownRateOfATile, ShownRecipeTile};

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

/// What the list of recipes on a channel keeps (CPT-14.4): the recipes whose name holds `search`,
/// as `RecipeFilter` keeps them; with `toLookAt`, only those to look at on the channel shown (under
/// its target, incomplete, or without a VAT rate); and those of the category `categoryId`, `null`
/// for every category and none. Each is always sent.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RecipeTilesFilter {
    pub search: String,
    pub to_look_at: bool,
    // Given, `null` or a category: never left out.
    #[serde(deserialize_with = "Option::deserialize")]
    #[specta(type = Option<Uuid>)]
    pub category_id: Option<Uuid>,
}

/// A recipe of the list on a channel: its name, its icon, its batch written, and its tile on the
/// channel shown, `null` for a recipe created between the read of the recipes and that of their
/// costs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TileOfARecipe {
    pub id: String,
    pub name: String,
    /// The key of its icon, `layers` or one of the catalogue of the icons.
    pub icon: String,
    pub batch_shown: String,
    pub tile: Option<ShownRecipeTile>,
}

/// A line of the list on a channel: a category, `null` for the recipes in no category, the number
/// of the recipes it keeps written (`4 recettes`), and their tiles in the order of French.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LineOfTiles {
    pub category: Option<Category>,
    pub count_shown: String,
    pub recipes: Vec<TileOfARecipe>,
}

/// A channel the list of recipes can be shown on: its name and its target as the bar of a tile
/// says it (`objectif 40 %`), `null` until typed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ChannelOfTheList {
    pub id: String,
    pub name: String,
    pub target_said: Option<String>,
}

/// A line of the table "Ce qu'il y a dans une tasse" (CPT-14.14), a drink of the category shown in
/// the order of its card: its name and its icon, what is in it (`4 g de thé vert en vrac, 5 g de
/// sucre semoule`, a component on demand left out), its material per cup (`0,16 €`), its working
/// time (`1 min`), its full cost as its tile writes it (`0,66 €`), its price including tax on the
/// channel shown (`4,50 €`, else `Pas vendue ici` or `Sur aucun canal`), and its margin rate there
/// as its tile writes it, `null` where its tile has none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownCup {
    pub recipe_id: String,
    pub name: String,
    /// The key of its icon, `layers` or one of the catalogue of the icons.
    pub icon: String,
    pub in_it_shown: String,
    pub material_shown: String,
    pub working_time_shown: String,
    pub full_cost_shown: String,
    pub price_shown: String,
    pub rate: Option<ShownRateOfATile>,
}

/// The list of recipes on a channel, the home of the application (CPT-14.4): the lines its filter
/// keeps, as `ShownRecipes` keeps them, each recipe with its tile on the channel shown; `count` the
/// number of every recipe, and written (`10 recettes`); what the toolbar says (`10 recettes, 2 à
/// regarder sur Marché`, or of the category chosen alone, `4 recettes d'une tasse` for a category
/// whose recipes all yield one cup); the number of the recipes to look at written (`2`), `null`
/// when none is;
/// the count of the group "À regarder" as the filter keeps it (`2 recettes`), `null` when it keeps
/// none; `keptShown` the number of the recipes kept written, `null` when no filter is used; the
/// channel the tiles are on, the one asked when the core lists it, else the first created, `null`
/// at a station without a channel; every channel in the order they were created; and, for a
/// category chosen whose recipes all yield one cup, the table of what is in each cup it keeps, in
/// the order of the cards, `null` otherwise (CPT-14.14).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RecipeTiles {
    pub lines: Vec<LineOfTiles>,
    pub count: u32,
    pub count_shown: String,
    pub summary_shown: String,
    pub to_look_at_shown: Option<String>,
    pub to_look_at_kept_shown: Option<String>,
    pub kept_shown: Option<String>,
    pub channel: Option<ChannelOfTheList>,
    pub channels: Vec<ChannelOfTheList>,
    pub cups: Option<Vec<ShownCup>>,
}
