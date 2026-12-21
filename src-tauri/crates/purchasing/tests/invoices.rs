//! The use cases of an invoice before its recording (CPT-29.1), on the stores of Purchasing in
//! memory holding the example data, its ten invoices recorded with their files: an invoice added
//! to read from its file, what its readings gave kept, listed, read with the price each line
//! gives, corrected and discarded, nothing of it journaled. Every name and figure is an example of
//! a fictional pastry shop.

mod invoices_support;
mod support;

use std::sync::Arc;

use comptoir_example_data::{example_data, supplier_id};
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit, at_once};
use comptoir_journal::{Actor, ChangeRecorder};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Amount, Quantity, Ratio, Refusal, Unit};
use comptoir_purchasing::testing::{InMemoryPurchasing, InMemoryVenueVat, day};
use comptoir_purchasing::{
    AddInvoiceOutcome, AddInvoicePorts, AddInvoiceRequest, ArticleType, ChangeInvoiceRequest,
    CorrectInvoiceLineRequest, CorrectInvoiceOutcome, CorrectInvoicePorts, CorrectedField,
    DiscardInvoiceOutcome, DiscardInvoicePorts, DiscardInvoiceRequest, Invoice, InvoiceAsRead,
    InvoiceChange, InvoiceCorrectionOutcome, InvoiceField, InvoiceFile, InvoiceFileKind, InvoiceId,
    InvoiceLineCorrection, InvoiceLineId, InvoiceLineLink, InvoiceListing, InvoiceRead,
    InvoiceReadingFailure, InvoiceState, KeepInvoiceReadingOutcome, KeepInvoiceReadingPorts,
    KeepInvoiceReadingRequest, LineProposed, LinkInvoiceLineOutcome, LinkInvoiceLinePorts,
    ListedInvoice, MarkInvoiceLineToCreateRequest, PriceOfAFirstOfferPorts, ReadInvoicePorts,
    ReadingByAi, UnlinkInvoiceLineRequest, add_invoice_to_read, change_invoice,
    correct_invoice_line, discard_invoice, keep_invoice_reading, list_invoices,
    mark_invoice_line_to_create, price_of_a_first_offer, read_invoice, read_invoice_file,
    unlink_invoice_line,
};
use invoices_support::{the_answer_for_ex_2041, the_file_of_ex_2041, with_the_invoices_recorded};
use support::the_example_data;
use uuid::Uuid;

/// The morning of 30 November 2026, the set's today, at the venue one hour ahead of UTC.
const NOW: &str = "2026-11-30T08:30:00Z";

fn euros(cents: i64) -> Amount {
    Amount::of_cents(cents)
}

/// The example invoice EX-2033, recorded on 17 November 2026.
fn ex_2033() -> InvoiceId {
    comptoir_example_data::invoice_id(9).into()
}

/// The person at the station, who drops the files and corrects them.
fn the_person() -> Actor {
    Actor::Person
}

/// The readings by AI of these tests, their costs in millionths of a dollar.
const FAILED: ReadingByAi = ReadingByAi {
    id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0501),
    cost: 1_200,
};
const ANSWERED: ReadingByAi = ReadingByAi {
    id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0502),
    cost: 21_400,
};

/// The stores in memory holding the example data and its ten invoices recorded, the unit that
/// writes into them, the time at the venue of the set and the venue, subject to VAT.
struct Given {
    unit: InMemoryWriteUnit<InMemoryPurchasing>,
    ids: IdsInOrder,
    station_time: FixedStationTime,
    venue: InMemoryVenueVat,
}

