//! The operations of the components of a recipe in memory (`add_component_inner`,
//! `change_component_inner`, `remove_component_inner`), each case of the route tests of the
//! TypeScript (removed in CPT-07.27) that is not about HTTP, on the ports the route tests kept in
//! memory: the articles of Purchasing are those `InMemoryIngredients` is told (the flour 1, the box
//! 2, which is packaging, the jam 3, resold as it is), the tart is 4. A refusal is the typed error
//! the command answers; what the types of the bindings refuse is unreadable arguments, refused
//! before any operation runs. Every write is by the person at the station, the actor the ports are
//! composed with.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod recipes_support;

use comptoir_journal::{ActorKind, ChangeAction};
use comptoir_lib::commands::{
    add_component_inner, add_component_on_its_page_inner, change_component_inner,
    change_component_on_its_page_inner, check_component_quantity_inner,
    nudge_component_quantity_inner, read_recipe_inner, read_recipe_on_its_page_inner,
    remove_component_inner,
};
use comptoir_lib::contract::{ComponentAddition, ComponentChange, QuantityNudge};
use recipes_support::{
    BOX, FIRST_CREATED, FLOUR, FOURTH_CREATED, InMemory, JAM, SECOND_CREATED, TART, THIRD_CREATED,
    TheseIds, UNKNOWN, Write, a_tart, arguments, as_json, id, id_of, invalid, of_flour, quantity,
    quantity_over, ratio, refused, refused_as, the_flour, the_tart_read, typed, unknown_recipe,
    unreadable, unweighed, with, without_steps,
};
use serde_json::{Value, json};

const NOT_A_NUMBER: &str = "\"abc\" is not a decimal number: expected one such as 9,40 or 1 250,5.";

const LOSS_RULE: &str =
    "The loss of an ingredient is a percentage of at least 0 and below 100, such as 20 for 20 %.";
const LOSS_ON_A_RECIPE: &str = "A loss is set on an ingredient only, never on a nested recipe: what a recipe loses is in its yield.";
const NOT_ONE_OF_THE_TWO: &str = "A component is an ingredient or a recipe: it is given `articleId` or `recipeId`, exactly one of the two.";

impl InMemory {
    async fn add(&self, recipe: u128, body: Value) -> Result<Value, Value> {
        self.add_to(&id(recipe), body).await
    }

    async fn add_to(&self, recipe: &str, body: Value) -> Result<Value, Value> {
        self.call(add_component_inner(
            &self.ports(),
            id_of(recipe),
            arguments(body),
        ))
        .await
    }

    async fn change(&self, recipe: u128, component: &str, body: Value) -> Result<Value, Value> {
        self.call(change_component_inner(
            &self.ports(),
            id_of(&id(recipe)),
            id_of(component),
            arguments(body),
        ))
        .await
    }

    async fn remove(&self, recipe: u128, component: &str) -> Result<Value, Value> {
        self.call(remove_component_inner(
            &self.ports(),
            id_of(&id(recipe)),
            id_of(component),
        ))
        .await
    }

    async fn nudge(
        &self,
        recipe: u128,
        component: u128,
        nudge: QuantityNudge,
    ) -> Result<Value, Value> {
        self.call(nudge_component_quantity_inner(
            &self.ports(),
            id_of(&id(recipe)),
            id_of(&id(component)),
            nudge,
        ))
        .await
    }

    /// The components of a recipe as its page shows them.
    async fn lines_of(&self, recipe: u128) -> Value {
        let read = read_recipe_on_its_page_inner(&self.ports(), id_of(&id(recipe))).await;
        recipes_support::json_of(read.unwrap_or_else(|e| panic!("the recipe: {e:?}")))["components"]
            .clone()
    }

    async fn components_of(&self, recipe: u128) -> Value {
        self.read(&id(recipe)).await["components"].clone()
    }
}

/// An ingredient of flour as a component shows it, with the identifier of the component.
fn flour_line(component: u128, grams: &str, note: Value) -> Value {
    json!({
        "id": id(component),
        "kind": "ingredient",
        "ingredient": the_flour(),
        "loss": null,
        "quantity": quantity(grams, "gram"),
        "note": note,
        "offerId": null,
        "variantId": null,
        "onDemand": false,
    })
}

#[test]
fn refuses_before_any_operation_an_addition_the_types_of_the_bindings_refuse() {
    let flour = of_flour();
    let without = |key: &str| {
        let mut body = flour.clone();
        body.as_object_mut().expect("an object").remove(key);
        body
    };
    let refused = [
        (
            "a property the route does not know",
            with(flour.clone(), json!({ "position": 1 })),
        ),
        (
            "an article that is no identifier",
            with(flour.clone(), json!({ "articleId": "farine" })),
        ),
        (
            "a nested recipe that is no identifier",
            with(flour.clone(), json!({ "recipeId": "pâte" })),
        ),
        ("no quantity", without("quantity")),
        (
            "a quantity written as a text",
            with(flour.clone(), json!({ "quantity": "250 g" })),
        ),
        (
            "a quantity in a unit that is not one",
            with(flour.clone(), json!({ "quantity": typed("250", "pinch") })),
        ),
        (
            "a note given as null, which only a change removes",
            with(flour.clone(), json!({ "note": null })),
        ),
        (
            "a loss written as a number",
            with(flour.clone(), json!({ "loss": 20 })),
        ),
        (
            "a loss given as null, which only a change removes",
            with(flour.clone(), json!({ "loss": null })),
        ),
    ];

    for (what, body) in refused {
        assert!(unreadable::<ComponentAddition>(body), "{what}");
    }
}

#[test]
fn refuses_before_any_operation_a_property_the_route_does_not_know_in_the_change_of_a_component_its_ingredient_and_its_position()
 {
    assert!(unreadable::<ComponentChange>(
        json!({ "articleId": id(JAM) })
    ));
    assert!(unreadable::<ComponentChange>(json!({ "position": 2 })));
}

