//! The operations of the channels and of the sales (CPT-13.8 AC1 to AC3) on SQLite, composed as
//! the application composes them at its root (`VenueSettings`), the person at the station their
//! actor: the flows of `channels_operations.rs` and `sales_operations.rs` answer the same here,
//! the products read from Recipes and Purchasing in the unit that sells or packs them; the sale of
//! the lemonade and its packaging kept in one unit; and Activité saying the sale with its product,
//! its channel and its price. Examples of a fictional tea room in Paris.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod channels_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::sync::Arc;

use channels_support::{
    TheProducts, as_json, commande, refused, the_answers_of_ac1, the_answers_of_the_sales,
    the_channel_refusals_of_ac2, the_channel_refusals_said, the_flow_of_ac1, the_flow_of_the_sales,
    the_lemonade_sold, the_sale, the_sale_refusals_of_ac2, the_sale_refusals_said,
};
use comptoir_journal::testing::contract::time;
use comptoir_kernel::testing::FixedStationTime;
use comptoir_lib::commands::{list_channels_inner, list_shown_changes_inner, sell_product_inner};
use comptoir_lib::journal::Journal;
use serde_json::{Value, json};
use support::{FIRST_OF_DECEMBER, NOW, VenueOnSqlite, arguments, id_of, json_of, without_ids};

/// The products of the example tea room written on the database through Recipes and Purchasing.
async fn the_products_on(station: &VenueOnSqlite) -> TheProducts {
    let article =
        |name: &str, kind: &str, unit: &str| json!({ "name": name, "type": kind, "unit": unit });
    TheProducts {
        lemonade: station
            .an_article(article("Limonade exemple", "resold_as_it_is", "piece"))
            .await,
        cup: station
            .an_article(article("Gobelet exemple", "packaging", "piece"))
            .await,
        straw: station
            .an_article(article("Paille exemple", "packaging", "piece"))
            .await,
        flour: station
            .an_article(article("Farine exemple", "ingredient", "gram"))
            .await,
        cream: station
            .a_recipe(json!({
                "name": "Cr\u{E8}me exemple",
                "yield": { "value": "1", "unit": "kilogram" },
            }))
            .await,
    }
}

/// The changes Activité shows, the latest first, as JSON.
async fn the_changes_shown(station: &VenueOnSqlite) -> Vec<Value> {
    let kept = station
        .database
        .kept_station()
        .await
        .expect("the station")
        .expect("a station made");
    let journal = Journal::on(
        &station.database,
        kept,
        Arc::new(FixedStationTime::at(time(NOW), 1)),
    );
    let ports = journal.ports().await.expect("the ports");
    let page = list_shown_changes_inner(&ports, arguments(json!({})))
        .await
        .expect("the page");
    let page = json_of(page);
    page["days"]
        .as_array()
        .expect("the days")
        .iter()
        .flat_map(|day| day["changes"].as_array().expect("the changes").clone())
        .collect()
}

/// AC1: on SQLite, "Traiteur" created by its name with "10 %", "0,15 €" and "35 %" typed reads
/// them back as typed.
#[tokio::test]
async fn ac1_on_sqlite_a_channel_created_by_its_name_reads_back_10_percent_0_15_euros_and_35_percent()
 {
    let station = VenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let before = station.entries().await;

    let (answers, _) = the_flow_of_ac1(&station.ports().await).await;

    let answers: Vec<Value> = answers.into_iter().map(without_ids).collect();
    assert_eq!(answers, the_answers_of_ac1());
    assert_eq!(station.entries().await, before + 2);
}

/// AC2: on SQLite, the refusals of the channels cross with their kind and their field, and
/// nothing is written.
#[tokio::test]
async fn ac2_on_sqlite_the_refusals_of_the_channels_cross_and_write_nothing() {
    let station = VenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let ports = station.ports().await;
    let (_, id) = the_flow_of_ac1(&ports).await;
    let written = station.entries().await;
    let listed = as_json(list_channels_inner(&ports).await);

    let refusals = the_channel_refusals_of_ac2(&ports, id).await;

    assert_eq!(refusals, the_channel_refusals_said());
    assert_eq!(station.entries().await, written);
    assert_eq!(as_json(list_channels_inner(&ports).await), listed);
}

