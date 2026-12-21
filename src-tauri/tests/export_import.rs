//! What an export of the data folder keeps through an import into an empty station, read back
//! through the operations of the application: a component on demand (CPT-14.13), and the invoices
//! of the example data with their lines, their files and the labels confirmed (CPT-29.10).
//! Examples of a fictional tea room and of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::sync::Arc;

use comptoir_example_data::{example_data, invoice_files, offer_id};
use comptoir_journal::Actor;
use comptoir_journal::testing::FixedClock;
use comptoir_journal::testing::contract::time;
use comptoir_lib::adapters::{ShellTime, SystemClock, UuidV7Generator};
use comptoir_lib::commands::{
    add_component_inner, change_component_inner, create_article_inner, create_recipe_inner,
    list_invoices_inner, read_recipe_inner, record_invoice_inner,
};
use comptoir_lib::contract::{InvoiceFilter, ShownInvoiceState};
use comptoir_lib::example_data::{load_example_data, the_invoice_to_read_as_read};
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::recipes::Recipes;
use comptoir_lib::venue::VatOfTheVenue;
use comptoir_purchasing::{
    AddInvoicePorts, AddInvoiceRequest, InvoiceId, InvoiceLineLink, InvoiceListing,
    KeepInvoiceReadingPorts, KeepInvoiceReadingRequest, LeaveInvoiceLineRequest,
    LinkInvoiceLinePorts, ListPurchasePricesOfOfferPorts, add_invoice_to_read,
    keep_invoice_reading, leave_invoice_line, list_purchase_prices_of_offer,
};
use comptoir_sqlite::Database;
use serde_json::{Value, json};
use support::{NOW, OnSqlite, arguments, id_of, json_of};
use tempfile::TempDir;
use uuid::Uuid;

/// Recipes composed on the database given, as the application composes it.
async fn recipes_on(database: &Database) -> Recipes {
    let station = database
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    Recipes::of_the_person_at_the_station(
        database,
        station,
        Arc::new(FixedClock::at(time(NOW))),
        Arc::new(UuidV7Generator),
    )
}

/// Each component of the recipe read, with whether it is on demand.
async fn on_demand_of(recipes: &Recipes, recipe: &str) -> Vec<(Value, Value)> {
    let read = read_recipe_inner(&recipes.ports(), id_of(recipe))
        .await
        .expect("the recipe");
    json_of(read)["components"]
        .as_array()
        .expect("the components")
        .iter()
        .map(|line| (line["id"].clone(), line["onDemand"].clone()))
        .collect()
}

/// CPT-14.13 AC4: a cup whose milk is on demand, exported and imported into an empty station,
/// reads its milk still on demand and its tea counted.
#[tokio::test]
async fn cpt_14_13_ac4_a_component_on_demand_exported_and_imported_is_still_on_demand() {
    let elsewhere = TempDir::new().expect("a folder");
    let exported = OnSqlite::new().await;
    let recipes = recipes_on(&exported.database).await;
    let article = async |name: &str, unit: &str| {
        let creation = json!({ "name": name, "type": "ingredient", "unit": unit });
        create_article_inner(&exported.ports().await, arguments(creation))
            .await
            .expect("the article")
            .id
    };
    let (tea, milk) = (
        article("Thé exemple", "gram").await,
        article("Lait exemple", "millilitre").await,
    );
    let cup = create_recipe_inner(
        &recipes.ports(),
        arguments(json!({
            "name": "Tasse exemple",
            "yield": { "value": "1", "unit": "piece" },
            "yieldNoun": "tasse",
        })),
    )
    .await
    .expect("the cup")
    .id;
    let line = async |article: &str, quantity: Value| {
        let addition = json!({ "articleId": article, "quantity": quantity });
        json_of(
            add_component_inner(&recipes.ports(), id_of(&cup), arguments(addition))
                .await
                .expect("the line"),
        )["id"]
            .clone()
    };
    let tea_line = line(&tea, json!({ "value": "4", "unit": "gram" })).await;
    let milk_line = line(&milk, json!({ "value": "20", "unit": "millilitre" })).await;
    change_component_inner(
        &recipes.ports(),
        id_of(&cup),
        id_of(milk_line.as_str().expect("an identifier")),
        arguments(json!({ "onDemand": true })),
    )
    .await
    .expect("the milk on demand");
    let file = elsewhere.path().join("Comptoir 2026-11-30.comptoir");
    exported
        .database
        .export(&file, &FixedClock::at(time(NOW)), "1.2.3-exemple")
        .await
        .expect("the export");
    let folder = TempDir::new().expect("a data folder");
    let empty = Database::open(folder.path()).await.expect("the database");

    empty
        .import_into_empty(&file, import_day())
        .await
        .expect("the import");

    let imported = recipes_on(&empty).await;
    assert_eq!(
        on_demand_of(&imported, &cup).await,
        [(tea_line, json!(false)), (milk_line, json!(true))]
    );
}