#[tokio::test]
async fn refuses_an_addition_whose_text_or_ratio_the_route_refused_or_that_names_no_article_with_the_field_that_is_wrong_and_keeps_nothing()
 {
    let station = InMemory::with_a_tart().await;
    let entries = station.entry_count();
    let flour = of_flour();
    let mut no_article = flour.clone();
    no_article
        .as_object_mut()
        .expect("an object")
        .remove("articleId");
    let cases = [
        (
            with(
                flour.clone(),
                json!({ "note": format!("moules{}", " ".repeat(195)) }),
            ),
            refused_as(
                "note",
                "too_long",
                "Too big: expected string to have <=200 characters.",
            ),
        ),
        (
            with(flour.clone(), json!({ "loss": "abc" })),
            refused_as("loss", "not_a_number", NOT_A_NUMBER),
        ),
        (
            with(flour.clone(), json!({ "quantity": typed("abc", "gram") })),
            refused_as("quantity.value", "not_a_number", NOT_A_NUMBER),
        ),
        (no_article, invalid("articleId", NOT_ONE_OF_THE_TWO)),
    ];

    for (body, refusal) in cases {
        assert_eq!(station.add(TART, body).await, Err(refusal));
    }
    assert_eq!(station.components_of(TART).await, json!([]));
    assert_eq!(station.entry_count(), entries);
}

#[tokio::test]
async fn cpt_07_1_ac2_answers_a_quantity_of_zero_and_a_note_of_121_characters_as_an_invalid_input_with_the_field_it_is_about_in_an_addition_and_in_a_change()
 {
    let station = InMemory::with_a_tart().await;
    station.add(TART, of_flour()).await.expect("the flour");
    let entries = station.entry_count();
    let nothing = json!({ "quantity": typed("0", "gram") });
    let too_long = json!({ "note": "a".repeat(121) });

    let refusals = [
        station.add(TART, with(of_flour(), nothing.clone())).await,
        station.add(TART, with(of_flour(), too_long.clone())).await,
        station.change(TART, &id(FIRST_CREATED), nothing).await,
        station.change(TART, &id(FIRST_CREATED), too_long).await,
    ];

    let quantity_refused = Err(refused_as(
        "quantity",
        "not_above_zero",
        "The quantity of a component is above zero, such as 250 g.",
    ));
    let note_refused = Err(refused_as(
        "note",
        "too_long",
        "The note of a component has more than 120 characters.",
    ));
    assert_eq!(
        refusals,
        [
            quantity_refused.clone(),
            note_refused.clone(),
            quantity_refused,
            note_refused
        ]
    );
    assert_eq!(
        station.components_of(TART).await,
        json!([flour_line(FIRST_CREATED, "250", Value::Null)])
    );
    assert_eq!(station.entry_count(), entries);
}

#[tokio::test]
async fn cpt_07_3_ac3_ac4_answers_a_loss_of_100_or_below_0_naming_the_rule_and_a_loss_on_a_nested_recipe_added_or_changed_as_an_invalid_input_on_the_loss_and_keeps_nothing()
 {
    let station = InMemory::with_a_tart().await;
    station.add(TART, of_flour()).await.expect("the flour");
    let pastry = station
        .recipe(json!({ "name": "Pâte sucrée exemple", "yield": typed("1", "kilogram") }))
        .await;
    let of_the_pastry = json!({ "recipeId": pastry, "quantity": typed("300", "gram") });
    station
        .add(TART, of_the_pastry.clone())
        .await
        .expect("the pastry");
    let entries = station.entry_count();

    let refusals = [
        station
            .add(TART, with(of_flour(), json!({ "loss": "100" })))
            .await,
        station
            .change(TART, &id(FIRST_CREATED), json!({ "loss": "-0,01" }))
            .await,
        station
            .add(TART, with(of_the_pastry, json!({ "loss": "0" })))
            .await,
        station
            .change(TART, &id(THIRD_CREATED), json!({ "loss": "20" }))
            .await,
    ];

    let on_a_recipe = Err(invalid("loss", LOSS_ON_A_RECIPE));
    assert_eq!(
        refusals,
        [
            Err(refused_as("loss", "not_below_a_hundred", LOSS_RULE)),
            Err(refused_as("loss", "below_zero", LOSS_RULE)),
            on_a_recipe.clone(),
            on_a_recipe
        ]
    );
    let components = station.components_of(TART).await;
    assert_eq!(
        (
            &components[0]["id"],
            &components[0]["loss"],
            &components[1]["id"],
            &components[1]["kind"]
        ),
        (
            &json!(id(FIRST_CREATED)),
            &Value::Null,
            &json!(id(THIRD_CREATED)),
            &json!("recipe")
        )
    );
    assert_eq!(station.entry_count(), entries);
}

#[tokio::test]
async fn cpt_07_3_ac2_sets_a_loss_of_12_5_on_a_component_which_it_answers_and_the_recipe_shows_and_an_ingredient_added_with_its_loss_and_removes_it_with_null()
 {
    let station = InMemory::with_a_tart().await;
    station.add(TART, of_flour()).await.expect("the flour");
    let eighth = ratio("25", "2");
    let sixty = ratio("60", "1");

    let set = station
        .change(TART, &id(FIRST_CREATED), json!({ "loss": "12,5" }))
        .await;
    let added = station
        .add(TART, with(of_flour(), json!({ "loss": "60" })))
        .await;
    let shown = station.components_of(TART).await;
    let removed = station
        .change(TART, &id(FIRST_CREATED), json!({ "loss": null }))
        .await;

    assert_eq!(
        set,
        Ok(with(
            flour_line(FIRST_CREATED, "250", Value::Null),
            json!({ "loss": eighth })
        ))
    );
    assert_eq!(
        added,
        Ok(with(
            flour_line(SECOND_CREATED, "250", Value::Null),
            json!({ "loss": sixty })
        ))
    );
    assert_eq!((&shown[0]["loss"], &shown[1]["loss"]), (&eighth, &sixty));
    assert_eq!(removed, Ok(flour_line(FIRST_CREATED, "250", Value::Null)));
}

