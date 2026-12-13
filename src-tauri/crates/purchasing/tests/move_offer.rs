//! An offer moved to another article (CPT-15.4), on the stores of Purchasing in memory holding the
//! example data, written through the in-memory write unit with a fixed clock and given
//! identifiers, the recipes pinned on an offer answered in memory. Who writes is an example
//! assistant, as the caller names it. Every name and figure is an example of a fictional pastry
//! shop.

mod support;

use std::sync::Arc;

use comptoir_example_data::{article_id, example_data, offer_id, recipe_id, supplier_id};
use comptoir_journal::testing::FixedClock;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{InMemoryWriteUnit, TheseIds, at_once};
use comptoir_journal::{
    Actor, ChangeAction, ChangeEntry, ChangeRecorder, FieldChange, ObjectChange, WriteId,
};
use comptoir_kernel::{Dimension, Quantity, Refusal, Unit};
use comptoir_purchasing::testing::{
    InMemoryArticleUses, InMemoryOfferMoveReading, InMemoryPurchasing, an_article, an_offer,
};
use comptoir_purchasing::{
    ArticleId, ArticleUse, MoveOfferOutcome, MoveOfferPorts, MoveOfferRequest, Offer, OfferField,
    OfferId, OfferMove, OfferReading, PreviewOfferMoveRequest, PurchasePrice, PurchasePriceReading,
    move_offer, preview_offer_move,
};
use serde_json::json;
use support::the_example_data;
use uuid::Uuid;

const NOW: &str = "2026-11-30T12:00:00Z";

fn id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

/// "Beurre doux", the article made for the test beside the example's "Beurre doux 82 %".
fn beurre_doux() -> ArticleId {
    id(0xc2).into()
}

/// "Beurre en portions", an article dosed in pieces without the weight of a piece.
fn beurre_en_portions() -> ArticleId {
    id(0xc3).into()
}

/// The example's "Beurre doux 82 %".
fn beurre_82() -> ArticleId {
    article_id::BEURRE.into()
}

/// Grossiste exemple's carton of 10 kg of "Beurre doux 82 %", not its preferred offer.
fn the_carton() -> OfferId {
    offer_id::BEURRE_GROSSISTE.into()
}

/// Laiterie exemple's plaque of 1 kg, the preferred offer of "Beurre doux 82 %".
fn the_plaque() -> OfferId {
    offer_id::BEURRE_LAITERIE.into()
}

/// An offer of "Beurre doux" of its own, from Laiterie exemple, in a motte of 5 kg.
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

fn entry_id(n: u128) -> Uuid {
    id(0xe0 | n)
}

fn an_actor() -> Actor {
    Actor::Assistant {
        name: "Assistant exemple".to_string(),
    }
}

/// The tart, costed at the carton by one of its components in the cases that pin it.
fn the_tart() -> ArticleUse {
    ArticleUse::Recipe {
        id: recipe_id::TARTELETTE.into(),
        name: "Tartelette citron meringuée".to_string(),
    }
}

/// The example data with "Beurre doux" and "Beurre en portions" beside it, without offers.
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
}

/// The stores in memory and the change journal written as one unit, and the recipes pinned on an
/// offer as a test tells them. The entries get e1 onwards.
struct Given {
    unit: InMemoryWriteUnit<InMemoryPurchasing>,
    pins: InMemoryArticleUses,
}

impl Given {
    fn with(stores: InMemoryPurchasing) -> Self {
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(TheseIds::new((1..=4).map(entry_id))),
            example_station(),
        );
        Self {
            unit: InMemoryWriteUnit::new(stores, recorder),
            pins: InMemoryArticleUses::default(),
        }
    }

    fn new() -> Self {
        Self::with(with_the_articles_made_for_the_test())
    }

    fn pinning_the_carton_on_the_tart(mut self) -> Self {
        self.pins = self.pins.offer_used_by(the_carton(), &[the_tart()]);
        self
    }

    fn moving(
        &self,
        offer_id: OfferId,
        article_id: ArticleId,
    ) -> Result<Offer, Refusal<MoveOfferOutcome>> {
        let ports = MoveOfferPorts {
            writes: &self.unit,
            pins: &self.pins,
        };
        let request = MoveOfferRequest {
            offer_id,
            article_id,
            variant_id: None,
            actor: an_actor(),
        };
        at_once(move_offer(ports, request)).unwrap_or_else(|e| panic!("the move: {e}"))
    }

    /// The offers of the article read outside any unit, today at the venue, by their identifiers,
    /// each with whether it is preferred.
    fn offers_of(&self, article_id: ArticleId) -> Vec<(OfferId, bool)> {
        let today = example_data().today;
        let read = at_once(self.unit.offers_of_article(article_id, &today));
        let mut offers: Vec<(OfferId, bool)> = read
            .unwrap_or_else(|e| panic!("the read: {e}"))
            .into_iter()
            .map(|of_article| (of_article.offer.id(), of_article.offer.is_preferred()))
            .collect();
        offers.sort_by_key(|(id, _)| id.to_string());
        offers
    }

    fn prices_of(&self, offer_id: OfferId) -> Vec<PurchasePrice> {
        let read = at_once(self.unit.purchase_prices_of_offer(offer_id));
        read.unwrap_or_else(|e| panic!("the read: {e}"))
    }

    fn entries(&self) -> Vec<ChangeEntry> {
        self.unit.recorded().into_iter().map(|r| r.entry).collect()
    }
}

