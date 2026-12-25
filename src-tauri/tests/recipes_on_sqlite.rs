//! The operations of the recipes and of their components on SQLite, composed as the application
//! composes them (`Recipes::of_the_person_at_the_station`, beside Purchasing on the same database):
//! each case of the contract tests of the routes of the TypeScript (removed in CPT-07.27), the
//! steps and the categories included, that is not about HTTP, the uses of an article that recipes
//! use, and the actor of every write, the person at the station, as the change journal keeps it.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod recipes_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::sync::Arc;

use comptoir_journal::Actor;
use comptoir_journal::testing::FixedClock;
use comptoir_journal::testing::contract::time;
use comptoir_labelling::LabellingPorts;
use comptoir_lib::adapters::UuidV7Generator;
use comptoir_lib::commands::{
    Printing, add_component_inner, add_offer_inner, add_step_inner, change_article_inner,
    change_category_inner, change_component_inner, change_component_on_its_page_inner,
    change_recipe_inner, change_step_inner, create_article_inner, create_category_inner,
    create_recipe_inner, create_supplier_inner, create_variants_inner, delete_article_inner,
    delete_offer_inner, delete_recipe_inner, delete_variant_inner, duplicate_recipe_inner,
    list_categories_inner, list_recipes_by_category_inner, list_recipes_inner,
    list_shown_recipes_inner, move_category_inner, move_step_inner, read_article_uses_inner,
    read_expanded_recipe_inner, read_recipe_inner, read_recipe_uses_inner,
    read_shown_recipe_sheet_inner, remove_component_inner, remove_step_inner,
};
use comptoir_lib::contract::ErrorDto;
use comptoir_lib::labelling::LabellingOnSqlite;
use comptoir_lib::profitability::CostsPorts;
use comptoir_lib::recipes::Recipes;
use comptoir_recipes::{
    AddStepPorts, AddStepRequest, CreateCategoryPorts, CreateCategoryRequest, StepContent,
    add_step, create_category,
};
use recipes_support::{
    arguments, as_json, id_of, invalid, quantity, quantity_over, ratio, refused, refused_as, typed,
    with,
};
use serde::Serialize;
use serde_json::{Value, json};
use support::{KeptEntry, NOW, OnSqlite};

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

    async fn answer<T: Serialize>(
        &self,
        answer: impl Future<Output = Result<T, ErrorDto>>,
    ) -> Result<Value, Value> {
        as_json(answer.await)
    }

    /// An article of the example, created by Purchasing: its identifier.
    async fn article(&self, name: &str, r#type: &str, unit: &str) -> String {
        let creation = json!({ "name": name, "type": r#type, "unit": unit });
        let created =
            create_article_inner(&self.purchasing.ports().await, arguments(creation)).await;
        created.expect("the article").id
    }

    async fn recipe(&self, body: Value) -> String {
        let created = create_recipe_inner(&self.recipes.ports(), arguments(body)).await;
        created.expect("the recipe").id
    }

    async fn add(&self, recipe: &str, body: Value) -> Result<Value, Value> {
        self.answer(add_component_inner(
            &self.recipes.ports(),
            id_of(recipe),
            arguments(body),
        ))
        .await
    }

    async fn component(&self, recipe: &str, body: Value) -> String {
        let added = self.add(recipe, body).await.expect("the component");
        added["id"].as_str().expect("an identifier").to_string()
    }

    async fn change(&self, recipe: &str, body: Value) -> Result<Value, Value> {
        self.answer(change_recipe_inner(
            &self.recipes.ports(),
            id_of(recipe),
            arguments(body),
        ))
        .await
    }

    async fn change_component(
        &self,
        recipe: &str,
        component: &str,
        body: Value,
    ) -> Result<Value, Value> {
        self.answer(change_component_inner(
            &self.recipes.ports(),
            id_of(recipe),
            id_of(component),
            arguments(body),
        ))
        .await
    }

    async fn remove(&self, recipe: &str, component: &str) -> Result<Value, Value> {
        self.answer(remove_component_inner(
            &self.recipes.ports(),
            id_of(recipe),
            id_of(component),
        ))
        .await
    }

    async fn read(&self, recipe: &str) -> Result<Value, Value> {
        self.answer(read_recipe_inner(&self.recipes.ports(), id_of(recipe)))
            .await
    }

    async fn entries_of(&self, object: &str) -> Vec<(String, String)> {
        let kept: Vec<KeptEntry> = self.purchasing.entries_of(object).await;
        kept.into_iter()
            .map(|entry| (entry.action, entry.actor_kind))
            .collect()
    }

    /// The flour and the box of the example, and the tart, which yields 8 "parts".
    async fn tart(&self) -> Tart {
        let flour = self.article("Farine exemple", "ingredient", "gram").await;
        let a_box = self.article("Boîte exemple", "packaging", "piece").await;
        let tart = self
            .recipe(json!({ "name": "Tarte exemple", "yield": typed("8", "piece"), "yieldNoun": "parts" }))
            .await;
        Tart { flour, a_box, tart }
    }
}

struct Tart {
    flour: String,
    a_box: String,
    tart: String,
}

fn grams_of(article: &str, grams: &str) -> Value {
    json!({ "articleId": article, "quantity": typed(grams, "gram") })
}

fn by_the_person(actions: &[&str]) -> Vec<(String, String)> {
    actions
        .iter()
        .map(|action| (action.to_string(), "person".to_string()))
        .collect()
}

fn the_ingredient(flour: &str) -> Value {
    json!({ "id": flour, "name": "Farine exemple", "unit": "gram", "icon": "farine" })
}

#[tokio::test]
async fn cpt_07_1_ac1_creates_a_recipe_refuses_the_same_name_in_another_letter_case_with_that_recipe_and_a_yield_of_zero()
 {
    let on = Composed::new().await;
    let tart =
        json!({ "name": "Tarte exemple", "yield": typed("8", "piece"), "yieldNoun": "parts" });

    let created = on
        .answer(create_recipe_inner(
            &on.recipes.ports(),
            arguments(tart.clone()),
        ))
        .await
        .expect("the recipe");
    let same_name = on
        .answer(create_recipe_inner(
            &on.recipes.ports(),
            arguments(with(tart.clone(), json!({ "name": "TARTE EXEMPLE" }))),
        ))
        .await;
    let without_yield = on
        .answer(create_recipe_inner(
            &on.recipes.ports(),
            arguments(with(
                tart.clone(),
                json!({ "name": "Flan exemple", "yield": typed("0", "piece") }),
            )),
        ))
        .await;

    assert_eq!(
        with(created.clone(), json!({ "id": null })),
        with(
            tart,
            json!({
                "id": null,
                "icon": "tarte",
                "yield": quantity("8", "piece"),
                "categoryId": null,
                "pieceWeightAfterBaking": null,
                "withoutNutritionValues": false,
                "components": [],
                "steps": [],
                "stepTotals": { "workingTime": 0, "applianceTimes": [], "restingTime": 0 },
            })
        )
    );
    assert_eq!(
        same_name,
        Err(json!({
            "kind": "recipe_name_already_used",
            "message": "The name is already used by the recipe \"Tarte exemple\".",
            "data": { "recipe": { "id": created["id"], "name": "Tarte exemple" } },
        }))
    );
    assert_eq!(
        without_yield.map_err(|error| error["data"]["field"].clone()),
        Err(json!("yield"))
    );
}

#[tokio::test]
async fn lists_the_recipes_sorted_by_name_whatever_the_case_of_their_letters_each_with_its_yield_and_without_its_components()
 {
    let on = Composed::new().await;
    let Tart { tart, flour, .. } = on.tart().await;
    on.component(&tart, grams_of(&flour, "250")).await;
    let in_kilograms = json!({ "name": "abricotier exemple", "yield": typed("2", "kilogram") });
    let second = on.recipe(in_kilograms.clone()).await;

    let listed = on.answer(list_recipes_inner(&on.recipes.ports())).await;

    assert_eq!(
        listed,
        Ok(json!({ "recipes": [
            with(in_kilograms, json!({ "id": second, "yield": quantity("2", "kilogram"), "yieldNoun": null, "categoryId": null, "icon": "chef-hat" })),
            {
                "id": tart,
                "name": "Tarte exemple",
                "yield": quantity("8", "piece"),
                "yieldNoun": "parts",
                "categoryId": null,
                "icon": "tarte",
            },
        ] }))
    );
}

#[tokio::test]
async fn reads_a_recipe_with_its_components_in_their_order_each_with_its_ingredient_as_purchasing_names_it()
 {
    let on = Composed::new().await;
    let Tart { tart, flour, .. } = on.tart().await;
    let first = on.component(&tart, grams_of(&flour, "250")).await;
    let second = on
        .component(
            &tart,
            with(grams_of(&flour, "20"), json!({ "note": "pour les moules" })),
        )
        .await;

    let read = on.read(&tart).await;

    let line = |id: &str, grams: &str, note: Value| {
        json!({
            "id": id,
            "kind": "ingredient",
            "ingredient": the_ingredient(&flour),
            "quantity": quantity(grams, "gram"),
            "note": note,
            "loss": null,
            "offerId": null,
            "variantId": null,
            "onDemand": false,
        })
    };
    assert_eq!(
        read,
        Ok(json!({
            "id": tart,
            "name": "Tarte exemple",
            "yield": quantity("8", "piece"),
            "yieldNoun": "parts",
            "categoryId": null,
            "icon": "tarte",
            "pieceWeightAfterBaking": null,
            "withoutNutritionValues": false,
            "steps": [],
            "stepTotals": { "workingTime": 0, "applianceTimes": [], "restingTime": 0 },
            "components": [
                line(&first, "250", Value::Null),
                line(&second, "20", json!("pour les moules")),
            ],
        }))
    );
    assert_eq!(
        on.read(&recipes_support::id(recipes_support::UNKNOWN))
            .await,
        Err(recipes_support::unknown_recipe(recipes_support::UNKNOWN))
    );
}

#[tokio::test]
async fn cpt_07_1_ac1_renames_a_recipe_and_sets_its_yield_answered_as_it_is_read_with_its_components_and_refuses_a_name_another_has()
 {
    let on = Composed::new().await;
    let Tart { tart, flour, .. } = on.tart().await;
    on.component(&tart, grams_of(&flour, "250")).await;
    on.recipe(json!({ "name": "Flan exemple", "yield": typed("1", "litre") }))
        .await;
    let change = json!({ "name": "Tarte fine exemple", "yield": typed("2", "kilogram") });

    let changed = on.change(&tart, change.clone()).await.expect("the change");
    let same_name = on.change(&tart, json!({ "name": "FLAN exemple" })).await;

    assert_eq!(changed, on.read(&tart).await.expect("the recipe"));
    assert_eq!(
        (&changed["name"], &changed["yield"], &changed["yieldNoun"]),
        (&change["name"], &quantity("2", "kilogram"), &Value::Null)
    );
    assert_eq!(changed["components"][0]["ingredient"]["id"], json!(flour));
    let refusal = same_name.expect_err("the refusal");
    assert_eq!(
        (&refusal["kind"], &refusal["data"]["recipe"]["name"]),
        (&json!("recipe_name_already_used"), &json!("Flan exemple"))
    );
}

#[tokio::test]
async fn cpt_07_1_ac2_ac3_ac4_adds_an_ingredient_last_with_its_note_in_pieces_of_an_article_dosed_in_grams_and_refuses_a_quantity_of_zero_packaging_and_what_is_unknown()
 {
    let on = Composed::new().await;
    let Tart { tart, flour, a_box } = on.tart().await;
    let before = on.component(&tart, grams_of(&flour, "250")).await;
    let noted = with(grams_of(&flour, "20"), json!({ "note": "pour les moules" }));
    let unknown = recipes_support::id(recipes_support::UNKNOWN);

    let added = on.add(&tart, noted.clone()).await.expect("the addition");
    let in_pieces = on
        .add(
            &tart,
            json!({ "articleId": flour, "quantity": typed("3", "piece") }),
        )
        .await
        .expect("in pieces");
    let nothing = on
        .add(
            &tart,
            with(noted.clone(), json!({ "quantity": typed("0", "gram") })),
        )
        .await;
    let packaging = on
        .add(&tart, with(noted.clone(), json!({ "articleId": a_box })))
        .await;
    let unknown_recipe = on.add(&unknown, noted.clone()).await;
    let unknown_article = on
        .add(&tart, with(noted, json!({ "articleId": unknown })))
        .await;

    assert_eq!(
        (&added["ingredient"], &added["note"]),
        (&the_ingredient(&flour), &json!("pour les moules"))
    );
    assert_eq!(
        (&in_pieces["quantity"], &in_pieces["note"]),
        (&quantity("3", "piece"), &Value::Null)
    );
    assert_eq!(
        nothing,
        Err(refused_as(
            "quantity",
            "not_above_zero",
            "The quantity of a component is above zero, such as 250 g."
        ))
    );
    assert_eq!(
        packaging,
        Err(refused(
            "article_is_packaging",
            "The article \"Boîte exemple\" is packaging: packaging belongs to the channels, not to the components of a recipe."
        ))
    );
    assert_eq!(
        unknown_recipe.map_err(|error| error["kind"].clone()),
        Err(json!("unknown_recipe"))
    );
    assert_eq!(
        unknown_article.map_err(|error| error["kind"].clone()),
        Err(json!("unknown_article"))
    );
    let components = on.read(&tart).await.expect("the recipe")["components"].clone();
    assert_eq!(components, json!([components[0], added, in_pieces]));
    assert_eq!(components[0]["id"], json!(before));
}

#[tokio::test]
async fn cpt_07_1_ac5_changes_and_removes_a_component_which_the_recipe_shows_and_a_component_of_another_recipe_is_unknown_under_this_one()
 {
    let on = Composed::new().await;
    let Tart { tart, flour, .. } = on.tart().await;
    let other = on
        .recipe(json!({ "name": "Flan exemple", "yield": typed("1", "litre") }))
        .await;
    let first = on.component(&tart, grams_of(&flour, "250")).await;
    let component = on
        .component(
            &tart,
            with(grams_of(&flour, "20"), json!({ "note": "pour les moules" })),
        )
        .await;
    let last = on.component(&tart, grams_of(&flour, "5")).await;
    let of_the_other = on.component(&other, grams_of(&flour, "250")).await;
    let change = json!({ "quantity": typed("30", "gram"), "note": null });

    let changed = on.change_component(&tart, &component, change.clone()).await;
    let changed_elsewhere = on.change_component(&tart, &of_the_other, change).await;
    let removed_elsewhere = on.remove(&tart, &of_the_other).await;
    let removed = on.remove(&tart, &component).await;
    let again = on.remove(&tart, &component).await;

    let unknown_component = |id: &str| {
        Err(refused(
            "unknown_component",
            &format!("The recipe has no component with the identifier {id}."),
        ))
    };
    assert_eq!(
        changed,
        Ok(json!({
            "id": component,
            "kind": "ingredient",
            "ingredient": the_ingredient(&flour),
            "loss": null,
            "offerId": null,
            "variantId": null,
            "onDemand": false,
            "quantity": quantity("30", "gram"),
            "note": null,
        }))
    );
    assert_eq!(changed_elsewhere, unknown_component(&of_the_other));
    assert_eq!(removed_elsewhere, unknown_component(&of_the_other));
    assert_eq!(removed, Ok(Value::Null));
    assert_eq!(again, unknown_component(&component));
    let ids = |recipe: Value| -> Vec<Value> {
        recipe["components"]
            .as_array()
            .expect("the components")
            .iter()
            .map(|line| line["id"].clone())
            .collect()
    };
    assert_eq!(
        ids(on.read(&tart).await.expect("the tart")),
        [json!(first), json!(last)]
    );
    assert_eq!(
        ids(on.read(&other).await.expect("the flan")),
        [json!(of_the_other)]
    );
}

#[tokio::test]
async fn reads_in_lower_case_the_identifiers_of_an_article_and_of_a_component_written_in_upper_case_and_the_entry_holds_the_article_in_lower_case()
 {
    let on = Composed::new().await;
    let Tart { tart, flour, .. } = on.tart().await;

    let added = on
        .add(&tart, grams_of(&flour.to_uppercase(), "250"))
        .await
        .expect("the addition");
    let component = added["id"].as_str().expect("an identifier").to_string();
    let changed = on
        .change_component(
            &tart,
            &component.to_uppercase(),
            json!({ "note": "à part" }),
        )
        .await;
    let (article,): (String,) = sqlx::query_as(
        "SELECT json_extract(fields, '$[1].after') FROM change_entry \
         WHERE object_kind = 'recipe-component' AND object_id = ? AND action = 'created'",
    )
    .bind(&component)
    .fetch_one(on.purchasing.database.pool())
    .await
    .expect("the entry");
    let removed = on.remove(&tart, &component.to_uppercase()).await;

    assert_eq!(added["ingredient"]["id"], json!(flour));
    assert_eq!(
        changed.map(|line| (line["id"].clone(), line["note"].clone())),
        Ok((json!(component), json!("à part")))
    );
    assert_eq!(article, flour);
    assert_eq!(removed, Ok(Value::Null));
}

#[tokio::test]
async fn cpt_07_1_ac5_and_cpt_07_21_ac4_the_change_journal_holds_the_entry_of_each_write_of_a_recipe_and_of_a_component_by_the_person_at_the_station_and_none_for_a_write_refused()
 {
    let on = Composed::new().await;
    let Tart { tart, flour, .. } = on.tart().await;
    let component = on.component(&tart, grams_of(&flour, "250")).await;

    on.change(&tart, json!({ "name": "Tarte fine exemple" }))
        .await
        .expect("the change");
    on.change(&tart, json!({ "yield": typed("0", "kilogram") }))
        .await
        .expect_err("the refusal");
    on.change_component(&tart, &component, json!({ "note": "pour les moules" }))
        .await
        .expect("the note");
    on.change_component(&tart, &component, json!({ "quantity": typed("0", "gram") }))
        .await
        .expect_err("the refusal");
    on.remove(&tart, &component).await.expect("the removal");

    assert_eq!(
        on.entries_of(&tart).await,
        by_the_person(&["created", "changed"])
    );
    assert_eq!(
        on.entries_of(&component).await,
        by_the_person(&["created", "changed", "deleted"])
    );
}

#[tokio::test]
async fn cpt_07_2_ac1_ac2_adds_a_recipe_whose_yield_is_a_mass_refuses_another_dimension_both_kinds_a_cycle_with_its_path_and_an_unknown_nested_recipe()
 {
    let on = Composed::new().await;
    let Tart { tart, flour, .. } = on.tart().await;
    on.component(&tart, grams_of(&flour, "250")).await;
    let pastry = on
        .recipe(json!({ "name": "Pâte sucrée exemple", "yield": typed("1,2", "kilogram") }))
        .await;
    let syrup = on
        .recipe(json!({ "name": "Sirop exemple", "yield": typed("1", "litre") }))
        .await;
    let of_pastry =
        json!({ "recipeId": pastry, "quantity": typed("300", "gram"), "note": "abaisse" });
    let of_the_tart = json!({ "recipeId": tart, "quantity": typed("1", "piece") });

    let added = on.add(&tart, of_pastry.clone()).await.expect("the pastry");
    on.component(
        &pastry,
        json!({ "recipeId": syrup, "quantity": typed("50", "millilitre") }),
    )
    .await;
    let other_dimension = on
        .add(
            &tart,
            with(
                of_pastry.clone(),
                json!({ "quantity": typed("300", "millilitre") }),
            ),
        )
        .await;
    let both = on
        .add(
            &tart,
            with(of_pastry.clone(), json!({ "articleId": flour })),
        )
        .await;
    let into_what_it_holds = on.add(&pastry, of_the_tart.clone()).await;
    let further_down = on.add(&syrup, of_the_tart).await;
    let unknown_nested = on
        .add(
            &tart,
            with(
                of_pastry,
                json!({ "recipeId": recipes_support::id(recipes_support::UNKNOWN) }),
            ),
        )
        .await;

    let the_tart = json!({ "id": tart, "name": "Tarte exemple" });
    let the_pastry = json!({ "id": pastry, "name": "Pâte sucrée exemple" });
    let the_syrup = json!({ "id": syrup, "name": "Sirop exemple" });
    assert_eq!(
        (&added["kind"], &added["recipe"], &added["note"]),
        (
            &json!("recipe"),
            &json!({ "id": pastry, "name": "Pâte sucrée exemple", "yield": quantity_over("6", "5", "kilogram"), "yieldNoun": null, "icon": "pot-pate" }),
            &json!("abaisse")
        )
    );
    assert_eq!(
        other_dimension.map_err(|error| error["data"]["field"].clone()),
        Err(json!("quantity"))
    );
    assert_eq!(
        both.map_err(|error| error["data"]["field"].clone()),
        Err(json!("articleId"))
    );
    assert_eq!(
        into_what_it_holds,
        Err(json!({
            "kind": "recipe_would_contain_itself",
            "message": "The recipe \"Pâte sucrée exemple\" would contain itself: \"Pâte sucrée exemple\" would hold \"Tarte exemple\", which holds \"Pâte sucrée exemple\".",
            "data": { "path": [the_pastry, the_tart, the_pastry] },
        }))
    );
    assert_eq!(
        further_down.map_err(|error| error["data"]["path"].clone()),
        Err(json!([the_syrup, the_tart, the_pastry, the_syrup]))
    );
    assert_eq!(
        unknown_nested.map_err(|error| error["kind"].clone()),
        Err(json!("unknown_recipe"))
    );
    let components = on.read(&tart).await.expect("the tart")["components"].clone();
    assert_eq!(components[1], added);
    let added_id = added["id"].as_str().expect("an identifier");
    assert_eq!(on.entries_of(added_id).await, by_the_person(&["created"]));
}

#[tokio::test]
async fn refuses_a_yield_of_another_dimension_for_a_recipe_another_holds_and_changes_the_quantity_of_a_nested_recipe_within_the_dimension_of_its_yield()
 {
    let on = Composed::new().await;
    let Tart { tart, flour, .. } = on.tart().await;
    on.component(&tart, grams_of(&flour, "250")).await;
    let pastry = on
        .recipe(json!({ "name": "Pâte sucrée exemple", "yield": typed("1", "kilogram") }))
        .await;
    let component = on
        .component(
            &tart,
            json!({ "recipeId": pastry, "quantity": typed("300", "gram") }),
        )
        .await;

    let refused_change = on
        .change(
            &pastry,
            json!({ "yield": typed("4", "piece"), "yieldNoun": "abaisses" }),
        )
        .await;
    let same_dimension = on
        .change(&pastry, json!({ "yield": typed("900", "gram") }))
        .await
        .expect("the change");
    let changed = on
        .change_component(
            &tart,
            &component,
            json!({ "quantity": typed("2", "kilogram") }),
        )
        .await
        .expect("the quantity");
    let other_dimension = on
        .change_component(
            &tart,
            &component,
            json!({ "quantity": typed("2", "litre") }),
        )
        .await;

    assert_eq!(
        refused_change,
        Err(json!({
            "kind": "recipe_used_as_a_component",
            "message": "The yield of the recipe \"Pâte sucrée exemple\", a mass, cannot become a number of pieces: it is used by the recipe \"Tarte exemple\".",
            "data": {
                "uses": [{ "kind": "recipe", "name": "Tarte exemple" }],
                "usesShown": "\u{AB}\u{202F}Tarte exemple\u{202F}\u{BB}",
            },
        }))
    );
    assert_eq!(same_dimension["yield"], quantity("900", "gram"));
    assert_eq!(
        (
            &changed["kind"],
            &changed["recipe"]["yield"],
            &changed["quantity"]
        ),
        (
            &json!("recipe"),
            &quantity("900", "gram"),
            &quantity("2", "kilogram")
        )
    );
    assert_eq!(
        other_dimension.map_err(|error| error["data"]["field"].clone()),
        Err(json!("quantity"))
    );
}

#[tokio::test]
async fn cpt_07_2_ac3_reads_expanded_the_first_of_five_recipes_nested_one_in_the_next_with_the_ingredients_of_the_fifth_and_each_of_21_recipes_once()
 {
    let on = Composed::new().await;
    let Tart { tart, flour, .. } = on.tart().await;
    let of_the_tart = on
        .component(
            &tart,
            with(
                grams_of(&flour, "250"),
                json!({ "note": "pour les moules" }),
            ),
        )
        .await;
    let mut levels = vec![tart.clone()];
    for depth in 2..=5 {
        levels.push(
            on.recipe(json!({ "name": format!("Recette exemple niveaux {depth}"), "yield": typed("1", "kilogram") }))
                .await,
        );
    }
    let mut lines = Vec::new();
    for index in 0..4 {
        lines.push(
            on.component(
                &levels[index],
                json!({ "recipeId": levels[index + 1], "quantity": typed(&format!("{}00", index + 1), "gram") }),
            )
            .await,
        );
    }
    let of_the_fifth = on
        .component(
            &levels[4],
            json!({ "articleId": flour, "quantity": typed("3", "piece") }),
        )
        .await;

    let read = on
        .answer(read_expanded_recipe_inner(
            &on.recipes.ports(),
            id_of(&tart),
        ))
        .await;

    let ingredient_line = |id: &str, quantity: Value, note: Value| json!({ "id": id, "kind": "ingredient", "ingredient": the_ingredient(&flour), "quantity": quantity, "note": note, "loss": null, "offerId": null, "variantId": null, "onDemand": false });
    let once = |depth: usize| {
        let mut components = Vec::new();
        if depth == 1 {
            components.push(ingredient_line(
                &of_the_tart,
                quantity("250", "gram"),
                json!("pour les moules"),
            ));
        }
        components.push(if depth == 5 {
            ingredient_line(&of_the_fifth, quantity("3", "piece"), Value::Null)
        } else {
            json!({
                "id": lines[depth - 1],
                "kind": "recipe",
                "recipe": { "id": levels[depth] },
                "quantity": quantity(&format!("{depth}00"), "gram"),
                "note": null,
                "onDemand": false,
            })
        });
        json!({
            "id": levels[depth - 1],
            "name": if depth == 1 { "Tarte exemple".to_string() } else { format!("Recette exemple niveaux {depth}") },
            "yield": if depth == 1 { quantity("8", "piece") } else { quantity("1", "kilogram") },
            "yieldNoun": if depth == 1 { json!("parts") } else { Value::Null },
            "components": components,
        })
    };
    assert_eq!(
        read,
        Ok(json!({ "recipe": tart, "recipes": (1..=5).map(once).collect::<Vec<_>>() }))
    );

    let doubled = on
        .recipe(json!({ "name": "Recette exemple doublées 0", "yield": typed("1", "kilogram") }))
        .await;
    let mut chain = vec![doubled.clone()];
    for depth in 1..=20 {
        chain.push(
            on.recipe(json!({ "name": format!("Recette exemple doublées {depth}"), "yield": typed("1", "kilogram") }))
                .await,
        );
    }
    for (index, holder) in chain.iter().enumerate() {
        let line = chain.get(index + 1).map_or_else(
            || grams_of(&flour, "1"),
            |below| json!({ "recipeId": below, "quantity": typed("1", "gram") }),
        );
        on.component(holder, line.clone()).await;
        on.component(holder, line).await;
    }
    let expanded = on
        .answer(read_expanded_recipe_inner(
            &on.recipes.ports(),
            id_of(&doubled),
        ))
        .await
        .expect("the expanded read");
    let met: Vec<Value> = expanded["recipes"]
        .as_array()
        .expect("the recipes")
        .iter()
        .map(|recipe| recipe["id"].clone())
        .collect();
    assert_eq!(met, chain.iter().map(|id| json!(id)).collect::<Vec<_>>());
}

#[tokio::test]
async fn cpt_07_2_ac4_answers_the_recipes_that_hold_a_recipe_each_once_by_its_name_in_the_order_of_their_names_and_not_one_that_holds_it_through_another()
 {
    let on = Composed::new().await;
    let a_kilogram = |name: &str| json!({ "name": name, "yield": typed("1", "kilogram") });
    let pastry = on.recipe(a_kilogram("Pâte sucrée exemple")).await;
    let nesting = |nested: &str| json!({ "recipeId": nested, "quantity": typed("100", "gram") });
    // Kept in an order that is neither the one answered nor its reverse: "a" comes before "Z",
    // which the order of the code points would put first, and "z" before "é".
    let mut holders = Vec::new();
    for name in ["Zeste", "abricot", "éclair"] {
        holders.push(on.recipe(a_kilogram(&format!("{name} exemple"))).await);
    }
    for holder in &holders {
        on.component(holder, nesting(&pastry)).await;
    }
    on.component(&holders[1], nesting(&pastry)).await;
    let turnover = on.recipe(a_kilogram("Chausson exemple")).await;
    on.component(&turnover, nesting(&holders[1])).await;

    let uses = on
        .answer(read_recipe_uses_inner(
            &on.recipes.ports(),
            id_of(&pastry.to_uppercase()),
        ))
        .await;
    let of_the_turnover = on
        .answer(read_recipe_uses_inner(
            &on.recipes.ports(),
            id_of(&turnover),
        ))
        .await;

    let as_a_recipe = |name: &str| json!({ "kind": "recipe", "name": format!("{name} exemple") });
    assert_eq!(
        uses,
        Ok(json!({
            "uses": [as_a_recipe("abricot"), as_a_recipe("Zeste"), as_a_recipe("éclair")],
            "usesShown": "\u{AB}\u{202F}abricot exemple\u{202F}\u{BB}, \u{AB}\u{202F}Zeste exemple\u{202F}\u{BB} et \u{AB}\u{202F}éclair exemple\u{202F}\u{BB}",
        }))
    );
    assert_eq!(of_the_turnover, Ok(json!({ "uses": [], "usesShown": "" })));
}

#[tokio::test]
async fn cpt_07_3_ac2_ac3_ac4_sets_a_loss_on_one_component_read_alone_and_expanded_removes_it_with_null_adds_an_ingredient_with_its_loss_and_refuses_a_loss_out_of_bounds_or_on_a_nested_recipe()
 {
    let on = Composed::new().await;
    let Tart { tart, flour, .. } = on.tart().await;
    let first = on.component(&tart, grams_of(&flour, "250")).await;
    let component = on
        .component(
            &tart,
            with(grams_of(&flour, "80"), json!({ "note": "pour les moules" })),
        )
        .await;
    let third = on.component(&tart, grams_of(&flour, "30")).await;
    let pastry = on
        .recipe(json!({ "name": "Pâte sucrée exemple", "yield": typed("1", "kilogram") }))
        .await;
    let nested = on
        .component(
            &tart,
            json!({ "recipeId": pastry, "quantity": typed("300", "gram") }),
        )
        .await;
    let sixty = ratio("60", "1");

    let set = on
        .change_component(&tart, &component, json!({ "loss": "60" }))
        .await
        .expect("the loss");
    let read = on.read(&tart).await.expect("the tart");
    let expanded = on
        .answer(read_expanded_recipe_inner(
            &on.recipes.ports(),
            id_of(&tart),
        ))
        .await
        .expect("the expanded read");
    let refusals = [
        on.change_component(&tart, &component, json!({ "loss": "100" }))
            .await,
        on.change_component(&tart, &component, json!({ "loss": "-0,01" }))
            .await,
        on.change_component(&tart, &nested, json!({ "loss": "20" }))
            .await,
        on.add(
            &tart,
            json!({ "recipeId": pastry, "quantity": typed("300", "gram"), "loss": "20" }),
        )
        .await,
    ];
    let removed = on
        .change_component(&tart, &component, json!({ "loss": null }))
        .await
        .expect("the loss removed");
    let added = on
        .add(
            &tart,
            with(grams_of(&flour, "70"), json!({ "loss": "12,5" })),
        )
        .await
        .expect("the addition");

    let losses = |recipe: &Value| -> Vec<(Value, Value)> {
        recipe["components"]
            .as_array()
            .expect("the components")
            .iter()
            .filter(|line| line["kind"] == json!("ingredient"))
            .map(|line| (line["id"].clone(), line["loss"].clone()))
            .collect()
    };
    let set_losses = vec![
        (json!(first), Value::Null),
        (json!(component), sixty.clone()),
        (json!(third), Value::Null),
    ];
    assert_eq!(
        (&set["loss"], &set["note"]),
        (&sixty, &json!("pour les moules"))
    );
    assert_eq!(losses(&read), set_losses);
    assert_eq!(losses(&expanded["recipes"][0]), set_losses);
    let rule = "The loss of an ingredient is a percentage of at least 0 and below 100, such as 20 for 20 %.";
    let on_a_recipe = "A loss is set on an ingredient only, never on a nested recipe: what a recipe loses is in its yield.";
    assert_eq!(
        refusals,
        [
            Err(refused_as("loss", "not_below_a_hundred", rule)),
            Err(refused_as("loss", "below_zero", rule)),
            Err(invalid("loss", on_a_recipe)),
            Err(invalid("loss", on_a_recipe)),
        ]
    );
    assert_eq!(removed["loss"], Value::Null);
    assert_eq!(added["loss"], ratio("25", "2"));
    assert_eq!(
        on.entries_of(&component).await,
        by_the_person(&["created", "changed", "changed"])
    );
    assert_eq!(on.entries_of(&nested).await, by_the_person(&["created"]));
}

/// The fields of the entries of an object, in their order, as the change journal keeps them.
async fn fields_of(on: &Composed, object: &str) -> Vec<Value> {
    let rows: Vec<String> = sqlx::query_scalar(
        "SELECT fields FROM change_entry WHERE object_id = ? ORDER BY recording_number",
    )
    .bind(object)
    .fetch_all(on.purchasing.database.pool())
    .await
    .expect("the entries");
    rows.iter()
        .map(|fields| serde_json::from_str(fields).expect("the fields"))
        .collect()
}

/// CPT-14.13 AC2: the sugar of the tart set on demand is read so, on its page with "sur demande,
/// hors coût", out of the cost of the tart, then cleared, counted again; the journal holds both
/// changes, each with its value before and after. A nested recipe is set on demand as well.
#[tokio::test]
async fn cpt_14_13_ac2_a_component_set_on_demand_then_cleared_is_kept_journaled_and_counted_again()
{
    use comptoir_lib::commands::read_recipe_cost_inner;
    let on = Composed::new().await;
    let Tart { tart, .. } = on.tart().await;
    let supplier = create_supplier_inner(
        &on.purchasing.ports().await,
        arguments(json!({ "name": "Moulin exemple" })),
    )
    .await
    .expect("the supplier")
    .id;
    let creation = json!({
        "name": "Sucre exemple",
        "type": "ingredient",
        "unit": "gram",
        "firstOffer": { "supplierId": supplier, "packSize": typed("1", "kilogram"), "amount": "2,00" },
    });
    let sugar = create_article_inner(&on.purchasing.ports().await, arguments(creation))
        .await
        .expect("the sugar")
        .id;
    let first = on.component(&tart, grams_of(&sugar, "250")).await;
    let decoration = on.component(&tart, grams_of(&sugar, "50")).await;
    let pastry = on
        .recipe(json!({ "name": "Pâte sucrée exemple", "yield": typed("1", "kilogram") }))
        .await;
    let nested = on
        .component(
            &tart,
            json!({ "recipeId": pastry, "quantity": typed("300", "gram") }),
        )
        .await;
    let total = async || {
        let (purchasing, recipes) = (on.purchasing.ports().await, on.recipes.ports());
        let cost = read_recipe_cost_inner(&CostsPorts::of(&purchasing, &recipes), id_of(&tart))
            .await
            .expect("the cost of the tart");
        serde_json::to_value(cost).expect("JSON")["total"].clone()
    };
    let on_demand_of = |recipe: &Value| -> Vec<(Value, Value)> {
        recipe["components"]
            .as_array()
            .expect("the components")
            .iter()
            .map(|line| (line["id"].clone(), line["onDemand"].clone()))
            .collect()
    };
    let counted = total().await;

    let set = on
        .answer(change_component_on_its_page_inner(
            &on.recipes.ports(),
            id_of(&tart),
            id_of(&decoration),
            arguments(json!({ "onDemand": true })),
        ))
        .await
        .expect("the decoration on demand");
    let nested_set = on
        .change_component(&tart, &nested, json!({ "onDemand": true }))
        .await
        .expect("the pastry on demand");
    let read = on.read(&tart).await.expect("the tart");
    let out = total().await;
    let cleared = on
        .change_component(&tart, &decoration, json!({ "onDemand": false }))
        .await
        .expect("the decoration counted again");
    let again = total().await;

    assert_eq!(set["onDemandShown"], json!("sur demande, hors coût"));
    assert_eq!(nested_set["onDemand"], json!(true));
    assert_eq!(
        on_demand_of(&read),
        [
            (json!(first), json!(false)),
            (json!(decoration), json!(true)),
            (json!(nested), json!(true)),
        ]
    );
    assert_eq!(cleared["onDemand"], json!(false));
    // 250 g and 50 g of sugar at 2,00 € the kg, the pastry costing nothing: 0,60 € with the
    // decoration, 0,50 € without it.
    assert_eq!(
        (counted, out, again.clone()),
        (ratio("3", "5"), ratio("1", "2"), ratio("3", "5"))
    );
    assert_eq!(
        on.entries_of(&decoration).await,
        by_the_person(&["created", "changed", "changed"])
    );
    let fields = fields_of(&on, &decoration).await;
    assert_eq!(
        fields[1..],
        [
            json!([{ "name": "onDemand", "before": false, "after": true }]),
            json!([{ "name": "onDemand", "before": true, "after": false }]),
        ]
    );
}

/// The example tart with all a copy takes: in a category, the flour with the note "pour les
/// moules" and a loss of 20 %, 300 g of an example cream with the note "abaisse", then a step of
/// 15 minutes of work. Its identifier, and the cream's.
async fn whole_tart(on: &Composed) -> (String, String, String) {
    let Tart { tart, flour, .. } = on.tart().await;
    let ports = on.recipes.ports();
    let category = create_category(
        CreateCategoryPorts {
            categories: ports.unit,
            writes: ports.unit,
            ids: ports.ids,
        },
        CreateCategoryRequest {
            name: "Tartes exemple".to_string(),
            colour: "gold".to_string(),
            icon: "citrus".to_string(),
            actor: Actor::Person,
        },
    )
    .await
    .expect("the unit")
    .expect("the category");
    on.change(&tart, json!({ "categoryId": category.id().to_string() }))
        .await
        .expect("in the category");
    on.component(
        &tart,
        with(
            grams_of(&flour, "250"),
            json!({ "note": "pour les moules", "loss": "20" }),
        ),
    )
    .await;
    let cream = on
        .recipe(json!({ "name": "Crème exemple", "yield": typed("1", "kilogram") }))
        .await;
    on.component(
        &tart,
        json!({ "recipeId": cream, "quantity": typed("300", "gram"), "note": "abaisse" }),
    )
    .await;
    add_step(
        AddStepPorts {
            writes: ports.unit,
            ids: ports.ids,
            appliances: &ports.appliances,
        },
        AddStepRequest {
            recipe_id: id_of(&tart).into(),
            content: StepContent {
                text: "Foncer.".to_string(),
                working_time: Some(15),
                appliance: None,
                appliance_id: None,
                appliance_time: None,
                resting_time: None,
            },
            actor: Actor::Person,
        },
    )
    .await
    .expect("the unit")
    .expect("the step");
    (tart, cream, category.id().to_string())
}

/// A JSON without the identifiers it holds.
fn without_identifiers(value: &Value) -> Value {
    match value {
        Value::Object(fields) => Value::Object(
            fields
                .iter()
                .filter(|(key, _)| key.as_str() != "id")
                .map(|(key, field)| (key.clone(), without_identifiers(field)))
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.iter().map(without_identifiers).collect()),
        other => other.clone(),
    }
}

fn lines_of(recipe: &Value) -> Vec<Value> {
    ["components", "steps"]
        .iter()
        .flat_map(|key| recipe[key].as_array().expect("the lines").clone())
        .map(|line| line["id"].clone())
        .collect()
}

#[tokio::test]
async fn cpt_07_10_ac1_ac2_duplicates_a_recipe_with_its_category_its_yield_its_components_and_its_steps_answered_as_it_is_read_named_after_it_and_journaled_by_the_person_at_the_station()
 {
    let on = Composed::new().await;
    let (tart, _, category) = whole_tart(&on).await;
    let original = on.read(&tart).await.expect("the tart");

    let first = on
        .answer(duplicate_recipe_inner(&on.recipes.ports(), id_of(&tart)))
        .await
        .expect("the copy");
    let second = on
        .answer(duplicate_recipe_inner(
            &on.recipes.ports(),
            id_of(&tart.to_uppercase()),
        ))
        .await
        .expect("the second copy");
    let unknown = on
        .answer(duplicate_recipe_inner(
            &on.recipes.ports(),
            id_of(&recipes_support::id(recipes_support::UNKNOWN)),
        ))
        .await;

    let copy = first["id"].as_str().expect("an identifier");
    assert_eq!(first, on.read(copy).await.expect("the copy read"));
    assert_eq!(
        without_identifiers(&first),
        without_identifiers(&with(
            original.clone(),
            json!({ "name": "Tarte exemple (copie)" })
        ))
    );
    assert_eq!(first["categoryId"], json!(category));
    assert_eq!(
        (
            &first["components"][0]["loss"],
            &first["components"][1]["note"],
            &first["steps"][0]["workingTime"]
        ),
        (&ratio("20", "1"), &json!("abaisse"), &json!(15))
    );
    assert_eq!(
        first["stepTotals"],
        json!({ "workingTime": 15, "applianceTimes": [], "restingTime": 0 })
    );
    let original_lines = lines_of(&original);
    assert_eq!(lines_of(&first).len(), 3);
    assert!(
        lines_of(&first)
            .iter()
            .all(|line| !original_lines.contains(line))
    );
    assert_eq!(second["name"], json!("Tarte exemple (copie 2)"));
    assert_eq!(
        unknown,
        Err(recipes_support::unknown_recipe(recipes_support::UNKNOWN))
    );
    assert_eq!(on.entries_of(copy).await, by_the_person(&["created"]));
}

#[tokio::test]
async fn cpt_07_10_ac3_ac4_refuses_to_delete_a_recipe_three_others_hold_naming_each_once_and_deletes_one_no_other_holds_with_its_components_and_its_steps_journaled_by_the_person_at_the_station()
 {
    let on = Composed::new().await;
    let (tart, cream, _) = whole_tart(&on).await;
    // Created in an order that is neither the order of their names nor its reverse.
    for name in ["Zeste exemple", "abricot exemple"] {
        let holder = on
            .recipe(json!({ "name": name, "yield": typed("1", "kilogram") }))
            .await;
        on.component(
            &holder,
            json!({ "recipeId": cream, "quantity": typed("100", "gram") }),
        )
        .await;
    }
    let read = on.read(&tart).await.expect("the tart");
    let components: Vec<String> = read["components"]
        .as_array()
        .expect("the components")
        .iter()
        .map(|line| line["id"].as_str().expect("an identifier").to_string())
        .collect();
    let step = read["steps"][0]["id"]
        .as_str()
        .expect("the step")
        .to_string();

    let in_use = on
        .answer(delete_recipe_inner(&on.recipes.ports(), id_of(&cream)))
        .await;
    let deleted = on
        .answer(delete_recipe_inner(
            &on.recipes.ports(),
            id_of(&tart.to_uppercase()),
        ))
        .await;
    let again = on
        .answer(delete_recipe_inner(&on.recipes.ports(), id_of(&tart)))
        .await;

    assert_eq!(
        in_use,
        Err(json!({
            "kind": "recipe_in_use",
            "message": "The recipe \"Crème exemple\" cannot be deleted: it is used by the recipe \"abricot exemple\", the recipe \"Tarte exemple\", the recipe \"Zeste exemple\".",
            "data": {
                "uses": [
                    { "kind": "recipe", "name": "abricot exemple" },
                    { "kind": "recipe", "name": "Tarte exemple" },
                    { "kind": "recipe", "name": "Zeste exemple" },
                ],
                "usesShown": "\u{AB}\u{202F}abricot exemple\u{202F}\u{BB}, \u{AB}\u{202F}Tarte exemple\u{202F}\u{BB} et \u{AB}\u{202F}Zeste exemple\u{202F}\u{BB}",
            },
        }))
    );
    assert_eq!(deleted, Ok(Value::Null));
    assert_eq!(
        again.map_err(|error| error["kind"].clone()),
        Err(json!("unknown_recipe"))
    );
    assert_eq!(
        on.read(&tart).await.map_err(|error| error["kind"].clone()),
        Err(json!("unknown_recipe"))
    );
    assert_eq!(
        on.entries_of(&tart).await,
        by_the_person(&["created", "changed", "deleted"])
    );
    for component in &components {
        assert_eq!(
            on.entries_of(component).await,
            by_the_person(&["created", "deleted"])
        );
    }
    assert_eq!(
        on.entries_of(&step).await,
        by_the_person(&["created", "deleted"])
    );
    assert!(on.read(&cream).await.is_ok());
}

#[tokio::test]
async fn cpt_07_21_the_uses_of_an_article_name_the_recipes_its_components_are_in_after_its_offer_until_they_are_removed()
 {
    let on = Composed::new().await;
    let Tart { tart, flour, .. } = on.tart().await;
    let first = on.component(&tart, grams_of(&flour, "250")).await;
    let second = on.component(&tart, grams_of(&flour, "250")).await;
    // Kept after the components: the offer comes first whatever the order they were kept in.
    let supplier = create_supplier_inner(
        &on.purchasing.ports().await,
        arguments(json!({ "name": "Moulin exemple" })),
    )
    .await
    .expect("the supplier")
    .id;
    let offer = add_offer_inner(
        &on.purchasing.ports().await,
        id_of(&flour),
        arguments(json!({ "supplierId": supplier, "packSize": { "value": "25", "unit": "kilogram" }, "packName": "sac" })),
    )
    .await
    .expect("the offer")
    .id;

    let uses = on
        .answer(read_article_uses_inner(
            &on.purchasing.ports().await,
            id_of(&flour),
        ))
        .await;
    let refused_deletion = on
        .answer(delete_article_inner(
            &on.purchasing.ports().await,
            id_of(&flour),
        ))
        .await;
    on.remove(&tart, &first).await.expect("the first removed");
    on.remove(&tart, &second).await.expect("the second removed");
    // CPT-10: its offer no longer keeps it, and goes with it.
    let deleted = on
        .answer(delete_article_inner(
            &on.purchasing.ports().await,
            id_of(&flour),
        ))
        .await;

    let uses_of_the_flour = json!([
        { "kind": "offer", "id": offer, "name": "Moulin exemple, sac, 25 kg" },
        { "kind": "recipe", "id": tart, "name": "Tarte exemple" },
    ]);
    assert_eq!(
        uses,
        Ok(
            json!({ "uses": uses_of_the_flour, "recipesShown": "1 recette", "offersShown": "1 offre" })
        )
    );
    assert_eq!(
        refused_deletion,
        Err(json!({
            "kind": "article_in_use",
            "message": "The article \"Farine exemple\" cannot be deleted: it is used by the recipe \"Tarte exemple\".",
            "data": {
                "uses": [{ "kind": "recipe", "id": tart, "name": "Tarte exemple" }],
                "usesShown": "la recette «\u{202f}Tarte exemple\u{202f}»",
            },
        }))
    );
    assert_eq!(deleted, Ok(Value::Null));
}

#[tokio::test]
async fn an_ingredient_asking_for_a_variant_names_it_on_its_page_and_its_sheet_keeps_it_from_deletion_and_a_variant_of_another_article_is_refused()
 {
    let on = Composed::new().await;
    let Tart { tart, flour, a_box } = on.tart().await;
    let component = on.component(&tart, grams_of(&flour, "250")).await;
    let supplier = create_supplier_inner(
        &on.purchasing.ports().await,
        arguments(json!({ "name": "Moulin exemple" })),
    )
    .await
    .expect("the supplier")
    .id;
    add_offer_inner(
        &on.purchasing.ports().await,
        id_of(&flour),
        arguments(json!({ "supplierId": supplier, "packSize": typed("25", "kilogram") })),
    )
    .await
    .expect("the offer");
    let variants_of = async |article: &str, first: &str, name: &str| {
        let page = on
            .answer(create_variants_inner(
                &on.purchasing.ports().await,
                id_of(article),
                arguments(json!({ "firstName": first, "name": name })),
            ))
            .await
            .expect("the variants");
        page["variants"].clone()
    };
    let of_the_flour = variants_of(&flour, "T55", "T65").await;
    let of_the_box = variants_of(&a_box, "Petite", "Grande").await;
    let t65 = of_the_flour[1]["id"].as_str().expect("T65").to_string();

    let asking = on
        .answer(change_component_on_its_page_inner(
            &on.recipes.ports(),
            id_of(&tart),
            id_of(&component),
            arguments(json!({ "variantId": t65 })),
        ))
        .await;
    let elsewhere = on
        .change_component(
            &tart,
            &component,
            json!({ "variantId": of_the_box[0]["id"] }),
        )
        .await;
    let purchasing = on.purchasing.ports().await;
    let labelling = LabellingOnSqlite::on(
        purchasing.unit,
        &on.purchasing.database,
        purchasing.station_time,
    );
    let (compositions, articles) = (labelling.compositions(), labelling.facts());
    let sheet = on
        .answer(read_shown_recipe_sheet_inner(
            &on.recipes.ports(),
            LabellingPorts {
                compositions: &compositions,
                articles: &articles,
            },
            purchasing.unit,
            purchasing.unit,
            purchasing.station_time,
            Printing::Available,
            id_of(&tart),
        ))
        .await
        .expect("the sheet");
    let refused = on
        .answer(delete_variant_inner(
            &on.purchasing.ports().await,
            id_of(&t65),
        ))
        .await;
    let any = on
        .change_component(&tart, &component, json!({ "variantId": null }))
        .await;
    let deleted = on
        .answer(delete_variant_inner(
            &on.purchasing.ports().await,
            id_of(&t65),
        ))
        .await;

    assert_eq!(
        of_the_flour,
        json!([
            {
                "id": of_the_flour[0]["id"], "name": "T55", "offerCount": 1,
                "offersShown": "1 offre", "isForTheArticle": true, "pieceWeight": null,
                "litreWeight": null, "unitPrice": null,
            },
            {
                "id": t65, "name": "T65", "offerCount": 0, "offersShown": "aucune offre",
                "isForTheArticle": false, "pieceWeight": null, "litreWeight": null,
                "unitPrice": null,
            },
        ])
    );
    assert_eq!(
        asking.expect("asking")["variant"],
        json!({ "id": t65, "name": "T65" })
    );
    assert_eq!(
        elsewhere.expect_err("a variant of the box")["kind"],
        json!("invalid_input")
    );
    assert_eq!(
        sheet["ingredients"][0]["nameShown"],
        json!("Farine exemple T65")
    );
    assert_eq!(
        refused,
        Err(json!({
            "kind": "variant_in_use",
            "message": "The variant cannot be deleted: it is used by the recipe \"Tarte exemple\".",
            "data": {
                "uses": [{ "kind": "recipe", "id": tart, "name": "Tarte exemple" }],
                "usesShown": "la recette «\u{202f}Tarte exemple\u{202f}»",
            },
        }))
    );
    assert_eq!(any.expect("any variant")["variantId"], Value::Null);
    assert_eq!(
        deleted.expect("the article")["variants"]
            .as_array()
            .map(Vec::len),
        Some(1)
    );
}

#[tokio::test]
async fn an_ingredient_pinned_on_an_offer_keeps_it_its_deletion_refused_naming_the_recipe_until_the_line_goes_back_to_the_preferred_offer_and_an_offer_of_another_article_is_refused()
 {
    let on = Composed::new().await;
    let Tart { tart, flour, a_box } = on.tart().await;
    let component = on.component(&tart, grams_of(&flour, "250")).await;
    let supplier = create_supplier_inner(
        &on.purchasing.ports().await,
        arguments(json!({ "name": "Moulin exemple" })),
    )
    .await
    .expect("the supplier")
    .id;
    let offer_of = async |article: &str| {
        add_offer_inner(
            &on.purchasing.ports().await,
            id_of(article),
            arguments(json!({
                "supplierId": supplier,
                "packSize": { "value": "25", "unit": "kilogram" },
                "brand": "Marque exemple",
                "label": "bio",
                "note": "Épuisé en décembre",
            })),
        )
        .await
        .expect("the offer")
        .id
        .to_string()
    };
    let offer = offer_of(&flour).await;
    let of_the_box = offer_of(&a_box).await;

    let pinned = on
        .change_component(&tart, &component, json!({ "offerId": offer }))
        .await;
    let elsewhere = on
        .change_component(&tart, &component, json!({ "offerId": of_the_box }))
        .await;
    let read = on.read(&tart).await.expect("the recipe");
    let purchasing = on.purchasing.ports().await;
    let labelling = LabellingOnSqlite::on(
        purchasing.unit,
        &on.purchasing.database,
        purchasing.station_time,
    );
    let (compositions, articles) = (labelling.compositions(), labelling.facts());
    let sheet = on
        .answer(read_shown_recipe_sheet_inner(
            &on.recipes.ports(),
            LabellingPorts {
                compositions: &compositions,
                articles: &articles,
            },
            purchasing.unit,
            purchasing.unit,
            purchasing.station_time,
            Printing::Available,
            id_of(&tart),
        ))
        .await
        .expect("the sheet");
    let refused = on
        .answer(delete_offer_inner(
            &on.purchasing.ports().await,
            id_of(&offer),
        ))
        .await;
    let unpinned = on
        .change_component(&tart, &component, json!({ "offerId": null }))
        .await;
    let deleted = on
        .answer(delete_offer_inner(
            &on.purchasing.ports().await,
            id_of(&offer),
        ))
        .await;

    assert_eq!(pinned.expect("pinned")["offerId"], json!(offer));
    assert_eq!(
        elsewhere.expect_err("an offer of the box")["kind"],
        json!("invalid_input")
    );
    assert_eq!(read["components"][0]["offerId"], json!(offer));
    assert_eq!(
        sheet["ingredients"][0]["offerShown"],
        json!("Moulin exemple")
    );
    assert_eq!(
        sheet["ingredients"][0]["offerTags"],
        json!(["Marque exemple", "bio"])
    );
    assert_eq!(
        refused,
        Err(json!({
            "kind": "offer_in_use",
            "message": "The offer cannot be deleted: it is used by the recipe \"Tarte exemple\".",
            "data": {
                "uses": [{ "kind": "recipe", "id": tart, "name": "Tarte exemple" }],
                "usesShown": "la recette «\u{202f}Tarte exemple\u{202f}»",
            },
        }))
    );
    assert_eq!(unpinned.expect("unpinned")["offerId"], Value::Null);
    assert_eq!(deleted, Ok(Value::Null));
}

#[tokio::test]
async fn cpt_07_1_ac4_refuses_that_an_article_a_recipe_uses_becomes_packaging_naming_the_recipe_and_lets_it_once_no_recipe_uses_it()
 {
    let on = Composed::new().await;
    let Tart { tart, flour, .. } = on.tart().await;
    let component = on.component(&tart, grams_of(&flour, "250")).await;
    let purchasing = on.purchasing.ports().await;
    let change = |body: Value| change_article_inner(&purchasing, id_of(&flour), arguments(body));

    let refused_change = on
        .answer(change(
            json!({ "name": "Sachet exemple", "type": "packaging" }),
        ))
        .await;
    let resold = on
        .answer(change(json!({ "type": "resold_as_it_is" })))
        .await
        .expect("resold as it is");
    on.remove(&tart, &component).await.expect("the removal");
    let packaging = on
        .answer(change(json!({ "type": "packaging" })))
        .await
        .expect("packaging");

    assert_eq!(
        refused_change,
        Err(json!({
            "kind": "article_used_as_an_ingredient",
            "message": "The article \"Farine exemple\" cannot become packaging: it is used by the recipe \"Tarte exemple\".",
            "data": {
                "uses": [{ "kind": "recipe", "id": tart, "name": "Tarte exemple" }],
                "recipesUsingIt": "la recette «\u{202f}Tarte exemple\u{202f}» l'utilise",
            },
        }))
    );
    assert_eq!(resold["type"], json!("resold_as_it_is"));
    assert_eq!(packaging["type"], json!("packaging"));
}

impl Composed {
    async fn step(&self, recipe: &str, body: Value) -> Result<Value, Value> {
        self.answer(add_step_inner(
            &self.recipes.ports(),
            id_of(recipe),
            arguments(body),
        ))
        .await
    }

    async fn step_id(&self, recipe: &str, body: Value) -> String {
        let added = self.step(recipe, body).await.expect("the step");
        added["id"].as_str().expect("an identifier").to_string()
    }

    async fn change_step(&self, recipe: &str, step: &str, body: Value) -> Result<Value, Value> {
        self.answer(change_step_inner(
            &self.recipes.ports(),
            id_of(recipe),
            arguments(json!(step)),
            arguments(body),
        ))
        .await
    }

    async fn move_step(&self, recipe: &str, step: &str, position: i32) -> Result<Value, Value> {
        self.answer(move_step_inner(
            &self.recipes.ports(),
            id_of(recipe),
            arguments(json!(step)),
            arguments(json!({ "position": position })),
        ))
        .await
    }

    async fn remove_step(&self, recipe: &str, step: &str) -> Result<Value, Value> {
        self.answer(remove_step_inner(
            &self.recipes.ports(),
            id_of(recipe),
            arguments(json!(step)),
        ))
        .await
    }

    async fn steps_of(&self, recipe: &str) -> Vec<Value> {
        let read = self.read(recipe).await.expect("the recipe");
        read["steps"]
            .as_array()
            .expect("the steps")
            .iter()
            .map(|step| step["id"].clone())
            .collect()
    }

    async fn category(&self, body: Value) -> Result<Value, Value> {
        self.answer(create_category_inner(
            &self.recipes.ports(),
            arguments(body),
        ))
        .await
    }

    /// The example categories of a test, in this order: tarts, bases, biscuits.
    async fn categories_of(&self, test: &str) -> [String; 3] {
        let mut ids = Vec::new();
        for (name, colour, icon) in [
            ("Tartes exemple", "gold", "citrus"),
            ("Bases exemple", "lavender", "layers"),
            ("Biscuits exemple", "amber", "cookie"),
        ] {
            let body = json!({ "name": format!("{name} {test}"), "colour": colour, "icon": icon });
            let created = self.category(body).await.expect("the category");
            ids.push(created["id"].as_str().expect("an identifier").to_string());
        }
        ids.try_into().expect("three categories")
    }

    async fn order(&self) -> Vec<Value> {
        let listed = self
            .answer(list_categories_inner(&self.recipes.ports()))
            .await
            .expect("the categories");
        listed["categories"]
            .as_array()
            .expect("the categories")
            .iter()
            .map(|category| category["id"].clone())
            .collect()
    }

    async fn move_category(&self, category: &str, position: i32) -> Result<Value, Value> {
        self.answer(move_category_inner(
            &self.recipes.ports(),
            id_of(category),
            arguments(json!({ "position": position })),
        ))
        .await
    }

    async fn by_category(&self) -> Value {
        self.answer(list_recipes_by_category_inner(&self.recipes.ports()))
            .await
            .expect("the recipes by category")
    }

    /// The fields of each entry of a change of the object, in the order of their recording.
    async fn changed_fields_of(&self, object: &str) -> Vec<Value> {
        let rows: Vec<(String,)> = sqlx::query_as(
            "SELECT fields FROM change_entry WHERE object_id = ? AND action = 'changed' \
             ORDER BY recording_number",
        )
        .bind(object)
        .fetch_all(self.purchasing.database.pool())
        .await
        .expect("the entries");
        rows.into_iter()
            .map(|(fields,)| serde_json::from_str(&fields).expect("the fields, as JSON"))
            .collect()
    }
}

fn a_recipe_named(name: &str) -> Value {
    json!({ "name": name, "yield": typed("8", "piece"), "yieldNoun": "parts" })
}

const NOTHING: &str = "00000000-0000-4000-8000-0000000000b9";

#[tokio::test]
async fn cpt_07_8_ac1_ac2_ac3_adds_a_step_with_a_text_and_no_time_last_refuses_a_time_of_zero_and_an_appliance_without_its_time_naming_them_and_a_recipe_no_one_has()
 {
    let on = Composed::new().await;
    let tart = on.tart().await.tart;
    let first = on
        .step_id(&tart, json!({ "text": "Foncer.", "workingTime": 15 }))
        .await;

    let added = on.step(&tart, json!({ "text": "Zester le citron." })).await;
    let of_zero = on
        .step(
            &tart,
            json!({ "text": "Zester le citron.", "restingTime": 0 }),
        )
        .await;
    let without_its_time = on
        .step(
            &tart,
            json!({ "text": "Zester le citron.", "appliance": "Four exemple" }),
        )
        .await;
    let unknown = on
        .step(NOTHING, json!({ "text": "Zester le citron." }))
        .await;

    let added = added.expect("the step");
    let step = added["id"].as_str().expect("an identifier");
    assert_eq!(
        added,
        json!({
            "id": step,
            "text": "Zester le citron.",
            "workingTime": null,
            "appliance": null,
            "applianceId": null,
            "applianceTime": null,
            "restingTime": null,
        })
    );
    assert_eq!(
        of_zero,
        Err(invalid(
            "restingTime",
            "The resting time of a step is a whole number of minutes from 1 to 43200 (30 days), such as 25."
        ))
    );
    assert_eq!(
        without_its_time.map_err(|error| error["data"]["field"].clone()),
        Err(json!("applianceTime"))
    );
    assert_eq!(
        unknown,
        Err(refused(
            "unknown_recipe",
            &format!("No recipe has the identifier {NOTHING}.")
        ))
    );
    assert_eq!(on.steps_of(&tart).await, [json!(first), json!(step)]);
    assert_eq!(on.entries_of(step).await, by_the_person(&["created"]));
}

#[tokio::test]
async fn cpt_07_8_ac2_ac3_changes_the_resting_time_alone_of_a_step_refuses_a_working_time_below_zero_and_a_step_of_another_recipe_is_unknown_under_this_one()
 {
    let on = Composed::new().await;
    let tart = on.tart().await.tart;
    let other = on.recipe(a_recipe_named("Autre tarte exemple")).await;
    let step = on
        .step_id(
            &tart,
            json!({ "text": "Cuire.", "workingTime": 15, "appliance": "Four exemple", "applianceTime": 25, "restingTime": 120 }),
        )
        .await;
    let of_the_other = on.step_id(&other, json!({ "text": "Cuire." })).await;
    let change = json!({ "restingTime": 90 });

    let changed = on.change_step(&tart, &step, change.clone()).await;
    let below_zero = on
        .change_step(&tart, &step, json!({ "workingTime": -1 }))
        .await;
    let unknown_recipe = on.change_step(NOTHING, &step, change.clone()).await;
    let of_another_recipe = on.change_step(&tart, &of_the_other, change).await;

    assert_eq!(
        changed,
        Ok(json!({
            "id": step,
            "text": "Cuire.",
            "workingTime": 15,
            "appliance": "Four exemple",
            "applianceId": null,
            "applianceTime": 25,
            "restingTime": 90,
        }))
    );
    assert_eq!(
        below_zero.map_err(|error| error["data"]["field"].clone()),
        Err(json!("workingTime"))
    );
    assert_eq!(
        unknown_recipe.map_err(|error| error["kind"].clone()),
        Err(json!("unknown_recipe"))
    );
    assert_eq!(
        of_another_recipe,
        Err(refused(
            "unknown_step",
            &format!("The recipe has no step with the identifier {of_the_other}.")
        ))
    );
    assert_eq!(
        on.entries_of(&step).await,
        by_the_person(&["created", "changed"])
    );
}

#[tokio::test]
async fn cpt_07_8_ac4_ac5_moves_the_third_of_three_steps_first_read_so_with_their_totals_journals_the_order_before_and_after_and_refuses_a_position_after_the_last()
 {
    let on = Composed::new().await;
    let tart = on.tart().await.tart;
    let first = on
        .step_id(&tart, json!({ "text": "Foncer.", "workingTime": 15 }))
        .await;
    let second = on
        .step_id(
            &tart,
            json!({ "text": "Cuire.", "workingTime": 10, "appliance": "Four exemple", "applianceTime": 25 }),
        )
        .await;
    let third = on
        .step_id(
            &tart,
            json!({ "text": "Garnir.", "workingTime": 15, "restingTime": 120 }),
        )
        .await;

    let moved = on.move_step(&tart, &third, 1).await.expect("the move");
    let after_the_last = on.move_step(&tart, &third, 4).await;
    let unknown_recipe = on.move_step(NOTHING, &third, 1).await;

    let read = on.read(&tart).await.expect("the tart");
    assert_eq!(moved, json!({ "steps": read["steps"] }));
    assert_eq!(
        on.steps_of(&tart).await,
        [json!(third), json!(first), json!(second)]
    );
    assert_eq!(
        read["stepTotals"],
        json!({
            "workingTime": 40,
            "applianceTimes": [{ "appliance": "Four exemple", "time": 25 }],
            "restingTime": 120,
        })
    );
    assert_eq!(
        after_the_last.map_err(|error| error["data"]["field"].clone()),
        Err(json!("position"))
    );
    assert_eq!(
        unknown_recipe.map_err(|error| error["kind"].clone()),
        Err(json!("unknown_recipe"))
    );
    assert_eq!(
        on.changed_fields_of(&tart).await,
        [json!([{
            "name": "stepOrder",
            "before": [first, second, third],
            "after": [third, first, second],
        }])]
    );
    assert_eq!(
        on.entries_of(&tart).await,
        by_the_person(&["created", "changed"])
    );
}

#[tokio::test]
async fn removes_the_first_of_three_steps_the_others_read_in_their_order_and_a_step_of_another_recipe_is_unknown_under_this_one()
 {
    let on = Composed::new().await;
    let tart = on.tart().await.tart;
    let other = on.recipe(a_recipe_named("Autre tarte exemple")).await;
    let step = on.step_id(&tart, json!({ "text": "Foncer." })).await;
    let second = on.step_id(&tart, json!({ "text": "Cuire." })).await;
    let third = on.step_id(&tart, json!({ "text": "Garnir." })).await;
    let of_the_other = on.step_id(&other, json!({ "text": "Cuire." })).await;

    let of_another_recipe = on.remove_step(&tart, &of_the_other).await;
    let removed = on.remove_step(&tart, &step).await;

    assert_eq!(
        of_another_recipe.map_err(|error| error["kind"].clone()),
        Err(json!("unknown_step"))
    );
    assert_eq!(removed, Ok(Value::Null));
    assert_eq!(on.steps_of(&tart).await, [json!(second), json!(third)]);
    assert_eq!(on.steps_of(&other).await, [json!(of_the_other)]);
    assert_eq!(
        on.entries_of(&step).await,
        by_the_person(&["created", "deleted"])
    );
}

#[tokio::test]
async fn cpt_07_4_ac1_creates_a_category_listed_last_and_refuses_the_same_name_in_another_letter_case_with_that_category_journaled_by_the_person_at_the_station()
 {
    let on = Composed::new().await;
    let before = on.categories_of("création").await;
    let choux = json!({ "name": "Choux exemple création", "colour": "rose", "icon": "croissant" });

    let created = on.category(choux.clone()).await.expect("the category");
    let same_name = on
        .category(with(
            choux.clone(),
            json!({ "name": "CHOUX exemple création" }),
        ))
        .await;

    let id = created["id"].as_str().expect("an identifier");
    assert_eq!(created, with(json!({ "id": id }), choux));
    let mut order: Vec<Value> = before.iter().map(|id| json!(id)).collect();
    order.push(json!(id));
    assert_eq!(on.order().await, order);
    assert_eq!(
        same_name,
        Err(json!({
            "kind": "category_name_already_used",
            "message": "The name is already used by the category \"Choux exemple création\".",
            "data": { "category": { "id": id, "name": "Choux exemple création" } },
        }))
    );
    assert_eq!(on.order().await, order);
    assert_eq!(on.entries_of(id).await, by_the_person(&["created"]));
}

#[tokio::test]
async fn lists_every_category_in_its_order_with_its_colour_and_its_icon() {
    let on = Composed::new().await;
    let [tarts, bases, biscuits] = on.categories_of("liste").await;

    let listed = on.answer(list_categories_inner(&on.recipes.ports())).await;

    assert_eq!(
        listed,
        Ok(json!({ "categories": [
            { "id": tarts, "name": "Tartes exemple liste", "colour": "gold", "icon": "citrus" },
            { "id": bases, "name": "Bases exemple liste", "colour": "lavender", "icon": "layers" },
            { "id": biscuits, "name": "Biscuits exemple liste", "colour": "amber", "icon": "cookie" },
        ] }))
    );
}

#[tokio::test]
async fn renames_a_category_alone_keeping_its_colour_its_icon_and_its_place_refuses_the_name_of_another_in_another_letter_case_with_it_and_one_no_one_has()
 {
    let on = Composed::new().await;
    let [tarts, bases, biscuits] = on.categories_of("changement").await;
    let ports = on.recipes.ports();
    let change = |id: &str, body: Value| change_category_inner(&ports, id_of(id), arguments(body));

    let renamed = on
        .answer(change(
            &bases,
            json!({ "name": "Bases et crèmes exemple changement" }),
        ))
        .await;
    let same_name = on
        .answer(change(
            &bases,
            json!({ "name": "TARTES exemple changement" }),
        ))
        .await;
    let unknown = on.answer(change(NOTHING, json!({ "icon": "egg" }))).await;

    assert_eq!(
        renamed,
        Ok(json!({
            "id": bases,
            "name": "Bases et crèmes exemple changement",
            "colour": "lavender",
            "icon": "layers",
        }))
    );
    assert_eq!(
        same_name,
        Err(json!({
            "kind": "category_name_already_used",
            "message": "The name is already used by the category \"Tartes exemple changement\".",
            "data": { "category": { "id": tarts, "name": "Tartes exemple changement" } },
        }))
    );
    assert_eq!(
        unknown,
        Err(refused(
            "unknown_category",
            &format!("No category has the identifier {NOTHING}.")
        ))
    );
    assert_eq!(
        on.order().await,
        [json!(tarts), json!(bases), json!(biscuits)]
    );
}

#[tokio::test]
async fn cpt_07_4_ac4_and_cpt_07_22_ac3_moves_the_third_category_first_answers_the_whole_new_order_refuses_a_place_after_the_last_and_journals_one_entry_per_category_whose_place_changed_by_the_person_at_the_station()
 {
    let on = Composed::new().await;
    let [first, second, third] = on.categories_of("déplacement").await;

    let moved = on.move_category(&third, 1).await.expect("the move");
    let after_the_last = on.move_category(&third, 4).await;
    let unknown = on.move_category(NOTHING, 1).await;

    let answered: Vec<Value> = moved["categories"]
        .as_array()
        .expect("the categories")
        .iter()
        .map(|category| category["id"].clone())
        .collect();
    assert_eq!(answered, on.order().await);
    assert_eq!(answered, [json!(third), json!(first), json!(second)]);
    assert_eq!(
        after_the_last,
        Err(invalid(
            "position",
            "The position of a category is a whole number from 1 to 3, the number of categories."
        ))
    );
    assert_eq!(
        unknown.map_err(|error| error["kind"].clone()),
        Err(json!("unknown_category"))
    );
    for (category, before, after) in [(&first, 1, 2), (&second, 2, 3), (&third, 3, 1)] {
        assert_eq!(
            on.entries_of(category).await,
            by_the_person(&["created", "changed"]),
            "{category}"
        );
        assert_eq!(
            on.changed_fields_of(category).await,
            [json!([{ "name": "position", "before": before, "after": after }])],
            "{category}"
        );
    }
}

#[tokio::test]
async fn cpt_07_4_ac2_puts_a_recipe_in_a_category_which_the_recipes_by_category_list_it_under_and_refuses_a_category_no_one_has()
 {
    let on = Composed::new().await;
    let [tarts, bases, biscuits] = on.categories_of("rangement").await;
    let cream = on.recipe(a_recipe_named("Crème exemple rangement")).await;

    let put = on.change(&cream, json!({ "categoryId": bases })).await;
    let unknown = on.change(&cream, json!({ "categoryId": NOTHING })).await;
    let listed = on.by_category().await;

    assert_eq!(
        put.map(|recipe| (recipe["id"].clone(), recipe["categoryId"].clone())),
        Ok((json!(cream), json!(bases)))
    );
    assert_eq!(
        unknown,
        Err(refused(
            "unknown_category",
            &format!("No category has the identifier {NOTHING}.")
        ))
    );
    let recipes_of = |category: &str| {
        listed["categories"]
            .as_array()
            .expect("the categories")
            .iter()
            .find(|listed| listed["id"] == json!(category))
            .map(|listed| listed["recipes"].clone())
    };
    assert_eq!(
        [recipes_of(&tarts), recipes_of(&biscuits)],
        [Some(json!([])), Some(json!([]))]
    );
    assert_eq!(
        recipes_of(&bases).map(|recipes| recipes[0]["id"].clone()),
        Some(json!(cream))
    );
    assert_eq!(
        on.entries_of(&cream).await,
        by_the_person(&["created", "changed"])
    );
}

#[tokio::test]
async fn cpt_07_4_ac3_lists_the_categories_in_their_order_each_with_its_recipes_then_the_recipes_without_one()
 {
    let on = Composed::new().await;
    let [tarts, bases, biscuits] = on.categories_of("par catégorie").await;
    on.move_category(&biscuits, 1).await.expect("the move");
    let pastry = on
        .recipe(a_recipe_named("Pâte sucrée exemple par catégorie"))
        .await;
    let tart = on
        .recipe(a_recipe_named("Tarte exemple par catégorie"))
        .await;
    let cookie = on
        .recipe(a_recipe_named("Cookie exemple par catégorie"))
        .await;
    on.change(&pastry, json!({ "categoryId": bases }))
        .await
        .expect("the pastry in bases");
    on.change(&cookie, json!({ "categoryId": biscuits }))
        .await
        .expect("the cookie in biscuits");

    let listed = on.by_category().await;

    let categories = listed["categories"].as_array().expect("the categories");
    assert_eq!(
        categories
            .iter()
            .map(|category| category["id"].clone())
            .collect::<Vec<_>>(),
        on.order().await
    );
    assert_eq!(
        categories
            .iter()
            .map(|category| (
                category["id"].clone(),
                category["recipes"]
                    .as_array()
                    .expect("the recipes")
                    .iter()
                    .map(|recipe| recipe["id"].clone())
                    .collect::<Vec<_>>()
            ))
            .collect::<Vec<_>>(),
        [
            (json!(biscuits), vec![json!(cookie)]),
            (json!(tarts), vec![]),
            (json!(bases), vec![json!(pastry)]),
        ]
    );
    assert_eq!(
        categories[2]["recipes"],
        json!([{
            "id": pastry,
            "name": "Pâte sucrée exemple par catégorie",
            "yield": quantity("8", "piece"),
            "yieldNoun": "parts",
            "categoryId": bases,
            "icon": "pot-pate",
        }])
    );
    assert_eq!(
        listed["withoutCategory"],
        json!([with(
            a_recipe_named("Tarte exemple par catégorie"),
            json!({ "id": tart, "yield": quantity("8", "piece"), "categoryId": null, "icon": "tarte" })
        )])
    );
}

impl Composed {
    /// The list of the recipes the filter keeps, as the screen asks it.
    async fn shown_recipes(&self, filter: Value) -> Value {
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        self.answer(list_shown_recipes_inner(
            &CostsPorts::of(&purchasing, &recipes),
            arguments(filter),
        ))
        .await
        .expect("the list of the recipes")
    }
}

/// The names of the recipes of each line, after the name of its category, `null` for none.
fn named_lines(shown: &Value) -> Vec<Value> {
    shown["lines"]
        .as_array()
        .expect("the lines")
        .iter()
        .map(|line| {
            let names: Vec<&Value> = line["recipes"]
                .as_array()
                .expect("the recipes")
                .iter()
                .map(|recipe| &recipe["name"])
                .collect();
            json!([line["category"]["name"], names])
        })
        .collect()
}

#[tokio::test]
async fn cpt_23_7_ac1_to_ac3_lists_the_recipes_under_their_categories_in_the_order_of_french_kept_by_the_filter_and_written()
 {
    let on = Composed::new().await;
    let [tarts, bases, _biscuits] = on.categories_of("liste").await;
    let flour = on.article("Farine exemple", "ingredient", "gram").await;
    let in_category = |name: &str, category: &str, yielded: Value, noun: Option<&str>| {
        let mut body = json!({ "name": name, "yield": yielded });
        if let Some(noun) = noun {
            body["yieldNoun"] = json!(noun);
        }
        (body, category.to_string())
    };
    let created = [
        in_category(
            "Tarte exemple",
            &tarts,
            typed("12", "piece"),
            Some("pièces"),
        ),
        in_category("Éclair exemple", &tarts, typed("8", "piece"), Some("parts")),
        in_category("Pâte exemple", &bases, typed("1,2", "kilogram"), None),
        in_category("crème exemple", &bases, typed("2", "litre"), None),
    ];
    let mut ids = Vec::new();
    for (body, category) in created {
        let recipe = on.recipe(body).await;
        on.change(&recipe, json!({ "categoryId": category }))
            .await
            .expect("the recipe put in its category");
        ids.push(recipe);
    }
    let syrup = on
        .recipe(json!({ "name": "Sirop exemple", "yield": typed("1", "litre") }))
        .await;
    // The flour has no offer: the cost of the tart misses its price.
    on.component(
        &ids[0],
        json!({ "articleId": flour, "quantity": typed("250", "gram") }),
    )
    .await;

    let every = on
        .shown_recipes(json!({ "search": "", "toComplete": false, "categoryId": null }))
        .await;

    assert_eq!(
        named_lines(&every),
        [
            json!(["Tartes exemple liste", ["Éclair exemple", "Tarte exemple"]]),
            json!(["Bases exemple liste", ["crème exemple", "Pâte exemple"]]),
            json!([null, ["Sirop exemple"]]),
        ]
    );
    assert_eq!(
        (
            &every["count"],
            &every["countShown"],
            &every["toCompleteShown"],
            &every["keptShown"]
        ),
        (&json!(5), &json!("5 recettes"), &json!("1"), &Value::Null)
    );
    let tile = |line: usize, place: usize| {
        let recipe = &every["lines"][line]["recipes"][place];
        json!([recipe["batchShown"], recipe["cost"]])
    };
    let none = |per: &str| json!({ "amountShown": "0,00\u{a0}€", "perShown": per, "missingShown": null, "atLeastShown": null });
    assert_eq!(
        [tile(0, 0), tile(0, 1), tile(1, 0), tile(1, 1), tile(2, 0)],
        [
            json!(["8 parts", none("/ pièce")]),
            json!([
                "12 pièces",
                { "amountShown": "0,00\u{a0}€", "perShown": "/ pièce", "missingShown": "1 ingrédient sans prix", "atLeastShown": "au moins" }
            ]),
            json!(["2 l", none("/ l")]),
            json!(["1,2 kg", none("/ kg")]),
            json!(["1 l", none("/ l")]),
        ]
    );
    assert_eq!(every["lines"][2]["recipes"][0]["id"], json!(syrup));
    assert_eq!(
        every["chips"],
        json!({
            "everyShown": "5",
            "toCompleteShown": "1",
            "categories": [
                { "category": every["lines"][0]["category"], "countShown": "2" },
                { "category": every["lines"][1]["category"], "countShown": "2" },
            ],
        })
    );

    let to_complete = on
        .shown_recipes(json!({ "search": "TARTE", "toComplete": true, "categoryId": tarts }))
        .await;
    assert_eq!(
        named_lines(&to_complete),
        [json!(["Tartes exemple liste", ["Tarte exemple"]])]
    );
    assert_eq!(to_complete["keptShown"], json!("1 recette"));
    let accents = on
        .shown_recipes(json!({ "search": "creme", "toComplete": false, "categoryId": null }))
        .await;
    assert_eq!(
        named_lines(&accents),
        [json!(["Bases exemple liste", ["crème exemple"]])]
    );
}
