//! The invoices as the screens ask for them (CPT-29.13): files given to read, by their path or by
//! their bytes, and the list of the invoices with its words.

use serde::{Deserialize, Serialize};
use specta::Type;
use uuid::Uuid;

/// A file given to read as an invoice: by the path of a file the open panel answered, or by its
/// bytes in base 64 with the name of its file, for a file dropped on the window.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum InvoiceFileGiven {
    Path { path: String },
    Bytes { base64: String, name: String },
}

/// The file the core refuses to read as an invoice, by its name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct RefusedFile {
    pub name: String,
}

/// What the list of the invoices keeps: those of the supplier `supplierId`, `null` for every
/// supplier, whose number, supplier or a label of a line holds `search`, whatever its accents,
/// its ligatures and the case of its letters, empty for every invoice.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct InvoiceFilter {
    // Given, `null` or an identifier: never left out.
    #[serde(deserialize_with = "Option::deserialize")]
    #[specta(type = Option<Uuid>)]
    pub supplier_id: Option<Uuid>,
    pub search: String,
}

/// Where an invoice stands, as its row shows it: not read yet (or under way), waiting for the
/// network, failed for another reason, to review, recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ShownInvoiceState {
    ToRead,
    WaitingForTheNetwork,
    Failed,
    ToReview,
    Recorded,
}

/// An invoice as its row shows it, every word written by the core: its title, its number once
/// read, else the name of its file; its supplier, its date (`28 nov. 2026`), its count of lines
/// and its amount (`126,10 €`), each `null` before its reading; what its state says (`À relire, 1
/// ligne à relier`) and what the person can do about it (`Choisis un autre fichier.`), `null` for
/// nothing; whether it is a photo, and whether its reading can be asked again ("Réessayer").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownInvoice {
    pub id: Uuid,
    pub state: ShownInvoiceState,
    pub is_a_photo: bool,
    pub title: String,
    pub supplier_shown: Option<String>,
    pub date_shown: Option<String>,
    pub lines_shown: Option<String>,
    pub amount_shown: Option<String>,
    pub state_shown: String,
    pub hint_shown: Option<String>,
    pub can_retry: bool,
}

/// The invoices kept by the filter, in the order of the list: those to read and to review first,
/// then by date, the latest first; the subtitle of the toolbar, the month of today at the venue
/// with its invoices and those to review (`Novembre, 8 factures, 2 à relire`), and the heading of
/// the column of the amounts, `Montant HT`, or `Montant` at a venue not subject to VAT, whose
/// amounts include it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownInvoices {
    pub subtitle: String,
    pub amount_heading: String,
    pub invoices: Vec<ShownInvoice>,
}
