//! The operations of the scenarios and the sensitivity of the forecast (CPT-27.24) on the example
//! data of a fictional tea room, its venue made not subject to VAT as the reference cases read it:
//! the scenarios listed (AC1), "Prudent" read with what it changes and its comparison with the base
//! (AC2), its inspector and the summary read for it (AC3), a change removed, a new scenario and the
//! sensitivity (AC4). Each on SQLite as the application composes it, then in memory, every answer
//! the same.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod forecast_support;

use comptoir_example_data::forecast_id;
use comptoir_forecast::{DeletedForecastObject, ScenarioChangeId, ScenarioId};
use comptoir_lib::commands::{
    add_scenario_change_inner, create_scenario_inner, delete_scenario_inner,
    list_scenario_choices_inner, list_scenarios_inner, read_base_scenario_inner,
    read_forecast_summary_inner, read_scenario_inner, read_sensitivity_inner,
    remove_scenario_change_inner, rename_scenario_inner, undo_forecast_deletion_inner,
};
use comptoir_lib::example_data::LoadOptions;
use forecast_support::in_memory::{
    as_json, given, on_both, the_same, the_same_but_the_ids_made, the_two_stations,
};
use serde_json::{Value, json};
use uuid::Uuid;

/// The set with its forecast, its venue made not subject to VAT, as the reference cases read it.
const WITHOUT_VAT: LoadOptions = LoadOptions {
    forecast: true,
    subject_to_vat: false,
};

/// An amount as the core writes it, its euro after a no-break space, its thousands apart.
fn euros(figure: &str) -> String {
    format!("{}\u{A0}\u{20AC}", figure.replace(' ', "\u{202F}"))
}

/// An amount below zero as the forecast writes it, its minus before a no-break space.
fn minus(figure: &str) -> String {
    format!("\u{2212}\u{A0}{}", euros(figure))
}

/// A percentage as the core writes it.
fn percent(figure: &str) -> String {
    format!("{figure}\u{A0}%")
}

/// The row labelled `label` of a table.
fn row<'a>(table: &'a Value, label: &str) -> &'a Value {
    (table["rows"].as_array().expect("its rows").iter())
        .find(|row| row["label"] == json!(label))
        .unwrap_or_else(|| panic!("{label} said"))
}

/// The cells of a row: each text and its tone.
fn cells(row: &Value) -> Vec<(Value, Value)> {
    (row["cells"].as_array().expect("its cells").iter())
        .map(|cell| (cell["text"].clone(), cell["tone"].clone()))
        .collect()
}

/// A cell as the core writes it: its text and its tone.
fn cell(text: impl Into<String>, tone: &str) -> (Value, Value) {
    (json!(text.into()), json!(tone))
}

/// What a row of "Ce qui change" says: its title, its subtitle, before, after and its tone.
fn change_said(row: &Value) -> Value {
    json!([
        row["title"],
        row["subtitle"],
        row["before"],
        row["after"],
        row["tone"]
    ])
}

/// AC1: the toolbar says the scenarios beside the base, each in the order it was created.
#[tokio::test]
async fn ac1_the_scenarios_are_listed_beside_the_base() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let listed = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        list_scenarios_inner(&ports).await
    )))
    .expect("the scenarios listed");

    assert_eq!(
        listed,
        json!({
            "toolbar": {
                "title": "Sc\u{E9}narios",
                "subtitle": "2 sc\u{E9}narios \u{E0} c\u{F4}t\u{E9} de la base",
            },
            "scenarios": [
                { "id": forecast_id::scenario(1).to_string(), "name": "Prudent" },
                { "id": forecast_id::scenario(2).to_string(), "name": "Ambitieux" },
            ],
        })
    );
}

