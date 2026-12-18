//! The files of the invoices of the set, written by the crate: one page in PDF 1.4, an uncompressed
//! content stream and the standard font Helvetica, nothing embedded, each equal to the file
//! committed beside the crate's sources. CPT-29.11 AC2.

use std::path::{Path, PathBuf};

use comptoir_example_data::{ExampleInvoiceFile, INVOICES_FOLDER, example_data, invoice_files};
use comptoir_kernel::Amount;

/// Set to write the files again; then read their difference and commit them.
const UPDATE: &str = "COMPTOIR_UPDATE_SNAPSHOTS";

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(INVOICES_FOLDER)
}

fn file_named<'files>(files: &'files [ExampleInvoiceFile], name: &str) -> &'files [u8] {
    files
        .iter()
        .find(|file| file.name == name)
        .map(|file| file.bytes.as_slice())
        .unwrap_or_else(|| panic!("the crate writes no file {name}"))
}

#[test]
fn cpt_29_11_ac2_writes_the_eleven_files_of_the_set_each_equal_to_the_file_committed() {
    let files = invoice_files();
    if std::env::var_os(UPDATE).is_some() {
        std::fs::create_dir_all(folder()).expect("the folder of the invoices");
        for file in &files {
            std::fs::write(folder().join(file.name), &file.bytes).expect("the file is written");
        }
    }
    let data = example_data();
    let expected: Vec<&str> = data
        .invoices
        .iter()
        .map(|invoice| invoice.file_name)
        .chain([data.invoice_to_read.file_name])
        .collect();
    let mut committed: Vec<String> = std::fs::read_dir(folder())
        .expect("the folder of the invoices")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .into_string()
                .expect("a name")
        })
        .collect();
    committed.sort();
    let mut names = expected.clone();
    names.sort_unstable();

    assert_eq!(
        files.iter().map(|file| file.name).collect::<Vec<_>>(),
        expected
    );
    assert_eq!(
        committed, names,
        "the folder holds the files of the set alone"
    );
    for file in &files {
        let on_disk = std::fs::read(folder().join(file.name)).expect("the file committed");
        assert!(
            on_disk == file.bytes,
            "{} differs from what the crate writes: if the change is wanted, write it again with `{UPDATE}=1 cargo test -p comptoir-example-data --test invoice_files` in src-tauri/, then read its difference and commit it",
            file.name
        );
    }
}

/// Where a text is in bytes, from a place on.
fn find(bytes: &[u8], text: &str, from: usize) -> Option<usize> {
    bytes
        .get(from..)?
        .windows(text.len())
        .position(|window| window == text.as_bytes())
        .map(|at| at + from)
}

/// The content stream of a file: between `stream` and `endstream`.
fn content_stream(bytes: &[u8]) -> &[u8] {
    let start = find(bytes, "stream\n", 0).expect("a stream") + "stream\n".len();
    let end = find(bytes, "\nendstream", start).expect("its end");
    &bytes[start..end]
}

/// A byte of WinAnsiEncoding as a character: the euro at 0x80, Latin-1 elsewhere, the only ones
/// the set writes.
fn win_ansi(byte: u8) -> char {
    match byte {
        0x80 => '€',
        _ => char::from(byte),
    }
}

/// The strings of a content stream, each literal `( )` read with its escapes, in their order.
fn strings_of(stream: &[u8]) -> Vec<String> {
    let mut strings = Vec::new();
    let mut bytes = stream.iter().copied();
    while let Some(byte) = bytes.next() {
        if byte != b'(' {
            continue;
        }
        let mut string = String::new();
        while let Some(byte) = bytes.next() {
            match byte {
                b')' => break,
                b'\\' => string.push(win_ansi(bytes.next().expect("an escaped byte"))),
                _ => string.push(win_ansi(byte)),
            }
        }
        strings.push(string);
    }
    strings
}