impl Given {
    fn the_example_data() -> Self {
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(IdsInOrder::default()),
            example_station(),
        );
        let stores = with_the_invoices_recorded(the_example_data());
        Self {
            unit: InMemoryWriteUnit::new(stores, recorder)
                .keeping_invoices_outside_the_journal(InMemoryPurchasing::without_invoices),
            ids: IdsInOrder::default(),
            station_time: FixedStationTime::at(time(NOW), 1),
            venue: InMemoryVenueVat::default(),
        }
    }

    fn add(&self, name: &str, bytes: Vec<u8>) -> Result<Invoice, Refusal<AddInvoiceOutcome>> {
        let ports = AddInvoicePorts {
            writes: &self.unit,
            ids: &self.ids,
            clock: &FixedClock::at(time(NOW)),
        };
        let request = AddInvoiceRequest {
            file_name: name.to_string(),
            bytes,
            actor: the_person(),
        };
        let added = at_once(add_invoice_to_read(ports, request));
        added.unwrap_or_else(|e| panic!("the unit: {e}"))
    }

    /// EX-2041 added from its file.
    fn ex_2041_added(&self) -> Invoice {
        let (name, bytes) = the_file_of_ex_2041();
        self.add(&name, bytes)
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }

    fn keep(
        &self,
        id: InvoiceId,
        answer: Result<InvoiceAsRead, InvoiceReadingFailure>,
        reading: Option<ReadingByAi>,
    ) -> Result<Invoice, Refusal<KeepInvoiceReadingOutcome>> {
        let ports = KeepInvoiceReadingPorts {
            writes: &self.unit,
            ids: &self.ids,
            station_time: &self.station_time,
        };
        let request = KeepInvoiceReadingRequest {
            invoice_id: id,
            answer,
            reading,
            actor: the_person(),
        };
        let kept = at_once(keep_invoice_reading(ports, request));
        kept.unwrap_or_else(|e| panic!("the unit: {e}"))
    }

    /// EX-2041 added and read as the set's answer, to review.
    fn ex_2041_to_review(&self) -> Invoice {
        let added = self.ex_2041_added();
        let read = self.keep(added.id(), Ok(the_answer_for_ex_2041()), Some(ANSWERED));
        read.unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }

    fn list(&self) -> Vec<ListedInvoice> {
        at_once(list_invoices(&self.unit)).unwrap_or_else(|e| panic!("the list: {e}"))
    }

    fn read(&self, id: InvoiceId) -> InvoiceRead {
        let ports = ReadInvoicePorts {
            invoices: &self.unit,
            venue: &self.venue,
            station_time: &self.station_time,
        };
        let read = at_once(read_invoice(ports, id)).unwrap_or_else(|e| panic!("the read: {e}"));
        read.unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }

    fn file(&self, id: InvoiceId) -> Option<InvoiceFile> {
        let read = at_once(read_invoice_file(&self.unit, id));
        read.unwrap_or_else(|e| panic!("the read: {e}")).ok()
    }

    fn correct_ports(&self) -> CorrectInvoicePorts<'_, InMemoryWriteUnit<InMemoryPurchasing>> {
        CorrectInvoicePorts {
            writes: &self.unit,
            station_time: &self.station_time,
        }
    }

    fn change(
        &self,
        id: InvoiceId,
        change: InvoiceChange,
    ) -> Result<Invoice, Refusal<CorrectInvoiceOutcome>> {
        let request = ChangeInvoiceRequest {
            id,
            change,
            actor: the_person(),
        };
        let changed = at_once(change_invoice(self.correct_ports(), request));
        changed.unwrap_or_else(|e| panic!("the unit: {e}"))
    }

    fn correct(
        &self,
        invoice: &Invoice,
        line: usize,
        correction: InvoiceLineCorrection,
    ) -> Result<Invoice, Refusal<CorrectInvoiceOutcome>> {
        let request = CorrectInvoiceLineRequest {
            invoice_id: invoice.id(),
            line_id: invoice.lines()[line].id(),
            correction,
            actor: the_person(),
        };
        let corrected = at_once(correct_invoice_line(self.correct_ports(), request));
        corrected.unwrap_or_else(|e| panic!("the unit: {e}"))
    }

    fn discard(&self, id: InvoiceId) -> Result<(), Refusal<DiscardInvoiceOutcome>> {
        let ports = DiscardInvoicePorts { writes: &self.unit };
        let request = DiscardInvoiceRequest {
            id,
            actor: the_person(),
        };
        let discarded = at_once(discard_invoice(ports, request));
        discarded.unwrap_or_else(|e| panic!("the unit: {e}"))
    }

    fn found(&self, id: InvoiceId) -> Option<Invoice> {
        at_once(self.unit.find_invoice(id)).unwrap_or_else(|e| panic!("the read: {e}"))
    }

    fn assert_nothing_journaled(&self) {
        assert!(
            self.unit.recorded().is_empty(),
            "no entry of the journal is recorded: {:?}",
            self.unit.recorded()
        );
    }
}

