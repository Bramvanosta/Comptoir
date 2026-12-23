use std::cmp::Ordering;
use std::future::Future;

use chrono::{DateTime, Utc};
use comptoir_kernel::{Amount, CalendarDay, Name, compare_texts};

use crate::domain::article::ArticleId;
use crate::domain::invoice::{Invoice, InvoiceId, InvoiceState};
use crate::domain::invoice_file::{InvoiceFile, InvoiceFileKind};
use crate::domain::supplier::SupplierId;

/// The invoices as a use case writes them, a port of the stores of a write unit. An invoice not
/// recorded is written outside the change journal (decisions.md, "The choices of the tickets of
/// M5", 2): its work marks it so (`Entries::keep_invoice_outside_the_journal`), and the store
/// tells its unit what it changed, so that the unit keeps the invoice alone without an entry: an
/// adapter of a database counts the rows each of its statements changed
/// (`SqliteStores::changed_invoice_rows`), the stores in memory mask their invoices. Its methods
/// name the invoice, so that one type of stores implements the ports of every object.
pub trait InvoiceRepository {
    type Error;

    /// The invoice as it is now, without its file's bytes, kept from any other change until the
    /// unit ends.
    fn find_invoice_for_change(
        &mut self,
        id: InvoiceId,
    ) -> impl Future<Output = Result<Option<Invoice>, Self::Error>>;

    /// Keeps the invoice with its file, both in the same unit: fails when an invoice has its
    /// identifier already.
    fn add_invoice(
        &mut self,
        invoice: &Invoice,
        file: &InvoiceFile,
    ) -> impl Future<Output = Result<(), Self::Error>>;

    /// Keeps the invoice, its readings by AI and its lines in the place of the one that has its
    /// identifier, its file unchanged, and says whether it did: `false` when none has the
    /// identifier.
    fn replace_invoice(
        &mut self,
        invoice: &Invoice,
    ) -> impl Future<Output = Result<bool, Self::Error>>;

    /// Removes the invoice with its file, and says whether it did: `false` when none has the
    /// identifier.
    fn remove_invoice(&mut self, id: InvoiceId) -> impl Future<Output = Result<bool, Self::Error>>;

    /// The recorded invoice of the supplier of this number, as it is kept, character for
    /// character, without its file's bytes; none when the supplier has none (CPT-29.4,
    /// `invoice_already_recorded`).
    fn find_recorded_invoice(
        &mut self,
        supplier_id: SupplierId,
        number: &str,
    ) -> impl Future<Output = Result<Option<Invoice>, Self::Error>>;
}

/// An invoice as the list of the invoices shows it: the name and the kind of its file, when it
/// came, its state, its supplier, its number, its date, its count of lines and of those still to
/// link, its amounts and the labels of its lines, which a search reads (CPT-29.13); never its
/// file's bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedInvoice {
    pub id: InvoiceId,
    pub file_name: String,
    pub file_kind: InvoiceFileKind,
    /// When its file came to the station.
    pub added_at: DateTime<Utc>,
    pub state: InvoiceState,
    /// The supplier of the station, once chosen, with its name.
    pub supplier: Option<(SupplierId, Name)>,
    /// The supplier the reading proposed, by its name, and as the invoice writes it.
    pub supplier_proposed: Option<String>,
    pub supplier_written: Option<String>,
    pub number: Option<String>,
    pub date: Option<CalendarDay>,
    pub line_count: usize,
    /// Its lines still to link, as the invoice's page reads them (`LineMatched::ToLink`): linked
    /// to nothing yet, or to an offer or an article deleted since.
    pub lines_to_link: usize,
    pub amount_excluding_vat: Option<Amount>,
    pub amount_including_vat: Option<Amount>,
    /// The labels of its lines as printed, in the order of its lines.
    pub labels: Vec<String>,
}

impl ListedInvoice {
    /// The name of its supplier as a person reads it: the supplier chosen, else the one the
    /// reading proposed, else the one the invoice writes; none before its reading.
    pub fn supplier_name(&self) -> Option<&str> {
        match &self.supplier {
            Some((_, name)) => Some(name.value()),
            None => self
                .supplier_proposed
                .as_deref()
                .or(self.supplier_written.as_deref()),
        }
    }
}

/// The invoices as a use case reads them outside any write unit. It offers no write.
pub trait InvoiceListing {
    type Error;

    /// The invoice, without its file's bytes.
    fn find_invoice(
        &self,
        id: InvoiceId,
    ) -> impl Future<Output = Result<Option<Invoice>, Self::Error>>;

    /// The file of the invoice, byte for byte, read only when it is asked.
    fn find_invoice_file(
        &self,
        id: InvoiceId,
    ) -> impl Future<Output = Result<Option<InvoiceFile>, Self::Error>>;

