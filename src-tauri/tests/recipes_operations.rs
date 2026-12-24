//! The operations of the recipes in memory (`list_recipes_inner`, `read_recipe_inner`,
//! `read_expanded_recipe_inner`, `read_recipe_uses_inner`, `create_recipe_inner`,
//! `change_recipe_inner`), each case of the route tests of the TypeScript (removed in CPT-07.27)
//! that is not about HTTP, on the ports the route tests kept in memory: the articles of Purchasing
//! are those `InMemoryIngredients` is told. A refusal is the typed error the command answers; what
//! the types of the bindings refuse is unreadable arguments, refused before any operation runs.
//! Every write is by the person at the station, the actor the ports are composed with. The
//! duplication of a sold recipe (`duplicate_recipe_inner`, CPT-13.6) runs on the port of the
//! sales in memory, which journals a sale of the copy per channel the tart is sold on.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod costs_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod recipes_support;

use comptoir_journal::testing::at_once;
use comptoir_journal::{ActorKind, ChangeAction};
use comptoir_kernel::{Amount, Quantity, Ratio, Unit};
use comptoir_lib::commands::{
    change_recipe_inner, change_recipe_on_its_page_inner, create_category_inner,
    create_recipe_inner, delete_recipe_inner, duplicate_recipe_inner, list_recipes_inner,
    list_shown_recipes_inner, read_expanded_recipe_inner, read_recipe_inner,
    read_recipe_on_its_page_inner, read_recipe_uses_inner,
};
use comptoir_lib::contract::{RecipeChange, RecipeCreation, RecipeFilter};
use comptoir_purchasing::testing::{a_purchase_price, a_supplier, an_article, an_offer};
use comptoir_recipes::testing::{InMemoryRecipeSales, a_category, a_component, a_recipe};
use comptoir_recipes::{CategoryColour, CategoryIcon, ChannelId, NamedChannel};
use costs_support::Kept;
use recipes_support::{
    FIRST_CREATED, FLOUR, InMemory, JAM, SECOND_CREATED, TART, THIRD_CREATED, TheseIds, UNKNOWN,
    Write, a_tart, arguments, id, id_of, invalid, json_of, of_flour, quantity, quantity_over,
    refused, refused_as, the_flour, the_tart_read, typed, unknown_recipe, unreadable, unweighed,
    with, without_steps,
};
use serde_json::{Value, json};
use uuid::Uuid;

/// The example flan, which yields 8 "parts".
fn a_flan() -> Value {
    with(a_tart(), json!({ "name": "Flan exemple" }))
}

/// The tart as it is created and read, without a component.
fn the_tart() -> Value {
    with(
        with(the_tart_read(), unweighed()),
        json!({ "id": id(TART), "categoryId": null, "components": [] }),
    )
}

async fn listed_ids(station: &InMemory) -> Vec<Value> {
    let listed = json_of(
        list_recipes_inner(&station.ports())
            .await
            .expect("the list"),
    );
    listed["recipes"]
        .as_array()
        .expect("the recipes")
        .iter()
        .map(|recipe| recipe["id"].clone())
        .collect()
}

#[test]
fn refuses_before_any_operation_a_creation_the_types_of_the_bindings_refuse() {
    let flan = a_flan();
    let without = |key: &str| {
        let mut body = flan.clone();
        body.as_object_mut().expect("an object").remove(key);
        body
    };
    let refused = [
        (
            "a property the route does not know",
            with(flan.clone(), json!({ "components": [] })),
        ),
        ("no name", without("name")),
        ("no yield", without("yield")),
        (
            "a yield written as a number",
            with(flan.clone(), json!({ "yield": 8 })),
        ),
        (
            "a yield in a unit that is not one",
            with(flan.clone(), json!({ "yield": typed("8", "dozen") })),
        ),
        (
            "the noun of a piece given as null, which only a change gives",
            with(
                flan.clone(),
                json!({ "yield": typed("1", "kilogram"), "yieldNoun": null }),
            ),
        ),
    ];

    for (what, body) in refused {
        assert!(unreadable::<RecipeCreation>(body), "{what}");
    }
}

#[tokio::test]
async fn refuses_a_creation_whose_text_or_yield_the_route_refused_with_the_field_that_is_wrong_and_keeps_nothing()
 {
    let station = InMemory::with_a_tart().await;
    let entries = station.entry_count();
    let flan = a_flan();
    let cases = [
        (
            "a name longer than the text read",
            with(flan.clone(), json!({ "name": "a".repeat(201) })),
            refused_as(
                "name",
                "too_long",
                "Too big: expected string to have <=200 characters.",
            ),
        ),
        (
            "a yield that is no number",
            with(flan.clone(), json!({ "yield": typed("abc", "piece") })),
            refused_as(
                "yield.value",
                "not_a_number",
                "\"abc\" is not a decimal number: expected one such as 9,40 or 1 250,5.",
            ),
        ),
        (
            "a yield whose point could separate thousands",
            with(flan.clone(), json!({ "yield": typed("1.234", "piece") })),
            refused_as(
                "yield.value",
                "ambiguous",
                "\"1.234\" could be a thousand or a decimal: write the decimals with a comma, such as 0,188, or the thousands with a space, such as 1 250.",
            ),
        ),
        (
            "a yield left blank",
            with(flan.clone(), json!({ "yield": typed("  ", "piece") })),
            refused_as(
                "yield.value",
                "empty",
                "\"\" is not a decimal number: expected one such as 9,40 or 1 250,5.",
            ),
        ),
        (
            "the noun of a piece among more spaces than the text read",
            with(
                flan.clone(),
                json!({ "yieldNoun": format!("parts{}", " ".repeat(116)) }),
            ),
            refused_as(
                "yieldNoun",
                "too_long",
                "Too big: expected string to have <=120 characters.",
            ),
        ),
    ];

    for (what, body, refusal) in cases {
        let created = station
            .call(create_recipe_inner(&station.ports(), arguments(body)))
            .await;

        assert_eq!(created, Err(refusal), "{what}");
    }
    assert_eq!(listed_ids(&station).await, [json!(id(TART))]);
    assert_eq!(station.entry_count(), entries);
}

#[tokio::test]
async fn cpt_07_1_ac1_answers_what_the_recipe_refuses_as_an_invalid_input_with_the_field_it_is_about_and_keeps_nothing()
 {
    let station = InMemory::with_a_tart().await;
    let entries = station.entry_count();
    let flan = a_flan();
    let cases = [
        (
            with(flan.clone(), json!({ "name": "  " })),
            "name",
            Some("empty"),
            "The name of a recipe is empty: expected 1 to 120 characters.",
        ),
        (
            with(flan.clone(), json!({ "yield": typed("0", "piece") })),
            "yield",
            Some("not_above_zero"),
            "The yield of a recipe is a quantity above zero, such as 8 pieces or 1,2 kg.",
        ),
        (
            with(flan.clone(), json!({ "yield": typed("-8", "piece") })),
            "yield",
            Some("not_above_zero"),
            "The yield of a recipe is a quantity above zero, such as 8 pieces or 1,2 kg.",
        ),
        (
            json!({ "name": "Flan exemple", "yield": typed("8", "piece") }),
            "yieldNoun",
            Some("empty"),
            "The noun of a piece of a yield is required for a yield in pieces: expected 1 to 40 characters, such as \"parts\".",
        ),
        (
            with(flan.clone(), json!({ "yield": typed("1", "kilogram") })),
            "yieldNoun",
            None,
            "The noun of a piece of a yield is given for a yield in pieces only: this yield is in kilogram.",
        ),
        (
            with(flan.clone(), json!({ "yieldNoun": "a".repeat(41) })),
            "yieldNoun",
            Some("too_long"),
            "The noun of a piece of a yield has more than 40 characters.",
        ),
    ];

    for (body, field, why, message) in cases {
        let created = station
            .call(create_recipe_inner(&station.ports(), arguments(body)))
            .await;

        let refusal = match why {
            Some(why) => refused_as(field, why, message),
            None => invalid(field, message),
        };
        assert_eq!(created, Err(refusal), "{field}: {message}");
    }
    assert_eq!(station.entry_count(), entries);
}

#[tokio::test]
async fn refuses_the_change_of_a_recipe_the_route_refused_with_the_field_that_is_wrong_and_changes_nothing()
 {
    let station = InMemory::with_a_tart().await;
    let entries = station.entry_count();
    let unreadable_changes = [
        json!({ "name": "Flan exemple", "components": [] }),
        json!({ "name": 8 }),
        json!({ "yield": typed("8", "dozen") }),
    ];
    let refused_changes = [
        (
            json!({ "yield": typed("10", "piece") }),
            "yieldNoun",
            "empty",
            "The noun of a piece of a yield is required for a yield in pieces: expected 1 to 40 characters, such as \"parts\".",
        ),
        (
            json!({ "yield": typed("0", "piece"), "yieldNoun": "parts" }),
            "yield",
            "not_above_zero",
            "The yield of a recipe is a quantity above zero, such as 8 pieces or 1,2 kg.",
        ),
    ];

    for body in unreadable_changes {
        assert!(unreadable::<RecipeChange>(body.clone()), "{body}");
    }
    for (body, field, why, message) in refused_changes {
        let changed = station
            .call(change_recipe_inner(
                &station.ports(),
                id_of(&id(TART)),
                arguments(body),
            ))
            .await;

        assert_eq!(changed, Err(refused_as(field, why, message)), "{field}");
    }
    assert_eq!(
        station.read(&id(TART)).await,
        with(the_tart(), without_steps())
    );
    assert_eq!(station.entry_count(), entries);
}

