//! The cases of the TypeScript (removed in CPT-07.27) that judge a recipe and its components, each
//! kept. A position that is not a whole number (2.5) cannot be written in Rust, where a position is
//! one: the case is kept with a position beyond the greatest whole number the interface counts
//! exactly, which the TypeScript refuses by the same rule (`Number.isSafeInteger`). Beyond the
//! TypeScript, whose tests of the steps of a recipe are those of its use cases
//! (`steps_use_cases.rs`): the refusal of steps whose positions do not follow each other from 1,
//! and a recipe that differs by its steps alone and keeps them through a change.

use comptoir_kernel::{Quantity, Ratio, Refusal, Unit};
use comptoir_recipes::testing::{
    RecipeBuilder, a_component, a_recipe, a_step, an_ingredient_article, example_recipe_id,
};
use comptoir_recipes::{
    Article, ArticleType, Component, ComponentAddingOutcome, ComponentAddition, ComponentChange,
    ComponentChanged, ComponentChangedOutcome, ComponentField, ComponentId, ComponentOutcome,
    ComponentRemovingOutcome, Recipe, RecipeChange, RecipeDescription, RecipeField, RecipeOutcome,
    RecipeWithComponentsOutcome, Step, StepDescription, StepId, StepOutcome, YieldDescription,
};
use uuid::Uuid;

fn first() -> ComponentId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0071).into()
}

fn second() -> ComponentId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0072).into()
}

fn third() -> ComponentId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0073).into()
}

fn new() -> ComponentId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0079).into()
}

// An emoji sequence: a woman and a frying pan, held together by a zero width joiner (U+200D).
const COOK: &str = "\u{1F469}\u{200D}\u{1F373}";

fn eight_parts() -> YieldDescription {
    YieldDescription {
        quantity: Quantity::of(8, Unit::Piece),
        noun: Some("parts".to_string()),
    }
}

fn two_hundred_grams() -> Quantity {
    Quantity::of(200, Unit::Gram)
}

fn grams(value: impl Into<Ratio>) -> Quantity {
    Quantity::of(value, Unit::Gram)
}

fn tart(name: &str, r#yield: YieldDescription) -> RecipeDescription {
    RecipeDescription {
        id: example_recipe_id(),
        name: name.to_string(),
        r#yield,
        category_id: None,
        icon: None,
        category_icon: None,
        piece_weight_after_baking: None,
        without_nutrition_values: false,
    }
}

/// A recipe whose components are given neither in their order nor in the reverse of it.
fn a_recipe_of_three() -> RecipeBuilder {
    a_recipe().with([
        a_component().with_id(second()).at(5),
        a_component().with_id(third()).at(7),
        a_component().with_id(first()).at(2),
    ])
}

fn the_flour_of(id: ComponentId, quantity: Quantity) -> ComponentAddition {
    ComponentAddition {
        id,
        article: an_ingredient_article(),
        quantity,
        note: None,
        loss: None,
        offer_id: None,
        variant_id: None,
    }
}

fn refused<Outcome>(outcome: Outcome, message: &str) -> Refusal<Outcome> {
    Refusal {
        outcome,
        message: message.to_string(),
    }
}

// A recipe.

