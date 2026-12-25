//! The undo of a write of Purchasing from the change journal (CPT-16.1), on the stores of
//! Purchasing in memory holding the example data, written through the in-memory write unit whose
//! journal the stores read inside a unit, with a clock a test moves. The example data's today is
//! 30 November 2026 at the venue, in Paris, one hour ahead of UTC. Every name and figure is an
//! example of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod invoices_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod recording_support;
mod support;

use std::sync::Arc;

use comptoir_example_data::{article_id, offer_id, supplier_id};
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{
    FixedClock, IdsInOrder, InMemoryFailure, InMemoryJournal, InMemoryWriteUnit, at_once,
};
use comptoir_journal::{
    Actor, ChangeAction, ChangeRecorder, LaterChange, RecordedEntry, UndoOutcome, WriteFailure,
    WriteId,
};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Amount, Quantity, Refusal, Unit};
use comptoir_purchasing::testing::{
    InMemoryArticleSales, InMemoryArticleUses, InMemoryPurchasing, day,
};
use comptoir_purchasing::{
    AddOfferPorts, AddOfferRequest, AddPurchasePricePorts, AddPurchasePriceRequest, ArticleId,
    ArticleType, ArticleUse, ChangeSupplierPorts, ChangeSupplierRequest, CorrectPurchasePricePorts,
    CorrectPurchasePriceRequest, CreateArticlePorts, CreateArticleRequest, DeleteArticleOutcome,
    OfferDetails, OfferId, PurchasePrice, PurchasePriceReading, SupplierChange, SupplierReading,
    UndoPurchasingWriteOutcome, UndoPurchasingWritePorts, UndoPurchasingWriteRequest, add_offer,
    add_purchase_price, change_supplier, correct_purchase_price, create_article,
    current_price_among, undo_purchasing_write,
};
use support::the_example_data;

/// The example data's today, at 10:00 at the venue.
const NOW: &str = "2026-11-30T09:00:00Z";
/// The example venue is in Paris, one hour ahead of UTC in November.
const PARIS_IN_WINTER: i32 = 1;

/// The assistant that writes, with the name it declared.
fn assistant() -> Actor {
    Actor::Assistant {
        name: "Assistant exemple".to_string(),
    }
}

/// The offer "plaque" of Beurre doux 82 % at Laiterie exemple.
fn plaque_of_butter() -> OfferId {
    offer_id::BEURRE_LAITERIE.into()
}

type Undone =
    Result<Result<(), Refusal<UndoPurchasingWriteOutcome>>, WriteFailure<InMemoryFailure>>;

/// The stores holding the example data, the unit whose journal they read, and the clock.
struct Given {
    unit: InMemoryWriteUnit<InMemoryPurchasing>,
    clock: Arc<FixedClock>,
    ids: Arc<IdsInOrder>,
    station_time: FixedStationTime,
}

impl Given {
    fn new() -> Self {
        let journal = InMemoryJournal::default();
        let clock = Arc::new(FixedClock::at(time(NOW)));
        let ids = Arc::new(IdsInOrder::default());
        let recorder = ChangeRecorder::new(clock.clone(), ids.clone(), example_station());
        let stores = the_example_data().reading(journal.clone());
        Self {
            unit: InMemoryWriteUnit::on(journal, stores, recorder),
            clock,
            ids,
            station_time: FixedStationTime::at(time(NOW), PARIS_IN_WINTER),
        }
    }

    /// The clock at another instant, for the writes after.
    fn at(&self, instant: &str) {
        self.clock.set(time(instant));
    }

    /// The write of the latest entry of the journal.
    fn latest_write(&self) -> WriteId {
        self.latest()
            .entry
            .write()
            .expect("the write of the latest entry")
    }

    fn latest(&self) -> RecordedEntry {
        self.unit.recorded().pop().expect("an entry")
    }

    fn add_price(&self, offer: OfferId, date: &str, cents: u32, actor: Actor) -> PurchasePrice {
        let ports = AddPurchasePricePorts {
            writes: &self.unit,
            ids: self.ids.as_ref(),
            station_time: &self.station_time,
        };
        let request = AddPurchasePriceRequest {
            offer_id: offer,
            date: day(date),
            amount: Amount::of_cents(cents),
            actor,
        };
        at_once(add_purchase_price(ports, request))
            .unwrap_or_else(|e| panic!("the addition: {e}"))
            .unwrap_or_else(|refusal| panic!("the addition: {}", refusal.message))
    }

    /// Undoes the write by the person at the station.
    fn undo(&self, write: WriteId) -> Undone {
        self.undo_with(write, &InMemoryArticleUses::default())
    }

    /// Undoes the write by the person at the station, these using the articles.
    fn undo_with(&self, write: WriteId, uses: &InMemoryArticleUses) -> Undone {
        let ports = UndoPurchasingWritePorts {
            writes: &self.unit,
            uses,
            sales: &InMemoryArticleSales::default(),
        };
        let request = UndoPurchasingWriteRequest {
            write,
            actor: Actor::Person,
        };
        at_once(undo_purchasing_write(ports, request))
    }

    fn prices_of(&self, offer: OfferId) -> Vec<PurchasePrice> {
        at_once(self.unit.purchase_prices_of_offer(offer)).expect("the prices")
    }

    /// The current price of the offer on the example data's today.
    fn current_price_of(&self, offer: OfferId) -> Option<PurchasePrice> {
        current_price_among(&self.prices_of(offer), &day("2026-11-30")).cloned()
    }
}

