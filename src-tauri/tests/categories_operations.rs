//! The operations of the categories of recipes in memory (`list_categories_inner`,
//! `create_category_inner`, `change_category_inner`, `move_category_inner`,
//! `list_recipes_by_category_inner`, and a recipe put in a category by `change_recipe_inner`), each
//! case of the route tests of the TypeScript (removed in CPT-07.27) that is not about HTTP, on the
//! ports the route tests kept in memory. A refusal is the typed error the command answers; what the
//! types of the bindings refuse is unreadable arguments, refused before any operation runs. Every
//! write is by the person at the station.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod recipes_support;

use comptoir_journal::{ActorKind, ChangeAction};
use comptoir_lib::commands::{
    change_category_inner, change_recipe_inner, create_category_inner, list_categories_inner,
    list_recipes_by_category_inner, list_recipes_inner, move_category_inner,
    read_recipe_on_its_page_inner,
};
use comptoir_lib::contract::{CategoryChange, CategoryCreation, CategoryMove, RecipeChange};
use recipes_support::{
    InMemory, TheseIds, Write, a_tart, arguments, id_of, invalid, json_of, quantity, refused,
    refused_as, typed, unreadable, with,
};
use serde_json::{Value, json};

const TARTS: &str = "00000000-0000-4000-8000-0000000000a1";
const BASES: &str = "00000000-0000-4000-8000-0000000000a2";
const BISCUITS: &str = "00000000-0000-4000-8000-0000000000a3";
const CREAM: &str = "00000000-0000-4000-8000-0000000000e2";
const CREATED: &str = "00000000-0000-4000-8000-0000000000a4";
const UNKNOWN: &str = "00000000-0000-4000-8000-0000000000b9";

/// The example category a test creates.
fn a_category() -> Value {
    json!({ "name": "Choux exemple", "colour": "rose", "icon": "croissant" })
}

fn tarts() -> Value {
    json!({ "id": TARTS, "name": "Tartes exemple", "colour": "gold", "icon": "citrus" })
}

fn bases() -> Value {
    json!({ "id": BASES, "name": "Bases exemple", "colour": "lavender", "icon": "layers" })
}

fn biscuits() -> Value {
    json!({ "id": BISCUITS, "name": "Biscuits exemple", "colour": "amber", "icon": "cookie" })
}

impl InMemory {
    async fn create(&self, body: Value) -> Result<Value, Value> {
        self.call(create_category_inner(&self.ports(), arguments(body)))
            .await
    }

    async fn change(&self, category: &str, body: Value) -> Result<Value, Value> {
        self.call(change_category_inner(
            &self.ports(),
            id_of(category),
            arguments(body),
        ))
        .await
    }

    async fn move_to(&self, category: &str, position: i32) -> Result<Value, Value> {
        self.call(move_category_inner(
            &self.ports(),
            id_of(category),
            arguments(json!({ "position": position })),
        ))
        .await
    }

    async fn change_the_recipe(&self, recipe: &str, body: Value) -> Result<Value, Value> {
        self.call(change_recipe_inner(
            &self.ports(),
            id_of(recipe),
            arguments(body),
        ))
        .await
    }

    async fn categories(&self) -> Value {
        json_of(
            list_categories_inner(&self.ports())
                .await
                .expect("the categories"),
        )
    }

    /// The identifiers of every category, in their order.
    async fn order(&self) -> Vec<String> {
        self.categories().await["categories"]
            .as_array()
            .expect("the categories")
            .iter()
            .map(|category| category["id"].as_str().expect("an identifier").to_string())
            .collect()
    }

    async fn by_category(&self) -> Value {
        json_of(
            list_recipes_by_category_inner(&self.ports())
                .await
                .expect("the recipes by category"),
        )
    }
}

