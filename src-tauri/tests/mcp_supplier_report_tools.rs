//! The reading tools of the supplier report (CPT-16.5), the real binary driven by rmcp's client on
//! a throwaway data folder holding the example data set: each answers what the operation of the
//! command of its screen answers (CPT-15.8, CPT-15.9) in its `*_with_exact_inner` form, the exact
//! amounts beside the figures shown, on the first channel created with labour when the call leaves
//! them out, a channel none has refused. Examples of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod mcp_example_support;
mod mcp_support;

use comptoir_example_data::{article_id, offer_id, recipe_id, supplier_id};
use comptoir_lib::commands::{
    ShownOn, compare_offers_of_article_with_exact_inner,
    read_last_price_change_of_article_with_exact_inner,
    read_purchases_of_supplier_with_exact_inner, read_supplier_report_with_exact_inner,
};
use comptoir_lib::contract::CountedParts;
use comptoir_lib::profitability::{CostsPorts, FullCostsPorts};
use mcp_example_support::{Station, client_on, example_folder, rounded};
use mcp_support::{answered, called, closed, json_of, refusal_of, without_rounded};
use serde_json::{Value, json};

/// On the first channel created, with labour: what a tool reads when the call leaves them out.
const SHOWN_ON: ShownOn = ShownOn {
    channel_id: None,
    counted_parts: CountedParts::ALL,
};

/// AC4: the purchases of Laiterie exemple: the plaque of Beurre doux 82 % at 8,95 € from 4
/// September, 9,10 € from 2 October and 9,40 € from 12 November 2026, as
/// `read_purchases_of_supplier_with_exact_inner` answers them, each exact beside.
#[tokio::test]
async fn ac4_the_purchases_of_laiterie_exemple_give_the_three_prices_of_the_plaque_as_the_command()
{
    let folder = example_folder().await;
    let client = client_on(folder.path()).await;

    let answer = answered(
        &client,
        "read_purchases_of_supplier",
        json!({ "supplierId": supplier_id::LAITERIE }),
    )
    .await;
    closed(client).await;
    let station = Station::opened(folder.path()).await;
    let (purchasing, recipes) = (station.purchasing.ports().await, station.recipes.ports());
    let read = read_purchases_of_supplier_with_exact_inner(
        &CostsPorts::of(&purchasing, &recipes),
        supplier_id::LAITERIE,
        None,
    )
    .await;
    station.closed().await;

    assert_eq!(
        without_rounded(answer.clone()),
        json_of(read.expect("the purchases"))
    );
    let curve = answer["curves"]
        .as_array()
        .expect("the curves")
        .iter()
        .find(|curve| curve["offerId"] == offer_id::BEURRE_LAITERIE.to_string())
        .unwrap_or_else(|| panic!("the curve of the plaque: {answer}"));
    let prices: Vec<(&str, &str)> = curve["prices"]["prices"]
        .as_array()
        .expect("the prices")
        .iter()
        .map(|price| {
            (
                price["day"].as_str().expect("a day"),
                price["shown"].as_str().expect("a price"),
            )
        })
        .collect();
    assert_eq!(curve["name"], "Beurre doux 82 %");
    assert_eq!(
        prices,
        [
            ("4 sept. 2026", "8,95\u{A0}\u{20AC}"),
            ("2 oct. 2026", "9,10\u{A0}\u{20AC}"),
            ("12 nov. 2026", "9,40\u{A0}\u{20AC}"),
        ]
    );
    let exact = answer["exact"]["curves"]
        .as_array()
        .expect("the exact curves")
        .iter()
        .find(|curve| curve["offerId"] == offer_id::BEURRE_LAITERIE.to_string())
        .unwrap_or_else(|| panic!("the exact curve of the plaque: {answer}"));
    let exact_prices: Vec<(&str, &str)> = exact["prices"]
        .as_array()
        .expect("the exact prices")
        .iter()
        .map(|price| (rounded(&price["amount"]), rounded(&price["figure"])))
        .collect();
    assert_eq!(
        exact_prices,
        [("8,95", "8,95"), ("9,10", "9,10"), ("9,40", "9,40")]
    );
    let plaque = answer["exact"]["offers"]
        .as_array()
        .expect("the exact offers")
        .iter()
        .find(|offer| offer["offerId"] == offer_id::BEURRE_LAITERIE.to_string())
        .unwrap_or_else(|| panic!("the exact plaque: {answer}"));
    assert_eq!(rounded(&plaque["amount"]), "9,40");
    assert_eq!(rounded(&plaque["unitPrice"]), "9,40");
    assert_eq!(rounded(&plaque["changePercent"]), "5,03");
}