/// The tables of the invoices: each invoice, its file, its readings, its lines, and the labels
/// confirmed of each supplier.
const TABLES_OF_THE_INVOICES: [&str; 5] = [
    "invoice",
    "invoice_file",
    "invoice_reading",
    "invoice_line",
    "invoice_label",
];

/// Every row of a table, each column written as SQLite quotes it, a file's bytes as their
/// hexadecimal digits, the rows sorted: what the table holds, byte for byte.
async fn rows_of(database: &Database, table: &str) -> Vec<String> {
    let columns: Vec<String> =
        sqlx::query_scalar("SELECT name FROM pragma_table_info(?1) ORDER BY cid")
            .bind(table)
            .fetch_all(database.pool())
            .await
            .expect("the columns");
    let quoted: Vec<String> = columns
        .iter()
        .map(|column| format!("quote(\"{column}\")"))
        .collect();
    let statement = format!(
        "SELECT {} FROM \"{table}\"",
        quoted.join(" || char(31) || ")
    );
    let mut rows: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(statement))
        .fetch_all(database.pool())
        .await
        .expect("the rows");
    rows.sort();
    rows
}

/// Purchasing of the person at the station on a database, at the set's today.
async fn purchasing_on(database: &Database) -> Purchasing {
    let station = database
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    let ShellTime {
        clock,
        station_time,
    } = ShellTime::starting(Some(example_data().today), SystemClock, database)
        .await
        .expect("a noon");
    Purchasing::of_the_person_at_the_station(
        database,
        station,
        clock,
        Arc::new(UuidV7Generator),
        station_time,
    )
}

/// EX-2041 dropped, read as its reading answers it, each line its supplier's labels do not match
/// left, then recorded; and a photo dropped, waiting to be read.
async fn ex_2041_recorded_and_a_photo_waiting(purchasing: &Purchasing) -> (InvoiceId, InvoiceId) {
    let set = example_data();
    let ports = purchasing.ports().await;
    let add = || AddInvoicePorts {
        writes: ports.unit,
        ids: ports.ids,
        clock: &SystemClock,
    };
    let pdf = invoice_files()
        .into_iter()
        .find(|file| file.name == set.invoice_to_read.file_name)
        .expect("the file of EX-2041");
    let dropped = add_invoice_to_read(
        add(),
        AddInvoiceRequest {
            file_name: pdf.name.to_string(),
            bytes: pdf.bytes,
            actor: Actor::Person,
        },
    )
    .await
    .expect("the unit")
    .expect("EX-2041 dropped");
    let keep = KeepInvoiceReadingPorts {
        writes: ports.unit,
        ids: ports.ids,
        station_time: ports.station_time,
    };
    let read = keep_invoice_reading(
        keep,
        KeepInvoiceReadingRequest {
            invoice_id: dropped.id(),
            answer: Ok(the_invoice_to_read_as_read(&set)),
            reading: None,
            actor: Actor::Person,
        },
    )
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
    record_invoice_inner(&ports, &VatOfTheVenue(ports.unit), read.id().into())
        .await
        .expect("EX-2041 recorded");
    let mut photo = vec![0xFF, 0xD8, 0xFF, 0xE0];
    photo.extend_from_slice(b"photo exemple d'une facture");
    let waiting = add_invoice_to_read(
        add(),
        AddInvoiceRequest {
            file_name: "photo-exemple.jpg".to_string(),
            bytes: photo,
            actor: Actor::Person,
        },
    )
    .await
    .expect("the unit")
    .expect("the photo dropped");
    (read.id(), waiting.id())
}

