//! The contract suites of the ports of Recipes (the recipes, their components, their steps and
//! their categories), written once and run on every adapter: the stores in memory and those of the
//! database. A case is the TypeScript case of the same name (the contract tests of the repositories
//! and of the journaled writes of Recipes, removed in CPT-07.27), its writes inside a unit and its
//! reads outside any, as the use cases do. An adapter gives a harness: empty stores, the unit that
//! writes into them, composed with the clock, the identifiers and the station of the case, where
//! Purchasing keeps the articles a case uses, a failure of its own, and the entries it kept, read
//! back as it stores them. Each case takes a harness of its own, so an adapter of a database gives
//! each its own database. The articles a use case reads through Purchasing are told by the
//! in-memory port of the ingredients on every adapter: the composition with Purchasing is the app
//! crate's.
//!
//! The names of the cases are written once, in the macro of each suite (`recipes_contract!`,
//! `steps_contract!` and the others), which an adapter's test file calls with its harness and the form of
//! its tests: a case added to a suite runs on every adapter.
//!
//! A case "at the same time" starts its units together with `join_all` and proves what they give
//! once all ended. It does not prove that they overlapped: in memory they run one after the other,
//! and the overlap on SQLite is proven by the tests of the SQLite crate that run two units on two
//! connections.

pub mod categories;
pub mod nesting;
pub mod nesting_writes;
pub mod recipe_writes;
pub mod recipes;
pub mod step_and_category_writes;
pub mod step_appliances;
pub mod steps;

use std::marker::PhantomData;
use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, InMemoryFailure, InMemoryWriteUnit};
use comptoir_journal::{
    Actor, ChangeAction, ChangeRecorder, Entries, FieldChange, ObjectChange, Outcome,
    RecordedEntry, WriteFailure, WriteUnit,
};
use comptoir_kernel::{IdGenerator, Unit};
use serde_json::json;
use uuid::Uuid;

use crate::testing::{InMemoryAppliances, InMemoryIngredients, InMemoryRecipes};
use crate::{
    Appliance, ApplianceId, ApplianceReading, Appliances, Article, ArticleId, ArticleType,
    CategoryReading, CategoryRepository, Ingredient, IngredientReading, Ingredients, OfferId,
    RecipeReading, RecipeRepository, VariantId,
};
use comptoir_kernel::Name;

/// What the contract needs of an adapter of the ports of Recipes.
// Test support only, awaited where it is called: no bound on its futures is needed.
#[allow(async_fn_in_trait)]
pub trait RecipesHarness: Sized {
    type Error: std::error::Error + Send + Sync + 'static;
    /// The stores of a unit: the recipes, and the categories a change of a recipe reads.
    type Stores: RecipeRepository<Error = Self::Error> + CategoryRepository<Error = Self::Error>;
    /// The write unit, which also reads the recipes and the categories outside any unit.
    type Unit: WriteUnit<Stores = Self::Stores, Error = Self::Error>
        + RecipeReading<Error = Self::Error>
        + CategoryReading<Error = Self::Error>;

    /// Empty stores, and the unit that writes into them, which makes its entries with `recorder`.
    async fn new(recorder: ChangeRecorder) -> Self;
    fn unit(&self) -> &Self::Unit;
    /// From now on Purchasing keeps the article: a database keeps its row, which the foreign key
    /// of a component asks for.
    async fn keep_article(&self, article: &Article);
    /// From now on Profitability keeps the appliance: a database keeps its row, which the foreign
    /// key of a step asks for.
    async fn keep_appliance(&self, appliance: &Appliance);
    /// A failure of the adapter saying the message, which a work returns to fail its unit.
    fn failure(message: String) -> Self::Error;
    /// The entries kept, in the order of their recording numbers, read back from the store.
    async fn recorded(&self) -> Vec<RecordedEntry>;
}

/// The harness of the stores of Recipes in memory, written through the in-memory write unit of
/// the journal. Purchasing keeps nothing there: the stores in memory ask no article of a component.
pub struct InMemory {
    unit: InMemoryWriteUnit<InMemoryRecipes>,
}

impl RecipesHarness for InMemory {
    type Error = InMemoryFailure;
    type Stores = InMemoryRecipes;
    type Unit = InMemoryWriteUnit<InMemoryRecipes>;

    async fn new(recorder: ChangeRecorder) -> Self {
        Self {
            unit: InMemoryWriteUnit::new(InMemoryRecipes::default(), recorder),
        }
    }

    fn unit(&self) -> &Self::Unit {
        &self.unit
    }

    async fn keep_article(&self, _: &Article) {}

    async fn keep_appliance(&self, _: &Appliance) {}

    fn failure(message: String) -> InMemoryFailure {
        InMemoryFailure(message)
    }

    async fn recorded(&self) -> Vec<RecordedEntry> {
        self.unit.recorded()
    }
}

/// The time of the entries of these cases.
pub const NOW: &str = "2026-03-02T08:30:00.123Z";