    /// Every invoice as the list shows it, in no order that is promised, without reading a file.
    fn list_invoices(&self) -> impl Future<Output = Result<Vec<ListedInvoice>, Self::Error>>;

    /// The invoices recorded dated from one day to the other, both included, each with its lines
    /// and without its file's bytes, in no order that is promised: one read whatever their number,
    /// as the real spending reads them (CPT-29.5).
    fn recorded_invoices_between(
        &self,
        from: &CalendarDay,
        to: &CalendarDay,
    ) -> impl Future<Output = Result<Vec<Invoice>, Self::Error>>;

    /// The invoices still to review that hold the article, a line linked to one of its offers or
    /// to the article itself to gain an offer of it, each with its lines and without its file's
    /// bytes, in no order that is promised: what the sheet of a change of its dose names, each
    /// line checked again in the new unit at its recording (CPT-6, decided on 2026-12-23).
    fn invoices_to_review_holding(
        &self,
        article_id: ArticleId,
    ) -> impl Future<Output = Result<Vec<Invoice>, Self::Error>>;
}

/// Whether the venue is subject to VAT, which Profitability keeps (`Venue::is_subject_to_vat`):
/// a port of Purchasing, so that Purchasing never names Profitability, which the app crate
/// composes as it composes where an article is sold (`ArticleSales`).
pub trait VenueVat {
    type Error;

    fn venue_is_subject_to_vat(&self) -> impl Future<Output = Result<bool, Self::Error>>;
}

/// Where an invoice comes in the list: those to read and to review first, then the recorded ones.
fn place_of(state: &InvoiceState) -> u8 {
    match state {
        InvoiceState::ToRead { .. } | InvoiceState::ToReview => 0,
        InvoiceState::Recorded { .. } => 1,
    }
}

/// Two optional texts in order, none first, then by UTF-16 code unit (`compare_texts`).
fn by_text(first: Option<&str>, second: Option<&str>) -> Ordering {
    match (first, second) {
        (Some(first), Some(second)) => compare_texts(first, second).into(),
        (first, second) => first.is_some().cmp(&second.is_some()),
    }
}

/// The invoices in the order of the list: those to read and to review first, then by date, the
/// latest first, an invoice without a date before one with and two without by when they were
/// added, the latest first, as the list shows that time in place of the date (CPT-17), then by
/// the name of the supplier, then by number, then by identifier as it is written, so that two
/// invoices alike never swap; texts compared by UTF-16 code unit, the same on every machine and
/// on every adapter.
pub fn in_the_order_listed(mut invoices: Vec<ListedInvoice>) -> Vec<ListedInvoice> {
    invoices.sort_by(|first, second| {
        let by_place = place_of(&first.state).cmp(&place_of(&second.state));
        let by_date = || match (&first.date, &second.date) {
            (Some(first), Some(second)) => Ordering::from(second.compare(first)),
            (None, None) => second.added_at.cmp(&first.added_at),
            (first, second) => first.is_some().cmp(&second.is_some()),
        };
        let by_supplier = || by_text(first.supplier_name(), second.supplier_name());
        let by_number = || by_text(first.number.as_deref(), second.number.as_deref());
        let by_id = || compare_texts(&first.id.to_string(), &second.id.to_string()).into();
        by_place
            .then_with(by_date)
            .then_with(by_supplier)
            .then_with(by_number)
            .then_with(by_id)
    });
    invoices
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;
    use uuid::Uuid;

    use super::*;

    fn invoice_to_read(id: u128, added_at_minute: u32) -> ListedInvoice {
        ListedInvoice {
            id: InvoiceId::from(Uuid::from_u128(id)),
            file_name: format!("exemple-{id}.pdf"),
            file_kind: InvoiceFileKind::Pdf,
            added_at: Utc
                .with_ymd_and_hms(2026, 12, 21, 11, added_at_minute, 0)
                .single()
                .unwrap_or_else(|| panic!("a time of the example")),
            state: InvoiceState::ToRead { failure: None },
            supplier: None,
            supplier_proposed: None,
            supplier_written: None,
            number: None,
            date: None,
            line_count: 0,
            lines_to_link: 0,
            amount_excluding_vat: None,
            amount_including_vat: None,
            labels: Vec::new(),
        }
    }

    #[test]
    fn cpt_17_the_invoices_without_a_date_come_the_latest_added_first() {
        let invoices = vec![
            invoice_to_read(1, 2),
            invoice_to_read(2, 9),
            invoice_to_read(3, 5),
        ];

        let ids: Vec<u128> = in_the_order_listed(invoices)
            .iter()
            .map(|invoice| Uuid::from(invoice.id).as_u128())
            .collect();

        assert_eq!(ids, [2, 3, 1]);
    }
}