/// AC1: a price of 9,70 € added from 30 November 2026 by an assistant, undone: the price is
/// deleted, 9,40 € of 12 November 2026 is the current price again, and the journal holds the
/// deletion as the undo of the write, by the person.
#[test]
fn ac1_a_price_added_by_an_assistant_is_deleted_by_its_undo() {
    let given = Given::new();
    let added = given.add_price(plaque_of_butter(), "2026-11-30", 970, assistant());
    let write = given.latest_write();
    assert_eq!(
        given.current_price_of(plaque_of_butter()),
        Some(added.clone())
    );

    let undone = given.undo(write);

    assert_eq!(undone.expect("no failure"), Ok(()));
    let current = given.current_price_of(plaque_of_butter()).expect("a price");
    assert_eq!(
        (current.date().to_string(), current.amount()),
        ("2026-11-12".to_string(), &Amount::of_cents(940))
    );
    assert!(!given.prices_of(plaque_of_butter()).contains(&added));
    let entry = given.latest().entry;
    assert_eq!(
        (entry.object_kind(), entry.object_id(), entry.action()),
        (
            "purchase-price",
            added.id().to_string().as_str(),
            ChangeAction::Deleted
        )
    );
    assert_eq!(entry.undoes(), Some(write));
    assert_eq!(entry.actor(), &Actor::Person);
}

/// AC2: a supplier's note changed, undone: it reads as it was, the entry an undo of that write.
#[test]
fn ac2_a_note_changed_reads_as_it_was_once_undone() {
    let given = Given::new();
    let primeur = supplier_id::PRIMEUR.into();
    let ports = ChangeSupplierPorts {
        suppliers: &given.unit,
        writes: &given.unit,
    };
    let request = ChangeSupplierRequest {
        id: primeur,
        change: SupplierChange {
            name: None,
            note: Some(Some("Au marché, le samedi".to_string())),
        },
        actor: assistant(),
    };
    at_once(change_supplier(ports, request))
        .expect("no failure")
        .expect("the change");
    let write = given.latest_write();

    let undone = given.undo(write);

    assert_eq!(undone.expect("no failure"), Ok(()));
    let supplier = at_once(given.unit.find_supplier(primeur))
        .expect("the read")
        .expect("the supplier");
    assert_eq!(supplier.note(), Some("Au marché, le jeudi"));
    let entry = given.latest().entry;
    assert_eq!(
        (entry.object_kind(), entry.action(), entry.undoes()),
        ("supplier", ChangeAction::Changed, Some(write))
    );
}

/// AC3: the undo of AC1 undone in turn: the price of 9,70 € is back with its identifier,
/// journaled as the undo of the undo.
#[test]
fn ac3_the_undo_of_an_undo_brings_the_price_back() {
    let given = Given::new();
    let added = given.add_price(plaque_of_butter(), "2026-11-30", 970, assistant());
    let write = given.latest_write();
    given.undo(write).expect("no failure").expect("the undo");
    let undo = given.latest_write();

    let undone = given.undo(undo);

    assert_eq!(undone.expect("no failure"), Ok(()));
    assert_eq!(
        given.current_price_of(plaque_of_butter()),
        Some(added.clone())
    );
    let entry = given.latest().entry;
    assert_eq!(
        (entry.object_id(), entry.action(), entry.undoes()),
        (
            added.id().to_string().as_str(),
            ChangeAction::Created,
            Some(undo)
        )
    );
}

/// AC4: a price added, then corrected by a later write: the first write is refused as
/// `changed_since`, naming the price and the time of the correction, and nothing is written.
#[test]
fn ac4_a_price_corrected_since_stops_the_undo_of_its_addition() {
    let given = Given::new();
    let added = given.add_price(plaque_of_butter(), "2026-11-30", 970, assistant());
    let write = given.latest_write();
    given.at("2026-11-30T14:02:00Z");
    let ports = CorrectPurchasePricePorts {
        writes: &given.unit,
    };
    let request = CorrectPurchasePriceRequest {
        id: added.id(),
        amount: Amount::of_cents(975),
        actor: Actor::Person,
    };
    at_once(correct_purchase_price(ports, request))
        .expect("no failure")
        .expect("the correction");
    let correction = given.latest_write();
    let (journal, stores) = (given.unit.recorded(), given.unit.stores());

    let undone = given.undo(write);

    let refusal = undone.expect("no failure").expect_err("refused");
    assert_eq!(
        refusal.outcome,
        UndoPurchasingWriteOutcome::Undo(UndoOutcome::ChangedSince(LaterChange {
            write: correction,
            object_kind: "purchase-price".to_string(),
            object_id: added.id().to_string(),
            happened_at: time("2026-11-30T14:02:00Z"),
        }))
    );
    assert_eq!(given.unit.recorded(), journal);
    assert_eq!(given.unit.stores(), stores);
}