#[test]
fn a_recipe_has_a_name_kept_as_it_is_written_a_yield_and_no_component_when_it_is_defined() {
    let recipe = Recipe::define(&tart(" Tarte  exemple ", eight_parts())).expect("a recipe");

    assert_eq!(recipe.id(), example_recipe_id());
    assert_eq!(recipe.name().value(), "Tarte exemple");
    assert_eq!(
        (recipe.r#yield().quantity(), recipe.r#yield().noun()),
        (&Quantity::of(8, Unit::Piece), Some("parts"))
    );
    assert!(recipe.components().is_empty());
}

#[test]
fn cpt_07_1_ac1_a_recipe_is_refused_with_an_empty_name_a_yield_of_zero_or_grams_with_a_noun_and_the_refusal_names_the_field()
 {
    for (what, name, r#yield, outcome, message, field) in [
        (
            "a name that is empty",
            " ",
            eight_parts(),
            RecipeOutcome::InvalidName,
            "the name of a recipe is empty: expected 1 to 120 characters",
            RecipeField::Name,
        ),
        (
            "a yield of zero",
            "Tarte exemple",
            YieldDescription {
                quantity: Quantity::of(0, Unit::Piece),
                noun: Some("parts".to_string()),
            },
            RecipeOutcome::InvalidYield,
            "the yield of a recipe is a quantity above zero, such as 8 pieces or 1,2 kg",
            RecipeField::Yield,
        ),
        (
            "a yield in grams with the noun of a piece",
            "Tarte exemple",
            YieldDescription {
                quantity: two_hundred_grams(),
                noun: Some("parts".to_string()),
            },
            RecipeOutcome::InvalidYieldNoun,
            "the noun of a piece of a yield is given for a yield in pieces only: this yield is in gram",
            RecipeField::YieldNoun,
        ),
    ] {
        let refusal = Recipe::define(&tart(name, r#yield)).expect_err(what);
        assert_eq!(refusal, refused(outcome, message), "{what}");
        assert_eq!(refusal.outcome.field(), field, "{what}");
    }
}

#[test]
fn a_recipe_is_refused_for_its_name_first_when_its_name_and_its_yield_are_both_wrong() {
    let definition = Recipe::define(&tart(
        " ",
        YieldDescription {
            quantity: Quantity::of(0, Unit::Piece),
            noun: Some("parts".to_string()),
        },
    ));

    assert_eq!(
        definition,
        Err(refused(
            RecipeOutcome::InvalidName,
            "the name of a recipe is empty: expected 1 to 120 characters"
        ))
    );
}

#[test]
fn a_recipe_keeps_its_components_in_the_order_of_their_positions_whatever_the_order_they_are_given_in()
 {
    let recipe = a_recipe_of_three().build();

    assert_eq!(
        recipe
            .components()
            .iter()
            .map(|component| (component.id(), component.position()))
            .collect::<Vec<_>>(),
        [(first(), 2), (second(), 5), (third(), 7)]
    );
}

#[test]
fn a_recipe_is_refused_with_two_components_at_one_position_or_a_position_that_is_not_a_whole_number_above_zero()
 {
    for (what, [at_first, at_second, at_third]) in [
        ("two components at one position", [2, 5, 2]),
        ("a position of zero", [0, 1, 2]),
        ("a position below zero", [1, -1, 2]),
        (
            "a position beyond the greatest whole number the interface counts exactly",
            [1, 1 << 53, 3],
        ),
    ] {
        let components = [
            a_component().with_id(first()).at(at_first).description(),
            a_component().with_id(second()).at(at_second).description(),
            a_component().with_id(third()).at(at_third).description(),
        ];

        assert_eq!(
            Recipe::of(&tart("Tarte exemple", eight_parts()), &components, &[]),
            Err(refused(
                RecipeWithComponentsOutcome::InvalidPositions,
                "the components of a recipe each have a position of their own, a whole number above zero"
            )),
            "{what}"
        );
    }
}

#[test]
fn a_recipe_is_refused_for_the_component_the_domain_refuses_first_when_its_components_also_share_a_position()
 {
    let zero = a_component()
        .with_id(second())
        .measuring(grams(0))
        .description();

    assert_eq!(
        Recipe::of(
            &tart("Tarte exemple", eight_parts()),
            &[a_component().with_id(first()).description(), zero],
            &[]
        ),
        Err(refused(
            RecipeWithComponentsOutcome::Component(ComponentOutcome::InvalidQuantity),
            "the quantity of a component is above zero, such as 250 g"
        ))
    );
}

#[test]
fn a_recipe_changes_its_name_and_its_yield_says_which_fields_differ_and_keeps_its_components() {
    let recipe = a_recipe_of_three().build();

    let changing = recipe
        .changed_by(&RecipeChange {
            name: Some("Tarte exemple aux pommes".to_string()),
            r#yield: Some(YieldDescription {
                quantity: Quantity::of(1200, Unit::Gram),
                noun: None,
            }),
            category_id: None,
            icon: None,
            piece_weight_after_baking: None,
            without_nutrition_values: None,
        })
        .expect("a change");

    assert_eq!(changing.recipe.name().value(), "Tarte exemple aux pommes");
    assert_eq!(
        (
            changing.recipe.r#yield().quantity(),
            changing.recipe.r#yield().noun()
        ),
        (&Quantity::of(1200, Unit::Gram), None)
    );
    assert_eq!(changing.recipe.components(), recipe.components());
    assert_eq!(
        changing.changed_fields,
        [
            RecipeField::Name,
            RecipeField::Yield,
            RecipeField::YieldNoun
        ]
    );
}

#[test]
fn a_recipe_is_itself_with_no_field_that_differs_when_a_change_gives_it_what_it_has() {
    let recipe = a_recipe().build();

    let changing = recipe
        .changed_by(&RecipeChange {
            name: Some(" Tarte exemple".to_string()),
            r#yield: Some(eight_parts()),
            category_id: None,
            icon: None,
            piece_weight_after_baking: None,
            without_nutrition_values: None,
        })
        .expect("a change");

    assert_eq!(changing.recipe.name().value(), recipe.name().value());
    assert_eq!(changing.recipe, recipe);
    assert!(changing.changed_fields.is_empty());
}

#[test]
fn a_recipe_differs_by_the_letter_case_of_its_name_the_unit_or_the_dimension_of_its_yield_or_the_noun_of_a_piece_alone()
 {
    let yielding = |quantity: Quantity, noun: Option<&str>| {
        Some(YieldDescription {
            quantity,
            noun: noun.map(str::to_string),
        })
    };
    for (what, change, changed_fields) in [
        (
            "the letter case of its name",
            RecipeChange {
                name: Some("TARTE exemple".to_string()),
                r#yield: None,
                category_id: None,
                icon: None,
                piece_weight_after_baking: None,
                without_nutrition_values: None,
            },
            vec![RecipeField::Name],
        ),
        (
            "the unit its yield is written in",
            RecipeChange {
                name: None,
                r#yield: yielding(Quantity::of(1, Unit::Kilogram), None),
                category_id: None,
                icon: None,
                piece_weight_after_baking: None,
                without_nutrition_values: None,
            },
            vec![RecipeField::Yield],
        ),
        (
            "the dimension its yield is written in",
            RecipeChange {
                name: None,
                r#yield: yielding(Quantity::of(1000, Unit::Millilitre), None),
                category_id: None,
                icon: None,
                piece_weight_after_baking: None,
                without_nutrition_values: None,
            },
            vec![RecipeField::Yield],
        ),
        (
            "the noun of a piece",
            RecipeChange {
                name: None,
                r#yield: yielding(Quantity::of(1, Unit::Piece), Some("parts")),
                category_id: None,
                icon: None,
                piece_weight_after_baking: None,
                without_nutrition_values: None,
            },
            vec![RecipeField::Yield, RecipeField::YieldNoun],
        ),
    ] {
        let recipe = a_recipe()
            .yielding(Quantity::of(1000, Unit::Gram), None)
            .build();

        assert_eq!(
            recipe
                .changed_by(&change)
                .map(|changing| changing.changed_fields),
            Ok(changed_fields),
            "{what}"
        );
    }
}

// The components of a recipe.

#[test]
fn the_components_take_a_first_component_at_the_first_position() {
    let adding = a_recipe()
        .build()
        .add_component(&the_flour_of(new(), two_hundred_grams()));

    assert_eq!(
        adding,
        Ok(a_component()
            .with_id(new())
            .measuring(two_hundred_grams())
            .at(1)
            .build())
    );
}

#[test]
fn cpt_07_1_ac2_the_components_take_a_new_component_after_the_last_one_whatever_the_positions_left_empty_before_it_the_same_ingredient_again()
 {
    let adding = a_recipe_of_three()
        .build()
        .add_component(&ComponentAddition {
            note: Some(" pour les  moules ".to_string()),
            ..the_flour_of(new(), two_hundred_grams())
        });

    assert_eq!(
        adding,
        Ok(a_component()
            .with_id(new())
            .measuring(two_hundred_grams())
            .noted("pour les moules")
            .at(8)
            .build())
    );
}

#[test]
fn the_components_take_an_article_that_is_an_ingredient_or_resold_as_it_is() {
    for r#type in [ArticleType::Ingredient, ArticleType::ResoldAsItIs] {
        let article = Article {
            r#type,
            ..an_ingredient_article()
        };

        assert!(
            a_recipe()
                .build()
                .add_component(&ComponentAddition {
                    article,
                    ..the_flour_of(new(), two_hundred_grams())
                })
                .is_ok(),
            "{type:?}"
        );
    }
}

