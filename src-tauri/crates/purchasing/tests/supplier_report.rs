//! The supplier report (CPT-15.6) read on the stores of Purchasing in memory, outside any unit: the
//! example data on its today, 30 November 2026 at the venue, noon in UTC, one hour behind Paris;
//! and the cases a criterion names beside it, on example articles of their own. Every name and
//! figure is an example of a fictional pastry shop.

use std::cell::Cell;
use std::collections::HashMap;
use std::sync::Arc;

use comptoir_example_data::{
    ExampleArticleType, ExampleData, article_id, example_data, offer_id, supplier_id,
};
use comptoir_journal::ChangeRecorder;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, InMemoryWriteUnit, TheseIds, at_once};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Amount, CalendarDay, Name, Quantity, Ratio, Refusal, Sign, Unit};
use comptoir_purchasing::testing::{
    InMemoryPurchasing, a_purchase_price, a_supplier, a_variant, an_article, an_offer, day,
};
use comptoir_purchasing::{
    Article, ArticleId, ArticleReading, ArticleType, ArticleUnitPrice, ChangedPrice,
    EveryPurchasePrice, Offer, OfferBought, OfferCounts, OfferId, OfferOfArticle, OfferReading,
    PreferredOfferOfArticle, PurchasePrice, PurchasesOfSupplier, ReadPurchasesOfSupplierOutcome,
    ReadSupplierReportOutcome, Supplier, SupplierId, SupplierReading, SupplierReport,
    SupplierReportPorts, Variant, VariantId, read_purchases_of_supplier, read_supplier_report,
    report_day_by_default,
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
        self.report_or_its_refusal(since)
            .unwrap_or_else(|refusal| panic!("the report is refused: {}", refusal.message))
    }

    fn report_or_its_refusal(
        &self,
        since: Option<&str>,
    ) -> Result<SupplierReport, Refusal<ReadSupplierReportOutcome>> {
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
fn cpt_15_6_ac1_a_price_back_to_its_amount_before_is_no_change_a_rise_from_zero_comes_first_and_a_fall_after_every_rise()
 {
    let flour = an_article().build();
    let supplier = a_supplier().build();
    let back: OfferId = uuid(0xb1).into();
    let fallen: OfferId = uuid(0xb2).into();
    let risen: OfferId = uuid(0xb3).into();
    let from_zero: OfferId = uuid(0xb4).into();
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
        .holding_purchase_price(price(7, risen, "2026-11-01", 1010))
        // A free sample, then 5,00 €: a rise no ratio says, before every other.
        .holding_offer(offer(from_zero))
        .holding_purchase_price(price(8, from_zero, "2026-09-10", 0))
        .holding_purchase_price(price(9, from_zero, "2026-11-01", 500));

    let report = Given::on(stores, "2026-11-30").report(Some("2026-09-01"));

    let offers: Vec<OfferId> = report
        .changed_prices
        .iter()
        .map(|one| one.offer.id())
        .collect();
    assert_eq!(offers, [from_zero, risen, fallen]);
    assert_eq!(report.changed_prices[0].change.relative, None);
}

/// The message of the refusal of a day after the example data's today.
const AFTER_TODAY: &str = "the report is read since 2026-11-30 at the latest, today at the venue: no price after it counts yet";

#[test]
fn cpt_15_6_ac1_a_day_after_today_is_refused_and_today_is_read() {
    let given = Given::the_example_data();

    let refusal = given
        .report_or_its_refusal(Some("2026-12-01"))
        .expect_err("1 December 2026 is after today");
    let on_today = given.report(Some("2026-11-30"));

    assert_eq!(
        refusal.outcome,
        ReadSupplierReportOutcome::ReportDayAfterToday
    );
    assert_eq!(refusal.message, AFTER_TODAY);
    assert_eq!(on_today.since, day("2026-11-30"));
    assert_eq!(on_today.changed_prices, []);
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

// AC2: what is bought from each supplier.

/// What is bought from a supplier as the criteria write it: preferred offers, other offers,
/// prices changed and the day of its latest price.
#[track_caller]
fn assert_bought(report: &SupplierReport, name: &str, counts: (usize, usize, usize), on: &str) {
    let bought = report
        .suppliers
        .iter()
        .find(|one| one.supplier.name().value() == name)
        .unwrap_or_else(|| panic!("{name} is not in the report"));
    let seen = (
        bought.preferred_offer_count,
        bought.other_offer_count,
        bought.changed_price_count,
    );
    assert_eq!(seen, counts, "the counts of {name}");
    assert_eq!(
        bought.latest_price_on,
        Some(day(on)),
        "the latest price of {name}"
    );
}

#[test]
fn cpt_15_6_ac2_six_suppliers_and_sixteen_preferred_offers_each_with_its_other_offers_its_prices_changed_and_its_latest_price()
 {
    let given = Given::the_example_data();

    let report = given.report(Some("2026-09-01"));

    let names: Vec<&str> = report
        .suppliers
        .iter()
        .map(|one| one.supplier.name().value())
        .collect();
    assert_eq!(
        names,
        [
            "Chocolatier exemple",
            "Emballages exemple",
            "Grossiste exemple",
            "Laiterie exemple",
            "Minoterie exemple",
            "Primeur exemple",
        ]
    );
    let preferred: usize = report
        .suppliers
        .iter()
        .map(|one| one.preferred_offer_count)
        .sum();
    assert_eq!(preferred, 16);
    assert_bought(&report, "Grossiste exemple", (6, 1, 1), "2026-11-03");
    assert_bought(&report, "Laiterie exemple", (2, 0, 1), "2026-11-17");
    assert_bought(&report, "Emballages exemple", (3, 0, 0), "2026-11-03");
    assert_bought(&report, "Primeur exemple", (2, 0, 1), "2026-11-17");
    assert_bought(&report, "Chocolatier exemple", (2, 0, 1), "2026-11-03");
    assert_bought(&report, "Minoterie exemple", (1, 0, 0), "2026-11-03");
}

#[test]
fn cpt_15_6_ac2_a_supplier_without_an_offer_is_in_the_report_with_nothing_bought() {
    let stores = the_example_data().holding_supplier(
        a_supplier()
            .with_id(uuid(0xf9).into())
            .named("Torréfacteur exemple")
            .build(),
    );

    let report = Given::on(stores, "2026-11-30").report(None);

    let roaster = report
        .suppliers
        .iter()
        .find(|one| one.supplier.name().value() == "Torréfacteur exemple")
        .expect("the roaster is in the report");
    assert_eq!(
        (
            roaster.preferred_offer_count,
            roaster.other_offer_count,
            roaster.changed_price_count,
            roaster.latest_price_on,
        ),
        (0, 0, 0, None)
    );
    assert_eq!(report.suppliers.len(), 7);
}

// AC3: the articles cheaper elsewhere.

#[test]
fn cpt_15_6_ac3_the_butter_alone_is_cheaper_elsewhere_at_grossiste_exemple_0_50_less_the_kg() {
    let given = Given::the_example_data();

    let report = given.report(Some("2026-09-01"));

    let cheaper = &report.cheaper_elsewhere;
    assert_eq!(cheaper.len(), 1, "{cheaper:#?}");
    let butter = &cheaper[0];
    assert_eq!(butter.article.id(), article_id::BEURRE.into());
    assert_eq!(
        butter.preferred.offer.id(),
        offer_id::BEURRE_LAITERIE.into()
    );
    assert_eq!(
        butter.cheapest.offer.id(),
        offer_id::BEURRE_GROSSISTE.into()
    );
    assert_eq!(butter.cheapest.supplier_name.value(), "Grossiste exemple");
    assert_amount(
        &butter.preferred_unit_price.amount,
        &euros(940),
        "the plaque",
    );
    assert_amount(
        &butter.cheapest_unit_price.amount,
        &euros(890),
        "the carton",
    );
    assert_amount(&butter.difference, &euros(50), "the difference");
}

#[test]
fn cpt_15_6_ac3_an_offer_of_another_variant_or_whose_pack_does_not_convert_is_never_cheaper_elsewhere_and_the_cheapest_is_kept()
 {
    let supplier = a_supplier().build();
    let one_kilogram = Quantity::of(1, Unit::Kilogram);
    let article = |id: u128, name: &str| an_article().with_id(uuid(id).into()).named(name).build();
    let of_variant = article(0xc1, "Chocolat de couverture exemple");
    let in_pieces = article(0xc2, "Amande exemple");
    let cheaper = article(0xc3, "Farine exemple T45");
    let dark: VariantId = uuid(0xe1).into();
    let milk: VariantId = uuid(0xe2).into();
    let offer = |id: u128, of: &Article| {
        an_offer()
            .with_id(uuid(id).into())
            .of_article(of.id())
            .from_supplier(supplier.id())
            .packed_by(one_kilogram.clone())
    };
    let offers = [
        // 10,00 € the kg of the dark one, preferred; 5,00 € that of the milk one.
        offer(0xb1, &of_variant).of_variant(dark, true).preferred(),
        offer(0xb2, &of_variant).of_variant(milk, true),
        // 10,00 € the kg; 1,00 € a bag of ten pieces, which no weight of a piece converts.
        offer(0xb3, &in_pieces).preferred(),
        offer(0xb4, &in_pieces).packed_by(Quantity::of(10, Unit::Piece)),
        // 10,00 € the kg; 9,00 € and 8,00 € elsewhere.
        offer(0xb5, &cheaper).preferred(),
        offer(0xb6, &cheaper),
        offer(0xb7, &cheaper),
    ];
    let cents = [1000, 500, 1000, 100, 1000, 900, 800];
    let variant = |id: VariantId, name: &str| {
        a_variant()
            .with_id(id)
            .of_article(of_variant.id())
            .named(name)
            .build()
    };
    let mut stores = InMemoryPurchasing::default()
        .holding_supplier(supplier.clone())
        .holding_article(of_variant.clone())
        .holding_article(in_pieces)
        .holding_article(cheaper.clone())
        .holding_variant(variant(dark, "Noir"))
        .holding_variant(variant(milk, "Lait"));
    for ((n, built), cents) in (1..).zip(offers).zip(cents) {
        let offer = built.build();
        let price = a_purchase_price()
            .with_id(uuid(0xd0 | n).into())
            .of_offer(offer.id())
            .dated("2026-11-03")
            .of(euros(cents))
            .build();
        stores = stores.holding_offer(offer).holding_purchase_price(price);
    }

    let report = Given::on(stores, "2026-11-30").report(None);

    let cheaper_elsewhere = &report.cheaper_elsewhere;
    assert_eq!(cheaper_elsewhere.len(), 1, "{cheaper_elsewhere:#?}");
    let flour = &cheaper_elsewhere[0];
    assert_eq!(flour.article.id(), cheaper.id());
    assert_eq!(flour.cheapest.offer.id(), uuid(0xb7).into());
    assert_amount(&flour.difference, &euros(200), "the difference");
}

/// The example flour with its offers of 1 kg from the example supplier, the first preferred, each
/// at its price of 3 November 2026 in cents: `0xb1`, `0xb2` and so on.
fn the_flour_priced(cents: &[i64]) -> InMemoryPurchasing {
    let flour = an_article().build();
    let mut stores = InMemoryPurchasing::default()
        .holding_article(flour.clone())
        .holding_supplier(a_supplier().build());
    for (n, cents) in (1..).zip(cents) {
        let built = an_offer()
            .with_id(uuid(0xb0 | n).into())
            .of_article(flour.id());
        let offer = if n == 1 { built.preferred() } else { built }.build();
        let price = a_purchase_price()
            .with_id(uuid(0xd0 | n).into())
            .of_offer(offer.id())
            .dated("2026-11-03")
            .of(euros(*cents))
            .build();
        stores = stores.holding_offer(offer).holding_purchase_price(price);
    }
    stores
}

#[test]
fn cpt_15_6_ac3_an_offer_whose_current_price_is_zero_a_free_sample_is_never_the_cheapest() {
    // 10,00 € the kg preferred; a free sample; 8,00 € elsewhere.
    let with_a_cheaper_offer = the_flour_priced(&[1000, 0, 800]);
    // 10,00 € the kg preferred; a free sample alone.
    let with_a_sample_alone = the_flour_priced(&[1000, 0]);

    let report = Given::on(with_a_cheaper_offer, "2026-11-30").report(None);
    let sample_alone = Given::on(with_a_sample_alone, "2026-11-30").report(None);

    let cheaper = &report.cheaper_elsewhere;
    assert_eq!(cheaper.len(), 1, "{cheaper:#?}");
    assert_eq!(cheaper[0].cheapest.offer.id(), uuid(0xb3).into());
    assert_amount(&cheaper[0].difference, &euros(200), "the difference");
    assert_eq!(sample_alone.cheaper_elsewhere, []);
}

// AC4: the purchases of one supplier.

impl Given {
    fn purchases_of(
        &self,
        supplier: uuid::Uuid,
        since: Option<&str>,
    ) -> Result<PurchasesOfSupplier, Refusal<ReadPurchasesOfSupplierOutcome>> {
        at_once(read_purchases_of_supplier(
            self.ports(),
            supplier.into(),
            since.map(day),
        ))
        .unwrap_or_else(|e| panic!("the purchases: {e}"))
    }
}

/// The days of the prices of an offer since the day.
fn days_of(offer: &OfferBought) -> Vec<String> {
    offer
        .prices_since
        .iter()
        .map(|one| one.price.date().to_string())
        .collect()
}

#[test]
fn cpt_15_6_ac4_laiterie_exemple_has_its_two_offers_the_butter_with_three_prices_and_the_milk_with_one()
 {
    let given = Given::the_example_data();

    let purchases = given
        .purchases_of(supplier_id::LAITERIE, Some("2026-09-01"))
        .expect("Laiterie exemple is a supplier");

    assert_eq!(purchases.supplier.name().value(), "Laiterie exemple");
    assert_eq!(purchases.since, day("2026-09-01"));
    let offers: Vec<OfferId> = purchases.offers.iter().map(|one| one.offer.id()).collect();
    assert_eq!(
        offers,
        [
            offer_id::BEURRE_LAITERIE.into(),
            offer_id::LAIT_ENTIER.into()
        ]
    );
    let (butter, milk) = (&purchases.offers[0], &purchases.offers[1]);
    assert_eq!(days_of(butter), ["2026-09-04", "2026-10-02", "2026-11-12"]);
    let per_kilogram: Vec<&Amount> = butter
        .prices_since
        .iter()
        .map(|one| amount_of(&one.unit_price))
        .collect();
    assert_eq!(per_kilogram.len(), 3);
    for (seen, cents) in per_kilogram.into_iter().zip([895, 910, 940]) {
        assert_amount(seen, &euros(cents), "a price of the butter");
    }
    assert_eq!(butter.article_offer_count, 2);
    assert_amount(amount_of(&butter.unit_price), &euros(940), "the butter now");
    let change = butter.change.as_ref().expect("the butter changed");
    assert_eq!(change.before.date(), &day("2026-09-04"));
    assert_eq!(days_of(milk), ["2026-11-17"]);
    assert_eq!(milk.article_offer_count, 1);
    assert_eq!(milk.change, None);
    assert_amount(
        amount_of(&milk.unit_price),
        &euros(100),
        "the litre of milk",
    );
}

#[test]
fn cpt_15_6_ac4_the_curve_starts_with_the_price_that_counted_on_the_day_and_leaves_a_price_that_waits()
 {
    let given = Given::the_example_data();

    let laiterie = given
        .purchases_of(supplier_id::LAITERIE, Some("2026-10-03"))
        .expect("Laiterie exemple is a supplier");
    let grossiste = given
        .purchases_of(supplier_id::GROSSISTE, Some("2026-09-01"))
        .expect("Grossiste exemple is a supplier");

    assert_eq!(days_of(&laiterie.offers[0]), ["2026-10-02", "2026-11-12"]);
    let carton = grossiste
        .offers
        .iter()
        .find(|one| one.offer.id() == offer_id::BEURRE_GROSSISTE.into())
        .expect("the carton is bought from Grossiste exemple");
    assert_eq!(days_of(carton), ["2026-10-20"]);
    assert_eq!(carton.change, None);
    assert_eq!(grossiste.offers.len(), 7);
}

#[test]
fn cpt_15_6_ac4_a_price_dated_on_the_day_is_the_price_before_and_drawn_once() {
    let given = Given::the_example_data();

    let purchases = given
        .purchases_of(supplier_id::LAITERIE, Some("2026-09-04"))
        .expect("Laiterie exemple is a supplier");

    let butter = &purchases.offers[0];
    assert_eq!(butter.offer.id(), offer_id::BEURRE_LAITERIE.into());
    assert_eq!(days_of(butter), ["2026-09-04", "2026-10-02", "2026-11-12"]);
    let change = butter.change.as_ref().expect("the butter changed");
    assert_eq!(change.before.date(), &day("2026-09-04"));
    assert_eq!(change.current.date(), &day("2026-11-12"));
}

#[test]
fn cpt_15_6_ac4_the_purchases_of_a_supplier_since_a_day_after_today_are_refused() {
    let given = Given::the_example_data();

    let refusal = given
        .purchases_of(supplier_id::LAITERIE, Some("2026-12-01"))
        .expect_err("1 December 2026 is after today");

    assert_eq!(
        refusal.outcome,
        ReadPurchasesOfSupplierOutcome::ReportDayAfterToday
    );
    assert_eq!(refusal.message, AFTER_TODAY);
}

#[test]
fn cpt_15_6_ac4_an_identifier_no_supplier_has_is_refused_as_unknown_supplier() {
    let given = Given::the_example_data();

    let refusal = given
        .purchases_of(uuid(0xf9), None)
        .expect_err("no supplier has the identifier");

    assert_eq!(
        refusal.outcome,
        ReadPurchasesOfSupplierOutcome::UnknownSupplier
    );
    assert_eq!(
        refusal.message,
        "no supplier has the identifier 00000000-0000-4000-8000-0000000000f9"
    );
}

#[test]
fn cpt_15_6_ac4_read_without_a_day_the_purchases_start_on_1_september_2026() {
    let given = Given::the_example_data();

    let purchases = given
        .purchases_of(supplier_id::LAITERIE, None)
        .expect("Laiterie exemple is a supplier");

    assert_eq!(purchases.since, day("2026-09-01"));
    assert_eq!(
        days_of(&purchases.offers[0]),
        ["2026-09-04", "2026-10-02", "2026-11-12"]
    );
}

// AC5: the reads asked of the stores do not grow with what they hold.

/// A port of the stores that counts each read asked of it.
struct Counted<'a, T> {
    stores: &'a T,
    reads: &'a Cell<usize>,
}

impl<T> Counted<'_, T> {
    fn read(&self) -> &T {
        self.reads.set(self.reads.get() + 1);
        self.stores
    }
}

