//! The reading of the file of an invoice behind the AI port (CPT-29.2 AC2), through the in-memory
//! double of the port, on the stores of Purchasing holding the example data: EX-2041 read as the
//! set answers it is to review as CPT-29.1 reads that answer, and its reading by AI is kept with
//! it. Every name and figure is an example of a fictional pastry shop.

mod invoices_support;
mod support;

use std::sync::Arc;

use comptoir_example_data::example_data;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit, at_once};
use comptoir_journal::{Actor, ChangeRecorder};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Amount, Refusal};
use comptoir_purchasing::testing::{InMemoryPurchasing, ScriptedInvoiceReading, day};
use comptoir_purchasing::{
    AddInvoicePorts, AddInvoiceRequest, DiscardInvoicePorts, DiscardInvoiceRequest, Invoice,
    InvoiceFile, InvoiceFileKind, InvoiceFileRead, InvoiceFileReading, InvoiceId, InvoiceListing,
    InvoiceNamesKnown, InvoiceReadingFailure, InvoiceState, KeepInvoiceReadingOutcome,
    KeepInvoiceReadingPorts, KeepInvoiceReadingRequest, ReadInvoiceFilePorts,
    ReadInvoiceFileRequest, ReadingByAi, add_invoice_to_read, discard_invoice,
    keep_invoice_reading, read_invoice_through,
};
use invoices_support::{the_answer_for_ex_2041, the_file_of_ex_2041, with_the_invoices_recorded};
use support::the_example_data;
use uuid::Uuid;

/// The morning of 30 November 2026, the set's today, at the venue one hour ahead of UTC.
const NOW: &str = "2026-11-30T08:30:00Z";

/// The reading by AI the double took, its cost in millionths of a dollar: an example.
const READING: ReadingByAi = ReadingByAi {
    id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0601),
    cost: 21_576,
};

struct Given {
    unit: InMemoryWriteUnit<InMemoryPurchasing>,
    ids: IdsInOrder,
    station_time: FixedStationTime,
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
        }
    }

    fn ex_2041_added(&self) -> Invoice {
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
        let added = at_once(add_invoice_to_read(ports, request));
        added
            .unwrap_or_else(|e| panic!("the unit: {e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }

    fn read_through(
        &self,
        reading: &impl InvoiceFileReading,
        id: InvoiceId,
    ) -> Result<Invoice, Refusal<KeepInvoiceReadingOutcome>> {
        let ports = ReadInvoiceFilePorts {
            stored: &self.unit,
            reading,
            writes: &self.unit,
            ids: &self.ids,
            station_time: &self.station_time,
        };
        let request = ReadInvoiceFileRequest {
            invoice_id: id,
            actor: Actor::Person,
        };
        let read = at_once(read_invoice_through(ports, request));
        read.unwrap_or_else(|e| panic!("the unit: {e}"))
    }

    /// Every invoice kept, whole.
    fn every_invoice(&self) -> Vec<Invoice> {
        at_once(self.unit.list_invoices())
            .unwrap_or_else(|e| panic!("the read: {e}"))
            .iter()
            .map(|listed| self.found(listed.id))
            .collect()
    }

    fn found(&self, id: InvoiceId) -> Invoice {
        at_once(self.unit.find_invoice(id))
            .unwrap_or_else(|e| panic!("the read: {e}"))
            .expect("the invoice")
    }
}

/// The reading by AI another reading of the same invoice took: an example.
const READ_ELSEWHERE: ReadingByAi = ReadingByAi {
    id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0602),
    cost: 19_830,
};

/// What happens to the invoice while its file is with the provider.
#[derive(Clone, Copy)]
enum Meanwhile {
    /// A person discards it.
    Discarded,
    /// Another reading of it ends first, its answer kept.
    ReadElsewhere,
}

/// A double of the port that, while its message is out, lets the invoice change in the same
/// stores, then answers the set's answer with the reading by AI it took, `READING`. The change is
/// made at once, the in-memory unit holding its lock across no await.
struct ChangedDuringTheCall<'a> {
    given: &'a Given,
    invoice: InvoiceId,
    meanwhile: Meanwhile,
}

