//! The cases of the TypeScript's nesting (removed in CPT-07.27), each kept: whether a recipe may
//! hold another, then a nested recipe among the components of a recipe.

use std::panic::{AssertUnwindSafe, catch_unwind};

use comptoir_kernel::{Quantity, Ratio, Refusal, Unit};
use comptoir_recipes::testing::{a_component, a_recipe};
use comptoir_recipes::{
    Component, ComponentChange, ComponentChangedOutcome, ComponentField, ComponentId,
    ComponentOutcome, NamedRecipe, NestedRecipe, NestedRecipeAddingOutcome, NestedRecipeAddition,
    Nesting, NestingOutcome, Recipe, nesting_of,
};
use uuid::Uuid;

// Example recipes: a tart that holds a cream and a pastry, the cream holding a syrup.

fn named(id: u128, name: &str) -> NamedRecipe {
    NamedRecipe {
        id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | id).into(),
        name: name.to_string(),
    }
}

fn tart() -> NamedRecipe {
    named(0xe1, "Tarte exemple")
}

fn cream() -> NamedRecipe {
    named(0xe2, "Crème exemple")
}

fn pastry() -> NamedRecipe {
    named(0xe3, "Pâte sucrée exemple")
}

fn syrup() -> NamedRecipe {
    named(0xe4, "Sirop exemple")
}

fn glaze() -> NamedRecipe {
    named(0xe5, "Nappage exemple")
}

fn holds(holder: &NamedRecipe, nested: &NamedRecipe) -> Nesting {
    Nesting {
        holder: holder.clone(),
        nested: nested.clone(),
    }
}

fn refused_with(path: &[NamedRecipe], message: &str) -> Result<(), Refusal<NestingOutcome>> {
    Err(Refusal {
        outcome: NestingOutcome::RecipeWouldContainItself {
            path: path.to_vec(),
        },
        message: message.to_string(),
    })
}

// Whether a recipe may hold another.

#[test]
fn a_recipe_may_hold_a_recipe_that_holds_nothing_and_one_whose_nested_recipes_never_lead_back() {
    assert_eq!(nesting_of(&tart(), cream().id, &[]), Ok(()));
    assert_eq!(
        nesting_of(
            &tart(),
            cream().id,
            &[holds(&cream(), &syrup()), holds(&syrup(), &glaze())]
        ),
        Ok(())
    );
}

#[test]
fn a_recipe_may_hold_a_recipe_that_two_of_its_components_already_hold_a_recipe_nested_twice_is_no_cycle()
 {
    // The tart would hold the cream and the pastry, which both hold the syrup.
    assert_eq!(
        nesting_of(
            &tart(),
            pastry().id,
            &[holds(&pastry(), &syrup()), holds(&cream(), &syrup())]
        ),
        Ok(())
    );
}

#[test]
fn cpt_07_2_ac2_a_recipe_is_refused_as_a_component_of_itself_and_named_twice() {
    assert_eq!(
        nesting_of(&tart(), tart().id, &[]),
        refused_with(
            &[tart(), tart()],
            "the recipe \"Tarte exemple\" would contain itself: \"Tarte exemple\" would hold \"Tarte exemple\""
        )
    );
}

#[test]
fn cpt_07_2_ac2_adding_a_to_b_is_refused_when_a_contains_b_naming_the_path_from_b_back_to_b() {
    assert_eq!(
        nesting_of(&cream(), tart().id, &[holds(&tart(), &cream())]),
        refused_with(
            &[cream(), tart(), cream()],
            "the recipe \"Crème exemple\" would contain itself: \"Crème exemple\" would hold \"Tarte exemple\", which holds \"Crème exemple\""
        )
    );
}

#[test]
fn cpt_07_2_ac2_adding_a_to_a_recipe_b_contains_is_refused_when_a_contains_b_naming_every_recipe_on_the_way()
 {
    // The tart holds the cream, which holds the syrup: the syrup cannot hold the tart.
    let below = [
        holds(&cream(), &syrup()),
        holds(&tart(), &pastry()),
        holds(&tart(), &cream()),
    ];

    assert_eq!(
        nesting_of(&syrup(), tart().id, &below),
        refused_with(
            &[syrup(), tart(), cream(), syrup()],
            "the recipe \"Sirop exemple\" would contain itself: \"Sirop exemple\" would hold \"Tarte exemple\", which holds \"Crème exemple\", which holds \"Sirop exemple\""
        )
    );
}

