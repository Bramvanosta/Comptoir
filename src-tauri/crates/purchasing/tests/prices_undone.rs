//! What undoing a write of purchase prices does to the prices of their offers (CPT-16.9,
//! `read_prices_undone`), on the stores of Purchasing in memory holding the example data: a price
//! added taken away, a price removed back, a price corrected back to its amount, a correction
//! journaling its amount alone. The example data's today is 30 November 2026. Every name and
//! figure is an example of a fictional pastry shop.

mod support;

use std::sync::Arc;

use comptoir_example_data::offer_id;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{
    FixedClock, IdsInOrder, InMemoryJournal, InMemoryWriteUnit, at_once,
};
use comptoir_journal::{Actor, ChangeEntry, ChangeRecorder};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Amount, CalendarDay};
use comptoir_purchasing::testing::{InMemoryPurchasing, day};
use comptoir_purchasing::{
    AddPurchasePricePorts, AddPurchasePriceRequest, CorrectPurchasePricePorts,
    CorrectPurchasePriceRequest, LastPriceChangePorts, OfferId, OfferPricesNowAndAfter,
    PurchasePrice, PurchasePriceReading, RemovePurchasePricePorts, RemovePurchasePriceRequest,
    add_purchase_price, correct_purchase_price, read_prices_added, read_prices_undone,
    remove_purchase_price,
};
use support::the_example_data;

/// The example data's today, at 10:00 at the venue.
const NOW: &str = "2026-11-30T09:00:00Z";
const PARIS_IN_WINTER: i32 = 1;

fn plaque_of_butter() -> OfferId {
    offer_id::BEURRE_LAITERIE.into()
}

fn today() -> CalendarDay {
    day("2026-11-30")
}

struct Given {
    unit: InMemoryWriteUnit<InMemoryPurchasing>,
    ids: Arc<IdsInOrder>,
    station_time: FixedStationTime,
}

impl Given {
    fn new() -> Self {
        let journal = InMemoryJournal::default();
        let clock = Arc::new(FixedClock::at(time(NOW)));
        let ids = Arc::new(IdsInOrder::default());
        let recorder = ChangeRecorder::new(clock, ids.clone(), example_station());
        let stores = the_example_data().reading(journal.clone());
        Self {
            unit: InMemoryWriteUnit::on(journal, stores, recorder),
            ids,
            station_time: FixedStationTime::at(time(NOW), PARIS_IN_WINTER),
        }
    }

    /// The entries of the latest write.
    fn latest_write(&self) -> Vec<ChangeEntry> {
        let recorded = self.unit.recorded();
        let write = recorded.last().expect("an entry").entry.write();
        recorded
            .into_iter()
            .filter(|recorded| recorded.entry.write() == write)
            .map(|recorded| recorded.entry)
            .collect()
    }

    fn price_of_the_12th(&self) -> PurchasePrice {
        at_once(self.unit.purchase_prices_of_offer(plaque_of_butter()))
            .expect("the prices")
            .into_iter()
            .find(|price| *price.date() == day("2026-11-12"))
            .expect("the price of 12 November")
    }

    fn added(&self, date: &str, cents: u32) {
        let ports = AddPurchasePricePorts {
            writes: &self.unit,
            ids: self.ids.as_ref(),
            station_time: &self.station_time,
        };
        let request = AddPurchasePriceRequest {
            offer_id: plaque_of_butter(),
            date: day(date),
            amount: Amount::of_cents(cents),
            actor: Actor::Person,
        };
        at_once(add_purchase_price(ports, request))
            .expect("the unit")
            .expect("the price added");
    }

    fn undone(&self, entries: &[ChangeEntry]) -> Option<Vec<OfferPricesNowAndAfter>> {
        let ports = LastPriceChangePorts {
            articles: &self.unit,
            offers: &self.unit,
            prices: &self.unit,
            station_time: &self.station_time,
        };
        at_once(read_prices_undone(ports, entries)).expect("the read")
    }
}

fn amount_of(price: Option<&PurchasePrice>) -> Option<Amount> {
    price.map(|price| price.amount().clone())
}

#[test]
fn a_price_added_is_taken_away() {
    let given = Given::new();
    given.added("2026-11-30", 970);

    let undone = given.undone(&given.latest_write()).expect("prices");

    let [offer] = undone.as_slice() else {
        panic!("one offer: {undone:?}");
    };
    assert_eq!(
        amount_of(offer.now_on(&today())),
        Some(Amount::of_cents(970))
    );
    assert_eq!(
        amount_of(offer.after_on(&today())),
        Some(Amount::of_cents(940))
    );
    assert_eq!(offer.after.len() + 1, offer.now.len());
}