fn outcome_of<T: std::fmt::Debug, O>(given: Result<T, Refusal<O>>) -> O {
    match given {
        Ok(value) => panic!("refused, not {value:?}"),
        Err(refusal) => refusal.outcome,
    }
}

// AC1. An invoice added to read.

#[test]
fn cpt_29_1_ac1_the_pdf_of_ex_2041_added_waits_to_be_read_its_file_kept_byte_for_byte_first_in_the_list()
 {
    let given = Given::the_example_data();
    let (name, bytes) = the_file_of_ex_2041();

    let added = given.ex_2041_added();

    assert_eq!(added.state(), &InvoiceState::ToRead { failure: None });
    assert!(added.lines().is_empty(), "nothing is read of it yet");
    let file = given.file(added.id());
    let file = file.unwrap_or_else(|| panic!("its file is kept"));
    assert_eq!(file.bytes(), bytes.as_slice(), "byte for byte");
    assert_eq!(file.name(), name);
    assert_eq!(file.kind(), InvoiceFileKind::Pdf);
    assert_eq!(given.found(added.id()), Some(added.clone()));
    given.assert_nothing_journaled();
    let listed = given.list();
    assert_eq!(listed.len(), 11);
    assert_eq!(listed[0].id, added.id());
    assert_eq!(listed[0].state, InvoiceState::ToRead { failure: None });
}

#[test]
fn cpt_29_1_ac1_bytes_that_are_no_pdf_and_no_image_or_more_than_30_mb_are_refused_and_nothing_is_kept()
 {
    let given = Given::the_example_data();
    let mut too_large = b"%PDF-1.4\n".to_vec();
    too_large.resize(30 * 1024 * 1024 + 1, b' ');

    let not_a_file = given.add(
        "facture.pdf",
        b"Ceci n'est pas une facture exemple.".to_vec(),
    );
    let too_large = given.add("facture.pdf", too_large);

    assert_eq!(outcome_of(not_a_file), AddInvoiceOutcome::FileUnreadable);
    assert_eq!(outcome_of(too_large), AddInvoiceOutcome::FileUnreadable);
    assert_eq!(given.list().len(), 10, "the ten invoices of the set alone");
    given.assert_nothing_journaled();
}

// AC2. What a reading gave, kept.

#[test]
fn cpt_29_1_ac2_the_answer_of_the_set_kept_reads_back_to_review_with_its_figures_and_its_lines() {
    let given = Given::the_example_data();
    let read = given.ex_2041_to_review();

    let InvoiceRead {
        invoice,
        prices_given,
        ..
    } = given.read(read.id());

    assert_eq!(invoice.state(), &InvoiceState::ToReview);
    assert_eq!(invoice.supplier_proposed(), Some("Laiterie exemple"));
    assert_eq!(invoice.number(), Some("EX-2041"));
    assert_eq!(invoice.date(), Some(&day("2026-11-28")));
    let totals = (
        invoice.amount_excluding_vat(),
        invoice.vat(),
        invoice.amount_including_vat(),
    );
    assert_eq!(
        totals,
        (
            Some(&euros(12_610)),
            Some(&euros(694)),
            Some(&euros(13_304))
        )
    );
    assert_eq!(invoice.lines().len(), 4);
    let butter = &invoice.lines()[0];
    assert_eq!(butter.quantity(), Some(&Ratio::from(10)));
    assert_eq!(butter.unit_price(), Some(&euros(960)));
    assert_eq!(butter.amount(), Some(&euros(9600)));
    assert_eq!(butter.vat_rate(), Some(&Ratio::of(55, 10)));
    assert_eq!(
        prices_given[0],
        Ok(euros(960)),
        "at the venue of the set, subject to VAT"
    );
    assert_eq!(invoice.readings(), [ANSWERED]);
    given.assert_nothing_journaled();
}

