//! What the tests of the invoices share: the invoices of the example data, the ten recorded and
//! EX-2041 to read, as the core keeps them and as a reading answers them. Every label, number and
//! figure is an example of a fictional pastry shop.

use comptoir_example_data::{
    ExampleInvoice, ExampleInvoiceAsRead, ExampleInvoiceLineLink, ExampleLineAsRead,
    ExampleProposal, example_data, invoice_files,
};
use comptoir_journal::WriteId;
use comptoir_kernel::{Amount, Ratio};
use comptoir_purchasing::testing::{InMemoryPurchasing, an_invoice};
use comptoir_purchasing::{
    Invoice, InvoiceAsRead, InvoiceFile, InvoiceLineAsRead, InvoiceLineDescription,
    InvoiceLineLink, InvoiceLineProposalAsRead, LabelConfirmed, LabelLink, LeftBy, LinkedBy,
};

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
        proposal: Some(proposal_as_read(&line.proposal)),
    }
}

/// What the reading of the set proposes of a line, each value as the model writes it.
pub fn proposal_as_read(proposal: &ExampleProposal) -> InvoiceLineProposalAsRead {
    let text = |value: &str| Some(value.to_string());
    InvoiceLineProposalAsRead {
        kind: text(proposal.kind),
        name: text(proposal.name),
        article_type: text(proposal.article_type),
        dosed_in: text(proposal.dosed_in),
        pack_count: text(proposal.pack_count),
        pack_size: text(proposal.pack_size),
        pack_unit: text(proposal.pack_unit),
        pack_name: text(proposal.pack_name),
        reference: text(proposal.reference),
        ..InvoiceLineProposalAsRead::default()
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

/// What a line of the set recorded is linked to, as its label confirms it.
fn label_link(link: ExampleInvoiceLineLink) -> LabelLink {
    match link {
        ExampleInvoiceLineLink::Gives { offer_id, .. }
        | ExampleInvoiceLineLink::Matches { offer_id, .. } => LabelLink::Offer(offer_id.into()),
        ExampleInvoiceLineLink::Left => LabelLink::Left,
    }
}

/// What a line of the set recorded was linked to by the person who confirmed it.
fn line_link(link: ExampleInvoiceLineLink) -> InvoiceLineLink {
    match label_link(link) {
        LabelLink::Offer(offer_id) => InvoiceLineLink::Offer {
            offer_id,
            by: LinkedBy::Person,
        },
        LabelLink::Left => InvoiceLineLink::Left { by: LeftBy::Person },
    }
}

/// A recorded invoice of the set as the core keeps it, recorded by an example write, with its
/// file.
fn recorded(invoice: &ExampleInvoice) -> (Invoice, InvoiceFile) {
    let lines = invoice.lines.iter().map(|line| InvoiceLineDescription {
        id: line.id.into(),
        label: line.label.to_string(),
        quantity: Some(Ratio::from(line.quantity)),
        pack_name: line.pack_name.map(str::to_string),
        unit_price: Some(line.unit_price.clone()),
        amount: Some(line.amount.clone()),
        vat_rate: Some(line.vat_rate.clone()),
        article_proposed: None,
        proposal: None,
        link: line_link(line.link),
    });
    let vat = invoice
        .vat
        .iter()
        .fold(Amount::zero(), |sum, at_rate| sum.plus(&at_rate.amount));
    let built = an_invoice()
        .with_id(invoice.id.into())
        .of_the_file(invoice.file_name)
        .from_supplier(invoice.supplier_id.into())
        .numbered(invoice.number)
        .dated(&invoice.date.to_string())
        .totalling(
            invoice.amount_excluding_vat.clone(),
            vat,
            invoice.amount_including_vat.clone(),
        )
        .recorded_by(WriteId::new(invoice.id));
    let invoice_built = lines
        .fold(built, |built, line| built.with_line(line))
        .build();
    let file = InvoiceFile::of(invoice.file_name, bytes_of(invoice.file_name))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    (invoice_built, file)
}

/// The stores given, holding the ten invoices of the set recorded, with their files, the label of
/// each of their lines confirmed for its supplier, as their recordings in the order of their days
/// confirm them: EX-2033's for the butter of Laiterie exemple; and each price an invoice gives
/// written by it, its source, as its recording wrote it.
pub fn with_the_invoices_recorded(stores: InMemoryPurchasing) -> InMemoryPurchasing {
    let invoices = example_data().invoices;
    invoices.iter().fold(stores, |stores, invoice| {
        let (kept, file) = recorded(invoice);
        let stores = invoice
            .prices_given()
            .into_iter()
            .fold(stores.holding_invoice(kept, file), |stores, price| {
                stores.with_the_price_from_the_invoice(price.into(), invoice.id.into())
            });
        invoice.lines.iter().fold(stores, |stores, line| {
            stores.holding_label_confirmed(LabelConfirmed {
                id: line.id.into(),
                supplier_id: invoice.supplier_id.into(),
                label: line.label.to_string(),
                link: label_link(line.link),
            })
        })
    })
}