#[test]
fn the_refusal_names_the_shortest_path_when_two_lead_back_whatever_the_order_the_nestings_are_given_in()
 {
    // The tart holds the syrup directly, and through the cream and the glaze.
    let long = [
        holds(&tart(), &cream()),
        holds(&cream(), &glaze()),
        holds(&glaze(), &syrup()),
    ];
    let short = holds(&tart(), &syrup());

    for (what, below) in [
        (
            "the long path first",
            [long.as_slice(), std::slice::from_ref(&short)].concat(),
        ),
        (
            "the short path first",
            [std::slice::from_ref(&short), long.as_slice()].concat(),
        ),
    ] {
        assert_eq!(
            nesting_of(&syrup(), tart().id, &below).map_err(|refusal| refusal.outcome),
            Err(NestingOutcome::RecipeWouldContainItself {
                path: vec![syrup(), tart(), syrup()]
            }),
            "{what}"
        );
    }
}

#[test]
fn the_nesting_follows_the_nestings_below_the_candidate_alone_one_that_leads_to_the_recipe_from_elsewhere_refuses_nothing()
 {
    // The pastry holds the tart, but the cream, the candidate, holds neither.
    assert_eq!(
        nesting_of(
            &tart(),
            cream().id,
            &[holds(&pastry(), &tart()), holds(&cream(), &syrup())]
        ),
        Ok(())
    );
}

#[test]
fn the_nesting_walks_a_diamond_below_the_candidate_once_accepted_when_it_never_leads_back_refused_through_its_first_branch_when_its_foot_holds_the_recipe()
 {
    // The tart, the candidate, holds the cream and the pastry, which both hold the syrup.
    let diamond = [
        holds(&tart(), &cream()),
        holds(&tart(), &pastry()),
        holds(&cream(), &syrup()),
        holds(&pastry(), &syrup()),
    ];

    assert_eq!(nesting_of(&glaze(), tart().id, &diamond), Ok(()));
    assert_eq!(
        nesting_of(
            &glaze(),
            tart().id,
            &[diamond.as_slice(), &[holds(&syrup(), &glaze())]].concat()
        ),
        refused_with(
            &[glaze(), tart(), cream(), syrup(), glaze()],
            "the recipe \"Nappage exemple\" would contain itself: \"Nappage exemple\" would hold \"Tarte exemple\", which holds \"Crème exemple\", which holds \"Sirop exemple\", which holds \"Nappage exemple\""
        )
    );
}

#[test]
fn cpt_07_2_ac2_a_recipe_the_candidate_contains_four_levels_down_is_refused_naming_each_of_them() {
    // The tart holds the cream, which holds the pastry, which holds the syrup, which holds the
    // glaze: the glaze cannot hold the tart.
    let below = [
        holds(&syrup(), &glaze()),
        holds(&pastry(), &syrup()),
        holds(&cream(), &pastry()),
        holds(&tart(), &cream()),
    ];

    assert_eq!(
        nesting_of(&glaze(), tart().id, &below),
        refused_with(
            &[glaze(), tart(), cream(), pastry(), syrup(), glaze()],
            "the recipe \"Nappage exemple\" would contain itself: \"Nappage exemple\" would hold \"Tarte exemple\", which holds \"Crème exemple\", which holds \"Pâte sucrée exemple\", which holds \"Sirop exemple\", which holds \"Nappage exemple\""
        )
    );
}

#[test]
fn the_nesting_ends_on_nestings_that_already_go_round_which_no_accepted_addition_makes() {
    let round = [holds(&cream(), &syrup()), holds(&syrup(), &cream())];

    assert_eq!(nesting_of(&tart(), cream().id, &round), Ok(()));
}

// A nested recipe among the components of a recipe.

fn component_id(id: u128) -> ComponentId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | id).into()
}

fn new() -> ComponentId {
    component_id(0x79)
}

