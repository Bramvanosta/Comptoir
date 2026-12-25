//! The journeys' shell (`comptoir_lib::journeys`, binary `comptoir-journeys`): the commands it
//! serves held to the Tauri commands, and its answers asked over the loopback, on SQLite, as the
//! journeys ask them. Behind the features `desktop`, whose commands it compares, and `journeys`:
//! `pnpm check:desktop` runs it.

#![cfg(all(feature = "desktop", feature = "journeys"))]

use std::net::{Ipv4Addr, SocketAddr};
use std::path::Path;
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, TimeDelta, Utc};
use comptoir_example_data::forecast_id;
use comptoir_kernel::{CalendarDay, Clock, StationTime, TimeZone};
use comptoir_lib::adapters::{SystemClock, UuidV7Generator, VenueTime};
use comptoir_lib::commands::{
    ShownOn, compare_offers_of_article_inner, read_last_price_change_of_article_inner,
    read_purchases_of_supplier_inner, read_supplier_report_inner,
};
use comptoir_lib::commands::{
    about_inner, add_purchase_price_inner, add_step_inner, change_offer_inner,
    check_fixed_charge_amount_inner, correct_purchase_price_inner, create_article_inner,
    create_recipe_inner, list_appliances_inner, list_component_proposals_inner,
    list_fixed_charges_inner, list_offers_of_article_inner, list_purchase_prices_of_offer_inner,
    list_shown_articles_inner, list_shown_offers_of_article_inner,
    list_shown_purchase_prices_of_offer_inner, list_shown_suppliers_inner, list_time_zones_inner,
    read_article_inner, read_article_on_its_page_inner, read_article_uses_inner,
    read_expanded_recipe_inner, read_kwh_price_inner, read_recipe_cost_on_its_page_inner,
    read_recipe_inner, read_recipe_on_its_page_inner, read_recipe_uses_inner, read_supplier_inner,
    read_unit_price_of_article_inner, read_venue_inner, read_work_settings_inner,
};
use comptoir_lib::commands::{
    add_aid_inner, add_investment_inner, add_loan_inner, change_aid_inner, change_investment_inner,
    change_loan_inner, delete_aid_inner, delete_investment_inner, delete_loan_inner,
    list_investments_inner, read_financing_inner, read_investment_inner, read_loan_inner,
};
use comptoir_lib::commands::{
    add_charge_change_inner, add_forecast_charge_inner, add_staff_member_inner,
    change_forecast_charge_inner, change_staff_member_inner, delete_forecast_charge_inner,
    delete_staff_member_inner, list_forecast_charges_inner, read_forecast_charge_inner,
    read_staff_member_inner, remove_charge_change_inner,
};
use comptoir_lib::commands::{
    change_calendar_month_inner, list_forecast_sales_inner, read_calendar_inner,
    read_forecast_inner, read_forecast_sale_inner, start_forecast_inner,
};
use comptoir_lib::commands::{
    change_invoice_inner, correct_invoice_line_inner, create_article_for_invoice_line_inner,
    discard_invoice_inner, leave_invoice_line_inner, link_invoice_line_inner, read_invoice_inner,
    read_invoice_line_change_inner, read_invoice_preview_inner, record_invoice_inner,
};
use comptoir_lib::commands::{
    delete_appliance_inner, delete_channel_inner, list_channels_inner, read_channel_inner,
};
use comptoir_lib::commands::{list_changes_inner, list_shown_changes_inner};
use comptoir_lib::commands::{
    list_invoices_inner, read_invoice_files_inner, retry_invoice_reading_inner,
};
use comptoir_lib::commands::{
    list_scenario_choices_inner, list_scenarios_inner, read_base_scenario_inner,
    read_scenario_inner, read_sensitivity_inner,
};
use comptoir_lib::commands::{
    read_forecast_cash_inner, read_forecast_summary_inner, read_forecast_three_years_inner,
    read_forecast_year_inner,
};
use comptoir_lib::commands::{read_spending_inner, read_spending_of_supplier_inner};
use comptoir_lib::contract::{CountedParts, JournalChange};
use comptoir_lib::journeys::{self, ARGUMENTS, SERVED, Shell, ShellTime, key_of};
use comptoir_lib::profitability::{CostsPorts, FullCostsPorts};
use comptoir_lib::startup::{self, OpenedData};
use comptoir_sqlite::Database;
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use uuid::Uuid;

/// The page of an example of a built interface.
const PAGE: &str = "<!doctype html><title>An example of a page</title>";

/// The calls of the bindings, as tauri-specta writes them from `specta_builder`: each command with
/// the keys of the object of its arguments (`__TAURI_INVOKE("change_article", { id, change }, …)`,
/// `undefined` for none).
fn calls_of_the_bindings() -> Vec<(String, Vec<String>)> {
    let folder = TempDir::new().expect("a temporary folder");
    let path = folder.path().join("bindings.ts");
    comptoir_lib::commands::export_bindings(&path).expect("the bindings are generated");
    let bindings = std::fs::read_to_string(&path).expect("the generated bindings");
    bindings
        .split("__TAURI_INVOKE(\"")
        .skip(1)
        .filter_map(|rest| {
            let (command, rest) = rest.split_once('"')?;
            let arguments = rest.trim_start_matches(", ");
            let keys = match arguments.strip_prefix('{') {
                Some(object) => object
                    .split('}')
                    .next()?
                    .split(',')
                    .map(|key| key.trim().to_string())
                    .collect(),
                None => Vec::new(),
            };
            Some((command.to_string(), keys))
        })
        .collect()
}

/// The commands of the bindings.
fn commands_of_the_bindings() -> Vec<String> {
    calls_of_the_bindings()
        .into_iter()
        .map(|(command, _)| command)
        .collect()
}

/// What `served` lacks of `commands`, and what it serves that no command is, one line each.
fn differences(served: &[&str], commands: &[String]) -> Vec<String> {
    let mut found: Vec<String> = commands
        .iter()
        .filter(|command| !served.contains(&command.as_str()))
        .map(|command| {
            format!("the command `{command}` is not served by src-tauri/src/journeys/dispatch.rs")
        })
        .collect();
    found.extend(
        served
            .iter()
            .filter(|route| !commands.iter().any(|command| command == *route))
            .map(|route| {
                format!("src-tauri/src/journeys/dispatch.rs serves `{route}`, which is no command")
            }),
    );
    let mut sorted = served.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    if sorted.len() != served.len() {
        found.push("src-tauri/src/journeys/dispatch.rs has two routes of one command".to_string());
    }
    found
}

