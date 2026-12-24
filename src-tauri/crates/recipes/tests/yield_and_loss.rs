//! The cases of the TypeScript's yield and loss (removed in CPT-07.27), each kept, but the noun
//! that is not well formed (a lone surrogate), which a Rust string cannot hold.

use comptoir_kernel::{Quantity, Ratio, Refusal, Unit};
use comptoir_recipes::testing::{
    a_component, a_recipe, an_ingredient_article, example_article_id, example_recipe_id,
};
use comptoir_recipes::{
    ComponentAddingOutcome, ComponentAddition, ComponentChange, ComponentChangedOutcome,
    ComponentField, ComponentHeldContent, ComponentId, ComponentOutcome, Loss, LossOutcome,
    NestedRecipe, Recipe, RecipeChange, RecipeField, RecipeId, RecipeOutcome, Yield,
    YieldDescription, YieldOutcome,
};
use uuid::Uuid;

fn nested_id() -> RecipeId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00e2).into()
}

fn first() -> ComponentId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0071).into()
}

fn second() -> ComponentId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0072).into()
}

fn third() -> ComponentId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0073).into()
}

const RULE_OF_A_LOSS: &str =
    "the loss of an ingredient is a percentage of at least 0 and below 100, such as 20 for 20 %";
const LOSS_OF_A_NESTED_RECIPE: &str = "a loss is set on an ingredient only, never on a nested recipe: what a recipe loses is in its yield";

fn eight_pieces() -> Quantity {
    Quantity::of(8, Unit::Piece)
}

fn grams(value: impl Into<Ratio>) -> Quantity {
    Quantity::of(value, Unit::Gram)
}

fn percent(numerator: i64, denominator: i64) -> Ratio {
    Ratio::of(numerator, denominator)
}

/// Ten to a power, as a whole ratio.
fn ten_to(power: u32) -> Ratio {
    Ratio::from(comptoir_kernel::BigInt::from(10).pow(power))
}

fn refused_noun(what: &str) -> Result<Yield, Refusal<YieldOutcome>> {
    Err(Refusal {
        outcome: YieldOutcome::InvalidYieldNoun,
        message: format!("the noun of a piece of a yield {what}"),
    })
}

