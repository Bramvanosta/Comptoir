//! Recipes' recipes and components on SQLite: the contract suites of the recipes and of their
//! writes (`comptoir_recipes::testing::contract`), each case on a database of its own, then what
//! holds on SQLite alone: a removal and a change of one component on two connections, the change
//! asking for the lock while the removal holds it, where PostgreSQL's case waited for a lock; the
//! rows the tables refuse; a row the domain refuses, whose read fails naming the recipe.

mod holding;
mod recipes_harness;
mod support;

use comptoir_journal::{ChangeAction, FieldChange};
use comptoir_kernel::Unit;
use comptoir_recipes::testing::contract::{articles_of, example_id};
use comptoir_recipes::{
    AddComponentPorts, AddComponentRequest, ChangeComponentOutcome, ChangeComponentPorts,
    ChangeComponentRequest, ComponentChange, ComponentId, CreateRecipePorts, CreateRecipeRequest,
    RecipeId, RecipeReading, RemoveComponentPorts, RemoveComponentRequest, YieldDescription,
    add_component, change_component, create_recipe, remove_component,
};
use comptoir_sqlite::SqliteStores;
use comptoir_sqlite::testing::{HoldingTheLock, one_after_the_other};
use holding::{journaled, recorded_objects};
use serde_json::json;
use support::{Sqlite, insert_past_the_checks, refused_with, sqlite};

mod contract {
    use super::support::Sqlite;

    mod recipes {
        use super::Sqlite;

        comptoir_recipes::recipes_contract!(Sqlite, #[tokio::test] async);
    }

    mod recipe_writes {
        use super::Sqlite;

        comptoir_recipes::recipe_writes_contract!(Sqlite, #[tokio::test] async);
    }
}

fn recipe_id(case: u32, number: u32) -> RecipeId {
    example_id('e', case, number).into()
}

fn component_id(case: u32, number: u32) -> ComponentId {
    example_id('7', case, number).into()
}

/// CPT-07.1 AC5 on PostgreSQL, "applies the removal of a component and a change of it one after
/// the other": the removal holds the lock of writing until the change, from another connection,
/// has asked for it; the change then meets no component, and the entry of the removal holds the
/// values the component had.
#[tokio::test]
async fn a_change_of_a_component_asked_while_its_removal_holds_the_lock_meets_no_component() {
    let harness = sqlite().await;
    let articles = articles_of(&harness, 13).await;
    let tart = recipe_id(13, 1);
    let ids = comptoir_journal::testing::TheseIds::new([tart.into(), component_id(13, 1).into()]);
    let creation = CreateRecipeRequest {
        name: "Tarte exemple 13".to_string(),
        r#yield: YieldDescription {
            quantity: comptoir_kernel::Quantity::of(8, Unit::Piece),
            noun: Some("parts".to_string()),
        },
        category_id: None,
        icon: None,
        actor: comptoir_recipes::testing::contract::an_actor(),
    };
    let ports = CreateRecipePorts {
        recipes: &*harness.unit,
        writes: &*harness.unit,
        ids: &ids,
    };
    let created = create_recipe(ports, creation).await.expect("the unit");
    assert!(created.is_ok(), "the tart: {created:?}");
    let ports = AddComponentPorts {
        writes: &*harness.unit,
        ingredients: &articles.ingredients,
        ids: &ids,
    };
    let adding = AddComponentRequest {
        recipe_id: tart,
        article_id: articles.flour.id,
        quantity: comptoir_kernel::Quantity::of(250, Unit::Gram),
        note: None,
        loss: None,
        offer_id: None,
        variant_id: None,
        actor: comptoir_recipes::testing::contract::an_actor(),
    };
    let added = add_component(ports, adding).await.expect("the unit");
    assert!(added.is_ok(), "the component: {added:?}");
    let component = component_id(13, 1);

    let (removal, change) = one_after_the_other(
        &harness.unit,
        async |holding: &HoldingTheLock<'_>| {
            let ports = RemoveComponentPorts { writes: holding };
            let request = RemoveComponentRequest {
                recipe_id: tart,
                component_id: component,
                actor: comptoir_recipes::testing::contract::an_actor(),
            };
            remove_component(ports, request).await
        },
        async || {
            let ports = ChangeComponentPorts {
                writes: &*harness.unit,
                ingredients: &articles.ingredients,
            };
            let request = ChangeComponentRequest {
                recipe_id: tart,
                component_id: component,
                change: ComponentChange {
                    quantity: Some(comptoir_kernel::Quantity::of(400, Unit::Gram)),
                    ..ComponentChange::default()
                },
                actor: comptoir_recipes::testing::contract::an_actor(),
            };
            change_component(ports, request).await
        },
    )
    .await;

