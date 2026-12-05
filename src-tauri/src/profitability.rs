//! Profitability composed at the root of the application: the recipes and the articles to cost, in
//! its words, read from the use cases of Recipes and Purchasing, the one place where the three
//! contexts meet for a cost. A recipe is read expanded, every recipe in one read of Recipes (the
//! recipes with their components and their steps, then their ingredients); the articles with their unit prices
//! today at the venue in one read of Purchasing (the articles, then the preferred offers with their
//! current prices): as many reads whatever the number of recipes and articles. The reads of the
//! two contexts are not one transaction: a rename between them shows the later name.

use comptoir_kernel::{StationTime, UnitPrice};
use comptoir_profitability::{
    ApplianceOfAStepToCost, ArticleToCost, ArticlesToCost, ComponentToCost, IngredientToCost,
    NestedRecipeToCost, NoUnitPriceReason, RecipeId, RecipeToCost, RecipesToCost,
    StepApplianceToCost, StepToCost,
};
use comptoir_purchasing::{
    ArticleReading, ArticleWithItsUnitPrice, OfferReading, ReadUnitPricePorts,
    list_articles_with_their_unit_prices,
};
use comptoir_recipes::{
    ApplianceOfAStep, ExpandedComponent, IngredientReading, ReadRecipeOutcome, ReadRecipePorts,
    RecipeAmongExpanded, RecipeReading, Step, list_expanded_recipes, read_expanded_recipe,
};
use uuid::Uuid;

use crate::purchasing::PurchasingPorts;
use crate::recipes::RecipesPorts;

/// A component of the expanded read of Recipes, in the words of Profitability.
fn component_to_cost(read: &ExpandedComponent) -> ComponentToCost {
    match read {
        ExpandedComponent::WithNestedRecipeId(read) => {
            ComponentToCost::Recipe(NestedRecipeToCost {
                id: Uuid::from(read.component.id()).into(),
                recipe_id: Uuid::from(read.nested_recipe_id).into(),
                quantity: read.component.quantity().clone(),
            })
        }
        ExpandedComponent::WithIngredient(read) => {
            let component = &read.component;
            // Never none: Recipes gives a quantity bought for every ingredient.
            let quantity_bought = component.quantity_bought().unwrap_or_else(|| {
                panic!(
                    "Recipes gives no quantity bought for the ingredient {}.",
                    component.id()
                )
            });
            ComponentToCost::Ingredient(IngredientToCost {
                id: Uuid::from(component.id()).into(),
                article_id: Uuid::from(read.ingredient.id).into(),
                quantity_bought,
            })
        }
    }
}

/// The times of a step of Recipes, in the words of Profitability: its appliance of the venue by
/// its identifier, or its name without an appliance as it is written.
fn step_to_cost(step: &Step) -> StepToCost {
    let appliance = step.appliance().map(|used| StepApplianceToCost {
        appliance: match &used.appliance {
            ApplianceOfAStep::Appliance(id) => {
                ApplianceOfAStepToCost::Appliance(Uuid::from(*id).into())
            }
            ApplianceOfAStep::NameWithoutAnAppliance(name) => {
                ApplianceOfAStepToCost::NameWithoutAnAppliance(name.value().to_string())
            }
        },
        time: used.time,
    });
    StepToCost {
        working_time: step.working_time(),
        appliance,
    }
}

/// A recipe of the expanded read of Recipes, in the words of Profitability.
pub(crate) fn recipe_to_cost(recipe: &RecipeAmongExpanded) -> RecipeToCost {
    RecipeToCost {
        id: Uuid::from(recipe.id).into(),
        name: recipe.name.value().to_string(),
        r#yield: recipe.r#yield.quantity().clone(),
        components: recipe.components.iter().map(component_to_cost).collect(),
        steps: recipe.steps.iter().map(step_to_cost).collect(),
    }
}

/// An article with its unit price as Purchasing reads it, in the words of Profitability.
pub(crate) fn article_to_cost(read: &ArticleWithItsUnitPrice) -> ArticleToCost {
    let price = match &read.unit_price {
        Ok(priced) => Ok(
            UnitPrice::of(&priced.amount, &priced.per).unwrap_or_else(|refusal| {
                panic!(
                    "Purchasing gives a unit price that is none: {}",
                    refusal.message
                )
            }),
        ),
        Err(comptoir_purchasing::NoUnitPriceReason::NoOffer) => Err(NoUnitPriceReason::NoOffer),
        Err(comptoir_purchasing::NoUnitPriceReason::NoPrice) => Err(NoUnitPriceReason::NoPrice),
        Err(comptoir_purchasing::NoUnitPriceReason::PackDoesNotConvert { from, to }) => {
            Err(NoUnitPriceReason::PackDoesNotConvert {
                from: *from,
                to: *to,
            })
        }
    };
    ArticleToCost {
        id: Uuid::from(read.article.id()).into(),
        name: read.article.name().value().to_string(),
        price,
        conversions: read.article.conversions(),
    }
}

