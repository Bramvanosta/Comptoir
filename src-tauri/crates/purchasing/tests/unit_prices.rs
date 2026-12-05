//! The cases of the TypeScript's use case of the unit price of an article (removed in CPT-06.20),
//! each kept, run on the stores of Purchasing in memory, read outside any unit, today read from the
//! time at the station a test fixes. The time of these tests, an example: today is 2 March 2026 at
//! the venue, 09:30 in Paris, one hour ahead of UTC in March.

use std::sync::Arc;

use comptoir_journal::ChangeRecorder;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, InMemoryWriteUnit, TheseIds, at_once};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Amount, Quantity, Refusal, Unit};
use comptoir_purchasing::testing::{
    InMemoryPurchasing, PurchasePriceBuilder, a_purchase_price, a_supplier, an_article, an_offer,
};
use comptoir_purchasing::{
    ArticleId, ArticlePriced, ArticleUnitPrice, ArticleWithItsUnitPrice, NoUnitPriceReason, Offer,
    OfferId, PreferredOffer, ReadUnitPriceOutcome, ReadUnitPricePorts, SupplierId,
    list_articles_with_their_unit_prices, read_unit_price_of_article,
};
use uuid::Uuid;

const NOW: &str = "2026-03-02T08:30:00Z";
/// The example venue is in Paris, one hour ahead of UTC in March.
const PARIS_IN_WINTER: i32 = 1;

fn id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

fn flour_id() -> ArticleId {
    id(0xc1).into()
}

fn wholesaler_id() -> SupplierId {
    id(0xf1).into()
}

fn preferred_id() -> OfferId {
    id(0xb1).into()
}

fn other_id() -> OfferId {
    id(0xb2).into()
}

fn third_id() -> OfferId {
    id(0xb3).into()
}

fn unknown_id() -> Uuid {
    id(0xb9)
}

fn ten_kilograms() -> Quantity {
    Quantity::of(10, Unit::Kilogram)
}

fn one_kilogram() -> Quantity {
    Quantity::of(1, Unit::Kilogram)
}

/// A price of the example offer with the identifier `d<n>`.
fn price(n: u128) -> PurchasePriceBuilder {
    a_purchase_price().with_id(id(0xd0 | n).into())
}

/// The stores where the example flour, dosed in grams, and the example wholesaler are kept,
/// without an offer.
fn with_the_flour() -> InMemoryPurchasing {
    InMemoryPurchasing::default()
        .holding_article(an_article().with_id(flour_id()).build())
        .holding_supplier(a_supplier().with_id(wholesaler_id()).build())
}

/// The preferred offer of the flour, in a pack of 10 kg.
fn preferred() -> Offer {
    an_offer()
        .with_id(preferred_id())
        .packed_by(ten_kilograms())
        .preferred()
        .build()
}

/// The same, the flour with the offers named, kept in that order, which is the order they are read
/// in: the preferred one in a pack of 10 kg, the others in a pack of 1 kg.
fn with_offers(kept: &[OfferId]) -> InMemoryPurchasing {
    kept.iter().fold(with_the_flour(), |stores, id| {
        let offer = if *id == preferred_id() {
            preferred()
        } else {
            an_offer().with_id(*id).build()
        };
        stores.holding_offer(offer)
    })
}

/// The stores read outside any unit, and the time at the station.
struct Given {
    unit: InMemoryWriteUnit<InMemoryPurchasing>,
    station_time: FixedStationTime,
}

impl Given {
    fn with(stores: InMemoryPurchasing) -> Self {
        Self::at(stores, NOW)
    }

