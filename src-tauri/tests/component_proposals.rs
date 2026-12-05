//! The operation of the proposals of components on Purchasing and Recipes in memory, composed as
//! the application composes them (`CostsPorts`): each case of the route tests of the TypeScript
//! (removed in CPT-08.6) that is not about HTTP, every object kept through the builders of its
//! context, and the reads asked of the stores counted whatever the number of articles and recipes.
//! Examples of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod costs_support;

use std::cell::Cell;

use comptoir_journal::testing::at_once;
use comptoir_kernel::{Amount, Quantity, Unit};
use comptoir_lib::commands::{
    PROPOSALS_PER_KIND, list_component_proposals_inner, list_draft_proposals_inner,
};
use comptoir_lib::contract::{ComponentProposals, ErrorDto};
use comptoir_lib::profitability::CostsPorts;
use comptoir_purchasing::ArticleType;
use comptoir_purchasing::testing::{a_purchase_price, a_supplier, an_article, an_offer};
use comptoir_recipes::testing::{a_component, a_recipe};
use costs_support::{Counted, Kept, Station};
use serde_json::{Value, json};
use uuid::Uuid;

/// The day the proposals are asked on, at the example venue.
const TODAY: &str = "2026-11-30";
const PRICE_DATE: &str = "2025-11-12";

fn example_id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

/// An identifier no object has.
fn nothing() -> Uuid {
    example_id(0xb9)
}

/// What a component of an example recipe is a quantity of.
#[derive(Clone, Copy)]
enum Of {
    Article(Uuid),
    Recipe(Uuid),
}

/// What a fictional pastry shop keeps, each object given the next example identifier.
struct Shop {
    kept: Kept,
    last_id: u128,
}

impl Shop {
    fn new() -> Self {
        Self {
            kept: Kept::default(),
            last_id: 0x100,
        }
    }

    fn next_id(&mut self) -> Uuid {
        self.last_id += 1;
        example_id(self.last_id)
    }

    fn keep(&mut self, keeping: impl FnOnce(Kept) -> Kept) {
        self.kept = keeping(std::mem::take(&mut self.kept));
    }

