//! The lines of an invoice matched by the core (CPT-29.3), on the stores of Purchasing in memory
//! holding the example data, its ten invoices recorded and the labels they confirmed: the supplier
//! found by its name, each line linked by its label, by the article proposed or left, its price
//! brought to the pack of its offer and compared with that offer's price on the invoice's day; a
//! line linked, created or left by the person; and the totals checked. The answers of the reading
//! are those of the set for EX-2041, or written here as a reading would answer them. Every name,
//! label and figure is an example of a fictional pastry shop.

mod invoices_support;
mod support;

use std::sync::Arc;

use comptoir_example_data::{article_id, offer_id, supplier_id};
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit, at_once};
use comptoir_journal::{Actor, ChangeRecorder};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Amount, Dimension, Quantity, Ratio, Refusal, Unit};
use comptoir_purchasing::testing::{InMemoryPurchasing, InMemoryVenueVat, a_purchase_price, day};
use comptoir_purchasing::{
    AddInvoicePorts, AddInvoiceRequest, ArticleType, ChangeInvoiceRequest, CorrectInvoicePorts,
    Invoice, InvoiceAsRead, InvoiceChange, InvoiceId, InvoiceLineAsRead, InvoiceLineId,
    InvoiceLineLink, InvoiceRead, KeepInvoiceReadingPorts, KeepInvoiceReadingRequest,
    LabelConfirmed, LabelLink, LeaveInvoiceLineRequest, LeftBy, LineLinkedTo, LineMatched,
    LineToLink, LinkInvoiceLineOutcome, LinkInvoiceLinePorts, LinkInvoiceLineRequest, LinkedBy,
    MarkInvoiceLineToCreateRequest, OfferId, PackDoesNotConvert, PriceCompared, ReadInvoicePorts,
    SameDayPriceBy, SupplierId, add_invoice_to_read, change_invoice, keep_invoice_reading,
    leave_invoice_line, link_invoice_line, mark_invoice_line_to_create, read_invoice,
};
use comptoir_purchasing::{
    CreateSupplierPorts, CreateSupplierRequest, DeleteSupplierPorts, DeleteSupplierRequest,
    PriceOnTheDay, create_supplier, delete_supplier,
};
use invoices_support::{the_answer_for_ex_2041, the_file_of_ex_2041, with_the_invoices_recorded};
use support::the_example_data;

/// The morning of 30 November 2026, the set's today, at the venue one hour ahead of UTC.
const NOW: &str = "2026-11-30T08:30:00Z";

fn euros(cents: i64) -> Amount {
    Amount::of_cents(cents)
}

fn laiterie() -> SupplierId {
    supplier_id::LAITERIE.into()
}

fn offer(id: uuid::Uuid) -> OfferId {
    id.into()
}

/// A line as a reading answers it, each figure as printed, without its unit.
fn line_read(
    label: &str,
    (quantity, pack): (&str, Option<&str>),
    (unit_price, amount): (&str, &str),
    article_proposed: Option<&str>,
) -> InvoiceLineAsRead {
    InvoiceLineAsRead {
        label: label.to_string(),
        quantity: Some(quantity.to_string()),
        pack_name: pack.map(str::to_string),
        unit_price: Some(unit_price.to_string()),
        amount: Some(amount.to_string()),
        vat_rate: Some("5,5".to_string()),
        article_proposed: article_proposed.map(str::to_string),
        proposal: None,
    }
}

/// An invoice as a reading answers it, of the supplier proposed, dated 28 November 2026, with its
/// lines; its totals left empty.
fn answer_of(supplier: Option<&str>, lines: Vec<InvoiceLineAsRead>) -> InvoiceAsRead {
    InvoiceAsRead {
        supplier_written: supplier.map(str::to_uppercase),
        supplier_proposed: supplier.map(str::to_string),
        number: Some("EX-9001".to_string()),
        date: Some("28/11/2026".to_string()),
        amount_excluding_vat: None,
        vat: None,
        amount_including_vat: None,
        lines,
        ..the_answer_for_ex_2041()
    }
}

/// The stores in memory holding the example data, its ten invoices recorded and their labels, the
/// unit that writes into them, the time at the venue of the set and the venue, subject to VAT.
struct Given {
    unit: InMemoryWriteUnit<InMemoryPurchasing>,
    ids: IdsInOrder,
    station_time: FixedStationTime,
    venue: InMemoryVenueVat,
}

impl Given {
    fn the_example_data() -> Self {
        Self::holding(with_the_invoices_recorded(the_example_data()))
    }

