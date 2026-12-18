//! Two articles merged, and the preview of a merge (CPT-15.16), on the stores of Purchasing in
//! memory holding the example data, written through the in-memory write unit with a fixed clock
//! and given identifiers, the components of the recipes and the channels an article is on answered
//! in memory. Who writes is an example assistant, as the caller names it. Every name and figure is
//! an example of a fictional pastry shop.

mod support;

use std::sync::Arc;

use comptoir_example_data::{article_id, channel_id, offer_id, recipe_id, supplier_id};
use comptoir_journal::testing::FixedClock;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{InMemoryWriteUnit, TheseIds, at_once};
use comptoir_journal::{Actor, ChangeAction, ChangeEntry, ChangeRecorder, FieldChange};
use comptoir_kernel::{Amount, Dimension, Quantity, Ratio, Refusal, Unit};
use comptoir_purchasing::testing::{
    ComponentOfRecipe, InMemoryArticleMergeReading, InMemoryArticleSales, InMemoryArticleUses,
    InMemoryPurchasing, a_component, a_purchase_price, a_variant, an_article, an_offer,
};
use comptoir_purchasing::{
    Article, ArticleId, ArticleMerge, ArticleMergeField, ArticleReading, ArticleUse, ChannelId,
    MergeArticlesOutcome, MergeArticlesPorts, MergeArticlesRequest, NamedChannel, Offer, OfferId,
    OfferReading, PreviewArticleMergeRequest, PurchasePrice, PurchasePriceReading, merge_articles,
    preview_article_merge,
};
use serde_json::json;
use support::the_example_data;
use uuid::Uuid;

const NOW: &str = "2026-11-30T12:00:00Z";

fn id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

/// The example's "Beurre doux 82 %", the article kept.
fn beurre_82() -> ArticleId {
    article_id::BEURRE.into()
}

/// "Beurre doux", the article made for the test, merged into "Beurre doux 82 %".
fn beurre_doux() -> ArticleId {
    id(0xc2).into()
}

/// "Beurre en portions", an ingredient dosed in pieces without the weight of a piece.
fn beurre_en_portions() -> ArticleId {
    id(0xc3).into()
}

/// The example's "Boîte à tartelette", a packaging.
fn boite_a_tartelette() -> ArticleId {
    article_id::BOITE_A_TARTELETTE.into()
}

/// Laiterie exemple's plaque of 1 kg, the preferred offer of "Beurre doux 82 %".
fn the_plaque() -> OfferId {
    offer_id::BEURRE_LAITERIE.into()
}

/// Grossiste exemple's carton of 10 kg of "Beurre doux 82 %", not its preferred offer.
fn the_carton() -> OfferId {
    offer_id::BEURRE_GROSSISTE.into()
}

/// An offer of "Beurre doux", its only one and so its preferred offer, from Laiterie exemple in a
/// motte of 5 kg.
fn the_motte() -> Offer {
    an_offer()
        .with_id(id(0xb1).into())
        .of_article(beurre_doux())
        .from_supplier(supplier_id::LAITERIE.into())
        .packed_by(Quantity::of(5, Unit::Kilogram))
        .in_a_pack_named("motte")
        .preferred()
        .build()
}

/// The price of the motte, which follows it.
fn the_price_of_the_motte() -> PurchasePrice {
    a_purchase_price()
        .with_id(id(0xd1).into())
        .of_offer(the_motte().id())
        .dated("2026-11-02")
        .of(Amount::of_cents(4250))
        .build()
}

fn the_tart() -> ArticleUse {
    ArticleUse::Recipe {
        id: recipe_id::TARTELETTE.into(),
        name: "Tartelette citron meringuée".to_string(),
    }
}

fn the_pastry() -> ArticleUse {
    ArticleUse::Recipe {
        id: recipe_id::PATE_SUCREE.into(),
        name: "Pâte sucrée".to_string(),
    }
}