#[test]
fn cpt_29_1_ac2_a_unit_price_written_9_6o_is_left_empty_and_its_line_gives_no_price() {
    let given = Given::the_example_data();
    let added = given.ex_2041_added();
    let mut answer = the_answer_for_ex_2041();
    answer.lines[0].unit_price = Some("9,6O".to_string());

    let kept = given.keep(added.id(), Ok(answer), Some(ANSWERED));

    assert!(kept.is_ok(), "{kept:?}");
    let read = given.read(added.id());
    assert_eq!(read.invoice.lines()[0].unit_price(), None);
    assert_eq!(read.invoice.lines()[0].amount(), Some(&euros(9600)));
    let outcome = read.prices_given[0]
        .clone()
        .map_err(|refusal| refusal.outcome);
    assert_eq!(
        outcome,
        Err(comptoir_purchasing::LinePriceOutcome::LinePriceMissing)
    );
}

#[test]
fn cpt_29_1_ac2_a_reading_failed_not_an_invoice_before_the_answer_both_kept_and_the_cost_is_the_sum_of_theirs()
 {
    let given = Given::the_example_data();
    let added = given.ex_2041_added();

    let failed = given.keep(
        added.id(),
        Err(InvoiceReadingFailure::NotAnInvoice),
        Some(FAILED),
    );
    let waiting = given
        .list()
        .into_iter()
        .find(|listed| listed.id == added.id());
    let answered = given.keep(added.id(), Ok(the_answer_for_ex_2041()), Some(ANSWERED));

    let failed = failed.unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(
        failed.state(),
        &InvoiceState::ToRead {
            failure: Some(InvoiceReadingFailure::NotAnInvoice)
        }
    );
    assert_eq!(waiting.map(|listed| listed.state), Some(*failed.state()));
    assert!(answered.is_ok(), "{answered:?}");
    let invoice = given.read(added.id()).invoice;
    assert_eq!(invoice.state(), &InvoiceState::ToReview);
    assert_eq!(invoice.readings(), [FAILED, ANSWERED]);
    assert_eq!(invoice.cost(), 22_600);
    given.assert_nothing_journaled();
}

#[test]
fn cpt_29_1_ac2_a_provider_unreachable_or_a_key_missing_adds_no_reading_and_leaves_the_cost() {
    let given = Given::the_example_data();
    let added = given.ex_2041_added();
    let failed = given.keep(
        added.id(),
        Err(InvoiceReadingFailure::NotAnInvoice),
        Some(FAILED),
    );
    let failed = failed.unwrap_or_else(|refusal| panic!("{}", refusal.message));

    for failure in [
        InvoiceReadingFailure::ProviderUnreachable,
        InvoiceReadingFailure::KeyMissing,
    ] {
        let kept = given.keep(added.id(), Err(failure), None);
        let kept = kept.unwrap_or_else(|refusal| panic!("{}", refusal.message));
        assert_eq!(
            kept.state(),
            &InvoiceState::ToRead {
                failure: Some(failure)
            }
        );
        assert_eq!(
            kept.readings(),
            [FAILED],
            "{failure:?}: no reading is added"
        );
        assert_eq!(kept.cost(), 1_200, "{failure:?}: the cost is unchanged");

        let with_a_reading = given.keep(added.id(), Err(failure), Some(ANSWERED));
        assert_eq!(
            outcome_of(with_a_reading),
            KeepInvoiceReadingOutcome::ReadingWithoutAnAnswer,
            "{failure:?}: a message that never reached the provider is no reading"
        );
    }
    assert_eq!(
        KeepInvoiceReadingOutcome::ReadingWithoutAnAnswer.word(),
        "reading_without_an_answer"
    );
    assert_eq!(
        given.found(added.id()).map(|invoice| invoice.cost()),
        Some(failed.cost())
    );
    given.assert_nothing_journaled();
}

#[test]
fn cpt_29_1_ac5_the_butter_read_at_a_venue_not_subject_to_vat_gives_10_13() {
    let mut given = Given::the_example_data();
    given.venue = InMemoryVenueVat::not_subject_to_vat();
    let read = given.ex_2041_to_review();

    let InvoiceRead { prices_given, .. } = given.read(read.id());

    assert_eq!(
        prices_given[0],
        Ok(euros(1013)),
        "9,60 € times 1,055 is 10,128 €"
    );
}

