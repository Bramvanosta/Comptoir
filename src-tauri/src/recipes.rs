//! Recipes composed at the root of the application: its use cases on the stores of SQLite, with
//! what Recipes reads of Purchasing and of Profitability, the identifiers and the actor of every
//! write. What it reads of Profitability: the appliances of the venue its steps use, inside a unit
//! and outside any (`AppliancesOfProfitability`, CPT-11.9), and the channels a recipe is sold on,
//! inside the unit that deletes it or changes its yield (`SalesOfProfitability`, CPT-13.9). What it reads of
//! Purchasing: the article of a component, read through the stores of the unit that adds or
//! changes the component, which keeps the article from deletion until it ends, and the
//! ingredients a recipe is shown with, read by their identifiers outside any unit. Recipes never
//! names Purchasing: an article of Purchasing is restated here in the words of Recipes.
//! The operations of Recipes (`commands`) take its ports, generic over the write unit, so that
//! their tests run them on the stores in memory as well. The actor is composed, never given by a
//! command: the application and the journeys' shell compose the person at the station
//! (`Recipes::of_the_person_at_the_station`).

use std::sync::Arc;

use comptoir_journal::{Actor, ChangeRecorder, Entries, Source, StationId, WriteUnit};
use comptoir_kernel::{Clock, IdGenerator, Name, folded_for_a_search};
use comptoir_profitability::{
    ApplianceRepository as _, RecipeUsingAnAppliance, RecipesUsingAnAppliance,
};
use comptoir_purchasing::{ArticlesByIdentifier, ArticlesKeptFromDeletion};
use comptoir_recipes::{
    Appliance, ApplianceId, ApplianceReading, Appliances, Article, ArticleId, ArticleType,
    ArticleVariant, CategoryReading, CategoryRepository, Ingredient, IngredientReading,
    Ingredients, RecipeAndWhatItHolds, RecipeAndWhatItHoldsReading, RecipeId, RecipeReading,
    RecipeRepository, appliance_ids_of, article_ids_of, link_steps_in_a_unit, nested_recipe_ids_of,
};
use comptoir_sqlite::{Database, SqliteReadUnit, SqliteStores, SqliteWriteUnit};
use uuid::Uuid;

use crate::purchasing::SqliteFailure;
use crate::sales::SalesOfProfitability;
use crate::venue::StepsNamingAnAppliance;

/// An article of Purchasing as a recipe reads it, without its variants: its identifier, its name
/// as it is written, its type, the unit it is dosed in and its icon.
pub(crate) fn as_recipes_read_it(article: &comptoir_purchasing::Article) -> Article {
    let r#type = match article.article_type() {
        comptoir_purchasing::ArticleType::Ingredient => ArticleType::Ingredient,
        comptoir_purchasing::ArticleType::Packaging => ArticleType::Packaging,
        comptoir_purchasing::ArticleType::ResoldAsItIs => ArticleType::ResoldAsItIs,
    };
    Article {
        id: Uuid::from(article.id()).into(),
        name: article.name().value().to_string(),
        r#type,
        unit: article.unit(),
        icon: article.icon(),
        variants: Vec::new(),
    }
}

fn in_purchasing(id: ArticleId) -> comptoir_purchasing::ArticleId {
    Uuid::from(id).into()
}

/// The failure of a read of an article a component keeps from deletion and no store has: a fault
/// of the stores, not of the driver, so a `Decode` error naming the article, as a corrupted row.
fn article_not_kept(id: ArticleId) -> SqliteFailure {
    SqliteFailure::Decode(format!("the article {id} of a component is not kept").into())
}

/// An article of Purchasing as a recipe reads it, with those of the variants given that are its
/// own.
fn with_its_variants(
    article: &comptoir_purchasing::Article,
    variants: &[comptoir_purchasing::Variant],
) -> Article {
    Article {
        variants: variants
            .iter()
            .filter(|variant| variant.article_id() == article.id())
            .map(|variant| ArticleVariant {
                id: Uuid::from(variant.id()).into(),
                name: variant.name().value().to_string(),
            })
            .collect(),
        ..as_recipes_read_it(article)
    }
}

