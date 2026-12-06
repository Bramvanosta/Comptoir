//! The cases of the TypeScript's use cases of the steps (removed in CPT-07.27), each kept, run on
//! the stores of Recipes in memory, written through the in-memory write unit with a fixed clock and
//! given identifiers. Who writes is an example assistant, as the caller names it: each entry names
//! it. An identifier is a UUID in Rust, which has no letter case: the case of a step named in
//! another letter case has no Rust form, its parse belonging to the wire. A position that is not a
//! whole number (1.5) cannot be written in Rust, where a position is one: the case is kept with the
//! smallest whole number, which a subtraction without a check would overflow.

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit, TheseIds, at_once};
use comptoir_journal::{Actor, ChangeAction, ChangeRecorder, FieldChange, ObjectChange};
use comptoir_kernel::Refusal;
use comptoir_recipes::testing::{
    InMemoryAppliances, InMemoryIngredients, InMemoryRecipes, a_recipe, a_step,
};
use comptoir_recipes::{
    AddStepOutcome, AddStepPorts, AddStepRequest, ApplianceField, ChangeStepOutcome,
    ChangeStepPorts, ChangeStepRequest, MoveStepOutcome, MoveStepPorts, MoveStepRequest,
    ReadRecipePorts, Recipe, RecipeId, RecipeReading, RemoveStepOutcome, RemoveStepPorts,
    RemoveStepRequest, Step, StepChange, StepChanging, StepContent, StepField, StepId, TimeField,
    add_step, change_step, move_step, read_recipe, remove_step,
};
use serde_json::{Value, json};
use uuid::Uuid;

const NOW: &str = "2026-03-02T08:30:00Z";
const OVEN: &str = "Four exemple";

fn id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

fn tart_id() -> RecipeId {
    id(0xe1).into()
}

fn pastry_id() -> RecipeId {
    id(0xe3).into()
}

fn crust_id() -> RecipeId {
    id(0xe4).into()
}

fn first() -> StepId {
    id(0xba).into()
}

fn second() -> StepId {
    id(0xbb).into()
}

fn third() -> StepId {
    id(0xbc).into()
}

fn of_the_pastry() -> StepId {
    id(0xbd).into()
}

/// The identifier the use case is given for the step it creates.
fn new() -> StepId {
    id(0xbf).into()
}

/// Who writes in these tests: an example assistant, with the name it declared.
fn an_actor() -> Actor {
    Actor::Assistant {
        name: "Assistant exemple".to_string(),
    }
}

/// The example tart with three steps, given neither in their order nor in the reverse of it: to
/// press the pastry (1), to bake it with every time (2), to fill it (3). And the example pastry,
/// with one step of its own.
fn examples() -> [Recipe; 2] {
    [
        a_recipe()
            .with_id(tart_id())
            .with_steps([
                a_step()
                    .with_id(second())
                    .saying("Cuire à blanc.")
                    .working(15)
                    .using(OVEN, 25)
                    .resting(120)
                    .at(2),
                a_step()
                    .with_id(third())
                    .saying("Garnir.")
                    .working(10)
                    .at(3),
                a_step()
                    .with_id(first())
                    .saying("Foncer les cercles.")
                    .at(1),
            ])
            .build(),
        a_recipe()
            .with_id(pastry_id())
            .named("Pâte sucrée exemple")
            .with_steps([a_step().with_id(of_the_pastry()).saying("Sabler.")])
            .build(),
    ]
}

/// The ports over stores kept in memory, the recipes and the change journal written as one unit,
/// with the example recipes kept as they are; the step the use case creates gets the identifier
/// NEW, the entries 1, 2 and so on.
struct Given {
    unit: InMemoryWriteUnit<InMemoryRecipes>,
    ids: TheseIds,
}