    assert_eq!(removal.expect("the removal's unit"), Ok(()));
    let change = change.expect("the change's unit");
    assert_eq!(
        change.map(|_| ()).map_err(|refusal| refusal.outcome),
        Err(ChangeComponentOutcome::UnknownComponent)
    );
    let (tart, component_said) = (tart.to_string(), component.to_string());
    assert_eq!(
        recorded_objects(&harness).await,
        [tart, component_said.clone(), component_said.clone()],
        "the change journals nothing"
    );
    let entries = journaled(&harness, &component_said).await;
    let actions: Vec<ChangeAction> = entries.iter().map(|(action, _)| *action).collect();
    assert_eq!(actions, [ChangeAction::Created, ChangeAction::Deleted]);
    let quantity_before =
        json!({ "value": { "numerator": "250", "denominator": "1" }, "unit": "gram" });
    assert!(
        entries[1]
            .1
            .contains(&FieldChange::deleted("quantity", quantity_before)),
        "the entry of the removal: {:?}",
        entries[1].1
    );
}

// The tables, written past the application.

const TART: &str = "00000000-0000-4000-8000-0000000003e1";
const PASTRY: &str = "00000000-0000-4000-8000-0000000003e2";
const NO_RECIPE: &str = "00000000-0000-4000-8000-0000000003e9";
const FLOUR: &str = "00000000-0000-4000-8000-0000000003a1";
const NO_ARTICLE: &str = "00000000-0000-4000-8000-0000000003a9";

/// A row of a recipe: "Tarte exemple" yielding 8 "parts" unless a column says otherwise.
struct RecipeRow<'a> {
    id: &'a str,
    name: &'a str,
    numerator: &'a str,
    denominator: &'a str,
    unit: &'a str,
    noun: Option<&'a str>,
}

fn a_recipe_row<'a>(id: &'a str, name: &'a str) -> RecipeRow<'a> {
    RecipeRow {
        id,
        name,
        numerator: "8",
        denominator: "1",
        unit: "piece",
        noun: Some("parts"),
    }
}

async fn insert_recipe(harness: &Sqlite, row: &RecipeRow<'_>) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO recipe (id, name, folded_name, yield_numerator, yield_denominator, \
         yield_unit, yield_noun) VALUES (?, ?, lower(?), ?, ?, ?, ?)",
    )
    .bind(row.id)
    .bind(row.name)
    .bind(row.name)
    .bind(row.numerator)
    .bind(row.denominator)
    .bind(row.unit)
    .bind(row.noun)
    .execute(harness.database.pool())
    .await
    .map(|_| ())
}

/// A row of a component of the tart: 250 g of the flour at the first position unless a column
/// says otherwise.
#[derive(Clone, Copy)]
struct ComponentRow<'a> {
    id: &'a str,
    recipe: &'a str,
    article: Option<&'a str>,
    nested: Option<&'a str>,
    position: i64,
    numerator: &'a str,
    denominator: &'a str,
    unit: &'a str,
    note: Option<&'a str>,
    loss_numerator: Option<&'a str>,
    loss_denominator: Option<&'a str>,
}

const A_COMPONENT: ComponentRow<'static> = ComponentRow {
    id: "00000000-0000-4000-8000-000000000371",
    recipe: TART,
    article: Some(FLOUR),
    nested: None,
    position: 1,
    numerator: "250",
    denominator: "1",
    unit: "gram",
    note: None,
    loss_numerator: None,
    loss_denominator: None,
};

/// The identifier of the component of a number.
fn component_row_id(number: u32) -> String {
    format!("00000000-0000-4000-8000-00000000037{number:x}")
}

async fn insert_component(harness: &Sqlite, row: &ComponentRow<'_>) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO recipe_component (id, recipe_id, article_id, nested_recipe_id, position, \
         quantity_numerator, quantity_denominator, quantity_unit, note, loss_numerator, \
         loss_denominator) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(row.id)
    .bind(row.recipe)
    .bind(row.article)
    .bind(row.nested)
    .bind(row.position)
    .bind(row.numerator)
    .bind(row.denominator)
    .bind(row.unit)
    .bind(row.note)
    .bind(row.loss_numerator)
    .bind(row.loss_denominator)
    .execute(harness.database.pool())
    .await
    .map(|_| ())
}

/// A database with the flour, the tart and the pastry kept.
async fn with_a_tart_and_a_pastry() -> Sqlite {
    let harness = sqlite().await;
    sqlx::query(
        "INSERT INTO article (id, name, folded_name, type, unit) \
         VALUES (?, 'Farine exemple', 'farine exemple', 'ingredient', 'gram')",
    )
    .bind(FLOUR)
    .execute(harness.database.pool())
    .await
    .expect("the flour");
    insert_recipe(&harness, &a_recipe_row(TART, "Tarte exemple"))
        .await
        .expect("the tart");
    let pastry = RecipeRow {
        unit: "kilogram",
        noun: None,
        ..a_recipe_row(PASTRY, "Pâte sucrée exemple")
    };
    insert_recipe(&harness, &pastry).await.expect("the pastry");
    harness
}