impl<T: SupplierReading> SupplierReading for Counted<'_, T> {
    type Error = T::Error;

    async fn find_supplier(&self, id: SupplierId) -> Result<Option<Supplier>, T::Error> {
        self.read().find_supplier(id).await
    }

    async fn find_supplier_by_name(&self, name: &Name) -> Result<Option<Supplier>, T::Error> {
        self.read().find_supplier_by_name(name).await
    }

    async fn list_suppliers(&self) -> Result<Vec<Supplier>, T::Error> {
        self.read().list_suppliers().await
    }
}

impl<T: ArticleReading> ArticleReading for Counted<'_, T> {
    type Error = T::Error;

    async fn find_article(&self, id: ArticleId) -> Result<Option<Article>, T::Error> {
        self.read().find_article(id).await
    }

    async fn find_article_by_name(&self, name: &Name) -> Result<Option<Article>, T::Error> {
        self.read().find_article_by_name(name).await
    }

    async fn list_articles(&self) -> Result<Vec<Article>, T::Error> {
        self.read().list_articles().await
    }
}

impl<T: OfferCounts> OfferCounts for Counted<'_, T> {
    type Error = T::Error;

    async fn offer_count_of_each_supplier(&self) -> Result<HashMap<SupplierId, usize>, T::Error> {
        self.read().offer_count_of_each_supplier().await
    }
}

