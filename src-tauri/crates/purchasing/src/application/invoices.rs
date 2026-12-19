//! The use cases of an invoice before its recording: add one to read from its file, keep what a
//! reading answered or why it failed, correct its supplier, its number, its date and its amounts,
//! and a line's quantity, unit price and VAT rate, and discard one. Each runs in a write unit and
//! keeps what it writes outside the change journal (decisions.md, "The choices of the tickets of
//! M5", 2); a recorded invoice is never changed nor discarded here, its recording being undone
//! from the journal instead.

use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{Clock, IdGenerator, Refusal, StationTime};

use super::article_ports::ArticleRepository;
use super::invoice_lines::{InvoiceLineMatching, matched};
use super::invoice_ports::InvoiceRepository;
use super::offer_ports::OfferRepository;
use super::supplier_ports::SupplierRepository;
use super::supplier_writes::unknown_supplier_message;
use crate::domain::invoice::{
    Invoice, InvoiceChange, InvoiceCorrectionOutcome, InvoiceId, InvoiceLineCorrection,
    InvoiceLineId, InvoiceState, ReadingByAi,
};
use crate::domain::invoice_as_read::{InvoiceAsRead, InvoiceReadingFailure};
use crate::domain::invoice_file::{InvoiceFile, InvoiceFileOutcome};

/// The message of the refusal of an identifier no invoice has.
pub fn unknown_invoice_message(id: InvoiceId) -> String {
    format!("no invoice has the identifier {id}")
}

/// The end of a work that keeps what it wrote outside the change journal.
pub(super) fn outside_the_journal<R>(entries: &mut Entries, value: R) -> Outcome<R> {
    entries.keep_invoice_outside_the_journal();
    Outcome::Commit(value)
}

pub(super) const INVOICE_RECORDED: &str =
    "the invoice is recorded: undo its recording from the journal to change it";

// Adding an invoice to read.

/// Why adding an invoice is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AddInvoiceOutcome {
    /// `file_unreadable`: the bytes are no PDF and no image, are empty or more than 30 MB.
    FileUnreadable,
}

impl From<InvoiceFileOutcome> for AddInvoiceOutcome {
    fn from(outcome: InvoiceFileOutcome) -> Self {
        match outcome {
            InvoiceFileOutcome::FileUnreadable => Self::FileUnreadable,
        }
    }
}

/// What adding an invoice goes through: the write unit, the generator of identifiers and the
/// clock, whose now is when the file came.
pub struct AddInvoicePorts<'a, U> {
    pub writes: &'a U,
    pub ids: &'a dyn IdGenerator,
    pub clock: &'a dyn Clock,
}

/// A file given to read as an invoice, and who gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddInvoiceRequest {
    pub file_name: String,
    pub bytes: Vec<u8>,
    pub actor: Actor,
}

/// Keeps an invoice to read with its file, byte for byte: nothing read of it yet, and nothing
/// journaled. A file that is no PDF and no image, or of more than 30 MB, is refused
/// `file_unreadable`, before the unit starts, and nothing is kept.
pub async fn add_invoice_to_read<U>(
    ports: AddInvoicePorts<'_, U>,
    request: AddInvoiceRequest,
) -> Result<Result<Invoice, Refusal<AddInvoiceOutcome>>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: InvoiceRepository<Error = U::Error>,
{
    let AddInvoiceRequest {
        file_name,
        bytes,
        actor,
    } = request;
    let request = AddInvoicesRequest {
        files: vec![(file_name, bytes)],
        actor,
    };
    Ok(add_invoices_to_read(ports, request)
        .await?
        .map(|mut invoices| invoices.remove(0))
        .map_err(|refused| refused.refusal))
}

/// Files given together to read as invoices, each by its name and its bytes, and who gives them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddInvoicesRequest {
    pub files: Vec<(String, Vec<u8>)>,
    pub actor: Actor,
}

/// The file of those given together that is refused, by its place among them and its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRefused {
    pub place: usize,
    pub name: String,
    pub refusal: Refusal<AddInvoiceOutcome>,
}