#[tokio::test]
async fn refuses_the_change_of_a_recipe_with_the_noun_of_a_piece_without_the_yield_it_goes_with_saying_that_a_yield_is_given_whole_and_changes_nothing()
 {
    let station = InMemory::with_a_tart().await;
    let entries = station.entry_count();
    let changes = [
        json!({ "yieldNoun": "tranches" }),
        json!({ "yieldNoun": null }),
        json!({ "name": "Flan exemple", "yieldNoun": "tranches" }),
    ];

    for change in changes {
        let changed = station
            .call(change_recipe_inner(
                &station.ports(),
                id_of(&id(TART)),
                arguments(change.clone()),
            ))
            .await;

        assert_eq!(
            changed,
            Err(invalid(
                "yieldNoun",
                "The noun of a piece of a yield is given with the yield: a yield is given whole, in `yield` and `yieldNoun`."
            )),
            "{change}"
        );
    }
    assert_eq!(
        station.read(&id(TART)).await,
        with(the_tart(), without_steps())
    );
    assert_eq!(station.entry_count(), entries);
}

#[tokio::test]
async fn cpt_07_1_ac1_and_cpt_07_21_ac4_creates_a_recipe_answers_it_without_a_component_lists_it_reads_it_and_journals_it_by_the_person_at_the_station()
 {
    let station = InMemory::with_a_tart().await;
    let twelve = quantity("12", "piece");

    let created = station
        .call(create_recipe_inner(
            &station.ports(),
            arguments(json!({
                "name": "  Flan   exemple ",
                "yield": typed("12", "piece"),
                "yieldNoun": "entremets",
            })),
        ))
        .await;
    let listed = station.call(list_recipes_inner(&station.ports())).await;
    let read = station
        .call(read_recipe_inner(
            &station.ports(),
            id_of(&id(FIRST_CREATED)),
        ))
        .await;

    let flan = json!({
        "id": id(FIRST_CREATED),
        "name": "Flan exemple",
        "yield": twelve,
        "yieldNoun": "entremets",
        "categoryId": null,
        "icon": "flan",
    });
    let answered = with(
        with(with(flan.clone(), unweighed()), json!({ "components": [] })),
        without_steps(),
    );
    assert_eq!(created, Ok(answered.clone()));
    assert_eq!(read, Ok(answered));
    assert_eq!(
        listed,
        Ok(json!({ "recipes": [
            flan,
            with(the_tart_read(), json!({ "id": id(TART), "categoryId": null })),
        ] }))
    );
    assert_eq!(
        station.writes().last(),
        Some(&Write {
            actor: ActorKind::Person,
            object_kind: "recipe".to_string(),
            object_id: id(FIRST_CREATED),
            action: ChangeAction::Created,
            fields: vec![
                json!({ "name": "name", "after": "Flan exemple" }),
                json!({ "name": "yield", "after": twelve }),
                json!({ "name": "yieldNoun", "after": "entremets" }),
                json!({ "name": "categoryId", "after": null }),
                json!({ "name": "icon", "after": "flan" }),
            ],
        })
    );
}

#[tokio::test]
async fn cpt_07_1_ac1_refuses_the_same_name_in_another_letter_case_with_the_recipe_that_has_it_in_a_creation_and_in_a_change_and_keeps_nothing()
 {
    let station = InMemory::with_a_tart().await;
    station.recipe(a_flan()).await;
    let entries = station.entry_count();

    let creation = station
        .call(create_recipe_inner(
            &station.ports(),
            arguments(with(a_tart(), json!({ "name": "TARTE exemple" }))),
        ))
        .await;
    let change = station
        .call(change_recipe_inner(
            &station.ports(),
            id_of(&id(FIRST_CREATED)),
            arguments(json!({ "name": "tarte EXEMPLE" })),
        ))
        .await;

    let refusal = json!({
        "kind": "recipe_name_already_used",
        "message": "The name is already used by the recipe \"Tarte exemple\".",
        "data": { "recipe": { "id": id(TART), "name": "Tarte exemple" } },
    });
    assert_eq!([creation, change], [Err(refusal.clone()), Err(refusal)]);
    assert_eq!(station.entry_count(), entries);
}

#[tokio::test]
async fn renames_a_recipe_and_sets_its_yield_answers_it_with_its_components_and_their_ingredients_and_changes_nothing_with_nothing_given_or_with_the_values_it_has()
 {
    let station = InMemory::with_a_tart().await;
    station
        .component(
            &id(TART),
            with(of_flour(), json!({ "note": "pour les moules" })),
        )
        .await;
    let kilogram = quantity("1", "kilogram");
    let change = async |body: Value| {
        station
            .call(change_recipe_inner(
                &station.ports(),
                id_of(&id(TART)),
                arguments(body),
            ))
            .await
    };

    let renamed = change(json!({ "name": "Tarte aux pommes exemple" })).await;
    let weighed = change(json!({ "yield": typed("1", "kilogram"), "yieldNoun": null })).await;
    let in_slices = change(json!({ "yield": typed("10", "piece"), "yieldNoun": "tranches" })).await;
    let entries = station.entry_count();
    let unchanged = [
        change(json!({})).await,
        change(json!({ "name": "Tarte aux pommes exemple" })).await,
        change(json!({ "yield": typed("10", "piece"), "yieldNoun": "tranches" })).await,
    ];

    let tart = with(
        json!({
            "id": id(TART),
            "name": "Tarte aux pommes exemple",
            "categoryId": null,
            "icon": "tarte",
            "pieceWeightAfterBaking": null,
            "withoutNutritionValues": false,
            "components": [{
                "id": id(FIRST_CREATED),
                "kind": "ingredient",
                "ingredient": the_flour(),
                "loss": null,
                "offerId": null,
                "variantId": null,
                "onDemand": false,
                "quantity": quantity("250", "gram"),
                "note": "pour les moules",
            }],
        }),
        without_steps(),
    );
    let in_slices_read = with(
        tart.clone(),
        json!({ "yield": quantity("10", "piece"), "yieldNoun": "tranches" }),
    );
    assert_eq!(
        renamed,
        Ok(with(
            tart.clone(),
            json!({ "yield": quantity("8", "piece"), "yieldNoun": "parts" })
        ))
    );
    assert_eq!(
        weighed,
        Ok(with(tart, json!({ "yield": kilogram, "yieldNoun": null })))
    );
    assert_eq!(in_slices, Ok(in_slices_read.clone()));
    assert_eq!(unchanged, [0, 1, 2].map(|_| Ok(in_slices_read.clone())));
    assert_eq!(station.entry_count(), entries);
    let changes: Vec<Write> = station.writes().into_iter().rev().take(3).rev().collect();
    let changed = |fields: Vec<Value>| Write {
        actor: ActorKind::Person,
        object_kind: "recipe".to_string(),
        object_id: id(TART),
        action: ChangeAction::Changed,
        fields,
    };
    assert_eq!(
        changes,
        [
            changed(vec![json!({
                "name": "name",
                "before": "Tarte exemple",
                "after": "Tarte aux pommes exemple",
            })]),
            changed(vec![
                json!({ "name": "yield", "before": quantity("8", "piece"), "after": kilogram }),
                json!({ "name": "yieldNoun", "before": "parts", "after": null }),
            ]),
            changed(vec![
                json!({ "name": "yield", "before": kilogram, "after": quantity("10", "piece") }),
                json!({ "name": "yieldNoun", "before": null, "after": "tranches" }),
            ]),
        ]
    );
}

#[tokio::test]
async fn answers_the_code_of_an_unknown_recipe_to_a_read_a_change_an_expanded_read_and_the_uses_of_an_identifier_no_recipe_has()
 {
    let station = InMemory::with_a_tart().await;
    let unknown = id_of(&id(UNKNOWN));

    let answers = [
        station
            .call(read_recipe_inner(&station.ports(), unknown))
            .await,
        station
            .call(change_recipe_inner(
                &station.ports(),
                unknown,
                arguments(json!({ "name": "Sablé exemple" })),
            ))
            .await,
        station
            .call(read_expanded_recipe_inner(&station.ports(), unknown))
            .await,
        station
            .call(read_recipe_uses_inner(
                &station.ports(),
                id_of(&id(UNKNOWN).to_uppercase()),
            ))
            .await,
    ];

    assert_eq!(answers, [0, 1, 2, 3].map(|_| Err(unknown_recipe(UNKNOWN))));
}

#[test]
fn refuses_before_any_operation_the_identifier_of_a_recipe_that_is_none() {
    assert!(unreadable::<uuid::Uuid>(json!("tarte")));
}

/// The example pastry, which yields 1,2 kg: the identifier 5 once created after the tart.
fn a_pastry() -> Value {
    json!({ "name": "Pâte sucrée exemple", "yield": typed("1,2", "kilogram") })
}