/// AC5: an article created by an assistant, then an offer added to it: the undo of the creation is
/// refused with the refusal of the deletion of an article in use, and nothing is written.
#[test]
fn ac5_an_article_an_offer_uses_is_refused_the_undo_of_its_creation() {
    let given = Given::new();
    let ports = CreateArticlePorts {
        articles: &given.unit,
        writes: &given.unit,
        ids: given.ids.as_ref(),
    };
    let request = CreateArticleRequest {
        name: "Crème fraîche exemple".to_string(),
        article_type: ArticleType::Ingredient,
        unit: Unit::Gram,
        piece_weight: None,
        litre_weight: None,
        icon: None,
        actor: assistant(),
    };
    let article = at_once(create_article(ports, request))
        .expect("no failure")
        .expect("the article");
    let creation = given.latest_write();
    let article_id: ArticleId = article.id();
    let ports = AddOfferPorts {
        writes: &given.unit,
        ids: given.ids.as_ref(),
    };
    let request = AddOfferRequest {
        article_id,
        supplier_id: supplier_id::LAITERIE.into(),
        pack_size: Quantity::of(1, Unit::Kilogram),
        pack_name: Some("pot".to_string()),
        details: OfferDetails::default(),
        variant_id: None,
        actor: assistant(),
    };
    let offer = at_once(add_offer(ports, request))
        .expect("no failure")
        .expect("the offer");
    let (journal, stores) = (given.unit.recorded(), given.unit.stores());

    let undone = given.undo(creation);

    let refusal = undone.expect("no failure").expect_err("refused");
    let UndoPurchasingWriteOutcome::ArticleNotDeleted(DeleteArticleOutcome::ArticleInUse { uses }) =
        refusal.outcome
    else {
        panic!("an article in use: {refusal:?}");
    };
    assert!(
        matches!(uses.as_slice(), [ArticleUse::Offer { id, .. }] if *id == offer.offer.id()),
        "{uses:?}"
    );
    assert_eq!(given.unit.recorded(), journal);
    assert_eq!(given.unit.stores(), stores);
}

/// A write of the system, the example data loaded, does not undo.
#[test]
fn a_write_of_the_system_does_not_undo() {
    let given = Given::new();
    let loading = Actor::System {
        name: "donnees-exemple".to_string(),
    };
    given.add_price(plaque_of_butter(), "2026-11-30", 970, loading);

    let undone = given.undo(given.latest_write());

    let refusal = undone.expect("no failure").expect_err("refused");
    assert_eq!(
        refusal.outcome,
        UndoPurchasingWriteOutcome::Undo(UndoOutcome::NotUndoable)
    );
}

/// A write undone has nothing left to undo: its undo is undone to bring it back.
#[test]
fn a_write_undone_has_nothing_left_to_undo() {
    let given = Given::new();
    given.add_price(plaque_of_butter(), "2026-11-30", 970, assistant());
    let write = given.latest_write();
    given.undo(write).expect("no failure").expect("the undo");

    let undone = given.undo(write);

    let refusal = undone.expect("no failure").expect_err("refused");
    assert_eq!(
        refusal.outcome,
        UndoPurchasingWriteOutcome::Undo(UndoOutcome::NothingToUndo)
    );
}

/// The undo of the other writes of Purchasing: the refusals of a later write that adds to what a
/// write created or that breaks the rules of the variants, the change back of each kind of object,
/// a write of several entries, a deletion, and the writes undone across the contexts.
mod the_other_writes {
    use comptoir_journal::FieldChange;
    use comptoir_journal::testing::a_change_entry;
    use comptoir_purchasing::{
        AddOfferWithItsPricePorts, Article, ArticleChange, ArticleReading, ChangeArticleOutcome,
        ChangeArticlePorts, ChangeArticleRequest, ChangeVariantPorts, ChangeVariantRequest,
        ChoosePreferredOfferPorts, ChoosePreferredOfferRequest, CreateArticleWithAnOfferPorts,
        CreateVariantsPorts, CreateVariantsRequest, DeleteOfferPorts, DeleteOfferRequest,
        FirstOffer, FirstPrice, MoveOfferPorts, MoveOfferRequest, Offer, OfferReading,
        OfferVariantOutcome, RecipeId, Variant, VariantChange, add_offer_with_its_price,
        change_article, change_variant, choose_preferred_offer, create_article_with_an_offer,
        create_variants, delete_offer, move_offer,
    };
    use uuid::Uuid;

    use super::*;

    fn butter() -> ArticleId {
        article_id::BEURRE.into()
    }

    /// The carton of butter at Grossiste exemple.
    fn carton_of_butter() -> OfferId {
        offer_id::BEURRE_GROSSISTE.into()
    }

    impl Given {
        fn article(&self, id: ArticleId) -> Option<Article> {
            at_once(self.unit.find_article(id)).expect("the read")
        }

        fn offer(&self, id: OfferId) -> Option<Offer> {
            at_once(self.unit.find_offer(id)).expect("the read")
        }

        fn variants_of(&self, article: ArticleId) -> Vec<Variant> {
            at_once(self.unit.variants_of_article(article)).expect("the variants")
        }

        fn new_article(&self, name: &str) -> Article {
            let ports = CreateArticlePorts {
                articles: &self.unit,
                writes: &self.unit,
                ids: self.ids.as_ref(),
            };
            let request = CreateArticleRequest {
                name: name.to_string(),
                article_type: ArticleType::Ingredient,
                unit: Unit::Gram,
                piece_weight: None,
                litre_weight: None,
                icon: None,
                actor: assistant(),
            };
            at_once(create_article(ports, request))
                .expect("no failure")
                .expect("the article")
        }

        fn new_offer(&self, article: ArticleId) -> OfferId {
            let ports = AddOfferPorts {
                writes: &self.unit,
                ids: self.ids.as_ref(),
            };
            let request = AddOfferRequest {
                article_id: article,
                supplier_id: supplier_id::MINOTERIE.into(),
                pack_size: Quantity::of(1, Unit::Kilogram),
                pack_name: Some("sac".to_string()),
                details: OfferDetails::default(),
                variant_id: None,
                actor: assistant(),
            };
            let added = at_once(add_offer(ports, request))
                .expect("no failure")
                .expect("the offer");
            added.offer.id()
        }

        fn new_variants(&self, article: ArticleId, first: &str, name: &str) {
            let ports = CreateVariantsPorts {
                writes: &self.unit,
                ids: self.ids.as_ref(),
            };
            let request = CreateVariantsRequest {
                article_id: article,
                first_name: first.to_string(),
                name: name.to_string(),
                piece_weight: None,
                litre_weight: None,
                actor: assistant(),
            };
            at_once(create_variants(ports, request))
                .expect("no failure")
                .expect("the variants");
        }

