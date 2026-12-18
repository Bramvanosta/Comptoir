//! The contract of the components of the recipes that name an article, pointed at another article
//! by a merge (`ArticleComponents`, CPT-15.16): every field of a component but its article kept,
//! and an entry for each, all kept with the unit or not at all; the recipes that hold an article in
//! a quantity that does not convert to the unit of another (CPT-15.17); then the merge itself, through
//! what uses an article and where it is sold as the adapter composes them. It runs on the stores
//! in memory here, and on SQLite where the app crate composes the port from Recipes (CPT-15.10),
//! whose harness keeps the recipes its components need.

use comptoir_journal::testing::{IdsInOrder, InMemoryWriteUnit};
use comptoir_journal::{
    Actor, ChangeAction, ChangeRecorder, Entries, FieldChange, Outcome, RecordedEntry, WriteUnit,
};
use comptoir_kernel::{Conversion, Dimension, Quantity, Ratio, Unit};
use serde_json::json;

use super::{example_id, recorder};
use crate::testing::{
    ComponentOfRecipe, InMemoryArticleSales, InMemoryArticleUses, InMemoryPurchasing, a_component,
    a_supplier, a_variant, an_article, an_offer,
};
use crate::{
    Article, ArticleComponents, ArticleId, ArticleMerge, ArticleRepository, ArticleSales,
    ArticleUse, ArticleUses, MergeArticlesOutcome, MergeArticlesPorts, MergeArticlesRequest, Offer,
    OfferRepository, Supplier, Variant, merge_articles,
};

/// What the stores of a case hold before it runs: the suppliers, the articles, the offers and the
/// variants first, then the components that name them, their recipes kept as the adapter needs.
pub struct Held {
    pub suppliers: Vec<Supplier>,
    pub articles: Vec<Article>,
    pub offers: Vec<Offer>,
    pub variants: Vec<Variant>,
    pub components: Vec<ComponentOfRecipe>,
}

/// What the contract needs of an adapter of `ArticleComponents`.
// Test support only, awaited where it is called: no bound on its futures is needed.
#[allow(async_fn_in_trait)]
pub trait ComponentsHarness: Sized {
    type Error: std::error::Error + Send + Sync + 'static;
    type Stores: ArticleRepository<Error = Self::Error> + OfferRepository<Error = Self::Error>;
    type Unit: WriteUnit<Stores = Self::Stores, Error = Self::Error>;
    /// What points the components of an article at another, and tells what uses an article, as a
    /// merge asks both.
    type Components: ArticleComponents<Self::Stores, Error = Self::Error>
        + ArticleUses<Self::Stores, Error = Self::Error>;
    /// Where an article is sold or packaging: nowhere in these cases.
    type Sales: ArticleSales<Self::Stores, Error = Self::Error>;

    /// Stores holding what is given, and the unit that writes into them, which makes its entries
    /// with `recorder`.
    async fn holding(recorder: ChangeRecorder, held: Held) -> Self;
    fn unit(&self) -> &Self::Unit;
    fn components(&self) -> &Self::Components;
    fn sales(&self) -> &Self::Sales;
    /// Every component kept, read back as the adapter stores it, in the order of its identifiers.
    async fn components_kept(&self) -> Vec<ComponentOfRecipe>;
    /// The entries kept, in the order of their recording numbers.
    async fn recorded(&self) -> Vec<RecordedEntry>;
}

/// The harness of the components in memory: kept in the stores of Purchasing in memory, pointed by
/// what uses an article in memory.
pub struct InMemoryComponents {
    unit: InMemoryWriteUnit<InMemoryPurchasing>,
    uses: InMemoryArticleUses,
    sales: InMemoryArticleSales,
}

impl ComponentsHarness for InMemoryComponents {
    type Error = comptoir_journal::testing::InMemoryFailure;
    type Stores = InMemoryPurchasing;
    type Unit = InMemoryWriteUnit<InMemoryPurchasing>;
    type Components = InMemoryArticleUses;
    type Sales = InMemoryArticleSales;

