//! The operations of the costs of the recipes on SQLite, composed as the application composes them
//! (`CostsPorts::of` the ports of Purchasing and of Recipes on one database): each case of the
//! contract tests of the routes of the TypeScript (removed in CPT-08.6) that is not about HTTP,
//! every object arranged through the operations of the two contexts. A missing price is answered as
//! a cost, never as a refusal. Examples of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::sync::Arc;

use comptoir_journal::testing::FixedClock;
use comptoir_journal::testing::contract::time;
use comptoir_kernel::StationTime;
use comptoir_kernel::testing::FixedStationTime;
use comptoir_lib::adapters::UuidV7Generator;
use comptoir_lib::commands::{
    add_component_inner, add_offer_inner, add_purchase_price_inner, create_article_inner,
    create_recipe_inner, create_supplier_inner, list_recipe_costs_inner, read_recipe_cost_inner,
};
use comptoir_lib::contract::ErrorDto;
use comptoir_lib::profitability::CostsPorts;
use comptoir_lib::recipes::Recipes;
use serde::Serialize;
use serde_json::{Value, json};
use support::{NOW, OnSqlite, arguments, id_of, json_of};

const PRICE_DATE: &str = "2025-11-12";
const NOTHING: &str = "00000000-0000-4000-8000-0000000000b9";

fn ratio(numerator: &str, denominator: &str) -> Value {
    json!({ "numerator": numerator, "denominator": denominator })
}

fn whole(numerator: &str) -> Value {
    ratio(numerator, "1")
}

fn quantity(numerator: &str, unit: &str) -> Value {
    json!({ "value": whole(numerator), "unit": unit })
}

/// A quantity as a person types it, as the writes take it.
fn typed(value: &str, unit: &str) -> Value {
    json!({ "value": value, "unit": unit })
}

fn grams(value: &str) -> Value {
    quantity(value, "gram")
}

fn one_kilogram() -> Value {
    quantity("1", "kilogram")
}

/// An object by its identifier and its name, as a path or an article of what is missing names it.
#[derive(Clone)]
struct Named {
    id: String,
    name: String,
}

impl Named {
    fn json(&self) -> Value {
        json!({ "id": self.id, "name": self.name })
    }
}

fn path_of(recipes: &[&Named]) -> Value {
    Value::Array(recipes.iter().map(|recipe| recipe.json()).collect())
}

/// A recipe and the identifiers of its components, in their order.
struct Arranged {
    named: Named,
    component_ids: Vec<String>,
}

/// Purchasing and Recipes on the SQLite of a temporary folder, as the application composes them.
struct Composed {
    purchasing: OnSqlite,
    recipes: Recipes,
}

impl Composed {
    async fn new() -> Self {
        let purchasing = OnSqlite::new().await;
        let station = purchasing
            .database
            .station(&UuidV7Generator)
            .await
            .expect("the station");
        let recipes = Recipes::of_the_person_at_the_station(
            &purchasing.database,
            station,
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(UuidV7Generator),
        );
        Self {
            purchasing,
            recipes,
        }
    }

    /// An ingredient dosed in grams, without an offer, with the weight of a piece given if any.
    async fn article_named(&self, name: &str, piece_weight: Option<Value>) -> Named {
        let mut creation = json!({ "name": name, "type": "ingredient", "unit": "gram" });
        if let Some(weight) = piece_weight {
            creation["pieceWeight"] = weight;
        }
        let created =
            create_article_inner(&self.purchasing.ports().await, arguments(creation)).await;
        Named {
            id: created.expect("the article").id,
            name: name.to_string(),
        }
    }

    /// An offer of 1 kg of the article from a supplier of its own: its identifier.
    async fn offer_of(&self, article: &Named) -> String {
        let supplier = create_supplier_inner(
            &self.purchasing.ports().await,
            arguments(json!({ "name": format!("Grossiste de {}", article.name) })),
        )
        .await
        .expect("the supplier")
        .id;
        // As typed: the core reads the decimal text.
        let addition =
            json!({ "supplierId": supplier, "packSize": { "value": "1", "unit": "kilogram" } });
        let added = add_offer_inner(
            &self.purchasing.ports().await,
            id_of(&article.id),
            arguments(addition),
        )
        .await
        .expect("the offer");
        json_of(added)["id"]
            .as_str()
            .expect("an identifier")
            .to_string()
    }

    async fn price(&self, offer: &str, date: &str, euros: &str) {
        let addition = json!({ "date": date, "amount": euros });
        add_purchase_price_inner(
            &self.purchasing.ports().await,
            id_of(offer),
            arguments(addition),
        )
        .await
        .expect("the price");
    }

