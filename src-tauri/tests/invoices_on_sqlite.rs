//! Recording an invoice on SQLite (CPT-29.12, AC3), on the example data loaded: EX-2041 dropped,
//! read as its reading answers it, matched by the labels its supplier's invoices confirmed, its
//! lines left that match nothing, then recorded in one write unit, kept whole with its entries of
//! the source `invoice`; or kept not at all when the unit fails after its prices; and recorded once
//! when two units record it from two connections. And EX-2041 reviewed on the commands (CPT-29.14):
//! read on the wire with its words, a line created, a price corrected and a rate refused from the
//! JSON a shell sends, kept on SQLite, and the invoice discarded with its file and its lines. An
//! invoice recorded on the commands (CPT-29.17): its answer and a refusal on its line on the wire,
//! its price kept with its invoice. And the spending per supplier on the wire (CPT-29.15), read
//! from the invoices recorded on SQLite, EX-2041 recorded among them. Every label, number and
//! figure is an example of a fictional pastry shop.

use std::sync::Arc;

use comptoir_example_data::{
    ExampleInvoiceAsRead, example_data, invoice_files, offer_id, supplier_id,
};
use comptoir_journal::{Actor, Source, StationId};
use comptoir_lib::adapters::{ShellTime, SystemClock, UuidV7Generator};
use comptoir_lib::commands::{
    change_invoice_inner, correct_invoice_line_inner, create_article_for_invoice_line_inner,
    discard_invoice_inner, read_invoice_inner, read_spending_inner,
    read_spending_of_supplier_inner, record_invoice_inner,
};
use comptoir_lib::contract::{
    ArticleOfAnInvoiceLine, InvoiceChangeGiven, InvoiceLineCorrectionGiven, SpendingPeriodGiven,
};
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
use comptoir_sqlite::SqliteReadingLedger;
use comptoir_sqlite::test_database::TestDatabase;
use comptoir_sqlite::testing::one_after_the_other;
use serde_json::json;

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
                proposal: None,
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

/// EX-2041 as `read_invoice` answers it on the wire, read without a reading of the ledger.
async fn on_the_wire(loaded: &Loaded, id: InvoiceId) -> serde_json::Value {
    let ports = loaded.purchasing.ports().await;
    let ledger = SqliteReadingLedger::on(loaded.database.database());
    let read = read_invoice_inner(
        ports.unit,
        &VatOfTheVenue(ports.unit),
        &ledger,
        ports.station_time,
        id.into(),
    )
    .await
    .expect("the invoice read");
    serde_json::to_value(read).expect("JSON")
}

#[tokio::test]
async fn cpt_29_14_ac1_ex_2041_read_on_sqlite_goes_on_the_wire_with_its_words() {
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041_to_record().await;

    let read = on_the_wire(&loaded, id).await;

    assert_eq!(read["state"], json!("to_review"));
    assert_eq!(read["title"], json!("Facture EX-2041"));
    assert_eq!(read["fields"]["number"], json!("EX-2041"));
    assert_eq!(read["fields"]["canChange"], json!(true));
    assert_eq!(read["linesMeta"], json!("4, dont 1 hausse"));
    assert_eq!(
        read["lines"][0]["price"],
        json!({ "kind": "change", "before": "9,40\u{A0}\u{20AC}", "after": "9,60\u{A0}\u{20AC}", "tone": "bad" })
    );
    assert_eq!(read["lines"][0]["state"], json!("linked"));
    assert_eq!(read["lines"][2]["state"], json!("left"));
    assert_eq!(read["total"]["heading"], json!("Total des lignes"));
    assert_eq!(
        read["total"]["checked"],
        json!({ "shown": "\u{E9}gal au montant de la facture", "tone": "good" })
    );
    assert_eq!(read["recordShown"], json!("Enregistrer 1 prix"));
    assert_eq!(read["canRecord"], json!(true));
    assert_eq!(read["recordHelp"], json!(null));
    assert_eq!(read["file"]["isAPhoto"], json!(false));
    assert_eq!(read["file"]["readShown"], json!(null));
    assert_eq!(read["file"]["costShown"], json!(null));
}

