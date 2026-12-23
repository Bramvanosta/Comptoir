//! The recording of an invoice reviewed (CPT-29.4), on the stores of Purchasing in memory holding
//! the example data, its ten invoices recorded with the labels they confirmed and the prices they
//! gave, through a unit composed without a source whose journal the stores read: in one
//! write, the invoice recorded as its lead, each price that differs a dated price of its offer from
//! the invoice's date whose source is the invoice, the article to create with its first offer and
//! its first price, the labels it confirms; and its refusals, nothing written. The set's today is
//! 30 November 2026 at the venue. Every name, label and figure is an example of a fictional pastry
//! shop.

mod invoices_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod recording_support;
mod support;

use std::sync::Arc;

use comptoir_example_data::{article_id, invoice_id, offer_id, supplier_id};
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{
    FixedClock, IdsInOrder, InMemoryJournal, InMemoryWriteUnit, at_once,
};
use comptoir_journal::{Actor, ChangeAction, ChangeEntry, ChangeRecorder, Source, WriteFailure};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Amount, CalendarDay, Quantity, Refusal, Unit};
use comptoir_purchasing::testing::{InMemoryPurchasing, InMemoryVenueVat, a_purchase_price, day};
use comptoir_purchasing::{
    Article, ArticlePriced, ArticleReading, ArticleType, Invoice, InvoiceAsRead, InvoiceId,
    InvoiceLineCorrection, InvoiceLineLink, InvoiceLineProposalAsRead, InvoiceState, LineLinkedTo,
    LinkInvoiceLineOutcome, LinkInvoiceLinePorts, LinkInvoiceLineRequest, LinkedBy,
    MarkInvoiceLineToCreateRequest, Offer, OfferId, OfferReading, PurchasePrice,
    PurchasePriceReading, ReadUnitPricePorts, RecordInvoiceOutcome, VariantGiven,
    link_invoice_line, mark_invoice_line_to_create, read_unit_price_of_article,
};
use invoices_support::{the_answer_for_ex_2041, with_the_invoices_recorded};
use recording_support::{Desk, MASCARPONE, Recorded};
use support::the_example_data;

/// The morning of 30 November 2026, the set's today, at the venue one hour ahead of UTC.
const NOW: &str = "2026-11-30T08:30:00Z";

fn euros(cents: i64) -> Amount {
    Amount::of_cents(cents)
}

fn plaque_of_butter() -> OfferId {
    offer_id::BEURRE_LAITERIE.into()
}

fn brique_of_milk() -> OfferId {
    offer_id::LAIT_ENTIER.into()
}

fn today() -> CalendarDay {
    day("2026-11-30")
}

/// The stores in memory, the unit whose journal they read, what gives the identifiers, the time
/// at the venue of the set and the venue, subject to VAT.
struct Given {
    unit: InMemoryWriteUnit<InMemoryPurchasing>,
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