impl InvoiceFileReading for ChangedDuringTheCall<'_> {
    async fn read_invoice_file(
        &self,
        _file: &InvoiceFile,
        _names: &InvoiceNamesKnown,
    ) -> InvoiceFileRead {
        match self.meanwhile {
            Meanwhile::Discarded => {
                let ports = DiscardInvoicePorts {
                    writes: &self.given.unit,
                };
                let request = DiscardInvoiceRequest {
                    id: self.invoice,
                    actor: Actor::Person,
                };
                at_once(discard_invoice(ports, request))
                    .unwrap_or_else(|e| panic!("the unit: {e}"))
                    .unwrap_or_else(|refusal| panic!("{}", refusal.message));
            }
            Meanwhile::ReadElsewhere => {
                let ports = KeepInvoiceReadingPorts {
                    writes: &self.given.unit,
                    ids: &self.given.ids,
                    station_time: &self.given.station_time,
                };
                let request = KeepInvoiceReadingRequest {
                    invoice_id: self.invoice,
                    answer: Ok(the_answer_for_ex_2041()),
                    reading: Some(READ_ELSEWHERE),
                    actor: Actor::Person,
                };
                at_once(keep_invoice_reading(ports, request))
                    .unwrap_or_else(|e| panic!("the unit: {e}"))
                    .unwrap_or_else(|refusal| panic!("{}", refusal.message));
            }
        }
        InvoiceFileRead {
            answer: Ok(the_answer_for_ex_2041()),
            reading: Some(READING),
        }
    }
}

fn euros(cents: i64) -> Amount {
    Amount::of_cents(cents)
}

#[test]
fn cpt_29_2_ac2_ex_2041_read_through_the_double_is_to_review_with_its_reading_kept() {
    let given = Given::the_example_data();
    let added = given.ex_2041_added();
    let reading = ScriptedInvoiceReading::answering(InvoiceFileRead {
        answer: Ok(the_answer_for_ex_2041()),
        reading: Some(READING),
    });

    let read = given
        .read_through(&reading, added.id())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    assert_eq!(read, given.found(added.id()), "kept as it is given back");
    assert_eq!(read.state(), &InvoiceState::ToReview);
    assert_eq!(read.supplier_written(), Some("LAITERIE EXEMPLE"));
    assert_eq!(read.supplier_proposed(), Some("Laiterie exemple"));
    assert_eq!(read.number(), Some("EX-2041"));
    assert_eq!(read.date(), Some(&day("2026-11-28")));
    let totals = (
        read.amount_excluding_vat(),
        read.vat(),
        read.amount_including_vat(),
    );
    assert_eq!(
        totals,
        (
            Some(&euros(12_610)),
            Some(&euros(694)),
            Some(&euros(13_304))
        )
    );
    assert_eq!(read.lines().len(), 4);
    assert_eq!(read.lines()[0].unit_price(), Some(&euros(960)));
    assert_eq!(read.readings(), [READING]);
}

#[test]
fn cpt_29_2_ac2_the_double_is_given_the_file_kept_and_the_names_of_the_station_alone() {
    let given = Given::the_example_data();
    let added = given.ex_2041_added();
    let reading = ScriptedInvoiceReading::answering(InvoiceFileRead {
        answer: Ok(the_answer_for_ex_2041()),
        reading: Some(READING),
    });

    given
        .read_through(&reading, added.id())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    let given_to_it = reading.given();
    assert_eq!(given_to_it.len(), 1, "one reading");
    let (file, names) = &given_to_it[0];
    let (name, bytes) = the_file_of_ex_2041();
    assert_eq!(file.name(), name);
    assert_eq!(file.kind(), InvoiceFileKind::Pdf);
    assert_eq!(file.bytes(), bytes.as_slice(), "byte for byte");
    let set = example_data();
    let mut suppliers: Vec<&str> = set.suppliers.iter().map(|s| s.name).collect();
    let mut articles: Vec<&str> = set.articles.iter().map(|a| a.name).collect();
    let mut sent_suppliers: Vec<&str> = names.suppliers.iter().map(String::as_str).collect();
    let mut sent_articles: Vec<&str> = names.articles.iter().map(String::as_str).collect();
    for list in [
        &mut suppliers,
        &mut articles,
        &mut sent_suppliers,
        &mut sent_articles,
    ] {
        list.sort_unstable();
    }
    assert_eq!((suppliers.len(), articles.len()), (6, 17));
    assert_eq!(sent_suppliers, suppliers);
    assert_eq!(sent_articles, articles);
}