/// AC2: "Prudent" says what it changes, before and after, and its first year beside the base's,
/// each difference in the tone of what it is for the person.
#[tokio::test]
async fn ac2_prudent_says_what_it_changes_and_its_comparison_with_the_base() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let prudent = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_scenario_inner(&ports, forecast_id::scenario(1)).await
    )))
    .expect("Prudent read");

    assert_eq!(prudent["name"], json!("Prudent"));
    // CPT-27.14: the head of the comparison is named for assistive technology.
    assert_eq!(prudent["comparison"]["head"], json!("Les chiffres"));
    let changes = &prudent["changes"];
    assert_eq!(
        (changes["title"].clone(), changes["subtitle"].clone()),
        (json!("Ce qui change"), json!("2 changements"))
    );
    let rows = changes["rows"].as_array().expect("its rows");
    assert_eq!(
        rows.iter().map(change_said).collect::<Vec<_>>(),
        vec![
            json!([
                "Toutes les ventes",
                "clients, volumes, participants",
                percent("100"),
                percent("80"),
                "bad"
            ]),
            json!([
                "Go\u{FB}ters d'entreprise",
                "montant sur l'ann\u{E9}e",
                euros("4 000"),
                euros("3 000"),
                "bad"
            ]),
        ]
    );
    assert_eq!(
        (rows[0]["of"].clone(), rows[1]["of"].clone()),
        (json!("every_sale"), json!("sale"))
    );
    assert_eq!(
        (rows[1]["objectId"].clone(), rows[1]["way"].clone()),
        (
            json!(forecast_id::sale(4).to_string()),
            json!("amount_over_the_year")
        )
    );

    let comparison = &prudent["comparison"];
    assert_eq!(
        (
            comparison["title"].clone(),
            comparison["subtitle"].clone(),
            comparison["columns"].clone()
        ),
        (
            json!("Compar\u{E9} \u{E0} la base"),
            json!("la premi\u{E8}re ann\u{E9}e"),
            json!(["Base", "Prudent", "\u{C9}cart"])
        )
    );
    assert_eq!(
        cells(row(comparison, "Chiffre d'affaires")),
        vec![
            cell(euros("54 614"), "plain"),
            cell(euros("42 891"), "plain"),
            cell(minus("11 723"), "bad"),
        ]
    );
    assert_eq!(
        cells(row(comparison, "Co\u{FB}ts variables"))[2],
        cell(minus("2 026"), "good")
    );
    assert_eq!(
        cells(row(comparison, "Ce qui te reste, par mois")),
        vec![
            cell(euros("1 517"), "plain"),
            cell(euros("836"), "plain"),
            cell(minus("681"), "bad"),
        ]
    );
    assert_eq!(
        cells(row(comparison, "Tr\u{E9}sorerie au plus bas")),
        vec![
            cell(euros("5 754"), "plain"),
            cell(euros("281"), "plain"),
            cell(minus("5 473"), "bad"),
        ]
    );
}

/// AC3: the inspector of "Prudent" says what it leaves against the aim and its lowest cash, and
/// the summary read for "Prudent" is the scenario's.
#[tokio::test]
async fn ac3_the_inspector_and_the_summary_of_prudent() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let prudent = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_scenario_inner(&ports, forecast_id::scenario(1)).await
    )))
    .expect("Prudent read");
    let inspector = &prudent["inspector"];
    assert_eq!(inspector["left"]["value"], json!(euros("836")));
    assert_eq!(
        inspector["left"]["againstTheAim"]["said"],
        json!(format!("{} sous l'objectif", euros("964")))
    );
    assert_eq!(
        (
            inspector["cash"]["lowest"]["label"].clone(),
            inspector["cash"]["lowest"]["value"].clone()
        ),
        (json!("Au plus bas, fin d\u{E9}cembre"), json!(euros("281")))
    );

    let summary = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_forecast_summary_inner(&ports, Some(forecast_id::scenario(1))).await
    )))
    .expect("the summary of Prudent read");
    assert_eq!(
        summary["toolbar"]["subtitle"],
        json!("La premi\u{E8}re ann\u{E9}e, sc\u{E9}nario Prudent")
    );
    let turnover = (summary["statement"]["lines"]
        .as_array()
        .expect("its lines")
        .iter())
    .find(|line| line["label"] == json!("Chiffre d'affaires"))
    .expect("the turnover said");
    assert_eq!(turnover["value"], json!(euros("42 891")));

    let unknown = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_forecast_summary_inner(&ports, Some(Uuid::nil())).await
    )))
    .expect_err("an unknown scenario refused");
    assert_eq!(unknown["kind"], json!("unknown_scenario"));
}

