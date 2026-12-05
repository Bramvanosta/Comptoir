//! The operation of the proposals of components on SQLite, composed as the application composes it
//! (`CostsPorts::of` the ports of Purchasing and of Recipes on one database): each case of the
//! route tests of the TypeScript (removed in CPT-08.6) that is not about HTTP, every object
//! arranged through the operations of the two contexts. Examples of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::sync::Arc;

use comptoir_journal::testing::FixedClock;
use comptoir_journal::testing::contract::time;
use comptoir_lib::adapters::UuidV7Generator;
use comptoir_lib::commands::{
    add_component_inner, add_offer_inner, add_purchase_price_inner, change_recipe_inner,
    create_article_inner, create_category_inner, create_recipe_inner, create_supplier_inner,
    list_component_proposals_inner,
};
use comptoir_lib::profitability::CostsPorts;
use comptoir_lib::recipes::Recipes;
use serde_json::{Value, json};
use support::{NOW, OnSqlite, arguments, id_of, json_of};

const PRICE_DATE: &str = "2025-11-12";
const NOTHING: &str = "00000000-0000-4000-8000-0000000000b9";

fn ratio(numerator: &str, denominator: &str) -> Value {
    json!({ "numerator": numerator, "denominator": denominator })
}

fn quantity(numerator: &str, unit: &str) -> Value {
    json!({ "value": ratio(numerator, "1"), "unit": unit })
}

fn one_kilogram() -> Value {
    quantity("1", "kilogram")
}