        fn change_article(&self, id: ArticleId, change: ArticleChange) {
            let ports = ChangeArticlePorts {
                articles: &self.unit,
                writes: &self.unit,
                uses: &InMemoryArticleUses::default(),
                sales: &InMemoryArticleSales::default(),
                station_time: &FixedStationTime::at(time(NOW), 1),
            };
            let request = ChangeArticleRequest {
                id,
                change,
                actor: assistant(),
            };
            at_once(change_article(ports, request))
                .expect("no failure")
                .expect("the change");
        }

        /// The journal and the stores, to tell that an undo refused wrote nothing.
        fn kept(&self) -> (Vec<RecordedEntry>, InMemoryPurchasing) {
            (self.unit.recorded(), self.unit.stores())
        }
    }

    fn refusal_of(undone: Undone) -> Refusal<UndoPurchasingWriteOutcome> {
        undone.expect("no failure").expect_err("refused")
    }

    fn later_write_of(refusal: Refusal<UndoPurchasingWriteOutcome>) -> LaterChange {
        match refusal.outcome {
            UndoPurchasingWriteOutcome::Undo(UndoOutcome::ChangedSince(later)) => later,
            other => panic!("changed since: {other:?}"),
        }
    }

    /// A price added since to the offer a write added stops its undo, which would delete it with
    /// the offer: refused as changed since, naming the price, and nothing written.
    #[test]
    fn a_price_added_to_an_offer_since_stops_the_undo_of_its_addition() {
        let given = Given::new();
        let offer = given.new_offer(butter());
        let addition = given.latest_write();
        let price = given.add_price(offer, "2026-11-30", 2300, assistant());
        let priced = given.latest_write();
        let kept = given.kept();

        let later = later_write_of(refusal_of(given.undo(addition)));

        assert_eq!(later.write, priced);
        assert_eq!(
            (later.object_kind.as_str(), later.object_id),
            ("purchase-price", price.id().to_string())
        );
        assert_eq!(given.kept(), kept);
    }

    /// Variants given since to the article a write created stop its undo, which would delete them
    /// with the article.
    #[test]
    fn variants_given_since_stop_the_undo_of_the_creation_of_their_article() {
        let given = Given::new();
        let article = given.new_article("Crème fraîche exemple");
        let creation = given.latest_write();
        given.new_offer(article.id());
        given.new_variants(article.id(), "Épaisse", "Liquide");
        let variants = given.latest_write();
        let kept = given.kept();

        let later = later_write_of(refusal_of(given.undo(creation)));

        assert_eq!(later.write, variants);
        assert_eq!(given.kept(), kept);
    }

    /// The first variants of the butter, then a third added: undoing the first variants would
    /// leave the offers in no variant of an article that has one: refused, and nothing written.
    #[test]
    fn a_variant_added_since_stops_the_undo_of_the_first_variants() {
        let given = Given::new();
        given.new_variants(butter(), "Doux", "Demi-sel");
        let first_variants = given.latest_write();
        let ports = comptoir_purchasing::AddVariantPorts {
            writes: &given.unit,
            ids: given.ids.as_ref(),
        };
        let request = comptoir_purchasing::AddVariantRequest {
            article_id: butter(),
            name: "Extra-fin".to_string(),
            piece_weight: None,
            litre_weight: None,
            actor: assistant(),
        };
        at_once(comptoir_purchasing::add_variant(ports, request))
            .expect("no failure")
            .expect("the variant");
        let kept = given.kept();

        let refusal = refusal_of(given.undo(first_variants));

        assert_eq!(
            refusal.outcome,
            UndoPurchasingWriteOutcome::OffersOfTheArticle(OfferVariantOutcome::VariantRequired)
        );
        assert_eq!(given.kept(), kept);
    }

    /// The first variants undone alone: the variants are deleted and the offers in none again.
    #[test]
    fn the_first_variants_undone_leave_the_offers_as_they_were() {
        let given = Given::new();
        let before = (
            given.offer(plaque_of_butter()),
            given.offer(carton_of_butter()),
        );
        given.new_variants(butter(), "Doux", "Demi-sel");

        let undone = given.undo(given.latest_write());

        assert_eq!(undone.expect("no failure"), Ok(()));
        assert_eq!(given.variants_of(butter()), Vec::new());
        assert_eq!(
            (
                given.offer(plaque_of_butter()),
                given.offer(carton_of_butter())
            ),
            before
        );
    }

    /// An article made an ingredient, then used as one by a recipe: its change back to packaging
    /// is refused by the rules of a change of an article; with no recipe, it goes back.
    #[test]
    fn an_article_changes_back_by_the_rules_of_its_change() {
        let given = Given::new();
        let box_id: ArticleId = article_id::BOITE_A_TARTELETTE.into();
        given.change_article(
            box_id,
            ArticleChange {
                article_type: Some(ArticleType::Ingredient),
                ..ArticleChange::default()
            },
        );
        let change = given.latest_write();
        let recipe = comptoir_purchasing::ArticleUse::Recipe {
            id: RecipeId::from(Uuid::from_u128(0xd1)),
            name: "Tartelette exemple".to_string(),
        };
        let uses = InMemoryArticleUses::default().used_as_an_ingredient_by(box_id, &[recipe]);

        let refused = refusal_of(given.undo_with(change, &uses));
        let undone = given.undo(change);

        assert!(
            matches!(
                refused.outcome,
                UndoPurchasingWriteOutcome::ArticleNotChanged(
                    ChangeArticleOutcome::ArticleUsedAsAnIngredient { .. }
                )
            ),
            "{refused:?}"
        );
        assert_eq!(undone.expect("no failure"), Ok(()));
        let article = given.article(box_id).expect("the box");
        assert_eq!(article.article_type(), ArticleType::Packaging);
    }