/// AC4: the change of the goûters removed, Prudent reads without it; a new scenario says "aucun"
/// on each line until it changes something, then the lines its market at 0 changes; the
/// scenarios are renamed and deleted, and a change refused says its kind.
#[tokio::test]
async fn ac4_a_change_removed_a_new_scenario_and_their_refusals() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let removed = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        remove_scenario_change_inner(
            &ports,
            forecast_id::scenario(1),
            forecast_id::scenario_change(2)
        )
        .await
    )))
    .expect("the change removed");
    assert_eq!(removed["changes"]["subtitle"], json!("1 changement"));
    assert_eq!(
        cells(row(&removed["comparison"], "Chiffre d'affaires"))[1],
        cell(euros("43 691"), "plain")
    );

    let (created_on_sqlite, created_in_memory) = on_both!(on_sqlite, in_memory, |ports| as_json(
        create_scenario_inner(&ports, "Sans march\u{E9}".to_string()).await
    ));
    let id_of = |created: &Result<Value, Value>| -> Uuid {
        let created = created.as_ref().expect("the scenario created");
        (created["id"].as_str().expect("an id"))
            .parse()
            .expect("a UUID")
    };
    let (on_sqlite_id, in_memory_id) = (id_of(&created_on_sqlite), id_of(&created_in_memory));
    let created = the_same_but_the_ids_made((created_on_sqlite, created_in_memory))
        .expect("the scenario created");
    assert_eq!(created["changes"]["subtitle"], json!("aucun changement"));
    assert_eq!(
        created["scenarios"]["toolbar"]["subtitle"],
        json!("3 sc\u{E9}narios \u{E0} c\u{F4}t\u{E9} de la base")
    );
    for line in created["comparison"]["rows"].as_array().expect("its rows") {
        assert_eq!(cells(line)[2], cell("aucun", "muted"), "{line}");
    }
    macro_rules! on_each {
        (|$ports:ident, $id:ident| $body:expr) => {
            the_same_but_the_ids_made((
                comptoir_lib::forecast_ports!(
                    on_sqlite.purchasing,
                    on_sqlite.recipes,
                    on_sqlite.venue,
                    on_sqlite.forecast,
                    |$ports| {
                        let $id = on_sqlite_id;
                        $body
                    }
                ),
                {
                    let ($ports, $id) = (in_memory.ports(), in_memory_id);
                    $body
                },
            ))
        };
    }

    let no_market = json!({
        "of": "sale",
        "saleId": forecast_id::sale(2),
        "value": { "of": "markets", "months": vec!["0"; 12] },
    });
    let changed = on_each!(|ports, id| as_json(
        add_scenario_change_inner(&ports, id, given(no_market.clone())).await
    ))
    .expect("the change added");
    assert_eq!(
        change_said(&changed["changes"]["rows"][0]),
        json!([
            "March\u{E9} du samedi",
            "march\u{E9}s sur l'ann\u{E9}e",
            "44",
            "0",
            "bad"
        ])
    );
    assert_ne!(
        cells(row(&changed["comparison"], "Chiffre d'affaires"))[2].0,
        json!("aucun")
    );

    let twice = on_each!(|ports, id| as_json(
        add_scenario_change_inner(&ports, id, given(no_market.clone())).await
    ))
    .expect_err("the same value changed twice refused");
    assert_eq!(twice["kind"], json!("already_changed"));
    let below_zero = on_each!(|ports, id| as_json(
        add_scenario_change_inner(
            &ports,
            id,
            given(json!({ "of": "every_sale", "percentage": "-10" }))
        )
        .await
    ))
    .expect_err("a percentage below zero refused");
    assert_eq!(
        (
            below_zero["kind"].clone(),
            below_zero["data"]["field"].clone()
        ),
        (json!("invalid_change"), json!("percentage"))
    );
    let nothing = on_each!(|ports, id| as_json(
        add_scenario_change_inner(
            &ports,
            id,
            given(json!({ "of": "charge", "id": Uuid::nil(), "amount": "10" }))
        )
        .await
    ))
    .expect_err("an unknown charge refused");
    assert_eq!(nothing["kind"], json!("nothing_to_change"));

    let taken = on_each!(|ports, id| as_json(
        rename_scenario_inner(&ports, id, "Prudent".to_string()).await
    ))
    .expect_err("a name taken refused");
    assert_eq!(taken["kind"], json!("name_taken"));
    let renamed = on_each!(|ports, id| as_json(
        rename_scenario_inner(&ports, id, "Sans le march\u{E9}".to_string()).await
    ))
    .expect("the scenario renamed");
    assert_eq!(renamed["name"], json!("Sans le march\u{E9}"));

    let deleted = on_each!(|ports, id| as_json(delete_scenario_inner(&ports, id).await))
        .expect("the scenario deleted");
    assert_eq!(
        deleted["toolbar"]["subtitle"],
        json!("2 sc\u{E9}narios \u{E0} c\u{F4}t\u{E9} de la base")
    );
    let gone = on_each!(|ports, id| as_json(read_scenario_inner(&ports, id).await))
        .expect_err("the scenario deleted is unknown");
    assert_eq!(gone["kind"], json!("unknown_scenario"));
}