#[test]
fn cpt_07_1_ac4_the_components_refuse_an_article_that_is_packaging_and_say_that_packaging_belongs_to_the_channels()
 {
    let article = Article {
        name: "Boîte exemple".to_string(),
        r#type: ArticleType::Packaging,
        ..an_ingredient_article()
    };

    assert_eq!(
        a_recipe().build().add_component(&ComponentAddition {
            article,
            ..the_flour_of(new(), Quantity::of(0, Unit::Piece))
        }),
        Err(refused(
            ComponentAddingOutcome::ArticleIsPackaging,
            "the article \"Boîte exemple\" is packaging: packaging belongs to the channels, not to the components of a recipe"
        ))
    );
}

/// The refusal of an addition and of a change for a refusal of the component.
fn refused_twice(
    outcome: ComponentOutcome,
    message: &str,
) -> (
    Result<Component, Refusal<ComponentAddingOutcome>>,
    Result<ComponentChanged, Refusal<ComponentChangedOutcome>>,
) {
    (
        Err(refused(ComponentAddingOutcome::Component(outcome), message)),
        Err(refused(
            ComponentChangedOutcome::Component(outcome),
            message,
        )),
    )
}

#[test]
fn cpt_07_1_ac2_the_components_refuse_to_add_and_to_change_a_component_with_a_quantity_of_zero_or_below_a_note_too_long_or_holding_a_control_or_format_character()
 {
    let control_or_format = "the note of a component holds a control or format character, such as a tab or a line break";
    let above_zero = "the quantity of a component is above zero, such as 250 g";
    for (what, quantity, note, outcome, message) in [
        (
            "a quantity of zero",
            Some(grams(0)),
            None,
            ComponentOutcome::InvalidQuantity,
            above_zero,
        ),
        (
            "a quantity below zero",
            Some(Quantity::of(-1, Unit::Piece)),
            None,
            ComponentOutcome::InvalidQuantity,
            above_zero,
        ),
        (
            "a note of 121 characters",
            None,
            Some("a".repeat(121)),
            ComponentOutcome::InvalidNote,
            "the note of a component has more than 120 characters",
        ),
        (
            "a note that holds a zero width space",
            None,
            Some("pour\u{200B}les moules".to_string()),
            ComponentOutcome::InvalidNote,
            control_or_format,
        ),
        (
            "a note on two lines",
            None,
            Some("pour\nles moules".to_string()),
            ComponentOutcome::InvalidNote,
            control_or_format,
        ),
    ] {
        let recipe = a_recipe_of_three().build();

        let adding = recipe.add_component(&ComponentAddition {
            quantity: quantity.clone().unwrap_or_else(two_hundred_grams),
            note: note.clone(),
            ..the_flour_of(new(), two_hundred_grams())
        });
        let changing = recipe.change_component(
            second(),
            &ComponentChange {
                quantity,
                note: note.map(Some),
                loss: None,
                offer: None,
                variant: None,
                on_demand: None,
            },
            None,
        );

        assert_eq!(
            (adding, changing),
            refused_twice(outcome, message),
            "{what}"
        );
    }
}

