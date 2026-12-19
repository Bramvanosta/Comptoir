//! The prices of an offer with their invoice, and the list of the articles saying since when each
//! price applies with its invoice, ask as many statements beside 100 other invoices as beside 10
//! (CPT-29.17): the invoices and the writes of their recordings are read once for every price,
//! never once a price. The statements are counted by `comptoir_sqlite::testing::statements`, this
//! test alone in its binary. Every label and number is an example of a fictional pastry shop.

use std::sync::Arc;

use comptoir_example_data::{example_data, offer_id};
use comptoir_journal::{Actor, Entries, Outcome, StationId, WriteUnit};
use comptoir_kernel::{Amount, Ratio};
use comptoir_lib::adapters::{ShellTime, SystemClock, UuidV7Generator};
use comptoir_lib::commands::{
    list_shown_articles_inner, list_shown_purchase_prices_of_offer_inner,
};
use comptoir_lib::contract::{ArticleFilter, ShownUnitPrice};
use comptoir_lib::example_data::load_example_data;
use comptoir_lib::journal::Journal;
use comptoir_lib::purchasing::Purchasing;
use comptoir_purchasing::testing::{an_invoice, an_invoice_file, an_invoice_line};
use comptoir_purchasing::{InvoiceLineLink, InvoiceRepository, InvoiceState};
use comptoir_sqlite::test_database::TestDatabase;
use comptoir_sqlite::testing::statements::counted;
use comptoir_sqlite::{SqliteStores, SqliteWriteUnit};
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
async fn the_prices_and_the_articles_with_their_invoice_ask_as_many_statements_beside_100_other_invoices_as_beside_10()
 {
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
    let journal = Journal::on(database.database(), station, station_time);
    let ports = purchasing.ports().await;
    let journal_ports = journal.ports().await.expect("the journal");
    let butter = offer_id::BEURRE_LAITERIE;
    let read = async || {
        let prices = counted(async || {
            list_shown_purchase_prices_of_offer_inner(&ports, &journal_ports, butter)
                .await
                .expect("the prices")
        })
        .await;
        let articles = counted(async || {
            list_shown_articles_inner(
                &ports,
                ArticleFilter {
                    search: String::new(),
                    article_type: None,
                    without: None,
                },
            )
            .await
            .expect("the articles")
        })
        .await;
        (prices, articles)
    };

    other_invoices(ports.unit, 0, 10).await;
    let ((prices, prices_for_ten), (articles, articles_for_ten)) = read().await;
    other_invoices(ports.unit, 10, 90).await;
    let ((_, prices_for_a_hundred), (_, articles_for_a_hundred)) = read().await;

    let with_their_invoice = prices
        .prices
        .iter()
        .filter(|price| price.source.is_some())
        .count();
    assert!(
        with_their_invoice >= 2,
        "{with_their_invoice} prices with their invoice"
    );
    let since_an_invoice = articles
        .articles
        .iter()
        .filter(|article| {
            matches!(&article.unit_price, ShownUnitPrice::Priced { since_shown, .. } if since_shown.contains(", facture "))
        })
        .count();
    assert!(
        since_an_invoice >= 2,
        "{since_an_invoice} articles since an invoice"
    );
    assert_eq!(prices_for_a_hundred, prices_for_ten, "as many statements");
    assert_eq!(
        articles_for_a_hundred, articles_for_ten,
        "as many statements"
    );
    assert_eq!(prices_for_ten, 6, "the statements of the prices");
    assert_eq!(articles_for_ten, 4, "the statements of the articles");
}
