//! Profitability: the material cost of recipes, computed by one pure function over inputs in its
//! own words, as Recipes and Purchasing read them: a line per component, priced or missing with its
//! reason, the total of the batch, its cost per unit of the yield, exact and never rounded, and
//! what the cost misses, one item per article and reason with every path of nested recipes that
//! leads to it. Its application: the use cases that read the cost of one recipe and of every
//! recipe, through the ports of the recipes and the articles to cost, which the app crate composes
//! from Recipes and Purchasing.

mod application;
mod domain;
#[cfg(feature = "test-support")]
pub mod testing;

pub use application::recipe_costs::{
    ArticlesToCost, CostReadFailure, ReadRecipeCostOutcome, RecipeCostPorts, RecipesToCost,
    list_recipe_costs, read_recipe_cost, unknown_recipe_to_cost_message,
};

pub use domain::incomplete_cost::{MissingItem, MissingItemReason, NamedToCost, PathToCost};
pub use domain::material_cost::{
    ArticlePrice, ArticleToCost, ComponentToCost, CostFault, CostLine, DatedPrice, IngredientLine,
    IngredientToCost, LineCost, MaterialCost, MissingCost, NestedRecipeLine, NestedRecipeToCost,
    NoUnitPriceReason, OfferToCost, PricedCost, RecipeToCost, VariantToCost, material_costs_of,
};
pub use domain::{ArticleId, ComponentId, OfferId, RecipeId, VariantId};
