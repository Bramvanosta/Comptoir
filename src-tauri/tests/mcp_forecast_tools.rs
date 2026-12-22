//! The reading tools of the forecast (CPT-27.17), the real binary driven by rmcp's client on a
//! throwaway data folder holding the example data set with its forecast, its venue made not
//! subject to VAT as the reference cases read it: each answers what the operation of the command
//! of its screen answers, in its `*_with_exact_inner` form where it writes figures Comptoir
//! computes, the exact values beside. Examples of a fictional tea room.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod mcp_example_support;
mod mcp_support;

use comptoir_lib::commands::{
    list_forecast_charges_with_exact_inner, list_investments_with_exact_inner, read_calendar_inner,
    read_financing_with_exact_inner, read_forecast_inner, read_forecast_summary_with_exact_inner,
    read_sensitivity_with_exact_inner,
};
use comptoir_lib::contract::ErrorDto;
use comptoir_lib::example_data::LoadOptions;
use mcp_example_support::{Station, client_on, example_folder_with, rounded, without_exact};
use mcp_support::{Client, answered, called, closed, json_of, refusal_of, without_rounded};
use serde_json::{Value, json};

/// The set with its forecast, its venue made not subject to VAT, as the reference cases read it.
const WITHOUT_VAT: LoadOptions = LoadOptions {
    forecast: true,
    subject_to_vat: false,
};

/// The set without its forecast: the station has not started one.
const WITHOUT_A_FORECAST: LoadOptions = LoadOptions {
    forecast: false,
    subject_to_vat: false,
};

/// An amount as the core writes it to the euro, its euro after a no-break space, its thousands
/// apart.
fn euros(figure: &str) -> String {
    format!("{}\u{A0}\u{20AC}", figure.replace(' ', "\u{202F}"))
}

/// The item labelled `label` of a list of lines or rows.
fn labelled<'a>(items: &'a Value, label: &str) -> &'a Value {
    (items.as_array().expect("a list").iter())
        .find(|item| item["label"] == json!(label))
        .unwrap_or_else(|| panic!("{label} in {items}"))
}

/// The decimal texts of a list of exact values.
fn rounded_all(exact: &Value) -> Vec<&str> {
    (exact.as_array().expect("exact values").iter())
        .map(rounded)
        .collect()
}

/// The identifier of the scenario named `name`, as `list_scenarios` gives it.
async fn scenario_named(client: &Client, name: &str) -> String {
    let listed = answered(client, "list_scenarios", json!({})).await;
    (listed["scenarios"]
        .as_array()
        .expect("the scenarios")
        .iter())
    .find(|scenario| scenario["name"] == json!(name))
    .and_then(|scenario| scenario["id"].as_str())
    .unwrap_or_else(|| panic!("{name} in {listed}"))
    .to_string()
}

/// What an operation of the forecast answers on the folder, read as the person at the station
/// reads it.
macro_rules! as_the_command {
    ($folder:expr, |$ports:ident| $body:expr) => {{
        let station = Station::opened($folder).await;
        let answered: Result<Value, ErrorDto> = comptoir_lib::forecast_ports!(
            station.purchasing,
            station.recipes,
            station.venue,
            station.forecast,
            |$ports| $body.map(json_of)
        );
        station.closed().await;
        answered.expect("the operation answers")
    }};
}