/// CPT-07.1 AC1: what the domain refuses of a recipe, written past the application, the table
/// refuses too; it takes a noun of 40 characters, and refuses a second recipe under one folded
/// name and an identifier in any other spelling than the one the application writes.
#[tokio::test]
async fn the_table_of_the_recipes_refuses_what_the_domain_refuses() {
    let harness = sqlite().await;
    let id = NO_RECIPE;
    let name = "Refusée exemple";
    let wrong = [
        (
            "a yield of zero",
            RecipeRow {
                numerator: "0",
                ..a_recipe_row(id, name)
            },
            "recipe_yield_above_zero",
        ),
        (
            "a yield below zero",
            RecipeRow {
                numerator: "-1",
                ..a_recipe_row(id, name)
            },
            "recipe_yield_above_zero",
        ),
        (
            "a yield of 41 digits",
            RecipeRow {
                numerator: &"9".repeat(41),
                ..a_recipe_row(id, name)
            },
            "recipe_yield_above_zero",
        ),
        (
            "a denominator of zero",
            RecipeRow {
                denominator: "0",
                ..a_recipe_row(id, name)
            },
            "recipe_yield_denominator_above_zero",
        ),
        (
            "a denominator below zero",
            RecipeRow {
                denominator: "-1",
                ..a_recipe_row(id, name)
            },
            "recipe_yield_denominator_above_zero",
        ),
        (
            "a unit that is not one",
            RecipeRow {
                unit: "dozen",
                noun: None,
                ..a_recipe_row(id, name)
            },
            "recipe_yield_unit_known",
        ),
        (
            "pieces without a noun",
            RecipeRow {
                noun: None,
                ..a_recipe_row(id, name)
            },
            "recipe_yield_noun_for_pieces_alone",
        ),
        (
            "a mass with a noun",
            RecipeRow {
                unit: "kilogram",
                ..a_recipe_row(id, name)
            },
            "recipe_yield_noun_for_pieces_alone",
        ),
        (
            "an empty noun",
            RecipeRow {
                noun: Some(""),
                ..a_recipe_row(id, name)
            },
            "recipe_yield_noun_length",
        ),
        (
            "a noun of 41 characters",
            RecipeRow {
                noun: Some(&"a".repeat(41)),
                ..a_recipe_row(id, name)
            },
            "recipe_yield_noun_length",
        ),
    ];
    for (what, row, constraint) in wrong {
        let refused = insert_recipe(&harness, &row).await;
        assert_eq!(
            refused_with(refused, what),
            format!("CHECK constraint failed: {constraint}"),
            "{what}"
        );
    }
    for spelled in [
        "00000000-0000-4000-8000-0000000003E9",
        "00000000000040008000000000000003e9",
        "{00000000-0000-4000-8000-0000000003e9}",
    ] {
        let refused = insert_recipe(&harness, &a_recipe_row(spelled, name)).await;
        assert_eq!(
            refused_with(refused, spelled),
            "CHECK constraint failed: recipe_id_a_uuid"
        );
    }
    let forty = "a".repeat(40);
    let kept = RecipeRow {
        noun: Some(&forty),
        ..a_recipe_row(TART, "Tarte exemple")
    };
    insert_recipe(&harness, &kept)
        .await
        .expect("a noun of 40 characters");
    let same_name = insert_recipe(&harness, &a_recipe_row(PASTRY, "TARTE exemple")).await;
    assert_eq!(
        refused_with(same_name, "a name used"),
        "UNIQUE constraint failed: recipe.folded_name"
    );
}

