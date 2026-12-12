//! The variants of an article (docs/decisions.md, "variants of an article (J)"), run on the stores
//! of Purchasing in memory, written through the in-memory write unit with a fixed clock and given
//! identifiers. Examples of a fictional pastry shop: an example dark chocolate, its variants "70 %"
//! and "64 %".

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, InMemoryWriteUnit, TheseIds, at_once};
use comptoir_journal::{Actor, ChangeAction, ChangeEntry, ChangeRecorder};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Quantity, Refusal, Unit};
use comptoir_purchasing::testing::{
    InMemoryArticleUses, InMemoryPurchasing, a_purchase_price, a_supplier, a_variant, an_article,
    an_offer,
};
use comptoir_purchasing::{
    AddOfferOutcome, AddOfferPorts, AddOfferRequest, AddVariantOutcome, AddVariantPorts,
    AddVariantRequest, ArticleId, ArticleUse, ChangeVariantOutcome, ChangeVariantPorts,
    ChangeVariantRequest, ChangedVariant, ChoosePreferredOfferPorts, ChoosePreferredOfferRequest,
    ChooseVariantForArticleOutcome, ChooseVariantForArticlePorts, ChooseVariantForArticleRequest,
    CreateVariantsOutcome, CreateVariantsPorts, CreateVariantsRequest, CreatedVariants,
    DeleteOfferOutcome, DeleteOfferPorts, DeleteOfferRequest, DeleteVariantOutcome,
    DeleteVariantPorts, DeleteVariantRequest, ListOffersOfArticlePorts, Offer, OfferDetails,
    OfferId, OfferOfArticle, OfferRepository, OffersAndVariants, SupplierId, Variant,
    VariantChange, VariantId, add_offer, add_variant, change_variant, choose_preferred_offer,
    choose_variant_for_article, create_variants, delete_offer, delete_variant,
    list_offers_and_variants_of_article,
};
use uuid::Uuid;

const NOW: &str = "2026-03-02T08:30:00Z";

fn id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

fn chocolate_id() -> ArticleId {
    id(0xc1).into()
}

fn butter_id() -> ArticleId {
    id(0xc2).into()
}

fn wholesaler_id() -> SupplierId {
    id(0xf1).into()
}

fn offer_id(n: u128) -> OfferId {
    id(0xb0 | n).into()
}

fn variant_id(n: u128) -> VariantId {
    id(0xa0 | n).into()
}

fn an_actor() -> Actor {
    Actor::Assistant {
        name: "Assistant exemple".to_string(),
    }
}

/// The example chocolate, dosed in grams, and the example butter, from the example wholesaler.
fn the_articles() -> InMemoryPurchasing {
    InMemoryPurchasing::default()
        .holding_article(
            an_article()
                .with_id(chocolate_id())
                .named("Chocolat noir exemple")
                .build(),
        )
        .holding_article(
            an_article()
                .with_id(butter_id())
                .named("Beurre exemple")
                .build(),
        )
        .holding_supplier(a_supplier().with_id(wholesaler_id()).build())
}

/// The chocolate with two offers, b1 the preferred one, b2 the other.
fn with_two_offers() -> InMemoryPurchasing {
    the_articles()
        .holding_offer(
            an_offer()
                .with_id(offer_id(1))
                .of_article(chocolate_id())
                .preferred()
                .build(),
        )
        .holding_offer(
            an_offer()
                .with_id(offer_id(2))
                .of_article(chocolate_id())
                .packed_by(Quantity::of(500, Unit::Gram))
                .build(),
        )
}