/// Three example categories, in this order: tarts, bases, biscuits, then the example cream, a
/// recipe in none. What a test creates next gets the identifier a4, then a5 and so on.
async fn with_three_categories() -> InMemory {
    let later: Vec<String> = (0xa5..0xb0)
        .map(|last| format!("00000000-0000-4000-8000-0000000000{last:x}"))
        .collect();
    let mut ids = vec![TARTS, BASES, BISCUITS, CREAM, CREATED];
    ids.extend(later.iter().map(String::as_str));
    let station = InMemory::with_ids(Box::new(TheseIds::of(&ids)));
    for category in [tarts(), bases(), biscuits()] {
        let mut body = category;
        body.as_object_mut().expect("an object").remove("id");
        station.create(body).await.expect("the category");
    }
    let cream = with(
        a_tart(),
        json!({ "name": "Crème exemple", "yield": typed("8", "piece") }),
    );
    assert_eq!(station.recipe(cream).await, CREAM);
    station
}

#[test]
fn cpt_07_4_ac1_refuses_before_any_operation_a_creation_the_types_of_the_bindings_refuse_a_wrong_colour_before_a_blank_name_included()
 {
    let without = |key: &str| {
        let mut body = a_category();
        body.as_object_mut().expect("an object").remove(key);
        body
    };
    let refused = [
        (
            "a property the route does not know",
            with(a_category(), json!({ "position": 1 })),
        ),
        ("no name", without("name")),
        ("no colour", without("colour")),
        (
            "a colour outside the set",
            with(a_category(), json!({ "colour": "plum" })),
        ),
        (
            "a colour in another letter case",
            with(a_category(), json!({ "colour": "ROSE" })),
        ),
        (
            "an icon that is not a text",
            with(a_category(), json!({ "icon": 7 })),
        ),
        (
            "a wrong colour beside a blank name",
            with(a_category(), json!({ "name": "  ", "colour": "plum" })),
        ),
    ];

    for (what, body) in refused {
        assert!(unreadable::<CategoryCreation>(body), "{what}");
    }
}

#[test]
fn refuses_before_any_operation_a_change_a_move_and_a_category_of_a_recipe_the_types_of_the_bindings_refuse()
 {
    let changes = [
        ("a colour outside its set", json!({ "colour": "plum" })),
        ("a place, which a move gives", json!({ "position": 1 })),
        ("a name given as null", json!({ "name": null })),
    ];
    let moves = [
        ("no place", json!({})),
        ("a place that is not whole", json!({ "position": 1.5 })),
        ("a place written as a text", json!({ "position": "1" })),
        (
            "a property the route does not know",
            json!({ "position": 1, "name": "Bases exemple" }),
        ),
    ];

    for (what, body) in changes {
        assert!(unreadable::<CategoryChange>(body), "{what}");
    }
    for (what, body) in moves {
        assert!(unreadable::<CategoryMove>(body), "{what}");
    }
    assert!(
        unreadable::<RecipeChange>(json!({ "categoryId": "bases" })),
        "CPT-07.4 AC2: a category of a recipe that is not an identifier"
    );
}

#[tokio::test]
async fn cpt_07_4_ac1_refuses_a_name_longer_than_the_route_read_and_a_blank_name_with_the_reason_of_the_domain_and_keeps_nothing()
 {
    let station = with_three_categories().await;
    let entries = station.entry_count();

    let too_long = station
        .create(with(a_category(), json!({ "name": "a".repeat(201) })))
        .await;
    let blank = station
        .create(with(a_category(), json!({ "name": "  " })))
        .await;

    assert_eq!(
        too_long,
        Err(refused_as(
            "name",
            "too_long",
            "Too big: expected string to have <=200 characters."
        ))
    );
    assert_eq!(
        blank,
        Err(refused_as(
            "name",
            "empty",
            "The name of a category is empty: expected 1 to 120 characters."
        ))
    );
    assert_eq!(station.order().await, [TARTS, BASES, BISCUITS]);
    assert_eq!(station.entry_count(), entries);
}

#[tokio::test]
async fn cpt_07_4_ac4_refuses_a_place_below_the_first_as_the_route_did_and_a_place_after_the_last_with_the_reason_of_the_domain_and_accepts_the_last()
 {
    let station = with_three_categories().await;

    let of_zero = station.move_to(BISCUITS, 0).await;
    let of_zero_for_none = station.move_to(UNKNOWN, 0).await;
    let after_the_last = station.move_to(TARTS, 4).await;
    assert_eq!(station.order().await, [TARTS, BASES, BISCUITS]);
    let last = station.move_to(TARTS, 3).await;

    let too_small = invalid("position", "Too small: expected number to be >=1.");
    assert_eq!(of_zero, Err(too_small.clone()));
    assert_eq!(of_zero_for_none, Err(too_small));
    assert_eq!(
        after_the_last,
        Err(invalid(
            "position",
            "The position of a category is a whole number from 1 to 3, the number of categories."
        ))
    );
    assert!(last.is_ok());
    assert_eq!(station.order().await, [BASES, BISCUITS, TARTS]);
}

