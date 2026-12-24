//! The appliance of a step (CPT-11.5), its use cases run on the stores of Recipes in memory,
//! written through the in-memory write unit with a fixed clock and given identifiers, the
//! appliances of the venue told by the in-memory port of the appliances, as Profitability will
//! answer them once composed (CPT-11.9). The appliances, recipes and times are examples of a
//! fictional tea room.

use std::collections::HashMap;
use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit, TheseIds, at_once};
use comptoir_journal::{
    Actor, ChangeAction, ChangeRecorder, Entries, FieldChange, ObjectChange, Outcome, WriteUnit,
};
use comptoir_kernel::{Duration, Name, Quantity, Refusal, Unit};
use comptoir_recipes::testing::{
    InMemoryAppliances, InMemoryIngredients, InMemoryRecipes, a_recipe, a_step,
};
use comptoir_recipes::{
    AddStepOutcome, AddStepPorts, AddStepRequest, Appliance, ApplianceId, ChangeStepOutcome,
    ChangeStepPorts, ChangeStepRequest, DraftOutcome, DraftToCreate, LinkStepsOutcome,
    LinkStepsPorts, LinkStepsRequest, NameWithoutAnAppliance, NamedRecipe, ReadRecipePorts, Recipe,
    RecipeDescription, RecipeId, RecipeReading, Step, StepChange, StepContent, StepField,
    StepHoldingAName, StepId, StepOfARecipe, StepUsingAnAppliance, YieldDescription, add_step,
    change_step, count_recipes_using_appliances, create_from_draft_in_a_unit,
    link_steps_to_appliance, list_names_without_an_appliance, read_recipe,
    read_steps_with_an_appliance, step_totals_of,
};
use serde_json::{Value, json};
use uuid::Uuid;

const NOW: &str = "2026-03-02T08:30:00Z";

fn id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

fn tart_id() -> RecipeId {
    id(0xe1).into()
}

fn flan_id() -> RecipeId {
    id(0xe2).into()
}

fn step_id(number: u128) -> StepId {
    id(0xb0 + number).into()
}

fn oven_id() -> ApplianceId {
    id(0xd1).into()
}

fn proofer_id() -> ApplianceId {
    id(0xd2).into()
}

fn unknown_id() -> ApplianceId {
    id(0xd9).into()
}

fn name(text: &str) -> Name {
    Name::parse(text, "an example name").unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

fn appliance(id: ApplianceId, called: &str) -> Appliance {
    Appliance {
        id,
        name: name(called),
    }
}

fn minutes(count: i64) -> Duration {
    Duration::of_minutes(count, "an example time").unwrap_or_else(|r| panic!("{}", r.message))
}

/// Who writes in these tests: an example assistant, with the name it declared.
fn an_actor() -> Actor {
    Actor::Assistant {
        name: "Assistant exemple".to_string(),
    }
}

/// The ports over stores kept in memory, the recipes and the change journal written as one unit,
/// and the appliances of the venue the port tells: "Four ventilé" unless a test says otherwise.
struct Given {
    unit: InMemoryWriteUnit<InMemoryRecipes>,
    appliances: InMemoryAppliances,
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
            appliances: InMemoryAppliances::default()
                .holding_appliance(appliance(oven_id(), "Four ventilé")),
        }
    }

    fn holding(mut self, kept: Appliance) -> Self {
        self.appliances = self.appliances.holding_appliance(kept);
        self
    }

    fn link(&self, called: &str, id: ApplianceId) -> Result<Vec<StepOfARecipe>, LinkStepsOutcome> {
        let ports = LinkStepsPorts {
            writes: &self.unit,
            appliances: &self.appliances,
        };
        let request = LinkStepsRequest {
            name: called.to_string(),
            appliance_id: id,
            actor: an_actor(),
        };
        at_once(link_steps_to_appliance(ports, request))
            .unwrap_or_else(|e| panic!("the linking: {e}"))
            .map_err(|refusal| refusal.outcome)
    }

    fn add(&self, number: u128, content: StepContent) -> Result<Step, Refusal<AddStepOutcome>> {
        let ids = TheseIds::new([Uuid::from(step_id(number))]);
        let ports = AddStepPorts {
            writes: &self.unit,
            ids: &ids,
            appliances: &self.appliances,
        };
        let request = AddStepRequest {
            recipe_id: tart_id(),
            content,
            actor: an_actor(),
        };
        at_once(add_step(ports, request)).unwrap_or_else(|e| panic!("the addition: {e}"))
    }

    fn change(
        &self,
        number: u128,
        change: StepChange,
    ) -> Result<(Step, Vec<StepField>), Refusal<ChangeStepOutcome>> {
        let ports = ChangeStepPorts {
            writes: &self.unit,
            appliances: &self.appliances,
        };
        let request = ChangeStepRequest {
            recipe_id: tart_id(),
            step_id: step_id(number),
            change,
            actor: an_actor(),
        };
        at_once(change_step(ports, request))
            .unwrap_or_else(|e| panic!("the change: {e}"))
            .map(|changing| (changing.step, changing.changed_fields))
    }

    fn steps_of(&self, id: RecipeId) -> Vec<Step> {
        let found = at_once(self.unit.find_recipe(id)).unwrap_or_else(|e| panic!("{e}"));
        found
            .map(|recipe| recipe.steps().to_vec())
            .unwrap_or_else(|| panic!("the recipe {id}"))
    }

    fn journaled(&self) -> Vec<ObjectChange> {
        self.unit
            .recorded()
            .into_iter()
            .map(|recorded| recorded.entry.object_change())
            .collect()
    }
}

