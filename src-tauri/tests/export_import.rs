//! What an export of the data folder keeps through an import into an empty station, read back
//! through the operations of the application: a component on demand (CPT-14.13), and the invoices
//! of the example data with their lines, their files and the labels confirmed (CPT-29.10), and the
//! forecast of the example data with its sales, its charges, its scenarios and its entries
//! (CPT-27.35), and the facts of its articles for the label and the weights of its recipes after
//! baking (CPT-26.14). Examples of a fictional tea room and of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod forecast_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::sync::Arc;

use comptoir_example_data::{example_data, forecast_id, invoice_files, offer_id, rounded};
use comptoir_forecast::ForecastReading;
use comptoir_journal::Actor;
use comptoir_journal::testing::FixedClock;
use comptoir_journal::testing::contract::time;
use comptoir_kernel::Ratio;
use comptoir_kernel::testing::FixedStationTime;
use comptoir_lib::adapters::{ShellTime, SystemClock, UuidV7Generator};
use comptoir_lib::commands::{
    add_component_inner, add_scenario_change_inner, change_component_inner, create_article_inner,
    create_recipe_inner, create_scenario_inner, list_invoices_inner, list_shown_changes_inner,
    read_forecast_summary_inner, read_recipe_inner, read_scenario_inner, record_invoice_inner,
    remove_charge_change_inner, undo_write_inner,
};
use comptoir_lib::contract::{InvoiceFilter, JournalAction, JournalSaid, ShownInvoiceState};
use comptoir_lib::example_data::{LoadOptions, load_example_data, the_invoice_to_read_as_read};
use comptoir_lib::forecast_ports;
use comptoir_lib::journal::Journal;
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
use forecast_support::ForecastStation;
use forecast_support::in_memory::{NOON, as_json, given};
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

/// The set with its forecast, its venue made not subject to VAT, as the reference cases read it.
const WITHOUT_VAT: LoadOptions = LoadOptions {
    forecast: true,
    subject_to_vat: false,
};

/// The tables of the forecast (CPT-27.20), by name.
async fn tables_of_the_forecast(database: &Database) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT name FROM sqlite_schema WHERE type = 'table' AND name LIKE 'forecast%' \
         ORDER BY name",
    )
    .fetch_all(database.pool())
    .await
    .expect("the tables of the forecast")
}

/// The data of `exported` exported, then imported into an empty station composed as the
/// application composes it before the import, read through the same contexts after it.
async fn exported_and_imported(exported: &ForecastStation) -> ForecastStation {
    let elsewhere = TempDir::new().expect("a folder");
    let file = elsewhere.path().join("Comptoir 2026-11-30.comptoir");
    exported
        .database
        .export(&file, &FixedClock::at(time(NOW)), "1.2.3-exemple")
        .await
        .expect("the export");
    let folder = TempDir::new().expect("a data folder");
    let data = folder.path().to_path_buf();
    let empty = Database::open(&data).await.expect("the database");
    empty.station(&UuidV7Generator).await.expect("the station");
    empty.close().await;
    let imported = ForecastStation::opened(folder, &data).await;
    imported
        .database
        .import_into_empty(&file, import_day())
        .await
        .unwrap_or_else(|e| panic!("the import: {e}"));
    imported
}

/// The journal of a station, read at noon of the set's today, as Activité reads it.
fn journal_of(station: &ForecastStation) -> Journal {
    Journal::on(
        &station.database,
        station.station,
        Arc::new(FixedStationTime::at(time(NOON), 1)),
    )
}

/// Every change Activité shows, the latest first, as JSON.
async fn activite(journal: &Journal) -> Vec<Value> {
    let ports = journal.ports().await.expect("the ports");
    let page = list_shown_changes_inner(&ports, arguments(json!({})))
        .await
        .expect("the page");
    (page.days.into_iter())
        .flat_map(|day| day.changes)
        .map(json_of)
        .collect()
}