/// The ingredients of the components asked, from the articles of Purchasing found for them and
/// their variants: each once, or the failure of the first asked that no article answers, which
/// only a store kept corrupted meets.
fn ingredients_of(
    ids: &[ArticleId],
    found: &[comptoir_purchasing::Article],
    variants: &[comptoir_purchasing::Variant],
) -> Result<Vec<Ingredient>, SqliteFailure> {
    let read: Vec<Article> = found
        .iter()
        .map(|article| with_its_variants(article, variants))
        .collect();
    if let Some(&missing) = ids.iter().find(|id| !read.iter().any(|a| a.id == **id)) {
        return Err(article_not_kept(missing));
    }
    Ok(read.iter().map(Ingredient::from).collect())
}

/// The articles of Purchasing as a recipe reads them through the stores of a unit on SQLite: under
/// the lock of writing a write unit holds when it writes a component, or as the database was at
/// the first read of a read transaction when a recipe is read at one time
/// (`recipe_and_what_it_holds_in`).
#[derive(Debug, Clone, Copy, Default)]
pub struct IngredientsOfPurchasing;

impl IngredientsOfPurchasing {
    /// The ingredients the components of a recipe are quantities of, each once, in one statement
    /// through `stores`. It fails when an identifier has no article, as
    /// `IngredientsReadFromPurchasing` does.
    pub async fn ingredients_of_components(
        &self,
        stores: &mut SqliteStores,
        ids: &[ArticleId],
    ) -> Result<Vec<Ingredient>, SqliteFailure> {
        let asked: Vec<_> = ids.iter().copied().map(in_purchasing).collect();
        let found =
            ArticlesKeptFromDeletion::find_articles_kept_from_deletion(stores, &asked).await?;
        let variants =
            ArticlesKeptFromDeletion::find_variants_of_articles_kept_from_deletion(stores, &asked)
                .await?;
        ingredients_of(ids, &found, &variants)
    }
}

impl Ingredients<SqliteStores> for IngredientsOfPurchasing {
    type Error = SqliteFailure;

    async fn find_article_kept_from_deletion(
        &self,
        stores: &mut SqliteStores,
        id: ArticleId,
    ) -> Result<Option<Article>, SqliteFailure> {
        let found =
            ArticlesKeptFromDeletion::find_article_kept_from_deletion(stores, in_purchasing(id))
                .await?;
        let Some(found) = found else {
            return Ok(None);
        };
        let variants = ArticlesKeptFromDeletion::find_variants_of_articles_kept_from_deletion(
            stores,
            &[in_purchasing(id)],
        )
        .await?;
        Ok(Some(with_its_variants(&found, &variants)))
    }

    async fn article_of_component(
        &self,
        stores: &mut SqliteStores,
        id: ArticleId,
    ) -> Result<Article, SqliteFailure> {
        let found = self.find_article_kept_from_deletion(stores, id).await?;
        found.ok_or_else(|| article_not_kept(id))
    }

    async fn offer_of_article_kept_from_deletion(
        &self,
        stores: &mut SqliteStores,
        article_id: ArticleId,
        offer_id: comptoir_recipes::OfferId,
    ) -> Result<bool, SqliteFailure> {
        let offer_id: comptoir_purchasing::OfferId = Uuid::from(offer_id).into();
        ArticlesKeptFromDeletion::is_offer_of_article_kept_from_deletion(
            stores,
            in_purchasing(article_id),
            offer_id,
        )
        .await
    }

    async fn variant_of_article_kept_from_deletion(
        &self,
        stores: &mut SqliteStores,
        article_id: ArticleId,
        variant_id: comptoir_recipes::VariantId,
    ) -> Result<bool, SqliteFailure> {
        let variant_id: comptoir_purchasing::VariantId = Uuid::from(variant_id).into();
        ArticlesKeptFromDeletion::is_variant_of_article_kept_from_deletion(
            stores,
            in_purchasing(article_id),
            variant_id,
        )
        .await
    }
}

/// The articles of Purchasing as a recipe shows them beside its components, read by their
/// identifiers outside any unit, through `R`, in one statement.
pub struct IngredientsReadFromPurchasing<'a, R> {
    articles: &'a R,
}

impl<'a, R> IngredientsReadFromPurchasing<'a, R> {
    pub fn new(articles: &'a R) -> Self {
        Self { articles }
    }
}

impl<R> IngredientReading for IngredientsReadFromPurchasing<'_, R>
where
    R: ArticlesByIdentifier<Error = SqliteFailure>,
{
    type Error = SqliteFailure;

    async fn ingredients_of_components(
        &self,
        ids: &[ArticleId],
    ) -> Result<Vec<Ingredient>, SqliteFailure> {
        let asked: Vec<_> = ids.iter().copied().map(in_purchasing).collect();
        let found = self.articles.find_articles_by_ids(&asked).await?;
        let variants = self.articles.find_variants_of_articles(&asked).await?;
        ingredients_of(ids, &found, &variants)
    }
}