impl Given {
    fn with(recipes: &[Recipe]) -> Self {
        let stores = recipes
            .iter()
            .fold(InMemoryRecipes::default(), InMemoryRecipes::holding_recipe);
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(IdsInOrder::default()),
            example_station(),
        );
        Self {
            unit: InMemoryWriteUnit::new(stores, recorder),
            ids: TheseIds::new([new().into()]),
        }
    }

    fn examples() -> Self {
        Self::with(&examples())
    }

    fn add(&self, request: AddStepRequest) -> Result<Step, Refusal<AddStepOutcome>> {
        let ports = AddStepPorts {
            writes: &self.unit,
            ids: &self.ids,
            appliances: &InMemoryAppliances::default(),
        };
        at_once(add_step(ports, request)).unwrap_or_else(|e| panic!("the addition: {e}"))
    }

    fn change(
        &self,
        step_id: StepId,
        change: StepChange,
    ) -> Result<StepChanging, Refusal<ChangeStepOutcome>> {
        let ports = ChangeStepPorts {
            writes: &self.unit,
            appliances: &InMemoryAppliances::default(),
        };
        let request = ChangeStepRequest {
            recipe_id: tart_id(),
            step_id,
            change,
            actor: an_actor(),
        };
        at_once(change_step(ports, request)).unwrap_or_else(|e| panic!("the change: {e}"))
    }

    fn move_to(
        &self,
        step_id: StepId,
        position: i64,
    ) -> Result<Vec<Step>, Refusal<MoveStepOutcome>> {
        let ports = MoveStepPorts { writes: &self.unit };
        let request = MoveStepRequest {
            recipe_id: tart_id(),
            step_id,
            position,
            actor: an_actor(),
        };
        at_once(move_step(ports, request)).unwrap_or_else(|e| panic!("the move: {e}"))
    }

    fn remove(&self, step_id: StepId) -> Result<Vec<Step>, Refusal<RemoveStepOutcome>> {
        let ports = RemoveStepPorts { writes: &self.unit };
        let request = RemoveStepRequest {
            recipe_id: tart_id(),
            step_id,
            actor: an_actor(),
        };
        at_once(remove_step(ports, request)).unwrap_or_else(|e| panic!("the removal: {e}"))
    }

    /// The steps of a recipe as they are kept, in their order: its identifier, its position and
    /// what was written.
    fn steps_kept(&self, recipe_id: RecipeId) -> Vec<(StepId, i64, StepContent)> {
        let found = at_once(self.unit.find_recipe(recipe_id));
        let recipe = found
            .unwrap_or_else(|e| panic!("the read: {e}"))
            .unwrap_or_else(|| panic!("the recipe {recipe_id} is kept"));
        recipe
            .steps()
            .iter()
            .map(|step| (step.id(), step.position(), step.content()))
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

/// An entry by the example actor of the change of an object of a kind.
fn entry(
    kind: &str,
    object_id: impl ToString,
    action: ChangeAction,
    fields: Vec<FieldChange>,
) -> (Actor, ObjectChange) {
    let change = ObjectChange {
        object_kind: kind.to_string(),
        object_id: object_id.to_string(),
        action,
        fields,
    };
    (an_actor(), change)
}

/// What a person writes of a step with a text and no time.
fn written(text: &str) -> StepContent {
    StepContent {
        text: text.to_string(),
        working_time: None,
        appliance: None,
        appliance_id: None,
        appliance_time: None,
        resting_time: None,
    }
}

/// What a person writes of the second step of the example tart: every time.
fn baking() -> StepContent {
    StepContent {
        working_time: Some(15),
        appliance: Some(OVEN.to_string()),
        appliance_id: None,
        appliance_time: Some(25),
        resting_time: Some(120),
        ..written("Cuire à blanc.")
    }
}

fn filling() -> StepContent {
    StepContent {
        working_time: Some(10),
        ..written("Garnir.")
    }
}

/// The steps of the example tart as they are kept.
fn as_kept() -> Vec<(StepId, i64, StepContent)> {
    vec![
        (first(), 1, written("Foncer les cercles.")),
        (second(), 2, baking()),
        (third(), 3, filling()),
    ]
}

fn of_the_pastry_kept() -> Vec<(StepId, i64, StepContent)> {
    vec![(of_the_pastry(), 1, written("Sabler."))]
}

/// The request that adds a step to the example tart.
fn adding(content: StepContent) -> AddStepRequest {
    AddStepRequest {
        recipe_id: tart_id(),
        content,
        actor: an_actor(),
    }
}

fn zesting() -> StepContent {
    written("Zester le citron.")
}

fn the_id(id: impl ToString) -> Value {
    json!(id.to_string())
}

fn refused<O>(outcome: O, message: &str) -> Refusal<O> {
    Refusal {
        outcome,
        message: message.to_string(),
    }
}

// Adding a step.

#[test]
fn cpt_07_8_ac1_keeps_a_step_added_with_a_text_and_no_time_last_after_the_three_the_recipe_has_and_journals_its_creation_with_every_field()
 {
    let given = Given::examples();

    let result = given.add(adding(written(" Zester le citron.\r\nServir. ")));

    let added = a_step()
        .with_id(new())
        .saying("Zester le citron.\nServir.")
        .at(4)
        .build();
    assert_eq!(result, Ok(added));
    let mut kept = as_kept();
    kept.push((new(), 4, written("Zester le citron.\nServir.")));
    assert_eq!(given.steps_kept(tart_id()), kept);
    assert_eq!(
        given.journaled(),
        [entry(
            "recipe-step",
            new(),
            ChangeAction::Created,
            vec![
                FieldChange::created("recipeId", the_id(tart_id())),
                FieldChange::created("text", json!("Zester le citron.\nServir.")),
                FieldChange::created("workingTime", Value::Null),
                FieldChange::created("appliance", Value::Null),
                FieldChange::created("applianceId", Value::Null),
                FieldChange::created("applianceTime", Value::Null),
                FieldChange::created("restingTime", Value::Null),
                FieldChange::created("position", json!(4)),
            ],
        )]
    );
}

#[test]
fn cpt_07_8_ac1_keeps_the_first_step_of_a_recipe_at_the_first_place_with_its_times_and_leaves_the_steps_of_another_recipe_as_they_are()
 {
    let [tart, pastry] = examples();
    let crust = a_recipe()
        .with_id(crust_id())
        .named("Croûte exemple")
        .build();
    let given = Given::with(&[tart, pastry, crust]);
    let every_time = StepContent {
        working_time: Some(15),
        appliance: Some(OVEN.to_string()),
        appliance_id: None,
        appliance_time: Some(25),
        resting_time: Some(120),
        ..zesting()
    };

    let result = given.add(AddStepRequest {
        recipe_id: crust_id(),
        ..adding(every_time.clone())
    });

    assert_eq!(result.map(|step| step.position()), Ok(1));
    assert_eq!(given.steps_kept(crust_id()), [(new(), 1, every_time)]);
    assert_eq!(given.steps_kept(tart_id()), as_kept());
    let journaled = given.journaled();
    assert_eq!(
        journaled[0].1.fields[2..7],
        [
            FieldChange::created("workingTime", json!(15)),
            FieldChange::created("appliance", json!(OVEN)),
            FieldChange::created("applianceId", Value::Null),
            FieldChange::created("applianceTime", json!(25)),
            FieldChange::created("restingTime", json!(120)),
        ]
    );
}

#[test]
fn refuses_a_step_whose_text_holds_no_visible_character_naming_the_text_and_keeps_nothing() {
    for (what, text) in [
        ("a zero width joiner alone", "\u{200D}"),
        (
            "zero width joiners among spaces and line breaks",
            " \u{200D}\n\u{200D} ",
        ),
    ] {
        let given = Given::examples();

        let result = given.add(adding(written(text)));

        let refusal = result.expect_err(what);
        assert_eq!(
            refusal,
            refused(
                AddStepOutcome::InvalidText,
                "the text of a step is empty: expected 1 to 2000 characters"
            ),
            "{what}"
        );
        assert_eq!(refusal.outcome.field(), Some(StepField::Text), "{what}");
        assert_eq!(given.steps_kept(tart_id()), as_kept(), "{what}");
        assert_eq!(given.journaled(), [], "{what}");
    }
}

#[test]
fn is_refused_for_a_recipe_no_one_has_which_it_names_before_what_the_step_is_written_with() {
    let given = Given::examples();
    let unknown: RecipeId = id(0xef).into();

    let result = given.add(AddStepRequest {
        recipe_id: unknown,
        ..adding(written(""))
    });

    let refusal = result.expect_err("a refusal");
    assert_eq!(
        refusal,
        refused(
            AddStepOutcome::UnknownRecipe,
            "no recipe has the identifier 00000000-0000-4000-8000-0000000000ef"
        )
    );
    assert_eq!(refusal.outcome.field(), None);
    assert_eq!(given.steps_kept(tart_id()), as_kept());
    assert_eq!(given.journaled(), []);
}

// A time of a step.

/// The refusal of a time, which names it.
fn refused_time<O>(outcome: impl Fn(TimeField) -> O, field: TimeField) -> Refusal<O> {
    let said = match field {
        TimeField::WorkingTime => "the working time of a step",
        TimeField::ApplianceTime => "the time of the appliance of a step",
        TimeField::RestingTime => "the resting time of a step",
    };
    Refusal {
        outcome: outcome(field),
        message: format!(
            "{said} is a whole number of minutes from 1 to 43200 (30 days), such as 25"
        ),
    }
}

fn add_refused_time(field: TimeField) -> Refusal<AddStepOutcome> {
    refused_time(|field| AddStepOutcome::InvalidTime { field }, field)
}

fn change_refused_time(field: TimeField) -> Refusal<ChangeStepOutcome> {
    refused_time(|field| ChangeStepOutcome::InvalidTime { field }, field)
}

#[test]
fn cpt_07_8_ac2_refuses_a_step_added_with_a_time_of_zero_or_below_and_names_that_time() {
    let with = |change: fn(&mut StepContent)| {
        let mut content = zesting();
        change(&mut content);
        content
    };
    for (what, content, field) in [
        (
            "a working time of zero",
            with(|c| c.working_time = Some(0)),
            TimeField::WorkingTime,
        ),
        (
            "a working time below zero",
            with(|c| c.working_time = Some(-15)),
            TimeField::WorkingTime,
        ),
        (
            "a time of an appliance of zero",
            with(|c| {
                c.appliance = Some(OVEN.to_string());
                c.appliance_time = Some(0);
            }),
            TimeField::ApplianceTime,
        ),
        (
            "a time of an appliance below zero",
            with(|c| {
                c.appliance = Some(OVEN.to_string());
                c.appliance_time = Some(-1);
            }),
            TimeField::ApplianceTime,
        ),
        (
            "a resting time of zero",
            with(|c| c.resting_time = Some(0)),
            TimeField::RestingTime,
        ),
        (
            "a resting time below zero",
            with(|c| c.resting_time = Some(-120)),
            TimeField::RestingTime,
        ),
    ] {
        let given = Given::examples();

        let refusal = given.add(adding(content)).expect_err(what);

        assert_eq!(refusal, add_refused_time(field), "{what}");
        assert_eq!(refusal.outcome.field(), Some(field.into()), "{what}");
        assert_eq!(given.steps_kept(tart_id()), as_kept(), "{what}");
        assert_eq!(given.journaled(), [], "{what}");
    }
}

#[test]
fn cpt_07_8_ac2_refuses_the_second_of_three_steps_with_a_time_set_to_zero_or_below_names_that_time_and_keeps_the_step_as_it_was()
 {
    for (what, change, field) in [
        (
            "its working time set to zero",
            StepChange {
                working_time: Some(Some(0)),
                ..StepChange::default()
            },
            TimeField::WorkingTime,
        ),
        (
            "the time of its appliance set below zero",
            StepChange {
                appliance_time: Some(Some(-25)),
                ..StepChange::default()
            },
            TimeField::ApplianceTime,
        ),
        (
            "its resting time set to zero",
            StepChange {
                resting_time: Some(Some(0)),
                ..StepChange::default()
            },
            TimeField::RestingTime,
        ),
    ] {
        let given = Given::examples();

        let refusal = given.change(second(), change).expect_err(what);

        assert_eq!(refusal, change_refused_time(field), "{what}");
        assert_eq!(refusal.outcome.field(), Some(field.into()), "{what}");
        assert_eq!(given.steps_kept(tart_id()), as_kept(), "{what}");
        assert_eq!(given.journaled(), [], "{what}");
    }
}

#[test]
fn cpt_07_8_ac2_names_the_working_time_before_the_resting_time_when_both_are_wrong() {
    let given = Given::examples();

    let result = given.change(
        second(),
        StepChange {
            resting_time: Some(Some(0)),
            working_time: Some(Some(0)),
            ..StepChange::default()
        },
    );

    assert_eq!(result, Err(change_refused_time(TimeField::WorkingTime)));
}

// The appliance of a step.

const MISSING_TIME: &str = "the time of the appliance of a step is missing: an appliance is given with its time, such as 25 minutes of an oven";
const MISSING_APPLIANCE: &str = "the appliance of a step is missing: a time of an appliance is given with the appliance, such as an oven";

/// The message of the refusal of the half of an appliance that is missing.
fn missing(field: ApplianceField) -> &'static str {
    match field {
        ApplianceField::Appliance => MISSING_APPLIANCE,
        ApplianceField::ApplianceTime => MISSING_TIME,
    }
}

