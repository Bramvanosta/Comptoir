//! The contract of the appliance of a step (CPT-11.5): a step kept with an appliance of the venue
//! or with a name without an appliance and read back as it was kept, the steps that have an
//! appliance read with their recipes, and the use cases that write and read the appliance of a
//! step on those stores: a name linked to an appliance, a step written with the name of an
//! appliance, a recipe read with the name its appliance has now, the names without an appliance
//! and the number of recipes that use each appliance. The appliances are told by the in-memory port
//! of the appliances on every adapter, the database keeping their rows for the foreign key of a
//! step: the composition with Profitability is the app crate's (CPT-11.9).

use comptoir_journal::testing::TheseIds;
use comptoir_journal::{ChangeAction, FieldChange};
use comptoir_kernel::Name;
use serde_json::{Value, json};
use uuid::Uuid;

use super::recipe_writes::{entry, journaled};
use super::recipes::{find, for_change, harness, recipe, recipe_id, step, step_id};
use super::{
    ArticlesOfACase, RecipesHarness, ToldAppliances, an_actor, articles_of, example_id, in_a_unit,
    read, read_in_a_unit,
};
use crate::testing::InMemoryAppliances;
use crate::{
    AddStepOutcome, AddStepPorts, AddStepRequest, Appliance, ApplianceId, ChangeStepOutcome,
    ChangeStepPorts, ChangeStepRequest, LinkStepsOutcome, LinkStepsPorts, LinkStepsRequest,
    NameWithoutAnAppliance, NamedRecipe, ReadRecipePorts, RecipeReading, RecipeRepository, Step,
    StepChange, StepContent, StepField, StepHoldingAName, StepOfARecipe, add_step, change_step,
    count_recipes_using_appliances, link_steps_to_appliance, list_names_without_an_appliance,
    read_recipe, step_totals_of,
};

/// The appliance of a case, by its number.
fn appliance_id(case: u32, number: u32) -> ApplianceId {
    example_id('d', case, number).into()
}

fn name(text: &str) -> Name {
    Name::parse(text, "a name of a case").unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// The appliance of a case under its number and its name.
fn appliance(case: u32, number: u32, called: &str) -> Appliance {
    Appliance {
        id: appliance_id(case, number),
        name: name(called),
    }
}

/// The appliances kept by Profitability, and the port that tells them.
async fn keeping<H: RecipesHarness>(harness: &H, appliances: &[Appliance]) -> ToldAppliances<H> {
    let mut told = InMemoryAppliances::default();
    for appliance in appliances {
        harness.keep_appliance(appliance).await;
        told = told.holding_appliance(appliance.clone());
    }
    ToldAppliances::telling(told)
}

/// The tart of a case and "Flan exemple <case>", its second recipe, kept, with the articles of
/// the case.
async fn tart_and_flan<H: RecipesHarness>(harness: &H, case: u32) -> ArticlesOfACase<H> {
    let articles = articles_of(harness, case).await;
    in_a_unit(harness, async |stores: &mut H::Stores| {
        stores.add_recipe(&recipe(case, 1).build()).await?;
        let flan = recipe(case, 2).named(&format!("Flan exemple {case}"));
        stores.add_recipe(&flan.build()).await.map(|_| ())
    })
    .await;
    articles
}

/// Keeps the steps given, each in the recipe of its number.
async fn keeping_steps<H: RecipesHarness>(harness: &H, case: u32, steps: &[(u32, Step)]) {
    in_a_unit(harness, async |stores: &mut H::Stores| {
        for (recipe, step) in steps {
            stores.add_step(recipe_id(case, *recipe), step).await?;
        }
        Ok(())
    })
    .await;
}

/// The steps of a recipe of a case, read for a change through a unit.
async fn steps_for_change<H: RecipesHarness>(harness: &H, case: u32, recipe: u32) -> Vec<Step> {
    let read = for_change(harness, recipe_id(case, recipe)).await;
    read.map(|recipe| recipe.steps().to_vec())
        .unwrap_or_else(|| panic!("the recipe {recipe} of the case {case}"))
}

/// The steps of a recipe of a case, read outside any unit.
async fn steps_read<H: RecipesHarness>(harness: &H, case: u32, recipe: u32) -> Vec<Step> {
    let read = find(harness, recipe_id(case, recipe)).await;
    read.map(|recipe| recipe.steps().to_vec())
        .unwrap_or_else(|| panic!("the recipe {recipe} of the case {case}"))
}

/// The steps with an appliance, each as its recipe and its identifier, in one order.
fn sorted(mut steps: Vec<StepOfARecipe>) -> Vec<StepOfARecipe> {
    steps.sort_by_key(|of_a_recipe| Uuid::from(of_a_recipe.step.id()));
    steps
}

fn named(case: u32, number: u32, called: &str) -> NamedRecipe {
    NamedRecipe {
        id: recipe_id(case, number),
        name: called.to_string(),
    }
}

/// Keeps a step that uses an appliance of the venue and a step that holds a name without an
/// appliance, each read back as it was kept, then replaces each with the other kind of appliance.
pub async fn keeps_a_step_using_an_appliance_or_a_name_and_replaces_one_with_the_other<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    tart_and_flan(&harness, 84).await;
    keeping(&harness, &[appliance(84, 1, "Four ventilé exemple")]).await;
    let oven = appliance_id(84, 1);
    let baking = step(84, 1).using_the_appliance(oven, 25);
    let firing = step(84, 2).using("Four à sole", 40);
    keeping_steps(
        &harness,
        84,
        &[(1, baking.clone().build()), (1, firing.clone().build())],
    )
    .await;

    let kept = steps_for_change(&harness, 84, 1).await;
    assert_eq!(kept, [baking.clone().build(), firing.clone().build()]);
    assert_eq!(steps_read(&harness, 84, 1).await, kept);
    assert_eq!(
        kept.iter()
            .map(|step| (step.content().appliance, step.content().appliance_id))
            .collect::<Vec<_>>(),
        [(None, Some(oven)), (Some("Four à sole".to_string()), None)]
    );

    let named_now = baking.using("Étuve exemple", 30).build();
    let linked_now = firing.using_the_appliance(oven, 40).build();
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.replace_step(recipe_id(84, 1), &named_now).await?;
        stores.replace_step(recipe_id(84, 1), &linked_now).await
    })
    .await;

    assert_eq!(
        steps_for_change(&harness, 84, 1).await,
        [named_now, linked_now]
    );
}