#[test]
fn the_components_refuse_to_add_and_to_change_a_component_for_its_quantity_first_when_its_quantity_and_its_note_are_both_wrong()
 {
    let recipe = a_recipe_of_three().build();
    let note = "a".repeat(121);

    let adding = recipe.add_component(&ComponentAddition {
        note: Some(note.clone()),
        ..the_flour_of(new(), grams(0))
    });
    let changing = recipe.change_component(
        second(),
        &ComponentChange {
            quantity: Some(grams(0)),
            note: Some(Some(note)),
            loss: None,
            offer: None,
            variant: None,
            on_demand: None,
        },
        None,
    );

    assert_eq!(
        (adding, changing),
        refused_twice(
            ComponentOutcome::InvalidQuantity,
            "the quantity of a component is above zero, such as 250 g"
        )
    );
}

#[test]
fn the_components_take_a_note_that_holds_an_emoji_sequence_kept_with_the_zero_width_joiner_that_holds_it_together()
 {
    let with_a_cook = format!("pour {COOK}");
    let recipe = a_recipe_of_three().build();

    let added = recipe
        .add_component(&ComponentAddition {
            note: Some(with_a_cook.clone()),
            ..the_flour_of(new(), two_hundred_grams())
        })
        .expect("an addition");
    let changed = recipe
        .change_component(
            second(),
            &ComponentChange {
                note: Some(Some(with_a_cook.clone())),
                ..ComponentChange::default()
            },
            None,
        )
        .expect("a change");

    assert_eq!(added.note(), Some(with_a_cook.as_str()));
    assert_eq!(changed.after.note(), Some(with_a_cook.as_str()));
}

#[test]
fn the_components_take_a_note_of_120_characters() {
    let added = a_recipe()
        .build()
        .add_component(&ComponentAddition {
            note: Some("a".repeat(120)),
            ..the_flour_of(new(), two_hundred_grams())
        })
        .expect("an addition");

    assert_eq!(added.note(), Some("a".repeat(120).as_str()));
}

