//! The cases of the TypeScript's loss (removed in CPT-07.27), each kept, run on the stores of
//! Recipes in memory, written through the in-memory write unit with a fixed clock and given
//! identifiers. Who writes is an example assistant, as the caller names it: each entry names it.

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit, TheseIds, at_once};
use comptoir_journal::{Actor, ChangeAction, ChangeRecorder, FieldChange, ObjectChange};
use comptoir_kernel::{Quantity, Ratio, Refusal, Unit};
use comptoir_recipes::testing::{
    InMemoryAppliances, InMemoryIngredients, InMemoryRecipes, a_component, a_recipe,
    an_ingredient_article,
};
use comptoir_recipes::{
    AddComponentOutcome, AddComponentPorts, AddComponentRequest, ArticleId, ArticleType,
    ChangeComponentOutcome, ChangeComponentPorts, ChangeComponentRequest, ChangedComponent,
    ComponentChange, ComponentField, ComponentId, ComponentRead, ComponentWithIngredient,
    Ingredient, RULE_OF_A_LOSS, ReadRecipePorts, Recipe, RecipeId, add_component, change_component,
    read_expanded_recipe, read_recipe,
};
use serde_json::{Value, json};
use uuid::Uuid;

const NOW: &str = "2026-03-02T08:30:00Z";
const LOSS_OF_A_NESTED_RECIPE: &str = "a loss is set on an ingredient only, never on a nested recipe: what a recipe loses is in its yield";

fn id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

fn flour_id() -> ArticleId {
    id(0xc1).into()
}

// The identifiers hold a letter, so that one compared in another case would not be found.
fn tart_id() -> RecipeId {
    id(0xe1).into()
}

fn pastry_id() -> RecipeId {
    id(0xe3).into()
}

fn first() -> ComponentId {
    id(0x7a).into()
}

fn second() -> ComponentId {
    id(0x7b).into()
}

fn third() -> ComponentId {
    id(0x7c).into()
}

fn of_the_pastry() -> ComponentId {
    id(0x7d).into()
}

/// The identifiers the use cases are given for the components they create.
fn new() -> Uuid {
    id(0x91)
}

fn next() -> Uuid {
    id(0x92)
}

/// Who writes in these tests: an example assistant, with the name it declared.
fn an_actor() -> Actor {
    Actor::Assistant {
        name: "Assistant exemple".to_string(),
    }
}

fn grams(value: i64) -> Quantity {
    Quantity::of(value, Unit::Gram)
}

fn grams_kept(value: &str) -> Value {
    json!({ "value": { "numerator": value, "denominator": "1" }, "unit": "gram" })
}

fn percent(numerator: i64, denominator: i64) -> Ratio {
    Ratio::of(numerator, denominator)
}

fn loss_kept(numerator: &str) -> Value {
    json!({ "numerator": numerator, "denominator": "1" })
}

fn flour() -> Ingredient {
    Ingredient {
        id: flour_id(),
        name: "Farine exemple T55".to_string(),
        r#type: ArticleType::Ingredient,
        unit: Unit::Gram,
        icon: comptoir_recipes::testing::wheat(),
        variants: Vec::new(),
    }
}

/// The example tart with three components of the example flour, kept neither in their order nor
/// in the reverse of it, at positions that do not follow each other: 250 g (2), 80 g with the note
/// "pour les moules" and a loss of 20 % (5), and 30 g (7). Then a component that is the example
/// pastry, 300 g, at 9.
fn a_tart_of_four() -> Recipe {
    a_recipe()
        .with_id(tart_id())
        .with([
            a_component()
                .with_id(second())
                .measuring(grams(80))
                .noted("pour les moules")
                .losing(percent(20, 1))
                .at(5),
            a_component().with_id(third()).measuring(grams(30)).at(7),
            a_component().with_id(first()).at(2),
            a_component()
                .with_id(of_the_pastry())
                .nesting(pastry_id())
                .measuring(grams(300))
                .at(9),
        ])
        .build()
}

/// The ports over stores kept in memory, the recipes and the change journal written as one unit.
/// Purchasing has the example flour. The pastry, which yields 1 kg, and the tart of four are kept
/// as they are; the components the use cases create get the identifiers 91 and 92, the entries 1,
/// 2 and so on.
struct Given {
    unit: InMemoryWriteUnit<InMemoryRecipes>,
    ingredients: InMemoryIngredients,
    ids: TheseIds,
}