#[tokio::test]
async fn cpt_07_1_ac2_and_cpt_07_21_ac4_adds_an_ingredient_with_a_note_answers_it_keeps_it_last_after_the_same_ingredient_and_journals_it_by_the_person_at_the_station()
 {
    let station = InMemory::with_a_tart().await;
    station.add(TART, of_flour()).await.expect("the flour");

    let added = station
        .add(
            TART,
            json!({
                "articleId": id(FLOUR),
                "quantity": typed("20", "gram"),
                "note": " pour les  moules ",
            }),
        )
        .await;
    let read = station.read(&id(TART)).await;

    let component = flour_line(SECOND_CREATED, "20", json!("pour les moules"));
    assert_eq!(added, Ok(component.clone()));
    assert_eq!(
        read,
        with(
            with(
                with(the_tart_read(), unweighed()),
                json!({
                    "id": id(TART),
                    "categoryId": null,
                    "components": [flour_line(FIRST_CREATED, "250", Value::Null), component],
                })
            ),
            without_steps()
        )
    );
    assert_eq!(
        station.writes().last(),
        Some(&Write {
            actor: ActorKind::Person,
            object_kind: "recipe-component".to_string(),
            object_id: id(SECOND_CREATED),
            action: ChangeAction::Created,
            fields: vec![
                json!({ "name": "recipeId", "after": id(TART) }),
                json!({ "name": "articleId", "after": id(FLOUR) }),
                json!({ "name": "nestedRecipeId", "after": null }),
                json!({ "name": "quantity", "after": quantity("20", "gram") }),
                json!({ "name": "note", "after": "pour les moules" }),
                json!({ "name": "loss", "after": null }),
                json!({ "name": "position", "after": 2 }),
            ],
        })
    );
}

#[tokio::test]
async fn reads_in_lower_case_the_identifiers_of_an_article_and_of_a_component_written_in_upper_case_and_journals_the_article_in_lower_case()
 {
    let (tart, component) = (
        "00000000-0000-4000-8000-0000000000ea",
        "00000000-0000-4000-8000-0000000000ca",
    );
    let station = InMemory::with_ids(Box::new(TheseIds::of(&[tart, component])));
    station.recipe(a_tart()).await;
    let flour = id(FLOUR).to_uppercase();

    let added = station
        .add_to(tart, with(of_flour(), json!({ "articleId": flour })))
        .await
        .expect("the component");
    let creation = station.writes().last().cloned().expect("the creation");
    let in_upper_case = component.to_uppercase();
    let changed = station
        .call(change_component_inner(
            &station.ports(),
            id_of(&tart.to_uppercase()),
            id_of(&in_upper_case),
            arguments(json!({ "note": "à part" })),
        ))
        .await
        .expect("the change");
    let removed = station
        .call(remove_component_inner(
            &station.ports(),
            id_of(tart),
            id_of(&in_upper_case),
        ))
        .await;

    assert_eq!(
        (&added["id"], &added["ingredient"]["id"]),
        (&json!(component), &json!(id(FLOUR)))
    );
    assert!(
        creation
            .fields
            .contains(&json!({ "name": "articleId", "after": id(FLOUR) }))
    );
    assert_eq!(
        (&changed["id"], &changed["note"]),
        (&json!(component), &json!("à part"))
    );
    assert_eq!(removed, Ok(Value::Null));
    assert_eq!(station.read(tart).await["components"], json!([]));
}

#[tokio::test]
async fn keeps_a_note_that_holds_an_emoji_sequence_in_an_addition_and_in_a_change_and_reads_it_back_as_it_was_written()
 {
    // A woman and a frying pan, held together by a zero width joiner (U+200D).
    let with_a_cook = "pour \u{1F469}\u{200D}\u{1F373}";
    let station = InMemory::with_a_tart().await;

    let added = station
        .add(TART, with(of_flour(), json!({ "note": with_a_cook })))
        .await
        .expect("the addition");
    station.add(TART, of_flour()).await.expect("the flour");
    let changed = station
        .change(TART, &id(SECOND_CREATED), json!({ "note": with_a_cook }))
        .await
        .expect("the change");

    assert_eq!(
        (&added["note"], &changed["note"]),
        (&json!(with_a_cook), &json!(with_a_cook))
    );
    let components = station.components_of(TART).await;
    assert_eq!(
        (&components[0]["note"], &components[1]["note"]),
        (&json!(with_a_cook), &json!(with_a_cook))
    );
}

#[tokio::test]
async fn cpt_07_1_ac3_accepts_a_quantity_in_pieces_of_an_article_dosed_in_grams() {
    let station = InMemory::with_a_tart().await;
    let three_pieces = quantity("3", "piece");

    let added = station
        .add(
            TART,
            json!({ "articleId": id(FLOUR), "quantity": typed("3", "piece") }),
        )
        .await
        .expect("the addition");

    assert_eq!(
        (&added["ingredient"], &added["quantity"]),
        (&the_flour(), &three_pieces)
    );
}

#[tokio::test]
async fn cpt_07_1_ac4_refuses_an_article_of_the_type_packaging_saying_that_packaging_belongs_to_the_channels_keeps_and_journals_nothing_and_accepts_an_article_resold_as_it_is()
 {
    let station = InMemory::with_a_tart().await;
    let entries = station.entry_count();

    let packaging = station
        .add(TART, with(of_flour(), json!({ "articleId": id(BOX) })))
        .await;
    let entries_after_the_refusal = station.entry_count();
    let resold = station
        .add(TART, with(of_flour(), json!({ "articleId": id(JAM) })))
        .await
        .expect("the jam");

    assert_eq!(
        packaging,
        Err(refused(
            "article_is_packaging",
            "The article \"Boîte exemple\" is packaging: packaging belongs to the channels, not to the components of a recipe."
        ))
    );
    assert_eq!(entries_after_the_refusal, entries);
    assert_eq!(
        resold["ingredient"],
        json!({ "id": id(JAM), "name": "Confiture exemple", "unit": "kilogram", "icon": "the" })
    );
    assert_eq!(
        station.components_of(TART).await[0]["ingredient"]["id"],
        json!(id(JAM))
    );
}

