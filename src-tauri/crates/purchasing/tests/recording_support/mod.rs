//! What the tests of the recording of an invoice share (CPT-29.4): EX-2041 added, read as the set
//! answers it and its lines matched, its mascarpone marked to create, then recorded through the
//! unit as any other write is composed: the use case gives its writes the source `invoice` itself.
//! Every label, number and figure is an example of a fictional pastry shop.

use comptoir_journal::testing::{FixedClock, InMemoryFailure, InMemoryWriteUnit, at_once};
use comptoir_journal::{Actor, WriteFailure};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{IdGenerator, Quantity, Refusal, Unit};
use comptoir_purchasing::testing::{InMemoryPurchasing, InMemoryVenueVat, an_arrival};
use comptoir_purchasing::{
    AddInvoicePorts, AddInvoiceRequest, ArticleType, ChangeInvoiceRequest,
    CorrectInvoiceLineRequest, CorrectInvoicePorts, DiscardInvoicePorts, DiscardInvoiceRequest,
    Invoice, InvoiceAsRead, InvoiceChange, InvoiceId, InvoiceLineCorrection, InvoiceLineId,
    KeepInvoiceReadingPorts, KeepInvoiceReadingRequest, LeaveInvoiceLineRequest, LineLinkedTo,
    LinkInvoiceLinePorts, LinkInvoiceLineRequest, MarkInvoiceLineToCreateRequest,
    RecordInvoiceOutcome, RecordInvoicePorts, RecordInvoiceRequest, add_invoice_to_read,
    change_invoice, correct_invoice_line, discard_invoice, keep_invoice_reading,
    leave_invoice_line, link_invoice_line, mark_invoice_line_to_create, record_invoice,
};

use super::invoices_support::{the_answer_for_ex_2041, the_file_of_ex_2041};

/// The name of the article EX-2041's mascarpone creates.
pub const MASCARPONE: &str = "Mascarpone 40 %";

/// What a recording answers.
pub type Recorded =
    Result<Result<Invoice, Refusal<RecordInvoiceOutcome>>, WriteFailure<InMemoryFailure>>;

/// The desk an invoice goes through, from its file to its recording: the unit, what gives the
/// identifiers, the time at the venue and the venue.
pub struct Desk<'a> {
    pub unit: &'a InMemoryWriteUnit<InMemoryPurchasing>,
    pub ids: &'a dyn IdGenerator,
    pub station_time: &'a FixedStationTime,
    pub venue: &'a InMemoryVenueVat,
}

impl Desk<'_> {
    /// An invoice added from the file of EX-2041 and read as the reading answers, its lines
    /// matched.
    pub fn read_as(&self, answer: InvoiceAsRead) -> Invoice {
        let (file_name, bytes) = the_file_of_ex_2041();
        let ports = AddInvoicePorts {
            writes: self.unit,
            ids: self.ids,
            clock: &FixedClock::at(an_arrival()),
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
            writes: self.unit,
            ids: self.ids,
            station_time: self.station_time,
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

    /// The invoice read as the answer gives it, its third line, the mascarpone, marked to create
    /// "Mascarpone 40 %", an ingredient dosed in grams, in a pot of 500 g.
    pub fn to_record_as(&self, answer: InvoiceAsRead) -> Invoice {
        let invoice = self.read_as(answer);
        let line = invoice.lines()[2].id();
        self.mark_to_create(&invoice, line)
    }

    /// EX-2041 read as the set answers it, its mascarpone marked to create: as the person
    /// confirms it.
    pub fn ex_2041_to_record(&self) -> Invoice {
        self.to_record_as(the_answer_for_ex_2041())
    }

    /// The line marked to create the mascarpone in a pot of 500 g.
    pub fn mark_to_create(&self, invoice: &Invoice, line: InvoiceLineId) -> Invoice {
        let ports = LinkInvoiceLinePorts { writes: self.unit };
        let request = MarkInvoiceLineToCreateRequest {
            invoice_id: invoice.id(),
            line_id: line,
            name: MASCARPONE.to_string(),
            article_type: ArticleType::Ingredient,
            unit: Unit::Gram,
            pack_size: Quantity::of(500, Unit::Gram),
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
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }

    /// The line linked by the person to an article, the size of its pack the one its pack says.
    pub fn link_to_article(
        &self,
        invoice: &Invoice,
        line: InvoiceLineId,
        article_id: comptoir_purchasing::ArticleId,
    ) -> Invoice {
        let ports = LinkInvoiceLinePorts { writes: self.unit };
        let request = LinkInvoiceLineRequest {
            invoice_id: invoice.id(),
            line_id: line,
            to: LineLinkedTo::Article {
                article_id,
                pack_size: None,
                variant: None,
            },
            actor: Actor::Person,
        };
        at_once(link_invoice_line(ports, request))
            .unwrap_or_else(|e| panic!("the unit: {e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }

    /// The line left by the person.
    pub fn leave(&self, invoice: &Invoice, line: InvoiceLineId) -> Invoice {
        let ports = LinkInvoiceLinePorts { writes: self.unit };
        let request = LeaveInvoiceLineRequest {
            invoice_id: invoice.id(),
            line_id: line,
            actor: Actor::Person,
        };
        at_once(leave_invoice_line(ports, request))
            .unwrap_or_else(|e| panic!("the unit: {e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }

    fn correct_ports(&self) -> CorrectInvoicePorts<'_, InMemoryWriteUnit<InMemoryPurchasing>> {
        CorrectInvoicePorts {
            writes: self.unit,
            station_time: self.station_time,
        }
    }

    /// The invoice corrected as the person types it.
    pub fn change(&self, id: InvoiceId, change: InvoiceChange) -> Invoice {
        let request = ChangeInvoiceRequest {
            id,
            change,
            actor: Actor::Person,
        };
        at_once(change_invoice(self.correct_ports(), request))
            .unwrap_or_else(|e| panic!("the unit: {e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }

    /// The line of the invoice corrected as the person types it.
    pub fn correct_line(
        &self,
        invoice: &Invoice,
        line: InvoiceLineId,
        correction: InvoiceLineCorrection,
    ) -> Invoice {
        let request = CorrectInvoiceLineRequest {
            invoice_id: invoice.id(),
            line_id: line,
            correction,
            actor: Actor::Person,
        };
        at_once(correct_invoice_line(self.correct_ports(), request))
            .unwrap_or_else(|e| panic!("the unit: {e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }

    /// The invoice discarded with its file.
    pub fn discard(&self, id: InvoiceId) {
        let ports = DiscardInvoicePorts { writes: self.unit };
        let request = DiscardInvoiceRequest {
            id,
            actor: Actor::Person,
        };
        at_once(discard_invoice(ports, request))
            .unwrap_or_else(|e| panic!("the unit: {e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    }

    /// The invoice recorded by the person at the station, through the unit as it is composed for
    /// any write, without a source.
    pub fn record(&self, id: InvoiceId) -> Recorded {
        let ports = RecordInvoicePorts {
            writes: self.unit,
            venue: self.venue,
            ids: self.ids,
            station_time: self.station_time,
        };
        let request = RecordInvoiceRequest {
            invoice_id: id,
            actor: Actor::Person,
        };
        at_once(record_invoice(ports, request))
    }
}