/// CPT-29.10 AC4: the example data with EX-2041 recorded and a photo waiting to be read, exported
/// then imported into an empty station, holds the eleven invoices recorded and the photo waiting,
/// their lines, their readings and the labels confirmed, each row and each file byte for byte as
/// exported; and the butter's price of 28 November 2026 still names EX-2041 as its source.
#[tokio::test]
async fn cpt_29_10_ac4_the_invoices_their_lines_their_files_and_the_labels_are_exported_and_imported_byte_for_byte()
 {
    let exported_folder = TempDir::new().expect("a data folder");
    let exported = Database::open(exported_folder.path())
        .await
        .expect("the database");
    let station = exported
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    load_example_data(&exported, station, &example_data())
        .await
        .expect("the example data");
    let purchasing = purchasing_on(&exported).await;
    let (ex_2041, photo) = ex_2041_recorded_and_a_photo_waiting(&purchasing).await;
    let elsewhere = TempDir::new().expect("a folder");
    let file = elsewhere.path().join("Comptoir 2026-11-30.comptoir");
    exported
        .export(&file, &FixedClock::at(time(NOW)), "1.2.3-exemple")
        .await
        .expect("the export");
    let folder = TempDir::new().expect("a data folder");
    let empty = Database::open(folder.path()).await.expect("the database");

    empty
        .import_into_empty(&file, import_day())
        .await
        .expect("the import");

    for table in TABLES_OF_THE_INVOICES {
        assert_eq!(
            rows_of(&empty, table).await,
            rows_of(&exported, table).await,
            "{table}"
        );
    }
    let imported = purchasing_on(&empty).await;
    let ports = imported.ports().await;
    let every = InvoiceFilter {
        supplier_id: None,
        search: String::new(),
    };
    let listed = list_invoices_inner(
        ports.unit,
        &VatOfTheVenue(ports.unit),
        ports.station_time,
        every,
    )
    .await
    .expect("the invoices");
    let states: Vec<(Uuid, ShownInvoiceState)> = listed
        .invoices
        .iter()
        .map(|invoice| (invoice.id, invoice.state))
        .collect();
    assert_eq!(states.len(), 12, "{states:?}");
    assert_eq!(states[0], (Uuid::from(photo), ShownInvoiceState::ToRead));
    assert_eq!(
        states[1],
        (Uuid::from(ex_2041), ShownInvoiceState::Recorded)
    );
    assert!(
        states[1..]
            .iter()
            .all(|(_, state)| *state == ShownInvoiceState::Recorded),
        "{states:?}"
    );
    let file_of_the_photo = ports
        .unit
        .find_invoice_file(photo)
        .await
        .expect("the file")
        .expect("a file kept");
    assert!(
        file_of_the_photo
            .bytes()
            .starts_with(&[0xFF, 0xD8, 0xFF, 0xE0])
    );
    let prices = list_purchase_prices_of_offer(
        ListPurchasePricesOfOfferPorts {
            offers: ports.unit,
            prices: ports.unit,
            station_time: ports.station_time,
        },
        offer_id::BEURRE_LAITERIE.into(),
    )
    .await
    .expect("the prices")
    .expect("the offer")
    .prices;
    let of_the_28th = prices
        .iter()
        .find(|price| price.date().to_string() == "2026-11-28")
        .expect("the price of 28 November 2026");
    assert_eq!(of_the_28th.invoice_id(), Some(ex_2041));
    drop((purchasing, imported));
    exported.close().await;
    empty.close().await;
}

/// The day of the imports of these tests, at the station.
fn import_day() -> comptoir_kernel::CalendarDay {
    comptoir_kernel::CalendarDay::parse("2026-03-02").expect("a day")
}
