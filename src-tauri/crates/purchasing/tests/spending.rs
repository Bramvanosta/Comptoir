//! The real spending per supplier (CPT-29.5), read on the stores of Purchasing in memory outside
//! any unit: the example data on its today, 30 November 2026, its ten invoices recorded, and the
//! cases a criterion names beside it. Only the invoices recorded count. Every name, label and
//! figure is an example of a fictional pastry shop.

mod invoices_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod recording_support;
mod support;

use std::cell::Cell;
use std::collections::HashMap;
use std::sync::Arc;

use comptoir_example_data::supplier_id;
use comptoir_journal::ChangeRecorder;
use comptoir_journal::WriteId;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{
    FixedClock, IdsInOrder, InMemoryFailure, InMemoryJournal, InMemoryWriteUnit, at_once,
};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Amount, CalendarDay, Name, Ratio, Refusal, Sign};
use comptoir_purchasing::testing::{
    InMemoryPurchasing, InMemoryVenueVat, a_supplier, an_article, an_invoice, an_invoice_file,
    an_invoice_line, an_offer,
};
use comptoir_purchasing::{
    Article, ArticleBought, ArticleId, ArticleReading, Invoice, InvoiceFile, InvoiceId,
    InvoiceLineLink, InvoiceListing, LeftBy, LinkedBy, ListedInvoice, Month, Offer, OfferCounts,
    OfferId, OfferOfArticle, OfferReading, PreferredOfferOfArticle, ReadSpendingOfSupplierOutcome,
    ReadSpendingOfSupplierPorts, ReadSpendingOfSupplierRequest, ReadSpendingPorts,
    ReadSpendingRequest, Spending, SpendingOfSupplier, SpendingPeriod, Supplier, SupplierId,
    SupplierReading, Variant, read_spending, read_spending_of_supplier,
};
use invoices_support::with_the_invoices_recorded;
use recording_support::Desk;
use support::the_example_data;

/// The morning of 30 November 2026, the set's today, at the venue one hour ahead of UTC.
const NOW: &str = "2026-11-30T08:30:00Z";

type InMemory = InMemoryWriteUnit<InMemoryPurchasing>;

fn euros(cents: i64) -> Amount {
    Amount::of_cents(cents)
}

fn month(year: i32, month: u32) -> Month {
    Month::of_the_year(year, month).unwrap_or_else(|| panic!("{year}-{month} is a month"))
}

fn november() -> Month {
    month(2026, 11)
}

/// The stores in memory, the unit whose journal they read, what gives the identifiers, the time
/// at the venue of the set and the venue.
struct Given {
    unit: InMemory,
    ids: Arc<IdsInOrder>,
    station_time: FixedStationTime,
    venue: InMemoryVenueVat,
}

impl Given {
    /// The example data, its ten invoices recorded with their labels and their prices.
    fn the_example_data() -> Self {
        Self::holding(with_the_invoices_recorded(the_example_data()))
    }

    fn holding(stores: InMemoryPurchasing) -> Self {
        let journal = InMemoryJournal::default();
        let ids = Arc::new(IdsInOrder::default());
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time(NOW))),
            ids.clone(),
            example_station(),
        );
        Self {
            unit: InMemoryWriteUnit::on(journal.clone(), stores.reading(journal), recorder)
                .keeping_invoices_outside_the_journal(InMemoryPurchasing::without_invoices),
            ids,
            station_time: FixedStationTime::at(time(NOW), 1),
            venue: InMemoryVenueVat::default(),
        }
    }

    /// The venue made not subject to VAT.
    fn not_subject_to_vat(mut self) -> Self {
        self.venue = InMemoryVenueVat::not_subject_to_vat();
        self
    }

    fn desk(&self) -> Desk<'_> {
        Desk {
            unit: &self.unit,
            ids: self.ids.as_ref(),
            station_time: &self.station_time,
            venue: &self.venue,
        }
    }

    fn spending_or_none(&self, month: Option<Month>, period: SpendingPeriod) -> Option<Spending> {
        let ports = ReadSpendingPorts {
            suppliers: &self.unit,
            invoices: &self.unit,
            venue: &self.venue,
        };
        at_once(read_spending(ports, ReadSpendingRequest { month, period }))
            .unwrap_or_else(|e| panic!("the spending: {e}"))
    }

    fn spending_of_or_its_refusal(
        &self,
        supplier_id: SupplierId,
        month: Option<Month>,
        period: SpendingPeriod,
    ) -> Result<Option<SpendingOfSupplier>, Refusal<ReadSpendingOfSupplierOutcome>> {
        let ports = ReadSpendingOfSupplierPorts {
            suppliers: &self.unit,
            invoices: &self.unit,
            articles: &self.unit,
            offers: &self.unit,
            venue: &self.venue,
            station_time: &self.station_time,
        };
        let request = ReadSpendingOfSupplierRequest {
            supplier_id,
            month,
            period,
        };
        at_once(read_spending_of_supplier(ports, request))
            .unwrap_or_else(|e| panic!("the spending of the supplier: {e}"))
    }

    fn spending_of(&self, supplier_id: SupplierId, period: SpendingPeriod) -> SpendingOfSupplier {
        self.spending_of_or_its_refusal(supplier_id, None, period)
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
            .expect("the station has invoices recorded")
    }

    fn spending(&self, month: Option<Month>, period: SpendingPeriod) -> Spending {
        self.spending_or_none(month, period)
            .expect("the station has invoices recorded")
    }
}

