//! The material costs of the recipes, read from Recipes and Purchasing through ports in the words of
//! this context, which the app crate composes from their use cases.

use std::fmt;
use std::future::Future;
use std::sync::Arc;

use comptoir_kernel::Refusal;

use crate::domain::RecipeId;
use crate::domain::material_cost::{
    ArticleToCost, CostFault, MaterialCost, RecipeToCost, material_costs_of,
};

/// The recipes to cost, as Recipes reads them, each with the quantity bought of its ingredients.
pub trait RecipesToCost {
    type Error;

    /// Every recipe, each once, in no order that is promised.
    fn every_recipe_to_cost(&self) -> impl Future<Output = Result<Vec<RecipeToCost>, Self::Error>>;

    /// The recipe and every recipe it contains, to any depth, each once, in no order that is
    /// promised; none for an identifier no recipe has.
    fn recipe_to_cost_with_every_recipe_below(
        &self,
        id: RecipeId,
    ) -> impl Future<Output = Result<Option<Vec<RecipeToCost>>, Self::Error>>;
}

/// The articles to cost, as Purchasing reads them: every article with its unit price today at the
/// venue.
pub trait ArticlesToCost {
    type Error;

    fn every_article_to_cost(
        &self,
    ) -> impl Future<Output = Result<Vec<ArticleToCost>, Self::Error>>;
}

/// What the costs of the recipes are read through.
pub struct RecipeCostPorts<'a, R, A> {
    pub recipes: &'a R,
    pub articles: &'a A,
}

/// Why reading the cost of a recipe is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReadRecipeCostOutcome {
    /// `unknown_recipe`: no recipe has the identifier.
    UnknownRecipe,
}

/// Why the costs could not be read: a port failed, or the recipes and the articles it answered
/// cannot be costed, a fault of the ports that Recipes and Purchasing never read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CostReadFailure<E> {
    Reading(E),
    Fault(CostFault),
}

impl<E: fmt::Display> fmt::Display for CostReadFailure<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Reading(error) => error.fmt(formatter),
            Self::Fault(fault) => fault.fmt(formatter),
        }
    }
}

/// The message of the refusal of a recipe no recipe has.
pub fn unknown_recipe_to_cost_message(id: RecipeId) -> String {
    format!("no recipe has the identifier {id}")
}

/// The material cost of the recipe that has an identifier, with what it misses and where, or the
/// refusal of an identifier no recipe has. A missing price is a cost too, incomplete. The articles
/// are not read for a recipe no recipe has.
pub async fn read_recipe_cost<R, A>(
    ports: RecipeCostPorts<'_, R, A>,
    id: RecipeId,
) -> Result<Result<Arc<MaterialCost>, Refusal<ReadRecipeCostOutcome>>, CostReadFailure<R::Error>>
where
    R: RecipesToCost,
    A: ArticlesToCost<Error = R::Error>,
{
    let read = ports.recipes.recipe_to_cost_with_every_recipe_below(id);
    let cost = match read.await.map_err(CostReadFailure::Reading)? {
        None => None,
        Some(recipes) => {
            let articles = ports.articles.every_article_to_cost();
            let articles = articles.await.map_err(CostReadFailure::Reading)?;
            let costs = material_costs_of(&recipes, &articles).map_err(CostReadFailure::Fault)?;
            costs.into_iter().find(|cost| cost.recipe_id == id)
        }
    };
    Ok(cost.ok_or_else(|| Refusal {
        outcome: ReadRecipeCostOutcome::UnknownRecipe,
        message: unknown_recipe_to_cost_message(id),
    }))
}

/// The material cost of every recipe, each with what it misses and where, each recipe computed
/// once however many recipes hold it, in the order Recipes gives them.
pub async fn list_recipe_costs<R, A>(
    ports: RecipeCostPorts<'_, R, A>,
) -> Result<Vec<Arc<MaterialCost>>, CostReadFailure<R::Error>>
where
    R: RecipesToCost,
    A: ArticlesToCost<Error = R::Error>,
{
    let recipes = ports.recipes.every_recipe_to_cost();
    let recipes = recipes.await.map_err(CostReadFailure::Reading)?;
    let articles = ports.articles.every_article_to_cost();
    let articles = articles.await.map_err(CostReadFailure::Reading)?;
    material_costs_of(&recipes, &articles).map_err(CostReadFailure::Fault)
}
