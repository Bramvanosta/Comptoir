//! The creation of a recipe from the draft of a photo with the appliances of its steps (CPT-11.11
//! AC2 and AC3): a step keeps the name the venue does not have, without an appliance, or uses the
//! appliance chosen for it by its identifier, an appliance created from the draft included. The
//! use case runs on the stores of Recipes in memory, the appliances of the venue told by the
//! in-memory port. The appliances, the recipe and the times are examples of a fictional tea room.

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit, TheseIds, at_once};
use comptoir_journal::{Actor, ChangeRecorder, Entries, Outcome, WriteUnit};
use comptoir_kernel::{Name, Quantity, Unit};
use comptoir_recipes::testing::{InMemoryAppliances, InMemoryIngredients, InMemoryRecipes};
use comptoir_recipes::{
    Appliance, ApplianceId, DraftOutcome, DraftToCreate, RecipeDescription, RecipeId, StepContent,
    YieldDescription, create_from_draft_in_a_unit,
};
use uuid::Uuid;

const NOW: &str = "2026-12-06T09:00:00Z";

fn id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

fn brioche_id() -> RecipeId {
    id(0xe1).into()
}

fn oven_id() -> ApplianceId {
    id(0xd1).into()
}

fn deck_oven_id() -> ApplianceId {
    id(0xd2).into()
}

fn appliance(id: ApplianceId, called: &str) -> Appliance {
    Appliance {
        id,
        name: Name::parse(called, "an example name").unwrap_or_else(|r| panic!("{}", r.message)),
    }
}

/// The step of the brioche that bakes for 20 minutes, its appliance a name or an identifier.
fn baking(name: Option<&str>, appliance_id: Option<ApplianceId>) -> StepContent {
    StepContent {
        text: "Cuire 20 min à 180 °C.".to_string(),
        working_time: None,
        appliance: name.map(str::to_string),
        appliance_id,
        appliance_time: Some(20),
        resting_time: None,
    }
}

/// The draft of the brioche as the person kept it: its one step given.
fn the_brioche(step: StepContent) -> DraftToCreate {
    DraftToCreate {
        recipe: RecipeDescription {
            id: brioche_id(),
            name: "Brioche".to_string(),
            r#yield: YieldDescription {
                quantity: Quantity::of(2, Unit::Piece),
                noun: Some("moules".to_string()),
            },
            category_id: None,
            icon: None,
            category_icon: None,
            piece_weight_after_baking: None,
            without_nutrition_values: false,
        },
        new_category: None,
        lines: vec![],
        steps: vec![step],
    }
}

/// What the step of a recipe created holds of its appliance: the name kept without an appliance,
/// the appliance, and its time.
type StepAppliance = (Option<String>, Option<ApplianceId>, Option<i64>);

/// The appliance the step of the recipe created holds: its name without an appliance, or its
/// appliance, and its time; or why the draft was refused.
fn created_on(
    appliances: &InMemoryAppliances,
    draft: &DraftToCreate,
) -> Result<StepAppliance, DraftOutcome> {
    let recorder = ChangeRecorder::new(
        Arc::new(FixedClock::at(time(NOW))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    );
    let unit = InMemoryWriteUnit::new(InMemoryRecipes::default(), recorder);
    let ids = TheseIds::new([id(0xb1)]);
    let ingredients = InMemoryIngredients::default();
    let actor = Actor::Person;
    let created = at_once(unit.run(
        &actor,
        async |stores: &mut InMemoryRecipes, entries: &mut Entries| {
            let created =
                create_from_draft_in_a_unit(stores, entries, &ingredients, appliances, &ids, draft)
                    .await?;
            Ok(match created {
                Ok(recipe) => Outcome::Commit(Ok(recipe)),
                Err(refusal) => Outcome::Undo(Err(refusal)),
            })
        },
    ))
    .unwrap_or_else(|e| panic!("the creation: {e}"));
    created
        .map(|recipe| {
            let content = recipe.steps()[0].content();
            (
                content.appliance,
                content.appliance_id,
                content.appliance_time,
            )
        })
        .map_err(|refusal| refusal.outcome)
}

/// The venue of the examples: "Four ventilé".
fn the_venue() -> InMemoryAppliances {
    InMemoryAppliances::default().holding_appliance(appliance(oven_id(), "Four ventilé"))
}

#[test]
fn cpt_11_11_ac2_a_name_the_venue_does_not_have_stays_on_its_step_without_an_appliance() {
    let created = created_on(
        &the_venue(),
        &the_brioche(baking(Some("Four à sole"), None)),
    );

    assert_eq!(
        created,
        Ok((Some("Four à sole".to_string()), None, Some(20)))
    );
}

#[test]
fn cpt_11_11_ac3_the_appliance_chosen_in_the_menu_is_used_by_its_identifier() {
    let created = created_on(&the_venue(), &the_brioche(baking(None, Some(oven_id()))));

    assert_eq!(created, Ok((None, Some(oven_id()), Some(20))));
}

#[test]
fn cpt_11_11_ac3_the_appliance_created_from_the_draft_is_used_by_its_identifier() {
    let venue = the_venue().holding_appliance(appliance(deck_oven_id(), "Four à sole"));

    let created = created_on(&venue, &the_brioche(baking(None, Some(deck_oven_id()))));

    assert_eq!(created, Ok((None, Some(deck_oven_id()), Some(20))));
}

#[test]
fn cpt_11_11_ac3_an_appliance_the_venue_no_longer_knows_is_refused_on_its_step() {
    let created = created_on(
        &the_venue(),
        &the_brioche(baking(None, Some(deck_oven_id()))),
    );

    assert_eq!(created, Err(DraftOutcome::UnknownAppliance { index: 0 }));
}
