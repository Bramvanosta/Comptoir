//! The cases of the TypeScript's use cases of the offers (removed in CPT-06.20), each kept, run on
//! the stores of Purchasing in memory, written through the in-memory write unit with a fixed clock
//! and given identifiers. Who writes is an example assistant, as the caller names it: each entry
//! names it. Today is the day of the station fixed at the example venue, in Paris.

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{
    FixedClock, InMemoryFailure, InMemoryWriteUnit, SameIdEveryTime, TheseIds, at_once,
};
use comptoir_journal::{
    Actor, ChangeAction, ChangeEntry, ChangeRecorder, FieldChange, ObjectChange, WriteFailure,
    WriteId,
};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Amount, Dimension, Name, Quantity, Refusal, Unit};
use comptoir_purchasing::testing::{
    InMemoryArticleSales, InMemoryArticleUses, InMemoryArticleUsesReading, InMemoryPurchasing,
    a_purchase_price, a_supplier, an_article, an_offer,
};
use comptoir_purchasing::{
    AddOfferOutcome, AddOfferPorts, AddOfferRequest, Article, ArticleId, ArticleReading,
    ArticleUse, ChangeOfferOutcome, ChangeOfferPorts, ChangeOfferRequest, ChangedOffer,
    ChoosePreferredOfferOutcome, ChoosePreferredOfferPorts, ChoosePreferredOfferRequest,
    DeleteArticleOutcome, DeleteArticlePorts, DeleteArticleRequest, DeleteOfferOutcome,
    DeleteOfferPorts, DeleteOfferRequest, DeleteSupplierOutcome, DeleteSupplierPorts,
    DeleteSupplierRequest, ListOffersOfArticlePorts, ListOffersOutcome, ListedOffer,
    NoUnitPriceReason, Offer, OfferChange, OfferDetails, OfferField, OfferId, OfferOfArticle,
    OfferOfSupplier, OfferRepository, SupplierId, SupplierReading, add_offer, change_offer,
    choose_preferred_offer, delete_article, delete_offer, delete_supplier, list_offers_of_article,
    read_article_uses,
};
use serde_json::{Value, json};
use uuid::Uuid;

const NOW: &str = "2026-03-02T08:30:00Z";

fn id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

fn flour_id() -> ArticleId {
    id(0xc1).into()
}

fn butter_id() -> ArticleId {
    id(0xc2).into()
}

fn wholesaler_id() -> SupplierId {
    id(0xf1).into()
}

fn mill_id() -> SupplierId {
    id(0xf2).into()
}

fn atelier_id() -> SupplierId {
    id(0xf3).into()
}

fn unknown_id() -> Uuid {
    id(0xb9)
}

fn offer_id(n: u128) -> OfferId {
    id(0xb0 | n).into()
}

fn first_offer() -> OfferId {
    offer_id(1)
}

fn second_offer() -> OfferId {
    offer_id(2)
}

fn third_offer() -> OfferId {
    offer_id(3)
}

fn fourth_offer() -> OfferId {
    offer_id(4)
}

fn entry_id(n: u128) -> Uuid {
    id(0xe0 | n)
}

/// Who writes in these tests: an example assistant, with the name it declared.
fn an_actor() -> Actor {
    Actor::Assistant {
        name: "Assistant exemple".to_string(),
    }
}

fn one_kilogram() -> Quantity {
    Quantity::of(1, Unit::Kilogram)
}

fn one_kilogram_kept() -> Value {
    json!({ "value": { "numerator": "1", "denominator": "1" }, "unit": "kilogram" })
}

fn twenty_five_kilograms() -> Quantity {
    Quantity::of(25, Unit::Kilogram)
}

fn wholesaler_name() -> Name {
    a_supplier().build().name().clone()
}

fn mill_name() -> Name {
    a_supplier().named("Moulin exemple").build().name().clone()
}

/// The stores where the example flour, the example butter, the example wholesaler and the example
/// mill are kept, without an offer.
fn with_the_articles_and_the_suppliers() -> InMemoryPurchasing {
    InMemoryPurchasing::default()
        .holding_article(an_article().with_id(flour_id()).build())
        .holding_article(
            an_article()
                .with_id(butter_id())
                .named("Beurre exemple")
                .build(),
        )
        .holding_supplier(a_supplier().with_id(wholesaler_id()).build())
        .holding_supplier(
            a_supplier()
                .with_id(mill_id())
                .named("Moulin exemple")
                .build(),
        )
}

/// The example venue is in Paris, one hour ahead of UTC in March.
const PARIS_IN_WINTER: i32 = 1;

/// An offer of the flour as it is listed while it has no price: its unit price says so.
fn without_a_price(offer: Offer, supplier_name: Name) -> ListedOffer {
    ListedOffer {
        offer,
        supplier_name,
        current_price: None,
        unit_price: Err(NoUnitPriceReason::NoPrice),
    }
}

/// The stores in memory, the offers and the change journal written as one unit. The offers added
/// get the identifiers b1 to b4; the entries get e1 to e8. Today is 2 March 2026 at the venue.
struct Given {
    unit: InMemoryWriteUnit<InMemoryPurchasing>,
    ids: TheseIds,
    uses: InMemoryArticleUses,
    station_time: FixedStationTime,
}

impl Given {
    fn new() -> Self {
        Self::with(with_the_articles_and_the_suppliers())
    }