fn nested() -> ComponentId {
    component_id(0x71)
}

fn kilograms(value: impl Into<Ratio>) -> Quantity {
    Quantity::of(value, Unit::Kilogram)
}

fn grams(value: i64) -> Quantity {
    Quantity::of(value, Unit::Gram)
}

/// Another recipe as a recipe reads it.
fn as_nested(recipe: &Recipe) -> NestedRecipe {
    NestedRecipe {
        id: recipe.id(),
        name: recipe.name().clone(),
        r#yield: recipe.r#yield().clone(),
        category_id: recipe.category_id(),
        icon: recipe.icon(),
    }
}

/// The example pastry, which yields 1,2 kg.
fn the_pastry() -> NestedRecipe {
    as_nested(
        &a_recipe()
            .with_id(pastry().id)
            .named(&pastry().name)
            .yielding(kilograms(Ratio::of(6, 5)), None)
            .build(),
    )
}

/// The example tart, which yields 8 parts.
fn the_tart() -> Recipe {
    a_recipe().with_id(tart().id).build()
}

/// An example recipe in pieces, the example puffs.
fn the_puffs() -> NestedRecipe {
    as_nested(&a_recipe().with_id(cream().id).named("Chou exemple").build())
}

/// The example syrup, which yields 2 l.
fn the_syrup() -> NestedRecipe {
    as_nested(
        &a_recipe()
            .with_id(syrup().id)
            .named(&syrup().name)
            .yielding(Quantity::of(2, Unit::Litre), None)
            .build(),
    )
}

fn of(nested_recipe: NestedRecipe, quantity: Quantity, note: Option<&str>) -> NestedRecipeAddition {
    NestedRecipeAddition {
        id: new(),
        nested_recipe,
        quantity,
        note: note.map(str::to_string),
    }
}

fn of_the_pastry(quantity: Quantity, note: Option<&str>) -> NestedRecipeAddition {
    of(the_pastry(), quantity, note)
}

fn refused<Outcome>(outcome: Outcome, message: &str) -> Refusal<Outcome> {
    Refusal {
        outcome,
        message: message.to_string(),
    }
}

const ABOVE_ZERO: &str = "the quantity of a component is above zero, such as 250 g";
const TWO_LINES: &str = "abaisse\nfine";

#[test]
fn cpt_07_2_ac1_a_recipe_takes_a_recipe_whose_yield_is_a_mass_with_a_quantity_in_grams_after_the_last_component_as_a_component_that_is_of_that_recipe_and_of_no_article()
 {
    let holder = a_recipe()
        .with_id(tart().id)
        .with([a_component().at(4)])
        .build();

    let adding = holder.add_nested_recipe(&of_the_pastry(grams(300), Some("abaisse")));

    assert_eq!(
        adding,
        Ok(a_component()
            .with_id(new())
            .nesting(pastry().id)
            .measuring(grams(300))
            .noted("abaisse")
            .at(5)
            .build())
    );
    let added = adding.expect("an addition");
    assert_eq!(
        (added.nested_recipe_id(), added.article_id()),
        (Some(pastry().id), None)
    );
}

#[test]
fn a_recipe_takes_a_quantity_of_a_recipe_whose_yield_is_a_mass_in_kilograms_or_in_grams() {
    for (what, quantity) in [
        (
            "kilograms, the unit of its yield",
            kilograms(Ratio::of(3, 10)),
        ),
        ("grams, another unit of its dimension", grams(300)),
    ] {
        assert_eq!(
            the_tart()
                .add_nested_recipe(&of_the_pastry(quantity.clone(), None))
                .map(|added| added.quantity().clone()),
            Ok(quantity),
            "{what}"
        );
    }
}