/// AC2: the summary gives 54 613,90 € of turnover and 1 516,99 € left a month, written "54 614 €"
/// and "1 517 €" beside their exact values, as `read_forecast_summary_with_exact_inner` reads it;
/// in "Prudent", 835,93 € a month and 280,73 € at the lowest, at the end of December.
#[tokio::test]
async fn ac2_the_assistant_reads_the_summary_and_prudent_with_their_exact_values() {
    let folder = example_folder_with(WITHOUT_VAT).await;
    let client = client_on(folder.path()).await;

    let summary = answered(&client, "read_forecast_summary", json!({})).await;
    let prudent = scenario_named(&client, "Prudent").await;
    let of_prudent = answered(
        &client,
        "read_forecast_summary",
        json!({ "scenario": prudent }),
    )
    .await;
    let cash_of_prudent = answered(
        &client,
        "read_forecast_cash",
        json!({ "scenario": prudent }),
    )
    .await;
    let compared = answered(&client, "read_scenario", json!({ "id": prudent })).await;
    closed(client).await;

    let turnover = labelled(&summary["statement"]["lines"], "Chiffre d'affaires");
    let exact_turnover = labelled(&summary["exact"]["statement"], "Chiffre d'affaires");
    assert_eq!(
        (turnover["value"].clone(), rounded(&exact_turnover["value"])),
        (json!(euros("54 614")), "54613,90")
    );
    assert_eq!(
        (
            summary["whatIsLeft"]["value"].clone(),
            rounded(&summary["exact"]["whatIsLeft"]["aMonth"])
        ),
        (json!(euros("1 517")), "1516,99")
    );
    assert_eq!(
        (
            of_prudent["whatIsLeft"]["value"].clone(),
            rounded(&of_prudent["exact"]["whatIsLeft"]["aMonth"])
        ),
        (json!(euros("836")), "835,93")
    );
    let lowest = &cash_of_prudent["exact"]["lowest"];
    assert_eq!(
        (lowest["month"].clone(), rounded(&lowest["amount"])),
        (json!("2027-12"), "280,73")
    );
    assert_eq!(rounded(&compared["exact"]["lowest"]["amount"]), "280,73");
    assert_eq!(
        rounded_all(
            &labelled(
                &compared["exact"]["comparison"]["rows"],
                "Ce qui te reste, par mois"
            )["cells"]
        ),
        ["1516,99", "835,93", "-681,06"]
    );

    let operation = as_the_command!(folder.path(), |ports| {
        read_forecast_summary_with_exact_inner(&ports, None).await
    });
    assert_eq!(as_answered(&summary), operation);
}

/// The answer of a tool without the decimal texts it adds beside each exact value: what the
/// operation answers.
fn as_answered(tool: &Value) -> Value {
    without_rounded(tool.clone())
}

