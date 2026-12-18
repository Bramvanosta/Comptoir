//! The files of the invoices of the set, written by the crate itself until the core has a PDF
//! engine (M4): one A4 page in PDF 1.4, its content stream uncompressed, its text in the standard
//! font Helvetica in WinAnsiEncoding, nothing embedded, no date and no identifier, so that the same
//! set writes the same bytes. They are committed in `invoices/` beside this crate's sources,
//! checked equal to what it writes (tests/invoice_files.rs).

use comptoir_kernel::{Amount, CalendarDay, Ratio, shown_amount_value};

use crate::example_data;
use crate::shapes::{ExampleData, ExampleInvoice, ExampleInvoiceAsRead};

/// The folder of the files, beside this crate's sources.
pub const INVOICES_FOLDER: &str = "invoices";

/// A file of an invoice of the set: its name and its bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleInvoiceFile {
    pub name: &'static str,
    pub bytes: Vec<u8>,
}

/// The files of the ten invoices recorded, in their order, then that of the invoice to read.
pub fn invoice_files() -> Vec<ExampleInvoiceFile> {
    let data = example_data();
    data.invoices
        .iter()
        .map(|invoice| ExampleInvoiceFile {
            name: invoice.file_name,
            bytes: pdf(&page(&data, &printed_recorded(&data, invoice))),
        })
        .chain([ExampleInvoiceFile {
            name: data.invoice_to_read.file_name,
            bytes: pdf(&page(
                &data,
                &printed_to_read(&data.invoice_to_read.as_read),
            )),
        }])
        .collect()
}

/// An invoice as its page prints it: each text as written.
struct Printed {
    supplier: String,
    number: String,
    date: String,
    /// Each line: its label, its quantity, its pack (empty for none), its unit price, its VAT
    /// rate and its amount.
    rows: Vec<[String; 6]>,
    /// Each total: what it is and its amount.
    totals: Vec<[String; 2]>,
}

const EURO: &str = " €";
const PERCENT_SIGN: &str = " %";
const TENTHS_IN_A_PERCENT: i64 = 10;

fn printed_amount(amount: &Amount) -> String {
    // No amount of the set reaches a thousand euros, so none has a group of digits.
    format!("{}{EURO}", shown_amount_value(amount))
}

/// A rate in percent as an invoice prints it: `5,5 %`, `20 %`.
fn printed_rate(rate: &Ratio) -> String {
    let tenths = rate.times(&Ratio::from(TENTHS_IN_A_PERCENT));
    let tenths = tenths.numerator() / tenths.denominator();
    let whole = &tenths / TENTHS_IN_A_PERCENT;
    let tenth = &tenths % TENTHS_IN_A_PERCENT;
    if tenth == 0.into() {
        format!("{whole}{PERCENT_SIGN}")
    } else {
        format!("{whole},{tenth}{PERCENT_SIGN}")
    }
}

/// A day as an invoice prints it: `28/11/2026`.
fn printed_day(day: &CalendarDay) -> String {
    format!("{:02}/{:02}/{}", day.day(), day.month(), day.year())
}

fn supplier_written(data: &ExampleData, invoice: &ExampleInvoice) -> String {
    data.suppliers
        .iter()
        .find(|supplier| supplier.id == invoice.supplier_id)
        .map(|supplier| supplier.name.to_uppercase())
        .expect("an invoice of the set is of a supplier of the set")
}

fn printed_recorded(data: &ExampleData, invoice: &ExampleInvoice) -> Printed {
    let rows = invoice
        .lines
        .iter()
        .map(|line| {
            [
                line.label.to_string(),
                line.quantity.to_string(),
                line.pack_name.unwrap_or_default().to_string(),
                printed_amount(&line.unit_price),
                printed_rate(&line.vat_rate),
                printed_amount(&line.amount),
            ]
        })
        .collect();
    let totals = std::iter::once([
        "Total HT".to_string(),
        printed_amount(&invoice.amount_excluding_vat),
    ])
    .chain(invoice.vat.iter().map(|at_rate| {
        [
            format!("TVA {}", printed_rate(&at_rate.rate)),
            printed_amount(&at_rate.amount),
        ]
    }))
    .chain([[
        "Total TTC".to_string(),
        printed_amount(&invoice.amount_including_vat),
    ]])
    .collect();
    Printed {
        supplier: supplier_written(data, invoice),
        number: invoice.number.to_string(),
        date: printed_day(&invoice.date),
        rows,
        totals,
    }
}