    /// An ingredient dosed in grams, with an offer of 1 kg from a supplier of its own, at the
    /// price given if any, with the weight of a piece given if any.
    async fn article_offered(
        &self,
        name: &str,
        euros: Option<&str>,
        piece_weight: Option<Value>,
    ) -> Named {
        let article = self.article_named(name, piece_weight).await;
        let offer = self.offer_of(&article).await;
        if let Some(euros) = euros {
            self.price(&offer, PRICE_DATE, euros).await;
        }
        article
    }

    /// A recipe of 1 kg, or of 8 pieces, with the components given, each `articleId` or
    /// `recipeId` and its quantity.
    async fn recipe_of(&self, name: &str, components: Vec<Value>, in_pieces: bool) -> Arranged {
        let creation = if in_pieces {
            json!({ "name": name, "yield": typed("8", "piece"), "yieldNoun": "parts" })
        } else {
            json!({ "name": name, "yield": typed("1", "kilogram") })
        };
        let id = create_recipe_inner(&self.recipes.ports(), arguments(creation))
            .await
            .expect("the recipe")
            .id;
        let mut component_ids = Vec::new();
        for component in components {
            let added =
                add_component_inner(&self.recipes.ports(), id_of(&id), arguments(component))
                    .await
                    .expect("the component");
            let added = json_of(added);
            component_ids.push(added["id"].as_str().expect("an identifier").to_string());
        }
        Arranged {
            named: Named {
                id,
                name: name.to_string(),
            },
            component_ids,
        }
    }

    async fn read(&self, recipe: &str) -> Result<Value, Value> {
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        let ports = CostsPorts::of(&purchasing, &recipes);
        as_json(read_recipe_cost_inner(&ports, id_of(recipe)).await)
    }

    async fn list(&self) -> Result<Value, Value> {
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        as_json(list_recipe_costs_inner(&CostsPorts::of(&purchasing, &recipes)).await)
    }
}

fn as_json<T: Serialize>(answer: Result<T, ErrorDto>) -> Result<Value, Value> {
    answer.map(json_of).map_err(json_of)
}

fn article(of: &Named, quantity_used: Value) -> Value {
    json!({ "articleId": of.id, "quantity": quantity_used })
}

fn nested(of: &Named, quantity_used: Value) -> Value {
    json!({ "recipeId": of.id, "quantity": quantity_used })
}

fn field<'a>(body: &'a Value, key: &str) -> &'a Value {
    body.get(key)
        .unwrap_or_else(|| panic!("the answer has no {key}: {body}"))
}

/// The fields named of a JSON object, the others left out, as `objectContaining` reads it.
fn only(body: &Value, keys: &[&str]) -> Value {
    Value::Object(
        keys.iter()
            .map(|key| (key.to_string(), field(body, key).clone()))
            .collect(),
    )
}

#[tokio::test]
async fn cpt_08_2_ac1_answers_the_cost_of_a_recipe_whose_ingredient_has_no_offer_left_out_of_the_total_and_named_with_its_reason_and_refuses_a_recipe_no_recipe_has()
 {
    let composed = Composed::new().await;
    let flour = composed
        .article_offered("Farine exemple coût 1", Some("2"), None)
        .await;
    let vanilla = composed.article_named("Vanille exemple coût 1", None).await;
    let tart = composed
        .recipe_of(
            "Tarte exemple coût 1",
            vec![
                article(&flour, typed("250", "gram")),
                article(&vanilla, typed("10", "gram")),
            ],
            true,
        )
        .await;

    let read = composed.read(&tart.named.id).await;

    // 250 g of flour at 2 € / kg is 0,50 €, for 8 pieces: 1/16 € a piece. The vanilla is left out.
    assert_eq!(
        read,
        Ok(json!({
            "recipeId": tart.named.id,
            "total": ratio("1", "2"),
            "perUnit": { "amount": ratio("1", "16"), "per": quantity("1", "piece") },
            "lines": [
                {
                    "componentId": tart.component_ids[0],
                    "kind": "ingredient",
                    "articleId": flour.id,
                    "quantityBought": grams("250"),
                    "outcome": "priced",
                    "converted": null,
                    "unitPrice": { "amount": whole("2"), "per": one_kilogram() },
                    "cost": ratio("1", "2"),
                },
                {
                    "componentId": tart.component_ids[1],
                    "kind": "ingredient",
                    "articleId": vanilla.id,
                    "quantityBought": grams("10"),
                    "outcome": "missing",
                },
            ],
            "missing": [
                { "article": vanilla.json(), "reason": "no_offer", "paths": [path_of(&[&tart.named])] },
            ],
        }))
    );
    assert_eq!(
        composed.read(NOTHING).await,
        Err(json!({
            "kind": "unknown_recipe",
            "message": format!("No recipe has the identifier {NOTHING}."),
        }))
    );
}