    fn with(stores: InMemoryPurchasing) -> Self {
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(TheseIds::new((1..=8).map(entry_id))),
            example_station(),
        );
        Self {
            unit: InMemoryWriteUnit::new(stores, recorder),
            ids: TheseIds::new((1..=4).map(|n| id(0xb0 | n))),
            uses: InMemoryArticleUses::default(),
            station_time: FixedStationTime::at(time(NOW), PARIS_IN_WINTER),
        }
    }

    fn add(&self, request: AddOfferRequest) -> Result<OfferOfArticle, Refusal<AddOfferOutcome>> {
        let ports = AddOfferPorts {
            writes: &self.unit,
            ids: &self.ids,
        };
        at_once(add_offer(ports, request)).unwrap_or_else(|e| panic!("the addition: {e}"))
    }

    fn choose_failing(
        &self,
        article_id: ArticleId,
        offer_id: OfferId,
    ) -> Result<Result<(), Refusal<ChoosePreferredOfferOutcome>>, WriteFailure<InMemoryFailure>>
    {
        let ports = ChoosePreferredOfferPorts { writes: &self.unit };
        let request = ChoosePreferredOfferRequest {
            article_id,
            offer_id,
            actor: an_actor(),
        };
        at_once(choose_preferred_offer(ports, request))
    }

    /// The choice, then, once it is kept, the offers of the article as they are now, as the
    /// TypeScript answers them with the choice.
    fn choose(
        &self,
        article_id: ArticleId,
        offer_id: OfferId,
    ) -> Result<Vec<ListedOffer>, Refusal<ChoosePreferredOfferOutcome>> {
        self.choose_failing(article_id, offer_id)
            .unwrap_or_else(|e| panic!("the choice: {e}"))?;
        Ok(self
            .list(article_id)
            .unwrap_or_else(|refusal| panic!("{}", refusal.message)))
    }

    fn change_failing(
        &self,
        id: OfferId,
        change: OfferChange,
    ) -> Result<Result<ChangedOffer, Refusal<ChangeOfferOutcome>>, WriteFailure<InMemoryFailure>>
    {
        let ports = ChangeOfferPorts {
            writes: &self.unit,
            station_time: &self.station_time,
        };
        let request = ChangeOfferRequest {
            id,
            change,
            actor: an_actor(),
        };
        at_once(change_offer(ports, request))
    }

    fn change(
        &self,
        id: OfferId,
        change: OfferChange,
    ) -> Result<ChangedOffer, Refusal<ChangeOfferOutcome>> {
        self.change_failing(id, change)
            .unwrap_or_else(|e| panic!("the change: {e}"))
    }

    fn delete_failing(
        &self,
        id: OfferId,
    ) -> Result<Result<(), Refusal<DeleteOfferOutcome>>, WriteFailure<InMemoryFailure>> {
        let ports = DeleteOfferPorts {
            writes: &self.unit,
            uses: &self.uses,
        };
        at_once(delete_offer(
            ports,
            DeleteOfferRequest {
                id,
                actor: an_actor(),
            },
        ))
    }

    fn delete(&self, id: OfferId) -> Result<(), Refusal<DeleteOfferOutcome>> {
        self.delete_failing(id)
            .unwrap_or_else(|e| panic!("the deletion: {e}"))
    }

    fn delete_supplier(&self, id: SupplierId) -> Result<(), Refusal<DeleteSupplierOutcome>> {
        let ports = DeleteSupplierPorts { writes: &self.unit };
        let request = DeleteSupplierRequest {
            id,
            actor: an_actor(),
        };
        at_once(delete_supplier(ports, request))
            .unwrap_or_else(|e| panic!("the deletion of the supplier: {e}"))
    }

    fn delete_article(&self, id: ArticleId) -> Result<(), Refusal<DeleteArticleOutcome>> {
        let ports = DeleteArticlePorts {
            writes: &self.unit,
            uses: &self.uses,
            sales: &InMemoryArticleSales::default(),
        };
        let request = DeleteArticleRequest {
            id,
            actor: an_actor(),
        };
        at_once(delete_article(ports, request))
            .unwrap_or_else(|e| panic!("the deletion of the article: {e}"))
    }

    fn list(&self, article_id: ArticleId) -> Result<Vec<ListedOffer>, Refusal<ListOffersOutcome>> {
        let ports = ListOffersOfArticlePorts {
            articles: &self.unit,
            offers: &self.unit,
            station_time: &self.station_time,
        };
        at_once(list_offers_of_article(ports, article_id))
            .unwrap_or_else(|e| panic!("the list: {e}"))
    }

    /// The offers of the article listed, or a panic.
    fn listed(&self, article_id: ArticleId) -> Vec<Offer> {
        let listed = self.list(article_id);
        let listed = listed.unwrap_or_else(|refusal| panic!("{}", refusal.message));
        listed.into_iter().map(|listed| listed.offer).collect()
    }

    /// Whether each offer of the flour is preferred, in the order listed.
    fn preferences(&self) -> Vec<(OfferId, bool)> {
        let listed = self.listed(flour_id());
        listed.iter().map(|o| (o.id(), o.is_preferred())).collect()
    }

    /// The article as the units kept it.
    fn article(&self, id: ArticleId) -> Option<Article> {
        at_once(self.unit.find_article(id)).unwrap_or_else(|e| panic!("the read: {e}"))
    }

    /// Every offer the stores keep, as the units kept them, read without their suppliers.
    fn listed_in_the_stores(&self) -> Vec<Offer> {
        let mut stores = self.unit.stores();
        at_once(stores.list_offers_of_article(flour_id()))
            .unwrap_or_else(|e| panic!("the read: {e}"))
    }

    fn entries(&self) -> Vec<ChangeEntry> {
        self.unit.recorded().into_iter().map(|r| r.entry).collect()
    }
}

/// The request that adds an offer of the flour from the wholesaler, in a pack of 1 kg.
fn of_flour() -> AddOfferRequest {
    AddOfferRequest {
        article_id: flour_id(),
        supplier_id: wholesaler_id(),
        pack_size: one_kilogram(),
        pack_name: None,
        details: OfferDetails::default(),
        actor: an_actor(),
        variant_id: None,
    }
}