/// AC5: the offers of Beurre doux 82 % compared, the carton of Grossiste exemple selected: its two
/// offers, the plaque of Laiterie exemple retained at 9,40 € the kg and the carton at 8,90 € the
/// kg, 0,50 € less, as `compare_offers_of_article_with_exact_inner` answers them, each exact beside.
#[tokio::test]
async fn ac5_the_offers_of_the_butter_compared_give_the_plaque_retained_and_the_carton_as_the_command()
 {
    let folder = example_folder().await;
    let client = client_on(folder.path()).await;

    let answer = answered(
        &client,
        "compare_offers_of_article",
        json!({ "articleId": article_id::BEURRE, "offerId": offer_id::BEURRE_GROSSISTE }),
    )
    .await;
    closed(client).await;
    let station = Station::opened(folder.path()).await;
    let (purchasing, recipes) = (station.purchasing.ports().await, station.recipes.ports());
    let venue = station.venue.ports().await;
    let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
    let read = compare_offers_of_article_with_exact_inner(
        &ports,
        article_id::BEURRE,
        Some(offer_id::BEURRE_GROSSISTE),
        SHOWN_ON,
    )
    .await;
    station.closed().await;

    assert_eq!(
        without_rounded(answer.clone()),
        json_of(read.expect("the comparison"))
    );
    let offers: Vec<(&str, &str, &str, &str, bool, bool)> = answer["offers"]
        .as_array()
        .expect("the offers")
        .iter()
        .map(|offer| {
            let text = |key: &str| offer[key].as_str().unwrap_or_default();
            (
                text("supplierName"),
                text("pack"),
                text("price"),
                text("per"),
                offer["isPreferred"] == true,
                offer["isSelected"] == true,
            )
        })
        .collect();
    assert_eq!(
        offers,
        [
            (
                "Laiterie exemple",
                "Plaque de 1 kg",
                "9,40\u{A0}\u{20AC}",
                "/ kg",
                true,
                false
            ),
            (
                "Grossiste exemple",
                "Carton de 10 kg",
                "8,90\u{A0}\u{20AC}",
                "/ kg",
                false,
                true
            ),
        ]
    );
    let exact: Vec<(&str, &str, Option<&str>)> = answer["exact"]["offers"]
        .as_array()
        .expect("the exact offers")
        .iter()
        .map(|offer| {
            (
                rounded(&offer["amount"]),
                rounded(&offer["unitPrice"]),
                offer["difference"]
                    .as_object()
                    .map(|_| rounded(&offer["difference"])),
            )
        })
        .collect();
    assert_eq!(
        exact,
        [("9,40", "9,40", None), ("89,00", "8,90", Some("-0,50"))]
    );
    assert_eq!(
        rounded(&answer["exact"]["offers"][1]["differencePercent"]),
        "-5,32"
    );
    let tart = answer["exact"]["ifChosen"]["recipes"]
        .as_array()
        .expect("the exact recipes")
        .iter()
        .find(|recipe| recipe["recipeId"] == recipe_id::TARTELETTE.to_string())
        .unwrap_or_else(|| panic!("the exact tart: {answer}"));
    assert_eq!(
        (
            rounded(&tart["before"]),
            rounded(&tart["after"]),
            rounded(&tart["rate"])
        ),
        ("3,74", "3,73", "40,54")
    );
}