/// Keeps an invoice to read for each file given, in their order, in one unit: all or none, each
/// come now. A file that is no PDF and no image, or of more than 30 MB, is refused
/// `file_unreadable`, naming it, before the unit starts, and nothing is kept; a unit that fails
/// keeps none of them.
pub async fn add_invoices_to_read<U>(
    ports: AddInvoicePorts<'_, U>,
    request: AddInvoicesRequest,
) -> Result<Result<Vec<Invoice>, FileRefused>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: InvoiceRepository<Error = U::Error>,
{
    let AddInvoicesRequest { files, actor } = request;
    let added_at = ports.clock.now();
    let mut kept = Vec::with_capacity(files.len());
    for (place, (name, bytes)) in files.into_iter().enumerate() {
        match InvoiceFile::of(&name, bytes) {
            Ok(file) => {
                let invoice = Invoice::to_read(ports.ids.new_id().into(), &file, added_at);
                kept.push((invoice, file));
            }
            Err(refusal) => {
                let refusal = Refusal {
                    outcome: refusal.outcome.into(),
                    message: refusal.message,
                };
                return Ok(Err(FileRefused {
                    place,
                    name,
                    refusal,
                }));
            }
        }
    }
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        for (invoice, file) in &kept {
            stores.add_invoice(invoice, file).await?;
        }
        Ok(outside_the_journal(entries, ()))
    };
    ports.writes.run(&actor, work).await?;
    Ok(Ok(kept.into_iter().map(|(invoice, _)| invoice).collect()))
}

// Keeping a reading.

/// Why keeping a reading of an invoice is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeepInvoiceReadingOutcome {
    /// `unknown_invoice`: no invoice has the identifier, such as one discarded while it was read.
    UnknownInvoice,
    /// `invoice_read_already`: the invoice is to review or recorded, not to read.
    InvoiceReadAlready,
    /// `reading_without_an_answer`: a reading by AI is given with a failure that never reached
    /// the provider, `provider_unreachable` or `key_missing`: a message never answered is no
    /// reading, and costs nothing.
    ReadingWithoutAnAnswer,
}

impl KeepInvoiceReadingOutcome {
    /// Its word on the wire.
    pub fn word(self) -> &'static str {
        match self {
            Self::UnknownInvoice => "unknown_invoice",
            Self::InvoiceReadAlready => "invoice_read_already",
            Self::ReadingWithoutAnAnswer => "reading_without_an_answer",
        }
    }
}

/// What keeping a reading goes through: the write unit, the generator of the identifiers of the
/// lines, and the time at the station, whose today gives the year of a day read without one.
pub struct KeepInvoiceReadingPorts<'a, U> {
    pub writes: &'a U,
    pub ids: &'a dyn IdGenerator,
    pub station_time: &'a dyn StationTime,
}

/// What the reading of the file of an invoice gave: what it answered, or why it failed, and the
/// reading by AI it took, none when it never reached the provider.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeepInvoiceReadingRequest {
    pub invoice_id: InvoiceId,
    pub answer: Result<InvoiceAsRead, InvoiceReadingFailure>,
    pub reading: Option<ReadingByAi>,
    pub actor: Actor,
}

/// Keeps on an invoice to read what its reading gave: the invoice as the answer reads it, to
/// review, its supplier found by the name proposed and its lines matched (CPT-29.3), or still to
/// read with the failure, a file that shows no invoice failed `not_an_invoice`; and the reading by
/// AI it took, after those it took before, so that its cost adds to theirs. Nothing is journaled.
pub async fn keep_invoice_reading<U>(
    ports: KeepInvoiceReadingPorts<'_, U>,
    request: KeepInvoiceReadingRequest,
) -> Result<Result<Invoice, Refusal<KeepInvoiceReadingOutcome>>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: InvoiceRepository<Error = U::Error>
        + InvoiceLineMatching<Error = U::Error>
        + OfferRepository<Error = U::Error>
        + ArticleRepository<Error = U::Error>,
{
    let KeepInvoiceReadingRequest {
        invoice_id,
        answer,
        reading,
        actor,
    } = request;
    let today = ports.station_time.today();
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let Some(before) = stores.find_invoice_for_change(invoice_id).await? else {
            return Ok(Outcome::Undo(Err(Refusal {
                outcome: KeepInvoiceReadingOutcome::UnknownInvoice,
                message: unknown_invoice_message(invoice_id),
            })));
        };
        if !matches!(before.state(), InvoiceState::ToRead { .. }) {
            return Ok(Outcome::Undo(Err(Refusal {
                outcome: KeepInvoiceReadingOutcome::InvoiceReadAlready,
                message: "the invoice is read already".to_string(),
            })));
        }
        if let (Err(failure), Some(_)) = (&answer, &reading)
            && !failure.reached_the_provider()
        {
            return Ok(Outcome::Undo(Err(Refusal {
                outcome: KeepInvoiceReadingOutcome::ReadingWithoutAnAnswer,
                message: format!(
                    "a reading failed {} never reached the provider: it took no reading by AI",
                    failure.word()
                ),
            })));
        }
        let read = match &answer {
            Ok(answer) => {
                let read = before.read_as(answer, &today, || ports.ids.new_id().into());
                match read.state() {
                    InvoiceState::ToReview => matched(stores, &read).await?,
                    _ => read,
                }
            }
            Err(failure) => before.failed(*failure),
        };
        let read = match reading {
            Some(reading) => read.with_reading(reading),
            None => read,
        };
        if !stores.replace_invoice(&read).await? {
            return Ok(Outcome::Undo(Err(Refusal {
                outcome: KeepInvoiceReadingOutcome::UnknownInvoice,
                message: unknown_invoice_message(invoice_id),
            })));
        }
        Ok(outside_the_journal(entries, Ok(read)))
    };
    ports.writes.run(&actor, work).await
}