fn of_flour_named(pack_name: &str) -> AddOfferRequest {
    AddOfferRequest {
        pack_name: Some(pack_name.to_string()),
        ..of_flour()
    }
}

fn of_flour_from(supplier_id: SupplierId) -> AddOfferRequest {
    AddOfferRequest {
        supplier_id,
        ..of_flour()
    }
}

fn of_flour_packed_by(pack_size: Quantity) -> AddOfferRequest {
    AddOfferRequest {
        pack_size,
        ..of_flour()
    }
}

fn of_butter() -> AddOfferRequest {
    AddOfferRequest {
        article_id: butter_id(),
        ..of_flour()
    }
}

/// The entry of an offer's change, by the example actor, on the example station, now.
fn entry(
    n: u128,
    object_id: OfferId,
    action: ChangeAction,
    fields: Vec<FieldChange>,
) -> ChangeEntry {
    ChangeEntry::of(
        entry_id(n),
        &an_actor(),
        example_station(),
        time(NOW),
        ObjectChange {
            object_kind: "offer".to_string(),
            object_id: object_id.to_string(),
            action,
            fields,
        },
    )
    .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    // Each entry the first of its write, unless a case says otherwise.
    .in_write(Some(WriteId::new(entry_id(n))))
}

fn preference(before: bool, after: bool) -> FieldChange {
    FieldChange::changed("isPreferred", json!(before), json!(after))
}

/// What the journal keeps of each entry: the offer, the action and the fields.
fn journaled(entries: &[ChangeEntry]) -> Vec<(String, ChangeAction, Vec<FieldChange>)> {
    entries
        .iter()
        .map(|e| (e.object_id().to_string(), e.action(), e.fields().to_vec()))
        .collect()
}

// Adding an offer.

/// CPT-06.3 AC2.
#[test]
fn adds_to_an_article_without_an_offer_one_with_a_pack_of_1_kg_named_plaque_which_is_its_preferred_offer_and_keeps_the_name_of_its_pack_and_journals_the_value_of_every_field()
 {
    let given = Given::new();

    let result = given.add(of_flour_named("plaque"));

    let added = an_offer()
        .with_id(first_offer())
        .in_a_pack_named("plaque")
        .preferred()
        .build();
    let offer_of_article = OfferOfArticle {
        offer: added.clone(),
        supplier_name: wholesaler_name(),
        current_price: None,
    };
    assert_eq!(result, Ok(offer_of_article));
    assert_eq!(
        (
            added.is_preferred(),
            added.pack().name(),
            added.pack().said()
        ),
        (true, Some("plaque"), "plaque, 1 kg".to_string())
    );
    assert_eq!(
        given.list(flour_id()),
        Ok(vec![without_a_price(added.clone(), wholesaler_name())])
    );
    assert_eq!(
        given.entries(),
        [entry(
            1,
            first_offer(),
            ChangeAction::Created,
            vec![
                FieldChange::created("articleId", json!(flour_id().to_string())),
                FieldChange::created("supplierId", json!(wholesaler_id().to_string())),
                FieldChange::created("packSize", one_kilogram_kept()),
                FieldChange::created("packName", json!("plaque")),
                FieldChange::created("isPreferred", json!(true)),
                FieldChange::created("brand", Value::Null),
                FieldChange::created("range", Value::Null),
                FieldChange::created("label", Value::Null),
                FieldChange::created("link", Value::Null),
                FieldChange::created("note", Value::Null),
            ],
        )]
    );
}

/// CPT-06.3 AC2.
#[test]
fn adds_a_second_offer_of_an_article_from_the_same_supplier_too_which_is_not_preferred_and_the_first_offer_of_another_article_which_is()
 {
    let given = Given::new();
    given.add(of_flour()).ok();

    let second = given.add(of_flour_packed_by(twenty_five_kilograms()));
    let of_butter = given.add(of_butter());

    let preferred = |added: Result<OfferOfArticle, Refusal<AddOfferOutcome>>| {
        added.map(|a| a.offer.is_preferred()).ok()
    };
    assert_eq!(preferred(second), Some(false));
    assert_eq!(preferred(of_butter), Some(true));
    let last_fields: Vec<Option<FieldChange>> = given
        .entries()
        .iter()
        .map(|e| {
            e.fields()
                .iter()
                .find(|field| field.name() == "isPreferred")
                .cloned()
        })
        .collect();
    assert_eq!(
        last_fields,
        [true, false, true].map(|after| Some(FieldChange::created("isPreferred", json!(after))))
    );
}

/// CPT-06.3 AC4.
#[test]
fn accepts_a_pack_in_pieces_for_an_article_dosed_in_grams_without_the_weight_of_a_piece() {
    let given = Given::new();
    let flour = given.article(flour_id()).expect("the flour is kept");

    let result = given.add(of_flour_packed_by(Quantity::of(12, Unit::Piece)));

    assert_eq!((flour.unit(), flour.piece_weight()), (Unit::Gram, None));
    let added = result.unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(added.offer.pack().size(), &Quantity::of(12, Unit::Piece));
    assert_eq!(added.offer.pack().said(), "12 pieces");
}

#[test]
fn journals_no_name_of_the_pack_as_null_for_an_offer_added_without_one() {
    let given = Given::new();

    given.add(of_flour_named("  ")).ok();

    assert_eq!(
        given.entries()[0].fields().get(3),
        Some(&FieldChange::created("packName", Value::Null))
    );
}