#[test]
fn ac1_the_shell_serves_every_command_of_the_bindings_and_no_other() {
    let commands = commands_of_the_bindings();
    assert!(!commands.is_empty(), "the bindings name no command");

    let found = differences(SERVED, &commands);

    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn each_route_reads_the_arguments_the_bindings_send_under_their_keys() {
    let calls = calls_of_the_bindings();
    assert!(calls.iter().any(|(_, keys)| keys.len() == 2), "{calls:?}");

    let read: Vec<(String, Vec<String>)> = ARGUMENTS
        .iter()
        .map(|(command, arguments)| {
            let keys = arguments.iter().map(|argument| key_of(argument)).collect();
            ((*command).to_string(), keys)
        })
        .collect();

    assert_eq!(read, calls);
}

#[test]
fn an_argument_is_sent_under_its_name_in_camel_case_as_tauri_renames_it() {
    assert_eq!(
        ["id", "piece_weight", "a_long_example_name"].map(key_of),
        ["id", "pieceWeight", "aLongExampleName"]
    );
}

#[test]
fn ac1_a_command_the_shell_does_not_serve_fails_naming_it() {
    let commands = ["about".to_string(), "add_article".to_string()];

    assert_eq!(
        differences(&["about", "an_example"], &commands),
        [
            "the command `add_article` is not served by src-tauri/src/journeys/dispatch.rs",
            "src-tauri/src/journeys/dispatch.rs serves `an_example`, which is no command",
        ]
    );
    assert_eq!(
        differences(&["about", "about"], &commands[..1]),
        ["src-tauri/src/journeys/dispatch.rs has two routes of one command"]
    );
}

/// An answer of the shell: its status and its body.
struct Answer {
    status: u16,
    body: String,
}

impl Answer {
    fn json(&self) -> Value {
        serde_json::from_str(&self.body).unwrap_or_else(|e| panic!("{e}: {}", self.body))
    }
}

/// Asks the shell at `address` over the loopback, as a page it served does: its own address as the
/// `Host`, a body of JSON, the connection closed after the answer.
async fn ask(address: SocketAddr, method: &str, path: &str, body: &str) -> Answer {
    let host = address.to_string();
    let headers = [
        ("Host", host.as_str()),
        ("Content-Type", "application/json"),
    ];
    ask_with(address, method, path, &headers, body).await
}

/// Asks the shell at `address` over the loopback with these headers alone.
async fn ask_with(
    address: SocketAddr,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: &str,
) -> Answer {
    let mut stream = TcpStream::connect(address).await.expect("the shell");
    let headers: String = headers
        .iter()
        .map(|(name, value)| format!("{name}: {value}\r\n"))
        .collect();
    let request = format!(
        "{method} {path} HTTP/1.1\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream
        .write_all(request.as_bytes())
        .await
        .expect("the request");
    let mut read = String::new();
    stream.read_to_string(&mut read).await.expect("the answer");
    let (head, body) = read.split_once("\r\n\r\n").expect("an answer of HTTP");
    let status = head
        .split(' ')
        .nth(1)
        .and_then(|status| status.parse().ok())
        .expect("the status of the answer");
    Answer {
        status,
        body: body.to_string(),
    }
}

/// The shell on the database of `folder`, at the system's time, served in this process on a free
/// port of the loopback.
async fn shell_on(folder: &Path) -> (Arc<Shell>, SocketAddr) {
    let database = Database::open(folder).await.expect("the database");
    let station = database
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    let shell = Arc::new(
        Shell::new(database, station, None)
            .await
            .expect("the shell"),
    );
    let web = folder.join("web");
    std::fs::create_dir_all(&web).expect("the web folder");
    std::fs::write(web.join("index.html"), PAGE).expect("the page");
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .expect("a port of the loopback");
    let address = listener.local_addr().expect("its address");
    let router = journeys::router(Arc::clone(&shell), &web, address);
    tokio::spawn(async move { axum::serve(listener, router).await });
    (shell, address)
}

#[tokio::test]
async fn ac1_a_command_asked_over_the_loopback_answers_what_its_operation_answers() {
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_on(folder.path()).await;

    let answer = ask(address, "POST", "/invoke/about", "{}").await;

    let operation = about_inner(&shell.database).await.expect("the operation");
    assert_eq!(answer.status, 200);
    assert_eq!(
        answer.json(),
        serde_json::to_value(operation).expect("as JSON")
    );
}

#[tokio::test]
async fn ac2_a_refusal_asked_over_the_loopback_is_the_typed_error_of_the_command() {
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_on(folder.path()).await;
    // The station's table gone, `about` meets the refusal of the database.
    sqlx::query("DROP TABLE station")
        .execute(shell.database.pool())
        .await
        .expect("the table dropped");

    let answer = ask(address, "POST", "/invoke/about", "{}").await;

    let error = about_inner(&shell.database)
        .await
        .expect_err("the refusal of the operation");
    assert_eq!(answer.status, 422);
    assert_eq!(answer.json(), serde_json::to_value(error).expect("as JSON"));
}

/// Asks a command of the shell with these arguments, as `invoke` gives them.
async fn invoke(address: SocketAddr, command: &str, arguments: &Value) -> Answer {
    ask(
        address,
        "POST",
        &format!("/invoke/{command}"),
        &arguments.to_string(),
    )
    .await
}

/// What an operation answers, as JSON.
fn as_json<T: serde::Serialize, E: serde::Serialize>(answer: Result<T, E>) -> Value {
    match answer {
        Ok(value) => serde_json::to_value(value).expect("as JSON"),
        Err(error) => serde_json::to_value(error).expect("as JSON"),
    }
}

#[tokio::test]
async fn cpt_06_16_ac5_each_command_of_the_articles_and_the_suppliers_asked_over_the_loopback_answers_as_its_operation_does()
 {
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_on(folder.path()).await;
    let ports = shell.purchasing.ports().await;
    let flour = json!({ "name": "Farine exemple T55", "type": "ingredient", "unit": "gram" });
    let mill = json!({ "name": "Moulin exemple", "note": "Livre le mardi." });

    let article = invoke(address, "create_article", &json!({ "creation": flour })).await;
    let supplier = invoke(address, "create_supplier", &json!({ "creation": mill })).await;
    let article_id = article.json()["id"]
        .as_str()
        .expect("an identifier")
        .to_string();
    let supplier_id = supplier.json()["id"]
        .as_str()
        .expect("an identifier")
        .to_string();
    let uuid = |text: &str| text.parse::<uuid::Uuid>().expect("an identifier");
    let id_of = |id: &str| json!({ "id": id });

    let mut answers = vec![
        (
            "create_article",
            article,
            as_json(read_article_inner(&ports, uuid(&article_id)).await),
        ),
        (
            "create_supplier",
            supplier,
            as_json(read_supplier_inner(&ports, uuid(&supplier_id)).await),
        ),
        (
            "list_articles",
            invoke(
                address,
                "list_articles",
                &json!({ "filter": { "search": "farine", "type": "ingredient", "without": null } }),
            )
            .await,
            as_json(
                list_shown_articles_inner(
                    &ports,
                    serde_json::from_value(
                        json!({ "search": "farine", "type": "ingredient", "without": null }),
                    )
                    .expect("a filter"),
                )
                .await,
            ),
        ),
        (
            "read_article",
            invoke(address, "read_article", &id_of(&article_id)).await,
            as_json(read_article_on_its_page_inner(&ports, uuid(&article_id)).await),
        ),
        (
            "read_article_uses",
            invoke(address, "read_article_uses", &id_of(&article_id)).await,
            as_json(read_article_uses_inner(&ports, uuid(&article_id)).await),
        ),
        (
            "list_suppliers",
            invoke(address, "list_suppliers", &json!({})).await,
            as_json(list_shown_suppliers_inner(&ports).await),
        ),
        (
            "read_supplier",
            invoke(address, "read_supplier", &id_of(&supplier_id)).await,
            as_json(read_supplier_inner(&ports, uuid(&supplier_id)).await),
        ),
    ];
    let change = json!({ "id": article_id, "change": { "name": "Farine exemple T65" } });
    let changed_article = invoke(address, "change_article", &change).await;
    answers.push((
        "change_article",
        changed_article,
        as_json(read_article_on_its_page_inner(&ports, uuid(&article_id)).await),
    ));
    let change = json!({ "id": supplier_id, "change": { "note": null } });
    let changed_supplier = invoke(address, "change_supplier", &change).await;
    answers.push((
        "change_supplier",
        changed_supplier,
        as_json(read_supplier_inner(&ports, uuid(&supplier_id)).await),
    ));
    answers.push((
        "delete_article",
        invoke(address, "delete_article", &id_of(&article_id)).await,
        Value::Null,
    ));
    answers.push((
        "delete_supplier",
        invoke(address, "delete_supplier", &id_of(&supplier_id)).await,
        Value::Null,
    ));

    for (command, answer, operation) in &answers {
        assert_eq!(
            (answer.status, answer.json()),
            (200, operation.clone()),
            "{command}"
        );
    }
    assert_eq!(answers[7].2["name"], json!("Farine exemple T65"));
    assert_eq!(answers[8].2["note"], Value::Null);
    let gone = read_article_inner(&ports, uuid(&article_id)).await;
    assert_eq!(as_json(gone)["kind"], json!("unknown_article"));
    let gone = read_supplier_inner(&ports, uuid(&supplier_id)).await;
    assert_eq!(as_json(gone)["kind"], json!("unknown_supplier"));
    let actors: Vec<(String,)> =
        sqlx::query_as("SELECT DISTINCT actor_kind FROM change_entry WHERE object_id IN (?, ?)")
            .bind(&article_id)
            .bind(&supplier_id)
            .fetch_all(shell.database.pool())
            .await
            .expect("the entries");
    assert_eq!(actors, [("person".to_string(),)]);
}

#[tokio::test]
async fn cpt_06_16_ac5_a_refusal_that_carries_data_asked_over_the_loopback_has_the_kind_the_message_and_the_data_of_the_command()
 {
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_on(folder.path()).await;
    let flour = json!({ "name": "Farine exemple T55", "type": "ingredient", "unit": "gram" });
    let creation = json!({ "creation": flour });

    let created = invoke(address, "create_article", &creation).await;
    let refused = invoke(address, "create_article", &creation).await;

    let operation = create_article_inner(
        &shell.purchasing.ports().await,
        serde_json::from_value(flour).expect("the creation"),
    )
    .await;
    let refusal = as_json(operation);
    assert_eq!(created.status, 200);
    assert_eq!((refused.status, refused.json()), (422, refusal.clone()));
    assert_eq!(
        (&refusal["kind"], &refusal["data"]["article"]["id"]),
        (&json!("article_name_already_used"), &created.json()["id"])
    );
}

#[tokio::test]
async fn cpt_06_16_ac5_unreadable_arguments_asked_over_the_loopback_are_refused_as_bare_text_before_any_operation()
 {
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_on(folder.path()).await;

    for (what, command, arguments, why) in [
        (
            "a property the creation does not know",
            "create_article",
            json!({ "creation": {
                "name": "Farine exemple T55", "type": "ingredient", "unit": "gram", "colour": "white",
            } }),
            "invalid args `creation` for command `create_article`: unknown field `colour`",
        ),
        (
            "no creation",
            "create_supplier",
            json!({}),
            "command create_supplier missing required key creation",
        ),
        (
            "an identifier that is none",
            "read_article",
            json!({ "id": "farine" }),
            "invalid args `id` for command `read_article`: ",
        ),
        (
            "a change without its identifier",
            "change_supplier",
            json!({ "change": { "name": "Moulin exemple" } }),
            "command change_supplier missing required key id",
        ),
    ] {
        let answer = invoke(address, command, &arguments).await;

        assert_eq!(answer.status, 400, "{what}: {}", answer.body);
        assert!(answer.body.starts_with(why), "{what}: {}", answer.body);
        assert!(
            serde_json::from_str::<Value>(&answer.body).is_err(),
            "{what}: {}",
            answer.body
        );
    }
    let kept: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM change_entry")
        .fetch_one(shell.database.pool())
        .await
        .expect("the entries");
    assert_eq!(kept, (0,));
}

#[tokio::test]
async fn cpt_06_17_ac4_each_command_of_the_offers_the_prices_and_the_unit_price_asked_over_the_loopback_answers_as_its_operation_does()
 {
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_on(folder.path()).await;
    let ports = shell.purchasing.ports().await;
    let journal = shell.journal.ports().await.expect("the journal");
    let uuid = |value: &Value| {
        value
            .as_str()
            .and_then(|text| text.parse::<uuid::Uuid>().ok())
            .expect("an identifier")
    };
    let flour = json!({ "name": "Farine exemple T55", "type": "ingredient", "unit": "gram" });
    let article = invoke(address, "create_article", &json!({ "creation": flour })).await;
    let article = article.json()["id"].clone();
    let mut suppliers = Vec::new();
    for name in ["Grossiste exemple", "Moulin exemple"] {
        let created = invoke(
            address,
            "create_supplier",
            &json!({ "creation": { "name": name } }),
        )
        .await;
        suppliers.push(created.json()["id"].clone());
    }
    let kilogram = json!({ "value": "1", "unit": "kilogram" });
    let of = |supplier: &Value| json!({ "supplierId": supplier, "packSize": kilogram });
    let first = invoke(
        address,
        "add_offer",
        &json!({ "articleId": article, "addition": of(&suppliers[0]) }),
    )
    .await;
    let second = invoke(
        address,
        "add_offer",
        &json!({ "articleId": article, "addition": of(&suppliers[1]) }),
    )
    .await;
    let (first_id, second_id) = (first.json()["id"].clone(), second.json()["id"].clone());
    // A change that changes nothing writes nothing and answers the offer as it is.
    let unchanged = |offer: Value| {
        let ports = &ports;
        async move {
            as_json(
                change_offer_inner(
                    ports,
                    uuid(&offer),
                    serde_json::from_value(json!({})).expect("a change"),
                )
                .await,
            )
        }
    };
    let (first_read, second_read) = (
        unchanged(first_id.clone()).await,
        unchanged(second_id.clone()).await,
    );
    let addition = json!({ "date": "2025-11-12", "amount": "89" });
    let price = invoke(
        address,
        "add_purchase_price",
        &json!({ "offerId": second_id, "addition": addition }),
    )
    .await;
    let price_id = price.json()["id"].clone();
    let prices = as_json(list_purchase_prices_of_offer_inner(&ports, uuid(&second_id)).await);

    let mut answers = vec![
        ("add_offer", first, first_read),
        ("add_offer", second, second_read),
        ("add_purchase_price", price, prices["prices"][0].clone()),
        (
            "list_offers_of_article",
            invoke(
                address,
                "list_offers_of_article",
                &json!({ "articleId": article }),
            )
            .await,
            as_json(list_shown_offers_of_article_inner(&ports, uuid(&article)).await),
        ),
        (
            "list_purchase_prices_of_offer",
            invoke(
                address,
                "list_purchase_prices_of_offer",
                &json!({ "offerId": second_id }),
            )
            .await,
            as_json(
                list_shown_purchase_prices_of_offer_inner(&ports, &journal, uuid(&second_id)).await,
            ),
        ),
    ];
    let choice = json!({ "articleId": article, "choice": { "offerId": second_id } });
    let chosen = invoke(address, "choose_preferred_offer", &choice).await;
    answers.push((
        "choose_preferred_offer",
        chosen,
        as_json(list_offers_of_article_inner(&ports, uuid(&article)).await),
    ));
    answers.push((
        "read_unit_price_of_article",
        invoke(
            address,
            "read_unit_price_of_article",
            &json!({ "articleId": article }),
        )
        .await,
        as_json(read_unit_price_of_article_inner(&ports, uuid(&article)).await),
    ));
    let change = json!({ "id": first_id, "change": { "packName": "plaque" } });
    let changed = invoke(address, "change_offer", &change).await;
    answers.push(("change_offer", changed, unchanged(first_id.clone()).await));
    let eighty_four_fifty = json!({ "amount": "84,50" });
    let correction = json!({ "id": price_id, "correction": eighty_four_fifty });
    let corrected = invoke(address, "correct_purchase_price", &correction).await;
    // The same amount again writes nothing and answers the price as it is.
    let again = correct_purchase_price_inner(
        &ports,
        uuid(&price_id),
        serde_json::from_value(eighty_four_fifty).expect("a correction"),
    )
    .await;
    answers.push(("correct_purchase_price", corrected, as_json(again)));
    answers.push((
        "remove_purchase_price",
        invoke(address, "remove_purchase_price", &json!({ "id": price_id })).await,
        Value::Null,
    ));
    answers.push((
        "delete_offer",
        invoke(address, "delete_offer", &json!({ "id": first_id })).await,
        Value::Null,
    ));

    for (command, answer, operation) in &answers {
        assert_eq!(
            (answer.status, answer.json()),
            (200, operation.clone()),
            "{command}"
        );
    }
    assert_eq!(answers[5].2["offers"][0]["id"], second_id);
    assert_eq!(answers[7].2["packName"], json!("plaque"));
    assert_eq!(answers[8].2["amount"]["denominator"], json!("2"));
    let gone = as_json(list_purchase_prices_of_offer_inner(&ports, uuid(&first_id)).await);
    assert_eq!(gone["kind"], json!("unknown_offer"));
    let gone = as_json(list_purchase_prices_of_offer_inner(&ports, uuid(&second_id)).await);
    assert_eq!(gone["prices"], json!([]));
    let writes: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT actor_kind, object_kind, action FROM change_entry \
         WHERE object_kind IN ('offer', 'purchase-price') ORDER BY recording_number",
    )
    .fetch_all(shell.database.pool())
    .await
    .expect("the entries");
    let by_the_person =
        |kind: &str, action: &str| ("person".to_string(), kind.to_string(), action.to_string());
    assert_eq!(
        writes,
        [
            by_the_person("offer", "created"),
            by_the_person("offer", "created"),
            by_the_person("purchase-price", "created"),
            by_the_person("offer", "changed"),
            by_the_person("offer", "changed"),
            by_the_person("offer", "changed"),
            by_the_person("purchase-price", "changed"),
            by_the_person("purchase-price", "deleted"),
            by_the_person("offer", "deleted"),
        ]
    );
}

#[tokio::test]
async fn cpt_06_17_ac4_a_second_price_for_a_date_asked_over_the_loopback_has_the_kind_the_message_and_the_date_of_the_command()
 {
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_on(folder.path()).await;
    let flour = json!({ "name": "Farine exemple T55", "type": "ingredient", "unit": "gram" });
    let article = invoke(address, "create_article", &json!({ "creation": flour })).await;
    let mill = json!({ "creation": { "name": "Moulin exemple" } });
    let supplier = invoke(address, "create_supplier", &mill).await;
    let addition = json!({
        "supplierId": supplier.json()["id"],
        "packSize": { "value": "1", "unit": "kilogram" },
    });
    let offer = invoke(
        address,
        "add_offer",
        &json!({ "articleId": article.json()["id"], "addition": addition }),
    )
    .await;
    let offer_id = offer.json()["id"].clone();
    let price = json!({ "date": "2025-11-12", "amount": "89" });
    let arguments = json!({ "offerId": offer_id, "addition": price });

    let added = invoke(address, "add_purchase_price", &arguments).await;
    let refused = invoke(address, "add_purchase_price", &arguments).await;

    let operation = add_purchase_price_inner(
        &shell.purchasing.ports().await,
        serde_json::from_value(offer_id).expect("an identifier"),
        serde_json::from_value(price).expect("the addition"),
    )
    .await;
    let refusal = as_json(operation);
    assert_eq!(added.status, 200, "{}", added.body);
    assert_eq!((refused.status, refused.json()), (422, refusal.clone()));
    assert_eq!(
        (&refusal["kind"], &refusal["data"]),
        (
            &json!("date_already_priced"),
            &json!({ "date": "2025-11-12", "day": "12 nov. 2025" })
        )
    );
}

#[tokio::test]
async fn cpt_06_17_ac4_arguments_of_the_offers_the_types_refuse_asked_over_the_loopback_are_refused_as_bare_text_before_any_operation()
 {
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_on(folder.path()).await;
    let article = "00000000-0000-4000-8000-0000000000c1";
    let addition = json!({
        "supplierId": "00000000-0000-4000-8000-0000000000c2",
        "packSize": { "value": "1", "unit": "kilogram" },
    });

    for (what, command, arguments, why) in [
        (
            "the article under its name in Rust, not as the bindings send it",
            "add_offer",
            json!({ "article_id": article, "addition": addition }),
            "command add_offer missing required key articleId",
        ),
        (
            "its preference, which the article decides",
            "add_offer",
            json!({ "articleId": article, "addition": { "isPreferred": true } }),
            "invalid args `addition` for command `add_offer`: unknown field `isPreferred`",
        ),
        (
            "an offer chosen that is no identifier",
            "choose_preferred_offer",
            json!({ "articleId": article, "choice": { "offerId": "plaque" } }),
            "invalid args `choice` for command `choose_preferred_offer`: ",
        ),
        (
            "the date of a correction, which does not change",
            "correct_purchase_price",
            json!({ "id": article, "correction": { "date": "2025-11-12", "amount": "1" } }),
            "invalid args `correction` for command `correct_purchase_price`: unknown field `date`",
        ),
    ] {
        let answer = invoke(address, command, &arguments).await;

        assert_eq!(answer.status, 400, "{what}: {}", answer.body);
        assert!(answer.body.starts_with(why), "{what}: {}", answer.body);
    }
    let kept: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM change_entry")
        .fetch_one(shell.database.pool())
        .await
        .expect("the entries");
    assert_eq!(kept, (0,));
}

#[tokio::test]
async fn a_command_the_shell_does_not_have_answers_a_bare_text_as_tauri_does() {
    let folder = TempDir::new().expect("a temporary folder");
    let (_shell, address) = shell_on(folder.path()).await;

    let answer = ask(address, "POST", "/invoke/an_example", "{}").await;

    assert_eq!(answer.status, 404);
    assert_eq!(answer.body, "command an_example not found");
}

#[tokio::test]
async fn every_other_path_answers_the_page_of_the_built_interface() {
    let folder = TempDir::new().expect("a temporary folder");
    let (_shell, address) = shell_on(folder.path()).await;

    for path in ["/", "/index.html", "/an-example-of-a-screen"] {
        let answer = ask(address, "GET", path, "").await;
        assert_eq!((answer.status, answer.body.as_str()), (200, PAGE), "{path}");
    }
}

#[tokio::test]
async fn a_request_that_does_not_name_the_shells_own_address_is_refused() {
    let folder = TempDir::new().expect("a temporary folder");
    let (_shell, address) = shell_on(folder.path()).await;
    let own = address.to_string();
    let by_its_name = format!("localhost:{}", address.port());
    let json = ("Content-Type", "application/json");

    for (what, headers, status) in [
        ("its own address", vec![("Host", own.as_str()), json], 200),
        ("its name", vec![("Host", by_its_name.as_str()), json], 200),
        (
            "its own origin",
            vec![
                ("Host", own.as_str()),
                ("Origin", &format!("http://{own}")),
                json,
            ],
            200,
        ),
        ("another host", vec![("Host", "an-example.test"), json], 403),
        ("no host", vec![json], 403),
        (
            "another origin",
            vec![
                ("Host", own.as_str()),
                ("Origin", "http://an-example.test"),
                json,
            ],
            403,
        ),
        (
            "a text, as a form of another site posts it",
            vec![("Host", own.as_str()), ("Content-Type", "text/plain")],
            415,
        ),
        ("no type", vec![("Host", own.as_str())], 415),
    ] {
        let answer = ask_with(address, "POST", "/invoke/about", &headers, "{}").await;
        assert_eq!(answer.status, status, "{what}: {}", answer.body);
    }
    let page = ask_with(address, "GET", "/", &[("Host", "an-example.test")], "").await;
    assert_eq!(page.status, 403, "the page for another host");
}

fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// A clock that reads one instant, moved by `set`.
#[derive(Clone)]
struct At(Arc<std::sync::Mutex<DateTime<Utc>>>);

impl At {
    fn new(instant: &str) -> Self {
        let instant = DateTime::parse_from_rfc3339(instant)
            .expect("an instant")
            .to_utc();
        Self(Arc::new(std::sync::Mutex::new(instant)))
    }

    fn advance(&self, by: TimeDelta) {
        *self.0.lock().expect("the clock") += by;
    }
}

impl Clock for At {
    fn now(&self) -> DateTime<Utc> {
        *self.0.lock().expect("the clock")
    }
}

/// A venue far from the zone of any machine that runs the tests: Kiritimati, UTC+14.
const FAR_ZONE: &str = "Pacific/Kiritimati";

/// The data of `folder` opened as the application opens them, the system in `system_zone`: their
/// venue made there.
async fn data_opened_in(folder: &Path, system_zone: &str) -> OpenedData {
    let zone = TimeZone::parse(system_zone).expect("an example zone");
    startup::opened_with_its_station(folder, &zone, None)
        .await
        .expect("the data open")
}

#[tokio::test]
async fn ac3_started_with_a_day_the_clock_and_today_at_the_station_both_answer_that_day_from_noon_at_the_venue()
 {
    let folder = TempDir::new().expect("a temporary folder");
    let OpenedData { database, .. } = data_opened_in(folder.path(), FAR_ZONE).await;
    // An example of a day, months away from the instant of the machine's clock.
    let given = day("2027-03-28");
    let clock = At::new("2026-12-02T23:30:00Z");

    let time = ShellTime::starting(Some(given), clock.clone(), &database)
        .await
        .expect("the time of the shell");

    let start = time.clock.now();
    // CPT-12.5 AC4: noon at the venue, in its zone, UTC+14, not the system's.
    assert_eq!(
        start,
        DateTime::parse_from_rfc3339("2027-03-27T22:00:00Z")
            .expect("an instant")
            .to_utc()
    );
    assert_eq!(time.station_time.at_the_station(start).day, given);
    assert_eq!(time.station_time.today(), given);
    // The clock runs on, still on that day an hour later.
    clock.advance(TimeDelta::hours(1));
    assert_eq!(time.clock.now() - start, TimeDelta::hours(1));
    assert_eq!(
        time.station_time.at_the_station(time.clock.now()).day,
        given
    );
    assert_eq!(time.station_time.today(), given);
}

#[tokio::test]
async fn ac3_the_shell_started_with_a_day_answers_it_and_without_one_the_systems() {
    let folder = TempDir::new().expect("a temporary folder");
    let given = day("2027-03-28");

    let database = Database::open(folder.path()).await.expect("the database");
    let station = database
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    let with_a_day = Shell::new(database, station, Some(given))
        .await
        .expect("the shell");
    assert_eq!(
        with_a_day
            .station_time
            .at_the_station(with_a_day.clock.now())
            .day,
        given
    );
    assert_eq!(with_a_day.station_time.today(), given);

    let without = Shell::new(with_a_day.database, station, None)
        .await
        .expect("the shell");
    let system = VenueTime::of(&without.database, Arc::new(SystemClock)).await;
    let before = Utc::now();
    let (now, today) = (without.clock.now(), without.station_time.today());
    let after = Utc::now();
    assert!(before <= now && now <= after, "{now} is not the system's");
    assert!(
        [
            system.at_the_station(before).day,
            system.at_the_station(after).day
        ]
        .contains(&today),
        "{today:?} is not the system's"
    );
}

/// The binary started on a data folder of `folder` with `--day`, serving the page of an example:
/// the process and the address it writes.
async fn binary_with_a_day(folder: &Path, day: &str) -> (tokio::process::Child, SocketAddr) {
    binary_with_a_day_in(folder, day, None).await
}

/// `binary_with_a_day`, the system in the time zone `system_zone` names when it names one.
async fn binary_with_a_day_in(
    folder: &Path,
    day: &str,
    system_zone: Option<&str>,
) -> (tokio::process::Child, SocketAddr) {
    let web = folder.join("web");
    std::fs::create_dir_all(&web).expect("the web folder");
    std::fs::write(web.join("index.html"), PAGE).expect("the page");
    let mut shell = tokio::process::Command::new(env!("CARGO_BIN_EXE_comptoir-journeys"))
        .arg("--data")
        .arg(folder.join("data"))
        .arg("--web")
        .arg(&web)
        .args(["--day", day])
        .envs(system_zone.map(|zone| ("TZ", zone)))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .expect("the binary");
    let mut output = BufReader::new(shell.stdout.take().expect("its output"));
    let mut line = String::new();
    tokio::time::timeout(Duration::from_secs(10), output.read_line(&mut line))
        .await
        .expect("the binary writes its address")
        .expect("its address");
    // The rest of its output read as it comes, so that nothing it writes later meets a closed pipe.
    tokio::spawn(async move { tokio::io::copy(&mut output, &mut tokio::io::sink()).await });
    let address: SocketAddr = line
        .trim()
        .strip_prefix("http://")
        .and_then(|address| address.parse().ok())
        .unwrap_or_else(|| panic!("no address: {line}"));
    (shell, address)
}

#[tokio::test]
async fn the_binary_serves_on_the_loopback_and_stops_when_its_input_closes() {
    let folder = TempDir::new().expect("a temporary folder");
    let (mut shell, address) = binary_with_a_day(folder.path(), "2027-03-28").await;

    let answer = ask(address, "POST", "/invoke/about", "").await;

    assert!(address.ip().is_loopback(), "{address}");
    assert_eq!(answer.status, 200, "{}", answer.body);
    assert!(
        folder
            .path()
            .join("data")
            .join(comptoir_sqlite::DATABASE_FILE)
            .is_file()
    );
    drop(shell.stdin.take());
    let status = tokio::time::timeout(Duration::from_secs(10), shell.wait())
        .await
        .expect("the binary stops once its input is closed")
        .expect("its status");
    assert!(status.success(), "{status}");
}

#[tokio::test]
async fn cpt_12_5_ac4_the_binary_started_with_a_day_writes_at_noon_at_the_venue() {
    let folder = TempDir::new().expect("a temporary folder");
    let data = folder.path().join("data");
    std::fs::create_dir_all(&data).expect("the data folder");
    data_opened_in(&data, FAR_ZONE).await.database.close().await;
    let (_shell, address) = binary_with_a_day(folder.path(), "2027-03-28").await;

    let mill = json!({ "name": "Moulin exemple" });
    let created = invoke(address, "create_supplier", &json!({ "creation": mill })).await;
    assert_eq!(created.status, 200, "{}", created.body);

    let database = Database::open(&data).await.expect("the database");
    let written: String =
        sqlx::query_scalar("SELECT happened_at FROM change_entry WHERE object_kind = 'supplier'")
            .fetch_one(database.pool())
            .await
            .expect("the entry of the supplier");
    database.close().await;
    let written = DateTime::parse_from_rfc3339(&written)
        .expect("an instant")
        .to_utc();
    // Noon on 28 March 2027 in Kiritimati, UTC+14, and the seconds the shell ran since.
    let noon = DateTime::parse_from_rfc3339("2027-03-27T22:00:00Z")
        .expect("an instant")
        .to_utc();
    assert!(
        noon <= written && written < noon + TimeDelta::minutes(5),
        "{written} is not noon at the venue"
    );
}

#[tokio::test]
async fn the_binary_started_with_a_day_makes_the_venue_at_noon_at_the_venue_on_its_own_clock() {
    let folder = TempDir::new().expect("a temporary folder");
    let data = folder.path().join("data");
    // A data folder without a venue: the shell makes it (G-16.14-2).
    let (_shell, address) = binary_with_a_day_in(folder.path(), "2027-03-28", Some(FAR_ZONE)).await;
    let venue = invoke(address, "read_venue", &json!({})).await;
    assert_eq!(venue.status, 200, "{}", venue.body);
    assert_eq!(venue.json()["timeZone"], FAR_ZONE, "{}", venue.body);

    let database = Database::open(&data).await.expect("the database");
    let made: String =
        sqlx::query_scalar("SELECT happened_at FROM change_entry WHERE object_kind = 'venue'")
            .fetch_one(database.pool())
            .await
            .expect("the entry of the venue");
    database.close().await;
    let made = DateTime::parse_from_rfc3339(&made)
        .expect("an instant")
        .to_utc();
    // Noon on 28 March 2027 in Kiritimati, UTC+14, the shell's clock, not the system's.
    let noon = DateTime::parse_from_rfc3339("2027-03-27T22:00:00Z")
        .expect("an instant")
        .to_utc();
    assert!(
        noon <= made && made < noon + TimeDelta::minutes(5),
        "{made} is not noon at the venue"
    );
}

/// G-16.14-2, decision of 2026-12-18: the example data loaded as the journeys load it, the binary
/// started on the set's today reads the venue named as the set names it.
#[tokio::test]
async fn the_binary_on_the_example_data_reads_the_venue_named_as_the_set_names_it() {
    let folder = TempDir::new().expect("a temporary folder");
    let set = comptoir_example_data::example_data();
    comptoir_lib::example_data::load_example_data_into(
        &folder.path().join("data"),
        Path::new("/nowhere"),
        &set,
        comptoir_lib::example_data::LoadOptions::default(),
    )
    .await
    .expect("the set loaded");
    let (_shell, address) = binary_with_a_day(folder.path(), "2026-11-30").await;

    let venue = invoke(address, "read_venue", &json!({})).await;

    assert_eq!(venue.status, 200, "{}", venue.body);
    assert_eq!(venue.json()["name"], "Pâtisserie exemple", "{}", venue.body);
    assert_eq!(venue.json()["name"], set.venue.name, "{}", venue.body);
}

#[tokio::test]
async fn cpt_06_17_ac4_the_binary_started_with_a_day_answers_that_day_as_today_of_the_prices_of_an_offer()
 {
    let folder = TempDir::new().expect("a temporary folder");
    // An example of a day, months away from the day of the machine.
    let (_shell, address) = binary_with_a_day(folder.path(), "2027-03-28").await;
    let id_in = |answer: Answer| {
        assert_eq!(answer.status, 200, "{}", answer.body);
        answer.json()["id"].clone()
    };
    let flour = json!({ "name": "Farine exemple T55", "type": "ingredient", "unit": "gram" });
    let article = id_in(invoke(address, "create_article", &json!({ "creation": flour })).await);
    let mill = json!({ "name": "Moulin exemple" });
    let supplier = id_in(invoke(address, "create_supplier", &json!({ "creation": mill })).await);
    let addition = json!({
        "supplierId": supplier,
        "packSize": { "value": "1", "unit": "kilogram" },
    });
    let offer = id_in(
        invoke(
            address,
            "add_offer",
            &json!({ "articleId": article, "addition": addition }),
        )
        .await,
    );

    let prices = invoke(
        address,
        "list_purchase_prices_of_offer",
        &json!({ "offerId": offer }),
    )
    .await;

    assert_eq!(
        (prices.status, prices.json()),
        (
            200,
            json!({
                "prices": [],
                "countShown": "0",
                "per": null,
                "today": "2027-03-28",
                "todayShown": "28 mars 2027",
                "drawnToday": 20905,
                "marks": [],
            })
        )
    );
}

#[tokio::test]
async fn cpt_07_21_ac4_each_command_of_the_recipes_and_the_components_asked_over_the_loopback_answers_as_its_operation_does_by_the_person_at_the_station()
 {
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_on(folder.path()).await;
    let ports = shell.recipes.ports();
    let uuid = |value: &Value| {
        value
            .as_str()
            .and_then(|text| text.parse::<uuid::Uuid>().ok())
            .expect("an identifier")
    };
    let typed = |value: &str, unit: &str| json!({ "value": value, "unit": unit });
    let flour = json!({ "name": "Farine exemple T55", "type": "ingredient", "unit": "gram" });
    let flour = invoke(address, "create_article", &json!({ "creation": flour })).await;
    let flour = flour.json()["id"].clone();
    let tart =
        json!({ "name": "Tarte exemple", "yield": typed("8", "piece"), "yieldNoun": "parts" });
    let created = invoke(address, "create_recipe", &json!({ "creation": tart })).await;
    let tart = created.json()["id"].clone();
    let pastry = json!({ "name": "Pâte exemple", "yield": typed("1", "kilogram") });
    let pastry = invoke(address, "create_recipe", &json!({ "creation": pastry })).await;
    let pastry = pastry.json()["id"].clone();
    let of_flour = json!({ "articleId": flour, "quantity": typed("250", "gram") });
    let added = invoke(
        address,
        "add_component",
        &json!({ "recipeId": tart, "addition": of_flour }),
    )
    .await;
    let component = added.json()["id"].clone();
    let of_pastry = json!({ "recipeId": pastry, "quantity": typed("300", "gram") });
    let nested = invoke(
        address,
        "add_component",
        &json!({ "recipeId": tart, "addition": of_pastry }),
    )
    .await;
    let change =
        json!({ "recipeId": tart, "id": component, "change": { "note": "pour les moules" } });
    let changed = invoke(address, "change_component", &change).await;
    let nudge = |way: &str| json!({ "recipeId": tart, "id": component, "nudge": way });
    let nudged_up = invoke(address, "nudge_component_quantity", &nudge("up")).await;
    let nudged_down = invoke(address, "nudge_component_quantity", &nudge("down")).await;
    let renamed = invoke(
        address,
        "change_recipe",
        &json!({ "id": tart, "change": { "name": "Tarte fine exemple" } }),
    )
    .await;
    // The page's answers are the operations' on its page; the tools keep the routes' JSON.
    let read = as_json(read_recipe_on_its_page_inner(&ports, uuid(&tart)).await);
    // The component as it was added, before its note, and one nudge of 10 g up after it.
    let mut as_added = read["components"][0].clone();
    as_added["note"] = Value::Null;
    let mut a_nudge_up = read["components"][0].clone();
    a_nudge_up["quantity"]["value"] = json!("260");

    let mut answers = vec![
        ("create_recipe", created, None),
        ("add_component", added, Some(as_added)),
        ("add_component", nested, Some(read["components"][1].clone())),
        (
            "change_component",
            changed,
            Some(read["components"][0].clone()),
        ),
        ("nudge_component_quantity", nudged_up, Some(a_nudge_up)),
        (
            "nudge_component_quantity",
            nudged_down,
            Some(read["components"][0].clone()),
        ),
        ("change_recipe", renamed, Some(read.clone())),
        (
            "read_recipe",
            invoke(address, "read_recipe", &json!({ "id": tart })).await,
            Some(read.clone()),
        ),
        (
            "list_recipes",
            invoke(
                address,
                "list_recipes",
                &json!({
                    "filter": { "search": "tarte", "toLookAt": false, "categoryId": null },
                    "channelId": null,
                    "countedParts": { "labour": true, "energy": true, "workshop": true },
                }),
            )
            .await,
            Some(as_json(
                comptoir_lib::commands::list_recipe_tiles_inner(
                    &FullCostsPorts::of(
                        CostsPorts::of(&shell.purchasing.ports().await, &ports),
                        &shell.venue.ports().await,
                    ),
                    serde_json::from_value(
                        json!({ "search": "tarte", "toLookAt": false, "categoryId": null }),
                    )
                    .expect("a filter"),
                    None,
                    CountedParts::ALL,
                )
                .await,
            )),
        ),
        (
            "read_expanded_recipe",
            invoke(address, "read_expanded_recipe", &json!({ "id": tart })).await,
            Some(as_json(
                read_expanded_recipe_inner(&ports, uuid(&tart)).await,
            )),
        ),
        (
            "read_recipe_uses",
            invoke(address, "read_recipe_uses", &json!({ "id": pastry })).await,
            Some(as_json(read_recipe_uses_inner(&ports, uuid(&pastry)).await)),
        ),
    ];
    // CPT-26.18 AC5: the weight of a piece after baking and the mark, typed through the shell.
    let weighed = invoke(
        address,
        "change_recipe",
        &json!({
            "id": tart,
            "change": {
                "pieceWeightAfterBaking": typed("100", "gram"),
                "withoutNutritionValues": true,
            },
        }),
    )
    .await;
    let weighed_read = as_json(read_recipe_on_its_page_inner(&ports, uuid(&tart)).await);
    assert_eq!(
        [
            weighed_read["batchShown"].clone(),
            weighed_read["withoutNutritionValues"].clone()
        ],
        [json!("8 parts de 100 g"), json!(true)]
    );
    answers.push(("change_recipe", weighed, Some(weighed_read)));
    let copy = invoke(address, "duplicate_recipe", &json!({ "id": tart })).await;
    let copy_read = as_json(read_recipe_inner(&ports, uuid(&copy.json()["id"])).await);
    answers.push(("duplicate_recipe", copy, Some(copy_read)));
    answers.push((
        "remove_component",
        invoke(
            address,
            "remove_component",
            &json!({ "recipeId": tart, "id": component }),
        )
        .await,
        Some(Value::Null),
    ));
    answers.push((
        "check_component_quantity",
        invoke(
            address,
            "check_component_quantity",
            &json!({ "quantity": typed("250", "gram") }),
        )
        .await,
        Some(Value::Null),
    ));
    let not_checked = invoke(
        address,
        "check_component_quantity",
        &json!({ "quantity": typed("0", "gram") }),
    )
    .await;
    let in_use = invoke(address, "delete_recipe", &json!({ "id": pastry })).await;
    answers.push((
        "delete_recipe",
        invoke(address, "delete_recipe", &json!({ "id": tart })).await,
        Some(Value::Null),
    ));

    for (command, answer, operation) in &answers {
        let json = answer.json();
        assert_eq!(
            (answer.status, &json),
            (200, operation.as_ref().unwrap_or(&json)),
            "{command}"
        );
    }
    assert_eq!(answers[0].1.json()["name"], json!("Tarte exemple"));
    assert_eq!(read["components"][0]["note"], json!("pour les moules"));
    assert_eq!(read["name"], json!("Tarte fine exemple"));
    assert_eq!(
        (in_use.status, in_use.json()["kind"].clone()),
        (422, json!("recipe_in_use"))
    );
    assert_eq!(
        (not_checked.status, not_checked.json()["data"].clone()),
        (
            422,
            json!({ "field": "quantity", "reason": "not_above_zero" })
        )
    );
    let gone = read_recipe_inner(&ports, uuid(&tart)).await;
    assert_eq!(as_json(gone)["kind"], json!("unknown_recipe"));
    let actors: Vec<(String,)> = sqlx::query_as(
        "SELECT DISTINCT actor_kind FROM change_entry \
         WHERE object_kind IN ('recipe', 'recipe-component')",
    )
    .fetch_all(shell.database.pool())
    .await
    .expect("the entries");
    assert_eq!(actors, [("person".to_string(),)]);
}

/// An article of 1 kg packs from a supplier of its own, asked of the shell at `address`, and a
/// recipe of 1 kg holding 500 g of it: the offer and the recipe.
async fn a_dough_of_one_article(address: SocketAddr) -> (Value, Value) {
    let id_in = |answer: Answer| {
        assert_eq!(answer.status, 200, "{}", answer.body);
        answer.json()["id"].clone()
    };
    let typed = |value: &str, unit: &str| json!({ "value": value, "unit": unit });
    let butter = json!({ "name": "Beurre exemple", "type": "ingredient", "unit": "gram" });
    let article = id_in(invoke(address, "create_article", &json!({ "creation": butter })).await);
    let dairy = json!({ "name": "Laiterie exemple" });
    let supplier = id_in(invoke(address, "create_supplier", &json!({ "creation": dairy })).await);
    let addition =
        json!({ "supplierId": supplier, "packSize": { "value": "1", "unit": "kilogram" } });
    let offer = id_in(
        invoke(
            address,
            "add_offer",
            &json!({ "articleId": article, "addition": addition }),
        )
        .await,
    );
    let dough = json!({ "name": "Pâte exemple", "yield": typed("1", "kilogram") });
    let dough = id_in(invoke(address, "create_recipe", &json!({ "creation": dough })).await);
    let of_butter = json!({ "articleId": article, "quantity": typed("500", "gram") });
    id_in(
        invoke(
            address,
            "add_component",
            &json!({ "recipeId": dough, "addition": of_butter }),
        )
        .await,
    );
    (offer, dough)
}

/// A price of the offer from a day, in whole euros, asked of the shell at `address`.
async fn priced(address: SocketAddr, offer: &Value, date: &str, euros: &str) {
    let addition = json!({ "date": date, "amount": euros });
    let added = invoke(
        address,
        "add_purchase_price",
        &json!({ "offerId": offer, "addition": addition }),
    )
    .await;
    assert_eq!(added.status, 200, "{}", added.body);
}

#[tokio::test]
async fn cpt_08_5_each_command_of_the_costs_asked_over_the_loopback_answers_as_its_operation_does()
{
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_on(folder.path()).await;
    let (offer, dough) = a_dough_of_one_article(address).await;
    priced(address, &offer, "2025-11-12", "9").await;
    let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
    let ports = CostsPorts::of(&purchasing, &recipes);
    let dough_id = dough
        .as_str()
        .and_then(|text| text.parse::<uuid::Uuid>().ok())
        .expect("an identifier");
    let nothing = uuid::Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00b9);

    let answers = [
        (
            "read_recipe_cost",
            invoke(address, "read_recipe_cost", &json!({ "id": dough })).await,
            200,
            as_json(read_recipe_cost_on_its_page_inner(&ports, dough_id).await),
        ),
        (
            "read_recipe_cost of no recipe",
            invoke(address, "read_recipe_cost", &json!({ "id": nothing })).await,
            422,
            as_json(read_recipe_cost_on_its_page_inner(&ports, nothing).await),
        ),
    ];

    for (command, answer, status, operation) in &answers {
        assert_eq!(
            (answer.status, &answer.json()),
            (*status, operation),
            "{command}"
        );
    }
    assert_eq!(answers[1].1.json()["kind"], json!("unknown_recipe"));
    assert_eq!(
        answers[0].1.json()["totalShown"],
        json!("4,50\u{A0}\u{20AC}")
    );
}