#[tokio::test]
async fn reads_the_unit_price_of_today_at_the_venue_a_price_dated_today_counts_and_one_dated_tomorrow_on_the_same_offer_waits()
 {
    let composed = Composed::new().await;
    // Today at the venue, as the station time of the composition reads it.
    let today = FixedStationTime::at(time(NOW), 1).today();
    let butter = composed
        .article_named("Beurre exemple coût du jour", None)
        .await;
    let offer = composed.offer_of(&butter).await;
    composed.price(&offer, &today.to_string(), "9").await;
    composed
        .price(&offer, &today.next().to_string(), "10")
        .await;
    let dough = composed
        .recipe_of(
            "Pâte exemple coût du jour",
            vec![article(&butter, typed("500", "gram"))],
            false,
        )
        .await;

    let read = composed.read(&dough.named.id).await.expect("the cost");

    // 500 g at 9 € / kg, the price of today: 4,50 €.
    assert_eq!(field(&read, "total"), &ratio("9", "2"));
    assert_eq!(
        field(&field(&read, "lines")[0], "unitPrice"),
        &json!({ "amount": whole("9"), "per": one_kilogram() })
    );
}

#[tokio::test]
async fn cpt_08_2_ac2_answers_a_recipe_that_holds_an_incomplete_recipe_as_incomplete_with_the_path_from_it_to_the_recipe_that_holds_the_line()
 {
    let composed = Composed::new().await;
    let sugar = composed
        .article_offered("Sucre exemple coût 2", Some("2"), None)
        .await;
    let vanilla = composed
        .article_offered("Vanille exemple coût 2", None, None)
        .await;
    let cream = composed
        .recipe_of(
            "Crème exemple coût 2",
            vec![
                article(&sugar, typed("500", "gram")),
                article(&vanilla, typed("10", "gram")),
            ],
            false,
        )
        .await;
    let tart = composed
        .recipe_of(
            "Tarte exemple coût 2",
            vec![nested(&cream.named, typed("500", "gram"))],
            true,
        )
        .await;

    let read = composed.read(&tart.named.id).await.expect("the cost");

    // Half of a cream of 1 kg that costs 1 €: 0,50 €.
    assert_eq!(
        only(&read, &["total", "missing"]),
        json!({
            "total": ratio("1", "2"),
            "missing": [{
                "article": vanilla.json(),
                "reason": "no_price",
                "paths": [path_of(&[&tart.named, &cream.named])],
            }],
        })
    );
}

#[tokio::test]
async fn cpt_08_2_ac3_names_a_quantity_in_pieces_of_an_article_without_the_weight_of_a_piece_as_a_missing_conversion_apart_from_a_missing_price_and_from_a_quantity_of_it_in_litres_and_converts_one_of_an_article_with_it()
 {
    let composed = Composed::new().await;
    let lemon = composed
        .article_offered("Citron exemple coût 3", Some("3"), None)
        .await;
    let vanilla = composed.article_named("Vanille exemple coût 3", None).await;
    let egg = composed
        .article_offered(
            "Oeuf exemple coût 3",
            Some("3"),
            Some(json!({ "value": "50", "unit": "gram" })),
        )
        .await;
    let tart = composed
        .recipe_of(
            "Tarte exemple coût 3",
            vec![
                article(&lemon, typed("2", "piece")),
                article(&vanilla, typed("10", "gram")),
                article(&egg, typed("2", "piece")),
                article(&lemon, typed("1", "litre")),
            ],
            false,
        )
        .await;

    let read = composed.read(&tart.named.id).await.expect("the cost");

    // 2 eggs of 50 g are 0,1 kg, at 3 € / kg: 0,30 €.
    assert_eq!(field(&read, "total"), &ratio("3", "10"));
    let lines: Vec<Value> = field(&read, "lines")
        .as_array()
        .expect("the lines")
        .iter()
        .map(|line| match field(line, "outcome").as_str() {
            Some("priced") => only(line, &["articleId", "outcome", "converted", "cost"]),
            _ => only(line, &["articleId", "outcome"]),
        })
        .collect();
    assert_eq!(
        lines,
        vec![
            json!({ "articleId": lemon.id, "outcome": "missing" }),
            json!({ "articleId": vanilla.id, "outcome": "missing" }),
            json!({
                "articleId": egg.id,
                "outcome": "priced",
                "converted": { "value": ratio("1", "10"), "unit": "kilogram" },
                "cost": ratio("3", "10"),
            }),
            json!({ "articleId": lemon.id, "outcome": "missing" }),
        ]
    );
    let in_the_tart = || json!([path_of(&[&tart.named])]);
    assert_eq!(
        field(&read, "missing"),
        &json!([
            {
                "article": lemon.json(),
                "reason": "quantity_does_not_convert",
                "from": "piece",
                "to": "mass",
                "paths": in_the_tart(),
            },
            { "article": vanilla.json(), "reason": "no_offer", "paths": in_the_tart() },
            {
                "article": lemon.json(),
                "reason": "quantity_does_not_convert",
                "from": "volume",
                "to": "mass",
                "paths": in_the_tart(),
            },
        ])
    );
}