#[test]
fn refuses_an_article_and_a_supplier_no_one_has_the_identifier_of_and_a_pack_that_is_not_one_and_keeps_nothing()
 {
    let given = Given::new();

    let refusals = [
        given.add(AddOfferRequest {
            article_id: unknown_id().into(),
            ..of_flour()
        }),
        given.add(of_flour_from(unknown_id().into())),
        given.add(of_flour_packed_by(Quantity::of(0, Unit::Kilogram))),
        given.add(of_flour_named(&"a".repeat(61))),
    ];

    let refusal = |outcome, message: &str| {
        Err(Refusal {
            outcome,
            message: message.to_string(),
        })
    };
    assert_eq!(
        refusals,
        [
            refusal(
                AddOfferOutcome::UnknownArticle,
                &format!("no article has the identifier {}", unknown_id())
            ),
            refusal(
                AddOfferOutcome::UnknownSupplier,
                &format!("no supplier has the identifier {}", unknown_id())
            ),
            refusal(
                AddOfferOutcome::InvalidPackSize,
                "the pack size of an offer is a quantity above zero, such as 1 kg"
            ),
            refusal(
                AddOfferOutcome::InvalidPackName,
                "the name of a pack has more than 60 characters"
            ),
        ]
    );
    let fields = [
        AddOfferOutcome::InvalidPackSize,
        AddOfferOutcome::InvalidPackName,
    ]
    .map(AddOfferOutcome::field);
    assert_eq!(
        fields,
        [Some(OfferField::PackSize), Some(OfferField::PackName)]
    );
    assert_eq!(given.list(flour_id()), Ok(vec![]));
    assert_eq!(given.entries(), []);
}

#[test]
fn judges_the_pack_first_then_the_article_then_the_supplier_when_two_refusals_could_apply() {
    let given = Given::new();
    let nothing = Quantity::of(0, Unit::Kilogram);

    let refusals = [
        given.add(AddOfferRequest {
            article_id: unknown_id().into(),
            pack_size: nothing.clone(),
            ..of_flour()
        }),
        given.add(AddOfferRequest {
            supplier_id: unknown_id().into(),
            pack_size: nothing,
            ..of_flour()
        }),
        given.add(AddOfferRequest {
            article_id: unknown_id().into(),
            supplier_id: unknown_id().into(),
            ..of_flour()
        }),
    ];

    let outcomes: Vec<Option<AddOfferOutcome>> = refusals
        .iter()
        .map(|refused| refused.as_ref().err().map(|refusal| refusal.outcome))
        .collect();
    assert_eq!(
        outcomes,
        [
            Some(AddOfferOutcome::InvalidPackSize),
            Some(AddOfferOutcome::InvalidPackSize),
            Some(AddOfferOutcome::UnknownArticle),
        ]
    );
    assert_eq!(given.entries(), []);
}

// Choosing the preferred offer of an article.

/// CPT-06.3 AC3, and AC2 of this ticket.
#[test]
fn makes_the_second_of_two_offers_the_only_preferred_one_journals_that_the_first_stopped_being_it_then_that_the_second_is_and_answers_the_offers_of_the_article_with_it_first()
 {
    let given = Given::new();
    given.add(of_flour()).ok();
    given.add(of_flour_from(mill_id())).ok();

    let result = given.choose(flour_id(), second_offer());

    let chosen = an_offer()
        .with_id(second_offer())
        .from_supplier(mill_id())
        .preferred()
        .build();
    let earlier = an_offer().with_id(first_offer()).build();
    assert_eq!(
        result,
        Ok(vec![
            without_a_price(chosen.clone(), mill_name()),
            without_a_price(earlier.clone(), wholesaler_name()),
        ])
    );
    assert_eq!(given.listed(flour_id()), [chosen, earlier]);
    assert_eq!(
        given.entries()[2..],
        [
            entry(
                3,
                first_offer(),
                ChangeAction::Changed,
                vec![preference(true, false)]
            ),
            // Both changes are one write, named by its first entry.
            entry(
                4,
                second_offer(),
                ChangeAction::Changed,
                vec![preference(false, true)]
            )
            .in_write(Some(WriteId::new(entry_id(3)))),
        ]
    );
}

/// AC2 of this ticket.
#[test]
fn changes_nothing_and_records_nothing_when_the_offer_chosen_is_the_preferred_one_already_and_answers_the_offers_as_they_are()
 {
    let given = Given::new();
    given.add(of_flour()).ok();
    given.add(of_flour_from(mill_id())).ok();

    let result = given.choose(flour_id(), first_offer());

    let answered = result.map(|offers| {
        let ids = offers
            .iter()
            .map(|o| (o.offer.id(), o.offer.is_preferred()));
        ids.collect::<Vec<_>>()
    });
    assert_eq!(
        answered,
        Ok(vec![(first_offer(), true), (second_offer(), false)])
    );
    assert_eq!(given.entries().len(), 2);
}

#[test]
fn leaves_the_offers_of_the_other_articles_as_they_were() {
    let given = Given::new();
    given.add(of_flour()).ok();
    given.add(of_butter()).ok();
    given.add(of_flour_from(mill_id())).ok();

    given.choose(flour_id(), third_offer()).ok();

    let of_butter = given.listed(butter_id());
    assert_eq!(
        of_butter
            .iter()
            .map(|o| (o.id(), o.is_preferred()))
            .collect::<Vec<_>>(),
        [(second_offer(), true)]
    );
}