#[test]
fn cpt_07_8_ac3_refuses_a_step_added_with_an_appliance_without_its_time_or_a_time_without_its_appliance_and_says_which_is_missing()
 {
    for (what, content, field) in [
        (
            "an appliance without its time",
            StepContent {
                appliance: Some(OVEN.to_string()),
                ..zesting()
            },
            ApplianceField::ApplianceTime,
        ),
        (
            "a time of an appliance without the appliance",
            StepContent {
                appliance_time: Some(25),
                ..zesting()
            },
            ApplianceField::Appliance,
        ),
    ] {
        let given = Given::examples();

        let refusal = given.add(adding(content)).expect_err(what);

        let outcome = AddStepOutcome::IncompleteAppliance { field };
        assert_eq!(refusal, refused(outcome, missing(field)), "{what}");
        assert_eq!(refusal.outcome.field(), Some(field.into()), "{what}");
        assert_eq!(given.steps_kept(tart_id()), as_kept(), "{what}");
        assert_eq!(given.journaled(), [], "{what}");
    }
}

#[test]
fn cpt_07_8_ac3_refuses_a_change_that_leaves_an_appliance_without_its_time_or_a_time_without_its_appliance_says_which_is_missing_and_keeps_the_step_as_it_was()
 {
    for (what, step_id, change, field) in [
        (
            "the step without an appliance given one",
            third(),
            StepChange {
                appliance: Some(Some(OVEN.to_string())),
                ..StepChange::default()
            },
            ApplianceField::ApplianceTime,
        ),
        (
            "the step without an appliance given a time of one",
            third(),
            StepChange {
                appliance_time: Some(Some(25)),
                ..StepChange::default()
            },
            ApplianceField::Appliance,
        ),
        (
            "the appliance of the step that has one removed alone",
            second(),
            StepChange {
                appliance: Some(None),
                ..StepChange::default()
            },
            ApplianceField::Appliance,
        ),
        (
            "the time of the appliance of the step that has one removed alone",
            second(),
            StepChange {
                appliance_time: Some(None),
                ..StepChange::default()
            },
            ApplianceField::ApplianceTime,
        ),
    ] {
        let given = Given::examples();

        let refusal = given.change(step_id, change).expect_err(what);

        let outcome = ChangeStepOutcome::IncompleteAppliance { field };
        assert_eq!(refusal, refused(outcome, missing(field)), "{what}");
        assert_eq!(refusal.outcome.field(), Some(field.into()), "{what}");
        assert_eq!(given.steps_kept(tart_id()), as_kept(), "{what}");
        assert_eq!(given.journaled(), [], "{what}");
    }
}