#[tokio::test]
async fn cpt_07_23_the_command_of_the_proposals_asked_over_the_loopback_answers_as_its_operation_does()
 {
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_on(folder.path()).await;
    let (offer, dough) = a_dough_of_one_article(address).await;
    priced(address, &offer, "2025-11-12", "9").await;
    let tart = json!({ "name": "Tarte exemple", "yield": { "value": "1", "unit": "kilogram" } });
    let tart = invoke(address, "create_recipe", &json!({ "creation": tart })).await;
    assert_eq!(tart.status, 200, "{}", tart.body);
    let tart = tart.json()["id"].clone();
    let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
    let ports = CostsPorts::of(&purchasing, &recipes);
    let tart_id = tart
        .as_str()
        .and_then(|text| text.parse::<uuid::Uuid>().ok())
        .expect("an identifier");
    let nothing = uuid::Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00b9);
    let asked = |recipe: &Value, search: &str| json!({ "recipeId": recipe, "search": search });

    let answers = [
        (
            "list_component_proposals",
            invoke(
                address,
                "list_component_proposals",
                &asked(&tart, "exemple"),
            )
            .await,
            200,
            as_json(list_component_proposals_inner(&ports, tart_id, "exemple".to_string()).await),
        ),
        (
            "list_component_proposals of one letter",
            invoke(address, "list_component_proposals", &asked(&tart, "e")).await,
            422,
            as_json(list_component_proposals_inner(&ports, tart_id, "e".to_string()).await),
        ),
        (
            "list_component_proposals of no recipe",
            invoke(
                address,
                "list_component_proposals",
                &asked(&json!(nothing), "exemple"),
            )
            .await,
            422,
            as_json(list_component_proposals_inner(&ports, nothing, "exemple".to_string()).await),
        ),
    ];

    for (command, answer, status, operation) in &answers {
        assert_eq!(
            (answer.status, &answer.json()),
            (*status, operation),
            "{command}"
        );
    }
    let proposals = answers[0].1.json()["proposals"].clone();
    assert_eq!(
        (&proposals[0]["name"], &proposals[1]["id"]),
        (&json!("Beurre exemple"), &dough)
    );
    assert_eq!(answers[1].1.json()["kind"], json!("invalid_input"));
    assert_eq!(answers[2].1.json()["kind"], json!("unknown_recipe"));
}

#[tokio::test]
async fn cpt_08_5_the_binary_started_with_a_day_costs_a_recipe_at_the_price_of_that_day_one_dated_the_day_after_waiting()
 {
    let folder = TempDir::new().expect("a temporary folder");
    // An example of a day, months away from the day of the machine.
    let (_shell, address) = binary_with_a_day(folder.path(), "2027-03-28").await;
    let (offer, dough) = a_dough_of_one_article(address).await;
    priced(address, &offer, "2027-03-28", "9").await;
    priced(address, &offer, "2027-03-29", "10").await;

    let cost = invoke(address, "read_recipe_cost", &json!({ "id": dough })).await;

    // 500 g at 9 € / kg, the price of that day: 4,50 €, 4,50 € a kilogram of a batch of 1 kg.
    assert_eq!(cost.status, 200, "{}", cost.body);
    let cost = cost.json();
    assert_eq!(
        (
            &cost["totalShown"],
            &cost["lines"][0]["costShown"],
            &cost["perUnitShown"]
        ),
        (
            &json!("4,50\u{A0}\u{20AC}"),
            &json!("4,50\u{A0}\u{20AC}"),
            &json!("4,50\u{A0}\u{20AC}")
        )
    );
}

#[tokio::test]
async fn cpt_07_22_each_command_of_the_steps_and_the_categories_asked_over_the_loopback_answers_as_its_operation_does_by_the_person_at_the_station()
 {
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_on(folder.path()).await;
    let ports = shell.recipes.ports();
    let uuid = |value: &Value| {
        value
            .as_str()
            .and_then(|text| text.parse::<uuid::Uuid>().ok())
            .expect("an identifier")
    };
    let tart = json!({ "name": "Tarte exemple", "yield": { "value": "8", "unit": "piece" }, "yieldNoun": "parts" });
    let tart = invoke(address, "create_recipe", &json!({ "creation": tart })).await;
    let tart = tart.json()["id"].clone();
    let step = |text: &str| json!({ "recipeId": tart, "addition": { "text": text } });
    let first = invoke(address, "add_step", &step("Foncer.")).await;
    let second = invoke(address, "add_step", &step("Cuire.")).await;
    let (first_id, second_id) = (first.json()["id"].clone(), second.json()["id"].clone());
    let changed = invoke(
        address,
        "change_step",
        &json!({ "recipeId": tart, "id": second_id, "change": { "workingTime": "15" } }),
    )
    .await;
    let moved = invoke(
        address,
        "move_step",
        &json!({ "recipeId": tart, "id": second_id, "movement": { "position": 1 } }),
    )
    .await;
    let read = as_json(read_recipe_on_its_page_inner(&ports, uuid(&tart)).await);
    // The identifier of a step in upper case, read in lower case as the route read it.
    let removed = invoke(
        address,
        "remove_step",
        &json!({ "recipeId": tart, "id": first_id.as_str().expect("a text").to_uppercase() }),
    )
    .await;
    let after_the_removal = as_json(read_recipe_on_its_page_inner(&ports, uuid(&tart)).await);
    let category = |name: &str, colour: &str, icon: &str| json!({ "creation": { "name": name, "colour": colour, "icon": icon } });
    let tarts = invoke(
        address,
        "create_category",
        &category("Tartes exemple", "gold", "citrus"),
    )
    .await;
    let bases = invoke(
        address,
        "create_category",
        &category("Bases exemple", "lavender", "layers"),
    )
    .await;
    let bases_id = bases.json()["id"].clone();
    let renamed = invoke(
        address,
        "change_category",
        &json!({ "id": bases_id, "change": { "icon": "egg" } }),
    )
    .await;
    let category_moved = invoke(
        address,
        "move_category",
        &json!({ "id": bases_id, "movement": { "position": 1 } }),
    )
    .await;
    let put = invoke(
        address,
        "change_recipe",
        &json!({ "id": tart, "change": { "categoryId": bases_id } }),
    )
    .await;
    let categories = as_json(comptoir_lib::commands::list_categories_inner(&ports).await);
    let by_category = as_json(comptoir_lib::commands::list_recipes_by_category_inner(&ports).await);

    // A step answered numbered at its place then: the first added was 1, the second changed was 2.
    let numbered = |step: &Value, number: &str| {
        let mut step = step.clone();
        step["number"] = json!(number);
        step
    };
    let answers = [
        ("add_step", first, numbered(&read["steps"][1], "1")),
        ("change_step", changed, numbered(&read["steps"][0], "2")),
        ("move_step", moved, json!({ "steps": read["steps"] })),
        (
            "remove_step",
            removed,
            json!({ "steps": after_the_removal["steps"] }),
        ),
        (
            "create_category",
            tarts,
            categories["categories"][1].clone(),
        ),
        (
            "change_category",
            renamed,
            categories["categories"][0].clone(),
        ),
        ("move_category", category_moved, categories.clone()),
        (
            "list_categories",
            invoke(address, "list_categories", &json!({})).await,
            categories.clone(),
        ),
    ];
    for (command, answer, operation) in &answers {
        assert_eq!(
            (answer.status, &answer.json()),
            (200, operation),
            "{command}"
        );
    }
    // The answers of the page (CPT-07.9): a time sent as typed, written, the steps numbered.
    assert_eq!(
        read["steps"][0]["workingTime"],
        json!({ "value": "15", "shown": "15 min" })
    );
    assert_eq!(read["stepTotals"], json!("15 min de travail"));
    assert_eq!(
        after_the_removal["steps"],
        json!([read["steps"][0].clone()]),
        "the step named in upper case is removed"
    );
    assert_eq!(categories["categories"][0]["icon"], json!("egg"));
    assert_eq!(put.json()["categoryId"], bases_id);
    assert_eq!(by_category["categories"][0]["recipes"][0]["id"], tart);
    let actors: Vec<(String,)> = sqlx::query_as(
        "SELECT DISTINCT actor_kind FROM change_entry \
         WHERE object_kind IN ('recipe', 'recipe-step', 'category')",
    )
    .fetch_all(shell.database.pool())
    .await
    .expect("the entries");
    assert_eq!(actors, [("person".to_string(),)]);
}

/// The shell on data opened as the application opens them, the venue made at the opening in
/// Paris, on 1 December 2026, served in this process on a free port of the loopback.
async fn shell_of_a_venue_on(folder: &Path) -> (Arc<Shell>, SocketAddr) {
    let OpenedData { database, station } = data_opened_in(folder, "Europe/Paris").await;
    let shell = Arc::new(
        Shell::new(database, station, Some(day("2026-12-01")))
            .await
            .expect("the shell"),
    );
    let web = folder.join("web");
    std::fs::create_dir_all(&web).expect("the web folder");
    std::fs::write(web.join("index.html"), PAGE).expect("the page");
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .expect("a port of the loopback");
    let address = listener.local_addr().expect("its address");
    let router = journeys::router(Arc::clone(&shell), &web, address);
    tokio::spawn(async move { axum::serve(listener, router).await });
    (shell, address)
}

/// CPT-12.8 AC5: each command of the venue and its settings asked over the loopback answers as its
/// operation does, a write what the read after it answers, and a refusal with its kind, its
/// message and its data.
#[tokio::test]
async fn cpt_12_8_ac5_each_command_of_the_venue_and_its_settings_asked_over_the_loopback_answers_as_its_operation_does()
 {
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_of_a_venue_on(folder.path()).await;
    let charge = json!({
        "name": "Entretien des machines",
        "amount": "420,00 \u{20AC}",
        "period": "year",
        "date": "1er d\u{E9}c. 2026",
    });

    let venue = invoke(
        address,
        "change_venue",
        &json!({ "change": { "name": "Salon exemple" } }),
    )
    .await;
    let rate = invoke(
        address,
        "set_target_hourly_rate",
        &json!({ "setting": { "date": "1er nov. 2026", "amount": "20" } }),
    )
    .await;
    let hours = invoke(
        address,
        "set_production_hours",
        &json!({ "setting": { "date": "1er sept. 2026", "hoursPerWeek": "30", "weeksPerYear": "46" } }),
    )
    .await;
    let created = invoke(
        address,
        "create_fixed_charge",
        &json!({ "creation": charge }),
    )
    .await;
    let taken = invoke(
        address,
        "create_fixed_charge",
        &json!({ "creation": charge }),
    )
    .await;
    let checked = invoke(
        address,
        "check_fixed_charge_amount",
        &json!({ "amount": { "amount": "420", "period": "year" } }),
    )
    .await;
    let ports = shell.venue.ports().await;

    let answers = [
        (
            "read_venue",
            invoke(address, "read_venue", &json!({})).await,
            200,
            as_json(read_venue_inner(&ports).await),
        ),
        (
            "change_venue",
            venue,
            200,
            as_json(read_venue_inner(&ports).await),
        ),
        (
            "list_time_zones",
            invoke(address, "list_time_zones", &json!({})).await,
            200,
            as_json(Ok::<_, ()>(list_time_zones_inner())),
        ),
        (
            "read_work_settings",
            invoke(address, "read_work_settings", &json!({})).await,
            200,
            as_json(read_work_settings_inner(&ports).await),
        ),
        (
            "list_fixed_charges",
            invoke(address, "list_fixed_charges", &json!({})).await,
            200,
            as_json(list_fixed_charges_inner(&ports).await),
        ),
        (
            "create_fixed_charge",
            created,
            200,
            as_json(list_fixed_charges_inner(&ports).await),
        ),
        (
            "check_fixed_charge_amount",
            checked,
            200,
            as_json(check_fixed_charge_amount_inner(
                serde_json::from_value(json!({ "amount": "420", "period": "year" }))
                    .expect("an amount"),
            )),
        ),
    ];

    for (command, answer, status, operation) in &answers {
        assert_eq!(
            (answer.status, &answer.json()),
            (*status, operation),
            "{command}"
        );
    }
    assert_eq!(answers[0].1.json()["name"], json!("Salon exemple"));
    assert_eq!(
        answers[3].1.json()["workshopHourlyCost"]["perHour"],
        json!("0,30\u{A0}\u{20AC}")
    );
    assert_eq!(
        answers[6].1.json()["said"],
        json!("35,00\u{A0}\u{20AC} par mois")
    );
    assert_eq!((rate.status, hours.status), (200, 200));
    assert_eq!(taken.status, 422);
    assert_eq!(
        (taken.json()["kind"].clone(), taken.json()["data"].clone()),
        (
            json!("fixed_charge_name_already_used"),
            json!({ "field": "name" })
        )
    );
}

