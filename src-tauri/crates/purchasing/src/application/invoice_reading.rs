//! The reading of the file of an invoice behind the AI port (CPT-29.2): the file and the names the
//! station knows given to a provider of its choice, which reads what the invoice writes and
//! proposes a supplier and an article beside it; the core reads every number and decides
//! (decisions.md, "The reading of a sheet proposes"). Only the file and the names of the suppliers
//! and of the articles leave the station, never a price, a cost nor a margin.

use std::future::Future;

use comptoir_journal::{Actor, WriteFailure, WriteUnit};
use comptoir_kernel::{IdGenerator, Refusal, StationTime};

use super::article_ports::{ArticleReading, ArticleRepository};
use super::invoice_lines::InvoiceLineMatching;
use super::invoice_ports::{InvoiceListing, InvoiceRepository};
use super::invoices::{
    KeepInvoiceReadingOutcome, KeepInvoiceReadingPorts, KeepInvoiceReadingRequest,
    keep_invoice_reading, unknown_invoice_message,
};
use super::offer_ports::{OfferReading, OfferRepository};
use super::read_articles::list_articles;
use super::read_suppliers::list_suppliers;
use super::supplier_ports::SupplierReading;
use crate::domain::invoice::{Invoice, InvoiceId, InvoiceState, ReadingByAi};
use crate::domain::invoice_as_read::{InvoiceAsRead, InvoiceReadingFailure};
use crate::domain::invoice_file::InvoiceFile;
use crate::domain::variant::in_the_order_shown;

/// The names the reading is given, so that it proposes a supplier and an article as the station
/// names them: their names alone, never a price, a cost nor a margin; and, so that it proposes the
/// variant of a line as the station names it (CPT-20 of the acceptance of 0.3.0-rc.2), the
/// variants of each article that has some, and the ranges and the notes of the offers of each
/// article without variants, which name the variant its offers would go into.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct InvoiceNamesKnown {
    pub suppliers: Vec<String>,
    pub articles: Vec<String>,
    /// The names of the variants of each article that has some, by the article's name.
    pub variants: Vec<(String, Vec<String>)>,
    /// The ranges and the notes of the offers of each article without variants, by its name.
    pub offer_details: Vec<(String, Vec<String>)>,
}

/// What the reading of the file of an invoice gave: what it answered, or why it failed, and the
/// reading by AI it took, kept by the adapter with its model and its tokens, none when no message
/// reached the provider (`key_missing`, `provider_unreachable`, or a file refused before it was
/// sent).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvoiceFileRead {
    pub answer: Result<InvoiceAsRead, InvoiceReadingFailure>,
    pub reading: Option<ReadingByAi>,
}

/// Reads the file of an invoice, a PDF or a photo: through a provider of the station's choice,
/// which reads what the invoice writes and proposes, beside it, the supplier and the article of
/// each line among the names given. The adapter makes the file ready for its provider and keeps
/// each message answered as a reading by AI. A failure is one of `key_missing`, `key_refused`,
/// `no_credit`, `provider_unreachable`, `provider_busy`, `file_unreadable` and `not_an_invoice`.
pub trait InvoiceFileReading: Send + Sync {
    fn read_invoice_file(
        &self,
        file: &InvoiceFile,
        names: &InvoiceNamesKnown,
    ) -> impl Future<Output = InvoiceFileRead> + Send;
}

/// What reading an invoice through the port goes through: the invoices, the suppliers and the
/// articles as they are kept, read outside any unit; the reading; and the write unit, the
/// generator of the identifiers of the lines and the time at the station, which keep what it gave.
pub struct ReadInvoiceFilePorts<'a, L, U, R> {
    pub stored: &'a L,
    pub reading: &'a R,
    pub writes: &'a U,
    pub ids: &'a dyn IdGenerator,
    pub station_time: &'a dyn StationTime,
}

/// The invoice to read, and who reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadInvoiceFileRequest {
    pub invoice_id: InvoiceId,
    pub actor: Actor,
}

