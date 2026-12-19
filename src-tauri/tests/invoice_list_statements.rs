//! The list of the invoices, as the command answers it, asks as many statements for 100 invoices
//! to review as for 10 (CPT-29.13): one statement lists them and counts the lines each has left to
//! link, one reads the venue; no invoice is read again. The statements are counted by
//! `comptoir_sqlite::testing::statements`, this test alone in its binary. Every label and number is
//! an example of a fictional pastry shop.

use std::sync::Arc;

use comptoir_journal::{Actor, Entries, Outcome, WriteUnit};
use comptoir_kernel::{Amount, Ratio};
use comptoir_lib::adapters::{ShellTime, SystemClock, UuidV7Generator};
use comptoir_lib::commands::list_invoices_inner;
use comptoir_lib::contract::InvoiceFilter;
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::venue::VatOfTheVenue;
use comptoir_purchasing::testing::{an_invoice, an_invoice_file, an_invoice_line};
use comptoir_purchasing::{InvoiceLineLink, InvoiceRepository, InvoiceState};
use comptoir_sqlite::test_database::TestDatabase;
use comptoir_sqlite::testing::statements::counted;
use comptoir_sqlite::{SqliteStores, SqliteWriteUnit};
use uuid::Uuid;

/// `count` invoices to review, each of four lines, three of them still to link, kept outside the
/// journal as a test keeps them.
async fn invoices_to_review(unit: &SqliteWriteUnit, from: u32, count: u32) {
    let invoices: Vec<_> = (from..from + count)
        .map(|n| {
            let mut invoice = an_invoice()
                .with_id(
                    Uuid::from_u128(0xa000_0000_0000_4000_8000_0000_0000_0000 | u128::from(n))
                        .into(),
                )
                .numbered(&format!("EX-{n:04}"))
                .dated("2026-11-04")
                .in_the_state(InvoiceState::ToReview);
            for line in 0..4_u128 {
                let id = 0xb000_0000_0000_4000_8000_0000_0000_0000 | (u128::from(n) * 100 + line);
                let link = if line == 0 {
                    InvoiceLineLink::Left {
                        by: comptoir_purchasing::LeftBy::Person,
                    }
                } else {
                    InvoiceLineLink::ToLink
                };
                invoice = invoice.with_line(
                    an_invoice_line()
                        .with_id(Uuid::from_u128(id).into())
                        .labelled("BEURRE DX 82% PLQ 1KG")
                        .of_packs(Some(Ratio::from(2)))
                        .at(Some(Amount::of_cents(940)))
                        .amounting_to(Some(Amount::of_cents(1880)))
                        .linked(link)
                        .build(),
                );
            }
            invoice.build()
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

#[tokio::test]
async fn the_list_asks_as_many_statements_for_100_invoices_to_review_as_for_10() {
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
        Arc::clone(&station_time),
    );
    let ports = purchasing.ports().await;
    let every = || InvoiceFilter {
        supplier_id: None,
        search: String::new(),
    };
    let listed = async || {
        counted(async || {
            list_invoices_inner(
                ports.unit,
                &VatOfTheVenue(ports.unit),
                station_time.as_ref(),
                every(),
            )
            .await
            .expect("the list")
        })
        .await
    };

    invoices_to_review(ports.unit, 0, 10).await;
    let (ten, for_ten) = listed().await;
    invoices_to_review(ports.unit, 10, 90).await;
    let (hundred, for_a_hundred) = listed().await;

    assert_eq!(ten.invoices.len(), 10);
    assert_eq!(hundred.invoices.len(), 100);
    assert!(
        hundred
            .invoices
            .iter()
            .all(|row| row.state_shown == "À relire, 3 lignes à relier"),
        "each counts its three lines to link"
    );
    assert_eq!(for_a_hundred, for_ten, "as many statements");
    assert_eq!(for_ten, 2, "the list and the venue");
}
