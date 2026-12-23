//! The tools of the forecast, the real binary driven by rmcp's client on a throwaway data folder
//! holding the example data set with its forecast, its venue made not subject to VAT as the
//! reference cases read it. The reading tools (CPT-27.17) each answer what the operation of the
//! command of its screen answers, in its `*_with_exact_inner` form where it writes figures
//! Comptoir computes, the exact values beside; the writing tools (CPT-27.34) write at once what the
//! screens read again, journaled with the assistant's name and undone from Activité. Examples of a
//! fictional tea room.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod mcp_example_support;
mod mcp_support;

use comptoir_example_data::{channel_id, forecast_id};
use comptoir_lib::commands::{
    list_forecast_charges_inner, list_forecast_charges_with_exact_inner, list_forecast_sales_inner,
    list_investments_with_exact_inner, list_shown_changes_inner, read_calendar_inner,
    read_financing_with_exact_inner, read_forecast_inner, read_forecast_summary_with_exact_inner,
    read_sensitivity_with_exact_inner, undo_write_inner,
};
use comptoir_lib::contract::ErrorDto;
use comptoir_lib::example_data::LoadOptions;
use mcp_example_support::{Station, client_on, example_folder_with, rounded, without_exact};
use mcp_support::{
    CLIENT_NAME, Client, answered, called, closed, entries_journaled, json_of, refusal_of,
    without_rounded,
};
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

/// Every change Activité shows of the folder, the latest first, as JSON.
async fn activite(folder: &std::path::Path) -> Vec<Value> {
    let station = Station::opened(folder).await;
    let ports = station.journal.ports().await.expect("the journal");
    let query = serde_json::from_value(json!({})).expect("a query");
    let page = list_shown_changes_inner(&ports, query)
        .await
        .expect("the page");
    drop(ports);
    station.closed().await;
    (page.days.into_iter())
        .flat_map(|day| day.changes)
        .map(json_of)
        .collect()
}

/// The sales Ventes lists, by their names and their turnovers, as `list_forecast_sales_inner`
/// reads them.
async fn ventes(folder: &std::path::Path) -> Vec<(String, String)> {
    let listed = as_the_command!(folder, |ports| list_forecast_sales_inner(&ports, None)
        .await);
    (listed["sales"].as_array().expect("the sales").iter())
        .map(|sale| {
            (
                sale["name"].as_str().expect("a name").to_string(),
                sale["turnover"].as_str().expect("a turnover").to_string(),
            )
        })
        .collect()
}

/// The twelve months of the first year, `share` in July and August and nothing else.
fn july_and_august(share: &str) -> Vec<&str> {
    let mut months = vec!["0"; 12];
    months[6] = share;
    months[7] = share;
    months
}

/// CPT-27.34 AC2: the assistant adds "Glaces de l'été", 1 200 € on Salon de thé spread over July
/// and August: Ventes reads it again and lists it at 1 200 €, Activité says the assistant added it,
/// and the undo of that write from Activité takes it away.
#[tokio::test]
async fn cpt_27_34_ac2_a_sale_the_assistant_adds_is_listed_named_in_activite_and_undone_there() {
    let folder = example_folder_with(WITHOUT_VAT).await;
    let client = client_on(folder.path()).await;

    let added = answered(
        &client,
        "add_forecast_sale",
        json!({
            "name": "Glaces de l'\u{E9}t\u{E9}",
            "channelId": channel_id::SALON_DE_THE,
            "way": {
                "kind": "amount_over_the_year",
                "amount": "1200",
                "shares": july_and_august("50"),
                "hoursPer100Euros": "1",
                "lastYearShares": null,
            },
            "source": "estimated",
            "note": null,
            "lastYear": null,
        }),
    )
    .await;
    closed(client).await;

    let glaces = "Glaces de l'\u{E9}t\u{E9}".to_string();
    assert_eq!(added["sale"]["name"], json!(glaces), "{added}");
    let listed = ventes(folder.path()).await;
    assert!(
        listed.contains(&(glaces.clone(), euros("1 200"))),
        "{listed:?}"
    );
    let changes = activite(folder.path()).await;
    let latest = &changes[0];
    assert_eq!(
        (
            latest["actor"]["kind"].clone(),
            latest["actor"]["name"].clone(),
            latest["action"].clone(),
            latest["namesShown"]["name"].clone(),
        ),
        (
            json!("assistant"),
            json!(CLIENT_NAME),
            json!("created"),
            json!(glaces)
        ),
        "{latest}"
    );

    let write: uuid::Uuid = latest["write"]
        .as_str()
        .and_then(|write| write.parse().ok())
        .expect("the write of the change");
    let station = Station::opened(folder.path()).await;
    let journal = station.journal.ports().await.expect("the journal");
    comptoir_lib::forecast_ports!(
        station.purchasing,
        station.recipes,
        station.venue,
        station.forecast,
        |ports| undo_write_inner(&journal, ports.unit, ports.actor, write)
            .await
            .expect("the addition undone from Activit\u{E9}")
    );
    drop(journal);
    station.closed().await;
    let listed = ventes(folder.path()).await;
    assert!(listed.iter().all(|(name, _)| *name != glaces), "{listed:?}");
}