/// AC2: on SQLite, the refusals of the sales cross with their kind and their field, the products
/// read from Recipes and Purchasing, and nothing is written.
#[tokio::test]
async fn ac2_on_sqlite_the_refusals_of_the_sales_cross_and_write_nothing() {
    let station = VenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let products = the_products_on(&station).await;
    let ports = station.ports().await;
    let channel = commande(&ports).await;
    the_lemonade_sold(&ports, channel, &products)
        .await
        .expect("the lemonade sold");
    let written = station.entries().await;

    let refusals = the_sale_refusals_of_ac2(&ports, channel, &products).await;

    assert_eq!(refusals, the_sale_refusals_said());
    assert_eq!(station.entries().await, written);
}

/// AC3: on SQLite, the lemonade sold on Commande at "3,50 €" with the channel's rate and one cup a
/// piece is kept with its two entries in one unit, each naming the person at the station, and
/// Activité says the sale with the product, the channel and the price, then the cup it takes.
#[tokio::test]
async fn ac3_on_sqlite_the_lemonade_sold_on_commande_is_kept_in_one_unit_and_said_on_activite() {
    let station = VenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let products = the_products_on(&station).await;
    let ports = station.ports().await;
    let channel = commande(&ports).await;
    let none = id_of("00000000-0000-4000-8000-000000000f99");
    let refused_sale = json!({
        "product": products.the_lemonade(),
        "price": "3,50",
        "vatRate": "",
        "packaging": [
            { "articleId": products.cup, "quantityPerPiece": "1" },
            { "articleId": none, "quantityPerPiece": "1" },
        ],
    });
    let before = station.entries().await;
    let refused_answer =
        as_json(sell_product_inner(&ports, channel, arguments(refused_sale)).await);
    assert_eq!(refused(refused_answer).0, json!("unknown_article"));
    assert_eq!(station.entries().await, before);

    let sold = the_lemonade_sold(&ports, channel, &products).await;

    assert_eq!(
        without_ids(sold.expect("the lemonade sold")),
        the_sale(channel, "3,50", None, &[(products.cup, "1")])
    );
    assert_eq!(station.entries().await, before + 2);
    let changes = the_changes_shown(&station).await;
    let said = |change: &Value| {
        (
            change["said"].clone(),
            change["action"].clone(),
            change["actor"]["kind"].clone(),
            change["namesShown"]["channel"].clone(),
            change["namesShown"]["product"].clone(),
            change["namesShown"]["article"].clone(),
            change["detailShown"].clone(),
        )
    };
    let narrow = "\u{202F}";
    assert_eq!(
        [said(&changes[0]), said(&changes[1])],
        [
            (
                json!("salePackaging"),
                json!("created"),
                json!("person"),
                json!("Commande"),
                json!("Limonade exemple"),
                json!("Gobelet exemple"),
                json!(format!("Quantit\u{E9} par pi\u{E8}ce{narrow}: 1.")),
            ),
            (
                json!("sale"),
                json!("created"),
                json!("person"),
                json!("Commande"),
                json!("Limonade exemple"),
                json!("Limonade exemple"),
                json!(format!("Prix{narrow}: 3,50\u{A0}\u{20AC}.")),
            ),
        ]
    );
    assert_eq!(
        (said(&changes[2]).0, &changes[2]["namesShown"]["name"]),
        (json!("channel"), &json!("Commande"))
    );
}

/// On SQLite, the flow of the sales answers what it answers in memory.
#[tokio::test]
async fn on_sqlite_a_rate_a_price_and_packaging_changed_and_the_sale_stopped_answer_as_in_memory() {
    let station = VenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let products = the_products_on(&station).await;
    let ports = station.ports().await;
    let channel = commande(&ports).await;
    the_lemonade_sold(&ports, channel, &products)
        .await
        .expect("the lemonade sold");

    let answers = the_flow_of_the_sales(&ports, channel, &products).await;

    let answers: Vec<Value> = answers.into_iter().map(without_ids).collect();
    assert_eq!(answers, the_answers_of_the_sales(channel, &products));
}