/// The appliance each step holds: its name without an appliance or its appliance, and its time.
fn appliances_held(steps: &[Step]) -> Vec<(Option<String>, Option<ApplianceId>, Option<i64>)> {
    steps
        .iter()
        .map(|step| {
            let content = step.content();
            (
                content.appliance,
                content.appliance_id,
                content.appliance_time,
            )
        })
        .collect()
}

/// A tart whose steps name "four ventilé" twice and "Four à sole", and a flan whose step names
/// "FOUR VENTILÉ".
fn naming_ovens() -> [Recipe; 2] {
    [
        a_recipe()
            .with_id(tart_id())
            .with_steps([
                a_step()
                    .with_id(step_id(1))
                    .saying("Cuire.")
                    .using("four ventilé", 25)
                    .at(1),
                a_step()
                    .with_id(step_id(2))
                    .saying("Saisir.")
                    .using("Four à sole", 40)
                    .at(2),
                a_step()
                    .with_id(step_id(3))
                    .saying("Dorer.")
                    .using("four ventilé", 10)
                    .at(3),
            ])
            .build(),
        a_recipe()
            .with_id(flan_id())
            .named("Flan exemple")
            .with_steps([a_step()
                .with_id(step_id(4))
                .saying("Cuire.")
                .using("FOUR VENTILÉ", 35)])
            .build(),
    ]
}

fn linked_entry(number: u128, written: &str) -> ObjectChange {
    ObjectChange {
        object_kind: "recipe-step".to_string(),
        object_id: step_id(number).to_string(),
        action: ChangeAction::Changed,
        fields: vec![
            FieldChange::changed("appliance", json!(written), Value::Null),
            FieldChange::changed("applianceId", Value::Null, json!(oven_id().to_string())),
        ],
    }
}

#[test]
fn ac1_the_steps_naming_four_ventile_are_linked_to_it_each_journaled_before_and_after_and_four_a_sole_keeps_its_name()
 {
    let given = Given::with(&naming_ovens());

    let linked = given.link("four ventilé", oven_id());

    let linked: Vec<(RecipeId, StepId)> = linked
        .unwrap_or_else(|outcome| panic!("the linking: {outcome:?}"))
        .iter()
        .map(|of_a_recipe| (of_a_recipe.recipe.id, of_a_recipe.step.id()))
        .collect();
    assert_eq!(
        linked,
        [
            (flan_id(), step_id(4)),
            (tart_id(), step_id(1)),
            (tart_id(), step_id(3)),
        ]
    );
    assert_eq!(
        appliances_held(&given.steps_of(tart_id())),
        [
            (None, Some(oven_id()), Some(25)),
            (Some("Four à sole".to_string()), None, Some(40)),
            (None, Some(oven_id()), Some(10)),
        ]
    );
    assert_eq!(
        appliances_held(&given.steps_of(flan_id())),
        [(None, Some(oven_id()), Some(35))]
    );
    assert_eq!(
        given.journaled(),
        [
            linked_entry(4, "FOUR VENTILÉ"),
            linked_entry(1, "four ventilé"),
            linked_entry(3, "four ventilé"),
        ]
    );
}