fn of_pastry() -> Value {
    json!({ "recipeId": id(FIRST_CREATED), "quantity": typed("300", "gram") })
}

#[tokio::test]
async fn refuses_a_yield_of_another_dimension_for_a_recipe_other_recipes_hold_naming_them_keeps_and_journals_nothing_and_sets_a_yield_of_the_same_dimension()
 {
    let station = InMemory::with_a_tart().await;
    let pastry = station.recipe(a_pastry()).await;
    let flan = station.recipe(a_flan()).await;
    station.component(&id(TART), of_pastry()).await;
    station.component(&id(TART), of_pastry()).await;
    station.component(&flan, of_pastry()).await;
    let entries = station.entry_count();

    let refused_change = station
        .call(change_recipe_inner(
            &station.ports(),
            id_of(&pastry),
            arguments(json!({ "yield": typed("4", "piece"), "yieldNoun": "abaisses" })),
        ))
        .await;
    let in_grams = station
        .call(change_recipe_inner(
            &station.ports(),
            id_of(&pastry),
            arguments(json!({ "yield": typed("900", "gram") })),
        ))
        .await;

    assert_eq!(
        refused_change,
        Err(json!({
            "kind": "recipe_used_as_a_component",
            "message": "The yield of the recipe \"Pâte sucrée exemple\", a mass, cannot become a number of pieces: it is used by the recipe \"Flan exemple\", the recipe \"Tarte exemple\".",
            "data": {
                "uses": [
                    { "kind": "recipe", "name": "Flan exemple" },
                    { "kind": "recipe", "name": "Tarte exemple" },
                ],
                "usesShown": "\u{AB}\u{202F}Flan exemple\u{202F}\u{BB} et \u{AB}\u{202F}Tarte exemple\u{202F}\u{BB}",
            },
        }))
    );
    assert_eq!(
        in_grams.map(|recipe| recipe["yield"].clone()),
        Ok(quantity("900", "gram"))
    );
    assert_eq!(station.entry_count(), entries + 1);
}

#[tokio::test]
async fn refuses_to_put_a_recipe_in_a_category_no_one_has_with_the_code_of_an_unknown_category() {
    let station = InMemory::with_a_tart().await;

    let changed = station
        .call(change_recipe_inner(
            &station.ports(),
            id_of(&id(TART)),
            arguments(json!({ "categoryId": id(UNKNOWN) })),
        ))
        .await;

    assert_eq!(
        changed,
        Err(refused(
            "unknown_category",
            &format!("No category has the identifier {}.", id(UNKNOWN))
        ))
    );
}

#[tokio::test]
async fn cpt_07_2_ac3_reads_the_first_of_five_recipes_nested_one_in_the_next_expanded_with_the_ingredients_of_the_fifth_each_recipe_once_from_the_first_down()
 {
    let station = InMemory::with_a_tart().await;
    let names = [
        "Tarte exemple",
        "Fond exemple",
        "Crème exemple",
        "Sirop exemple",
        "Base exemple",
    ];
    let a_kilogram = quantity("1", "kilogram");
    let mut ids = vec![id(TART)];
    for name in &names[1..] {
        ids.push(
            station
                .recipe(json!({ "name": name, "yield": typed("1", "kilogram") }))
                .await,
        );
    }
    let mut lines: Vec<[String; 2]> = Vec::new();
    for (index, holder) in ids.iter().enumerate() {
        let flour_line = station.component(holder, of_flour()).await;
        let second = match ids.get(index + 1) {
            None => {
                json!({ "articleId": id(JAM), "quantity": typed("2", "piece"), "note": "à part" })
            }
            Some(nested) => json!({
                "recipeId": nested,
                "quantity": typed(&format!("{}00", index + 1), "gram"),
            }),
        };
        lines.push([flour_line, station.component(holder, second).await]);
    }

    let read = station
        .call(read_expanded_recipe_inner(
            &station.ports(),
            id_of(&id(TART)),
        ))
        .await;

    let once = |depth: usize| {
        let second = if depth == 4 {
            json!({
                "id": lines[depth][1],
                "kind": "ingredient",
                "ingredient": { "id": id(JAM), "name": "Confiture exemple", "unit": "kilogram", "icon": "the" },
                "loss": null,
                "offerId": null,
                "variantId": null,
                "onDemand": false,
                "quantity": quantity("2", "piece"),
                "note": "à part",
            })
        } else {
            json!({
                "id": lines[depth][1],
                "kind": "recipe",
                "recipe": { "id": ids[depth + 1] },
                "quantity": quantity(&format!("{}00", depth + 1), "gram"),
                "note": null,
                "onDemand": false,
            })
        };
        json!({
            "id": ids[depth],
            "name": names[depth],
            "yield": if depth == 0 { quantity("8", "piece") } else { a_kilogram.clone() },
            "yieldNoun": if depth == 0 { json!("parts") } else { Value::Null },
            "components": [
                {
                    "id": lines[depth][0],
                    "kind": "ingredient",
                    "ingredient": the_flour(),
                    "loss": null,
                    "offerId": null,
                    "variantId": null,
                    "onDemand": false,
                    "quantity": quantity("250", "gram"),
                    "note": null,
                },
                second,
            ],
        })
    };
    assert_eq!(
        read,
        Ok(json!({ "recipe": id(TART), "recipes": (0..5).map(once).collect::<Vec<_>>() }))
    );
    let mut every_line: Vec<&String> = lines.iter().flatten().collect();
    every_line.sort();
    every_line.dedup();
    assert_eq!(every_line.len(), 10);
}

#[tokio::test]
async fn reads_expanded_each_of_21_recipes_once_each_holding_the_next_twice_whatever_the_number_of_paths_down_to_the_last()
 {
    let station = InMemory::with_a_tart().await;
    let mut ids = vec![id(TART)];
    for depth in 1..=20 {
        ids.push(
            station
                .recipe(json!({
                    "name": format!("Recette exemple de niveau {depth}"),
                    "yield": typed("1", "kilogram"),
                }))
                .await,
        );
    }
    for (index, holder) in ids.iter().enumerate() {
        let line = match ids.get(index + 1) {
            None => of_flour(),
            Some(nested) => json!({ "recipeId": nested, "quantity": typed("1", "gram") }),
        };
        station.component(holder, line.clone()).await;
        station.component(holder, line).await;
    }

    let read = station
        .call(read_expanded_recipe_inner(
            &station.ports(),
            id_of(&id(TART)),
        ))
        .await
        .expect("the expanded read");

    assert_eq!(read["recipe"], json!(id(TART)));
    let recipes = read["recipes"].as_array().expect("the recipes");
    let shape: Vec<(Value, Vec<Value>)> = recipes
        .iter()
        .map(|recipe| {
            let kinds = recipe["components"]
                .as_array()
                .expect("the components")
                .iter()
                .map(|line| {
                    if line["kind"] == json!("recipe") {
                        line["recipe"].clone()
                    } else {
                        line["ingredient"].clone()
                    }
                })
                .collect();
            (recipe["id"].clone(), kinds)
        })
        .collect();
    let expected: Vec<(Value, Vec<Value>)> = ids
        .iter()
        .enumerate()
        .map(|(index, recipe)| {
            let line = match ids.get(index + 1) {
                None => the_flour(),
                Some(nested) => json!({ "id": nested }),
            };
            (json!(recipe), vec![line.clone(), line])
        })
        .collect();
    assert_eq!(shape, expected);
}

/// The identifiers hold a letter, so that one compared in another case would not be found.
const PASTRY_ID: &str = "00000000-0000-4000-8000-0000000000e1";
const TART_ID: &str = "00000000-0000-4000-8000-0000000000e2";
const ECLAIR_ID: &str = "00000000-0000-4000-8000-0000000000e3";
const CREAM_ID: &str = "00000000-0000-4000-8000-0000000000e4";
const SYRUP_ID: &str = "00000000-0000-4000-8000-0000000000e5";

/// The example pastry, held by the tart twice, by the éclair and by the cream, kept in an order
/// that is neither the one answered nor its reverse; the syrup holds the pastry through the cream
/// alone.
async fn a_pastry_used_thrice() -> InMemory {
    let components = ["a", "b", "c", "d", "e"]
        .map(|letter| format!("00000000-0000-4000-8000-00000000007{letter}"));
    let mut ids = vec![PASTRY_ID, TART_ID, ECLAIR_ID, CREAM_ID, SYRUP_ID];
    ids.extend(components.iter().map(String::as_str));
    let station = InMemory::with_ids(Box::new(TheseIds::of(&ids)));
    station
        .recipe(json!({ "name": "Pâte sucrée exemple", "yield": typed("1", "kilogram") }))
        .await;
    station.recipe(a_tart()).await;
    for name in ["éclair exemple", "Crème exemple", "Sirop exemple"] {
        station
            .recipe(json!({ "name": name, "yield": typed("1", "kilogram") }))
            .await;
    }
    for (holder, nested) in [
        (TART_ID, PASTRY_ID),
        (TART_ID, PASTRY_ID),
        (ECLAIR_ID, PASTRY_ID),
        (CREAM_ID, PASTRY_ID),
        (SYRUP_ID, CREAM_ID),
    ] {
        station
            .component(
                holder,
                json!({ "recipeId": nested, "quantity": typed("100", "gram") }),
            )
            .await;
    }
    station
}

