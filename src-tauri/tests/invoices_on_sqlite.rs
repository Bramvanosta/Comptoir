//! Recording an invoice on SQLite (CPT-29.12, AC3), on the example data loaded: EX-2041 dropped,
//! read as its reading answers it, matched by the labels its supplier's invoices confirmed, its
//! lines left that match nothing, then recorded in one write unit, kept whole with its entries of
//! the source `invoice`; or kept not at all when the unit fails after its prices; and recorded once
//! when two units record it from two connections. Every label, number and figure is an example of
//! a fictional pastry shop.

use std::sync::Arc;

use comptoir_example_data::{ExampleInvoiceAsRead, example_data, invoice_files, offer_id};
use comptoir_journal::{Actor, Source, StationId};
use comptoir_lib::adapters::{ShellTime, SystemClock, UuidV7Generator};
use comptoir_lib::example_data::load_example_data;
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::venue::VatOfTheVenue;
use comptoir_purchasing::{
    AddInvoicePorts, AddInvoiceRequest, Invoice, InvoiceAsRead, InvoiceId, InvoiceLineAsRead,
    InvoiceLineLink, InvoiceListing, InvoiceState, KeepInvoiceReadingPorts,
    KeepInvoiceReadingRequest, LeaveInvoiceLineRequest, LinkInvoiceLinePorts,
    ListPurchasePricesOfOfferPorts, PurchasePrice, RecordInvoicePorts, RecordInvoiceRequest,
    add_invoice_to_read, keep_invoice_reading, leave_invoice_line, list_purchase_prices_of_offer,
    record_invoice,
};
use comptoir_sqlite::test_database::TestDatabase;
use comptoir_sqlite::testing::one_after_the_other;

/// The example data loaded on a database of its own, and Purchasing of the person at the station
/// on it, at the set's today.
struct Loaded {
    database: TestDatabase,
    purchasing: Purchasing,
}

impl Loaded {
    async fn new() -> Self {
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
            station_time,
        );
        Self {
            database,
            purchasing,
        }
    }

    /// EX-2041 dropped, read as its reading answers it, each line its supplier's labels do not
    /// match left: to review, ready to record.
    async fn ex_2041_to_record(&self) -> InvoiceId {
        let set = example_data();
        let ports = self.purchasing.ports().await;
        let to_read = &set.invoice_to_read;
        let file = invoice_files()
            .into_iter()
            .find(|file| file.name == to_read.file_name)
            .expect("the file of EX-2041");
        let add = AddInvoicePorts {
            writes: ports.unit,
            ids: ports.ids,
            clock: &SystemClock,
        };
        let request = AddInvoiceRequest {
            file_name: file.name.to_string(),
            bytes: file.bytes,
            actor: Actor::Person,
        };
        let added = add_invoice_to_read(add, request)
            .await
            .expect("the unit")
            .expect("the invoice dropped");
        let keep = KeepInvoiceReadingPorts {
            writes: ports.unit,
            ids: ports.ids,
            station_time: ports.station_time,
        };
        let request = KeepInvoiceReadingRequest {
            invoice_id: added.id(),
            answer: Ok(as_read(&to_read.as_read)),
            reading: None,
            actor: Actor::Person,
        };
        let read = keep_invoice_reading(keep, request)
            .await
            .expect("the unit")
            .expect("the reading kept");
        for line in read.lines() {
            if matches!(line.link(), InvoiceLineLink::ToLink) {
                let request = LeaveInvoiceLineRequest {
                    invoice_id: read.id(),
                    line_id: line.id(),
                    actor: Actor::Person,
                };
                leave_invoice_line(LinkInvoiceLinePorts { writes: ports.unit }, request)
                    .await
                    .expect("the unit")
                    .expect("the line left");
            }
        }
        read.id()
    }

    async fn invoice(&self, id: InvoiceId) -> Invoice {
        let ports = self.purchasing.ports().await;
        ports
            .unit
            .find_invoice(id)
            .await
            .expect("the invoice")
            .expect("an invoice kept")
    }

    /// The prices of the butter of Laiterie exemple.
    async fn prices_of_the_butter(&self) -> Vec<PurchasePrice> {
        let ports = self.purchasing.ports().await;
        let read = ListPurchasePricesOfOfferPorts {
            offers: ports.unit,
            prices: ports.unit,
            station_time: ports.station_time,
        };
        list_purchase_prices_of_offer(read, offer_id::BEURRE_LAITERIE.into())
            .await
            .expect("the prices")
            .expect("the offer")
            .prices
    }

    async fn rows_of(&self, table: &str) -> usize {
        let held = self.database.database().held_data().await.expect("held");
        held.rows.iter().filter(|row| row.table == table).count()
    }
}

/// What a reading answers of the example, as the reading of the assistant gives it.
fn as_read(example: &ExampleInvoiceAsRead) -> InvoiceAsRead {
    InvoiceAsRead {
        is_an_invoice: example.is_an_invoice,
        supplier_written: Some(example.supplier_written.to_string()),
        supplier_proposed: example.supplier_proposed.map(str::to_string),
        number: Some(example.number.to_string()),
        date: Some(example.date.to_string()),
        amount_excluding_vat: Some(example.amount_excluding_vat.to_string()),
        vat: Some(example.vat.to_string()),
        amount_including_vat: Some(example.amount_including_vat.to_string()),
        lines: example
            .lines
            .iter()
            .map(|line| InvoiceLineAsRead {
                label: line.label.to_string(),
                quantity: Some(line.quantity.to_string()),
                pack_name: line.pack_name.map(str::to_string),
                unit_price: Some(line.unit_price.to_string()),
                amount: Some(line.amount.to_string()),
                vat_rate: Some(line.vat_rate.to_string()),
                article_proposed: line.article_proposed.map(str::to_string),
            })
            .collect(),
    }
}