#[tokio::test]
async fn cpt_07_4_ac1_creates_a_category_last_answers_it_lists_it_and_journals_it_by_the_person_at_the_station()
 {
    let station = with_three_categories().await;

    let created = station.create(a_category()).await;

    assert_eq!(created, Ok(with(json!({ "id": CREATED }), a_category())));
    assert_eq!(station.order().await, [TARTS, BASES, BISCUITS, CREATED]);
    assert_eq!(
        station.writes().pop(),
        Some(Write {
            actor: ActorKind::Person,
            object_kind: "category".to_string(),
            object_id: CREATED.to_string(),
            action: ChangeAction::Created,
            fields: vec![
                json!({ "name": "name", "after": "Choux exemple" }),
                json!({ "name": "colour", "after": "rose" }),
                json!({ "name": "icon", "after": "croissant" }),
                json!({ "name": "position", "after": 4 }),
            ],
        })
    );
}

#[tokio::test]
async fn cpt_07_4_ac1_refuses_the_same_name_in_another_letter_case_with_the_category_that_has_it_in_a_creation_and_in_a_change()
 {
    let station = with_three_categories().await;
    let entries = station.entry_count();

    let creation = station
        .create(with(a_category(), json!({ "name": "BASES exemple" })))
        .await;
    let change = station
        .change(TARTS, json!({ "name": "bases EXEMPLE" }))
        .await;

    let refusal = json!({
        "kind": "category_name_already_used",
        "message": "The name is already used by the category \"Bases exemple\".",
        "data": { "category": { "id": BASES, "name": "Bases exemple" } },
    });
    assert_eq!([creation, change], [Err(refusal.clone()), Err(refusal)]);
    assert_eq!(station.categories().await["categories"][0], tarts());
    assert_eq!(station.entry_count(), entries);
}

#[tokio::test]
async fn cpt_25_8_ac1_creates_and_changes_a_category_with_one_of_the_eight_hues_and_an_icon_of_the_catalogue_and_reads_it_back()
 {
    let station = with_three_categories().await;
    let created = with(
        a_category(),
        json!({ "colour": "green", "icon": "tartelette" }),
    );

    let creation = station.create(created.clone()).await;
    let change = station
        .change(BASES, json!({ "colour": "slate", "icon": "macaron" }))
        .await;
    let blue = station.change(TARTS, json!({ "colour": "blue" })).await;

    let created = with(json!({ "id": CREATED }), created);
    let bases = with(bases(), json!({ "colour": "slate", "icon": "macaron" }));
    let tarts = with(tarts(), json!({ "colour": "blue" }));
    assert_eq!(creation, Ok(created.clone()));
    assert_eq!(change, Ok(bases.clone()));
    assert_eq!(blue, Ok(tarts.clone()));
    assert_eq!(
        station.categories().await,
        json!({ "categories": [tarts, bases, biscuits(), created] })
    );
}

#[tokio::test]
async fn cpt_25_8_ac1_refuses_an_icon_outside_the_catalogue_on_its_field_at_a_creation_and_a_change_and_keeps_nothing()
 {
    let station = with_three_categories().await;
    let entries = station.entry_count();

    let creation = station
        .create(with(a_category(), json!({ "icon": "exemple" })))
        .await;
    let change = station.change(BASES, json!({ "icon": "Macaron" })).await;

    let refusal = invalid(
        "icon",
        "The icon of a category is `layers` or a key of the catalogue of the icons.",
    );
    assert_eq!([creation, change], [Err(refusal.clone()), Err(refusal)]);
    assert_eq!(
        station.categories().await,
        json!({ "categories": [tarts(), bases(), biscuits()] })
    );
    assert_eq!(station.entry_count(), entries);
}