/// The tart's butter, "Beurre doux", 30 g softened with a loss of 5 %, pinned on the motte.
fn butter_of_the_tart() -> ComponentOfRecipe {
    ComponentOfRecipe {
        id: id(0xa1),
        recipe_id: recipe_id::TARTELETTE.into(),
        recipe_name: "Tartelette citron meringuée".to_string(),
        article_id: beurre_doux(),
        quantity: Quantity::of(30, Unit::Gram),
        note: Some("en pommade".to_string()),
        loss: Some(Ratio::of(5, 1)),
        offer_id: Some(the_motte().id()),
        position: 3,
        ..a_component()
    }
}

/// The pastry's butter, "Beurre doux", 125 g, on demand.
fn butter_of_the_pastry() -> ComponentOfRecipe {
    ComponentOfRecipe {
        id: id(0xa2),
        recipe_id: recipe_id::PATE_SUCREE.into(),
        recipe_name: "Pâte sucrée".to_string(),
        article_id: beurre_doux(),
        quantity: Quantity::of(125, Unit::Gram),
        on_demand: true,
        position: 2,
        ..a_component()
    }
}

/// The pastry's other butter, "Beurre doux 82 %", 20 g: the pastry holds both articles.
fn other_butter_of_the_pastry() -> ComponentOfRecipe {
    ComponentOfRecipe {
        id: id(0xa3),
        recipe_id: recipe_id::PATE_SUCREE.into(),
        recipe_name: "Pâte sucrée".to_string(),
        article_id: beurre_82(),
        quantity: Quantity::of(20, Unit::Gram),
        ..a_component()
    }
}

fn entry_id(n: u128) -> Uuid {
    id(0xe0 | n)
}

fn an_actor() -> Actor {
    Actor::Assistant {
        name: "Assistant exemple".to_string(),
    }
}

fn channel(id: Uuid, name: &str) -> NamedChannel {
    NamedChannel {
        id: ChannelId::from(id),
        name: name.to_string(),
    }
}

/// The example data with "Beurre doux", its motte and its price, "Beurre en portions" beside it,
/// and the components of the tart and of the pastry.
fn with_the_articles_made_for_the_test() -> InMemoryPurchasing {
    the_example_data()
        .holding_article(
            an_article()
                .with_id(beurre_doux())
                .named("Beurre doux")
                .build(),
        )
        .holding_article(
            an_article()
                .with_id(beurre_en_portions())
                .named("Beurre en portions")
                .dosed_in(Unit::Piece)
                .build(),
        )
        .holding_offer(the_motte())
        .holding_purchase_price(the_price_of_the_motte())
        .holding_component(butter_of_the_tart())
        .holding_component(butter_of_the_pastry())
        .holding_component(other_butter_of_the_pastry())
}

/// The stores in memory and the change journal written as one unit, where the articles are sold or
/// packaging as a test tells it, and the components of the recipes. The entries get e1 onwards.
struct Given {
    unit: InMemoryWriteUnit<InMemoryPurchasing>,
    sales: InMemoryArticleSales,
}

