//! The tools of Purchasing of the local MCP server, its real binary driven by rmcp's client on a
//! throwaway data folder: what they are listed as, what they read, what they write and with which
//! actor, what they refuse, and their pages. The data a test starts from is written before the
//! binary starts, by the person at the station, through the operations the commands call.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod mcp_example_support;
mod mcp_support;

use std::path::Path;
use std::sync::Arc;

use comptoir_kernel::{CalendarDay, Clock};
use comptoir_lib::adapters::{SystemClock, UuidV7Generator, VenueTime, system_time_zone};
use comptoir_lib::commands::{
    add_offer_inner, add_purchase_price_inner, create_article_inner, create_supplier_inner,
    list_articles_inner, list_offers_and_variants_of_article_inner, list_offers_of_article_inner,
    list_purchase_prices_of_offer_inner, list_suppliers_inner, read_article_facts_with_exact_inner,
    read_article_inner, read_supplier_inner, read_unit_price_of_article_inner,
};
use comptoir_lib::contract::{
    ArticleCreation, ArticleType, OfferAddition, PurchasePriceAddition, Quantity, Ratio,
    SupplierCreation, TypedQuantity, Unit,
};
use comptoir_lib::purchasing::Purchasing;
use comptoir_sqlite::Database;
use mcp_support::{
    CLIENT_NAME, DELETION_TOOLS, FORECAST_DELETION_TOOLS, FORECAST_READING_TOOLS,
    FORECAST_WRITING_TOOLS, IN_ONE_CALL_TOOLS, M3_READING_TOOLS, M5_READING_TOOLS,
    PROFITABILITY_READING_TOOLS, PROFITABILITY_WRITING_TOOLS, RECIPES_TOOLS, actors_journaled,
    answered, called, client_on, closed, entries_journaled, json_of, refusal_of, within,
    without_rounded,
};
use serde_json::{Value, json};
use tempfile::TempDir;
use uuid::Uuid;

/// The database of `folder` as the application leaves it, and Purchasing written by the person
/// at its station, which the data of a test is written with.
async fn opened(folder: &Path) -> (Database, Purchasing) {
    let database = Database::open(folder).await.expect("the database opens");
    let station = database
        .station(&UuidV7Generator)
        .await
        .expect("the station is made");
    let purchasing = Purchasing::of_the_person_at_the_station(
        &database,
        station,
        Arc::new(SystemClock),
        Arc::new(UuidV7Generator),
        Arc::new(VenueTime::reading(&database, Arc::new(SystemClock))),
    );
    (database, purchasing)
}

fn ratio(numerator: &str, denominator: &str) -> Ratio {
    Ratio {
        numerator: numerator.to_string(),
        denominator: denominator.to_string(),
    }
}

fn quantity(value: &str, unit: Unit) -> Quantity {
    Quantity {
        value: ratio(value, "1"),
        unit,
    }
}

fn id_of(text: &str) -> Uuid {
    Uuid::parse_str(text).expect("an identifier")
}

/// How many days before today at the venue the day is, as a read answers it beside a date.
fn days_old(day: &str) -> u32 {
    let today = system_time_zone().at(SystemClock.now()).day;
    CalendarDay::parse(day).expect("a day").days_before(&today)
}

/// The answer of a tool without the age it adds beside the date of each price: what the operation
/// answers.
fn without_days_old(mut value: Value) -> Value {
    fn strip(value: &mut Value) {
        match value {
            Value::Object(object) => {
                object.remove("daysOld");
                object.values_mut().for_each(strip);
            }
            Value::Array(values) => values.iter_mut().for_each(strip),
            _ => {}
        }
    }
    strip(&mut value);
    value
}

async fn a_supplier(purchasing: &Purchasing, name: &str) -> Uuid {
    let supplier = create_supplier_inner(
        &purchasing.ports().await,
        SupplierCreation {
            name: name.to_string(),
            note: None,
        },
    )
    .await
    .expect("the supplier is created");
    id_of(&supplier.id)
}

async fn an_article(purchasing: &Purchasing, name: &str) -> Uuid {
    let article = create_article_inner(
        &purchasing.ports().await,
        ArticleCreation {
            name: name.to_string(),
            article_type: ArticleType::Ingredient,
            unit: Unit::Kilogram,
            piece_weight: None,
            litre_weight: None,
            icon: None,
            first_offer: None,
        },
    )
    .await
    .expect("the article is created");
    id_of(&article.id)
}

/// An offer of 25 kg of the article by the supplier, priced 9,40 € from 2020-01-01.
async fn a_priced_offer(purchasing: &Purchasing, article: Uuid, supplier: Uuid) -> Uuid {
    let offer = add_offer_inner(
        &purchasing.ports().await,
        article,
        OfferAddition {
            supplier_id: supplier,
            pack_size: TypedQuantity {
                value: "25".to_string(),
                unit: Unit::Kilogram,
            },
            pack_name: Some("sac".to_string()),
            brand: None,
            range: None,
            label: None,
            link: None,
            note: None,
            variant_id: None,
            price: None,
        },
    )
    .await
    .expect("the offer is added");
    let offer = id_of(&offer.id);
    add_purchase_price_inner(
        &purchasing.ports().await,
        offer,
        PurchasePriceAddition {
            date: "2020-01-01".to_string(),
            amount: "9,40".to_string(),
        },
    )
    .await
    .expect("the price is added");
    offer
}

#[tokio::test]
async fn ac1_reading_tools_are_read_only_and_writing_tools_say_whether_they_change_an_object() {
    let folder = TempDir::new().expect("a temporary folder");
    opened(folder.path()).await.0.close().await;
    let (client, _stderr) = client_on(folder.path(), CLIENT_NAME).await;

    let tools = within("the tools are listed", client.list_all_tools())
        .await
        .expect("the tools are listed");

    // (name, read only, destructive: changes an existing object)
    let expected = [
        ("about", true, false),
        ("add_offer", false, false),
        ("add_purchase_price", false, false),
        ("add_variant", false, false),
        ("change_article", false, true),
        ("change_article_dose", false, true),
        ("change_offer", false, true),
        ("change_supplier", false, true),
        ("change_variant", false, true),
        ("choose_preferred_offer", false, true),
        ("choose_variant_for_article", false, true),
        ("correct_purchase_price", false, true),
        ("create_article", false, false),
        ("create_supplier", false, false),
        // It moves the offers of the article into its first variant.
        ("create_variants", false, true),
        ("list_articles", true, false),
        ("list_purchase_prices_of_offer", true, false),
        ("list_suppliers", true, false),
        // It asks a merge, which a person validates (CPT-15.14).
        ("merge_articles", false, true),
        ("move_offer", false, true),
        ("preview_article_dose", true, false),
        ("preview_article_merge", true, false),
        ("read_article", true, false),
    ];
    let mut listed: Vec<(String, bool, bool)> = tools
        .iter()
        .map(|tool| {
            let title = tool.title.as_deref().unwrap_or_default();
            assert!(!title.is_empty(), "{} has a title", tool.name);
            let annotations = tool.annotations.as_ref().expect("annotated");
            assert_eq!(annotations.title.as_deref(), Some(title), "{}", tool.name);
            assert_eq!(annotations.open_world_hint, Some(false), "{}", tool.name);
            (
                tool.name.to_string(),
                annotations.read_only_hint.expect("readOnlyHint"),
                annotations.destructive_hint.expect("destructiveHint"),
            )
        })
        .collect();
    // The tools of Recipes are held by tests/mcp_recipes_tools.rs, the reading tools of M2 by
    // tests/mcp_profitability_reading_tools.rs, its writing tools, the guide, the tools of the
    // deletions, those that write in one call, the reading tools of M3 and those of the invoices
    // and the spending (CPT-29.10), the reading tools of the forecast (CPT-27.17), its writing
    // tools, its deletions and its export (CPT-27.34) by
    // tests/mcp_tool_schemas.rs.
    listed.retain(|(name, _, _)| {
        name != "guide"
            && !RECIPES_TOOLS.contains(&name.as_str())
            && !DELETION_TOOLS.contains(&name.as_str())
            && !IN_ONE_CALL_TOOLS.contains(&name.as_str())
            && !M3_READING_TOOLS.iter().any(|(reading, _)| reading == name)
            && !M5_READING_TOOLS.contains(&name.as_str())
            && !FORECAST_READING_TOOLS.contains(&name.as_str())
            && !FORECAST_WRITING_TOOLS
                .iter()
                .any(|(writing, _)| writing == name)
            && !FORECAST_DELETION_TOOLS.contains(&name.as_str())
            && name != "export_forecast"
            && !PROFITABILITY_READING_TOOLS.contains(&name.as_str())
            && !PROFITABILITY_WRITING_TOOLS
                .iter()
                .any(|(writing, _)| writing == name)
    });
    listed.sort();
    let expected: Vec<(String, bool, bool)> = expected
        .iter()
        .map(|(name, read_only, destructive)| (name.to_string(), *read_only, *destructive))
        .collect();
    assert_eq!(listed, expected);
    // The tools of the deletions ask them as requests (CPT-16.3): no other deletes.
    assert!(
        tools
            .iter()
            .filter(|tool| !DELETION_TOOLS.contains(&tool.name.as_ref())
                && !FORECAST_DELETION_TOOLS.contains(&tool.name.as_ref()))
            .all(|tool| !tool.name.contains("delete")
                && !tool.name.contains("remove")
                && !tool
                    .description
                    .as_deref()
                    .unwrap_or_default()
                    .contains("Deletes")),
        "no tool deletes"
    );
    closed(client).await;
}