#[test]
fn the_components_change_the_quantity_and_the_note_of_the_component_asked_for_where_it_is() {
    let recipe = a_recipe()
        .with([
            a_component()
                .with_id(second())
                .at(5)
                .noted("pour les moules"),
            a_component().with_id(third()).at(7),
            a_component().with_id(first()).at(2),
        ])
        .build();

    assert_eq!(
        recipe.change_component(
            second(),
            &ComponentChange {
                quantity: Some(two_hundred_grams()),
                note: Some(None),
                loss: None,
                offer: None,
                variant: None,
                on_demand: None,
            },
            None,
        ),
        Ok(ComponentChanged {
            before: a_component()
                .with_id(second())
                .at(5)
                .noted("pour les moules")
                .build(),
            after: a_component()
                .with_id(second())
                .at(5)
                .measuring(two_hundred_grams())
                .build(),
            changed_fields: vec![ComponentField::Quantity, ComponentField::Note],
        })
    );
}

#[test]
fn the_components_say_which_fields_differ_when_a_change_gives_a_value() {
    let quantity = |quantity: Quantity| ComponentChange {
        quantity: Some(quantity),
        ..ComponentChange::default()
    };
    for (what, change, changed_fields) in [
        ("the quantity it has", quantity(grams(250)), vec![]),
        (
            "the same quantity in another unit",
            quantity(Quantity::of(Ratio::of(1, 4), Unit::Kilogram)),
            vec![ComponentField::Quantity],
        ),
        (
            "the number it has in a unit of another dimension",
            quantity(Quantity::of(250, Unit::Millilitre)),
            vec![ComponentField::Quantity],
        ),
        (
            "an empty note when it has none",
            ComponentChange {
                note: Some(Some(" ".to_string())),
                ..ComponentChange::default()
            },
            vec![],
        ),
        ("nothing", ComponentChange::default(), vec![]),
    ] {
        let recipe = a_recipe_of_three().build();

        assert_eq!(
            recipe
                .change_component(first(), &change, None)
                .map(|changed| changed.changed_fields),
            Ok(changed_fields),
            "{what}"
        );
    }
}

#[test]
fn the_components_remove_the_component_asked_for_and_no_other() {
    assert_eq!(
        a_recipe_of_three().build().remove_component(second()),
        Ok(a_component().with_id(second()).at(5).build())
    );
}

#[test]
fn the_components_refuse_to_change_and_to_remove_a_component_the_recipe_does_not_have() {
    let message = "the component is not one of the components of the recipe";
    let recipe = a_recipe_of_three().build();

    assert_eq!(
        recipe.change_component(
            new(),
            &ComponentChange {
                note: Some(Some("pour les moules".to_string())),
                ..ComponentChange::default()
            },
            None,
        ),
        Err(refused(
            ComponentChangedOutcome::NotAComponentOfTheRecipe,
            message
        ))
    );
    assert_eq!(
        recipe.remove_component(new()),
        Err(refused(
            ComponentRemovingOutcome::NotAComponentOfTheRecipe,
            message
        ))
    );
}

#[test]
fn a_recipe_takes_a_component_at_the_greatest_whole_number_the_interface_counts_exactly() {
    let last = (1_i64 << 53) - 1;

    let recipe = a_recipe()
        .with([a_component().with_id(first()).at(last)])
        .build();

    assert_eq!(recipe.components()[0].position(), last);
}

// The steps of a recipe, beyond the TypeScript.

/// Three example steps at the positions given, in that order.
fn three_steps_at(positions: [i64; 3]) -> Vec<StepDescription> {
    positions
        .into_iter()
        .zip([0xb1_u128, 0xb2, 0xb3])
        .map(|(position, last)| {
            a_step()
                .with_id(Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last).into())
                .at(position)
                .description()
        })
        .collect()
}

#[test]
fn a_recipe_keeps_its_steps_in_the_order_of_their_positions_whatever_the_order_they_are_given_in() {
    let recipe = Recipe::of(
        &tart("Tarte exemple", eight_parts()),
        &[],
        &three_steps_at([3, 1, 2]),
    )
    .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    let positions: Vec<i64> = recipe.steps().iter().map(|step| step.position()).collect();
    assert_eq!(positions, [1, 2, 3]);
}

