//! The supplier report (CPT-15.6) read on the stores of Purchasing in memory, outside any unit: the
//! example data on its today, 30 November 2026 at the venue, noon in UTC, one hour behind Paris;
//! and the cases a criterion names beside it, on example articles of their own. Every name and
//! figure is an example of a fictional pastry shop.

use std::sync::Arc;

use comptoir_example_data::{ExampleArticleType, ExampleData, example_data, offer_id};
use comptoir_journal::ChangeRecorder;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, InMemoryWriteUnit, TheseIds, at_once};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Amount, Ratio, Sign};
use comptoir_purchasing::testing::{
    InMemoryPurchasing, a_purchase_price, a_supplier, an_article, an_offer, day,
};
use comptoir_purchasing::{
    ArticleType, ArticleUnitPrice, ChangedPrice, OfferId, SupplierReport, SupplierReportPorts,
    read_supplier_report, report_day_by_default,
};

/// The example venue is in Paris, one hour ahead of UTC in November.
const PARIS_IN_WINTER: i32 = 1;

/// The stores of Purchasing holding the example data set, its suppliers, articles, offers and
/// prices, as the loading command keeps them.
fn the_example_data() -> InMemoryPurchasing {
    holding(&example_data())
}

fn holding(set: &ExampleData) -> InMemoryPurchasing {
    let mut stores = InMemoryPurchasing::default();
    for supplier in &set.suppliers {
        let built = a_supplier()
            .with_id(supplier.id.into())
            .named(supplier.name);
        let built = match supplier.note {
            Some(note) => built.noted(note),
            None => built,
        };
        stores = stores.holding_supplier(built.build());
    }
    for article in &set.articles {
        let article_type = match article.r#type {
            ExampleArticleType::Ingredient => ArticleType::Ingredient,
            ExampleArticleType::Packaging => ArticleType::Packaging,
            ExampleArticleType::ResoldAsItIs => ArticleType::ResoldAsItIs,
        };
        let built = an_article()
            .with_id(article.id.into())
            .named(article.name)
            .of_type(article_type)
            .dosed_in(article.unit);
        let built = match &article.piece_weight {
            Some(weight) => built.with_piece_weight(weight.clone()),
            None => built,
        };
        stores = stores.holding_article(built.build());
    }
    for offer in &set.offers {
        let built = an_offer()
            .with_id(offer.id.into())
            .of_article(offer.article_id.into())
            .from_supplier(offer.supplier_id.into())
            .packed_by(offer.pack_size.clone())
            .in_a_pack_named(offer.pack_name);
        let built = if offer.is_preferred {
            built.preferred()
        } else {
            built
        };
        stores = stores.holding_offer(built.build());
    }
    for price in &set.purchase_prices {
        let built = a_purchase_price()
            .with_id(price.id.into())
            .of_offer(price.offer_id.into())
            .dated(&price.date.to_string())
            .of(price.amount.clone());
        stores = stores.holding_purchase_price(built.build());
    }
    stores
}

/// The stores read outside any unit, on a day at the venue, at noon in UTC.
struct Given {
    unit: InMemoryWriteUnit<InMemoryPurchasing>,
    station_time: FixedStationTime,
}

type InMemory = InMemoryWriteUnit<InMemoryPurchasing>;

impl Given {
    fn on(stores: InMemoryPurchasing, today: &str) -> Self {
        let now = time(&format!("{today}T12:00:00Z"));
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(now)),
            Arc::new(TheseIds::new([])),
            example_station(),
        );
        Self {
            unit: InMemoryWriteUnit::new(stores, recorder),
            station_time: FixedStationTime::at(now, PARIS_IN_WINTER),
        }
    }

    /// The example data on its today.
    fn the_example_data() -> Self {
        Self::on(the_example_data(), &example_data().today.to_string())
    }

    fn ports(&self) -> SupplierReportPorts<'_, InMemory, InMemory, InMemory, InMemory> {
        SupplierReportPorts {
            suppliers: &self.unit,
            articles: &self.unit,
            offers: &self.unit,
            prices: &self.unit,
            station_time: &self.station_time,
        }
    }

    fn report(&self, since: Option<&str>) -> SupplierReport {
        at_once(read_supplier_report(self.ports(), since.map(day)))
            .unwrap_or_else(|e| panic!("the report: {e}"))
    }
}

fn euros(cents: i64) -> Amount {
    Amount::of_cents(cents)
}