/// CPT-07.1 AC2, CPT-07.3 AC4: what the domain refuses of a component, written past the
/// application, the table refuses too.
#[tokio::test]
async fn the_table_of_the_components_refuses_what_the_domain_refuses() {
    let harness = with_a_tart_and_a_pastry().await;
    let long_note = "a".repeat(121);
    let digits = "9".repeat(41);
    let wrong = [
        (
            "a quantity of zero",
            ComponentRow {
                numerator: "0",
                ..A_COMPONENT
            },
            "recipe_component_quantity_above_zero",
        ),
        (
            "a quantity below zero",
            ComponentRow {
                numerator: "-1",
                ..A_COMPONENT
            },
            "recipe_component_quantity_above_zero",
        ),
        (
            "a quantity of 41 digits",
            ComponentRow {
                numerator: &digits,
                ..A_COMPONENT
            },
            "recipe_component_quantity_above_zero",
        ),
        (
            "a denominator of zero",
            ComponentRow {
                denominator: "0",
                ..A_COMPONENT
            },
            "recipe_component_quantity_denominator_above_zero",
        ),
        (
            "a denominator below zero",
            ComponentRow {
                denominator: "-1",
                ..A_COMPONENT
            },
            "recipe_component_quantity_denominator_above_zero",
        ),
        (
            "a unit that is not one",
            ComponentRow {
                unit: "dozen",
                ..A_COMPONENT
            },
            "recipe_component_quantity_unit_known",
        ),
        (
            "an empty note",
            ComponentRow {
                note: Some(""),
                ..A_COMPONENT
            },
            "recipe_component_note_length",
        ),
        (
            "a note of 121 characters",
            ComponentRow {
                note: Some(&long_note),
                ..A_COMPONENT
            },
            "recipe_component_note_length",
        ),
        (
            "a position of zero",
            ComponentRow {
                position: 0,
                ..A_COMPONENT
            },
            "recipe_component_position_above_zero",
        ),
        (
            "a position below zero",
            ComponentRow {
                position: -1,
                ..A_COMPONENT
            },
            "recipe_component_position_above_zero",
        ),
        (
            "a loss of 100 %",
            ComponentRow {
                loss_numerator: Some("100"),
                loss_denominator: Some("1"),
                ..A_COMPONENT
            },
            "recipe_component_loss_in_bounds",
        ),
        (
            "a loss just above 100 %",
            ComponentRow {
                loss_numerator: Some("100001"),
                loss_denominator: Some("1000"),
                ..A_COMPONENT
            },
            "recipe_component_loss_in_bounds",
        ),
        (
            "a loss of 100 % written with zeros first",
            ComponentRow {
                loss_numerator: Some("0200"),
                loss_denominator: Some("02"),
                ..A_COMPONENT
            },
            "recipe_component_loss_in_bounds",
        ),
        (
            "a loss below 0 %",
            ComponentRow {
                loss_numerator: Some("-1"),
                loss_denominator: Some("100"),
                ..A_COMPONENT
            },
            "recipe_component_loss_in_bounds",
        ),
        (
            "a loss with a denominator of zero",
            ComponentRow {
                loss_numerator: Some("20"),
                loss_denominator: Some("0"),
                ..A_COMPONENT
            },
            "recipe_component_loss_denominator_above_zero",
        ),
        (
            "a loss with a denominator below zero",
            ComponentRow {
                loss_numerator: Some("20"),
                loss_denominator: Some("-1"),
                ..A_COMPONENT
            },
            "recipe_component_loss_denominator_above_zero",
        ),
        (
            "a loss without its denominator",
            ComponentRow {
                loss_numerator: Some("20"),
                ..A_COMPONENT
            },
            "recipe_component_loss_whole",
        ),
        (
            "a loss without its numerator",
            ComponentRow {
                loss_denominator: Some("1"),
                ..A_COMPONENT
            },
            "recipe_component_loss_whole",
        ),
        (
            "a loss of 41 digits above",
            ComponentRow {
                loss_numerator: Some(&digits),
                loss_denominator: Some(&digits[1..]),
                ..A_COMPONENT
            },
            "recipe_component_loss_in_bounds",
        ),
        (
            "a loss of 41 digits below",
            ComponentRow {
                loss_numerator: Some(&digits[1..]),
                loss_denominator: Some(&digits),
                ..A_COMPONENT
            },
            "recipe_component_loss_denominator_above_zero",
        ),
        (
            "an identifier in upper case",
            ComponentRow {
                id: "00000000-0000-4000-8000-0000000003AB",
                ..A_COMPONENT
            },
            "recipe_component_id_a_uuid",
        ),
    ];
    for (what, row, constraint) in wrong {
        let refused = insert_component(&harness, &row).await;
        assert_eq!(
            refused_with(refused, what),
            format!("CHECK constraint failed: {constraint}"),
            "{what}"
        );
    }
}

/// CPT-07.1 AC2: takes a note of 120 characters and the same article twice in one recipe, and
/// refuses a second component at one position of a recipe, which another recipe takes.
#[tokio::test]
async fn the_table_takes_one_component_per_position_of_a_recipe() {
    let harness = with_a_tart_and_a_pastry().await;
    let note = "a".repeat(120);
    let (second, third, fourth) = (
        component_row_id(2),
        component_row_id(3),
        component_row_id(4),
    );

    insert_component(
        &harness,
        &ComponentRow {
            note: Some(&note),
            ..A_COMPONENT
        },
    )
    .await
    .expect("a note of 120 characters");
    insert_component(
        &harness,
        &ComponentRow {
            id: &second,
            position: 2,
            ..A_COMPONENT
        },
    )
    .await
    .expect("the same article twice");
    insert_component(
        &harness,
        &ComponentRow {
            id: &third,
            recipe: PASTRY,
            ..A_COMPONENT
        },
    )
    .await
    .expect("the position of another recipe");
    let refused = insert_component(
        &harness,
        &ComponentRow {
            id: &fourth,
            ..A_COMPONENT
        },
    )
    .await;
    assert_eq!(
        refused_with(refused, "a second component at one position"),
        "UNIQUE constraint failed: recipe_component.recipe_id, recipe_component.position"
    );
}