#[tokio::test]
async fn cpt_07_2_ac4_names_the_three_recipes_that_hold_a_recipe_each_once_in_the_order_of_their_names_and_not_one_that_holds_it_through_another_read_from_an_identifier_in_upper_case()
 {
    let station = a_pastry_used_thrice().await;
    let uses = async |recipe: &str| {
        station
            .call(read_recipe_uses_inner(&station.ports(), id_of(recipe)))
            .await
    };
    let as_a_recipe = |name: &str| json!({ "kind": "recipe", "name": name });

    assert_eq!(
        uses(&PASTRY_ID.to_uppercase()).await,
        Ok(json!({
            "uses": [
                as_a_recipe("Crème exemple"),
                as_a_recipe("Tarte exemple"),
                as_a_recipe("éclair exemple"),
            ],
            "usesShown": "\u{AB}\u{202F}Crème exemple\u{202F}\u{BB}, \u{AB}\u{202F}Tarte exemple\u{202F}\u{BB} et \u{AB}\u{202F}éclair exemple\u{202F}\u{BB}",
        }))
    );
    assert_eq!(
        uses(CREAM_ID).await,
        Ok(
            json!({ "uses": [as_a_recipe("Sirop exemple")], "usesShown": "\u{AB}\u{202F}Sirop exemple\u{202F}\u{BB}" })
        )
    );
    assert_eq!(
        uses(SYRUP_ID).await,
        Ok(json!({ "uses": [], "usesShown": "" }))
    );
}

#[tokio::test]
async fn reads_a_recipe_with_its_ingredients_from_purchasing_and_its_nested_recipes_without_their_components()
 {
    let station = InMemory::with_a_tart().await;
    let pastry = station.recipe(a_pastry()).await;
    let flour_line = station.component(&id(TART), of_flour()).await;
    let pastry_line = station.component(&id(TART), of_pastry()).await;
    station.component(&pastry, of_flour()).await;

    let read = station
        .call(read_recipe_inner(&station.ports(), id_of(&id(TART))))
        .await;

    assert_eq!(
        read,
        Ok(with(
            with(
                with(the_tart_read(), unweighed()),
                json!({
                    "id": id(TART),
                    "categoryId": null,
                    "components": [
                        {
                            "id": flour_line,
                            "kind": "ingredient",
                            "ingredient": { "id": id(FLOUR), "name": "Farine exemple T55", "unit": "gram", "icon": "wheat" },
                            "loss": null,
                            "offerId": null,
                            "variantId": null,
                            "onDemand": false,
                            "quantity": quantity("250", "gram"),
                            "note": null,
                        },
                        {
                            "id": pastry_line,
                            "kind": "recipe",
                            "recipe": {
                                "id": pastry,
                                "name": "Pâte sucrée exemple",
                                "yield": quantity_over("6", "5", "kilogram"),
                                "yieldNoun": null,
                                "icon": "pot-pate",
                            },
                            "quantity": quantity("300", "gram"),
                            "note": null,
                            "onDemand": false,
                        },
                    ],
                }),
            ),
            without_steps(),
        ))
    );
    assert_eq!(pastry, id(FIRST_CREATED));
    assert_eq!(flour_line, id(SECOND_CREATED));
}

// The list of the recipes as the screen shows it (CPT-23.7), on Purchasing and Recipes in memory,
// read on an example day at the venue.

const LIST_DAY: &str = "2026-11-30";

fn an_example_id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

/// Two categories of the example and one that holds no recipe, in their order: the bases, the
/// tarts, the viennoiseries.
fn with_the_categories(kept: Kept) -> Kept {
    let category = |number: u128, name: &str, position: i64| {
        a_category()
            .with_id(an_example_id(0x5c0 + number).into())
            .named(name)
            .coloured(CategoryColour::Lavender)
            .showing(CategoryIcon::LAYERS)
            .at(position)
            .build()
    };
    kept.holding_category(&category(1, "Bases exemple", 1))
        .holding_category(&category(2, "Tartes exemple", 2))
        .holding_category(&category(3, "Viennoiseries exemple", 3))
}

/// A recipe of the example, by its number, its name and its category, if any, with its yield and
/// its components.
fn a_listed_recipe(
    number: u128,
    name: &str,
    category: Option<u128>,
) -> comptoir_recipes::testing::RecipeBuilder {
    let recipe = a_recipe()
        .with_id(an_example_id(0x700 + number).into())
        .named(name);
    match category {
        Some(category) => recipe.in_category(an_example_id(0x5c0 + category).into()),
        None => recipe,
    }
}

/// The flour of the example, an offer of 1 kg at 2 € from 2026-11-02, and the lime, without an
/// offer, and the eggs, in pieces, offered by the kilogram without the weight of a piece.
fn with_the_articles(kept: Kept) -> Kept {
    let supplier = an_example_id(0x5);
    let offered = |kept: Kept, article: u128, pack: Quantity| {
        let offer = an_example_id(0x3_0000 + article);
        kept.holding_offer(
            an_offer()
                .with_id(offer.into())
                .of_article(an_example_id(0x1_0000 + article).into())
                .from_supplier(supplier.into())
                .packed_by(pack)
                .preferred()
                .build(),
        )
        .holding_purchase_price(
            a_purchase_price()
                .with_id(an_example_id(0x4_0000 + article).into())
                .of_offer(offer.into())
                .dated("2026-11-02")
                .of(Amount::of_cents(200))
                .build(),
        )
    };
    let article = |number: u128, name: &str, unit: Unit| {
        an_article()
            .with_id(an_example_id(0x1_0000 + number).into())
            .named(name)
            .dosed_in(unit)
            .build()
    };
    let kept = kept
        .holding_supplier(
            a_supplier()
                .with_id(supplier.into())
                .named("Grossiste exemple")
                .build(),
        )
        .holding_article(article(FLOUR_ARTICLE, "Farine exemple", Unit::Gram))
        .holding_article(article(LIME_ARTICLE, "Citron vert exemple", Unit::Gram))
        .holding_article(article(EGG_ARTICLE, "Oeuf exemple", Unit::Piece));
    let kept = offered(kept, FLOUR_ARTICLE, Quantity::of(1, Unit::Kilogram));
    offered(kept, EGG_ARTICLE, Quantity::of(1, Unit::Kilogram))
}

const FLOUR_ARTICLE: u128 = 1;
const LIME_ARTICLE: u128 = 2;
const EGG_ARTICLE: u128 = 3;

/// A component of the recipe numbered, of an article, by a quantity.
fn of_article(
    recipe: u128,
    position: i64,
    article: u128,
    quantity: Quantity,
) -> comptoir_recipes::testing::ComponentBuilder {
    a_component()
        .with_id(
            an_example_id(0x6_0000 + recipe * 0x10 + u128::try_from(position).expect("a position"))
                .into(),
        )
        .of(an_example_id(0x1_0000 + article).into())
        .measuring(quantity)
        .at(position)
}

/// The list of the recipes the filter keeps, as the command answers it, as JSON.
fn shown_with(kept: Kept, filter: serde_json::Value) -> serde_json::Value {
    let station = kept.on(LIST_DAY);
    let filter: RecipeFilter = arguments(filter);
    json_of(at_once(list_shown_recipes_inner(&station.ports(), filter)).expect("the list"))
}

fn no_filter() -> serde_json::Value {
    json!({ "search": "", "toComplete": false, "categoryId": null })
}

/// The names of each line, after the name of its category, `null` for the recipes in none.
fn names_by_line(shown: &serde_json::Value) -> Vec<(Value, Vec<Value>)> {
    shown["lines"]
        .as_array()
        .expect("the lines")
        .iter()
        .map(|line| {
            let names = line["recipes"]
                .as_array()
                .expect("the recipes")
                .iter()
                .map(|recipe| recipe["name"].clone())
                .collect();
            (line["category"]["name"].clone(), names)
        })
        .collect()
}