#[track_caller]
fn assert_amount(seen: &Amount, expected: &Amount, what: &str) {
    assert_eq!(
        seen.compare(expected),
        Sign::Zero,
        "{what}: {seen:?} and not {expected:?}"
    );
}

/// Each supplier as the criteria write it: its name, its count of invoices and its amount in
/// cents, in the order read.
#[track_caller]
fn assert_suppliers(spending: &Spending, expected: &[(&str, usize, i64)]) {
    let seen: Vec<(&str, usize)> = spending
        .suppliers
        .iter()
        .map(|one| (one.supplier.name().value(), one.invoice_count))
        .collect();
    let names: Vec<(&str, usize)> = expected.iter().map(|(n, c, _)| (*n, *c)).collect();
    assert_eq!(seen, names);
    for (one, (name, _, cents)) in spending.suppliers.iter().zip(expected) {
        assert_amount(&one.amount, &euros(*cents), name);
    }
}

// AC1: the spending of the month, by default the last that has invoices.

#[test]
fn ac1_read_without_a_month_november_is_561_30_over_6_invoices_laiterie_exemple_first_chocolatier_exemple_last()
 {
    let given = Given::the_example_data();

    let spending = given.spending(None, SpendingPeriod::Month);

    assert_eq!(spending.month, november());
    assert_eq!(
        spending.months_with_invoices,
        [month(2026, 9), month(2026, 10), november()]
    );
    assert_eq!(
        (spending.from.to_string(), spending.to.to_string()),
        ("2026-11-01".to_string(), "2026-11-30".to_string())
    );
    assert!(spending.excluding_vat, "the venue is subject to VAT");
    assert_amount(&spending.total, &euros(56_130), "the total of November");
    assert_eq!(spending.invoice_count, 6);
    assert_suppliers(
        &spending,
        &[
            ("Laiterie exemple", 2, 31_050),
            ("Grossiste exemple", 1, 14_280),
            ("Minoterie exemple", 1, 4_600),
            ("Primeur exemple", 1, 3_800),
            ("Emballages exemple", 1, 2_400),
            ("Chocolatier exemple", 0, 0),
        ],
    );
}

#[test]
fn ac1_laiterie_exemple_s_share_is_310_50_over_561_30_exact_and_a_supplier_without_an_invoice_has_none()
 {
    let given = Given::the_example_data();

    let spending = given.spending(None, SpendingPeriod::Month);

    assert_eq!(spending.suppliers[0].share, Some(Ratio::of(31_050, 56_130)));
    assert_eq!(spending.suppliers[5].share, Some(Ratio::zero()));
}

#[test]
fn ac1_october_chosen_is_391_00_over_3_invoices() {
    let given = Given::the_example_data();

    let spending = given.spending(Some(month(2026, 10)), SpendingPeriod::Month);

    assert_eq!(spending.month, month(2026, 10));
    assert_amount(&spending.total, &euros(39_100), "the total of October");
    assert_eq!(spending.invoice_count, 3);
    assert_suppliers(
        &spending,
        &[
            ("Laiterie exemple", 1, 18_200),
            ("Grossiste exemple", 1, 13_500),
            ("Chocolatier exemple", 1, 7_400),
            ("Emballages exemple", 0, 0),
            ("Minoterie exemple", 0, 0),
            ("Primeur exemple", 0, 0),
        ],
    );
}