    async fn holding(recorder: ChangeRecorder, held: Held) -> Self {
        let mut stores = InMemoryPurchasing::default();
        for supplier in held.suppliers {
            stores = stores.holding_supplier(supplier);
        }
        for article in held.articles {
            stores = stores.holding_article(article);
        }
        for variant in held.variants {
            stores = stores.holding_variant(variant);
        }
        for offer in held.offers {
            stores = stores.holding_offer(offer);
        }
        for component in held.components {
            stores = stores.holding_component(component);
        }
        Self {
            unit: InMemoryWriteUnit::new(stores, recorder),
            uses: InMemoryArticleUses::default(),
            sales: InMemoryArticleSales::default(),
        }
    }

    fn unit(&self) -> &Self::Unit {
        &self.unit
    }

    fn components(&self) -> &Self::Components {
        &self.uses
    }

    fn sales(&self) -> &Self::Sales {
        &self.sales
    }

    async fn components_kept(&self) -> Vec<ComponentOfRecipe> {
        let mut kept = self.unit.stores().components().to_vec();
        kept.sort_by_key(|component| component.id);
        kept
    }

    async fn recorded(&self) -> Vec<RecordedEntry> {
        self.unit.recorded()
    }
}

fn an_actor() -> Actor {
    Actor::Assistant {
        name: "Assistant exemple".to_string(),
    }
}

/// "Beurre exemple", whose components are pointed at "Beurre exemple 82 %", and "Farine exemple",
/// which is left alone.
fn beurre() -> ArticleId {
    example_id(0x6a01).into()
}

fn beurre_82() -> ArticleId {
    example_id(0x6a02).into()
}

fn farine() -> ArticleId {
    example_id(0x6a03).into()
}

/// Two components of "Beurre exemple", every field of each set, one pinned on its offer, the other
/// asking for its variant and on demand, and one of "Farine exemple".
fn held() -> Held {
    let supplier = a_supplier().with_id(example_id(0x6f01).into()).build();
    let articles = [
        (beurre(), "Beurre exemple"),
        (beurre_82(), "Beurre exemple 82 %"),
        (farine(), "Farine exemple"),
    ];
    let articles = articles
        .into_iter()
        .map(|(id, name)| an_article().with_id(id).named(name).build())
        .collect();
    let variant = a_variant()
        .with_id(example_id(0x6e01).into())
        .of_article(beurre())
        .named("Demi-sel")
        .build();
    let offer = an_offer()
        .with_id(example_id(0x6b01).into())
        .of_article(beurre())
        .from_supplier(supplier.id())
        .of_variant(variant.id(), true)
        .preferred()
        .build();
    let pinned = ComponentOfRecipe {
        id: example_id(0x6c01),
        recipe_id: example_id(0x6d01).into(),
        recipe_name: "Tarte exemple".to_string(),
        article_id: beurre(),
        quantity: Quantity::of(30, Unit::Gram),
        note: Some("en pommade".to_string()),
        loss: Some(Ratio::of(5, 1)),
        offer_id: Some(offer.id()),
        variant_id: None,
        on_demand: false,
        position: 2,
    };
    let asking = ComponentOfRecipe {
        id: example_id(0x6c02),
        recipe_id: example_id(0x6d02).into(),
        recipe_name: "Sablé exemple".to_string(),
        article_id: beurre(),
        quantity: Quantity::of(1, Unit::Kilogram),
        note: None,
        loss: None,
        offer_id: None,
        variant_id: Some(variant.id()),
        on_demand: true,
        position: 1,
    };
    let other = ComponentOfRecipe {
        id: example_id(0x6c03),
        article_id: farine(),
        ..a_component()
    };
    Held {
        suppliers: vec![supplier],
        articles,
        offers: vec![offer],
        variants: vec![variant],
        components: vec![pinned, asking, other],
    }
}