// Changing a step.

#[test]
fn changes_the_resting_time_alone_of_the_second_of_three_steps_which_keeps_its_other_fields_and_its_place_and_journals_that_field_before_and_after()
 {
    let given = Given::examples();

    let result = given.change(
        second(),
        StepChange {
            resting_time: Some(Some(90)),
            ..StepChange::default()
        },
    );

    let after = a_step()
        .with_id(second())
        .saying("Cuire à blanc.")
        .working(15)
        .using(OVEN, 25)
        .resting(90)
        .at(2)
        .build();
    assert_eq!(
        result,
        Ok(StepChanging {
            step: after.clone(),
            changed_fields: vec![StepField::RestingTime],
        })
    );
    let mut kept = as_kept();
    kept[1] = (second(), 2, after.content());
    assert_eq!(given.steps_kept(tart_id()), kept);
    assert_eq!(
        given.journaled(),
        [entry(
            "recipe-step",
            second(),
            ChangeAction::Changed,
            vec![FieldChange::changed("restingTime", json!(120), json!(90))],
        )]
    );
}

#[test]
fn gives_an_appliance_with_its_time_to_the_third_step_and_removes_them_both_from_the_second_each_journaled()
 {
    let given = Given::examples();

    let giving = given.change(
        third(),
        StepChange {
            appliance: Some(Some("Four à sole".to_string())),
            appliance_id: None,
            appliance_time: Some(Some(40)),
            ..StepChange::default()
        },
    );
    let removing = given.change(
        second(),
        StepChange {
            appliance: Some(None),
            appliance_id: None,
            appliance_time: Some(None),
            ..StepChange::default()
        },
    );

    assert!(giving.is_ok() && removing.is_ok());
    assert_eq!(
        given.steps_kept(tart_id()),
        [
            as_kept()[0].clone(),
            (
                second(),
                2,
                StepContent {
                    appliance: None,
                    appliance_id: None,
                    appliance_time: None,
                    ..baking()
                }
            ),
            (
                third(),
                3,
                StepContent {
                    appliance: Some("Four à sole".to_string()),
                    appliance_id: None,
                    appliance_time: Some(40),
                    ..filling()
                }
            ),
        ]
    );
    assert_eq!(
        given.journaled(),
        [
            entry(
                "recipe-step",
                third(),
                ChangeAction::Changed,
                vec![
                    FieldChange::changed("appliance", Value::Null, json!("Four à sole")),
                    FieldChange::changed("applianceTime", Value::Null, json!(40)),
                ],
            ),
            entry(
                "recipe-step",
                second(),
                ChangeAction::Changed,
                vec![
                    FieldChange::changed("appliance", json!(OVEN), Value::Null),
                    FieldChange::changed("applianceTime", json!(25), Value::Null),
                ],
            ),
        ]
    );
}