/// AC2: refuses a component that is both an ingredient and a nested recipe, or neither, or that
/// nests its own recipe, and a loss on a nested recipe, of 0 % too; takes a nested recipe twice.
#[tokio::test]
async fn the_table_refuses_a_component_both_or_neither_nesting_its_own_recipe_or_a_lost_nested_recipe()
 {
    let harness = with_a_tart_and_a_pastry().await;
    let nesting = ComponentRow {
        article: None,
        nested: Some(PASTRY),
        ..A_COMPONENT
    };
    let second = component_row_id(2);
    insert_component(&harness, &nesting)
        .await
        .expect("a nested recipe");
    insert_component(
        &harness,
        &ComponentRow {
            id: &second,
            position: 2,
            ..nesting
        },
    )
    .await
    .expect("the same nested recipe twice");
    let third = component_row_id(3);
    let at_three = ComponentRow {
        id: &third,
        position: 3,
        ..nesting
    };
    let wrong = [
        (
            "neither",
            ComponentRow {
                nested: None,
                ..at_three
            },
            "recipe_component_ingredient_or_nested_recipe",
        ),
        (
            "both",
            ComponentRow {
                article: Some(FLOUR),
                ..at_three
            },
            "recipe_component_ingredient_or_nested_recipe",
        ),
        (
            "its own recipe",
            ComponentRow {
                nested: Some(TART),
                ..at_three
            },
            "recipe_component_nests_another_recipe",
        ),
        (
            "a loss of 20 % on a nested recipe",
            ComponentRow {
                loss_numerator: Some("20"),
                loss_denominator: Some("1"),
                ..at_three
            },
            "recipe_component_loss_of_an_ingredient",
        ),
        (
            "a loss of 0 % on a nested recipe",
            ComponentRow {
                loss_numerator: Some("0"),
                loss_denominator: Some("1"),
                ..at_three
            },
            "recipe_component_loss_of_an_ingredient",
        ),
    ];
    for (what, row, constraint) in wrong {
        let refused = insert_component(&harness, &row).await;
        assert_eq!(
            refused_with(refused, what),
            format!("CHECK constraint failed: {constraint}"),
            "{what}"
        );
    }
}

/// Refuses a component of a recipe, of an article or nesting a recipe that is not kept, and the
/// deletion of an article a recipe uses, of a recipe that has a component and of a recipe another
/// recipe holds: the foreign keys have no cascade.
#[tokio::test]
async fn the_foreign_keys_refuse_what_is_not_kept_and_the_deletion_of_what_a_component_keeps() {
    let harness = with_a_tart_and_a_pastry().await;
    insert_component(&harness, &A_COMPONENT)
        .await
        .expect("the flour");
    let second = component_row_id(2);
    let nesting = ComponentRow {
        id: &second,
        recipe: PASTRY,
        article: None,
        nested: Some(TART),
        ..A_COMPONENT
    };
    insert_component(&harness, &nesting)
        .await
        .expect("the tart in the pastry");
    let third = component_row_id(3);
    let at_three = ComponentRow {
        id: &third,
        position: 3,
        ..A_COMPONENT
    };
    let delete = async |statement: &'static str, id: &str| {
        sqlx::query(statement)
            .bind(id.to_string())
            .execute(harness.database.pool())
            .await
            .map(|_| ())
    };

    let refusals = [
        (
            "a recipe not kept",
            insert_component(
                &harness,
                &ComponentRow {
                    recipe: NO_RECIPE,
                    ..at_three
                },
            )
            .await,
        ),
        (
            "an article not kept",
            insert_component(
                &harness,
                &ComponentRow {
                    article: Some(NO_ARTICLE),
                    ..at_three
                },
            )
            .await,
        ),
        (
            "a nested recipe not kept",
            insert_component(
                &harness,
                &ComponentRow {
                    article: None,
                    nested: Some(NO_RECIPE),
                    ..at_three
                },
            )
            .await,
        ),
        (
            "the deletion of the flour",
            delete("DELETE FROM article WHERE id = ?", FLOUR).await,
        ),
        (
            "the deletion of the tart",
            delete("DELETE FROM recipe WHERE id = ?", TART).await,
        ),
    ];
    for (what, refused) in refusals {
        assert_eq!(
            refused_with(refused, what),
            "FOREIGN KEY constraint failed",
            "{what}"
        );
    }
    delete("DELETE FROM recipe_component WHERE id = ?", A_COMPONENT.id)
        .await
        .expect("the component of the tart");
    let held = delete("DELETE FROM recipe WHERE id = ?", TART).await;
    assert_eq!(
        refused_with(held, "the deletion of a recipe another holds"),
        "FOREIGN KEY constraint failed"
    );
}