/// CPT-27.35 AC1: the example data with its forecast, its venue made not subject to VAT, exported
/// then imported into an empty station, holds every row of the forecast, its sales, its calendar,
/// its charges, its staff, its investments, its financing and its scenarios, and every entry of the
/// journal, under their identifiers, byte for byte as exported; the first year gives 54 613,90 € of
/// turnover and 18 203,87 € left, and the summary reads as it did.
#[tokio::test]
async fn cpt_27_35_ac1_the_forecast_and_its_entries_are_exported_and_imported_under_their_identifiers()
 {
    let exported = ForecastStation::loaded(WITHOUT_VAT).await;
    let summary = async |station: &ForecastStation| {
        forecast_ports!(
            station.purchasing,
            station.recipes,
            station.venue,
            station.forecast,
            |ports| as_json(read_forecast_summary_inner(&ports, None).await)
        )
        .expect("the summary read")
    };
    let before = summary(&exported).await;
    let tables = tables_of_the_forecast(&exported.database).await;
    assert_eq!(tables.len(), 16, "{tables:?}");

    let imported = exported_and_imported(&exported).await;

    for table in tables.iter().map(String::as_str).chain(["change_entry"]) {
        assert_eq!(
            rows_of(&imported.database, table).await,
            rows_of(&exported.database, table).await,
            "{table}"
        );
    }
    for table in [
        "forecast",
        "forecast_month",
        "forecast_sale",
        "forecast_charge",
        "forecast_staff_member",
        "forecast_investment",
        "forecast_financing",
        "forecast_scenario",
        "forecast_scenario_change",
    ] {
        assert!(
            !rows_of(&imported.database, table).await.is_empty(),
            "{table} holds the set's"
        );
    }
    let unit = imported.forecast.ports().await.unit;
    let forecast = unit.find_forecast().await.expect("read").expect("started");
    assert_eq!(Uuid::from(forecast.id()), forecast_id::FORECAST);
    let first = &imported.result().await.years[0];
    assert_eq!(
        [
            rounded(first.turnover.euros(), 2),
            rounded(first.left().euros(), 2)
        ],
        [Ratio::of(5_461_390, 100), Ratio::of(1_820_387, 100)]
    );
    assert_eq!(summary(&imported).await, before);
}

/// CPT-27.35 AC2: the rent's dated change removed, then its removal undone from Activité, before
/// the export; once imported into an empty station, Activité shows the removal and its undo as it
/// did, each change as it was said.
#[tokio::test]
async fn cpt_27_35_ac2_a_write_of_the_forecast_undone_before_the_export_is_shown_with_its_undo_once_imported()
 {
    let exported = ForecastStation::loaded(WITHOUT_VAT).await;
    let journal = journal_of(&exported);
    forecast_ports!(
        exported.purchasing,
        exported.recipes,
        exported.venue,
        exported.forecast,
        |ports| remove_charge_change_inner(
            &ports,
            forecast_id::charge(1),
            forecast_id::charge_change(1)
        )
        .await
        .expect("the change removed")
    );
    let removal = activite(&journal).await.remove(0);
    let write: Uuid = (removal["write"].as_str())
        .expect("the write")
        .parse()
        .expect("a UUID");
    let journal_ports = journal.ports().await.expect("the ports");
    forecast_ports!(
        exported.purchasing,
        exported.recipes,
        exported.venue,
        exported.forecast,
        |ports| undo_write_inner(&journal_ports, ports.unit, ports.actor, write)
            .await
            .expect("the removal undone")
    );
    let before = activite(&journal).await;

    let imported = exported_and_imported(&exported).await;

    let after = activite(&journal_of(&imported)).await;
    assert_eq!(after, before);
    let said = |change: &Value| {
        (
            change["said"].clone(),
            change["action"].clone(),
            change["namesShown"]["name"].clone(),
            change["undoes"].clone(),
        )
    };
    assert_eq!(
        after.iter().take(2).map(said).collect::<Vec<_>>(),
        [
            (
                json_of(JournalSaid::ForecastCharge),
                json_of(JournalAction::Changed),
                json!("Loyer"),
                json!(write.to_string()),
            ),
            (
                json_of(JournalSaid::ForecastCharge),
                json_of(JournalAction::Changed),
                json!("Loyer"),
                Value::Null,
            ),
        ]
    );
}

/// CPT-27.35 AC4: a scenario of five changes (every sale, the markets of a sale, the rent, the
/// coffee machine and the pay aimed for) exported then imported into an empty station reads as it
/// did, its changes and its comparison with the base, and the summary of the scenario too.
#[tokio::test]
async fn cpt_27_35_ac4_a_scenario_of_five_changes_compares_with_the_base_as_it_did_once_imported() {
    let exported = ForecastStation::loaded(WITHOUT_VAT).await;
    let changes = [
        json!({ "of": "every_sale", "percentage": "90" }),
        json!({
            "of": "sale",
            "saleId": forecast_id::sale(2),
            "value": { "of": "markets", "months": vec!["2"; 12] },
        }),
        json!({ "of": "charge", "id": forecast_id::charge(1), "amount": "500" }),
        json!({ "of": "investment", "id": forecast_id::investment(3), "amount": "3000" }),
        json!({ "of": "net_pay_aimed_for", "amount": "1600" }),
    ];
    let scenario = forecast_ports!(
        exported.purchasing,
        exported.recipes,
        exported.venue,
        exported.forecast,
        |ports| {
            let created = create_scenario_inner(&ports, "Cinq changements exemple".to_string())
                .await
                .expect("the scenario created");
            let id: Uuid = created.id.parse().expect("a UUID");
            for change in &changes {
                add_scenario_change_inner(&ports, id, given(change.clone()))
                    .await
                    .unwrap_or_else(|e| panic!("{change} added: {e:?}"));
            }
            id
        }
    );
    let read = async |station: &ForecastStation| {
        forecast_ports!(
            station.purchasing,
            station.recipes,
            station.venue,
            station.forecast,
            |ports| (
                as_json(read_scenario_inner(&ports, scenario).await).expect("the scenario read"),
                as_json(read_forecast_summary_inner(&ports, Some(scenario)).await)
                    .expect("its summary read"),
            )
        )
    };
    let before = read(&exported).await;

    let imported = exported_and_imported(&exported).await;

    let after = read(&imported).await;
    assert_eq!(after, before);
    let (scenario_read, _) = &after;
    assert_eq!(
        scenario_read["changes"]["rows"].as_array().map(Vec::len),
        Some(5),
        "{scenario_read}"
    );
    assert!(
        (scenario_read["comparison"]["rows"].as_array())
            .expect("its comparison")
            .iter()
            .any(|row| row["cells"][2]["text"] != json!("aucun")),
        "the scenario changes the figures: {scenario_read}"
    );
}

