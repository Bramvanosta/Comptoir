//! What the tests of the invoices share: the invoices of the example data, the ten recorded and
//! EX-2041 to read, as the core keeps them and as a reading answers them. Every label, number and
//! figure is an example of a fictional pastry shop.

use comptoir_example_data::{ExampleInvoiceAsRead, ExampleLineAsRead, example_data, invoice_files};
use comptoir_purchasing::{InvoiceAsRead, InvoiceLineAsRead};

/// The bytes of the file of the set of this name, `EX-2041.pdf`.
pub fn bytes_of(name: &str) -> Vec<u8> {
    let file = invoice_files().into_iter().find(|file| file.name == name);
    file.unwrap_or_else(|| panic!("the set has no file {name}"))
        .bytes
}

fn line_as_read(line: &ExampleLineAsRead) -> InvoiceLineAsRead {
    InvoiceLineAsRead {
        label: line.label.to_string(),
        quantity: Some(line.quantity.to_string()),
        pack_name: line.pack_name.map(str::to_string),
        unit_price: Some(line.unit_price.to_string()),
        amount: Some(line.amount.to_string()),
        vat_rate: Some(line.vat_rate.to_string()),
        article_proposed: line.article_proposed.map(str::to_string),
    }
}

fn as_read(answer: &ExampleInvoiceAsRead) -> InvoiceAsRead {
    InvoiceAsRead {
        is_an_invoice: answer.is_an_invoice,
        supplier_written: Some(answer.supplier_written.to_string()),
        supplier_proposed: answer.supplier_proposed.map(str::to_string),
        number: Some(answer.number.to_string()),
        date: Some(answer.date.to_string()),
        amount_excluding_vat: Some(answer.amount_excluding_vat.to_string()),
        vat: Some(answer.vat.to_string()),
        amount_including_vat: Some(answer.amount_including_vat.to_string()),
        lines: answer.lines.iter().map(line_as_read).collect(),
    }
}

/// What the reading of EX-2041 answers, as the set writes it.
pub fn the_answer_for_ex_2041() -> InvoiceAsRead {
    as_read(&example_data().invoice_to_read.as_read)
}

/// The file of EX-2041 as it is dropped.
pub fn the_file_of_ex_2041() -> (String, Vec<u8>) {
    let name = example_data().invoice_to_read.file_name;
    (name.to_string(), bytes_of(name))
}
