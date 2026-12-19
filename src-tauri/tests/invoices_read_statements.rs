//! The invoices read on SQLite ask as many statements whatever their number (CPT-29.12, AC5): the
//! list of the invoices, one statement with the name of each supplier and the count of the lines,
//! and the real spending of twelve months, the invoices recorded of the period read with their
//! lines in three statements; the list reads no file. The statements are counted by
//! `comptoir_sqlite::testing::statements`, this test alone in its binary. Every label, number and
//! figure is an example of a fictional pastry shop.

use std::sync::Arc;

use comptoir_journal::{Actor, Entries, Outcome, WriteId, WriteUnit};
use comptoir_kernel::{Amount, Ratio};
use comptoir_lib::adapters::{ShellTime, SystemClock, UuidV7Generator};
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::venue::VatOfTheVenue;
use comptoir_purchasing::testing::{an_invoice, an_invoice_file, an_invoice_line};
use comptoir_purchasing::{
    CreateSupplierPorts, CreateSupplierRequest, InvoiceLineLink, InvoiceRepository, LeftBy,
    ReadSpendingPorts, ReadSpendingRequest, SpendingPeriod, SupplierId, create_supplier,
    list_invoices, read_spending,
};
use comptoir_sqlite::test_database::TestDatabase;
use comptoir_sqlite::testing::statements::counted;
use comptoir_sqlite::{SqliteStores, SqliteWriteUnit};
use uuid::Uuid;

/// A database of its own, its supplier, and Purchasing on it.
async fn a_station_with_a_supplier() -> (TestDatabase, Purchasing, SupplierId) {
    let database = TestDatabase::new().await;
    let station = database
        .database()
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    let ShellTime {
        clock,
        station_time,
    } = ShellTime::starting(None, SystemClock, database.database())
        .await
        .expect("a noon");
    let purchasing = Purchasing::of_the_person_at_the_station(
        database.database(),
        station,
        clock,
        Arc::new(UuidV7Generator),
        station_time,
    );
    let ports = purchasing.ports().await;
    let create = CreateSupplierPorts {
        suppliers: ports.unit,
        writes: ports.unit,
        ids: ports.ids,
    };
    let request = CreateSupplierRequest {
        name: "Laiterie exemple".to_string(),
        note: None,
        actor: Actor::Person,
    };
    let supplier = create_supplier(create, request)
        .await
        .expect("the unit")
        .expect("the supplier");
    let id = supplier.id();
    (database, purchasing, id)
}

/// `count` invoices recorded of the supplier, each of ten lines left, one a month back from
/// November 2026, kept outside the journal as a test keeps them.
async fn recorded_invoices(unit: &SqliteWriteUnit, supplier: SupplierId, from: u32, count: u32) {
    let invoices: Vec<_> = (from..from + count)
        .map(|n| {
            let month = 11 - (n % 11);
            let mut invoice = an_invoice()
                .with_id(
                    Uuid::from_u128(0xa000_0000_0000_4000_8000_0000_0000_0000 | u128::from(n))
                        .into(),
                )
                .from_supplier(supplier)
                .numbered(&format!("EX-{n:04}"))
                .dated(&format!("2026-{month:02}-04"));
            for line in 0..10_u128 {
                let id = 0xb000_0000_0000_4000_8000_0000_0000_0000 | (u128::from(n) * 100 + line);
                invoice = invoice.with_line(
                    an_invoice_line()
                        .with_id(Uuid::from_u128(id).into())
                        .labelled("BEURRE DX 82% PLQ 1KG")
                        .of_packs(Some(Ratio::from(2)))
                        .at(Some(Amount::of_cents(940)))
                        .amounting_to(Some(Amount::of_cents(1880)))
                        .at_the_rate(Some(Ratio::of(11, 2)))
                        .linked(InvoiceLineLink::Left { by: LeftBy::Person })
                        .build(),
                );
            }
            invoice
                .recorded_by(WriteId::new(Uuid::from_u128(
                    0xe000_0000_0000_4000_8000_0000_0000_0000 | u128::from(n),
                )))
                .build()
        })
        .collect();
    unit.run(
        &Actor::Person,
        async |stores: &mut SqliteStores, entries: &mut Entries| {
            for invoice in &invoices {
                stores.add_invoice(invoice, &an_invoice_file()).await?;
            }
            entries.keep_invoice_outside_the_journal();
            Ok(Outcome::Commit(()))
        },
    )
    .await
    .expect("the invoices kept");
}

/// The statements the list of the invoices and the spending of twelve months each ask.
async fn statements_of_the_reads(unit: &SqliteWriteUnit) -> (usize, usize, usize) {
    let (listed, by_the_list) =
        counted(async || list_invoices(unit).await.expect("the list")).await;
    let ports = ReadSpendingPorts {
        suppliers: unit,
        invoices: unit,
        venue: &VatOfTheVenue(unit),
    };
    let request = ReadSpendingRequest {
        month: None,
        period: SpendingPeriod::TwelveMonths,
    };
    let (spending, by_the_spending) =
        counted(async || read_spending(ports, request).await.expect("the spending")).await;
    let spending = spending.expect("a spending");
    let counted_in_the_spending: usize = spending
        .suppliers
        .iter()
        .map(|supplier| supplier.invoice_count)
        .sum();
    assert_eq!(
        counted_in_the_spending,
        listed.len(),
        "every invoice in the twelve months"
    );
    (listed.len(), by_the_list, by_the_spending)
}

#[tokio::test]
async fn ac5_the_list_and_the_spending_of_twelve_months_ask_as_many_statements_for_100_invoices_as_for_10_and_the_list_reads_no_file()
 {
    let (database, purchasing, supplier) = a_station_with_a_supplier().await;
    let unit = purchasing.ports().await.unit;

    recorded_invoices(unit, supplier, 1, 10).await;
    let (ten, list_of_ten, spending_of_ten) = statements_of_the_reads(unit).await;
    recorded_invoices(unit, supplier, 11, 90).await;
    let (hundred, list_of_a_hundred, spending_of_a_hundred) = statements_of_the_reads(unit).await;

    assert_eq!((ten, hundred), (10, 100));
    assert_eq!(list_of_ten, list_of_a_hundred, "the list");
    assert_eq!(spending_of_ten, spending_of_a_hundred, "the spending");
    assert_eq!(list_of_ten, 1, "the list asks one statement");

    // The files set aside under another name: a list that read one would fail.
    sqlx::query("ALTER TABLE invoice_file RENAME TO invoice_file_set_aside")
        .execute(database.pool())
        .await
        .expect("the files set aside");
    let listed = list_invoices(unit)
        .await
        .expect("the list without the files");
    assert_eq!(listed.len(), 100);
}
