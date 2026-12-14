//! Profitability composed at the root of the application: the recipes and the articles to cost, in
//! its words, read from the use cases of Recipes and Purchasing, the one place where the three
//! contexts meet for a cost. A recipe is read expanded, every recipe in one read of Recipes (the
//! recipes with their components and their steps, then their ingredients); the articles with their unit prices
//! today at the venue in one read of Purchasing (the articles, then the preferred offers with their
//! current prices): as many reads whatever the number of recipes and articles. The reads of the
//! two contexts are not one transaction: a rename between them shows the later name. The
//! appliances its steps use, with their power and their utilisation, are read from Profitability's
//! own store after the recipes (CPT-11.4), in one read, and only when a step uses one: an appliance
//! a step read names was kept before, and one a step uses is not deleted (CPT-16.20), so every
//! one is found.
//!
//! The full costs and the margins (CPT-14.12) read the same recipes and articles, the settings of
//! the venue, its channels, its sales and the venue itself from Profitability's own stores outside
//! any unit (`FullCostsPorts`), and the products sold from Recipes and Purchasing, every recipe and
//! every article in one read each (`ProductsReadFromRecipesAndPurchasing`): as many reads whatever
//! the number of recipes, articles and channels.

use std::collections::HashMap;

use comptoir_kernel::{CalendarDay, StationTime, UnitPrice};
use comptoir_profitability::{
    Appliance, ApplianceId, ApplianceOfAStepToCost, ApplianceReading, ArticlePrice, ArticleToCost,
    ArticleToSell, ArticlesToCost, ChannelReading, ComponentToCost, FixedChargeReading,
    IngredientToCost, KwhPriceReading, NestedRecipeToCost, NoUnitPriceReason, OfferToCost, Product,
    ProductToSell, ProductToSellReading, RecipeId, RecipeToCost, RecipeToSell, RecipesToCost,
    SaleReading, StepApplianceToCost, StepToCost, VariantToCost, VenueReading, WorkSettingReading,
};
use comptoir_purchasing::{
    ArticleReading, ArticleUnitPrice, ArticleWithItsUnitPrice, OfferReading, OfferWithItsUnitPrice,
    ReadUnitPricePorts, VariantWithItsUnitPrice, list_articles,
    list_articles_with_their_unit_prices, list_offers_with_their_unit_prices,
    list_variants_with_their_unit_prices,
};
use comptoir_recipes::{
    ApplianceOfAStep, ExpandedComponent, IngredientReading, ReadRecipeOutcome, ReadRecipePorts,
    RecipeAmongExpanded, RecipeReading, Step, list_expanded_recipes, list_recipes,
    read_expanded_recipe,
};
use uuid::Uuid;

use crate::purchasing::{PurchasingPorts, SqliteFailure};
use crate::recipes::{AppliancesOfProfitability, RecipesPorts};
use crate::sales::type_to_sell;
use crate::venue::VenueSettingsPorts;

/// A component of the expanded read of Recipes, in the words of Profitability.
fn component_to_cost(read: &ExpandedComponent) -> ComponentToCost {
    match read {
        ExpandedComponent::WithNestedRecipeId(read) => {
            ComponentToCost::Recipe(NestedRecipeToCost {
                id: Uuid::from(read.component.id()).into(),
                recipe_id: Uuid::from(read.nested_recipe_id).into(),
                quantity: read.component.quantity().clone(),
                on_demand: read.component.is_on_demand(),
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
                quantity: component.quantity().clone(),
                quantity_bought,
                offer_id: component.offer_id().map(|id| Uuid::from(id).into()),
                variant_id: component.variant_id().map(|id| Uuid::from(id).into()),
                on_demand: component.is_on_demand(),
            })
        }
    }
}

/// The appliances of the venue by their identifiers, as Profitability keeps them.
pub(crate) type AppliancesById = HashMap<ApplianceId, Appliance>;