#[test]
fn cpt_23_7_ac1_answers_the_categories_in_their_order_then_the_recipes_in_none_each_line_in_the_order_of_french()
 {
    // Named so that the order of French and the order of Recipes differ: `Éclair` and `Écorces`,
    // which Recipes puts after `z`.
    let kept = with_the_categories(Kept::default())
        .holding_recipe(&a_listed_recipe(1, "Tarte exemple", Some(2)).build())
        .holding_recipe(&a_listed_recipe(2, "Éclair exemple", Some(2)).build())
        .holding_recipe(&a_listed_recipe(3, "flan exemple", Some(2)).build())
        .holding_recipe(&a_listed_recipe(4, "Pâte exemple", Some(1)).build())
        .holding_recipe(&a_listed_recipe(5, "crème exemple", Some(1)).build())
        .holding_recipe(&a_listed_recipe(6, "Sirop exemple", None).build())
        .holding_recipe(&a_listed_recipe(7, "Écorces exemple", None).build());

    let shown = shown_with(kept, no_filter());

    assert_eq!(
        names_by_line(&shown),
        [
            (
                json!("Bases exemple"),
                vec![json!("crème exemple"), json!("Pâte exemple")]
            ),
            (
                json!("Tartes exemple"),
                vec![
                    json!("Éclair exemple"),
                    json!("flan exemple"),
                    json!("Tarte exemple")
                ]
            ),
            (
                Value::Null,
                vec![json!("Écorces exemple"), json!("Sirop exemple")]
            ),
        ]
    );
    let counts: Vec<&Value> = shown["lines"]
        .as_array()
        .expect("the lines")
        .iter()
        .map(|line| &line["countShown"])
        .collect();
    assert_eq!(
        counts,
        [
            &json!("2 recettes"),
            &json!("3 recettes"),
            &json!("2 recettes")
        ]
    );
    assert_eq!(
        shown["lines"][0]["category"],
        json!({
            "id": an_example_id(0x5c1).to_string(),
            "name": "Bases exemple",
            "colour": "lavender",
            "icon": "layers",
        })
    );
    assert_eq!(
        (
            &shown["count"],
            &shown["countShown"],
            &shown["toCompleteShown"],
            &shown["keptShown"]
        ),
        (&json!(7), &json!("7 recettes"), &Value::Null, &Value::Null)
    );
    // The chips: every recipe, those to complete, then each category that holds a recipe.
    let chips = &shown["chips"];
    assert_eq!(
        (&chips["everyShown"], &chips["toCompleteShown"]),
        (&json!("7"), &json!("0"))
    );
    let categories: Vec<(&Value, &Value)> = chips["categories"]
        .as_array()
        .expect("the chips of the categories")
        .iter()
        .map(|chip| (&chip["category"]["name"], &chip["countShown"]))
        .collect();
    assert_eq!(
        categories,
        [
            (&json!("Bases exemple"), &json!("2")),
            (&json!("Tartes exemple"), &json!("3"))
        ]
    );
}

#[test]
fn cpt_23_7_ac1_answers_no_line_and_no_chip_when_there_is_no_recipe() {
    let shown = shown_with(with_the_categories(Kept::default()), no_filter());

    assert_eq!(
        shown,
        json!({
            "lines": [],
            "count": 0,
            "countShown": "0 recette",
            "toCompleteShown": null,
            "keptShown": null,
            "chips": { "everyShown": "0", "toCompleteShown": "0", "categories": [] },
        })
    );
}

/// The recipes of the search: two creams, one whose cost misses the price of the lime; a pastry
/// whose cost misses it too; and two recipes of eggs, one written with the ligature.
fn kept_for_a_search() -> Kept {
    let lime = |recipe| of_article(recipe, 1, LIME_ARTICLE, Quantity::of(100, Unit::Gram));
    let flour = |recipe| of_article(recipe, 1, FLOUR_ARTICLE, Quantity::of(100, Unit::Gram));
    with_the_articles(with_the_categories(Kept::default()))
        .holding_recipe(
            &a_listed_recipe(1, "Crème citron exemple", Some(1))
                .with([lime(1)])
                .build(),
        )
        .holding_recipe(
            &a_listed_recipe(2, "Crème pâtissière exemple", Some(1))
                .with([flour(2)])
                .build(),
        )
        .holding_recipe(
            &a_listed_recipe(3, "Pâte citronnée exemple", Some(2))
                .with([lime(3)])
                .build(),
        )
        .holding_recipe(&a_listed_recipe(4, "Œufs en neige exemple", None).build())
        .holding_recipe(&a_listed_recipe(5, "Oeufs brouillés exemple", None).build())
}

#[test]
fn cpt_23_7_ac2_keeps_the_recipes_whose_name_holds_the_search_whatever_its_accents_its_ligatures_and_its_case_those_to_complete_and_those_of_a_category()
 {
    let bases = an_example_id(0x5c1).to_string();
    let cases = [
        (
            "a search in capitals without its accents",
            json!({ "search": "CREME", "toComplete": false, "categoryId": null }),
            vec![(
                json!("Bases exemple"),
                vec![
                    json!("Crème citron exemple"),
                    json!("Crème pâtissière exemple"),
                ],
            )],
            json!("2 recettes"),
        ),
        (
            "the recipes to complete",
            json!({ "search": "", "toComplete": true, "categoryId": null }),
            vec![
                (json!("Bases exemple"), vec![json!("Crème citron exemple")]),
                (
                    json!("Tartes exemple"),
                    vec![json!("Pâte citronnée exemple")],
                ),
            ],
            json!("2 recettes"),
        ),
        (
            "a search among the recipes to complete",
            json!({ "search": "crème", "toComplete": true, "categoryId": null }),
            vec![(json!("Bases exemple"), vec![json!("Crème citron exemple")])],
            json!("1 recette"),
        ),
        (
            "a category",
            json!({ "search": "", "toComplete": false, "categoryId": bases }),
            vec![(
                json!("Bases exemple"),
                vec![
                    json!("Crème citron exemple"),
                    json!("Crème pâtissière exemple"),
                ],
            )],
            json!("2 recettes"),
        ),
        (
            "a search in a category, its identifier in capitals",
            json!({ "search": "citron", "toComplete": false, "categoryId": bases.to_uppercase() }),
            vec![(json!("Bases exemple"), vec![json!("Crème citron exemple")])],
            json!("1 recette"),
        ),
        (
            "a ligature among spaces",
            json!({ "search": "  œufs ", "toComplete": false, "categoryId": null }),
            vec![(
                Value::Null,
                vec![
                    json!("Oeufs brouillés exemple"),
                    json!("Œufs en neige exemple"),
                ],
            )],
            json!("2 recettes"),
        ),
        (
            "the letters of a ligature",
            json!({ "search": "OEUFS EN", "toComplete": false, "categoryId": null }),
            vec![(Value::Null, vec![json!("Œufs en neige exemple")])],
            json!("1 recette"),
        ),
        (
            "a search no name holds",
            json!({ "search": "tarte", "toComplete": false, "categoryId": null }),
            vec![],
            json!("0 recette"),
        ),
        (
            "a category no recipe is in",
            json!({ "search": "", "toComplete": false, "categoryId": an_example_id(0x5c3) }),
            vec![],
            json!("0 recette"),
        ),
    ];

    for (what, filter, lines, kept) in cases {
        let shown = shown_with(kept_for_a_search(), filter);

        assert_eq!(names_by_line(&shown), lines, "{what}");
        assert_eq!(shown["keptShown"], kept, "{what}");
        // The counts and the chips stay those of every recipe.
        assert_eq!(
            (
                &shown["countShown"],
                &shown["toCompleteShown"],
                &shown["chips"]["everyShown"],
                &shown["chips"]["toCompleteShown"],
                shown["chips"]["categories"].as_array().map(Vec::len),
            ),
            (
                &json!("5 recettes"),
                &json!("2"),
                &json!("5"),
                &json!("2"),
                Some(2)
            ),
            "{what}"
        );
    }
}

#[test]
fn cpt_23_7_ac2_keeps_every_recipe_for_a_search_of_spaces_alone_and_says_it_keeps_every_one() {
    let shown = shown_with(
        kept_for_a_search(),
        json!({ "search": "   ", "toComplete": false, "categoryId": null }),
    );

    assert_eq!(
        shown["lines"]
            .as_array()
            .expect("the lines")
            .iter()
            .map(|line| line["recipes"].as_array().map_or(0, Vec::len))
            .sum::<usize>(),
        5
    );
    assert_eq!(shown["keptShown"], Value::Null);
}

#[test]
fn cpt_23_7_refuses_a_filter_without_one_of_its_fields_or_with_a_property_it_does_not_know() {
    let refused = [
        json!({ "toComplete": false, "categoryId": null }),
        json!({ "search": "", "categoryId": null }),
        json!({ "search": "", "toComplete": false }),
        json!({ "search": "", "toComplete": false, "categoryId": null, "chip": "all" }),
        json!({ "search": "", "toComplete": false, "categoryId": "a category" }),
    ];

    for filter in refused {
        assert!(unreadable::<RecipeFilter>(filter.clone()), "{filter}");
    }
}