/// Points the components of "Beurre exemple" at "Beurre exemple 82 %" in a unit that keeps it, or
/// keeps nothing.
async fn pointed<H: ComponentsHarness>(harness: &H, keeps: bool) {
    let components = harness.components();
    let work = async |stores: &mut H::Stores, entries: &mut Entries| {
        components
            .point_components_at(stores, entries, beurre(), beurre_82())
            .await?;
        Ok(if keeps {
            Outcome::Commit(())
        } else {
            Outcome::Undo(())
        })
    };
    let unit = harness.unit().run(&an_actor(), work).await;
    unit.unwrap_or_else(|e| panic!("the unit: {e}"));
}

pub async fn points_every_component_of_an_article_at_another_keeping_every_other_field_each_with_its_entry<
    H: ComponentsHarness,
>() {
    let harness = H::holding(recorder(IdsInOrder::default()), held()).await;
    let before = harness.components_kept().await;

    pointed(&harness, true).await;

    let expected: Vec<ComponentOfRecipe> = before
        .iter()
        .map(|component| ComponentOfRecipe {
            article_id: if component.article_id == beurre() {
                beurre_82()
            } else {
                component.article_id
            },
            ..component.clone()
        })
        .collect();
    assert_eq!(harness.components_kept().await, expected);
    let pointed_from = FieldChange::changed(
        "articleId",
        json!(beurre().to_string()),
        json!(beurre_82().to_string()),
    );
    let mut entries: Vec<(String, ChangeAction, bool)> = harness
        .recorded()
        .await
        .into_iter()
        .map(|recorded| {
            let entry = recorded.entry;
            let holds_it = entry.fields().contains(&pointed_from);
            (entry.object_id().to_string(), entry.action(), holds_it)
        })
        .collect();
    entries.sort_by(|first, second| first.0.cmp(&second.0));
    assert_eq!(
        entries,
        [
            (example_id(0x6c01).to_string(), ChangeAction::Changed, true),
            (example_id(0x6c02).to_string(), ChangeAction::Changed, true),
        ]
    );
}

pub async fn keeps_no_component_pointed_and_no_entry_when_the_unit_keeps_nothing<
    H: ComponentsHarness,
>() {
    let harness = H::holding(recorder(IdsInOrder::default()), held()).await;
    let before = harness.components_kept().await;

    pointed(&harness, false).await;

    assert_eq!(harness.components_kept().await, before);
    assert_eq!(harness.recorded().await, []);
}

/// "Beurre exemple", one offer of its own, merged into "Beurre exemple 82 %", which has its
/// preferred offer; the tart holds both, the shortbread the first, pinned on its offer.
fn held_for_a_merge() -> Held {
    let supplier = a_supplier().with_id(example_id(0x6f01).into()).build();
    let articles = [
        (beurre(), "Beurre exemple"),
        (beurre_82(), "Beurre exemple 82 %"),
        (farine(), "Farine exemple"),
    ];
    let articles = articles
        .into_iter()
        .map(|(id, name)| an_article().with_id(id).named(name).build())
        .collect();
    let offer = |last, article| {
        an_offer()
            .with_id(example_id(last).into())
            .of_article(article)
            .from_supplier(supplier.id())
            .preferred()
            .build()
    };
    let (merged_offer, kept_offer) = (offer(0x6b01, beurre()), offer(0x6b02, beurre_82()));
    let line = |last, recipe: (u128, &str), article, position| ComponentOfRecipe {
        id: example_id(last),
        recipe_id: example_id(recipe.0).into(),
        recipe_name: recipe.1.to_string(),
        article_id: article,
        position,
        ..a_component()
    };
    let (tart, shortbread) = ((0x6d01, "Tarte exemple"), (0x6d02, "Sablé exemple"));
    let pinned = ComponentOfRecipe {
        offer_id: Some(merged_offer.id()),
        note: Some("en pommade".to_string()),
        loss: Some(Ratio::of(5, 1)),
        ..line(0x6c01, shortbread, beurre(), 1)
    };
    Held {
        suppliers: vec![supplier],
        articles,
        offers: vec![merged_offer, kept_offer],
        variants: Vec::new(),
        components: vec![
            pinned,
            line(0x6c02, tart, beurre(), 1),
            line(0x6c03, tart, beurre_82(), 2),
            line(0x6c04, tart, farine(), 3),
        ],
    }
}