/// AC4: the change of the goûters removed and "Ambitieux" deleted, each comes back as it was by its
/// banner's "Annuler"; pressed again, there is nothing to undo.
#[tokio::test]
async fn ac4_a_change_removed_and_a_scenario_deleted_come_back_by_their_banner() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;
    let (prudent, ambitieux) = (forecast_id::scenario(1), forecast_id::scenario(2));
    let gouters = forecast_id::scenario_change(2);

    let before = the_same(on_both!(on_sqlite, in_memory, |ports| (
        as_json(read_scenario_inner(&ports, prudent).await),
        as_json(list_scenarios_inner(&ports).await),
    )));
    let (removed, deleted) = the_same(on_both!(on_sqlite, in_memory, |ports| (
        as_json(remove_scenario_change_inner(&ports, prudent, gouters).await),
        as_json(delete_scenario_inner(&ports, ambitieux).await),
    )));
    let objects = [
        DeletedForecastObject::ScenarioChange(ScenarioChangeId::from(gouters)),
        DeletedForecastObject::Scenario(ScenarioId::from(ambitieux)),
    ];
    the_same(on_both!(on_sqlite, in_memory, |ports| {
        for object in objects {
            undo_forecast_deletion_inner(ports.unit, ports.actor, object)
                .await
                .expect("the removal undone");
        }
    }));
    let after = the_same(on_both!(on_sqlite, in_memory, |ports| (
        as_json(read_scenario_inner(&ports, prudent).await),
        as_json(list_scenarios_inner(&ports).await),
    )));
    let again = the_same(on_both!(on_sqlite, in_memory, |ports| {
        let mut refused = Vec::new();
        for object in objects {
            refused.push(as_json(
                undo_forecast_deletion_inner(ports.unit, ports.actor, object).await,
            ));
        }
        refused
    }));

    let removed = removed.expect("the change removed");
    assert_eq!(removed["changes"]["rows"].as_array().map(Vec::len), Some(1));
    let deleted = deleted.expect("Ambitieux deleted");
    assert_eq!(deleted["scenarios"].as_array().map(Vec::len), Some(1));
    assert_eq!(
        after, before,
        "the change and the scenario come back as they were"
    );
    for refused in again {
        assert_eq!(
            (refused.expect_err("nothing to undo"))["data"]["reason"],
            json!("nothing_to_undo")
        );
    }
}