    fn desk(&self) -> Desk<'_> {
        Desk {
            unit: &self.unit,
            ids: self.ids.as_ref(),
            station_time: &self.station_time,
            venue: &self.venue,
        }
    }

    /// The invoice recorded, or the panic of a refusal.
    fn recorded(&self, id: InvoiceId) -> Invoice {
        self.desk()
            .record(id)
            .unwrap_or_else(|e| panic!("the unit: {e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }

    /// The entries of the journal, in the order of their recording.
    fn entries(&self) -> Vec<ChangeEntry> {
        self.unit
            .recorded()
            .into_iter()
            .map(|recorded| recorded.entry)
            .collect()
    }

    fn prices_of(&self, offer: OfferId) -> Vec<PurchasePrice> {
        at_once(self.unit.purchase_prices_of_offer(offer)).expect("the prices")
    }

    fn the_article_named(&self, name: &str) -> Option<Article> {
        let articles = at_once(self.unit.list_articles()).expect("the articles");
        articles
            .into_iter()
            .find(|article| article.name().value() == name)
    }

    fn offers_of(&self, article: comptoir_purchasing::ArticleId) -> Vec<Offer> {
        let offers = at_once(self.unit.offers_of_article(article, &today())).expect("the offers");
        offers.into_iter().map(|one| one.offer).collect()
    }

    fn unit_price_of(&self, article: comptoir_purchasing::ArticleId) -> ArticlePriced {
        let ports = ReadUnitPricePorts {
            articles: &self.unit,
            offers: &self.unit,
            station_time: &self.station_time,
        };
        at_once(read_unit_price_of_article(ports, article))
            .unwrap_or_else(|e| panic!("the read: {e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
            .unwrap_or_else(|reason| panic!("no unit price: {reason:?}"))
    }

    /// Records the invoice and says that it was refused so, nothing written: neither the stores
    /// but for the invoices kept outside the journal, nor the journal.
    fn refused_with_nothing_written(&self, id: InvoiceId) -> RecordInvoiceOutcome {
        let (stores, entries) = (self.unit.stores(), self.entries());
        let recorded: Recorded = self.desk().record(id);
        let refusal = recorded
            .unwrap_or_else(|e| panic!("the unit: {e}"))
            .expect_err("a refusal");
        assert_eq!(self.unit.stores(), stores, "nothing is written");
        assert_eq!(self.entries(), entries, "nothing is journaled");
        refusal.outcome
    }
}

fn mascarpone_label() -> &'static str {
    "MASCARPONE 500G"
}

// AC1: EX-2041 recorded in one write.

#[test]
fn ac1_ex_2041_is_recorded_in_one_write_its_lead_the_invoice_every_entry_from_an_invoice() {
    let given = Given::the_example_data();
    let invoice = given.desk().ex_2041_to_record();
    let before = given.entries().len();

    let recorded = given.recorded(invoice.id());

    let InvoiceState::Recorded { write, at } = recorded.state() else {
        panic!("recorded: {:?}", recorded.state());
    };
    assert_eq!(at, &time(NOW));
    let written = given.entries().split_off(before);
    assert!(
        written.iter().all(|entry| entry.write() == Some(*write)),
        "one write"
    );
    assert!(
        written
            .iter()
            .all(|entry| entry.source() == Some(Source::Invoice)),
        "every entry carries the source invoice"
    );
    let lead = written
        .iter()
        .find(|entry| entry.id() == write.uuid())
        .expect("the lead of the write");
    assert_eq!(
        (lead.object_kind(), lead.object_id(), lead.action()),
        (
            "invoice",
            invoice.id().to_string().as_str(),
            ChangeAction::Changed
        )
    );
    let told: Vec<(&str, ChangeAction)> = written
        .iter()
        .map(|entry| (entry.object_kind(), entry.action()))
        .collect();
    assert_eq!(
        told,
        [
            ("purchase-price", ChangeAction::Created),
            ("article", ChangeAction::Created),
            ("offer", ChangeAction::Created),
            ("purchase-price", ChangeAction::Created),
            ("invoice-label", ChangeAction::Created),
            ("invoice", ChangeAction::Changed),
        ],
        "the butter's price, the mascarpone with its pot and its price, its label, the invoice"
    );
}

#[test]
fn ac1_the_butter_is_9_60_euros_from_28_november_its_source_ex_2041_its_plaque_still_preferred() {
    let given = Given::the_example_data();
    let invoice = given.desk().ex_2041_to_record();

    given.recorded(invoice.id());

    let prices = given.prices_of(plaque_of_butter());
    let of_the_day = prices
        .iter()
        .find(|price| price.date() == &day("2026-11-28"))
        .expect("the butter's price of 28 November 2026");
    assert_eq!(of_the_day.amount(), &euros(960));
    assert_eq!(of_the_day.invoice_id(), Some(invoice.id()));
    let butter = article_id::BEURRE.into();
    let preferred: Vec<OfferId> = given
        .offers_of(butter)
        .iter()
        .filter(|offer| offer.is_preferred())
        .map(Offer::id)
        .collect();
    assert_eq!(preferred, [plaque_of_butter()]);
    let unit_price = given.unit_price_of(butter);
    assert_eq!(unit_price.amount, euros(960));
    assert_eq!(unit_price.per, Quantity::of(1, Unit::Kilogram));
}

#[test]
fn ac1_the_mascarpone_is_created_with_its_pot_of_500_g_at_laiterie_exemple_preferred_at_3_40_euros()
{
    let given = Given::the_example_data();
    let invoice = given.desk().ex_2041_to_record();

    let recorded = given.recorded(invoice.id());

    let mascarpone = given
        .the_article_named(MASCARPONE)
        .expect("the mascarpone created");
    let offers = given.offers_of(mascarpone.id());
    let [pot] = offers.as_slice() else {
        panic!("one offer: {offers:?}");
    };
    assert_eq!(pot.supplier_id(), supplier_id::LAITERIE.into());
    assert_eq!(pot.pack().size(), &Quantity::of(500, Unit::Gram));
    assert!(pot.is_preferred(), "the first offer of an article created");
    let prices = given.prices_of(pot.id());
    let [price] = prices.as_slice() else {
        panic!("one price: {prices:?}");
    };
    assert_eq!(
        (price.date(), price.amount(), price.invoice_id()),
        (&day("2026-11-28"), &euros(340), Some(invoice.id()))
    );
    assert_eq!(
        recorded.lines()[2].link(),
        &InvoiceLineLink::Offer {
            offer_id: pot.id(),
            by: LinkedBy::Person,
        },
        "the line is linked to the offer it created"
    );
    let label = given
        .unit
        .stores()
        .labels_confirmed()
        .iter()
        .find(|label| label.label == mascarpone_label())
        .cloned()
        .expect("the label of the mascarpone");
    assert_eq!(label.link, comptoir_purchasing::LabelLink::Offer(pot.id()));
}

#[test]
fn ac1_the_milk_writes_no_price_and_reads_as_unchanged_since_17_november_and_the_delivery_writes_nothing()
 {
    let given = Given::the_example_data();
    let invoice = given.desk().ex_2041_to_record();
    let milk_before = given.prices_of(brique_of_milk());

    let recorded = given.recorded(invoice.id());

    assert_eq!(given.prices_of(brique_of_milk()), milk_before);
    assert_eq!(
        recorded.lines()[1].link(),
        invoice.lines()[1].link(),
        "the milk keeps its link"
    );
    assert_eq!(recorded.lines()[3].link(), invoice.lines()[3].link());
    let milk = comptoir_purchasing::current_price_among(&milk_before, &day("2026-11-28"))
        .expect("the milk's price");
    assert_eq!(milk.date(), &day("2026-11-17"));
    assert_eq!(milk.amount(), &euros(100));
}

// AC2: the refusals, nothing written.

#[test]
fn ac2_the_mascarpone_still_to_link_is_refused_lines_to_link_with_1_line() {
    let given = Given::the_example_data();
    let invoice = given.desk().read_as(the_answer_for_ex_2041());

    let refused = given.refused_with_nothing_written(invoice.id());

    assert_eq!(
        refused,
        RecordInvoiceOutcome::LinesToLink {
            lines: vec![invoice.lines()[2].id()]
        }
    );
}

#[test]
fn ac2_the_butter_without_its_unit_price_is_refused_line_price_missing_on_its_line() {
    let given = Given::the_example_data();
    let invoice = given.desk().ex_2041_to_record();
    let butter = invoice.lines()[0].id();
    let correction = InvoiceLineCorrection {
        unit_price: Some(String::new()),
        ..InvoiceLineCorrection::default()
    };
    given.desk().correct_line(&invoice, butter, correction);

    let refused = given.refused_with_nothing_written(invoice.id());

    assert_eq!(
        refused,
        RecordInvoiceOutcome::LinePriceMissing { line: butter }
    );
}

#[test]
fn ac2_a_second_line_of_the_butter_is_refused_offer_given_twice_naming_both_lines() {
    let given = Given::the_example_data();
    let mut answer = the_answer_for_ex_2041();
    let second = answer.lines[0].clone();
    answer.lines.push(second);
    let invoice = given.desk().to_record_as(answer);

    let refused = given.refused_with_nothing_written(invoice.id());

    assert_eq!(
        refused,
        RecordInvoiceOutcome::OfferGivenTwice {
            lines: vec![invoice.lines()[0].id(), invoice.lines()[4].id()]
        }
    );
}

#[test]
fn ac2_ex_2041_read_again_once_recorded_is_refused_invoice_already_recorded_naming_30_november() {
    let given = Given::the_example_data();
    let first = given.desk().ex_2041_to_record();
    given.recorded(first.id());
    // Read again, its mascarpone is linked to the pot by the label the recording confirmed.
    let again = given.desk().read_as(the_answer_for_ex_2041());

    let refused = given.refused_with_nothing_written(again.id());

    assert_eq!(
        refused,
        RecordInvoiceOutcome::InvoiceAlreadyRecorded {
            invoice: first.id(),
            on: day("2026-11-30"),
        }
    );
}

#[test]
fn ac2_ex_2041_dated_1_december_a_day_after_today_is_refused_invalid_date() {
    let given = Given::the_example_data();
    let answer = InvoiceAsRead {
        date: Some("01/12/2026".to_string()),
        ..the_answer_for_ex_2041()
    };
    let invoice = given.desk().to_record_as(answer);
    assert_eq!(invoice.date(), Some(&day("2026-12-01")));

    let refused = given.refused_with_nothing_written(invoice.id());

    assert_eq!(refused, RecordInvoiceOutcome::InvalidDate);
}

#[test]
fn an_invoice_without_a_supplier_is_refused_supplier_missing() {
    let given = Given::the_example_data();
    let answer = InvoiceAsRead {
        supplier_written: None,
        supplier_proposed: None,
        ..the_answer_for_ex_2041()
    };
    let invoice = given.desk().read_as(answer);

    let refused = given.refused_with_nothing_written(invoice.id());

    assert_eq!(refused, RecordInvoiceOutcome::SupplierMissing);
}

#[test]
fn an_invoice_without_a_date_is_refused_invalid_date() {
    let given = Given::the_example_data();
    let answer = InvoiceAsRead {
        date: None,
        ..the_answer_for_ex_2041()
    };
    let invoice = given.desk().to_record_as(answer);

    let refused = given.refused_with_nothing_written(invoice.id());

    assert_eq!(refused, RecordInvoiceOutcome::InvalidDate);
}

#[test]
fn at_a_venue_not_subject_to_vat_a_line_without_its_rate_is_refused_vat_rate_missing() {
    let given = Given {
        venue: InMemoryVenueVat::not_subject_to_vat(),
        ..Given::the_example_data()
    };
    let invoice = given.desk().ex_2041_to_record();
    let milk = invoice.lines()[1].id();
    let correction = InvoiceLineCorrection {
        vat_rate: Some(String::new()),
        ..InvoiceLineCorrection::default()
    };
    given.desk().correct_line(&invoice, milk, correction);

    let refused = given.refused_with_nothing_written(invoice.id());

    assert_eq!(refused, RecordInvoiceOutcome::VatRateMissing { line: milk });
}

#[test]
fn an_invoice_recorded_is_refused_invoice_recorded() {
    let given = Given::the_example_data();
    let invoice = given.desk().ex_2041_to_record();
    given.recorded(invoice.id());

    let refused = given.refused_with_nothing_written(invoice.id());

    assert_eq!(refused, RecordInvoiceOutcome::InvoiceRecorded);
}

// AC3: the price of the invoice's day.

#[test]
fn ac3_the_butter_at_9_20_euros_on_2_october_is_refused_date_priced_by_an_invoice_naming_ex_2012() {
    let given = Given::the_example_data();
    let mut answer = InvoiceAsRead {
        date: Some("02/10/2026".to_string()),
        ..the_answer_for_ex_2041()
    };
    answer.lines[0].unit_price = Some("9,20".to_string());
    answer.lines[0].amount = Some("92,00".to_string());
    let invoice = given.desk().to_record_as(answer);
    let ex_2012: InvoiceId = invoice_id(2).into();

    let recorded = given.desk().record(invoice.id());
    let refusal = recorded
        .unwrap_or_else(|e| panic!("the unit: {e}"))
        .expect_err("a refusal");

    assert_eq!(
        refusal.outcome,
        RecordInvoiceOutcome::DatePricedByAnInvoice {
            line: invoice.lines()[0].id(),
            invoice: ex_2012,
        }
    );
    assert!(refusal.message.contains("EX-2012"), "{}", refusal.message);
    given.refused_with_nothing_written(invoice.id());
}

fn the_milk_typed_by_hand_on_28_november_at(cents: i64) -> PurchasePrice {
    a_purchase_price()
        .with_id(uuid::Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0491).into())
        .of_offer(brique_of_milk())
        .dated("2026-11-28")
        .of(euros(cents))
        .build()
}

#[test]
fn ac3_the_milk_typed_by_hand_at_1_10_euros_on_28_november_is_corrected_to_1_00_euros_its_source_ex_2041()
 {
    let typed = the_milk_typed_by_hand_on_28_november_at(110);
    let given = Given::holding(
        with_the_invoices_recorded(the_example_data()).holding_purchase_price(typed.clone()),
    );
    let invoice = given.desk().ex_2041_to_record();
    let before = given.entries().len();

    let recorded = given.recorded(invoice.id());

    let corrected = given
        .prices_of(brique_of_milk())
        .into_iter()
        .find(|price| price.id() == typed.id())
        .expect("the milk's price of 28 November 2026");
    assert_eq!(corrected.amount(), &euros(100));
    assert_eq!(corrected.invoice_id(), Some(invoice.id()));
    let InvoiceState::Recorded { write, .. } = recorded.state() else {
        panic!("recorded");
    };
    let written = given.entries().split_off(before);
    let correction = written
        .iter()
        .find(|entry| entry.object_id() == typed.id().to_string())
        .expect("the correction in the write");
    assert_eq!(correction.action(), ChangeAction::Changed);
    assert_eq!(correction.write(), Some(*write));
    let fields: Vec<&str> = correction.fields().iter().map(|f| f.name()).collect();
    assert_eq!(fields, ["amount", "invoiceId"]);
}

#[test]
fn ac3_the_milk_typed_by_hand_at_1_00_euros_writes_nothing() {
    let typed = the_milk_typed_by_hand_on_28_november_at(100);
    let given = Given::holding(
        with_the_invoices_recorded(the_example_data()).holding_purchase_price(typed.clone()),
    );
    let invoice = given.desk().ex_2041_to_record();
    let before = given.entries().len();

    given.recorded(invoice.id());

    assert!(
        given.prices_of(brique_of_milk()).contains(&typed),
        "the price typed by hand, as it was"
    );
    let written = given.entries().split_off(before);
    assert!(
        written
            .iter()
            .all(|entry| entry.object_id() != typed.id().to_string()),
        "nothing about the milk's price"
    );
}

// AC5: a fault keeps nothing; the label confirmed links the next invoice.

#[test]
fn ac5_a_fault_met_after_the_prices_are_written_keeps_nothing_of_the_recording() {
    let given =
        Given::holding(with_the_invoices_recorded(the_example_data()).failing_to_keep_labels());
    let invoice = given.desk().ex_2041_to_record();
    let (stores, entries) = (given.unit.stores(), given.entries());

    let recorded = given.desk().record(invoice.id());

    assert!(
        matches!(recorded, Err(WriteFailure::Failed(_))),
        "the fault: {recorded:?}"
    );
    assert_eq!(given.unit.stores(), stores, "nothing is kept");
    assert_eq!(given.entries(), entries, "nothing is journaled");
    assert!(given.the_article_named(MASCARPONE).is_none());
}

#[test]
fn ac5_once_ex_2041_is_recorded_mascarpone_500g_on_another_invoice_of_laiterie_is_linked_to_the_pot_by_its_label()
 {
    let given = Given::the_example_data();
    let invoice = given.desk().ex_2041_to_record();
    let recorded = given.recorded(invoice.id());
    let InvoiceLineLink::Offer { offer_id: pot, .. } = recorded.lines()[2].link() else {
        panic!("the mascarpone linked to its pot");
    };
    let answer = InvoiceAsRead {
        number: Some("EX-2049".to_string()),
        date: Some("29/11/2026".to_string()),
        ..the_answer_for_ex_2041()
    };

    let next = given.desk().read_as(answer);

    assert_eq!(
        next.lines()[2].link(),
        &InvoiceLineLink::Offer {
            offer_id: *pot,
            by: LinkedBy::Label,
        }
    );
}

// After the review of PR #180.

#[test]
fn a_line_still_to_link_is_refused_lines_to_link_before_an_earlier_line_without_its_price() {
    let given = Given::the_example_data();
    // The mascarpone still to link, after a butter whose unit price is emptied.
    let invoice = given.desk().read_as(the_answer_for_ex_2041());
    let correction = InvoiceLineCorrection {
        unit_price: Some(String::new()),
        ..InvoiceLineCorrection::default()
    };
    given
        .desk()
        .correct_line(&invoice, invoice.lines()[0].id(), correction);

    let refused = given.refused_with_nothing_written(invoice.id());

    assert_eq!(
        refused,
        RecordInvoiceOutcome::LinesToLink {
            lines: vec![invoice.lines()[2].id()]
        }
    );
}

/// An invoice of Grossiste exemple, of the number and the day given, whose one line of whole milk
/// in bricks of 1 l, at the unit price given, is linked by the person to the article Lait entier,
/// which has no offer of Grossiste exemple when it is linked.
fn milk_of_grossiste_exemple(given: &Given, number: &str, date: &str, unit_price: &str) -> Invoice {
    let mut answer = InvoiceAsRead {
        supplier_written: Some("GROSSISTE EXEMPLE".to_string()),
        supplier_proposed: Some("Grossiste exemple".to_string()),
        number: Some(number.to_string()),
        date: Some(date.to_string()),
        amount_excluding_vat: None,
        vat: None,
        amount_including_vat: None,
        ..the_answer_for_ex_2041()
    };
    let mut milk = answer.lines[1].clone();
    milk.label = "LAIT ENTIER UHT 1L".to_string();
    milk.unit_price = Some(unit_price.to_string());
    milk.amount = None;
    answer.lines = vec![milk];
    let invoice = given.desk().read_as(answer);
    let line = invoice.lines()[0].id();
    given
        .desk()
        .link_to_article(&invoice, line, article_id::LAIT_ENTIER.into())
}

#[test]
fn a_line_linked_to_an_article_that_gained_an_offer_of_the_supplier_since_prices_that_offer() {
    let given = Given::the_example_data();
    let first = milk_of_grossiste_exemple(&given, "GR-9001", "27/11/2026", "0,95");
    let second = milk_of_grossiste_exemple(&given, "GR-9002", "28/11/2026", "0,97");
    let milk = article_id::LAIT_ENTIER.into();
    let grossiste: comptoir_purchasing::SupplierId = supplier_id::GROSSISTE.into();
    let of_grossiste = |given: &Given| -> Vec<Offer> {
        let offers = given.offers_of(milk).into_iter();
        offers
            .filter(|offer| offer.supplier_id() == grossiste)
            .collect()
    };
    given.recorded(first.id());
    let [gained] = of_grossiste(&given).try_into().expect("the offer gained");

    let recorded = given.recorded(second.id());

    assert_eq!(
        of_grossiste(&given),
        std::slice::from_ref(&gained),
        "no second offer of Grossiste exemple"
    );
    assert_eq!(
        recorded.lines()[0].link(),
        &InvoiceLineLink::Offer {
            offer_id: gained.id(),
            by: LinkedBy::Person,
        }
    );
    let mut prices: Vec<(CalendarDay, Amount)> = given
        .prices_of(gained.id())
        .iter()
        .map(|price| (*price.date(), price.amount().clone()))
        .collect();
    prices.sort_by_key(|(date, _)| date.to_string());
    assert_eq!(
        prices,
        [
            (day("2026-11-27"), euros(95)),
            (day("2026-11-28"), euros(97))
        ]
    );
}

// After the review of PR #182.

/// A line read without a label keeps an empty one: the person leaves it, and its recording
/// confirms no label for it, so that no later line without a label is matched by it.
#[test]
fn a_line_without_a_label_is_left_by_the_person_and_its_recording_confirms_no_label() {
    let given = Given::the_example_data();
    let mut answer = the_answer_for_ex_2041();
    answer.lines[3].label = "   ".to_string();
    let read = given.desk().to_record_as(answer);
    let blank = &read.lines()[3];
    assert_eq!(blank.label(), "");
    assert_eq!(blank.link(), &InvoiceLineLink::ToLink);
    let left = given.desk().leave(&read, blank.id());
    let before = given.entries().len();

    given.recorded(left.id());

    let labels: Vec<ChangeAction> = given.entries()[before..]
        .iter()
        .filter(|entry| entry.object_kind() == "invoice-label")
        .map(ChangeEntry::action)
        .collect();
    assert_eq!(
        labels,
        [ChangeAction::Created],
        "the mascarpone's label alone"
    );
}

// CPT-2 of the acceptance of 0.3.0-rc.1: a second line of the article another line creates.

/// EX-2041 read with a second line of mascarpone, a pot of 1 kg (example), after the four of the
/// set.
fn ex_2041_with_a_second_mascarpone(given: &Given) -> Invoice {
    let mut answer = the_answer_for_ex_2041();
    let mut second = answer.lines[2].clone();
    second.label = "MASCARPONE 1KG".to_string();
    second.pack_name = Some("pot".to_string());
    second.unit_price = Some("6,20".to_string());
    second.quantity = Some("1".to_string());
    second.amount = Some("6,20".to_string());
    answer.lines.push(second);
    given.desk().read_as(answer)
}

/// The line marked to create the mascarpone as given.
fn mark_mascarpone(
    given: &Given,
    invoice: &Invoice,
    line: usize,
    article_type: ArticleType,
    pack_size: Quantity,
    note: Option<&str>,
) -> Result<Invoice, Refusal<LinkInvoiceLineOutcome>> {
    let ports = LinkInvoiceLinePorts {
        writes: &given.unit,
    };
    let request = MarkInvoiceLineToCreateRequest {
        invoice_id: invoice.id(),
        line_id: invoice.lines()[line].id(),
        name: MASCARPONE.to_string(),
        article_type,
        unit: Unit::Gram,
        pack_size,
        pack_name: None,
        note: note.map(str::to_string),
        variant: None,
        brand: None,
        range: None,
        label: None,
        actor: Actor::Person,
    };
    at_once(mark_invoice_line_to_create(ports, request)).unwrap_or_else(|e| panic!("the unit: {e}"))
}

#[test]
fn cpt_2_two_lines_that_create_one_article_record_it_once_with_an_offer_each_the_note_kept() {
    let given = Given::the_example_data();
    let invoice = ex_2041_with_a_second_mascarpone(&given);
    let pot = Quantity::of(500, Unit::Gram);
    let kilo = Quantity::of(1, Unit::Kilogram);
    mark_mascarpone(
        &given,
        &invoice,
        2,
        ArticleType::Ingredient,
        pot.clone(),
        None,
    )
    .expect("the first line creates the mascarpone");
    let marked = mark_mascarpone(
        &given,
        &invoice,
        4,
        ArticleType::Ingredient,
        kilo.clone(),
        Some("R\u{E9}f. EX-500"),
    )
    .expect("the second line creates it in another pack");

    let recorded = given.recorded(marked.id());

    let articles = at_once(given.unit.list_articles()).expect("the articles");
    let created: Vec<_> = articles
        .iter()
        .filter(|article| article.name().value() == MASCARPONE)
        .collect();
    let [mascarpone] = created.as_slice() else {
        panic!("one article created: {created:?}");
    };
    let offers = given.offers_of(mascarpone.id());
    let sizes: Vec<_> = offers
        .iter()
        .map(|offer| offer.pack().size().clone())
        .collect();
    assert_eq!(sizes.len(), 2, "an offer for each line: {offers:?}");
    assert!(sizes.contains(&pot) && sizes.contains(&kilo), "{sizes:?}");
    let of_the_kilo = offers
        .iter()
        .find(|offer| offer.pack().size() == &kilo)
        .expect("the offer of the kilo");
    assert_eq!(
        of_the_kilo.details().note.as_deref(),
        Some("R\u{E9}f. EX-500")
    );
    assert!(
        offers.iter().all(|offer| offer.variant_id().is_none()),
        "a second offer, never a variant"
    );
    for line in [2, 4] {
        assert!(
            matches!(
                recorded.lines()[line].link(),
                InvoiceLineLink::Offer { offer_id, .. }
                    if offers.iter().any(|offer| offer.id() == *offer_id)
            ),
            "the line {line} is linked to an offer of the mascarpone"
        );
    }
}

#[test]
fn cpt_2_a_second_line_of_the_same_pack_or_of_another_type_is_refused_name_already_used() {
    let given = Given::the_example_data();
    let invoice = ex_2041_with_a_second_mascarpone(&given);
    let pot = Quantity::of(500, Unit::Gram);
    mark_mascarpone(
        &given,
        &invoice,
        2,
        ArticleType::Ingredient,
        pot.clone(),
        None,
    )
    .expect("the first line creates the mascarpone");

    let same_pack = mark_mascarpone(&given, &invoice, 4, ArticleType::Ingredient, pot, None)
        .expect_err("the same pack twice");
    let another_type = mark_mascarpone(
        &given,
        &invoice,
        4,
        ArticleType::ResoldAsItIs,
        Quantity::of(1, Unit::Kilogram),
        None,
    )
    .expect_err("another type");

    assert_eq!(same_pack.outcome, LinkInvoiceLineOutcome::NameAlreadyUsed);
    assert!(
        same_pack.message.contains("in this pack"),
        "{}",
        same_pack.message
    );
    assert_eq!(
        another_type.outcome,
        LinkInvoiceLineOutcome::NameAlreadyUsed
    );
    assert!(
        another_type.message.contains("another type or unit"),
        "{}",
        another_type.message
    );
}

#[test]
fn cpt_2_a_note_of_two_lines_is_refused_invalid_note() {
    let given = Given::the_example_data();
    let invoice = ex_2041_with_a_second_mascarpone(&given);

    let refused = mark_mascarpone(
        &given,
        &invoice,
        2,
        ArticleType::Ingredient,
        Quantity::of(500, Unit::Gram),
        Some("R\u{E9}f.\nEX-500"),
    )
    .expect_err("a note of two lines");

    assert_eq!(refused.outcome, LinkInvoiceLineOutcome::InvalidNote);
}

// CPT-20 of the acceptance of 0.3.0-rc.2 (decisions.md, "The reading fills the article, its
// variant and the offer"): a line links to the variant its offer goes into, and the recording
// creates it and fills the details of the offer.

/// An invoice of Grossiste exemple whose one line of semi-skimmed milk in bricks of 1 l is read
/// as given.
fn semi_skimmed_milk_of_grossiste_exemple(
    given: &Given,
    proposal: Option<InvoiceLineProposalAsRead>,
) -> Invoice {
    let mut answer = InvoiceAsRead {
        supplier_written: Some("GROSSISTE EXEMPLE".to_string()),
        supplier_proposed: Some("Grossiste exemple".to_string()),
        number: Some("GR-9001".to_string()),
        date: Some("27/11/2026".to_string()),
        amount_excluding_vat: None,
        vat: None,
        amount_including_vat: None,
        ..the_answer_for_ex_2041()
    };
    let mut milk = answer.lines[1].clone();
    milk.label = "LAIT DEMI-ECREME UHT 1L REF LD-1".to_string();
    milk.unit_price = Some("0,95".to_string());
    milk.amount = None;
    milk.proposal = proposal;
    answer.lines = vec![milk];
    given.desk().read_as(answer)
}

/// The line of semi-skimmed milk linked to Lait entier, which has no variant and offers of
/// Laiterie exemple, with the variant given.
fn milk_linked_with(
    given: &Given,
    variant: Option<VariantGiven>,
) -> Result<Invoice, Refusal<LinkInvoiceLineOutcome>> {
    let invoice = semi_skimmed_milk_of_grossiste_exemple(given, None);
    let ports = LinkInvoiceLinePorts {
        writes: &given.unit,
    };
    let request = LinkInvoiceLineRequest {
        invoice_id: invoice.id(),
        line_id: invoice.lines()[0].id(),
        to: LineLinkedTo::Article {
            article_id: article_id::LAIT_ENTIER.into(),
            pack_size: None,
            variant,
        },
        actor: Actor::Person,
    };
    at_once(link_invoice_line(ports, request)).unwrap_or_else(|e| panic!("the unit: {e}"))
}

/// The variants of an article, by their names, sorted.
fn variant_names(given: &Given, article: comptoir_purchasing::ArticleId) -> Vec<String> {
    let mut names: Vec<String> = at_once(given.unit.variants_of_article(article))
        .expect("the variants")
        .iter()
        .map(|variant| variant.name().value().to_string())
        .collect();
    names.sort();
    names
}

const SEMI_SKIMMED: &str = "Demi-\u{E9}cr\u{E9}m\u{E9}";

#[test]
fn cpt_20_a_new_variant_for_an_article_with_offers_and_no_variant_is_refused_variant_required() {
    let given = Given::the_example_data();

    let refused = milk_linked_with(&given, Some(VariantGiven::New(SEMI_SKIMMED.to_string())))
        .expect_err("its offers name no variant");

    assert_eq!(refused.outcome, LinkInvoiceLineOutcome::VariantRequired);
}

#[test]
fn cpt_20_the_first_variants_put_the_offers_of_the_article_in_one_and_the_line_in_the_other() {
    let given = Given::the_example_data();
    let milk: comptoir_purchasing::ArticleId = article_id::LAIT_ENTIER.into();
    let before: Vec<OfferId> = given.offers_of(milk).iter().map(Offer::id).collect();
    let linked = milk_linked_with(
        &given,
        Some(VariantGiven::FirstVariants {
            of_its_offers: "Entier".to_string(),
            of_the_line: SEMI_SKIMMED.to_string(),
        }),
    )
    .expect("the line linked to the first variants");

    given.recorded(linked.id());

    assert_eq!(variant_names(&given, milk), [SEMI_SKIMMED, "Entier"]);
    let variants = at_once(given.unit.variants_of_article(milk)).expect("the variants");
    let id_of = |name: &str| {
        variants
            .iter()
            .find(|variant| variant.name().value() == name)
            .map(|variant| variant.id())
    };
    let offers = given.offers_of(milk);
    for offer in &offers {
        let expected = if before.contains(&offer.id()) {
            id_of("Entier")
        } else {
            id_of(SEMI_SKIMMED)
        };
        assert_eq!(offer.variant_id(), expected, "{offer:?}");
    }
    let gained = offers
        .iter()
        .find(|offer| !before.contains(&offer.id()))
        .expect("the offer of Grossiste exemple");
    assert!(gained.is_preferred_in_variant(), "the one of its variant");
}

#[test]
fn cpt_20_keeping_the_article_without_variants_adds_an_offer_the_variant_read_in_its_range() {
    let given = Given::the_example_data();
    let milk: comptoir_purchasing::ArticleId = article_id::LAIT_ENTIER.into();
    let invoice = semi_skimmed_milk_of_grossiste_exemple(
        &given,
        Some(InvoiceLineProposalAsRead {
            kind: Some("article".to_string()),
            name: Some("Lait entier".to_string()),
            variant: Some(SEMI_SKIMMED.to_string()),
            brand: Some("Marque exemple".to_string()),
            reference: Some("LD-1".to_string()),
            ..InvoiceLineProposalAsRead::default()
        }),
    );
    let linked = given
        .desk()
        .link_to_article(&invoice, invoice.lines()[0].id(), milk);

    given.recorded(linked.id());

    assert!(variant_names(&given, milk).is_empty(), "no variant");
    let grossiste: comptoir_purchasing::SupplierId = supplier_id::GROSSISTE.into();
    let gained = given
        .offers_of(milk)
        .into_iter()
        .find(|offer| offer.supplier_id() == grossiste)
        .expect("the offer of Grossiste exemple");
    assert_eq!(gained.details().brand.as_deref(), Some("Marque exemple"));
    assert_eq!(gained.details().range.as_deref(), Some(SEMI_SKIMMED));
    assert_eq!(gained.details().note.as_deref(), Some("R\u{E9}f. LD-1"));
}

/// The line given marked to create "Boîte gâteau carrée" in the variant given, a packaging counted
/// in pieces in packs of 50, its brand given.
fn mark_box(
    given: &Given,
    invoice: &Invoice,
    line: usize,
    variant: &str,
) -> Result<Invoice, Refusal<LinkInvoiceLineOutcome>> {
    let ports = LinkInvoiceLinePorts {
        writes: &given.unit,
    };
    let request = MarkInvoiceLineToCreateRequest {
        invoice_id: invoice.id(),
        line_id: invoice.lines()[line].id(),
        name: "Bo\u{EE}te g\u{E2}teau carr\u{E9}e".to_string(),
        article_type: ArticleType::Packaging,
        unit: Unit::Piece,
        pack_size: Quantity::of(50, Unit::Piece),
        pack_name: Some("paquet".to_string()),
        note: Some(format!("Blanche, r\u{E9}f. {variant}")),
        variant: Some(variant.to_string()),
        brand: Some("Marque exemple".to_string()),
        range: None,
        label: None,
        actor: Actor::Person,
    };
    at_once(mark_invoice_line_to_create(ports, request)).unwrap_or_else(|e| panic!("the unit: {e}"))
}

#[test]
fn cpt_20_two_lines_that_create_one_article_in_two_variants_record_a_variant_and_an_offer_each() {
    let given = Given::the_example_data();
    let invoice = ex_2041_with_a_second_mascarpone(&given);
    mark_box(&given, &invoice, 2, "18 x 8 cm").expect("the first line creates the box");
    let marked = mark_box(&given, &invoice, 4, "20 x 8 cm")
        .expect("the second line, the same pack in another variant");

    given.recorded(marked.id());

    let created = given
        .the_article_named("Bo\u{EE}te g\u{E2}teau carr\u{E9}e")
        .expect("the box created once");
    assert_eq!(
        variant_names(&given, created.id()),
        ["18 x 8 cm", "20 x 8 cm"]
    );
    let offers = given.offers_of(created.id());
    assert_eq!(offers.len(), 2, "{offers:?}");
    let variants = at_once(given.unit.variants_of_article(created.id())).expect("the variants");
    for offer in &offers {
        let variant = variants
            .iter()
            .find(|variant| Some(variant.id()) == offer.variant_id())
            .expect("an offer in a variant");
        assert_eq!(
            offer.details().note.as_deref(),
            Some(format!("Blanche, r\u{E9}f. {}", variant.name().value()).as_str())
        );
        assert_eq!(offer.details().brand.as_deref(), Some("Marque exemple"));
        assert!(offer.is_preferred_in_variant(), "the one of its variant");
    }
}

#[test]
fn cpt_20_a_second_line_of_the_same_variant_and_pack_is_refused_name_already_used() {
    let given = Given::the_example_data();
    let invoice = ex_2041_with_a_second_mascarpone(&given);
    mark_box(&given, &invoice, 2, "18 x 8 cm").expect("the first line creates the box");

    let refused = mark_box(&given, &invoice, 4, "18 X 8 CM").expect_err("the same variant");

    assert_eq!(refused.outcome, LinkInvoiceLineOutcome::NameAlreadyUsed);
}

// CPT-6 (decided by Bram on 2026-12-23): an invoice still to review whose line gains an offer of
// an article dosed again since the line was linked.

/// Lait entier dosed again by the person, in the dose asked, its brique of 1 l given the value
/// typed in the new unit when it would stop converting.
fn milk_dosed_again(given: &Given, asked: comptoir_purchasing::DoseAsked) {
    use comptoir_purchasing::testing::{InMemoryArticleSales, InMemoryDoseFollowers};
    use comptoir_purchasing::{
        ChangeArticleDosePorts, ChangeArticleDoseRequest, change_article_dose,
    };
    let ports = ChangeArticleDosePorts {
        writes: &given.unit,
        follows: &InMemoryDoseFollowers,
        sales: &InMemoryArticleSales::default(),
    };
    let request = ChangeArticleDoseRequest {
        article_id: article_id::LAIT_ENTIER.into(),
        asked,
        actor: Actor::Person,
    };
    at_once(change_article_dose(ports, request))
        .unwrap_or_else(|e| panic!("the change: {e}"))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
}

fn dosed_in(unit: Unit) -> comptoir_purchasing::DoseAsked {
    comptoir_purchasing::DoseAsked {
        unit,
        piece_weight: None,
        litre_weight: None,
        given: comptoir_purchasing::ValuesGiven::default(),
    }
}

/// CPT-6: the milk of GR-9001 linked to Lait entier in its brique of 1 l, then Lait entier dosed
/// in pieces, its brique of Laiterie exemple counted as 1 piece: the brique the line gains counts
/// no piece, and the recording is refused on that line, saying it lacks the conversion from the
/// litre to the piece, nothing written.
#[test]
fn cpt_6_a_line_gaining_a_pack_its_article_no_longer_counts_after_its_dose_is_refused_naming_what_lacks()
 {
    use comptoir_kernel::{Dimension, Ratio};
    use comptoir_purchasing::{DoseRow, ValuesGiven};
    let given = Given::the_example_data();
    let invoice = milk_of_grossiste_exemple(&given, "GR-9001", "27/11/2026", "0,95");
    let mut in_pieces = dosed_in(Unit::Piece);
    in_pieces.given = ValuesGiven {
        values: vec![(DoseRow::Offer(brique_of_milk()), Ratio::of(1, 1))],
    };
    milk_dosed_again(&given, in_pieces);
    let before = given.entries().len();

    let refused = given
        .desk()
        .record(invoice.id())
        .unwrap_or_else(|e| panic!("the unit: {e}"))
        .expect_err("refused");

    assert_eq!(
        refused.outcome,
        RecordInvoiceOutcome::PackNotInTheUnitOfItsArticle {
            line: invoice.lines()[0].id(),
            missing: comptoir_purchasing::PackDoesNotConvert {
                from: Dimension::Volume,
                to: Dimension::Piece,
            },
        }
    );
    assert_eq!(refused.outcome.word(), "pack_does_not_convert");
    assert!(
        refused
            .message
            .ends_with("does not convert to the unit of its article: from volume to piece"),
        "{}",
        refused.message
    );
    assert_eq!(given.entries().len(), before, "nothing written");
}

/// CPT-6: the same line, Lait entier dosed in grams with a litre of 1,03 kg: the brique of 1 l
/// converts with the weight of the article, and the invoice is recorded, the brique gained kept
/// as the line gave it.
#[test]
fn cpt_6_a_line_gaining_a_pack_that_converts_with_the_weights_of_its_article_after_its_dose_is_recorded()
 {
    use comptoir_kernel::Ratio;
    let given = Given::the_example_data();
    let invoice = milk_of_grossiste_exemple(&given, "GR-9001", "27/11/2026", "0,95");
    let mut in_grams = dosed_in(Unit::Gram);
    in_grams.litre_weight = Some(Quantity::of(Ratio::of(103, 100), Unit::Kilogram));
    milk_dosed_again(&given, in_grams);

    given.recorded(invoice.id());

    let grossiste: comptoir_purchasing::SupplierId = supplier_id::GROSSISTE.into();
    let gained: Vec<Quantity> = given
        .offers_of(article_id::LAIT_ENTIER.into())
        .into_iter()
        .filter(|offer| offer.supplier_id() == grossiste)
        .map(|offer| offer.pack().size().clone())
        .collect();
    assert_eq!(gained, [Quantity::of(1, Unit::Litre)]);
}
