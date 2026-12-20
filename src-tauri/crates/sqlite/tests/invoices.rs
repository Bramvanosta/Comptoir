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
use comptoir_purchasing::testing::{an_arrival, an_invoice, an_invoice_file};
use comptoir_purchasing::{Invoice, InvoiceFile, InvoiceListing, InvoiceRepository, ReadingByAi};
use comptoir_sqlite::{Database, MIGRATIONS, SqliteStores};
use sqlx::migrate::Migrator;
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
    let invoice = Invoice::to_read(example_id(0xa41).into(), &file, an_arrival());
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
    let invoice = Invoice::to_read(example_id(0xa01).into(), &an_invoice_file(), an_arrival());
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

/// CPT-29.13: migration 0036 gives each invoice the time its file came, and refuses a row with one
/// that is no time written with nine digits. On a database at migration 0035, an invoice whose
/// identifier is a UUIDv7 is given the time it holds (1 795 855 620 123 ms: 28 November 2026 at
/// 8:47:00.123 UTC), one recorded under another identifier the time of its recording, and the other
/// the time of the migration.
#[tokio::test]
async fn the_time_an_invoice_came_is_read_from_its_uuidv7_else_from_its_recording() {
    let folder = tempfile::TempDir::new().expect("a temporary folder");
    let at_0035 = Migrator::with_migrations(
        MIGRATIONS
            .iter()
            .filter(|migration| migration.version <= 35)
            .cloned()
            .collect(),
    );
    let before = Database::open_with(folder.path(), &at_0035)
        .await
        .expect("the database at migration 0035");
    sqlx::query(
        "INSERT INTO invoice (id, file_name, file_kind, state, recorded_in, recorded_at) VALUES \
         ('01a22156-181b-7000-8000-000000000a01', 'IMG_0412.HEIC', 'heic', 'to_read', NULL, \
          NULL), \
         ('00000000-0000-4000-8000-000000000a02', 'facture-exemple.pdf', 'pdf', 'recorded', \
          '00000000-0000-4000-8000-000000000e01', '2026-11-30T09:00:00.000000000Z'), \
         ('00000000-0000-4000-8000-000000000a03', 'facture-exemple.pdf', 'pdf', 'to_review', \
          NULL, NULL)",
    )
    .execute(before.pool())
    .await
    .expect("the invoices at 0035");
    // The time before the migration, read from SQLite's clock, which the migration reads too.
    let (seconds,): (i64,) = sqlx::query_as("SELECT CAST(strftime('%s', 'now') AS INTEGER) - 1")
        .fetch_one(before.pool())
        .await
        .expect("the time at 0035");
    let started = chrono::DateTime::from_timestamp(seconds, 0).expect("a time");
    before.close().await;

    let after = Database::open(folder.path())
        .await
        .expect("the database migrated");
    let added: Vec<(String, String)> =
        sqlx::query_as("SELECT id, added_at FROM invoice ORDER BY id")
            .fetch_all(after.pool())
            .await
            .expect("the times");
    let refused = async |value: &str| {
        sqlx::query("UPDATE invoice SET added_at = ? WHERE id LIKE '%a03'")
            .bind(value.to_string())
            .execute(after.pool())
            .await
            .map(|_| ())
            .map_err(|error| error.to_string())
    };
    let without_nine_digits = refused("2026-11-28T08:47:00Z").await;
    let no_time = refused("2026-13-45T08:47:00.000000000Z").await;

    let ids: Vec<&str> = added.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "00000000-0000-4000-8000-000000000a02",
            "00000000-0000-4000-8000-000000000a03",
            "01a22156-181b-7000-8000-000000000a01",
        ]
    );
    assert_eq!(added[0].1, "2026-11-30T09:00:00.000000000Z");
    let migrated_at = chrono::DateTime::parse_from_rfc3339(&added[1].1)
        .expect("a time in RFC 3339")
        .to_utc();
    assert!(migrated_at >= started, "{migrated_at} is the migration's");
    assert_eq!(added[1].1.len(), "2026-11-30T09:00:00.000000000Z".len());
    assert_eq!(added[2].1, "2026-11-28T08:47:00.123000000Z");
    for refusal in [&without_nine_digits, &no_time] {
        assert!(
            refusal
                .as_ref()
                .is_err_and(|error| error.contains("invoice_added_at_a_time")),
            "{refusal:?}"
        );
    }
}

/// CPT-2 of the acceptance of 0.3.0-rc.1: migration 0037 keeps what the reading proposes of a
/// line, each value checked alone, and the note of a line to create, of one line: the table
/// refuses a kind it does not know, a pack of no size and a note of two lines.
#[tokio::test]
async fn the_tables_refuse_a_kind_unknown_a_pack_of_no_size_and_a_note_of_two_lines() {
    let harness = harness().await;
    let invoice = Invoice::to_read(example_id(0xa01).into(), &an_invoice_file(), an_arrival());
    outside_the_journal(&harness, async |stores: &mut SqliteStores| {
        stores.add_invoice(&invoice, &an_invoice_file()).await
    })
    .await
    .unwrap_or_else(|e| panic!("the invoice: {e}"));
    let invoice_id = invoice.id().to_string();
    // A statement of the test, kept for the rest of it as the query asks.
    let line = |columns: &str, values: &str| -> &'static str {
        String::leak(format!(
            "INSERT INTO invoice_line (id, invoice_id, position, label, link, {columns}) \
             VALUES ('00000000-0000-4000-8000-000000000b01', ?, 0, 'MASCARPONE 500G', \
             'to_link', {values})"
        ))
    };

    let kind = refused(&harness, line("proposed_kind", "'service'"), &[&invoice_id]).await;
    let size = refused(
        &harness,
        line(
            "proposed_pack_size_numerator, proposed_pack_size_denominator, \
             proposed_pack_size_unit",
            "'0', '1', 'gram'",
        ),
        &[&invoice_id],
    )
    .await;
    let note = refused(
        &harness,
        line("link_note", "'R\u{E9}f.' || char(10) || 'EX-500'"),
        &[&invoice_id],
    )
    .await;

    assert_eq!(
        kind,
        "CHECK constraint failed: invoice_line_proposed_kind_known"
    );
    assert_eq!(
        size,
        "CHECK constraint failed: invoice_line_proposed_pack_size_numerator_above_zero"
    );
    assert_eq!(
        note,
        "CHECK constraint failed: invoice_line_link_note_one_line"
    );
}