#[tokio::test]
async fn cpt_08_2_ac4_answers_the_cost_of_every_recipe_a_recipe_whose_every_component_has_a_price_missing_nothing()
 {
    let composed = Composed::new().await;
    let butter = composed
        .article_offered("Beurre exemple coût 4", Some("9"), None)
        .await;
    let vanilla = composed.article_named("Vanille exemple coût 4", None).await;
    let dough = composed
        .recipe_of(
            "Pâte exemple coût 4",
            vec![article(&butter, typed("500", "gram"))],
            false,
        )
        .await;
    let tart = composed
        .recipe_of(
            "Tarte exemple coût 4",
            vec![
                nested(&dough.named, typed("500", "gram")),
                article(&butter, typed("100", "gram")),
            ],
            false,
        )
        .await;
    let flan = composed
        .recipe_of(
            "Flan exemple coût 4",
            vec![article(&vanilla, typed("10", "gram"))],
            false,
        )
        .await;

    let read = composed.list().await.expect("every cost");

    // 500 g of a dough of 1 kg that costs 4,50 €, then 100 g of butter at 9 € / kg: 3,15 €.
    let mut costs: Vec<Value> = field(&read, "costs")
        .as_array()
        .expect("the costs")
        .iter()
        .map(|cost| only(cost, &["recipeId", "total", "missing"]))
        .collect();
    costs.sort_by_key(|cost| cost["recipeId"].as_str().map(str::to_string));
    let mut expected = vec![
        json!({ "recipeId": tart.named.id, "total": ratio("63", "20"), "missing": [] }),
        json!({ "recipeId": dough.named.id, "total": ratio("9", "2"), "missing": [] }),
        json!({
            "recipeId": flan.named.id,
            "total": whole("0"),
            "missing": [{ "article": vanilla.json(), "reason": "no_offer", "paths": [path_of(&[&flan.named])] }],
        }),
    ];
    expected.sort_by_key(|cost| cost["recipeId"].as_str().map(str::to_string));
    assert_eq!(costs, expected);
}

#[tokio::test]
async fn names_an_article_whose_preferred_pack_does_not_convert_to_its_unit_with_the_dimension_of_the_pack_and_of_the_article()
 {
    // Beyond the route's cases: an article dosed in pieces whose offer is a pack of 1 kg, without
    // the weight of a piece, has no unit price, which the cost names with both dimensions.
    let composed = Composed::new().await;
    let creation = json!({ "name": "Oeuf exemple coût 5", "type": "ingredient", "unit": "piece" });
    let egg = Named {
        id: create_article_inner(&composed.purchasing.ports().await, arguments(creation))
            .await
            .expect("the article")
            .id,
        name: "Oeuf exemple coût 5".to_string(),
    };
    let offer = composed.offer_of(&egg).await;
    composed.price(&offer, PRICE_DATE, "3").await;
    let flan = composed
        .recipe_of(
            "Flan exemple coût 5",
            vec![article(&egg, typed("2", "piece"))],
            false,
        )
        .await;

    let read = composed.read(&flan.named.id).await.expect("the cost");

    assert_eq!(
        only(&read, &["total", "missing"]),
        json!({
            "total": whole("0"),
            "missing": [{
                "article": egg.json(),
                "reason": "pack_does_not_convert",
                "from": "mass",
                "to": "piece",
                "paths": [path_of(&[&flan.named])],
            }],
        })
    );
}
