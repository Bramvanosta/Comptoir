//! Purchasing, Recipes and the appliances of Profitability in memory, composed into the ports of the
//! costs as the application composes them on SQLite (`CostsPorts`): the articles, the suppliers,
//! the offers and their prices kept by Purchasing, the recipes by Recipes, each article told to
//! Recipes as it reads it from Purchasing, the appliances of the venue their steps use, and today
//! at the venue. And the example data set kept that way, with the steps of its recipes or without
//! them, and a port of the stores that counts the reads asked of it (`Counted`), of Purchasing, of
//! Recipes and of the venue's stores of Profitability.

use std::cell::Cell;
use std::collections::HashMap;
use std::sync::Arc;

use comptoir_example_data::{ExampleArticleType, ExampleComponent, ExampleRecipe, example_data};
use comptoir_journal::ChangeRecorder;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{CalendarDay, Name, folded_for_a_search};
use comptoir_lib::profitability::CostsPorts;
use comptoir_profitability::testing::InMemoryAppliances;
use comptoir_profitability::{
    Appliance, ApplianceReading, Channel, ChannelReading, FixedCharge, FixedChargeReading, History,
    KwhPrice, KwhPriceReading, Product, ProductionHours, Sale, SaleReading, TargetHourlyRate,
    Venue, VenueReading, WorkSettingReading,
};
use comptoir_purchasing::testing::{
    InMemoryPurchasing, a_purchase_price, a_supplier, an_article, an_offer,
};
use comptoir_purchasing::{
    Article, ArticleId, ArticleReading, ArticleType, Offer, OfferCounts, OfferId, OfferOfArticle,
    OfferReading, PreferredOfferOfArticle, PurchasePrice, Supplier, SupplierId, Variant,
};
use comptoir_recipes::testing::{
    InMemoryIngredients, InMemoryRecipes, StepBuilder, a_component, a_recipe, a_step,
};
use comptoir_recipes::{
    Category, Ingredient, IngredientReading, ListedRecipe, NamedRecipe, NestedRecipe, Recipe,
    RecipeId, RecipeReading, StepOfARecipe,
};
use uuid::Uuid;

/// What Purchasing, Recipes and the appliances of the venue keep, before they are read.
#[derive(Default)]
pub struct Kept {
    purchasing: InMemoryPurchasing,
    recipes: InMemoryRecipes,
    ingredients: InMemoryIngredients,
    appliances: Vec<Appliance>,
}

/// An article of Purchasing as Recipes reads it.
fn as_recipes_read_it(article: &Article) -> comptoir_recipes::Article {
    let r#type = match article.article_type() {
        ArticleType::Ingredient => comptoir_recipes::ArticleType::Ingredient,
        ArticleType::Packaging => comptoir_recipes::ArticleType::Packaging,
        ArticleType::ResoldAsItIs => comptoir_recipes::ArticleType::ResoldAsItIs,
    };
    comptoir_recipes::Article {
        id: Uuid::from(article.id()).into(),
        name: article.name().value().to_string(),
        r#type,
        unit: article.unit(),
        icon: article.icon(),
        variants: Vec::new(),
    }
}

impl Kept {
    /// The article kept by Purchasing, and told to Recipes as it reads it.
    pub fn holding_article(mut self, article: Article) -> Self {
        self.ingredients = self
            .ingredients
            .holding_article(as_recipes_read_it(&article));
        self.purchasing = self.purchasing.holding_article(article);
        self
    }

    pub fn holding_supplier(mut self, supplier: Supplier) -> Self {
        self.purchasing = self.purchasing.holding_supplier(supplier);
        self
    }

    pub fn holding_offer(mut self, offer: Offer) -> Self {
        self.purchasing = self.purchasing.holding_offer(offer);
        self
    }

    pub fn holding_purchase_price(mut self, price: PurchasePrice) -> Self {
        self.purchasing = self.purchasing.holding_purchase_price(price);
        self
    }

    /// A variant kept by Purchasing: its article is kept.
    pub fn holding_variant(mut self, variant: Variant) -> Self {
        self.purchasing = self.purchasing.holding_variant(variant);
        self
    }

    pub fn holding_recipe(mut self, recipe: &Recipe) -> Self {
        self.recipes = self.recipes.holding_recipe(recipe);
        self
    }