/// CPT-07.3 AC3: takes a loss of 0 %, read as none, and one just below 100 % on an ingredient,
/// written past the application with zeros first too, and one of 50 % whose zeros first make it
/// longer than 100: the bound compares the digits without them.
#[tokio::test]
async fn a_loss_of_zero_is_read_as_none_and_one_just_below_100_is_read_exactly() {
    let harness = with_a_tart_and_a_pastry().await;
    let second = component_row_id(2);
    insert_component(
        &harness,
        &ComponentRow {
            loss_numerator: Some("0"),
            loss_denominator: Some("100"),
            ..A_COMPONENT
        },
    )
    .await
    .expect("a loss of 0 %");
    insert_component(
        &harness,
        &ComponentRow {
            id: &second,
            position: 2,
            loss_numerator: Some("09999"),
            loss_denominator: Some("100"),
            ..A_COMPONENT
        },
    )
    .await
    .expect("a loss just below 100 %");
    let third = component_row_id(3);
    insert_component(
        &harness,
        &ComponentRow {
            id: &third,
            position: 3,
            loss_numerator: Some("0050"),
            loss_denominator: Some("1"),
            ..A_COMPONENT
        },
    )
    .await
    .expect("a loss of 50 % written with zeros first, longer than 100 untrimmed");

    let read = harness.unit.find_recipe(uuid(TART).into()).await;

    let recipe = read.expect("the read").expect("the tart");
    let losses: Vec<Option<comptoir_kernel::Ratio>> = recipe
        .components()
        .iter()
        .map(|c| c.loss().map(|loss| loss.percentage().clone()))
        .collect();
    assert_eq!(
        losses,
        [
            None,
            Some(comptoir_kernel::Ratio::of(9999, 100)),
            Some(comptoir_kernel::Ratio::of(50, 1)),
        ]
    );
}

fn uuid(text: &str) -> uuid::Uuid {
    uuid::Uuid::parse_str(text).expect("an identifier")
}

/// The message of a read that must fail.
fn failure_of<T: std::fmt::Debug>(result: Result<T, sqlx::Error>, read: &str) -> String {
    match result {
        Ok(value) => panic!("{read} gave a value: {value:?}"),
        Err(e) => e.to_string(),
    }
}

/// AC3: a row of a recipe written past the application that the domain refuses, kept by the table,
/// makes its read fail, naming the recipe and never a value of the row: a name holding a control
/// character, a noun of 40 emoji, which the table counts as 40 characters and the domain as 80; a
/// component whose note is 120 emoji, read with its recipe.
#[tokio::test]
async fn a_row_the_domain_refuses_makes_its_read_fail_naming_the_recipe() {
    let emoji = "\u{1F370}";
    let noun = emoji.repeat(40);
    let rows = [
        (
            RecipeRow {
                name: "Tarte\u{7}exemple",
                ..a_recipe_row(TART, "")
            },
            "the name of a recipe",
        ),
        (
            RecipeRow {
                noun: Some(&noun),
                ..a_recipe_row(TART, "Tarte exemple")
            },
            "the noun of a piece of a yield",
        ),
    ];
    for (row, why) in rows {
        let harness = sqlite().await;
        insert_recipe(&harness, &row)
            .await
            .expect("a row the table takes");
        let said = format!("the recipe {TART} is kept in a row the domain refuses: {why}");
        let name = comptoir_kernel::Name::parse("Tarte exemple", "a name").expect("a name");
        let reads = [
            (
                "the read",
                failure_of(
                    harness.unit.find_recipe(uuid(TART).into()).await,
                    "the read",
                ),
            ),
            (
                "the list",
                failure_of(harness.unit.list_recipes().await, "the list"),
            ),
        ];
        let by_name = harness.unit.find_recipe_by_name(&name).await;
        for (read, message) in reads {
            assert!(
                message.contains(&said),
                "{read} fails with another message: {message}"
            );
            assert!(
                !message.contains(emoji) && !message.contains("Tarte\u{7}exemple"),
                "{read} repeats a value of the row: {message}"
            );
        }
        if row.name == "Tarte exemple" {
            let message = failure_of(by_name, "the read by its name");
            assert!(
                message.contains(&said),
                "the read by its name fails otherwise: {message}"
            );
        }
    }

    let harness = with_a_tart_and_a_pastry().await;
    let note = emoji.repeat(120);
    insert_component(
        &harness,
        &ComponentRow {
            note: Some(&note),
            ..A_COMPONENT
        },
    )
    .await
    .expect("a row the table takes");
    let message = failure_of(
        harness.unit.find_recipe(uuid(TART).into()).await,
        "the read",
    );
    let said =
        format!("the recipe {TART} is kept in a row the domain refuses: the note of a component");
    assert!(
        message.contains(&said),
        "the read fails with another message: {message}"
    );
    assert!(
        !message.contains(emoji),
        "the read repeats a value of the row: {message}"
    );
}