impl<T: OfferReading> OfferReading for Counted<'_, T> {
    async fn find_offer(&self, id: OfferId) -> Result<Option<Offer>, T::Error> {
        self.read().find_offer(id).await
    }

    async fn offers_of_article(
        &self,
        article_id: ArticleId,
        today: &CalendarDay,
    ) -> Result<Vec<OfferOfArticle>, T::Error> {
        self.read().offers_of_article(article_id, today).await
    }

    async fn preferred_offers(
        &self,
        today: &CalendarDay,
    ) -> Result<Vec<PreferredOfferOfArticle>, T::Error> {
        self.read().preferred_offers(today).await
    }

    async fn every_offer(&self, today: &CalendarDay) -> Result<Vec<OfferOfArticle>, T::Error> {
        self.read().every_offer(today).await
    }

    async fn variants_of_article(&self, article_id: ArticleId) -> Result<Vec<Variant>, T::Error> {
        self.read().variants_of_article(article_id).await
    }

    async fn every_variant(&self) -> Result<Vec<Variant>, T::Error> {
        self.read().every_variant().await
    }
}

impl<T: EveryPurchasePrice> EveryPurchasePrice for Counted<'_, T> {
    type Error = T::Error;

    async fn every_purchase_price(&self) -> Result<Vec<PurchasePrice>, T::Error> {
        self.read().every_purchase_price().await
    }
}