#[test]
fn a_price_corrected_comes_back_to_its_amount_though_its_entry_names_no_offer() {
    let given = Given::new();
    let price = given.price_of_the_12th();
    let ports = CorrectPurchasePricePorts {
        writes: &given.unit,
    };
    let request = CorrectPurchasePriceRequest {
        id: price.id(),
        amount: Amount::of_cents(960),
        actor: Actor::Person,
    };
    at_once(correct_purchase_price(ports, request))
        .expect("the unit")
        .expect("corrected");
    let entries = given.latest_write();
    assert!(
        entries[0]
            .fields()
            .iter()
            .all(|field| field.name() != "offerId"),
        "{entries:?}"
    );

    let undone = given.undone(&entries).expect("prices");

    let [offer] = undone.as_slice() else {
        panic!("one offer: {undone:?}");
    };
    assert_eq!(offer.offer.id(), plaque_of_butter());
    assert_eq!(
        amount_of(offer.now_on(&today())),
        Some(Amount::of_cents(960))
    );
    assert_eq!(
        amount_of(offer.after_on(&today())),
        Some(Amount::of_cents(940))
    );
}

#[test]
fn a_price_removed_comes_back() {
    let given = Given::new();
    let price = given.price_of_the_12th();
    let ports = RemovePurchasePricePorts {
        writes: &given.unit,
    };
    let request = RemovePurchasePriceRequest {
        id: price.id(),
        actor: Actor::Person,
    };
    at_once(remove_purchase_price(ports, request))
        .expect("the unit")
        .expect("removed");

    let undone = given.undone(&given.latest_write()).expect("prices");

    let [offer] = undone.as_slice() else {
        panic!("one offer: {undone:?}");
    };
    assert_eq!(
        amount_of(offer.now_on(&today())),
        Some(Amount::of_cents(910))
    );
    assert_eq!(
        amount_of(offer.after_on(&today())),
        Some(Amount::of_cents(940))
    );
}

#[test]
fn the_entries_of_a_price_added_and_a_price_corrected_are_undone_the_latest_first() {
    let given = Given::new();
    given.added("2026-11-30", 970);
    let mut entries = given.latest_write();
    let price = given.price_of_the_12th();
    let ports = CorrectPurchasePricePorts {
        writes: &given.unit,
    };
    let request = CorrectPurchasePriceRequest {
        id: price.id(),
        amount: Amount::of_cents(960),
        actor: Actor::Person,
    };
    at_once(correct_purchase_price(ports, request))
        .expect("the unit")
        .expect("corrected");
    entries.extend(given.latest_write());

    let undone = given.undone(&entries).expect("prices");

    let [offer] = undone.as_slice() else {
        panic!("one offer: {undone:?}");
    };
    assert_eq!(
        amount_of(offer.now_on(&today())),
        Some(Amount::of_cents(970))
    );
    assert_eq!(
        amount_of(offer.after_on(&today())),
        Some(Amount::of_cents(940))
    );
    let the_12th = offer
        .after
        .iter()
        .find(|after| after.id() == price.id())
        .expect("the price of the 12th");
    assert_eq!(the_12th.amount(), &Amount::of_cents(940));
}

/// CPT-16.17: a price asked for a day is read beside the prices kept, nothing written: the offer's
/// price on that day now and the one it would have, the prices of other days kept as they are.
#[test]
fn a_price_asked_for_a_day_is_read_beside_the_prices_kept() {
    let given = Given::new();
    let entries = given.unit.recorded().len();
    let ports = LastPriceChangePorts {
        articles: &given.unit,
        offers: &given.unit,
        prices: &given.unit,
        station_time: &given.station_time,
    };
    let first = day("2026-12-01");

    let read = at_once(read_prices_added(
        ports,
        &[(plaque_of_butter(), Amount::of_cents(990))],
        first,
    ))
    .expect("the read")
    .expect("prices");

    let [offer] = read.as_slice() else {
        panic!("one offer: {read:?}");
    };
    assert_eq!(amount_of(offer.now_on(&first)), Some(Amount::of_cents(940)));
    assert_eq!(
        amount_of(offer.after_on(&first)),
        Some(Amount::of_cents(990))
    );
    assert_eq!(offer.after.len(), offer.now.len() + 1);
    assert_eq!(
        amount_of(offer.after_on(&today())),
        Some(Amount::of_cents(940))
    );
    assert_eq!(given.unit.recorded().len(), entries);
}