#[test]
fn keeps_and_records_nothing_when_every_field_given_has_the_value_it_had() {
    let given = Given::examples();

    let result = given.change(
        second(),
        StepChange {
            text: Some("Cuire à blanc. ".to_string()),
            working_time: Some(Some(15)),
            ..StepChange::default()
        },
    );

    assert_eq!(
        result.map(|changing| changing.changed_fields),
        Ok(Vec::new())
    );
    assert_eq!(given.steps_kept(tart_id()), as_kept());
    assert_eq!(given.journaled(), []);
}

#[test]
fn refuses_a_step_of_another_recipe_as_unknown_which_it_names() {
    let given = Given::examples();

    let result = given.change(
        of_the_pastry(),
        StepChange {
            text: Some("Cuire.".to_string()),
            ..StepChange::default()
        },
    );

    let refusal = result.expect_err("a refusal");
    assert_eq!(
        refusal,
        refused(
            ChangeStepOutcome::UnknownStep,
            "the recipe has no step with the identifier 00000000-0000-4000-8000-0000000000bd"
        )
    );
    assert_eq!(refusal.outcome.field(), None);
    assert_eq!(given.steps_kept(pastry_id()), of_the_pastry_kept());
    assert_eq!(given.journaled(), []);
}

// Moving a step.