/// The supplier report and the last change of the butter's price answer what the operations of
/// their commands answer.
#[tokio::test]
async fn the_report_and_the_last_change_of_a_price_answer_as_their_commands() {
    let folder = example_folder().await;
    let client = client_on(folder.path()).await;

    let report = answered(&client, "read_supplier_report", json!({})).await;
    let searched = answered(
        &client,
        "read_supplier_report",
        json!({ "since": "2026-10-01", "search": "beurre", "countedParts": { "labour": false } }),
    )
    .await;
    let change = answered(
        &client,
        "read_last_price_change_of_article",
        json!({ "articleId": article_id::BEURRE }),
    )
    .await;
    let none = answered(
        &client,
        "read_last_price_change_of_article",
        json!({ "articleId": article_id::LAIT_ENTIER }),
    )
    .await;
    closed(client).await;
    let station = Station::opened(folder.path()).await;
    let (purchasing, recipes) = (station.purchasing.ports().await, station.recipes.ports());
    let venue = station.venue.ports().await;
    let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
    let left_out = ShownOn {
        channel_id: None,
        counted_parts: CountedParts {
            labour: false,
            ..CountedParts::ALL
        },
    };
    let read_report =
        read_supplier_report_with_exact_inner(&ports, None, String::new(), SHOWN_ON).await;
    let read_searched = read_supplier_report_with_exact_inner(
        &ports,
        Some("2026-10-01".into()),
        "beurre".into(),
        left_out,
    )
    .await;
    let read_change = read_last_price_change_of_article_with_exact_inner(
        &ports,
        article_id::BEURRE,
        CountedParts::ALL,
    )
    .await;
    station.closed().await;

    let cheaper = &report["exact"]["cheaperElsewhere"][0];
    assert_eq!(cheaper["offerId"], offer_id::BEURRE_GROSSISTE.to_string());
    assert_eq!(
        (
            rounded(&cheaper["preferredUnitPrice"]),
            rounded(&cheaper["cheapestUnitPrice"]),
            rounded(&cheaper["difference"]),
            rounded(&cheaper["differencePercent"])
        ),
        ("9,40", "8,90", "0,50", "5,32")
    );
    let butter = report["exact"]["changedPrices"]
        .as_array()
        .expect("the exact prices changed")
        .iter()
        .find(|changed| changed["offerId"] == offer_id::BEURRE_LAITERIE.to_string())
        .unwrap_or_else(|| panic!("the butter changed: {report}"));
    assert_eq!(
        (
            rounded(&butter["amountBefore"]),
            rounded(&butter["amount"]),
            rounded(&butter["changePercent"])
        ),
        ("8,95", "9,40", "5,03")
    );
    assert_eq!(
        without_rounded(report),
        json_of(read_report.expect("the report"))
    );
    assert_eq!(
        without_rounded(searched),
        json_of(read_searched.expect("the report"))
    );
    let read_change = read_change
        .expect("the change")
        .expect("a change of the butter");
    let exact = &change["priceChange"]["exact"];
    assert_eq!(
        (rounded(&exact["amountBefore"]), rounded(&exact["amount"])),
        ("9,10", "9,40")
    );
    let paris_brest = exact["recipes"]
        .as_array()
        .expect("the exact recipes")
        .iter()
        .find(|recipe| recipe["recipeId"] == recipe_id::PARIS_BREST.to_string())
        .unwrap_or_else(|| panic!("the exact paris-brest: {change}"));
    assert_eq!(
        (
            rounded(&paris_brest["before"]),
            rounded(&paris_brest["after"]),
            paris_brest["rate"].clone()
        ),
        ("2,86", "2,88", Value::Null)
    );
    assert_eq!(
        without_rounded(change),
        json!({ "priceChange": json_of(read_change) })
    );
    assert_eq!(none, json!({ "priceChange": Value::Null }));
}

/// A channel none has is refused on `channelId` by the tools that read on a channel, where the
/// station falls back on the first channel, with its sentence; a day after today is refused before
/// it, as the description of `read_supplier_report` says.
#[tokio::test]
async fn a_channel_none_has_is_refused_on_channel_id_after_a_day_after_today() {
    let folder = example_folder().await;
    let client = client_on(folder.path()).await;
    let none = uuid::Uuid::nil();

    let both = called(
        &client,
        "read_supplier_report",
        json!({ "since": "2099-01-01", "channelId": none }),
    )
    .await;
    let refused = [
        called(
            &client,
            "read_supplier_report",
            json!({ "channelId": none }),
        )
        .await,
        called(
            &client,
            "compare_offers_of_article",
            json!({ "articleId": article_id::BEURRE, "channelId": none }),
        )
        .await,
    ];
    closed(client).await;

    for answer in refused {
        let (refusal, message) = refusal_of(&answer);
        assert_eq!(refusal["kind"], "unknown_channel", "{refusal}");
        assert_eq!(refusal["data"]["field"], "channelId", "{refusal}");
        assert_eq!(
            message,
            "No channel has the identifier 00000000-0000-0000-0000-000000000000."
        );
    }
    let (refusal, _) = refusal_of(&both);
    assert_eq!(refusal["kind"], "report_day_after_today", "{refusal}");
}
