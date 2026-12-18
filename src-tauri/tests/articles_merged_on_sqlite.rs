//! An offer moved and two articles merged on SQLite (CPT-15.10), Purchasing, Recipes and
//! Profitability composed by the app crate in one write unit: what uses an article and the
//! components of an article pointed at another (`WhatUsesAnArticle`), where an article is sold
//! or packaging (`SalesOfProfitability`). First the contract of the components pointed by a merge
//! (`components_contract!`), on a database of its own for each case; then the example data set
//! loaded on SQLite, as the application loads it, where "Beurre doux" is made beside "Beurre doux
//! 82 %". Every name and figure is an example of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::sync::{Arc, Mutex};

use comptoir_example_data::{article_id, example_data, offer_id, recipe_id, supplier_id};
use comptoir_journal::WriteUnit;
use comptoir_journal::{Actor, ChangeRecorder, Entries, Outcome, RecordedEntry, WriteFailure};
use comptoir_kernel::{Conversion, Unit};
use comptoir_lib::adapters::{ShellTime, SystemClock, UuidV7Generator};
use comptoir_lib::commands::{
    add_component_inner, add_offer_inner, change_component_inner, create_article_inner,
    create_recipe_inner, read_recipe_cost_inner,
};
use comptoir_lib::example_data::load_example_data;
use comptoir_lib::profitability::CostsPorts;
use comptoir_lib::purchasing::{Purchasing, WhatUsesAnArticle};
use comptoir_lib::recipes::Recipes;
use comptoir_lib::sales::SalesOfProfitability;
use comptoir_purchasing::testing::ComponentOfRecipe;
use comptoir_purchasing::testing::contract::components::{ComponentsHarness, Held};
use comptoir_purchasing::{
    ArticleComponents, ArticleId, ArticleMerge, ArticleMergeField, ArticleReading,
    ArticleRepository, ArticleUse, ArticleUses, MergeArticlesOutcome, MergeArticlesPorts,
    MergeArticlesRequest, MoveOfferOutcome, MoveOfferPorts, MoveOfferRequest, NamedChannel, Offer,
    OfferId, OfferReading, OfferRepository, PreviewArticleMergeRequest, PreviewOfferMoveRequest,
    PurchasePriceReading, QuantityNotConverting, SupplierRepository, VariantId, merge_articles,
    move_offer, preview_article_merge, preview_offer_move,
};
use comptoir_recipes::testing::a_recipe;
use comptoir_recipes::{
    Component, ComponentContent, ComponentDescription, RecipeReading, RecipeRepository,
};
use comptoir_sqlite::test_database::TestDatabase;
use comptoir_sqlite::testing::one_after_the_other;
use comptoir_sqlite::{SqliteStores, SqliteWriteUnit};
use serde_json::{Value, json};
use support::{arguments, id_of, json_of};
use tokio::sync::oneshot;
use uuid::Uuid;

/// The components pointed by a merge on SQLite: the stores of a database of its own, Recipes
/// keeping the recipes and the components a case holds, pointed and read through the composition
/// of the app crate.
struct SqliteComponents {
    database: TestDatabase,
    unit: SqliteWriteUnit,
    /// The entries the unit that kept what the case holds recorded, which a case does not read.
    held_entries: usize,
}