#[test]
fn ac1_a_month_without_an_invoice_is_read_as_nothing_bought_and_a_station_without_an_invoice_recorded_has_no_spending()
 {
    let given = Given::the_example_data();
    let december = given.spending(Some(month(2026, 12)), SpendingPeriod::Month);
    assert_amount(&december.total, &Amount::zero(), "December");
    assert_eq!(december.invoice_count, 0);
    assert_eq!(december.suppliers.len(), 6);
    assert!(
        december.suppliers.iter().all(|one| one.share.is_none()),
        "no share of a total of zero"
    );

    let without = Given::holding(the_example_data());
    assert_eq!(without.spending_or_none(None, SpendingPeriod::Month), None);
    assert_eq!(
        without.spending_or_none(Some(november()), SpendingPeriod::ThreeMonths),
        None
    );
}

#[test]
fn ac1_an_invoice_to_review_dated_in_the_month_does_not_count() {
    let given = Given::the_example_data();
    let invoice = given.desk().ex_2041_to_record();
    assert!(!invoice.state().is_recorded());

    let spending = given.spending(None, SpendingPeriod::Month);

    assert_amount(&spending.total, &euros(56_130), "the total of November");
    assert_eq!(spending.invoice_count, 6);
}

#[test]
fn ac1_a_month_made_only_of_invoices_of_a_supplier_deleted_since_is_neither_the_default_nor_offered()
 {
    let deleted: SupplierId = uuid(0xf_dead).into();
    let given = with_one_more_invoice(deleted, "2026-12-03", uuid(0xd_ffff).into());

    let spending = given.spending(None, SpendingPeriod::Month);
    let of_laiterie = given.spending_of(laiterie(), SpendingPeriod::Month);

    assert_eq!(spending.month, november());
    assert_eq!(
        spending.months_with_invoices,
        [month(2026, 9), month(2026, 10), november()]
    );
    assert_amount(&spending.total, &euros(56_130), "the total of November");
    assert_eq!(of_laiterie.month, november());

    let alone = an_invoice()
        .with_id(uuid(0xa_f002).into())
        .from_supplier(deleted)
        .numbered("EX-9902")
        .dated("2026-11-20")
        .recorded_by(WriteId::new(uuid(0xe_f002)))
        .build();
    let only_of_the_deleted =
        Given::holding(the_example_data().holding_invoice(alone, an_invoice_file()));
    assert_eq!(
        only_of_the_deleted.spending_or_none(None, SpendingPeriod::Month),
        None,
        "no invoice of a supplier the station has"
    );
}

// AC2: three months and twelve.

#[test]
fn ac2_three_months_and_twelve_are_each_1_131_30_over_10_invoices_laiterie_exemple_first() {
    let given = Given::the_example_data();

    for period in [SpendingPeriod::ThreeMonths, SpendingPeriod::TwelveMonths] {
        let spending = given.spending(None, period);

        assert_eq!(spending.month, november(), "{period:?}");
        assert_amount(&spending.total, &euros(113_130), period.word());
        assert_eq!(spending.invoice_count, 10, "{period:?}");
        assert_suppliers(
            &spending,
            &[
                ("Laiterie exemple", 4, 67_150),
                ("Grossiste exemple", 2, 27_780),
                ("Chocolatier exemple", 1, 7_400),
                ("Minoterie exemple", 1, 4_600),
                ("Primeur exemple", 1, 3_800),
                ("Emballages exemple", 1, 2_400),
            ],
        );
    }
    let three = given.spending(None, SpendingPeriod::ThreeMonths);
    assert_eq!(three.from.to_string(), "2026-09-01");
    let twelve = given.spending(None, SpendingPeriod::TwelveMonths);
    assert_eq!(twelve.from.to_string(), "2025-12-01");
    assert_eq!(twelve.to.to_string(), "2026-11-30");
}

// AC4: at a venue not subject to VAT, and EX-2041 recorded.