#[test]
fn refuses_an_article_no_one_has_the_identifier_of_and_an_offer_that_is_not_one_of_the_article_each_with_its_own_outcome_and_changes_nothing()
 {
    let given = Given::new();
    given.add(of_flour()).ok();
    given.add(of_butter()).ok();

    let refusals = [
        given.choose(unknown_id().into(), first_offer()),
        given.choose(flour_id(), unknown_id().into()),
        given.choose(flour_id(), second_offer()),
    ];

    let refusal = |outcome, message: String| Err(Refusal { outcome, message });
    assert_eq!(
        refusals,
        [
            refusal(
                ChoosePreferredOfferOutcome::UnknownArticle,
                format!("no article has the identifier {}", unknown_id())
            ),
            refusal(
                ChoosePreferredOfferOutcome::UnknownOffer,
                format!(
                    "the article has no offer with the identifier {}",
                    unknown_id()
                )
            ),
            refusal(
                ChoosePreferredOfferOutcome::UnknownOffer,
                format!(
                    "the article has no offer with the identifier {}",
                    second_offer()
                )
            ),
        ]
    );
    assert!(given.listed(butter_id())[0].is_preferred());
    assert_eq!(given.entries().len(), 2);
}

/// The journal cannot record the second entry of the choice: the broken generator gives it the
/// identifier of the first, which the journal refuses, as the TypeScript gives it none.
#[test]
fn keeps_the_earlier_preferred_offer_as_it_was_when_the_journal_cannot_record_the_choice() {
    let stores = with_the_articles_and_the_suppliers()
        .holding_offer(an_offer().with_id(first_offer()).preferred().build())
        .holding_offer(
            an_offer()
                .with_id(second_offer())
                .from_supplier(mill_id())
                .build(),
        );
    let recorder = ChangeRecorder::new(
        Arc::new(FixedClock::at(time(NOW))),
        Arc::new(SameIdEveryTime(entry_id(1))),
        example_station(),
    );
    let given = Given {
        unit: InMemoryWriteUnit::new(stores, recorder),
        ..Given::new()
    };

    let choosing = given.choose_failing(flour_id(), second_offer());

    let Err(WriteFailure::Failed(InMemoryFailure(failure))) = choosing else {
        panic!("the choice did not fail: {choosing:?}");
    };
    assert_eq!(
        failure,
        format!(
            "an entry of the change journal has the identifier {} already",
            entry_id(1)
        )
    );
    assert_eq!(
        given.preferences(),
        [(first_offer(), true), (second_offer(), false)]
    );
    assert_eq!(given.entries(), []);
}

// Changing the pack of an offer.

#[test]
fn keeps_the_pack_size_and_the_name_of_the_pack_given_answers_the_offer_with_the_name_of_its_supplier_and_journals_the_fields_that_changed_with_their_value_before_and_after()
 {
    let given = Given::new();
    given.add(of_flour_named("plaque")).ok();

    let result = given.change(
        first_offer(),
        OfferChange {
            pack_size: Some(twenty_five_kilograms()),
            pack_name: Some(None),
            ..OfferChange::default()
        },
    );

    let changed = an_offer()
        .with_id(first_offer())
        .packed_by(twenty_five_kilograms())
        .preferred()
        .build();
    assert_eq!(
        result,
        Ok(ChangedOffer {
            offer: changed,
            supplier_name: wholesaler_name(),
            current_price: None,
            changed_fields: vec![OfferField::PackSize, OfferField::PackName],
        })
    );
    assert_eq!(
        given.entries().get(1),
        Some(&entry(
            2,
            first_offer(),
            ChangeAction::Changed,
            vec![
                FieldChange::changed(
                    "packSize",
                    one_kilogram_kept(),
                    json!({ "value": { "numerator": "25", "denominator": "1" }, "unit": "kilogram" }),
                ),
                FieldChange::changed("packName", json!("plaque"), Value::Null),
            ],
        ))
    );
}

#[test]
fn changes_the_pack_of_an_offer_that_is_not_preferred_and_leaves_the_preference_of_every_offer_of_the_article_as_it_was_with_one_entry()
 {
    let given = Given::new();
    given.add(of_flour()).ok();
    given.add(of_flour_from(mill_id())).ok();

    let named_sac = OfferChange {
        pack_name: Some(Some("sac".to_string())),
        ..OfferChange::default()
    };
    given.change(second_offer(), named_sac).ok();

    let listed = given.listed(flour_id());
    assert_eq!(
        given.preferences(),
        [(first_offer(), true), (second_offer(), false)]
    );
    assert_eq!(listed[1].pack().name(), Some("sac"));
    assert_eq!(
        journaled(&given.entries()[2..]),
        [(
            second_offer().to_string(),
            ChangeAction::Changed,
            vec![FieldChange::changed("packName", Value::Null, json!("sac"))]
        )]
    );
}

#[test]
fn records_no_entry_for_a_change_that_changes_nothing_and_refuses_an_identifier_no_offer_has_and_a_pack_that_is_not_one()
 {
    let given = Given::new();
    given.add(of_flour_named("plaque")).ok();

    let unchanged = given.change(
        first_offer(),
        OfferChange {
            pack_size: Some(one_kilogram()),
            pack_name: Some(Some(" plaque".to_string())),
            ..OfferChange::default()
        },
    );
    let unknown = given.change(
        unknown_id().into(),
        OfferChange {
            pack_name: Some(Some("sac".to_string())),
            ..OfferChange::default()
        },
    );
    let refused = given.change(
        first_offer(),
        OfferChange {
            pack_size: Some(Quantity::of(-1, Unit::Gram)),
            ..OfferChange::default()
        },
    );

    assert_eq!(unchanged.map(|changed| changed.changed_fields), Ok(vec![]));
    assert_eq!(
        unknown,
        Err(Refusal {
            outcome: ChangeOfferOutcome::UnknownOffer,
            message: format!("no offer has the identifier {}", unknown_id()),
        })
    );
    let refused = refused.map_err(|refusal| (refusal.outcome, refusal.outcome.field()));
    assert_eq!(
        refused,
        Err((
            ChangeOfferOutcome::InvalidPackSize,
            Some(OfferField::PackSize)
        ))
    );
    assert_eq!(given.entries().len(), 1);
}