#[tokio::test]
async fn cpt_07_1_ac5_changes_the_quantity_of_a_component_and_removes_its_note_given_as_null_journals_the_values_before_and_after_and_changes_nothing_with_nothing_given()
 {
    let station = InMemory::with_a_tart().await;
    station
        .add(TART, with(of_flour(), json!({ "note": "pour les moules" })))
        .await
        .expect("the flour");
    station
        .add(
            TART,
            json!({ "articleId": id(JAM), "quantity": typed("1", "kilogram") }),
        )
        .await
        .expect("the jam");
    let half = quantity_over("1", "2", "litre");

    let changed = station
        .change(
            TART,
            &id(FIRST_CREATED),
            json!({ "quantity": typed("0,5", "litre"), "note": null }),
        )
        .await;
    let noted = station
        .change(TART, &id(SECOND_CREATED), json!({ "note": "à part" }))
        .await
        .expect("the note");
    let entries = station.entry_count();
    let unchanged = station.change(TART, &id(FIRST_CREATED), json!({})).await;

    let first = with(
        flour_line(FIRST_CREATED, "250", Value::Null),
        json!({ "quantity": half }),
    );
    assert_eq!(changed, Ok(first.clone()));
    assert_eq!(unchanged, Ok(first.clone()));
    assert_eq!(noted["note"], json!("à part"));
    let components = station.components_of(TART).await;
    assert_eq!(
        (&components[0], &components[1]["note"]),
        (&first, &json!("à part"))
    );
    assert_eq!(station.entry_count(), entries);
    let writes = station.writes();
    let changed_by_the_person = |component: u128, fields: Vec<Value>| Write {
        actor: ActorKind::Person,
        object_kind: "recipe-component".to_string(),
        object_id: id(component),
        action: ChangeAction::Changed,
        fields,
    };
    assert_eq!(
        writes[writes.len() - 2..],
        [
            changed_by_the_person(
                FIRST_CREATED,
                vec![
                    json!({ "name": "quantity", "before": quantity("250", "gram"), "after": half }),
                    json!({ "name": "note", "before": "pour les moules", "after": null }),
                ]
            ),
            changed_by_the_person(
                SECOND_CREATED,
                vec![json!({ "name": "note", "before": null, "after": "à part" })]
            ),
        ]
    );
}

#[tokio::test]
async fn cpt_07_1_ac5_changes_the_quantity_alone_of_a_component_that_has_a_note_and_journals_the_one_field()
 {
    let station = InMemory::with_a_tart().await;
    station
        .add(TART, with(of_flour(), json!({ "note": "pour les moules" })))
        .await
        .expect("the flour");
    let thirty = quantity("30", "gram");

    let changed = station
        .change(
            TART,
            &id(FIRST_CREATED),
            json!({ "quantity": typed("30", "gram") }),
        )
        .await;

    let component = flour_line(FIRST_CREATED, "30", json!("pour les moules"));
    assert_eq!(changed, Ok(component.clone()));
    assert_eq!(station.components_of(TART).await, json!([component]));
    assert_eq!(
        station.writes().last().map(|write| write.fields.clone()),
        Some(vec![
            json!({ "name": "quantity", "before": quantity("250", "gram"), "after": thirty })
        ])
    );
}

#[tokio::test]
async fn cpt_07_1_ac5_removes_a_component_which_the_recipe_no_longer_shows_while_the_others_keep_their_order_and_journals_the_values_it_had()
 {
    let station = InMemory::with_a_tart().await;
    station
        .add(TART, with(of_flour(), json!({ "note": "pour les moules" })))
        .await
        .expect("the flour");
    station
        .add(
            TART,
            json!({ "articleId": id(JAM), "quantity": typed("1", "kilogram") }),
        )
        .await
        .expect("the jam");

    let removed = station.remove(TART, &id(FIRST_CREATED)).await;
    station
        .add(TART, of_flour())
        .await
        .expect("the flour again");

    assert_eq!(removed, Ok(Value::Null));
    let components = station.components_of(TART).await;
    assert_eq!(
        (&components[0]["id"], &components[1]["id"]),
        (&json!(id(SECOND_CREATED)), &json!(id(THIRD_CREATED)))
    );
    let writes = station.writes();
    assert_eq!(
        writes[writes.len() - 2],
        Write {
            actor: ActorKind::Person,
            object_kind: "recipe-component".to_string(),
            object_id: id(FIRST_CREATED),
            action: ChangeAction::Deleted,
            fields: vec![
                json!({ "name": "recipeId", "before": id(TART) }),
                json!({ "name": "articleId", "before": id(FLOUR) }),
                json!({ "name": "nestedRecipeId", "before": null }),
                json!({ "name": "quantity", "before": quantity("250", "gram") }),
                json!({ "name": "note", "before": "pour les moules" }),
                json!({ "name": "loss", "before": null }),
                json!({ "name": "position", "before": 1 }),
            ],
        }
    );
}

#[tokio::test]
async fn answers_the_code_of_what_is_unknown_the_recipe_the_article_and_the_component_also_one_of_another_recipe()
 {
    let station = InMemory::with_a_tart().await;
    let flan = station
        .recipe(with(a_tart(), json!({ "name": "Flan exemple" })))
        .await;
    station.add_to(&flan, of_flour()).await.expect("the flour");
    let note = json!({ "note": "à part" });

    let answers = [
        station.add(UNKNOWN, of_flour()).await,
        station
            .change(UNKNOWN, &id(SECOND_CREATED), note.clone())
            .await,
        station.remove(UNKNOWN, &id(SECOND_CREATED)).await,
        station
            .add(TART, with(of_flour(), json!({ "articleId": id(UNKNOWN) })))
            .await,
        station.change(TART, &id(UNKNOWN), note.clone()).await,
        station.remove(TART, &id(UNKNOWN)).await,
        station.change(TART, &id(SECOND_CREATED), note).await,
        station.remove(TART, &id(SECOND_CREATED)).await,
    ];

    let no_such_component = |component: u128| {
        Err(refused(
            "unknown_component",
            &format!(
                "The recipe has no component with the identifier {}.",
                id(component)
            ),
        ))
    };
    assert_eq!(
        answers,
        [
            Err(unknown_recipe(UNKNOWN)),
            Err(unknown_recipe(UNKNOWN)),
            Err(unknown_recipe(UNKNOWN)),
            Err(refused(
                "unknown_article",
                &format!("No article has the identifier {}.", id(UNKNOWN))
            )),
            no_such_component(UNKNOWN),
            no_such_component(UNKNOWN),
            no_such_component(SECOND_CREATED),
            no_such_component(SECOND_CREATED),
        ]
    );
    let flan_read = station.read(&flan).await;
    assert_eq!(
        (
            &flan_read["components"][0]["id"],
            &flan_read["components"][0]["note"]
        ),
        (&json!(id(SECOND_CREATED)), &Value::Null)
    );
}

/// The example pastry, which yields 1,2 kg: the identifier 5.
async fn a_tart_and_a_pastry() -> InMemory {
    let station = InMemory::with_a_tart().await;
    station
        .recipe(json!({ "name": "Pâte sucrée exemple", "yield": typed("1,2", "kilogram") }))
        .await;
    station
}

fn the_pastry_listed() -> Value {
    json!({
        "id": id(FIRST_CREATED),
        "name": "Pâte sucrée exemple",
        "yield": quantity_over("6", "5", "kilogram"),
        "yieldNoun": null,
        "icon": "pot-pate",
    })
}