/// CPT-11.8: each command of the appliances and of the price of the kWh asked over the loopback
/// answers as its operation does, and a refusal with its kind and its data.
#[tokio::test]
async fn cpt_11_8_each_command_of_the_appliances_and_of_the_kwh_asked_over_the_loopback_answers_as_its_operation_does()
 {
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_of_a_venue_on(folder.path()).await;
    let four = json!({ "name": "Four ventil\u{E9}", "power": "6 kW", "utilisation": "60 %" });

    let created = invoke(address, "create_appliance", &json!({ "creation": four })).await;
    let taken = invoke(address, "create_appliance", &json!({ "creation": four })).await;
    let id = created.json()["id"].clone();
    let changed = invoke(
        address,
        "change_appliance",
        &json!({ "id": id, "change": { "utilisation": "75 %" } }),
    )
    .await;
    let renamed = invoke(
        address,
        "rename_appliance",
        &json!({ "id": id, "renaming": { "name": "Four mixte" } }),
    )
    .await;
    let set = invoke(
        address,
        "set_kwh_price",
        &json!({ "setting": { "date": "1er ao\u{FB}t 2026", "amount": "0,25" } }),
    )
    .await;
    let price_id = set.json()["values"][0]["id"].clone();
    let corrected = invoke(
        address,
        "correct_kwh_price",
        &json!({ "id": price_id, "correction": { "amount": "0,2516" } }),
    )
    .await;
    let ports = shell.venue.ports().await;
    let listed = as_json(list_appliances_inner(&ports).await);
    let read = as_json(read_kwh_price_inner(&ports).await);

    let answers = [
        (
            "list_appliances",
            invoke(address, "list_appliances", &json!({})).await,
            listed.clone(),
        ),
        ("rename_appliance", renamed, listed[0].clone()),
        (
            "read_kwh_price",
            invoke(address, "read_kwh_price", &json!({})).await,
            read.clone(),
        ),
        ("correct_kwh_price", corrected, read.clone()),
    ];
    for (command, answer, operation) in &answers {
        assert_eq!(
            (answer.status, &answer.json()),
            (200, operation),
            "{command}"
        );
    }
    assert_eq!(
        (created.status, changed.status, set.status),
        (200, 200, 200)
    );
    assert_eq!(changed.json()["utilisation"], json!("75\u{A0}%"));
    assert_eq!(read["amount"], json!("0,2516\u{A0}\u{20AC}"));
    assert_eq!(taken.status, 422);
    assert_eq!(
        (taken.json()["kind"].clone(), taken.json()["data"].clone()),
        (
            json!("appliance_name_already_used"),
            json!({ "field": "name" })
        )
    );
    let removed = invoke(address, "remove_kwh_price", &json!({ "id": price_id })).await;
    assert_eq!(
        (removed.status, removed.json()["amount"].clone()),
        (200, Value::Null)
    );
}

/// CPT-11.9: an appliance created over the loopback links the steps of its name, and the link of a
/// name to it answers as its operation does, an appliance none has refused on its field.
#[tokio::test]
async fn cpt_11_9_the_link_of_a_name_to_an_appliance_asked_over_the_loopback_answers_as_its_operation_does()
 {
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_of_a_venue_on(folder.path()).await;
    let recipes = shell.recipes.ports();
    let creation =
        json!({ "name": "Tartelette exemple", "yield": { "value": "1", "unit": "kilogram" } });
    let tart = create_recipe_inner(
        &recipes,
        serde_json::from_value(creation).expect("a creation"),
    )
    .await
    .expect("the recipe");
    let tart = uuid::Uuid::parse_str(&tart.id).expect("its identifier");
    for (text, appliance) in [
        ("Cuire les fonds.", "four ventil\u{E9}"),
        ("Cuire la garniture.", "Four \u{E0} sole"),
    ] {
        let step = json!({ "text": text, "appliance": appliance, "applianceTime": 25 });
        add_step_inner(
            &recipes,
            tart,
            serde_json::from_value(step).expect("a step"),
        )
        .await
        .expect("the step");
    }
    let four = json!({ "name": "Four ventil\u{E9}", "power": "6 kW", "utilisation": "60 %" });

    let created = invoke(address, "create_appliance", &json!({ "creation": four })).await;
    let id = created.json()["id"].clone();
    let linked = invoke(
        address,
        "link_name_to_appliance",
        &json!({ "linking": { "name": "four a sole", "applianceId": id } }),
    )
    .await;
    let unknown = invoke(
        address,
        "link_name_to_appliance",
        &json!({ "linking": { "name": "Four mixte", "applianceId": uuid::Uuid::nil() } }),
    )
    .await;

    assert_eq!(created.status, 200);
    assert_eq!(
        (
            linked.status,
            linked.json()["appliance"].clone(),
            linked.json()["steps"][0]["number"].clone()
        ),
        (200, json!("Four ventil\u{E9}"), json!("2"))
    );
    let read = as_json(read_recipe_inner(&recipes, tart).await);
    let steps: Vec<_> = read["steps"]
        .as_array()
        .expect("the steps")
        .iter()
        .map(|step| (step["appliance"].clone(), step["applianceId"].clone()))
        .collect();
    assert_eq!(
        steps,
        [
            (json!("Four ventil\u{E9}"), id.clone()),
            (json!("Four ventil\u{E9}"), id)
        ]
    );
    assert_eq!(unknown.status, 422);
    assert_eq!(
        (
            unknown.json()["kind"].clone(),
            unknown.json()["data"].clone()
        ),
        (
            json!("unknown_appliance"),
            json!({ "field": "applianceId" })
        )
    );
}

/// CPT-13.8 AC5: each command of the channels and of the sales asked over the loopback answers as
/// its operation does, a write what the read after it answers or the sale as it is after it, and a
/// refusal with the same kind, message and data.
#[tokio::test]
async fn cpt_13_8_ac5_each_command_of_the_channels_and_the_sales_asked_over_the_loopback_answers_as_its_operation_does()
 {
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_of_a_venue_on(folder.path()).await;
    let article = async |creation: Value| {
        let created = create_article_inner(
            &shell.purchasing.ports().await,
            serde_json::from_value(creation).expect("a creation"),
        )
        .await
        .expect("the article");
        created.id
    };
    let lemonade = article(json!({
        "name": "Limonade exemple", "type": "resold_as_it_is", "unit": "piece"
    }))
    .await;
    let cup =
        article(json!({ "name": "Gobelet exemple", "type": "packaging", "unit": "piece" })).await;
    let straw =
        article(json!({ "name": "Paille exemple", "type": "packaging", "unit": "piece" })).await;

    let created = invoke(
        address,
        "create_channel",
        &json!({ "creation": { "name": "Commande" } }),
    )
    .await;
    let taken = invoke(
        address,
        "create_channel",
        &json!({ "creation": { "name": "commande" } }),
    )
    .await;
    let id = created.json()["id"].clone();
    let changed = invoke(
        address,
        "change_channel",
        &json!({ "id": id, "change": { "defaultVatRate": "10 %", "flatAmountPerPiece": "0,15" } }),
    )
    .await;
    let refused_rate = invoke(
        address,
        "change_channel",
        &json!({ "id": id, "change": { "targetMarginRate": "100 %" } }),
    )
    .await;
    let product = json!({ "kind": "article", "id": lemonade });
    let sold = invoke(
        address,
        "sell_product",
        &json!({
            "channelId": id,
            "sale": {
                "product": product,
                "price": "3,50 \u{20AC}",
                "vatRate": "",
                "packaging": [{ "articleId": cup, "quantityPerPiece": "1" }],
            },
        }),
    )
    .await;
    let priced = invoke(
        address,
        "change_selling_price",
        &json!({ "channelId": id, "product": product, "change": { "price": "3,80" } }),
    )
    .await;
    let rated = invoke(
        address,
        "change_product_vat_rate",
        &json!({ "channelId": id, "product": product, "change": { "vatRate": "5,5 %" } }),
    )
    .await;
    let packed = invoke(
        address,
        "add_packaging",
        &json!({
            "channelId": id,
            "product": product,
            "packaging": { "articleId": straw, "quantityPerPiece": "0,5" },
        }),
    )
    .await;
    let quantity = invoke(
        address,
        "change_packaging_quantity",
        &json!({
            "channelId": id,
            "product": product,
            "articleId": cup,
            "change": { "quantityPerPiece": "2" },
        }),
    )
    .await;
    let unpacked = invoke(
        address,
        "remove_packaging",
        &json!({ "channelId": id, "product": product, "articleId": cup }),
    )
    .await;
    let stopped = invoke(
        address,
        "stop_selling",
        &json!({ "channelId": id, "product": product }),
    )
    .await;
    let not_sold = invoke(
        address,
        "stop_selling",
        &json!({ "channelId": id, "product": product }),
    )
    .await;
    let ports = shell.venue.ports().await;
    let channel_id = serde_json::from_value(id.clone()).expect("an identifier");
    let read = as_json(read_channel_inner(&ports, channel_id).await);
    let listed = as_json(list_channels_inner(&ports).await);

    let answers = [
        (
            "list_channels",
            invoke(address, "list_channels", &json!({})).await,
            listed.clone(),
        ),
        (
            "read_channel",
            invoke(address, "read_channel", &json!({ "id": id })).await,
            read.clone(),
        ),
        ("change_channel", changed, read.clone()),
    ];
    for (command, answer, operation) in &answers {
        assert_eq!(
            (answer.status, &answer.json()),
            (200, operation),
            "{command}"
        );
    }
    let statuses = [
        &created, &sold, &priced, &rated, &packed, &quantity, &unpacked, &stopped,
    ]
    .map(|answer| answer.status);
    assert_eq!(statuses, [200; 8]);
    assert_eq!(read["flatAmountPerPiece"], json!("0,15\u{A0}\u{20AC}"));
    let packaging = |answer: &Answer| -> Vec<(Value, Value)> {
        answer.json()["packaging"]
            .as_array()
            .expect("the packaging")
            .iter()
            .map(|used| (used["articleId"].clone(), used["quantityPerPiece"].clone()))
            .collect()
    };
    assert_eq!(
        (
            sold.json()["price"].clone(),
            sold.json()["vatRate"].clone(),
            packaging(&sold)
        ),
        (
            json!("3,50\u{A0}\u{20AC}"),
            Value::Null,
            vec![(json!(cup), json!("1"))]
        )
    );
    assert_eq!(
        (
            rated.json()["price"].clone(),
            rated.json()["vatRate"].clone()
        ),
        (json!("3,80\u{A0}\u{20AC}"), json!("5,5\u{A0}%"))
    );
    assert_eq!(packaging(&unpacked), vec![(json!(straw), json!("0,5"))]);
    assert_eq!(stopped.json(), unpacked.json());
    let refusals = [&taken, &refused_rate, &not_sold].map(|answer| {
        (
            answer.status,
            answer.json()["kind"].clone(),
            answer.json()["data"].clone(),
        )
    });
    assert_eq!(
        refusals,
        [
            (
                422,
                json!("channel_name_already_used"),
                json!({ "field": "name" })
            ),
            (
                422,
                json!("invalid_input"),
                json!({ "field": "targetMarginRate", "reason": "not_below_a_hundred" })
            ),
            (422, json!("product_not_sold"), Value::Null),
        ]
    );
    assert_eq!(
        taken.json()["message"],
        json!(
            "The name is already used by another channel, whatever its accents and the case of \
             its letters."
        )
    );
}

/// CPT-15.8 AC5: the report and the purchases of a supplier asked over the loopback answer as
/// their operations do, the report on the channel and the parts the station counts; an unknown
/// supplier and a day after today with their kinds.
#[tokio::test]
async fn cpt_15_8_ac5_the_commands_of_the_supplier_report_asked_over_the_loopback_answer_as_their_operations_do()
 {
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_of_a_venue_on(folder.path()).await;
    let supplier = invoke(
        address,
        "create_supplier",
        &json!({ "creation": { "name": "Laiterie exemple" } }),
    )
    .await
    .json()["id"]
        .clone();
    let article = create_article_inner(
        &shell.purchasing.ports().await,
        serde_json::from_value(json!({
            "name": "Beurre exemple", "type": "ingredient", "unit": "gram",
            "firstOffer": {
                "supplierId": supplier,
                "packSize": { "value": "1", "unit": "kilogram" },
                "packName": "plaque",
                "amount": "9,40",
            },
        }))
        .expect("a creation"),
    )
    .await
    .expect("the article");
    let offers = invoke(
        address,
        "list_offers_of_article",
        &json!({ "articleId": article.id }),
    )
    .await
    .json();
    let offer = offers["offers"][0]["id"].clone();
    invoke(
        address,
        "add_purchase_price",
        &json!({ "offerId": offer, "addition": { "date": "2026-10-02", "amount": "8,95" } }),
    )
    .await;

    let report = invoke(
        address,
        "read_supplier_report",
        &json!({ "since": null, "search": "" }),
    )
    .await;
    let purchases = invoke(
        address,
        "read_purchases_of_supplier",
        &json!({ "supplierId": supplier, "since": "2026-10-01" }),
    )
    .await;
    let unknown = invoke(
        address,
        "read_purchases_of_supplier",
        &json!({ "supplierId": "00000000-0000-4000-8000-0000000000e8", "since": null }),
    )
    .await;
    let after_today = invoke(
        address,
        "read_supplier_report",
        &json!({ "since": "2026-12-02", "search": "" }),
    )
    .await;
    let no_day = invoke(
        address,
        "read_purchases_of_supplier",
        &json!({ "supplierId": supplier, "since": "Exemple" }),
    )
    .await;

    let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
    let venue = shell.venue.ports().await;
    let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
    let shown_on = ShownOn::kept_in(folder.path());
    let report_read = read_supplier_report_inner(&ports, None, String::new(), shown_on).await;
    let supplier_id =
        uuid::Uuid::parse_str(supplier.as_str().expect("an identifier")).expect("an identifier");
    let purchases_read = read_purchases_of_supplier_inner(
        &CostsPorts::of(&purchasing, &recipes),
        supplier_id,
        Some("2026-10-01".to_string()),
    )
    .await;
    assert_eq!((report.status, purchases.status), (200, 200));
    assert_eq!(report.json(), as_json(report_read));
    assert_eq!(purchases.json(), as_json(purchases_read));
    assert_eq!(
        report.json()["changedPrices"][0]["change"]["shown"],
        "+5,0\u{A0}%"
    );
    assert_eq!(purchases.json()["curves"][0]["prices"]["countShown"], "2");
    let refusals = [&unknown, &after_today, &no_day].map(|answer| (answer.status, answer.json()));
    assert_eq!(
        refusals,
        [
            (
                422,
                json!({
                    "kind": "unknown_supplier",
                    "message": "No supplier has the identifier 00000000-0000-4000-8000-0000000000e8.",
                })
            ),
            (
                422,
                json!({
                    "kind": "report_day_after_today",
                    "message": "The report is read since 2026-12-01 at the latest, today at the \
                                venue: no price after it counts yet.",
                })
            ),
            (
                422,
                json!({
                    "kind": "invalid_input",
                    "message": "A day is written as French writes it, such as 30 nov. 2026, 30 \
                                novembre 2026, 30/11/2026 or 30/11, or as the year, the month and \
                                the day, such as 2026-11-30.",
                    "data": { "field": "since", "reason": "not_a_day" },
                })
            ),
        ]
    );
}

/// CPT-15.9 AC5: the comparison of offers and the last change of a price asked over the loopback
/// answer as their operations do, the comparison on the channel the station keeps, Marché exemple
/// and not the first created; an unknown article and an offer of another article with their kinds.
#[tokio::test]
async fn cpt_15_9_ac5_the_commands_of_the_comparison_of_offers_asked_over_the_loopback_answer_as_their_operations_do()
 {
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_of_a_venue_on(folder.path()).await;
    let mut suppliers = Vec::new();
    for name in ["Laiterie exemple", "Grossiste exemple"] {
        let created = invoke(
            address,
            "create_supplier",
            &json!({ "creation": { "name": name } }),
        )
        .await;
        suppliers.push(created.json()["id"].clone());
    }
    let butter = create_article_inner(
        &shell.purchasing.ports().await,
        serde_json::from_value(json!({
            "name": "Beurre exemple", "type": "ingredient", "unit": "gram",
            "firstOffer": {
                "supplierId": suppliers[0],
                "packSize": { "value": "1", "unit": "kilogram" },
                "packName": "plaque",
                "amount": "9,40",
            },
        }))
        .expect("a creation"),
    )
    .await
    .expect("the article");
    let plaque = invoke(
        address,
        "list_offers_of_article",
        &json!({ "articleId": butter.id }),
    )
    .await
    .json()["offers"][0]["id"]
        .clone();
    let carton = invoke(
        address,
        "add_offer",
        &json!({ "articleId": butter.id, "addition": {
            "supplierId": suppliers[1],
            "packSize": { "value": "10", "unit": "kilogram" },
            "packName": "carton",
        } }),
    )
    .await
    .json()["id"]
        .clone();
    for (offer, date, amount) in [
        (&plaque, "2026-10-02", "9,10"),
        (&carton, "2026-10-20", "89,00"),
    ] {
        invoke(
            address,
            "add_purchase_price",
            &json!({ "offerId": offer, "addition": { "date": date, "amount": amount } }),
        )
        .await;
    }
    let mut channels = Vec::new();
    for name in ["Salon exemple", "March\u{E9} exemple"] {
        let created = invoke(
            address,
            "create_channel",
            &json!({ "creation": { "name": name } }),
        )
        .await;
        channels.push(created.json()["id"].clone());
    }
    invoke(
        address,
        "choose_channel",
        &json!({ "channelId": channels[1] }),
    )
    .await;

    let compared = invoke(
        address,
        "compare_offers_of_article",
        &json!({ "articleId": butter.id, "offerId": carton }),
    )
    .await;
    let last_change = invoke(
        address,
        "read_last_price_change_of_article",
        &json!({ "articleId": butter.id }),
    )
    .await;
    let unknown = invoke(
        address,
        "compare_offers_of_article",
        &json!({ "articleId": "00000000-0000-4000-8000-0000000000e8", "offerId": carton }),
    )
    .await;
    let of_another = invoke(
        address,
        "compare_offers_of_article",
        &json!({ "articleId": butter.id, "offerId": "00000000-0000-4000-8000-0000000000e9" }),
    )
    .await;

    let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
    let venue = shell.venue.ports().await;
    let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
    let shown_on = ShownOn::kept_in(folder.path());
    let as_uuid = |value: &Value| {
        uuid::Uuid::parse_str(value.as_str().expect("an identifier")).expect("an identifier")
    };
    let butter_id = uuid::Uuid::parse_str(&butter.id).expect("an identifier");
    let compared_read =
        compare_offers_of_article_inner(&ports, butter_id, Some(as_uuid(&carton)), shown_on).await;
    let last_change_read =
        read_last_price_change_of_article_inner(&ports, butter_id, shown_on.counted_parts).await;
    assert_eq!((compared.status, last_change.status), (200, 200));
    assert_eq!(compared.json(), as_json(compared_read));
    assert_eq!(last_change.json(), as_json(last_change_read));
    assert_eq!(
        compared.json()["offers"][1]["difference"]["shown"],
        "-5,3\u{A0}%"
    );
    assert_eq!(
        compared.json()["ifChosen"]["channelName"],
        "March\u{E9} exemple"
    );
    assert_eq!(
        last_change.json()["title"],
        "Ce que la hausse a chang\u{E9}"
    );
    let refusals = [&unknown, &of_another].map(|answer| (answer.status, answer.json()));
    assert_eq!(
        refusals,
        [
            (
                422,
                json!({
                    "kind": "unknown_article",
                    "message": "No article has the identifier 00000000-0000-4000-8000-0000000000e8.",
                })
            ),
            (
                422,
                json!({
                    "kind": "unknown_offer",
                    "message": "The article has no offer with the identifier \
                                00000000-0000-4000-8000-0000000000e9.",
                })
            ),
        ]
    );
}