fn printed_to_read(read: &ExampleInvoiceAsRead) -> Printed {
    let rate = read
        .lines
        .first()
        .map_or_else(String::new, |line| line.vat_rate.to_string());
    Printed {
        supplier: read.supplier_written.to_string(),
        number: read.number.to_string(),
        date: read.date.to_string(),
        rows: read
            .lines
            .iter()
            .map(|line| {
                [
                    line.label.to_string(),
                    line.quantity.to_string(),
                    line.pack_name.unwrap_or_default().to_string(),
                    format!("{}{EURO}", line.unit_price),
                    format!("{}{PERCENT_SIGN}", line.vat_rate),
                    format!("{}{EURO}", line.amount),
                ]
            })
            .collect(),
        totals: vec![
            [
                "Total HT".to_string(),
                format!("{}{EURO}", read.amount_excluding_vat),
            ],
            [
                format!("TVA {rate}{PERCENT_SIGN}"),
                format!("{}{EURO}", read.vat),
            ],
            [
                "Total TTC".to_string(),
                format!("{}{EURO}", read.amount_including_vat),
            ],
        ],
    }
}

/// The page, in points from its bottom left corner: A4.
const PAGE_WIDTH: u32 = 595;
const PAGE_HEIGHT: u32 = 842;
const LEFT: u32 = 50;
const RIGHT: u32 = 545;
const HEADER_RIGHT: u32 = 380;
const HEADER_VALUE: u32 = 430;
const TITLE_SIZE: u32 = 18;
const TEXT_SIZE: u32 = 10;
const SMALL_SIZE: u32 = 8;
const ROW_HEIGHT: u32 = 16;
const TABLE_TOP: u32 = 680;
const TOTALS_GAP: u32 = 26;
const FOOTER: u32 = 60;
/// Where each column of a line ends, a figure being aligned on its right, the label and the pack
/// starting at their place.
const QUANTITY_RIGHT: u32 = 330;
const PACK_LEFT: u32 = 340;
const UNIT_PRICE_RIGHT: u32 = 440;
const RATE_RIGHT: u32 = 490;
const THOUSANDTHS: u32 = 1000;

/// What the text of a page draws: a text at a size, from a place or up to one.
enum Place {
    From(u32),
    UpTo(u32),
}

/// The widths of Helvetica, in thousandths of its size, of the characters a figure is written
/// with (its metrics, Adobe's AFM); another character is given the width of a digit.
fn width_of(character: char) -> u32 {
    match character {
        ',' | '.' | ' ' | '/' => 278,
        '-' => 333,
        '%' => 889,
        _ => 556,
    }
}

/// A text of the content stream: its font and size, its place, and the string in WinAnsiEncoding.
fn text(stream: &mut Vec<u8>, (size, place, height): (u32, Place, u32), written: &str) {
    let x = match place {
        Place::From(left) => left * THOUSANDTHS,
        Place::UpTo(right) => {
            right * THOUSANDTHS - written.chars().map(width_of).sum::<u32>() * size
        }
    };
    stream.extend(
        format!(
            "BT /F1 {size} Tf {}.{:03} {height} Td (",
            x / THOUSANDTHS,
            x % THOUSANDTHS
        )
        .bytes(),
    );
    stream.extend(win_ansi(written));
    stream.extend(b") Tj ET\n");
}

/// A text in WinAnsiEncoding, as a literal string writes it: the euro at 0x80, the characters of
/// Latin-1 at their place, a parenthesis and a backslash escaped. The set writes no other.
fn win_ansi(written: &str) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(written.len());
    for character in written.chars() {
        match character {
            '€' => bytes.push(0x80),
            '(' | ')' | '\\' => bytes.extend([b'\\', character as u8]),
            _ => bytes.push(
                u8::try_from(u32::from(character))
                    .ok()
                    .filter(|byte| *byte >= 0x20 && (*byte < 0x7f || *byte >= 0xa0))
                    .unwrap_or_else(|| panic!("{character:?} is not written in WinAnsiEncoding")),
            ),
        }
    }
    bytes
}

/// A rule across the table, at a height.
fn rule(stream: &mut Vec<u8>, height: u32) {
    stream.extend(format!("0.5 w {LEFT} {height} m {RIGHT} {height} l S\n").bytes());
}