#[test]
fn cpt_29_1_ac2_a_reading_is_kept_on_an_invoice_to_read_alone() {
    let given = Given::the_example_data();
    let read = given.ex_2041_to_review();
    let unknown: InvoiceId = Uuid::from_u128(0xa99).into();

    let again = given.keep(read.id(), Ok(the_answer_for_ex_2041()), Some(FAILED));
    let recorded = given.keep(ex_2033(), Ok(the_answer_for_ex_2041()), None);
    let gone = given.keep(unknown, Ok(the_answer_for_ex_2041()), None);

    assert_eq!(
        outcome_of(again),
        KeepInvoiceReadingOutcome::InvoiceReadAlready
    );
    assert_eq!(
        outcome_of(recorded),
        KeepInvoiceReadingOutcome::InvoiceReadAlready
    );
    assert_eq!(outcome_of(gone), KeepInvoiceReadingOutcome::UnknownInvoice);
    assert_eq!(given.found(read.id()), Some(read), "kept as it was");
}

// AC3. The list.

#[test]
fn cpt_29_1_ac3_the_list_shows_ex_2041_to_review_first_then_the_invoices_recorded_the_latest_first()
{
    let given = Given::the_example_data();
    given.ex_2041_to_review();

    let listed = given.list();

    let numbers: Vec<&str> = listed
        .iter()
        .map(|invoice| invoice.number.as_deref().unwrap_or_default())
        .collect();
    assert_eq!(
        numbers,
        [
            "EX-2041", "EX-2033", "PR-0898", "EX-2026", "EM-1201", "GR-55102", "MX-7702",
            "GR-54870", "CH-331", "EX-2012", "EX-2001"
        ]
    );
    let ex_2033 = &listed[1];
    assert_eq!(ex_2033.supplier_name(), Some("Laiterie exemple"));
    assert_eq!(
        ex_2033.supplier.as_ref().map(|(id, _)| Uuid::from(*id)),
        Some(supplier_id::LAITERIE)
    );
    assert_eq!(ex_2033.date, Some(day("2026-11-17")));
    assert_eq!(ex_2033.line_count, 3);
    assert_eq!(ex_2033.amount_excluding_vat, Some(euros(12_250)));
    assert!(ex_2033.state.is_recorded());
    let ex_2041 = &listed[0];
    assert_eq!(ex_2041.supplier_name(), Some("Laiterie exemple"));
    assert_eq!(ex_2041.line_count, 4);
    assert_eq!(ex_2041.amount_excluding_vat, Some(euros(12_610)));
    assert_eq!(ex_2041.state, InvoiceState::ToReview);
}

// AC4. Corrections and discarding.

#[test]
fn cpt_29_1_ac4_the_date_and_the_butter_corrected_are_kept_and_its_amount_is_checked_again() {
    let given = Given::the_example_data();
    let read = given.ex_2041_to_review();

    let dated = given.change(
        read.id(),
        InvoiceChange {
            date: Some("27/11/2026".to_string()),
            supplier_id: Some(supplier_id::LAITERIE.into()),
            ..InvoiceChange::default()
        },
    );
    let corrected = given.correct(
        &read,
        0,
        InvoiceLineCorrection {
            quantity: Some("10".to_string()),
            unit_price: Some("9,50".to_string()),
            vat_rate: Some("5,5".to_string()),
        },
    );

    assert!(dated.is_ok(), "{dated:?}");
    assert!(corrected.is_ok(), "{corrected:?}");
    let invoice = given.read(read.id()).invoice;
    assert_eq!(invoice.date(), Some(&day("2026-11-27")));
    assert_eq!(invoice.supplier_id(), Some(supplier_id::LAITERIE.into()));
    let butter = &invoice.lines()[0];
    assert_eq!(butter.quantity(), Some(&Ratio::from(10)));
    assert_eq!(butter.unit_price(), Some(&euros(950)));
    assert_eq!(butter.vat_rate(), Some(&Ratio::of(55, 10)));
    assert_eq!(
        butter.amount_agrees(),
        Some(false),
        "10 at 9,50 € is not the 96,00 € printed"
    );
    assert_eq!(invoice.lines()[1], read.lines()[1], "the milk is as read");
    given.assert_nothing_journaled();
}