fn of_pastry() -> Value {
    json!({ "recipeId": id(FIRST_CREATED), "quantity": typed("300", "gram") })
}

#[tokio::test]
async fn cpt_07_2_ac1_and_cpt_07_21_ac4_adds_a_recipe_whose_yield_is_a_mass_answers_the_component_with_that_recipe_keeps_it_last_and_journals_it_by_the_person_at_the_station()
 {
    let station = a_tart_and_a_pastry().await;
    station.add(TART, of_flour()).await.expect("the flour");

    let added = station
        .add(TART, with(of_pastry(), json!({ "note": "abaisse" })))
        .await;

    let of_the_pastry = json!({
        "id": id(THIRD_CREATED),
        "kind": "recipe",
        "recipe": the_pastry_listed(),
        "quantity": quantity("300", "gram"),
        "note": "abaisse",
        "onDemand": false,
    });
    assert_eq!(added, Ok(of_the_pastry.clone()));
    assert_eq!(
        station.read(&id(TART)).await,
        with(
            with(
                with(the_tart_read(), unweighed()),
                json!({
                    "id": id(TART),
                    "categoryId": null,
                    "components": [flour_line(SECOND_CREATED, "250", Value::Null), of_the_pastry],
                })
            ),
            without_steps()
        )
    );
    assert_eq!(
        station.writes().last(),
        Some(&Write {
            actor: ActorKind::Person,
            object_kind: "recipe-component".to_string(),
            object_id: id(THIRD_CREATED),
            action: ChangeAction::Created,
            fields: vec![
                json!({ "name": "recipeId", "after": id(TART) }),
                json!({ "name": "articleId", "after": null }),
                json!({ "name": "nestedRecipeId", "after": id(FIRST_CREATED) }),
                json!({ "name": "quantity", "after": quantity("300", "gram") }),
                json!({ "name": "note", "after": "abaisse" }),
                json!({ "name": "loss", "after": null }),
                json!({ "name": "position", "after": 2 }),
            ],
        })
    );
}

#[tokio::test]
async fn reads_in_lower_case_the_identifiers_of_a_recipe_and_of_a_nested_recipe_written_in_upper_case_and_journals_the_nested_recipe_in_lower_case()
 {
    let (pastry, tart, component) = (
        "00000000-0000-4000-8000-0000000000ea",
        "00000000-0000-4000-8000-0000000000eb",
        "00000000-0000-4000-8000-00000000007c",
    );
    let station = InMemory::with_ids(Box::new(TheseIds::of(&[pastry, tart, component])));
    station
        .recipe(json!({ "name": "Pâte sucrée exemple", "yield": typed("1,2", "kilogram") }))
        .await;
    station.recipe(a_tart()).await;

    let added = station
        .add_to(
            &tart.to_uppercase(),
            with(of_pastry(), json!({ "recipeId": pastry.to_uppercase() })),
        )
        .await
        .expect("the component");

    assert_eq!(
        (&added["id"], &added["kind"], &added["recipe"]["id"]),
        (&json!(component), &json!("recipe"), &json!(pastry))
    );
    let fields = station.writes().last().cloned().expect("the entry").fields;
    assert!(fields.contains(&json!({ "name": "nestedRecipeId", "after": pastry })));
}

#[tokio::test]
async fn cpt_07_21_ac3_refuses_an_addition_that_names_both_an_article_and_a_recipe_or_neither_or_a_loss_with_a_recipe_before_the_quantity_is_judged_and_keeps_and_journals_nothing()
 {
    let station = a_tart_and_a_pastry().await;
    let entries = station.entry_count();
    let twenty = json!({ "loss": "20" });
    let both = with(of_flour(), json!({ "recipeId": id(FIRST_CREATED) }));
    let cases = [
        (
            "an article and a recipe both",
            both.clone(),
            invalid("articleId", NOT_ONE_OF_THE_TWO),
        ),
        (
            "an article and a recipe both, with a loss, judged as both before the loss",
            with(both.clone(), twenty.clone()),
            invalid("articleId", NOT_ONE_OF_THE_TWO),
        ),
        (
            "a nested recipe with a loss and a quantity of zero, the shape of the body judged before the work",
            with(
                with(of_pastry(), json!({ "quantity": typed("0", "gram") })),
                twenty.clone(),
            ),
            invalid("loss", LOSS_ON_A_RECIPE),
        ),
        (
            "neither an article nor a recipe",
            json!({ "quantity": typed("250", "gram") }),
            invalid("articleId", NOT_ONE_OF_THE_TWO),
        ),
        (
            "a quantity of another dimension than the yield of the nested recipe, which is named",
            with(
                of_pastry(),
                json!({ "quantity": typed("300", "millilitre") }),
            ),
            invalid(
                "quantity",
                "The quantity of the recipe \"Pâte sucrée exemple\" is a mass, as its yield, which is in kilogram: it was given in millilitre.",
            ),
        ),
        (
            "a quantity of zero of a nested recipe",
            with(of_pastry(), json!({ "quantity": typed("0", "gram") })),
            refused_as(
                "quantity",
                "not_above_zero",
                "The quantity of a component is above zero, such as 250 g.",
            ),
        ),
        (
            "an article and a recipe no one has both, judged as both before the recipe is",
            with(
                both.clone(),
                json!({ "recipeId": id(UNKNOWN), "quantity": typed("0", "gram") }),
            ),
            invalid("articleId", NOT_ONE_OF_THE_TWO),
        ),
        (
            "a loss with a recipe no one has, judged before the recipe is",
            with(
                with(of_pastry(), json!({ "recipeId": id(UNKNOWN) })),
                twenty,
            ),
            invalid("loss", LOSS_ON_A_RECIPE),
        ),
    ];

    for (what, body, refusal) in cases {
        assert_eq!(station.add(TART, body).await, Err(refusal), "{what}");
    }
    assert_eq!(station.components_of(TART).await, json!([]));
    assert_eq!(station.entry_count(), entries);
}