/// Reads every step that has an appliance, of the venue or a name without one, with its recipe,
/// inside a unit and outside any, and none of the steps without an appliance.
pub async fn reads_every_step_that_has_an_appliance_with_its_recipe_and_no_other<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    tart_and_flan(&harness, 85).await;
    keeping(&harness, &[appliance(85, 1, "Four ventilé exemple")]).await;
    let baking = step(85, 1)
        .using_the_appliance(appliance_id(85, 1), 25)
        .build();
    let lining = step(85, 2).working(10).build();
    let resting = step(85, 3).using("Cellule exemple", 90).build();
    let of_the_flan = step(85, 4).using("Four à sole", 40).at(1).build();
    keeping_steps(
        &harness,
        85,
        &[
            (1, baking.clone()),
            (1, lining),
            (1, resting.clone()),
            (2, of_the_flan.clone()),
        ],
    )
    .await;

    let outside = read(
        harness.unit().steps_with_an_appliance().await,
        "the steps with an appliance",
    );
    let inside = read_in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.steps_with_an_appliance_for_change().await
    })
    .await;

    let tart = named(85, 1, "Tarte exemple 85");
    let expected = sorted(vec![
        StepOfARecipe {
            recipe: tart.clone(),
            step: baking,
        },
        StepOfARecipe {
            recipe: tart,
            step: resting,
        },
        StepOfARecipe {
            recipe: named(85, 2, "Flan exemple 85"),
            step: of_the_flan,
        },
    ]);
    assert_eq!(sorted(outside), expected);
    assert_eq!(sorted(inside), expected);
}

/// The steps of the case of the linking: "four ventilé" twice in the tart, "Four à sole" in the
/// tart, "FOUR VENTILÉ" in the flan.
async fn steps_naming_ovens<H: RecipesHarness>(harness: &H, case: u32) {
    keeping_steps(
        harness,
        case,
        &[
            (1, step(case, 1).using("four ventilé", 25).build()),
            (1, step(case, 2).using("Four à sole", 40).build()),
            (1, step(case, 3).using("four ventilé", 10).build()),
            (2, step(case, 4).using("FOUR VENTILÉ", 35).at(1).build()),
        ],
    )
    .await;
}