#[tokio::test]
async fn ac2_the_reading_tools_return_what_the_operations_return() {
    let folder = TempDir::new().expect("a temporary folder");
    let (database, purchasing) = opened(folder.path()).await;
    let supplier = a_supplier(&purchasing, "Fournisseur exemple").await;
    let priced = an_article(&purchasing, "Farine exemple").await;
    let without_offer = an_article(&purchasing, "Sucre exemple").await;
    let offer = a_priced_offer(&purchasing, priced, supplier).await;
    let ports = purchasing.ports().await;
    let articles = list_articles_inner(&ports).await.expect("the articles");
    let suppliers = list_suppliers_inner(&ports).await.expect("the suppliers");
    let prices = list_purchase_prices_of_offer_inner(&ports, offer)
        .await
        .expect("the prices");
    let mut read = Vec::new();
    for article in [priced, without_offer] {
        let listed = list_offers_and_variants_of_article_inner(&ports, article)
            .await
            .expect("its offers");
        let facts = json_of(
            read_article_facts_with_exact_inner(&ports, article)
                .await
                .expect("its facts"),
        );
        read.push(json!({
            "article": json_of(read_article_inner(&ports, article).await.expect("the article")),
            "unitPrice": json_of(
                read_unit_price_of_article_inner(&ports, article).await.expect("its unit price")
            ),
            "offers": json_of(listed.offers),
            "variants": json_of(listed.variants),
            "facts": facts["facts"],
            "exact": facts["exact"],
        }));
    }
    drop(purchasing);
    database.close().await;
    let (client, _stderr) = client_on(folder.path(), CLIENT_NAME).await;

    let listed = answered(&client, "list_articles", json!({})).await;
    let farine = answered(&client, "read_article", json!({"id": priced})).await;
    let sucre = answered(&client, "read_article", json!({"id": without_offer})).await;
    let listed_prices = answered(
        &client,
        "list_purchase_prices_of_offer",
        json!({"offerId": offer}),
    )
    .await;
    let listed_suppliers = answered(&client, "list_suppliers", json!({})).await;

    let mut articles = json_of(articles);
    articles["next"] = Value::Null;
    assert_eq!(without_days_old(without_rounded(listed.clone())), articles);
    assert_eq!(without_days_old(without_rounded(farine.clone())), read[0]);
    assert_eq!(without_days_old(without_rounded(sucre.clone())), read[1]);
    let mut prices = json_of(prices);
    prices["next"] = Value::Null;
    assert_eq!(
        without_days_old(without_rounded(listed_prices.clone())),
        prices
    );
    // Beside the date of each price, how many days before today it is.
    let age = json!(days_old("2020-01-01"));
    assert_eq!(listed["articles"][0]["unitPrice"]["daysOld"], age);
    assert_eq!(farine["unitPrice"]["daysOld"], age);
    assert_eq!(farine["offers"][0]["currentPrice"]["daysOld"], age);
    assert_eq!(farine["offers"][0]["unitPrice"]["daysOld"], age);
    assert_eq!(listed_prices["prices"][0]["daysOld"], age);
    assert_eq!(farine["variants"], json!([]));
    assert_eq!(farine["offers"][0]["variantId"], Value::Null);
    let mut suppliers = json_of(suppliers);
    suppliers["next"] = Value::Null;
    assert_eq!(listed_suppliers, suppliers);
    // 9,40 € the 25 kg: 0,376 € the kilogram, rounded to the cent beside its exact ratio.
    assert_eq!(
        listed["articles"][0]["unitPrice"]["amount"],
        json!({"numerator": "47", "denominator": "125", "rounded": "0,38"})
    );
    assert_eq!(
        farine["offers"][0]["packSize"]["value"],
        json!({"numerator": "25", "denominator": "1", "rounded": "25,00"})
    );
    assert_eq!(
        listed_prices["prices"][0]["amount"],
        json!({"numerator": "47", "denominator": "5", "rounded": "9,40"})
    );
    // The article without an offer has no unit price, and says why.
    let no_price = json!({"outcome": "not_priced", "reason": "no_offer"});
    assert_eq!(listed["articles"][1]["name"], "Sucre exemple");
    assert_eq!(listed["articles"][1]["unitPrice"], no_price);
    assert_eq!(sucre["unitPrice"], no_price);
    assert_eq!(sucre["offers"], json!([]));
    closed(client).await;
}

#[tokio::test]
async fn ac3_each_writing_tool_writes_what_the_operations_read_journaled_as_the_assistant() {
    let folder = TempDir::new().expect("a temporary folder");
    opened(folder.path()).await.0.close().await;
    let (client, _stderr) = client_on(folder.path(), CLIENT_NAME).await;

    let first = answered(
        &client,
        "create_supplier",
        json!({"name": "Fournisseur exemple"}),
    )
    .await;
    let second = answered(
        &client,
        "create_supplier",
        json!({"name": "Moulin exemple", "note": "Livre le mardi, un exemple."}),
    )
    .await;
    let article = answered(
        &client,
        "create_article",
        json!({
            "name": "Farine exemple",
            "type": "ingredient",
            "unit": "kilogram",
            "pieceWeight": {"value": "0,5", "unit": "kilogram"},
        }),
    )
    .await;
    let article_id = article["id"].clone();
    let first_offer = answered(
        &client,
        "add_offer",
        json!({
            "articleId": article_id,
            "supplierId": first["id"],
            "packSize": {"value": "25", "unit": "kilogram"},
        }),
    )
    .await;
    let second_offer = answered(
        &client,
        "add_offer",
        json!({
            "articleId": article_id,
            "supplierId": second["id"],
            "packSize": {"value": "10", "unit": "kilogram"},
            "packName": "sac",
        }),
    )
    .await;
    let chosen = answered(
        &client,
        "choose_preferred_offer",
        json!({"articleId": article_id, "offerId": second_offer["id"]}),
    )
    .await;
    answered(
        &client,
        "change_offer",
        json!({"id": first_offer["id"], "packSize": {"value": "12,5", "unit": "kilogram"}, "packName": "sac"}),
    )
    .await;
    let price = answered(
        &client,
        "add_purchase_price",
        json!({"offerId": second_offer["id"], "date": "2020-01-01", "amount": "9,4"}),
    )
    .await;
    let corrected = answered(
        &client,
        "correct_purchase_price",
        json!({"id": price["id"], "amount": "1 250,05"}),
    )
    .await;
    answered(
        &client,
        "change_article",
        json!({"id": article_id, "name": "Farine de blé exemple", "pieceWeight": null}),
    )
    .await;
    answered(
        &client,
        "change_supplier",
        json!({"id": second["id"], "note": null}),
    )
    .await;
    closed(client).await;

    assert_eq!(chosen["offers"][0]["id"], second_offer["id"]);
    assert_eq!(
        corrected["amount"],
        json!({"numerator": "25001", "denominator": "20", "rounded": "1250,05"})
    );
    let (database, purchasing) = opened(folder.path()).await;
    let ports = purchasing.ports().await;
    let article_id = id_of(article_id.as_str().expect("an identifier"));
    let read = read_article_inner(&ports, article_id)
        .await
        .expect("the article");
    let offers = list_offers_of_article_inner(&ports, article_id)
        .await
        .expect("its offers")
        .offers;
    let second_offer_id = id_of(second_offer["id"].as_str().expect("an identifier"));
    let prices = list_purchase_prices_of_offer_inner(&ports, second_offer_id)
        .await
        .expect("its prices");
    let supplier = read_supplier_inner(&ports, id_of(second["id"].as_str().expect("an id")))
        .await
        .expect("the supplier");
    let first_supplier = read_supplier_inner(&ports, id_of(first["id"].as_str().expect("an id")))
        .await
        .expect("the supplier");
    drop(purchasing);
    database.close().await;
    assert_eq!(read.name, "Farine de blé exemple");
    assert_eq!(read.piece_weight, None);
    assert_eq!(first_supplier.name, "Fournisseur exemple");
    assert_eq!(
        (supplier.name.as_str(), supplier.note),
        ("Moulin exemple", None)
    );
    let packs: Vec<(String, Quantity, Option<String>, bool)> = offers
        .into_iter()
        .map(|offer| {
            (
                offer.id,
                offer.pack_size,
                offer.pack_name,
                offer.is_preferred,
            )
        })
        .collect();
    assert_eq!(
        packs,
        [
            (
                second_offer_id.to_string(),
                quantity("10", Unit::Kilogram),
                Some("sac".to_string()),
                true
            ),
            (
                first_offer["id"].as_str().expect("an id").to_string(),
                Quantity {
                    value: ratio("25", "2"),
                    unit: Unit::Kilogram
                },
                Some("sac".to_string()),
                false
            ),
        ]
    );
    let dated: Vec<(String, Ratio)> = prices
        .prices
        .into_iter()
        .map(|price| (price.date, price.amount))
        .collect();
    assert_eq!(dated, [("2020-01-01".to_string(), ratio("25001", "20"))]);
    let actors = actors_journaled(folder.path()).await;
    let entries = [
        ("supplier", "created"),
        ("supplier", "created"),
        ("article", "created"),
        ("offer", "created"),
        ("offer", "created"),
        // The choice of the preferred offer changes the one it leaves, then the one it takes.
        ("offer", "changed"),
        ("offer", "changed"),
        ("offer", "changed"),
        ("purchase-price", "created"),
        ("purchase-price", "changed"),
        ("article", "changed"),
        ("supplier", "changed"),
    ]
    .map(|(kind, action)| (kind.to_string(), action.to_string()));
    assert_eq!(entries_journaled(folder.path()).await, entries);
    assert_eq!(actors.len(), entries.len(), "{actors:?}");
    assert!(
        actors
            .iter()
            .all(|actor| actor == &("assistant".to_string(), Some(CLIENT_NAME.to_string()))),
        "{actors:?}"
    );
}