#[tokio::test]
async fn sets_the_icon_of_a_category_alone_keeping_its_name_its_colour_and_its_place_and_reads_its_identifier_in_any_letter_case()
 {
    let station = with_three_categories().await;

    let changed = station
        .change(&BASES.to_uppercase(), json!({ "icon": "egg" }))
        .await;

    let with_an_egg = with(bases(), json!({ "icon": "egg" }));
    assert_eq!(changed, Ok(with_an_egg.clone()));
    assert_eq!(
        station.categories().await,
        json!({ "categories": [tarts(), with_an_egg, biscuits()] })
    );
}

#[tokio::test]
async fn answers_the_code_unknown_category_to_a_change_and_a_move_of_a_category_no_one_has() {
    let station = with_three_categories().await;
    let entries = station.entry_count();

    let change = station.change(UNKNOWN, json!({ "icon": "egg" })).await;
    let moved = station.move_to(UNKNOWN, 1).await;

    let unknown = refused(
        "unknown_category",
        &format!("No category has the identifier {UNKNOWN}."),
    );
    assert_eq!([change, moved], [Err(unknown.clone()), Err(unknown)]);
    assert_eq!(station.entry_count(), entries);
}

#[tokio::test]
async fn cpt_07_4_ac4_and_cpt_07_22_ac3_moves_the_third_category_first_answers_every_category_in_the_new_order_and_journals_one_entry_per_category_whose_place_changed_by_the_person_at_the_station()
 {
    let station = with_three_categories().await;
    let entries = station.entry_count();

    let moved = station.move_to(BISCUITS, 1).await;

    assert_eq!(
        moved,
        Ok(json!({ "categories": [biscuits(), tarts(), bases()] }))
    );
    assert_eq!(station.order().await, [BISCUITS, TARTS, BASES]);
    let place = |category: &str, before: i64, after: i64| Write {
        actor: ActorKind::Person,
        object_kind: "category".to_string(),
        object_id: category.to_string(),
        action: ChangeAction::Changed,
        fields: vec![json!({ "name": "position", "before": before, "after": after })],
    };
    let mut written = station.writes()[entries..].to_vec();
    written.sort_by(|first, second| first.object_id.cmp(&second.object_id));
    assert_eq!(
        written,
        [
            place(TARTS, 1, 2),
            place(BASES, 2, 3),
            place(BISCUITS, 3, 1)
        ]
    );
}

#[tokio::test]
async fn cpt_07_22_ac3_a_move_journals_only_the_categories_whose_place_changed_and_a_move_to_its_own_place_journals_nothing()
 {
    let station = with_three_categories().await;
    station.create(a_category()).await.expect("the fourth");
    let entries = station.entry_count();

    let moved = station.move_to(BASES, 3).await;
    let in_place = station.move_to(BASES, 3).await;

    assert_eq!(
        moved.map(|answer| answer["categories"]
            .as_array()
            .expect("the categories")
            .iter()
            .map(|category| category["id"].clone())
            .collect::<Vec<_>>()),
        Ok(vec![
            json!(TARTS),
            json!(BISCUITS),
            json!(BASES),
            json!(CREATED)
        ])
    );
    assert_eq!(
        in_place.map(|answer| answer["categories"][2]["id"].clone()),
        Ok(json!(BASES))
    );
    let mut moved: Vec<(String, Vec<Value>)> = station.writes()[entries..]
        .iter()
        .map(|write| (write.object_id.clone(), write.fields.clone()))
        .collect();
    moved.sort_by(|first, second| first.0.cmp(&second.0));
    assert_eq!(
        moved,
        [
            (
                BASES.to_string(),
                vec![json!({ "name": "position", "before": 2, "after": 3 })]
            ),
            (
                BISCUITS.to_string(),
                vec![json!({ "name": "position", "before": 3, "after": 2 })]
            ),
        ]
    );
}