#[test]
fn a_recipe_is_refused_with_steps_whose_positions_do_not_follow_each_other_from_1_each_its_own() {
    for (what, positions) in [
        ("a hole", [1, 2, 4]),
        ("two steps at one position", [1, 2, 2]),
        ("a first position of 2", [2, 3, 4]),
        ("a position of zero", [0, 1, 2]),
    ] {
        assert_eq!(
            Recipe::of(
                &tart("Tarte exemple", eight_parts()),
                &[],
                &three_steps_at(positions)
            ),
            Err(refused(
                RecipeWithComponentsOutcome::InvalidStepPositions,
                "the steps of a recipe each have a position of their own, following each other from 1"
            )),
            "{what}"
        );
    }
}

#[test]
fn a_recipe_is_refused_for_the_step_the_domain_refuses_first_when_its_steps_also_leave_a_hole() {
    let mut steps = three_steps_at([1, 2, 5]);
    steps[1].content.text = String::new();

    assert_eq!(
        Recipe::of(&tart("Tarte exemple", eight_parts()), &[], &steps),
        Err(refused(
            RecipeWithComponentsOutcome::Step(StepOutcome::InvalidText),
            "the text of a step is empty: expected 1 to 2000 characters"
        ))
    );
}

#[test]
fn a_recipe_is_refused_for_a_component_the_domain_refuses_before_a_step_it_refuses() {
    let mut steps = three_steps_at([1, 2, 3]);
    steps[0].content.text = String::new();
    let zero = a_component()
        .with_id(first())
        .measuring(grams(0))
        .description();

    assert_eq!(
        Recipe::of(&tart("Tarte exemple", eight_parts()), &[zero], &steps),
        Err(refused(
            RecipeWithComponentsOutcome::Component(ComponentOutcome::InvalidQuantity),
            "the quantity of a component is above zero, such as 250 g"
        ))
    );
}

#[test]
fn a_recipe_differs_by_its_steps_alone_and_keeps_them_when_its_name_changes() {
    let with_steps = a_recipe().with_steps([a_step()]).build();
    let without = a_recipe().build();

    let changing = with_steps
        .changed_by(&RecipeChange {
            name: Some("Tarte renommée exemple".to_string()),
            r#yield: None,
            category_id: None,
            icon: None,
            piece_weight_after_baking: None,
            without_nutrition_values: None,
        })
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    assert_ne!(with_steps, without);
    assert_eq!(changing.recipe.steps(), with_steps.steps());
}

// The steps put back in an order (CPT-16.7, the undo of a move).

fn step_of(last: u128) -> StepId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last).into()
}

/// The example recipe with its three steps 0xb1, 0xb2, 0xb3, in that order.
fn with_three_steps() -> Recipe {
    Recipe::of(
        &tart("Tarte exemple", eight_parts()),
        &[],
        &three_steps_at([1, 2, 3]),
    )
    .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

fn in_turn(steps: &[Step]) -> Vec<(StepId, i64)> {
    steps
        .iter()
        .map(|step| (step.id(), step.position()))
        .collect()
}

#[test]
fn the_steps_put_in_an_order_take_it_and_say_which_moved() {
    let moving =
        with_three_steps().steps_in_the_order(&[step_of(0xb3), step_of(0xb1), step_of(0xb2)]);

    assert_eq!(
        in_turn(&moving.steps),
        vec![(step_of(0xb3), 1), (step_of(0xb1), 2), (step_of(0xb2), 3)]
    );
    assert_eq!(
        in_turn(&moving.moved),
        vec![(step_of(0xb3), 1), (step_of(0xb1), 2), (step_of(0xb2), 3)]
    );
}

#[test]
fn the_steps_put_in_their_own_order_move_none() {
    let recipe = with_three_steps();

    let moving = recipe.steps_in_the_order(&[step_of(0xb1), step_of(0xb2), step_of(0xb3)]);

    assert_eq!(moving.steps, recipe.steps());
    assert_eq!(moving.moved, vec![]);
}

#[test]
fn an_identifier_given_twice_or_of_no_step_is_skipped_and_a_step_not_given_comes_last() {
    let moving = with_three_steps().steps_in_the_order(&[
        step_of(0xb2),
        step_of(0xc9),
        step_of(0xb2),
        step_of(0xb1),
    ]);

    assert_eq!(
        in_turn(&moving.steps),
        vec![(step_of(0xb2), 1), (step_of(0xb1), 2), (step_of(0xb3), 3)]
    );
    assert_eq!(
        in_turn(&moving.moved),
        vec![(step_of(0xb2), 1), (step_of(0xb1), 2)]
    );
}