#[test]
fn ac4_at_a_venue_not_subject_to_vat_each_amount_includes_vat_laiterie_exemple_327_58() {
    let given = Given::the_example_data().not_subject_to_vat();

    let spending = given.spending(None, SpendingPeriod::Month);

    assert!(!spending.excluding_vat);
    assert_eq!(
        spending.suppliers[0].supplier.name().value(),
        "Laiterie exemple"
    );
    assert_amount(
        &spending.suppliers[0].amount,
        &euros(32_758),
        "Laiterie exemple including VAT",
    );
    let emballages = spending
        .suppliers
        .iter()
        .find(|one| one.supplier.name().value() == "Emballages exemple")
        .expect("Emballages exemple");
    assert_amount(&emballages.amount, &euros(2_880), "the cups at 20 %");
}

#[test]
fn ac4_ex_2041_recorded_makes_laiterie_exemple_s_november_436_60_over_3_invoices() {
    let given = Given::the_example_data();
    let invoice = given.desk().ex_2041_to_record();
    given
        .desk()
        .record(invoice.id())
        .unwrap_or_else(|e| panic!("the unit: {e}"))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    let spending = given.spending(None, SpendingPeriod::Month);

    assert_eq!(
        spending.suppliers[0].supplier.name().value(),
        "Laiterie exemple"
    );
    assert_eq!(spending.suppliers[0].invoice_count, 3);
    assert_amount(
        &spending.suppliers[0].amount,
        &euros(43_660),
        "Laiterie exemple excluding VAT",
    );
    assert_amount(&spending.total, &euros(68_740), "the total of November");
}

#[test]
fn ac4_an_invoice_that_prints_no_amount_counts_the_sum_of_its_lines() {
    let supplier = a_supplier()
        .with_id(uuid(0xf_0001).into())
        .named("Laiterie exemple")
        .build();
    let line = |last: u128| {
        an_invoice_line()
            .with_id(uuid(last).into())
            .amounting_to(None)
            .linked(InvoiceLineLink::Left { by: LeftBy::Person })
            .build()
    };
    // 10 plaques at 9,60 € each, 96,00 €, then 101,28 € at 5,5 %.
    let invoice = an_invoice()
        .with_id(uuid(0xa_0001).into())
        .from_supplier(supplier.id())
        .numbered("EX-9001")
        .dated("2026-11-28")
        .with_line(line(0xb_0001))
        .with_line(line(0xb_0002))
        .recorded_by(WriteId::new(uuid(0xe_0001)))
        .build();
    let stores = InMemoryPurchasing::default()
        .holding_supplier(supplier)
        .holding_invoice(invoice, an_invoice_file());

    let excluding = Given::holding(stores.clone()).spending(None, SpendingPeriod::Month);
    let including = Given::holding(stores)
        .not_subject_to_vat()
        .spending(None, SpendingPeriod::Month);

    assert_amount(&excluding.total, &euros(19_200), "two lines excluding VAT");
    assert_amount(&including.total, &euros(20_256), "two lines including VAT");
}

// AC3: one supplier's months and what is bought there most.

fn laiterie() -> SupplierId {
    supplier_id::LAITERIE.into()
}

/// Each month as the criteria write it, the latest first, in cents.
#[track_caller]
fn assert_months(spending: &SpendingOfSupplier, expected: &[(Month, i64)], total: i64) {
    let months: Vec<Month> = spending.months.iter().map(|one| one.month).collect();
    let expected_months: Vec<Month> = expected.iter().map(|(month, _)| *month).collect();
    assert_eq!(months, expected_months);
    for (one, (month, cents)) in spending.months.iter().zip(expected) {
        assert_amount(&one.amount, &euros(*cents), &month.to_string());
    }
    assert_amount(&spending.months_total, &euros(total), "the months' total");
}

/// An article bought as the criteria write it: its name, the packs counted by their name, and
/// its amount in cents.
#[track_caller]
fn assert_bought(bought: &ArticleBought, name: &str, packs: &[(&str, i64)], cents: i64) {
    assert_eq!(bought.article.name().value(), name);
    let seen: Vec<(Option<&str>, Ratio)> = bought
        .packs
        .iter()
        .map(|one| (one.pack.name(), one.count.clone()))
        .collect();
    let expected: Vec<(Option<&str>, Ratio)> = packs
        .iter()
        .map(|(pack, count)| (Some(*pack), Ratio::from(*count)))
        .collect();
    assert_eq!(seen, expected, "the packs of {name}");
    assert_amount(&bought.amount, &euros(cents), name);
}