#[test]
fn a_recipe_refuses_a_quantity_of_another_dimension_than_the_yield_of_the_recipe_it_adds_and_names_the_yield()
 {
    for (what, nested_recipe, quantity, message) in [
        (
            "a volume of a recipe whose yield is a mass",
            the_pastry(),
            Quantity::of(300, Unit::Millilitre),
            "the quantity of the recipe \"Pâte sucrée exemple\" is a mass, as its yield, which is in kilogram: it was given in millilitre",
        ),
        (
            "pieces of a recipe whose yield is a mass",
            the_pastry(),
            Quantity::of(1, Unit::Piece),
            "the quantity of the recipe \"Pâte sucrée exemple\" is a mass, as its yield, which is in kilogram: it was given in piece",
        ),
        (
            "a mass of a recipe whose yield is in pieces",
            the_puffs(),
            grams(300),
            "the quantity of the recipe \"Chou exemple\" is a number of pieces, as its yield, which is in piece: it was given in gram",
        ),
        (
            "a mass of a recipe whose yield is a volume",
            the_syrup(),
            kilograms(1),
            "the quantity of the recipe \"Sirop exemple\" is a volume, as its yield, which is in litre: it was given in kilogram",
        ),
    ] {
        assert_eq!(
            the_tart().add_nested_recipe(&of(nested_recipe, quantity, None)),
            Err(refused(NestedRecipeAddingOutcome::InvalidQuantity, message)),
            "{what}"
        );
    }
}

#[test]
fn a_recipe_takes_pieces_of_a_recipe_whose_yield_is_in_pieces_and_millilitres_of_one_whose_yield_is_in_litres()
 {
    let tart = the_tart();

    assert!(
        tart.add_nested_recipe(&of(the_puffs(), Quantity::of(3, Unit::Piece), None))
            .is_ok()
    );
    assert!(
        tart.add_nested_recipe(&of(the_syrup(), Quantity::of(50, Unit::Millilitre), None))
            .is_ok()
    );
}

#[test]
fn a_recipe_refuses_a_quantity_of_a_recipe_it_adds_that_is_not_above_zero_before_its_dimension_and_its_dimension_before_its_note()
 {
    for (what, value) in [("zero", 0), ("below zero", -1)] {
        let tart = the_tart();

        assert_eq!(
            tart.add_nested_recipe(&of_the_pastry(
                Quantity::of(value, Unit::Litre),
                Some(TWO_LINES)
            )),
            Err(refused(
                NestedRecipeAddingOutcome::InvalidQuantity,
                ABOVE_ZERO
            )),
            "{what}"
        );
        let other_dimension = tart
            .add_nested_recipe(&of_the_pastry(
                Quantity::of(1, Unit::Litre),
                Some(TWO_LINES),
            ))
            .expect_err("a refusal");
        assert_eq!(
            other_dimension.outcome,
            NestedRecipeAddingOutcome::InvalidQuantity,
            "{what}"
        );
        assert!(
            other_dimension.message.contains("it was given in litre"),
            "{what}"
        );
        assert_eq!(
            tart.add_nested_recipe(&of_the_pastry(kilograms(1), Some(TWO_LINES)))
                .map_err(|refusal| refusal.outcome.field()),
            Err(ComponentField::Note),
            "{what}"
        );
    }
}

// Once it is one.

/// The example tart, which holds 300 g of the example pastry, noted "abaisse".
fn the_holder() -> Recipe {
    a_recipe()
        .with_id(tart().id)
        .with([a_component()
            .with_id(nested())
            .nesting(pastry().id)
            .measuring(grams(300))
            .noted("abaisse")])
        .build()
}

fn changing(quantity: Option<Quantity>, note: Option<&str>) -> ComponentChange {
    ComponentChange {
        quantity,
        note: note.map(|note| Some(note.to_string())),
        loss: None,
        offer: None,
        variant: None,
        on_demand: None,
    }
}

fn changed_refused(message: &str) -> Refusal<ComponentChangedOutcome> {
    refused(
        ComponentChangedOutcome::Component(ComponentOutcome::InvalidQuantity),
        message,
    )
}

#[test]
fn a_nested_recipe_changes_its_quantity_to_another_unit_of_the_dimension_of_the_yield_keeps_its_note_and_what_it_is_of_and_says_that_the_quantity_differs()
 {
    let holder = the_holder();

    let changed = holder
        .change_component(
            nested(),
            &changing(Some(kilograms(1)), None),
            Some(&the_pastry()),
        )
        .expect("a change");

    assert_eq!(
        (
            changed.after.quantity(),
            changed.after.note(),
            changed.after.content(),
            changed.changed_fields
        ),
        (
            &kilograms(1),
            Some("abaisse"),
            holder
                .find(nested())
                .map(Component::content)
                .expect("the component"),
            vec![ComponentField::Quantity]
        )
    );
}