    pub fn holding_category(mut self, category: &Category) -> Self {
        self.recipes = self.recipes.holding_category(category);
        self
    }

    /// An appliance of the venue, kept by Profitability, which a step may use.
    pub fn holding_appliance(mut self, appliance: Appliance) -> Self {
        self.appliances.push(appliance);
        self
    }

    /// What is kept, read on a day at the venue (`2026-11-30`), at noon in UTC, one hour behind it.
    pub fn on(self, day: &str) -> Station {
        let recorder = || {
            ChangeRecorder::new(
                Arc::new(FixedClock::at(time(&format!("{day}T12:00:00Z")))),
                Arc::new(IdsInOrder::default()),
                example_station(),
            )
        };
        Station {
            purchasing: InMemoryWriteUnit::new(self.purchasing, recorder()),
            recipes: InMemoryWriteUnit::new(self.recipes, recorder()),
            ingredients: self.ingredients,
            appliances: InMemoryWriteUnit::new(
                InMemoryAppliances::holding(&self.appliances),
                recorder(),
            ),
            station_time: FixedStationTime::at(time(&format!("{day}T12:00:00Z")), 1),
        }
    }
}

/// Purchasing, Recipes and the appliances of the venue in memory on a day at the venue.
pub struct Station {
    pub purchasing: InMemoryWriteUnit<InMemoryPurchasing>,
    pub recipes: InMemoryWriteUnit<InMemoryRecipes>,
    pub ingredients: InMemoryIngredients,
    pub appliances: InMemoryWriteUnit<InMemoryAppliances>,
    pub station_time: FixedStationTime,
}

impl Station {
    /// The ports of the costs, as `CostsPorts::of` composes them from those of the contexts.
    pub fn ports(
        &self,
    ) -> CostsPorts<
        '_,
        InMemoryWriteUnit<InMemoryPurchasing>,
        InMemoryWriteUnit<InMemoryRecipes>,
        InMemoryIngredients,
        InMemoryWriteUnit<InMemoryAppliances>,
    > {
        CostsPorts {
            purchasing: &self.purchasing,
            station_time: &self.station_time,
            recipes: &self.recipes,
            ingredient_reading: &self.ingredients,
            appliances: &self.appliances,
        }
    }
}

/// The example data set kept by Purchasing and Recipes, its recipes without their categories and
/// their steps, which a cost does not read.
pub fn the_example_set() -> Kept {
    example_set(false)
}

/// The example data set kept by Purchasing and Recipes, its recipes with their steps, each step
/// whose appliance is a name of an appliance of the set linked to it, whatever its accents and the
/// case of its letters, as the loader links them (CPT-14.9): "Four à sole" alone stays a name
/// without an appliance. The appliances are kept by the venue, not here.
pub fn the_example_set_with_its_steps() -> Kept {
    example_set(true)
}

/// The steps of a recipe of the set, linked to the appliances of the set.
fn steps_of(recipe: &ExampleRecipe) -> Vec<StepBuilder> {
    let appliances = example_data().appliances;
    recipe
        .steps
        .iter()
        .zip(1..)
        .map(|(step, at)| {
            let built = a_step().with_id(step.id.into()).saying(step.text).at(at);
            let built = match step.working_time {
                Some(minutes) => built.working(minutes),
                None => built,
            };
            let built = match (step.appliance, step.appliance_time) {
                (Some(name), Some(minutes)) => {
                    let folded = folded_for_a_search(name);
                    match appliances
                        .iter()
                        .find(|appliance| folded_for_a_search(appliance.name) == folded)
                    {
                        Some(appliance) => built.using_the_appliance(appliance.id.into(), minutes),
                        None => built.using(name, minutes),
                    }
                }
                _ => built,
            };
            match step.resting_time {
                Some(minutes) => built.resting(minutes),
                None => built,
            }
        })
        .collect()
}

