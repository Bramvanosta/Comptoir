use comptoir_kernel::{Amount, Refusal};

use super::invoice_ports::{InvoiceListing, ListedInvoice, VenueVat, in_the_order_listed};
use super::invoices::unknown_invoice_message;
use crate::domain::invoice::{Invoice, InvoiceId, LinePriceOutcome};
use crate::domain::invoice_file::InvoiceFile;

/// Why reading an invoice is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReadInvoiceOutcome {
    /// `unknown_invoice`: no invoice has the identifier.
    UnknownInvoice,
}

fn unknown_invoice(id: InvoiceId) -> Refusal<ReadInvoiceOutcome> {
    Refusal {
        outcome: ReadInvoiceOutcome::UnknownInvoice,
        message: unknown_invoice_message(id),
    }
}

/// Every invoice, in the order of the list (`in_the_order_listed`): those to read and to review
/// first, then by date, the latest first, then by the name of the supplier, then by number. One
/// read, which reads no file.
pub async fn list_invoices<L: InvoiceListing>(
    invoices: &L,
) -> Result<Vec<ListedInvoice>, L::Error> {
    Ok(in_the_order_listed(invoices.list_invoices().await?))
}

/// What reading an invoice goes through, outside any unit: the invoices, and whether the venue is
/// subject to VAT, which the price of each line follows.
pub struct ReadInvoicePorts<'a, L, V> {
    pub invoices: &'a L,
    pub venue: &'a V,
}

/// An invoice as it is read, with the price of one pack each of its lines gives at the venue, in
/// the order of its lines, or why the line gives none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvoiceRead {
    pub invoice: Invoice,
    pub prices_given: Vec<Result<Amount, Refusal<LinePriceOutcome>>>,
}

/// The invoice, without its file's bytes, and the price each line gives at the venue: excluding
/// VAT at a venue subject to VAT, including it at one that is not
/// (`InvoiceLine::price_given`).
pub async fn read_invoice<L, V>(
    ports: ReadInvoicePorts<'_, L, V>,
    id: InvoiceId,
) -> Result<Result<InvoiceRead, Refusal<ReadInvoiceOutcome>>, L::Error>
where
    L: InvoiceListing,
    V: VenueVat<Error = L::Error>,
{
    let Some(invoice) = ports.invoices.find_invoice(id).await? else {
        return Ok(Err(unknown_invoice(id)));
    };
    let subject_to_vat = ports.venue.venue_is_subject_to_vat().await?;
    let prices_given = invoice
        .lines()
        .iter()
        .map(|line| line.price_given(subject_to_vat))
        .collect();
    Ok(Ok(InvoiceRead {
        invoice,
        prices_given,
    }))
}

/// The file of the invoice, byte for byte, with its name and its kind.
pub async fn read_invoice_file<L: InvoiceListing>(
    invoices: &L,
    id: InvoiceId,
) -> Result<Result<InvoiceFile, Refusal<ReadInvoiceOutcome>>, L::Error> {
    Ok(invoices
        .find_invoice_file(id)
        .await?
        .ok_or_else(|| unknown_invoice(id)))
}