/// The loss of a percentage, or a panic: these tests give only percentages a loss takes.
fn loss_of(percentage: Ratio) -> Loss {
    Loss::of(percentage).unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

fn invalid_loss() -> Result<Loss, Refusal<LossOutcome>> {
    Err(Refusal {
        outcome: LossOutcome::InvalidLoss,
        message: RULE_OF_A_LOSS.to_string(),
    })
}

// The yield of a recipe.

#[test]
fn the_yield_is_a_number_of_pieces_with_the_noun_of_a_piece_a_mass_or_a_volume_without_one() {
    for (what, quantity, noun, kept) in [
        (
            "a number of pieces with the noun of a piece",
            eight_pieces(),
            Some(" parts "),
            Some("parts"),
        ),
        ("a mass without a noun", grams(1200), None, None),
        (
            "a volume without a noun",
            Quantity::of(2, Unit::Litre),
            Some("  "),
            None,
        ),
    ] {
        let defined = Yield::define(quantity.clone(), noun)
            .unwrap_or_else(|refusal| panic!("{what}: {}", refusal.message));
        assert_eq!(
            (defined.quantity(), defined.noun()),
            (&quantity, kept),
            "{what}"
        );
    }
}

#[test]
fn cpt_07_1_ac1_the_yield_is_refused_with_a_quantity_of_zero_or_below() {
    for (what, quantity) in [
        ("zero", Quantity::of(0, Unit::Piece)),
        ("below zero", Quantity::of(-1, Unit::Kilogram)),
    ] {
        assert_eq!(
            Yield::define(quantity, Some("parts")),
            Err(Refusal {
                outcome: YieldOutcome::InvalidYield,
                message:
                    "the yield of a recipe is a quantity above zero, such as 8 pieces or 1,2 kg"
                        .to_string(),
            }),
            "{what}"
        );
    }
}

#[test]
fn the_yield_is_refused_for_a_noun_missing_for_pieces_given_otherwise_too_long_or_holding_a_control_or_format_character()
 {
    let required =
        "is required for a yield in pieces: expected 1 to 40 characters, such as \"parts\"";
    let control_or_format = "holds a control or format character, such as a tab or a line break";
    let forty_one = "a".repeat(41);
    for (what, quantity, noun, said) in [
        ("in pieces without a noun", eight_pieces(), None, required),
        (
            "in pieces with a noun that is empty once trimmed",
            eight_pieces(),
            Some("  "),
            required,
        ),
        (
            "that is a mass with a noun",
            grams(1200),
            Some("parts"),
            "is given for a yield in pieces only: this yield is in gram",
        ),
        (
            "that is a volume with a noun",
            Quantity::of(2, Unit::Litre),
            Some("parts"),
            "is given for a yield in pieces only: this yield is in litre",
        ),
        (
            "with a noun of 41 characters",
            eight_pieces(),
            Some(forty_one.as_str()),
            "has more than 40 characters",
        ),
        (
            "with a noun on two lines",
            eight_pieces(),
            Some("parts\nfines"),
            control_or_format,
        ),
        (
            "with a noun that holds an emoji sequence, which the rule of a name refuses",
            eight_pieces(),
            Some("parts \u{1F469}\u{200D}\u{1F373}"),
            control_or_format,
        ),
    ] {
        assert_eq!(Yield::define(quantity, noun), refused_noun(said), "{what}");
    }
}

#[test]
fn the_yield_has_a_noun_of_40_characters_at_most() {
    assert!(Yield::define(eight_pieces(), Some(&"a".repeat(40))).is_ok());
}

// The loss of an ingredient.

#[test]
fn cpt_07_3_ac1_a_loss_of_20_percent_makes_80_g_of_an_ingredient_a_quantity_bought_of_100_g() {
    assert_eq!(
        loss_of(percent(20, 1)).quantity_bought_for(&grams(80)),
        grams(100)
    );
}

#[test]
fn a_loss_makes_the_quantity_bought_exact_and_in_the_unit_of_the_quantity() {
    for (what, quantity, percentage, bought) in [
        (
            "70 g with a loss of 12,5 % is 80 g",
            grams(70),
            percent(25, 2),
            grams(80),
        ),
        (
            "100 g with a loss of 1/3 % is 30 000/299 g, never rounded",
            grams(100),
            percent(1, 3),
            grams(Ratio::of(30_000, 299)),
        ),
        (
            "1,5 l with a loss of 99,9 % is 1500 l, in the unit of the quantity",
            Quantity::of(Ratio::of(3, 2), Unit::Litre),
            percent(999, 10),
            Quantity::of(1500, Unit::Litre),
        ),
        (
            "3 pieces with a loss of 0 % is 3 pieces",
            Quantity::of(3, Unit::Piece),
            percent(0, 1),
            Quantity::of(3, Unit::Piece),
        ),
    ] {
        assert_eq!(
            loss_of(percentage).quantity_bought_for(&quantity),
            bought,
            "{what}"
        );
    }
}

#[test]
fn a_loss_is_0_percent_just_above_it_and_just_below_100_percent() {
    let one = Ratio::from(1);
    for (what, percentage) in [
        ("0 %", percent(0, 1)),
        (
            "just above 0 %",
            one.divided_by(&ten_to(39)).expect("a power of ten"),
        ),
        (
            "just below 100 %",
            ten_to(40)
                .minus(&one)
                .divided_by(&ten_to(38))
                .expect("a power of ten"),
        ),
    ] {
        assert_eq!(
            Loss::of(percentage.clone()).map(|loss| loss.percentage().clone()),
            Ok(percentage),
            "{what}"
        );
    }
}

#[test]
fn cpt_07_3_ac4_a_loss_is_refused_at_100_percent_above_it_or_below_0_and_the_refusal_names_the_rule()
 {
    let one = Ratio::from(1);
    for (what, percentage) in [
        ("100 %", percent(100, 1)),
        (
            "just above 100 %",
            ten_to(40)
                .plus(&one)
                .divided_by(&ten_to(38))
                .expect("a power of ten"),
        ),
        ("150 %", percent(150, 1)),
        (
            "just below 0 %",
            Ratio::from(-1)
                .divided_by(&ten_to(39))
                .expect("a power of ten"),
        ),
        ("-20 %", percent(-20, 1)),
    ] {
        assert_eq!(Loss::of(percentage), invalid_loss(), "{what}");
    }
}

#[test]
fn a_loss_is_the_same_as_another_of_the_same_percentage_written_otherwise() {
    assert_eq!(loss_of(percent(25, 2)), loss_of(percent(125, 10)));
    assert_ne!(loss_of(percent(25, 2)), loss_of(percent(12, 1)));
}

// The loss of a component.

#[test]
fn cpt_07_3_ac1_a_loss_of_20_percent_makes_an_ingredient_of_80_g_a_quantity_bought_of_100_g_and_none_its_quantity()
 {
    let with_a_loss = a_component()
        .measuring(grams(80))
        .losing(percent(20, 1))
        .build();
    let without = a_component().measuring(grams(80)).build();

    assert_eq!(
        (
            with_a_loss.loss().map(Loss::percentage),
            with_a_loss.quantity_bought()
        ),
        (Some(&percent(20, 1)), Some(grams(100)))
    );
    assert_eq!(
        (without.loss(), without.quantity_bought()),
        (None, Some(grams(80)))
    );
}

#[test]
fn a_loss_of_0_percent_is_kept_as_no_loss_with_the_same_quantity_bought() {
    let component = a_component()
        .measuring(grams(80))
        .losing(percent(0, 1))
        .build();

    assert_eq!(
        component.content(),
        &ComponentHeldContent::Ingredient {
            article_id: example_article_id(),
            loss: None,
            offer_id: None,
            variant_id: None,
        }
    );
    assert_eq!(component.quantity_bought(), Some(grams(80)));
}

#[test]
fn cpt_07_3_ac3_a_nested_recipe_has_no_quantity_bought_it_is_counted_from_its_own_recipe() {
    assert_eq!(
        a_component().nesting(nested_id()).build().quantity_bought(),
        None
    );
}

#[test]
fn cpt_07_3_ac3_a_loss_on_a_nested_recipe_is_refused_a_loss_of_0_percent_too() {
    for percentage in [percent(20, 1), percent(0, 1)] {
        assert_eq!(
            a_component()
                .nesting(nested_id())
                .losing(percentage.clone())
                .definition(),
            Err(Refusal {
                outcome: ComponentOutcome::InvalidLoss,
                message: LOSS_OF_A_NESTED_RECIPE.to_string(),
            }),
            "{percentage}"
        );
    }
}

#[test]
fn cpt_07_3_ac4_a_component_with_a_loss_of_100_percent_is_refused_naming_the_rule_and_the_field() {
    let refusal = a_recipe()
        .with_id(example_recipe_id())
        .build()
        .add_component(&ComponentAddition {
            id: first(),
            article: an_ingredient_article(),
            quantity: grams(80),
            note: None,
            loss: Some(percent(100, 1)),
            offer_id: None,
            variant_id: None,
        })
        .expect_err("a refusal");

    assert_eq!(
        refusal,
        Refusal {
            outcome: ComponentAddingOutcome::Component(ComponentOutcome::InvalidLoss),
            message: RULE_OF_A_LOSS.to_string(),
        }
    );
    let ComponentAddingOutcome::Component(outcome) = refusal.outcome else {
        panic!("a refusal of the component");
    };
    assert_eq!(outcome.field(), ComponentField::Loss);
}

// Changing the loss of a component.

/// The example tart with three components of the example flour, at positions that do not follow
/// each other: the second has a note and a loss of 20 %, the others have neither.
fn a_tart_of_three() -> Recipe {
    a_recipe()
        .with_id(example_recipe_id())
        .with([
            a_component().with_id(first()).measuring(grams(250)).at(2),
            a_component()
                .with_id(second())
                .measuring(grams(80))
                .noted("pour les moules")
                .losing(percent(20, 1))
                .at(5),
            a_component().with_id(third()).measuring(grams(30)).at(7),
        ])
        .build()
}

fn losing(loss: Option<Ratio>) -> ComponentChange {
    ComponentChange {
        loss: Some(loss),
        ..ComponentChange::default()
    }
}

fn refused_change(outcome: ComponentOutcome, message: &str) -> Refusal<ComponentChangedOutcome> {
    Refusal {
        outcome: ComponentChangedOutcome::Component(outcome),
        message: message.to_string(),
    }
}

#[test]
fn cpt_07_3_ac2_a_change_of_the_loss_alone_sets_changes_or_removes_it_and_keeps_the_quantity_and_the_note()
 {
    for (what, component_id, loss, kept) in [
        (
            "sets a loss on a component that has none",
            first(),
            Some(percent(60, 1)),
            Some(percent(60, 1)),
        ),
        (
            "changes the loss of a component",
            second(),
            Some(percent(25, 2)),
            Some(percent(25, 2)),
        ),
        (
            "removes the loss of a component given as none",
            second(),
            None,
            None,
        ),
        (
            "removes the loss of a component given as 0 %",
            second(),
            Some(percent(0, 1)),
            None,
        ),
    ] {
        let recipe = a_tart_of_three();
        let before = recipe.find(component_id).expect("a component").clone();

        let changed = recipe
            .change_component(component_id, &losing(loss), None)
            .unwrap_or_else(|refusal| panic!("{what}: {}", refusal.message));

        assert_eq!(changed.before, before, "{what}");
        assert_eq!(changed.changed_fields, [ComponentField::Loss], "{what}");
        let after = &changed.after;
        assert_eq!(
            (after.id(), after.quantity(), after.note(), after.position()),
            (
                before.id(),
                before.quantity(),
                before.note(),
                before.position()
            ),
            "{what}"
        );
        assert_eq!(after.loss().map(Loss::percentage), kept.as_ref(), "{what}");
    }
}

#[test]
fn cpt_07_3_ac2_a_change_of_the_quantity_alone_of_a_component_that_has_a_loss_and_a_note_keeps_both()
 {
    let changed = a_tart_of_three()
        .change_component(
            second(),
            &ComponentChange {
                quantity: Some(grams(120)),
                ..ComponentChange::default()
            },
            None,
        )
        .expect("a change");

    let after = &changed.after;
    assert_eq!(
        (
            after.quantity(),
            after.note(),
            after.loss().map(Loss::percentage),
            after.quantity_bought()
        ),
        (
            &grams(120),
            Some("pour les moules"),
            Some(&percent(20, 1)),
            Some(grams(150))
        )
    );
    assert_eq!(changed.changed_fields, [ComponentField::Quantity]);
}

#[test]
fn a_change_changes_nothing_when_it_gives_the_loss_a_component_has_or_none_to_one_that_has_none() {
    for (what, component_id, loss) in [
        (
            "the loss it has, written otherwise",
            second(),
            Some(percent(40, 2)),
        ),
        ("no loss to a component that has none", first(), None),
        (
            "a loss of 0 % to a component that has none",
            third(),
            Some(percent(0, 1)),
        ),
    ] {
        let recipe = a_tart_of_three();
        let component = recipe.find(component_id).expect("a component").clone();

        let changed = recipe
            .change_component(component_id, &losing(loss), None)
            .unwrap_or_else(|refusal| panic!("{what}: {}", refusal.message));

        assert_eq!(
            (changed.before, changed.after, changed.changed_fields),
            (component.clone(), component, vec![]),
            "{what}"
        );
    }
}

#[test]
fn cpt_07_3_ac4_a_change_refuses_a_quantity_of_zero_before_a_loss_of_100_percent_and_a_note_too_long_before_that_loss()
 {
    let recipe = a_tart_of_three();

    let outcome_of = |change: ComponentChange| {
        recipe
            .change_component(second(), &change, None)
            .map_err(|refusal| (refusal.outcome, refusal.message))
    };
    assert_eq!(
        outcome_of(ComponentChange {
            quantity: Some(grams(0)),
            note: None,
            loss: Some(Some(percent(100, 1))),
            offer: None,
            variant: None,
            on_demand: None,
        })
        .map(|_| ()),
        Err((
            ComponentChangedOutcome::Component(ComponentOutcome::InvalidQuantity),
            "the quantity of a component is above zero, such as 250 g".to_string()
        ))
    );
    assert_eq!(
        outcome_of(ComponentChange {
            quantity: None,
            note: Some(Some("a".repeat(121))),
            loss: Some(Some(percent(100, 1))),
            offer: None,
            variant: None,
            on_demand: None,
        })
        .map(|_| ()),
        Err((
            ComponentChangedOutcome::Component(ComponentOutcome::InvalidNote),
            "the note of a component has more than 120 characters".to_string()
        ))
    );
    assert_eq!(
        recipe.change_component(second(), &losing(Some(percent(-1, 1))), None),
        Err(refused_change(
            ComponentOutcome::InvalidLoss,
            RULE_OF_A_LOSS
        ))
    );
}

#[test]
fn cpt_07_3_ac3_a_change_refuses_a_loss_on_a_nested_recipe_after_a_quantity_of_another_dimension_and_takes_none_which_changes_nothing()
 {
    let nested = a_recipe()
        .with_id(nested_id())
        .named("Pâte sucrée exemple")
        .build();
    let nested = NestedRecipe {
        id: nested.id(),
        name: nested.name().clone(),
        r#yield: nested.r#yield().clone(),
        category_id: nested.category_id(),
        icon: nested.icon(),
    };
    let recipe = a_recipe()
        .with_id(example_recipe_id())
        .with([a_component()
            .with_id(first())
            .nesting(nested_id())
            .measuring(Quantity::of(2, Unit::Piece))])
        .build();
    let refusal = refused_change(ComponentOutcome::InvalidLoss, LOSS_OF_A_NESTED_RECIPE);

    assert_eq!(
        recipe.change_component(first(), &losing(Some(percent(20, 1))), None),
        Err(refusal.clone())
    );
    assert_eq!(
        recipe.change_component(
            first(),
            &ComponentChange {
                quantity: None,
                note: Some(Some("abaisse".to_string())),
                loss: Some(Some(percent(0, 1))),
                offer: None,
                variant: None,
                on_demand: None,
            },
            None,
        ),
        Err(refusal)
    );
    assert_eq!(
        recipe
            .change_component(
                first(),
                &ComponentChange {
                    quantity: Some(grams(300)),
                    note: None,
                    loss: Some(Some(percent(20, 1))),
                    offer: None,
                    variant: None,
                    on_demand: None,
                },
                Some(&nested),
            )
            .map_err(|refusal| refusal.outcome)
            .map(|_| ()),
        Err(ComponentChangedOutcome::Component(
            ComponentOutcome::InvalidQuantity
        ))
    );
    assert_eq!(
        recipe
            .change_component(first(), &losing(None), None)
            .map(|changed| changed.changed_fields),
        Ok(vec![])
    );
}

// The weight of a piece after baking and the mark without nutrition values (CPT-26.18).

const RULE_OF_A_WEIGHT: &str =
    "the weight of a piece after baking is a mass above zero, such as 100 g";

fn weighing(weight: Option<Quantity>) -> RecipeChange {
    RecipeChange {
        piece_weight_after_baking: Some(weight),
        ..RecipeChange::default()
    }
}

fn refused_weight(
    outcome: RecipeOutcome,
    message: &str,
) -> Result<Vec<RecipeField>, Refusal<RecipeOutcome>> {
    Err(Refusal {
        outcome,
        message: message.to_string(),
    })
}

#[test]
fn cpt_26_18_ac2_a_recipe_in_pieces_takes_a_weight_after_baking_keeps_it_through_other_changes_and_gives_it_up()
 {
    let tart = a_recipe().build();
    assert_eq!(tart.piece_weight_after_baking(), None);
    assert!(!tart.without_nutrition_values());

    let weighed = tart
        .changed_by(&weighing(Some(grams(70))))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(
        weighed.changed_fields,
        vec![RecipeField::PieceWeightAfterBaking]
    );
    assert_eq!(weighed.recipe.piece_weight_after_baking(), Some(&grams(70)));
    let renamed = weighed
        .recipe
        .changed_by(&RecipeChange {
            name: Some("Tarte exemple renommée".to_string()),
            r#yield: Some(YieldDescription {
                quantity: Quantity::of(10, Unit::Piece),
                noun: Some("parts".to_string()),
            }),
            ..RecipeChange::default()
        })
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(renamed.recipe.piece_weight_after_baking(), Some(&grams(70)));
    assert_eq!(
        weighed
            .recipe
            .changed_by(&weighing(Some(grams(70))))
            .map(|changing| changing.changed_fields),
        Ok(vec![])
    );
    let given_up = weighed
        .recipe
        .changed_by(&weighing(None))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(
        given_up.changed_fields,
        vec![RecipeField::PieceWeightAfterBaking]
    );
    assert_eq!(given_up.recipe, tart);
}