/// The chocolate with its variants: "70 %" (a1) holds b1, its preferred offer and the article's,
/// and b2; "64 %" (a2) holds b3, its preferred offer; "50 %" (a3) holds none.
fn with_variants() -> InMemoryPurchasing {
    the_articles()
        .holding_variant(variant(1, "70 %"))
        .holding_variant(variant(2, "64 %"))
        .holding_variant(variant(3, "50 %"))
        .holding_offer(
            an_offer()
                .with_id(offer_id(1))
                .of_article(chocolate_id())
                .preferred()
                .of_variant(variant_id(1), true)
                .build(),
        )
        .holding_offer(
            an_offer()
                .with_id(offer_id(2))
                .of_article(chocolate_id())
                .packed_by(Quantity::of(500, Unit::Gram))
                .of_variant(variant_id(1), false)
                .build(),
        )
        .holding_offer(
            an_offer()
                .with_id(offer_id(3))
                .of_article(chocolate_id())
                .packed_by(Quantity::of(2, Unit::Kilogram))
                .of_variant(variant_id(2), true)
                .build(),
        )
}

fn variant(n: u128, name: &str) -> Variant {
    a_variant()
        .with_id(variant_id(n))
        .of_article(chocolate_id())
        .named(name)
        .build()
}

struct Given {
    unit: InMemoryWriteUnit<InMemoryPurchasing>,
    ids: TheseIds,
    uses: InMemoryArticleUses,
    station_time: FixedStationTime,
}