#[tokio::test]
async fn ac4_a_refused_write_writes_nothing_and_says_which_rule_with_its_kind() {
    let folder = TempDir::new().expect("a temporary folder");
    let (database, purchasing) = opened(folder.path()).await;
    let supplier = a_supplier(&purchasing, "Fournisseur exemple").await;
    let article = an_article(&purchasing, "Farine exemple").await;
    let offer = a_priced_offer(&purchasing, article, supplier).await;
    let price = list_purchase_prices_of_offer_inner(&purchasing.ports().await, offer)
        .await
        .expect("its prices")
        .prices[0]
        .id
        .clone();
    drop(purchasing);
    database.close().await;
    let unknown = Uuid::nil();
    let (client, _stderr) = client_on(folder.path(), CLIENT_NAME).await;
    let before = (
        actors_journaled(folder.path()).await,
        answered(&client, "list_articles", json!({})).await,
        answered(&client, "list_suppliers", json!({})).await,
        answered(&client, "read_article", json!({"id": article})).await,
        answered(
            &client,
            "list_purchase_prices_of_offer",
            json!({"offerId": offer}),
        )
        .await,
    );
    // (tool, arguments, kind, field, what the message says)
    let refusals = [
        (
            "create_article",
            json!({"name": " ", "type": "ingredient", "unit": "kilogram"}),
            "invalid_input",
            Some("name"),
            "",
        ),
        (
            "create_article",
            json!({"name": "Sucre exemple", "type": "ingredient", "unit": "kilogram",
                   "pieceWeight": {"value": "un demi", "unit": "gram"}}),
            "invalid_input",
            Some("pieceWeight.value"),
            "is not a decimal number",
        ),
        (
            "change_article",
            json!({"id": unknown, "name": "Sucre exemple"}),
            "unknown_article",
            None,
            "",
        ),
        (
            "create_supplier",
            json!({"name": "FOURNISSEUR EXEMPLE"}),
            "supplier_name_already_used",
            None,
            "",
        ),
        (
            "change_supplier",
            json!({"id": unknown, "name": "Moulin exemple"}),
            "unknown_supplier",
            None,
            "",
        ),
        (
            "add_offer",
            json!({"articleId": article, "supplierId": supplier,
                   "packSize": {"value": "0", "unit": "kilogram"}}),
            "invalid_input",
            Some("packSize"),
            "",
        ),
        (
            "add_offer",
            json!({"articleId": article, "supplierId": supplier,
                   "packSize": {"value": "1.250", "unit": "kilogram"}}),
            "invalid_input",
            Some("packSize.value"),
            "could be a thousand or a decimal",
        ),
        (
            "change_offer",
            json!({"id": offer, "packSize": {"value": "douze", "unit": "kilogram"}}),
            "invalid_input",
            Some("packSize.value"),
            "is not a decimal number",
        ),
        (
            "choose_preferred_offer",
            json!({"articleId": article, "offerId": unknown}),
            "unknown_offer",
            None,
            "",
        ),
        (
            "add_purchase_price",
            json!({"offerId": offer, "date": "2020-01-01", "amount": "9,40"}),
            "date_already_priced",
            None,
            "",
        ),
        (
            "add_purchase_price",
            json!({"offerId": offer, "date": "2020-02-30", "amount": "9,40"}),
            "invalid_input",
            Some("date"),
            "",
        ),
        (
            "add_purchase_price",
            json!({"offerId": offer, "date": "2020-02-01", "amount": "neuf euros"}),
            "invalid_input",
            Some("amount"),
            "is not an amount",
        ),
        (
            "add_offer",
            json!({"articleId": article, "supplierId": supplier,
                   "packSize": {"value": "-5", "unit": "kilogram"}}),
            "invalid_input",
            Some("packSize"),
            "",
        ),
        (
            "add_purchase_price",
            json!({"offerId": offer, "date": "2020-02-01", "amount": "1".repeat(41)}),
            "invalid_input",
            Some("amount"),
            "is not an amount",
        ),
        (
            "correct_purchase_price",
            json!({"id": price, "amount": "-1"}),
            "invalid_input",
            Some("amount"),
            "",
        ),
    ];

    for (tool, arguments, kind, field, said) in refusals {
        let answer = called(&client, tool, arguments.clone()).await;

        let case = format!("{tool} {arguments}: {answer:?}");
        let (structured, message) = refusal_of(&answer);
        assert_eq!(structured["kind"], kind, "{case}");
        assert!(message.contains(said), "{case}");
        if let Some(field) = field {
            assert_eq!(structured["data"]["field"], field, "{case}");
        }
    }
    let after = (
        actors_journaled(folder.path()).await,
        answered(&client, "list_articles", json!({})).await,
        answered(&client, "list_suppliers", json!({})).await,
        answered(&client, "read_article", json!({"id": article})).await,
        answered(
            &client,
            "list_purchase_prices_of_offer",
            json!({"offerId": offer}),
        )
        .await,
    );
    assert_eq!(after, before);
    closed(client).await;
}

#[tokio::test]
async fn ac5_fifty_one_articles_are_read_in_a_page_of_fifty_then_a_page_of_the_last() {
    let folder = TempDir::new().expect("a temporary folder");
    let (database, purchasing) = opened(folder.path()).await;
    for number in 1..=51 {
        an_article(&purchasing, &format!("Article exemple {number:02}")).await;
    }
    drop(purchasing);
    database.close().await;
    let (client, _stderr) = client_on(folder.path(), CLIENT_NAME).await;

    let first = answered(&client, "list_articles", json!({})).await;
    let next = first["next"].clone();
    let second = answered(&client, "list_articles", json!({"after": next})).await;

    let names = |page: &Value| -> Vec<String> {
        page["articles"]
            .as_array()
            .expect("the articles")
            .iter()
            .map(|article| article["name"].as_str().expect("a name").to_string())
            .collect()
    };
    let expected: Vec<String> = (1..=50)
        .map(|number| format!("Article exemple {number:02}"))
        .collect();
    assert_eq!(names(&first), expected);
    assert!(next.is_string(), "{next}");
    assert_eq!(names(&second), ["Article exemple 51"]);
    assert_eq!(second["next"], Value::Null);
    closed(client).await;
}