#[test]
fn linking_a_name_whatever_its_accents_to_an_appliance_the_port_does_not_know_or_an_invalid_name_writes_nothing()
 {
    let given = Given::with(&naming_ovens());

    let unknown = given.link("four ventilé", unknown_id());
    let invalid = given.link("   ", oven_id());
    let none = given.link("Étuve", oven_id());
    let without_accents = given.link("FOUR A SOLE", oven_id());

    assert_eq!(unknown, Err(LinkStepsOutcome::UnknownAppliance));
    assert_eq!(invalid, Err(LinkStepsOutcome::InvalidName));
    assert_eq!(none, Ok(vec![]));
    assert_eq!(
        without_accents.map(|linked| linked.len()),
        Ok(1),
        "a name is matched without its accents"
    );
    assert_eq!(given.journaled().len(), 1);
}

fn baking(appliance: Option<&str>, id: Option<ApplianceId>) -> StepContent {
    StepContent {
        text: "Cuire.".to_string(),
        working_time: None,
        appliance: appliance.map(str::to_string),
        appliance_id: id,
        appliance_time: Some(25),
        resting_time: None,
    }
}

#[test]
fn ac2_a_step_written_four_ventile_in_capitals_without_its_accent_uses_the_appliance_four_ventile_added_or_changed()
 {
    let given = Given::with(&[a_recipe().with_id(tart_id()).build()]);

    let added = given.add(1, baking(Some("FOUR VENTILE"), None));
    let named = given.add(2, baking(Some("Four à sole"), None));
    let changed = given.change(
        2,
        StepChange {
            appliance: Some(Some("four ventilé".to_string())),
            ..StepChange::default()
        },
    );
    let same = given.change(
        1,
        StepChange {
            appliance: Some(Some("Four Ventilé".to_string())),
            ..StepChange::default()
        },
    );

    assert_eq!(
        added.map(|step| step.content().appliance_id),
        Ok(Some(oven_id()))
    );
    assert_eq!(
        named.map(|step| step.content().appliance),
        Ok(Some("Four à sole".to_string()))
    );
    assert_eq!(
        changed.map(|(step, fields)| (step.content().appliance_id, fields)),
        Ok((Some(oven_id()), vec![StepField::Appliance]))
    );
    assert_eq!(
        same.map(|(_, fields)| fields),
        Ok(vec![]),
        "a name of the appliance the step uses changes nothing"
    );
    let journaled = given.journaled();
    assert_eq!(journaled.len(), 3, "two additions and one change");
    assert_eq!(
        journaled[0].fields[3..5],
        [
            FieldChange::created("appliance", Value::Null),
            FieldChange::created("applianceId", json!(oven_id().to_string())),
        ]
    );
    assert_eq!(
        journaled[2].fields,
        [
            FieldChange::changed("appliance", json!("Four à sole"), Value::Null),
            FieldChange::changed("applianceId", Value::Null, json!(oven_id().to_string())),
        ]
    );
}

#[test]
fn ac2_an_identifier_the_port_does_not_know_is_refused_on_the_field_of_the_appliance_added_or_changed()
 {
    let given = Given::with(&[a_recipe().with_id(tart_id()).build()]);
    given
        .add(1, baking(None, Some(oven_id())))
        .expect("a step with the oven");

    let added = given.add(2, baking(None, Some(unknown_id())));
    let changed = given.change(
        1,
        StepChange {
            appliance_id: Some(Some(unknown_id())),
            ..StepChange::default()
        },
    );
    let both = given.add(2, baking(Some("Four ventilé"), Some(oven_id())));

    let message = format!(
        "no appliance of the venue has the identifier {}",
        unknown_id()
    );
    let added = added.expect_err("an unknown appliance");
    assert_eq!(
        (added.outcome, added.outcome.field(), added.message.as_str()),
        (
            AddStepOutcome::UnknownAppliance,
            Some(StepField::Appliance),
            message.as_str()
        )
    );
    let changed = changed.expect_err("an unknown appliance");
    assert_eq!(
        (changed.outcome, changed.outcome.field()),
        (
            ChangeStepOutcome::UnknownAppliance,
            Some(StepField::Appliance)
        )
    );
    assert_eq!(
        both.map_err(|refusal| refusal.outcome),
        Err(AddStepOutcome::InvalidAppliance),
        "a name and an appliance at once"
    );
    assert_eq!(
        appliances_held(&given.steps_of(tart_id())),
        [(None, Some(oven_id()), Some(25))]
    );
    assert_eq!(given.journaled().len(), 1);
}