/// The component a case holds, as Recipes keeps it.
fn component_of(held: &ComponentOfRecipe) -> Component {
    let description = ComponentDescription {
        id: held.id.into(),
        content: ComponentContent::Ingredient {
            article_id: Uuid::from(held.article_id).into(),
        },
        quantity: held.quantity.clone(),
        note: held.note.clone(),
        loss: held.loss.clone(),
        position: i64::from(held.position),
        offer_id: held.offer_id.map(|id| Uuid::from(id).into()),
        variant_id: held.variant_id.map(|id| Uuid::from(id).into()),
        on_demand: held.on_demand,
    };
    Component::define(&description).unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

impl ComponentsHarness for SqliteComponents {
    type Error = sqlx::Error;
    type Stores = SqliteStores;
    type Unit = SqliteWriteUnit;
    type Components = WhatUsesAnArticle;
    type Sales = SalesOfProfitability;

    async fn holding(recorder: ChangeRecorder, held: Held) -> Self {
        let database = TestDatabase::new().await;
        let unit = SqliteWriteUnit::new(database.pool().clone(), recorder);
        let mut recipes: Vec<(Uuid, String)> = Vec::new();
        for component in &held.components {
            let recipe = (
                Uuid::from(component.recipe_id),
                component.recipe_name.clone(),
            );
            if !recipes.contains(&recipe) {
                recipes.push(recipe);
            }
        }
        let keeps = async |stores: &mut SqliteStores, entries: &mut Entries| {
            for supplier in &held.suppliers {
                stores.add_supplier(supplier).await?;
            }
            for article in &held.articles {
                stores.add_article(article).await?;
            }
            for variant in &held.variants {
                stores.add_variant(variant).await?;
            }
            for offer in &held.offers {
                stores.add_offer(offer).await?;
            }
            for (id, name) in &recipes {
                let recipe = a_recipe().with_id((*id).into()).named(name).build();
                stores.add_recipe(&recipe).await?;
            }
            for component in &held.components {
                let recipe_id = Uuid::from(component.recipe_id).into();
                stores
                    .add_component(recipe_id, &component_of(component))
                    .await?;
            }
            entries.record(comptoir_purchasing::testing::contract::an_example_write());
            Ok(Outcome::Commit(()))
        };
        let kept = unit.run(&Actor::Person, keeps).await;
        kept.unwrap_or_else(|e| panic!("what the case holds: {e}"));
        let held_entries = database.recorded().await.len();
        Self {
            database,
            unit,
            held_entries,
        }
    }

    fn unit(&self) -> &SqliteWriteUnit {
        &self.unit
    }

    fn components(&self) -> &WhatUsesAnArticle {
        &WhatUsesAnArticle
    }

    fn sales(&self) -> &SalesOfProfitability {
        &SalesOfProfitability
    }

    async fn components_kept(&self) -> Vec<ComponentOfRecipe> {
        let recipes = self.unit.list_recipes_with_components().await;
        let recipes = recipes.unwrap_or_else(|e| panic!("the recipes: {e}"));
        let mut kept = Vec::new();
        for recipe in &recipes {
            for component in recipe.components() {
                let Some(article_id) = component.article_id() else {
                    continue;
                };
                let position = u32::try_from(component.position());
                kept.push(ComponentOfRecipe {
                    id: component.id().into(),
                    recipe_id: Uuid::from(recipe.id()).into(),
                    recipe_name: recipe.name().value().to_string(),
                    article_id: Uuid::from(article_id).into(),
                    quantity: component.quantity().clone(),
                    note: component.note().map(str::to_string),
                    loss: component.loss().map(|loss| loss.percentage().clone()),
                    offer_id: component.offer_id().map(|id| Uuid::from(id).into()),
                    variant_id: component.variant_id().map(|id| Uuid::from(id).into()),
                    on_demand: component.is_on_demand(),
                    position: position.unwrap_or_else(|e| panic!("a position: {e}")),
                });
            }
        }
        kept.sort_by_key(|component| component.id);
        kept
    }

    async fn recorded(&self) -> Vec<RecordedEntry> {
        let recorded = self.database.recorded().await;
        recorded.into_iter().skip(self.held_entries).collect()
    }
}

mod components {
    use super::SqliteComponents;

    comptoir_purchasing::components_contract!(SqliteComponents, #[tokio::test] async);
}

/// The example data set loaded into a database of the test helper, and Purchasing and Recipes
/// composed on it as the person at the station writes them, on the set's today.
struct LoadedSet {
    database: TestDatabase,
    purchasing: Purchasing,
    recipes: Recipes,
}

impl LoadedSet {
    async fn new() -> Self {
        let database = TestDatabase::new().await;
        let station = database
            .database()
            .station(&UuidV7Generator)
            .await
            .expect("the station");
        let set = example_data();
        load_example_data(database.database(), station, &set)
            .await
            .expect("the set loaded");
        let ShellTime {
            clock,
            station_time,
        } = ShellTime::starting(Some(set.today), SystemClock, database.database())
            .await
            .expect("a noon");
        let purchasing = Purchasing::of_the_person_at_the_station(
            database.database(),
            station,
            Arc::clone(&clock),
            Arc::new(UuidV7Generator),
            station_time,
        );
        let recipes = Recipes::of_the_person_at_the_station(
            database.database(),
            station,
            clock,
            Arc::new(UuidV7Generator),
        );
        Self {
            database,
            purchasing,
            recipes,
        }
    }

    /// "Beurre doux", made beside "Beurre doux 82 %": an ingredient dosed in grams.
    async fn beurre_doux(&self) -> ArticleId {
        let creation = json!({ "name": "Beurre doux", "type": "ingredient", "unit": "gram" });
        let ports = self.purchasing.ports().await;
        let created = create_article_inner(&ports, arguments(creation)).await;
        id_of(&created.expect("the article").id).into()
    }

    /// "Beurre doux" with Laiterie exemple's motte of 5 kg, its only offer, and "Tarte exemple au
    /// beurre doux", which holds 100 g of it: the article, the offer and the recipe.
    async fn beurre_doux_offered_and_held(&self) -> (ArticleId, OfferId, Uuid) {
        let article = self.beurre_doux().await;
        let addition = json!({
            "supplierId": supplier_id::LAITERIE,
            "packSize": { "value": "5", "unit": "kilogram" },
            "packName": "motte",
        });
        let ports = self.purchasing.ports().await;
        let added = add_offer_inner(&ports, Uuid::from(article), arguments(addition)).await;
        let offer = id_of(
            json_of(added.expect("the offer"))["id"]
                .as_str()
                .expect("an id"),
        );
        let creation = json!({
            "name": "Tarte exemple au beurre doux",
            "yield": { "value": "1", "unit": "kilogram" },
        });
        let created = create_recipe_inner(&self.recipes.ports(), arguments(creation)).await;
        let recipe = id_of(&created.expect("the recipe").id);
        let component = json!({
            "articleId": Uuid::from(article),
            "quantity": { "value": "100", "unit": "gram" },
        });
        add_component_inner(&self.recipes.ports(), recipe, arguments(component))
            .await
            .expect("the component");
        (article, offer.into(), recipe)
    }

    /// Moves the offer onto the article, through the composition of the application.
    async fn moving(
        &self,
        offer: OfferId,
        article: ArticleId,
    ) -> Result<Result<Offer, (MoveOfferOutcome, String)>, String> {
        let ports = self.purchasing.ports().await;
        let ports = MoveOfferPorts {
            writes: ports.unit,
            pins: ports.uses,
        };
        let request = MoveOfferRequest {
            offer_id: offer,
            article_id: article,
            variant_id: None::<VariantId>,
            actor: Actor::Person,
        };
        match move_offer(ports, request).await {
            Ok(moved) => Ok(moved.map_err(|refusal| (refusal.outcome, refusal.message))),
            Err(e) => Err(e.to_string()),
        }
    }

    /// Merges the article into the one kept through the unit `writes` and what uses an article
    /// `uses`, where it is sold as the application composes it, the article kept keeping its
    /// preferred offer.
    async fn merging<U, A>(
        &self,
        (writes, uses): (&U, &A),
        merged: ArticleId,
        kept: ArticleId,
    ) -> Result<Result<ArticleMerge, (MergeArticlesOutcome, String)>, WriteFailure<sqlx::Error>>
    where
        U: WriteUnit<Stores = SqliteStores, Error = sqlx::Error>,
        A: ArticleUses<SqliteStores, Error = sqlx::Error>
            + ArticleComponents<SqliteStores, Error = sqlx::Error>,
    {
        let ports = MergeArticlesPorts {
            writes,
            uses,
            sales: &SalesOfProfitability,
        };
        let request = MergeArticlesRequest {
            kept_article_id: kept,
            merged_article_id: merged,
            preferred_offer_id: None,
            actor: Actor::Person,
        };
        let merged = merge_articles(ports, request).await?;
        Ok(merged.map_err(|refusal| (refusal.outcome, refusal.message)))
    }

    /// The articles of the components of the recipe, in the order of their positions.
    async fn articles_of_recipe(&self, recipe: Uuid) -> Vec<Option<Uuid>> {
        let ports = self.recipes.ports();
        let found = ports.unit.find_recipe(recipe.into()).await;
        let found = found.expect("the read").expect("the recipe");
        let components = found.components().iter();
        components
            .map(|component| component.article_id().map(Uuid::from))
            .collect()
    }

    async fn article_kept(&self, id: ArticleId) -> bool {
        let found = self.purchasing.ports().await.unit.find_article(id).await;
        found.expect("the read").is_some()
    }

    async fn article_of_offer(&self, id: OfferId) -> Option<ArticleId> {
        let found = self.purchasing.ports().await.unit.find_offer(id).await;
        found.expect("the read").map(|offer| offer.article_id())
    }

    async fn entries(&self) -> usize {
        self.database.recorded().await.len()
    }

    /// The cost of a recipe as the application reads it.
    async fn cost_of(&self, recipe: Uuid) -> Value {
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        let cost = read_recipe_cost_inner(&CostsPorts::of(&purchasing, &recipes), recipe).await;
        json_of(cost.expect("the cost"))
    }
}

fn beurre_82() -> ArticleId {
    article_id::BEURRE.into()
}

/// Grossiste exemple's carton of 10 kg of "Beurre doux 82 %", not its preferred offer, with two
/// prices.
fn the_carton() -> OfferId {
    offer_id::BEURRE_GROSSISTE.into()
}

/// CPT-15.10 AC2: Grossiste exemple's carton moved onto "Beurre doux", made beside "Beurre doux
/// 82 %": the offer and its two prices are read there, and the material cost of the tart, at the
/// preferred offer of "Beurre doux 82 %", is unchanged.
#[tokio::test]
async fn ac2_the_carton_moved_onto_beurre_doux_with_its_two_prices_the_tart_costing_the_same() {
    let set = LoadedSet::new().await;
    let beurre_doux = set.beurre_doux().await;
    let tart_before = set.cost_of(recipe_id::TARTELETTE).await;

    let moved = set.moving(the_carton(), beurre_doux).await;

    let moved = moved.expect("the unit").expect("the move");
    assert_eq!(moved.article_id(), beurre_doux);
    assert_eq!(set.article_of_offer(the_carton()).await, Some(beurre_doux));
    let prices = set
        .purchasing
        .ports()
        .await
        .unit
        .purchase_prices_of_offer(the_carton())
        .await
        .expect("the prices");
    let mut dates: Vec<String> = prices
        .iter()
        .map(|price| price.date().to_string())
        .collect();
    dates.sort();
    assert_eq!(dates, ["2026-10-20", "2026-12-01"]);
    assert_eq!(set.cost_of(recipe_id::TARTELETTE).await, tart_before);
}

/// What uses an article as the application composes it, which fails once it pointed the
/// components, keeping the recipes that then name the article kept, read in the unit.
#[derive(Default)]
struct FailingOncePointed {
    recipes_pointed: Mutex<Vec<String>>,
}

impl ArticleUses<SqliteStores> for FailingOncePointed {
    type Error = sqlx::Error;

    async fn uses_of(
        &self,
        stores: &mut SqliteStores,
        id: ArticleId,
    ) -> Result<Vec<ArticleUse>, sqlx::Error> {
        WhatUsesAnArticle.uses_of(stores, id).await
    }

    async fn uses_as_an_ingredient(
        &self,
        stores: &mut SqliteStores,
        id: ArticleId,
    ) -> Result<Vec<ArticleUse>, sqlx::Error> {
        WhatUsesAnArticle.uses_as_an_ingredient(stores, id).await
    }

    async fn uses_of_offer(
        &self,
        stores: &mut SqliteStores,
        id: OfferId,
    ) -> Result<Vec<ArticleUse>, sqlx::Error> {
        WhatUsesAnArticle.uses_of_offer(stores, id).await
    }

    async fn uses_of_variant(
        &self,
        stores: &mut SqliteStores,
        id: VariantId,
    ) -> Result<Vec<ArticleUse>, sqlx::Error> {
        WhatUsesAnArticle.uses_of_variant(stores, id).await
    }
}

impl ArticleComponents<SqliteStores> for FailingOncePointed {
    type Error = sqlx::Error;

    async fn quantities_not_converting(
        &self,
        stores: &mut SqliteStores,
        id: ArticleId,
        unit: Unit,
        conversions: &[Conversion],
    ) -> Result<Vec<QuantityNotConverting>, sqlx::Error> {
        WhatUsesAnArticle
            .quantities_not_converting(stores, id, unit, conversions)
            .await
    }

    async fn point_components_at(
        &self,
        stores: &mut SqliteStores,
        entries: &mut Entries,
        from: ArticleId,
        to: ArticleId,
    ) -> Result<(), sqlx::Error> {
        WhatUsesAnArticle
            .point_components_at(stores, entries, from, to)
            .await?;
        let naming = stores.recipes_using_article(Uuid::from(to).into()).await?;
        let names = naming.into_iter().map(|recipe| recipe.name);
        *self.recipes_pointed.lock().expect("the recipes") = names.collect();
        Err(sqlx::Error::Decode(
            "an example of a fault once the components were pointed".into(),
        ))
    }
}

/// CPT-15.10 AC3: "Beurre doux", with its offer and a recipe that holds it, merged into "Beurre
/// doux 82 %": a fault met once the components were pointed keeps nothing of the unit; the merge
/// then ends, the recipe naming the article kept, the offer moved there, "Beurre doux" gone.
#[tokio::test]
async fn ac3_beurre_doux_merged_into_beurre_doux_82_and_a_fault_once_pointed_keeps_nothing() {
    let set = LoadedSet::new().await;
    let (beurre_doux, motte, recipe) = set.beurre_doux_offered_and_held().await;
    let entries_before = set.entries().await;
    let unit = set.purchasing.ports().await.unit;

    let failing = FailingOncePointed::default();
    let failed = set
        .merging((unit, &failing), beurre_doux, beurre_82())
        .await;

    assert!(
        matches!(failed, Err(WriteFailure::Failed(_))),
        "the merge: {failed:?}"
    );
    let pointed = failing.recipes_pointed.lock().expect("the recipes").clone();
    assert!(
        pointed.contains(&"Tarte exemple au beurre doux".to_string()),
        "the components were pointed in the unit: {pointed:?}"
    );
    assert!(set.article_kept(beurre_doux).await);
    assert_eq!(
        set.articles_of_recipe(recipe).await,
        [Some(Uuid::from(beurre_doux))]
    );
    assert_eq!(set.article_of_offer(motte).await, Some(beurre_doux));
    assert_eq!(set.entries().await, entries_before);

    let merged = set
        .merging((unit, &WhatUsesAnArticle), beurre_doux, beurre_82())
        .await;

    let merge = merged.expect("the unit").expect("the merge");
    assert_eq!(merge.recipes_following.len(), 1);
    assert_eq!(
        merge.recipes_following[0].name(),
        "Tarte exemple au beurre doux"
    );
    assert_eq!(
        set.articles_of_recipe(recipe).await,
        [Some(article_id::BEURRE)]
    );
    assert!(!set.article_kept(beurre_doux).await);
    assert_eq!(set.article_of_offer(motte).await, Some(beurre_82()));
}

/// CPT-15.10 AC4: a component of the tart pinned on Grossiste exemple's carton: its move onto
/// "Beurre doux" is refused as `offer_pinned`, naming the tart, and nothing is kept.
#[tokio::test]
async fn ac4_the_carton_pinned_by_the_tart_is_refused_as_offer_pinned_and_nothing_is_kept() {
    let set = LoadedSet::new().await;
    let beurre_doux = set.beurre_doux().await;
    let tart = set
        .recipes
        .ports()
        .unit
        .find_recipe(recipe_id::TARTELETTE.into())
        .await
        .expect("the read")
        .expect("the tart");
    let of_the_butter = tart
        .components()
        .iter()
        .find(|component| component.article_id() == Some(article_id::BEURRE.into()))
        .expect("the butter of the tart");
    let pin = json!({ "offerId": offer_id::BEURRE_GROSSISTE });
    change_component_inner(
        &set.recipes.ports(),
        recipe_id::TARTELETTE,
        Uuid::from(of_the_butter.id()),
        arguments(pin),
    )
    .await
    .expect("the component pinned on the carton");
    let entries_before = set.entries().await;

    let moved = set.moving(the_carton(), beurre_doux).await;

    let refused = moved.expect("the unit").expect_err("the move is refused");
    assert_eq!(
        refused,
        (
            MoveOfferOutcome::OfferPinned {
                uses: vec![ArticleUse::Recipe {
                    id: recipe_id::TARTELETTE.into(),
                    name: "Tartelette citron meringuée".to_string(),
                }],
            },
            "the offer cannot be moved: it is used by the recipe \"Tartelette citron meringuée\""
                .to_string(),
        )
    );
    assert_eq!(set.article_of_offer(the_carton()).await, Some(beurre_82()));
    assert_eq!(set.entries().await, entries_before);
}

/// CPT-15.10 AC4: the lemonade, sold on Commande and on Marché, merged into another article
/// resold as it is: refused as `article_on_a_channel`, naming both, and nothing is kept.
#[tokio::test]
async fn ac4_the_lemonade_sold_on_two_channels_is_refused_as_article_on_a_channel_and_nothing_is_kept()
 {
    let set = LoadedSet::new().await;
    let creation =
        json!({ "name": "Limonade exemple", "type": "resold_as_it_is", "unit": "piece" });
    let created = create_article_inner(&set.purchasing.ports().await, arguments(creation)).await;
    let other: ArticleId = id_of(&created.expect("the article").id).into();
    let lemonade: ArticleId = article_id::LIMONADE.into();
    let entries_before = set.entries().await;
    let unit = set.purchasing.ports().await.unit;

    let merged = set
        .merging((unit, &WhatUsesAnArticle), lemonade, other)
        .await;

    let refused = merged.expect("the unit").expect_err("the merge is refused");
    let channel = |id: Uuid, name: &str| NamedChannel {
        id: id.into(),
        name: name.to_string(),
    };
    // Sold on both, packaging on none: the message says where it is sold alone.
    assert_eq!(
        refused,
        (
            MergeArticlesOutcome::ArticleOnAChannel {
                channels: vec![
                    channel(comptoir_example_data::channel_id::COMMANDE, "Commande"),
                    channel(comptoir_example_data::channel_id::MARCHE, "Marché"),
                ],
            },
            "the article \"Limonade 33 cl\" cannot be merged: it is sold on the channel \
             \"Commande\", the channel \"Marché\""
                .to_string(),
        )
    );
    assert!(set.article_kept(lemonade).await);
    assert_eq!(set.entries().await, entries_before);
}

/// CPT-15.10 AC5: two merges of "Beurre doux" into "Beurre doux 82 %", written by two units on two
/// connections, the first holding the lock of writing until the second asks for it: the first is
/// kept, the second refused as `unknown_article` of the article merged, its unit ending without an
/// error.
#[tokio::test]
async fn ac5_of_two_merges_of_one_article_at_the_same_time_one_is_kept_the_other_refused_as_unknown()
 {
    let set = LoadedSet::new().await;
    let (beurre_doux, _, recipe) = set.beurre_doux_offered_and_held().await;
    let unit = set.purchasing.ports().await.unit;

    let (first, second) = one_after_the_other(
        unit,
        async |holding| {
            set.merging((holding, &WhatUsesAnArticle), beurre_doux, beurre_82())
                .await
        },
        async || {
            set.merging((unit, &WhatUsesAnArticle), beurre_doux, beurre_82())
                .await
        },
    )
    .await;

    assert!(matches!(first, Ok(Ok(_))), "the first merge: {first:?}");
    let refused = second
        .expect("the second unit ends without an error")
        .expect_err("the second merge is refused");
    assert_eq!(
        refused,
        (
            MergeArticlesOutcome::UnknownArticle {
                field: ArticleMergeField::MergedArticleId,
            },
            format!("no article has the identifier {beurre_doux}"),
        )
    );
    assert!(!set.article_kept(beurre_doux).await);
    assert_eq!(
        set.articles_of_recipe(recipe).await,
        [Some(article_id::BEURRE)]
    );
}

/// The write unit of a merge that, once its work ended and before it commits, says so and waits,
/// holding the lock of writing, until the preview read meanwhile has ended: the order of the two
/// is given by signals, never by a delay.
struct WaitingForThePreview<'a> {
    unit: &'a SqliteWriteUnit,
    has_worked: Mutex<Option<oneshot::Sender<()>>>,
    preview_ended: Mutex<Option<oneshot::Receiver<()>>>,
}

impl WriteUnit for WaitingForThePreview<'_> {
    type Stores = SqliteStores;
    type Error = sqlx::Error;

    async fn run<R, W>(&self, actor: &Actor, work: W) -> Result<R, WriteFailure<sqlx::Error>>
    where
        W: AsyncFnOnce(&mut SqliteStores, &mut Entries) -> Result<Outcome<R>, sqlx::Error>,
    {
        let has_worked = self.has_worked.lock().expect("the signal").take();
        let preview_ended = self.preview_ended.lock().expect("the signal").take();
        let waits = async |stores: &mut SqliteStores, entries: &mut Entries| {
            let outcome = work(stores, entries).await;
            if let (Some(has_worked), Some(preview_ended)) = (has_worked, preview_ended) {
                let _ = has_worked.send(());
                let _ = preview_ended.await;
            }
            outcome
        };
        self.unit.run(actor, waits).await
    }
}

