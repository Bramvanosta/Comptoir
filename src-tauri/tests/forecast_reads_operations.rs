//! The operations of the forecast computed (CPT-27.23) on the example data of a fictional tea
//! room, its venue made not subject to VAT as the reference cases read it: the summary's statement
//! (AC1), its break-even, what is left, the busiest month and what it rests on (AC2), the year and
//! the cash plan (AC3), the three years (AC4), and the
//! summary with "Commandes de fêtes" added, whose cost leaves the purée de framboise and the oven
//! out (AC5). Each on SQLite as the application composes it, then in memory, every answer the
//! same.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod forecast_support;

use comptoir_example_data::{channel_id, forecast_id, recipe_id};
use comptoir_lib::commands::{
    add_forecast_sale_inner, change_forecast_charge_inner, change_forecast_inner,
    read_forecast_cash_inner, read_forecast_summary_inner, read_forecast_three_years_inner,
    read_forecast_year_inner,
};
use comptoir_lib::example_data::LoadOptions;
use forecast_support::in_memory::{
    as_json, given, on_both, the_same, the_same_but_the_ids_made, the_two_stations,
};
use serde_json::{Value, json};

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

/// The set with its forecast at a venue subject to VAT, as the application loads it.
const WITH_VAT: LoadOptions = LoadOptions {
    forecast: true,
    subject_to_vat: true,
};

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

/// The line labelled `label` of some lines.
fn line<'a>(lines: &'a Value, label: &str) -> &'a Value {
    (lines["lines"].as_array().expect("its lines").iter())
        .find(|line| line["label"] == json!(label))
        .unwrap_or_else(|| panic!("{label} said"))
}

/// What a line says: its detail and its value.
fn said(line: &Value) -> (Value, Value) {
    (line["detail"].clone(), line["value"].clone())
}

/// AC1: the first year as a statement, from the turnover to what is left, what is left in the warn
/// tone under the pay aimed for.
#[tokio::test]
async fn ac1_the_summary_says_the_first_year_as_a_statement() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let summary = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_forecast_summary_inner(&ports, None).await
    )))
    .expect("the summary read");

    assert_eq!(
        summary["toolbar"],
        json!({
            "title": "Synth\u{E8}se 2027",
            "subtitle": "La premi\u{E8}re ann\u{E9}e, sc\u{E9}nario de base",
        })
    );
    assert_eq!(summary["incomplete"], Value::Null);
    let statement = &summary["statement"];
    assert_eq!(
        (statement["title"].clone(), statement["subtitle"].clone()),
        (
            json!("La premi\u{E8}re ann\u{E9}e"),
            json!("en euros, sans TVA")
        )
    );
    assert_eq!(
        said(line(statement, "Chiffre d'affaires")),
        (
            json!("4 ventes sur 11 mois ouverts"),
            json!(euros("54 614"))
        )
    );
    assert_eq!(
        said(line(statement, "Mati\u{E8}re, emballages et \u{E9}nergie")),
        (json!("au co\u{FB}t des recettes"), json!(minus("6 198")))
    );
    assert_eq!(
        line(statement, "Frais des canaux")["value"],
        json!(minus("3 306"))
    );
    assert_eq!(
        said(line(statement, "Marge sur co\u{FB}ts variables")),
        (
            json!("82,6\u{A0}% du chiffre d'affaires"),
            json!(euros("45 111"))
        )
    );
    assert_eq!(
        line(statement, "R\u{E9}sultat avant cotisations")["value"],
        json!(euros("25 304"))
    );
    assert_eq!(
        said(line(statement, "Cotisations")),
        (
            json!("13\u{A0}% du chiffre d'affaires, le taux que tu as donn\u{E9}"),
            json!(minus("7 100"))
        )
    );
    let left = line(statement, "Ce qui te reste");
    assert_eq!(
        (said(left), left["tone"].clone()),
        (
            (
                json!(format!("{} par mois en moyenne", euros("1 517"))),
                json!(euros("18 204"))
            ),
            json!("warn")
        )
    );
}