impl Given {
    fn with(stores: InMemoryPurchasing) -> Self {
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(TheseIds::new((1..=8).map(entry_id))),
            example_station(),
        );
        Self {
            unit: InMemoryWriteUnit::new(stores, recorder),
            sales: InMemoryArticleSales::default(),
        }
    }

    fn new() -> Self {
        Self::with(with_the_articles_made_for_the_test())
    }

    fn selling_beurre_doux_on_commande_and_packing_on_marche(mut self) -> Self {
        let commande = channel(channel_id::COMMANDE, "Commande");
        let marche = channel(channel_id::MARCHE, "Marché");
        self.sales = self
            .sales
            .sold_on(beurre_doux(), &[commande])
            .packaging_on(beurre_doux(), &[marche]);
        self
    }

    fn request(
        kept: ArticleId,
        merged: ArticleId,
        preferred_offer_id: Option<OfferId>,
    ) -> MergeArticlesRequest {
        MergeArticlesRequest {
            kept_article_id: kept,
            merged_article_id: merged,
            preferred_offer_id,
            actor: an_actor(),
        }
    }

    fn merging(
        &self,
        kept: ArticleId,
        merged: ArticleId,
        preferred_offer_id: Option<OfferId>,
    ) -> Result<ArticleMerge, Refusal<MergeArticlesOutcome>> {
        let ports = MergeArticlesPorts {
            writes: &self.unit,
            sales: &self.sales,
            uses: &InMemoryArticleUses::default(),
        };
        let request = Self::request(kept, merged, preferred_offer_id);
        at_once(merge_articles(ports, request)).unwrap_or_else(|e| panic!("the merge: {e}"))
    }

    fn previewing(
        &self,
        kept: ArticleId,
        merged: ArticleId,
        preferred_offer_id: Option<OfferId>,
    ) -> Result<ArticleMerge, Refusal<MergeArticlesOutcome>> {
        let reading = InMemoryArticleMergeReading {
            unit: self.unit.clone(),
            uses: InMemoryArticleUses::default(),
            sales: self.sales.clone(),
        };
        let request = PreviewArticleMergeRequest {
            kept_article_id: kept,
            merged_article_id: merged,
            preferred_offer_id,
        };
        at_once(preview_article_merge(&reading, request))
            .unwrap_or_else(|e| panic!("the preview: {e}"))
    }

    fn article(&self, id: ArticleId) -> Option<Article> {
        at_once(self.unit.find_article(id)).unwrap_or_else(|e| panic!("the read: {e}"))
    }

    /// The offers of the article read outside any unit, by their identifiers, each with whether it
    /// is preferred.
    fn offers_of(&self, article_id: ArticleId) -> Vec<(OfferId, bool)> {
        let today = comptoir_example_data::example_data().today;
        let read = at_once(self.unit.offers_of_article(article_id, &today));
        let mut offers: Vec<(OfferId, bool)> = read
            .unwrap_or_else(|e| panic!("the read: {e}"))
            .into_iter()
            .map(|of_article| (of_article.offer.id(), of_article.offer.is_preferred()))
            .collect();
        offers.sort_by_key(|(id, _)| Uuid::from(*id));
        offers
    }

    fn prices_of(&self, offer_id: OfferId) -> Vec<PurchasePrice> {
        let read = at_once(self.unit.purchase_prices_of_offer(offer_id));
        read.unwrap_or_else(|e| panic!("the read: {e}"))
    }

    fn components(&self) -> Vec<ComponentOfRecipe> {
        self.unit.stores().components().to_vec()
    }

    fn entries(&self) -> Vec<ChangeEntry> {
        self.unit.recorded().into_iter().map(|r| r.entry).collect()
    }
}

/// The stores and the journal as they were before a merge that is refused or previewed.
fn assert_nothing_kept(given: &Given) {
    let before = Given::new();
    assert_eq!(given.unit.stores(), before.unit.stores());
    assert_eq!(given.entries(), []);
}