/// The times of a step of Recipes, in the words of Profitability: its appliance of the venue with
/// its power and its utilisation, found among `appliances`, or its name without an appliance as it
/// is written.
pub(crate) fn step_to_cost(step: &Step, appliances: &AppliancesById) -> StepToCost {
    let appliance = step.appliance().map(|used| StepApplianceToCost {
        appliance: match &used.appliance {
            ApplianceOfAStep::Appliance(id) => {
                let id = ApplianceId::from(Uuid::from(*id));
                // Never missing: the appliances are read after the recipes, and none is deleted.
                let appliance = appliances.get(&id).unwrap_or_else(|| {
                    panic!("Profitability keeps no appliance {id}, which a step uses.")
                });
                ApplianceOfAStepToCost::Appliance(appliance.clone())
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

/// A recipe of the expanded read of Recipes, in the words of Profitability, the appliances its
/// steps use found among `appliances`.
fn recipe_to_cost(recipe: &RecipeAmongExpanded, appliances: &AppliancesById) -> RecipeToCost {
    RecipeToCost {
        steps: recipe
            .steps
            .iter()
            .map(|step| step_to_cost(step, appliances))
            .collect(),
        ..recipe_to_cost_of_its_material(recipe)
    }
}

/// A recipe of the expanded read of Recipes as its material cost alone takes it, in the words of
/// Profitability: without its steps, which the material cost does not read, so that no appliance
/// is read for it.
pub(crate) fn recipe_to_cost_of_its_material(recipe: &RecipeAmongExpanded) -> RecipeToCost {
    RecipeToCost {
        id: Uuid::from(recipe.id).into(),
        name: recipe.name.value().to_string(),
        r#yield: recipe.r#yield.quantity().clone(),
        components: recipe.components.iter().map(component_to_cost).collect(),
        steps: Vec::new(),
    }
}

/// A unit price as Purchasing reads it, in the words of Profitability.
pub(crate) fn price_to_cost(read: &ArticleUnitPrice) -> ArticlePrice {
    match read {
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
    }
}

/// The day of the purchase price a unit price is of, none without one.
pub(crate) fn priced_on(read: &ArticleUnitPrice) -> Option<CalendarDay> {
    read.as_ref().ok().map(|priced| *priced.price.date())
}

/// The articles with their unit prices as Purchasing reads them, in the words of Profitability,
/// each with the unit price at each of its offers and at each of its variants among those given.
pub(crate) fn articles_to_cost(
    articles: &[ArticleWithItsUnitPrice],
    offers: &[OfferWithItsUnitPrice],
    variants: &[VariantWithItsUnitPrice],
) -> Vec<ArticleToCost> {
    let mut offers_of: HashMap<_, Vec<OfferWithItsUnitPrice>> = HashMap::new();
    for offer in offers {
        offers_of
            .entry(offer.article_id)
            .or_default()
            .push(offer.clone());
    }
    let mut variants_of: HashMap<_, Vec<VariantWithItsUnitPrice>> = HashMap::new();
    for variant in variants {
        variants_of
            .entry(variant.variant.article_id())
            .or_default()
            .push(variant.clone());
    }
    articles
        .iter()
        .map(|article| {
            let offers = offers_of.remove(&article.article.id()).unwrap_or_default();
            let variants = variants_of
                .remove(&article.article.id())
                .unwrap_or_default();
            article_to_cost(article, &offers, &variants)
        })
        .collect()
}

/// An article with its unit price as Purchasing reads it, in the words of Profitability, with the
/// unit price at each of its offers and at each of its variants among those given. Its preferred
/// offer converts as the variant it belongs to, when it has one.
fn article_to_cost(
    read: &ArticleWithItsUnitPrice,
    offers: &[OfferWithItsUnitPrice],
    variants: &[VariantWithItsUnitPrice],
) -> ArticleToCost {
    let of_the_preferred = read
        .preferred_offer
        .as_ref()
        .and_then(|preferred| preferred.offer.variant_id())
        .and_then(|id| variants.iter().find(|variant| variant.variant.id() == id));
    ArticleToCost {
        id: Uuid::from(read.article.id()).into(),
        name: read.article.name().value().to_string(),
        price: price_to_cost(&read.unit_price),
        priced_on: priced_on(&read.unit_price),
        offers: offers
            .iter()
            .filter(|offer| offer.article_id == read.article.id())
            .map(|offer| OfferToCost {
                id: Uuid::from(offer.offer_id).into(),
                price: price_to_cost(&offer.unit_price),
                priced_on: priced_on(&offer.unit_price),
                variant_id: offer.variant.map(|variant| Uuid::from(variant.id).into()),
                is_preferred: read
                    .preferred_offer
                    .as_ref()
                    .is_some_and(|preferred| preferred.offer.id() == offer.offer_id),
                is_preferred_in_variant: offer.variant.is_some_and(|variant| variant.is_preferred),
            })
            .collect(),
        conversions: of_the_preferred.map_or_else(
            || read.article.conversions(),
            |variant| variant.as_its_variant.conversions(),
        ),
        variants: variants
            .iter()
            .map(|variant| VariantToCost {
                id: Uuid::from(variant.variant.id()).into(),
                name: variant.variant.name().value().to_string(),
                price: price_to_cost(&variant.unit_price),
                priced_on: priced_on(&variant.unit_price),
                conversions: variant.as_its_variant.conversions(),
            })
            .collect(),
    }
}

/// Whether a step of the recipes uses an appliance of the venue.
fn uses_an_appliance(recipes: &[RecipeAmongExpanded]) -> bool {
    recipes.iter().flat_map(|recipe| &recipe.steps).any(|step| {
        step.appliance()
            .is_some_and(|used| matches!(used.appliance, ApplianceOfAStep::Appliance(_)))
    })
}

/// The appliances the steps of the recipes read use, every appliance of the venue in one read of
/// Profitability's store, none read when no step uses one.
pub(crate) async fn appliances_of<A: ApplianceReading>(
    appliances: &A,
    recipes: &[RecipeAmongExpanded],
) -> Result<AppliancesById, A::Error> {
    if !uses_an_appliance(recipes) {
        return Ok(AppliancesById::new());
    }
    let every_one = appliances.list_appliances().await?;
    Ok(every_one
        .into_iter()
        .map(|appliance| (appliance.id(), appliance))
        .collect())
}

/// The recipes to cost, read through the use cases of Recipes: its recipes outside any unit and
/// the ingredients it asks of Purchasing; then the appliances their steps use, through
/// Profitability's own store.
pub struct RecipesToCostOfRecipes<'a, R, I, A> {
    recipes: &'a R,
    ingredients: &'a I,
    appliances: &'a A,
}

impl<R, I, A> RecipesToCost for RecipesToCostOfRecipes<'_, R, I, A>
where
    R: RecipeReading,
    I: IngredientReading<Error = R::Error>,
    A: ApplianceReading<Error = R::Error>,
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
        let appliances = appliances_of(self.appliances, &read).await?;
        Ok(read
            .iter()
            .map(|recipe| recipe_to_cost(recipe, &appliances))
            .collect())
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
            Ok(expanded) => {
                let appliances = appliances_of(self.appliances, &expanded.recipes).await?;
                Some(
                    expanded
                        .recipes
                        .iter()
                        .map(|recipe| recipe_to_cost(recipe, &appliances))
                        .collect(),
                )
            }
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
        let ports = || ReadUnitPricePorts {
            articles: self.articles,
            offers: self.articles,
            station_time: self.station_time,
        };
        let read = list_articles_with_their_unit_prices(ports()).await?;
        let offers = list_offers_with_their_unit_prices(ports(), &read).await?;
        let variants = list_variants_with_their_unit_prices(ports(), &read, &offers).await?;
        Ok(articles_to_cost(&read, &offers, &variants))
    }
}

/// What the operations of the costs, and the proposals of components, read through: what
/// Purchasing reads its articles and offers with, outside any unit, and the time at the station,
/// which today is read from; what Recipes reads its recipes with, and the ingredients it asks of
/// Purchasing; and what Profitability reads the appliances of the venue with, outside any unit.
/// They write nothing, so they carry no actor.
pub struct CostsPorts<'a, P, R, I, A> {
    pub purchasing: &'a P,
    pub station_time: &'a dyn StationTime,
    pub recipes: &'a R,
    pub ingredient_reading: &'a I,
    pub appliances: &'a A,
}

impl<'a, P, R, I, A> CostsPorts<'a, P, R, I, A> {
    /// The ports of the costs on those of Purchasing and of Recipes, as each context is composed:
    /// the appliances read where Recipes reads those of its steps.
    pub fn of<B, U, C, J, S, D>(
        purchasing: &PurchasingPorts<'a, P, B, U, C>,
        recipes: &'a RecipesPorts<'a, R, J, I, S, AppliancesOfProfitability<'a, A>, D>,
    ) -> Self {
        Self {
            purchasing: purchasing.unit,
            station_time: purchasing.station_time,
            recipes: recipes.unit,
            ingredient_reading: &recipes.ingredient_reading,
            appliances: recipes.appliances.reading(),
        }
    }

    /// The recipes to cost, read from Recipes, their steps' appliances from Profitability.
    pub fn recipes_to_cost(&self) -> RecipesToCostOfRecipes<'a, R, I, A> {
        RecipesToCostOfRecipes {
            recipes: self.recipes,
            ingredients: self.ingredient_reading,
            appliances: self.appliances,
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

/// The stores of the venue as the full costs and the margins read them outside any unit: the fixed
/// charges, the settings of the work, the price of the kWh, the channels, the sales and the venue,
/// all on one error type `E`.
pub trait VenueReadings<E>:
    FixedChargeReading<Error = E>
    + WorkSettingReading<Error = E>
    + KwhPriceReading<Error = E>
    + ChannelReading<Error = E>
    + SaleReading<Error = E>
    + VenueReading<Error = E>
{
}

impl<E, V> VenueReadings<E> for V where
    V: FixedChargeReading<Error = E>
        + WorkSettingReading<Error = E>
        + KwhPriceReading<Error = E>
        + ChannelReading<Error = E>
        + SaleReading<Error = E>
        + VenueReading<Error = E>
{
}

/// The products to sell as the full costs on the channels read them outside any unit, through the
/// use cases of Recipes and Purchasing that list them: every recipe in one read when a recipe is
/// named, every article in one read when an article is, so that the reads do not grow with the
/// products. A product named that neither has is the failure `not_kept` makes: a product sold is
/// never deleted (CPT-13.9), so only a store kept corrupted meets it.
pub struct ProductsReadFromRecipesAndPurchasing<'a, R, P, E> {
    recipes: &'a R,
    articles: &'a P,
    not_kept: fn(String) -> E,
}

impl<R, P, E> ProductToSellReading for ProductsReadFromRecipesAndPurchasing<'_, R, P, E>
where
    R: RecipeReading<Error = E>,
    P: ArticleReading<Error = E>,
{
    type Error = E;

    async fn products_to_sell(&self, products: &[Product]) -> Result<Vec<ProductToSell>, E> {
        let names_a_recipe = products
            .iter()
            .any(|product| matches!(product, Product::Recipe(_)));
        let names_an_article = products
            .iter()
            .any(|product| matches!(product, Product::Article(_)));
        let recipes = if names_a_recipe {
            list_recipes(self.recipes).await?
        } else {
            Vec::new()
        };
        let articles = if names_an_article {
            list_articles(self.articles).await?
        } else {
            Vec::new()
        };
        let mut read: Vec<ProductToSell> = Vec::new();
        for &product in products {
            let found = match product {
                Product::Recipe(id) => recipes
                    .iter()
                    .find(|recipe| Uuid::from(recipe.id) == Uuid::from(id))
                    .map(|recipe| {
                        ProductToSell::Recipe(RecipeToSell {
                            id,
                            name: recipe.name.value().to_string(),
                            yield_unit: recipe.r#yield.quantity().unit(),
                        })
                    }),
                Product::Article(id) => articles
                    .iter()
                    .find(|article| Uuid::from(article.id()) == Uuid::from(id))
                    .map(|article| {
                        ProductToSell::Article(ArticleToSell {
                            id,
                            name: article.name().value().to_string(),
                            article_type: type_to_sell(article.article_type()),
                            unit: article.unit(),
                        })
                    }),
            };
            let Some(found) = found else {
                return Err((self.not_kept)(format!(
                    "the product {} of a sale is not kept",
                    product.said_id()
                )));
            };
            if !read.contains(&found) {
                read.push(found);
            }
        }
        Ok(read)
    }
}

/// What the operations of the full costs and the margins read through: the ports of the costs
/// (Purchasing, Recipes, the appliances and the time at the venue), and the stores of the venue,
/// outside any unit (`venue`). The failure of a product sold that is not kept is `not_kept`. They
/// write nothing, so they carry no actor.
pub struct FullCostsPorts<'a, P, R, I, A, V, E> {
    pub costs: CostsPorts<'a, P, R, I, A>,
    pub venue: &'a V,
    pub not_kept: fn(String) -> E,
}

impl<'a, P, R, I, A, U> FullCostsPorts<'a, P, R, I, A, U, SqliteFailure> {
    /// The ports of the full costs on those of the costs and of the venue as the application
    /// composes them on SQLite.
    pub fn of<L>(costs: CostsPorts<'a, P, R, I, A>, venue: &VenueSettingsPorts<'a, U, L>) -> Self {
        Self {
            costs,
            venue: venue.unit,
            not_kept: |why| SqliteFailure::Decode(why.into()),
        }
    }
}

impl<'a, P, R, I, A, V, E> FullCostsPorts<'a, P, R, I, A, V, E> {
    /// The products to sell, read from Recipes and Purchasing.
    pub fn products_to_sell(&self) -> ProductsReadFromRecipesAndPurchasing<'a, R, P, E> {
        ProductsReadFromRecipesAndPurchasing {
            recipes: self.costs.recipes,
            articles: self.costs.purchasing,
            not_kept: self.not_kept,
        }
    }
}