/// AC3: the sales listed two a page, the salon and the market with `next`, then the brunch and the
/// goûters, each with its exact turnover; the calendar, the charges, the investments and the
/// financing as their commands answer them.
#[tokio::test]
async fn ac3_the_assistant_lists_the_sales_by_page_and_reads_what_the_commands_read() {
    let folder = example_folder_with(WITHOUT_VAT).await;
    let client = client_on(folder.path()).await;

    let first = answered(&client, "list_forecast_sales", json!({ "pageSize": 2 })).await;
    let second = answered(
        &client,
        "list_forecast_sales",
        json!({ "pageSize": 2, "after": first["next"] }),
    )
    .await;
    let too_large = called(&client, "list_forecast_sales", json!({ "pageSize": 51 })).await;
    let calendar = answered(&client, "read_calendar", json!({})).await;
    let charges = answered(&client, "list_forecast_charges", json!({})).await;
    let investments = answered(&client, "list_investments", json!({})).await;
    let financing = answered(&client, "read_financing", json!({})).await;
    closed(client).await;

    let names = |page: &Value| {
        (page["sales"].as_array().expect("the sales").iter())
            .map(|sale| sale["name"].as_str().expect("a name").to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        (names(&first), first["next"].clone()),
        (
            vec![
                "Salon de th\u{E9}".to_string(),
                "March\u{E9} du samedi".to_string()
            ],
            json!("2")
        )
    );
    assert_eq!(
        (names(&second), second["next"].clone()),
        (
            vec![
                "Brunch du dimanche".to_string(),
                "Go\u{FB}ters d'entreprise".to_string()
            ],
            Value::Null
        )
    );
    assert_eq!(rounded(&first["exact"]["turnover"]), "54613,90");
    for sale in (first["sales"].as_array().into_iter().flatten())
        .chain(second["sales"].as_array().into_iter().flatten())
    {
        let to_the_euro: f64 = rounded(&sale["exact"]["turnover"])
            .replace(',', ".")
            .parse()
            .expect("a decimal");
        let written = format!("{:.0}", to_the_euro.round());
        let shown = sale["turnover"].as_str().expect("a turnover");
        assert_eq!(
            shown.replace(['\u{202F}', '\u{A0}', '\u{20AC}'], ""),
            written,
            "{sale}"
        );
    }
    let (refusal, _) = refusal_of(&too_large);
    assert_eq!(
        (refusal["kind"].clone(), refusal["data"]["field"].clone()),
        (json!("invalid_input"), json!("pageSize"))
    );

    let path = folder.path();
    assert_eq!(
        calendar,
        as_the_command!(path, |ports| read_calendar_inner(&ports, None).await)
    );
    assert_eq!(
        as_answered(&charges),
        as_the_command!(path, |ports| {
            list_forecast_charges_with_exact_inner(&ports, None).await
        })
    );
    assert_eq!(
        as_answered(&financing),
        as_the_command!(path, |ports| read_financing_with_exact_inner(&ports, None)
            .await)
    );
    let listed = as_the_command!(path, |ports| list_investments_with_exact_inner(
        &ports, None
    )
    .await);
    assert_eq!(
        (
            without_exact(investments["rows"].clone()),
            investments["toolbarSubtitle"].clone(),
            investments["next"].clone()
        ),
        (
            listed["rows"].clone(),
            listed["toolbarSubtitle"].clone(),
            Value::Null
        )
    );
}

/// AC4: the sensitivity gives the base and the sales at 80, 90, 110 and 120 % with their exact
/// values, as `read_sensitivity_with_exact_inner` reads it; on a station without a forecast,
/// `read_forecast` says what it needs as the screen does, and the summary is refused
/// `no_forecast`.
#[tokio::test]
async fn ac4_the_sensitivity_comes_exact_and_a_station_without_a_forecast_says_what_it_needs() {
    let folder = example_folder_with(WITHOUT_VAT).await;
    let client = client_on(folder.path()).await;
    let sensitivity = answered(&client, "read_sensitivity", json!({})).await;
    closed(client).await;

    let rows = sensitivity["exact"]["rows"].as_array().expect("its rows");
    let labels: Vec<&str> = (rows.iter())
        .map(|row| row["label"].as_str().expect("a label"))
        .collect();
    assert_eq!(
        labels,
        [
            "\u{2212}\u{A0}20\u{A0}%",
            "\u{2212}\u{A0}10\u{A0}%",
            "Base",
            "+\u{A0}10\u{A0}%",
            "+\u{A0}20\u{A0}%"
        ]
    );
    let a_month: Vec<&str> = (rows.iter()).map(|row| rounded(&row["cells"][1])).collect();
    assert_eq!(
        a_month,
        ["883,47", "1200,23", "1516,99", "1833,75", "2150,50"]
    );
    let base = labelled(&sensitivity["exact"]["rows"], "Base");
    assert_eq!(
        rounded_all(&base["cells"]),
        ["54613,90", "1516,99", "5753,90"]
    );
    assert_eq!(
        as_answered(&sensitivity),
        as_the_command!(folder.path(), |ports| {
            read_sensitivity_with_exact_inner(&ports).await
        })
    );

    let without = example_folder_with(WITHOUT_A_FORECAST).await;
    let client = client_on(without.path()).await;
    let forecast = answered(&client, "read_forecast", json!({})).await;
    let summary = called(&client, "read_forecast_summary", json!({})).await;
    closed(client).await;

    assert_eq!(forecast["state"], json!("not_started"));
    assert!(
        !forecast["needs"].as_array().expect("its needs").is_empty(),
        "{forecast}"
    );
    assert_eq!(
        forecast,
        as_the_command!(without.path(), |ports| read_forecast_inner(&ports, None)
            .await)
    );
    let (refusal, _) = refusal_of(&summary);
    assert_eq!(refusal["kind"], json!("no_forecast"), "{refusal}");
}

/// The tools answer on a folder they only read: nothing is journaled by a reading tool.
#[tokio::test]
async fn the_reading_tools_of_the_forecast_write_nothing() {
    let folder = example_folder_with(WITHOUT_VAT).await;
    let before = mcp_support::entries_journaled(folder.path()).await;
    let client = client_on(folder.path()).await;
    let prudent = scenario_named(&client, "Prudent").await;
    for tool in [
        "read_forecast",
        "read_calendar",
        "list_forecast_sales",
        "list_forecast_charges",
        "list_investments",
        "read_financing",
        "read_forecast_summary",
        "read_forecast_year",
        "read_forecast_cash",
        "read_forecast_three_years",
    ] {
        let base = called(&client, tool, json!({})).await;
        let in_prudent = called(&client, tool, json!({ "scenario": prudent })).await;
        for answer in [base, in_prudent] {
            assert_ne!(answer.is_error, Some(true), "{tool}: {answer:?}");
        }
    }
    closed(client).await;

    assert_eq!(mcp_support::entries_journaled(folder.path()).await, before);
}