#[test]
fn ac2_a_recipe_created_from_the_draft_of_a_photo_links_a_step_naming_an_appliance_to_it_as_a_step_typed_by_hand()
 {
    let given = Given::with(&[]);
    let draft = DraftToCreate {
        recipe: RecipeDescription {
            id: tart_id(),
            name: "Tarte lue exemple".to_string(),
            r#yield: YieldDescription {
                quantity: Quantity::of(8, Unit::Piece),
                noun: Some("parts".to_string()),
            },
            category_id: None,
            icon: None,
            category_icon: None,
            piece_weight_after_baking: None,
            without_nutrition_values: false,
        },
        new_category: None,
        lines: vec![],
        steps: vec![
            baking(Some("four ventile"), None),
            baking(Some("Four à sole"), None),
        ],
    };
    let ids = TheseIds::new([step_id(1), step_id(2)].map(Uuid::from));
    let ingredients = InMemoryIngredients::default();
    let appliances = &given.appliances;

    let created = at_once(given.unit.run(
        &an_actor(),
        async |stores: &mut InMemoryRecipes, entries: &mut Entries| {
            let created = create_from_draft_in_a_unit(
                stores,
                entries,
                &ingredients,
                appliances,
                &ids,
                &draft,
            )
            .await?;
            Ok(match created {
                Ok(recipe) => Outcome::Commit(Ok(recipe)),
                Err(refusal) => Outcome::Undo(Err(refusal)),
            })
        },
    ))
    .unwrap_or_else(|e| panic!("the creation: {e}"));

    let created: Result<Vec<_>, DraftOutcome> = created
        .map(|recipe| appliances_held(recipe.steps()))
        .map_err(|refusal| refusal.outcome);
    assert_eq!(
        created,
        Ok(vec![
            (None, Some(oven_id()), Some(25)),
            (Some("Four à sole".to_string()), None, Some(25)),
        ])
    );
}

#[test]
fn ac3_when_the_port_answers_a_new_name_the_recipe_read_its_steps_and_its_totals_show_it_and_group_the_times_of_the_appliance_under_it()
 {
    let tart = a_recipe()
        .with_id(tart_id())
        .with_steps([
            a_step()
                .with_id(step_id(1))
                .using_the_appliance(oven_id(), 25)
                .at(1),
            a_step().with_id(step_id(2)).using("Four ventilé", 5).at(2),
            a_step()
                .with_id(step_id(3))
                .using_the_appliance(oven_id(), 10)
                .at(3),
        ])
        .build();
    let given = Given::with(&[tart]);
    let read = |given: &Given| {
        let ports = ReadRecipePorts {
            recipes: &given.unit,
            ingredients: &InMemoryIngredients::default(),
            appliances: &given.appliances,
        };
        at_once(read_recipe(ports, tart_id()))
            .unwrap_or_else(|e| panic!("the read: {e}"))
            .unwrap_or_else(|refusal| panic!("the tart: {}", refusal.message))
    };
    let before = read(&given);
    let renamed = given.holding(appliance(oven_id(), "Four mixte"));

    let after = read(&renamed);

    for (recipe, called) in [(&before, "Four ventilé"), (&after, "Four mixte")] {
        assert_eq!(recipe.appliances, [appliance(oven_id(), called)]);
        let shown: Vec<&str> = recipe
            .steps
            .iter()
            .filter_map(Step::appliance)
            .map(|used| used.appliance.name_among(&recipe.appliances).value())
            .collect();
        assert_eq!(shown, [called, "Four ventilé", called]);
        let totals = step_totals_of(&recipe.steps, &recipe.appliances);
        let grouped: Vec<(&str, Option<ApplianceId>, u64)> = totals
            .appliance_times
            .iter()
            .map(|total| {
                (
                    total.appliance.value(),
                    total.appliance_id,
                    total.time.minutes(),
                )
            })
            .collect();
        assert_eq!(
            grouped,
            [(called, Some(oven_id()), 35), ("Four ventilé", None, 5)],
            "the appliance and the name without one apart, whatever their names"
        );
    }
}