    /// An article renamed, then another created under its former name: its change back is refused
    /// as `name_taken`.
    #[test]
    fn an_article_renamed_does_not_take_back_a_name_taken_since() {
        let given = Given::new();
        let flour: ArticleId = article_id::FARINE.into();
        given.change_article(
            flour,
            ArticleChange {
                name: Some("Farine T65".to_string()),
                ..ArticleChange::default()
            },
        );
        let renaming = given.latest_write();
        given.new_article("Farine T55");

        let refusal = refusal_of(given.undo(renaming));

        assert_eq!(
            refusal.outcome,
            UndoPurchasingWriteOutcome::Undo(UndoOutcome::NameTaken)
        );
    }

    /// The carton chosen as the preferred offer of the butter, undone: both offers are as they
    /// were, the one that became preferred written back first.
    #[test]
    fn an_offer_chosen_goes_back_with_the_one_it_replaced() {
        let given = Given::new();
        let (plaque, carton) = (
            given.offer(plaque_of_butter()),
            given.offer(carton_of_butter()),
        );
        let chosen = if plaque.as_ref().is_some_and(Offer::is_preferred) {
            carton_of_butter()
        } else {
            plaque_of_butter()
        };
        let ports = ChoosePreferredOfferPorts {
            writes: &given.unit,
        };
        let request = ChoosePreferredOfferRequest {
            article_id: butter(),
            offer_id: chosen,
            actor: assistant(),
        };
        at_once(choose_preferred_offer(ports, request))
            .expect("no failure")
            .expect("the choice");
        let choice = given.latest_write();

        let undone = given.undo(choice);

        assert_eq!(undone.expect("no failure"), Ok(()));
        assert_eq!(
            (
                given.offer(plaque_of_butter()),
                given.offer(carton_of_butter())
            ),
            (plaque, carton)
        );
        let undo: Vec<String> = given
            .unit
            .recorded()
            .into_iter()
            .filter(|recorded| recorded.entry.undoes() == Some(choice))
            .map(|recorded| recorded.entry.object_id().to_string())
            .collect();
        assert_eq!(undo.first(), Some(&chosen.to_string()));
    }

    /// A variant renamed, undone: its name before comes back.
    #[test]
    fn a_variant_renamed_takes_back_its_name() {
        let given = Given::new();
        given.new_variants(butter(), "Doux", "Demi-sel");
        let salted = given
            .variants_of(butter())
            .into_iter()
            .find(|variant| variant.name().value() == "Demi-sel")
            .expect("the variant");
        let ports = ChangeVariantPorts {
            writes: &given.unit,
        };
        let request = ChangeVariantRequest {
            id: salted.id(),
            change: VariantChange {
                name: Some("Salé".to_string()),
                piece_weight: None,
                litre_weight: None,
            },
            actor: assistant(),
        };
        at_once(change_variant(ports, request))
            .expect("no failure")
            .expect("the change");

        let undone = given.undo(given.latest_write());

        assert_eq!(undone.expect("no failure"), Ok(()));
        let names: Vec<String> = given
            .variants_of(butter())
            .iter()
            .map(|variant| variant.name().value().to_string())
            .collect();
        assert!(names.contains(&"Demi-sel".to_string()), "{names:?}");
    }

    /// A price corrected, undone: its amount before comes back.
    #[test]
    fn a_price_corrected_takes_back_its_amount() {
        let given = Given::new();
        let added = given.add_price(plaque_of_butter(), "2026-11-30", 970, assistant());
        let ports = CorrectPurchasePricePorts {
            writes: &given.unit,
        };
        let request = CorrectPurchasePriceRequest {
            id: added.id(),
            amount: Amount::of_cents(975),
            actor: assistant(),
        };
        at_once(correct_purchase_price(ports, request))
            .expect("no failure")
            .expect("the correction");

        let undone = given.undo(given.latest_write());

        assert_eq!(undone.expect("no failure"), Ok(()));
        assert_eq!(given.current_price_of(plaque_of_butter()), Some(added));
    }

    /// An article created with its offer and its price, undone: the price, then the offer, then
    /// the article are deleted, the latest first.
    #[test]
    fn a_write_of_several_entries_is_undone_the_latest_first() {
        let given = Given::new();
        let ports = CreateArticleWithAnOfferPorts {
            articles: &given.unit,
            writes: &given.unit,
            ids: given.ids.as_ref(),
            station_time: &given.station_time,
        };
        let request = CreateArticleRequest {
            name: "Crème fraîche exemple".to_string(),
            article_type: ArticleType::Ingredient,
            unit: Unit::Gram,
            piece_weight: None,
            litre_weight: None,
            icon: None,
            actor: assistant(),
        };
        let first_offer = FirstOffer {
            supplier_id: supplier_id::LAITERIE.into(),
            pack_size: Quantity::of(1, Unit::Kilogram),
            pack_name: Some("pot".to_string()),
            amount: Some(Amount::of_cents(650)),
        };
        let article = at_once(create_article_with_an_offer(ports, request, first_offer))
            .expect("no failure")
            .expect("the article");
        let creation = given.latest_write();

        let undone = given.undo(creation);

        assert_eq!(undone.expect("no failure"), Ok(()));
        assert_eq!(given.article(article.id()), None);
        let deleted: Vec<String> = given
            .unit
            .recorded()
            .into_iter()
            .filter(|recorded| recorded.entry.undoes() == Some(creation))
            .map(|recorded| recorded.entry.object_kind().to_string())
            .collect();
        assert_eq!(deleted, ["purchase-price", "offer", "article"]);
    }

