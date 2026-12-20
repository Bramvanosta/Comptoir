//! What a reading by AI answers of the file of an invoice, as written: each figure, day and rate
//! as the invoice prints it, without its unit, and what the reading proposes beside it. The core
//! reads every number into the invoice (`Invoice::read_as`), a figure it cannot read left empty,
//! never guessed (decisions.md, "The reading of a sheet proposes").

use super::invoice_line_proposal::InvoiceLineProposalAsRead;

/// A line of an invoice as a reading answers it. A figure the reading did not find is none.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InvoiceLineAsRead {
    /// The label as printed: `BEURRE DX 82% PLQ 1KG`.
    pub label: String,
    /// The count of packs: `10`.
    pub quantity: Option<String>,
    /// The pack as printed: `plaque`; none when the line prints none.
    pub pack_name: Option<String>,
    /// Excluding VAT: `9,60`.
    pub unit_price: Option<String>,
    /// Excluding VAT: `96,00`.
    pub amount: Option<String>,
    /// In percent: `5,5`.
    pub vat_rate: Option<String>,
    /// The article of the station the reading proposes, by its name; none when it proposes none.
    pub article_proposed: Option<String>,
    /// What the reading proposes to create of the line, each part as printed; none from a reading
    /// that proposes nothing.
    pub proposal: Option<InvoiceLineProposalAsRead>,
}

/// An invoice as a reading answers it: whether the file shows one, what it writes, and what the
/// reading proposes of the station.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InvoiceAsRead {
    /// Whether the file shows an invoice: one that shows none is a failure of its reading,
    /// `not_an_invoice`, never an empty invoice.
    pub is_an_invoice: bool,
    /// The supplier as the invoice writes it: `LAITERIE EXEMPLE`.
    pub supplier_written: Option<String>,
    /// The supplier of the station the reading proposes, by its name.
    pub supplier_proposed: Option<String>,
    pub number: Option<String>,
    /// As written: `28/11/2026`.
    pub date: Option<String>,
    /// Each total as written, without its unit: `126,10`.
    pub amount_excluding_vat: Option<String>,
    pub vat: Option<String>,
    pub amount_including_vat: Option<String>,
    pub lines: Vec<InvoiceLineAsRead>,
}

/// Why the reading of the file of an invoice failed: those of the reading of a sheet, and the
/// file's own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InvoiceReadingFailure {
    /// The reading is off: no key is kept. Nothing was sent.
    KeyMissing,
    /// The provider refused the key.
    KeyRefused,
    /// The account of the key has no credit left.
    NoCredit,
    /// The provider could not be reached: the invoice waits for the network.
    ProviderUnreachable,
    /// The provider is busy for now.
    ProviderBusy,
    /// The file could not be read: nothing the reading made out.
    FileUnreadable,
    /// The file shows no invoice.
    NotAnInvoice,
}

impl InvoiceReadingFailure {
    /// Every failure, in the order they are said.
    pub const ALL: [Self; 7] = [
        Self::KeyMissing,
        Self::KeyRefused,
        Self::NoCredit,
        Self::ProviderUnreachable,
        Self::ProviderBusy,
        Self::FileUnreadable,
        Self::NotAnInvoice,
    ];

    /// Its word on the wire and in a store.
    pub fn word(self) -> &'static str {
        match self {
            Self::KeyMissing => "key_missing",
            Self::KeyRefused => "key_refused",
            Self::NoCredit => "no_credit",
            Self::ProviderUnreachable => "provider_unreachable",
            Self::ProviderBusy => "provider_busy",
            Self::FileUnreadable => "file_unreadable",
            Self::NotAnInvoice => "not_an_invoice",
        }
    }

    /// Whether the reading reached the provider, which answered it: a reading by AI it took, whose
    /// cost counts. A reading never sent, the key missing, or that never reached the provider is
    /// no reading and costs nothing.
    pub fn reached_the_provider(self) -> bool {
        !matches!(self, Self::KeyMissing | Self::ProviderUnreachable)
    }

    /// The failure of a word, as `word` writes it.
    pub fn of_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|failure| failure.word() == word)
    }
}