impl Given {
    fn with(stores: InMemoryPurchasing) -> Self {
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(TheseIds::new((1..=16).map(|n| id(0xe00 | n)))),
            example_station(),
        );
        Self {
            unit: InMemoryWriteUnit::new(stores, recorder),
            ids: TheseIds::new(
                (4..=6)
                    .map(|n| id(0xa0 | n))
                    .chain((4..=6).map(|n| id(0xb0 | n))),
            ),
            uses: InMemoryArticleUses::default(),
            station_time: FixedStationTime::at(time(NOW), 1),
        }
    }

    fn create(
        &self,
        first_name: &str,
        name: &str,
    ) -> Result<CreatedVariants, Refusal<CreateVariantsOutcome>> {
        let ports = CreateVariantsPorts {
            writes: &self.unit,
            ids: &self.ids,
        };
        let request = CreateVariantsRequest {
            article_id: chocolate_id(),
            first_name: first_name.to_string(),
            name: name.to_string(),
            piece_weight: None,
            litre_weight: Some(Quantity::of(1300, Unit::Gram)),
            actor: an_actor(),
        };
        at_once(create_variants(ports, request)).unwrap_or_else(|e| panic!("{e}"))
    }

    fn add_variant(
        &self,
        article_id: ArticleId,
        name: &str,
    ) -> Result<Variant, Refusal<AddVariantOutcome>> {
        let ports = AddVariantPorts {
            writes: &self.unit,
            ids: &self.ids,
        };
        let request = AddVariantRequest {
            article_id,
            name: name.to_string(),
            piece_weight: None,
            litre_weight: None,
            actor: an_actor(),
        };
        at_once(add_variant(ports, request)).unwrap_or_else(|e| panic!("{e}"))
    }

    fn add_offer(
        &self,
        article_id: ArticleId,
        variant_id: Option<VariantId>,
    ) -> Result<OfferOfArticle, Refusal<AddOfferOutcome>> {
        let ports = AddOfferPorts {
            writes: &self.unit,
            ids: &self.ids,
        };
        let request = AddOfferRequest {
            article_id,
            supplier_id: wholesaler_id(),
            pack_size: Quantity::of(1, Unit::Kilogram),
            pack_name: None,
            details: OfferDetails::default(),
            variant_id,
            actor: an_actor(),
        };
        at_once(add_offer(ports, request)).unwrap_or_else(|e| panic!("{e}"))
    }

    fn choose_offer(&self, offer: OfferId) {
        let ports = ChoosePreferredOfferPorts { writes: &self.unit };
        let request = ChoosePreferredOfferRequest {
            article_id: chocolate_id(),
            offer_id: offer,
            actor: an_actor(),
        };
        at_once(choose_preferred_offer(ports, request))
            .unwrap_or_else(|e| panic!("{e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    }

    fn choose_variant(
        &self,
        variant: VariantId,
    ) -> Result<ArticleId, Refusal<ChooseVariantForArticleOutcome>> {
        let ports = ChooseVariantForArticlePorts { writes: &self.unit };
        let request = ChooseVariantForArticleRequest {
            id: variant,
            actor: an_actor(),
        };
        at_once(choose_variant_for_article(ports, request)).unwrap_or_else(|e| panic!("{e}"))
    }

    fn change(
        &self,
        variant: VariantId,
        change: VariantChange,
    ) -> Result<ChangedVariant, Refusal<ChangeVariantOutcome>> {
        let ports = ChangeVariantPorts { writes: &self.unit };
        let request = ChangeVariantRequest {
            id: variant,
            change,
            actor: an_actor(),
        };
        at_once(change_variant(ports, request)).unwrap_or_else(|e| panic!("{e}"))
    }

    fn delete(&self, variant: VariantId) -> Result<ArticleId, Refusal<DeleteVariantOutcome>> {
        let ports = DeleteVariantPorts {
            writes: &self.unit,
            uses: &self.uses,
        };
        let request = DeleteVariantRequest {
            id: variant,
            actor: an_actor(),
        };
        at_once(delete_variant(ports, request)).unwrap_or_else(|e| panic!("{e}"))
    }

    fn delete_offer(&self, offer: OfferId) -> Result<(), Refusal<DeleteOfferOutcome>> {
        let ports = DeleteOfferPorts {
            writes: &self.unit,
            uses: &self.uses,
        };
        let request = DeleteOfferRequest {
            id: offer,
            actor: an_actor(),
        };
        at_once(delete_offer(ports, request)).unwrap_or_else(|e| panic!("{e}"))
    }

    fn listed(&self) -> OffersAndVariants {
        let ports = ListOffersOfArticlePorts {
            articles: &self.unit,
            offers: &self.unit,
            station_time: &self.station_time,
        };
        at_once(list_offers_and_variants_of_article(ports, chocolate_id()))
            .unwrap_or_else(|e| panic!("{e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }

    /// The offers of the chocolate as the stores keep them, by their identifier.
    fn offer(&self, offer: OfferId) -> Offer {
        let mut stores = self.unit.stores();
        let offers = at_once(stores.list_offers_of_article(chocolate_id()))
            .unwrap_or_else(|e| panic!("{e}"));
        offers
            .into_iter()
            .find(|kept| kept.id() == offer)
            .unwrap_or_else(|| panic!("no offer {offer}"))
    }

    /// Each offer of the chocolate: its variant, whether it is preferred in it, and whether it is
    /// the article's preferred offer.
    fn preferences(&self) -> Vec<(OfferId, Option<VariantId>, bool, bool)> {
        let mut offers: Vec<_> = self
            .listed()
            .offers
            .into_iter()
            .map(|listed| {
                let offer = listed.offer;
                (
                    offer.id(),
                    offer.variant_id(),
                    offer.is_preferred_in_variant(),
                    offer.is_preferred(),
                )
            })
            .collect();
        offers.sort_by_key(|(offer, ..)| offer.to_string());
        offers
    }

    fn entries(&self) -> Vec<ChangeEntry> {
        self.unit.recorded().into_iter().map(|r| r.entry).collect()
    }
}

fn kinds_of(entries: &[ChangeEntry]) -> Vec<(String, ChangeAction)> {
    entries
        .iter()
        .map(|entry| (entry.object_kind().to_string(), entry.action()))
        .collect()
}

#[test]
fn the_first_variants_put_every_offer_in_the_first_one_which_becomes_the_variant_for_the_article() {
    let given = Given::with(with_two_offers());

    let (first, second) = given
        .create("70 %", "64 %")
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    assert_eq!(first.name().value(), "70 %");
    assert_eq!(second.name().value(), "64 %");
    assert_eq!(second.litre_weight(), Some(&Quantity::of(1300, Unit::Gram)));
    assert_eq!(
        given.preferences(),
        [
            (offer_id(1), Some(first.id()), true, true),
            (offer_id(2), Some(first.id()), false, false),
        ]
    );
    let listed = given.listed();
    let variants: Vec<_> = listed
        .variants
        .iter()
        .map(|listed| {
            (
                listed.variant.name().value().to_string(),
                listed.offer_count,
                listed.is_for_the_article,
            )
        })
        .collect();
    assert_eq!(
        variants,
        [
            ("70 %".to_string(), 2, true),
            ("64 %".to_string(), 0, false)
        ]
    );
    assert_eq!(
        kinds_of(&given.entries()),
        [
            ("variant".to_string(), ChangeAction::Created),
            ("variant".to_string(), ChangeAction::Created),
            ("offer".to_string(), ChangeAction::Changed),
            ("offer".to_string(), ChangeAction::Changed),
        ]
    );
}

#[test]
fn the_first_variants_are_refused_with_one_name_or_on_an_article_that_has_variants() {
    let given = Given::with(with_two_offers());
    let refused = given.create("70 %", " 70  % ").map(|_| ());
    assert_eq!(
        refused.map_err(|refusal| refusal.outcome),
        Err(CreateVariantsOutcome::NameAlreadyUsed)
    );
    let refused = given.create("", "64 %").map(|_| ());
    assert_eq!(
        refused.map_err(|refusal| refusal.outcome),
        Err(CreateVariantsOutcome::InvalidFirstName)
    );

    let given = Given::with(with_variants());
    let refused = given.create("80 %", "85 %").map(|_| ());
    assert_eq!(
        refused.map_err(|refusal| refusal.outcome),
        Err(CreateVariantsOutcome::ArticleHasVariants)
    );
    assert!(given.entries().is_empty());
}

#[test]
fn a_variant_is_added_to_an_article_that_has_variants_alone_with_a_name_of_its_own() {
    let given = Given::with(with_variants());

    let added = given
        .add_variant(chocolate_id(), "85 %")
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(added.name().value(), "85 %");
    assert_eq!(
        given
            .add_variant(chocolate_id(), "64 %")
            .map_err(|refusal| refusal.outcome),
        Err(AddVariantOutcome::NameAlreadyUsed)
    );
    assert_eq!(
        given
            .add_variant(butter_id(), "Doux")
            .map_err(|refusal| refusal.outcome),
        Err(AddVariantOutcome::ArticleWithoutVariants)
    );
    assert_eq!(given.entries().len(), 1);
}

#[test]
fn an_offer_of_an_article_with_variants_names_one_of_its_variants() {
    let given = Given::with(with_variants());

    assert_eq!(
        given
            .add_offer(chocolate_id(), None)
            .map(|_| ())
            .map_err(|refusal| refusal.outcome),
        Err(AddOfferOutcome::VariantRequired)
    );
    assert_eq!(
        given
            .add_offer(chocolate_id(), Some(variant_id(9)))
            .map(|_| ())
            .map_err(|refusal| refusal.outcome),
        Err(AddOfferOutcome::UnknownVariant)
    );
    assert_eq!(
        given
            .add_offer(butter_id(), Some(variant_id(1)))
            .map(|_| ())
            .map_err(|refusal| refusal.outcome),
        Err(AddOfferOutcome::UnknownVariant)
    );

    // The first offer of "50 %" is its preferred offer, not the article's, which has one.
    let added = given
        .add_offer(chocolate_id(), Some(variant_id(3)))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let offer = given.offer(added.offer.id());
    assert_eq!(offer.variant_id(), Some(variant_id(3)));
    assert!(offer.is_preferred_in_variant());
    assert!(!offer.is_preferred());
}

#[test]
fn an_offer_chosen_in_a_variant_is_its_preferred_offer_and_the_articles_for_the_variant_for_the_article()
 {
    let given = Given::with(with_variants());

    given.choose_offer(offer_id(2));
    assert_eq!(
        given.preferences(),
        [
            (offer_id(1), Some(variant_id(1)), false, false),
            (offer_id(2), Some(variant_id(1)), true, true),
            (offer_id(3), Some(variant_id(2)), true, false),
        ]
    );

    // In another variant, the choice leaves the article's preferred offer as it is.
    let given = Given::with(
        with_variants().holding_offer(
            an_offer()
                .with_id(offer_id(7))
                .of_article(chocolate_id())
                .of_variant(variant_id(2), false)
                .build(),
        ),
    );
    given.choose_offer(offer_id(7));
    let of_the_offer_chosen = given
        .preferences()
        .into_iter()
        .filter(|(offer, ..)| [offer_id(1), offer_id(3), offer_id(7)].contains(offer))
        .collect::<Vec<_>>();
    assert_eq!(
        of_the_offer_chosen,
        [
            (offer_id(1), Some(variant_id(1)), true, true),
            (offer_id(3), Some(variant_id(2)), false, false),
            (offer_id(7), Some(variant_id(2)), true, false),
        ]
    );
}

#[test]
fn the_variant_for_the_article_gives_it_its_preferred_offer_and_one_without_offer_is_refused() {
    let given = Given::with(with_variants());

    assert_eq!(given.choose_variant(variant_id(2)), Ok(chocolate_id()));
    assert_eq!(
        given.preferences(),
        [
            (offer_id(1), Some(variant_id(1)), true, false),
            (offer_id(2), Some(variant_id(1)), false, false),
            (offer_id(3), Some(variant_id(2)), true, true),
        ]
    );
    let first = given.listed().variants[0].clone();
    assert_eq!(first.variant.id(), variant_id(2));
    assert!(first.is_for_the_article);

    assert_eq!(
        given
            .choose_variant(variant_id(3))
            .map_err(|refusal| refusal.outcome),
        Err(ChooseVariantForArticleOutcome::VariantWithoutOffer)
    );
    assert_eq!(
        given
            .choose_variant(variant_id(9))
            .map_err(|refusal| refusal.outcome),
        Err(ChooseVariantForArticleOutcome::UnknownVariant)
    );
}

#[test]
fn a_variant_is_renamed_and_a_weight_removed_lets_the_articles_count() {
    let stores = the_articles().holding_variant(
        a_variant()
            .with_id(variant_id(1))
            .of_article(chocolate_id())
            .weighing_a_litre(Quantity::of(1300, Unit::Gram))
            .build(),
    );
    let given = Given::with(stores.holding_variant(variant(2, "64 %")));

    let changed = given
        .change(
            variant_id(1),
            VariantChange {
                name: Some("72 %".to_string()),
                litre_weight: Some(None),
                ..VariantChange::default()
            },
        )
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(changed.variant.name().value(), "72 %");
    assert_eq!(changed.variant.litre_weight(), None);
    assert_eq!(
        given
            .change(
                variant_id(1),
                VariantChange {
                    name: Some("64 %".to_string()),
                    ..VariantChange::default()
                },
            )
            .map(|_| ())
            .map_err(|refusal| refusal.outcome),
        Err(ChangeVariantOutcome::NameAlreadyUsed)
    );
}

#[test]
fn a_variant_is_kept_while_it_holds_offers_or_a_recipe_asks_for_it_and_deleted_otherwise() {
    let recipe = ArticleUse::Recipe {
        id: id(0x9e2).into(),
        name: "Tarte exemple".to_string(),
    };
    let given = Given {
        uses: InMemoryArticleUses::default()
            .variant_used_by(variant_id(3), std::slice::from_ref(&recipe)),
        ..Given::with(with_variants())
    };

    assert_eq!(
        given
            .delete(variant_id(2))
            .map_err(|refusal| refusal.outcome),
        Err(DeleteVariantOutcome::VariantHasOffers)
    );
    let refused = given.delete(variant_id(3));
    assert_eq!(
        refused.map_err(|refusal| refusal.outcome),
        Err(DeleteVariantOutcome::VariantInUse { uses: vec![recipe] })
    );

    let given = Given::with(with_variants());
    assert_eq!(given.delete(variant_id(3)), Ok(chocolate_id()));
    assert_eq!(given.listed().variants.len(), 2);
    assert_eq!(
        kinds_of(&given.entries()),
        [("variant".to_string(), ChangeAction::Deleted)]
    );
}

#[test]
fn the_preferred_offer_of_a_variant_is_kept_while_its_variant_has_others() {
    let given = Given::with(
        with_variants().holding_offer(
            an_offer()
                .with_id(offer_id(7))
                .of_article(chocolate_id())
                .of_variant(variant_id(2), false)
                .build(),
        ),
    );

    assert_eq!(
        given
            .delete_offer(offer_id(3))
            .map_err(|refusal| refusal.outcome),
        Err(DeleteOfferOutcome::OfferIsPreferred)
    );
    assert_eq!(given.delete_offer(offer_id(7)), Ok(()));
    assert_eq!(given.delete_offer(offer_id(3)), Ok(()));
}

#[test]
fn an_offer_of_a_variant_converts_with_the_weights_of_its_variant() {
    // The chocolate is dosed in litres: an offer sold by mass converts with the weight of a litre
    // of its variant, and with none, the chocolate weighing none, for a variant without one.
    let stores = InMemoryPurchasing::default()
        .holding_article(
            an_article()
                .with_id(chocolate_id())
                .named("Chocolat noir exemple")
                .dosed_in(Unit::Litre)
                .build(),
        )
        .holding_supplier(a_supplier().with_id(wholesaler_id()).build())
        .holding_variant(
            a_variant()
                .with_id(variant_id(1))
                .of_article(chocolate_id())
                .weighing_a_litre(Quantity::of(1300, Unit::Gram))
                .build(),
        )
        .holding_variant(variant(2, "64 %"))
        .holding_offer(
            an_offer()
                .with_id(offer_id(1))
                .of_article(chocolate_id())
                .preferred()
                .of_variant(variant_id(1), true)
                .build(),
        )
        .holding_offer(
            an_offer()
                .with_id(offer_id(3))
                .of_article(chocolate_id())
                .of_variant(variant_id(2), true)
                .build(),
        )
        .holding_purchase_price(
            a_purchase_price()
                .with_id(id(0xd1).into())
                .of_offer(offer_id(1))
                .build(),
        )
        .holding_purchase_price(
            a_purchase_price()
                .with_id(id(0xd3).into())
                .of_offer(offer_id(3))
                .build(),
        );
    let given = Given::with(stores);

    let listed = given.listed();
    let converts = |offer: OfferId| {
        let listed = listed
            .offers
            .iter()
            .find(|listed| listed.offer.id() == offer)
            .unwrap_or_else(|| panic!("no offer {offer}"));
        !matches!(
            listed.unit_price,
            Err(comptoir_purchasing::NoUnitPriceReason::PackDoesNotConvert { .. })
        )
    };
    assert!(converts(offer_id(1)));
    assert!(!converts(offer_id(3)));
}

/// CPT-15.1: the offers of an article can be compared when the comparison opens on two offers or
/// more: two offers of an article without variants, or two of one variant, the article's or
/// another; not one offer per variant, nor no offer.
#[test]
fn the_offers_can_be_compared_when_one_variant_or_the_article_has_two() {
    let without_offers = Given::with(the_articles());
    let two_offers = Given::with(with_two_offers());
    let two_in_seventy = Given::with(with_variants());
    let one_per_variant = Given::with(with_variants());
    one_per_variant
        .delete_offer(offer_id(2))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let two_in_sixty_four = Given::with(with_variants());
    two_in_sixty_four
        .delete_offer(offer_id(2))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    two_in_sixty_four
        .add_offer(chocolate_id(), Some(variant_id(2)))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    assert_eq!(
        [
            without_offers.listed().can_be_compared,
            two_offers.listed().can_be_compared,
            two_in_seventy.listed().can_be_compared,
            one_per_variant.listed().can_be_compared,
            two_in_sixty_four.listed().can_be_compared,
        ],
        [false, true, true, false, true]
    );
}