/// CPT-15.11 AC5: the move of an offer, the merge of two articles and their previews asked over the
/// loopback answer as their operations do, a refusal with the same kind, message and data.
#[tokio::test]
async fn cpt_15_11_ac5_the_commands_of_the_move_and_the_merge_asked_over_the_loopback_answer_as_their_operations_do()
 {
    use comptoir_lib::commands::{
        ArticleMergeAsked, OfferMoveAsked, merge_articles_inner, move_offer_inner,
        preview_article_merge_inner, preview_offer_move_inner,
    };
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_of_a_venue_on(folder.path()).await;
    let mut suppliers = Vec::new();
    for name in ["Laiterie exemple", "Grossiste exemple"] {
        let created = invoke(
            address,
            "create_supplier",
            &json!({ "creation": { "name": name } }),
        )
        .await;
        suppliers.push(created.json()["id"].clone());
    }
    let butter_82 = invoke(
        address,
        "create_article",
        &json!({ "creation": {
            "name": "Beurre doux 82 % exemple", "type": "ingredient", "unit": "gram",
            "firstOffer": {
                "supplierId": suppliers[0],
                "packSize": { "value": "1", "unit": "kilogram" },
                "packName": "plaque",
                "amount": "9,40",
            },
        } }),
    )
    .await
    .json()["id"]
        .clone();
    let carton = invoke(
        address,
        "add_offer",
        &json!({ "articleId": butter_82, "addition": {
            "supplierId": suppliers[1],
            "packSize": { "value": "10", "unit": "kilogram" },
            "packName": "carton",
        } }),
    )
    .await
    .json()["id"]
        .clone();
    invoke(
        address,
        "add_purchase_price",
        &json!({ "offerId": carton, "addition": { "date": "2026-10-20", "amount": "89,00" } }),
    )
    .await;
    let butter = invoke(
        address,
        "create_article",
        &json!({ "creation": { "name": "Beurre doux exemple", "type": "ingredient", "unit": "gram" } }),
    )
    .await
    .json()["id"]
        .clone();
    let as_uuid = |value: &Value| {
        uuid::Uuid::parse_str(value.as_str().expect("an identifier")).expect("an identifier")
    };
    let move_of = |article: &Value| OfferMoveAsked {
        offer_id: as_uuid(&carton),
        article_id: as_uuid(article),
        variant_id: None,
    };
    let move_asked =
        |article: &Value| json!({ "offerId": carton, "articleId": article, "variantId": null });
    let merge_of = |merged: &Value| ArticleMergeAsked {
        kept_article_id: as_uuid(&butter_82),
        merged_article_id: as_uuid(merged),
        preferred_offer_id: None,
    };
    let merge_asked = |merged: &Value| json!({ "keptArticleId": butter_82, "mergedArticleId": merged, "preferredOfferId": null });
    let counted_parts = ShownOn::kept_in(folder.path()).counted_parts;
    let previewed_move = async |article: &Value| {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let venue = shell.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        as_json(
            preview_offer_move_inner(
                &ports,
                purchasing.uses_reading,
                move_of(article),
                counted_parts,
            )
            .await,
        )
    };

    let move_previewed = invoke(address, "preview_offer_move", &move_asked(&butter)).await;
    let move_previewed_read = previewed_move(&butter).await;
    let same_previewed = invoke(address, "preview_offer_move", &move_asked(&butter_82)).await;
    let same_previewed_read = previewed_move(&butter_82).await;
    let same_moved = invoke(address, "move_offer", &move_asked(&butter_82)).await;
    let same_moved_read =
        as_json(move_offer_inner(&shell.purchasing.ports().await, move_of(&butter_82)).await);
    let moved = invoke(address, "move_offer", &move_asked(&butter)).await;
    let offers_read = as_json(
        list_offers_of_article_inner(&shell.purchasing.ports().await, as_uuid(&butter)).await,
    );
    let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
    let venue = shell.venue.ports().await;
    let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
    let merge_previewed = invoke(address, "preview_article_merge", &merge_asked(&butter)).await;
    let merge_previewed_read = as_json(
        preview_article_merge_inner(&purchasing, &costs, merge_of(&butter), counted_parts).await,
    );
    let same_merge_previewed =
        invoke(address, "preview_article_merge", &merge_asked(&butter_82)).await;
    let same_merge_previewed_read = as_json(
        preview_article_merge_inner(&purchasing, &costs, merge_of(&butter_82), counted_parts).await,
    );
    let same_merged = invoke(address, "merge_articles", &merge_asked(&butter_82)).await;
    let same_merged_read = as_json(
        merge_articles_inner(&purchasing, &costs, merge_of(&butter_82), counted_parts).await,
    );
    let merged = invoke(address, "merge_articles", &merge_asked(&butter)).await;

    assert_eq!(
        [&move_previewed, &moved, &merge_previewed, &merged].map(|answer| answer.status),
        [200; 4]
    );
    assert_eq!(move_previewed.json(), move_previewed_read);
    assert_eq!(move_previewed.json()["becomesPreferred"], json!(true));
    assert_eq!(moved.json(), offers_read["offers"][0]);
    assert_eq!(merge_previewed.json(), merge_previewed_read);
    assert_eq!(merged.json(), merge_previewed_read);
    let refusals = [
        &same_previewed,
        &same_moved,
        &same_merge_previewed,
        &same_merged,
    ]
    .map(|answer| (answer.status, answer.json()["kind"].clone()));
    let same_article = (422, json!("same_article"));
    assert_eq!(refusals, [(); 4].map(|()| same_article.clone()));
    assert_eq!(
        [
            same_previewed.json(),
            same_moved.json(),
            same_merge_previewed.json(),
            same_merged.json()
        ],
        [
            same_previewed_read,
            same_moved_read,
            same_merge_previewed_read,
            same_merged_read
        ]
    );
}

/// The shell on the database of `folder` holding the example data, today the set's day.
async fn shell_of_the_example_data_on(folder: &Path) -> (Arc<Shell>, SocketAddr) {
    let database = Database::open(folder).await.expect("the database");
    let station = database
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    let set = comptoir_example_data::example_data();
    comptoir_lib::example_data::load_example_data(&database, station, &set)
        .await
        .expect("the set loaded");
    let shell = Arc::new(
        Shell::new(database, station, Some(set.today))
            .await
            .expect("the shell"),
    );
    let web = folder.join("web");
    std::fs::create_dir_all(&web).expect("the web folder");
    std::fs::write(web.join("index.html"), PAGE).expect("the page");
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .expect("a port of the loopback");
    let address = listener.local_addr().expect("its address");
    let router = journeys::router(Arc::clone(&shell), &web, address);
    tokio::spawn(async move { axum::serve(listener, router).await });
    (shell, address)
}

/// The shell on the database of `folder` opened as the application opens it, its venue made in
/// Paris, holding the example data, today the set's day.
async fn shell_of_the_example_data_on_a_venue(folder: &Path) -> (Arc<Shell>, SocketAddr) {
    let OpenedData { database, station } = data_opened_in(folder, "Europe/Paris").await;
    let set = comptoir_example_data::example_data();
    comptoir_lib::example_data::load_example_data(&database, station, &set)
        .await
        .expect("the set loaded");
    let shell = Arc::new(
        Shell::new(database, station, Some(set.today))
            .await
            .expect("the shell"),
    );
    let web = folder.join("web");
    std::fs::create_dir_all(&web).expect("the web folder");
    std::fs::write(web.join("index.html"), PAGE).expect("the page");
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .expect("a port of the loopback");
    let address = listener.local_addr().expect("its address");
    let router = journeys::router(Arc::clone(&shell), &web, address);
    tokio::spawn(async move { axum::serve(listener, router).await });
    (shell, address)
}

/// Every write of the journal the query asks, page after page, as the raw command answers them.
async fn every_write_asked(shell: &Shell, query: Value) -> Vec<JournalChange> {
    let ports = shell.journal.ports().await.expect("the journal");
    let mut every = Vec::new();
    let mut after: Option<String> = None;
    loop {
        let mut asked = query.clone();
        if let Some(mark) = &after {
            asked["after"] = json!(mark);
        }
        let page = list_changes_inner(&ports, serde_json::from_value(asked).expect("a query"))
            .await
            .expect("a page");
        every.extend(page.changes);
        match page.next {
            Some(next) => after = Some(next),
            None => return every,
        }
    }
}

/// Whether one of the entries of the write names an object by this name.
fn names(change: &JournalChange, name: &str) -> bool {
    change.entries.iter().any(|entry| {
        entry
            .object
            .names
            .iter()
            .any(|named| named.name.as_deref() == Some(name))
    })
}

/// CPT-16.19 AC1: on the example data, a price added to Beurre doux 82 %, the journal searched
/// for "beurre" over the loopback answers as its operation does: the price added first, then the
/// other writes one of whose entries names Beurre doux 82 % (its creation, its offers, its prices,
/// the components of the recipes made of it), latest first, and none other. A search longer than
/// a name is refused.
#[tokio::test]
async fn cpt_16_19_ac1_the_journal_searched_over_the_loopback_answers_as_its_operation_does() {
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_of_the_example_data_on(folder.path()).await;
    let offer = comptoir_example_data::offer_id::BEURRE_LAITERIE.to_string();
    let added = invoke(
        address,
        "add_purchase_price",
        &json!({ "offerId": offer, "addition": { "date": "2026-11-30", "amount": "9,60" } }),
    )
    .await;
    assert_eq!(added.status, 200, "{}", added.body);

    let answer = invoke(
        address,
        "list_changes",
        &json!({ "query": { "search": "beurre" } }),
    )
    .await;
    let too_long = invoke(
        address,
        "list_changes",
        &json!({ "query": { "search": "b".repeat(1000) } }),
    )
    .await;

    let ports = shell.journal.ports().await.expect("the journal");
    let shown = list_shown_changes_inner(
        &ports,
        serde_json::from_value(json!({ "search": "beurre" })).expect("a query"),
    )
    .await;
    assert_eq!(answer.status, 200);
    assert_eq!(answer.json(), as_json(shown));
    assert_eq!(too_long.status, 422);
    assert_eq!(too_long.json()["kind"], "invalid_input");
    assert_eq!(too_long.json()["data"]["field"], "search");
    let found = every_write_asked(&shell, json!({ "search": "beurre" })).await;
    let naming: Vec<String> = every_write_asked(&shell, json!({}))
        .await
        .into_iter()
        .filter(|change| names(change, "Beurre doux 82 %"))
        .map(|change| change.write)
        .collect();
    let first = &found[0];
    assert_eq!(
        (
            first.object.kind.as_str(),
            first
                .fields
                .iter()
                .any(|field| field.after == Some(json!("2026-11-30")))
        ),
        ("purchase-price", true)
    );
    assert_eq!(
        found
            .iter()
            .map(|change| change.write.clone())
            .collect::<Vec<_>>(),
        naming
    );
    let kinds: std::collections::BTreeSet<&str> = found
        .iter()
        .map(|change| change.object.kind.as_str())
        .collect();
    // The invoices of the example data name the butter on their lines (CPT-29.12).
    assert_eq!(
        kinds,
        [
            "article",
            "invoice",
            "offer",
            "purchase-price",
            "recipe-component"
        ]
        .into()
    );
}

/// CPT-16.9 AC5: on the example data, a price added to Beurre doux 82 %, its write read to undo
/// and undone over the loopback answer as their operations do, and the undo asked again is refused
/// with the same kind, message and reason.
#[tokio::test]
async fn cpt_16_9_ac5_the_commands_of_the_undo_asked_over_the_loopback_answer_as_their_operations_do()
 {
    use comptoir_lib::commands::{UndoReadPorts, read_write_to_undo_inner, undo_write_inner};
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_of_the_example_data_on_a_venue(folder.path()).await;
    let offer = comptoir_example_data::offer_id::BEURRE_LAITERIE.to_string();
    let added = invoke(
        address,
        "add_purchase_price",
        &json!({ "offerId": offer, "addition": { "date": "2026-11-30", "amount": "9,70" } }),
    )
    .await;
    assert_eq!(added.status, 200, "{}", added.body);
    let write = every_write_asked(&shell, json!({})).await[0].write.clone();
    let write_id = uuid::Uuid::parse_str(&write).expect("an identifier");

    let read = invoke(address, "read_write_to_undo", &json!({ "write": write })).await;

    let journal = shell.journal.ports().await.expect("the journal");
    let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
    let venue = shell.venue.ports().await;
    let ports = UndoReadPorts {
        journal,
        costs: FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue),
        unit: purchasing.unit,
        actor: purchasing.actor,
        counted_parts: ShownOn::kept_in(folder.path()).counted_parts,
    };
    let read_by_the_operation = read_write_to_undo_inner(&ports, write_id).await;
    assert_eq!(read.status, 200, "{}", read.body);
    assert_eq!(read.json(), as_json(read_by_the_operation));
    assert_eq!(read.json()["recipesShown"], "7 recettes");

    let undone = invoke(address, "undo_write", &json!({ "write": write })).await;
    let again = invoke(address, "undo_write", &json!({ "write": write })).await;

    assert_eq!(undone.status, 200, "{}", undone.body);
    // The write of the undo, which the journal names now.
    assert!(undone.json()["write"].is_string(), "{}", undone.body);
    let refused =
        undo_write_inner(&ports.journal, purchasing.unit, purchasing.actor, write_id).await;
    assert_eq!(again.status, 422);
    assert_eq!(again.json(), as_json(refused));
    assert_eq!(again.json()["kind"], "write_not_undone");
    assert_eq!(again.json()["data"]["reason"], "nothing_to_undo");
    assert_eq!(
        again.json()["data"]["said"],
        "Ce changement est d\u{E9}j\u{E0} annul\u{E9}."
    );
}

/// CPT-16.20 AC5: the deletion of a channel and of an appliance asked over the loopback answers as
/// its command does: Événement and the cooling cell deleted, `null`; Commande refused as
/// `channel_sells` and Four ventilé as `appliance_in_use`, with the same message and data as the
/// command, nothing written; and a channel and an appliance none has as unknown on `id`.
#[tokio::test]
async fn cpt_16_20_ac5_the_deletion_of_a_channel_and_of_an_appliance_over_the_loopback_answers_as_its_command_does()
 {
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_of_the_example_data_on_a_venue(folder.path()).await;
    let ports = shell.venue.ports().await;
    let commande = comptoir_example_data::channel_id::COMMANDE;
    let oven = comptoir_example_data::appliance_id::FOUR_VENTILE;
    let none = uuid::Uuid::from_u128(9);

    let deleted = [
        invoke(
            address,
            "delete_channel",
            &json!({ "id": comptoir_example_data::channel_id::EVENEMENT }),
        )
        .await,
        invoke(
            address,
            "delete_appliance",
            &json!({ "id": comptoir_example_data::appliance_id::CELLULE_DE_REFROIDISSEMENT }),
        )
        .await,
    ];
    let refused = [
        (
            invoke(address, "delete_channel", &json!({ "id": commande })).await,
            as_json(delete_channel_inner(&ports, commande).await),
        ),
        (
            invoke(address, "delete_appliance", &json!({ "id": oven })).await,
            as_json(delete_appliance_inner(&ports, oven).await),
        ),
        (
            invoke(address, "delete_channel", &json!({ "id": none })).await,
            as_json(delete_channel_inner(&ports, none).await),
        ),
        (
            invoke(address, "delete_appliance", &json!({ "id": none })).await,
            as_json(delete_appliance_inner(&ports, none).await),
        ),
    ];

    assert_eq!(
        deleted.map(|answer| (answer.status, answer.json())),
        [(200, Value::Null), (200, Value::Null)]
    );
    for (answer, operation) in &refused {
        assert_eq!((answer.status, &answer.json()), (422, operation));
    }
    let kinds = refused.map(|(answer, _)| answer.json()["kind"].clone());
    assert_eq!(
        kinds,
        [
            json!("channel_sells"),
            json!("appliance_in_use"),
            json!("unknown_channel"),
            json!("unknown_appliance"),
        ]
    );
    let listed = as_json(list_channels_inner(&ports).await);
    assert_eq!(listed["countShown"], json!("3 canaux de vente"));
    let appliances = as_json(list_appliances_inner(&ports).await);
    assert_eq!(appliances.as_array().map(Vec::len), Some(4));
}

/// CPT-16.11 AC5: the commands of the requests asked over the loopback answer as their operations
/// do: the list with its count and its lines, a request refused (`null`), refused again as no
/// longer waiting with the same message and data as the command, and one accepted (`null`), the
/// count then said.
#[tokio::test]
async fn cpt_16_11_ac5_the_commands_of_the_requests_asked_over_the_loopback_answer_as_their_operations_do()
 {
    use comptoir_lib::commands::{
        accept_request_inner, ask_request_inner, list_requests_inner, refuse_request_inner,
    };
    use comptoir_lib::purchasing::Purchasing;
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_of_the_example_data_on_a_venue(folder.path()).await;
    let station = shell
        .database
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    let assistant = Purchasing::on(
        &shell.database,
        station,
        Arc::clone(&shell.clock),
        Arc::new(UuidV7Generator),
        Arc::clone(&shell.station_time),
        comptoir_journal::Actor::Assistant {
            name: "Assistant exemple".to_string(),
        },
    );
    let mut asked = Vec::new();
    for name in ["Essai un exemple", "Essai deux exemple"] {
        let creation = serde_json::from_value(json!({
            "name": name,
            "yield": { "value": "1", "unit": "kilogram" },
        }))
        .expect("a creation");
        let recipe = create_recipe_inner(&shell.recipes.ports(), creation)
            .await
            .expect("the recipe");
        let asks = json!({ "asks": "deletion", "objectKind": "recipe", "objectId": recipe.id });
        let request = ask_request_inner(
            &assistant.ports().await,
            serde_json::from_value(asks).expect("a request"),
        )
        .await
        .expect("the request asked");
        asked.push(request);
    }
    let journal = shell.journal.ports().await.expect("the journal");
    let listed_by_the_operation = || async {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let venue = shell.venue.ports().await;
        let costs = comptoir_lib::profitability::FullCostsPorts::of(
            comptoir_lib::profitability::CostsPorts::of(&purchasing, &recipes),
            &venue,
        );
        let query = serde_json::from_value(json!({})).expect("a query");
        as_json(list_requests_inner(purchasing.unit, &journal, &costs, query).await)
    };

    let listed = invoke(address, "list_requests", &json!({ "query": {} })).await;
    assert_eq!(listed.status, 200, "{}", listed.body);
    assert_eq!(listed.json(), listed_by_the_operation().await);
    assert_eq!(listed.json()["countShown"], "2 demandes \u{E0} valider");

    let refused = invoke(address, "refuse_request", &json!({ "id": asked[0] })).await;
    let again = invoke(address, "refuse_request", &json!({ "id": asked[0] })).await;
    let accepted = invoke(address, "accept_request", &json!({ "id": asked[1] })).await;

    // Each decision answers the write that journaled it (CPT-16.4).
    assert_eq!(refused.status, 200, "{}", refused.body);
    assert!(refused.json()["write"].is_string(), "{}", refused.body);
    let id = uuid::Uuid::parse_str(&asked[0]).expect("an identifier");
    let refused_by_the_operation = refuse_request_inner(&shell.purchasing.ports().await, id).await;
    assert_eq!(again.status, 422);
    assert_eq!(again.json(), as_json(refused_by_the_operation));
    assert_eq!(again.json()["kind"], "no_longer_waiting");
    assert_eq!(accepted.status, 200, "{}", accepted.body);
    assert!(accepted.json()["write"].is_string(), "{}", accepted.body);
    let id = uuid::Uuid::parse_str(&asked[1]).expect("an identifier");
    let accepted_again = accept_request_inner(&shell.purchasing.ports().await, &journal, id).await;
    assert_eq!(as_json(accepted_again)["kind"], "no_longer_waiting");
    let listed = invoke(address, "list_requests", &json!({ "query": {} })).await;
    assert_eq!(listed.json()["countShown"], "Aucune demande \u{E0} valider");
}

/// CPT-16.17: the inspector of a request asked over the loopback answers as its operation does,
/// and a request none has is refused as `unknown_request`.
#[tokio::test]
async fn cpt_16_17_the_inspector_of_a_request_asked_over_the_loopback_answers_as_its_operation_does()
 {
    use comptoir_lib::commands::{ask_request_inner, read_request_inner};
    use comptoir_lib::contract::CountedParts;
    use comptoir_lib::profitability::{CostsPorts, FullCostsPorts};
    use comptoir_lib::purchasing::Purchasing;
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_of_the_example_data_on_a_venue(folder.path()).await;
    let station = shell
        .database
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    let assistant = Purchasing::on(
        &shell.database,
        station,
        Arc::clone(&shell.clock),
        Arc::new(UuidV7Generator),
        Arc::clone(&shell.station_time),
        comptoir_journal::Actor::Assistant {
            name: "Assistant exemple".to_string(),
        },
    );
    let creation = serde_json::from_value(json!({
        "name": "Essai exemple",
        "yield": { "value": "1", "unit": "kilogram" },
    }))
    .expect("a creation");
    let recipe = create_recipe_inner(&shell.recipes.ports(), creation)
        .await
        .expect("the recipe");
    let price = json!({ "offerId": comptoir_example_data::offer_id::SUCRE, "amount": "14,10" });
    let new = json!({ "content": { "kind": "new_ingredient", "name": "Poire au sirop", "unit": "gram" }, "quantity": { "value": "300", "unit": "gram" } });
    let mut requests = Vec::new();
    for asks in [
        json!({ "asks": "deletion", "objectKind": "recipe", "objectId": recipe.id }),
        json!({
            "asks": "supplierPrices",
            "supplierId": comptoir_example_data::supplier_id::GROSSISTE,
            "day": "2026-12-01",
            "prices": [price],
        }),
        json!({
            "asks": "wholeRecipe",
            "recipe": {
                "name": "Compote exemple",
                "yield": { "value": "1", "unit": "kilogram" },
                "lines": [new],
                "steps": [{ "text": "Cuire.", "workingTime": "10" }],
            },
        }),
    ] {
        let request = ask_request_inner(
            &assistant.ports().await,
            serde_json::from_value(asks).expect("a request"),
        )
        .await
        .expect("the request asked");
        requests.push(request);
    }
    let read_by_the_operation = async |request: &str| {
        let id = uuid::Uuid::parse_str(request).expect("an identifier");
        let journal = shell.journal.ports().await.expect("the journal");
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let venue = shell.venue.ports().await;
        let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        as_json(read_request_inner(&purchasing, &journal, &costs, CountedParts::ALL, id).await)
    };

    let mut read = Vec::new();
    for request in &requests {
        read.push(invoke(address, "read_request", &json!({ "id": request })).await);
    }
    let unknown = invoke(address, "read_request", &json!({ "id": uuid::Uuid::nil() })).await;

    for (request, read) in requests.iter().zip(&read) {
        assert_eq!(read.status, 200, "{}", read.body);
        assert_eq!(read.json(), read_by_the_operation(request).await);
    }
    assert_eq!(read[0].json()["acceptShown"], "Supprimer");
    assert_eq!(read[1].json()["acceptShown"], "Valider le prix");
    assert_eq!(read[2].json()["acceptShown"], "Cr\u{E9}er la recette");
    assert_eq!(unknown.status, 422);
    assert_eq!(unknown.json()["kind"], "unknown_request");
}