/// CPT-15.16 AC1.
#[test]
fn ac1_beurre_doux_merged_into_beurre_doux_82_is_deleted_its_offers_and_components_follow_and_the_entries_of_the_unit_name_one_actor()
 {
    let given = Given::new();
    let beurre_doux_before = given.article(beurre_doux());

    let merged = given.merging(beurre_82(), beurre_doux(), Some(the_plaque()));

    let merged = merged.unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(given.article(beurre_doux()), None);
    assert_eq!(Some(merged.merged), beurre_doux_before);
    assert_eq!(
        given.offers_of(beurre_82()),
        [
            (the_motte().id(), false),
            (the_plaque(), true),
            (the_carton(), false)
        ]
    );
    assert_eq!(given.offers_of(beurre_doux()), []);
    assert_eq!(
        given.prices_of(the_motte().id()),
        [the_price_of_the_motte()]
    );
    assert_eq!(
        given.components(),
        [
            ComponentOfRecipe {
                article_id: beurre_82(),
                ..butter_of_the_tart()
            },
            ComponentOfRecipe {
                article_id: beurre_82(),
                ..butter_of_the_pastry()
            },
            other_butter_of_the_pastry(),
        ]
    );
    let entries = given.entries();
    let said: Vec<(&str, String, ChangeAction)> = entries
        .iter()
        .map(|entry| {
            let kind = entry.object_kind();
            (kind, entry.object_id().to_string(), entry.action())
        })
        .collect();
    assert_eq!(
        said,
        [
            ("offer", the_motte().id().to_string(), ChangeAction::Changed),
            (
                "recipe-component",
                id(0xa1).to_string(),
                ChangeAction::Changed
            ),
            (
                "recipe-component",
                id(0xa2).to_string(),
                ChangeAction::Changed
            ),
            ("article", beurre_doux().to_string(), ChangeAction::Deleted),
        ]
    );
    assert_eq!(
        entries[0].fields(),
        [
            FieldChange::changed(
                "articleId",
                json!(beurre_doux().to_string()),
                json!(beurre_82().to_string())
            ),
            FieldChange::changed("isPreferred", json!(true), json!(false)),
        ]
    );
    let pointed = vec![FieldChange::changed(
        "articleId",
        json!(beurre_doux().to_string()),
        json!(beurre_82().to_string()),
    )];
    assert_eq!(entries[1].fields(), pointed);
    assert_eq!(entries[2].fields(), pointed);
    assert!(
        entries[3]
            .fields()
            .contains(&FieldChange::deleted("name", json!("Beurre doux")))
    );
    assert!(entries.iter().all(|entry| *entry.actor() == an_actor()));
}

#[test]
fn the_offer_chosen_among_those_of_the_article_merged_becomes_preferred_after_the_one_that_was_stops_being_it()
 {
    let given = Given::new();

    let merged = given.merging(beurre_82(), beurre_doux(), Some(the_motte().id()));

    let merged = merged.unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(
        merged.preferred_offer.map(|o| o.id()),
        Some(the_motte().id())
    );
    assert_eq!(
        given.offers_of(beurre_82()),
        [
            (the_motte().id(), true),
            (the_plaque(), false),
            (the_carton(), false)
        ]
    );
    let offers: Vec<(String, Vec<FieldChange>)> = given
        .entries()
        .iter()
        .filter(|entry| entry.object_kind() == "offer")
        .map(|entry| (entry.object_id().to_string(), entry.fields().to_vec()))
        .collect();
    assert_eq!(
        offers,
        [
            (
                the_plaque().to_string(),
                vec![FieldChange::changed(
                    "isPreferred",
                    json!(true),
                    json!(false)
                )]
            ),
            (
                the_motte().id().to_string(),
                vec![FieldChange::changed(
                    "articleId",
                    json!(beurre_doux().to_string()),
                    json!(beurre_82().to_string())
                )]
            ),
        ]
    );
}

#[test]
fn none_chosen_the_article_kept_keeps_its_preferred_offer_or_takes_the_one_of_the_article_merged_when_it_has_none()
 {
    let keeping = Given::new();
    let taking = Given::new();

    let kept = keeping.merging(beurre_82(), beurre_doux(), None);
    let taken = taking.merging(beurre_doux(), beurre_82(), None);

    let kept = kept.unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(kept.preferred_offer.map(|o| o.id()), Some(the_plaque()));
    let taken = taken.unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(
        taken.preferred_offer.map(|o| o.id()),
        Some(the_motte().id())
    );
    assert_eq!(
        taking.offers_of(beurre_doux()),
        [
            (the_motte().id(), true),
            (the_plaque(), false),
            (the_carton(), false)
        ]
    );
}