/// CPT-15.10 AC1: merges "Beurre exemple" into "Beurre exemple 82 %": its offer moves there, no
/// longer preferred, the offer of the article kept staying its preferred one, its components name
/// the article kept, every other field of each kept, the one pinned on the offer moved still
/// pinned on it, and the article merged is deleted, each with its entry, all in one unit.
pub async fn merges_an_article_into_another_its_offer_moved_its_components_pointed_and_it_deleted<
    H: ComponentsHarness,
>() {
    let harness = H::holding(recorder(IdsInOrder::default()), held_for_a_merge()).await;
    let before = harness.components_kept().await;

    let ports = MergeArticlesPorts {
        writes: harness.unit(),
        uses: harness.components(),
        sales: harness.sales(),
    };
    let request = MergeArticlesRequest {
        kept_article_id: beurre_82(),
        merged_article_id: beurre(),
        preferred_offer_id: None,
        actor: an_actor(),
    };
    let merged = merge_articles(ports, request).await;
    let merge: ArticleMerge = match merged {
        Ok(Ok(merge)) => merge,
        Ok(Err(refusal)) => panic!("the merge is refused: {}", refusal.message),
        Err(e) => panic!("the merge: {e}"),
    };

    let recipe = |last, name: &str| ArticleUse::Recipe {
        id: example_id(last).into(),
        name: name.to_string(),
    };
    assert_eq!(
        merge.recipes_following,
        [
            recipe(0x6d02, "Sablé exemple"),
            recipe(0x6d01, "Tarte exemple")
        ]
    );
    assert_eq!(
        merge.recipes_holding_both,
        [recipe(0x6d01, "Tarte exemple")]
    );
    let moved: Vec<(String, ArticleId, bool)> = merge
        .offers_moved
        .iter()
        .map(|offer| {
            (
                offer.id().to_string(),
                offer.article_id(),
                offer.is_preferred(),
            )
        })
        .collect();
    assert_eq!(
        moved,
        [(example_id(0x6b01).to_string(), beurre_82(), false)]
    );
    assert_eq!(
        merge.preferred_offer.map(|offer| offer.id().to_string()),
        Some(example_id(0x6b02).to_string())
    );

    let expected: Vec<ComponentOfRecipe> = before
        .iter()
        .map(|component| ComponentOfRecipe {
            article_id: if component.article_id == beurre() {
                beurre_82()
            } else {
                component.article_id
            },
            ..component.clone()
        })
        .collect();
    assert_eq!(harness.components_kept().await, expected);
    let read = async |stores: &mut H::Stores, _: &mut Entries| {
        let merged = stores.find_article_for_change(beurre()).await?;
        let mut kept = stores.list_offers_of_article(beurre_82()).await?;
        kept.sort_by_key(|offer| offer.id().to_string());
        let kept: Vec<(String, bool)> = kept
            .iter()
            .map(|offer| (offer.id().to_string(), offer.is_preferred()))
            .collect();
        Ok(Outcome::Undo((merged, kept)))
    };
    let read = harness.unit().run(&an_actor(), read).await;
    let (merged, kept) = read.unwrap_or_else(|e| panic!("the articles read: {e}"));
    assert_eq!(merged, None);
    assert_eq!(
        kept,
        [
            (example_id(0x6b01).to_string(), false),
            (example_id(0x6b02).to_string(), true),
        ]
    );
    let entries: Vec<(String, ChangeAction)> = harness
        .recorded()
        .await
        .into_iter()
        .map(|recorded| {
            let entry = recorded.entry;
            (entry.object_id().to_string(), entry.action())
        })
        .collect();
    assert_eq!(
        entries,
        [
            (example_id(0x6b01).to_string(), ChangeAction::Changed),
            (example_id(0x6c01).to_string(), ChangeAction::Changed),
            (example_id(0x6c02).to_string(), ChangeAction::Changed),
            (beurre().to_string(), ChangeAction::Deleted),
        ]
    );
}