    /// An offer added with its first price (acceptance of 0.2.0), undone: as one, its price
    /// deleted, then the offer.
    #[test]
    fn an_offer_added_with_its_price_is_undone_as_one() {
        let given = Given::new();
        let ports = AddOfferWithItsPricePorts {
            writes: &given.unit,
            ids: given.ids.as_ref(),
            station_time: &given.station_time,
        };
        let request = AddOfferRequest {
            article_id: butter(),
            supplier_id: supplier_id::LAITERIE.into(),
            pack_size: Quantity::of(5, Unit::Kilogram),
            pack_name: Some("motte".to_string()),
            details: OfferDetails::default(),
            variant_id: None,
            actor: assistant(),
        };
        let price = FirstPrice {
            date: day("2026-11-30"),
            amount: Amount::of_cents(4_200),
        };
        let added = at_once(add_offer_with_its_price(ports, request, price))
            .expect("no failure")
            .expect("the offer");
        let addition = given.latest_write();

        let undone = given.undo(addition);

        assert_eq!(undone.expect("no failure"), Ok(()));
        assert_eq!(given.offer(added.offer.id()), None);
        assert!(given.prices_of(added.offer.id()).is_empty());
        let deleted: Vec<String> = given
            .unit
            .recorded()
            .into_iter()
            .filter(|recorded| recorded.entry.undoes() == Some(addition))
            .map(|recorded| recorded.entry.object_kind().to_string())
            .collect();
        assert_eq!(deleted, ["purchase-price", "offer"]);
    }

    /// The carton of butter deleted with its prices, undone: the offer comes back with them, as
    /// the undo of its deletion brings it back, though its prices were deleted first.
    #[test]
    fn a_deletion_is_undone_from_the_object_it_deleted_with_the_others() {
        let given = Given::new();
        let deleted = if given
            .offer(plaque_of_butter())
            .is_some_and(|offer| offer.is_preferred())
        {
            carton_of_butter()
        } else {
            plaque_of_butter()
        };
        let prices = given.prices_of(deleted);
        assert!(!prices.is_empty());
        let ports = DeleteOfferPorts {
            writes: &given.unit,
            uses: &InMemoryArticleUses::default(),
        };
        let request = DeleteOfferRequest {
            id: deleted,
            actor: assistant(),
        };
        at_once(delete_offer(ports, request))
            .expect("no failure")
            .expect("the deletion");

        let undone = given.undo(given.latest_write());

        assert_eq!(undone.expect("no failure"), Ok(()));
        assert!(given.offer(deleted).is_some());
        let mut back = given.prices_of(deleted);
        let mut prices = prices;
        back.sort_by_key(|price| price.id().to_string());
        prices.sort_by_key(|price| price.id().to_string());
        assert_eq!(back, prices);
    }

    /// An offer moved to another article, and a write that holds an object of another context, are
    /// undone across the contexts, not here.
    #[test]
    fn a_move_and_a_write_of_another_context_are_undone_across_the_contexts() {
        let given = Given::new();
        let flour: ArticleId = article_id::FARINE.into();
        let moved = given.new_offer(butter());
        let ports = MoveOfferPorts {
            writes: &given.unit,
            pins: &InMemoryArticleUses::default(),
        };
        let request = MoveOfferRequest {
            offer_id: moved,
            article_id: flour,
            variant_id: None,
            actor: assistant(),
        };
        at_once(move_offer(ports, request))
            .expect("no failure")
            .expect("the move");
        let move_write = given.latest_write();
        let recipe_write = WriteId::new(Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0f01));
        let _ = given.unit.clone().holding_entries([a_change_entry()
            .with_id(recipe_write.uuid())
            .in_write(recipe_write)
            .build()]);

        let moved_back = refusal_of(given.undo(move_write));
        let recipe = refusal_of(given.undo(recipe_write));

        for refusal in [moved_back, recipe] {
            assert_eq!(
                refusal.outcome,
                UndoPurchasingWriteOutcome::Undo(UndoOutcome::AcrossContexts)
            );
        }
    }

    /// A write whose undo would write nothing, its supplier holding the note before already, is
    /// refused `nothing_to_undo` and records no entry, rather than saying it undid.
    #[test]
    fn an_undo_that_would_write_nothing_is_refused() {
        let given = Given::new();
        let written = WriteId::new(Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0f02));
        let primeur = supplier_id::PRIMEUR.to_string();
        let _ = given.unit.clone().holding_entries([a_change_entry()
            .with_id(written.uuid())
            .in_write(written)
            .of_object("supplier", &primeur)
            .changing([FieldChange::changed(
                "note",
                "Au marché, le jeudi".into(),
                "Au marché, le lundi".into(),
            )])
            .build()]);
        let entries = given.unit.recorded().len();

        let refusal = refusal_of(given.undo(written));

        assert_eq!(
            refusal.outcome,
            UndoPurchasingWriteOutcome::Undo(UndoOutcome::NothingToUndo)
        );
        assert!(
            refusal.message.contains("writes nothing"),
            "{}",
            refusal.message
        );
        assert_eq!(given.unit.recorded().len(), entries);
    }
}