/// A row kept past the checks of the table whose identifier is spelled otherwise than the
/// application writes it fails the list, without repeating the identifier; a component whose loss
/// is half kept fails the read of its recipe.
#[tokio::test]
async fn a_row_kept_past_the_checks_makes_its_read_fail() {
    let harness = sqlite().await;
    insert_past_the_checks(
        &harness,
        "INSERT INTO recipe (id, name, folded_name, yield_numerator, yield_denominator, \
         yield_unit, yield_noun) VALUES (?, ?, ?, '8', '1', 'piece', 'parts')",
        &[
            "00000000-0000-4000-8000-0000000003E1",
            "Tarte exemple",
            "tarte exemple",
        ],
    )
    .await;
    let message = failure_of(harness.unit.list_recipes().await, "the list");
    assert!(
        message.contains(
            "a row of the table recipe is one the domain refuses: its identifier is not a UUID"
        ),
        "the list fails with another message: {message}"
    );
    assert!(
        !message.contains("3E1"),
        "the list repeats the identifier: {message}"
    );

    let harness = with_a_tart_and_a_pastry().await;
    insert_past_the_checks(
        &harness,
        "INSERT INTO recipe_component (id, recipe_id, article_id, position, quantity_numerator, \
         quantity_denominator, quantity_unit, loss_numerator) VALUES (?, ?, ?, 1, '250', '1', \
         'gram', '20')",
        &[A_COMPONENT.id, TART, FLOUR],
    )
    .await;
    let message = failure_of(
        harness.unit.find_recipe(uuid(TART).into()).await,
        "the read",
    );
    assert!(
        message.contains(&format!(
            "the recipe {TART} is kept in a row the domain refuses: the loss of a component is half kept"
        )),
        "the read fails with another message: {message}"
    );
}

/// Inserts a row past the foreign keys, on a connection of its own, as a tool that turns them off
/// would: a component of a recipe that is not kept.
async fn insert_past_the_foreign_keys(harness: &Sqlite, row: &ComponentRow<'_>) {
    let mut connection = harness
        .database
        .pool()
        .acquire()
        .await
        .expect("a connection");
    sqlx::query("PRAGMA foreign_keys = OFF")
        .execute(&mut *connection)
        .await
        .expect("the foreign keys off");
    sqlx::query(
        "INSERT INTO recipe_component (id, recipe_id, article_id, nested_recipe_id, position, \
         quantity_numerator, quantity_denominator, quantity_unit) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(row.id)
    .bind(row.recipe)
    .bind(row.article)
    .bind(row.nested)
    .bind(row.position)
    .bind(row.numerator)
    .bind(row.denominator)
    .bind(row.unit)
    .execute(&mut *connection)
    .await
    .expect("the row");
    sqlx::query("PRAGMA foreign_keys = ON")
        .execute(&mut *connection)
        .await
        .expect("the foreign keys back");
}

/// A component of the tart that nests the recipe given, 1 kg of it.
fn nesting_row(
    id: &'static str,
    recipe: &'static str,
    nested: &'static str,
) -> ComponentRow<'static> {
    ComponentRow {
        id,
        recipe,
        article: None,
        nested: Some(nested),
        unit: "kilogram",
        numerator: "1",
        ..A_COMPONENT
    }
}

/// How long a read of a cycle may take before it is said not to end.
const AT_MOST: std::time::Duration = std::time::Duration::from_secs(3);

/// The nestings below a recipe, read in a unit that keeps nothing, or how its unit failed.
async fn nestings_below_tried(
    harness: &Sqlite,
    id: &str,
) -> Result<Vec<comptoir_recipes::Nesting>, String> {
    use comptoir_recipes::RecipeRepository;
    use comptoir_recipes::testing::contract::tried_in_a_unit;

    let id: RecipeId = uuid(id).into();
    let tried = tried_in_a_unit(harness, async |stores: &mut SqliteStores| {
        stores.nestings_below(id).await
    });
    tried.await.map_err(|e| e.to_string())
}

/// A cycle the application never writes, the tart holding the pastry that holds the tart, kept
/// past the application: the recipes below the tart and the nestings below it are each read once
/// and the reads end, as `UNION` keeps each recipe once where `UNION ALL` would walk forever.
#[tokio::test]
async fn a_cycle_kept_past_the_application_is_read_each_recipe_once_and_the_reads_end() {
    let harness = with_a_tart_and_a_pastry().await;
    for row in [
        nesting_row("00000000-0000-4000-8000-000000000372", TART, PASTRY),
        nesting_row("00000000-0000-4000-8000-000000000373", PASTRY, TART),
    ] {
        insert_component(&harness, &row)
            .await
            .expect("a row the table takes");
    }

    let below = tokio::time::timeout(
        AT_MOST,
        harness
            .unit
            .find_recipe_and_every_recipe_below(uuid(TART).into()),
    )
    .await
    .expect("the read of the recipes below ends");
    let nestings = tokio::time::timeout(AT_MOST, nestings_below_tried(&harness, TART))
        .await
        .expect("the read of the nestings ends");

    let mut ids: Vec<String> = below
        .expect("the recipes below")
        .iter()
        .map(|recipe| recipe.id().to_string())
        .collect();
    ids.sort();
    assert_eq!(ids, [TART, PASTRY]);
    let mut said: Vec<(String, String)> = nestings
        .expect("the nestings below")
        .into_iter()
        .map(|one| (one.holder.name, one.nested.name))
        .collect();
    said.sort();
    assert_eq!(
        said,
        [
            (
                "Pâte sucrée exemple".to_string(),
                "Tarte exemple".to_string()
            ),
            (
                "Tarte exemple".to_string(),
                "Pâte sucrée exemple".to_string()
            ),
        ]
    );
}