fn example_set(with_steps: bool) -> Kept {
    let set = example_data();
    let mut kept = Kept::default();
    for supplier in &set.suppliers {
        let built = a_supplier()
            .with_id(supplier.id.into())
            .named(supplier.name);
        let built = match supplier.note {
            Some(note) => built.noted(note),
            None => built,
        };
        kept = kept.holding_supplier(built.build());
    }
    for article in &set.articles {
        let r#type = match article.r#type {
            ExampleArticleType::Ingredient => ArticleType::Ingredient,
            ExampleArticleType::Packaging => ArticleType::Packaging,
            ExampleArticleType::ResoldAsItIs => ArticleType::ResoldAsItIs,
        };
        let built = an_article()
            .with_id(article.id.into())
            .named(article.name)
            .of_type(r#type)
            .dosed_in(article.unit);
        let built = match &article.piece_weight {
            Some(weight) => built.with_piece_weight(weight.clone()),
            None => built,
        };
        kept = kept.holding_article(built.build());
    }
    for offer in &set.offers {
        let built = an_offer()
            .with_id(offer.id.into())
            .of_article(offer.article_id.into())
            .from_supplier(offer.supplier_id.into())
            .packed_by(offer.pack_size.clone())
            .in_a_pack_named(offer.pack_name);
        let built = if offer.is_preferred {
            built.preferred()
        } else {
            built
        };
        kept = kept.holding_offer(built.build());
    }
    for price in &set.purchase_prices {
        let built = a_purchase_price()
            .with_id(price.id.into())
            .of_offer(price.offer_id.into())
            .dated(&price.date.to_string())
            .of(price.amount.clone());
        kept = kept.holding_purchase_price(built.build());
    }
    for recipe in &set.recipes {
        let components = recipe.components.iter().zip(1..).map(|(component, at)| {
            let held = match component {
                ExampleComponent::Ingredient(ingredient) => {
                    let held = a_component().of(ingredient.article_id.into());
                    let held = match &ingredient.loss {
                        Some(loss) => held.losing(loss.clone()),
                        None => held,
                    };
                    if ingredient.on_demand {
                        held.on_demand()
                    } else {
                        held
                    }
                }
                ExampleComponent::Recipe(nested) => {
                    a_component().nesting(nested.nested_recipe_id.into())
                }
            };
            held.with_id(component.id().into())
                .measuring(component.quantity().clone())
                .at(at)
        });
        let built = a_recipe()
            .with_id(recipe.id.into())
            .named(recipe.name)
            .yielding(recipe.r#yield.quantity.clone(), recipe.r#yield.noun)
            .with(components);
        let built = if with_steps {
            built.with_steps(steps_of(recipe))
        } else {
            built
        };
        kept = kept.holding_recipe(&built.build());
    }
    kept
}

/// A port of the stores that counts each read asked of it.
pub struct Counted<'a, T> {
    pub stores: &'a T,
    pub reads: &'a Cell<usize>,
}

impl<T> Counted<'_, T> {
    fn read(&self) -> &T {
        self.reads.set(self.reads.get() + 1);
        self.stores
    }
}

impl<T: ArticleReading> ArticleReading for Counted<'_, T> {
    type Error = T::Error;

    async fn find_article(&self, id: ArticleId) -> Result<Option<Article>, T::Error> {
        self.read().find_article(id).await
    }

    async fn find_article_by_name(&self, name: &Name) -> Result<Option<Article>, T::Error> {
        self.read().find_article_by_name(name).await
    }

    async fn list_articles(&self) -> Result<Vec<Article>, T::Error> {
        self.read().list_articles().await
    }
}

impl<T: OfferCounts> OfferCounts for Counted<'_, T> {
    type Error = T::Error;

    async fn offer_count_of_each_supplier(&self) -> Result<HashMap<SupplierId, usize>, T::Error> {
        self.read().offer_count_of_each_supplier().await
    }
}

impl<T: OfferReading> OfferReading for Counted<'_, T> {
    async fn find_offer(&self, id: OfferId) -> Result<Option<Offer>, T::Error> {
        self.read().find_offer(id).await
    }

    async fn offers_of_article(
        &self,
        article_id: ArticleId,
        today: &CalendarDay,
    ) -> Result<Vec<OfferOfArticle>, T::Error> {
        self.read().offers_of_article(article_id, today).await
    }

    async fn preferred_offers(
        &self,
        today: &CalendarDay,
    ) -> Result<Vec<PreferredOfferOfArticle>, T::Error> {
        self.read().preferred_offers(today).await
    }
    async fn every_offer(&self, today: &CalendarDay) -> Result<Vec<OfferOfArticle>, T::Error> {
        self.read().every_offer(today).await
    }

    async fn variants_of_article(&self, article_id: ArticleId) -> Result<Vec<Variant>, T::Error> {
        self.read().variants_of_article(article_id).await
    }

    async fn every_variant(&self) -> Result<Vec<Variant>, T::Error> {
        self.read().every_variant().await
    }
}