#[track_caller]
fn assert_amount(seen: &Amount, expected: &Amount, what: &str) {
    assert_eq!(
        seen.compare(expected),
        Sign::Zero,
        "{what}: {seen:?} and not {expected:?}"
    );
}

/// The amount of a unit price, which the offer of the case has.
#[track_caller]
fn amount_of(unit_price: &ArticleUnitPrice) -> &Amount {
    &unit_price
        .as_ref()
        .unwrap_or_else(|reason| panic!("no unit price: {reason:?}"))
        .amount
}

/// A change as the criteria write it: the offer, the unit price before and the current one in
/// cents per kilogram, the day of the price before and that of the current price.
struct Seen {
    offer: OfferId,
    before: i64,
    current: i64,
    before_on: &'static str,
    current_on: &'static str,
}

#[track_caller]
fn assert_change(changed: &ChangedPrice, seen: &Seen) {
    assert_eq!(changed.offer.id(), seen.offer, "the offer");
    let name = changed.article.name().value();
    assert_amount(
        amount_of(&changed.unit_price_before),
        &euros(seen.before),
        &format!("the unit price before of {name}"),
    );
    assert_amount(
        amount_of(&changed.current_unit_price),
        &euros(seen.current),
        &format!("the current unit price of {name}"),
    );
    assert_eq!(changed.change.before.date(), &day(seen.before_on), "{name}");
    assert_eq!(
        changed.change.current.date(),
        &day(seen.current_on),
        "{name}"
    );
}

// AC1: the prices changed since a day.

#[test]
fn cpt_15_6_ac1_four_offers_changed_price_since_1_september_the_largest_rise_first() {
    let given = Given::the_example_data();

    let report = given.report(Some("2026-09-01"));

    assert_eq!(report.since, day("2026-09-01"));
    assert_eq!(report.today, day("2026-11-30"));
    let changed = &report.changed_prices;
    assert_eq!(changed.len(), 4, "{changed:#?}");
    let expected = [
        Seen {
            offer: offer_id::CITRON_JAUNE.into(),
            before: 280,
            current: 320,
            before_on: "2026-09-04",
            current_on: "2026-11-17",
        },
        Seen {
            offer: offer_id::CHOCOLAT.into(),
            before: 1390,
            current: 1480,
            before_on: "2026-09-04",
            current_on: "2026-10-02",
        },
        Seen {
            offer: offer_id::BEURRE_LAITERIE.into(),
            before: 895,
            current: 940,
            before_on: "2026-09-04",
            current_on: "2026-11-12",
        },
        Seen {
            offer: offer_id::SUCRE.into(),
            before: 129,
            current: 135,
            before_on: "2026-09-08",
            current_on: "2026-11-03",
        },
    ];
    for (one, seen) in changed.iter().zip(&expected) {
        assert_change(one, seen);
    }
}

#[test]
fn cpt_15_6_ac1_each_change_is_exact_over_the_price_before_a_rise_of_one_seventh_for_the_citron_jaune()
 {
    let given = Given::the_example_data();

    let report = given.report(Some("2026-09-01"));

    let relative: Vec<Ratio> = report
        .changed_prices
        .iter()
        .map(|one| {
            one.change
                .relative
                .clone()
                .expect("a price before above zero")
        })
        .collect();
    // 14,00 € to 16,00 € the cagette, 69,50 € to 74,00 € the sac, 8,95 € to 9,40 € the plaque,
    // 12,90 € to 13,50 € the sac: +14,3 %, +6,5 %, +5,0 % and +4,7 % once rounded.
    let expected = [
        Ratio::of(1, 7),
        Ratio::of(450, 6950),
        Ratio::of(45, 895),
        Ratio::of(60, 1290),
    ];
    assert_eq!(relative.len(), expected.len());
    for (seen, expected) in relative.iter().zip(&expected) {
        assert_eq!(
            seen.compare(expected),
            Sign::Zero,
            "{seen:?}, not {expected:?}"
        );
    }
    let citron = &report.changed_prices[0].change;
    assert_amount(citron.before.amount(), &euros(1400), "the cagette before");
    assert_amount(citron.current.amount(), &euros(1600), "the cagette now");
}