#[test]
fn ac3_laiterie_exemple_s_month_is_310_50_with_october_and_september_671_50_over_the_three() {
    let given = Given::the_example_data();

    let spending = given.spending_of(laiterie(), SpendingPeriod::Month);

    assert_eq!(
        spending.spending.supplier.name().value(),
        "Laiterie exemple"
    );
    assert_eq!(spending.month, november());
    assert_eq!(spending.spending.invoice_count, 2);
    assert_amount(&spending.spending.amount, &euros(31_050), "its November");
    assert_eq!(spending.spending.share, Some(Ratio::of(31_050, 56_130)));
    assert_amount(
        &spending.period_total,
        &euros(56_130),
        "the total of November",
    );
    assert_months(
        &spending,
        &[
            (november(), 31_050),
            (month(2026, 10), 18_200),
            (month(2026, 9), 17_900),
        ],
        67_150,
    );
}

#[test]
fn ac3_bought_most_in_november_the_butter_30_plaques_282_00_the_milk_24_briques_24_00_and_the_delivery_left()
 {
    let given = Given::the_example_data();

    let spending = given.spending_of(laiterie(), SpendingPeriod::Month);

    assert_eq!(spending.bought_most.len(), 2);
    assert_bought(
        &spending.bought_most[0],
        "Beurre doux 82 %",
        &[("plaque", 30)],
        28_200,
    );
    assert_bought(
        &spending.bought_most[1],
        "Lait entier",
        &[("brique", 24)],
        2_400,
    );
    let rest = spending.rest.expect("the delivery");
    assert_amount(&rest.amount, &euros(450), "the rest");
    assert_eq!(rest.article_count, 0);
    assert_eq!(rest.lines_left, ["PARTICIPATION LIVRAISON"]);
    assert_eq!(rest.lines_gone_count, 0);
    assert_amount(&rest.lines_gone_amount, &Amount::zero(), "no line gone");
}

/// The example data, its ten invoices recorded, and one more recorded invoice of the supplier on
/// a day, of one line of 96,00 € linked to an offer, 96,00 € the invoice.
fn with_one_more_invoice(supplier: SupplierId, date: &str, offer: OfferId) -> Given {
    let invoice = an_invoice()
        .with_id(uuid(0xa_f001).into())
        .from_supplier(supplier)
        .numbered("EX-9901")
        .dated(date)
        .totalling(euros(9_600), euros(528), euros(10_128))
        .with_line(
            an_invoice_line()
                .with_id(uuid(0xb_f001).into())
                .labelled("ARTICLE RETIRE EXEMPLE")
                .linked(InvoiceLineLink::Offer {
                    offer_id: offer,
                    by: LinkedBy::Person,
                })
                .build(),
        )
        .recorded_by(WriteId::new(uuid(0xe_f001)))
        .build();
    Given::holding(
        with_the_invoices_recorded(the_example_data()).holding_invoice(invoice, an_invoice_file()),
    )
}

#[test]
fn ac3_a_line_whose_offer_is_gone_since_is_counted_apart_from_the_lines_left() {
    let gone: OfferId = uuid(0xd_ffff).into();
    let given = with_one_more_invoice(laiterie(), "2026-11-20", gone);

    let spending = given.spending_of(laiterie(), SpendingPeriod::Month);

    assert_amount(&spending.spending.amount, &euros(40_650), "its November");
    let rest = spending.rest.expect("the delivery and the line gone");
    assert_amount(&rest.amount, &euros(10_050), "the rest");
    assert_eq!(rest.article_count, 0);
    assert_eq!(rest.lines_left, ["PARTICIPATION LIVRAISON"]);
    assert_eq!(rest.lines_gone_count, 1);
    assert_amount(&rest.lines_gone_amount, &euros(9_600), "the line gone");
}

