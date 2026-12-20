//! What the price of a line of an invoice changes, as the command answers it, asks as many
//! statements beside 100 other invoices as beside 10 (CPT-29.17): the butter's line of EX-2041,
//! its recipes and margins costed once, its offers compared once. The statements are counted by
//! `comptoir_sqlite::testing::statements`, this test alone in its binary. Every label and number is
//! an example of a fictional pastry shop.

use std::sync::Arc;

use comptoir_example_data::{example_data, invoice_files};
use comptoir_journal::{Actor, Entries, Outcome, StationId, WriteUnit};
use comptoir_kernel::{Amount, Ratio, TimeZone};
use comptoir_lib::adapters::{ShellTime, SystemClock, UuidV7Generator};
use comptoir_lib::commands::{read_invoice_inner, read_invoice_line_change_inner};
use comptoir_lib::contract::CountedParts;
use comptoir_lib::example_data::{load_example_data, the_invoice_to_read_as_read};
use comptoir_lib::profitability::{CostsPorts, FullCostsPorts};
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::recipes::Recipes;
use comptoir_lib::venue::{
    MADE_AT_THE_OPENING, VatOfTheVenue, VenueMakingPorts, VenueSettings, venue_made_when_none,
};
use comptoir_purchasing::testing::{an_invoice, an_invoice_file, an_invoice_line};
use comptoir_purchasing::{
    AddInvoicePorts, AddInvoiceRequest, InvoiceLineLink, InvoiceRepository, InvoiceState,
    KeepInvoiceReadingPorts, KeepInvoiceReadingRequest, add_invoice_to_read, keep_invoice_reading,
};
use comptoir_sqlite::test_database::TestDatabase;
use comptoir_sqlite::testing::statements::counted;
use comptoir_sqlite::{SqliteReadingLedger, SqliteStores, SqliteWriteUnit};
use uuid::Uuid;

/// `count` other invoices to review of one line each, kept outside the journal as a test keeps
/// them.
async fn other_invoices(unit: &SqliteWriteUnit, from: u32, count: u32) {
    let invoices: Vec<_> = (from..from + count)
        .map(|n| {
            let id = Uuid::from_u128(0xd100_0000_0000_4000_8000_0000_0000_0000 | u128::from(n));
            let line = Uuid::from_u128(0xd200_0000_0000_4000_8000_0000_0000_0000 | u128::from(n));
            an_invoice()
                .with_id(id.into())
                .numbered(&format!("EX-{n:04}"))
                .dated("2026-11-04")
                .in_the_state(InvoiceState::ToReview)
                .with_line(
                    an_invoice_line()
                        .with_id(line.into())
                        .labelled("BEURRE DX 82% PLQ 1KG")
                        .of_packs(Some(Ratio::from(2)))
                        .at(Some(Amount::of_cents(940)))
                        .amounting_to(Some(Amount::of_cents(1880)))
                        .linked(InvoiceLineLink::ToLink)
                        .build(),
                )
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
async fn a_lines_change_asks_as_many_statements_beside_100_other_invoices_as_beside_10() {
    let database = TestDatabase::new().await;
    let station: StationId = database
        .database()
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    let set = example_data();
    load_example_data(database.database(), station, &set)
        .await
        .expect("the example data");
    let paris = TimeZone::parse("Europe/Paris").expect("an example zone");
    venue_made_when_none(
        database.database(),
        station,
        MADE_AT_THE_OPENING,
        VenueMakingPorts {
            clock: Arc::new(SystemClock),
            ids: Arc::new(UuidV7Generator),
            time_zone: &paris,
        },
    )
    .await
    .expect("the venue made");
    let ShellTime {
        clock,
        station_time,
    } = ShellTime::starting(Some(set.today), SystemClock, database.database())
        .await
        .expect("a noon");
    let purchasing = Purchasing::of_the_person_at_the_station(
        database.database(),
        station,
        Arc::clone(&clock),
        Arc::new(UuidV7Generator),
        Arc::clone(&station_time),
    );
    let recipes = Recipes::of_the_person_at_the_station(
        database.database(),
        station,
        Arc::clone(&clock),
        Arc::new(UuidV7Generator),
    );
    let venue = VenueSettings::of_the_person_at_the_station(
        database.database(),
        station,
        clock,
        Arc::new(UuidV7Generator),
        Arc::clone(&station_time),
    );
    let ledger = SqliteReadingLedger::on(database.database());
    let ports = purchasing.ports().await;
    let file = invoice_files()
        .into_iter()
        .find(|file| file.name == set.invoice_to_read.file_name)
        .expect("the file of EX-2041");
    let added = add_invoice_to_read(
        AddInvoicePorts {
            writes: ports.unit,
            ids: ports.ids,
            clock: &SystemClock,
        },
        AddInvoiceRequest {
            file_name: file.name.to_string(),
            bytes: file.bytes,
            actor: Actor::Person,
        },
    )
    .await
    .expect("the unit")
    .expect("the invoice dropped");
    keep_invoice_reading(
        KeepInvoiceReadingPorts {
            writes: ports.unit,
            ids: ports.ids,
            station_time: ports.station_time,
        },
        KeepInvoiceReadingRequest {
            invoice_id: added.id(),
            answer: Ok(the_invoice_to_read_as_read(&set)),
            reading: None,
            actor: Actor::Person,
        },
    )
    .await
    .expect("the unit")
    .expect("the reading kept");
    let id = Uuid::from(added.id());
    let shown = read_invoice_inner(
        ports.unit,
        &VatOfTheVenue(ports.unit),
        &ledger,
        station_time.as_ref(),
        id,
    )
    .await
    .expect("the invoice read");
    let butter = shown
        .lines
        .iter()
        .find(|line| line.label == "BEURRE DX 82% PLQ 1KG")
        .expect("the butter's line")
        .id;
    let recipes_ports = recipes.ports();
    let venue_ports = venue.ports().await;
    let full = FullCostsPorts::of(CostsPorts::of(&ports, &recipes_ports), &venue_ports);
    let read = async || {
        counted(async || {
            read_invoice_line_change_inner(
                &full,
                &VatOfTheVenue(ports.unit),
                id,
                butter,
                CountedParts::ALL,
            )
            .await
            .expect("the change read")
            .expect("the butter changes its price")
        })
        .await
    };

    other_invoices(ports.unit, 0, 10).await;
    let (beside_ten, for_ten) = read().await;
    other_invoices(ports.unit, 10, 90).await;
    let (beside_a_hundred, for_a_hundred) = read().await;

    assert_eq!(beside_ten, beside_a_hundred);
    assert_eq!(beside_ten.recipes_shown, "6 recettes");
    assert_eq!(for_a_hundred, for_ten, "as many statements");
    assert_eq!(for_ten, 43, "the statements of the read");
}
