//! The prices of offers of one supplier from one day added together (CPT-16.11), on the stores of
//! Purchasing in memory, written through the in-memory write unit with a fixed clock and given
//! identifiers. Today is 30 November 2026 at the venue, 10:00 in Paris. Examples of a fictional
//! pastry shop: a wholesaler with three offers, the butter's carton already priced on 1 December,
//! and a dairy with one.

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{
    FixedClock, InMemoryFailure, InMemoryWriteUnit, TheseIds, at_once,
};
use comptoir_journal::{Actor, ChangeAction, ChangeRecorder, WriteFailure};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Amount, Refusal};
use comptoir_purchasing::testing::{
    InMemoryPurchasing, a_purchase_price, a_supplier, an_article, an_offer, day,
};
use comptoir_purchasing::{
    AddPurchasePricesOutcome, AddPurchasePricesPorts, AddPurchasePricesRequest, ArticleId, OfferId,
    PriceOfTheList, PriceOfTheListOutcome, PurchasePrice, PurchasePriceRepository, SupplierId,
    add_purchase_prices,
};
use uuid::Uuid;

const NOW: &str = "2026-11-30T09:00:00Z";
const PARIS_IN_WINTER: i32 = 1;

fn id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

fn wholesaler() -> SupplierId {
    id(0xf1).into()
}

fn dairy() -> SupplierId {
    id(0xf2).into()
}

fn sugar() -> OfferId {
    id(0xb1).into()
}

fn eggs() -> OfferId {
    id(0xb2).into()
}

/// The carton of the butter at the wholesaler, priced on 1 December already.
fn butter_carton() -> OfferId {
    id(0xb3).into()
}

/// The butter's offer at the dairy.
fn butter_at_the_dairy() -> OfferId {
    id(0xb4).into()
}

fn article(last: u128) -> ArticleId {
    id(last).into()
}

fn price_id(n: u128) -> Uuid {
    id(0xd0 | n)
}

fn holding() -> InMemoryPurchasing {
    InMemoryPurchasing::default()
        .holding_article(
            an_article()
                .with_id(article(0xc1))
                .named("Sucre exemple")
                .build(),
        )
        .holding_article(
            an_article()
                .with_id(article(0xc2))
                .named("Oeufs exemple")
                .build(),
        )
        .holding_article(
            an_article()
                .with_id(article(0xc3))
                .named("Beurre exemple")
                .build(),
        )
        .holding_supplier(a_supplier().with_id(wholesaler()).build())
        .holding_supplier(
            a_supplier()
                .with_id(dairy())
                .named("Laiterie exemple")
                .build(),
        )
        .holding_offer(
            an_offer()
                .with_id(sugar())
                .of_article(article(0xc1))
                .preferred()
                .build(),
        )
        .holding_offer(
            an_offer()
                .with_id(eggs())
                .of_article(article(0xc2))
                .preferred()
                .build(),
        )
        .holding_offer(
            an_offer()
                .with_id(butter_carton())
                .of_article(article(0xc3))
                .preferred()
                .build(),
        )
        .holding_offer(
            an_offer()
                .with_id(butter_at_the_dairy())
                .of_article(article(0xc3))
                .from_supplier(dairy())
                .build(),
        )
        .holding_purchase_price(
            a_purchase_price()
                .with_id(price_id(0xf).into())
                .of_offer(butter_carton())
                .dated("2026-12-01")
                .build(),
        )
}

struct Given {
    unit: InMemoryWriteUnit<InMemoryPurchasing>,
    ids: TheseIds,
    station_time: FixedStationTime,
}

impl Given {
    fn new() -> Self {
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(TheseIds::new((1..=9).map(|n| id(0xe0 | n)))),
            example_station(),
        );
        Self {
            unit: InMemoryWriteUnit::new(holding(), recorder),
            ids: TheseIds::new((1..=14).map(price_id)),
            station_time: FixedStationTime::at(time(NOW), PARIS_IN_WINTER),
        }
    }

    fn add(
        &self,
        supplier_id: SupplierId,
        date: &str,
        prices: &[(OfferId, i64)],
    ) -> Result<
        Result<Vec<PurchasePrice>, Refusal<AddPurchasePricesOutcome>>,
        WriteFailure<InMemoryFailure>,
    > {
        let ports = AddPurchasePricesPorts {
            writes: &self.unit,
            ids: &self.ids,
            station_time: &self.station_time,
        };
        let request = AddPurchasePricesRequest {
            supplier_id,
            date: day(date),
            prices: prices
                .iter()
                .map(|&(offer_id, cents)| PriceOfTheList {
                    offer_id,
                    amount: Amount::of_cents(cents),
                })
                .collect(),
            actor: Actor::Assistant {
                name: "Assistant exemple".to_string(),
            },
        };
        at_once(add_purchase_prices(ports, request))
    }

    fn refused(
        &self,
        supplier_id: SupplierId,
        date: &str,
        prices: &[(OfferId, i64)],
    ) -> Refusal<AddPurchasePricesOutcome> {
        let added = self.add(supplier_id, date, prices);
        let added = added.unwrap_or_else(|e| panic!("the addition: {e}"));
        added.expect_err("a refusal")
    }

    fn prices_of(&self, offer_id: OfferId) -> Vec<PurchasePrice> {
        let mut stores = self.unit.stores();
        at_once(stores.list_purchase_prices_of_offer(offer_id))
            .unwrap_or_else(|e| panic!("the read: {e}"))
    }

    fn nothing_kept(&self) {
        assert_eq!(self.unit.recorded(), Vec::new());
        assert_eq!(self.prices_of(sugar()), Vec::new());
        assert_eq!(self.prices_of(eggs()), Vec::new());
        assert_eq!(self.prices_of(butter_carton()).len(), 1);
    }
}