#[tokio::test]
async fn cpt_29_14_ac2_the_mascarpone_created_from_the_wire_is_kept_on_sqlite_to_create() {
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041_to_record().await;
    let mascarpone = loaded.invoice(id).await.lines()[2].id();
    let ports = loaded.purchasing.ports().await;
    let article: ArticleOfAnInvoiceLine = serde_json::from_value(json!({
        "name": "Mascarpone 40 %",
        "type": "ingredient",
        "unit": "gram",
        "packSize": { "value": "500", "unit": "gram" },
    }))
    .expect("an article from the wire");

    create_article_for_invoice_line_inner(&ports, id.into(), mascarpone.into(), article)
        .await
        .expect("the line marked to create its article");

    let kept = loaded.invoice(id).await;
    let InvoiceLineLink::ToCreate(to_create) = kept.lines()[2].link() else {
        panic!("not to create: {:?}", kept.lines()[2].link());
    };
    assert_eq!(to_create.name.value(), "Mascarpone 40 %");
    let read = on_the_wire(&loaded, id).await;
    assert_eq!(read["lines"][2]["state"], json!("to_create"));
    assert_eq!(read["recordShown"], json!("Enregistrer 2 prix"));
}

#[tokio::test]
async fn cpt_29_14_ac3_the_butter_corrected_from_the_wire_is_kept_on_sqlite_and_a_rate_refused_on_its_field()
 {
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041_to_record().await;
    let butter = loaded.invoice(id).await.lines()[0].id();
    let ports = loaded.purchasing.ports().await;
    let correction: InvoiceLineCorrectionGiven =
        serde_json::from_value(json!({ "unitPrice": "9,70 \u{20AC}" })).expect("from the wire");

    correct_invoice_line_inner(&ports, id.into(), butter.into(), correction)
        .await
        .expect("the price corrected");

    let kept = loaded.invoice(id).await;
    let read = on_the_wire(&loaded, id).await;
    assert_eq!(read["lines"][0]["unitPrice"], json!("9,70"));
    assert!(kept.lines()[0].unit_price().is_some());
    let refused: InvoiceLineCorrectionGiven =
        serde_json::from_value(json!({ "vatRate": "250" })).expect("from the wire");
    let refused = correct_invoice_line_inner(&ports, id.into(), butter.into(), refused)
        .await
        .expect_err("a rate of 250 refused");
    let refused = serde_json::to_value(refused).expect("JSON");
    assert_eq!(refused["kind"], json!("invalid_input"));
    assert_eq!(refused["data"]["field"], json!("vatRate"));
    let unknown_field =
        serde_json::from_value::<InvoiceLineCorrectionGiven>(json!({ "rate": "5,5" }));
    assert!(unknown_field.is_err());
}

/// Aperçu in these tests, which opens nothing and keeps no copy.
struct NothingOpened;

impl comptoir_lib::commands::InvoiceFileOpening for NothingOpened {
    async fn open_in_preview(
        &self,
        _id: uuid::Uuid,
        _name: &str,
        _bytes: &[u8],
    ) -> Result<(), String> {
        Ok(())
    }

    async fn forget(&self, _id: uuid::Uuid) {}
}

#[tokio::test]
async fn cpt_29_14_ac4_ex_2041_discarded_on_sqlite_keeps_neither_its_rows_nor_its_file() {
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041_to_record().await;
    let (invoices, files, lines) = (
        loaded.rows_of("invoice").await,
        loaded.rows_of("invoice_file").await,
        loaded.rows_of("invoice_line").await,
    );
    let ports = loaded.purchasing.ports().await;

    discard_invoice_inner(&ports, &NothingOpened, id.into())
        .await
        .expect("the invoice discarded");

    assert_eq!(loaded.rows_of("invoice").await, invoices - 1);
    assert_eq!(loaded.rows_of("invoice_file").await, files - 1);
    assert_eq!(loaded.rows_of("invoice_line").await, lines - 4);
    let again = discard_invoice_inner(&ports, &NothingOpened, id.into())
        .await
        .expect_err("discarded once");
    assert_eq!(
        serde_json::to_value(again).expect("JSON")["kind"],
        json!("unknown_invoice")
    );
}