/// The identifier of an example object of a case, as the TypeScript writes it: an article (`a`), a
/// recipe (`e`), a component (`7`), a step (`b`) or a category (`c`), each case under a number of
/// its own, then the number of the object. `example_id('e', 4, 1)`.
pub fn example_id(kind: char, case: u32, number: u32) -> Uuid {
    let text = format!("00000000-0000-4000-8000-00000008{kind}{case:02}{number:x}");
    Uuid::parse_str(&text).unwrap_or_else(|e| panic!("the identifier {text}: {e}"))
}

/// A recorder at the time of these cases, on the example station, its entries under the given
/// identifiers.
pub fn recorder(ids: impl IdGenerator + 'static) -> ChangeRecorder {
    ChangeRecorder::new(
        Arc::new(FixedClock::at(time(NOW))),
        Arc::new(ids),
        example_station(),
    )
}

/// Who writes in these cases: an example assistant, with the name it declared.
pub fn an_actor() -> Actor {
    Actor::Assistant {
        name: "Assistant exemple".to_string(),
    }
}

/// The example entry a unit of a repository's case records, since a unit keeps no write without
/// one: those cases read what the repository kept, not the journal.
pub fn an_example_write() -> ObjectChange {
    ObjectChange {
        object_kind: "example-write".to_string(),
        object_id: "contract".to_string(),
        action: ChangeAction::Changed,
        fields: vec![FieldChange::changed("example", json!(0), json!(1))],
    }
}

/// The articles of Purchasing as a use case of a case reads them, inside its unit and outside any:
/// those the case kept, told by the in-memory port of the ingredients, a failure of it said as one
/// of the adapter.
pub struct ToldArticles<H> {
    articles: InMemoryIngredients,
    harness: PhantomData<fn() -> H>,
}

impl<S, H: RecipesHarness> Ingredients<S> for ToldArticles<H> {
    type Error = H::Error;

    async fn find_article_kept_from_deletion(
        &self,
        stores: &mut S,
        id: ArticleId,
    ) -> Result<Option<Article>, H::Error> {
        let found = Ingredients::<S>::find_article_kept_from_deletion(&self.articles, stores, id);
        found.await.map_err(|e| H::failure(e.0))
    }

    async fn article_of_component(
        &self,
        stores: &mut S,
        id: ArticleId,
    ) -> Result<Article, H::Error> {
        let found = Ingredients::<S>::article_of_component(&self.articles, stores, id);
        found.await.map_err(|e| H::failure(e.0))
    }

    async fn offer_of_article_kept_from_deletion(
        &self,
        stores: &mut S,
        article_id: ArticleId,
        offer_id: OfferId,
    ) -> Result<bool, H::Error> {
        let found = Ingredients::<S>::offer_of_article_kept_from_deletion(
            &self.articles,
            stores,
            article_id,
            offer_id,
        );
        found.await.map_err(|e| H::failure(e.0))
    }

    async fn variant_of_article_kept_from_deletion(
        &self,
        stores: &mut S,
        article_id: ArticleId,
        variant_id: VariantId,
    ) -> Result<bool, H::Error> {
        let found = Ingredients::<S>::variant_of_article_kept_from_deletion(
            &self.articles,
            stores,
            article_id,
            variant_id,
        );
        found.await.map_err(|e| H::failure(e.0))
    }
}

impl<H: RecipesHarness> IngredientReading for ToldArticles<H> {
    type Error = H::Error;

    async fn ingredients_of_components(
        &self,
        ids: &[ArticleId],
    ) -> Result<Vec<Ingredient>, H::Error> {
        let found = self.articles.ingredients_of_components(ids);
        found.await.map_err(|e| H::failure(e.0))
    }
}

/// The appliances of the venue as a use case of a case reads them, inside its unit and outside
/// any: those the case kept, told by the in-memory port of the appliances, a failure of it said as
/// one of the adapter.
pub struct ToldAppliances<H> {
    appliances: InMemoryAppliances,
    harness: PhantomData<fn() -> H>,
}

impl<H: RecipesHarness> ToldAppliances<H> {
    /// No appliance: what the cases that write no appliance of the venue read.
    pub fn none() -> Self {
        Self::telling(InMemoryAppliances::default())
    }

    /// The appliances told, which the case keeps (`RecipesHarness::keep_appliance`).
    pub fn telling(appliances: InMemoryAppliances) -> Self {
        Self {
            appliances,
            harness: PhantomData,
        }
    }
}

impl<S, H: RecipesHarness> Appliances<S> for ToldAppliances<H> {
    type Error = H::Error;

    async fn find_appliance(
        &self,
        stores: &mut S,
        id: ApplianceId,
    ) -> Result<Option<Appliance>, H::Error> {
        let found = Appliances::<S>::find_appliance(&self.appliances, stores, id);
        found.await.map_err(|e| H::failure(e.0))
    }

