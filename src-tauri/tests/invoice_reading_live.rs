//! The reading of the PDF of EX-2041 of the example data, a fictional invoice, on Anthropic's API
//! itself (CPT-29.2 AC5), with a key given by the person who runs it, never in a check:
//!
//! COMPTOIR_LIVE_KEY=… cargo test --no-default-features --test invoice_reading_live -- --ignored --nocapture
//!
//! It costs one reading. Without the variable it does nothing.

use std::sync::Arc;

use comptoir_assistant::testing::{InMemoryKeyStore, InMemoryReadingLedger};
use comptoir_example_data::{example_data, invoice_files};
use comptoir_lib::assistant::{ClaudeInvoiceReading, ReadingsKept, SipsPreparation};
use comptoir_purchasing::{InvoiceFile, InvoiceFileReading, InvoiceNamesKnown};

#[tokio::test]
#[ignore = "calls Anthropic's API with the key of COMPTOIR_LIVE_KEY"]
async fn ac5_the_pdf_of_ex_2041_is_read_with_its_supplier_number_date_totals_and_four_lines() {
    let Ok(key) = std::env::var("COMPTOIR_LIVE_KEY") else {
        return;
    };
    let set = example_data();
    let expected = &set.invoice_to_read.as_read;
    let name = set.invoice_to_read.file_name;
    let bytes = invoice_files()
        .into_iter()
        .find(|file| file.name == name)
        .expect("the file of EX-2041")
        .bytes;
    let file = InvoiceFile::of(name, bytes).expect("a PDF");
    let names = InvoiceNamesKnown {
        suppliers: set.suppliers.iter().map(|s| s.name.to_string()).collect(),
        articles: set.articles.iter().map(|a| a.name.to_string()).collect(),
        ..InvoiceNamesKnown::default()
    };
    let ledger = Arc::new(InMemoryReadingLedger::default());
    let reading = ClaudeInvoiceReading::on(
        claude_api::ANTHROPIC_API,
        InMemoryKeyStore::holding(&key),
        SipsPreparation,
        ReadingsKept {
            ledger: Arc::clone(&ledger),
            clock: Arc::new(comptoir_lib::adapters::SystemClock),
            ids: Arc::new(comptoir_lib::adapters::UuidV7Generator),
        },
    );

    let read = reading.read_invoice_file(&file, &names).await;

    println!("{read:#?}");
    println!("{:#?}", ledger.kept());
    let invoice = read.answer.expect("an invoice");
    assert_eq!(
        invoice.supplier_proposed.as_deref(),
        expected.supplier_proposed
    );
    assert_eq!(invoice.number.as_deref(), Some(expected.number));
    assert_eq!(invoice.date.as_deref(), Some(expected.date));
    assert_eq!(
        (
            invoice.amount_excluding_vat.as_deref(),
            invoice.vat.as_deref(),
            invoice.amount_including_vat.as_deref(),
        ),
        (
            Some(expected.amount_excluding_vat),
            Some(expected.vat),
            Some(expected.amount_including_vat),
        )
    );
    assert_eq!(invoice.lines.len(), 4);
    assert_eq!(ledger.kept().len(), 1, "one reading, kept with its cost");
}