#[test]
fn cpt_26_18_ac3_a_weight_after_baking_of_zero_or_in_litres_is_refused_and_one_for_a_yield_in_a_mass()
 {
    let tart = a_recipe().build();
    for (what, weight) in [
        ("zero", grams(0)),
        ("below zero", grams(-5)),
        ("in litres", Quantity::of(1, Unit::Litre)),
        ("in pieces", Quantity::of(1, Unit::Piece)),
    ] {
        assert_eq!(
            tart.changed_by(&weighing(Some(weight)))
                .map(|changing| changing.changed_fields),
            refused_weight(RecipeOutcome::InvalidWeight, RULE_OF_A_WEIGHT),
            "{what}"
        );
    }
    assert_eq!(
        RecipeOutcome::InvalidWeight.field(),
        RecipeField::PieceWeightAfterBaking
    );
    let cream = a_recipe()
        .yielding(Quantity::of(Ratio::of(3, 2), Unit::Kilogram), None)
        .build();
    assert_eq!(
        cream
            .changed_by(&weighing(Some(grams(100))))
            .map(|changing| changing.changed_fields),
        refused_weight(
            RecipeOutcome::NotInPieces,
            "the weight of a piece after baking is given for a yield in pieces only: this yield is in kilogram",
        )
    );
    assert_eq!(
        RecipeOutcome::NotInPieces.field(),
        RecipeField::PieceWeightAfterBaking
    );
}