/// Beyond the TypeScript: the refusal of a name of a pack names its field, as the one of a size
/// does.
#[test]
fn refuses_a_name_of_the_pack_that_is_not_one_and_names_its_field() {
    let given = Given::new();
    given.add(of_flour()).ok();

    let refused = given.change(
        first_offer(),
        OfferChange {
            pack_name: Some(Some("a".repeat(61))),
            ..OfferChange::default()
        },
    );

    let refused = refused.map_err(|refusal| (refusal.outcome, refusal.outcome.field()));
    assert_eq!(
        refused,
        Err((
            ChangeOfferOutcome::InvalidPackName,
            Some(OfferField::PackName)
        ))
    );
    assert_eq!(given.entries().len(), 1);
}

/// Beyond the TypeScript, which throws: an offer kept without its supplier is a fault of the
/// stores, which fails the unit, never a refusal.
#[test]
fn fails_a_change_of_an_offer_kept_without_its_supplier_and_records_nothing() {
    let without_its_supplier = an_offer()
        .with_id(first_offer())
        .from_supplier(atelier_id())
        .preferred()
        .build();
    let given =
        Given::with(with_the_articles_and_the_suppliers().holding_offer(without_its_supplier));

    let changing = given.change_failing(
        first_offer(),
        OfferChange {
            pack_name: Some(Some("sac".to_string())),
            ..OfferChange::default()
        },
    );

    assert_failed_with(
        changing,
        &format!("the offer {} is kept without its supplier", first_offer()),
    );
    assert_eq!(
        given.listed_in_the_stores(),
        [an_offer()
            .with_id(first_offer())
            .from_supplier(atelier_id())
            .preferred()
            .build()]
    );
    assert_eq!(given.entries(), []);
}

// A write of an offer that answers that it wrote nothing, although the offer was just read in the
// unit (AC3 of this ticket).

/// The stores in memory, but for the second offer, which they answer they neither replaced nor
/// removed, holding the two offers of the flour as two additions keep them.
fn given_two_offers_one_written_nothing_of() -> Given {
    let given =
        Given::with(with_the_articles_and_the_suppliers().writing_nothing_of_offer(second_offer()));
    given.add(of_flour()).ok();
    given.add(of_flour_from(mill_id())).ok();
    given
}

fn assert_nothing_changed(given: &Given) {
    assert_eq!(
        given.listed(flour_id()),
        [
            an_offer().with_id(first_offer()).preferred().build(),
            an_offer()
                .with_id(second_offer())
                .from_supplier(mill_id())
                .build(),
        ]
    );
    assert_eq!(given.entries().len(), 2);
}

fn assert_failed_with<T: std::fmt::Debug>(
    result: Result<T, WriteFailure<InMemoryFailure>>,
    message: &str,
) {
    let Err(WriteFailure::Failed(InMemoryFailure(failure))) = result else {
        panic!("the write did not fail: {result:?}");
    };
    assert_eq!(failure, message);
}

#[test]
fn throws_out_of_a_choice_whose_unit_keeps_nothing_the_earlier_preferred_offer_is_still_the_preferred_one()
 {
    let given = given_two_offers_one_written_nothing_of();

    let choosing = given.choose_failing(flour_id(), second_offer());

    assert_failed_with(
        choosing,
        &format!(
            "the offer {}, read in the same unit, was not replaced",
            second_offer()
        ),
    );
    assert_nothing_changed(&given);
}

#[test]
fn throws_out_of_a_change_of_the_pack_and_out_of_a_deletion_and_records_nothing() {
    let given = given_two_offers_one_written_nothing_of();

    let named_sac = OfferChange {
        pack_name: Some(Some("sac".to_string())),
        ..OfferChange::default()
    };
    let changing = given.change_failing(second_offer(), named_sac);
    let deleting = given.delete_failing(second_offer());

    assert_failed_with(
        changing,
        &format!(
            "the offer {}, read in the same unit, was not replaced",
            second_offer()
        ),
    );
    assert_failed_with(
        deleting,
        &format!(
            "the offer {}, read in the same unit, was not removed",
            second_offer()
        ),
    );
    assert_nothing_changed(&given);
}

// The offers of an article.

/// Beyond the TypeScript's data: "Moulin" and "Grossiste" come before "atelier" by their bytes.
#[test]
fn are_listed_the_preferred_one_first_then_by_the_name_of_their_supplier_whatever_the_case_of_its_letters_then_by_their_pack_as_it_is_said()
 {
    let atelier = a_supplier().with_id(atelier_id()).named("atelier exemple");
    let given =
        Given::with(with_the_articles_and_the_suppliers().holding_supplier(atelier.build()));
    given
        .add(AddOfferRequest {
            supplier_id: mill_id(),
            ..of_flour_named("sac")
        })
        .ok();
    given.add(of_flour_packed_by(twenty_five_kilograms())).ok();
    given.add(of_flour()).ok();
    given.add(of_flour_from(atelier_id())).ok();

    let listed = given
        .list(flour_id())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    let said: Vec<(&str, String)> = listed
        .iter()
        .map(|o| (o.supplier_name.value(), o.offer.pack().said()))
        .collect();
    assert_eq!(
        said,
        [
            ("Moulin exemple", "sac, 1 kg".to_string()),
            ("atelier exemple", "1 kg".to_string()),
            ("Grossiste exemple", "1 kg".to_string()),
            ("Grossiste exemple", "25 kg".to_string()),
        ]
    );
}