/// An appliance of Profitability as a step reads it: its identifier and its name as it is written
/// now.
pub(crate) fn as_a_step_reads_it(appliance: &comptoir_profitability::Appliance) -> Appliance {
    Appliance {
        id: Uuid::from(appliance.id()).into(),
        name: appliance.name().clone(),
    }
}

fn in_profitability(id: ApplianceId) -> comptoir_profitability::ApplianceId {
    Uuid::from(id).into()
}

/// The appliances of the venue the ids name, each once, from every appliance of Profitability; or
/// the failure of the first asked that none answers, which only a store kept corrupted meets: an
/// appliance a step uses is not deleted (CPT-16.20).
fn appliances_named_by<E>(
    ids: &[ApplianceId],
    every_one: &[comptoir_profitability::Appliance],
    fault: impl Fn(String) -> E,
) -> Result<Vec<Appliance>, E> {
    let mut read: Vec<Appliance> = Vec::new();
    for &id in ids {
        if read.iter().any(|appliance| appliance.id == id) {
            continue;
        }
        let found = every_one
            .iter()
            .find(|appliance| appliance.id() == in_profitability(id))
            .ok_or_else(|| fault(format!("the appliance {id} of a step is not kept")))?;
        read.push(as_a_step_reads_it(found));
    }
    Ok(read)
}

/// The appliances of Profitability as Recipes reads them: inside a write unit through its stores
/// (`Appliances`), which keep an appliance from any other change until the unit ends, a name
/// matched as Profitability tells two names apart, without their accents and in lower case; and
/// outside any unit through `R` (`ApplianceReading`), every appliance in one read. Recipes never
/// names Profitability: an appliance is restated here in the words of a step.
pub struct AppliancesOfProfitability<'a, R> {
    reading: &'a R,
}

impl<'a, R> AppliancesOfProfitability<'a, R> {
    /// The appliances, read outside any unit through `reading`.
    pub fn new(reading: &'a R) -> Self {
        Self { reading }
    }

    /// What the appliances are read with outside any unit, as Profitability reads them.
    pub fn reading(&self) -> &'a R {
        self.reading
    }
}

impl<R> Clone for AppliancesOfProfitability<'_, R> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<R> Copy for AppliancesOfProfitability<'_, R> {}

impl<S, R> Appliances<S> for AppliancesOfProfitability<'_, R>
where
    S: comptoir_profitability::ApplianceRepository,
{
    type Error = S::Error;

    async fn find_appliance(
        &self,
        stores: &mut S,
        id: ApplianceId,
    ) -> Result<Option<Appliance>, S::Error> {
        let found = stores
            .find_appliance_for_change(in_profitability(id))
            .await?;
        Ok(found.as_ref().map(as_a_step_reads_it))
    }

    async fn find_appliance_named(
        &self,
        stores: &mut S,
        name: &Name,
    ) -> Result<Option<Appliance>, S::Error> {
        let folded = folded_for_a_search(name.value());
        let every_one = stores.every_appliance_for_change().await?;
        Ok(every_one
            .iter()
            .find(|appliance| appliance.folded_name() == folded)
            .map(as_a_step_reads_it))
    }
}

impl<R> ApplianceReading for AppliancesOfProfitability<'_, R>
where
    R: comptoir_profitability::ApplianceReading<Error = SqliteFailure>,
{
    type Error = SqliteFailure;

    async fn appliances_of_steps(
        &self,
        ids: &[ApplianceId],
    ) -> Result<Vec<Appliance>, SqliteFailure> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let every_one = self.reading.list_appliances().await?;
        appliances_named_by(ids, &every_one, |why| SqliteFailure::Decode(why.into()))
    }
}

/// Recipes and Purchasing on SQLite as the operations of the venue's settings ask them inside their
/// unit: the steps of the recipes that name an appliance, linked to it in the unit that creates or
/// renames it (`link_steps_in_a_unit` of Recipes), the appliance read through the stores of that
/// unit (`AppliancesOfProfitability`), which hold it already; the recipes whose steps use an
/// appliance, read in the unit that deletes it; and the products to sell, a recipe and an article
/// read for a change in the unit that sells or packs them (`crate::sales`).
#[derive(Debug, Clone, Copy, Default)]
pub struct RecipesAndPurchasing;

impl StepsNamingAnAppliance<SqliteStores> for RecipesAndPurchasing {
    type Error = SqliteFailure;