/// CPT-29.17 AC2: EX-2041 recorded through the command on SQLite answers on the wire the write of
/// its recording, which the invoice keeps, the banner's sentence and the butter to open; its price
/// of 28 November 2026 is kept with EX-2041 as its source.
#[tokio::test]
async fn cpt_29_17_ac2_ex_2041_recorded_on_sqlite_answers_its_write_and_keeps_its_price_with_its_invoice()
 {
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041_to_record().await;
    let ports = loaded.purchasing.ports().await;

    let recorded = record_invoice_inner(&ports, &VatOfTheVenue(ports.unit), id.into())
        .await
        .expect("EX-2041 recorded");

    let wire = serde_json::to_value(&recorded).expect("JSON");
    assert_eq!(
        wire["said"],
        json!("1 prix enregistr\u{E9} depuis la facture EX-2041")
    );
    assert_eq!(
        wire["articleId"],
        json!(comptoir_example_data::article_id::BEURRE.to_string())
    );
    let InvoiceState::Recorded { write, .. } = *loaded.invoice(id).await.state() else {
        panic!("EX-2041 is recorded");
    };
    assert_eq!(wire["write"], json!(write.to_string()));
    let prices = loaded.prices_of_the_butter().await;
    let of_the_28th = prices
        .iter()
        .find(|price| price.date().to_string() == "2026-11-28")
        .expect("the price of 28 November 2026");
    assert_eq!(of_the_28th.invoice_id(), Some(id));
}

/// CPT-29.17 AC4: EX-2041 dated 2 October 2026 with its butter at 9,20 € is refused on the wire
/// `date_priced_by_an_invoice`, on the butter's line, with EX-2012, and nothing is kept.
#[tokio::test]
async fn cpt_29_17_ac4_a_day_priced_by_ex_2012_is_refused_on_the_wire_on_its_line() {
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041_to_record().await;
    let butter = loaded.invoice(id).await.lines()[0].id();
    let ports = loaded.purchasing.ports().await;
    let dated: InvoiceChangeGiven =
        serde_json::from_value(json!({ "date": "2026-10-02" })).expect("from the wire");
    change_invoice_inner(&ports, &VatOfTheVenue(ports.unit), id.into(), dated)
        .await
        .expect("dated 2 October 2026");
    let priced: InvoiceLineCorrectionGiven =
        serde_json::from_value(json!({ "unitPrice": "9,20" })).expect("from the wire");
    correct_invoice_line_inner(&ports, id.into(), butter.into(), priced)
        .await
        .expect("the butter at 9,20 \u{20AC}");

    let refused = record_invoice_inner(&ports, &VatOfTheVenue(ports.unit), id.into())
        .await
        .expect_err("refused");

    let refused = serde_json::to_value(refused).expect("JSON");
    assert_eq!(refused["kind"], json!("date_priced_by_an_invoice"));
    assert_eq!(
        refused["data"],
        json!({
            "lineId": uuid::Uuid::from(butter).to_string(),
            "invoiceId": comptoir_example_data::invoice_id(2).to_string(),
        })
    );
    assert!(
        refused["message"]
            .as_str()
            .is_some_and(|message| message.contains("EX-2012")),
        "{refused}"
    );
    assert_eq!(loaded.invoice(id).await.state(), &InvoiceState::ToReview);
}

/// The spending of November and Laiterie exemple's, as their commands answer them on the wire.
async fn spending_on_the_wire(loaded: &Loaded) -> (serde_json::Value, serde_json::Value) {
    let ports = loaded.purchasing.ports().await;
    let venue = VatOfTheVenue(ports.unit);
    let period: SpendingPeriodGiven = serde_json::from_value(json!("month")).expect("a period");
    let spending = read_spending_inner(ports.unit, &venue, ports.station_time, None, period)
        .await
        .expect("the spending");
    let laiterie = read_spending_of_supplier_inner(
        ports.unit,
        &venue,
        ports.station_time,
        supplier_id::LAITERIE,
        Some("2026-11".to_string()),
        period,
    )
    .await
    .expect("the spending of Laiterie exemple");
    (
        serde_json::to_value(spending).expect("JSON"),
        serde_json::to_value(laiterie).expect("JSON"),
    )
}