/// CPT-27.10: each line of the statement says what it counts, which its swatch draws: the material,
/// the costs of the channels, the charges and the contributions; the turnover and the totals none.
#[tokio::test]
async fn cpt_27_10_each_line_of_the_statement_says_what_it_counts() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let summary = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_forecast_summary_inner(&ports, None).await
    )))
    .expect("the summary read");

    let parts: Vec<(Value, Value)> = (summary["statement"]["lines"].as_array())
        .expect("its lines")
        .iter()
        .map(|line| (line["label"].clone(), line["part"].clone()))
        .collect();
    assert_eq!(
        parts,
        [
            ("Chiffre d'affaires", Value::Null),
            (
                "Mati\u{E8}re, emballages et \u{E9}nergie",
                json!("material")
            ),
            ("Frais des canaux", json!("channel_fees")),
            ("Marge sur co\u{FB}ts variables", Value::Null),
            ("Charges fixes et annuelles", json!("charges")),
            ("Personnel", json!("charges")),
            (
                "D\u{E9}marrage, amortissements, int\u{E9}r\u{EA}ts",
                json!("charges")
            ),
            ("R\u{E9}sultat avant cotisations", Value::Null),
            ("Cotisations", json!("contributions")),
            ("Ce qui te reste", Value::Null),
        ]
        .map(|(label, part)| (json!(label), part))
    );
    assert!(
        (summary["restsOn"]["lines"]
            .as_array()
            .expect("its lines")
            .iter())
        .all(|line| line["part"] == Value::Null),
        "what the forecast rests on counts no part of the statement"
    );
}

/// AC2: the break-even with its marks and its sentence, what is left against the pay aimed for and
/// the target hourly rate, the busiest month, and what the forecast rests on.
#[tokio::test]
async fn ac2_the_summary_says_its_break_even_what_is_left_and_what_it_rests_on() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let summary = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_forecast_summary_inner(&ports, None).await
    )))
    .expect("the summary read");

    let break_even = &summary["breakEven"];
    let marks: Vec<Value> = (break_even["marks"].as_array().expect("its marks").iter())
        .map(|mark| mark["label"].clone())
        .collect();
    assert_eq!(
        (
            break_even["value"].clone(),
            marks,
            break_even["said"].clone()
        ),
        (
            json!(format!("{} pr\u{E9}vus", euros("54 614"))),
            vec![
                json!(format!("{} sans te verser", euros("28 459"))),
                json!(format!(
                    "{} pour {} net par mois",
                    euros("59 493"),
                    euros("1 800")
                )),
            ],
            json!(format!(
                "Il manque {} de ventes sur l'ann\u{E9}e pour te verser {} par mois.",
                euros("4 880"),
                euros("1 800")
            )),
        )
    );
    let left = &summary["whatIsLeft"];
    assert_eq!(
        (
            left["value"].clone(),
            left["againstTheAim"].clone(),
            left["hourly"].clone()
        ),
        (
            json!(euros("1 517")),
            json!({
                "said": format!("{} sous l'objectif", euros("283")),
                "tone": "warn",
                "aim": format!("objectif {} net", euros("1 800")),
            }),
            json!(format!(
                "Soit {} de l'heure sur 115 h, pour {} vis\u{E9}s.",
                euros("13,19"),
                euros("20,00")
            )),
        )
    );
    let busiest = &summary["busiestMonth"];
    assert_eq!(
        (busiest["value"].clone(), busiest["unit"].clone()),
        (json!("57 h"), json!("en juillet, sur 115 h"))
    );
    let rests_on = &summary["restsOn"];
    assert_eq!(rests_on["subtitle"], json!("au 30 nov. 2026"));
    assert_eq!(
        said(line(rests_on, "Statut")),
        (json!("sans TVA, \u{C9}tablissement"), json!("franchise"))
    );
    assert_eq!(
        line(rests_on, "Ventes mesur\u{E9}es")["value"],
        json!("7\u{A0}%")
    );
    assert_eq!(
        line(rests_on, "D\u{E9}penses sur devis ou contrat")["value"],
        json!("81\u{A0}%")
    );
    assert_eq!(
        said(line(rests_on, "Jours d'ouverture")),
        (json!("janvier ferm\u{E9}"), json!("251 jours"))
    );
}