// Correcting an invoice and its lines.

/// Why correcting an invoice or one of its lines is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CorrectInvoiceOutcome {
    /// `unknown_invoice`: no invoice has the identifier.
    UnknownInvoice,
    /// `unknown_invoice_line`: the invoice has no line of the identifier.
    UnknownInvoiceLine,
    /// `invoice_recorded`: the invoice is recorded.
    InvoiceRecorded,
    /// `unknown_supplier`: no supplier has the identifier given.
    UnknownSupplier,
    /// A value typed that is refused on its field.
    Invalid(InvoiceCorrectionOutcome),
}

impl CorrectInvoiceOutcome {
    /// Its word on the wire.
    pub fn word(self) -> &'static str {
        match self {
            Self::UnknownInvoice => "unknown_invoice",
            Self::UnknownInvoiceLine => "unknown_invoice_line",
            Self::InvoiceRecorded => "invoice_recorded",
            Self::UnknownSupplier => "unknown_supplier",
            Self::Invalid(outcome) => outcome.word(),
        }
    }
}

/// What correcting an invoice goes through: the write unit, and the time at the station, whose
/// today is the latest day an invoice may be dated.
pub struct CorrectInvoicePorts<'a, U> {
    pub writes: &'a U,
    pub station_time: &'a dyn StationTime,
}

/// The invoice a person corrects, what changes of it, and who changes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeInvoiceRequest {
    pub id: InvoiceId,
    pub change: InvoiceChange,
    pub actor: Actor,
}

/// The line of an invoice a person corrects, what changes of it, and who changes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorrectInvoiceLineRequest {
    pub invoice_id: InvoiceId,
    pub line_id: InvoiceLineId,
    pub correction: InvoiceLineCorrection,
    pub actor: Actor,
}

fn refused<T>(
    outcome: CorrectInvoiceOutcome,
    message: String,
) -> Outcome<Result<T, Refusal<CorrectInvoiceOutcome>>> {
    Outcome::Undo(Err(Refusal { outcome, message }))
}

fn invalid(refusal: Refusal<InvoiceCorrectionOutcome>) -> Refusal<CorrectInvoiceOutcome> {
    Refusal {
        outcome: CorrectInvoiceOutcome::Invalid(refusal.outcome),
        message: refusal.message,
    }
}

/// The invoice read for a change, or the refusal of an identifier no invoice has, or of a recorded
/// invoice.
async fn not_recorded<S: InvoiceRepository>(
    stores: &mut S,
    id: InvoiceId,
) -> Result<Result<Invoice, Refusal<CorrectInvoiceOutcome>>, S::Error> {
    let Some(invoice) = stores.find_invoice_for_change(id).await? else {
        return Ok(Err(Refusal {
            outcome: CorrectInvoiceOutcome::UnknownInvoice,
            message: unknown_invoice_message(id),
        }));
    };
    if invoice.state().is_recorded() {
        return Ok(Err(Refusal {
            outcome: CorrectInvoiceOutcome::InvoiceRecorded,
            message: INVOICE_RECORDED.to_string(),
        }));
    }
    Ok(Ok(invoice))
}

/// Keeps the invoice changed, or the refusal of an identifier no invoice has any longer.
async fn kept<S: InvoiceRepository>(
    stores: &mut S,
    entries: &mut Entries,
    changed: Invoice,
) -> Result<Outcome<Result<Invoice, Refusal<CorrectInvoiceOutcome>>>, S::Error> {
    if !stores.replace_invoice(&changed).await? {
        let message = unknown_invoice_message(changed.id());
        return Ok(refused(CorrectInvoiceOutcome::UnknownInvoice, message));
    }
    Ok(outside_the_journal(entries, Ok(changed)))
}