#[test]
fn ac3_over_three_months_grossiste_exemple_names_three_articles_and_leaves_three_to_the_rest() {
    let given = Given::the_example_data();

    let spending = given.spending_of(supplier_id::GROSSISTE.into(), SpendingPeriod::ThreeMonths);

    assert_amount(
        &spending.spending.amount,
        &euros(27_780),
        "its three months",
    );
    assert_eq!(spending.bought_most.len(), 3);
    assert_bought(
        &spending.bought_most[0],
        "Beurre doux 82 %",
        &[("carton", 1)],
        8_900,
    );
    assert_bought(
        &spending.bought_most[1],
        "Limonade 33 cl",
        &[("pack", 2)],
        5_280,
    );
    assert_bought(
        &spending.bought_most[2],
        "Café en grains",
        &[("sachet", 2)],
        5_000,
    );
    let rest = spending.rest.expect("the eggs, the sugar and the matcha");
    assert_amount(&rest.amount, &euros(8_600), "the rest");
    assert_eq!(rest.article_count, 3);
    assert!(rest.lines_left.is_empty(), "no line left");
    assert_eq!(rest.lines_gone_count, 0);
}

#[test]
fn ac3_twelve_months_are_read_the_latest_first_a_month_without_an_invoice_at_zero() {
    let given = Given::the_example_data();

    let spending = given.spending_of(laiterie(), SpendingPeriod::TwelveMonths);

    assert_eq!(spending.months.len(), 12);
    assert_eq!(spending.months[0].month, november());
    assert_eq!(spending.months[11].month, month(2025, 12));
    assert_amount(&spending.months[3].amount, &Amount::zero(), "August");
    assert_amount(&spending.months_total, &euros(67_150), "the twelve months");
    assert_bought(
        &spending.bought_most[0],
        "Beurre doux 82 %",
        &[("plaque", 70)],
        64_300,
    );
}

#[test]
fn ac3_a_supplier_none_has_is_refused_unknown_supplier() {
    let given = Given::the_example_data();
    let unknown: SupplierId = uuid(0xf_ffff).into();

    let refusal = given
        .spending_of_or_its_refusal(unknown, None, SpendingPeriod::Month)
        .expect_err("an unknown supplier is refused");

    assert_eq!(
        refusal.outcome,
        ReadSpendingOfSupplierOutcome::UnknownSupplier
    );
    assert!(
        refusal.message.contains(&unknown.to_string()),
        "{}",
        refusal.message
    );
    let without = Given::holding(the_example_data());
    assert_eq!(
        without.spending_of_or_its_refusal(laiterie(), None, SpendingPeriod::Month),
        Ok(None),
        "a station without an invoice recorded has no spending"
    );
}

#[test]
fn ac4_at_a_venue_not_subject_to_vat_laiterie_exemple_s_month_and_its_articles_include_vat() {
    let given = Given::the_example_data().not_subject_to_vat();

    let spending = given.spending_of(laiterie(), SpendingPeriod::Month);

    assert!(!spending.excluding_vat);
    assert_amount(&spending.spending.amount, &euros(32_758), "its November");
    assert_amount(&spending.months[0].amount, &euros(32_758), "November");
    // 188,00 € and 94,00 € at 5,5 %, each line to the cent.
    assert_bought(
        &spending.bought_most[0],
        "Beurre doux 82 %",
        &[("plaque", 30)],
        29_751,
    );
    assert_amount(&spending.bought_most[1].amount, &euros(2_532), "the milk");
    let rest = spending.rest.expect("the delivery");
    assert_amount(&rest.amount, &euros(475), "the delivery at 5,5 %");
}

// AC5: the reads asked of the stores do not grow with what they hold.

