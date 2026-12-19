//! Purchasing's invoices on SQLite (CPT-29.12): the contract suite of the invoices
//! (`comptoir_purchasing::testing::contract::invoices`), each case on a database of its own, the
//! same suite running in memory in `comptoir-purchasing`; then what holds on SQLite alone: the file
//! of EX-2041 of the example data read back byte for byte with its two readings by AI and their
//! cost, read from the ledger; the rows the tables refuse. That a rate is below 100 % the domain
//! checks exactly, the table that it is a ratio of zero or more. Every label, number and figure is an
//! example of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use comptoir_example_data::{example_data, invoice_files};
use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteId, WriteUnit};
use comptoir_purchasing::testing::contract::example_id;
use comptoir_purchasing::testing::contract::invoices::InvoicesHarness;
use comptoir_purchasing::testing::{an_invoice, an_invoice_file};
use comptoir_purchasing::{Invoice, InvoiceFile, InvoiceListing, InvoiceRepository, ReadingByAi};
use comptoir_sqlite::SqliteStores;
use support::{Sqlite, refused_with};

mod contract {
    use super::support::Sqlite;

    comptoir_purchasing::invoices_contract!(Sqlite, #[tokio::test] async);
}

async fn harness() -> Sqlite {
    <Sqlite as InvoicesHarness>::new(comptoir_purchasing::testing::contract::recorder(
        comptoir_journal::testing::IdsInOrder::default(),
    ))
    .await
}

/// Runs a write of an invoice in a unit that keeps it outside the change journal.
async fn outside_the_journal<R>(
    harness: &Sqlite,
    work: impl AsyncFnOnce(&mut SqliteStores) -> Result<R, sqlx::Error>,
) -> Result<R, WriteFailure<sqlx::Error>> {
    harness
        .unit
        .run(
            &Actor::Person,
            async |stores: &mut SqliteStores, entries: &mut Entries| {
                let value = work(stores).await?;
                entries.keep_invoice_outside_the_journal();
                Ok(Outcome::Commit(value))
            },
        )
        .await
}

/// The file of EX-2041 as the set writes it.
fn the_file_of_ex_2041() -> InvoiceFile {
    let name = example_data().invoice_to_read.file_name;
    let file = invoice_files().into_iter().find(|file| file.name == name);
    let bytes = file
        .unwrap_or_else(|| panic!("the set has no file {name}"))
        .bytes;
    InvoiceFile::of(name, bytes).unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

#[tokio::test]
async fn ac1_the_file_of_ex_2041_is_read_back_byte_for_byte_with_its_two_readings_by_ai_and_their_cost()
 {
    let harness = harness().await;
    let file = the_file_of_ex_2041();
    let invoice = Invoice::to_read(example_id(0xa41).into(), &file);
    let first = ReadingByAi {
        id: example_id(0x541),
        cost: 18_250,
    };
    let second = ReadingByAi {
        id: example_id(0x542),
        cost: 21_400,
    };
    harness.keep_reading_by_ai(&first).await;
    harness.keep_reading_by_ai(&second).await;
    let read = invoice.with_reading(first).with_reading(second);

    outside_the_journal(&harness, async |stores: &mut SqliteStores| {
        stores.add_invoice(&invoice, &file).await?;
        stores.replace_invoice(&read).await
    })
    .await
    .unwrap_or_else(|e| panic!("the unit: {e}"));

    let kept = harness
        .unit
        .find_invoice_file(invoice.id())
        .await
        .expect("its file");
    assert_eq!(
        kept.as_ref().map(InvoiceFile::bytes),
        Some(file.bytes()),
        "the file read back is not the file of EX-2041"
    );
    let found = harness
        .unit
        .find_invoice(invoice.id())
        .await
        .expect("the invoice")
        .expect("an invoice");
    assert_eq!(found.readings(), [first, second]);
    assert_eq!(found.cost(), 39_650);
    assert!(
        harness.recorded().await.is_empty(),
        "an invoice not recorded is journaled"
    );
}

/// A row written past the application, on the pool: what the table refuses of it, its message.
async fn refused(harness: &Sqlite, statement: &'static str, binds: &[&str]) -> String {
    let mut query = sqlx::query(statement);
    for bind in binds {
        query = query.bind(*bind);
    }
    let done = query.execute(harness.database.pool()).await.map(|_| ());
    refused_with(done, statement)
}

#[tokio::test]
async fn a_second_invoice_of_a_supplier_recorded_under_one_number_is_refused_by_the_table() {
    let harness = harness().await;
    let supplier = example_id(0xf1).into();
    let recorded = |last: u128| {
        an_invoice()
            .with_id(example_id(last).into())
            .from_supplier(supplier)
            .numbered("EX-2041")
            .recorded_by(WriteId::new(example_id(0xe00 + last)))
            .build()
    };
    let (first, second) = (recorded(0xa01), recorded(0xa02));
    let to_review = an_invoice()
        .with_id(example_id(0xa03).into())
        .from_supplier(supplier)
        .numbered("EX-2041")
        .build();

    let kept = outside_the_journal(&harness, async |stores: &mut SqliteStores| {
        stores.add_invoice(&first, &an_invoice_file()).await?;
        stores.add_invoice(&to_review, &an_invoice_file()).await
    })
    .await;
    let twice = outside_the_journal(&harness, async |stores: &mut SqliteStores| {
        stores.add_invoice(&second, &an_invoice_file()).await
    })
    .await;

    assert!(kept.is_ok(), "one recorded and one to review: {kept:?}");
    let Err(WriteFailure::Failed(e)) = twice else {
        panic!("a second invoice recorded under EX-2041 was kept: {twice:?}");
    };
    assert!(
        e.to_string()
            .contains("UNIQUE constraint failed: invoice.supplier_id, invoice.number"),
        "{e}"
    );
    let ids: Vec<_> = harness
        .unit
        .list_invoices()
        .await
        .expect("the list")
        .into_iter()
        .map(|listed| listed.id)
        .collect();
    assert_eq!(ids.len(), 2, "{ids:?}");
}

#[tokio::test]
async fn the_tables_refuse_a_rate_below_zero_a_line_half_linked_and_a_reading_the_ledger_lacks() {
    let harness = harness().await;
    let invoice = Invoice::to_read(example_id(0xa01).into(), &an_invoice_file());
    outside_the_journal(&harness, async |stores: &mut SqliteStores| {
        stores.add_invoice(&invoice, &an_invoice_file()).await
    })
    .await
    .unwrap_or_else(|e| panic!("the invoice: {e}"));
    let invoice_id = invoice.id().to_string();
    let line = "INSERT INTO invoice_line (id, invoice_id, position, label, vat_rate_numerator, \
                vat_rate_denominator, link) \
                VALUES ('00000000-0000-4000-8000-000000000b01', ?, 0, 'BEURRE DX 82% PLQ 1KG', \
                '-5', '1', 'to_link')";

    let rate = refused(&harness, line, &[&invoice_id]).await;
    let half = refused(
        &harness,
        "INSERT INTO invoice_line (id, invoice_id, position, label, link) \
         VALUES ('00000000-0000-4000-8000-000000000b01', ?, 0, 'BEURRE DX 82% PLQ 1KG', 'offer')",
        &[&invoice_id],
    )
    .await;
    let reading = refused(
        &harness,
        "INSERT INTO invoice_reading (id, invoice_id, position) \
         VALUES ('00000000-0000-4000-8000-000000000501', ?, 0)",
        &[&invoice_id],
    )
    .await;

    assert_eq!(
        rate,
        "CHECK constraint failed: invoice_line_vat_rate_a_ratio"
    );
    assert_eq!(half, "CHECK constraint failed: invoice_line_link_whole");
    assert_eq!(reading, "FOREIGN KEY constraint failed");
}