fn article_changed(before: ArticleId, after: ArticleId) -> FieldChange {
    FieldChange::changed(
        "articleId",
        json!(before.to_string()),
        json!(after.to_string()),
    )
}

/// CPT-15.4 AC1.
#[test]
fn ac1_the_carton_moved_onto_beurre_doux_is_read_there_with_its_two_prices_as_its_preferred_offer_and_the_journal_holds_the_change_of_its_article()
 {
    let given = Given::new();
    let prices_before = given.prices_of(the_carton());

    let moved = given.moving(the_carton(), beurre_doux());

    let moved = moved.unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(moved.article_id(), beurre_doux());
    assert!(moved.is_preferred());
    assert_eq!(given.offers_of(beurre_doux()), [(the_carton(), true)]);
    assert_eq!(given.offers_of(beurre_82()), [(the_plaque(), true)]);
    assert_eq!(prices_before.len(), 2);
    assert_eq!(given.prices_of(the_carton()), prices_before);
    let expected = ChangeEntry::of(
        entry_id(1),
        &an_actor(),
        example_station(),
        time(NOW),
        ObjectChange {
            object_kind: "offer".to_string(),
            object_id: the_carton().to_string(),
            action: ChangeAction::Changed,
            fields: vec![
                article_changed(beurre_82(), beurre_doux()),
                FieldChange::changed("isPreferred", json!(false), json!(true)),
            ],
        },
    )
    .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    .in_write(Some(WriteId::new(entry_id(1))));
    assert_eq!(given.entries(), [expected]);
}

/// CPT-15.4 AC2.
#[test]
fn ac2_an_offer_moved_onto_an_article_that_has_offers_is_not_preferred_there_and_the_article_it_left_keeps_its_preferred_offer()
 {
    let given = Given::with(with_the_articles_made_for_the_test().holding_offer(the_motte()));

    let moved = given.moving(the_carton(), beurre_doux());

    assert!(moved.is_ok_and(|moved| !moved.is_preferred()));
    assert_eq!(
        given.offers_of(beurre_doux()),
        [(the_motte().id(), true), (the_carton(), false)]
    );
    assert_eq!(given.offers_of(beurre_82()), [(the_plaque(), true)]);
    let fields: Vec<FieldChange> = given
        .entries()
        .iter()
        .flat_map(|entry| entry.fields().to_vec())
        .collect();
    assert_eq!(fields, [article_changed(beurre_82(), beurre_doux())]);
}

/// The stores and the journal as they were before a move that is refused.
fn assert_nothing_kept(given: &Given) {
    assert_eq!(
        given.offers_of(beurre_82()),
        [(the_plaque(), true), (the_carton(), false)]
    );
    assert_eq!(given.offers_of(beurre_doux()), []);
    assert_eq!(given.offers_of(beurre_en_portions()), []);
    assert_eq!(given.entries(), []);
}

/// CPT-15.4 AC3.
#[test]
fn ac3_a_pack_that_does_not_convert_the_preferred_offer_of_an_article_that_has_others_a_pinned_offer_and_the_article_it_is_on_are_refused_and_nothing_is_kept()
 {
    let given = Given::new();
    let pinned = Given::new().pinning_the_carton_on_the_tart();

    let not_converting = given.moving(the_carton(), beurre_en_portions());
    let preferred = given.moving(the_plaque(), beurre_doux());
    let on_the_tart = pinned.moving(the_carton(), beurre_doux());
    let same = given.moving(the_carton(), beurre_82());

    assert_eq!(
        not_converting,
        Err(Refusal {
            outcome: MoveOfferOutcome::PackDoesNotConvert {
                from: Dimension::Mass,
                to: Dimension::Piece,
            },
            message: "the pack of the offer does not convert to the unit of the article: the conversion from mass to piece is missing".to_string(),
        })
    );
    assert_eq!(
        preferred,
        Err(Refusal {
            outcome: MoveOfferOutcome::PreferredOfferWithOthers,
            message: "the offer is the preferred one of an article that has other offers: choose another offer of the article as the preferred one first".to_string(),
        })
    );
    assert_eq!(
        on_the_tart,
        Err(Refusal {
            outcome: MoveOfferOutcome::OfferPinned {
                uses: vec![the_tart()],
            },
            message: "the offer cannot be moved: it is used by the recipe \"Tartelette citron meringuée\"".to_string(),
        })
    );
    assert_eq!(
        same,
        Err(Refusal {
            outcome: MoveOfferOutcome::SameArticle,
            message: "the offer is on that article already: choose another article".to_string(),
        })
    );
    assert_nothing_kept(&given);
    assert_nothing_kept(&pinned);
}