#[test]
fn cpt_23_7_ac3_answers_each_batch_and_each_cost_per_unit_written_as_the_tile_shows_them_and_what_an_incomplete_cost_misses()
 {
    let flour = |recipe, quantity| of_article(recipe, 1, FLOUR_ARTICLE, quantity);
    let kept = with_the_articles(Kept::default())
        // 600 g of flour at 2 € the kilogram: 1,20 € for the batch.
        .holding_recipe(
            &a_listed_recipe(1, "A tartelettes exemple", None)
                .yielding(Quantity::of(12, Unit::Piece), Some("pièces"))
                .with([flour(1, Quantity::of(600, Unit::Gram))])
                .build(),
        )
        .holding_recipe(
            &a_listed_recipe(2, "B flan exemple", None)
                .yielding(Quantity::of(8, Unit::Piece), Some("parts"))
                .with([flour(2, Quantity::of(600, Unit::Gram))])
                .build(),
        )
        .holding_recipe(
            &a_listed_recipe(3, "C pâte exemple", None)
                .yielding(Quantity::of(Ratio::of(6, 5), Unit::Kilogram), None)
                .with([flour(3, Quantity::of(600, Unit::Gram))])
                .build(),
        )
        .holding_recipe(
            &a_listed_recipe(4, "D sirop exemple", None)
                .yielding(Quantity::of(2, Unit::Litre), None)
                .with([flour(4, Quantity::of(1, Unit::Gram))])
                .build(),
        )
        // The lime has no offer, the eggs no weight of a piece for their pack of 1 kg.
        .holding_recipe(
            &a_listed_recipe(5, "E citron exemple", None)
                .yielding(Quantity::of(1, Unit::Piece), Some("entremets"))
                .with([
                    flour(5, Quantity::of(1, Unit::Gram)),
                    of_article(5, 2, LIME_ARTICLE, Quantity::of(100, Unit::Gram)),
                    of_article(5, 3, EGG_ARTICLE, Quantity::of(2, Unit::Piece)),
                ])
                .build(),
        )
        .holding_recipe(
            &a_listed_recipe(6, "F meringue exemple", None)
                .yielding(Quantity::of(10, Unit::Piece), Some("pièces"))
                .with([of_article(6, 1, EGG_ARTICLE, Quantity::of(4, Unit::Piece))])
                .build(),
        );

    let shown = shown_with(kept, no_filter());

    let tiles: Vec<Value> = shown["lines"][0]["recipes"]
        .as_array()
        .expect("the recipes")
        .iter()
        .map(|recipe| json!([recipe["name"], recipe["batchShown"], recipe["cost"]]))
        .collect();
    let cost = |amount: &str, per: &str, missing: Value| json!({ "amountShown": amount, "perShown": per, "missingShown": missing, "atLeastShown": if missing.is_null() { Value::Null } else { json!("au moins") } });
    assert_eq!(
        tiles,
        [
            json!([
                "A tartelettes exemple",
                "12 pièces",
                cost("0,10\u{a0}€", "/ pièce", Value::Null)
            ]),
            json!([
                "B flan exemple",
                "8 parts",
                cost("0,15\u{a0}€", "/ pièce", Value::Null)
            ]),
            json!([
                "C pâte exemple",
                "1,2 kg",
                cost("1,00\u{a0}€", "/ kg", Value::Null)
            ]),
            json!([
                "D sirop exemple",
                "2 l",
                cost("0,001\u{a0}€", "/ l", Value::Null)
            ]),
            json!([
                "E citron exemple",
                // The singular drops the final s, which "entremets" keeps (2026-12-05).
                "1 entremet",
                cost(
                    "0,002\u{a0}€",
                    "/ pièce",
                    json!("1 ingrédient sans prix, 1 conversion manquante")
                )
            ]),
            json!([
                "F meringue exemple",
                "10 pièces",
                cost("0,00\u{a0}€", "/ pièce", json!("1 conversion manquante"))
            ]),
        ]
    );
    assert_eq!(shown["toCompleteShown"], json!("2"));
    assert_eq!(
        shown["lines"][0]["recipes"][0]["id"],
        json!(an_example_id(0x701).to_string())
    );
}

#[tokio::test]
async fn cpt_23_8_ac1_reads_the_recipe_as_its_page_shows_it_its_yield_and_batch_written_each_line_its_quantity_its_unit_its_loss_and_whether_minus_can_take_a_nudge()
 {
    let station = InMemory::with_a_tart().await;
    let pastry = station
        .recipe(json!({ "name": "Pâte exemple", "yield": typed("1,2", "kilogram") }))
        .await;
    station
        .component(
            &id(TART),
            json!({
                "articleId": id(FLOUR),
                "quantity": typed("1", "piece"),
                "note": "pour les moules",
                "loss": "12,5",
            }),
        )
        .await;
    station
        .component(
            &id(TART),
            json!({ "recipeId": pastry, "quantity": typed("0,3", "kilogram") }),
        )
        .await;

    let tart = station
        .call(read_recipe_on_its_page_inner(
            &station.ports(),
            id_of(&id(TART)),
        ))
        .await;
    let read_pastry = station
        .call(read_recipe_on_its_page_inner(
            &station.ports(),
            id_of(&pastry),
        ))
        .await;
    let unknown = station
        .call(read_recipe_on_its_page_inner(
            &station.ports(),
            id_of(&id(UNKNOWN)),
        ))
        .await;

    assert_eq!(
        tart,
        Ok(json!({
            "id": id(TART),
            "name": "Tarte exemple",
            "yieldValue": "8",
            "yieldUnit": "piece",
            "yieldNoun": "parts",
            "batchShown": "8 parts",
            "pieceWeightAfterBaking": null,
            "withoutNutritionValues": false,
            "categoryId": null,
            "icon": "tarte",
            "componentsShown": "2",
            "components": [
                {
                    "id": id(SECOND_CREATED),
                    "kind": "ingredient",
                    "ingredient": the_flour(),
                    "quantity": { "value": "1", "unit": "piece", "unitShown": "pi\u{E8}ce" },
                    "canNudgeDown": false,
                    "note": "pour les moules",
                    "lossValue": "12,5",
                    "offerId": null,
                    "variant": null,
                    "onDemandShown": null,
                    "type": "ingredient",
                },
                {
                    "id": id(THIRD_CREATED),
                    "kind": "recipe",
                    "recipe": {
                        "id": pastry,
                        "name": "Pâte exemple",
                        "yield": quantity_over("6", "5", "kilogram"),
                        "yieldNoun": null,
                        "icon": "pot-pate",
                    },
                    "quantity": { "value": "0,3", "unit": "kilogram", "unitShown": "kg" },
                    "canNudgeDown": true,
                    "note": null,
                    "categoryId": null,
                    "onDemandShown": null,
                },
            ],
            "steps": [],
            "stepTotals": null,
        }))
    );
    assert_eq!(
        read_pastry.map(|recipe| {
            [
                recipe["yieldValue"].clone(),
                recipe["yieldUnit"].clone(),
                recipe["yieldNoun"].clone(),
                recipe["batchShown"].clone(),
            ]
        }),
        Ok([
            json!("1,2"),
            json!("kilogram"),
            Value::Null,
            json!("1,2 kg")
        ])
    );
    assert_eq!(unknown, Err(unknown_recipe(UNKNOWN)));
}

#[tokio::test]
async fn cpt_23_8_ac3_refuses_a_yield_of_another_dimension_naming_the_recipes_that_hold_it_joined_as_french_joins_them_and_answers_a_change_as_the_page_shows_it()
 {
    let station = InMemory::new();
    let pastry = station.recipe(a_pastry()).await;
    let holders = ["Tarte exemple", "Flan exemple", "Brioche exemple"];
    for name in holders {
        let holder = station
            .recipe(with(a_tart(), json!({ "name": name })))
            .await;
        station
            .component(
                &holder,
                json!({ "recipeId": pastry, "quantity": typed("300", "gram") }),
            )
            .await;
    }
    let only_one = station
        .recipe(with(a_tart(), json!({ "name": "Seule exemple" })))
        .await;
    let alone = station
        .recipe(with(a_flan(), json!({ "name": "Crème exemple" })))
        .await;
    station
        .component(
            &only_one,
            json!({ "recipeId": alone, "quantity": typed("1", "piece") }),
        )
        .await;
    let entries = station.entry_count();
    let in_pieces = json!({ "yield": typed("4", "piece"), "yieldNoun": "abaisses" });

    let three = station
        .call(change_recipe_on_its_page_inner(
            &station.ports(),
            id_of(&pastry),
            arguments(in_pieces.clone()),
        ))
        .await;
    let one = station
        .call(change_recipe_on_its_page_inner(
            &station.ports(),
            id_of(&alone),
            arguments(json!({ "yield": typed("1", "kilogram") })),
        ))
        .await;
    let in_grams = station
        .call(change_recipe_on_its_page_inner(
            &station.ports(),
            id_of(&pastry),
            arguments(json!({ "yield": typed("900", "gram") })),
        ))
        .await;

    let quoted = |name: &str| format!("\u{AB}\u{202F}{name}\u{202F}\u{BB}");
    assert_eq!(
        three.map_err(|refusal| refusal["data"]["usesShown"].clone()),
        Err(json!(format!(
            "{}, {} et {}",
            quoted("Brioche exemple"),
            quoted("Flan exemple"),
            quoted("Tarte exemple")
        )))
    );
    assert_eq!(
        one.map_err(|refusal| refusal["data"].clone()),
        Err(json!({
            "uses": [{ "kind": "recipe", "name": "Seule exemple" }],
            "usesShown": quoted("Seule exemple"),
        }))
    );
    assert_eq!(
        in_grams.map(|recipe| [recipe["yieldValue"].clone(), recipe["batchShown"].clone()]),
        Ok([json!("900"), json!("900 g")])
    );
    assert_eq!(station.entry_count(), entries + 1);
}

#[tokio::test]
async fn cpt_23_9_ac1_keeps_a_yield_typed_8_pieces_named_parts_and_one_typed_1_comma_2_kg() {
    let station = InMemory::with_a_tart().await;

    let created = station
        .call(create_recipe_inner(
            &station.ports(),
            arguments(json!({
                "name": "Flan exemple",
                "yield": typed(" 8 ", "piece"),
                "yieldNoun": "parts",
            })),
        ))
        .await
        .expect("the flan");
    let changed = station
        .call(change_recipe_inner(
            &station.ports(),
            id_of(created["id"].as_str().expect("an identifier")),
            arguments(json!({ "yield": typed("1,2", "kilogram"), "yieldNoun": null })),
        ))
        .await
        .expect("the flan weighed");

    assert_eq!(
        (&created["yield"], &created["yieldNoun"]),
        (&quantity("8", "piece"), &json!("parts"))
    );
    assert_eq!(
        (&changed["yield"], &changed["yieldNoun"]),
        (&quantity_over("6", "5", "kilogram"), &Value::Null)
    );
}

