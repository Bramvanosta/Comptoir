//! The spending of a period and of one supplier, as their commands answer them, ask as many
//! statements beside 100 invoices recorded as beside 10 (CPT-29.15, AC5): no invoice, line, article
//! or offer is read on its own. The statements are counted by
//! `comptoir_sqlite::testing::statements`, this test alone in its binary. Every label, number and
//! figure is an example of a fictional pastry shop.

use std::sync::Arc;

use comptoir_example_data::{example_data, offer_id, supplier_id};
use comptoir_journal::{Actor, Entries, Outcome, WriteId, WriteUnit};
use comptoir_kernel::{Amount, Ratio};
use comptoir_lib::adapters::{ShellTime, SystemClock, UuidV7Generator};
use comptoir_lib::commands::{read_spending_inner, read_spending_of_supplier_inner};
use comptoir_lib::contract::SpendingPeriodGiven;
use comptoir_lib::example_data::load_example_data;
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::venue::VatOfTheVenue;
use comptoir_purchasing::testing::{an_invoice, an_invoice_file, an_invoice_line};
use comptoir_purchasing::{InvoiceLineLink, InvoiceRepository, LeftBy, LinkedBy};
use comptoir_sqlite::test_database::TestDatabase;
use comptoir_sqlite::testing::statements::counted;
use comptoir_sqlite::{SqliteStores, SqliteWriteUnit};
use uuid::Uuid;

/// `count` more invoices recorded of Laiterie exemple in November 2026, each of a line of butter
/// linked to its offer and the delivery left, kept outside the journal as a test keeps them.
async fn more_invoices_of_laiterie(unit: &SqliteWriteUnit, from: u32, count: u32) {
    let invoices: Vec<_> = (from..from + count)
        .map(|n| {
            let line = |last: u128| {
                Uuid::from_u128(
                    0x5e0b_0000_0000_4000_8000_0000_0000_0000 | (u128::from(n) * 10 + last),
                )
            };
            an_invoice()
                .with_id(
                    Uuid::from_u128(0x5e0a_0000_0000_4000_8000_0000_0000_0000 | u128::from(n))
                        .into(),
                )
                .from_supplier(supplier_id::LAITERIE.into())
                .numbered(&format!("EX-9{n:03}"))
                .dated("2026-11-14")
                .with_line(
                    an_invoice_line()
                        .with_id(line(1).into())
                        .labelled("BEURRE DX 82% PLQ 1KG")
                        .of_packs(Some(Ratio::from(2)))
                        .at(Some(Amount::of_cents(940)))
                        .amounting_to(Some(Amount::of_cents(1880)))
                        .at_the_rate(Some(Ratio::of(11, 2)))
                        .linked(InvoiceLineLink::Offer {
                            offer_id: offer_id::BEURRE_LAITERIE.into(),
                            by: LinkedBy::Person,
                        })
                        .build(),
                )
                .with_line(
                    an_invoice_line()
                        .with_id(line(2).into())
                        .labelled("PARTICIPATION LIVRAISON")
                        .of_packs(Some(Ratio::from(1)))
                        .at(Some(Amount::of_cents(450)))
                        .amounting_to(Some(Amount::of_cents(450)))
                        .at_the_rate(Some(Ratio::from(20)))
                        .linked(InvoiceLineLink::Left { by: LeftBy::Person })
                        .build(),
                )
                .recorded_by(WriteId::new(Uuid::from_u128(
                    0x5e0e_0000_0000_4000_8000_0000_0000_0000 | u128::from(n),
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

#[tokio::test]
async fn ac5_the_spending_and_the_spending_of_a_supplier_ask_as_many_statements_beside_100_invoices_as_beside_10()
 {
    let database = TestDatabase::new().await;
    let station = database
        .database()
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    let set = example_data();
    load_example_data(database.database(), station, &set)
        .await
        .expect("the example data");
    let ShellTime {
        clock,
        station_time,
    } = ShellTime::starting(Some(set.today), SystemClock, database.database())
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
    let reads = async || {
        let (spending, of_the_spending) = counted(async || {
            read_spending_inner(
                ports.unit,
                &VatOfTheVenue(ports.unit),
                station_time.as_ref(),
                None,
                SpendingPeriodGiven::TwelveMonths,
            )
            .await
            .expect("the spending")
            .expect("invoices recorded")
        })
        .await;
        let (laiterie, of_laiterie) = counted(async || {
            read_spending_of_supplier_inner(
                ports.unit,
                &VatOfTheVenue(ports.unit),
                station_time.as_ref(),
                supplier_id::LAITERIE,
                None,
                SpendingPeriodGiven::Month,
            )
            .await
            .expect("the spending of Laiterie exemple")
            .expect("invoices recorded")
        })
        .await;
        (spending, of_the_spending, laiterie, of_laiterie)
    };

    more_invoices_of_laiterie(ports.unit, 1, 10).await;
    let (ten, spending_of_ten, laiterie_of_ten, of_laiterie_of_ten) = reads().await;
    more_invoices_of_laiterie(ports.unit, 11, 90).await;
    let (hundred, spending_of_a_hundred, laiterie_of_a_hundred, of_laiterie_of_a_hundred) =
        reads().await;

    assert_eq!(ten.suppliers[0].invoices_shown, "14 factures");
    assert_eq!(hundred.suppliers[0].invoices_shown, "104 factures");
    assert_ne!(
        laiterie_of_ten.bought_most,
        laiterie_of_a_hundred.bought_most
    );
    assert_eq!(spending_of_ten, spending_of_a_hundred, "the spending");
    assert_eq!(
        of_laiterie_of_ten, of_laiterie_of_a_hundred,
        "the spending of Laiterie exemple"
    );
    // The suppliers, the list of the invoices, the invoices of the period in three statements and
    // the venue; for one supplier, the articles and every offer besides.
    assert_eq!((spending_of_ten, of_laiterie_of_ten), (6, 8));
}