/// "Commandes de fêtes" as CPT-27.9 adds it: 3 600 € over the year on Commande, spread from
/// January to December, 1 h for each 100 €, estimated.
fn commandes_de_fetes() -> Value {
    json!({
        "name": "Commandes de f\u{EA}tes",
        "channelId": channel_id::COMMANDE,
        "way": {
            "kind": "amount_over_the_year",
            "amount": "3600",
            "shares": ["0", "4", "6", "14", "14", "8", "4", "2", "4", "6", "8", "30"],
            "hoursPer100Euros": "1",
            "lastYearShares": null,
        },
        "source": "estimated",
        "note": null,
        "lastYear": null,
    })
}

/// The card taken on the sales of the set and on the sale added, as a sale added later joins the
/// sales the card is taken on (decisions.md, "The choices of the tickets of M4", 6).
fn the_card_on(added: &Value) -> Value {
    json!({
        "kind": {
            "kind": "share_of_sales",
            "rate": "1,75",
            "sales": {
                "kind": "named",
                "sales": [
                    forecast_id::sale(1),
                    forecast_id::sale(3),
                    forecast_id::sale(4),
                    added,
                ],
            },
        },
    })
}

/// AC5: with "Commandes de fêtes" added, its cost leaving the purée de framboise and the oven out,
/// the summary says one cost incomplete, the costs at least, what is left at most, the callout
/// names each thing missing with what to do, and "Coûts" says the recipes and what is missing.
#[tokio::test]
async fn ac5_the_summary_with_a_cost_missing_says_its_bounds_and_what_is_missing() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let summary = the_same_but_the_ids_made(on_both!(on_sqlite, in_memory, |ports| {
        let added = as_json(add_forecast_sale_inner(&ports, given(commandes_de_fetes())).await)
            .expect("the sale added");
        let card = the_card_on(&added["sale"]["id"]);
        as_json(change_forecast_charge_inner(&ports, forecast_id::charge(8), given(card)).await)
            .expect("the card taken on it");
        as_json(read_forecast_summary_inner(&ports, None).await)
    }))
    .expect("the summary read");

    assert_eq!(
        summary["toolbar"]["subtitle"],
        json!("La premi\u{E8}re ann\u{E9}e, sc\u{E9}nario de base, 1 co\u{FB}t incomplet")
    );
    let statement = &summary["statement"];
    let material = line(statement, "Mati\u{E8}re, emballages et \u{E9}nergie");
    assert!(
        (material["value"].as_str().expect("a value")).starts_with("au moins \u{2212}"),
        "{material}"
    );
    assert_eq!(material["tone"], json!("warn"));
    let left = line(statement, "Ce qui te reste");
    assert_eq!(
        (left["detail"].clone(), left["tone"].clone()),
        (
            json!(format!("au plus {} par mois en moyenne", euros("1 699"))),
            json!("warn")
        )
    );
    let callout = &summary["incomplete"];
    assert_eq!(
        callout["title"],
        json!(format!("Au plus {} par mois pour toi", euros("1 699")))
    );
    let what_to_do: Vec<(Value, Value, Value, Value)> = (callout["missing"]
        .as_array()
        .expect("what is missing")
        .iter())
    .map(|missing| {
        (
            missing["label"].clone(),
            missing["action"].clone(),
            missing["opens"].clone(),
            missing["id"].clone(),
        )
    })
    .collect();
    assert_eq!(what_to_do.len(), 2, "{callout}");
    assert_eq!(
        (
            what_to_do[0].0.clone(),
            what_to_do[0].1.clone(),
            what_to_do[0].2.clone()
        ),
        (
            json!("Pur\u{E9}e de framboise"),
            json!("Donner un prix"),
            json!("article")
        )
    );
    assert!(what_to_do[0].3.is_string(), "the article of the purée");
    assert_eq!(
        what_to_do[1],
        (
            json!("Four \u{E0} sole"),
            json!("Voir la recette"),
            json!("recipe"),
            json!(recipe_id::ENTREMETS),
        )
    );
    assert_eq!(
        said(line(&summary["restsOn"], "Co\u{FB}ts")),
        (
            json!("14 sur 15 recettes au co\u{FB}t complet"),
            json!("2 manquent")
        )
    );
}