async fn link<H: RecipesHarness>(
    harness: &H,
    appliances: &ToldAppliances<H>,
    called: &str,
    appliance_id: ApplianceId,
) -> Result<Vec<StepOfARecipe>, LinkStepsOutcome> {
    let ports = LinkStepsPorts {
        writes: harness.unit(),
        appliances,
    };
    let request = LinkStepsRequest {
        name: called.to_string(),
        appliance_id,
        actor: an_actor(),
    };
    let linked = link_steps_to_appliance(ports, request).await;
    read(linked, "the linking").map_err(|refusal| refusal.outcome)
}

/// CPT-11.5 AC1: links every step of the name "four ventilé", whatever its case, to the appliance
/// "Four ventilé", each step journaled before and after, the flan first by the name of its recipe;
/// "Four à sole" keeps its name. An appliance the port does not know is refused, and nothing more
/// is written.
pub async fn links_every_step_of_a_name_to_an_appliance_one_entry_per_step<H: RecipesHarness>() {
    let harness = harness::<H>().await;
    tart_and_flan(&harness, 86).await;
    let told = keeping(&harness, &[appliance(86, 1, "Four ventilé")]).await;
    let oven = appliance_id(86, 1);
    steps_naming_ovens(&harness, 86).await;

    let unknown = link(&harness, &told, "four ventilé", appliance_id(86, 9)).await;
    let linked = link(&harness, &told, "four ventilé", oven).await;

    assert_eq!(unknown, Err(LinkStepsOutcome::UnknownAppliance));
    let linked = linked.unwrap_or_else(|outcome| panic!("the linking: {outcome:?}"));
    assert_eq!(
        linked
            .iter()
            .map(|of_a_recipe| (of_a_recipe.recipe.id, of_a_recipe.step.id()))
            .collect::<Vec<_>>(),
        [
            (recipe_id(86, 2), step_id(86, 4)),
            (recipe_id(86, 1), step_id(86, 1)),
            (recipe_id(86, 1), step_id(86, 3)),
        ]
    );
    let tart = steps_for_change(&harness, 86, 1).await;
    let flan = steps_for_change(&harness, 86, 2).await;
    assert_eq!(
        tart.iter()
            .chain(&flan)
            .map(|step| {
                let content = step.content();
                (
                    content.appliance,
                    content.appliance_id,
                    content.appliance_time,
                )
            })
            .collect::<Vec<_>>(),
        [
            (None, Some(oven), Some(25)),
            (Some("Four à sole".to_string()), None, Some(40)),
            (None, Some(oven), Some(10)),
            (None, Some(oven), Some(35)),
        ]
    );
    for (number, written) in [
        (1, "four ventilé"),
        (3, "four ventilé"),
        (4, "FOUR VENTILÉ"),
    ] {
        assert_eq!(
            journaled(&harness, step_id(86, number)).await,
            [entry(
                "recipe-step",
                ChangeAction::Changed,
                vec![
                    FieldChange::changed("appliance", json!(written), Value::Null),
                    FieldChange::changed("applianceId", Value::Null, json!(oven.to_string())),
                ],
            )],
            "the step {number}"
        );
    }
    assert_eq!(journaled(&harness, step_id(86, 2)).await, []);
}

async fn add<H: RecipesHarness>(
    harness: &H,
    appliances: &ToldAppliances<H>,
    case: u32,
    number: u32,
    content: StepContent,
) -> Result<Step, AddStepOutcome> {
    let ids = TheseIds::new([Uuid::from(step_id(case, number))]);
    let ports = AddStepPorts {
        writes: harness.unit(),
        ids: &ids,
        appliances,
    };
    let request = AddStepRequest {
        recipe_id: recipe_id(case, 1),
        content,
        actor: an_actor(),
    };
    let added = add_step(ports, request).await;
    read(added, "the addition").map_err(|refusal| refusal.outcome)
}

