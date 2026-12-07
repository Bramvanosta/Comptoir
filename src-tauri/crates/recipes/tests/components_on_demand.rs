//! A component on demand, out of the cost (CPT-14.13 AC2): set and cleared through
//! `change_component` on the stores of Recipes in memory, written through the in-memory write unit
//! with a fixed clock. Who writes is an example assistant, as the caller names it. Examples of a
//! fictional tea room: a cup of tea with its milk.

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit, at_once};
use comptoir_journal::{Actor, ChangeAction, ChangeRecorder, FieldChange, ObjectChange};
use comptoir_kernel::{Quantity, Refusal, Unit};
use comptoir_recipes::testing::{
    InMemoryAppliances, InMemoryIngredients, InMemoryRecipes, a_component, a_recipe,
    an_ingredient_article,
};
use comptoir_recipes::{
    ChangeComponentOutcome, ChangeComponentPorts, ChangeComponentRequest, ChangedComponent,
    ComponentChange, ComponentField, ComponentId, ComponentRead, ReadRecipePorts, RecipeId,
    change_component, read_recipe,
};
use serde_json::json;
use uuid::Uuid;

const NOW: &str = "2026-11-30T08:30:00Z";

fn id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

fn cup_id() -> RecipeId {
    id(0xe1).into()
}

fn base_id() -> RecipeId {
    id(0xe2).into()
}

fn tea() -> ComponentId {
    id(0x7a).into()
}

fn milk() -> ComponentId {
    id(0x7b).into()
}

fn of_the_base() -> ComponentId {
    id(0x7c).into()
}

fn an_actor() -> Actor {
    Actor::Assistant {
        name: "Assistant exemple".to_string(),
    }
}

/// The ports over stores kept in memory: an example cup of 4 g of the example article, 20 g of
/// it as its milk, and 10 g of an example base that yields 1 kg.
struct Given {
    unit: InMemoryWriteUnit<InMemoryRecipes>,
    ingredients: InMemoryIngredients,
}

impl Given {
    fn new() -> Self {
        let base = a_recipe()
            .with_id(base_id())
            .named("Sirop exemple")
            .yielding(Quantity::of(1, Unit::Kilogram), None)
            .build();
        let cup = a_recipe()
            .with_id(cup_id())
            .named("Thé exemple")
            .with([
                a_component()
                    .with_id(tea())
                    .measuring(Quantity::of(4, Unit::Gram))
                    .at(1),
                a_component()
                    .with_id(milk())
                    .measuring(Quantity::of(20, Unit::Gram))
                    .at(2),
                a_component()
                    .with_id(of_the_base())
                    .nesting(base_id())
                    .measuring(Quantity::of(10, Unit::Gram))
                    .at(3),
            ])
            .build();
        let stores = InMemoryRecipes::default()
            .holding_recipe(&base)
            .holding_recipe(&cup);
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(IdsInOrder::default()),
            example_station(),
        );
        Self {
            unit: InMemoryWriteUnit::new(stores, recorder),
            ingredients: InMemoryIngredients::default().holding_article(an_ingredient_article()),
        }
    }

    fn change(
        &self,
        component_id: ComponentId,
        on_demand: bool,
    ) -> Result<ChangedComponent, Refusal<ChangeComponentOutcome>> {
        let ports = ChangeComponentPorts {
            writes: &self.unit,
            ingredients: &self.ingredients,
        };
        let request = ChangeComponentRequest {
            recipe_id: cup_id(),
            component_id,
            change: ComponentChange {
                on_demand: Some(on_demand),
                ..ComponentChange::default()
            },
            actor: an_actor(),
        };
        at_once(change_component(ports, request)).unwrap_or_else(|e| panic!("the change: {e}"))
    }

    /// Each component of the cup read again with whether it is on demand.
    fn on_demand_read(&self) -> Vec<(ComponentId, bool)> {
        let ports = ReadRecipePorts {
            recipes: &self.unit,
            ingredients: &self.ingredients,
            appliances: &InMemoryAppliances::default(),
        };
        let read = at_once(read_recipe(ports, cup_id()))
            .unwrap_or_else(|e| panic!("the read: {e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message));
        read.components
            .iter()
            .map(ComponentRead::component)
            .map(|component| (component.id(), component.is_on_demand()))
            .collect()
    }

    fn journaled(&self) -> Vec<(Actor, ObjectChange)> {
        self.unit
            .recorded()
            .into_iter()
            .map(|r| (r.entry.actor().clone(), r.entry.object_change()))
            .collect()
    }
}

fn on_demand_changed(object_id: ComponentId, before: bool, after: bool) -> (Actor, ObjectChange) {
    let change = ObjectChange {
        object_kind: "recipe-component".to_string(),
        object_id: object_id.to_string(),
        action: ChangeAction::Changed,
        fields: vec![FieldChange::changed(
            "onDemand",
            json!(before),
            json!(after),
        )],
    };
    (an_actor(), change)
}

#[test]
fn cpt_14_13_ac2_the_milk_set_on_demand_then_cleared_is_read_so_each_time_and_the_journal_holds_both_changes()
 {
    let given = Given::new();

    let set = given.change(milk(), true);

    assert_eq!(
        set.map(|changed| (
            changed.changed_fields,
            changed.component.component().is_on_demand()
        )),
        Ok((vec![ComponentField::OnDemand], true))
    );
    assert_eq!(
        given.on_demand_read(),
        [(tea(), false), (milk(), true), (of_the_base(), false)]
    );

    let cleared = given.change(milk(), false);

    assert_eq!(
        cleared.map(|changed| changed.changed_fields),
        Ok(vec![ComponentField::OnDemand])
    );
    assert_eq!(
        given.on_demand_read(),
        [(tea(), false), (milk(), false), (of_the_base(), false)]
    );
    assert_eq!(
        given.journaled(),
        [
            on_demand_changed(milk(), false, true),
            on_demand_changed(milk(), true, false),
        ]
    );
}

#[test]
fn cpt_14_13_a_nested_recipe_is_set_on_demand_as_an_ingredient_is() {
    let given = Given::new();

    let set = given.change(of_the_base(), true);

    assert_eq!(
        set.map(|changed| changed.changed_fields),
        Ok(vec![ComponentField::OnDemand])
    );
    assert_eq!(given.on_demand_read()[2], (of_the_base(), true));
    assert_eq!(
        given.journaled(),
        [on_demand_changed(of_the_base(), false, true)]
    );
}

#[test]
fn cpt_14_13_a_component_set_on_demand_again_keeps_and_journals_nothing() {
    let given = Given::new();
    given.change(milk(), true).ok();

    let again = given.change(milk(), true);

    assert_eq!(again.map(|changed| changed.changed_fields), Ok(vec![]));
    assert_eq!(given.journaled().len(), 1);
}

#[test]
fn cpt_14_13_a_copy_of_a_component_on_demand_is_on_demand() {
    let component = a_component().with_id(milk()).on_demand().build();

    assert!(component.copied_as(tea()).is_on_demand());
    assert!(!a_component().build().is_on_demand());
}