    async fn find_appliance_named(
        &self,
        stores: &mut S,
        name: &Name,
    ) -> Result<Option<Appliance>, H::Error> {
        let found = Appliances::<S>::find_appliance_named(&self.appliances, stores, name);
        found.await.map_err(|e| H::failure(e.0))
    }
}

impl<H: RecipesHarness> ApplianceReading for ToldAppliances<H> {
    type Error = H::Error;

    async fn appliances_of_steps(&self, ids: &[ApplianceId]) -> Result<Vec<Appliance>, H::Error> {
        let found = self.appliances.appliances_of_steps(ids);
        found.await.map_err(|e| H::failure(e.0))
    }
}

/// The two articles of a case kept by Purchasing, "Farine exemple <case>", dosed in grams, and
/// "Oeuf exemple <case>", dosed in pieces, and the ingredients that tell them to a use case.
pub struct ArticlesOfACase<H> {
    pub flour: Article,
    pub egg: Article,
    pub ingredients: ToldArticles<H>,
    /// No appliance of the venue, which the reads of a recipe ask for its steps.
    pub appliances: ToldAppliances<H>,
}

/// Keeps the two articles of a case.
pub async fn articles_of<H: RecipesHarness>(harness: &H, case: u32) -> ArticlesOfACase<H> {
    let article = |number, name: String, unit| Article {
        id: ArticleId::from(example_id('a', case, number)),
        name,
        r#type: ArticleType::Ingredient,
        unit,
        icon: crate::testing::wheat(),
        variants: Vec::new(),
    };
    let flour = article(1, format!("Farine exemple {case}"), Unit::Gram);
    let egg = article(2, format!("Oeuf exemple {case}"), Unit::Piece);
    harness.keep_article(&flour).await;
    harness.keep_article(&egg).await;
    let articles = InMemoryIngredients::default()
        .holding_article(flour.clone())
        .holding_article(egg.clone());
    let ingredients = ToldArticles {
        articles,
        harness: PhantomData,
    };
    ArticlesOfACase {
        flour,
        egg,
        ingredients,
        appliances: ToldAppliances::none(),
    }
}

/// Runs a work of the stores in a unit that commits it with the example entry, and gives what the
/// work gave, or the failure of the unit.
pub async fn tried_in_a_unit<H, R>(
    harness: &H,
    work: impl AsyncFnOnce(&mut H::Stores) -> Result<R, H::Error>,
) -> Result<R, WriteFailure<H::Error>>
where
    H: RecipesHarness,
{
    let actor = an_actor();
    let unit = harness.unit().run(
        &actor,
        async |stores: &mut H::Stores, entries: &mut Entries| {
            let value = work(stores).await?;
            entries.record(an_example_write());
            Ok(Outcome::Commit(value))
        },
    );
    unit.await
}

/// Runs a work of the stores in a unit that commits it with the example entry, and gives what the
/// work gave; panics when the unit fails, as the case cannot go on.
pub async fn in_a_unit<H, R>(
    harness: &H,
    work: impl AsyncFnOnce(&mut H::Stores) -> Result<R, H::Error>,
) -> R
where
    H: RecipesHarness,
{
    let unit = tried_in_a_unit(harness, work).await;
    unit.unwrap_or_else(|e| panic!("the unit: {e}"))
}

/// Runs a read of the stores in a unit that keeps nothing, as a use case reads inside its unit, and
/// gives what it read; panics when the unit fails, as the case cannot go on.
pub async fn read_in_a_unit<H, R>(
    harness: &H,
    work: impl AsyncFnOnce(&mut H::Stores) -> Result<R, H::Error>,
) -> R
where
    H: RecipesHarness,
{
    let actor = an_actor();
    let unit = harness
        .unit()
        .run(&actor, async |stores: &mut H::Stores, _: &mut Entries| {
            Ok(Outcome::Undo(work(stores).await?))
        });
    unit.await.unwrap_or_else(|e| panic!("the read: {e}"))
}

/// Panics with what failed: the case cannot go on.
fn read<T, E: std::fmt::Display>(result: Result<T, E>, what: &str) -> T {
    result.unwrap_or_else(|e| panic!("{what}: {e}"))
}

/// The tests of the cases of a suite, for a harness, in one of two forms: `async` tests under an
/// attribute that runs them (`#[tokio::test] async`), or tests that run each case with a function
/// (`#[test] with at_once`). Called by the macro of each suite, which names its cases.
#[doc(hidden)]
#[macro_export]
macro_rules! __recipes_contract_tests {
    ($suite:ident; [$harness:ty, #[$attr:meta] async]; $($case:ident),* $(,)?) => {
        $(
            #[$attr]
            async fn $case() {
                $crate::testing::contract::$suite::$case::<$harness>().await;
            }
        )*
    };
    ($suite:ident; [$harness:ty, #[$attr:meta] with $run:path]; $($case:ident),* $(,)?) => {
        $(
            #[$attr]
            fn $case() {
                $run($crate::testing::contract::$suite::$case::<$harness>());
            }
        )*
    };
}