/// Reads the file of an invoice to read through the port, with the names of the suppliers and of
/// the articles of the station in the order of their names, then keeps on it what the reading
/// gave, to review or still to read with its failure, and the reading by AI it took
/// (`keep_invoice_reading`). An invoice no longer to read is refused before anything is sent,
/// `invoice_read_already`, one gone `unknown_invoice`. Nothing is journaled.
pub async fn read_invoice_through<L, U, R>(
    ports: ReadInvoiceFilePorts<'_, L, U, R>,
    request: ReadInvoiceFileRequest,
) -> Result<Result<Invoice, Refusal<KeepInvoiceReadingOutcome>>, WriteFailure<U::Error>>
where
    L: InvoiceListing<Error = U::Error>
        + SupplierReading<Error = U::Error>
        + ArticleReading<Error = U::Error>
        + OfferReading<Error = U::Error>,
    U: WriteUnit,
    U::Stores: InvoiceRepository<Error = U::Error>
        + InvoiceLineMatching<Error = U::Error>
        + OfferRepository<Error = U::Error>
        + ArticleRepository<Error = U::Error>,
    R: InvoiceFileReading,
{
    let ReadInvoiceFileRequest { invoice_id, actor } = request;
    let unknown = || {
        Ok(Err(Refusal {
            outcome: KeepInvoiceReadingOutcome::UnknownInvoice,
            message: unknown_invoice_message(invoice_id),
        }))
    };
    let stored = ports.stored;
    let Some(invoice) = stored
        .find_invoice(invoice_id)
        .await
        .map_err(WriteFailure::Failed)?
    else {
        return unknown();
    };
    if !matches!(invoice.state(), InvoiceState::ToRead { .. }) {
        return Ok(Err(Refusal {
            outcome: KeepInvoiceReadingOutcome::InvoiceReadAlready,
            message: "the invoice is read already".to_string(),
        }));
    }
    let Some(file) = stored
        .find_invoice_file(invoice_id)
        .await
        .map_err(WriteFailure::Failed)?
    else {
        return unknown();
    };
    let suppliers = list_suppliers(stored).await.map_err(WriteFailure::Failed)?;
    let articles = list_articles(stored).await.map_err(WriteFailure::Failed)?;
    let every_variant = stored.every_variant().await.map_err(WriteFailure::Failed)?;
    let every_offer = stored
        .every_offer(&ports.station_time.today())
        .await
        .map_err(WriteFailure::Failed)?;
    let mut variants = Vec::new();
    let mut offer_details = Vec::new();
    for article in &articles {
        let name = article.name().value().to_string();
        let of_the_article: Vec<String> = in_the_order_shown(
            every_variant
                .iter()
                .filter(|variant| variant.article_id() == article.id())
                .cloned()
                .collect(),
            None,
        )
        .iter()
        .map(|variant| variant.name().value().to_string())
        .collect();
        if !of_the_article.is_empty() {
            variants.push((name, of_the_article));
            continue;
        }
        let mut details: Vec<String> = Vec::new();
        for offer in every_offer
            .iter()
            .map(|kept| &kept.offer)
            .filter(|offer| offer.article_id() == article.id())
        {
            for detail in [&offer.details().range, &offer.details().note]
                .into_iter()
                .flatten()
            {
                if !details.contains(detail) {
                    details.push(detail.clone());
                }
            }
        }
        if !details.is_empty() {
            offer_details.push((name, details));
        }
    }
    let names = InvoiceNamesKnown {
        suppliers: suppliers
            .iter()
            .map(|supplier| supplier.name().value().to_string())
            .collect(),
        articles: articles
            .iter()
            .map(|article| article.name().value().to_string())
            .collect(),
        variants,
        offer_details,
    };
    let InvoiceFileRead { answer, reading } = ports.reading.read_invoice_file(&file, &names).await;
    let keep = KeepInvoiceReadingPorts {
        writes: ports.writes,
        ids: ports.ids,
        station_time: ports.station_time,
    };
    let request = KeepInvoiceReadingRequest {
        invoice_id,
        answer,
        reading,
        actor,
    };
    keep_invoice_reading(keep, request).await
}