impl<T: RecipeReading> RecipeReading for Counted<'_, T> {
    type Error = T::Error;

    async fn find_recipe(&self, id: RecipeId) -> Result<Option<Recipe>, T::Error> {
        self.read().find_recipe(id).await
    }

    async fn find_recipe_by_name(&self, name: &Name) -> Result<Option<ListedRecipe>, T::Error> {
        self.read().find_recipe_by_name(name).await
    }

    async fn list_recipes(&self) -> Result<Vec<ListedRecipe>, T::Error> {
        self.read().list_recipes().await
    }

    async fn nested_recipes_of_components(
        &self,
        ids: &[RecipeId],
    ) -> Result<Vec<NestedRecipe>, T::Error> {
        self.read().nested_recipes_of_components(ids).await
    }

    async fn find_recipe_and_every_recipe_below(
        &self,
        id: RecipeId,
    ) -> Result<Vec<Recipe>, T::Error> {
        self.read().find_recipe_and_every_recipe_below(id).await
    }

    async fn list_recipes_with_components(&self) -> Result<Vec<Recipe>, T::Error> {
        self.read().list_recipes_with_components().await
    }

    async fn recipes_holding(&self, id: RecipeId) -> Result<Vec<NamedRecipe>, T::Error> {
        self.read().recipes_holding(id).await
    }

    async fn steps_with_an_appliance(&self) -> Result<Vec<StepOfARecipe>, T::Error> {
        self.read().steps_with_an_appliance().await
    }
}

impl<T: IngredientReading> IngredientReading for Counted<'_, T> {
    type Error = T::Error;

    async fn ingredients_of_components(
        &self,
        ids: &[comptoir_recipes::ArticleId],
    ) -> Result<Vec<Ingredient>, T::Error> {
        self.read().ingredients_of_components(ids).await
    }
}

impl<T: ApplianceReading> ApplianceReading for Counted<'_, T> {
    type Error = T::Error;

    async fn list_appliances(&self) -> Result<Vec<Appliance>, T::Error> {
        self.read().list_appliances().await
    }
}

impl<T: FixedChargeReading> FixedChargeReading for Counted<'_, T> {
    type Error = T::Error;

    async fn list_fixed_charges(&self) -> Result<Vec<FixedCharge>, T::Error> {
        self.read().list_fixed_charges().await
    }
}

impl<T: WorkSettingReading> WorkSettingReading for Counted<'_, T> {
    type Error = T::Error;

    async fn target_hourly_rate_history(&self) -> Result<History<TargetHourlyRate>, T::Error> {
        self.read().target_hourly_rate_history().await
    }

    async fn production_hours_history(&self) -> Result<History<ProductionHours>, T::Error> {
        self.read().production_hours_history().await
    }
}

impl<T: KwhPriceReading> KwhPriceReading for Counted<'_, T> {
    type Error = T::Error;

    async fn kwh_price_history(&self) -> Result<History<KwhPrice>, T::Error> {
        self.read().kwh_price_history().await
    }
}

impl<T: ChannelReading> ChannelReading for Counted<'_, T> {
    type Error = T::Error;

    async fn list_channels(&self) -> Result<Vec<Channel>, T::Error> {
        self.read().list_channels().await
    }
}

impl<T: SaleReading> SaleReading for Counted<'_, T> {
    type Error = T::Error;

    async fn sales_on_channel(
        &self,
        channel_id: comptoir_profitability::ChannelId,
    ) -> Result<Vec<Sale>, T::Error> {
        self.read().sales_on_channel(channel_id).await
    }

    async fn sales_of_product(&self, product: Product) -> Result<Vec<Sale>, T::Error> {
        self.read().sales_of_product(product).await
    }

    async fn vat_rates_of_their_own(&self) -> Result<Vec<comptoir_kernel::Ratio>, T::Error> {
        self.read().vat_rates_of_their_own().await
    }
}

impl<T: VenueReading> VenueReading for Counted<'_, T> {
    type Error = T::Error;

    async fn find_venue(&self) -> Result<Option<Venue>, T::Error> {
        self.read().find_venue().await
    }
}