/// AC4: the sensitivity gives the base among the sales at 80, 90, 110 and 120 %, with its words.
#[tokio::test]
async fn ac4_the_sensitivity_gives_the_base_and_the_four_rows() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let sensitivity = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_sensitivity_inner(&ports).await
    )))
    .expect("the sensitivity read");

    let table = &sensitivity["table"];
    assert_eq!(
        (
            table["title"].clone(),
            table["head"].clone(),
            table["columns"].clone()
        ),
        (
            json!("Si les ventes varient"),
            json!("Ventes"),
            json!([
                "Chiffre d'affaires",
                "R\u{E9}mun\u{E9}ration par mois",
                "Tr\u{E9}sorerie au plus bas"
            ])
        )
    );
    let said = (table["rows"].as_array().expect("its rows").iter())
        .map(|row| {
            let texts = cells(row).into_iter().map(|(text, _)| text);
            (
                row["label"].clone(),
                texts.collect::<Vec<_>>(),
                row["total"].clone(),
            )
        })
        .collect::<Vec<_>>();
    let line = |label: &str, figures: [&str; 3], total: bool| {
        (
            json!(label),
            figures.iter().map(|figure| json!(euros(figure))).collect(),
            json!(total),
        )
    };
    assert_eq!(
        said,
        vec![
            line("\u{2212}\u{A0}20\u{A0}%", ["43 691", "883", "851"], false),
            line(
                "\u{2212}\u{A0}10\u{A0}%",
                ["49 153", "1 200", "4 652"],
                false
            ),
            line("Base", ["54 614", "1 517", "5 754"], true),
            line("+\u{A0}10\u{A0}%", ["60 075", "1 834", "6 285"], false),
            line("+\u{A0}20\u{A0}%", ["65 537", "2 151", "6 735"], false),
        ]
    );
    assert_eq!(
        sensitivity["text"],
        json!(
            "Clients, volumes, participants et montants varient ensemble\u{202F}; les charges \
             restent les m\u{EA}mes."
        )
    );
}

/// CPT-27.14: the base chosen on Scénarios lists the scenarios, says it changes nothing, and its
/// inspector says what it leaves a month against the aim and its lowest cash.
#[tokio::test]
async fn cpt_27_14_the_base_chosen_says_it_changes_nothing_beside_its_inspector() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let base = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_base_scenario_inner(&ports).await
    )))
    .expect("the base read");

    assert_eq!(
        base["scenarios"]["toolbar"]["subtitle"],
        json!("2 sc\u{E9}narios \u{E0} c\u{F4}t\u{E9} de la base")
    );
    assert_eq!(
        base["changes"],
        json!({ "title": "Ce qui change", "subtitle": "aucun changement", "rows": [] })
    );
    assert_eq!(
        base["said"],
        json!(
            "La base est ton pr\u{E9}visionnel tel que tu l'as \u{E9}crit\u{202F}: elle ne change \
             rien. Un sc\u{E9}nario en est une copie avec ce qu'il change, compar\u{E9}e \u{E0} \
             elle ligne \u{E0} ligne."
        )
    );
    let inspector = &base["inspector"];
    assert_eq!(
        (
            inspector["left"]["subtitle"].clone(),
            inspector["left"]["value"].clone(),
            inspector["left"]["againstTheAim"]["said"].clone(),
            inspector["left"]["againstTheAim"]["tone"].clone(),
        ),
        (
            json!("par mois, base"),
            json!(euros("1 517")),
            json!(format!("{} sous l'objectif", euros("283"))),
            json!("bad"),
        )
    );
    assert_eq!(
        (
            inspector["cash"]["subtitle"].clone(),
            inspector["cash"]["lowest"]["label"].clone(),
            inspector["cash"]["lowest"]["value"].clone(),
            inspector["cash"]["lowest"]["tone"].clone(),
        ),
        (
            json!("base"),
            json!("Au plus bas, fin mars"),
            json!(euros("5 754")),
            json!("plain"),
        )
    );
}