/// How long the preview may take before the test says it waited for the lock of writing, which
/// the merge holds until the preview has ended: a guard against a test that never ends, not what
/// orders the two.
const A_PREVIEW_THAT_WAITS: std::time::Duration = std::time::Duration::from_secs(30);

/// CPT-15.10: the preview of a merge on SQLite reads what the merge reads, outside any unit: while
/// the unit of the merge holds the lock of writing, its work done and not yet committed, the
/// preview does not wait for it and reads the database as it was, "Beurre doux" still kept, and
/// answers what the merge then does; it keeps nothing and journals nothing.
#[tokio::test]
async fn the_preview_of_a_merge_reads_outside_any_unit_what_the_merge_does() {
    let set = LoadedSet::new().await;
    let (beurre_doux, _, _) = set.beurre_doux_offered_and_held().await;
    let unit = set.purchasing.ports().await.unit;
    let request = PreviewArticleMergeRequest {
        kept_article_id: beurre_82(),
        merged_article_id: beurre_doux,
        preferred_offer_id: None,
    };
    let previewing = async || {
        let ports = set.purchasing.ports().await;
        let previewed = preview_article_merge(ports.uses_reading, request.clone()).await;
        previewed.expect("the read").expect("the preview")
    };
    let entries_before = set.entries().await;
    let preview_alone = previewing().await;
    assert_eq!(set.entries().await, entries_before);

    let (has_worked, merge_has_worked) = oneshot::channel();
    let (preview_ends, preview_ended) = oneshot::channel();
    let waiting = WaitingForThePreview {
        unit,
        has_worked: Mutex::new(Some(has_worked)),
        preview_ended: Mutex::new(Some(preview_ended)),
    };
    let merging = set.merging((&waiting, &WhatUsesAnArticle), beurre_doux, beurre_82());
    let previewing_meanwhile = async {
        merge_has_worked.await.expect("the merge has worked");
        let previewed = tokio::time::timeout(A_PREVIEW_THAT_WAITS, previewing()).await;
        let _ = preview_ends.send(());
        previewed.expect("the preview did not wait for the lock of writing")
    };
    let (merged, preview_meanwhile) = tokio::join!(merging, previewing_meanwhile);

    let merge = merged.expect("the unit").expect("the merge");
    assert_eq!(preview_alone, merge);
    assert_eq!(preview_meanwhile, merge);
    assert!(!set.article_kept(beurre_doux).await);
}