#[test]
fn an_article_without_offers_or_components_merged_is_deleted_alone_and_the_article_kept_keeps_its_offers()
 {
    let given = Given::new();

    let merged = given.merging(beurre_82(), beurre_en_portions(), None);

    let merged = merged.unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(merged.offers_moved, []);
    assert_eq!(merged.preferred_offer.map(|o| o.id()), Some(the_plaque()));
    assert_eq!(merged.recipes_following, []);
    assert_eq!(given.article(beurre_en_portions()), None);
    assert_eq!(
        given.offers_of(beurre_82()),
        [(the_plaque(), true), (the_carton(), false)]
    );
    assert_eq!(given.components(), Given::new().components());
    let said: Vec<(String, String, ChangeAction)> = given
        .entries()
        .iter()
        .map(|entry| {
            let kind = entry.object_kind().to_string();
            (kind, entry.object_id().to_string(), entry.action())
        })
        .collect();
    assert_eq!(
        said,
        [(
            "article".to_string(),
            beurre_en_portions().to_string(),
            ChangeAction::Deleted
        )]
    );
}

/// CPT-15.16 AC2.
#[test]
fn ac2_two_types_an_article_with_variants_a_pack_that_does_not_convert_an_article_on_a_channel_and_one_article_twice_are_refused_and_nothing_is_kept()
 {
    let with_a_variant = with_the_articles_made_for_the_test().holding_variant(
        a_variant()
            .with_id(id(0xe9).into())
            .of_article(beurre_doux())
            .named("Demi-sel")
            .build(),
    );
    let given = Given::new();
    let on_a_channel = Given::new().selling_beurre_doux_on_commande_and_packing_on_marche();
    let varying = Given::with(with_a_variant.clone());

    let types = given.merging(beurre_82(), boite_a_tartelette(), None);
    let variants = varying.merging(beurre_82(), beurre_doux(), None);
    let not_converting = given.merging(beurre_en_portions(), beurre_doux(), None);
    let on_channels = on_a_channel.merging(beurre_82(), beurre_doux(), None);
    let twice = given.merging(beurre_doux(), beurre_doux(), None);

    assert_eq!(
        types,
        Err(Refusal {
            outcome: MergeArticlesOutcome::ArticlesOfDifferentTypes,
            message: "the two articles are not of one type: an article is merged into an article of its type".to_string(),
        })
    );
    assert_eq!(
        variants,
        Err(Refusal {
            outcome: MergeArticlesOutcome::ArticleWithVariants {
                field: ArticleMergeField::MergedArticleId,
            },
            message: "the article \"Beurre doux\" has variants: an article that has variants is not merged"
                .to_string(),
        })
    );
    assert_eq!(
        not_converting,
        Err(Refusal {
            outcome: MergeArticlesOutcome::PackDoesNotConvert {
                offer_id: the_motte().id(),
                from: Dimension::Mass,
                to: Dimension::Piece,
            },
            message: format!(
                "the pack of the offer {} does not convert to the unit of the article kept: the conversion from mass to piece is missing",
                the_motte().id()
            ),
        })
    );
    assert_eq!(
        on_channels,
        Err(Refusal {
            outcome: MergeArticlesOutcome::ArticleOnAChannel {
                channels: vec![
                    channel(channel_id::COMMANDE, "Commande"),
                    channel(channel_id::MARCHE, "Marché"),
                ],
            },
            message: "the article \"Beurre doux\" cannot be merged: it is sold on the channel \"Commande\"; it is packaging on the channel \"Marché\"".to_string(),
        })
    );
    assert_eq!(
        twice,
        Err(Refusal {
            outcome: MergeArticlesOutcome::SameArticle,
            message: "an article is not merged into itself: choose another article to keep"
                .to_string(),
        })
    );
    assert_nothing_kept(&given);
    assert_nothing_kept(&on_a_channel);
    assert_eq!(varying.unit.stores(), with_a_variant);
    assert_eq!(varying.entries(), []);
}