impl Given {
    fn new() -> Self {
        let pastry = a_recipe()
            .with_id(pastry_id())
            .named("Pâte sucrée exemple")
            .yielding(Quantity::of(1, Unit::Kilogram), None)
            .build();
        let stores = InMemoryRecipes::default()
            .holding_recipe(&pastry)
            .holding_recipe(&a_tart_of_four());
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(IdsInOrder::default()),
            example_station(),
        );
        Self {
            unit: InMemoryWriteUnit::new(stores, recorder),
            ingredients: InMemoryIngredients::default().holding_article(an_ingredient_article()),
            ids: TheseIds::new([new(), next()]),
        }
    }

    /// Changes a component of the example tart.
    fn change(
        &self,
        component_id: ComponentId,
        change: ComponentChange,
    ) -> Result<ChangedComponent, Refusal<ChangeComponentOutcome>> {
        let ports = ChangeComponentPorts {
            writes: &self.unit,
            ingredients: &self.ingredients,
        };
        let request = ChangeComponentRequest {
            recipe_id: tart_id(),
            component_id,
            change,
            actor: an_actor(),
        };
        at_once(change_component(ports, request)).unwrap_or_else(|e| panic!("the change: {e}"))
    }

    fn add(
        &self,
        request: AddComponentRequest,
    ) -> Result<ComponentWithIngredient, Refusal<AddComponentOutcome>> {
        let ports = AddComponentPorts {
            writes: &self.unit,
            ingredients: &self.ingredients,
            ids: &self.ids,
        };
        at_once(add_component(ports, request)).unwrap_or_else(|e| panic!("the addition: {e}"))
    }

    /// The components of the example tart read again, each as its identifier, its quantity, its
    /// note and the percentage of its loss.
    fn lines_read(&self) -> Vec<Line> {
        let ports = ReadRecipePorts {
            recipes: &self.unit,
            ingredients: &self.ingredients,
            appliances: &InMemoryAppliances::default(),
        };
        let read = at_once(read_recipe(ports, tart_id()))
            .unwrap_or_else(|e| panic!("the read: {e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message));
        read.components
            .iter()
            .map(ComponentRead::component)
            .map(|component| {
                (
                    component.id(),
                    component.quantity().clone(),
                    component.note().map(str::to_string),
                    component.loss().map(|loss| loss.percentage().clone()),
                )
            })
            .collect()
    }

    /// What the journal keeps of each entry: who, and the change of the object.
    fn journaled(&self) -> Vec<(Actor, ObjectChange)> {
        let recorded = self.unit.recorded().into_iter();
        recorded
            .map(|r| (r.entry.actor().clone(), r.entry.object_change()))
            .collect()
    }
}

type Line = (ComponentId, Quantity, Option<String>, Option<Ratio>);

fn as_kept() -> [Line; 4] {
    [
        (first(), grams(250), None, None),
        (
            second(),
            grams(80),
            Some("pour les moules".to_string()),
            Some(percent(20, 1)),
        ),
        (third(), grams(30), None, None),
        (of_the_pastry(), grams(300), None, None),
    ]
}

/// The request that adds 80 g of the example flour to the example tart.
fn of_flour() -> AddComponentRequest {
    AddComponentRequest {
        recipe_id: tart_id(),
        article_id: flour_id(),
        quantity: grams(80),
        note: None,
        loss: None,
        offer_id: None,
        variant_id: None,
        actor: an_actor(),
    }
}

fn losing(loss: Option<Ratio>) -> ComponentChange {
    ComponentChange {
        loss: Some(loss),
        ..ComponentChange::default()
    }
}

/// The entry by the example actor of the change of a component.
fn of_a_component(
    object_id: impl ToString,
    action: ChangeAction,
    fields: Vec<FieldChange>,
) -> (Actor, ObjectChange) {
    let change = ObjectChange {
        object_kind: "recipe-component".to_string(),
        object_id: object_id.to_string(),
        action,
        fields,
    };
    (an_actor(), change)
}

// Setting and removing the loss of a component.

#[test]
fn cpt_07_3_ac2_sets_a_loss_of_60_percent_on_the_third_of_four_components_which_the_recipe_read_again_holds_there_alone_with_its_quantity_and_its_note_and_journals_the_loss_before_and_after()
 {
    let given = Given::new();

    let result = given.change(third(), losing(Some(percent(60, 1))));

    let kept = a_component()
        .with_id(third())
        .measuring(grams(30))
        .losing(percent(60, 1))
        .at(7)
        .build();
    assert_eq!(
        result,
        Ok(ChangedComponent {
            component: ComponentRead::WithIngredient(ComponentWithIngredient {
                component: kept,
                ingredient: flour(),
            }),
            changed_fields: vec![ComponentField::Loss],
        })
    );
    let [at_first, at_second, _, at_fourth] = as_kept();
    assert_eq!(
        given.lines_read(),
        [
            at_first,
            at_second,
            (third(), grams(30), None, Some(percent(60, 1))),
            at_fourth,
        ]
    );
    assert_eq!(
        given.journaled(),
        [of_a_component(
            third(),
            ChangeAction::Changed,
            vec![FieldChange::changed("loss", Value::Null, loss_kept("60"))],
        )]
    );
}

#[test]
fn cpt_07_3_ac2_reads_the_loss_of_an_ingredient_in_the_recipe_read_expanded() {
    let given = Given::new();
    let changed = given.change(third(), losing(Some(percent(25, 2))));
    assert!(changed.is_ok(), "{changed:?}");

    let ports = ReadRecipePorts {
        recipes: &given.unit,
        ingredients: &given.ingredients,
        appliances: &InMemoryAppliances::default(),
    };
    let read = at_once(read_expanded_recipe(ports, tart_id()))
        .unwrap_or_else(|e| panic!("the read: {e}"))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    let tart = read.recipes.first().map(|tart| &tart.components);
    let losses: Option<Vec<Option<Ratio>>> = tart.map(|components| {
        let components = components.iter().map(|read| read.component());
        components
            .map(|component| component.loss().map(|loss| loss.percentage().clone()))
            .collect()
    });
    assert_eq!(
        losses,
        Some(vec![None, Some(percent(20, 1)), Some(percent(25, 2)), None])
    );
}

#[test]
fn cpt_07_3_ac2_removes_the_loss_of_a_component_given_as_none_and_given_as_0_percent_which_keeps_its_quantity_and_its_note_and_journals_the_loss_before_and_after()
 {
    for loss in [None, Some(percent(0, 1))] {
        let given = Given::new();

        let result = given.change(second(), losing(loss));

        let changed = result.unwrap_or_else(|refusal| panic!("{}", refusal.message));
        let component = changed.component.component();
        assert_eq!((component.id(), component.loss()), (second(), None));
        assert_eq!(changed.changed_fields, [ComponentField::Loss]);
        let [at_first, _, at_third, at_fourth] = as_kept();
        assert_eq!(
            given.lines_read(),
            [
                at_first,
                (
                    second(),
                    grams(80),
                    Some("pour les moules".to_string()),
                    None
                ),
                at_third,
                at_fourth,
            ]
        );
        assert_eq!(
            given.journaled(),
            [of_a_component(
                second(),
                ChangeAction::Changed,
                vec![FieldChange::changed("loss", loss_kept("20"), Value::Null)],
            )]
        );
    }
}

#[test]
fn cpt_07_3_ac2_changes_the_quantity_and_the_note_of_a_component_that_has_a_loss_which_keeps_its_loss_and_journals_those_two_fields_alone()
 {
    let given = Given::new();

    given
        .change(
            second(),
            ComponentChange {
                quantity: Some(grams(120)),
                note: Some(Some("à part".to_string())),
                loss: None,
                offer: None,
                variant: None,
                on_demand: None,
            },
        )
        .ok();

    assert_eq!(
        given.lines_read()[1],
        (
            second(),
            grams(120),
            Some("à part".to_string()),
            Some(percent(20, 1))
        )
    );
    assert_eq!(
        given.journaled(),
        [of_a_component(
            second(),
            ChangeAction::Changed,
            vec![
                FieldChange::changed("quantity", grams_kept("80"), grams_kept("120")),
                FieldChange::changed("note", json!("pour les moules"), json!("à part")),
            ],
        )]
    );
}

#[test]
fn keeps_and_journals_nothing_when_a_change_gives_the_loss_it_has_written_otherwise_no_loss_to_a_component_that_has_none_and_a_loss_of_0_percent_to_a_component_that_has_none()
 {
    let cases = [
        (second(), Some(percent(40, 2))),
        (first(), None),
        (first(), Some(percent(0, 1))),
    ];
    for (component_id, loss) in cases {
        let given = Given::new();

        let result = given.change(component_id, losing(loss));

        assert_eq!(result.map(|changed| changed.changed_fields), Ok(vec![]));
        assert_eq!(given.lines_read(), as_kept());
        assert_eq!(given.journaled(), []);
    }
}

#[test]
fn cpt_07_3_ac4_refuses_a_loss_of_100_percent_above_100_percent_and_below_0_percent_naming_the_rule_and_keeps_and_journals_nothing()
 {
    for loss in [percent(100, 1), percent(1001, 10), percent(-1, 100)] {
        let given = Given::new();

        let result = given.change(second(), losing(Some(loss)));

        assert_eq!(
            result,
            Err(Refusal {
                outcome: ChangeComponentOutcome::InvalidLoss,
                message: RULE_OF_A_LOSS.to_string(),
            })
        );
        assert_eq!(
            ChangeComponentOutcome::InvalidLoss.field(),
            Some(ComponentField::Loss)
        );
        assert_eq!(given.lines_read(), as_kept());
        assert_eq!(given.journaled(), []);
    }
}

#[test]
fn cpt_07_3_ac4_refuses_a_quantity_of_zero_before_a_loss_of_100_percent_and_keeps_and_journals_nothing()
 {
    let given = Given::new();

    let result = given.change(
        second(),
        ComponentChange {
            quantity: Some(grams(0)),
            note: None,
            loss: Some(Some(percent(100, 1))),
            offer: None,
            variant: None,
            on_demand: None,
        },
    );

    assert_eq!(
        result,
        Err(Refusal {
            outcome: ChangeComponentOutcome::InvalidQuantity,
            message: "the quantity of a component is above zero, such as 250 g".to_string(),
        })
    );
    assert_eq!(given.lines_read(), as_kept());
    assert_eq!(given.journaled(), []);
}

#[test]
fn cpt_07_3_ac3_refuses_a_loss_on_a_component_that_is_a_nested_recipe_and_keeps_and_journals_nothing()
 {
    let given = Given::new();

    let result = given.change(
        of_the_pastry(),
        ComponentChange {
            quantity: None,
            note: Some(Some("abaisse".to_string())),
            loss: Some(Some(percent(20, 1))),
            offer: None,
            variant: None,
            on_demand: None,
        },
    );

    assert_eq!(
        result,
        Err(Refusal {
            outcome: ChangeComponentOutcome::InvalidLoss,
            message: LOSS_OF_A_NESTED_RECIPE.to_string(),
        })
    );
    assert_eq!(given.lines_read(), as_kept());
    assert_eq!(given.journaled(), []);
}

// Adding an ingredient with its loss.

#[test]
fn cpt_07_3_ac2_adds_an_ingredient_with_a_loss_of_60_percent_which_the_recipe_read_again_holds_last_and_journals_the_value_of_every_field()
 {
    let given = Given::new();

    let result = given.add(AddComponentRequest {
        loss: Some(percent(60, 1)),
        ..of_flour()
    });

    let added = a_component()
        .with_id(new().into())
        .measuring(grams(80))
        .losing(percent(60, 1))
        .at(10)
        .build();
    assert_eq!(
        result,
        Ok(ComponentWithIngredient {
            component: added,
            ingredient: flour(),
        })
    );
    assert_eq!(
        given.lines_read().last(),
        Some(&(new().into(), grams(80), None, Some(percent(60, 1))))
    );
    assert_eq!(
        given.journaled(),
        [of_a_component(
            new(),
            ChangeAction::Created,
            vec![
                FieldChange::created("recipeId", json!(tart_id().to_string())),
                FieldChange::created("articleId", json!(flour_id().to_string())),
                FieldChange::created("nestedRecipeId", Value::Null),
                FieldChange::created("quantity", grams_kept("80")),
                FieldChange::created("note", Value::Null),
                FieldChange::created("loss", loss_kept("60")),
                FieldChange::created("position", json!(10)),
            ],
        )]
    );
}

#[test]
fn adds_an_ingredient_with_a_loss_of_0_percent_as_one_without_a_loss_and_journals_none() {
    let given = Given::new();

    given
        .add(AddComponentRequest {
            loss: Some(percent(0, 1)),
            ..of_flour()
        })
        .ok();

    assert_eq!(
        given.lines_read().last(),
        Some(&(new().into(), grams(80), None, None))
    );
    let journaled = given.journaled();
    assert_eq!(journaled.len(), 1);
    assert_eq!(
        journaled[0].1.fields[5],
        FieldChange::created("loss", Value::Null)
    );
}

#[test]
fn cpt_07_3_ac4_refuses_an_ingredient_with_a_loss_of_100_percent_after_a_note_too_long_and_keeps_and_journals_nothing()
 {
    let given = Given::new();

    let too_long = given.add(AddComponentRequest {
        note: Some("a".repeat(121)),
        loss: Some(percent(100, 1)),
        ..of_flour()
    });
    let refused = given.add(AddComponentRequest {
        loss: Some(percent(100, 1)),
        ..of_flour()
    });

    let outcome = too_long.map_err(|refusal| refusal.outcome);
    assert_eq!(outcome, Err(AddComponentOutcome::InvalidNote));
    assert_eq!(
        AddComponentOutcome::InvalidNote.field(),
        Some(ComponentField::Note)
    );
    assert_eq!(
        refused,
        Err(Refusal {
            outcome: AddComponentOutcome::InvalidLoss,
            message: RULE_OF_A_LOSS.to_string(),
        })
    );
    assert_eq!(
        AddComponentOutcome::InvalidLoss.field(),
        Some(ComponentField::Loss)
    );
    assert_eq!(given.lines_read(), as_kept());
    assert_eq!(given.journaled(), []);
}