#[test]
fn cpt_26_18_a_yield_that_leaves_pieces_gives_up_the_weight_after_baking_unless_one_is_given() {
    let weighed = a_recipe().weighing_after_baking(grams(100)).build();
    let in_a_mass = || YieldDescription {
        quantity: Quantity::of(Ratio::of(3, 2), Unit::Kilogram),
        noun: None,
    };

    let changing = weighed
        .changed_by(&RecipeChange {
            r#yield: Some(in_a_mass()),
            ..RecipeChange::default()
        })
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    assert_eq!(
        changing.changed_fields,
        vec![
            RecipeField::Yield,
            RecipeField::YieldNoun,
            RecipeField::PieceWeightAfterBaking
        ]
    );
    assert_eq!(changing.recipe.piece_weight_after_baking(), None);
    assert_eq!(
        weighed
            .changed_by(&RecipeChange {
                r#yield: Some(in_a_mass()),
                piece_weight_after_baking: Some(Some(grams(100))),
                ..RecipeChange::default()
            })
            .map(|changing| changing.changed_fields)
            .map_err(|refusal| refusal.outcome),
        Err(RecipeOutcome::NotInPieces)
    );
}

#[test]
fn cpt_26_18_ac1_a_recipe_is_marked_without_nutrition_values_and_the_mark_taken_away_and_both_go_with_a_copy()
 {
    let tea = a_recipe().build();

    let marked = tea
        .changed_by(&RecipeChange {
            without_nutrition_values: Some(true),
            ..RecipeChange::default()
        })
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let unmarked = marked
        .recipe
        .changed_by(&RecipeChange {
            without_nutrition_values: Some(false),
            ..RecipeChange::default()
        })
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    assert_eq!(
        marked.changed_fields,
        vec![RecipeField::WithoutNutritionValues]
    );
    assert!(marked.recipe.without_nutrition_values());
    assert_eq!(unmarked.recipe, tea);
    let weighed_and_marked = a_recipe()
        .weighing_after_baking(grams(100))
        .without_nutrition_values()
        .build();
    let copy = weighed_and_marked.copied_as(nested_id(), weighed_and_marked.name().clone(), || {
        Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0074)
    });
    assert_eq!(copy.piece_weight_after_baking(), Some(&grams(100)));
    assert!(copy.without_nutrition_values());
}

#[test]
fn cpt_26_18_a_recipe_kept_with_a_weight_for_a_yield_in_a_mass_is_refused() {
    let mut description = a_recipe().yielding(grams(1500), None).description();
    description.piece_weight_after_baking = Some(grams(100));
    assert_eq!(
        Recipe::define(&description)
            .map_err(|refusal| refusal.outcome)
            .map(|_| ()),
        Err(RecipeOutcome::NotInPieces)
    );
    description.r#yield = YieldDescription {
        quantity: eight_pieces(),
        noun: Some("parts".to_string()),
    };
    assert_eq!(
        Recipe::define(&description)
            .map(|recipe| recipe.piece_weight_after_baking().cloned())
            .map_err(|refusal| refusal.outcome),
        Ok(Some(grams(100)))
    );
}