#[test]
fn cpt_29_2_ac2_a_failure_is_kept_still_to_read_and_an_invoice_read_already_sends_nothing() {
    let given = Given::the_example_data();
    let added = given.ex_2041_added();
    let not_an_invoice = ScriptedInvoiceReading::answering(InvoiceFileRead {
        answer: Err(InvoiceReadingFailure::NotAnInvoice),
        reading: Some(READING),
    });

    let failed = given
        .read_through(&not_an_invoice, added.id())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    assert_eq!(
        failed.state(),
        &InvoiceState::ToRead {
            failure: Some(InvoiceReadingFailure::NotAnInvoice)
        }
    );
    assert_eq!(failed.readings(), [READING]);

    let answered = ScriptedInvoiceReading::answering(InvoiceFileRead {
        answer: Ok(the_answer_for_ex_2041()),
        reading: Some(READING),
    });
    given
        .read_through(&answered, added.id())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let again = given.read_through(&answered, added.id());
    let gone = given.read_through(&answered, InvoiceId::from(Uuid::from_u128(7)));

    assert_eq!(
        again.map_err(|refusal| refusal.outcome),
        Err(KeepInvoiceReadingOutcome::InvoiceReadAlready)
    );
    assert_eq!(
        gone.map_err(|refusal| refusal.outcome),
        Err(KeepInvoiceReadingOutcome::UnknownInvoice)
    );
    assert_eq!(answered.given().len(), 1, "nothing sent for either");
}

#[test]
fn cpt_29_2_ac2_an_invoice_discarded_during_the_call_is_refused_its_reading_on_no_invoice() {
    let given = Given::the_example_data();
    let added = given.ex_2041_added();
    let before = given.every_invoice();
    let reading = ChangedDuringTheCall {
        given: &given,
        invoice: added.id(),
        meanwhile: Meanwhile::Discarded,
    };

    let read = given.read_through(&reading, added.id());

    assert_eq!(
        read.map_err(|refusal| refusal.outcome),
        Err(KeepInvoiceReadingOutcome::UnknownInvoice)
    );
    // The adapter kept `READING` in the ledger of the readings before it answered: spent, it
    // stays there, and no invoice names it.
    let after = given.every_invoice();
    assert_eq!(after.len(), before.len() - 1, "discarded");
    assert!(after.iter().all(|invoice| invoice.id() != added.id()));
    assert!(
        after
            .iter()
            .all(|invoice| !invoice.readings().contains(&READING)),
        "the reading on no invoice"
    );
}

#[test]
fn cpt_29_2_ac2_an_invoice_read_during_the_call_keeps_the_first_reading_alone() {
    let given = Given::the_example_data();
    let added = given.ex_2041_added();
    let reading = ChangedDuringTheCall {
        given: &given,
        invoice: added.id(),
        meanwhile: Meanwhile::ReadElsewhere,
    };

    let read = given.read_through(&reading, added.id());

    assert_eq!(
        read.map_err(|refusal| refusal.outcome),
        Err(KeepInvoiceReadingOutcome::InvoiceReadAlready)
    );
    let kept = given.found(added.id());
    assert_eq!(kept.state(), &InvoiceState::ToReview);
    // `READING`, kept in the ledger as spent, is on no invoice: the invoice names the reading
    // that read it first alone, and its cost is that one's.
    assert_eq!(kept.readings(), [READ_ELSEWHERE]);
    let all = given.every_invoice();
    assert!(
        all.iter()
            .all(|invoice| !invoice.readings().contains(&READING)),
        "the reading on no invoice"
    );
}