/// The identifiers of steps, as the change journal keeps the order of the steps of a recipe.
fn order(ids: [StepId; 3]) -> Value {
    json!(ids.map(|id| id.to_string()))
}

#[test]
fn cpt_07_8_ac4_moves_the_third_of_three_steps_first_which_gives_the_third_the_first_the_second_and_journals_the_order_of_the_steps_of_the_recipe_before_and_after_in_one_entry()
 {
    let given = Given::examples();

    let result = given.move_to(third(), 1);

    let answered: Vec<(StepId, i64)> = result
        .expect("a move")
        .iter()
        .map(|step| (step.id(), step.position()))
        .collect();
    assert_eq!(answered, [(third(), 1), (first(), 2), (second(), 3)]);
    assert_eq!(
        given.steps_kept(tart_id()),
        [
            (third(), 1, filling()),
            (first(), 2, written("Foncer les cercles.")),
            (second(), 3, baking()),
        ]
    );
    assert_eq!(
        given.journaled(),
        [entry(
            "recipe",
            tart_id(),
            ChangeAction::Changed,
            vec![FieldChange::changed(
                "stepOrder",
                order([first(), second(), third()]),
                order([third(), first(), second()]),
            )],
        )]
    );
}

#[test]
fn cpt_07_8_ac4_moves_the_first_of_three_steps_to_the_middle_which_leaves_the_third_where_it_was() {
    let given = Given::examples();

    let result = given.move_to(first(), 2);

    assert!(result.is_ok());
    let kept: Vec<(StepId, i64)> = given
        .steps_kept(tart_id())
        .into_iter()
        .map(|(id, position, _)| (id, position))
        .collect();
    assert_eq!(kept, [(second(), 1), (first(), 2), (third(), 3)]);
    assert_eq!(
        given.journaled(),
        [entry(
            "recipe",
            tart_id(),
            ChangeAction::Changed,
            vec![FieldChange::changed(
                "stepOrder",
                order([first(), second(), third()]),
                order([second(), first(), third()]),
            )],
        )]
    );
}