#[test]
fn the_article_kept_with_variants_is_refused_too_naming_it() {
    let stores = with_the_articles_made_for_the_test().holding_variant(
        a_variant()
            .with_id(id(0xe9).into())
            .of_article(beurre_82())
            .build(),
    );
    let given = Given::with(stores.clone());

    let refused = given.merging(beurre_82(), beurre_doux(), None);

    assert_eq!(
        refused,
        Err(Refusal {
            outcome: MergeArticlesOutcome::ArticleWithVariants {
                field: ArticleMergeField::KeptArticleId,
            },
            message: "the article \"Beurre doux 82 %\" has variants: an article that has variants is not merged"
                .to_string(),
        })
    );
    assert_eq!(given.unit.stores(), stores);
    assert_eq!(given.entries(), []);
}

/// CPT-15.16 AC3.
#[test]
fn ac3_an_identifier_no_article_has_or_an_offer_of_neither_article_is_refused_and_nothing_is_kept()
{
    let given = Given::new();
    let unknown = id(0xb9);
    let of_another_article: OfferId = offer_id::FARINE.into();

    let no_kept = given.merging(unknown.into(), beurre_doux(), None);
    let no_merged = given.merging(beurre_82(), unknown.into(), None);
    let no_offer = given.merging(beurre_82(), beurre_doux(), Some(of_another_article));

    assert_eq!(
        no_kept,
        Err(Refusal {
            outcome: MergeArticlesOutcome::UnknownArticle {
                field: ArticleMergeField::KeptArticleId,
            },
            message: format!("no article has the identifier {unknown}"),
        })
    );
    assert_eq!(
        no_merged,
        Err(Refusal {
            outcome: MergeArticlesOutcome::UnknownArticle {
                field: ArticleMergeField::MergedArticleId,
            },
            message: format!("no article has the identifier {unknown}"),
        })
    );
    assert_eq!(
        no_offer,
        Err(Refusal {
            outcome: MergeArticlesOutcome::UnknownOffer,
            message: format!(
                "neither article has an offer with the identifier {of_another_article}"
            ),
        })
    );
    assert_nothing_kept(&given);
}

/// CPT-15.16 AC4.
#[test]
fn ac4_the_preview_names_the_recipe_that_will_hold_the_kept_article_twice_the_offers_moved_and_the_preferred_offer_and_writes_nothing()
 {
    let given = Given::new();

    let previewed = given.previewing(beurre_82(), beurre_doux(), None);

    let previewed = previewed.unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(previewed.kept.id(), beurre_82());
    assert_eq!(previewed.merged.id(), beurre_doux());
    let moved: Vec<(OfferId, ArticleId, bool)> = previewed
        .offers_moved
        .iter()
        .map(|offer| (offer.id(), offer.article_id(), offer.is_preferred()))
        .collect();
    assert_eq!(moved, [(the_motte().id(), beurre_82(), false)]);
    assert_eq!(
        previewed.preferred_offer.map(|offer| offer.id()),
        Some(the_plaque())
    );
    assert_eq!(previewed.recipes_following, [the_pastry(), the_tart()]);
    assert_eq!(previewed.recipes_holding_both, [the_pastry()]);
    assert_nothing_kept(&given);
}

#[test]
fn a_preview_the_merge_would_refuse_is_refused_as_the_merge_is() {
    let given = Given::new();

    let previewed = given.previewing(beurre_82(), boite_a_tartelette(), None);

    assert_eq!(
        previewed,
        Err(Refusal {
            outcome: MergeArticlesOutcome::ArticlesOfDifferentTypes,
            message: "the two articles are not of one type: an article is merged into an article of its type".to_string(),
        })
    );
    assert_nothing_kept(&given);
}