fn uuid(last: u128) -> uuid::Uuid {
    uuid::Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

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

impl<T: InvoiceListing> InvoiceListing for Counted<'_, T> {
    type Error = T::Error;

    async fn find_invoice(&self, id: InvoiceId) -> Result<Option<Invoice>, T::Error> {
        self.read().find_invoice(id).await
    }

    async fn find_invoice_file(&self, id: InvoiceId) -> Result<Option<InvoiceFile>, T::Error> {
        self.read().find_invoice_file(id).await
    }

    async fn list_invoices(&self) -> Result<Vec<ListedInvoice>, T::Error> {
        self.read().list_invoices().await
    }

    async fn recorded_invoices_between(
        &self,
        from: &CalendarDay,
        to: &CalendarDay,
    ) -> Result<Vec<Invoice>, T::Error> {
        self.read().recorded_invoices_between(from, to).await
    }

    async fn invoices_to_review_holding(
        &self,
        article_id: comptoir_purchasing::ArticleId,
    ) -> Result<Vec<Invoice>, T::Error> {
        self.read().invoices_to_review_holding(article_id).await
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

/// So many suppliers, each with an article, its offer from the supplier, and an invoice recorded
/// on 17 November 2026 of one line linked to that offer, 10,00 € the invoice.
fn so_many(count: u128) -> InMemoryPurchasing {
    (0..count).fold(InMemoryPurchasing::default(), |stores, n| {
        let supplier = a_supplier()
            .with_id(uuid(0xf_0000 | n).into())
            .named(&format!("Fournisseur exemple {n}"))
            .build();
        let article = an_article()
            .with_id(uuid(0xc_0000 | n).into())
            .named(&format!("Article exemple {n}"))
            .build();
        let offer = an_offer()
            .with_id(uuid(0xd_0000 | n).into())
            .of_article(article.id())
            .from_supplier(supplier.id())
            .preferred()
            .build();
        let invoice = an_invoice()
            .with_id(uuid(0xa_0000 | n).into())
            .from_supplier(supplier.id())
            .numbered(&format!("EX-{n}"))
            .dated("2026-11-17")
            .totalling(euros(1_000), euros(55), euros(1_055))
            .with_line(
                an_invoice_line()
                    .with_id(uuid(0xb_0000 | n).into())
                    .in_the_pack(None)
                    .linked(InvoiceLineLink::Offer {
                        offer_id: offer.id(),
                        by: LinkedBy::Person,
                    })
                    .build(),
            )
            .recorded_by(WriteId::new(uuid(0xe_0000 | n)))
            .build();
        stores
            .holding_supplier(supplier)
            .holding_article(article)
            .holding_offer(offer)
            .holding_invoice(invoice, an_invoice_file())
    })
}

/// The reads the spending of the month, then that of the first supplier, ask of the stores, and
/// both spendings, so that a count is of a read that did its work.
fn reads_of_so_many(count: u128) -> ((usize, usize), Spending, SpendingOfSupplier) {
    let given = Given::holding(so_many(count));
    let reads = Cell::new(0);
    let counted = Counted {
        stores: &given.unit,
        reads: &reads,
    };
    let ports = ReadSpendingPorts {
        suppliers: &counted,
        invoices: &counted,
        venue: &given.venue,
    };
    let request = ReadSpendingRequest {
        month: None,
        period: SpendingPeriod::Month,
    };
    let spending: Result<Option<Spending>, InMemoryFailure> =
        at_once(read_spending(ports, request));
    let spending = spending.expect("the spending").expect("invoices recorded");
    let of_the_spending = reads.replace(0);
    let ports = ReadSpendingOfSupplierPorts {
        suppliers: &counted,
        invoices: &counted,
        articles: &counted,
        offers: &counted,
        venue: &given.venue,
        station_time: &given.station_time,
    };
    let request = ReadSpendingOfSupplierRequest {
        supplier_id: uuid(0xf_0000).into(),
        month: None,
        period: SpendingPeriod::Month,
    };
    let of_supplier = at_once(read_spending_of_supplier(ports, request))
        .expect("the spending of the supplier")
        .expect("a supplier of the station")
        .expect("invoices recorded");
    ((of_the_spending, reads.get()), spending, of_supplier)
}

#[test]
fn ac5_ten_then_a_hundred_suppliers_and_invoices_ask_the_same_number_of_reads() {
    let (of_ten, ten, first_of_ten) = reads_of_so_many(10);
    let (of_a_hundred, a_hundred, first_of_a_hundred) = reads_of_so_many(100);

    assert_eq!((ten.suppliers.len(), ten.invoice_count), (10, 10));
    assert_eq!(
        (a_hundred.suppliers.len(), a_hundred.invoice_count),
        (100, 100)
    );
    assert_amount(&a_hundred.total, &euros(100_000), "a hundred invoices");
    for first in [&first_of_ten, &first_of_a_hundred] {
        assert_eq!(first.bought_most.len(), 1, "its article");
        assert_amount(&first.spending.amount, &euros(1_000), "the first supplier");
    }
    assert_eq!(of_ten, of_a_hundred);
    assert_eq!(of_ten, (3, 5));
}
