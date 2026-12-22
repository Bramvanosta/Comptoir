//! The operations of the forecast computed (CPT-27.23) on the example data of a fictional tea
//! room, its venue made not subject to VAT as the reference cases read it: the summary's statement
//! (AC1), its break-even, what is left, the busiest month and what it rests on (AC2), and the
//! summary with "Commandes de fêtes" added, whose cost leaves the purée de framboise and the oven
//! out (AC5). Each on SQLite as the application composes it, then in memory, every answer the
//! same.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod forecast_support;

use comptoir_example_data::{channel_id, forecast_id, recipe_id};
use comptoir_lib::commands::{
    add_forecast_sale_inner, change_forecast_charge_inner, read_forecast_summary_inner,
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
        read_forecast_summary_inner(&ports).await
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

/// AC2: the break-even with its marks and its sentence, what is left against the pay aimed for and
/// the target hourly rate, the busiest month, and what the forecast rests on.
#[tokio::test]
async fn ac2_the_summary_says_its_break_even_what_is_left_and_what_it_rests_on() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let summary = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_forecast_summary_inner(&ports).await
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
        as_json(read_forecast_summary_inner(&ports).await)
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