#[test]
fn names_the_field_of_each_refusal_the_article_kept_the_article_merged_or_the_offer_chosen() {
    let pack = MergeArticlesOutcome::PackDoesNotConvert {
        offer_id: the_motte().id(),
        from: Dimension::Mass,
        to: Dimension::Piece,
    };
    let channels = MergeArticlesOutcome::ArticleOnAChannel { channels: vec![] };

    assert_eq!(pack.field(), ArticleMergeField::KeptArticleId);
    assert_eq!(
        MergeArticlesOutcome::SameArticle.field(),
        ArticleMergeField::KeptArticleId
    );
    assert_eq!(
        MergeArticlesOutcome::ArticlesOfDifferentTypes.field(),
        ArticleMergeField::KeptArticleId
    );
    assert_eq!(channels.field(), ArticleMergeField::MergedArticleId);
    assert_eq!(
        MergeArticlesOutcome::UnknownOffer.field(),
        ArticleMergeField::PreferredOfferId
    );
    let unknown = MergeArticlesOutcome::UnknownArticle {
        field: ArticleMergeField::MergedArticleId,
    };
    assert_eq!(unknown.field(), ArticleMergeField::MergedArticleId);
}

/// "Oeufs exemple", an article made for the test counted in pieces, merged.
fn oeufs() -> ArticleId {
    id(0xc4).into()
}

/// "Oeufs entiers exemple", an article made for the test dosed by mass, kept.
fn oeufs_entiers() -> ArticleId {
    id(0xc5).into()
}

/// The omelette's eggs, "Oeufs exemple", 2 pieces.
fn eggs_of_the_omelette() -> ComponentOfRecipe {
    ComponentOfRecipe {
        id: id(0xa4),
        recipe_id: id(0xd4).into(),
        recipe_name: "Omelette exemple".to_string(),
        article_id: oeufs(),
        quantity: Quantity::of(2, Unit::Piece),
        ..a_component()
    }
}

fn the_omelette() -> ArticleUse {
    ArticleUse::Recipe {
        id: id(0xd4).into(),
        name: "Omelette exemple".to_string(),
    }
}

/// The example data with "Oeufs exemple", counted in pieces and used by the component given, and
/// "Oeufs entiers exemple", dosed by mass, without the weight of a piece unless one is given.
fn with_the_eggs(
    kept_piece_weight: Option<Quantity>,
    eggs: ComponentOfRecipe,
) -> InMemoryPurchasing {
    let kept = an_article()
        .with_id(oeufs_entiers())
        .named("Oeufs entiers exemple")
        .dosed_in(Unit::Gram);
    let kept = match kept_piece_weight {
        Some(weight) => kept.with_piece_weight(weight),
        None => kept,
    };
    the_example_data()
        .holding_article(
            an_article()
                .with_id(oeufs())
                .named("Oeufs exemple")
                .dosed_in(Unit::Piece)
                .with_piece_weight(Quantity::of(50, Unit::Gram))
                .build(),
        )
        .holding_article(kept.build())
        .holding_component(eggs)
}

/// The refusal of the merge of "Oeufs exemple" into "Oeufs entiers exemple", for so many
/// quantities in these recipes, as its message says them.
fn eggs_not_converting(
    recipes: Vec<ArticleUse>,
    quantities: usize,
    said: &str,
) -> Refusal<MergeArticlesOutcome> {
    let (its_quantity, does) = if quantities == 1 {
        ("its quantity", "does")
    } else {
        ("its quantities", "do")
    };
    Refusal {
        outcome: MergeArticlesOutcome::QuantityDoesNotConvert {
            recipes,
            quantities,
            from: vec![Dimension::Piece],
            to: Dimension::Mass,
        },
        message: format!(
            "the article \"Oeufs exemple\" cannot be merged: {its_quantity} in {said} {does} not convert to the unit of the article kept, the conversion from piece to mass is missing"
        ),
    }
}

/// CPT-15.17 AC1.
#[test]
fn cpt_15_17_ac1_eggs_counted_in_pieces_merged_into_eggs_dosed_by_mass_without_a_piece_weight_are_refused_naming_the_recipe()
 {
    let stores = with_the_eggs(None, eggs_of_the_omelette());
    let given = Given::with(stores.clone());

    let refused = given.merging(oeufs_entiers(), oeufs(), None);

    assert_eq!(
        refused,
        Err(eggs_not_converting(
            vec![the_omelette()],
            1,
            "the recipe \"Omelette exemple\""
        ))
    );
    assert_eq!(given.unit.stores(), stores);
    assert_eq!(given.entries(), []);
}