#[tokio::test]
async fn the_suppliers_and_the_prices_of_an_offer_are_read_in_pages_of_fifty_too() {
    let folder = TempDir::new().expect("a temporary folder");
    let (database, purchasing) = opened(folder.path()).await;
    let mut suppliers = Vec::new();
    for number in 1..=51 {
        suppliers.push(a_supplier(&purchasing, &format!("Fournisseur exemple {number:02}")).await);
    }
    let article = an_article(&purchasing, "Farine exemple").await;
    let offer = a_priced_offer(&purchasing, article, suppliers[0]).await;
    // 2020-01-01 is priced already: fifty days more, in February and March.
    for day in 0..50 {
        add_purchase_price_inner(
            &purchasing.ports().await,
            offer,
            PurchasePriceAddition {
                date: format!("2020-{:02}-{:02}", 2 + day / 28, 1 + day % 28),
                amount: "9,40".to_string(),
            },
        )
        .await
        .expect("the price is added");
    }
    let prices = list_purchase_prices_of_offer_inner(&purchasing.ports().await, offer)
        .await
        .expect("its prices")
        .prices;
    drop(purchasing);
    database.close().await;
    let (client, _stderr) = client_on(folder.path(), CLIENT_NAME).await;

    let first = answered(&client, "list_suppliers", json!({})).await;
    let second = answered(&client, "list_suppliers", json!({"after": first["next"]})).await;
    let first_prices = answered(
        &client,
        "list_purchase_prices_of_offer",
        json!({"offerId": offer}),
    )
    .await;
    let rest = answered(
        &client,
        "list_purchase_prices_of_offer",
        json!({"offerId": offer, "after": first_prices["next"]}),
    )
    .await;

    let named = |page: &Value, key: &str, field: &str| -> Vec<String> {
        page[key]
            .as_array()
            .expect("a page")
            .iter()
            .map(|object| object[field].as_str().expect("a text").to_string())
            .collect()
    };
    let expected: Vec<String> = (1..=50)
        .map(|number| format!("Fournisseur exemple {number:02}"))
        .collect();
    assert_eq!(named(&first, "suppliers", "name"), expected);
    assert_eq!(
        named(&second, "suppliers", "name"),
        ["Fournisseur exemple 51"]
    );
    assert_eq!(second["next"], Value::Null);
    let ids: Vec<String> = prices.into_iter().map(|price| price.id).collect();
    assert_eq!(ids.len(), 51);
    assert_eq!(named(&first_prices, "prices", "id"), ids[..50]);
    assert_eq!(named(&rest, "prices", "id"), ids[50..]);
    assert_eq!(rest["prices"][0]["date"], "2020-01-01");
    assert_eq!(rest["next"], Value::Null);
    closed(client).await;
}

#[tokio::test]
async fn arguments_of_another_shape_are_refused_as_an_error_of_the_tool_naming_their_field() {
    let folder = TempDir::new().expect("a temporary folder");
    let (database, purchasing) = opened(folder.path()).await;
    a_supplier(&purchasing, "Fournisseur exemple").await;
    an_article(&purchasing, "Farine exemple").await;
    drop(purchasing);
    database.close().await;
    let (client, _stderr) = client_on(folder.path(), CLIENT_NAME).await;
    let before = actors_journaled(folder.path()).await;
    // (tool, arguments, the field refused)
    let refusals = [
        (
            "create_supplier",
            json!({"name": "Moulin exemple", "colour": "rouge"}),
            "colour",
        ),
        ("create_supplier", json!({}), "name"),
        (
            "create_article",
            json!({"name": "Sucre exemple", "type": "ingredient", "unit": "kilogram",
                   "pieceWeight": null}),
            "pieceWeight",
        ),
        (
            "add_offer",
            json!({"articleId": Uuid::nil(), "supplierId": Uuid::nil(),
                   "packSize": {"value": 25, "unit": "kilogram"}}),
            "packSize.value",
        ),
        ("read_article", json!({"id": "abc"}), "id"),
        ("list_articles", json!({"after": "abc"}), "after"),
        ("about", json!({"station": "abc"}), "station"),
    ];

    for (tool, arguments, field) in refusals {
        let answer = called(&client, tool, arguments.clone()).await;

        let (refusal, _) = refusal_of(&answer);
        let case = format!("{tool} {arguments}: {refusal}");
        assert_eq!(refusal["kind"], "invalid_input", "{case}");
        assert_eq!(refusal["data"]["field"], field, "{case}");
    }
    assert_eq!(actors_journaled(folder.path()).await, before);
    let first = answered(&client, "list_articles", json!({})).await;
    let after_null = answered(&client, "list_articles", json!({"after": null})).await;
    assert_eq!(after_null, first);
    assert_eq!(first["articles"][0]["name"], "Farine exemple");
    closed(client).await;
}

#[tokio::test]
async fn an_offer_keeps_its_details_which_the_assistant_writes_reads_and_removes() {
    let folder = TempDir::new().expect("a temporary folder");
    opened(folder.path()).await.0.close().await;
    let (client, _stderr) = client_on(folder.path(), CLIENT_NAME).await;
    let supplier = answered(
        &client,
        "create_supplier",
        json!({"name": "Fournisseur exemple"}),
    )
    .await;
    let article = answered(
        &client,
        "create_article",
        json!({"name": "Chocolat exemple", "type": "ingredient", "unit": "kilogram"}),
    )
    .await;

    let added = answered(
        &client,
        "add_offer",
        json!({
            "articleId": article["id"],
            "supplierId": supplier["id"],
            "packSize": {"value": "5", "unit": "kilogram"},
            "brand": "Marque exemple",
            "range": "Gamme exemple, pistoles",
            "label": "bio",
            "link": "https://fournisseur.example/produit",
            "note": "Un exemple de note.",
        }),
    )
    .await;
    let changed = answered(
        &client,
        "change_offer",
        json!({"id": added["id"], "brand": null, "note": "Une autre note exemple."}),
    )
    .await;
    let read = answered(&client, "read_article", json!({"id": article["id"]})).await;
    let refused = called(
        &client,
        "add_offer",
        json!({
            "articleId": article["id"],
            "supplierId": supplier["id"],
            "packSize": {"value": "1", "unit": "kilogram"},
            "link": "fournisseur.example/produit",
        }),
    )
    .await;
    closed(client).await;

    assert_eq!(
        added["details"],
        json!({
            "brand": "Marque exemple",
            "range": "Gamme exemple, pistoles",
            "label": "bio",
            "link": "https://fournisseur.example/produit",
            "note": "Un exemple de note.",
        })
    );
    let details = json!({
        "brand": null,
        "range": "Gamme exemple, pistoles",
        "label": "bio",
        "link": "https://fournisseur.example/produit",
        "note": "Une autre note exemple.",
    });
    assert_eq!(changed["details"], details);
    assert_eq!(read["offers"][0]["details"], details);
    let (refusal, _) = refusal_of(&refused);
    assert_eq!(refusal["kind"], "invalid_input", "{refusal}");
    assert_eq!(refusal["data"]["field"], "link", "{refusal}");
}

/// The price `add_offer` takes since the acceptance of 0.2.0: the offer and its first price in
/// one write; a price refused keeps neither.
#[tokio::test]
async fn an_offer_is_added_with_its_first_price_and_a_price_refused_keeps_neither() {
    let folder = TempDir::new().expect("a temporary folder");
    opened(folder.path()).await.0.close().await;
    let (client, _stderr) = client_on(folder.path(), CLIENT_NAME).await;
    let supplier = answered(
        &client,
        "create_supplier",
        json!({"name": "Fournisseur exemple"}),
    )
    .await;
    let article = answered(
        &client,
        "create_article",
        json!({"name": "Farine exemple", "type": "ingredient", "unit": "kilogram"}),
    )
    .await;
    let offer = |amount: &str| {
        json!({
            "articleId": article["id"],
            "supplierId": supplier["id"],
            "packSize": {"value": "25", "unit": "kilogram"},
            "packName": "sac",
            "price": {"date": "2025-11-12", "amount": amount},
        })
    };

    let refused = called(&client, "add_offer", offer("-1")).await;
    let added = answered(&client, "add_offer", offer("23,50")).await;
    let read = answered(&client, "read_article", json!({"id": article["id"]})).await;
    closed(client).await;

    let (refusal, _) = refusal_of(&refused);
    assert_eq!(refusal["kind"], "invalid_input", "{refusal}");
    assert_eq!(refusal["data"]["field"], "amount", "{refusal}");
    assert_eq!(added["currentPrice"]["date"], "2025-11-12", "{added}");
    // Like every price the tools answer, with how many days before today it is.
    assert_eq!(
        added["currentPrice"]["daysOld"],
        json!(days_old("2025-11-12")),
        "{added}"
    );
    assert_eq!(read["offers"].as_array().map(Vec::len), Some(1), "{read}");
    assert_eq!(
        read["offers"][0]["currentPrice"]["amount"]["rounded"], "23,50",
        "{read}"
    );
}