    fn at(stores: InMemoryPurchasing, now: &str) -> Self {
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time(now))),
            Arc::new(TheseIds::new([])),
            example_station(),
        );
        Self {
            unit: InMemoryWriteUnit::new(stores, recorder),
            station_time: FixedStationTime::at(time(now), PARIS_IN_WINTER),
        }
    }

    fn ports(
        &self,
    ) -> ReadUnitPricePorts<
        '_,
        InMemoryWriteUnit<InMemoryPurchasing>,
        InMemoryWriteUnit<InMemoryPurchasing>,
    > {
        ReadUnitPricePorts {
            articles: &self.unit,
            offers: &self.unit,
            station_time: &self.station_time,
        }
    }

    fn read(
        &self,
        article_id: ArticleId,
    ) -> Result<ArticleUnitPrice, Refusal<ReadUnitPriceOutcome>> {
        at_once(read_unit_price_of_article(self.ports(), article_id))
            .unwrap_or_else(|e| panic!("the read: {e}"))
    }

    fn list(&self) -> Vec<ArticleWithItsUnitPrice> {
        at_once(list_articles_with_their_unit_prices(self.ports()))
            .unwrap_or_else(|e| panic!("the list: {e}"))
    }
}

/// One row per place the preferred offer is read at among the offers of the article: an offer
/// taken from an end of them, or the first one found, is another one in at least one row.
fn places_of_the_preferred_offer() -> [(&'static str, Vec<OfferId>); 3] {
    [
        ("the first of two", vec![preferred_id(), other_id()]),
        ("the last of two", vec![other_id(), preferred_id()]),
        (
            "the one in the middle of three",
            vec![other_id(), preferred_id(), third_id()],
        ),
    ]
}

fn others_of(kept: &[OfferId]) -> impl Iterator<Item = (u128, OfferId)> {
    let others = kept.iter().copied().filter(|id| *id != preferred_id());
    (0..).zip(others)
}

// Reading the unit price of an article.

/// CPT-06.4 AC2: 89,00 € for 10 kg is 8,90 € per kg.
#[test]
fn is_the_one_of_its_preferred_offer_at_its_current_price_whatever_its_earlier_prices_and_its_other_offers_cheaper_cost()
 {
    for (place, kept) in places_of_the_preferred_offer() {
        let current = price(1).build();
        // The current price of the preferred offer is kept neither first nor last among its own.
        let mut stores = with_offers(&kept)
            .holding_purchase_price(
                price(2)
                    .dated("2025-10-02")
                    .of(Amount::of_cents(7000))
                    .build(),
            )
            .holding_purchase_price(current.clone())
            .holding_purchase_price(
                price(3)
                    .dated("2024-12-25")
                    .of(Amount::of_cents(6000))
                    .build(),
            );
        // Every other offer is cheaper, 5,00 € for 1 kg, at a later date.
        for (n, other) in others_of(&kept) {
            stores = stores.holding_purchase_price(
                price(n + 4)
                    .of_offer(other)
                    .dated("2025-12-01")
                    .of(Amount::of_cents(500))
                    .build(),
            );
        }
        let given = Given::with(stores);

        assert_eq!(
            given.read(flour_id()),
            Ok(Ok(ArticlePriced {
                amount: Amount::of_cents(890),
                per: one_kilogram(),
                offer: preferred(),
                price: current,
            })),
            "{place}"
        );
    }
}

/// CPT-06.4 AC4.
#[test]
fn says_of_an_article_without_an_offer_that_it_has_none() {
    let given = Given::with(with_the_flour());

    assert_eq!(given.read(flour_id()), Ok(Err(NoUnitPriceReason::NoOffer)));
}

/// CPT-06.4 AC4.
#[test]
fn says_of_an_article_whose_preferred_offer_has_no_price_that_it_has_none_even_when_its_other_offers_have_a_price()
 {
    for (place, kept) in places_of_the_preferred_offer() {
        let stores = others_of(&kept).fold(with_offers(&kept), |stores, (n, other)| {
            stores.holding_purchase_price(price(n + 1).of_offer(other).build())
        });
        let given = Given::with(stores);

        assert_eq!(
            given.read(flour_id()),
            Ok(Err(NoUnitPriceReason::NoPrice)),
            "{place}"
        );
    }
}

/// Q-908, and AC2 of this ticket: no write between the two reads.
#[test]
fn says_of_an_article_whose_preferred_offer_has_only_a_price_dated_tomorrow_that_it_has_no_price_until_midnight_at_the_venue_when_the_price_counts()
 {
    let tomorrow = a_purchase_price().dated("2026-03-03").build();
    let stores = with_offers(&[preferred_id()]).holding_purchase_price(tomorrow.clone());
    let given = Given::at(stores, "2026-03-02T22:59:59.999Z");

    let today = given.read(flour_id());
    given.station_time.set(time("2026-03-02T23:00:00Z"));
    let at_midnight = given.read(flour_id());

    assert_eq!(today, Ok(Err(NoUnitPriceReason::NoPrice)));
    let priced = at_midnight.map(|answer| answer.map(|priced| (priced.offer, priced.price)));
    assert_eq!(priced, Ok(Ok((preferred(), tomorrow))));
}

/// Q-908.
#[test]
fn is_the_one_of_the_price_of_the_latest_date_up_to_today_while_a_price_dated_tomorrow_waits() {
    let today = price(1)
        .dated("2026-03-02")
        .of(Amount::of_cents(8900))
        .build();
    let stores = with_offers(&[preferred_id()])
        .holding_purchase_price(
            price(2)
                .dated("2026-03-03")
                .of(Amount::of_cents(9900))
                .build(),
        )
        .holding_purchase_price(today.clone());
    let given = Given::with(stores);

    let read = given.read(flour_id());

    let priced = read.map(|answer| answer.map(|priced| (priced.amount, priced.price)));
    assert_eq!(priced, Ok(Ok((Amount::of_cents(890), today))));
}

#[test]
fn refuses_an_identifier_no_article_has() {
    let given = Given::with(with_the_flour());

    assert_eq!(
        given.read(unknown_id().into()),
        Err(Refusal {
            outcome: ReadUnitPriceOutcome::UnknownArticle,
            message: "no article has the identifier 00000000-0000-4000-8000-0000000000b9"
                .to_string(),
        })
    );
}

// Listing the articles with their unit prices.

/// CPT-06.5 AC1. The butter has no offer; the sugar has one, whose only price waits until tomorrow.
#[test]
fn gives_every_article_in_the_order_of_its_name_each_with_the_count_of_its_offers_its_preferred_offer_with_its_supplier_and_its_unit_price_today_at_the_venue_or_the_reason_it_has_none()
 {
    let butter_id: ArticleId = id(0xc2).into();
    let sugar_id: ArticleId = id(0xc3).into();
    let sugar_offer = an_offer()
        .with_id(id(0xb4).into())
        .of_article(sugar_id)
        .preferred()
        .build();
    let current = a_purchase_price().build();
    let stores = with_offers(&[other_id(), preferred_id(), third_id()])
        .holding_article(
            an_article()
                .with_id(butter_id)
                .named("beurre exemple")
                .build(),
        )
        .holding_article(
            an_article()
                .with_id(sugar_id)
                .named("Sucre exemple")
                .build(),
        )
        .holding_offer(sugar_offer.clone())
        .holding_purchase_price(current.clone())
        .holding_purchase_price(
            price(2)
                .of_offer(sugar_offer.id())
                .dated("2026-03-03")
                .build(),
        );
    let given = Given::with(stores);

    let listed = given.list();

    let supplier_name = a_supplier().build().name().clone();
    let ids: Vec<ArticleId> = listed.iter().map(|one| one.article.id()).collect();
    assert_eq!(ids, [butter_id, flour_id(), sugar_id]);
    let shown: Vec<(usize, Option<PreferredOffer>, ArticleUnitPrice)> = listed
        .into_iter()
        .map(|one| (one.offer_count, one.preferred_offer, one.unit_price))
        .collect();
    assert_eq!(
        shown,
        [
            (0, None, Err(NoUnitPriceReason::NoOffer)),
            (
                3,
                Some(PreferredOffer {
                    offer: preferred(),
                    supplier_name: supplier_name.clone(),
                    variant_name: None,
                }),
                Ok(ArticlePriced {
                    amount: Amount::of_cents(890),
                    per: one_kilogram(),
                    offer: preferred(),
                    price: current,
                })
            ),
            (
                1,
                Some(PreferredOffer {
                    offer: sugar_offer,
                    supplier_name,
                    variant_name: None,
                }),
                Err(NoUnitPriceReason::NoPrice)
            ),
        ]
    );
}

/// CPT-06.5 AC4.
#[test]
fn gives_nothing_when_there_is_no_article() {
    let given = Given::with(InMemoryPurchasing::default());

    assert_eq!(given.list(), []);
}