/// CPT-16.11 AC4: the prices of the wholesaler's sugar and eggs from 1 December are kept in one
/// unit, each journaled as created, the first the lead of the write.
#[test]
fn cpt_16_11_ac4_the_prices_of_a_supplier_are_added_in_one_unit() {
    let given = Given::new();

    let added = given
        .add(
            wholesaler(),
            "2026-12-01",
            &[(sugar(), 1410), (eggs(), 475)],
        )
        .unwrap_or_else(|e| panic!("the addition: {e}"))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    assert_eq!(added.len(), 2);
    for (offer, cents) in [(sugar(), 1410), (eggs(), 475)] {
        let [price] = given.prices_of(offer).try_into().expect("one price");
        assert_eq!(
            (*price.date(), price.amount()),
            (day("2026-12-01"), &Amount::of_cents(cents))
        );
    }
    let recorded = given.unit.recorded();
    assert_eq!(recorded.len(), 2);
    assert!(
        recorded
            .iter()
            .all(|r| r.entry.action() == ChangeAction::Created)
    );
    let write = recorded[0].entry.write().expect("a write");
    assert_eq!(write.uuid(), recorded[0].entry.id());
    assert!(recorded.iter().all(|r| r.entry.write() == Some(write)));
}

/// CPT-16.11 AC4: the butter's carton, already priced that day, refuses the list on its place,
/// the third, and nothing is kept, the two prices before it included.
#[test]
fn cpt_16_11_ac4_a_price_already_given_that_day_refuses_the_list_on_its_place_and_keeps_none() {
    let given = Given::new();

    let refusal = given.refused(
        wholesaler(),
        "2026-12-01",
        &[(sugar(), 1410), (eggs(), 475), (butter_carton(), 9050)],
    );

    assert_eq!(
        refusal.outcome,
        AddPurchasePricesOutcome::PriceRefused {
            place: 2,
            offer_id: butter_carton(),
            refused: PriceOfTheListOutcome::DateAlreadyPriced,
        }
    );
    assert!(
        refusal.message.starts_with("price 3 of the list: "),
        "{}",
        refusal.message
    );
    given.nothing_kept();
}

/// An offer of another supplier, an offer none has, a negative amount and an offer given twice
/// each refuse the list on their place; a day after tomorrow, an empty list and a supplier none
/// has refuse it whole. Nothing is kept.
#[test]
fn each_refusal_of_a_price_names_its_place_and_keeps_nothing() {
    let given = Given::new();
    let none: OfferId = id(0xb9).into();
    let at = |place, offer_id, refused| AddPurchasePricesOutcome::PriceRefused {
        place,
        offer_id,
        refused,
    };

    let cases = [
        (
            given
                .refused(
                    wholesaler(),
                    "2026-12-01",
                    &[(sugar(), 1410), (butter_at_the_dairy(), 900)],
                )
                .outcome,
            at(
                1,
                butter_at_the_dairy(),
                PriceOfTheListOutcome::OfferOfAnotherSupplier,
            ),
        ),
        (
            given
                .refused(wholesaler(), "2026-12-01", &[(none, 100)])
                .outcome,
            at(0, none, PriceOfTheListOutcome::UnknownOffer),
        ),
        (
            given
                .refused(wholesaler(), "2026-12-01", &[(sugar(), 1410), (eggs(), -1)])
                .outcome,
            at(1, eggs(), PriceOfTheListOutcome::InvalidAmount),
        ),
        (
            given
                .refused(wholesaler(), "2026-12-01", &[(eggs(), 475), (eggs(), 480)])
                .outcome,
            at(1, eggs(), PriceOfTheListOutcome::DateAlreadyPriced),
        ),
        (
            given
                .refused(wholesaler(), "2026-12-02", &[(sugar(), 1410)])
                .outcome,
            AddPurchasePricesOutcome::InvalidDate,
        ),
        (
            given.refused(wholesaler(), "2026-12-01", &[]).outcome,
            AddPurchasePricesOutcome::NoPrice,
        ),
        (
            given
                .refused(id(0xf9).into(), "2026-12-01", &[(sugar(), 1410)])
                .outcome,
            AddPurchasePricesOutcome::UnknownSupplier,
        ),
    ];

    for (refused, expected) in cases {
        assert_eq!(refused, expected);
    }
    given.nothing_kept();
}