#[tokio::test]
async fn an_assistant_gives_an_article_variants_their_offers_and_chooses_the_variant_for_it() {
    let folder = TempDir::new().expect("a temporary folder");
    opened(folder.path()).await.0.close().await;
    let (client, _stderr) = client_on(folder.path(), CLIENT_NAME).await;
    let supplier = answered(
        &client,
        "create_supplier",
        json!({"name": "Fournisseur exemple"}),
    )
    .await;
    let article = answered(
        &client,
        "create_article",
        json!({"name": "Chocolat exemple", "type": "ingredient", "unit": "kilogram"}),
    )
    .await;
    let other = answered(
        &client,
        "create_article",
        json!({"name": "Sucre exemple", "type": "ingredient", "unit": "kilogram"}),
    )
    .await;
    let first_offer = answered(
        &client,
        "add_offer",
        json!({"articleId": article["id"], "supplierId": supplier["id"],
               "packSize": {"value": "10", "unit": "kilogram"}}),
    )
    .await;
    answered(
        &client,
        "add_purchase_price",
        json!({"offerId": first_offer["id"], "date": "2020-01-01", "amount": "94"}),
    )
    .await;

    let created = answered(
        &client,
        "create_variants",
        json!({"articleId": article["id"], "firstName": "64 %", "name": "70 %",
               "litreWeight": {"value": "1,2", "unit": "kilogram"}}),
    )
    .await;
    let variant_of = |answer: &Value, name: &str| -> Value {
        answer["variants"]
            .as_array()
            .expect("the variants")
            .iter()
            .find(|variant| variant["name"] == name)
            .cloned()
            .unwrap_or_else(|| panic!("the variant {name}: {answer}"))
    };
    let sixty_four = variant_of(&created, "64 %")["id"].clone();
    let seventy = variant_of(&created, "70 %")["id"].clone();
    let without_variant = called(
        &client,
        "add_offer",
        json!({"articleId": article["id"], "supplierId": supplier["id"],
               "packSize": {"value": "5", "unit": "kilogram"}}),
    )
    .await;
    let second_offer = answered(
        &client,
        "add_offer",
        json!({"articleId": article["id"], "supplierId": supplier["id"], "variantId": seventy,
               "packSize": {"value": "5", "unit": "kilogram"}}),
    )
    .await;
    answered(
        &client,
        "add_purchase_price",
        json!({"offerId": second_offer["id"], "date": "2020-01-01", "amount": "60"}),
    )
    .await;
    let third_offer = answered(
        &client,
        "add_offer",
        json!({"articleId": article["id"], "supplierId": supplier["id"], "variantId": seventy,
               "packSize": {"value": "1", "unit": "kilogram"}}),
    )
    .await;
    let chosen_in_its_variant = answered(
        &client,
        "choose_preferred_offer",
        json!({"articleId": article["id"], "offerId": third_offer["id"]}),
    )
    .await;
    answered(
        &client,
        "choose_preferred_offer",
        json!({"articleId": article["id"], "offerId": second_offer["id"]}),
    )
    .await;
    let added = answered(
        &client,
        "add_variant",
        json!({"articleId": article["id"], "name": "50 %",
               "pieceWeight": {"value": "0,01", "unit": "kilogram"}}),
    )
    .await;
    let fifty = variant_of(&added, "50 %")["id"].clone();
    let renamed = answered(
        &client,
        "change_variant",
        json!({"id": fifty, "name": "55 %", "pieceWeight": null}),
    )
    .await;
    let for_the_article = answered(
        &client,
        "choose_variant_for_article",
        json!({"id": seventy}),
    )
    .await;
    // (tool, arguments, kind)
    let refusals = [
        (
            "choose_variant_for_article",
            json!({"id": fifty}),
            "variant_without_offer",
        ),
        (
            "add_variant",
            json!({"articleId": other["id"], "name": "Blond"}),
            "article_without_variants",
        ),
        (
            "create_variants",
            json!({"articleId": article["id"], "firstName": "Noir", "name": "Lait"}),
            "article_has_variants",
        ),
        (
            "add_variant",
            json!({"articleId": article["id"], "name": "64 %"}),
            "variant_name_already_used",
        ),
        (
            "change_variant",
            json!({"id": Uuid::nil(), "name": "80 %"}),
            "unknown_variant",
        ),
    ];
    let mut refused = Vec::new();
    for (tool, arguments, kind) in refusals {
        refused.push((called(&client, tool, arguments.clone()).await, kind));
    }
    let listed = answered(&client, "list_articles", json!({})).await;
    closed(client).await;

    // The first variant holds the offer the article had, and is the variant for it.
    let first = variant_of(&created, "64 %");
    assert_eq!(first["isForTheArticle"], true);
    assert_eq!(first["offerCount"], 1);
    assert_eq!(first["unitPrice"]["offerId"], first_offer["id"]);
    assert_eq!(first["unitPrice"]["daysOld"], json!(days_old("2020-01-01")));
    let second = variant_of(&created, "70 %");
    assert_eq!(
        (
            second["isForTheArticle"].clone(),
            second["offerCount"].clone()
        ),
        (json!(false), json!(0))
    );
    assert_eq!(second["unitPrice"], Value::Null);
    assert_eq!(
        second["litreWeight"],
        json!({"value": {"numerator": "6", "denominator": "5", "rounded": "1,20"}, "unit": "kilogram"})
    );
    assert_eq!(created["offers"][0]["variantId"], sixty_four);
    let (refusal, _) = refusal_of(&without_variant);
    assert_eq!(refusal["kind"], "invalid_input", "{refusal}");
    assert_eq!(refusal["data"]["field"], "variantId", "{refusal}");
    assert_eq!(second_offer["variantId"], seventy);
    assert_eq!(second_offer["isPreferredInVariant"], true);
    assert_eq!(third_offer["isPreferredInVariant"], false);
    // Chosen in its variant, which is not the variant for the article: the article keeps its own.
    let third_read = chosen_in_its_variant["offers"]
        .as_array()
        .expect("the offers")
        .iter()
        .find(|offer| offer["id"] == third_offer["id"])
        .cloned()
        .expect("the third offer");
    assert_eq!(
        (
            third_read["isPreferredInVariant"].clone(),
            third_read["isPreferred"].clone()
        ),
        (json!(true), json!(false))
    );
    let fifty_five = variant_of(&renamed, "55 %");
    assert_eq!(fifty_five["pieceWeight"], Value::Null);
    assert_eq!(
        variant_of(&added, "50 %")["pieceWeight"]["unit"],
        "kilogram"
    );
    // The variant for the article gives it its preferred offer: 60 € the 5 kg, 12 € a kilogram.
    assert_eq!(
        variant_of(&for_the_article, "70 %")["isForTheArticle"],
        true
    );
    assert_eq!(
        variant_of(&for_the_article, "64 %")["isForTheArticle"],
        false
    );
    assert_eq!(for_the_article["unitPrice"]["offerId"], second_offer["id"]);
    assert_eq!(for_the_article["unitPrice"]["amount"]["rounded"], "12,00");
    assert_eq!(
        for_the_article["unitPrice"]["daysOld"],
        json!(days_old("2020-01-01"))
    );
    assert_eq!(
        listed["articles"][0]["unitPrice"]["offerId"],
        second_offer["id"]
    );
    for (answer, kind) in refused {
        let (refusal, _) = refusal_of(&answer);
        assert_eq!(refusal["kind"], kind, "{refusal}");
    }
    let entries = entries_journaled(folder.path()).await;
    let variants_created = entries
        .iter()
        .filter(|entry| *entry == &("variant".to_string(), "created".to_string()))
        .count();
    assert_eq!(variants_created, 3, "{entries:?}");
    assert!(
        entries.contains(&("variant".to_string(), "changed".to_string())),
        "{entries:?}"
    );
    let actors = actors_journaled(folder.path()).await;
    assert!(
        actors
            .iter()
            .all(|actor| actor == &("assistant".to_string(), Some(CLIENT_NAME.to_string()))),
        "{actors:?}"
    );
}

/// The actor of every write of the tools: the assistant, under the name its client declared.
fn the_assistant() -> (String, Option<String>) {
    ("assistant".to_string(), Some(CLIENT_NAME.to_string()))
}

/// "Beurre doux", an ingredient counted in grams, created through the tools on the example data
/// set, and Grossiste exemple's carton of "Beurre doux 82 %" moved onto it: the answers of both.
async fn the_carton_moved_onto_beurre_doux(client: &mcp_support::Client) -> (Value, Value) {
    use comptoir_example_data::offer_id;
    let article = answered(
        client,
        "create_article",
        json!({"name": "Beurre doux", "type": "ingredient", "unit": "gram"}),
    )
    .await;
    let moved = answered(
        client,
        "move_offer",
        json!({"offerId": offer_id::BEURRE_GROSSISTE, "articleId": article["id"]}),
    )
    .await;
    (article, moved)
}