/// CPT-15.4 AC4.
#[test]
fn ac4_an_identifier_no_offer_has_or_no_article_has_is_refused_and_nothing_is_kept() {
    let given = Given::new();
    let unknown = id(0xb9);

    let no_offer = given.moving(unknown.into(), beurre_doux());
    let no_article = given.moving(the_carton(), unknown.into());

    assert_eq!(
        no_offer,
        Err(Refusal {
            outcome: MoveOfferOutcome::UnknownOffer,
            message: format!("no offer has the identifier {unknown}"),
        })
    );
    assert_eq!(
        no_article,
        Err(Refusal {
            outcome: MoveOfferOutcome::UnknownArticle,
            message: format!("no article has the identifier {unknown}"),
        })
    );
    assert_nothing_kept(&given);
}

#[test]
fn names_the_field_of_each_refusal_the_article_it_is_moved_to_or_its_variant() {
    let pack = MoveOfferOutcome::PackDoesNotConvert {
        from: Dimension::Mass,
        to: Dimension::Piece,
    };

    assert_eq!(pack.field(), Some(OfferField::ArticleId));
    assert_eq!(
        MoveOfferOutcome::SameArticle.field(),
        Some(OfferField::ArticleId)
    );
    assert_eq!(
        MoveOfferOutcome::VariantRequired.field(),
        Some(OfferField::VariantId)
    );
    assert_eq!(
        MoveOfferOutcome::PreferredOfferWithOthers.field(),
        Some(OfferField::IsPreferred)
    );
    assert_eq!(MoveOfferOutcome::UnknownOffer.field(), None);
}

impl Given {
    fn previewing(
        &self,
        offer_id: OfferId,
        article_id: ArticleId,
    ) -> Result<OfferMove, Refusal<MoveOfferOutcome>> {
        let reading = InMemoryOfferMoveReading {
            unit: self.unit.clone(),
            pins: self.pins.clone(),
        };
        let request = PreviewOfferMoveRequest {
            offer_id,
            article_id,
            variant_id: None,
        };
        at_once(preview_offer_move(&reading, request)).unwrap_or_else(|e| panic!("the read: {e}"))
    }
}

/// CPT-15.11: the preview of a move answers what the move then does, and writes nothing.
#[test]
fn the_preview_of_a_move_answers_what_the_move_does_and_writes_nothing() {
    let given = Given::new();

    let previewed = given.previewing(the_carton(), beurre_doux());

    let previewed = previewed.unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_nothing_kept(&given);
    assert_eq!(previewed.from.id(), beurre_82());
    assert_eq!(previewed.to.id(), beurre_doux());
    assert_eq!(
        previewed.preferred_kept.map(|offer| offer.id()),
        Some(the_plaque())
    );
    let moved = given.moving(the_carton(), beurre_doux());
    assert_eq!(Ok(previewed.offer), moved);
}

/// CPT-15.11: a preview the move would refuse is refused as the move is.
#[test]
fn the_preview_of_a_move_is_refused_as_the_move_is() {
    let given = Given::new();
    let pinned = Given::new().pinning_the_carton_on_the_tart();
    let unknown = id(0xb9);

    let cases = [
        (&given, the_carton(), beurre_en_portions()),
        (&given, the_plaque(), beurre_doux()),
        (&pinned, the_carton(), beurre_doux()),
        (&given, the_carton(), beurre_82()),
        (&given, unknown.into(), beurre_doux()),
        (&given, the_carton(), unknown.into()),
    ];

    for (on, offer, article) in cases {
        let previewed = on.previewing(offer, article).map(|_| ());
        let refused = previewed.expect_err("a refusal");
        assert_eq!(Err(refused), on.moving(offer, article).map(|_| ()));
    }
    assert_nothing_kept(&given);
    assert_nothing_kept(&pinned);
}