/// The recipes to cost, read through the use cases of Recipes: its recipes outside any unit and
/// the ingredients it asks of Purchasing.
pub struct RecipesToCostOfRecipes<'a, R, I> {
    recipes: &'a R,
    ingredients: &'a I,
}

impl<R, I> RecipesToCost for RecipesToCostOfRecipes<'_, R, I>
where
    R: RecipeReading,
    I: IngredientReading<Error = R::Error>,
{
    type Error = R::Error;

    async fn every_recipe_to_cost(&self) -> Result<Vec<RecipeToCost>, R::Error> {
        let read = list_expanded_recipes(ReadRecipePorts {
            recipes: self.recipes,
            ingredients: self.ingredients,
            // The costs take a step's appliance by its identifier: they read no name of one.
            appliances: &(),
        })
        .await?;
        Ok(read.iter().map(recipe_to_cost).collect())
    }

    async fn recipe_to_cost_with_every_recipe_below(
        &self,
        id: RecipeId,
    ) -> Result<Option<Vec<RecipeToCost>>, R::Error> {
        let read = read_expanded_recipe(
            ReadRecipePorts {
                recipes: self.recipes,
                ingredients: self.ingredients,
                appliances: &(),
            },
            Uuid::from(id).into(),
        )
        .await?;
        // A refusal of Recipes is a recipe it does not have, each variant answered here, so that one
        // added fails to compile until it is.
        Ok(match read {
            Ok(expanded) => Some(expanded.recipes.iter().map(recipe_to_cost).collect()),
            Err(refusal) => match refusal.outcome {
                ReadRecipeOutcome::UnknownRecipe => None,
            },
        })
    }
}

/// The articles to cost, read through the use case of Purchasing that lists every article with its
/// unit price today at the venue.
pub struct ArticlesToCostOfPurchasing<'a, A> {
    articles: &'a A,
    station_time: &'a dyn StationTime,
}

impl<A> ArticlesToCost for ArticlesToCostOfPurchasing<'_, A>
where
    A: ArticleReading + OfferReading<Error = <A as ArticleReading>::Error>,
{
    type Error = <A as ArticleReading>::Error;

    async fn every_article_to_cost(&self) -> Result<Vec<ArticleToCost>, Self::Error> {
        let read = list_articles_with_their_unit_prices(ReadUnitPricePorts {
            articles: self.articles,
            offers: self.articles,
            station_time: self.station_time,
        })
        .await?;
        Ok(read.iter().map(article_to_cost).collect())
    }
}

/// What the operations of the costs, and the proposals of components, read through: what
/// Purchasing reads its articles and offers with, outside any unit, and the time at the station,
/// which today is read from; what Recipes reads its recipes with, and the ingredients it asks of
/// Purchasing. They write nothing, so they carry no actor.
pub struct CostsPorts<'a, P, R, I> {
    pub purchasing: &'a P,
    pub station_time: &'a dyn StationTime,
    pub recipes: &'a R,
    pub ingredient_reading: &'a I,
}

impl<'a, P, R, I> CostsPorts<'a, P, R, I> {
    /// The ports of the costs on those of Purchasing and of Recipes, as each context is composed.
    pub fn of<A, U, J, S, L>(
        purchasing: &PurchasingPorts<'a, P, A, U>,
        recipes: &'a RecipesPorts<'a, R, J, I, S, L>,
    ) -> Self {
        Self {
            purchasing: purchasing.unit,
            station_time: purchasing.station_time,
            recipes: recipes.unit,
            ingredient_reading: &recipes.ingredient_reading,
        }
    }

    /// The recipes to cost, read from Recipes.
    pub fn recipes_to_cost(&self) -> RecipesToCostOfRecipes<'a, R, I> {
        RecipesToCostOfRecipes {
            recipes: self.recipes,
            ingredients: self.ingredient_reading,
        }
    }

    /// The articles to cost, read from Purchasing.
    pub fn articles_to_cost(&self) -> ArticlesToCostOfPurchasing<'a, P> {
        ArticlesToCostOfPurchasing {
            articles: self.purchasing,
            station_time: self.station_time,
        }
    }
}