/// Waits, as the screen asks every few milliseconds, until the shell reads no invoice.
async fn once_the_shell_has_read(shell: &Shell) {
    for _ in 0..600 {
        if !shell.invoices.is_reading() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("the readings of the shell never ended")
}

/// A file given by its bytes, as the window gives a file dropped.
fn given_by_its_bytes(name: &str, bytes: &[u8]) -> Value {
    use base64::Engine as _;
    json!({
        "kind": "bytes",
        "base64": base64::engine::general_purpose::STANDARD.encode(bytes),
        "name": name,
    })
}

/// The list of every invoice as its operation answers it, on the shell's ports.
async fn every_invoice_listed(shell: &Shell) -> Value {
    let ports = shell.purchasing.ports().await;
    let venue = comptoir_lib::venue::VatOfTheVenue(ports.unit);
    let filter =
        serde_json::from_value(json!({ "supplierId": null, "search": "" })).expect("a filter");
    as_json(list_invoices_inner(ports.unit, &venue, ports.station_time, filter).await)
}

#[test]
fn cpt_29_13_ac5_the_shell_reads_every_file_as_the_set_writes_ex_2041() {
    let set = comptoir_example_data::example_data();

    assert_eq!(
        journeys::the_invoice_ex_2041(),
        comptoir_lib::example_data::the_invoice_to_read_as_read(&set)
    );
}

#[tokio::test]
async fn cpt_29_13_ac5_each_command_of_the_invoices_asked_over_the_loopback_answers_as_its_operation_does()
 {
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_of_the_example_data_on(folder.path()).await;
    let every = json!({ "filter": { "supplierId": null, "search": "" } });
    let set = comptoir_example_data::example_data();
    let ex_2041 = comptoir_example_data::invoice_files()
        .into_iter()
        .find(|file| file.name == set.invoice_to_read.file_name)
        .expect("the file of EX-2041");

    let chosen = invoke(address, "choose_invoice_files", &json!({})).await;
    let listed = invoke(address, "list_invoices", &every).await;
    let listed_by_the_operation = every_invoice_listed(&shell).await;
    let files = json!({ "files": [
        given_by_its_bytes("EX-2041.pdf", &ex_2041.bytes),
        given_by_its_bytes("photo-exemple.jpg", b"\xFF\xD8\xFF\xE0 pas-une-facture"),
        given_by_its_bytes("IMG_0412.HEIC", b"\xFF\xD8\xFF\xE0 pas-de-reseau"),
    ] });
    let given = invoke(address, "read_invoice_files", &files).await;
    once_the_shell_has_read(&shell).await;
    let read = invoke(address, "list_invoices", &every).await;
    let read_by_the_operation = every_invoice_listed(&shell).await;
    let ids: Vec<String> =
        serde_json::from_value(given.json()).expect("the identifiers of the files given");
    let read_again = invoke(
        address,
        "retry_invoice_reading",
        &json!({ "invoiceId": ids[0] }),
    )
    .await;
    let read_again_by_the_operation = as_json(
        retry_invoice_reading_inner(&shell.invoices, ids[0].parse().expect("an identifier")).await,
    );
    let text = json!({ "files": [given_by_its_bytes("notes-exemple.txt", b"un texte exemple")] });
    let refused = invoke(address, "read_invoice_files", &text).await;
    let refused_by_the_operation = as_json(
        read_invoice_files_inner(
            &shell.invoices,
            &shell.chosen_invoice_files,
            serde_json::from_value(text["files"].clone()).expect("the files"),
        )
        .await,
    );

    assert_eq!((chosen.status, chosen.json()), (200, Value::Null));
    assert_eq!(
        (listed.status, listed.json()),
        (200, listed_by_the_operation)
    );
    assert_eq!(given.status, 200, "{}", given.body);
    assert_eq!(ids.len(), 3);
    assert_eq!((read.status, read.json()), (200, read_by_the_operation));
    let state_of = |id: &str| {
        read.json()["invoices"]
            .as_array()
            .expect("the invoices")
            .iter()
            .find(|row| row["id"] == json!(id))
            .map(|row| (row["state"].clone(), row["stateShown"].clone()))
            .expect("the row of the file")
    };
    assert_eq!(
        state_of(&ids[0]),
        (json!("to_review"), json!("À relire, 1 ligne à relier"))
    );
    assert_eq!(
        state_of(&ids[1]),
        (json!("failed"), json!("Aucun prix dans ce fichier."))
    );
    assert_eq!(
        state_of(&ids[2]),
        (json!("waiting_for_the_network"), json!("Attend le réseau"))
    );
    assert_eq!(read_again.status, 422);
    assert_eq!(read_again.json(), read_again_by_the_operation);
    assert_eq!(read_again.json()["kind"], json!("invoice_read_already"));
    assert_eq!(refused.status, 422);
    assert_eq!(refused.json(), refused_by_the_operation);
    assert_eq!(refused.json()["kind"], json!("file_unreadable"));
}

/// EX-2041 as `read_invoice` answers it, on the shell's ports.
async fn ex_2041_read_by_the_operation(shell: &Shell, id: &str) -> Value {
    let ports = shell.purchasing.ports().await;
    let venue = comptoir_lib::venue::VatOfTheVenue(ports.unit);
    let id = id.parse().expect("an identifier");
    let ledger = &shell.readings.ledger;
    as_json(read_invoice_inner(ports.unit, &venue, ledger, ports.station_time, id).await)
}

#[tokio::test]
async fn cpt_29_14_ac5_each_command_of_an_invoice_reviewed_asked_over_the_loopback_answers_as_its_operation_does()
 {
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_of_the_example_data_on(folder.path()).await;
    let set = comptoir_example_data::example_data();
    let ex_2041 = comptoir_example_data::invoice_files()
        .into_iter()
        .find(|file| file.name == set.invoice_to_read.file_name)
        .expect("the file of EX-2041");
    let files = json!({ "files": [given_by_its_bytes("EX-2041.pdf", &ex_2041.bytes)] });
    let given = invoke(address, "read_invoice_files", &files).await;
    once_the_shell_has_read(&shell).await;
    let ids: Vec<String> =
        serde_json::from_value(given.json()).expect("the identifiers of the files given");
    let id = ids[0].clone();
    let invoice_id: uuid::Uuid = id.parse().expect("an identifier");
    let of_the_invoice = json!({ "invoiceId": id });

    let read = invoke(address, "read_invoice", &of_the_invoice).await;
    assert_eq!(read.status, 200, "{}", read.body);
    assert_eq!(
        read.json(),
        ex_2041_read_by_the_operation(&shell, &id).await
    );
    assert_eq!(read.json()["title"], json!("Facture EX-2041"));
    let line_of = |label: &str| -> String {
        read.json()["lines"]
            .as_array()
            .expect("the lines")
            .iter()
            .find(|line| line["label"] == json!(label))
            .and_then(|line| line["id"].as_str().map(str::to_string))
            .expect("the line")
    };
    let (butter, mascarpone) = (line_of("BEURRE DX 82% PLQ 1KG"), line_of("MASCARPONE 500G"));
    let ports = shell.purchasing.ports().await;
    let line_id = |line: &str| -> uuid::Uuid { line.parse().expect("an identifier") };

    let of_its_first_page = json!({ "invoiceId": id, "page": 1 });
    let preview = invoke(address, "read_invoice_preview", &of_its_first_page).await;
    let preview_by_the_operation = as_json(
        read_invoice_preview_inner(
            ports.unit,
            &journeys::JourneysPages,
            &journeys::JourneysPreparation,
            invoice_id,
            1,
        )
        .await,
    );
    assert_eq!(
        (preview.status, preview.json()),
        (200, preview_by_the_operation)
    );
    assert_eq!(preview.json()["mediaType"], json!("image/png"));
    let opened = invoke(address, "open_invoice_file", &of_the_invoice).await;
    assert_eq!((opened.status, opened.json()), (200, Value::Null));

    let date = json!({ "date": "pas une date" });
    let change = json!({ "invoiceId": id, "change": date });
    let refused = invoke(address, "change_invoice", &change).await;
    let refused_by_the_operation = as_json(
        change_invoice_inner(
            &ports,
            &comptoir_lib::venue::VatOfTheVenue(ports.unit),
            invoice_id,
            serde_json::from_value(date).expect("a change"),
        )
        .await,
    );
    assert_eq!(
        (refused.status, refused.json()),
        (422, refused_by_the_operation)
    );
    assert_eq!(refused.json()["data"]["field"], json!("date"));
    let number = json!({ "invoiceId": id, "change": { "number": "EX-2042" } });
    let changed = invoke(address, "change_invoice", &number).await;
    assert_eq!((changed.status, changed.json()), (200, Value::Null));

    let rate = json!({ "vatRate": "250" });
    let correction = json!({ "invoiceId": id, "lineId": butter, "correction": rate });
    let refused = invoke(address, "correct_invoice_line", &correction).await;
    let refused_by_the_operation = as_json(
        correct_invoice_line_inner(
            &ports,
            invoice_id,
            line_id(&butter),
            serde_json::from_value(rate).expect("a correction"),
        )
        .await,
    );
    assert_eq!(
        (refused.status, refused.json()),
        (422, refused_by_the_operation)
    );
    let price = json!({ "invoiceId": id, "lineId": butter, "correction": { "unitPrice": "9,60" } });
    let corrected = invoke(address, "correct_invoice_line", &price).await;
    assert_eq!((corrected.status, corrected.json()), (200, Value::Null));

    let other = json!({
        "kind": "offer",
        "offerId": comptoir_example_data::offer_id::BEURRE_GROSSISTE,
    });
    let link = json!({ "invoiceId": id, "lineId": mascarpone, "link": other });
    let refused = invoke(address, "link_invoice_line", &link).await;
    let refused_by_the_operation = as_json(
        link_invoice_line_inner(
            &ports,
            invoice_id,
            line_id(&mascarpone),
            serde_json::from_value(other).expect("a link"),
        )
        .await,
    );
    assert_eq!(
        (refused.status, refused.json()),
        (422, refused_by_the_operation)
    );
    assert_eq!(refused.json()["kind"], json!("offer_of_another_supplier"));

    let used = json!({
        "name": "Beurre doux 82 %",
        "type": "ingredient",
        "unit": "gram",
        "packSize": { "value": "500", "unit": "gram" },
    });
    let creation = json!({ "invoiceId": id, "lineId": mascarpone, "article": used });
    let refused = invoke(address, "create_article_for_invoice_line", &creation).await;
    let refused_by_the_operation = as_json(
        create_article_for_invoice_line_inner(
            &ports,
            invoice_id,
            line_id(&mascarpone),
            serde_json::from_value(used).expect("an article"),
        )
        .await,
    );
    assert_eq!(
        (refused.status, refused.json()),
        (422, refused_by_the_operation)
    );
    assert_eq!(refused.json()["kind"], json!("article_name_already_used"));
    let created = json!({ "invoiceId": id, "lineId": mascarpone, "article": {
        "name": "Mascarpone 40 %",
        "type": "ingredient",
        "unit": "gram",
        "packSize": { "value": "500", "unit": "gram" },
    } });
    let created = invoke(address, "create_article_for_invoice_line", &created).await;
    assert_eq!((created.status, created.json()), (200, Value::Null));

    let unknown_line = uuid::Uuid::now_v7();
    let leave = json!({ "invoiceId": id, "lineId": unknown_line });
    let refused = invoke(address, "leave_invoice_line", &leave).await;
    let refused_by_the_operation =
        as_json(leave_invoice_line_inner(&ports, invoice_id, unknown_line).await);
    assert_eq!(
        (refused.status, refused.json()),
        (422, refused_by_the_operation)
    );
    let leave = json!({ "invoiceId": id, "lineId": mascarpone });
    let left = invoke(address, "leave_invoice_line", &leave).await;
    assert_eq!((left.status, left.json()), (200, Value::Null));

    let reviewed = invoke(address, "read_invoice", &of_the_invoice).await;
    assert_eq!(
        reviewed.json(),
        ex_2041_read_by_the_operation(&shell, &id).await
    );
    assert_eq!(reviewed.json()["title"], json!("Facture EX-2042"));

    let discarded = invoke(address, "discard_invoice", &of_the_invoice).await;
    assert_eq!((discarded.status, discarded.json()), (200, Value::Null));
    let again = invoke(address, "discard_invoice", &of_the_invoice).await;
    let opening = journeys::JourneysOpening;
    let again_by_the_operation = as_json(discard_invoice_inner(&ports, &opening, invoice_id).await);
    assert_eq!((again.status, again.json()), (422, again_by_the_operation));
    let gone = invoke(address, "read_invoice", &of_the_invoice).await;
    assert_eq!(gone.status, 422);
    assert_eq!(
        gone.json(),
        ex_2041_read_by_the_operation(&shell, &id).await
    );
}

/// CPT-29.17 AC5: what a line's price changes and the recording of EX-2041, asked over the
/// loopback, answer as their operations do: the butter's change, the milk's none, the recording
/// refused `lines_to_link` while the mascarpone is to link, then recorded once it is to create, and
/// refused `invoice_recorded` again.
#[tokio::test]
async fn cpt_29_17_ac5_what_a_line_changes_and_the_recording_asked_over_the_loopback_answer_as_their_operations_do()
 {
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_of_the_example_data_on_a_venue(folder.path()).await;
    let set = comptoir_example_data::example_data();
    let ex_2041 = comptoir_example_data::invoice_files()
        .into_iter()
        .find(|file| file.name == set.invoice_to_read.file_name)
        .expect("the file of EX-2041");
    let files = json!({ "files": [given_by_its_bytes("EX-2041.pdf", &ex_2041.bytes)] });
    let given = invoke(address, "read_invoice_files", &files).await;
    once_the_shell_has_read(&shell).await;
    let ids: Vec<String> =
        serde_json::from_value(given.json()).expect("the identifiers of the files given");
    let id = ids[0].clone();
    let invoice_id: uuid::Uuid = id.parse().expect("an identifier");
    let read = ex_2041_read_by_the_operation(&shell, &id).await;
    let line_of = |label: &str| -> String {
        read["lines"]
            .as_array()
            .expect("the lines")
            .iter()
            .find(|line| line["label"] == json!(label))
            .and_then(|line| line["id"].as_str().map(str::to_string))
            .expect("the line")
    };
    let line_id = |line: &str| -> uuid::Uuid { line.parse().expect("an identifier") };
    let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
    let venue = shell.venue.ports().await;
    let vat = comptoir_lib::venue::VatOfTheVenue(purchasing.unit);
    let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
    let counted_parts = ShownOn::kept_in(folder.path()).counted_parts;

    for label in ["BEURRE DX 82% PLQ 1KG", "LAIT ENTIER 1L"] {
        let line = line_of(label);
        let asked = json!({ "invoiceId": id, "lineId": line });
        let changed = invoke(address, "read_invoice_line_change", &asked).await;
        let by_the_operation = as_json(
            read_invoice_line_change_inner(&costs, &vat, invoice_id, line_id(&line), counted_parts)
                .await,
        );
        assert_eq!((changed.status, changed.json()), (200, by_the_operation));
    }
    let butter = json!({ "invoiceId": id, "lineId": line_of("BEURRE DX 82% PLQ 1KG") });
    let changed = invoke(address, "read_invoice_line_change", &butter).await;
    assert_eq!(changed.json()["recipesShown"], json!("7 recettes"));

    let of_the_invoice = json!({ "invoiceId": id });
    let refused = invoke(address, "record_invoice", &of_the_invoice).await;
    let refused_by_the_operation =
        as_json(record_invoice_inner(&purchasing, &vat, invoice_id).await);
    assert_eq!(
        (refused.status, refused.json()),
        (422, refused_by_the_operation)
    );
    assert_eq!(refused.json()["kind"], json!("lines_to_link"));
    assert_eq!(
        refused.json()["data"]["lineIds"],
        json!([line_of("MASCARPONE 500G")])
    );

    let created = json!({ "invoiceId": id, "lineId": line_of("MASCARPONE 500G"), "article": {
        "name": "Mascarpone 40 %",
        "type": "ingredient",
        "unit": "gram",
        "packSize": { "value": "500", "unit": "gram" },
    } });
    let created = invoke(address, "create_article_for_invoice_line", &created).await;
    assert_eq!((created.status, created.json()), (200, Value::Null));
    let recorded = invoke(address, "record_invoice", &of_the_invoice).await;
    assert_eq!(recorded.status, 200, "{}", recorded.body);
    assert_eq!(
        recorded.json()["said"],
        json!("2 prix enregistr\u{E9}s depuis la facture EX-2041")
    );
    let journal = shell.journal.ports().await.expect("the journal");
    let page = list_changes_inner(
        &journal,
        serde_json::from_value(json!({})).expect("a query"),
    )
    .await
    .expect("the changes");
    assert_eq!(recorded.json()["write"], json!(page.changes[0].write));
    let again = invoke(address, "record_invoice", &of_the_invoice).await;
    let again_by_the_operation = as_json(record_invoice_inner(&purchasing, &vat, invoice_id).await);
    assert_eq!((again.status, again.json()), (422, again_by_the_operation));
    assert_eq!(again.json()["kind"], json!("invoice_recorded"));
}

/// CPT-29.15 AC5: the spending of a period and of one supplier asked over the loopback answer as
/// their operations do, on the example data; an unknown supplier and a month not written as one
/// with their kinds.
#[tokio::test]
async fn cpt_29_15_ac5_the_commands_of_the_spending_asked_over_the_loopback_answer_as_their_operations_do()
 {
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_of_the_example_data_on(folder.path()).await;
    let laiterie = comptoir_example_data::supplier_id::LAITERIE;
    let unknown = uuid::Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00e8);
    let ports = shell.purchasing.ports().await;
    let venue = comptoir_lib::venue::VatOfTheVenue(ports.unit);
    let time = ports.station_time;
    let period = |word: &str| serde_json::from_value(json!(word)).expect("a period");

    let spending = invoke(
        address,
        "read_spending",
        &json!({ "month": null, "period": "month" }),
    )
    .await;
    let spending_by_the_operation =
        as_json(read_spending_inner(ports.unit, &venue, time, None, period("month")).await);
    let three = invoke(
        address,
        "read_spending",
        &json!({ "month": "2026-11", "period": "three_months" }),
    )
    .await;
    let three_by_the_operation = as_json(
        read_spending_inner(
            ports.unit,
            &venue,
            time,
            Some("2026-11".to_string()),
            period("three_months"),
        )
        .await,
    );
    let of_laiterie = invoke(
        address,
        "read_spending_of_supplier",
        &json!({ "supplierId": laiterie, "month": null, "period": "month" }),
    )
    .await;
    let of_laiterie_by_the_operation = as_json(
        read_spending_of_supplier_inner(ports.unit, &venue, time, laiterie, None, period("month"))
            .await,
    );
    let of_unknown = invoke(
        address,
        "read_spending_of_supplier",
        &json!({ "supplierId": unknown, "month": null, "period": "month" }),
    )
    .await;
    let of_unknown_by_the_operation = as_json(
        read_spending_of_supplier_inner(ports.unit, &venue, time, unknown, None, period("month"))
            .await,
    );
    let not_a_month = invoke(
        address,
        "read_spending",
        &json!({ "month": "novembre", "period": "month" }),
    )
    .await;

    assert_eq!(
        (spending.status, spending.json()),
        (200, spending_by_the_operation)
    );
    assert_eq!(spending.json()["totalShown"], json!("561,30\u{A0}\u{20AC}"));
    assert_eq!((three.status, three.json()), (200, three_by_the_operation));
    assert_eq!(three.json()["period"], json!("three_months"));
    assert_eq!(
        (of_laiterie.status, of_laiterie.json()),
        (200, of_laiterie_by_the_operation)
    );
    assert_eq!(of_laiterie.json()["name"], json!("Laiterie exemple"));
    assert_eq!(
        (of_unknown.status, of_unknown.json()),
        (422, of_unknown_by_the_operation)
    );
    assert_eq!(of_unknown.json()["kind"], json!("unknown_supplier"));
    assert_eq!(not_a_month.status, 422);
    assert_eq!(not_a_month.json()["kind"], json!("invalid_input"));
    assert_eq!(not_a_month.json()["data"]["field"], json!("month"));
}

/// The forecast as its operations read it on the shell's own states, as JSON: `$body` with
/// `$ports`.
macro_rules! on_the_forecast {
    ($shell:expr, |$ports:ident| $body:expr) => {
        comptoir_lib::forecast_ports!(
            $shell.purchasing,
            $shell.recipes,
            $shell.venue,
            $shell.forecast,
            |$ports| $body
        )
    };
}