/// CPT-27.34 AC5: on a station without a forecast, the assistant starts one: it starts in January
/// after the set's today at the venue, the forecast is journaled with the assistant's name, and
/// Prévisionnel shows its entries, the charges it proposes among them, as the commands read them.
#[tokio::test]
async fn cpt_27_34_ac5_the_assistant_starts_the_forecast_in_january_after_today() {
    let folder = example_folder_with(WITHOUT_A_FORECAST).await;
    let client = client_on(folder.path()).await;

    let started = answered(&client, "start_forecast", json!({})).await;
    let read = answered(&client, "read_forecast", json!({})).await;
    let again = called(&client, "start_forecast", json!({})).await;
    closed(client).await;

    assert_eq!(
        (
            started["state"].clone(),
            started["firstMonth"].clone(),
            started["firstMonthShown"].clone()
        ),
        (json!("started"), json!("2027-01"), json!("janvier 2027")),
        "{started}"
    );
    assert_eq!(started, read);
    let (refusal, _) = refusal_of(&again);
    assert_eq!(
        refusal["kind"],
        json!("forecast_already_started"),
        "{refusal}"
    );
    let path = folder.path();
    assert_eq!(
        read,
        as_the_command!(path, |ports| read_forecast_inner(&ports, None).await)
    );
    let charges = as_the_command!(path, |ports| list_forecast_charges_inner(&ports, None)
        .await);
    assert!(
        !charges["eachMonth"]["rows"]
            .as_array()
            .is_none_or(Vec::is_empty),
        "the fixed charges of the venue proposed: {charges}"
    );
    let changes = activite(path).await;
    assert_eq!(
        (
            changes[0]["actor"]["name"].clone(),
            changes[0]["said"].clone()
        ),
        (json!(CLIENT_NAME), json!("forecast")),
        "{}",
        changes[0]
    );
}