/// CPT-15.11: the preview of a move on SQLite reads what the move reads, outside any unit: while
/// the unit of the move of the carton onto "Beurre doux" holds the lock of writing, its work done
/// and not yet committed, the preview does not wait for it, reads the carton still on "Beurre doux
/// 82 %" and answers what the move then does; it keeps nothing and journals nothing.
#[tokio::test]
async fn the_preview_of_a_move_reads_outside_any_unit_what_the_move_does() {
    let set = LoadedSet::new().await;
    let beurre_doux = set.beurre_doux().await;
    let request = PreviewOfferMoveRequest {
        offer_id: the_carton(),
        article_id: beurre_doux,
        variant_id: None,
    };
    let previewing = async || {
        let ports = set.purchasing.ports().await;
        let previewed = preview_offer_move(ports.uses_reading, request.clone()).await;
        previewed.expect("the read").expect("the preview")
    };
    let entries_before = set.entries().await;
    let preview_alone = previewing().await;
    assert_eq!(set.entries().await, entries_before);

    let (has_worked, move_has_worked) = oneshot::channel();
    let (preview_ends, preview_ended) = oneshot::channel();
    let ports = set.purchasing.ports().await;
    let waiting = WaitingForThePreview {
        unit: ports.unit,
        has_worked: Mutex::new(Some(has_worked)),
        preview_ended: Mutex::new(Some(preview_ended)),
    };
    let moving = move_offer(
        MoveOfferPorts {
            writes: &waiting,
            pins: ports.uses,
        },
        MoveOfferRequest {
            offer_id: the_carton(),
            article_id: beurre_doux,
            variant_id: None,
            actor: Actor::Person,
        },
    );
    let previewing_meanwhile = async {
        move_has_worked.await.expect("the move has worked");
        let previewed = tokio::time::timeout(A_PREVIEW_THAT_WAITS, previewing()).await;
        let _ = preview_ends.send(());
        previewed.expect("the preview did not wait for the lock of writing")
    };
    let (moved, preview_meanwhile) = tokio::join!(moving, previewing_meanwhile);

    let moved = moved.expect("the unit").expect("the move");
    assert_eq!(preview_alone.offer, moved);
    assert_eq!(preview_meanwhile, preview_alone);
    assert_eq!(preview_meanwhile.from.id(), beurre_82());
    assert_eq!(set.article_of_offer(the_carton()).await, Some(beurre_doux));
}