/// The subject of a change titled `title` among the choices.
fn subject<'a>(choices: &'a Value, title: &str) -> &'a Value {
    (choices["subjects"].as_array().expect("its subjects").iter())
        .find(|subject| subject["title"] == json!(title))
        .unwrap_or_else(|| panic!("{title} offered"))
}

/// What a value offered says: what it is, its value in the base and how it is typed.
fn value_said(value: &Value) -> Value {
    json!([
        value["saleValue"],
        value["label"],
        value["before"],
        value["typed"]
    ])
}

/// CPT-27.14: "Ajouter un changement" offers every sale by a percentage, each sale and its values,
/// each charge with an amount, each investment, each loan and the pay aimed for, each beside its
/// value in the base; neither a share of sales nor an aid, which have no amount to change.
#[tokio::test]
async fn cpt_27_14_a_change_offers_each_value_beside_its_value_in_the_base() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let choices = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        list_scenario_choices_inner(&ports).await
    )))
    .expect("the choices read");

    let subjects = choices["subjects"].as_array().expect("its subjects");
    assert_eq!(
        subjects
            .first()
            .map(|first| (first["of"].clone(), first["title"].clone())),
        Some((json!("every_sale"), json!("Toutes les ventes")))
    );
    assert_eq!(
        value_said(&subjects[0]["values"][0]),
        json!([
            null,
            "clients, volumes, participants",
            percent("100"),
            "percentage"
        ])
    );
    let market = subject(&choices, "March\u{E9} du samedi");
    assert_eq!(
        (
            market["of"].clone(),
            market["objectId"].clone(),
            market["way"].clone()
        ),
        (
            json!("sale"),
            json!(forecast_id::sale(2).to_string()),
            json!("by_market")
        )
    );
    let markets = (market["values"].as_array().expect("its values").iter())
        .find(|value| value["saleValue"] == json!("markets"))
        .expect("its markets offered");
    assert_eq!(
        value_said(markets),
        json!(["markets", "march\u{E9}s sur l'ann\u{E9}e", "44", "months"])
    );
    let gouters = subject(&choices, "Go\u{FB}ters d'entreprise");
    assert_eq!(
        (
            gouters["values"].as_array().map(Vec::len),
            value_said(&gouters["values"][0])
        ),
        (
            Some(1),
            json!([
                "amount",
                "montant sur l'ann\u{E9}e",
                euros("4 000"),
                "amount"
            ])
        )
    );
    let ofs: Vec<&Value> = subjects.iter().map(|subject| &subject["of"]).collect();
    for of in ["charge", "investment", "loan"] {
        assert!(ofs.contains(&&json!(of)), "{of} offered");
    }
    assert!(
        (subjects.iter()).all(|subject| subject["title"] != json!("Aide \u{E0} la cr\u{E9}ation")),
        "an aid has no amount to change"
    );
    let loan = subject(&choices, "Emprunt bancaire");
    assert_eq!(
        value_said(&loan["values"][0]),
        json!([null, "montant emprunt\u{E9}", euros("10 000"), "amount"])
    );
    let pay = subjects.last().expect("the pay offered last");
    assert_eq!(
        (
            pay["of"].clone(),
            pay["title"].clone(),
            value_said(&pay["values"][0])
        ),
        (
            json!("net_pay_aimed_for"),
            json!("R\u{E9}mun\u{E9}ration vis\u{E9}e"),
            json!([null, "net par mois", euros("1 800"), "amount"])
        )
    );
}