    async fn link_steps_named_as(
        &self,
        stores: &mut SqliteStores,
        entries: &mut Entries,
        appliance: &comptoir_profitability::Appliance,
    ) -> Result<(), SqliteFailure> {
        let id: ApplianceId = Uuid::from(appliance.id()).into();
        let appliances = AppliancesOfProfitability::new(&());
        let linked =
            link_steps_in_a_unit(stores, entries, &appliances, appliance.name(), id).await?;
        // The unit holds the appliance it created or renamed: only a store at fault does not.
        linked
            .map(|_| ())
            .map_err(|refusal| SqliteFailure::Decode(refusal.message.into()))
    }
}

/// The recipes whose steps use an appliance, read for a change in the unit that deletes it
/// (CPT-16.20): every step that has an appliance, through the stores of Recipes in that unit, those
/// of the appliance kept, each recipe once.
impl RecipesUsingAnAppliance<SqliteStores> for RecipesAndPurchasing {
    type Error = SqliteFailure;

    async fn recipes_using_appliance(
        &self,
        stores: &mut SqliteStores,
        id: comptoir_profitability::ApplianceId,
    ) -> Result<Vec<RecipeUsingAnAppliance>, SqliteFailure> {
        let id: ApplianceId = Uuid::from(id).into();
        let steps = stores.steps_with_an_appliance_for_change().await?;
        let mut recipes: Vec<RecipeUsingAnAppliance> = Vec::new();
        for of_a_recipe in steps {
            let uses_it = of_a_recipe
                .step
                .appliance()
                .and_then(|used| used.appliance.appliance_id())
                == Some(id);
            let recipe = RecipeUsingAnAppliance {
                id: Uuid::from(of_a_recipe.recipe.id).into(),
                name: of_a_recipe.recipe.name,
            };
            if uses_it && !recipes.contains(&recipe) {
                recipes.push(recipe);
            }
        }
        Ok(recipes)
    }
}

/// What a recipe is read with, through the stores of one read transaction: the recipe with its
/// components (one statement) and its steps (one), the articles its ingredients are of, as
/// Recipes reads them with their variants (`IngredientsOfPurchasing`, two), and the recipes its
/// components nest (one), each once: five statements whatever the number of its components; and,
/// when a step uses an appliance of the venue, every appliance, its steps' named among them (one).
/// Read through `stores` alone,
/// so that it sees the database as it was at the first read of the transaction.
pub async fn recipe_and_what_it_holds_in(
    stores: &mut SqliteStores,
    id: RecipeId,
) -> Result<Option<RecipeAndWhatItHolds>, SqliteFailure> {
    // Read for a change, as a write unit reads it; in a read transaction it is read as the
    // database was at its first read, and nothing is kept from another unit.
    let Some(recipe) = stores.find_recipe_for_change(id).await? else {
        return Ok(None);
    };
    let ingredients = IngredientsOfPurchasing
        .ingredients_of_components(stores, &article_ids_of(&recipe))
        .await?;
    let nested_recipes = stores
        .nested_recipes_of_components_for_change(&nested_recipe_ids_of(&recipe))
        .await?;
    let ids = appliance_ids_of(&recipe);
    let appliances = if ids.is_empty() {
        Vec::new()
    } else {
        let every_one = stores.every_appliance_for_change().await?;
        appliances_named_by(&ids, &every_one, |why| SqliteFailure::Decode(why.into()))?
    };
    Ok(Some(RecipeAndWhatItHolds {
        recipe,
        ingredients,
        nested_recipes,
        appliances,
    }))
}

/// A recipe and what its components hold on SQLite, read outside any write unit in one read
/// transaction (`recipe_and_what_it_holds_in`), so that a write of the window or of the assistant
/// between its reads is never seen half, as `WhereAnArticleIsUsed` reads where an article is used.
pub struct RecipeReadAtOneTime {
    reads: SqliteReadUnit,
}

impl RecipeReadAtOneTime {
    /// The read of a recipe on the database.
    pub fn on(database: &Database) -> Self {
        Self {
            reads: SqliteReadUnit::new(database.pool().clone()),
        }
    }
}

impl RecipeAndWhatItHoldsReading for RecipeReadAtOneTime {
    type Error = SqliteFailure;

    async fn find_recipe_and_what_it_holds(
        &self,
        id: RecipeId,
    ) -> Result<Option<RecipeAndWhatItHolds>, SqliteFailure> {
        self.reads
            .read(async |stores| recipe_and_what_it_holds_in(stores, id).await)
            .await
    }
}

