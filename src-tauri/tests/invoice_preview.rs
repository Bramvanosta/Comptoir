//! The first page of the PDF of EX-2041 drawn by `sips` (CPT-29.14, AC1), on macOS alone: a PNG
//! whose longer side is `LONGEST_SIDE` at most, drawn in a folder of its own under the temporary
//! folder of the system and removed; and what is not a PDF draws nothing. The PDF is the committed
//! fictional example of the set.
#![cfg(target_os = "macos")]

use comptoir_assistant::LONGEST_SIDE;
use comptoir_example_data::{example_data, invoice_files};
use comptoir_lib::assistant::SipsFirstPage;
use comptoir_lib::commands::InvoiceFirstPage;

/// The width and height a PNG writes in its header.
fn size_of_png(png: &[u8]) -> (u32, u32) {
    let read = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().expect("four bytes"));
    (read(16), read(20))
}

#[tokio::test]
async fn cpt_29_14_ac1_the_first_page_of_ex_2041_is_drawn_as_a_png_by_sips() {
    let set = example_data();
    let file = invoice_files()
        .into_iter()
        .find(|file| file.name == set.invoice_to_read.file_name)
        .expect("the file of EX-2041");

    let png = SipsFirstPage
        .first_page_of(&file.bytes)
        .await
        .expect("the first page drawn");

    assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
    let (width, height) = size_of_png(&png);
    assert!(width > 0 && height > 0);
    assert!(width.max(height) <= LONGEST_SIDE);
}

#[tokio::test]
async fn cpt_29_14_ac1_what_is_not_a_pdf_draws_no_page() {
    let drawn = SipsFirstPage.first_page_of(b"pas-un-pdf").await;

    assert_eq!(drawn, None);
}