#[tokio::test]
async fn cpt_07_4_ac2_puts_a_recipe_in_a_category_given_in_upper_case_answers_and_reads_it_with_that_category_lists_it_under_it_then_takes_it_out_with_null()
 {
    let station = with_three_categories().await;

    let put = station
        .change_the_recipe(CREAM, json!({ "categoryId": BASES.to_uppercase() }))
        .await
        .expect("the recipe put in the category");
    let read = station.read(CREAM).await;
    let listed = json_of(
        list_recipes_inner(&station.ports())
            .await
            .expect("the recipes"),
    );
    let by_category = station.by_category().await;
    station
        .change_the_recipe(CREAM, json!({ "categoryId": null }))
        .await
        .expect("the recipe taken out");
    let out = station.by_category().await;

    assert_eq!(
        (&put["id"], &put["categoryId"]),
        (&json!(CREAM), &json!(BASES))
    );
    assert_eq!(read["categoryId"], json!(BASES));
    assert_eq!(listed["recipes"][0]["categoryId"], json!(BASES));
    let cream = json!({
        "id": CREAM,
        "name": "Crème exemple",
        "yield": quantity("8", "piece"),
        "yieldNoun": "parts",
        "categoryId": BASES,
        "icon": "creme",
    });
    assert_eq!(
        by_category,
        json!({
            "categories": [
                with(tarts(), json!({ "recipes": [] })),
                with(bases(), json!({ "recipes": [cream.clone()] })),
                with(biscuits(), json!({ "recipes": [] })),
            ],
            "withoutCategory": [],
        })
    );
    assert_eq!(
        out,
        json!({
            "categories": [
                with(tarts(), json!({ "recipes": [] })),
                with(bases(), json!({ "recipes": [] })),
                with(biscuits(), json!({ "recipes": [] })),
            ],
            "withoutCategory": [with(cream, json!({ "categoryId": null }))],
        })
    );
}

#[tokio::test]
async fn lists_the_recipes_of_a_category_and_those_in_none_by_their_names_whatever_the_case_of_their_letters_after_the_categories_in_their_order()
 {
    let station = with_three_categories().await;
    let recipe = |name: &str| with(a_tart(), json!({ "name": name }));
    // Each pair sorts the other way by the codes of its letters: an upper case before any lower.
    let pastry = station.recipe(recipe("Pâte exemple")).await;
    let biscuit = station.recipe(recipe("biscuit exemple")).await;
    let base = station.recipe(recipe("base exemple")).await;
    for put in [&pastry, &base] {
        station
            .change_the_recipe(put, json!({ "categoryId": BASES }))
            .await
            .expect("the recipe put in bases");
    }
    station.move_to(BISCUITS, 1).await.expect("the move");

    let listed = station.by_category().await;

    let ids = |recipes: &Value| -> Vec<Value> {
        recipes
            .as_array()
            .expect("the recipes")
            .iter()
            .map(|recipe| recipe["id"].clone())
            .collect()
    };
    let categories = listed["categories"].as_array().expect("the categories");
    assert_eq!(
        categories
            .iter()
            .map(|category| (category["id"].clone(), ids(&category["recipes"])))
            .collect::<Vec<_>>(),
        [
            (json!(BISCUITS), vec![]),
            (json!(TARTS), vec![]),
            (json!(BASES), vec![json!(base), json!(pastry)]),
        ]
    );
    assert_eq!(
        ids(&listed["withoutCategory"]),
        [json!(biscuit), json!(CREAM)]
    );
}

#[tokio::test]
async fn cpt_23_9_the_line_of_a_nested_recipe_carries_the_category_of_that_recipe_which_its_badge_names_and_none_out_of_a_category()
 {
    let station = with_three_categories().await;
    let tart = station.recipe(a_tart()).await;
    station
        .change_the_recipe(CREAM, json!({ "categoryId": BASES }))
        .await
        .expect("the cream in the bases");
    let plain = station
        .recipe(json!({ "name": "Sirop exemple", "yield": typed("1", "litre") }))
        .await;
    for (nested, quantity) in [
        (CREAM, typed("1", "piece")),
        (plain.as_str(), typed("0,2", "litre")),
    ] {
        station
            .component(&tart, json!({ "recipeId": nested, "quantity": quantity }))
            .await;
    }

    let page = json_of(
        read_recipe_on_its_page_inner(&station.ports(), id_of(&tart))
            .await
            .expect("the page"),
    );

    assert_eq!(
        (
            &page["components"][0]["categoryId"],
            &page["components"][1]["categoryId"]
        ),
        (&json!(BASES), &Value::Null)
    );
}