    /// An article dosed in grams, of the type given, without an offer.
    fn article_of_type(&mut self, name: &str, r#type: ArticleType) -> Uuid {
        let id = self.next_id();
        let article = an_article()
            .with_id(id.into())
            .named(name)
            .of_type(r#type)
            .dosed_in(Unit::Gram)
            .build();
        self.keep(|kept| kept.holding_article(article));
        id
    }

    /// An ingredient dosed in grams, without an offer.
    fn article(&mut self, name: &str) -> Uuid {
        self.article_of_type(name, ArticleType::Ingredient)
    }

    /// An ingredient dosed in grams, with an offer of 1 kg from a supplier of its own at the price
    /// given, in cents, dated well before today: the article and its offer.
    fn article_offered(&mut self, name: &str, cents: i64) -> (Uuid, Uuid) {
        let article = self.article(name);
        let offer = self.offer_of(article, name);
        self.priced(offer, PRICE_DATE, cents);
        (article, offer)
    }

    /// The preferred offer of 1 kg of the article, from a supplier of its own, without a price.
    fn offer_of(&mut self, article: Uuid, name: &str) -> Uuid {
        let (supplier, offer) = (self.next_id(), self.next_id());
        self.keep(|kept| {
            kept.holding_supplier(
                a_supplier()
                    .with_id(supplier.into())
                    .named(&format!("Grossiste de {name}"))
                    .build(),
            )
            .holding_offer(
                an_offer()
                    .with_id(offer.into())
                    .of_article(article.into())
                    .from_supplier(supplier.into())
                    .packed_by(Quantity::of(1, Unit::Kilogram))
                    .preferred()
                    .build(),
            )
        });
        offer
    }

    /// A purchase price of the offer, in cents, from a day.
    fn priced(&mut self, offer: Uuid, date: &str, cents: i64) {
        let price = self.next_id();
        self.keep(|kept| {
            kept.holding_purchase_price(
                a_purchase_price()
                    .with_id(price.into())
                    .of_offer(offer.into())
                    .dated(date)
                    .of(Amount::of_cents(cents))
                    .build(),
            )
        });
    }

    /// A recipe of 1 kg with the components given, an article or a recipe each, by 100 g.
    fn recipe(&mut self, name: &str, components: &[Of]) -> Uuid {
        self.recipe_in(name, components, None)
    }

    fn recipe_in(&mut self, name: &str, components: &[Of], category: Option<Uuid>) -> Uuid {
        let id = self.next_id();
        let mut built = a_recipe()
            .with_id(id.into())
            .named(name)
            .yielding(Quantity::of(1, Unit::Kilogram), None);
        if let Some(category) = category {
            built = built.in_category(category.into());
        }
        let mut position = 0;
        for of in components {
            position += 1;
            let component = a_component()
                .with_id(self.next_id().into())
                .measuring(Quantity::of(100, Unit::Gram))
                .at(position);
            built = built.with([match *of {
                Of::Article(article) => component.of(article.into()),
                Of::Recipe(recipe) => component.nesting(recipe.into()),
            }]);
        }
        let recipe = built.build();
        self.keep(|kept| kept.holding_recipe(&recipe));
        id
    }

    fn on_today(self) -> Station {
        self.kept.on(TODAY)
    }
}

/// The proposals of the recipe for the search, or the refusal, as JSON.
fn asked(station: &Station, recipe: Uuid, search: &str) -> Result<Value, Value> {
    let answer = at_once(list_component_proposals_inner(
        &station.ports(),
        recipe,
        search.to_string(),
    ));
    answer
        .map(|proposals| serde_json::to_value(proposals).expect("JSON"))
        .map_err(|error| serde_json::to_value(error).expect("JSON"))
}

fn ratio(numerator: &str, denominator: &str) -> Value {
    json!({ "numerator": numerator, "denominator": denominator })
}

fn one_kilogram() -> Value {
    json!({ "value": ratio("1", "1"), "unit": "kilogram" })
}

/// The fields of `object` and those of `more`, the latter in the place of the former.
fn with(object: Value, more: Value) -> Value {
    let mut merged = object;
    let (Some(merged_fields), Value::Object(more)) = (merged.as_object_mut(), more) else {
        panic!("two objects are merged");
    };
    merged_fields.extend(more);
    merged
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

fn ingredient(id: Uuid) -> (String, String) {
    ("ingredient".to_string(), id.to_string())
}

fn recipe(id: Uuid) -> (String, String) {
    ("recipe".to_string(), id.to_string())
}

#[test]
fn cpt_07_11_ac1_proposes_for_a_few_letters_the_ingredients_with_their_unit_price_or_that_they_have_none_the_recipes_with_their_cost_per_unit_each_kind_in_the_order_of_french_and_marks_those_the_recipe_has()
 {
    let mut shop = Shop::new();
    let zest = shop.article("Zeste de citron exemple 1");
    let (lemon, offer) = shop.article_offered("Citron jaune exemple 1", 320);
    let lime = shop.article("citron vert exemple 1");
    let peel = shop.article("Écorce de citron exemple 1");
    shop.article("Farine exemple 1");
    let cream = shop.recipe("Crème citron exemple 1", &[Of::Article(lemon)]);
    let tartlet = shop.recipe(
        "Tartelette exemple 1",
        &[Of::Article(lime), Of::Recipe(cream)],
    );
    let station = shop.on_today();
    let ingredient = |id: Uuid, name: &str, is_in_the_recipe: bool, unit_price: Value| {
        json!({
            "kind": "ingredient",
            "id": id.to_string(),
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

    let read = asked(&station, tartlet, "cit");

    // 100 g of lemon at 3,20 € / kg is 0,32 € for a kilogram of cream.
    assert_eq!(
        read,
        Ok(json!({
            "proposals": [
                with(
                    ingredient(lemon, "Citron jaune exemple 1", false, json!({
                        "outcome": "priced",
                        "amount": ratio("16", "5"),
                        "per": one_kilogram(),
                        "offerId": offer.to_string(),
                        "priceDate": PRICE_DATE,
                    })),
                    json!({ "unitPriceShown": "3,20\u{a0}€ / kg" }),
                ),
                ingredient(lime, "citron vert exemple 1", true, without_offer.clone()),
                ingredient(peel, "Écorce de citron exemple 1", false, without_offer.clone()),
                ingredient(zest, "Zeste de citron exemple 1", false, without_offer),
                {
                    "kind": "recipe",
                    "id": cream.to_string(),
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
}

#[test]
fn cpt_07_11_ac1_refuses_a_search_of_one_letter_naming_the_search_and_a_recipe_no_recipe_has_with_the_code_unknown_recipe()
 {
    let mut shop = Shop::new();
    shop.article("Citron exemple 1");
    let tartlet = shop.recipe("Tartelette exemple 1", &[]);
    let station = shop.on_today();

    let one_letter = asked(&station, tartlet, "c");
    let (_, read_for_one_letter) = counted(&station, tartlet, "c");
    let no_recipe = asked(&station, nothing(), "cit");

    assert_eq!(
        one_letter,
        Err(json!({
            "kind": "invalid_input",
            "message": "A search holds 2 characters at least once its spaces around are dropped.",
            "data": { "field": "search" },
        }))
    );
    assert_eq!(
        no_recipe,
        Err(json!({
            "kind": "unknown_recipe",
            "message": format!("No recipe has the identifier {}.", nothing()),
        }))
    );
    // The search is judged before anything is read.
    assert_eq!(read_for_one_letter, (0, 0));
}

#[test]
fn cpt_07_11_ac2_never_proposes_the_recipe_itself_nor_a_recipe_that_holds_it_at_any_depth_nor_packaging()
 {
    let mut shop = Shop::new();
    let sugar = shop.article("Sucre exemple 2");
    shop.article_of_type("Boîte exemple 2", ArticleType::Packaging);
    let base = shop.recipe("Base exemple 2", &[Of::Article(sugar)]);
    let cream = shop.recipe("Crème exemple 2", &[Of::Recipe(base)]);
    shop.recipe("Tarte exemple 2", &[Of::Recipe(cream)]);
    let other = shop.recipe("Glaçage exemple 2", &[Of::Article(sugar)]);
    let station = shop.on_today();

    let read = asked(&station, base, "exemple 2");

    assert_eq!(kinds_and_ids(&read), [ingredient(sugar), recipe(other)]);
    let proposals = &read.expect("proposals")["proposals"];
    assert_eq!(
        (
            &proposals[0]["isInTheRecipe"],
            &proposals[1]["isInTheRecipe"]
        ),
        (&json!(true), &json!(false))
    );
}

#[test]
fn cpt_24_9_a_draft_is_proposed_every_recipe_and_ingredient_none_marked_as_in_it_and_no_packaging()
{
    let mut shop = Shop::new();
    let sugar = shop.article("Sucre exemple 9");
    shop.article_of_type("Boîte exemple 9", ArticleType::Packaging);
    let base = shop.recipe("Base exemple 9", &[Of::Article(sugar)]);
    let cream = shop.recipe("Crème exemple 9", &[Of::Recipe(base)]);
    let station = shop.on_today();

    let read = at_once(list_draft_proposals_inner(
        &station.ports(),
        "exemple 9".to_string(),
    ))
    .map(|proposals| serde_json::to_value(proposals).expect("JSON"))
    .map_err(|error| serde_json::to_value(error).expect("JSON"));

    assert_eq!(
        kinds_and_ids(&read),
        [ingredient(sugar), recipe(base), recipe(cream)]
    );
    let proposals = read.expect("proposals")["proposals"].clone();
    assert!(
        proposals
            .as_array()
            .expect("a list")
            .iter()
            .all(|proposal| proposal["isInTheRecipe"] == json!(false))
    );
}

#[test]
fn cpt_07_23_ac2_a_recipe_held_by_another_is_proposed_to_it_marked_as_in_it_and_never_the_holder_to_it_nor_either_to_itself()
 {
    let mut shop = Shop::new();
    let held = shop.recipe("Praliné exemple 6", &[]);
    let holder = shop.recipe("Paris-Brest exemple 6", &[Of::Recipe(held)]);
    let station = shop.on_today();

    let of_the_holder = asked(&station, holder, "exemple 6");
    let of_the_held = asked(&station, held, "exemple 6");

    assert_eq!(kinds_and_ids(&of_the_holder), [recipe(held)]);
    assert_eq!(
        of_the_holder.expect("proposals")["proposals"][0]["isInTheRecipe"],
        json!(true)
    );
    assert_eq!(kinds_and_ids(&of_the_held), []);
}

#[test]
fn proposes_an_ingredient_at_its_price_of_today_a_price_dated_after_today_waiting_and_without_a_price_when_it_has_only_that_one()
 {
    let mut shop = Shop::new();
    let (lemon, offer) = shop.article_offered("Citron exemple 11", 320);
    shop.priced(offer, "2026-12-01", 400);
    let lime = shop.article("Citron vert exemple 11");
    let lime_offer = shop.offer_of(lime, "Citron vert exemple 11");
    shop.priced(lime_offer, "2026-12-01", 500);
    let tart = shop.recipe("Tarte exemple 11", &[]);
    let station = shop.on_today();

    let read = asked(&station, tart, "citron exemple 11").expect("proposals");
    let lime_read = asked(&station, tart, "citron vert exemple 11").expect("proposals");

    // Today is 2026-11-30 at the venue: the price of 2026-12-01 does not apply yet.
    assert_eq!(
        (
            &read["proposals"][0]["id"],
            &read["proposals"][0]["unitPrice"]
        ),
        (
            &json!(lemon.to_string()),
            &json!({
                "outcome": "priced",
                "amount": ratio("16", "5"),
                "per": one_kilogram(),
                "offerId": offer.to_string(),
                "priceDate": PRICE_DATE,
            })
        )
    );
    assert_eq!(
        lime_read["proposals"][0]["unitPrice"],
        json!({ "outcome": "not_priced", "reason": "no_price" })
    );
}

#[test]
fn judges_the_two_characters_at_least_once_the_search_is_folded_two_letters_are_proposed_for_one_letter_among_spaces_is_refused()
 {
    let mut shop = Shop::new();
    let kiwi = shop.article("Kiwi exemple 4");
    let tart = shop.recipe("Tarte exemple 4", &[]);
    let station = shop.on_today();

    let two = asked(&station, tart, "KI");
    let one_among_spaces = asked(&station, tart, " k  ");
    let spaces = asked(&station, tart, "   ");

    assert_eq!(kinds_and_ids(&two), [ingredient(kiwi)]);
    for refused in [one_among_spaces, spaces] {
        let refused = refused.expect_err("a refusal");
        assert_eq!(
            (&refused["kind"], &refused["data"]),
            (&json!("invalid_input"), &json!({ "field": "search" }))
        );
    }
}

#[test]
fn refuses_a_search_longer_than_a_name_is_read_naming_the_search_as_the_route_did() {
    let mut shop = Shop::new();
    let tart = shop.recipe("Tarte exemple 7", &[]);
    let station = shop.on_today();
    // A name is read with 120 characters and 80 spaces around at most.
    let longest = "a".repeat(200);
    let longer = format!("{longest}a");

    let read = asked(&station, tart, &longest);
    let refused = asked(&station, tart, &longer);

    assert!(read.is_ok(), "{read:?}");
    assert_eq!(
        refused,
        Err(json!({
            "kind": "invalid_input",
            "message": "Too big: expected string to have <=200 characters.",
            "data": { "field": "search" },
        }))
    );
}

#[test]
fn proposes_twenty_of_a_kind_at_most_the_first_in_the_order_of_french_whatever_the_other_kind() {
    let mut shop = Shop::new();
    // Kept in the reverse of their order, so that the order proposed is the one of their names.
    let mut ids: Vec<Uuid> = (1..=21)
        .rev()
        .map(|number| shop.article(&format!("Pistache exemple 5 numéro {number:02}")))
        .collect();
    ids.reverse();
    let praline = shop.recipe("Pistache exemple 5 praliné", &[]);
    let tart = shop.recipe("Tarte exemple 5", &[]);
    let station = shop.on_today();

    let read = asked(&station, tart, "pistache exemple 5");

    let mut expected: Vec<_> = ids[..PROPOSALS_PER_KIND]
        .iter()
        .map(|id| ingredient(*id))
        .collect();
    expected.push(recipe(praline));
    assert_eq!(PROPOSALS_PER_KIND, 20);
    assert_eq!(kinds_and_ids(&read), expected);
}

#[test]
fn proposes_twenty_recipes_at_most_the_first_in_the_order_of_french() {
    let mut shop = Shop::new();
    let mut ids: Vec<Uuid> = (1..=21)
        .rev()
        .map(|number| shop.recipe(&format!("Ganache exemple 8 numéro {number:02}"), &[]))
        .collect();
    ids.reverse();
    let tart = shop.recipe("Tarte exemple 8", &[]);
    let station = shop.on_today();

    let read = asked(&station, tart, "ganache exemple 8");

    let expected: Vec<_> = ids[..20].iter().map(|id| recipe(*id)).collect();
    assert_eq!(kinds_and_ids(&read), expected);
}

#[test]
fn proposes_a_recipe_with_its_category_and_marks_a_cost_that_misses_a_price_as_incomplete() {
    let mut shop = Shop::new();
    let bases = example_id(0xca7);
    let vanilla = shop.article("Vanille exemple 9");
    let cream = shop.recipe_in("Crème exemple 9", &[Of::Article(vanilla)], Some(bases));
    let tart = shop.recipe("Tarte exemple 9", &[]);
    let station = shop.on_today();

    let read = asked(&station, tart, "crème exemple 9").expect("proposals");

    let proposal = &read["proposals"][0];
    assert_eq!(
        (
            &proposal["id"],
            &proposal["categoryId"],
            &proposal["costIsComplete"]
        ),
        (
            &json!(cream.to_string()),
            &json!(bases.to_string()),
            &json!(false)
        )
    );
}

#[test]
fn cpt_23_9_ac5_writes_the_unit_price_of_each_ingredient_or_none_the_cost_per_unit_of_a_recipe_an_at_least_when_it_misses_a_price_and_the_units_each_may_be_typed_in()
 {
    let mut shop = Shop::new();
    let (lemon, _) = shop.article_offered("Citron exemple 3", 320);
    let lemongrass = shop.article("Citronnelle exemple 3");
    let (vanilla, _) = shop.article_offered("Vanille exemple 3", 10250);
    shop.recipe("Crème exemple 3", &[Of::Article(vanilla)]);
    shop.recipe(
        "Ganache exemple 3",
        &[Of::Article(vanilla), Of::Article(lemongrass)],
    );
    let tart = shop.recipe("Tarte 3", &[Of::Article(lemon)]);
    let station = shop.on_today();

    let read = asked(&station, tart, "exemple 3").expect("proposals");

    let shown = |index: usize, field: &str| read["proposals"][index][field].clone();
    assert_eq!(
        (
            shown(0, "unitPriceShown"),
            shown(1, "unitPriceShown"),
            shown(3, "costPerUnitShown"),
            shown(4, "costPerUnitShown"),
        ),
        (
            json!("3,20\u{a0}€ / kg"),
            Value::Null,
            json!("10,25\u{a0}€ / kg"),
            json!("au moins 10,25\u{a0}€ / kg"),
        )
    );
    assert_eq!(
        (shown(0, "units"), shown(3, "units")),
        (
            json!(["gram", "kilogram", "millilitre", "litre", "piece"]),
            json!(["kilogram", "gram"])
        )
    );
}

#[test]
fn cpt_23_9_ac6_writes_the_count_of_every_proposal_of_the_recipes_and_of_the_ingredients_and_the_proposals_its_status_says()
 {
    let mut shop = Shop::new();
    let (sugar, _) = shop.article_offered("Sucre exemple 4", 150);
    shop.recipe("Base exemple 4", &[Of::Article(sugar)]);
    shop.recipe("Pâte exemple 4", &[Of::Article(sugar)]);
    let tart = shop.recipe("Tarte 4", &[]);
    let station = shop.on_today();

    let read = asked(&station, tart, "exemple 4").expect("proposals");

    assert_eq!(
        (
            &read["everyShown"],
            &read["recipesShown"],
            &read["ingredientsShown"],
            &read["proposalsShown"]
        ),
        (
            &json!("3"),
            &json!("2"),
            &json!("1"),
            &json!("3 propositions")
        )
    );
}

/// What the operation answers for the recipe and the search, with the reads it asked of the
/// stores of Recipes (its recipes and their ingredients) and of Purchasing, each counted apart.
fn counted(
    station: &Station,
    recipe: Uuid,
    search: &str,
) -> (Result<ComponentProposals, ErrorDto>, (usize, usize)) {
    let (of_recipes, of_purchasing) = (Cell::new(0), Cell::new(0));
    let purchasing = Counted {
        stores: &station.purchasing,
        reads: &of_purchasing,
    };
    let recipes = Counted {
        stores: &station.recipes,
        reads: &of_recipes,
    };
    let ingredients = Counted {
        stores: &station.ingredients,
        reads: &of_recipes,
    };
    let ports = CostsPorts {
        purchasing: &purchasing,
        station_time: &station.station_time,
        recipes: &recipes,
        ingredient_reading: &ingredients,
        appliances: &station.appliances,
    };

    let answer = at_once(list_component_proposals_inner(
        &ports,
        recipe,
        search.to_string(),
    ));

    (answer, (of_recipes.get(), of_purchasing.get()))
}

/// Examples of a fictional pastry shop: `count` articles with an offer and a price each, and
/// `count` recipes, each holding its own article and, but the first, the recipe before it; then
/// the proposals of the last for a text every name holds. The reads asked of Recipes and of
/// Purchasing, and how many proposals they answered.
fn reads_with(count: usize) -> ((usize, usize), usize) {
    let mut shop = Shop::new();
    let mut before = None;
    let mut last = nothing();
    for number in 0..count {
        let (article, _) = shop.article_offered(&format!("Farine exemple 3 numéro {number}"), 200);
        let mut components = vec![Of::Article(article)];
        components.extend(before.map(Of::Recipe));
        last = shop.recipe(&format!("Base exemple 3 numéro {number}"), &components);
        before = Some(last);
    }
    let station = shop.on_today();

    let (answer, reads) = counted(&station, last, "exemple 3");

    (reads, answer.expect("the proposals").proposals.len())
}

#[test]
fn cpt_07_23_ac3_asks_as_many_reads_of_each_context_with_ten_articles_and_recipes_as_with_a_hundred()
 {
    let ten = reads_with(10);
    let a_hundred = reads_with(100);

    // Of Recipes, every recipe and their ingredients; of Purchasing, the articles, the preferred
    // offers and every offer, which a line pinned on one is costed at, and every variant, read
    // with the articles and with the variants a line asks for. Every recipe but the last may be
    // held by it: ten articles and nine recipes, then twenty of each.
    assert_eq!(ten, ((2, 6), 19));
    assert_eq!(a_hundred, ((2, 6), 40));
}

#[test]
fn reads_neither_the_articles_nor_the_offers_for_a_recipe_no_recipe_has() {
    let mut shop = Shop::new();
    shop.article_offered("Farine exemple 10", 200);
    shop.recipe("Tarte exemple 10", &[]);
    let station = shop.on_today();

    let (read, reads) = counted(&station, nothing(), "exemple");

    assert!(
        matches!(read, Err(ErrorDto::UnknownRecipe { .. })),
        "{read:?}"
    );
    // Every recipe and their ingredients: nothing more.
    assert_eq!(reads, (2, 0));
}