#[test]
fn ac4_the_names_without_an_appliance_come_each_once_with_their_steps_recipes_positions_and_times_and_a_recipe_using_an_appliance_twice_counts_once()
 {
    let tart = a_recipe()
        .with_id(tart_id())
        .with_steps([
            a_step().with_id(step_id(1)).using("Four à sole", 40).at(1),
            a_step()
                .with_id(step_id(2))
                .using_the_appliance(oven_id(), 25)
                .at(2),
            a_step()
                .with_id(step_id(3))
                .using_the_appliance(oven_id(), 10)
                .at(3),
            a_step().with_id(step_id(4)).using("Cellule", 90).at(4),
            a_step().with_id(step_id(5)).working(5).at(5),
        ])
        .build();
    let flan = a_recipe()
        .with_id(flan_id())
        .named("Flan exemple")
        .with_steps([
            a_step().with_id(step_id(6)).using("four a SOLE", 30).at(1),
            a_step()
                .with_id(step_id(7))
                .using_the_appliance(oven_id(), 20)
                .at(2),
            a_step()
                .with_id(step_id(8))
                .using_the_appliance(proofer_id(), 60)
                .at(3),
        ])
        .build();
    let given = Given::with(&[tart, flan]).holding(appliance(proofer_id(), "Étuve"));

    let names = at_once(list_names_without_an_appliance(&given.unit))
        .unwrap_or_else(|e| panic!("the names: {e}"));
    let counts = at_once(count_recipes_using_appliances(&given.unit))
        .unwrap_or_else(|e| panic!("the counts: {e}"));

    let in_the = |id: RecipeId, called: &str| NamedRecipe {
        id,
        name: called.to_string(),
    };
    let holding = |recipe: NamedRecipe, number: u128, position: i64, time: i64| StepHoldingAName {
        recipe,
        step_id: step_id(number),
        position,
        time: minutes(time),
    };
    assert_eq!(
        names,
        [
            NameWithoutAnAppliance {
                name: name("Cellule"),
                steps: vec![holding(in_the(tart_id(), "Tarte exemple"), 4, 4, 90)],
            },
            NameWithoutAnAppliance {
                name: name("four a SOLE"),
                steps: vec![
                    holding(in_the(flan_id(), "Flan exemple"), 6, 1, 30),
                    holding(in_the(tart_id(), "Tarte exemple"), 1, 1, 40),
                ],
            },
        ]
    );
    assert_eq!(counts, HashMap::from([(oven_id(), 2), (proofer_id(), 1)]));
}

/// CPT-11.10: every step that uses an appliance read at once gives the names without an
/// appliance and the counts as their own reads give them, and the steps that use an appliance of
/// the venue, each with its recipe, its position, its appliance and its time, in the order of the
/// names of their recipes, then of their positions.
#[test]
fn cpt_11_10_the_steps_with_an_appliance_read_at_once_give_the_names_the_counts_and_the_steps_using_one()
 {
    let tart = a_recipe()
        .with_id(tart_id())
        .with_steps([
            a_step()
                .with_id(step_id(1))
                .using_the_appliance(oven_id(), 25)
                .at(1),
            a_step().with_id(step_id(2)).using("Four à sole", 40).at(2),
        ])
        .build();
    let flan = a_recipe()
        .with_id(flan_id())
        .named("Flan exemple")
        .with_steps([
            a_step()
                .with_id(step_id(3))
                .using_the_appliance(proofer_id(), 60)
                .at(2),
            a_step()
                .with_id(step_id(4))
                .using_the_appliance(oven_id(), 20)
                .at(1),
        ])
        .build();
    let given = Given::with(&[tart, flan]).holding(appliance(proofer_id(), "Étuve"));

    let read = at_once(read_steps_with_an_appliance(&given.unit))
        .unwrap_or_else(|e| panic!("the steps: {e}"));
    let names = at_once(list_names_without_an_appliance(&given.unit))
        .unwrap_or_else(|e| panic!("the names: {e}"));
    let counts = at_once(count_recipes_using_appliances(&given.unit))
        .unwrap_or_else(|e| panic!("the counts: {e}"));

    let using =
        |id: RecipeId, called: &str, position: i64, appliance, time: i64| StepUsingAnAppliance {
            recipe: NamedRecipe {
                id,
                name: called.to_string(),
            },
            position,
            appliance_id: appliance,
            time: minutes(time),
        };
    assert_eq!(read.names_without_an_appliance, names);
    assert_eq!(read.recipes_using, counts);
    assert_eq!(
        read.using_an_appliance,
        [
            using(flan_id(), "Flan exemple", 1, oven_id(), 20),
            using(flan_id(), "Flan exemple", 2, proofer_id(), 60),
            using(tart_id(), "Tarte exemple", 1, oven_id(), 25),
        ]
    );
}