/// The stores of a unit, as the operations of Recipes write through them.
pub trait RecipesStores<E>: RecipeRepository<Error = E> + CategoryRepository<Error = E> {}

impl<E, S> RecipesStores<E> for S where
    S: RecipeRepository<Error = E> + CategoryRepository<Error = E>
{
}

/// The write unit of Recipes, which also reads the recipes and the categories outside any unit,
/// its failures of one type `E`.
pub trait RecipesUnit<E>:
    WriteUnit<Error = E, Stores: RecipesStores<E>>
    + RecipeReading<Error = E>
    + CategoryReading<Error = E>
{
}

impl<E, U> RecipesUnit<E> for U where
    U: WriteUnit<Error = E, Stores: RecipesStores<E>>
        + RecipeReading<Error = E>
        + CategoryReading<Error = E>
{
}

/// What the operations of Recipes go through: the write unit, the articles of Purchasing read
/// inside it (`ingredients`) and outside any (`ingredient_reading`), a recipe and what it holds
/// read at one time (`recipe_reading`), the appliances of the venue read inside the unit and
/// outside any (`appliances`), where a recipe is sold, read inside the unit that deletes it or
/// changes its yield (`sales`), what gives an identifier, and the actor every write is journaled
/// with.
pub struct RecipesPorts<'a, U, I, R, S, A, C> {
    pub unit: &'a U,
    pub ingredients: &'a I,
    pub ingredient_reading: R,
    pub recipe_reading: S,
    pub appliances: A,
    pub sales: &'a C,
    pub ids: &'a dyn IdGenerator,
    pub actor: &'a Actor,
}

/// Recipes on the database of the station: its write unit, which journals each change with the
/// station, the clock, the identifiers it is given and its actor, the articles of Purchasing
/// read inside a unit and outside any, and the read of a recipe at one time.
pub struct Recipes {
    unit: SqliteWriteUnit,
    recipe_reading: RecipeReadAtOneTime,
    ids: Arc<dyn IdGenerator>,
    actor: Actor,
}

impl Recipes {
    /// Recipes written by the person at the station: the one the application composes, and the
    /// journeys' shell with it.
    pub fn of_the_person_at_the_station(
        database: &Database,
        station: StationId,
        clock: Arc<dyn Clock>,
        ids: Arc<dyn IdGenerator>,
    ) -> Self {
        Self::on(database, station, clock, ids, Actor::Person)
    }

    /// Recipes on the database, each of its writes journaled with `actor`.
    pub fn on(
        database: &Database,
        station: StationId,
        clock: Arc<dyn Clock>,
        ids: Arc<dyn IdGenerator>,
        actor: Actor,
    ) -> Self {
        let recorder = ChangeRecorder::new(clock, Arc::clone(&ids), station);
        Self {
            unit: SqliteWriteUnit::new(database.pool().clone(), recorder),
            recipe_reading: RecipeReadAtOneTime::on(database),
            ids,
            actor,
        }
    }

    /// A write unit of Recipes on the same database whose writes start from `source`, such as a
    /// recipe created from a photo of its sheet (CPT-24.6): the actor stays the one of Recipes.
    pub fn unit_from(&self, source: Source) -> SqliteWriteUnit {
        self.unit.from_source(source)
    }

    /// The actor every write of Recipes is journaled with.
    pub fn actor(&self) -> &Actor {
        &self.actor
    }

    /// What gives the identifiers of the writes of Recipes.
    pub fn ids(&self) -> &dyn IdGenerator {
        self.ids.as_ref()
    }

    /// The ports the operations take.
    pub fn ports(
        &self,
    ) -> RecipesPorts<
        '_,
        SqliteWriteUnit,
        IngredientsOfPurchasing,
        IngredientsReadFromPurchasing<'_, SqliteWriteUnit>,
        &RecipeReadAtOneTime,
        AppliancesOfProfitability<'_, SqliteWriteUnit>,
        SalesOfProfitability,
    > {
        RecipesPorts {
            unit: &self.unit,
            ingredients: &IngredientsOfPurchasing,
            ingredient_reading: IngredientsReadFromPurchasing::new(&self.unit),
            recipe_reading: &self.recipe_reading,
            appliances: AppliancesOfProfitability::new(&self.unit),
            sales: &SalesOfProfitability,
            ids: self.ids.as_ref(),
            actor: &self.actor,
        }
    }
}
