//! The undo of a write of Purchasing from the change journal (CPT-16.1), on the stores of
//! Purchasing in memory holding the example data, written through the in-memory write unit whose
//! journal the stores read inside a unit, with a clock a test moves. The example data's today is
//! 30 November 2026 at the venue, in Paris, one hour ahead of UTC. Every name and figure is an
//! example of a fictional pastry shop.

mod support;

use std::sync::Arc;

use comptoir_example_data::{offer_id, supplier_id};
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
        let ports = UndoPurchasingWritePorts {
            writes: &self.unit,
            uses: &InMemoryArticleUses::default(),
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