async fn change<H: RecipesHarness>(
    harness: &H,
    appliances: &ToldAppliances<H>,
    case: u32,
    number: u32,
    change: StepChange,
) -> Result<(Step, Vec<StepField>), ChangeStepOutcome> {
    let ports = ChangeStepPorts {
        writes: harness.unit(),
        appliances,
    };
    let request = ChangeStepRequest {
        recipe_id: recipe_id(case, 1),
        step_id: step_id(case, number),
        change,
        actor: an_actor(),
    };
    let changed = change_step(ports, request).await;
    read(changed, "the change")
        .map(|changing| (changing.step, changing.changed_fields))
        .map_err(|refusal| refusal.outcome)
}

fn baking(appliance: Option<&str>, appliance_id: Option<ApplianceId>) -> StepContent {
    StepContent {
        text: "Cuire.".to_string(),
        working_time: None,
        appliance: appliance.map(str::to_string),
        appliance_id,
        appliance_time: Some(25),
        resting_time: None,
    }
}

/// CPT-11.5 AC2: a step written with "FOUR VENTILE" while the port has "Four ventilé" uses that
/// appliance, added and changed; a name that matches none stays a name; an identifier the port
/// does not know is refused on the field of the appliance, added or changed, and nothing is
/// written.
pub async fn writes_a_step_named_as_an_appliance_with_it_and_refuses_an_unknown_one<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    tart_and_flan(&harness, 87).await;
    let told = keeping(&harness, &[appliance(87, 1, "Four ventilé")]).await;
    let oven = appliance_id(87, 1);
    let unknown = appliance_id(87, 9);

    let added = add(&harness, &told, 87, 1, baking(Some("FOUR VENTILE"), None)).await;
    let refused = add(&harness, &told, 87, 2, baking(None, Some(unknown))).await;
    let other = add(&harness, &told, 87, 2, baking(Some("Four à sole"), None)).await;
    let to_the_oven = StepChange {
        appliance: Some(Some("four ventilé".to_string())),
        ..StepChange::default()
    };
    let changed = change(&harness, &told, 87, 2, to_the_oven).await;
    let to_an_unknown = StepChange {
        appliance_id: Some(Some(unknown)),
        ..StepChange::default()
    };
    let refused_change = change(&harness, &told, 87, 1, to_an_unknown).await;

    assert_eq!(
        added.map(|step| step.content().appliance_id),
        Ok(Some(oven))
    );
    assert_eq!(refused, Err(AddStepOutcome::UnknownAppliance));
    assert_eq!(
        AddStepOutcome::UnknownAppliance.field(),
        Some(StepField::Appliance)
    );
    assert_eq!(
        other.map(|step| step.content().appliance),
        Ok(Some("Four à sole".to_string()))
    );
    assert_eq!(
        changed.map(|(step, fields)| (step.content().appliance_id, fields)),
        Ok((Some(oven), vec![StepField::Appliance]))
    );
    assert_eq!(refused_change, Err(ChangeStepOutcome::UnknownAppliance));
    assert_eq!(
        ChangeStepOutcome::UnknownAppliance.field(),
        Some(StepField::Appliance)
    );
    assert_eq!(
        steps_for_change(&harness, 87, 1)
            .await
            .iter()
            .map(|step| step.content().appliance_id)
            .collect::<Vec<_>>(),
        [Some(oven), Some(oven)]
    );
}

/// CPT-11.5 AC3: a recipe whose steps use an appliance, read while the port names it "Four
/// ventilé" then "Four mixte", shows the name of the moment on its steps and its totals, which
/// group the times of the appliance under it, a name without an appliance apart.
pub async fn reads_a_recipe_with_the_name_its_appliance_has_now_in_its_steps_and_totals<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let articles = tart_and_flan(&harness, 88).await;
    keeping(&harness, &[appliance(88, 1, "Four ventilé")]).await;
    let oven = appliance_id(88, 1);
    keeping_steps(
        &harness,
        88,
        &[
            (1, step(88, 1).using_the_appliance(oven, 25).build()),
            (1, step(88, 2).using("four ventilé", 5).build()),
            (1, step(88, 3).using_the_appliance(oven, 10).build()),
        ],
    )
    .await;

    for called in ["Four ventilé", "Four mixte"] {
        let told = ToldAppliances::<H>::telling(
            InMemoryAppliances::default().holding_appliance(appliance(88, 1, called)),
        );
        let ports = ReadRecipePorts {
            recipes: harness.unit(),
            ingredients: &articles.ingredients,
            appliances: &told,
        };
        let recipe = read(read_recipe(ports, recipe_id(88, 1)).await, "the tart")
            .unwrap_or_else(|refusal| panic!("the tart: {}", refusal.message));

        let shown: Vec<&str> = recipe
            .steps
            .iter()
            .filter_map(Step::appliance)
            .map(|used| used.appliance.name_among(&recipe.appliances).value())
            .collect();
        assert_eq!(shown, [called, "four ventilé", called]);
        let totals = step_totals_of(&recipe.steps, &recipe.appliances);
        assert_eq!(
            totals
                .appliance_times
                .iter()
                .map(|total| (
                    total.appliance.value(),
                    total.appliance_id,
                    total.time.minutes()
                ))
                .collect::<Vec<_>>(),
            [(called, Some(oven), 35), ("four ventilé", None, 5)]
        );
    }
}