#[test]
fn cpt_15_6_ac1_the_carton_of_butter_whose_price_of_1_december_waits_has_no_change() {
    let given = Given::the_example_data();

    let report = given.report(Some("2026-09-01"));

    let carton: OfferId = offer_id::BEURRE_GROSSISTE.into();
    assert!(
        report
            .changed_prices
            .iter()
            .all(|one| one.offer.id() != carton),
        "the carton changed: {:#?}",
        report.changed_prices
    );
    // On 1 December the price of 91,00 € counts, and the carton has changed since 1 September.
    let a_day_later = Given::on(the_example_data(), "2026-12-01").report(Some("2026-09-01"));
    let changed = a_day_later
        .changed_prices
        .iter()
        .find(|one| one.offer.id() == carton)
        .expect("the carton changed on 1 December");
    assert_change(
        changed,
        &Seen {
            offer: carton,
            before: 890,
            current: 910,
            before_on: "2026-10-20",
            current_on: "2026-12-01",
        },
    );
}

#[test]
fn cpt_15_6_ac1_the_price_that_counted_on_the_day_is_the_one_before_not_the_first_after_it() {
    let given = Given::the_example_data();

    // On 3 October the chocolate costs 74,00 € the sac since 2 October, its current price: no
    // change; the butter cost 9,10 € the plaque since 2 October, before 9,40 € from 12 November.
    let report = given.report(Some("2026-10-03"));

    let offers: Vec<OfferId> = report
        .changed_prices
        .iter()
        .map(|one| one.offer.id())
        .collect();
    assert_eq!(
        offers,
        [
            offer_id::CITRON_JAUNE.into(),
            offer_id::SUCRE.into(),
            offer_id::BEURRE_LAITERIE.into(),
        ]
    );
    assert_change(
        &report.changed_prices[2],
        &Seen {
            offer: offer_id::BEURRE_LAITERIE.into(),
            before: 910,
            current: 940,
            before_on: "2026-10-02",
            current_on: "2026-11-12",
        },
    );
}

#[test]
fn cpt_15_6_ac1_a_price_back_to_its_amount_before_is_no_change_and_a_fall_comes_after_every_rise() {
    let flour = an_article().build();
    let supplier = a_supplier().build();
    let back: OfferId = uuid(0xb1).into();
    let fallen: OfferId = uuid(0xb2).into();
    let risen: OfferId = uuid(0xb3).into();
    let offer = |id: OfferId| an_offer().with_id(id).of_article(flour.id()).build();
    let price = |n: u128, offer: OfferId, date: &str, cents: i64| {
        a_purchase_price()
            .with_id(uuid(0xd0 | n).into())
            .of_offer(offer)
            .dated(date)
            .of(euros(cents))
            .build()
    };
    let stores = InMemoryPurchasing::default()
        .holding_article(flour.clone())
        .holding_supplier(supplier)
        .holding_offer(offer(back))
        .holding_offer(offer(fallen))
        .holding_offer(offer(risen))
        .holding_purchase_price(price(1, back, "2026-08-01", 1000))
        .holding_purchase_price(price(2, back, "2026-10-01", 1200))
        .holding_purchase_price(price(3, back, "2026-11-01", 1000))
        .holding_purchase_price(price(4, fallen, "2026-09-10", 1000))
        .holding_purchase_price(price(5, fallen, "2026-11-01", 900))
        .holding_purchase_price(price(6, risen, "2026-09-10", 1000))
        .holding_purchase_price(price(7, risen, "2026-11-01", 1010));

    let report = Given::on(stores, "2026-11-30").report(Some("2026-09-01"));

    let offers: Vec<OfferId> = report
        .changed_prices
        .iter()
        .map(|one| one.offer.id())
        .collect();
    assert_eq!(offers, [risen, fallen]);
}

#[test]
fn cpt_15_6_ac1_read_without_a_day_the_report_starts_on_the_first_day_two_months_before() {
    let given = Given::the_example_data();

    let report = given.report(None);

    assert_eq!(report.since, day("2026-09-01"));
    assert_eq!(report.changed_prices.len(), 4);
    let by_default = |today: &str| report_day_by_default(&day(today));
    assert_eq!(by_default("2026-11-30"), day("2026-09-01"));
    assert_eq!(by_default("2026-11-01"), day("2026-09-01"));
    assert_eq!(by_default("2027-02-28"), day("2026-12-01"));
    assert_eq!(by_default("2027-01-15"), day("2026-11-01"));
    assert_eq!(by_default("0001-02-10"), day("0001-02-01"));
}

fn uuid(last: u128) -> uuid::Uuid {
    uuid::Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}