#[test]
fn cpt_29_1_ac4_a_day_after_today_an_unknown_supplier_an_amount_below_zero_and_a_rate_out_of_bounds_are_refused()
 {
    let given = Given::the_example_data();
    let read = given.ex_2041_to_review();
    let change = |change: InvoiceChange| outcome_of(given.change(read.id(), change));
    let correct =
        |correction: InvoiceLineCorrection| outcome_of(given.correct(&read, 0, correction));
    let invalid = CorrectInvoiceOutcome::Invalid;

    let tomorrow = change(InvoiceChange {
        date: Some("01/12/2026".to_string()),
        ..InvoiceChange::default()
    });
    let unknown_supplier = change(InvoiceChange {
        supplier_id: Some(Uuid::from_u128(0xf99).into()),
        ..InvoiceChange::default()
    });
    let below_zero = change(InvoiceChange {
        amount_excluding_vat: Some("-126,10".to_string()),
        ..InvoiceChange::default()
    });
    let rate_out_of_bounds = correct(InvoiceLineCorrection {
        vat_rate: Some("100".to_string()),
        ..InvoiceLineCorrection::default()
    });
    let no_quantity = correct(InvoiceLineCorrection {
        quantity: Some("0".to_string()),
        ..InvoiceLineCorrection::default()
    });

    assert_eq!(tomorrow, invalid(InvoiceCorrectionOutcome::InvalidDate));
    assert_eq!(tomorrow.word(), "invalid_date");
    assert_eq!(unknown_supplier, CorrectInvoiceOutcome::UnknownSupplier);
    assert_eq!(unknown_supplier.word(), "unknown_supplier");
    let excluding_vat = CorrectedField::Invoice(InvoiceField::AmountExcludingVat);
    assert_eq!(
        below_zero,
        invalid(InvoiceCorrectionOutcome::InvalidAmount(excluding_vat))
    );
    assert_eq!(below_zero.word(), "invalid_amount");
    assert_eq!(
        rate_out_of_bounds,
        invalid(InvoiceCorrectionOutcome::InvalidVatRate)
    );
    assert_eq!(rate_out_of_bounds.word(), "invalid_vat_rate");
    assert_eq!(
        no_quantity,
        invalid(InvoiceCorrectionOutcome::InvalidQuantity)
    );
    assert_eq!(given.found(read.id()), Some(read), "kept as it was");
}

#[test]
fn cpt_29_1_ac4_today_is_the_latest_day_and_an_empty_text_empties_its_field() {
    let given = Given::the_example_data();
    let read = given.ex_2041_to_review();

    let changed = given.change(
        read.id(),
        InvoiceChange {
            date: Some("30 nov. 2026".to_string()),
            vat: Some(" ".to_string()),
            number: Some(" EX-2041 bis ".to_string()),
            ..InvoiceChange::default()
        },
    );

    let changed = changed.unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(changed.date(), Some(&day("2026-11-30")));
    assert_eq!(changed.vat(), None);
    assert_eq!(changed.number(), Some("EX-2041 bis"));
}

#[test]
fn cpt_29_1_ac4_ex_2041_discarded_is_gone_with_its_file_and_a_recorded_invoice_is_neither_changed_nor_discarded()
 {
    let given = Given::the_example_data();
    let read = given.ex_2041_to_review();
    let recorded = given.found(ex_2033());

    let discarded = given.discard(read.id());
    let again = given.discard(read.id());
    let discard_recorded = given.discard(ex_2033());
    let change_recorded = given.change(
        ex_2033(),
        InvoiceChange {
            number: Some("EX-2034".to_string()),
            ..InvoiceChange::default()
        },
    );
    let recorded_invoice = recorded
        .clone()
        .unwrap_or_else(|| panic!("EX-2033 is kept"));
    let correct_recorded = given.correct(
        &recorded_invoice,
        0,
        InvoiceLineCorrection {
            unit_price: Some("9,50".to_string()),
            ..InvoiceLineCorrection::default()
        },
    );

    assert_eq!(discarded, Ok(()));
    assert_eq!(given.found(read.id()), None);
    assert_eq!(given.file(read.id()), None, "its file is gone with it");
    assert_eq!(outcome_of(again), DiscardInvoiceOutcome::UnknownInvoice);
    assert_eq!(
        outcome_of(discard_recorded),
        DiscardInvoiceOutcome::InvoiceRecorded
    );
    assert_eq!(
        outcome_of(change_recorded),
        CorrectInvoiceOutcome::InvoiceRecorded
    );
    let correct_recorded = outcome_of(correct_recorded);
    assert_eq!(correct_recorded, CorrectInvoiceOutcome::InvoiceRecorded);
    assert_eq!(correct_recorded.word(), "invoice_recorded");
    assert_eq!(given.found(ex_2033()), recorded);
    assert!(given.file(ex_2033()).is_some());
    assert_eq!(given.list().len(), 10);
    given.assert_nothing_journaled();
}