/// The offers of each article, as the operations read them.
async fn offers_of(station: &mcp_example_support::Station, articles: &[Uuid]) -> Vec<Value> {
    let ports = station.purchasing.ports().await;
    let mut offers = Vec::new();
    for article in articles {
        let listed = list_offers_and_variants_of_article_inner(&ports, *article)
            .await
            .expect("its offers");
        offers.push(json_of(listed));
    }
    offers
}

/// Every recipe with its components and its steps, as the operations read them.
async fn every_recipe(station: &mcp_example_support::Station) -> Vec<Value> {
    use comptoir_lib::commands::{list_recipes_inner, read_recipe_inner};
    let ports = station.recipes.ports();
    let listed = list_recipes_inner(&ports).await.expect("the recipes");
    let mut recipes = Vec::new();
    for recipe in listed.recipes {
        let read = read_recipe_inner(&ports, id_of(&recipe.id)).await;
        recipes.push(json_of(read.expect("the recipe")));
    }
    recipes
}

/// CPT-15.14 AC2: Grossiste exemple's carton moved by the assistant onto "Beurre doux", created
/// through the tools, is read there by the operations, and the journal names the assistant with
/// its client's name.
#[tokio::test]
async fn cpt_15_14_ac2_the_carton_moved_onto_beurre_doux_by_the_assistant_is_read_there_and_journaled_with_its_name()
 {
    use comptoir_example_data::{article_id, offer_id};
    let folder = mcp_example_support::example_folder().await;
    let seeded = actors_journaled(folder.path()).await.len();
    let client = mcp_example_support::client_on(folder.path()).await;

    let (article, moved) = the_carton_moved_onto_beurre_doux(&client).await;
    closed(client).await;

    let beurre_doux = id_of(article["id"].as_str().expect("an id"));
    let station = mcp_example_support::Station::opened(folder.path()).await;
    let [there, left]: [Value; 2] = offers_of(&station, &[beurre_doux, article_id::BEURRE])
        .await
        .try_into()
        .expect("two articles");
    station.closed().await;
    assert_eq!(moved["id"], json!(offer_id::BEURRE_GROSSISTE));
    assert_eq!(moved["supplier"]["name"], "Grossiste exemple");
    // The first offer of an article becomes its preferred one.
    assert_eq!(moved["isPreferred"], true);
    let there = there["offers"].as_array().expect("the offers");
    assert_eq!(there.len(), 1, "{there:?}");
    assert_eq!(without_rounded(moved), there[0]);
    let left: Vec<&Value> = left["offers"]
        .as_array()
        .expect("the offers")
        .iter()
        .map(|offer| &offer["id"])
        .collect();
    assert_eq!(left, [&json!(offer_id::BEURRE_LAITERIE)]);
    let actors = actors_journaled(folder.path()).await;
    assert!(actors.len() > seeded, "{actors:?}");
    assert!(
        actors[seeded..]
            .iter()
            .all(|actor| *actor == the_assistant()),
        "{actors:?}"
    );
    let entries = entries_journaled(folder.path()).await;
    assert_eq!(
        entries[seeded..].last(),
        Some(&("offer".to_string(), "changed".to_string())),
        "{entries:?}"
    );
}

/// CPT-15.14 AC3: the plaque, preferred offer of "Beurre doux 82 %" which has the carton besides,
/// is not moved: nothing is written and the refusal names the rule by its kind and its sentence.
#[tokio::test]
async fn cpt_15_14_ac3_a_move_the_domain_refuses_writes_nothing_and_names_the_rule() {
    use comptoir_example_data::{article_id, offer_id};
    let folder = mcp_example_support::example_folder().await;
    let client = mcp_example_support::client_on(folder.path()).await;
    let article = answered(
        &client,
        "create_article",
        json!({"name": "Beurre doux", "type": "ingredient", "unit": "gram"}),
    )
    .await;
    let before = (
        entries_journaled(folder.path()).await,
        answered(&client, "read_article", json!({"id": article_id::BEURRE})).await,
        answered(&client, "read_article", json!({"id": article["id"]})).await,
    );

    let answer = called(
        &client,
        "move_offer",
        json!({"offerId": offer_id::BEURRE_LAITERIE, "articleId": article["id"]}),
    )
    .await;
    let after = (
        entries_journaled(folder.path()).await,
        answered(&client, "read_article", json!({"id": article_id::BEURRE})).await,
        answered(&client, "read_article", json!({"id": article["id"]})).await,
    );
    closed(client).await;

    let (refusal, message) = refusal_of(&answer);
    assert_eq!(refusal["kind"], "preferred_offer_with_others", "{refusal}");
    assert_eq!(refusal["data"]["field"], "isPreferred", "{refusal}");
    assert!(
        message.starts_with("L'offre retenue ne peut pas \u{EA}tre d\u{E9}plac\u{E9}e"),
        "{message}"
    );
    assert_eq!(after, before);
}

/// CPT-15.14 AC4: "Beurre doux 82 %" merged by the assistant into "Beurre doux", which holds the
/// carton: both articles and every recipe are as they were, one request to validate waits for
/// the merge, the answer gives its preview as the operation reads it, and says a person validates
/// it in Activité.
#[tokio::test]
async fn cpt_15_14_ac4_a_merge_asked_by_the_assistant_changes_nothing_and_waits_in_activite_with_its_preview()
 {
    use comptoir_example_data::article_id;
    use comptoir_lib::commands::{
        ArticleMergeAsked, preview_article_merge_inner, request_waiting_said,
    };
    use comptoir_lib::contract::CountedParts;
    use comptoir_lib::profitability::{CostsPorts, FullCostsPorts};
    use comptoir_requests::{Asked, list_waiting_requests};
    let folder = mcp_example_support::example_folder().await;
    let client = mcp_example_support::client_on(folder.path()).await;
    let (article, _) = the_carton_moved_onto_beurre_doux(&client).await;
    let beurre_doux = id_of(article["id"].as_str().expect("an id"));
    let both = [beurre_doux, article_id::BEURRE];
    let station = mcp_example_support::Station::opened(folder.path()).await;
    let before = (
        offers_of(&station, &both).await,
        every_recipe(&station).await,
    );
    station.closed().await;
    let journaled = entries_journaled(folder.path()).await.len();

    let answer = answered(
        &client,
        "merge_articles",
        json!({"keptArticleId": beurre_doux, "mergedArticleId": article_id::BEURRE}),
    )
    .await;
    closed(client).await;

    let station = mcp_example_support::Station::opened(folder.path()).await;
    let after = (
        offers_of(&station, &both).await,
        every_recipe(&station).await,
    );
    let waiting = list_waiting_requests(station.purchasing.ports().await.unit)
        .await
        .expect("the requests");
    let preview = {
        let (purchasing, recipes) = (station.purchasing.ports().await, station.recipes.ports());
        let venue = station.venue.ports().await;
        let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let asked = ArticleMergeAsked {
            kept_article_id: beurre_doux,
            merged_article_id: article_id::BEURRE,
            preferred_offer_id: None,
        };
        preview_article_merge_inner(&purchasing, &costs, asked, CountedParts::ALL)
            .await
            .expect("the preview")
    };
    station.closed().await;
    assert_eq!(after, before);
    // What the call journaled is the asking of the request alone.
    let entries = entries_journaled(folder.path()).await;
    assert!(entries.len() > journaled, "{entries:?}");
    assert!(
        entries[journaled..]
            .iter()
            .all(|(kind, _)| kind == "request"),
        "{entries:?}"
    );
    let [request] = waiting.as_slice() else {
        panic!("one request waits: {waiting:?}");
    };
    assert_eq!(answer["requestId"], request.id.to_string());
    assert_eq!(request.asked_by, CLIENT_NAME);
    assert_eq!(
        request.asks,
        Asked::Merge {
            merged_article_id: article_id::BEURRE,
            kept_article_id: beurre_doux,
            preferred_offer_id: None,
        }
    );
    assert_eq!(without_rounded(answer["merge"].clone()), json_of(&preview));
    // The recipes that hold "Beurre doux 82 %" would follow "Beurre doux".
    assert!(!preview.recipes_following.is_empty(), "{preview:?}");
    assert_eq!(answer["said"], request_waiting_said());
    assert_eq!(answer["state"], "waiting");
    assert_eq!(answer["request"]["id"], answer["requestId"]);
    assert!(
        answer["said"]
            .as_str()
            .expect("a sentence")
            .contains("une personne la valide dans Activit\u{E9}"),
        "{answer}"
    );
}