/// A component kept past the foreign keys that nests a recipe no row keeps fails the expanded
/// reads, the recipe and those below it and every recipe, naming the recipe, never a panic of the
/// use case that walks them.
#[tokio::test]
async fn a_component_nesting_a_recipe_not_kept_fails_the_expanded_reads_naming_it() {
    use comptoir_recipes::testing::contract::articles_of;
    use comptoir_recipes::{ReadRecipePorts, list_expanded_recipes, read_expanded_recipe};

    let harness = with_a_tart_and_a_pastry().await;
    let row = nesting_row("00000000-0000-4000-8000-000000000372", TART, NO_RECIPE);
    insert_past_the_foreign_keys(&harness, &row).await;
    let articles = articles_of(&harness, 90).await;
    let ports = || ReadRecipePorts {
        recipes: &*harness.unit,
        ingredients: &articles.ingredients,
        appliances: &articles.appliances,
    };
    let said = format!("a component nests the recipe {NO_RECIPE}, which is not kept");

    let reads = [
        (
            "the recipes below",
            failure_of(
                harness
                    .unit
                    .find_recipe_and_every_recipe_below(uuid(TART).into())
                    .await,
                "the recipes below",
            ),
        ),
        (
            "every recipe",
            failure_of(
                harness.unit.list_recipes_with_components().await,
                "every recipe",
            ),
        ),
        (
            "the expanded read",
            failure_of(
                read_expanded_recipe(ports(), uuid(TART).into()).await,
                "the expanded read",
            ),
        ),
        (
            "every recipe expanded",
            failure_of(
                list_expanded_recipes(ports()).await,
                "every recipe expanded",
            ),
        ),
    ];

    for (read, message) in reads {
        assert!(message.contains(&said), "{read} fails otherwise: {message}");
    }
}

/// A nesting kept past the checks fails the nestings below its recipe, naming the recipe and
/// never a value of the row: a nested recipe whose name the domain refuses, and, kept past the
/// foreign keys, a component that nests a recipe no row keeps and one of a recipe no row keeps.
#[tokio::test]
async fn a_nesting_kept_past_the_checks_makes_the_nestings_below_fail_naming_the_recipe() {
    let harness = sqlite().await;
    insert_recipe(&harness, &a_recipe_row(TART, "Tarte exemple"))
        .await
        .expect("the tart");
    let refused = RecipeRow {
        unit: "kilogram",
        noun: None,
        ..a_recipe_row(PASTRY, "Pâte\u{7}exemple")
    };
    insert_recipe(&harness, &refused)
        .await
        .expect("a row the table takes");
    let row = nesting_row("00000000-0000-4000-8000-000000000372", TART, PASTRY);
    insert_component(&harness, &row)
        .await
        .expect("a row the table takes");

    let message = nestings_below_tried(&harness, TART)
        .await
        .expect_err("the nestings of a name the domain refuses");

    let said =
        format!("the recipe {PASTRY} is kept in a row the domain refuses: the name of a recipe");
    assert!(
        message.contains(&said),
        "the read fails otherwise: {message}"
    );
    assert!(
        !message.contains("Pâte\u{7}exemple"),
        "the read repeats the name: {message}"
    );

    let harness = with_a_tart_and_a_pastry().await;
    let row = nesting_row("00000000-0000-4000-8000-000000000372", TART, NO_RECIPE);
    insert_past_the_foreign_keys(&harness, &row).await;

    let message = nestings_below_tried(&harness, TART)
        .await
        .expect_err("the nestings of a recipe not kept");

    let said = format!(
        "the recipe {NO_RECIPE} is kept in a row the domain refuses: a component nests it, and it \
         is not kept"
    );
    assert!(
        message.contains(&said),
        "the read fails otherwise: {message}"
    );

    let harness = with_a_tart_and_a_pastry().await;
    let row = nesting_row("00000000-0000-4000-8000-000000000372", NO_RECIPE, PASTRY);
    insert_past_the_foreign_keys(&harness, &row).await;

    let message = nestings_below_tried(&harness, NO_RECIPE)
        .await
        .expect_err("the nestings of a recipe not kept that holds one");

    let said = format!(
        "the recipe {NO_RECIPE} is kept in a row the domain refuses: a component is of it, and it \
         is not kept"
    );
    assert!(
        message.contains(&said),
        "the read fails otherwise: {message}"
    );
}