/// Corrects the supplier, the number, the date and the amounts of an invoice not recorded, each
/// read as typed: a day after today at the venue is refused `invalid_date`, a supplier the station
/// does not have `unknown_supplier`, an amount below zero `invalid_amount`. Another supplier chosen
/// matches every line again, the person's links among them (CPT-29.3). Nothing is journaled.
pub async fn change_invoice<U>(
    ports: CorrectInvoicePorts<'_, U>,
    request: ChangeInvoiceRequest,
) -> Result<Result<Invoice, Refusal<CorrectInvoiceOutcome>>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: InvoiceRepository<Error = U::Error>
        + SupplierRepository<Error = U::Error>
        + InvoiceLineMatching<Error = U::Error>
        + OfferRepository<Error = U::Error>
        + ArticleRepository<Error = U::Error>,
{
    let ChangeInvoiceRequest { id, change, actor } = request;
    let today = ports.station_time.today();
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let before = match not_recorded(stores, id).await? {
            Ok(before) => before,
            Err(refusal) => return Ok(Outcome::Undo(Err(refusal))),
        };
        if let Some(supplier_id) = change.supplier_id
            && stores
                .find_supplier_for_change(supplier_id)
                .await?
                .is_none()
        {
            let message = unknown_supplier_message(supplier_id);
            return Ok(refused(CorrectInvoiceOutcome::UnknownSupplier, message));
        }
        let changed = match before.changed_by(&change, &today) {
            Ok(changed) => changed,
            Err(refusal) => return Ok(Outcome::Undo(Err(invalid(refusal)))),
        };
        let another_supplier = change
            .supplier_id
            .is_some_and(|supplier_id| before.supplier_id() != Some(supplier_id));
        let changed = if another_supplier && changed.state() == &InvoiceState::ToReview {
            matched(stores, &changed).await?
        } else {
            changed
        };
        kept(stores, entries, changed).await
    };
    ports.writes.run(&actor, work).await
}

/// Corrects the quantity, the unit price and the VAT rate of a line of an invoice not recorded,
/// each read as typed: a quantity not above zero is refused `invalid_quantity`, a price below
/// zero `invalid_amount`, a rate out of its bounds `invalid_vat_rate`. The amount printed stays,
/// checked again against them. Nothing is journaled.
pub async fn correct_invoice_line<U>(
    ports: CorrectInvoicePorts<'_, U>,
    request: CorrectInvoiceLineRequest,
) -> Result<Result<Invoice, Refusal<CorrectInvoiceOutcome>>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: InvoiceRepository<Error = U::Error>,
{
    let CorrectInvoiceLineRequest {
        invoice_id,
        line_id,
        correction,
        actor,
    } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let before = match not_recorded(stores, invoice_id).await? {
            Ok(before) => before,
            Err(refusal) => return Ok(Outcome::Undo(Err(refusal))),
        };
        match before.line_corrected(line_id, &correction) {
            None => Ok(refused(
                CorrectInvoiceOutcome::UnknownInvoiceLine,
                format!("the invoice has no line of the identifier {line_id}"),
            )),
            Some(Err(refusal)) => Ok(Outcome::Undo(Err(invalid(refusal)))),
            Some(Ok(changed)) => kept(stores, entries, changed).await,
        }
    };
    ports.writes.run(&actor, work).await
}

// Discarding an invoice.

/// Why discarding an invoice is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DiscardInvoiceOutcome {
    /// `unknown_invoice`: no invoice has the identifier.
    UnknownInvoice,
    /// `invoice_recorded`: the invoice is recorded, which its undo takes back instead.
    InvoiceRecorded,
}

/// What discarding an invoice goes through: the write unit.
pub struct DiscardInvoicePorts<'a, U> {
    pub writes: &'a U,
}

/// The invoice a person discards, and who discards it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscardInvoiceRequest {
    pub id: InvoiceId,
    pub actor: Actor,
}

/// Removes an invoice not recorded with its file. Nothing is journaled: nothing of the purchases
/// was written.
pub async fn discard_invoice<U>(
    ports: DiscardInvoicePorts<'_, U>,
    request: DiscardInvoiceRequest,
) -> Result<Result<(), Refusal<DiscardInvoiceOutcome>>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: InvoiceRepository<Error = U::Error>,
{
    let DiscardInvoiceRequest { id, actor } = request;
    let unknown = || {
        Outcome::Undo(Err(Refusal {
            outcome: DiscardInvoiceOutcome::UnknownInvoice,
            message: unknown_invoice_message(id),
        }))
    };
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let Some(before) = stores.find_invoice_for_change(id).await? else {
            return Ok(unknown());
        };
        if before.state().is_recorded() {
            return Ok(Outcome::Undo(Err(Refusal {
                outcome: DiscardInvoiceOutcome::InvoiceRecorded,
                message: INVOICE_RECORDED.to_string(),
            })));
        }
        if !stores.remove_invoice(id).await? {
            return Ok(unknown());
        }
        Ok(outside_the_journal(entries, Ok(())))
    };
    ports.writes.run(&actor, work).await
}