#[test]
fn keeps_and_records_nothing_when_a_step_is_moved_to_the_position_it_has() {
    let given = Given::examples();

    let result = given.move_to(second(), 2);

    assert!(result.is_ok());
    assert_eq!(given.steps_kept(tart_id()), as_kept());
    assert_eq!(given.journaled(), []);
}

#[test]
fn refuses_a_position_that_is_not_one_of_the_steps_which_it_names_with_the_number_of_steps() {
    for (what, position) in [
        ("zero", 0),
        ("below zero", -1),
        ("after the last", 4),
        ("the smallest whole number", i64::MIN),
    ] {
        let given = Given::examples();

        let refusal = given.move_to(third(), position).expect_err(what);

        assert_eq!(
            refusal,
            refused(
                MoveStepOutcome::InvalidStepPosition,
                "the position of a step is a whole number from 1 to 3, the number of steps of the recipe"
            ),
            "{what}"
        );
        assert_eq!(refusal.outcome.field(), Some(StepField::Position), "{what}");
        assert_eq!(given.steps_kept(tart_id()), as_kept(), "{what}");
        assert_eq!(given.journaled(), [], "{what}");
    }
}

#[test]
fn refuses_the_step_of_another_recipe_as_unknown_before_its_position() {
    let given = Given::examples();

    let result = given.move_to(of_the_pastry(), 9);

    assert_eq!(
        result,
        Err(refused(
            MoveStepOutcome::UnknownStep,
            "the recipe has no step with the identifier 00000000-0000-4000-8000-0000000000bd"
        ))
    );
    assert_eq!(given.journaled(), []);
}