// CPT-2 of the acceptance of 0.3.0-rc.1: what a line to link proposes on top of "Relier à un
// article", and the price of the first offer of the article it would create.

/// An article of the set that Laiterie exemple sells nothing of.
fn an_article_without_an_offer_of_laiterie() -> &'static str {
    let set = example_data();
    set.articles
        .iter()
        .find(|article| {
            !set.offers.iter().any(|offer| {
                offer.article_id == article.id && offer.supplier_id == supplier_id::LAITERIE
            })
        })
        .map(|article| article.name)
        .expect("an article Laiterie exemple does not sell")
}

#[test]
fn cpt_2_a_line_whose_proposal_names_an_article_without_an_offer_of_the_supplier_proposes_it() {
    let given = Given::the_example_data();
    let added = given.ex_2041_added();
    let name = an_article_without_an_offer_of_laiterie();
    let mut answer = the_answer_for_ex_2041();
    let proposal = answer.lines[2].proposal.as_mut().expect("its proposal");
    proposal.name = Some(name.to_string());
    let read = given
        .keep(added.id(), Ok(answer), Some(ANSWERED))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    let read = given.read(read.id());

    let Some(LineProposed::Existing { article, pack, .. }) = &read.lines[2].proposed else {
        panic!("the article of the station: {:?}", read.lines[2].proposed);
    };
    assert_eq!(article.name().value(), name);
    let pack = pack.as_ref().expect("the pack the line proposes");
    assert_eq!(pack.size(), &Quantity::of(500, Unit::Gram));
    assert!(
        read.lines[0].proposed.is_none() && read.lines[3].proposed.is_none(),
        "a line linked or left proposes nothing"
    );
}

#[test]
fn recette_0_3_0_rc_2_cpt_27_a_line_of_an_invoice_without_a_supplier_proposes_the_article_of_its_name_whatever_its_case()
 {
    let given = Given::the_example_data();
    let added = given.ex_2041_added();
    let name = an_article_without_an_offer_of_laiterie();
    let mut answer = the_answer_for_ex_2041();
    answer.supplier_proposed = None;
    answer.supplier_written = Some("CREMERIE INCONNUE EXEMPLE".to_string());
    let proposal = answer.lines[2].proposal.as_mut().expect("its proposal");
    proposal.name = Some(name.to_lowercase());
    let read = given
        .keep(added.id(), Ok(answer), Some(ANSWERED))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(read.supplier_id(), None, "no supplier of the station");

    let read = given.read(read.id());

    let Some(LineProposed::Existing { article, pack, .. }) = &read.lines[2].proposed else {
        panic!("the article of the station: {:?}", read.lines[2].proposed);
    };
    assert_eq!(article.name().value(), name);
    assert_eq!(
        pack.as_ref().map(|pack| pack.size().clone()),
        Some(Quantity::of(500, Unit::Gram))
    );
}