/// What a component of an example recipe is a quantity of, by its identifier.
enum Of<'a> {
    Article(&'a str),
    Recipe(&'a str),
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

    /// An article dosed in grams, of the type given, without an offer: its identifier.
    async fn article_of_type(&self, name: &str, r#type: &str) -> String {
        let creation = json!({ "name": name, "type": r#type, "unit": "gram" });
        create_article_inner(&self.purchasing.ports().await, arguments(creation))
            .await
            .expect("the article")
            .id
    }

    async fn article(&self, name: &str) -> String {
        self.article_of_type(name, "ingredient").await
    }

    /// An ingredient dosed in grams, with an offer of 1 kg from a supplier of its own at the price
    /// given: the article and its offer.
    async fn article_offered(&self, name: &str, euros: &str) -> (String, String) {
        let article = self.article(name).await;
        let supplier = create_supplier_inner(
            &self.purchasing.ports().await,
            arguments(json!({ "name": format!("Grossiste de {name}") })),
        )
        .await
        .expect("the supplier")
        .id;
        // As typed: the core reads the decimal text.
        let addition =
            json!({ "supplierId": supplier, "packSize": { "value": "1", "unit": "kilogram" } });
        let added = add_offer_inner(
            &self.purchasing.ports().await,
            id_of(&article),
            arguments(addition),
        )
        .await
        .expect("the offer");
        let offer = json_of(added)["id"]
            .as_str()
            .expect("an identifier")
            .to_string();
        let price = json!({ "date": PRICE_DATE, "amount": euros });
        add_purchase_price_inner(
            &self.purchasing.ports().await,
            id_of(&offer),
            arguments(price),
        )
        .await
        .expect("the price");
        (article, offer)
    }

    /// A recipe of 1 kg with the components given, an article or a recipe each, by 100 g.
    async fn recipe(&self, name: &str, components: &[Of<'_>]) -> String {
        let creation = json!({ "name": name, "yield": { "value": "1", "unit": "kilogram" } });
        let id = create_recipe_inner(&self.recipes.ports(), arguments(creation))
            .await
            .expect("the recipe")
            .id;
        for of in components {
            let addition = match of {
                Of::Article(article) => json!({ "articleId": article }),
                Of::Recipe(recipe) => json!({ "recipeId": recipe }),
            };
            let mut addition = addition;
            addition["quantity"] = json!({ "value": "100", "unit": "gram" });
            add_component_inner(&self.recipes.ports(), id_of(&id), arguments(addition))
                .await
                .expect("the component");
        }
        id
    }

    /// The proposals of the recipe for the search, or the refusal, as JSON.
    async fn asked(&self, recipe: &str, search: &str) -> Result<Value, Value> {
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        let ports = CostsPorts::of(&purchasing, &recipes);
        list_component_proposals_inner(&ports, id_of(recipe), search.to_string())
            .await
            .map(json_of)
            .map_err(json_of)
    }
}

/// The kind and the identifier of each proposal, in their order.
fn kinds_and_ids(answer: &Result<Value, Value>) -> Vec<(String, String)> {
    let proposals = answer.as_ref().expect("proposals")["proposals"]
        .as_array()
        .expect("a list")
        .clone();
    proposals
        .iter()
        .map(|proposal| {
            (
                proposal["kind"].as_str().expect("a kind").to_string(),
                proposal["id"].as_str().expect("an identifier").to_string(),
            )
        })
        .collect()
}

fn ingredient(id: &str) -> (String, String) {
    ("ingredient".to_string(), id.to_string())
}

fn recipe(id: &str) -> (String, String) {
    ("recipe".to_string(), id.to_string())
}

#[tokio::test]
async fn cpt_07_11_ac1_proposes_for_a_few_letters_the_ingredients_with_their_unit_price_or_that_they_have_none_the_recipes_with_their_cost_per_unit_each_kind_in_the_order_of_french_marks_those_the_recipe_has_and_refuses_one_letter_and_a_recipe_no_recipe_has()
 {
    let composed = Composed::new().await;
    let zest = composed.article("Zeste de citron exemple 1").await;
    let (lemon, offer) = composed
        .article_offered("Citron jaune exemple 1", "3,20")
        .await;
    let lime = composed.article("citron vert exemple 1").await;
    let peel = composed.article("Écorce de citron exemple 1").await;
    composed.article("Farine exemple 1").await;
    let cream = composed
        .recipe("Crème citron exemple 1", &[Of::Article(&lemon)])
        .await;
    let tartlet = composed
        .recipe(
            "Tartelette exemple 1",
            &[Of::Article(&lime), Of::Recipe(&cream)],
        )
        .await;
    let ingredient = |id: &str, name: &str, is_in_the_recipe: bool, unit_price: Value| {
        json!({
            "kind": "ingredient",
            "id": id,
            "name": name,
            "type": "ingredient",
            "icon": "citron",
            "unit": "gram",
            "unitPrice": unit_price,
            "unitPriceShown": null,
            "isInTheRecipe": is_in_the_recipe,
            "units": ["gram", "kilogram", "millilitre", "litre", "piece"],
        })
    };
    let without_offer = json!({ "outcome": "not_priced", "reason": "no_offer" });

    let read = composed.asked(&tartlet, "cit").await;

    // 100 g of lemon at 3,20 € / kg is 0,32 € for a kilogram of cream.
    assert_eq!(
        read,
        Ok(json!({
            "proposals": [
                {
                    "kind": "ingredient",
                    "id": lemon,
                    "name": "Citron jaune exemple 1",
                    "type": "ingredient",
                    "icon": "citron",
                    "unit": "gram",
                    "unitPrice": {
                        "outcome": "priced",
                        "amount": ratio("16", "5"),
                        "per": one_kilogram(),
                        "offerId": offer,
                        "priceDate": PRICE_DATE,
                    },
                    "unitPriceShown": "3,20\u{a0}€ / kg",
                    "isInTheRecipe": false,
                    "units": ["gram", "kilogram", "millilitre", "litre", "piece"],
                },
                ingredient(&lime, "citron vert exemple 1", true, without_offer.clone()),
                ingredient(&peel, "Écorce de citron exemple 1", false, without_offer.clone()),
                ingredient(&zest, "Zeste de citron exemple 1", false, without_offer),
                {
                    "kind": "recipe",
                    "id": cream,
                    "name": "Crème citron exemple 1",
                    "yield": one_kilogram(),
                    "yieldNoun": null,
                    "categoryId": null,
                    "icon": "creme",
                    "costPerUnit": { "amount": ratio("8", "25"), "per": one_kilogram() },
                    "costIsComplete": true,
                    "costPerUnitShown": "0,32\u{a0}€ / kg",
                    "isInTheRecipe": true,
                    "units": ["kilogram", "gram"],
                },
            ],
            "everyShown": "5",
            "recipesShown": "1",
            "ingredientsShown": "4",
            "proposalsShown": "5 propositions",
        }))
    );
    let one_letter = composed.asked(&tartlet, "c").await.expect_err("a refusal");
    assert_eq!(
        (&one_letter["kind"], &one_letter["data"]),
        (&json!("invalid_input"), &json!({ "field": "search" }))
    );
    assert_eq!(
        composed.asked(NOTHING, "cit").await,
        Err(json!({
            "kind": "unknown_recipe",
            "message": format!("No recipe has the identifier {NOTHING}."),
        }))
    );
}

#[tokio::test]
async fn cpt_07_11_ac2_never_proposes_the_recipe_itself_nor_a_recipe_that_holds_it_at_any_depth_nor_packaging()
 {
    let composed = Composed::new().await;
    let sugar = composed.article("Sucre exemple 2").await;
    composed
        .article_of_type("Boîte exemple 2", "packaging")
        .await;
    let base = composed
        .recipe("Base exemple 2", &[Of::Article(&sugar)])
        .await;
    let cream = composed
        .recipe("Crème exemple 2", &[Of::Recipe(&base)])
        .await;
    composed
        .recipe("Tarte exemple 2", &[Of::Recipe(&cream)])
        .await;
    let other = composed
        .recipe("Glaçage exemple 2", &[Of::Article(&sugar)])
        .await;

    let read = composed.asked(&base, "exemple 2").await;

    assert_eq!(kinds_and_ids(&read), [ingredient(&sugar), recipe(&other)]);
    let proposals = &read.expect("proposals")["proposals"];
    assert_eq!(
        (
            &proposals[0]["isInTheRecipe"],
            &proposals[1]["isInTheRecipe"]
        ),
        (&json!(true), &json!(false))
    );
}

#[tokio::test]
async fn cpt_07_23_ac2_a_recipe_held_by_another_is_proposed_to_it_marked_as_in_it_and_never_the_holder_to_it_nor_either_to_itself()
 {
    let composed = Composed::new().await;
    let held = composed.recipe("Praliné exemple 6", &[]).await;
    let holder = composed
        .recipe("Paris-Brest exemple 6", &[Of::Recipe(&held)])
        .await;

    let of_the_holder = composed.asked(&holder, "exemple 6").await;
    let of_the_held = composed.asked(&held, "exemple 6").await;

    assert_eq!(kinds_and_ids(&of_the_holder), [recipe(&held)]);
    assert_eq!(
        of_the_holder.expect("proposals")["proposals"][0]["isInTheRecipe"],
        json!(true)
    );
    assert_eq!(kinds_and_ids(&of_the_held), []);
}

#[tokio::test]
async fn judges_the_two_characters_at_least_once_the_search_is_folded_two_letters_are_proposed_for_one_letter_among_spaces_is_refused()
 {
    let composed = Composed::new().await;
    let kiwi = composed.article("Kiwi exemple 4").await;
    let tart = composed.recipe("Tarte exemple 4", &[]).await;

    let two = composed.asked(&tart, "KI").await;
    let one_among_spaces = composed.asked(&tart, " k  ").await;
    let spaces = composed.asked(&tart, "   ").await;

    assert_eq!(kinds_and_ids(&two), [ingredient(&kiwi)]);
    for refused in [one_among_spaces, spaces] {
        let refused = refused.expect_err("a refusal");
        assert_eq!(
            (&refused["kind"], &refused["data"]),
            (&json!("invalid_input"), &json!({ "field": "search" }))
        );
    }
}

#[tokio::test]
async fn proposes_twenty_of_a_kind_at_most_the_first_in_the_order_of_french_whatever_the_other_kind()
 {
    let composed = Composed::new().await;
    // Created in the reverse of their order, so that the order proposed is the one of their names.
    let mut ids = Vec::new();
    for number in (1..=21).rev() {
        ids.push(
            composed
                .article(&format!("Pistache exemple 5 numéro {number:02}"))
                .await,
        );
    }
    ids.reverse();
    let praline = composed.recipe("Pistache exemple 5 praliné", &[]).await;
    let tart = composed.recipe("Tarte exemple 5", &[]).await;

    let read = composed.asked(&tart, "pistache exemple 5").await;

    let mut expected: Vec<_> = ids[..20].iter().map(|id| ingredient(id)).collect();
    expected.push(recipe(&praline));
    assert_eq!(kinds_and_ids(&read), expected);
}

#[tokio::test]
async fn proposes_a_recipe_with_the_category_it_is_in() {
    let composed = Composed::new().await;
    let creation = json!({ "name": "Bases exemple", "colour": "amber", "icon": "citrus" });
    let bases = create_category_inner(&composed.recipes.ports(), arguments(creation))
        .await
        .expect("the category")
        .id;
    let cream = composed.recipe("Crème exemple 9", &[]).await;
    change_recipe_inner(
        &composed.recipes.ports(),
        id_of(&cream),
        arguments(json!({ "categoryId": bases })),
    )
    .await
    .expect("the change");
    let tart = composed.recipe("Tarte exemple 9", &[]).await;

    let read = composed.asked(&tart, "crème exemple 9").await;

    assert_eq!(
        read.expect("proposals")["proposals"][0]["categoryId"],
        json!(bases)
    );
}