#[test]
fn a_nested_recipe_says_that_the_same_number_in_another_unit_differs_300_g_to_300_kg() {
    assert_eq!(
        the_holder()
            .change_component(
                nested(),
                &changing(Some(kilograms(300)), None),
                Some(&the_pastry())
            )
            .map(|changed| changed.changed_fields),
        Ok(vec![ComponentField::Quantity])
    );
}

#[test]
fn a_nested_recipe_refuses_a_quantity_of_another_dimension_than_the_yield_its_recipe_has_now_and_names_that_yield()
 {
    let now_in_pieces = as_nested(
        &a_recipe()
            .with_id(pastry().id)
            .named(&pastry().name)
            .build(),
    );

    assert_eq!(
        the_holder().change_component(
            nested(),
            &changing(Some(kilograms(1)), None),
            Some(&now_in_pieces)
        ),
        Err(changed_refused(
            "the quantity of the recipe \"Pâte sucrée exemple\" is a number of pieces, as its yield, which is in piece: it was given in kilogram"
        ))
    );
}

#[test]
fn a_nested_recipe_refuses_a_changed_quantity_that_is_not_above_zero_before_its_dimension_and_its_dimension_before_its_note()
 {
    for (what, value) in [("zero", 0), ("below zero", -1)] {
        let holder = the_holder();
        let pastry = the_pastry();

        assert_eq!(
            holder.change_component(
                nested(),
                &changing(Some(Quantity::of(value, Unit::Litre)), None),
                Some(&pastry)
            ),
            Err(changed_refused(ABOVE_ZERO)),
            "{what}"
        );
        assert_eq!(
            holder.change_component(
                nested(),
                &changing(Some(Quantity::of(1, Unit::Litre)), Some(TWO_LINES)),
                Some(&pastry)
            ),
            Err(changed_refused(
                "the quantity of the recipe \"Pâte sucrée exemple\" is a mass, as its yield, which is in kilogram: it was given in litre"
            )),
            "{what}"
        );
        assert_eq!(
            holder
                .change_component(
                    nested(),
                    &changing(Some(kilograms(1)), Some(TWO_LINES)),
                    Some(&pastry)
                )
                .map_err(|refusal| refusal.outcome),
            Err(ComponentChangedOutcome::Component(
                ComponentOutcome::InvalidNote
            )),
            "{what}"
        );
    }
}

#[test]
fn a_nested_recipe_changes_its_note_alone_without_judging_its_quantity_whatever_the_yield_of_the_recipe()
 {
    let changed = the_holder()
        .change_component(nested(), &changing(None, Some("fine")), None)
        .expect("a change");

    assert_eq!(
        (
            changed.after.quantity(),
            changed.after.note(),
            changed.changed_fields
        ),
        (&grams(300), Some("fine"), vec![ComponentField::Note])
    );
}

/// The message of the panic of a change, or nothing when it does not panic.
fn panic_of(change: impl FnOnce()) -> Option<String> {
    catch_unwind(AssertUnwindSafe(change))
        .err()
        .and_then(|payload| payload.downcast::<String>().ok())
        .map(|message| *message)
}

#[test]
fn a_nested_recipe_whose_quantity_is_changed_without_the_recipe_it_is_a_quantity_of_or_with_another_is_a_fault_of_the_caller()
 {
    let holder = the_holder();
    let tart_as_nested = as_nested(&the_tart());
    let fault = format!(
        "The quantity of the component {} is changed without the recipe it is a quantity of.",
        nested()
    );

    assert_eq!(
        panic_of(|| {
            let _ = holder.change_component(nested(), &changing(Some(kilograms(1)), None), None);
        }),
        Some(fault.clone())
    );
    assert_eq!(
        panic_of(|| {
            let _ = holder.change_component(
                nested(),
                &changing(Some(kilograms(1)), None),
                Some(&tart_as_nested),
            );
        }),
        Some(fault)
    );
}