/// "Oeufs exemple", counted in pieces, and "Oeufs entiers exemple", dosed by mass without the
/// weight of a piece.
fn oeufs() -> ArticleId {
    example_id(0x6a04).into()
}

fn oeufs_entiers() -> ArticleId {
    example_id(0x6a05).into()
}

/// "Oeufs exemple" in the omelette as 2 pieces, in the flan as 1 piece twice, in the custard as
/// 1 litre and in the crêpes as 100 g, and "Farine exemple" in the crêpes as 3 pieces.
fn held_with_eggs() -> Held {
    let articles = vec![
        an_article()
            .with_id(oeufs())
            .named("Oeufs exemple")
            .dosed_in(Unit::Piece)
            .with_piece_weight(Quantity::of(50, Unit::Gram))
            .with_litre_weight(Quantity::of(1030, Unit::Gram))
            .build(),
        an_article()
            .with_id(oeufs_entiers())
            .named("Oeufs entiers exemple")
            .dosed_in(Unit::Gram)
            .build(),
        an_article()
            .with_id(farine())
            .named("Farine exemple")
            .build(),
    ];
    let line = |last, recipe: (u128, &str), article, quantity, position| ComponentOfRecipe {
        id: example_id(last),
        recipe_id: example_id(recipe.0).into(),
        recipe_name: recipe.1.to_string(),
        article_id: article,
        quantity,
        position,
        ..a_component()
    };
    let omelette = (0x6d03, "Omelette exemple");
    let flan = (0x6d04, "Flan exemple");
    let custard = (0x6d05, "Crème exemple");
    let crepes = (0x6d06, "Crêpes exemple");
    let pieces = |n| Quantity::of(n, Unit::Piece);
    Held {
        suppliers: Vec::new(),
        articles,
        offers: Vec::new(),
        variants: Vec::new(),
        components: vec![
            line(0x6c05, omelette, oeufs(), pieces(2), 1),
            line(0x6c06, flan, oeufs(), pieces(1), 1),
            line(0x6c07, flan, oeufs(), pieces(1), 2),
            line(0x6c08, custard, oeufs(), Quantity::of(1, Unit::Litre), 1),
            line(0x6c09, crepes, oeufs(), Quantity::of(100, Unit::Gram), 1),
            line(0x6c0a, crepes, farine(), pieces(3), 2),
        ],
    }
}

/// The recipes that hold "Oeufs exemple" in a quantity that does not convert to grams with the
/// conversions given, read in a unit that keeps nothing, each with the dimension of the quantity,
/// sorted by the name of the recipe.
async fn not_converting<H: ComponentsHarness>(
    harness: &H,
    conversions: &[Conversion],
) -> Vec<(String, Dimension)> {
    let components = harness.components();
    let read = async |stores: &mut H::Stores, _: &mut Entries| {
        let read = components
            .quantities_not_converting(stores, oeufs(), Unit::Gram, conversions)
            .await?;
        Ok(Outcome::Undo(read))
    };
    let read = harness.unit().run(&an_actor(), read).await;
    let read = read.unwrap_or_else(|e| panic!("the quantities: {e}"));
    let mut said: Vec<(String, Dimension)> = read
        .into_iter()
        .map(|quantity| (quantity.recipe.name().to_string(), quantity.from))
        .collect();
    said.sort_by(|first, second| first.0.cmp(&second.0));
    said
}