/// AC3: the year month by month, what is left in January under zero in the bad tone, and the cash
/// plan with its lowest point said first and its end of December; at a venue subject to VAT, the
/// VAT paid back.
#[tokio::test]
async fn ac3_the_year_and_the_cash_plan_say_each_month() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let (year, cash) = the_same(on_both!(on_sqlite, in_memory, |ports| (
        as_json(read_forecast_year_inner(&ports, None).await),
        as_json(read_forecast_cash_inner(&ports, None).await),
    )));
    let (year, cash) = (year.expect("the year read"), cash.expect("the cash read"));

    assert_eq!(
        year["toolbar"],
        json!({
            "title": "L'ann\u{E9}e 2027",
            "subtitle": format!(
                "{} de chiffre d'affaires, {} pour toi",
                euros("54 614"),
                euros("18 204")
            ),
        })
    );
    let left = cells(row(&year["table"], "Ce qui te reste"));
    assert_eq!(left[0], (json!("\u{2212}\u{A0}1\u{202F}598"), json!("bad")));
    assert_eq!(year["table"]["columns"][0], json!("janv."));
    assert_eq!(
        (
            cash["callout"]["title"].clone(),
            cash["callout"]["text"].clone()
        ),
        (
            json!(format!("Au plus bas fin mars\u{202F}: {}", euros("5 754"))),
            json!(format!(
                "Les mois d'hiver ne couvrent pas tes {} de pr\u{E9}l\u{E8}vement\u{202F}; \
                 l'\u{E9}t\u{E9} les rattrape.",
                euros("1 800")
            )),
        )
    );
    let end = cells(row(&cash["table"], "Fin du mois"));
    assert_eq!(end[11].0, json!("8\u{202F}453"));
    assert!(
        (cash["table"]["rows"].as_array().expect("its rows").iter())
            .all(|row| row["label"] != json!("TVA revers\u{E9}e")),
        "no VAT paid back without VAT"
    );

    let (on_sqlite, in_memory) = the_two_stations(WITH_VAT).await;
    let cash = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_forecast_cash_inner(&ports, None).await
    )))
    .expect("the cash read");
    assert_eq!(cash["table"]["subtitle"], json!("en euros, TVA comprise"));
    row(&cash["table"], "TVA revers\u{E9}e");
}