/// The content stream of the page of an invoice.
fn page(data: &ExampleData, printed: &Printed) -> Vec<u8> {
    let mut stream = Vec::new();
    let top = PAGE_HEIGHT - 52;
    text(
        &mut stream,
        (TITLE_SIZE, Place::From(LEFT), top),
        &printed.supplier,
    );
    text(
        &mut stream,
        (TITLE_SIZE, Place::From(HEADER_RIGHT), top),
        "FACTURE",
    );
    for (place, (label, value)) in (1..).zip([("N°", &printed.number), ("Date", &printed.date)]) {
        let height = top - 8 - place * ROW_HEIGHT;
        text(
            &mut stream,
            (TEXT_SIZE, Place::From(HEADER_RIGHT), height),
            label,
        );
        text(
            &mut stream,
            (TEXT_SIZE, Place::From(HEADER_VALUE), height),
            value,
        );
    }
    let client = TABLE_TOP + 40;
    text(
        &mut stream,
        (TEXT_SIZE, Place::From(LEFT), client),
        "Client",
    );
    text(
        &mut stream,
        (TEXT_SIZE, Place::From(LEFT + 50), client),
        data.venue.name,
    );
    let headings = [
        "Désignation",
        "Qté",
        "Unité",
        "P.U. HT",
        "TVA",
        "Montant HT",
    ];
    for (place, heading) in column_places().zip(headings) {
        text(&mut stream, (SMALL_SIZE, place, TABLE_TOP), heading);
    }
    rule(&mut stream, TABLE_TOP - 6);
    let mut height = TABLE_TOP - 6;
    for row in &printed.rows {
        height -= ROW_HEIGHT;
        for (place, cell) in column_places().zip(row) {
            if !cell.is_empty() {
                text(&mut stream, (TEXT_SIZE, place, height), cell);
            }
        }
    }
    rule(&mut stream, height - 8);
    height -= TOTALS_GAP;
    for [label, amount] in &printed.totals {
        text(
            &mut stream,
            (TEXT_SIZE, Place::From(HEADER_RIGHT), height),
            label,
        );
        text(&mut stream, (TEXT_SIZE, Place::UpTo(RIGHT), height), amount);
        height -= ROW_HEIGHT;
    }
    text(
        &mut stream,
        (SMALL_SIZE, Place::From(LEFT), FOOTER),
        "Facture fictive, écrite pour les données d'exemple de Comptoir : aucun nom, numéro ni prix n'y est réel.",
    );
    stream
}

/// The place of each column of a line, in the order of its cells.
fn column_places() -> impl Iterator<Item = Place> {
    [
        Place::From(LEFT),
        Place::UpTo(QUANTITY_RIGHT),
        Place::From(PACK_LEFT),
        Place::UpTo(UNIT_PRICE_RIGHT),
        Place::UpTo(RATE_RIGHT),
        Place::UpTo(RIGHT),
    ]
    .into_iter()
}

/// A file of one page in PDF 1.4 around a content stream: the catalog, the tree of pages, the page,
/// its content and its font, then the cross-reference table that gives where each object starts.
fn pdf(content: &[u8]) -> Vec<u8> {
    let objects: [Vec<u8>; 5] = [
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {PAGE_WIDTH} {PAGE_HEIGHT}] /Resources << /Font << /F1 5 0 R >> >> /Contents 4 0 R >>"
        )
        .into_bytes(),
        [
            format!("<< /Length {} >>\nstream\n", content.len()).into_bytes(),
            content.to_vec(),
            b"\nendstream".to_vec(),
        ]
        .concat(),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_vec(),
    ];
    // A comment of four bytes above 127 after the header says the file holds binary data.
    let mut file = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let mut offsets = Vec::with_capacity(objects.len());
    for (number, object) in (1..).zip(&objects) {
        offsets.push(file.len());
        file.extend(format!("{number} 0 obj\n").bytes());
        file.extend(object);
        file.extend(b"\nendobj\n");
    }
    let table = file.len();
    let size = objects.len() + 1;
    file.extend(format!("xref\n0 {size}\n0000000000 65535 f \n").bytes());
    for offset in offsets {
        file.extend(format!("{offset:010} 00000 n \n").bytes());
    }
    file.extend(
        format!("trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{table}\n%%EOF\n").bytes(),
    );
    file
}