/// What a merge of "Oeufs exemple" into "Oeufs entiers exemple" is refused with, once the omelette
/// holds it as 2 pieces: the article kept has no weight of a piece.
const EGGS_NOT_CONVERTING: &str = "La quantit\u{E9} de l'article fusionn\u{E9} dans la recette \u{AB}\u{202F}Omelette exemple\u{202F}\u{BB} ne se convertit pas dans l'unit\u{E9} de l'article gard\u{E9}\u{202F}: il lui manque le poids d'une pi\u{E8}ce.";

/// "Oeufs exemple", counted in pieces and used as 120 g in "Omelette exemple", and "Oeufs entiers
/// exemple", dosed by mass without the weight of a piece, made in the folder by the person at the
/// station; then the assistant asks, through the tool, to merge the first into the second, which
/// converts every quantity so far. What the tests of the acceptance start from.
struct EggsMergeAsked {
    eggs: Uuid,
    omelette: Uuid,
    /// The component of the omelette, 120 g of "Oeufs exemple".
    component: Uuid,
    /// The arguments of the tool.
    merge: Value,
    request: Uuid,
}

async fn eggs_merge_asked(folder: &Path) -> EggsMergeAsked {
    use comptoir_lib::commands::{add_component_inner, create_recipe_inner};
    let station = mcp_example_support::Station::opened(folder).await;
    let mut created = Vec::new();
    for creation in [
        json!({"name": "Oeufs exemple", "type": "ingredient", "unit": "piece",
               "pieceWeight": {"value": "50", "unit": "gram"}}),
        json!({"name": "Oeufs entiers exemple", "type": "ingredient", "unit": "gram"}),
    ] {
        let creation = serde_json::from_value(creation).expect("a creation");
        let article = create_article_inner(&station.purchasing.ports().await, creation).await;
        created.push(id_of(&article.expect("the article").id));
    }
    let [eggs, whole_eggs] = created[..] else {
        panic!("two articles: {created:?}");
    };
    let creation = json!({"name": "Omelette exemple", "yield": {"value": "1", "unit": "kilogram"}});
    let creation = serde_json::from_value(creation).expect("a creation");
    let omelette = create_recipe_inner(&station.recipes.ports(), creation).await;
    let omelette = id_of(&omelette.expect("the recipe").id);
    let addition = json!({"articleId": eggs, "quantity": {"value": "120", "unit": "gram"}});
    let addition = serde_json::from_value(addition).expect("an addition");
    let component = add_component_inner(&station.recipes.ports(), omelette, addition).await;
    let component = json_of(component.expect("the component"));
    let component = id_of(component["id"].as_str().expect("an id"));
    station.closed().await;
    let merge = json!({"keptArticleId": whole_eggs, "mergedArticleId": eggs});
    let client = mcp_example_support::client_on(folder).await;
    let asked = answered(&client, "merge_articles", merge.clone()).await;
    closed(client).await;
    let request = id_of(asked["requestId"].as_str().expect("an identifier"));
    EggsMergeAsked {
        eggs,
        omelette,
        component,
        merge,
        request,
    }
}

/// The request accepted by the person at the station, then whether "Oeufs exemple" is still kept
/// and the requests still waiting.
async fn eggs_merge_accepted(
    folder: &Path,
    asked: &EggsMergeAsked,
) -> (
    Result<comptoir_lib::contract::RequestDecisionWritten, comptoir_lib::contract::ErrorDto>,
    bool,
    Vec<comptoir_requests::Request>,
) {
    use comptoir_lib::commands::accept_request_inner;
    use comptoir_requests::list_waiting_requests;
    let station = mcp_example_support::Station::opened(folder).await;
    let journal = station.journal.ports().await.expect("the journal");
    let accepted =
        accept_request_inner(&station.purchasing.ports().await, &journal, asked.request).await;
    drop(journal);
    let eggs_kept = read_article_inner(&station.purchasing.ports().await, asked.eggs)
        .await
        .is_ok();
    let waiting = list_waiting_requests(station.purchasing.ports().await.unit)
        .await
        .expect("the requests");
    station.closed().await;
    (accepted, eggs_kept, waiting)
}

/// CPT-15.17 AC5: the merge of "Oeufs exemple" asked by the assistant, then a component added to
/// the omelette holding it as 2 pieces, which is no change of an object of the request: accepted
/// on Activité, the merge itself is refused with the kind `quantity_does_not_convert` and its
/// sentence, nothing is written and the request still waits.
#[tokio::test]
async fn cpt_15_17_ac5_a_component_added_after_the_merge_was_asked_makes_its_acceptance_refuse_the_merge_and_write_nothing()
 {
    use comptoir_lib::commands::add_component_inner;
    let folder = mcp_example_support::example_folder().await;
    let asked = eggs_merge_asked(folder.path()).await;
    let station = mcp_example_support::Station::opened(folder.path()).await;
    let addition = json!({"articleId": asked.eggs, "quantity": {"value": "2", "unit": "piece"}});
    let addition = serde_json::from_value(addition).expect("an addition");
    add_component_inner(&station.recipes.ports(), asked.omelette, addition)
        .await
        .expect("the omelette holds 2 pieces more");
    station.closed().await;
    let journaled = entries_journaled(folder.path()).await.len();

    let (accepted, eggs_kept, waiting) = eggs_merge_accepted(folder.path(), &asked).await;

    let refusal = json_of(accepted.expect_err("refused"));
    assert_eq!(refusal["kind"], "operation_refused", "{refusal}");
    assert_eq!(
        refusal["data"]["refused"]["kind"], "quantity_does_not_convert",
        "{refusal}"
    );
    assert_eq!(refusal["data"]["refused"]["message"], EGGS_NOT_CONVERTING);
    assert_eq!(entries_journaled(folder.path()).await.len(), journaled);
    assert!(eggs_kept);
    let [still] = waiting.as_slice() else {
        panic!("one request waits: {waiting:?}");
    };
    assert_eq!(still.id.to_string(), asked.request.to_string());
}

/// CPT-15.17 AC5: the merge of "Oeufs exemple" asked by the assistant, then the component of the
/// omelette changed to 2 pieces: accepted on Activité, the request is refused as every request one
/// of whose objects changed since it was asked (`changed_since`, the component pointed by the merge
/// named), before its merge is judged, nothing is written and the request still waits; asked
/// again, the tool refuses the merge with the kind `quantity_does_not_convert` and its sentence,
/// and asks nothing.
#[tokio::test]
async fn cpt_15_17_ac5_a_component_changed_after_the_merge_was_asked_makes_its_acceptance_refuse_it_as_changed_since_and_the_tool_refuse_the_merge()
 {
    use comptoir_lib::commands::change_component_inner;
    let folder = mcp_example_support::example_folder().await;
    let asked = eggs_merge_asked(folder.path()).await;
    let station = mcp_example_support::Station::opened(folder.path()).await;
    let change = json!({"quantity": {"value": "2", "unit": "piece"}});
    let change = serde_json::from_value(change).expect("a change");
    change_component_inner(
        &station.recipes.ports(),
        asked.omelette,
        asked.component,
        change,
    )
    .await
    .expect("the omelette holds 2 pieces");
    station.closed().await;
    let journaled = entries_journaled(folder.path()).await.len();

    let (accepted, eggs_kept, waiting) = eggs_merge_accepted(folder.path(), &asked).await;
    let after_acceptance = entries_journaled(folder.path()).await.len();
    let client = mcp_example_support::client_on(folder.path()).await;
    let refused_now = called(&client, "merge_articles", asked.merge.clone()).await;
    closed(client).await;

    let refusal = json_of(accepted.expect_err("refused"));
    assert_eq!(refusal["kind"], "changed_since", "{refusal}");
    assert_eq!(
        refusal["data"]["said"],
        "Oeufs exemple a chang\u{E9} depuis, \u{E0} 12:00. La demande ne peut plus qu'\u{EA}tre refus\u{E9}e.",
        "{refusal}"
    );
    assert_eq!(after_acceptance, journaled);
    assert!(eggs_kept);
    let [still] = waiting.as_slice() else {
        panic!("one request waits: {waiting:?}");
    };
    assert_eq!(still.id.to_string(), asked.request.to_string());
    let (refused, message) = refusal_of(&refused_now);
    assert_eq!(refused["kind"], "quantity_does_not_convert", "{refused}");
    assert_eq!(refused["data"]["field"], "mergedArticleId", "{refused}");
    assert_eq!(
        refused["data"]["recipesShown"],
        "\u{AB}\u{202F}Omelette exemple\u{202F}\u{BB}"
    );
    assert_eq!(message, EGGS_NOT_CONVERTING);
    assert_eq!(entries_journaled(folder.path()).await.len(), journaled);
}