/// The undo of the recording of an invoice (CPT-29.4 AC4): EX-2041 recorded on the example data,
/// its ten invoices recorded with their labels and their prices, its mascarpone created.
mod the_recordings {
    use comptoir_purchasing::testing::InMemoryVenueVat;
    use comptoir_purchasing::{
        ArticleReading, Invoice, InvoiceChange, InvoiceId, InvoiceLineLink, InvoiceRepository,
        InvoiceState, LabelConfirmed, RecipeId,
    };
    use uuid::Uuid;

    use super::invoices_support::with_the_invoices_recorded;
    use super::recording_support::{Desk, MASCARPONE};
    use super::*;

    /// The example data with its invoices recorded, behind a unit that keeps the invoices not
    /// recorded outside the journal.
    fn given() -> Given {
        given_holding(with_the_invoices_recorded(the_example_data()))
    }

    fn given_holding(stores: InMemoryPurchasing) -> Given {
        let journal = InMemoryJournal::default();
        let clock = Arc::new(FixedClock::at(time(NOW)));
        let ids = Arc::new(IdsInOrder::default());
        let recorder = ChangeRecorder::new(clock.clone(), ids.clone(), example_station());
        let stores = stores.reading(journal.clone());
        Given {
            unit: InMemoryWriteUnit::on(journal, stores, recorder)
                .keeping_invoices_outside_the_journal(InMemoryPurchasing::without_invoices),
            clock,
            ids,
            station_time: FixedStationTime::at(time(NOW), PARIS_IN_WINTER),
        }
    }

    const VENUE: InMemoryVenueVat = InMemoryVenueVat {
        subject_to_vat: true,
    };