#[tokio::test]
async fn cpt_23_9_refuses_a_form_on_its_first_field_an_empty_name_before_an_empty_yield_and_a_yield_before_its_noun()
 {
    let station = InMemory::with_a_tart().await;
    let entries = station.entry_count();
    let ports = station.ports();
    let create = |body: Value| create_recipe_inner(&ports, arguments(body));
    let empty_name = "The name of a recipe is empty: expected 1 to 120 characters.";

    let refusals = [
        station
            .call(create(json!({
                "name": "",
                "yield": typed("", "piece"),
                "yieldNoun": "",
            })))
            .await,
        station
            .call(create(json!({
                "name": "Flan exemple",
                "yield": typed("", "piece"),
                "yieldNoun": "",
            })))
            .await,
        station
            .call(change_recipe_inner(
                &ports,
                id_of(&id(TART)),
                arguments(json!({ "name": "  ", "yield": typed("abc", "kilogram") })),
            ))
            .await,
    ];

    assert_eq!(
        refusals,
        [
            Err(refused_as("name", "empty", empty_name)),
            Err(refused_as(
                "yield.value",
                "empty",
                "\"\" is not a decimal number: expected one such as 9,40 or 1 250,5."
            )),
            Err(refused_as("name", "empty", empty_name)),
        ]
    );
    assert_eq!(station.entry_count(), entries);
}

/// The example category of the tarts, its icon the citrus: the identifier 4, before any recipe.
async fn with_the_tarts_category() -> (InMemory, String) {
    let station = InMemory::new();
    let category = station
        .call(create_category_inner(
            &station.ports(),
            arguments(json!({ "name": "Tartes exemple", "colour": "gold", "icon": "citrus" })),
        ))
        .await
        .expect("the category");
    let id = category["id"].as_str().expect("an identifier").to_string();
    (station, id)
}

#[tokio::test]
async fn cpt_25_9_ac1_a_recipe_created_in_a_category_takes_the_icon_its_name_suggests_or_else_its_categorys_or_else_the_chefs_hat()
 {
    let (station, category) = with_the_tarts_category().await;

    let suggested = station
        .call(create_recipe_inner(
            &station.ports(),
            arguments(json!({
                "name": "Tartelette citron",
                "yield": typed("12", "piece"),
                "yieldNoun": "pièces",
                "categoryId": category,
            })),
        ))
        .await
        .expect("the tartelette");
    let of_its_category = station
        .call(create_recipe_inner(
            &station.ports(),
            arguments(json!({
                "name": "Exemple 42",
                "yield": typed("1", "kilogram"),
                "categoryId": category,
            })),
        ))
        .await
        .expect("a recipe whose name suggests nothing");
    let in_none = station
        .call(create_recipe_inner(
            &station.ports(),
            arguments(json!({ "name": "Exemple 43", "yield": typed("1", "kilogram") })),
        ))
        .await
        .expect("a recipe in no category");
    let given = station
        .call(create_recipe_inner(
            &station.ports(),
            arguments(json!({
                "name": "Tartelette exemple",
                "yield": typed("1", "kilogram"),
                "icon": "macaron",
            })),
        ))
        .await
        .expect("a recipe given its icon");

    assert_eq!(suggested["icon"], "tartelette");
    assert_eq!(suggested["categoryId"], json!(category));
    assert_eq!(of_its_category["icon"], "citrus");
    assert_eq!(in_none["icon"], "chef-hat");
    assert_eq!(given["icon"], "macaron");
    let read = station.read(suggested["id"].as_str().expect("an id")).await;
    assert_eq!(read["icon"], "tartelette");
    assert_eq!(
        station.writes()[1].fields.last(),
        Some(&json!({ "name": "icon", "after": "tartelette" }))
    );
}

#[tokio::test]
async fn cpt_25_9_ac1_refuses_a_creation_in_a_category_no_one_has_or_with_an_icon_outside_the_catalogue_and_keeps_nothing()
 {
    let station = InMemory::new();
    let entries = station.entry_count();

    let unknown_category = station
        .call(create_recipe_inner(
            &station.ports(),
            arguments(with(a_tart(), json!({ "categoryId": id(UNKNOWN) }))),
        ))
        .await;
    let outside = station
        .call(create_recipe_inner(
            &station.ports(),
            arguments(with(a_tart(), json!({ "icon": "Tartelette" }))),
        ))
        .await;

    assert_eq!(
        unknown_category.expect_err("a refusal")["kind"],
        "unknown_category"
    );
    assert_eq!(
        outside,
        Err(invalid(
            "icon",
            "The icon of a recipe is `layers` or a key of the catalogue of the icons."
        ))
    );
    assert_eq!(listed_ids(&station).await, Vec::<Value>::new());
    assert_eq!(station.entry_count(), entries);
}

#[tokio::test]
async fn cpt_25_9_ac2_an_icon_changed_is_answered_by_the_list_the_recipe_its_uses_as_a_component_and_the_page_and_journaled()
 {
    let station = InMemory::with_a_tart().await;
    let holder = station
        .recipe(with(a_tart(), json!({ "name": "Entremets exemple" })))
        .await;
    station
        .call(comptoir_lib::commands::add_component_inner(
            &station.ports(),
            id_of(&holder),
            arguments(json!({ "recipeId": id(TART), "quantity": typed("2", "piece") })),
        ))
        .await
        .expect("the tart in the entremets");

    let changed = station
        .call(change_recipe_inner(
            &station.ports(),
            id_of(&id(TART)),
            arguments(json!({ "icon": "macaron" })),
        ))
        .await
        .expect("the icon changed");
    let refused = station
        .call(change_recipe_inner(
            &station.ports(),
            id_of(&id(TART)),
            arguments(json!({ "icon": "exemple" })),
        ))
        .await;

    assert_eq!(changed["icon"], "macaron");
    assert_eq!(
        refused,
        Err(invalid(
            "icon",
            "The icon of a recipe is `layers` or a key of the catalogue of the icons."
        ))
    );
    let listed = json_of(
        list_recipes_inner(&station.ports())
            .await
            .expect("the list"),
    );
    let tart_listed = listed["recipes"]
        .as_array()
        .expect("the recipes")
        .iter()
        .find(|recipe| recipe["id"] == json!(id(TART)))
        .expect("the tart listed")
        .clone();
    assert_eq!(tart_listed["icon"], "macaron");
    assert_eq!(station.read(&id(TART)).await["icon"], "macaron");
    let held = station.read(&holder).await;
    assert_eq!(held["components"][0]["recipe"]["icon"], "macaron");
    let page = json_of(
        read_recipe_on_its_page_inner(&station.ports(), id_of(&holder))
            .await
            .expect("the page"),
    );
    assert_eq!(page["components"][0]["recipe"]["icon"], "macaron");
    assert_eq!(page["icon"], "entremets");
    assert_eq!(
        station.writes().last(),
        Some(&Write {
            actor: ActorKind::Person,
            object_kind: "recipe".to_string(),
            object_id: id(TART),
            action: ChangeAction::Changed,
            fields: vec![json!({ "name": "icon", "before": "tarte", "after": "macaron" })],
        })
    );
}

#[tokio::test]
async fn a_new_name_or_a_new_category_keeps_the_icon_and_a_copy_keeps_the_icon_of_its_original() {
    let (station, category) = with_the_tarts_category().await;
    let tart = station.recipe(a_tart()).await;
    station
        .call(change_recipe_inner(
            &station.ports(),
            id_of(&tart),
            arguments(json!({ "icon": "macaron" })),
        ))
        .await
        .expect("the icon changed");

    let renamed = station
        .call(change_recipe_inner(
            &station.ports(),
            id_of(&tart),
            arguments(json!({ "name": "Flan exemple", "categoryId": category })),
        ))
        .await
        .expect("renamed and put in the category");
    let copy = station
        .call(comptoir_lib::commands::duplicate_recipe_inner(
            &station.ports(),
            id_of(&tart),
        ))
        .await
        .expect("the copy");

    assert_eq!(renamed["icon"], "macaron");
    assert_eq!(copy["icon"], "macaron");
}

// Duplicating a sold recipe (CPT-13.6).

/// The channels the port of the sales says the tart is sold on: Salon de thé, Marché, Commande.
fn the_three_channels() -> [NamedChannel; 3] {
    [
        (0x0c01, "Salon de th\u{E9}"),
        (0x0c03, "March\u{E9}"),
        (0x0c02, "Commande"),
    ]
    .map(|(last, name)| NamedChannel {
        id: ChannelId::from(recipes_support::example_id(last)),
        name: name.to_string(),
    })
}

/// The example tart, sold where the port of the sales says: the identifier 4.
async fn a_tart_sold(sales: InMemoryRecipeSales) -> InMemory {
    let mut station = InMemory::with_a_tart().await;
    station.sales = sales;
    station
}