#[test]
fn the_recipes_whose_quantities_do_not_convert_are_named_each_once_in_the_order_of_their_names_and_no_other()
 {
    let flan = ComponentOfRecipe {
        id: id(0xa5),
        recipe_id: id(0xd5).into(),
        recipe_name: "Flan exemple".to_string(),
        quantity: Quantity::of(1, Unit::Piece),
        ..eggs_of_the_omelette()
    };
    let flan_again = ComponentOfRecipe {
        id: id(0xa6),
        position: 2,
        ..flan.clone()
    };
    let by_mass = ComponentOfRecipe {
        id: id(0xa7),
        recipe_id: id(0xd6).into(),
        recipe_name: "Crêpes exemple".to_string(),
        quantity: Quantity::of(100, Unit::Gram),
        ..eggs_of_the_omelette()
    };
    let stores = with_the_eggs(None, eggs_of_the_omelette())
        .holding_component(flan)
        .holding_component(flan_again)
        .holding_component(by_mass);
    let given = Given::with(stores.clone());

    let refused = given.merging(oeufs_entiers(), oeufs(), None);

    let the_flan = ArticleUse::Recipe {
        id: id(0xd5).into(),
        name: "Flan exemple".to_string(),
    };
    assert_eq!(
        refused,
        Err(eggs_not_converting(
            vec![the_flan, the_omelette()],
            3,
            "the recipes \"Flan exemple\", \"Omelette exemple\""
        ))
    );
    assert_eq!(given.unit.stores(), stores);
    assert_eq!(given.entries(), []);
}

/// CPT-15.17 AC2.
#[test]
fn cpt_15_17_ac2_the_preview_of_that_merge_answers_the_same_refusal_and_writes_nothing() {
    let stores = with_the_eggs(None, eggs_of_the_omelette());
    let given = Given::with(stores.clone());

    let previewed = given.previewing(oeufs_entiers(), oeufs(), None);

    assert_eq!(
        previewed,
        Err(eggs_not_converting(
            vec![the_omelette()],
            1,
            "the recipe \"Omelette exemple\""
        ))
    );
    assert_eq!(given.unit.stores(), stores);
    assert_eq!(given.entries(), []);
}

/// CPT-15.17 AC3.
#[test]
fn cpt_15_17_ac3_the_article_kept_with_a_piece_weight_or_the_quantity_by_mass_is_merged_as_a_merge_does()
 {
    let weighed = Given::with(with_the_eggs(
        Some(Quantity::of(55, Unit::Gram)),
        eggs_of_the_omelette(),
    ));
    let by_mass = ComponentOfRecipe {
        quantity: Quantity::of(110, Unit::Gram),
        ..eggs_of_the_omelette()
    };
    let in_grams = Given::with(with_the_eggs(None, by_mass.clone()));

    let with_a_piece_weight = weighed.merging(oeufs_entiers(), oeufs(), None);
    let with_a_mass = in_grams.merging(oeufs_entiers(), oeufs(), None);

    for (given, merged, component) in [
        (&weighed, with_a_piece_weight, eggs_of_the_omelette()),
        (&in_grams, with_a_mass, by_mass),
    ] {
        let merged = merged.unwrap_or_else(|refusal| panic!("{}", refusal.message));
        assert_eq!(merged.recipes_following, [the_omelette()]);
        assert_eq!(given.article(oeufs()), None);
        assert_eq!(
            given.components().last(),
            Some(&ComponentOfRecipe {
                article_id: oeufs_entiers(),
                ..component
            })
        );
    }
}

#[test]
fn a_quantity_that_does_not_convert_is_refused_on_the_field_of_the_article_merged() {
    let outcome = MergeArticlesOutcome::QuantityDoesNotConvert {
        recipes: vec![the_omelette()],
        quantities: 1,
        from: vec![Dimension::Piece],
        to: Dimension::Mass,
    };

    assert_eq!(outcome.field(), ArticleMergeField::MergedArticleId);
}