// Removing a step.

#[test]
fn removes_the_second_of_three_steps_brings_the_third_to_the_second_position_and_journals_the_deletion_with_every_field_the_step_had_its_position_among_them_and_nothing_else()
 {
    let given = Given::examples();

    let result = given.remove(second());

    let answered: Vec<(StepId, i64)> = result
        .expect("a removal")
        .iter()
        .map(|step| (step.id(), step.position()))
        .collect();
    assert_eq!(answered, [(first(), 1), (third(), 2)]);
    assert_eq!(
        given.steps_kept(tart_id()),
        [as_kept()[0].clone(), (third(), 2, filling())]
    );
    assert_eq!(
        given.journaled(),
        [entry(
            "recipe-step",
            second(),
            ChangeAction::Deleted,
            vec![
                FieldChange::deleted("recipeId", the_id(tart_id())),
                FieldChange::deleted("text", json!("Cuire à blanc.")),
                FieldChange::deleted("workingTime", json!(15)),
                FieldChange::deleted("appliance", json!(OVEN)),
                FieldChange::deleted("applianceId", Value::Null),
                FieldChange::deleted("applianceTime", json!(25)),
                FieldChange::deleted("restingTime", json!(120)),
                FieldChange::deleted("position", json!(2)),
            ],
        )]
    );
}

#[test]
fn cpt_07_8_ac1_keeps_a_step_added_after_a_removal_last_at_the_position_that_follows_the_others() {
    let given = Given::examples();
    given.remove(first()).expect("a removal");

    given.add(adding(zesting())).expect("an addition");

    let kept: Vec<(StepId, i64)> = given
        .steps_kept(tart_id())
        .into_iter()
        .map(|(id, position, _)| (id, position))
        .collect();
    assert_eq!(kept, [(second(), 1), (third(), 2), (new(), 3)]);
}

#[test]
fn refuses_the_step_of_another_recipe_as_unknown_and_removes_nothing() {
    let given = Given::examples();

    let result = given.remove(of_the_pastry());

    assert_eq!(
        result,
        Err(refused(
            RemoveStepOutcome::UnknownStep,
            "the recipe has no step with the identifier 00000000-0000-4000-8000-0000000000bd"
        ))
    );
    assert_eq!(given.steps_kept(pastry_id()), of_the_pastry_kept());
    assert_eq!(given.steps_kept(tart_id()), as_kept());
    assert_eq!(given.journaled(), []);
}

// Reading a recipe.

#[test]
fn cpt_07_8_ac4_reads_the_steps_of_a_recipe_in_their_order_after_a_move() {
    let given = Given::examples();
    given.move_to(third(), 1).expect("a move");

    let ports = ReadRecipePorts {
        recipes: &given.unit,
        ingredients: &InMemoryIngredients::default(),
        appliances: &InMemoryAppliances::default(),
    };
    let read = at_once(read_recipe(ports, tart_id()))
        .unwrap_or_else(|e| panic!("the read: {e}"))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    let ids: Vec<StepId> = read.steps.iter().map(Step::id).collect();
    assert_eq!(ids, [third(), first(), second()]);
}