/// The writes of the sales the journal holds, each by its channel and its product.
fn sale_writes(station: &InMemory) -> Vec<(ActorKind, ChangeAction, Value, Value)> {
    let writes = station.writes().into_iter();
    writes
        .filter(|write| write.object_kind == "sale")
        .map(|write| {
            let after = |name: &str| {
                let field = write.fields.iter().find(|field| field["name"] == name);
                field.map_or(Value::Null, |field| field["after"].clone())
            };
            (
                write.actor,
                write.action,
                after("channelId"),
                after("productId"),
            )
        })
        .collect()
}

#[tokio::test]
async fn cpt_13_6_ac1_the_copy_of_the_tart_sold_on_three_channels_is_sold_on_the_three_through_the_operation_each_sale_journaled_by_the_person()
 {
    let sales =
        InMemoryRecipeSales::default().sold_on(id_of(&id(TART)).into(), &the_three_channels());
    let station = a_tart_sold(sales).await;

    let copy = station
        .call(duplicate_recipe_inner(&station.ports(), id_of(&id(TART))))
        .await
        .expect("the copy");

    let [salon, market, order] = the_three_channels();
    let sold = |channel: &NamedChannel| {
        (
            ActorKind::Person,
            ChangeAction::Created,
            json!(channel.id.to_string()),
            copy["id"].clone(),
        )
    };
    assert_eq!(
        sale_writes(&station),
        [sold(&order), sold(&market), sold(&salon)]
    );
    let kinds: Vec<String> = station
        .writes()
        .into_iter()
        .map(|write| write.object_kind)
        .collect();
    assert_eq!(kinds.last().map(String::as_str), Some("sale"));
}

#[tokio::test]
async fn cpt_13_6_ac2_ac3_each_sale_of_the_copy_names_the_copy_and_the_tart_stays_sold_where_it_was()
 {
    let sales =
        InMemoryRecipeSales::default().sold_on(id_of(&id(TART)).into(), &the_three_channels());
    let station = a_tart_sold(sales).await;

    let copy = station
        .call(duplicate_recipe_inner(&station.ports(), id_of(&id(TART))))
        .await
        .expect("the copy");
    let deletion = station
        .call(delete_recipe_inner(&station.ports(), id_of(&id(TART))))
        .await;

    assert!(
        sale_writes(&station)
            .iter()
            .all(|(_, _, _, product)| *product == copy["id"] && *product != json!(id(TART)))
    );
    let refusal = deletion.expect_err("the tart is sold");
    assert_eq!(refusal["kind"], "recipe_sold");
    assert_eq!(
        refusal["data"]["channels"].as_array().map(Vec::len),
        Some(3)
    );
}

#[tokio::test]
async fn cpt_13_6_ac4_a_recipe_sold_on_no_channel_gives_a_copy_sold_on_none_and_no_sale_is_journaled()
 {
    let station = InMemory::with_a_tart().await;

    let copy = station
        .call(duplicate_recipe_inner(&station.ports(), id_of(&id(TART))))
        .await;

    assert!(copy.is_ok(), "the copy: {copy:?}");
    assert_eq!(sale_writes(&station), []);
}

#[tokio::test]
async fn cpt_13_6_ac4_a_duplication_whose_copy_of_the_sales_is_refused_answers_a_failure_and_keeps_neither_the_copy_nor_any_entry()
 {
    let sales = InMemoryRecipeSales::default()
        .sold_on(id_of(&id(TART)).into(), &the_three_channels())
        .refusing_copies("the article \"Bo\u{EE}te exemple\" cannot pack a product on a channel");
    let station = a_tart_sold(sales).await;
    let (entries, listed) = (station.entry_count(), listed_ids(&station).await);

    let copy = station
        .call(duplicate_recipe_inner(&station.ports(), id_of(&id(TART))))
        .await;

    assert_eq!(copy.expect_err("a failure")["kind"], "database");
    assert_eq!(station.entry_count(), entries);
    assert_eq!(listed_ids(&station).await, listed);
}

// The weight of a piece after baking and the mark without nutrition values (CPT-26.18).

#[tokio::test]
async fn cpt_26_18_ac2_weighs_a_piece_of_the_tart_after_baking_journals_it_and_writes_it_in_the_batch_then_gives_it_up()
 {
    let station = InMemory::with_a_tart().await;
    let entries = station.entry_count();

    let weighed = station
        .call(change_recipe_inner(
            &station.ports(),
            id_of(&id(TART)),
            arguments(json!({ "pieceWeightAfterBaking": typed("70", "gram") })),
        ))
        .await
        .expect("the tart weighed");
    let page = station
        .call(read_recipe_on_its_page_inner(
            &station.ports(),
            id_of(&id(TART)),
        ))
        .await
        .expect("its page");
    let writes = station.writes();
    let given_up = station
        .call(change_recipe_on_its_page_inner(
            &station.ports(),
            id_of(&id(TART)),
            arguments(json!({ "pieceWeightAfterBaking": null })),
        ))
        .await
        .expect("the weight given up");
    let blank = station
        .call(change_recipe_inner(
            &station.ports(),
            id_of(&id(TART)),
            arguments(json!({ "pieceWeightAfterBaking": typed("  ", "gram") })),
        ))
        .await
        .expect("a blank weight");

    assert_eq!(weighed["pieceWeightAfterBaking"], quantity("70", "gram"));
    assert_eq!(
        [
            page["batchShown"].clone(),
            page["pieceWeightAfterBaking"].clone(),
            page["withoutNutritionValues"].clone()
        ],
        [
            json!("8 parts de 70 g"),
            json!({ "value": "70", "unit": "gram" }),
            json!(false)
        ]
    );
    assert_eq!(writes.len(), entries + 1);
    let last = writes.last().expect("the entry of the weight");
    assert_eq!(
        (last.object_kind.as_str(), last.action, last.fields.clone()),
        (
            "recipe",
            ChangeAction::Changed,
            vec![json!({
                "name": "pieceWeightAfterBaking",
                "before": null,
                "after": quantity("70", "gram"),
            })]
        )
    );
    assert_eq!(
        [
            given_up["batchShown"].clone(),
            given_up["pieceWeightAfterBaking"].clone()
        ],
        [json!("8 parts"), Value::Null]
    );
    assert_eq!(blank["pieceWeightAfterBaking"], Value::Null);
    assert_eq!(station.entry_count(), entries + 2);
}

#[tokio::test]
async fn cpt_26_18_ac3_refuses_a_weight_after_baking_of_zero_in_litres_or_for_a_yield_in_a_mass_and_changes_nothing()
 {
    let station = InMemory::with_a_tart().await;
    let cream = station
        .recipe(json!({
            "name": "Crème exemple",
            "yield": typed("1,5", "kilogram"),
        }))
        .await;
    let entries = station.entry_count();
    let rule = "The weight of a piece after baking is a mass above zero, such as 100 g.";
    let refused_changes = [
        (
            id(TART),
            typed("0", "gram"),
            refused_as("pieceWeightAfterBaking", "not_above_zero", rule),
        ),
        (
            id(TART),
            typed("1", "litre"),
            refused_as("pieceWeightAfterBaking", "not_a_mass", rule),
        ),
        (
            cream.clone(),
            typed("100", "gram"),
            invalid(
                "pieceWeightAfterBaking",
                "The weight of a piece after baking is given for a yield in pieces only: this yield is in kilogram.",
            ),
        ),
    ];

    for (recipe, weight, refusal) in refused_changes {
        let changed = station
            .call(change_recipe_inner(
                &station.ports(),
                id_of(&recipe),
                arguments(json!({ "pieceWeightAfterBaking": weight })),
            ))
            .await;

        assert_eq!(changed, Err(refusal), "{weight}");
    }
    assert!(unreadable::<RecipeChange>(
        json!({ "withoutNutritionValues": "oui" })
    ));
    assert_eq!(
        station.read(&id(TART)).await,
        with(the_tart(), without_steps())
    );
    assert_eq!(station.entry_count(), entries);
}

#[tokio::test]
async fn cpt_26_18_ac1_marks_a_recipe_without_nutrition_values_journals_it_and_takes_the_mark_away()
{
    let station = InMemory::with_a_tart().await;
    let entries = station.entry_count();

    let marked = station
        .call(change_recipe_on_its_page_inner(
            &station.ports(),
            id_of(&id(TART)),
            arguments(json!({ "withoutNutritionValues": true })),
        ))
        .await
        .expect("the tart marked");
    let read = station.read(&id(TART)).await;
    let unmarked = station
        .call(change_recipe_inner(
            &station.ports(),
            id_of(&id(TART)),
            arguments(json!({ "withoutNutritionValues": false })),
        ))
        .await
        .expect("the mark taken away");

    assert_eq!(marked["withoutNutritionValues"], json!(true));
    assert_eq!(read["withoutNutritionValues"], json!(true));
    assert_eq!(unmarked["withoutNutritionValues"], json!(false));
    let fields: Vec<Vec<Value>> = station.writes()[entries..]
        .iter()
        .map(|write| write.fields.clone())
        .collect();
    assert_eq!(
        fields,
        [
            vec![json!({ "name": "withoutNutritionValues", "before": false, "after": true })],
            vec![json!({ "name": "withoutNutritionValues", "before": true, "after": false })],
        ]
    );
}