/// Records the invoice through `writes`, a unit of Purchasing on SQLite.
macro_rules! recording {
    ($loaded:expr, $writes:expr, $id:expr) => {{
        let ports = $loaded.purchasing.ports().await;
        let record = RecordInvoicePorts {
            writes: $writes,
            venue: &VatOfTheVenue(ports.unit),
            ids: ports.ids,
            station_time: ports.station_time,
        };
        let request = RecordInvoiceRequest {
            invoice_id: $id,
            actor: Actor::Person,
        };
        record_invoice(record, request).await
    }};
}

#[tokio::test]
async fn ac3_ex_2041_matched_on_sqlite_is_recorded_its_write_kept_whole_each_entry_of_the_source_invoice()
 {
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041_to_record().await;
    let before = loaded.database.recorded().await.len();
    let prices_before = loaded.prices_of_the_butter().await.len();

    let recorded = recording!(loaded, loaded.purchasing.ports().await.unit, id);

    let recorded = recorded.expect("the unit").expect("EX-2041 recorded");
    let InvoiceState::Recorded { write, .. } = recorded.state() else {
        panic!("not recorded: {:?}", recorded.state());
    };
    let entries = loaded.database.recorded().await;
    let of_the_write: Vec<_> = entries[before..].iter().collect();
    assert!(!of_the_write.is_empty());
    for recorded in &of_the_write {
        assert_eq!(
            recorded.entry.write(),
            Some(*write),
            "{}",
            recorded.entry.object_id()
        );
        assert_eq!(
            recorded.entry.source(),
            Some(Source::Invoice),
            "{}",
            recorded.entry.object_id()
        );
    }
    assert!(
        of_the_write
            .iter()
            .any(|recorded| recorded.entry.object_id() == id.to_string())
    );
    let prices = loaded.prices_of_the_butter().await;
    assert_eq!(
        prices.len(),
        prices_before + 1,
        "the butter's price of 28 November"
    );
    let of_ex_2041 = prices
        .iter()
        .find(|price| price.date().to_string() == "2026-11-28")
        .expect("the butter's price of 28 November 2026");
    assert_eq!(of_ex_2041.invoice_id(), Some(id));
    assert_eq!(&loaded.invoice(id).await, &recorded);
}

#[tokio::test]
async fn ac3_a_failure_after_the_prices_of_ex_2041_keeps_nothing_of_its_recording() {
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041_to_record().await;
    let before = loaded.database.recorded().await;
    let prices_before = loaded.prices_of_the_butter().await;
    let labels_before = loaded.rows_of("invoice_label").await;
    let invoice_before = loaded.invoice(id).await;
    // A fault of the database once the prices and the labels are written: the invoice, written
    // last, is refused.
    sqlx::query(
        "CREATE TRIGGER fault_of_the_test BEFORE UPDATE ON invoice WHEN NEW.state = 'recorded' \
         BEGIN SELECT RAISE(ABORT, 'a fault of the test'); END",
    )
    .execute(loaded.database.pool())
    .await
    .expect("the fault");

    let recorded = recording!(loaded, loaded.purchasing.ports().await.unit, id);

    let failure = recorded.expect_err("the unit failed");
    assert!(
        failure.to_string().contains("a fault of the test"),
        "{failure}"
    );
    assert_eq!(loaded.database.recorded().await, before);
    assert_eq!(loaded.prices_of_the_butter().await, prices_before);
    assert_eq!(loaded.rows_of("invoice_label").await, labels_before);
    assert_eq!(loaded.invoice(id).await, invoice_before);
}

#[tokio::test]
async fn ac3_two_recordings_of_ex_2041_by_two_units_on_two_connections_keep_one_and_refuse_the_other()
 {
    let loaded = Loaded::new().await;
    let first_id = loaded.ex_2041_to_record().await;
    let second_id = loaded.ex_2041_to_record().await;
    let unit = loaded.purchasing.ports().await.unit;

    let (first, second) = one_after_the_other(
        unit,
        async |holding| recording!(loaded, holding, first_id),
        async || recording!(loaded, unit, second_id),
    )
    .await;

    let first = first.expect("the first unit").expect("the first recorded");
    assert!(matches!(first.state(), InvoiceState::Recorded { .. }));
    let refused = second
        .expect("the second unit ends without an error")
        .expect_err("the second recording is refused");
    assert_eq!(refused.outcome.word(), "invoice_already_recorded");
    assert!(matches!(
        loaded.invoice(second_id).await.state(),
        InvoiceState::ToReview
    ));
    let of_28_november = loaded
        .prices_of_the_butter()
        .await
        .into_iter()
        .filter(|price| price.date().to_string() == "2026-11-28")
        .count();
    assert_eq!(of_28_november, 1);
}