fn amount(text: &str) -> Amount {
    let figure = text.strip_suffix(" €").expect("an amount in euros");
    Amount::parse(figure).unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

#[test]
fn cpt_29_11_ac2_the_text_of_ex_2041_holds_its_supplier_number_day_lines_and_totals_its_lines_summing_to_126_10_euros()
 {
    let files = invoice_files();
    let strings = strings_of(content_stream(file_named(&files, "EX-2041.pdf")));
    let rows = [
        [
            "BEURRE DX 82% PLQ 1KG",
            "10",
            "plaque",
            "9,60 €",
            "5,5 %",
            "96,00 €",
        ],
        [
            "LAIT ENTIER 1L",
            "12",
            "brique",
            "1,00 €",
            "5,5 %",
            "12,00 €",
        ],
        ["MASCARPONE 500G", "4", "pot", "3,40 €", "5,5 %", "13,60 €"],
        [
            "PARTICIPATION LIVRAISON",
            "1",
            "",
            "4,50 €",
            "5,5 %",
            "4,50 €",
        ],
    ];
    let totals = [
        ["Total HT", "126,10 €"],
        ["TVA 5,5 %", "6,94 €"],
        ["Total TTC", "133,04 €"],
    ];
    let holds = |sequence: &[&str]| {
        strings
            .windows(sequence.len())
            .any(|window| window == sequence)
    };

    for written in ["LAITERIE EXEMPLE", "EX-2041", "28/11/2026"] {
        assert!(holds(&[written]), "{written} is not written: {strings:?}");
    }
    for sequence in rows
        .iter()
        .map(|row| row.as_slice())
        .chain(totals.iter().map(|total| total.as_slice()))
    {
        let sequence: Vec<&str> = sequence
            .iter()
            .copied()
            .filter(|cell| !cell.is_empty())
            .collect();
        assert!(holds(&sequence), "{sequence:?} is not written: {strings:?}");
    }
    assert_eq!(
        rows.iter()
            .fold(Amount::zero(), |sum, row| sum.plus(&amount(row[5]))),
        amount("126,10 €")
    );
}

/// The offsets the cross-reference table gives each object.
fn offsets_of(bytes: &[u8]) -> Vec<usize> {
    let start = find(bytes, "xref\n", 0).expect("a cross-reference table");
    let text = String::from_utf8_lossy(&bytes[start..]);
    text.lines()
        .skip(2)
        .take_while(|line| !line.starts_with("trailer"))
        .filter(|line| line.ends_with(" n "))
        .map(|line| line[..10].parse().expect("an offset"))
        .collect()
}

#[test]
fn cpt_29_11_ac2_each_file_is_one_page_of_pdf_1_4_an_uncompressed_stream_and_helvetica_nothing_embedded()
 {
    for file in invoice_files() {
        let name = file.name;
        let bytes = file.bytes.as_slice();
        let text = String::from_utf8_lossy(bytes);
        let xref = find(bytes, "xref\n", 0).expect("a cross-reference table");

        assert!(bytes.starts_with(b"%PDF-1.4\n"), "{name}: its header");
        assert!(text.ends_with("%%EOF\n"), "{name}: its end");
        assert_eq!(text.matches("/Type /Page ").count(), 1, "{name}: one page");
        assert_eq!(text.matches("/Type /Font").count(), 1, "{name}: one font");
        assert!(
            text.contains("/BaseFont /Helvetica /Encoding /WinAnsiEncoding"),
            "{name}"
        );
        for absent in ["/Filter", "/FontFile", "/FontDescriptor", "/Image"] {
            assert!(!text.contains(absent), "{name}: {absent}");
        }
        for (offset, number) in offsets_of(bytes).into_iter().zip(1..) {
            assert_eq!(
                find(bytes, &format!("{number} 0 obj\n"), offset),
                Some(offset),
                "{name}: the offset of object {number}"
            );
        }
        assert!(
            text.contains(&format!("startxref\n{xref}\n")),
            "{name}: where its table starts"
        );
        let stream = content_stream(bytes);
        assert!(
            text.contains(&format!("/Length {} >>", stream.len())),
            "{name}: the length of its stream"
        );
        assert!(
            strings_of(stream)
                .iter()
                .any(|string| string.starts_with("Facture fictive")),
            "{name}: says it is an example"
        );
    }
}