/// CPT-27.21 AC5: each command of the forecast, its sales and its calendar asked over the
/// loopback answers as its operation does, on the example data with its forecast: a read as the
/// operation reads, a write as the read after it, a refusal with the kind, the message and the
/// field of the operation's.
#[tokio::test]
async fn cpt_27_21_ac5_each_command_of_the_forecast_asked_over_the_loopback_answers_as_its_operation_does()
 {
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_of_the_example_data_on_a_venue(folder.path()).await;
    let salon = comptoir_example_data::forecast_id::sale(1);
    let market = comptoir_example_data::forecast_id::sale(2);
    let gouters = comptoir_example_data::forecast_id::sale(4);

    let forecast = invoke(address, "read_forecast", &json!({})).await;
    let forecast_read = on_the_forecast!(shell, |ports| as_json(
        read_forecast_inner(&ports, None).await
    ));
    let started_again = invoke(address, "start_forecast", &json!({ "firstMonth": null })).await;
    let started_again_by_the_operation = on_the_forecast!(shell, |ports| as_json(
        start_forecast_inner(&ports, None).await
    ));
    let changed = invoke(
        address,
        "change_forecast",
        &json!({ "change": { "contributionRate": "14" } }),
    )
    .await;
    let changed_read = on_the_forecast!(shell, |ports| as_json(
        read_forecast_inner(&ports, None).await
    ));
    let listed = invoke(address, "list_forecast_sales", &json!({})).await;
    let listed_read = on_the_forecast!(shell, |ports| as_json(
        list_forecast_sales_inner(&ports, None).await
    ));
    let the_salon = invoke(address, "read_forecast_sale", &json!({ "id": salon })).await;
    let the_salon_read = on_the_forecast!(shell, |ports| as_json(
        read_forecast_sale_inner(&ports, salon, None).await
    ));
    let added = invoke(
        address,
        "add_forecast_sale",
        &json!({ "addition": {
            "name": "Traiteur exemple",
            "channelId": comptoir_example_data::channel_id::SALON_DE_THE,
            "way": {
                "kind": "amount_over_the_year",
                "amount": "1200",
                "shares": [
                    "0", "10", "10", "10", "10", "10", "10", "10", "10", "10", "5", "5"
                ],
                "hoursPer100Euros": "1",
                "lastYearShares": null,
            },
            "source": "estimated",
            "note": null,
            "lastYear": null,
        } }),
    )
    .await;
    let added_id: uuid::Uuid =
        serde_json::from_value(added.json()["sale"]["id"].clone()).expect("its identifier");
    let added_read = on_the_forecast!(shell, |ports| (
        as_json(list_forecast_sales_inner(&ports, None).await),
        as_json(read_forecast_sale_inner(&ports, added_id, None).await),
    ));
    let renamed = invoke(
        address,
        "change_forecast_sale",
        &json!({ "id": added_id, "change": { "name": "Traiteur deux exemple" } }),
    )
    .await;
    let renamed_read = on_the_forecast!(shell, |ports| as_json(
        read_forecast_sale_inner(&ports, added_id, None).await
    ));
    let switched = invoke(
        address,
        "switch_forecast_market",
        &json!({ "id": market, "to": "one_amount" }),
    )
    .await;
    let switched_read = on_the_forecast!(shell, |ports| as_json(
        read_forecast_sale_inner(&ports, market, None).await
    ));
    let deleted = invoke(address, "delete_forecast_sale", &json!({ "id": gouters })).await;
    let deleted_read = on_the_forecast!(shell, |ports| as_json(
        list_forecast_sales_inner(&ports, None).await
    ));
    let calendar = invoke(address, "read_calendar", &json!({})).await;
    let calendar_read = on_the_forecast!(shell, |ports| as_json(
        read_calendar_inner(&ports, None).await
    ));
    let thirty_two = invoke(
        address,
        "change_calendar_month",
        &json!({ "month": "2027-08", "change": { "days": "32", "season": "summer" } }),
    )
    .await;
    let thirty_two_by_the_operation = on_the_forecast!(shell, |ports| as_json(
        change_calendar_month_inner(
            &ports,
            "2027-08".to_string(),
            serde_json::from_value(json!({ "days": "32", "season": "summer" })).expect("a change"),
        )
        .await
    ));

    assert_eq!((forecast.status, forecast.json()), (200, forecast_read));
    assert_eq!(
        (started_again.status, started_again.json()),
        (422, started_again_by_the_operation)
    );
    assert_eq!(
        started_again.json()["kind"],
        json!("forecast_already_started")
    );
    assert_eq!((changed.status, changed.json()), (200, changed_read));
    assert_eq!(changed.json()["contributionRate"], json!("14"));
    assert_eq!((listed.status, listed.json()), (200, listed_read));
    assert_eq!((the_salon.status, the_salon.json()), (200, the_salon_read));
    assert_eq!(
        (
            added.status,
            added.json()["sales"].clone(),
            added.json()["sale"].clone()
        ),
        (200, added_read.0, added_read.1)
    );
    assert_eq!(
        (renamed.status, renamed.json()["sale"].clone()),
        (200, renamed_read)
    );
    assert_eq!(
        (switched.status, switched.json()["sale"].clone()),
        (200, switched_read)
    );
    assert_eq!(switched.json()["sale"]["way"]["asOneAmount"], json!(true));
    assert_eq!((deleted.status, deleted.json()), (200, deleted_read));
    assert_eq!((calendar.status, calendar.json()), (200, calendar_read));
    assert_eq!(
        (thirty_two.status, thirty_two.json()),
        (422, thirty_two_by_the_operation)
    );
    assert_eq!(thirty_two.json()["data"], json!({ "field": "days" }));
}

/// CPT-27.22 AC5: each command of the charges and the staff asked over the loopback answers as
/// its operation does, on the example data with its forecast: a read as the operation reads, a
/// write as the read after it, a refusal with the kind, the message and the field of the
/// operation's.
#[tokio::test]
async fn cpt_27_22_ac5_each_command_of_the_charges_asked_over_the_loopback_answers_as_its_operation_does()
 {
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_of_the_example_data_on_a_venue(folder.path()).await;
    let rent = comptoir_example_data::forecast_id::charge(1);
    let insurance = comptoir_example_data::forecast_id::charge(3);
    let change = comptoir_example_data::forecast_id::charge_change(1);
    let summer_help = comptoir_example_data::forecast_id::staff(1);

    let listed = invoke(address, "list_forecast_charges", &json!({})).await;
    let listed_read = on_the_forecast!(shell, |ports| as_json(
        list_forecast_charges_inner(&ports, None).await
    ));
    let the_rent = invoke(address, "read_forecast_charge", &json!({ "id": rent })).await;
    let the_rent_read = on_the_forecast!(shell, |ports| as_json(
        read_forecast_charge_inner(&ports, rent, None).await
    ));
    let removed = invoke(
        address,
        "remove_charge_change",
        &json!({ "chargeId": rent, "changeId": change }),
    )
    .await;
    let removed_read = on_the_forecast!(shell, |ports| as_json(
        read_forecast_charge_inner(&ports, rent, None).await
    ));
    let added_change = invoke(
        address,
        "add_charge_change",
        &json!({ "chargeId": rent, "change": { "from": "2029-01", "amount": "450" } }),
    )
    .await;
    let twice = invoke(
        address,
        "add_charge_change",
        &json!({ "chargeId": rent, "change": { "from": "2029-01", "amount": "480" } }),
    )
    .await;
    let twice_by_the_operation = on_the_forecast!(shell, |ports| as_json(
        add_charge_change_inner(
            &ports,
            rent,
            serde_json::from_value(json!({ "from": "2029-01", "amount": "480" }))
                .expect("a change"),
        )
        .await
    ));
    let added = invoke(
        address,
        "add_forecast_charge",
        &json!({ "addition": {
            "name": "Ramonage exemple",
            "kind": { "kind": "start", "amount": "90", "isACharge": true },
            "source": "quote",
            "note": null,
        } }),
    )
    .await;
    let added_id: uuid::Uuid =
        serde_json::from_value(added.json()["charge"]["id"].clone()).expect("its identifier");
    let added_read = on_the_forecast!(shell, |ports| as_json(
        read_forecast_charge_inner(&ports, added_id, None).await
    ));
    let changed = invoke(
        address,
        "change_forecast_charge",
        &json!({ "id": added_id, "change": { "note": "Devis exemple" } }),
    )
    .await;
    let changed_read = on_the_forecast!(shell, |ports| as_json(
        read_forecast_charge_inner(&ports, added_id, None).await
    ));
    let deleted = invoke(
        address,
        "delete_forecast_charge",
        &json!({ "id": insurance }),
    )
    .await;
    let deleted_read = on_the_forecast!(shell, |ports| as_json(
        list_forecast_charges_inner(&ports, None).await
    ));
    let member = invoke(address, "read_staff_member", &json!({ "id": summer_help })).await;
    let member_read = on_the_forecast!(shell, |ports| as_json(
        read_staff_member_inner(&ports, summer_help, None).await
    ));
    let added_member = invoke(
        address,
        "add_staff_member",
        &json!({ "addition": {
            "name": "Aide exemple",
            "description": null,
            "hourlyCost": "16",
            "hours": ["0", "0", "0", "0", "0", "0", "10", "10", "0", "0", "0", "0"],
            "source": "estimated",
            "note": null,
        } }),
    )
    .await;
    let member_id: uuid::Uuid = serde_json::from_value(added_member.json()["member"]["id"].clone())
        .expect("its identifier");
    let changed_member = invoke(
        address,
        "change_staff_member",
        &json!({ "id": member_id, "change": { "hourlyCost": "17" } }),
    )
    .await;
    let changed_member_read = on_the_forecast!(shell, |ports| as_json(
        read_staff_member_inner(&ports, member_id, None).await
    ));
    let deleted_member = invoke(address, "delete_staff_member", &json!({ "id": member_id })).await;
    let deleted_member_read = on_the_forecast!(shell, |ports| as_json(
        list_forecast_charges_inner(&ports, None).await
    ));
    let unknown = invoke(address, "read_staff_member", &json!({ "id": rent })).await;
    let unknown_by_the_operation = on_the_forecast!(shell, |ports| as_json(
        read_staff_member_inner(&ports, rent, None).await
    ));
    let not_a_rate = invoke(
        address,
        "change_forecast_charge",
        &json!({ "id": rent, "change": { "vatRate": "beaucoup" } }),
    )
    .await;
    let not_a_rate_by_the_operation = on_the_forecast!(shell, |ports| as_json(
        change_forecast_charge_inner(
            &ports,
            rent,
            serde_json::from_value(json!({ "vatRate": "beaucoup" })).expect("a change"),
        )
        .await
    ));
    let not_kept = on_the_forecast!(shell, |ports| as_json(
        add_forecast_charge_inner(
            &ports,
            serde_json::from_value(json!({
                "name": "Autre exemple",
                "kind": { "kind": "start", "amount": "-1", "isACharge": false },
                "source": "quote",
                "note": null,
            }))
            .expect("an addition"),
        )
        .await
    ));
    let member_refused = on_the_forecast!(shell, |ports| as_json(
        add_staff_member_inner(
            &ports,
            serde_json::from_value(json!({
                "name": "Renfort d'\u{E9}t\u{E9}",
                "description": null,
                "hourlyCost": "16",
                "hours": ["0", "0", "0", "0", "0", "0", "0", "0", "0", "0", "0", "0"],
                "source": "estimated",
                "note": null,
            }))
            .expect("an addition"),
        )
        .await
    ));
    let member_renamed = on_the_forecast!(shell, |ports| as_json(
        change_staff_member_inner(
            &ports,
            summer_help,
            serde_json::from_value(json!({ "name": "Renfort exemple" })).expect("a change"),
        )
        .await
    ));
    let charges_after = on_the_forecast!(shell, |ports| as_json(
        list_forecast_charges_inner(&ports, None).await
    ));
    let removed_again = on_the_forecast!(shell, |ports| as_json(
        remove_charge_change_inner(&ports, rent, change).await
    ));
    let deleted_twice = on_the_forecast!(shell, |ports| as_json(
        delete_forecast_charge_inner(&ports, insurance).await
    ));
    let member_deleted_twice = on_the_forecast!(shell, |ports| as_json(
        delete_staff_member_inner(&ports, member_id).await
    ));

    assert_eq!((listed.status, listed.json()), (200, listed_read));
    assert_eq!((the_rent.status, the_rent.json()), (200, the_rent_read));
    assert_eq!(
        (removed.status, removed.json()["charge"].clone()),
        (200, removed_read)
    );
    assert_eq!(added_change.status, 200);
    assert_eq!((twice.status, twice.json()), (422, twice_by_the_operation));
    assert_eq!(twice.json()["kind"], json!("month_already_changed"));
    assert_eq!(
        (added.status, added.json()["charge"].clone()),
        (200, added_read)
    );
    assert_eq!(
        (changed.status, changed.json()["charge"].clone()),
        (200, changed_read)
    );
    assert_eq!(changed.json()["charge"]["note"], json!("Devis exemple"));
    assert_eq!((deleted.status, deleted.json()), (200, deleted_read));
    assert_eq!((member.status, member.json()), (200, member_read));
    assert_eq!(added_member.status, 200);
    assert_eq!(
        (
            changed_member.status,
            changed_member.json()["member"].clone()
        ),
        (200, changed_member_read)
    );
    assert_eq!(
        (deleted_member.status, deleted_member.json()),
        (200, deleted_member_read)
    );
    assert_eq!(
        (unknown.status, unknown.json()),
        (422, unknown_by_the_operation)
    );
    assert_eq!(unknown.json()["kind"], json!("unknown_staff_member"));
    assert_eq!(
        (not_a_rate.status, not_a_rate.json()),
        (422, not_a_rate_by_the_operation)
    );
    assert_eq!(not_a_rate.json()["data"]["field"], json!("vatRate"));
    assert_eq!(not_kept["kind"], json!("invalid_amount"));
    assert_eq!(not_kept["data"]["field"], json!("amount"));
    assert_eq!(member_refused["kind"], json!("name_taken"));
    assert_eq!(member_renamed["member"]["name"], json!("Renfort exemple"));
    assert!(charges_after["staff"]["rows"].is_array());
    assert_eq!(removed_again["kind"], json!("unknown_change"));
    assert_eq!(deleted_twice["kind"], json!("unknown_charge"));
    assert_eq!(member_deleted_twice["kind"], json!("unknown_staff_member"));
}

/// CPT-27.32 AC5: each command of the investments and the financing asked over the loopback
/// answers as its operation does, on the example data with its forecast: a read as the operation
/// reads, a write as the read after it, a refusal with the kind, the message and the field of the
/// operation's.
#[tokio::test]
async fn cpt_27_32_ac5_each_command_of_the_investments_and_the_financing_asked_over_the_loopback_answers_as_its_operation_does()
 {
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_of_the_example_data_on_a_venue(folder.path()).await;
    let machine = comptoir_example_data::forecast_id::investment(3);
    let laptop = comptoir_example_data::forecast_id::investment(9);
    let bank = comptoir_example_data::forecast_id::loan(1);
    let aid = comptoir_example_data::forecast_id::aid(1);

    let listed = invoke(address, "list_investments", &json!({})).await;
    let listed_read = on_the_forecast!(shell, |ports| as_json(
        list_investments_inner(&ports, None).await
    ));
    let the_machine = invoke(address, "read_investment", &json!({ "id": machine })).await;
    let the_machine_read = on_the_forecast!(shell, |ports| as_json(
        read_investment_inner(&ports, machine, None).await
    ));
    let added = invoke(
        address,
        "add_investment",
        &json!({ "addition": {
            "name": "Batteur exemple", "category": "Mat\u{E9}riel", "low": "300", "kept": "450",
            "high": "600", "source": "quote", "note": null, "depreciationYears": 5,
            "vatRate": null,
        } }),
    )
    .await;
    let added_id: uuid::Uuid =
        serde_json::from_value(added.json()["investment"]["id"].clone()).expect("its identifier");
    let added_read = on_the_forecast!(shell, |ports| as_json(
        read_investment_inner(&ports, added_id, None).await
    ));
    let changed = invoke(
        address,
        "change_investment",
        &json!({ "id": added_id, "change": { "note": "Devis exemple" } }),
    )
    .await;
    let changed_read = on_the_forecast!(shell, |ports| as_json(
        read_investment_inner(&ports, added_id, None).await
    ));
    let deleted = invoke(address, "delete_investment", &json!({ "id": laptop })).await;
    let deleted_read = on_the_forecast!(shell, |ports| as_json(
        list_investments_inner(&ports, None).await
    ));
    let no_year = invoke(
        address,
        "change_investment",
        &json!({ "id": machine, "change": { "depreciationYears": 0 } }),
    )
    .await;
    let no_year_by_the_operation = on_the_forecast!(shell, |ports| as_json(
        change_investment_inner(
            &ports,
            machine,
            serde_json::from_value(json!({ "depreciationYears": 0 })).expect("a change"),
        )
        .await
    ));
    let financing = invoke(address, "read_financing", &json!({})).await;
    let financing_read = on_the_forecast!(shell, |ports| as_json(
        read_financing_inner(&ports, None).await
    ));
    let the_bank = invoke(address, "read_loan", &json!({ "id": bank })).await;
    let the_bank_read = on_the_forecast!(shell, |ports| as_json(
        read_loan_inner(&ports, bank, None).await
    ));
    let own = invoke(
        address,
        "change_own_contribution",
        &json!({ "amount": "9000" }),
    )
    .await;
    let own_read = on_the_forecast!(shell, |ports| as_json(
        read_financing_inner(&ports, None).await
    ));
    let loan_added = invoke(
        address,
        "add_loan",
        &json!({ "addition": {
            "name": "Cr\u{E9}dit exemple", "amount": "6000", "yearlyRate": "3", "months": 36,
            "deferral": 0, "source": "quote", "note": null,
        } }),
    )
    .await;
    let loan_id: uuid::Uuid =
        serde_json::from_value(loan_added.json()["loan"]["id"].clone()).expect("its identifier");
    let loan_changed = invoke(
        address,
        "change_loan",
        &json!({ "id": loan_id, "change": { "deferral": 3 } }),
    )
    .await;
    let loan_changed_read = on_the_forecast!(shell, |ports| as_json(
        read_loan_inner(&ports, loan_id, None).await
    ));
    let no_month = invoke(
        address,
        "change_loan",
        &json!({ "id": loan_id, "change": { "months": 0 } }),
    )
    .await;
    let no_month_by_the_operation = on_the_forecast!(shell, |ports| as_json(
        change_loan_inner(
            &ports,
            loan_id,
            serde_json::from_value(json!({ "months": 0 })).expect("a change"),
        )
        .await
    ));
    let loan_deleted = invoke(address, "delete_loan", &json!({ "id": loan_id })).await;
    let loan_deleted_read = on_the_forecast!(shell, |ports| as_json(
        read_financing_inner(&ports, None).await
    ));
    let aid_added = invoke(
        address,
        "add_aid",
        &json!({ "addition": {
            "name": "Aide exemple", "amount": "500", "month": "2027-09",
            "source": "estimated", "note": null,
        } }),
    )
    .await;
    let aid_changed = invoke(
        address,
        "change_aid",
        &json!({ "id": aid, "change": { "amount": "1800" } }),
    )
    .await;
    let aid_changed_read = on_the_forecast!(shell, |ports| as_json(
        read_financing_inner(&ports, None).await
    ));
    let aid_deleted = invoke(address, "delete_aid", &json!({ "id": aid })).await;
    let aid_deleted_read = on_the_forecast!(shell, |ports| as_json(
        read_financing_inner(&ports, None).await
    ));
    let unknown = invoke(address, "read_loan", &json!({ "id": machine })).await;
    let unknown_by_the_operation = on_the_forecast!(shell, |ports| as_json(
        read_loan_inner(&ports, machine, None).await
    ));
    let investment_refused = on_the_forecast!(shell, |ports| as_json(
        add_investment_inner(
            &ports,
            serde_json::from_value(json!({
                "name": "Lave-vaisselle", "category": "Mat\u{E9}riel", "low": "1", "kept": "1",
                "high": "1", "source": "quote", "note": null, "depreciationYears": null,
                "vatRate": null,
            }))
            .expect("an addition"),
        )
        .await
    ));
    let loan_refused = on_the_forecast!(shell, |ports| as_json(
        add_loan_inner(
            &ports,
            serde_json::from_value(json!({
                "name": "Autre exemple", "amount": "-1", "yearlyRate": "3", "months": 12,
                "deferral": 0, "source": "quote", "note": null,
            }))
            .expect("an addition"),
        )
        .await
    ));
    let aid_refused = on_the_forecast!(shell, |ports| as_json(
        add_aid_inner(
            &ports,
            serde_json::from_value(json!({
                "name": "Autre exemple", "amount": "100", "month": "2026-12",
                "source": "quote", "note": null,
            }))
            .expect("an addition"),
        )
        .await
    ));
    let aid_renamed = on_the_forecast!(shell, |ports| as_json(
        change_aid_inner(
            &ports,
            aid,
            serde_json::from_value(json!({ "name": "Autre exemple" })).expect("a change"),
        )
        .await
    ));
    let loan_deleted_twice = on_the_forecast!(shell, |ports| as_json(
        delete_loan_inner(&ports, loan_id).await
    ));
    let investment_deleted_twice = on_the_forecast!(shell, |ports| as_json(
        delete_investment_inner(&ports, laptop).await
    ));
    let aid_deleted_twice =
        on_the_forecast!(shell, |ports| as_json(delete_aid_inner(&ports, aid).await));

    assert_eq!((listed.status, listed.json()), (200, listed_read));
    assert_eq!(
        (the_machine.status, the_machine.json()),
        (200, the_machine_read)
    );
    assert_eq!(
        (added.status, added.json()["investment"].clone()),
        (200, added_read)
    );
    assert_eq!(
        (changed.status, changed.json()["investment"].clone()),
        (200, changed_read)
    );
    assert_eq!(changed.json()["investment"]["note"], json!("Devis exemple"));
    assert_eq!((deleted.status, deleted.json()), (200, deleted_read));
    assert_eq!(
        (no_year.status, no_year.json()),
        (422, no_year_by_the_operation)
    );
    assert_eq!(no_year.json()["kind"], json!("invalid_depreciation"));
    assert_eq!((financing.status, financing.json()), (200, financing_read));
    assert_eq!((the_bank.status, the_bank.json()), (200, the_bank_read));
    assert_eq!((own.status, own.json()), (200, own_read));
    assert_eq!(loan_added.status, 200);
    assert_eq!(
        (loan_changed.status, loan_changed.json()["loan"].clone()),
        (200, loan_changed_read)
    );
    assert_eq!(
        (no_month.status, no_month.json()),
        (422, no_month_by_the_operation)
    );
    assert_eq!(no_month.json()["data"], json!({ "field": "months" }));
    assert_eq!(
        (loan_deleted.status, loan_deleted.json()),
        (200, loan_deleted_read)
    );
    assert_eq!(aid_added.status, 200);
    assert_eq!(
        (aid_changed.status, aid_changed.json()),
        (200, aid_changed_read)
    );
    assert_eq!(
        (aid_deleted.status, aid_deleted.json()),
        (200, aid_deleted_read)
    );
    assert_eq!(
        (unknown.status, unknown.json()),
        (422, unknown_by_the_operation)
    );
    assert_eq!(unknown.json()["kind"], json!("unknown_financing"));
    assert_eq!(investment_refused["kind"], json!("name_taken"));
    assert_eq!(loan_refused["data"]["field"], json!("amount"));
    assert_eq!(aid_refused["kind"], json!("invalid_month"));
    assert_eq!(aid_renamed["kind"], json!("unknown_financing"));
    assert_eq!(loan_deleted_twice["kind"], json!("unknown_financing"));
    assert_eq!(
        investment_deleted_twice["kind"],
        json!("unknown_investment")
    );
    assert_eq!(aid_deleted_twice["kind"], json!("unknown_financing"));
}