/// So many suppliers, each with an article, its preferred offer from the supplier, a price before
/// the day of the report and a later one, and a cheaper offer of the article from the next
/// supplier.
fn so_many(count: u128) -> InMemoryPurchasing {
    let mut stores = InMemoryPurchasing::default();
    for n in 0..count {
        let supplier = a_supplier()
            .with_id(uuid(0xf_0000 | n).into())
            .named(&format!("Fournisseur exemple {n}"))
            .build();
        let article = an_article()
            .with_id(uuid(0xa_0000 | n).into())
            .named(&format!("Article exemple {n}"))
            .build();
        let preferred = an_offer()
            .with_id(uuid(0xb_0000 | n).into())
            .of_article(article.id())
            .from_supplier(supplier.id())
            .preferred()
            .build();
        let other = an_offer()
            .with_id(uuid(0xc_0000 | n).into())
            .of_article(article.id())
            .from_supplier(uuid(0xf_0000 | ((n + 1) % count)).into())
            .build();
        let price = |kind: u128, offer: OfferId, date: &str, cents: i64| {
            a_purchase_price()
                .with_id(uuid(kind | n).into())
                .of_offer(offer)
                .dated(date)
                .of(euros(cents))
                .build()
        };
        stores = stores
            .holding_purchase_price(price(0xd_0000, preferred.id(), "2026-08-04", 1000))
            .holding_purchase_price(price(0xe_0000, preferred.id(), "2026-11-04", 1100))
            .holding_purchase_price(price(0x1_0000, other.id(), "2026-10-04", 900))
            .holding_supplier(supplier)
            .holding_article(article)
            .holding_offer(preferred)
            .holding_offer(other);
    }
    stores
}