/// CPT-27.34 AC3: the assistant adds an aid, gives "Prêt d'honneur" a deferral of 9 months and
/// renames "Ambitieux" "Ambitieux exemple": each is applied at once and journaled with its name.
/// Then it asks to delete the scenario and to remove the second change of "Prudent": each answers a
/// request waiting, which Activité lists with the assistant's name and the scenario named, and the
/// scenarios stay as they were, the journal unchanged.
#[tokio::test]
async fn cpt_27_34_ac3_writes_apply_at_once_and_a_deletion_waits_in_activite() {
    let folder = example_folder_with(WITHOUT_VAT).await;
    let client = client_on(folder.path()).await;
    let ambitieux = forecast_id::scenario(2).to_string();
    let prudent = forecast_id::scenario(1).to_string();

    let aid = answered(
        &client,
        "add_aid",
        json!({
            "name": "Bourse exemple",
            "amount": "2000",
            "month": "2027-06",
            "source": "estimated",
            "note": null,
        }),
    )
    .await;
    let loan = answered(
        &client,
        "change_loan",
        json!({ "id": forecast_id::loan(2), "change": { "deferral": 9 } }),
    )
    .await;
    let renamed = answered(
        &client,
        "rename_scenario",
        json!({ "id": ambitieux, "name": "Ambitieux exemple" }),
    )
    .await;
    let written = entries_journaled(folder.path()).await;
    let ambitieux_before = answered(&client, "read_scenario", json!({ "id": ambitieux })).await;
    let prudent_before = answered(&client, "read_scenario", json!({ "id": prudent })).await;

    let deletion = answered(&client, "delete_scenario", json!({ "id": ambitieux })).await;
    let removal = answered(
        &client,
        "remove_scenario_change",
        json!({ "id": forecast_id::scenario_change(2) }),
    )
    .await;
    let waiting = answered(&client, "list_requests", json!({})).await;
    let ambitieux_after = answered(&client, "read_scenario", json!({ "id": ambitieux })).await;
    let prudent_after = answered(&client, "read_scenario", json!({ "id": prudent })).await;
    closed(client).await;

    let aids: Vec<&Value> = (aid["aids"].as_array().expect("the aids").iter())
        .filter(|aid| aid["name"] == json!("Bourse exemple"))
        .collect();
    assert_eq!(aids.len(), 1, "{aid}");
    assert_eq!(
        (
            loan["loan"]["name"].clone(),
            loan["loan"]["deferral"].clone()
        ),
        (json!("Pr\u{EA}t d'honneur"), json!(9)),
        "{loan}"
    );
    assert_eq!(renamed["name"], json!("Ambitieux exemple"), "{renamed}");
    let changes = activite(folder.path()).await;
    let by_the_assistant: Vec<&Value> = (changes.iter())
        .filter(|change| change["actor"]["name"] == json!(CLIENT_NAME))
        .collect();
    assert!(by_the_assistant.len() >= 3, "{changes:?}");

    for request in [&deletion, &removal] {
        assert_eq!(request["state"], json!("waiting"), "{request}");
    }
    assert_eq!(
        (
            deletion["request"]["verbShown"].clone(),
            deletion["request"]["objectShown"].clone()
        ),
        (
            json!("demande de supprimer le sc\u{E9}nario"),
            json!("Ambitieux exemple")
        ),
        "{deletion}"
    );
    assert_eq!(
        (
            removal["request"]["verbShown"].clone(),
            removal["request"]["objectShown"].clone()
        ),
        (
            json!("demande de retirer un changement de"),
            json!("Prudent")
        ),
        "{removal}"
    );
    let listed: Vec<String> = (waiting["requests"].as_array().expect("the requests").iter())
        .map(|request| request["id"].as_str().expect("an id").to_string())
        .collect();
    assert_eq!(
        listed,
        [
            deletion["requestId"].as_str().expect("an id"),
            removal["requestId"].as_str().expect("an id")
        ],
        "{waiting}"
    );
    assert_eq!(ambitieux_after, ambitieux_before);
    assert_eq!(prudent_after, prudent_before);
    let journaled = entries_journaled(folder.path()).await;
    assert_eq!(
        journaled.len(),
        written.len() + 2,
        "only the two askings are journaled"
    );
}

/// CPT-27.34 AC4: `export_forecast` writes the dossier in Téléchargements under "Dossier
/// prévisionnel 2027, Pâtisserie exemple.pdf" and the workbook under "Prévisionnel 2027,
/// Pâtisserie exemple.xlsx", each answering its path; a second dossier never replaces the first.
#[tokio::test]
async fn cpt_27_34_ac4_the_forecast_is_exported_into_the_downloads_under_the_name_offered() {
    let folder = example_folder_with(WITHOUT_VAT).await;
    let client = client_on(folder.path()).await;

    let dossier = answered(&client, "export_forecast", json!({ "file": "dossier" })).await;
    let workbook = answered(&client, "export_forecast", json!({ "file": "workbook" })).await;
    let again = answered(&client, "export_forecast", json!({ "file": "dossier" })).await;
    let mixed = called(
        &client,
        "export_forecast",
        json!({ "file": "dossier", "parts": ["summary"] }),
    )
    .await;
    closed(client).await;

    let downloads = folder.path().join("Downloads");
    let in_downloads = |name: &str| downloads.join(name).to_string_lossy().into_owned();
    let dossier_name = "Dossier pr\u{E9}visionnel 2027, P\u{E2}tisserie exemple.pdf";
    let workbook_name = "Pr\u{E9}visionnel 2027, P\u{E2}tisserie exemple.xlsx";
    assert_eq!(
        dossier,
        json!({ "outcome": "written", "file": in_downloads(dossier_name) })
    );
    assert_eq!(
        workbook,
        json!({ "outcome": "written", "file": in_downloads(workbook_name) })
    );
    assert_eq!(
        again,
        json!({
            "outcome": "written",
            "file": in_downloads("Dossier pr\u{E9}visionnel 2027, P\u{E2}tisserie exemple (2).pdf")
        })
    );
    let pdf = std::fs::read(downloads.join(dossier_name)).expect("the dossier written");
    assert!(pdf.starts_with(b"%PDF"), "a PDF");
    let xlsx = std::fs::read(downloads.join(workbook_name)).expect("the workbook written");
    assert!(xlsx.starts_with(b"PK"), "a workbook");
    let (refusal, _) = refusal_of(&mixed);
    assert_eq!(
        (refusal["kind"].clone(), refusal["data"]["field"].clone()),
        (json!("invalid_input"), json!("parts"))
    );
}