/// CPT-15.17: the components of "Oeufs exemple" whose quantity does not convert to grams, each
/// with its recipe and the dimension of its quantity, none of another article; none once the
/// conversions are given.
pub async fn tells_the_recipes_holding_an_article_in_a_quantity_that_does_not_convert_to_a_unit<
    H: ComponentsHarness,
>() {
    let harness = H::holding(recorder(IdsInOrder::default()), held_with_eggs()).await;
    let a_piece = Conversion::between(Quantity::of(1, Unit::Piece), Quantity::of(55, Unit::Gram));
    let a_litre = Conversion::between(Quantity::of(1, Unit::Litre), Quantity::of(1030, Unit::Gram));
    let both = [a_piece, a_litre]
        .map(|conversion| conversion.unwrap_or_else(|refusal| panic!("{}", refusal.message)));

    let without = not_converting(&harness, &[]).await;
    let with_both = not_converting(&harness, &both).await;

    assert_eq!(
        without,
        [
            ("Crème exemple".to_string(), Dimension::Volume),
            ("Flan exemple".to_string(), Dimension::Piece),
            ("Flan exemple".to_string(), Dimension::Piece),
            ("Omelette exemple".to_string(), Dimension::Piece),
        ]
    );
    assert_eq!(with_both, []);
}

/// CPT-15.17 AC1: "Oeufs exemple" merged into "Oeufs entiers exemple", which has no weight of a
/// piece nor of a litre: refused as `quantity_does_not_convert`, naming the recipes in the order
/// of their names, and nothing is kept.
pub async fn refuses_a_merge_that_would_leave_a_quantity_unconverted_and_keeps_nothing<
    H: ComponentsHarness,
>() {
    let harness = H::holding(recorder(IdsInOrder::default()), held_with_eggs()).await;
    let before = harness.components_kept().await;

    let ports = MergeArticlesPorts {
        writes: harness.unit(),
        uses: harness.components(),
        sales: harness.sales(),
    };
    let request = MergeArticlesRequest {
        kept_article_id: oeufs_entiers(),
        merged_article_id: oeufs(),
        preferred_offer_id: None,
        actor: an_actor(),
    };
    let merged = merge_articles(ports, request).await;
    let refusal = match merged {
        Ok(Err(refusal)) => refusal,
        Ok(Ok(_)) => panic!("the merge is kept"),
        Err(e) => panic!("the merge: {e}"),
    };

    let recipe = |last, name: &str| ArticleUse::Recipe {
        id: example_id(last).into(),
        name: name.to_string(),
    };
    assert_eq!(
        refusal.outcome,
        MergeArticlesOutcome::QuantityDoesNotConvert {
            recipes: vec![
                recipe(0x6d05, "Crème exemple"),
                recipe(0x6d04, "Flan exemple"),
                recipe(0x6d03, "Omelette exemple"),
            ],
            quantities: 4,
            from: vec![Dimension::Volume, Dimension::Piece],
            to: Dimension::Mass,
        }
    );
    assert_eq!(harness.components_kept().await, before);
    assert_eq!(harness.recorded().await, []);
}

/// The tests of every case of this suite for a harness: `components_contract!(Harness, #[test]
/// with at_once)` or `components_contract!(Harness, #[tokio::test] async)`.
#[macro_export]
macro_rules! components_contract {
    ($($form:tt)*) => {
        $crate::__purchasing_contract_tests!(components; [$($form)*];
            points_every_component_of_an_article_at_another_keeping_every_other_field_each_with_its_entry,
            keeps_no_component_pointed_and_no_entry_when_the_unit_keeps_nothing,
            merges_an_article_into_another_its_offer_moved_its_components_pointed_and_it_deleted,
            tells_the_recipes_holding_an_article_in_a_quantity_that_does_not_convert_to_a_unit,
            refuses_a_merge_that_would_leave_a_quantity_unconverted_and_keeps_nothing,
        );
    };
}