#[tokio::test]
async fn changes_the_quantity_of_a_nested_recipe_to_another_unit_of_the_dimension_of_its_yield_and_refuses_a_quantity_of_another_dimension()
 {
    let station = a_tart_and_a_pastry().await;
    station
        .add(TART, with(of_pastry(), json!({ "note": "abaisse" })))
        .await
        .expect("the pastry");
    let in_kilograms = quantity("300", "kilogram");

    let changed = station
        .change(
            TART,
            &id(SECOND_CREATED),
            json!({ "quantity": typed("300", "kilogram") }),
        )
        .await;
    let refused_change = station
        .change(
            TART,
            &id(SECOND_CREATED),
            json!({ "quantity": typed("3", "piece") }),
        )
        .await;

    let kept = json!({
        "id": id(SECOND_CREATED),
        "kind": "recipe",
        "recipe": the_pastry_listed(),
        "quantity": in_kilograms,
        "note": "abaisse",
        "onDemand": false,
    });
    assert_eq!(changed, Ok(kept.clone()));
    assert_eq!(
        refused_change,
        Err(invalid(
            "quantity",
            "The quantity of the recipe \"Pâte sucrée exemple\" is a mass, as its yield, which is in kilogram: it was given in piece."
        ))
    );
    assert_eq!(station.components_of(TART).await, json!([kept]));
}

#[tokio::test]
async fn cpt_07_2_ac2_and_cpt_07_21_ac2_refuses_a_recipe_that_would_contain_itself_with_the_path_each_step_by_its_identifier_and_its_name_and_keeps_and_journals_nothing()
 {
    let station = a_tart_and_a_pastry().await;
    let syrup = station
        .recipe(json!({ "name": "Sirop exemple", "yield": typed("1", "litre") }))
        .await;
    let pastry = id(FIRST_CREATED);
    station.add(TART, of_pastry()).await.expect("the pastry");
    station
        .add_to(
            &pastry,
            json!({ "recipeId": syrup, "quantity": typed("50", "millilitre") }),
        )
        .await
        .expect("the syrup");
    let entries = station.entry_count();
    let of_the_tart = json!({ "recipeId": id(TART), "quantity": typed("1", "piece") });

    let refusals = [
        station.add_to(&pastry, of_the_tart.clone()).await,
        station.add_to(&syrup, of_the_tart.clone()).await,
        station.add(TART, of_the_tart).await,
    ];

    let tart = json!({ "id": id(TART), "name": "Tarte exemple" });
    let the_pastry = json!({ "id": pastry, "name": "Pâte sucrée exemple" });
    let the_syrup = json!({ "id": syrup, "name": "Sirop exemple" });
    let would_contain_itself = |message: &str, path: Vec<&Value>| {
        Err(json!({
            "kind": "recipe_would_contain_itself",
            "message": message,
            "data": { "path": path },
        }))
    };
    assert_eq!(
        refusals,
        [
            would_contain_itself(
                "The recipe \"Pâte sucrée exemple\" would contain itself: \"Pâte sucrée exemple\" would hold \"Tarte exemple\", which holds \"Pâte sucrée exemple\".",
                vec![&the_pastry, &tart, &the_pastry],
            ),
            would_contain_itself(
                "The recipe \"Sirop exemple\" would contain itself: \"Sirop exemple\" would hold \"Tarte exemple\", which holds \"Pâte sucrée exemple\", which holds \"Sirop exemple\".",
                vec![&the_syrup, &tart, &the_pastry, &the_syrup],
            ),
            would_contain_itself(
                "The recipe \"Tarte exemple\" would contain itself: \"Tarte exemple\" would hold \"Tarte exemple\".",
                vec![&tart, &tart],
            ),
        ]
    );
    assert_eq!(station.read(&syrup).await["components"], json!([]));
    assert_eq!(station.entry_count(), entries);
}

#[tokio::test]
async fn answers_the_code_of_an_unknown_recipe_to_a_nested_recipe_no_one_has_and_to_one_added_to_a_recipe_no_one_has()
 {
    let station = a_tart_and_a_pastry().await;

    let answers = [
        station
            .add(TART, with(of_pastry(), json!({ "recipeId": id(UNKNOWN) })))
            .await,
        station.add(UNKNOWN, of_pastry()).await,
    ];

    assert_eq!(
        answers,
        [Err(unknown_recipe(UNKNOWN)), Err(unknown_recipe(UNKNOWN))]
    );
    let read = station
        .call(read_recipe_inner(&station.ports(), id_of(&id(TART))))
        .await
        .expect("the tart");
    assert_eq!(read["components"], json!([]));
}

/// What a line of the page shows of a quantity: its value written, its unit, its word, and whether
/// minus can take a nudge from it.
fn shown(value: &str, unit: &str, word: &str, can_nudge_down: bool) -> Value {
    json!([{ "value": value, "unit": unit, "unitShown": word }, can_nudge_down])
}

fn shown_of(line: &Value) -> Value {
    json!([line["quantity"], line["canNudgeDown"]])
}

#[tokio::test]
async fn cpt_23_8_ac1_nudges_600_g_0_3_kg_20_ml_and_1_piece_down_and_up_as_the_buttons_did_and_refuses_the_nudge_down_of_the_piece_which_the_read_says()
 {
    let station = InMemory::with_a_tart().await;
    let of = |article: u128, value: &str, unit: &str| json!({ "articleId": id(article), "quantity": typed(value, unit) });
    let (grams, kilograms, millilitres, pieces) =
        (FIRST_CREATED, SECOND_CREATED, THIRD_CREATED, FOURTH_CREATED);
    for addition in [
        of(FLOUR, "600", "gram"),
        of(JAM, "0,3", "kilogram"),
        of(FLOUR, "20", "millilitre"),
        of(FLOUR, "1", "piece"),
    ] {
        station.add(TART, addition).await.expect("a line");
    }
    let read = station.lines_of(TART).await;
    let entries = station.entry_count();

    let mut moved = Vec::new();
    for line in [grams, kilograms, millilitres] {
        let down = station.nudge(TART, line, QuantityNudge::Down).await;
        let up = station.nudge(TART, line, QuantityNudge::Up).await;
        moved.push([down, up].map(|answer| shown_of(&answer.expect("a nudge"))));
    }
    let piece_down = station.nudge(TART, pieces, QuantityNudge::Down).await;
    let after_the_refusal = station.entry_count();
    let piece_up = station.nudge(TART, pieces, QuantityNudge::Up).await;

    // As the page reads them before any nudge: the piece alone cannot take a nudge down.
    assert_eq!(
        (0..4)
            .map(|place| shown_of(&read[place]))
            .collect::<Vec<_>>(),
        [
            shown("600", "gram", "g", true),
            shown("0,3", "kilogram", "kg", true),
            shown("20", "millilitre", "ml", true),
            shown("1", "piece", "pi\u{E8}ce", false),
        ]
    );
    // 10 g under 1 000 g, a hundredth of a kilogram under 1 kg and 1 ml under 100 ml, down then
    // up: what minus and plus asked for.
    assert_eq!(
        moved,
        [
            [
                shown("590", "gram", "g", true),
                shown("600", "gram", "g", true),
            ],
            [
                shown("0,29", "kilogram", "kg", true),
                shown("0,3", "kilogram", "kg", true),
            ],
            [
                shown("19", "millilitre", "ml", true),
                shown("20", "millilitre", "ml", true),
            ],
        ]
    );
    assert_eq!(
        piece_down,
        Err(invalid(
            "quantity",
            "The quantity of a component is above zero, such as 250 g."
        ))
    );
    assert_eq!(after_the_refusal, entries + 6);
    assert_eq!(
        piece_up.map(|line| shown_of(&line)),
        Ok(shown("2", "piece", "pi\u{E8}ces", true))
    );
    // Each nudge is a change of the quantity, journaled with its values before and after.
    let writes = station.writes();
    assert_eq!(
        (writes.len(), &writes[writes.len() - 1]),
        (
            entries + 7,
            &Write {
                actor: ActorKind::Person,
                object_kind: "recipe-component".to_string(),
                object_id: id(pieces),
                action: ChangeAction::Changed,
                fields: vec![json!({
                    "name": "quantity",
                    "before": quantity("1", "piece"),
                    "after": quantity("2", "piece"),
                })],
            }
        )
    );
}