/// The tables of the facts of an article for its label (CPT-26.16): its allergens and its traces,
/// the cereals and the nuts of its allergens, and its values per 100 g.
const TABLES_OF_THE_FACTS: [&str; 3] = [
    "article_allergen",
    "article_allergen_kind",
    "article_values",
];

/// The tab Étiquette of the recipe, read as the application reads it, as JSON.
async fn label_of(station: &ForecastStation, recipe: Uuid) -> Value {
    use comptoir_labelling::LabellingPorts;
    use comptoir_lib::commands::read_recipe_label_inner;
    use comptoir_lib::labelling::LabellingOnSqlite;
    let purchasing = station.purchasing.ports().await;
    let on = LabellingOnSqlite::on(purchasing.unit, &station.database, purchasing.station_time);
    let (compositions, articles) = (on.compositions(), on.facts());
    let ports = LabellingPorts {
        compositions: &compositions,
        articles: &articles,
    };
    json_of(
        read_recipe_label_inner(ports, purchasing.unit, purchasing.station_time, recipe)
            .await
            .expect("the label read"),
    )
}

/// How many rows of a table hold a value in the column.
async fn holding(database: &Database, table: &str, column: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT count(*) FROM \"{table}\" WHERE \"{column}\" IS NOT NULL"
    )))
    .fetch_one(database.pool())
    .await
    .expect("the rows counted")
}

/// CPT-26.14 AC4: the example data exported then imported into an empty station holds the
/// allergens of its articles with their cereals and nuts, their traces, their values, their names
/// on the label and the weights of its recipes after baking, under their identifiers, byte for
/// byte as exported; and the tartelette's label reads as it did.
#[tokio::test]
async fn cpt_26_14_ac4_the_allergens_the_values_and_the_weights_are_exported_and_imported_under_their_identifiers()
 {
    use comptoir_example_data::recipe_id;
    let exported = ForecastStation::loaded(LoadOptions::default()).await;
    let before = label_of(&exported, recipe_id::TARTELETTE).await;

    let imported = exported_and_imported(&exported).await;

    for table in TABLES_OF_THE_FACTS.iter().chain(&["article", "recipe"]) {
        let rows = rows_of(&imported.database, table).await;
        assert!(!rows.is_empty(), "{table} holds the set's");
        assert_eq!(rows, rows_of(&exported.database, table).await, "{table}");
    }
    let kinds: Vec<String> =
        sqlx::query_scalar("SELECT kind FROM article_allergen_kind ORDER BY kind")
            .fetch_all(imported.database.pool())
            .await
            .expect("the kinds");
    assert!(kinds.contains(&"wheat".to_string()), "{kinds:?}");
    let traces: i64 =
        sqlx::query_scalar("SELECT count(*) FROM article_allergen WHERE presence = 'trace'")
            .fetch_one(imported.database.pool())
            .await
            .expect("the traces");
    assert!(traces > 0, "the set holds traces");
    for (table, column) in [
        ("article", "label_name"),
        ("recipe", "piece_weight_after_baking_numerator"),
    ] {
        assert!(
            holding(&imported.database, table, column).await > 0,
            "{table}.{column}"
        );
    }
    let after = label_of(&imported, recipe_id::TARTELETTE).await;
    assert_eq!(after, before);
    assert_eq!(after["allergens"][0]["tag"]["shown"], "Gluten (blé)");
}

/// The day of the imports of these tests, at the station.
fn import_day() -> comptoir_kernel::CalendarDay {
    comptoir_kernel::CalendarDay::parse("2026-03-02").expect("a day")
}