/// The offers are kept before the unit is composed, the third, the first and the second after the
/// preferred one, as the TypeScript keeps them after it.
#[test]
fn are_listed_in_the_order_of_their_identifiers_when_they_have_the_same_supplier_and_the_same_pack_whatever_the_order_they_are_kept_in()
 {
    let stores = [fourth_offer(), second_offer(), third_offer()]
        .into_iter()
        .fold(
            with_the_articles_and_the_suppliers().holding_offer(
                an_offer()
                    .with_id(first_offer())
                    .from_supplier(mill_id())
                    .preferred()
                    .build(),
            ),
            |stores, id| stores.holding_offer(an_offer().with_id(id).build()),
        );
    let given = Given::with(stores);

    let ids: Vec<OfferId> = given.listed(flour_id()).iter().map(Offer::id).collect();

    assert_eq!(
        ids,
        [first_offer(), second_offer(), third_offer(), fourth_offer()]
    );
}

/// CPT-06.7. The offers and their prices are kept before the unit is composed: the TypeScript adds
/// the offers through the use case first, which gives them these identifiers, packs and
/// preferences, then keeps the prices.
#[test]
fn are_listed_each_with_its_own_unit_price_today_at_the_venue_priced_without_a_price_a_price_that_waits_included_or_with_a_pack_that_does_not_convert()
 {
    let price = |n: u128, offer_id: OfferId, date: &str| {
        a_purchase_price()
            .with_id(id(0xd0 | n).into())
            .of_offer(offer_id)
            .dated(date)
    };
    let stores = with_the_articles_and_the_suppliers()
        .holding_offer(
            an_offer()
                .with_id(first_offer())
                .packed_by(twenty_five_kilograms())
                .in_a_pack_named("sac")
                .preferred()
                .build(),
        )
        .holding_offer(
            an_offer()
                .with_id(second_offer())
                .from_supplier(mill_id())
                .build(),
        )
        .holding_offer(
            an_offer()
                .with_id(third_offer())
                .packed_by(Quantity::of(10, Unit::Piece))
                .build(),
        )
        .holding_purchase_price(
            price(1, first_offer(), "2026-03-01")
                .of(Amount::of_cents(2300))
                .build(),
        )
        .holding_purchase_price(price(2, second_offer(), "2026-03-03").build())
        .holding_purchase_price(price(3, third_offer(), "2026-03-01").build());
    let given = Given::with(stores);

    let listed = given
        .list(flour_id())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    let unit_prices: Vec<(OfferId, Result<String, NoUnitPriceReason>)> = listed
        .into_iter()
        .map(|listed| {
            let said = listed.unit_price.map(|priced| {
                let euros = priced.amount.euros();
                let unit = priced.per.unit();
                format!("{}/{} per {unit}", euros.numerator(), euros.denominator())
            });
            (listed.offer.id(), said)
        })
        .collect();
    assert_eq!(
        unit_prices,
        [
            (first_offer(), Ok("23/25 per kilogram".to_string())),
            (
                third_offer(),
                Err(NoUnitPriceReason::PackDoesNotConvert {
                    from: Dimension::Piece,
                    to: Dimension::Mass,
                })
            ),
            (second_offer(), Err(NoUnitPriceReason::NoPrice)),
        ]
    );
}

#[test]
fn are_none_for_an_article_without_an_offer_and_are_refused_for_an_identifier_no_article_has() {
    let given = Given::new();

    assert_eq!(given.list(flour_id()), Ok(vec![]));
    assert_eq!(
        given.list(unknown_id().into()),
        Err(Refusal {
            outcome: ListOffersOutcome::UnknownArticle,
            message: format!("no article has the identifier {}", unknown_id()),
        })
    );
}

// What uses an article.

/// Beyond the TypeScript: two offers said alike, from one supplier in one pack, are named in the
/// order of their identifiers, whatever the order they are kept in; and the offers come before what
/// a test tells, which stands for the recipes, even a recipe whose name comes first.
#[test]
fn names_the_offers_of_an_article_in_the_order_of_their_identifiers_when_they_are_said_alike_before_its_recipes()
 {
    let stores = with_the_articles_and_the_suppliers()
        .holding_offer(an_offer().with_id(third_offer()).preferred().build())
        .holding_offer(an_offer().with_id(second_offer()).build());
    let recipe = ArticleUse::Recipe {
        id: id(0x9e2).into(),
        name: "A recette exemple".to_string(),
    };
    let given = Given {
        uses: InMemoryArticleUses::default().used_by(flour_id(), std::slice::from_ref(&recipe)),
        ..Given::with(stores)
    };

    let reading = InMemoryArticleUsesReading {
        unit: given.unit.clone(),
        uses: given.uses.clone(),
    };
    let uses = at_once(read_article_uses(&reading, flour_id()))
        .unwrap_or_else(|e| panic!("the uses: {e}"));

    let offer = |id| ArticleUse::Offer {
        id,
        name: "Grossiste exemple, 1 kg".to_string(),
    };
    assert_eq!(
        uses,
        Ok(vec![offer(second_offer()), offer(third_offer()), recipe])
    );
}

// Deleting an offer, and what has offers.

/// CPT-06.3 AC5.
#[test]
fn deletes_an_offer_that_is_not_the_preferred_one_of_its_article_which_leaves_the_offers_of_the_article_and_journals_the_value_every_field_had()
 {
    let given = Given::new();
    given.add(of_flour()).ok();
    given
        .add(AddOfferRequest {
            supplier_id: mill_id(),
            ..of_flour_named("sac")
        })
        .ok();

    let result = given.delete(second_offer());

    assert_eq!(result, Ok(()));
    assert_eq!(given.preferences(), [(first_offer(), true)]);
    assert_eq!(
        given.entries().get(2),
        Some(&entry(
            3,
            second_offer(),
            ChangeAction::Deleted,
            vec![
                FieldChange::deleted("articleId", json!(flour_id().to_string())),
                FieldChange::deleted("supplierId", json!(mill_id().to_string())),
                FieldChange::deleted("packSize", one_kilogram_kept()),
                FieldChange::deleted("packName", json!("sac")),
                FieldChange::deleted("isPreferred", json!(false)),
                FieldChange::deleted("brand", Value::Null),
                FieldChange::deleted("range", Value::Null),
                FieldChange::deleted("label", Value::Null),
                FieldChange::deleted("link", Value::Null),
                FieldChange::deleted("note", Value::Null),
            ],
        ))
    );
}