#[tokio::test]
async fn cpt_29_15_ac1_ac2_the_spending_read_from_the_invoices_on_sqlite_goes_on_the_wire_with_its_words()
 {
    let loaded = Loaded::new().await;

    let (spending, laiterie) = spending_on_the_wire(&loaded).await;

    assert_eq!(spending["month"], json!("2026-11"));
    assert_eq!(spending["period"], json!("month"));
    assert_eq!(
        spending["subtitle"],
        json!("6 fournisseurs, 561,30\u{A0}\u{20AC} d'achats en novembre")
    );
    assert_eq!(spending["title"], json!("Achats de novembre"));
    assert_eq!(
        spending["meta"],
        json!("hors taxes, d'apr\u{E8}s 6 factures lues")
    );
    assert_eq!(
        spending["suppliers"][0],
        json!({
            "supplierId": supplier_id::LAITERIE,
            "name": "Laiterie exemple",
            "invoicesShown": "2 factures",
            "hasNoInvoice": false,
            "shareDrawn": "55.32",
            "shareShown": "55,3\u{A0}%",
            "amountShown": "310,50\u{A0}\u{20AC}",
        })
    );
    assert_eq!(
        spending["suppliers"][5]["invoicesShown"],
        json!("aucune facture")
    );
    assert_eq!(spending["suppliers"][5]["amountShown"], json!(null));
    assert_eq!(spending["totalShown"], json!("561,30\u{A0}\u{20AC}"));
    assert_eq!(
        laiterie["sentence"],
        json!("2 factures, 55,3\u{A0}% des achats du mois.")
    );
    assert_eq!(
        laiterie["monthsTotal"],
        json!({ "label": "Sur 3 mois", "detail": null, "amountShown": "671,50\u{A0}\u{20AC}" })
    );
    assert_eq!(
        laiterie["boughtMost"][2],
        json!({
            "label": "Le reste",
            "detail": "PARTICIPATION LIVRAISON",
            "amountShown": "4,50\u{A0}\u{20AC}",
        })
    );
}

#[tokio::test]
async fn cpt_29_15_ac3_ex_2041_recorded_on_sqlite_makes_laiterie_exemple_s_november_436_60_over_3_invoices()
 {
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041_to_record().await;
    let (before, _) = spending_on_the_wire(&loaded).await;
    recording!(loaded, loaded.purchasing.ports().await.unit, id)
        .expect("the unit")
        .expect("EX-2041 recorded");

    let (spending, laiterie) = spending_on_the_wire(&loaded).await;

    assert_eq!(before["suppliers"][0]["invoicesShown"], json!("2 factures"));
    assert_eq!(
        spending["suppliers"][0]["invoicesShown"],
        json!("3 factures")
    );
    assert_eq!(
        spending["suppliers"][0]["amountShown"],
        json!("436,60\u{A0}\u{20AC}")
    );
    assert_eq!(spending["totalShown"], json!("687,40\u{A0}\u{20AC}"));
    assert_eq!(
        spending["meta"],
        json!("hors taxes, d'apr\u{E8}s 7 factures lues")
    );
    assert_eq!(laiterie["amountShown"], json!("436,60\u{A0}\u{20AC}"));
}

#[tokio::test]
async fn cpt_29_15_ac4_a_month_and_a_period_from_the_wire_are_read_and_an_unknown_supplier_is_refused()
 {
    let loaded = Loaded::new().await;
    let ports = loaded.purchasing.ports().await;
    let venue = VatOfTheVenue(ports.unit);
    let three: SpendingPeriodGiven =
        serde_json::from_value(json!("three_months")).expect("a period");

    let spending = read_spending_inner(
        ports.unit,
        &venue,
        ports.station_time,
        Some("2026-11".to_string()),
        three,
    )
    .await
    .expect("the spending");
    let unknown = read_spending_of_supplier_inner(
        ports.unit,
        &venue,
        ports.station_time,
        uuid::Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00e8),
        None,
        three,
    )
    .await
    .expect_err("an unknown supplier");

    let spending = serde_json::to_value(spending).expect("JSON");
    assert_eq!(
        spending["subtitle"],
        json!("6 fournisseurs, 1\u{202F}131,30\u{A0}\u{20AC} d'achats sur 3 mois")
    );
    assert_eq!(spending["suppliers"][0]["shareShown"], json!("59,4\u{A0}%"));
    assert!(serde_json::from_value::<SpendingPeriodGiven>(json!("week")).is_err());
    assert_eq!(
        serde_json::to_value(unknown).expect("JSON")["kind"],
        json!("unknown_supplier")
    );
}
