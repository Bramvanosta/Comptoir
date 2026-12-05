//! The wire types of the proposals of components, in the shape of the route of the TypeScript
//! server they replaced (removed in CPT-08.6): every amount exact, never rounded, a ratio as two
//! texts, for the local MCP server; and beside them what the adder shows, written.

use serde::Serialize;
use specta::Type;

use super::articles::{ArticleType, ArticleUnitPrice};
use super::costs::CostUnitPrice;
use super::quantity::{Quantity, Unit};
use super::recipes::{IngredientKind, RecipeKind};

/// An article that is not packaging, which the recipe may take as an ingredient, with the key of
/// its icon, its unit price today at the venue as `read_unit_price_of_article` answers it and
/// written for its reference quantity (`3,20 € / kg`, `null` without a price), whether the recipe
/// already has it among its components, and the units a quantity of it may be typed in, its own
/// first, then every other, whether or not it converts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct IngredientProposal {
    pub kind: IngredientKind,
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub article_type: ArticleType,
    /// The key of its icon in the catalogue of the icons.
    pub icon: String,
    pub unit: Unit,
    pub unit_price: ArticleUnitPrice,
    pub unit_price_shown: Option<String>,
    pub is_in_the_recipe: bool,
    pub units: Vec<Unit>,
}

/// A recipe the recipe may hold without containing itself, as it is listed, with the cost per unit
/// of its yield as `read_recipe_cost` answers it, whether that cost misses nothing (when it does,
/// `costPerUnit` is an at least), that cost written for the reference quantity of the yield, an at
/// least when it misses something (`10,25 € / kg`, `au moins 10,25 € / kg`), whether the recipe
/// already has it among its components, and the units a quantity of it may be typed in, those of
/// the dimension of its yield, the unit of its yield first, as an addition takes them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RecipeProposal {
    pub kind: RecipeKind,
    pub id: String,
    pub name: String,
    pub r#yield: Quantity,
    pub yield_noun: Option<String>,
    pub category_id: Option<String>,
    /// The key of its icon, `layers` or one of the catalogue of the icons.
    pub icon: String,
    pub cost_per_unit: CostUnitPrice,
    pub cost_is_complete: bool,
    pub cost_per_unit_shown: String,
    pub is_in_the_recipe: bool,
    pub units: Vec<Unit>,
}

/// A proposal of a component: an ingredient or a recipe, told apart by `kind`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(untagged)]
pub enum ComponentProposal {
    Ingredient(IngredientProposal),
    Recipe(RecipeProposal),
}

/// The articles, then the recipes, each kind in the order of French and twenty at most: past them,
/// a longer search. Beside them, written, how many there are (`3`), how many recipes (`2`) and
/// ingredients (`1`), as the chips of the adder count them, and the proposals counted as its polite
/// status says them (`3 propositions`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ComponentProposals {
    pub proposals: Vec<ComponentProposal>,
    pub every_shown: String,
    pub recipes_shown: String,
    pub ingredients_shown: String,
    pub proposals_shown: String,
}