#[test]
fn refuses_to_delete_the_preferred_offer_of_an_article_that_has_other_offers_with_a_message_that_says_to_choose_another_first_then_deletes_it_once_it_is_the_only_one_the_article_has_no_offer()
 {
    let given = Given::new();
    given.add(of_flour()).ok();
    given.add(of_flour_from(mill_id())).ok();

    let refused = given.delete(first_offer());
    given.delete(second_offer()).ok();
    let deleted = given.delete(first_offer());

    assert_eq!(
        refused,
        Err(Refusal {
            outcome: DeleteOfferOutcome::OfferIsPreferred,
            message: "the offer is the preferred one of an article that has other offers: choose another offer of the article as the preferred one first".to_string(),
        })
    );
    assert_eq!(deleted, Ok(()));
    assert_eq!(given.list(flour_id()), Ok(vec![]));
    let actions: Vec<ChangeAction> = given.entries().iter().map(ChangeEntry::action).collect();
    assert_eq!(
        actions,
        [
            ChangeAction::Created,
            ChangeAction::Created,
            ChangeAction::Deleted,
            ChangeAction::Deleted,
        ]
    );
}

#[test]
fn refuses_to_delete_an_offer_recipes_are_costed_at_naming_them_and_keeps_it_with_its_entries() {
    let recipe = ArticleUse::Recipe {
        id: id(0x9e2).into(),
        name: "Tarte exemple".to_string(),
    };
    let given = Given {
        uses: InMemoryArticleUses::default()
            .offer_used_by(second_offer(), std::slice::from_ref(&recipe)),
        ..Given::new()
    };
    given.add(of_flour()).ok();
    given.add(of_flour_from(mill_id())).ok();

    let refused = given.delete(second_offer());

    assert_eq!(
        refused,
        Err(Refusal {
            outcome: DeleteOfferOutcome::OfferInUse { uses: vec![recipe] },
            message: "the offer cannot be deleted: it is used by the recipe \"Tarte exemple\""
                .to_string(),
        })
    );
    assert_eq!(
        given.preferences(),
        [(first_offer(), true), (second_offer(), false)]
    );
    assert_eq!(given.entries().len(), 2);
}

#[test]
fn refuses_to_delete_an_offer_no_one_has_the_identifier_of() {
    let given = Given::new();

    assert_eq!(
        given.delete(unknown_id().into()),
        Err(Refusal {
            outcome: DeleteOfferOutcome::UnknownOffer,
            message: format!("no offer has the identifier {}", unknown_id()),
        })
    );
}

/// CPT-06.3 AC5.
#[test]
fn refuses_to_delete_a_supplier_with_an_offer_and_names_the_offer_by_its_article_and_its_pack_then_deletes_the_supplier_once_it_has_no_offer()
 {
    let given = Given::new();
    given.add(of_flour_named("plaque")).ok();

    let refused = given.delete_supplier(wholesaler_id());
    let without_an_offer = given.delete_supplier(mill_id());
    given.delete(first_offer()).ok();
    let deleted = given.delete_supplier(wholesaler_id());

    let plaque = an_offer().in_a_pack_named("plaque").build();
    assert_eq!(
        refused,
        Err(Refusal {
            outcome: DeleteSupplierOutcome::SupplierInUse {
                offers: vec![OfferOfSupplier {
                    offer_id: first_offer(),
                    article_id: flour_id(),
                    article_name: "Farine exemple T55".to_string(),
                    pack: plaque.pack().clone(),
                }],
            },
            message: "the supplier \"Grossiste exemple\" cannot be deleted: it is used by the offer \"Farine exemple T55, plaque, 1 kg\"".to_string(),
        })
    );
    assert_eq!(plaque.pack().said(), "plaque, 1 kg");
    assert_eq!((without_an_offer, deleted), (Ok(()), Ok(())));
    let suppliers = at_once(given.unit.list_suppliers());
    assert_eq!(suppliers.map(|listed| listed.len()), Ok(0));
}

#[test]
fn refuses_to_delete_an_article_with_offers_and_names_each_by_its_supplier_and_its_pack_then_deletes_the_article_once_it_has_none()
 {
    let given = Given::new();
    given
        .add(AddOfferRequest {
            supplier_id: mill_id(),
            ..of_flour_named("sac")
        })
        .ok();
    given
        .add(of_flour_packed_by(Quantity::of(500, Unit::Gram)))
        .ok();

    let refused = given.delete_article(flour_id());
    given.delete(second_offer()).ok();
    given.delete(first_offer()).ok();
    let deleted = given.delete_article(flour_id());

    assert_eq!(
        refused,
        Err(Refusal {
            outcome: DeleteArticleOutcome::ArticleInUse {
                uses: vec![
                    ArticleUse::Offer {
                        id: second_offer(),
                        name: "Grossiste exemple, 500 g".to_string(),
                    },
                    ArticleUse::Offer {
                        id: first_offer(),
                        name: "Moulin exemple, sac, 1 kg".to_string(),
                    },
                ],
            },
            message: "the article \"Farine exemple T55\" cannot be deleted: it is used by the offer \"Grossiste exemple, 500 g\", the offer \"Moulin exemple, sac, 1 kg\"".to_string(),
        })
    );
    assert_eq!(deleted, Ok(()));
    assert_eq!(given.article(flour_id()), None);
}