#[tokio::test]
async fn cpt_23_8_ac1_two_nudges_one_after_the_other_make_two_nudges_each_from_the_quantity_the_one_before_kept()
 {
    let station = InMemory::with_a_tart().await;
    station.add(TART, of_flour()).await.expect("the flour");

    let first = station.nudge(TART, FIRST_CREATED, QuantityNudge::Up).await;
    let second = station.nudge(TART, FIRST_CREATED, QuantityNudge::Up).await;

    assert_eq!(
        [first, second].map(|answer| answer.map(|line| line["quantity"]["value"].clone())),
        [Ok(json!("260")), Ok(json!("270"))]
    );
    assert_eq!(
        shown_of(&station.lines_of(TART).await[0]),
        shown("270", "gram", "g", true)
    );
}

#[tokio::test]
async fn cpt_23_8_ac1_answers_a_line_added_or_changed_as_the_page_shows_it_and_refuses_a_nudge_of_a_component_or_a_recipe_no_one_has()
 {
    let station = InMemory::with_a_tart().await;

    let added = station
        .call(add_component_on_its_page_inner(
            &station.ports(),
            id_of(&id(TART)),
            arguments(with(of_flour(), json!({ "loss": "12,5" }))),
        ))
        .await;
    let changed = station
        .call(change_component_on_its_page_inner(
            &station.ports(),
            id_of(&id(TART)),
            id_of(&id(FIRST_CREATED)),
            arguments(json!({ "quantity": typed("1,5", "piece"), "note": "zestes" })),
        ))
        .await;
    let no_component = station.nudge(TART, UNKNOWN, QuantityNudge::Up).await;
    let no_recipe = station
        .nudge(UNKNOWN, FIRST_CREATED, QuantityNudge::Down)
        .await;

    let line = |value: &str, unit: &str, word: &str, note: Value| {
        json!({
            "id": id(FIRST_CREATED),
            "kind": "ingredient",
            "ingredient": the_flour(),
            "quantity": { "value": value, "unit": unit, "unitShown": word },
            "canNudgeDown": true,
            "note": note,
            "lossValue": "12,5",
            "offerId": null,
            "variant": null,
            "onDemandShown": null,
            "type": "ingredient",
        })
    };
    assert_eq!(added, Ok(line("250", "gram", "g", Value::Null)));
    assert_eq!(
        changed,
        Ok(line("1,5", "piece", "pi\u{E8}ce", json!("zestes")))
    );
    assert_eq!(
        no_component,
        Err(refused(
            "unknown_component",
            &format!(
                "The recipe has no component with the identifier {}.",
                id(UNKNOWN)
            )
        ))
    );
    assert_eq!(no_recipe, Err(unknown_recipe(UNKNOWN)));
}

#[tokio::test]
async fn cpt_23_8_ac1_nudges_595_g_and_0_25_kg_down_keeps_minus_off_at_0_01_kg_and_nudges_the_line_of_a_nested_recipe()
 {
    let station = InMemory::with_a_tart().await;
    let of = |article: u128, value: &str, unit: &str| json!({ "articleId": id(article), "quantity": typed(value, unit) });
    for addition in [
        of(FLOUR, "595", "gram"),
        of(JAM, "0,25", "kilogram"),
        of(JAM, "0,01", "kilogram"),
    ] {
        station.add(TART, addition).await.expect("a line");
    }
    let pastry = station
        .recipe(json!({ "name": "Pâte exemple", "yield": typed("1,2", "kilogram") }))
        .await;
    let nested = station
        .component(
            &id(TART),
            json!({ "recipeId": pastry, "quantity": typed("300", "gram") }),
        )
        .await;
    let read = station.lines_of(TART).await;
    let (grams, a_quarter, a_twentieth) = (FIRST_CREATED, SECOND_CREATED, THIRD_CREATED);

    let grams_down = station.nudge(TART, grams, QuantityNudge::Down).await;
    let a_quarter_down = station.nudge(TART, a_quarter, QuantityNudge::Down).await;
    let a_twentieth_down = station.nudge(TART, a_twentieth, QuantityNudge::Down).await;
    let nested_up = station
        .call(nudge_component_quantity_inner(
            &station.ports(),
            id_of(&id(TART)),
            id_of(&nested),
            QuantityNudge::Up,
        ))
        .await;

    assert_eq!(
        (0..4)
            .map(|place| shown_of(&read[place]))
            .collect::<Vec<_>>(),
        [
            shown("595", "gram", "g", true),
            shown("0,25", "kilogram", "kg", true),
            shown("0,01", "kilogram", "kg", false),
            shown("300", "gram", "g", true),
        ]
    );
    // 10 g and a hundredth of a kilogram taken from what the line holds, not rounded to a multiple
    // of it.
    assert_eq!(
        [grams_down, a_quarter_down].map(|answer| answer.map(|line| shown_of(&line))),
        [
            Ok(shown("585", "gram", "g", true)),
            Ok(shown("0,24", "kilogram", "kg", true)),
        ]
    );
    assert_eq!(
        a_twentieth_down,
        Err(invalid(
            "quantity",
            "The quantity of a component is above zero, such as 250 g."
        ))
    );
    // The line of a nested recipe takes a nudge of its own unit, and keeps its recipe.
    let nested_up = nested_up.expect("the nested line");
    assert_eq!(shown_of(&nested_up), shown("310", "gram", "g", true));
    assert_eq!(
        [nested_up["kind"].clone(), nested_up["recipe"]["id"].clone()],
        [json!("recipe"), json!(pastry)]
    );
}