/// AC4: the three years, what changes over them, and each year's figures, what is left a month
/// against the pay aimed for in its tone and the account at each year's end.
#[tokio::test]
async fn ac4_the_three_years_say_what_changes_and_each_year() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let years = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_forecast_three_years_inner(&ports, None).await
    )))
    .expect("the three years read");

    assert_eq!(
        years["toolbar"]["subtitle"],
        json!("2027 \u{E0} 2029, la premi\u{E8}re mois par mois")
    );
    assert_eq!(
        years["whatChanges"]["datedChanges"],
        json!({
            "label": "Charges dat\u{E9}es",
            "detail": "se changent dans Charges",
            "changes": [{
                "chargeId": forecast_id::charge(1).to_string(),
                "said": format!("Loyer \u{E0} {} d\u{E8}s janv. 2029", euros("450")),
            }],
            "noneSaid": "aucune",
        })
    );
    // CPT-27.29: the first month, changed among the 24 months of the two years after today, the
    // set's 30 November 2026.
    let first = &years["whatChanges"]["firstMonth"];
    assert_eq!(
        (
            first["label"].clone(),
            first["month"].clone(),
            first["shown"].clone()
        ),
        (
            json!("Premier mois"),
            json!("2027-01"),
            json!("janvier 2027")
        )
    );
    let choices = first["choices"].as_array().expect("its choices");
    assert_eq!(choices.len(), 24);
    assert_eq!(
        (choices[0].clone(), choices[23].clone()),
        (
            json!({"month": "2027-01", "shown": "janvier 2027"}),
            json!({"month": "2028-12", "shown": "d\u{E9}cembre 2028"}),
        )
    );
    assert_eq!(
        (
            years["whatChanges"]["secondYear"].clone(),
            years["whatChanges"]["thirdYear"].clone()
        ),
        (
            json!({"label": "Ventes 2028, sur 2027", "value": "8"}),
            json!({"label": "Ventes 2029, sur 2028", "value": "5"}),
        )
    );
    let table = &years["table"];
    assert_eq!(table["columns"], json!(["2027", "2028", "2029"]));
    assert_eq!(table["head"], json!("Les chiffres"));
    let text = |label: &str| -> Vec<Value> {
        cells(row(table, label))
            .into_iter()
            .map(|(text, _)| text)
            .collect()
    };
    assert_eq!(
        text("Chiffre d'affaires"),
        vec![
            json!(euros("54 614")),
            json!(euros("58 983")),
            json!(euros("61 932"))
        ]
    );
    assert_eq!(
        cells(row(
            table,
            &format!("Par mois, objectif {}", euros("1 800"))
        )),
        vec![
            (json!(euros("1 517")), json!("warn")),
            (json!(euros("1 795")), json!("warn")),
            (json!(euros("1 922")), json!("good")),
        ]
    );
    // CPT-27.29: the month against the pay aimed for drawn as figures, what is left not a total,
    // as the mockup draws them; the other rows say nothing of figures.
    let a_month = row(table, &format!("Par mois, objectif {}", euros("1 800")));
    assert_eq!(
        (a_month["figure"].clone(), a_month["total"].clone()),
        (json!(true), json!(false))
    );
    let left = row(table, "Ce qui te reste");
    assert_eq!(
        (left["figure"].clone(), left["total"].clone()),
        (Value::Null, json!(false))
    );
    assert_eq!(
        text("Tr\u{E9}sorerie en fin d'ann\u{E9}e"),
        vec![
            json!(euros("8 453")),
            json!(euros("8 030")),
            json!(euros("9 060"))
        ]
    );
}

/// CPT-27.29: a first month past the two years after today is proposed first, before the 24
/// months of those years, and the years follow it.
#[tokio::test]
async fn a_first_month_past_the_two_years_is_proposed_before_them() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let years = the_same(on_both!(on_sqlite, in_memory, |ports| {
        as_json(change_forecast_inner(&ports, given(json!({"firstMonth": "2029-03"}))).await)
            .expect("the first month changed");
        as_json(read_forecast_three_years_inner(&ports, None).await)
    }))
    .expect("the three years read");

    let first = &years["whatChanges"]["firstMonth"];
    assert_eq!(first["shown"], json!("mars 2029"));
    let choices = first["choices"].as_array().expect("its choices");
    assert_eq!(choices.len(), 25);
    assert_eq!(
        (choices[0].clone(), choices[1]["month"].clone()),
        (
            json!({"month": "2029-03", "shown": "mars 2029"}),
            json!("2027-01")
        )
    );
}