/// CPT-11.5 AC4: lists the names without an appliance, each once whatever its case, with its
/// steps, their recipes, positions and times, in the order of the names; and counts once a recipe
/// that uses an appliance in several steps.
pub async fn lists_the_names_without_an_appliance_and_counts_the_recipes_using_each<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    tart_and_flan(&harness, 89).await;
    keeping(
        &harness,
        &[appliance(89, 1, "Four ventilé"), appliance(89, 2, "Étuve")],
    )
    .await;
    let (oven, proofer) = (appliance_id(89, 1), appliance_id(89, 2));
    keeping_steps(
        &harness,
        89,
        &[
            (1, step(89, 1).using("Four à sole", 40).build()),
            (1, step(89, 2).using_the_appliance(oven, 25).build()),
            (1, step(89, 3).using_the_appliance(oven, 10).build()),
            (1, step(89, 4).using("Cellule", 90).build()),
            (2, step(89, 5).using("four à sole", 30).at(1).build()),
            (2, step(89, 6).using_the_appliance(oven, 20).at(2).build()),
            (
                2,
                step(89, 7).using_the_appliance(proofer, 60).at(3).build(),
            ),
        ],
    )
    .await;

    let names = read(
        list_names_without_an_appliance(harness.unit()).await,
        "the names without an appliance",
    );
    let counts = read(
        count_recipes_using_appliances(harness.unit()).await,
        "the recipes using each appliance",
    );

    let holding =
        |recipe: NamedRecipe, number: u32, position: i64, minutes: i64| StepHoldingAName {
            recipe,
            step_id: step_id(89, number),
            position,
            time: comptoir_kernel::Duration::of_minutes(minutes, "a time of a case")
                .unwrap_or_else(|refusal| panic!("{}", refusal.message)),
        };
    let (tart, flan) = (
        named(89, 1, "Tarte exemple 89"),
        named(89, 2, "Flan exemple 89"),
    );
    assert_eq!(
        names,
        [
            NameWithoutAnAppliance {
                name: name("Cellule"),
                steps: vec![holding(tart.clone(), 4, 4, 90)],
            },
            NameWithoutAnAppliance {
                name: name("four à sole"),
                steps: vec![holding(flan, 5, 1, 30), holding(tart, 1, 1, 40)],
            },
        ]
    );
    assert_eq!(
        counts,
        std::collections::HashMap::from([(oven, 2), (proofer, 1)])
    );
}

/// The tests of every case of this suite for a harness: `step_appliances_contract!(Harness,
/// #[test] with at_once)` or `step_appliances_contract!(Harness, #[tokio::test] async)`.
#[macro_export]
macro_rules! step_appliances_contract {
    ($($form:tt)*) => {
        $crate::__recipes_contract_tests!(step_appliances; [$($form)*];
            keeps_a_step_using_an_appliance_or_a_name_and_replaces_one_with_the_other,
            reads_every_step_that_has_an_appliance_with_its_recipe_and_no_other,
            links_every_step_of_a_name_to_an_appliance_one_entry_per_step,
            writes_a_step_named_as_an_appliance_with_it_and_refuses_an_unknown_one,
            reads_a_recipe_with_the_name_its_appliance_has_now_in_its_steps_and_totals,
            lists_the_names_without_an_appliance_and_counts_the_recipes_using_each,
        );
    };
}