#[test]
fn cpt_23_9_ac3_checks_the_quantity_typed_in_the_adder_as_an_addition_reads_it_before_anything_is_created()
 {
    let check = |value: &str, unit: &str| {
        as_json(check_component_quantity_inner(arguments(typed(
            value, unit,
        ))))
    };

    assert_eq!(check("1,5", "kilogram"), Ok(Value::Null));
    assert_eq!(check(" 250 ", "gram"), Ok(Value::Null));
    assert_eq!(
        check("0", "gram"),
        Err(refused_as(
            "quantity",
            "not_above_zero",
            "The quantity of a component is above zero, such as 250 g."
        ))
    );
    assert_eq!(
        check("abc", "gram"),
        Err(refused_as("quantity.value", "not_a_number", NOT_A_NUMBER))
    );
    assert_eq!(
        check("", "piece"),
        Err(refused_as(
            "quantity.value",
            "empty",
            "\"\" is not a decimal number: expected one such as 9,40 or 1 250,5."
        ))
    );
}

#[tokio::test]
async fn cpt_23_9_ac2_reads_the_line_as_typed_a_quantity_that_is_no_number_a_loss_of_100_or_of_minus_1_and_a_note_of_121_characters_refused_on_their_field_and_a_loss_left_empty_removed()
 {
    let station = InMemory::with_a_tart().await;
    station
        .add(TART, with(of_flour(), json!({ "loss": "12,5" })))
        .await
        .expect("the flour");
    let line = id(FIRST_CREATED);
    let entries = station.entry_count();

    let refusals = [
        station
            .change(TART, &line, json!({ "quantity": typed("abc", "gram") }))
            .await,
        station.change(TART, &line, json!({ "loss": "100" })).await,
        station.change(TART, &line, json!({ "loss": "-1" })).await,
        station
            .change(TART, &line, json!({ "note": "a".repeat(121) }))
            .await,
    ];
    let kept = station.entry_count();
    let emptied = station.change(TART, &line, json!({ "loss": "  " })).await;

    assert_eq!(
        refusals,
        [
            Err(refused_as("quantity.value", "not_a_number", NOT_A_NUMBER)),
            Err(refused_as("loss", "not_below_a_hundred", LOSS_RULE)),
            Err(refused_as("loss", "below_zero", LOSS_RULE)),
            Err(refused_as(
                "note",
                "too_long",
                "The note of a component has more than 120 characters."
            )),
        ]
    );
    assert_eq!(kept, entries);
    assert_eq!(emptied, Ok(flour_line(FIRST_CREATED, "250", Value::Null)));
    assert_eq!(
        station.components_of(TART).await,
        json!([flour_line(FIRST_CREATED, "250", Value::Null)])
    );
}

#[tokio::test]
async fn cpt_23_9_refuses_a_line_on_its_first_field_a_note_then_a_loss_before_the_quantity() {
    let station = InMemory::with_a_tart().await;
    station.add(TART, of_flour()).await.expect("the flour");
    let line = id(FIRST_CREATED);
    let entries = station.entry_count();
    let too_long = "The note of a component has more than 120 characters.";

    let refusals = [
        station
            .add(
                TART,
                with(
                    of_flour(),
                    json!({ "quantity": typed("", "gram"), "note": "a".repeat(121) }),
                ),
            )
            .await,
        station
            .change(
                TART,
                &line,
                json!({ "quantity": typed("  ", "gram"), "note": "a".repeat(121) }),
            )
            .await,
        station
            .change(
                TART,
                &line,
                json!({ "quantity": typed("abc", "gram"), "loss": "100" }),
            )
            .await,
        station
            .change(
                TART,
                &line,
                json!({ "quantity": typed("0", "gram"), "loss": "100" }),
            )
            .await,
    ];

    assert_eq!(
        refusals,
        [
            Err(refused_as("note", "too_long", too_long)),
            Err(refused_as("note", "too_long", too_long)),
            Err(refused_as("loss", "not_below_a_hundred", LOSS_RULE)),
            Err(refused_as("loss", "not_below_a_hundred", LOSS_RULE)),
        ]
    );
    assert_eq!(station.entry_count(), entries);
}

#[tokio::test]
async fn a_nudge_follows_the_size_of_the_value_it_moves_from_and_one_with_the_option_key_is_the_finest_of_its_unit()
 {
    let station = InMemory::with_a_tart().await;
    let of =
        |value: &str, unit: &str| json!({ "articleId": id(FLOUR), "quantity": typed(value, unit) });
    let cases = [
        ("99", "gram", QuantityNudge::Up, "100"),
        ("100", "gram", QuantityNudge::Down, "90"),
        ("999", "gram", QuantityNudge::Up, "1\u{202F}009"),
        ("1000", "gram", QuantityNudge::Down, "900"),
        ("1000", "gram", QuantityNudge::FineDown, "999"),
        ("250", "millilitre", QuantityNudge::FineUp, "251"),
        ("0,99", "kilogram", QuantityNudge::Up, "1"),
        ("1", "kilogram", QuantityNudge::Down, "0,9"),
        ("1,5", "litre", QuantityNudge::FineUp, "1,51"),
        ("3", "piece", QuantityNudge::FineDown, "2"),
    ];
    let mut moved = Vec::new();
    for (value, unit, nudge, _) in &cases {
        let line = station.add(TART, of(value, unit)).await.expect("a line");
        let id_of_the_line = line["id"].as_str().expect("an id").to_string();
        let answer = station
            .call(nudge_component_quantity_inner(
                &station.ports(),
                id_of(&id(TART)),
                id_of(&id_of_the_line),
                *nudge,
            ))
            .await
            .expect("a nudge");
        moved.push(answer["quantity"]["value"].clone());
    }

    assert_eq!(moved, cases.map(|(_, _, _, nudged)| json!(nudged)).to_vec());
}