/// CPT-6 (decided by Bram on 2026-12-23): "Œufs exemple", dosed in grams with a carton of 3 kg,
/// asked in pieces of 60 g by the assistant: the article and its offers are as they were, one
/// request to validate waits for the change, the answer gives the preview `preview_article_dose`
/// reads and says a person validates it in Activité; a change in the unit it has already is
/// refused at once and asks nothing.
#[tokio::test]
async fn cpt_6_a_dose_asked_by_the_assistant_changes_nothing_and_waits_in_activite_with_its_preview()
 {
    use comptoir_example_data::supplier_id;
    use comptoir_lib::commands::request_waiting_said;
    use comptoir_requests::{Asked, list_waiting_requests};
    let folder = mcp_example_support::example_folder().await;
    let client = mcp_example_support::client_on(folder.path()).await;
    let article = answered(
        &client,
        "create_article",
        json!({"name": "\u{152}ufs exemple", "type": "ingredient", "unit": "gram"}),
    )
    .await;
    let eggs = id_of(article["id"].as_str().expect("an id"));
    answered(
        &client,
        "add_offer",
        json!({
            "articleId": eggs,
            "supplierId": supplier_id::GROSSISTE,
            "packSize": {"value": "3", "unit": "kilogram"},
            "packName": "carton",
        }),
    )
    .await;
    let dose = json!({"unit": "piece", "pieceWeight": {"value": "60", "unit": "gram"}});
    let preview = answered(
        &client,
        "preview_article_dose",
        json!({"articleId": eggs, "dose": dose}),
    )
    .await;
    let before = answered(&client, "read_article", json!({"id": eggs})).await;
    let journaled = entries_journaled(folder.path()).await.len();

    let answer = answered(
        &client,
        "change_article_dose",
        json!({"articleId": eggs, "dose": dose}),
    )
    .await;
    let same_unit = called(
        &client,
        "change_article_dose",
        json!({"articleId": eggs, "dose": {"unit": "gram"}}),
    )
    .await;
    let after = answered(&client, "read_article", json!({"id": eggs})).await;
    closed(client).await;

    let station = mcp_example_support::Station::opened(folder.path()).await;
    let waiting = list_waiting_requests(station.purchasing.ports().await.unit)
        .await
        .expect("the requests");
    station.closed().await;
    assert_eq!(after, before);
    let entries = entries_journaled(folder.path()).await;
    assert!(entries.len() > journaled, "{entries:?}");
    assert!(
        entries[journaled..]
            .iter()
            .all(|(kind, _)| kind == "request"),
        "{entries:?}"
    );
    let [request] = waiting.as_slice() else {
        panic!("one request waits: {waiting:?}");
    };
    assert_eq!(answer["requestId"], request.id.to_string());
    assert_eq!(request.asked_by, CLIENT_NAME);
    let Asked::Dose {
        article_id,
        dose: asked,
    } = &request.asks
    else {
        panic!("a dose: {:?}", request.asks);
    };
    assert_eq!(*article_id, eggs);
    assert_eq!(asked["unit"], "piece");
    assert_eq!(asked["pieceWeight"], json!({"value": "60", "unit": "gram"}));
    assert_eq!(answer["dose"], preview);
    assert_eq!(answer["state"], "waiting");
    assert_eq!(answer["said"], request_waiting_said());
    assert_eq!(answer["request"]["id"], answer["requestId"]);
    let (refusal, _) = refusal_of(&same_unit);
    assert_eq!(refusal["kind"], "invalid_input", "{refusal}");
}

/// The seven values of the citron vert of reference-cases.md, from a reference table, as typed.
fn values_of_the_citron_vert() -> Value {
    json!({
        "energy": "30", "fat": "0,2", "saturates": "0", "carbohydrate": "1,9",
        "sugars": "1,7", "protein": "0,7", "salt": "0",
    })
}

/// The changes Activité shows of an article, the latest first, as JSON.
async fn changes_of(station: &mcp_example_support::Station, name: &str) -> Vec<Value> {
    use comptoir_lib::commands::list_shown_changes_inner;
    let page = json_of(
        list_shown_changes_inner(
            &station.journal.ports().await.expect("the ports"),
            serde_json::from_value(json!({})).expect("a query"),
        )
        .await
        .expect("the page"),
    );
    (page["days"].as_array())
        .expect("its days")
        .iter()
        .flat_map(|day| day["changes"].as_array().expect("its changes").clone())
        .filter(|change| change["namesShown"]["name"] == json!(name))
        .collect()
}

/// CPT-26.14 AC3: on the example data, six values of the citron vert are refused
/// `incomplete_values` on the value missing and nothing is written; its allergens changed by the
/// assistant to none with its seven values, the tartelette is complete at the next read, Activité
/// names the assistant, and the write undone, the citron vert reads "Pas saisis" again and the
/// tartelette has it to complete.
#[tokio::test]
async fn cpt_26_14_ac3_the_citron_vert_typed_by_the_assistant_completes_the_tartelette_and_its_undo_brings_back_pas_saisis()
 {
    use comptoir_example_data::{article_id, recipe_id};
    use comptoir_lib::commands::undo_write_inner;
    let folder = mcp_example_support::example_folder().await;
    let seeded = actors_journaled(folder.path()).await.len();
    let client = mcp_example_support::client_on(folder.path()).await;
    let mut six = values_of_the_citron_vert();
    six.as_object_mut().expect("the values").remove("salt");

    let refused = called(
        &client,
        "change_article",
        json!({
            "id": article_id::CITRON_VERT, "allergens": [], "traces": [],
            "nutrition": six, "valuesSource": "reference_table",
        }),
    )
    .await;
    let written_after_the_refusal = actors_journaled(folder.path()).await.len();
    answered(
        &client,
        "change_article",
        json!({
            "id": article_id::CITRON_VERT, "allergens": [], "traces": [],
            "nutrition": values_of_the_citron_vert(), "valuesSource": "reference_table",
        }),
    )
    .await;
    let citron = answered(
        &client,
        "read_article",
        json!({"id": article_id::CITRON_VERT}),
    )
    .await;
    let tartelette = answered(
        &client,
        "read_recipe_label",
        json!({"id": recipe_id::TARTELETTE}),
    )
    .await;
    closed(client).await;

    let (refusal, _message) = refusal_of(&refused);
    assert_eq!(refusal["kind"], "incomplete_values", "{refusal}");
    assert_eq!(refusal["data"]["field"], "salt", "{refusal}");
    assert_eq!(
        written_after_the_refusal, seeded,
        "the refusal writes nothing"
    );
    assert_eq!(citron["facts"]["allergens"]["countShown"], "aucun sur 14");
    assert_eq!(citron["facts"]["values"]["lines"][0]["value"], "30 kcal");
    assert_eq!(
        citron["exact"]["values"]["fat"],
        json!({"numerator": "1", "denominator": "5", "rounded": "0,20"})
    );
    assert_eq!(tartelette["toType"], json!([]), "{tartelette}");
    assert_eq!(tartelette["notContainedShown"], "11");
    let station = mcp_example_support::Station::opened(folder.path()).await;
    let changes = changes_of(&station, "Citron vert").await;
    assert_eq!(
        (&changes[0]["actor"]["kind"], &changes[0]["actor"]["name"]),
        (&json!("assistant"), &json!(CLIENT_NAME)),
        "{}",
        changes[0]
    );
    assert_eq!(
        actors_journaled(folder.path()).await[seeded..],
        [the_assistant()]
    );
    let write: Uuid = (changes[0]["write"].as_str())
        .expect("the write")
        .parse()
        .expect("a UUID");

    {
        let purchasing = station.purchasing.ports().await;
        undo_write_inner(
            &station.journal.ports().await.expect("the journal"),
            purchasing.unit,
            purchasing.actor,
            write,
        )
        .await
        .expect("the change undone");
    }
    station.closed().await;
    let client = mcp_example_support::client_on(folder.path()).await;
    let citron = answered(
        &client,
        "read_article",
        json!({"id": article_id::CITRON_VERT}),
    )
    .await;
    let tartelette = answered(
        &client,
        "read_recipe_label",
        json!({"id": recipe_id::TARTELETTE}),
    )
    .await;
    closed(client).await;

    assert_eq!(
        (
            &citron["facts"]["allergens"]["shown"],
            &citron["facts"]["values"]["shown"]
        ),
        (&json!("Pas saisis"), &json!("Pas saisis"))
    );
    assert_eq!(citron["exact"]["values"], Value::Null);
    assert_eq!(tartelette["toType"][0]["label"], "Citron vert");
    assert_eq!(
        tartelette["notContainedShown"],
        "11, sous réserve de Citron vert"
    );
}
