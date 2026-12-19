//! The file of a supplier invoice: a PDF or a photo, kept byte for byte with its name and its kind,
//! the proof of each price it gives (decisions.md, "The choices of the tickets of M5", 1).

use comptoir_kernel::{Refusal, fitted_line_of};

/// The most bytes the file of an invoice may have: a PDF of a few pages, or a photo of an iPhone,
/// is a few.
pub const MAXIMUM_INVOICE_FILE_BYTES: usize = 30 * 1024 * 1024;

/// The most characters the name of the file of an invoice keeps, as a file system names it.
pub const MAXIMUM_FILE_NAME_LENGTH: usize = 255;

/// What a file of an invoice is, told by its first bytes, never by its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InvoiceFileKind {
    Pdf,
    Jpeg,
    Png,
    Heic,
    Webp,
}

/// The first bytes of a PDF.
const PDF: &[u8] = b"%PDF-";
/// The first bytes of a JPEG: the start of the image and the next marker.
const JPEG: &[u8] = &[0xFF, 0xD8, 0xFF];
/// The signature of a PNG.
const PNG: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
/// The box of the file type of an ISO media file, after its size, and the brands of HEIF that
/// hold a picture of HEVC, as an iPhone writes them.
const FILE_TYPE_BOX: &[u8] = b"ftyp";
const HEIC_BRANDS: [&[u8]; 8] = [
    b"heic", b"heix", b"hevc", b"hevx", b"heim", b"heis", b"mif1", b"msf1",
];
/// The container of a WebP, and its form.
const RIFF: &[u8] = b"RIFF";
const WEBP: &[u8] = b"WEBP";

impl InvoiceFileKind {
    /// Every kind, in the order they are said.
    pub const ALL: [Self; 5] = [Self::Pdf, Self::Jpeg, Self::Png, Self::Heic, Self::Webp];

    /// The kind the first bytes of a file tell; none for bytes that are no PDF and no image.
    pub fn of(bytes: &[u8]) -> Option<Self> {
        if bytes.starts_with(PDF) {
            return Some(Self::Pdf);
        }
        if bytes.starts_with(JPEG) {
            return Some(Self::Jpeg);
        }
        if bytes.starts_with(PNG) {
            return Some(Self::Png);
        }
        if bytes.get(4..8) == Some(FILE_TYPE_BOX)
            && bytes
                .get(8..12)
                .is_some_and(|brand| HEIC_BRANDS.contains(&brand))
        {
            return Some(Self::Heic);
        }
        if bytes.starts_with(RIFF) && bytes.get(8..12) == Some(WEBP) {
            return Some(Self::Webp);
        }
        None
    }

    /// Its word on the wire and in a store.
    pub fn word(self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Jpeg => "jpeg",
            Self::Png => "png",
            Self::Heic => "heic",
            Self::Webp => "webp",
        }
    }

    /// The kind of a word, as `word` writes it.
    pub fn of_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.word() == word)
    }
}

/// Why a file is not kept as the file of an invoice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InvoiceFileOutcome {
    /// `file_unreadable`: the bytes are no PDF and no image, are empty or more than 30 MB, or the
    /// file has no name.
    FileUnreadable,
}

impl InvoiceFileOutcome {
    /// Its word on the wire.
    pub fn word(self) -> &'static str {
        match self {
            Self::FileUnreadable => "file_unreadable",
        }
    }
}

/// The refusal of a file that cannot be read as an invoice, for `reason`, in French: the screen of
/// the invoices shows it to the person as the core writes it (CPT-29.6), a colon after its narrow
/// space that never breaks.
pub fn invoice_file_unreadable(reason: &str) -> Refusal<InvoiceFileOutcome> {
    Refusal {
        outcome: InvoiceFileOutcome::FileUnreadable,
        message: format!("ce fichier ne peut pas être lu comme une facture\u{202f}: {reason}"),
    }
}

/// The refusal of a file of more than 30 MB, which a shell may say before it reads the file.
pub fn invoice_file_too_large() -> Refusal<InvoiceFileOutcome> {
    invoice_file_unreadable("il dépasse 30\u{a0}Mo")
}

/// The file of an invoice: its name, its kind and its bytes, as they were given.
#[derive(Clone, PartialEq, Eq)]
pub struct InvoiceFile {
    name: String,
    kind: InvoiceFileKind,
    bytes: Vec<u8>,
}

impl std::fmt::Debug for InvoiceFile {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // The bytes are counted, not written: a file is megabytes.
        formatter
            .debug_struct("InvoiceFile")
            .field("name", &self.name)
            .field("kind", &self.kind)
            .field("bytes", &self.bytes.len())
            .finish()
    }
}

impl InvoiceFile {
    /// The file of the bytes given under its name: a PDF or a photo in JPEG, PNG, HEIC or WebP, of
    /// 30 MB at most, its kind read from its first bytes. The name is kept as one line of 255
    /// characters at most. Refused `file_unreadable` otherwise.
    pub fn of(name: &str, bytes: Vec<u8>) -> Result<Self, Refusal<InvoiceFileOutcome>> {
        let (name, kind) = Self::checked(name, &bytes)?;
        Ok(Self { name, kind, bytes })
    }

    /// Whether the bytes given under the name make the file of an invoice, as `of` reads them,
    /// without taking them: the name it keeps and its kind, or why it is refused.
    pub fn checked(
        name: &str,
        bytes: &[u8],
    ) -> Result<(String, InvoiceFileKind), Refusal<InvoiceFileOutcome>> {
        if bytes.is_empty() {
            return Err(invoice_file_unreadable("il est vide"));
        }
        if bytes.len() > MAXIMUM_INVOICE_FILE_BYTES {
            return Err(invoice_file_too_large());
        }
        let Some(kind) = InvoiceFileKind::of(bytes) else {
            return Err(invoice_file_unreadable(
                "ce n'est ni un PDF ni une photo en JPEG, PNG, HEIC ou WebP",
            ));
        };
        let Some(name) = fitted_line_of(name, MAXIMUM_FILE_NAME_LENGTH) else {
            return Err(invoice_file_unreadable("il n'a pas de nom"));
        };
        Ok((name, kind))
    }

    /// The name the file was given under.
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn kind(&self) -> InvoiceFileKind {
        self.kind
    }

    /// The bytes, as they were given.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}