    /// The stores given, behind the unit.
    fn holding(stores: InMemoryPurchasing) -> Self {
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(IdsInOrder::default()),
            example_station(),
        );
        Self {
            unit: InMemoryWriteUnit::new(stores, recorder)
                .keeping_invoices_outside_the_journal(InMemoryPurchasing::without_invoices),
            ids: IdsInOrder::default(),
            station_time: FixedStationTime::at(time(NOW), 1),
            venue: InMemoryVenueVat::default(),
        }
    }

    /// An invoice added from the file of EX-2041 and read as the reading answers, its lines
    /// matched.
    fn read_as(&self, answer: InvoiceAsRead) -> Invoice {
        let (file_name, bytes) = the_file_of_ex_2041();
        let ports = AddInvoicePorts {
            writes: &self.unit,
            ids: &self.ids,
            clock: &FixedClock::at(time(NOW)),
        };
        let request = AddInvoiceRequest {
            file_name,
            bytes,
            actor: Actor::Person,
        };
        let added = at_once(add_invoice_to_read(ports, request))
            .unwrap_or_else(|e| panic!("the unit: {e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message));
        let ports = KeepInvoiceReadingPorts {
            writes: &self.unit,
            ids: &self.ids,
            station_time: &self.station_time,
        };
        let request = KeepInvoiceReadingRequest {
            invoice_id: added.id(),
            answer: Ok(answer),
            reading: None,
            actor: Actor::Person,
        };
        at_once(keep_invoice_reading(ports, request))
            .unwrap_or_else(|e| panic!("the unit: {e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }

    /// EX-2041 read as the set answers it, its lines matched.
    fn ex_2041(&self) -> Invoice {
        self.read_as(the_answer_for_ex_2041())
    }

    fn read(&self, id: InvoiceId) -> InvoiceRead {
        let ports = ReadInvoicePorts {
            invoices: &self.unit,
            venue: &self.venue,
            station_time: &self.station_time,
        };
        at_once(read_invoice(ports, id))
            .unwrap_or_else(|e| panic!("the read: {e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }

    fn change(&self, id: InvoiceId, change: InvoiceChange) -> Invoice {
        let ports = CorrectInvoicePorts {
            writes: &self.unit,
            station_time: &self.station_time,
        };
        let request = ChangeInvoiceRequest {
            id,
            change,
            actor: Actor::Person,
        };
        at_once(change_invoice(ports, request))
            .unwrap_or_else(|e| panic!("the unit: {e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }

    fn link(
        &self,
        invoice: &Invoice,
        line: InvoiceLineId,
        to: LineLinkedTo,
    ) -> Result<Invoice, Refusal<LinkInvoiceLineOutcome>> {
        let ports = LinkInvoiceLinePorts { writes: &self.unit };
        let request = LinkInvoiceLineRequest {
            invoice_id: invoice.id(),
            line_id: line,
            to,
            actor: Actor::Person,
        };
        at_once(link_invoice_line(ports, request)).unwrap_or_else(|e| panic!("the unit: {e}"))
    }

    fn mark_to_create(
        &self,
        invoice: &Invoice,
        line: InvoiceLineId,
        name: &str,
    ) -> Result<Invoice, Refusal<LinkInvoiceLineOutcome>> {
        self.mark_to_create_in(invoice, line, name, Quantity::of(500, Unit::Gram))
    }

    /// The line marked to create an ingredient dosed in grams, its first offer in a pack of the
    /// size given.
    fn mark_to_create_in(
        &self,
        invoice: &Invoice,
        line: InvoiceLineId,
        name: &str,
        pack_size: Quantity,
    ) -> Result<Invoice, Refusal<LinkInvoiceLineOutcome>> {
        let ports = LinkInvoiceLinePorts { writes: &self.unit };
        let request = MarkInvoiceLineToCreateRequest {
            invoice_id: invoice.id(),
            line_id: line,
            name: name.to_string(),
            article_type: ArticleType::Ingredient,
            unit: Unit::Gram,
            pack_size,
            pack_name: None,
            note: None,
            variant: None,
            brand: None,
            range: None,
            label: None,
            actor: Actor::Person,
        };
        at_once(mark_invoice_line_to_create(ports, request))
            .unwrap_or_else(|e| panic!("the unit: {e}"))
    }

    fn leave(&self, invoice: &Invoice, line: InvoiceLineId) -> Invoice {
        let ports = LinkInvoiceLinePorts { writes: &self.unit };
        let request = LeaveInvoiceLineRequest {
            invoice_id: invoice.id(),
            line_id: line,
            actor: Actor::Person,
        };
        at_once(leave_invoice_line(ports, request))
            .unwrap_or_else(|e| panic!("the unit: {e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }
}

fn links_of(invoice: &Invoice) -> Vec<InvoiceLineLink> {
    invoice
        .lines()
        .iter()
        .map(|line| line.link().clone())
        .collect()
}

fn linked_by_label(id: uuid::Uuid) -> InvoiceLineLink {
    InvoiceLineLink::Offer {
        offer_id: offer(id),
        by: LinkedBy::Label,
    }
}

/// The links of EX-2041 as AC1 says them: the butter and the milk by the labels of EX-2033, the
/// mascarpone to link, the delivery left by its label.
fn ex_2041_matched() -> Vec<InvoiceLineLink> {
    vec![
        linked_by_label(offer_id::BEURRE_LAITERIE),
        linked_by_label(offer_id::LAIT_ENTIER),
        InvoiceLineLink::ToLink,
        InvoiceLineLink::Left { by: LeftBy::Label },
    ]
}

#[test]
fn ac1_ex_2041_is_of_laiterie_exemple_its_butter_and_milk_linked_by_the_labels_of_ex_2033() {
    let given = Given::the_example_data();

    let invoice = given.ex_2041();

    assert_eq!(invoice.supplier_id(), Some(laiterie()));
    assert_eq!(links_of(&invoice), ex_2041_matched());
    let read = given.read(invoice.id());
    assert_eq!(
        read.lines[2].matched,
        LineMatched::ToLink(LineToLink::NoArticleProposed),
        "MASCARPONE 500G: no article proposed"
    );
    assert_eq!(read.lines[3].matched, LineMatched::Left(LeftBy::Label));
}

#[test]
fn ac1_the_butter_rises_from_9_40_euros_of_12_november_to_9_60_euros_and_the_milk_is_unchanged() {
    let given = Given::the_example_data();
    let invoice = given.ex_2041();

    let read = given.read(invoice.id());

    let LineMatched::Offer {
        priced: Ok(butter), ..
    } = &read.lines[0].matched
    else {
        panic!("the butter is priced: {:?}", read.lines[0].matched);
    };
    assert_eq!(butter.price, euros(960));
    assert_eq!(butter.packs, Some(Ratio::from(10)));
    assert_eq!(butter.unit_price, Some(euros(960)));
    let PriceCompared::Rise { before, relative } = &butter.compared else {
        panic!("the butter rises: {:?}", butter.compared);
    };
    assert_eq!(
        (before.amount(), before.date()),
        (&euros(940), &day("2026-11-12"))
    );
    // 0,20 € over 9,40 € is 1/47, said 2,1 %.
    assert_eq!(relative, &Some(Ratio::of(1, 47)));
    let LineMatched::Offer {
        priced: Ok(milk), ..
    } = &read.lines[1].matched
    else {
        panic!("the milk is priced: {:?}", read.lines[1].matched);
    };
    let PriceCompared::Unchanged { before } = &milk.compared else {
        panic!("the milk is unchanged: {:?}", milk.compared);
    };
    assert_eq!(before.amount(), &euros(100));
    assert_eq!(milk.price, euros(100));
}

#[test]
fn ac1_the_total_of_the_lines_126_10_euros_is_the_invoices_amount() {
    let given = Given::the_example_data();
    let invoice = given.ex_2041();

    let read = given.read(invoice.id());

    assert_eq!(read.totals.lines, Some(euros(12_610)));
    assert_eq!(read.totals.difference, Some(Amount::zero()));
    assert!(
        read.lines
            .iter()
            .all(|line| line.amount_agrees == Some(true)),
        "every line agrees with its quantity and its price"
    );
    assert!(
        read.lines
            .iter()
            .all(|line| line.offer_given_with.is_empty()),
        "no offer is given twice"
    );
}

#[test]
fn ac2_ten_kilograms_of_lemons_never_confirmed_are_linked_to_the_cagette_of_5_kg_at_17_00_euros() {
    let given = Given::the_example_data();
    let lemons = line_read(
        "CITRONS JAUNES 10KG",
        ("10", Some("kg")),
        ("3,40", "34,00"),
        Some("Citron jaune"),
    );

    let invoice = given.read_as(answer_of(Some("Primeur exemple"), vec![lemons]));

    assert_eq!(invoice.supplier_id(), Some(supplier_id::PRIMEUR.into()));
    assert_eq!(
        links_of(&invoice),
        [InvoiceLineLink::Offer {
            offer_id: offer(offer_id::CITRON_JAUNE),
            by: LinkedBy::ArticleProposed,
        }]
    );
    let LineMatched::Offer {
        priced: Ok(priced), ..
    } = &given.read(invoice.id()).lines[0].matched
    else {
        panic!("the lemons are priced");
    };
    assert_eq!(priced.price, euros(1700));
    assert_eq!(priced.packs, Some(Ratio::from(2)));
    // 17,00 € the cagette, the price of 17 November 2026 16,00 €: a rise of 1/16.
    assert_eq!(
        priced.compared,
        PriceCompared::Rise {
            before: priced_before(&priced.compared),
            relative: Some(Ratio::of(1, 16)),
        }
    );
}

fn priced_before(compared: &PriceCompared) -> comptoir_purchasing::PurchasePrice {
    match compared {
        PriceCompared::Rise { before, .. }
        | PriceCompared::Fall { before, .. }
        | PriceCompared::Unchanged { before } => before.clone(),
        PriceCompared::First => panic!("a price before is compared"),
    }
}

#[test]
fn ac2_at_grossiste_exemple_the_butter_is_linked_to_the_carton_and_the_milk_is_to_link() {
    let given = Given::the_example_data();
    let butter = line_read(
        "BEURRE DX 82 CART 10K",
        ("1", Some("carton")),
        ("90,00", "90,00"),
        Some("Beurre doux 82 %"),
    );
    let milk = line_read(
        "LAIT ENTIER UHT 1L",
        ("6", Some("brique")),
        ("0,95", "5,70"),
        Some("Lait entier"),
    );

    let invoice = given.read_as(answer_of(Some("Grossiste exemple"), vec![butter, milk]));

    assert_eq!(
        links_of(&invoice),
        [
            InvoiceLineLink::Offer {
                offer_id: offer(offer_id::BEURRE_GROSSISTE),
                by: LinkedBy::ArticleProposed,
            },
            InvoiceLineLink::ToLink,
        ]
    );
    let read = given.read(invoice.id());
    let LineMatched::Offer {
        priced: Ok(carton), ..
    } = &read.lines[0].matched
    else {
        panic!("the carton is priced");
    };
    assert_eq!(carton.price, euros(9000));
    assert_eq!(
        read.lines[1].matched,
        LineMatched::ToLink(LineToLink::NoOfferOfTheSupplier)
    );
}

#[test]
fn ac2_the_milk_linked_to_its_article_gains_an_offer_of_grossiste_exemple_in_its_pack() {
    let given = Given::the_example_data();
    let milk = line_read(
        "LAIT ENTIER UHT 1L",
        ("6", Some("brique")),
        ("0,95", "5,70"),
        Some("Lait entier"),
    );
    let invoice = given.read_as(answer_of(Some("Grossiste exemple"), vec![milk]));
    let line = invoice.lines()[0].id();

    let linked = given.link(
        &invoice,
        line,
        LineLinkedTo::Article {
            article_id: article_id::LAIT_ENTIER.into(),
            pack_size: None,
            variant: None,
        },
    );

    let linked = linked.unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let InvoiceLineLink::Article {
        article_id, pack, ..
    } = linked.lines()[0].link()
    else {
        panic!("the milk gains an offer: {:?}", linked.lines()[0].link());
    };
    assert_eq!(*article_id, article_id::LAIT_ENTIER.into());
    // The brique of the milk's offer at Laiterie exemple: 1 l.
    assert_eq!(
        (pack.name(), pack.size()),
        (Some("brique"), &Quantity::of(1, Unit::Litre))
    );
    let LineMatched::ArticleToGainAnOffer {
        priced: Ok(priced), ..
    } = &given.read(invoice.id()).lines[0].matched
    else {
        panic!("the milk is priced in its pack");
    };
    assert_eq!(priced.price, euros(95));
    assert_eq!(priced.compared, PriceCompared::First);
}

/// EX-2041 and its line of mascarpone, the third.
fn the_mascarpone(given: &Given) -> (Invoice, InvoiceLineId) {
    let invoice = given.ex_2041();
    let line = invoice.lines()[2].id();
    (invoice, line)
}

#[test]
fn ac3_the_mascarpone_marked_to_create_in_a_pot_of_500_g_is_3_40_euros_the_pot_6_80_euros_the_kg() {
    let given = Given::the_example_data();
    let (invoice, line) = the_mascarpone(&given);

    let marked = given.mark_to_create(&invoice, line, "Mascarpone 40 %");

    let marked = marked.unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let InvoiceLineLink::ToCreate(to_create) = marked.lines()[2].link() else {
        panic!(
            "the mascarpone is to create: {:?}",
            marked.lines()[2].link()
        );
    };
    assert_eq!(to_create.name.value(), "Mascarpone 40 %");
    assert_eq!(to_create.article_type, ArticleType::Ingredient);
    assert_eq!(to_create.unit, Unit::Gram);
    assert_eq!(
        (to_create.pack.name(), to_create.pack.size()),
        (Some("pot"), &Quantity::of(500, Unit::Gram))
    );
    let LineMatched::ToCreate {
        priced: Ok(priced), ..
    } = &given.read(invoice.id()).lines[2].matched
    else {
        panic!("the mascarpone is priced");
    };
    assert_eq!(priced.price, euros(340));
    assert_eq!(priced.unit_price, Some(euros(680)));
    assert_eq!(priced.per, Quantity::of(1, Unit::Kilogram));
    assert_eq!(priced.compared, PriceCompared::First);
}

#[test]
fn ac3_a_name_an_article_has_is_refused_name_already_used() {
    let given = Given::the_example_data();
    let (invoice, line) = the_mascarpone(&given);

    let refused = given.mark_to_create(&invoice, line, "beurre doux 82 %");

    let outcome = refused.map_err(|refusal| (refusal.outcome, refusal.outcome.word()));
    assert_eq!(
        outcome.err(),
        Some((LinkInvoiceLineOutcome::NameAlreadyUsed, "name_already_used"))
    );
}

#[test]
fn ac3_the_mascarpone_linked_to_an_offer_of_another_supplier_is_refused() {
    let given = Given::the_example_data();
    let (invoice, line) = the_mascarpone(&given);

    let refused = given.link(
        &invoice,
        line,
        LineLinkedTo::Offer(offer(offer_id::BEURRE_GROSSISTE)),
    );

    let outcome = refused.map_err(|refusal| (refusal.outcome, refusal.outcome.word()));
    assert_eq!(
        outcome.err(),
        Some((
            LinkInvoiceLineOutcome::OfferOfAnotherSupplier,
            "offer_of_another_supplier"
        ))
    );
}

#[test]
fn ac4_the_amount_corrected_to_130_00_euros_says_the_lines_3_90_euros_under_it() {
    let given = Given::the_example_data();
    let invoice = given.ex_2041();

    given.change(
        invoice.id(),
        InvoiceChange {
            amount_excluding_vat: Some("130,00".to_string()),
            ..InvoiceChange::default()
        },
    );

    let totals = given.read(invoice.id()).totals;
    assert_eq!(totals.lines, Some(euros(12_610)));
    assert_eq!(totals.difference, Some(euros(-390)));
}

/// The answer of EX-2041 with its lines changed so.
fn ex_2041_with(change: impl FnOnce(&mut Vec<InvoiceLineAsRead>)) -> InvoiceAsRead {
    let mut answer = the_answer_for_ex_2041();
    change(&mut answer.lines);
    answer
}

#[test]
fn ac4_a_line_of_10_at_9_60_euros_read_69_00_euros_does_not_agree() {
    let given = Given::the_example_data();
    let answer = ex_2041_with(|lines| lines[0].amount = Some("69,00".to_string()));

    let invoice = given.read_as(answer);

    let read = given.read(invoice.id());
    assert_eq!(read.lines[0].amount_agrees, Some(false));
    assert_eq!(read.lines[1].amount_agrees, Some(true));
}

#[test]
fn ac4_a_discount_of_5_00_euros_is_left_and_the_lines_sum_to_121_10_euros() {
    let given = Given::the_example_data();
    let discount = line_read("REMISE", ("1", None), ("-5,00", "-5,00"), None);
    let answer = ex_2041_with(|lines| lines.push(discount));

    let invoice = given.read_as(answer);

    assert_eq!(
        invoice.lines()[4].link(),
        &InvoiceLineLink::Left {
            by: LeftBy::Discount
        }
    );
    let read = given.read(invoice.id());
    assert_eq!(read.totals.lines, Some(euros(12_110)));
    assert_eq!(read.totals.difference, Some(euros(-500)));
}

#[test]
fn ac4_a_second_line_of_the_butter_is_said_on_both_lines() {
    let given = Given::the_example_data();
    let answer = ex_2041_with(|lines| {
        let second = lines[0].clone();
        lines.push(second);
    });

    let invoice = given.read_as(answer);

    let read = given.read(invoice.id());
    let first = invoice.lines()[0].id();
    let second = invoice.lines()[4].id();
    assert_eq!(read.lines[0].offer_given_with, [second]);
    assert_eq!(read.lines[4].offer_given_with, [first]);
    assert!(read.lines[1].offer_given_with.is_empty());
}

#[test]
fn ac5_an_invoice_of_no_supplier_of_the_station_has_its_supplier_to_choose_and_every_line_to_link()
{
    let given = Given::the_example_data();
    let answer = InvoiceAsRead {
        supplier_proposed: None,
        ..the_answer_for_ex_2041()
    };

    let invoice = given.read_as(answer);

    assert_eq!(invoice.supplier_id(), None);
    assert_eq!(links_of(&invoice), vec![InvoiceLineLink::ToLink; 4]);
    let read = given.read(invoice.id());
    assert!(
        read.lines
            .iter()
            .all(|line| line.matched == LineMatched::ToLink(LineToLink::SupplierToChoose)),
        "every line waits for its supplier: {:?}",
        read.lines
    );
}

#[test]
fn ac5_laiterie_exemple_chosen_matches_the_lines_again_as_in_ac1() {
    let given = Given::the_example_data();
    let answer = InvoiceAsRead {
        supplier_proposed: Some("Crèmerie exemple".to_string()),
        ..the_answer_for_ex_2041()
    };
    let invoice = given.read_as(answer);
    let line = invoice.lines()[3].id();
    // A line the person left before the supplier is chosen stays left.
    given.leave(&invoice, line);

    let chosen = given.change(
        invoice.id(),
        InvoiceChange {
            supplier_id: Some(laiterie()),
            ..InvoiceChange::default()
        },
    );

    assert_eq!(chosen.supplier_id(), Some(laiterie()));
    let mut expected = ex_2041_matched();
    expected[3] = InvoiceLineLink::Left { by: LeftBy::Person };
    assert_eq!(links_of(&chosen), expected);
}

#[test]
fn ac5_another_supplier_keeps_a_line_to_create_and_a_line_left_and_matches_every_other_again() {
    let given = Given::the_example_data();
    let (invoice, mascarpone) = the_mascarpone(&given);
    let (butter, milk, delivery) = (
        invoice.lines()[0].id(),
        invoice.lines()[1].id(),
        invoice.lines()[3].id(),
    );
    given
        .mark_to_create(&invoice, mascarpone, "Mascarpone 40 %")
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    given.leave(&invoice, delivery);
    given
        .link(
            &invoice,
            milk,
            LineLinkedTo::Offer(offer(offer_id::LAIT_ENTIER)),
        )
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    let chosen = given.change(
        invoice.id(),
        InvoiceChange {
            supplier_id: Some(supplier_id::GROSSISTE.into()),
            ..InvoiceChange::default()
        },
    );

    let link_of = |id: InvoiceLineId| chosen.line(id).map(|line| line.link().clone());
    // The plaque printed is the pack of another offer of the butter: 1 kg, a tenth of a carton.
    assert_eq!(
        link_of(butter),
        Some(InvoiceLineLink::Offer {
            offer_id: offer(offer_id::BEURRE_GROSSISTE),
            by: LinkedBy::ArticleProposed,
        })
    );
    assert_eq!(link_of(milk), Some(InvoiceLineLink::ToLink));
    assert!(
        matches!(link_of(mascarpone), Some(InvoiceLineLink::ToCreate(_))),
        "the mascarpone is still to create: {:?}",
        link_of(mascarpone)
    );
    assert_eq!(
        link_of(delivery),
        Some(InvoiceLineLink::Left { by: LeftBy::Person })
    );
}

#[test]
fn ac5_a_line_in_litres_to_an_offer_in_kilograms_of_an_article_without_a_litre_weight_is_to_link() {
    let given = Given::the_example_data();
    let butter = line_read(
        "BEURRE DOUX BIDON 2L",
        ("2", Some("l")),
        ("9,60", "19,20"),
        Some("Beurre doux 82 %"),
    );

    let invoice = given.read_as(answer_of(Some("Laiterie exemple"), vec![butter]));

    assert_eq!(links_of(&invoice), [InvoiceLineLink::ToLink]);
    assert_eq!(
        given.read(invoice.id()).lines[0].matched,
        LineMatched::ToLink(LineToLink::PackDoesNotConvert(PackDoesNotConvert {
            from: Dimension::Volume,
            to: Dimension::Mass,
        }))
    );
    let refused = given.link(
        &invoice,
        invoice.lines()[0].id(),
        LineLinkedTo::Offer(offer(offer_id::BEURRE_LAITERIE)),
    );
    let outcome = refused.map_err(|refusal| refusal.outcome.word());
    assert_eq!(outcome.err(), Some("pack_does_not_convert"));
}

#[test]
fn a_line_left_by_the_person_is_left_and_a_line_linked_by_the_person_says_so() {
    let given = Given::the_example_data();
    let (invoice, line) = the_mascarpone(&given);

    let left = given.leave(&invoice, line);
    assert_eq!(
        left.lines()[2].link(),
        &InvoiceLineLink::Left { by: LeftBy::Person }
    );

    let linked = given.link(
        &invoice,
        line,
        LineLinkedTo::Offer(offer(offer_id::BEURRE_LAITERIE)),
    );
    let linked = linked.unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(
        linked.lines()[2].link(),
        &InvoiceLineLink::Offer {
            offer_id: offer(offer_id::BEURRE_LAITERIE),
            by: LinkedBy::Person,
        }
    );
}

#[test]
fn a_line_is_not_linked_before_the_invoice_has_a_supplier() {
    let given = Given::the_example_data();
    let answer = InvoiceAsRead {
        supplier_proposed: None,
        ..the_answer_for_ex_2041()
    };
    let invoice = given.read_as(answer);

    let refused = given.link(
        &invoice,
        invoice.lines()[0].id(),
        LineLinkedTo::Offer(offer(offer_id::BEURRE_LAITERIE)),
    );
    let marked = given.mark_to_create(&invoice, invoice.lines()[2].id(), "Mascarpone 40 %");

    assert_eq!(
        refused.err().map(|refusal| refusal.outcome),
        Some(LinkInvoiceLineOutcome::SupplierMissing)
    );
    assert_eq!(
        marked.err().map(|refusal| refusal.outcome),
        Some(LinkInvoiceLineOutcome::SupplierMissing)
    );
}

#[test]
fn nothing_of_the_matching_nor_of_a_link_is_journaled() {
    let given = Given::the_example_data();
    let (invoice, line) = the_mascarpone(&given);

    given
        .mark_to_create(&invoice, line, "Mascarpone 40 %")
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    assert!(
        given.unit.recorded().is_empty(),
        "no entry is recorded: {:?}",
        given.unit.recorded()
    );
}

/// An invoice of the supplier given of one line of lemons, 10 kg at 3,40 €, proposing no article.
fn ten_kilograms_of_lemons(given: &Given, supplier: &str) -> (Invoice, InvoiceLineId) {
    let lemons = line_read("CITRONS 10KG", ("10", Some("kg")), ("3,40", "34,00"), None);
    let invoice = given.read_as(answer_of(Some(supplier), vec![lemons]));
    let line = invoice.lines()[0].id();
    (invoice, line)
}

fn priced_of(matched: &LineMatched) -> comptoir_purchasing::LinePriced {
    match matched {
        LineMatched::Offer {
            priced: Ok(priced), ..
        }
        | LineMatched::ArticleToGainAnOffer {
            priced: Ok(priced), ..
        }
        | LineMatched::ToCreate {
            priced: Ok(priced), ..
        } => priced.clone(),
        other => panic!("the line is priced: {other:?}"),
    }
}

#[test]
fn a_line_in_kilograms_marked_to_create_in_a_pack_of_5_kg_is_17_00_euros_the_pack() {
    let given = Given::the_example_data();
    let (invoice, line) = ten_kilograms_of_lemons(&given, "Primeur exemple");

    let marked = given.mark_to_create_in(
        &invoice,
        line,
        "Citron exemple",
        Quantity::of(5, Unit::Kilogram),
    );

    marked.unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let priced = priced_of(&given.read(invoice.id()).lines[0].matched);
    // 3,40 € the kilogram times 5 kg; 10 kg are 2 packs.
    assert_eq!(priced.price, euros(1700));
    assert_eq!(priced.packs, Some(Ratio::from(2)));
    assert_eq!(priced.unit_price, Some(euros(340)));
}

#[test]
fn a_line_in_kilograms_linked_to_an_article_in_a_pack_of_5_kg_is_17_00_euros_the_pack() {
    let given = Given::the_example_data();
    // Grossiste exemple sells no lemon: the line gains an offer of 5 kg.
    let (invoice, line) = ten_kilograms_of_lemons(&given, "Grossiste exemple");

    let linked = given.link(
        &invoice,
        line,
        LineLinkedTo::Article {
            article_id: article_id::CITRON_JAUNE.into(),
            pack_size: Some(Quantity::of(5, Unit::Kilogram)),
            variant: None,
        },
    );

    let linked = linked.unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let InvoiceLineLink::Article { pack, .. } = linked.lines()[0].link() else {
        panic!("the lemons gain an offer: {:?}", linked.lines()[0].link());
    };
    assert_eq!(
        (pack.name(), pack.size()),
        (None, &Quantity::of(5, Unit::Kilogram))
    );
    let priced = priced_of(&given.read(invoice.id()).lines[0].matched);
    assert_eq!(priced.price, euros(1700));
    assert_eq!(priced.packs, Some(Ratio::from(2)));
    assert_eq!(priced.unit_price, Some(euros(340)));
}

#[test]
fn a_line_in_litres_marked_to_create_in_grams_does_not_convert() {
    let given = Given::the_example_data();
    let cream = line_read("CREME 2L", ("2", Some("l")), ("4,10", "8,20"), None);
    let invoice = given.read_as(answer_of(Some("Laiterie exemple"), vec![cream]));

    let refused = given.mark_to_create_in(
        &invoice,
        invoice.lines()[0].id(),
        "Crème exemple",
        Quantity::of(1, Unit::Kilogram),
    );

    assert_eq!(
        refused.err().map(|refusal| refusal.outcome.word()),
        Some("pack_does_not_convert")
    );
}

#[test]
fn two_lines_gaining_an_offer_of_one_article_in_one_pack_are_said_on_both_lines() {
    let given = Given::the_example_data();
    let milk = line_read(
        "LAIT ENTIER UHT 1L",
        ("6", Some("brique")),
        ("0,95", "5,70"),
        Some("Lait entier"),
    );
    let invoice = given.read_as(answer_of(
        Some("Grossiste exemple"),
        vec![milk.clone(), milk],
    ));
    let (first, second) = (invoice.lines()[0].id(), invoice.lines()[1].id());
    for line in [first, second] {
        let to = LineLinkedTo::Article {
            article_id: article_id::LAIT_ENTIER.into(),
            pack_size: None,
            variant: None,
        };
        given
            .link(&invoice, line, to)
            .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    }

    let read = given.read(invoice.id());

    assert_eq!(read.lines[0].offer_given_with, [second]);
    assert_eq!(read.lines[1].offer_given_with, [first]);
}

#[test]
fn a_price_already_set_on_the_invoices_day_by_hand_is_named_on_the_line() {
    let typed = a_purchase_price()
        .with_id(uuid::Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0491).into())
        .of_offer(offer(offer_id::LAIT_ENTIER))
        .dated("2026-11-28")
        .of(euros(110))
        .build();
    let given = Given::holding(
        with_the_invoices_recorded(the_example_data()).holding_purchase_price(typed),
    );

    let invoice = given.ex_2041();

    let milk = priced_of(&given.read(invoice.id()).lines[1].matched);
    // Compared with the price before the day, 1,00 € of 17 November 2026.
    let PriceCompared::Unchanged { before } = &milk.compared else {
        panic!("the milk is unchanged: {:?}", milk.compared);
    };
    assert_eq!(before.date(), &day("2026-11-17"));
    let same_day = milk.same_day.expect("a price of the same day");
    assert_eq!(same_day.price.amount(), &euros(110));
    assert_eq!(same_day.set_by, SameDayPriceBy::Hand);
}

#[test]
fn a_recorded_invoice_reads_as_the_rise_it_was_its_price_given_by_itself() {
    let given = Given::the_example_data();
    // EX-2026, recorded on 12 November 2026: 20 plaques of butter at 9,40 €, which it gave.
    let ex_2026: InvoiceId = comptoir_example_data::invoice_id(8).into();

    let read = given.read(ex_2026);

    let butter = priced_of(&read.lines[0].matched);
    let PriceCompared::Rise { before, relative } = &butter.compared else {
        panic!("the butter rose: {:?}", butter.compared);
    };
    // From 9,10 € of 2 October 2026: 0,30 € over 9,10 € is 3/91.
    assert_eq!(
        (before.amount(), before.date()),
        (&euros(910), &day("2026-10-02"))
    );
    assert_eq!(relative, &Some(Ratio::of(3, 91)));
    let same_day = butter.same_day.expect("its own price of the day");
    assert_eq!(same_day.set_by, SameDayPriceBy::ThisInvoice);
}

#[test]
fn a_price_of_the_day_from_another_invoice_names_it() {
    let given = Given::the_example_data();
    // A second invoice of Laiterie exemple dated 12 November 2026, the day of EX-2026.
    let answer = InvoiceAsRead {
        date: Some("12/11/2026".to_string()),
        ..the_answer_for_ex_2041()
    };

    let invoice = given.read_as(answer);

    let butter = priced_of(&given.read(invoice.id()).lines[0].matched);
    let same_day = butter.same_day.expect("the price of EX-2026");
    assert_eq!(
        same_day.set_by,
        SameDayPriceBy::AnotherInvoice {
            invoice: comptoir_example_data::invoice_id(8).into(),
            number: Some("EX-2026".to_string()),
        }
    );
}

#[test]
fn a_label_whose_offer_is_gone_is_matched_as_if_it_were_not_confirmed() {
    let unknown = uuid::Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0399);
    let stores =
        with_the_invoices_recorded(the_example_data()).holding_label_confirmed(LabelConfirmed {
            id: unknown.into(),
            supplier_id: laiterie(),
            label: "BEURRE DX 82% PLQ 1KG".to_string(),
            link: LabelLink::Offer(offer(unknown)),
        });
    let given = Given::holding(stores);

    let invoice = given.ex_2041();

    assert_eq!(
        invoice.lines()[0].link(),
        &InvoiceLineLink::Offer {
            offer_id: offer(offer_id::BEURRE_LAITERIE),
            by: LinkedBy::ArticleProposed,
        }
    );
}

#[test]
fn a_label_whose_pack_no_longer_converts_is_matched_as_if_it_were_not_confirmed() {
    let given = Given::the_example_data();
    // The butter's label confirmed, printed now in litres, which the butter does not convert to.
    let answer = ex_2041_with(|lines| lines[0].pack_name = Some("l".to_string()));

    let invoice = given.read_as(answer);

    assert_eq!(invoice.lines()[0].link(), &InvoiceLineLink::ToLink);
}

#[test]
fn cpt_29_14_at_a_venue_not_subject_to_vat_the_lines_with_their_vat_are_checked_against_133_04_euros()
 {
    let mut given = Given::the_example_data();
    given.venue = InMemoryVenueVat::not_subject_to_vat();
    // The amount excluding VAT left blank: the venue's field holds the amount including VAT.
    let answer = InvoiceAsRead {
        amount_excluding_vat: None,
        ..the_answer_for_ex_2041()
    };
    let invoice = given.read_as(answer);

    let read = given.read(invoice.id());

    // 101,28 € + 12,66 € + 14,35 € + 4,75 €, each line at 5,5 % rounded to the cent.
    assert!(!read.subject_to_vat);
    assert_eq!(read.totals.lines, Some(euros(13_304)));
    assert_eq!(read.totals.difference, Some(Amount::zero()));

    given.change(
        invoice.id(),
        InvoiceChange {
            amount_including_vat: Some("135,00".to_string()),
            ..InvoiceChange::default()
        },
    );
    let totals = given.read(invoice.id()).totals;
    assert_eq!(totals.difference, Some(euros(-196)));
}

#[test]
fn cpt_29_14_at_a_venue_subject_to_vat_the_lines_are_checked_against_the_amount_excluding_vat() {
    let given = Given::the_example_data();
    let answer = InvoiceAsRead {
        amount_including_vat: None,
        ..the_answer_for_ex_2041()
    };
    let invoice = given.read_as(answer);

    let read = given.read(invoice.id());

    assert!(read.subject_to_vat);
    assert_eq!(read.totals.lines, Some(euros(12_610)));
    assert_eq!(read.totals.difference, Some(Amount::zero()));
}

#[test]
fn cpt_29_14_a_line_whose_price_the_day_has_already_writes_nothing() {
    let typed = a_purchase_price()
        .with_id(uuid::Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0492).into())
        .of_offer(offer(offer_id::LAIT_ENTIER))
        .dated("2026-11-28")
        .of(euros(100))
        .build();
    let given = Given::holding(
        with_the_invoices_recorded(the_example_data()).holding_purchase_price(typed),
    );
    let invoice = given.ex_2041();

    let read = given.read(invoice.id());

    assert_eq!(
        priced_of(&read.lines[1].matched).on_the_day,
        PriceOnTheDay::Nothing
    );
    assert!(!read.lines[1].writes_a_price());
}

#[test]
fn cpt_29_14_a_rise_adds_a_price_and_an_unchanged_price_writes_nothing() {
    let given = Given::the_example_data();
    let invoice = given.ex_2041();

    let read = given.read(invoice.id());

    assert_eq!(
        priced_of(&read.lines[0].matched).on_the_day,
        PriceOnTheDay::Add
    );
    assert!(read.lines[0].writes_a_price());
    assert_eq!(
        priced_of(&read.lines[1].matched).on_the_day,
        PriceOnTheDay::Nothing
    );
    assert!(!read.lines[1].writes_a_price());
    assert!(!read.lines[2].writes_a_price(), "to link");
    assert!(!read.lines[3].writes_a_price(), "left");
}

#[test]
fn cpt_29_14_a_price_of_the_day_typed_by_hand_is_corrected() {
    let typed = a_purchase_price()
        .with_id(uuid::Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0493).into())
        .of_offer(offer(offer_id::LAIT_ENTIER))
        .dated("2026-11-28")
        .of(euros(110))
        .build();
    let given = Given::holding(
        with_the_invoices_recorded(the_example_data()).holding_purchase_price(typed.clone()),
    );
    let invoice = given.ex_2041();

    let read = given.read(invoice.id());

    assert_eq!(
        priced_of(&read.lines[1].matched).on_the_day,
        PriceOnTheDay::Correct(typed)
    );
    assert!(read.lines[1].writes_a_price());
}

#[test]
fn cpt_29_14_a_price_of_the_day_from_another_invoice_refuses_the_line_and_names_its_number() {
    let given = Given::the_example_data();
    let ex_2026: InvoiceId = comptoir_example_data::invoice_id(8).into();
    let answer = InvoiceAsRead {
        date: Some("12/11/2026".to_string()),
        ..the_answer_for_ex_2041()
    };
    let invoice = given.read_as(answer);

    let read = given.read(invoice.id());

    let butter = priced_of(&read.lines[0].matched);
    assert_eq!(
        butter.on_the_day,
        PriceOnTheDay::Refused { invoice: ex_2026 }
    );
    assert_eq!(
        butter.same_day.expect("the price of EX-2026").set_by,
        SameDayPriceBy::AnotherInvoice {
            invoice: ex_2026,
            number: Some("EX-2026".to_string()),
        }
    );
    assert!(!read.lines[0].writes_a_price());
}

#[test]
fn cpt_29_14_an_invoice_whose_supplier_is_deleted_reads_its_supplier_to_choose() {
    let given = Given::the_example_data();
    let invoice = given.ex_2041();
    let created = at_once(create_supplier(
        CreateSupplierPorts {
            suppliers: &given.unit,
            writes: &given.unit,
            ids: &given.ids,
        },
        CreateSupplierRequest {
            name: "Cr\u{E8}merie exemple".to_string(),
            note: None,
            actor: Actor::Person,
        },
    ))
    .unwrap_or_else(|e| panic!("the unit: {e}"))
    .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    given.change(
        invoice.id(),
        InvoiceChange {
            supplier_id: Some(created.id()),
            ..InvoiceChange::default()
        },
    );
    at_once(delete_supplier(
        DeleteSupplierPorts {
            writes: &given.unit,
        },
        DeleteSupplierRequest {
            id: created.id(),
            actor: Actor::Person,
        },
    ))
    .unwrap_or_else(|e| panic!("the unit: {e}"))
    .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    let read = given.read(invoice.id());

    assert_eq!(read.supplier, None);
    let to_link: Vec<&LineMatched> = read
        .lines
        .iter()
        .map(|line| &line.matched)
        .filter(|matched| matches!(matched, LineMatched::ToLink(_)))
        .collect();
    assert!(!to_link.is_empty(), "{:?}", read.lines);
    assert!(
        to_link
            .iter()
            .all(|matched| **matched == LineMatched::ToLink(LineToLink::SupplierToChoose)),
        "{to_link:?}"
    );
}