/// CPT-27.23 AC1 to AC4: the summary, the year, the cash plan and the three years asked over the
/// loopback answer as their operations do, on the example data with its forecast at a venue
/// subject to VAT: the statement said "hors taxes", the VAT paid back in the cash plan.
#[tokio::test]
async fn cpt_27_23_ac1_to_ac4_the_forecast_computed_asked_over_the_loopback_answers_as_its_operations_do()
 {
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_of_the_example_data_on_a_venue(folder.path()).await;

    let summary = invoke(address, "read_forecast_summary", &json!({})).await;
    let summary_read = on_the_forecast!(shell, |ports| as_json(
        read_forecast_summary_inner(&ports, None).await
    ));
    let year = invoke(address, "read_forecast_year", &json!({})).await;
    let year_read = on_the_forecast!(shell, |ports| as_json(
        read_forecast_year_inner(&ports, None).await
    ));
    let cash = invoke(address, "read_forecast_cash", &json!({})).await;
    let cash_read = on_the_forecast!(shell, |ports| as_json(
        read_forecast_cash_inner(&ports, None).await
    ));
    let years = invoke(address, "read_forecast_three_years", &json!({})).await;
    let years_read = on_the_forecast!(shell, |ports| as_json(
        read_forecast_three_years_inner(&ports, None).await
    ));

    assert_eq!(
        (summary.status, summary.json()),
        (200, summary_read.clone())
    );
    assert_eq!((year.status, year.json()), (200, year_read.clone()));
    assert_eq!((cash.status, cash.json()), (200, cash_read.clone()));
    assert_eq!((years.status, years.json()), (200, years_read.clone()));
    assert_eq!(
        summary_read["statement"]["subtitle"],
        json!("en euros, hors taxes")
    );
    assert_eq!(year_read["toolbar"]["title"], json!("L'ann\u{E9}e 2027"));
    assert!(
        (cash_read["table"]["rows"]
            .as_array()
            .expect("its rows")
            .iter())
        .any(|row| row["label"] == json!("TVA revers\u{E9}e")),
        "{cash_read}"
    );
    assert_eq!(
        years_read["table"]["columns"],
        json!(["2027", "2028", "2029"])
    );
}

/// CPT-27.24 AC5: the scenarios, a scenario, the sensitivity and the summary of a scenario asked
/// over the loopback answer as their operations do; a change removed answers the scenario as it
/// reads after, and a refusal is the typed error.
#[tokio::test]
async fn cpt_27_24_ac5_the_scenarios_asked_over_the_loopback_answer_as_their_operations_do() {
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_of_the_example_data_on_a_venue(folder.path()).await;
    let prudent = forecast_id::scenario(1);

    let listed = invoke(address, "list_scenarios", &json!({})).await;
    let listed_read = on_the_forecast!(shell, |ports| as_json(list_scenarios_inner(&ports).await));
    let scenario = invoke(address, "read_scenario", &json!({ "id": prudent })).await;
    let scenario_read = on_the_forecast!(shell, |ports| as_json(
        read_scenario_inner(&ports, prudent).await
    ));
    let summary = invoke(
        address,
        "read_forecast_summary",
        &json!({ "scenario": prudent }),
    )
    .await;
    let summary_read = on_the_forecast!(shell, |ports| as_json(
        read_forecast_summary_inner(&ports, Some(prudent)).await
    ));
    let sensitivity = invoke(address, "read_sensitivity", &json!({})).await;
    let sensitivity_read =
        on_the_forecast!(shell, |ports| as_json(read_sensitivity_inner(&ports).await));

    assert_eq!((listed.status, listed.json()), (200, listed_read));
    assert_eq!((scenario.status, scenario.json()), (200, scenario_read));
    assert_eq!(
        (summary.status, summary.json()),
        (200, summary_read.clone())
    );
    assert_eq!(
        summary_read["toolbar"]["subtitle"],
        json!("La premi\u{E8}re ann\u{E9}e, sc\u{E9}nario Prudent")
    );
    assert_eq!(
        (sensitivity.status, sensitivity.json()),
        (200, sensitivity_read)
    );

    let removed = invoke(
        address,
        "remove_scenario_change",
        &json!({ "scenarioId": prudent, "changeId": forecast_id::scenario_change(2) }),
    )
    .await;
    let after = on_the_forecast!(shell, |ports| as_json(
        read_scenario_inner(&ports, prudent).await
    ));
    assert_eq!((removed.status, removed.json()), (200, after));

    let taken = invoke(address, "create_scenario", &json!({ "name": "Ambitieux" })).await;
    assert_eq!(taken.status, 422);
    assert_eq!(taken.json()["kind"], json!("name_taken"));
    let unknown = invoke(
        address,
        "read_forecast_year",
        &json!({ "scenario": Uuid::nil() }),
    )
    .await;
    assert_eq!(
        (unknown.status, unknown.json()["kind"].clone()),
        (422, json!("unknown_scenario"))
    );
}

/// CPT-27.14: the base chosen on Scénarios and what a change can set, asked over the loopback,
/// answer as their operations do.
#[tokio::test]
async fn cpt_27_14_the_base_and_the_choices_asked_over_the_loopback_answer_as_their_operations_do()
{
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_of_the_example_data_on_a_venue(folder.path()).await;

    let base = invoke(address, "read_base_scenario", &json!({})).await;
    let base_read = on_the_forecast!(shell, |ports| as_json(
        read_base_scenario_inner(&ports).await
    ));
    let choices = invoke(address, "list_scenario_choices", &json!({})).await;
    let choices_read = on_the_forecast!(shell, |ports| as_json(
        list_scenario_choices_inner(&ports).await
    ));

    assert_eq!((base.status, base.json()), (200, base_read.clone()));
    assert_eq!(
        (choices.status, choices.json()),
        (200, choices_read.clone())
    );
    assert_eq!(base_read["changes"]["subtitle"], json!("aucun changement"));
    assert_eq!(
        choices_read["subjects"][0]["title"],
        json!("Toutes les ventes")
    );
}

/// What the sheet of the export checks as it opens: the keys of `of` (`parts` or `pages`) and the
/// scenarios, as the interface sends them.
fn checked_by_default(shown: &Value, of: &str) -> Value {
    let checked = |list: &str, key: &str| -> Vec<Value> {
        shown[list]
            .as_array()
            .expect("a list")
            .iter()
            .filter(|item| item["checked"] == json!(true))
            .map(|item| item[key].clone())
            .collect()
    };
    json!({ of: checked(of, "key"), "scenarios": checked("scenarios", "id") })
}

/// CPT-27.31: the shell has no save dialog; the workbook and the dossier asked over the loopback
/// are written under the names the core offers in the folder of the exports of its data folder,
/// which a journey reads, each answered `written` with its file.
#[tokio::test]
async fn cpt_27_31_the_exports_asked_over_the_loopback_are_written_in_the_folder_of_the_exports() {
    let folder = TempDir::new().expect("a temporary folder");
    let (_shell, address) = shell_of_the_example_data_on_a_venue(folder.path()).await;
    let shown = invoke(address, "read_forecast_export", &json!({}))
        .await
        .json();
    let exports = folder.path().join(journeys::EXPORTS_FOLDER);

    let workbook = invoke(
        address,
        "export_forecast_workbook",
        &json!({ "choice": checked_by_default(&shown, "parts") }),
    )
    .await;
    let dossier = invoke(
        address,
        "export_forecast_dossier",
        &json!({ "choice": checked_by_default(&shown, "pages") }),
    )
    .await;

    for (answer, extension, magic) in [
        (&workbook, "xlsx", &b"PK"[..]),
        (&dossier, "pdf", &b"%PDF"[..]),
    ] {
        assert_eq!(answer.status, 200, "{}", answer.body);
        let answered = answer.json();
        assert_eq!(answered["outcome"], json!("written"));
        let file = Path::new(answered["file"].as_str().expect("the file written"));
        assert_eq!(file.parent(), Some(exports.as_path()));
        assert_eq!(file.extension().and_then(|e| e.to_str()), Some(extension));
        let bytes = std::fs::read(file).expect("the file is written");
        assert!(
            bytes.starts_with(magic),
            "{} is not a {extension}",
            file.display()
        );
    }
}

/// The dialogs of a save, for `save_document_inner`: the folder the person chooses, or none when
/// the save dialog is cancelled, and what the dialog that ends it says.
struct ChosenFolder {
    folder: Option<std::path::PathBuf>,
    said: std::sync::Mutex<Vec<String>>,
}

impl comptoir_lib::export::ExportDialogs for ChosenFolder {
    async fn ask_destination(
        &self,
        _file: &comptoir_lib::export::SavedFile,
        suggested: &str,
    ) -> Option<std::path::PathBuf> {
        self.folder.as_ref().map(|folder| folder.join(suggested))
    }

    fn say(&self, file: &comptoir_lib::export::SavedFile, said: &comptoir_lib::export::ExportSaid) {
        self.said
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(said.title(file).to_string());
    }
}

/// A one-page PDF written by the core's engine (an example).
fn a_pdf_the_core_wrote() -> Vec<u8> {
    let date = comptoir_typeset::Date::new(2026, 11, 30).expect("a date");
    comptoir_typeset::typeset("= Affiche exemple", &serde_json::Map::new(), &[], date)
        .expect("the example is typeset")
}

/// The poster held by the shell's core, as a sheet "Imprimer" finds it (an example).
fn the_poster_held(shell: &Shell, pdf: &[u8]) -> Uuid {
    shell
        .documents
        .hold(comptoir_lib::printing::WrittenDocument {
            file_name: "Allerg\u{E8}nes, Tartelette citron meringu\u{E9}e.pdf".to_string(),
            pdf: pdf.to_vec(),
        })
}

/// CPT-26.20 AC3: saved with the name proposed in the folder chosen, the document is written there
/// whole, and said done; the save dialog cancelled, nothing is written nor said, and the answer
/// says it was cancelled.
#[tokio::test]
async fn cpt_26_20_ac3_a_document_is_saved_whole_in_the_folder_chosen_or_nothing_when_cancelled() {
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, _address) = shell_on(folder.path()).await;
    let pdf = a_pdf_the_core_wrote();
    let poster = the_poster_held(&shell, &pdf);
    let chosen = folder.path().join("chosen");
    std::fs::create_dir_all(&chosen).expect("the folder chosen");

    let saving = ChosenFolder {
        folder: Some(chosen.clone()),
        said: std::sync::Mutex::default(),
    };
    let saved = comptoir_lib::commands::save_document_inner(&shell.documents, &saving, poster)
        .await
        .expect("saved");
    let file = chosen.join("Allerg\u{E8}nes, Tartelette citron meringu\u{E9}e.pdf");
    assert_eq!(
        serde_json::to_value(&saved).expect("the wire form"),
        json!({ "outcome": "written", "file": file.to_string_lossy() })
    );
    assert_eq!(std::fs::read(&file).expect("the file"), pdf);
    let left: Vec<_> = std::fs::read_dir(&chosen)
        .expect("the folder")
        .map(|entry| entry.expect("an entry").file_name())
        .collect();
    assert_eq!(left.len(), 1, "{left:?}");
    assert_eq!(
        *saving.said.lock().expect("said"),
        ["Le PDF est enregistr\u{E9}."]
    );

    let cancelling = ChosenFolder {
        folder: None,
        said: std::sync::Mutex::default(),
    };
    let cancelled =
        comptoir_lib::commands::save_document_inner(&shell.documents, &cancelling, poster)
            .await
            .expect("cancelled");
    assert_eq!(
        serde_json::to_value(&cancelled).expect("the wire form"),
        json!({ "outcome": "cancelled" })
    );
    assert!(cancelling.said.lock().expect("said").is_empty());
    assert_eq!(std::fs::read_dir(&chosen).expect("the folder").count(), 1);
}

/// CPT-26.20 AC4: asked over the loopback, the shell lists its one printer, the default; a print
/// writes the PDF the core wrote into the folder of the prints, named with the printer and the
/// copies; a save writes it under the name proposed in the folder of the exports; a printer it
/// does not list and a document the core does not hold are refused with their kinds.
#[tokio::test]
async fn cpt_26_20_ac4_a_print_asked_over_the_loopback_is_written_into_the_folder_of_the_prints() {
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_on(folder.path()).await;
    let pdf = a_pdf_the_core_wrote();
    let poster = the_poster_held(&shell, &pdf);

    let printers = invoke(address, "list_printers", &json!({})).await;
    assert_eq!(
        (printers.status, printers.json()),
        (
            200,
            json!([{ "name": journeys::JOURNEYS_PRINTER, "isDefault": true }])
        )
    );

    let printed = invoke(
        address,
        "print_document",
        &json!({ "document": poster, "printer": journeys::JOURNEYS_PRINTER, "copies": 2 }),
    )
    .await;
    assert_eq!((printed.status, printed.json()), (200, Value::Null));
    let file = folder.path().join(journeys::PRINTS_FOLDER).join(
        "Allerg\u{E8}nes, Tartelette citron meringu\u{E9}e (Imprimante du bureau, 2 copies).pdf",
    );
    assert_eq!(std::fs::read(&file).expect("the print written"), pdf);

    let saved = invoke(address, "save_document", &json!({ "document": poster })).await;
    let written = folder
        .path()
        .join(journeys::EXPORTS_FOLDER)
        .join("Allerg\u{E8}nes, Tartelette citron meringu\u{E9}e.pdf");
    assert_eq!(
        (saved.status, saved.json()),
        (
            200,
            json!({ "outcome": "written", "file": written.to_string_lossy() })
        )
    );
    assert_eq!(std::fs::read(&written).expect("the file saved"), pdf);

    let elsewhere = invoke(
        address,
        "print_document",
        &json!({ "document": poster, "printer": "Imprimante du grenier", "copies": 1 }),
    )
    .await;
    assert_eq!(
        (elsewhere.status, elsewhere.json()["kind"].clone()),
        (422, json!("unknown_printer"))
    );
    let unknown = invoke(
        address,
        "save_document",
        &json!({ "document": Uuid::nil() }),
    )
    .await;
    assert_eq!(
        (unknown.status, unknown.json()["kind"].clone()),
        (422, json!("unknown_document"))
    );
}

/// The shell on the example data set, loaded in the database of `folder`, served in this process.
async fn shell_on_the_example_data(folder: &Path) -> (Arc<Shell>, SocketAddr) {
    {
        let database = Database::open(folder).await.expect("the database");
        let station = database
            .station(&UuidV7Generator)
            .await
            .expect("the station");
        comptoir_lib::example_data::load_example_data(
            &database,
            station,
            &comptoir_example_data::example_data(),
        )
        .await
        .expect("the set loaded");
    }
    shell_on(folder).await
}

/// CPT-26.17 AC5: on the example data, the list of the articles, the page of the chocolat noir
/// 64 % and the change of the citron vert asked over the loopback answer as their operations do,
/// with the facts for the label; each refusal of the facts is its kind of the typed error, on its
/// field, as the operation refuses it.
#[tokio::test]
async fn cpt_26_17_ac5_the_facts_of_an_article_asked_over_the_loopback_answer_as_their_operations_do()
 {
    use comptoir_example_data::article_id;
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_on_the_example_data(folder.path()).await;
    let ports = shell.purchasing.ports().await;
    let filter = json!({ "search": "", "type": null, "without": null });
    let chocolate = article_id::CHOCOLAT.to_string();
    let lime = article_id::CITRON_VERT.to_string();

    let listed = invoke(address, "list_articles", &json!({ "filter": filter })).await;
    let listed_by_the_operation = as_json(
        list_shown_articles_inner(
            &ports,
            serde_json::from_value(filter.clone()).expect("a filter"),
        )
        .await,
    );
    let read = invoke(address, "read_article", &json!({ "id": chocolate })).await;
    let read_by_the_operation =
        as_json(read_article_on_its_page_inner(&ports, article_id::CHOCOLAT).await);
    let change = json!({
        "allergens": [], "traces": [],
        "nutrition": {
            "energy": "30", "fat": "0,2", "saturates": "0", "carbohydrate": "1,9",
            "sugars": "1,7", "protein": "0,7", "salt": "0",
        },
        "valuesSource": "reference_table",
    });
    let changed = invoke(
        address,
        "change_article",
        &json!({ "id": lime, "change": change }),
    )
    .await;
    let changed_by_the_operation =
        as_json(read_article_on_its_page_inner(&ports, article_id::CITRON_VERT).await);

    assert_eq!(
        [
            (listed.status, listed.json()),
            (read.status, read.json()),
            (changed.status, changed.json()),
        ],
        [
            (200, listed_by_the_operation.clone()),
            (200, read_by_the_operation.clone()),
            (200, changed_by_the_operation.clone()),
        ]
    );
    assert_eq!(
        (
            &read_by_the_operation["facts"]["allergens"]["countShown"],
            &changed_by_the_operation["facts"]["allergens"]["countShown"],
            &listed_by_the_operation["toCompleteShown"],
        ),
        (&json!("2 sur 14"), &json!("aucun sur 14"), &json!("1"))
    );

    let a_box = article_id::BOITE_A_TARTELETTE;
    let refusals = [
        (
            lime.clone(),
            json!({ "nutrition": { "energy": "30" }, "valuesSource": "estimated" }),
        ),
        (lime.clone(), json!({ "allergens": ["gluten"] })),
        (
            lime.clone(),
            json!({ "allergens": ["nuts"], "nutKinds": ["almonds"], "cereals": ["wheat"] }),
        ),
        (lime.clone(), json!({ "allergens": ["shellfish"] })),
        (
            lime.clone(),
            json!({ "allergens": ["milk"], "traces": ["milk"] }),
        ),
        (
            lime.clone(),
            json!({ "nutrition": { "energy": "beaucoup" } }),
        ),
        (lime.clone(), json!({ "labelName": "*lait" })),
        (a_box.to_string(), json!({ "labelName": "bo\u{EE}te" })),
    ];
    let mut kinds = Vec::new();
    for (id, change) in refusals {
        let answer = invoke(
            address,
            "change_article",
            &json!({ "id": id, "change": change }),
        )
        .await;
        let operation = as_json(
            comptoir_lib::commands::change_article_on_its_page_inner(
                &ports,
                id.parse().expect("an identifier"),
                serde_json::from_value(change.clone()).expect("a change"),
            )
            .await,
        );
        assert_eq!(
            (answer.status, answer.json()),
            (422, operation.clone()),
            "{change}"
        );
        kinds.push((
            operation["kind"].clone(),
            operation["data"]["field"].clone(),
        ));
    }
    assert_eq!(
        kinds,
        [
            (json!("incomplete_values"), json!("fat")),
            (json!("kinds_missing"), json!("cereals")),
            (json!("kinds_without_allergen"), json!("cereals")),
            (json!("invalid_allergen"), json!("allergens")),
            (json!("invalid_traces"), json!("traces")),
            (json!("invalid_input"), json!("energy")),
            (json!("invalid_label_name"), json!("labelName")),
            (json!("not_a_food"), json!("labelName")),
        ]
    );
}

/// CPT-26.19 AC5: on the example data, the sheet of the tartelette, the details of its allergens
/// and of its values and its tab Étiquette asked over the loopback answer as their operations do,
/// on the labelling's ports fulfilled from Recipes and Purchasing; a recipe the station does not
/// have is refused as the operation refuses it.
#[tokio::test]
async fn cpt_26_19_ac5_a_recipes_allergens_values_and_label_asked_over_the_loopback_answer_as_their_operations_do()
 {
    use comptoir_example_data::recipe_id;
    use comptoir_labelling::LabellingPorts;
    use comptoir_lib::commands::{
        Printing, read_recipe_allergens_inner, read_recipe_label_inner, read_recipe_values_inner,
        read_shown_recipe_sheet_inner,
    };
    use comptoir_lib::labelling::LabellingOnSqlite;
    let folder = TempDir::new().expect("a temporary folder");
    let (shell, address) = shell_on_the_example_data(folder.path()).await;
    let purchasing = shell.purchasing.ports().await;
    let on = LabellingOnSqlite::on(purchasing.unit, &shell.database, purchasing.station_time);
    let (compositions, articles) = (on.compositions(), on.facts());
    let ports = || LabellingPorts {
        compositions: &compositions,
        articles: &articles,
    };
    let tartelette = recipe_id::TARTELETTE;
    let unknown = Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00b9);
    let id = |recipe: Uuid| json!({ "id": recipe.to_string() });

    let sheet = invoke(address, "read_recipe_sheet", &id(tartelette)).await;
    let sheet_by_the_operation = as_json(
        read_shown_recipe_sheet_inner(
            &shell.recipes.ports(),
            ports(),
            purchasing.unit,
            purchasing.unit,
            purchasing.station_time,
            Printing::Available,
            tartelette,
        )
        .await,
    );
    let allergens = invoke(address, "read_recipe_allergens", &id(tartelette)).await;
    let allergens_by_the_operation =
        as_json(read_recipe_allergens_inner(ports(), tartelette).await);
    let values = invoke(address, "read_recipe_values", &id(tartelette)).await;
    let values_by_the_operation = as_json(read_recipe_values_inner(ports(), tartelette).await);
    let label = invoke(address, "read_recipe_label", &id(tartelette)).await;
    let label_by_the_operation = as_json(
        read_recipe_label_inner(
            ports(),
            purchasing.unit,
            purchasing.station_time,
            tartelette,
        )
        .await,
    );
    let refused = invoke(address, "read_recipe_label", &id(unknown)).await;
    let refused_by_the_operation = as_json(
        read_recipe_label_inner(ports(), purchasing.unit, purchasing.station_time, unknown).await,
    );

    assert_eq!(
        [
            (sheet.status, sheet.json()),
            (allergens.status, allergens.json()),
            (values.status, values.json()),
            (label.status, label.json()),
            (refused.status, refused.json()),
        ],
        [
            (200, sheet_by_the_operation.clone()),
            (200, allergens_by_the_operation.clone()),
            (200, values_by_the_operation.clone()),
            (200, label_by_the_operation.clone()),
            (422, refused_by_the_operation.clone()),
        ]
    );
    assert_eq!(
        (
            &sheet_by_the_operation["allergens"]["countShown"],
            &allergens_by_the_operation["containedShown"],
            &values_by_the_operation["componentsShown"],
            &label_by_the_operation["label"]["name"],
            &refused_by_the_operation["kind"],
        ),
        (
            &json!("3 sur 14"),
            &json!("Contient, 3"),
            &json!("Par composant, une fournée"),
            &json!("Tartelette citron meringuée"),
            &json!("unknown_recipe"),
        )
    );
}