#[test]
fn recette_0_3_0_rc_2_cpt_22_a_line_marked_to_create_is_put_back_to_link_and_nothing_is_journaled()
{
    let given = Given::the_example_data();
    let read = given.ex_2041_to_review();
    let mascarpone = read.lines()[2].id();
    let ports = || LinkInvoiceLinePorts {
        writes: &given.unit,
    };
    let request = MarkInvoiceLineToCreateRequest {
        invoice_id: read.id(),
        line_id: mascarpone,
        name: "Mascarpone 40 %".to_string(),
        article_type: ArticleType::Ingredient,
        unit: Unit::Gram,
        pack_size: Quantity::of(500, Unit::Gram),
        pack_name: None,
        note: None,
        variant: None,
        brand: None,
        range: None,
        label: None,
        actor: the_person(),
    };
    at_once(mark_invoice_line_to_create(ports(), request))
        .unwrap_or_else(|e| panic!("the unit: {e}"))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    let unlink = |line_id| UnlinkInvoiceLineRequest {
        invoice_id: read.id(),
        line_id,
        actor: the_person(),
    };
    let unlinked = at_once(unlink_invoice_line(ports(), unlink(mascarpone)))
        .unwrap_or_else(|e| panic!("the unit: {e}"))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    let line = unlinked.line(mascarpone).expect("the mascarpone");
    assert_eq!(line.link(), &InvoiceLineLink::ToLink);
    assert_eq!(given.found(read.id()), Some(unlinked));
    let unknown = at_once(unlink_invoice_line(
        ports(),
        unlink(InvoiceLineId::from(Uuid::nil())),
    ))
    .unwrap_or_else(|e| panic!("the unit: {e}"));
    let Err(refused) = unknown else {
        panic!("a line the invoice lacks is refused");
    };
    assert_eq!(refused.outcome, LinkInvoiceLineOutcome::UnknownInvoiceLine);
    given.assert_nothing_journaled();
}

#[test]
fn cpt_2_a_line_whose_proposal_names_the_article_another_line_creates_proposes_that_line() {
    let given = Given::the_example_data();
    let added = given.ex_2041_added();
    let mut answer = the_answer_for_ex_2041();
    let mut second = answer.lines[2].clone();
    second.label = "MASCARPONE 1KG".to_string();
    let proposal = second.proposal.as_mut().expect("its proposal");
    proposal.name = Some("Mascarpone 40 %".to_string());
    proposal.pack_size = Some("1".to_string());
    proposal.pack_unit = Some("kg".to_string());
    answer.lines.push(second);
    let read = given
        .keep(added.id(), Ok(answer), Some(ANSWERED))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let request = MarkInvoiceLineToCreateRequest {
        invoice_id: read.id(),
        line_id: read.lines()[2].id(),
        name: "Mascarpone 40 %".to_string(),
        article_type: ArticleType::Ingredient,
        unit: Unit::Gram,
        pack_size: Quantity::of(500, Unit::Gram),
        pack_name: None,
        note: None,
        variant: None,
        brand: None,
        range: None,
        label: None,
        actor: the_person(),
    };
    let ports = LinkInvoiceLinePorts {
        writes: &given.unit,
    };
    at_once(mark_invoice_line_to_create(ports, request))
        .unwrap_or_else(|e| panic!("the unit: {e}"))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    let shown = given.read(read.id());

    let Some(LineProposed::CreatedBy {
        line_id,
        article,
        pack,
        ..
    }) = &shown.lines[4].proposed
    else {
        panic!("the line that creates it: {:?}", shown.lines[4].proposed);
    };
    assert_eq!(*line_id, read.lines()[2].id());
    assert_eq!(article.name.value(), "Mascarpone 40 %");
    assert_eq!(
        pack.as_ref().map(|pack| pack.size().clone()),
        Some(Quantity::of(1, Unit::Kilogram))
    );
}

#[test]
fn cpt_2_the_first_offer_of_the_mascarpone_in_a_pot_of_500_g_is_priced_6_80_euros_per_kilogram() {
    let given = Given::the_example_data();
    let read = given.ex_2041_to_review();
    let ports = PriceOfAFirstOfferPorts {
        invoices: &given.unit,
        venue: &given.venue,
    };

    let priced = at_once(price_of_a_first_offer(
        ports,
        read.id(),
        read.lines()[2].id(),
        Unit::Gram,
        Quantity::of(500, Unit::Gram),
    ))
    .unwrap_or_else(|e| panic!("the read: {e}"))
    .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    .expect("a price");

    assert_eq!(priced.unit_price, Some(euros(680)));
    assert_eq!(priced.per, Quantity::of(1, Unit::Kilogram));
}