    fn desk(given: &Given) -> Desk<'_> {
        Desk {
            unit: &given.unit,
            ids: given.ids.as_ref(),
            station_time: &given.station_time,
            venue: &VENUE,
        }
    }

    fn the_invoice(given: &Given, id: InvoiceId) -> Option<Invoice> {
        let mut stores = given.unit.stores();
        at_once(stores.find_invoice_for_change(id)).expect("the invoice")
    }

    fn the_mascarpone(given: &Given) -> Option<comptoir_purchasing::Article> {
        let articles = at_once(given.unit.list_articles()).expect("the articles");
        articles
            .into_iter()
            .find(|article| article.name().value() == MASCARPONE)
    }

    fn mascarpone_labels(given: &Given) -> Vec<LabelConfirmed> {
        let stores = given.unit.stores();
        let labels = stores.labels_confirmed().iter();
        labels
            .filter(|label| label.label == "MASCARPONE 500G")
            .cloned()
            .collect()
    }

    fn butter_of_28_november(given: &Given) -> Option<PurchasePrice> {
        let prices = given.prices_of(plaque_of_butter());
        prices
            .into_iter()
            .find(|price| price.date() == &day("2026-11-28"))
    }

    /// EX-2041 as confirmed, then recorded: the invoice as confirmed, as recorded, and the write
    /// of its recording.
    fn ex_2041_recorded(given: &Given) -> (Invoice, Invoice, WriteId) {
        let confirmed = desk(given).ex_2041_to_record();
        let recorded = desk(given)
            .record(confirmed.id())
            .expect("no failure")
            .expect("the recording");
        let InvoiceState::Recorded { write, .. } = recorded.state() else {
            panic!("recorded: {:?}", recorded.state());
        };
        let write = *write;
        (confirmed, recorded, write)
    }

    fn its_pot(recorded: &Invoice) -> OfferId {
        let InvoiceLineLink::Offer { offer_id, .. } = recorded.lines()[2].link() else {
            panic!("the mascarpone linked to its pot");
        };
        *offer_id
    }

    #[test]
    fn ac4_ex_2041_undone_takes_back_its_prices_its_mascarpone_its_labels_and_is_to_review_as_confirmed()
     {
        let given = given();
        let (confirmed, recorded, write) = ex_2041_recorded(&given);

        let undone = given.undo(write);

        assert_eq!(undone.expect("no failure"), Ok(()));
        assert_eq!(butter_of_28_november(&given), None);
        assert_eq!(the_mascarpone(&given), None);
        assert!(given.prices_of(its_pot(&recorded)).is_empty());
        assert!(mascarpone_labels(&given).is_empty());
        let current = given.current_price_of(plaque_of_butter()).expect("a price");
        assert_eq!(
            (current.date(), current.amount()),
            (&day("2026-11-12"), &Amount::of_cents(940))
        );
        let invoice = the_invoice(&given, confirmed.id()).expect("EX-2041");
        assert_eq!(invoice.state(), &InvoiceState::ToReview);
        assert_eq!(invoice.lines(), confirmed.lines(), "its lines as confirmed");
        let journal = given.unit.recorded();
        assert!(
            journal
                .iter()
                .any(|recorded| recorded.entry.undoes() == Some(write)
                    && recorded.entry.object_kind() == "invoice"),
            "the invoice back to review, journaled as the undo"
        );
    }

    #[test]
    fn ac4_a_price_added_since_to_the_mascarpones_pot_stops_the_undo_changed_since() {
        let given = given();
        let (_, recorded, write) = ex_2041_recorded(&given);
        given.at("2026-11-30T14:02:00Z");
        given.add_price(its_pot(&recorded), "2026-11-30", 350, Actor::Person);
        let later = given.latest_write();
        let (journal, stores) = (given.unit.recorded(), given.unit.stores());

        let undone = given.undo(write);

        let refusal = undone.expect("no failure").expect_err("refused");
        let UndoPurchasingWriteOutcome::Undo(UndoOutcome::ChangedSince(change)) = refusal.outcome
        else {
            panic!("changed since: {refusal:?}");
        };
        assert_eq!(change.write, later);
        assert_eq!(given.unit.recorded(), journal);
        assert_eq!(given.unit.stores(), stores);
    }

    #[test]
    fn ac4_the_mascarpone_put_in_a_recipe_since_stops_the_undo_article_in_use() {
        let given = given();
        let (_, _, write) = ex_2041_recorded(&given);
        let mascarpone = the_mascarpone(&given).expect("the mascarpone");
        let tiramisu = ArticleUse::Recipe {
            id: RecipeId::from(Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0e01)),
            name: "Tiramisu exemple".to_string(),
        };
        let uses = InMemoryArticleUses::default()
            .used_as_an_ingredient_by(mascarpone.id(), std::slice::from_ref(&tiramisu));
        let (journal, stores) = (given.unit.recorded(), given.unit.stores());

        let undone = given.undo_with(write, &uses);

        let refusal = undone.expect("no failure").expect_err("refused");
        let UndoPurchasingWriteOutcome::ArticleNotDeleted(DeleteArticleOutcome::ArticleInUse {
            uses,
        }) = refusal.outcome
        else {
            panic!("an article in use: {refusal:?}");
        };
        assert_eq!(uses, [tiramisu]);
        assert_eq!(given.unit.recorded(), journal);
        assert_eq!(given.unit.stores(), stores);
    }

    #[test]
    fn ac4_the_undo_undone_records_ex_2041_again_with_its_prices_its_mascarpone_and_its_labels() {
        let given = given();
        let (confirmed, recorded, write) = ex_2041_recorded(&given);
        let (butter, labels) = (butter_of_28_november(&given), mascarpone_labels(&given));
        let mascarpone = the_mascarpone(&given);
        given.undo(write).expect("no failure").expect("the undo");
        let undo = given.latest_write();
        given.at("2026-11-30T14:02:00Z");

        let again = given.undo(undo);

        assert_eq!(again.expect("no failure"), Ok(()));
        let rewritten = given.latest_write();
        assert_eq!(
            butter.as_ref().and_then(PurchasePrice::invoice_id),
            Some(confirmed.id())
        );
        assert_eq!(butter_of_28_november(&given), butter);
        assert_eq!(the_mascarpone(&given), mascarpone);
        assert_eq!(mascarpone_labels(&given), labels);
        assert_eq!(given.prices_of(its_pot(&recorded)).len(), 1);
        let invoice = the_invoice(&given, confirmed.id()).expect("EX-2041");
        assert_eq!(
            invoice.state(),
            &InvoiceState::Recorded {
                write: rewritten,
                at: time("2026-11-30T14:02:00Z"),
            }
        );
        assert_eq!(invoice.lines(), recorded.lines(), "its lines as recorded");
    }

    #[test]
    fn ac4_ex_2041_corrected_between_the_undo_and_its_undo_stops_it_changed_since() {
        let given = given();
        let (confirmed, _, write) = ex_2041_recorded(&given);
        given.undo(write).expect("no failure").expect("the undo");
        let undo = given.latest_write();
        let change = InvoiceChange {
            supplier_id: None,
            number: Some("EX-2042".to_string()),
            date: None,
            amount_excluding_vat: None,
            vat: None,
            amount_including_vat: None,
        };
        desk(&given).change(confirmed.id(), change);
        let (journal, stores) = (given.unit.recorded(), given.unit.stores());

        let again = given.undo(undo);

        let refusal = again.expect("no failure").expect_err("refused");
        let UndoPurchasingWriteOutcome::Undo(UndoOutcome::ChangedSince(change)) = refusal.outcome
        else {
            panic!("changed since: {refusal:?}");
        };
        assert_eq!(
            (change.write, change.object_kind.as_str()),
            (undo, "invoice")
        );
        assert_eq!(given.unit.recorded(), journal);
        assert_eq!(given.unit.stores(), stores);
    }

    #[test]
    fn ac4_ex_2041_discarded_between_the_undo_and_its_undo_stops_it_changed_since() {
        let given = given();
        let (confirmed, _, write) = ex_2041_recorded(&given);
        given.undo(write).expect("no failure").expect("the undo");
        let undo = given.latest_write();
        desk(&given).discard(confirmed.id());
        let (journal, stores) = (given.unit.recorded(), given.unit.stores());

        let again = given.undo(undo);

        let refusal = again.expect("no failure").expect_err("refused");
        assert!(
            matches!(
                refusal.outcome,
                UndoPurchasingWriteOutcome::Undo(UndoOutcome::ChangedSince(_))
            ),
            "{refusal:?}"
        );
        assert_eq!(given.unit.recorded(), journal);
        assert_eq!(given.unit.stores(), stores);
    }

    #[test]
    fn the_milk_typed_by_hand_and_corrected_by_ex_2041_takes_back_its_amount_and_its_source_once_undone()
     {
        let typed = comptoir_purchasing::testing::a_purchase_price()
            .with_id(Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0491).into())
            .of_offer(offer_id::LAIT_ENTIER.into())
            .dated("2026-11-28")
            .of(Amount::of_cents(110))
            .build();
        let given = given_holding(
            with_the_invoices_recorded(the_example_data()).holding_purchase_price(typed.clone()),
        );
        let (_, _, write) = ex_2041_recorded(&given);
        let milk = || {
            let prices = given.prices_of(offer_id::LAIT_ENTIER.into());
            prices.into_iter().find(|price| price.id() == typed.id())
        };
        assert_eq!(
            milk().map(|price| price.amount().clone()),
            Some(Amount::of_cents(100))
        );

        let undone = given.undo(write);

        assert_eq!(undone.expect("no failure"), Ok(()));
        assert_eq!(milk(), Some(typed));
    }
}