/// The reads the report, then the purchases of the first supplier, ask of the stores, and the
/// report, so that a count is of a read that did its work.
fn reads_of_so_many(count: u128) -> (usize, usize, SupplierReport) {
    let given = Given::on(so_many(count), "2026-11-30");
    let reads = Cell::new(0);
    let counted = Counted {
        stores: &given.unit,
        reads: &reads,
    };
    let ports = || SupplierReportPorts {
        suppliers: &counted,
        articles: &counted,
        offers: &counted,
        prices: &counted,
        station_time: &given.station_time,
    };
    let report = at_once(read_supplier_report(ports(), None))
        .expect("the report")
        .expect("a report since its day by default");
    let of_the_report = reads.replace(0);
    let purchases = at_once(read_purchases_of_supplier(
        ports(),
        uuid(0xf_0000).into(),
        None,
    ))
    .expect("the purchases")
    .expect("the first supplier");
    assert_eq!(purchases.offers.len(), 2);
    (of_the_report, reads.get(), report)
}

#[test]
fn cpt_15_6_ac5_ten_then_a_hundred_suppliers_articles_and_offers_ask_the_same_number_of_reads() {
    let (report_of_ten, purchases_of_ten, ten) = reads_of_so_many(10);
    let (report_of_a_hundred, purchases_of_a_hundred, a_hundred) = reads_of_so_many(100);

    for (report, count) in [(&ten, 10), (&a_hundred, 100)] {
        assert_eq!(report.suppliers.len(), count);
        assert_eq!(report.changed_prices.len(), count);
        assert_eq!(report.cheaper_elsewhere.len(), count);
    }
    assert_eq!(report_of_ten, report_of_a_hundred);
    assert_eq!(purchases_of_ten, purchases_of_a_hundred);
    assert_eq!((report_of_ten, purchases_of_ten), (5, 5));
}
