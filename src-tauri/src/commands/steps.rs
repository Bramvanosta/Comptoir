//! The operations of the steps of a recipe: add, change, move and remove one, each answering the
//! JSON of the route of the TypeScript server it replaced (removed in CPT-07.27) and its refusals
//! as the typed error, with the code of the route as its kind. A step is named by its identifier in
//! any letter case, as the route read it. A recipe is read with its steps and their totals by
//! `read_recipe_inner`. The page of a recipe (CPT-07.9) gets its own operations, which the
//! commands of the window call: they take what was typed and answer the steps written, the local
//! MCP server keeping the operations above and their JSON.

use std::fmt::Display;

use comptoir_kernel::{
    self as kernel, Duration, MAXIMUM_NAME_LENGTH, length_of, optional_text_of, shown_duration,
    shown_number,
};
use comptoir_recipes::{
    self as recipes, AddStepOutcome, AddStepPorts, AddStepRequest, Appliance, ApplianceReading,
    Appliances, ChangeStepOutcome, ChangeStepPorts, ChangeStepRequest, MAXIMUM_STEP_TEXT_LENGTH,
    MoveStepOutcome, MoveStepPorts, MoveStepRequest, RemoveStepOutcome, RemoveStepPorts,
    RemoveStepRequest, StepContent, StepField, TimeField, add_step, change_step, move_step,
    remove_step, step_totals_of,
};
use uuid::Uuid;

use super::input::{
    LONGEST_NAME_READ, MARGIN_FOR_THE_SPACES_OF_A_NAME, bounded, from_the_first, line_refused,
    typed_bounded,
};
use super::recipes::{failed, step_of};
use crate::contract::{
    ApplianceOfAStep, ErrorDto, FactKind, FactOfASheet, RefusedField, Step, StepAddition,
    StepChange, StepMove, StepOnItsPage, Steps, StepsOnItsPage, TimeOfAStep, TypedRefusal,
    TypedStepAddition, TypedStepChange, sentence_of,
};
use crate::recipes::{RecipesPorts, RecipesUnit};

/// The longest text of a step read, a little above its longest, as a name is.
pub(super) const LONGEST_TEXT_READ: usize =
    MAXIMUM_STEP_TEXT_LENGTH + MARGIN_FOR_THE_SPACES_OF_A_NAME;

/// The longest name of an appliance read: it is read as a name is.
pub(super) const LONGEST_APPLIANCE_READ: usize = LONGEST_NAME_READ;

/// Adds a step to the recipe `recipe_id`, after the steps it has, its creation journaled with the
/// actor of the ports.
pub async fn add_step_inner<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    recipe_id: Uuid,
    addition: StepAddition,
) -> Result<Step, ErrorDto>
where
    U: RecipesUnit<E>,
    A: Appliances<U::Stores, Error = E> + ApplianceReading<Error = E>,
    E: Display,
{
    bounded("text", &addition.text, LONGEST_TEXT_READ)?;
    if let Some(appliance) = &addition.appliance {
        bounded("appliance", appliance, LONGEST_APPLIANCE_READ)?;
    }
    let request = AddStepRequest {
        recipe_id: recipe_id.into(),
        content: StepContent {
            text: addition.text,
            working_time: addition.working_time.map(i64::from),
            appliance: addition.appliance,
            appliance_id: addition.appliance_id.map(Into::into),
            appliance_time: addition.appliance_time.map(i64::from),
            resting_time: addition.resting_time.map(i64::from),
        },
        actor: ports.actor.clone(),
    };
    let add_ports = AddStepPorts {
        writes: ports.unit,
        ids: ports.ids,
        appliances: &ports.appliances,
    };
    let added = add_step(add_ports, request).await.map_err(failed)?;
    let step = added.map_err(|refusal| {
        let message = &refusal.message;
        match refusal.outcome {
            AddStepOutcome::InvalidText => invalid(StepField::Text, message),
            AddStepOutcome::InvalidTime { field } => invalid(field.into(), message),
            AddStepOutcome::InvalidAppliance => invalid(StepField::Appliance, message),
            AddStepOutcome::IncompleteAppliance { field } => invalid(field.into(), message),
            AddStepOutcome::UnknownAppliance => unknown_appliance(message),
            AddStepOutcome::UnknownRecipe => ErrorDto::UnknownRecipe {
                message: sentence_of(message),
            },
        }
    })?;
    let appliances = appliances_of(ports, std::slice::from_ref(&step)).await?;
    Ok(step_of(&step, &appliances))
}

/// Changes the fields the change gives of the step `id` of the recipe `recipe_id`, where it is,
/// each change journaled with the actor of the ports.
pub async fn change_step_inner<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    recipe_id: Uuid,
    id: Uuid,
    change: StepChange,
) -> Result<Step, ErrorDto>
where
    U: RecipesUnit<E>,
    A: Appliances<U::Stores, Error = E> + ApplianceReading<Error = E>,
    E: Display,
{
    if let Some(text) = &change.text {
        bounded("text", text, LONGEST_TEXT_READ)?;
    }
    if let Some(Some(appliance)) = &change.appliance {
        bounded("appliance", appliance, LONGEST_APPLIANCE_READ)?;
    }
    let request = ChangeStepRequest {
        recipe_id: recipe_id.into(),
        step_id: id.into(),
        change: comptoir_recipes::StepChange {
            text: change.text,
            working_time: change.working_time.map(|time| time.map(i64::from)),
            appliance: change.appliance,
            appliance_id: change.appliance_id.map(|id| Some(id.into())),
            appliance_time: change.appliance_time.map(|time| time.map(i64::from)),
            resting_time: change.resting_time.map(|time| time.map(i64::from)),
        },
        actor: ports.actor.clone(),
    };
    let change_ports = ChangeStepPorts {
        writes: ports.unit,
        appliances: &ports.appliances,
    };
    let changed = change_step(change_ports, request).await.map_err(failed)?;
    let changing = changed.map_err(|refusal| {
        let message = &refusal.message;
        match refusal.outcome {
            ChangeStepOutcome::InvalidText => invalid(StepField::Text, message),
            ChangeStepOutcome::InvalidTime { field } => invalid(field.into(), message),
            ChangeStepOutcome::InvalidAppliance => invalid(StepField::Appliance, message),
            ChangeStepOutcome::IncompleteAppliance { field } => invalid(field.into(), message),
            ChangeStepOutcome::UnknownAppliance => unknown_appliance(message),
            ChangeStepOutcome::UnknownRecipe => ErrorDto::UnknownRecipe {
                message: sentence_of(message),
            },
            ChangeStepOutcome::UnknownStep => ErrorDto::UnknownStep {
                message: sentence_of(message),
            },
        }
    })?;
    let appliances = appliances_of(ports, std::slice::from_ref(&changing.step)).await?;
    Ok(step_of(&changing.step, &appliances))
}

/// Moves the step `id` of the recipe `recipe_id` to a position, the order before and after
/// journaled with the actor of the ports, and answers every step of the recipe in its new order.
pub async fn move_step_inner<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    recipe_id: Uuid,
    id: Uuid,
    movement: StepMove,
) -> Result<Steps, ErrorDto>
where
    U: RecipesUnit<E>,
    A: Appliances<U::Stores, Error = E> + ApplianceReading<Error = E>,
    E: Display,
{
    from_the_first("position", movement.position)?;
    let request = MoveStepRequest {
        recipe_id: recipe_id.into(),
        step_id: id.into(),
        position: i64::from(movement.position),
        actor: ports.actor.clone(),
    };
    let moved = move_step(MoveStepPorts { writes: ports.unit }, request)
        .await
        .map_err(failed)?;
    let steps = moved.map_err(|refusal| {
        let message = &refusal.message;
        match refusal.outcome {
            MoveStepOutcome::InvalidStepPosition => invalid(StepField::Position, message),
            MoveStepOutcome::UnknownRecipe => ErrorDto::UnknownRecipe {
                message: sentence_of(message),
            },
            MoveStepOutcome::UnknownStep => ErrorDto::UnknownStep {
                message: sentence_of(message),
            },
        }
    })?;
    let appliances = appliances_of(ports, &steps).await?;
    Ok(Steps {
        steps: steps
            .iter()
            .map(|step| step_of(step, &appliances))
            .collect(),
    })
}

/// Removes the step `id` of the recipe `recipe_id`, its deletion journaled with the actor of the
/// ports; the steps after it each come one position closer to the first.
pub async fn remove_step_inner<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    recipe_id: Uuid,
    id: Uuid,
) -> Result<(), ErrorDto>
where
    U: RecipesUnit<E>,
    A: Appliances<U::Stores, Error = E> + ApplianceReading<Error = E>,
    E: Display,
{
    removed_steps(ports, recipe_id, id).await.map(|_| ())
}

/// Removes the step `id` of the recipe `recipe_id` as `remove_step_inner` does, and answers the
/// steps the recipe keeps, numbered in their order, as the page of its recipe shows them.
pub async fn remove_step_on_its_page_inner<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    recipe_id: Uuid,
    id: Uuid,
) -> Result<StepsOnItsPage, ErrorDto>
where
    U: RecipesUnit<E>,
    A: Appliances<U::Stores, Error = E> + ApplianceReading<Error = E>,
    E: Display,
{
    let steps = removed_steps(ports, recipe_id, id).await?;
    let appliances = appliances_of(ports, &steps).await?;
    Ok(StepsOnItsPage {
        steps: steps_on_its_page(&steps, &appliances),
    })
}

/// Removes the step `id` of the recipe `recipe_id`, its deletion journaled with the actor of the
/// ports, and answers the steps the recipe keeps.
async fn removed_steps<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    recipe_id: Uuid,
    id: Uuid,
) -> Result<Vec<recipes::Step>, ErrorDto>
where
    U: RecipesUnit<E>,
    A: Appliances<U::Stores, Error = E> + ApplianceReading<Error = E>,
    E: Display,
{
    let request = RemoveStepRequest {
        recipe_id: recipe_id.into(),
        step_id: id.into(),
        actor: ports.actor.clone(),
    };
    let removed = remove_step(RemoveStepPorts { writes: ports.unit }, request)
        .await
        .map_err(failed)?;
    removed.map_err(step_not_removed)
}

/// The refusal of the removal of a step as the typed error.
pub(super) fn step_not_removed(refusal: comptoir_kernel::Refusal<RemoveStepOutcome>) -> ErrorDto {
    let message = sentence_of(&refusal.message);
    match refusal.outcome {
        RemoveStepOutcome::UnknownRecipe => ErrorDto::UnknownRecipe { message },
        RemoveStepOutcome::UnknownStep => ErrorDto::UnknownStep { message },
    }
}

/// Adds a step to the recipe `recipe_id`, its text as it was typed, after the steps it has, and
/// answers it as the page of its recipe shows it; a text the core refuses is refused on `text`
/// with why.
pub async fn add_step_on_its_page_inner<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    recipe_id: Uuid,
    addition: TypedStepAddition,
) -> Result<StepOnItsPage, ErrorDto>
where
    U: RecipesUnit<E>,
    A: Appliances<U::Stores, Error = E> + ApplianceReading<Error = E>,
    E: Display,
{
    typed_bounded("text", &addition.text, LONGEST_TEXT_READ)?;
    let typed = addition.text.clone();
    let request = AddStepRequest {
        recipe_id: recipe_id.into(),
        content: StepContent {
            text: addition.text,
            working_time: None,
            appliance: None,
            appliance_id: None,
            appliance_time: None,
            resting_time: None,
        },
        actor: ports.actor.clone(),
    };
    let add_ports = AddStepPorts {
        writes: ports.unit,
        ids: ports.ids,
        appliances: &ports.appliances,
    };
    let added = add_step(add_ports, request).await.map_err(failed)?;
    let step = added.map_err(|refusal| {
        let message = &refusal.message;
        match refusal.outcome {
            AddStepOutcome::InvalidText => text_refused(&typed, message),
            AddStepOutcome::InvalidTime { field } => invalid(field.into(), message),
            AddStepOutcome::InvalidAppliance => invalid(StepField::Appliance, message),
            AddStepOutcome::IncompleteAppliance { field } => invalid(field.into(), message),
            AddStepOutcome::UnknownAppliance => unknown_appliance(message),
            AddStepOutcome::UnknownRecipe => ErrorDto::UnknownRecipe {
                message: sentence_of(message),
            },
        }
    })?;
    let appliances = appliances_of(ports, std::slice::from_ref(&step)).await?;
    Ok(step_on_its_page(&step, &appliances))
}

/// Changes the fields the change gives of the step `id` of the recipe `recipe_id`, each as it was
/// typed, where it is, and answers it as the page of its recipe shows it. A time is read as a
/// number is typed (`15`), a blank one removing it; each field the core refuses is refused on its
/// name with why, `empty` saying the half of an appliance given without the other is missing.
pub async fn change_step_on_its_page_inner<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    recipe_id: Uuid,
    id: Uuid,
    change: TypedStepChange,
) -> Result<StepOnItsPage, ErrorDto>
where
    U: RecipesUnit<E>,
    A: Appliances<U::Stores, Error = E> + ApplianceReading<Error = E>,
    E: Display,
{
    if let Some(text) = &change.text {
        typed_bounded("text", text, LONGEST_TEXT_READ)?;
    }
    if let Some(appliance) = &change.appliance {
        typed_bounded("appliance", appliance, LONGEST_APPLIANCE_READ)?;
    }
    let working_time = typed_time("workingTime", change.working_time.as_deref())?;
    let appliance_time = typed_time("applianceTime", change.appliance_time.as_deref())?;
    let resting_time = typed_time("restingTime", change.resting_time.as_deref())?;
    let read = |field: TimeField| match field {
        TimeField::WorkingTime => working_time,
        TimeField::ApplianceTime => appliance_time,
        TimeField::RestingTime => resting_time,
    };
    let request = ChangeStepRequest {
        recipe_id: recipe_id.into(),
        step_id: id.into(),
        change: comptoir_recipes::StepChange {
            text: change.text.clone(),
            working_time,
            appliance: change.appliance.clone().map(Some),
            appliance_id: change.appliance_id.map(|id| Some(id.into())),
            appliance_time,
            resting_time,
        },
        actor: ports.actor.clone(),
    };
    let change_ports = ChangeStepPorts {
        writes: ports.unit,
        appliances: &ports.appliances,
    };
    let changed = change_step(change_ports, request).await.map_err(failed)?;
    let changing = changed.map_err(|refusal| {
        let message = &refusal.message;
        match refusal.outcome {
            ChangeStepOutcome::InvalidText => {
                text_refused(change.text.as_deref().unwrap_or_default(), message)
            }
            ChangeStepOutcome::InvalidTime { field } => {
                time_refused(StepField::from(field), read(field).flatten(), message)
            }
            ChangeStepOutcome::InvalidAppliance => line_refused(
                "appliance",
                change.appliance.as_deref().unwrap_or_default(),
                MAXIMUM_NAME_LENGTH,
                message,
            ),
            ChangeStepOutcome::IncompleteAppliance { field } => {
                ErrorDto::refused_as_typed(name_of(field.into()), TypedRefusal::Empty, message)
            }
            ChangeStepOutcome::UnknownAppliance => unknown_appliance(message),
            ChangeStepOutcome::UnknownRecipe => ErrorDto::UnknownRecipe {
                message: sentence_of(message),
            },
            ChangeStepOutcome::UnknownStep => ErrorDto::UnknownStep {
                message: sentence_of(message),
            },
        }
    })?;
    let appliances = appliances_of(ports, std::slice::from_ref(&changing.step)).await?;
    Ok(step_on_its_page(&changing.step, &appliances))
}

/// Moves the step `id` of the recipe `recipe_id` to a position, as `move_step_inner` does, and
/// answers every step of the recipe in its new order as its page shows them.
pub async fn move_step_on_its_page_inner<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    recipe_id: Uuid,
    id: Uuid,
    movement: StepMove,
) -> Result<StepsOnItsPage, ErrorDto>
where
    U: RecipesUnit<E>,
    A: Appliances<U::Stores, Error = E> + ApplianceReading<Error = E>,
    E: Display,
{
    from_the_first("position", movement.position)?;
    let request = MoveStepRequest {
        recipe_id: recipe_id.into(),
        step_id: id.into(),
        position: i64::from(movement.position),
        actor: ports.actor.clone(),
    };
    let moved = move_step(MoveStepPorts { writes: ports.unit }, request)
        .await
        .map_err(failed)?;
    let steps = moved.map_err(|refusal| {
        let message = &refusal.message;
        match refusal.outcome {
            MoveStepOutcome::InvalidStepPosition => invalid(StepField::Position, message),
            MoveStepOutcome::UnknownRecipe => ErrorDto::UnknownRecipe {
                message: sentence_of(message),
            },
            MoveStepOutcome::UnknownStep => ErrorDto::UnknownStep {
                message: sentence_of(message),
            },
        }
    })?;
    let appliances = appliances_of(ports, &steps).await?;
    Ok(StepsOnItsPage {
        steps: steps_on_its_page(&steps, &appliances),
    })
}

/// The appliances of the venue the steps answered use, each with its name now, read outside the
/// unit once the write is kept: none when no step uses one.
async fn appliances_of<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    steps: &[recipes::Step],
) -> Result<Vec<Appliance>, ErrorDto>
where
    A: ApplianceReading<Error = E>,
    E: Display,
{
    let ids: Vec<_> = steps
        .iter()
        .filter_map(recipes::Step::appliance)
        .filter_map(|used| used.appliance.appliance_id())
        .collect();
    ports
        .appliances
        .appliances_of_steps(&ids)
        .await
        .map_err(ErrorDto::database)
}

/// The refusal of an appliance of the venue that no appliance is, on the field it was given by.
pub(super) fn unknown_appliance(message: &str) -> ErrorDto {
    ErrorDto::UnknownAppliance {
        message: sentence_of(message),
        data: RefusedField {
            field: "applianceId".to_string(),
        },
    }
}

/// The minutes a person typed for a time of a step, in `field`: none for a text blank once
/// trimmed, which removes the time; a number read as `typed_number` reads it and refused as no
/// number or ambiguous; one that is no whole number of minutes the domain can hold refused as no
/// duration. Whether it is above zero and at most 30 days is the domain's to judge.
fn typed_time(field: &str, typed: Option<&str>) -> Result<Option<Option<i64>>, ErrorDto> {
    let Some(typed) = typed else {
        return Ok(None);
    };
    if typed.trim().is_empty() {
        return Ok(Some(None));
    }
    let number = super::input::typed_number(field, typed)?;
    let is_whole = number.denominator() == kernel::Ratio::one().denominator();
    let minutes = is_whole
        .then(|| i64::try_from(number.numerator()).ok())
        .flatten();
    match minutes {
        Some(minutes) => Ok(Some(Some(minutes))),
        None => Err(ErrorDto::refused_as_typed(
            field,
            TypedRefusal::NotADuration,
            &format!("{} is a whole number of minutes", said_of(field)),
        )),
    }
}

/// How a time of a step is called in a refusal of what was typed.
fn said_of(field: &str) -> &'static str {
    match field {
        "workingTime" => "the working time of a step",
        "applianceTime" => "the time of the appliance of a step",
        _ => "the resting time of a step",
    }
}

/// The refusal of a time of a step the domain refused, which was read as `minutes`: not above
/// zero, or above 30 days.
fn time_refused(field: StepField, minutes: Option<i64>, message: &str) -> ErrorDto {
    let reason = if minutes.is_some_and(|minutes| minutes <= 0) {
        TypedRefusal::NotAboveZero
    } else {
        TypedRefusal::NotADuration
    };
    ErrorDto::refused_as_typed(name_of(field), reason, message)
}

/// The refusal of the text of a step a person typed, which the domain refused with its message,
/// and why: nothing that shows once trimmed, longer than a step is, or holding a control or format
/// character a text never holds.
fn text_refused(typed: &str, message: &str) -> ErrorDto {
    let reason = match optional_text_of(Some(typed), usize::MAX) {
        Ok(Some(text)) if length_of(&text) > MAXIMUM_STEP_TEXT_LENGTH => TypedRefusal::TooLong,
        Ok(_) => TypedRefusal::Empty,
        Err(_) => TypedRefusal::NotOneLine,
    };
    ErrorDto::refused_as_typed("text", reason, message)
}

/// A time of a step as its page shows it.
fn time_on_its_page(time: Duration) -> TimeOfAStep {
    TimeOfAStep {
        value: time.minutes().to_string(),
        shown: shown_duration(&time),
    }
}

/// A step as the page of its recipe shows it: its number its position, its times written, its
/// appliance by the name it has now among `appliances`, or its name without an appliance.
pub(super) fn step_on_its_page(step: &recipes::Step, appliances: &[Appliance]) -> StepOnItsPage {
    let position = u64::try_from(step.position()).expect("a position is from 1");
    StepOnItsPage {
        id: step.id().to_string(),
        number: shown_number(position),
        text: step.text().to_string(),
        working_time: step.working_time().map(time_on_its_page),
        appliance: step.appliance().map(|used| ApplianceOfAStep {
            name: used.appliance.name_among(appliances).value().to_string(),
            time: time_on_its_page(used.time),
        }),
        resting_time: step.resting_time().map(time_on_its_page),
    }
}

/// The steps of a recipe in their order as its page shows them.
pub(super) fn steps_on_its_page(
    steps: &[recipes::Step],
    appliances: &[Appliance],
) -> Vec<StepOnItsPage> {
    steps
        .iter()
        .map(|step| step_on_its_page(step, appliances))
        .collect()
}

/// The totals of the times of the steps as the heading of the steps says them: the working time,
/// the time of each appliance under its name as first written, then the resting time, each that
/// is not nothing, apart by commas (`40 min de travail, 25 min de Four, 2 h de repos`); none when
/// no step has a time.
pub(super) fn step_totals_shown(
    steps: &[recipes::Step],
    appliances: &[Appliance],
) -> Option<String> {
    let parts: Vec<String> = step_totals_said(steps, appliances)
        .into_iter()
        .map(|fact| format!("{} {}", fact.value, fact.said))
        .collect();
    (!parts.is_empty()).then(|| parts.join(", "))
}

/// Each total of the times of the steps that is not nothing, in the order the heading of the steps
/// says them, as its kind, its time written and what it is a time of (`40 min` and `de travail`).
pub(super) fn step_totals_said(
    steps: &[recipes::Step],
    appliances: &[Appliance],
) -> Vec<FactOfASheet> {
    let totals = step_totals_of(steps, appliances);
    let said = |kind: FactKind, time: Duration, of: &str| {
        (time.minutes() > 0).then(|| FactOfASheet {
            kind,
            value: shown_duration(&time),
            said: of_in_french(of),
        })
    };
    std::iter::once(said(FactKind::Working, totals.working_time, "travail"))
        .chain(
            totals
                .appliance_times
                .iter()
                .map(|total| said(FactKind::Appliance, total.time, total.appliance.value())),
        )
        .chain(std::iter::once(said(
            FactKind::Resting,
            totals.resting_time,
            "repos",
        )))
        .flatten()
        .collect()
}

/// `de` before a noun, as French writes it: `d'` before a vowel (`d'étuve`), `de` otherwise, a
/// `y` included (`de yaourtière`).
pub(super) fn of_in_french(noun: &str) -> String {
    let starts_with_a_vowel = noun
        .chars()
        .next()
        .is_some_and(|first| "aàâäeéèêëiîïoôöuùûüæœAÀÂÄEÉÈÊËIÎÏOÔÖUÙÛÜÆŒ".contains(first));
    if starts_with_a_vowel {
        format!("d'{noun}")
    } else {
        format!("de {noun}")
    }
}

fn invalid(field: StepField, message: &str) -> ErrorDto {
    ErrorDto::invalid_input(name_of(field), message)
}

/// The name of a field of a step in the arguments of a command.
pub(super) fn name_of(field: StepField) -> &'static str {
    match field {
        StepField::Text => "text",
        StepField::WorkingTime => "workingTime",
        StepField::Appliance => "appliance",
        StepField::ApplianceTime => "applianceTime",
        StepField::RestingTime => "restingTime",
        StepField::Position => "position",
    }
}

/// The Tauri commands of the steps, each its operation on the Recipes of the application, the
/// actor of each write the one Recipes is composed with.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{
        ErrorDto, StepMove, StepOnItsPage, StepsOnItsPage, TypedStepAddition, TypedStepChange,
    };
    use crate::recipes::Recipes as RecipesOfTheStation;

    /// Adds a step to a recipe, after those it has, its text as typed, and answers it as the page
    /// of its recipe shows it.
    #[tauri::command]
    #[specta::specta]
    pub async fn add_step(
        recipes: State<'_, RecipesOfTheStation>,
        recipe_id: Uuid,
        addition: TypedStepAddition,
    ) -> Result<StepOnItsPage, ErrorDto> {
        super::add_step_on_its_page_inner(&recipes.ports(), recipe_id, addition).await
    }

    /// Changes the fields given of a step of a recipe, each as typed, and answers it as the page
    /// of its recipe shows it.
    #[tauri::command]
    #[specta::specta]
    pub async fn change_step(
        recipes: State<'_, RecipesOfTheStation>,
        recipe_id: Uuid,
        id: Uuid,
        change: TypedStepChange,
    ) -> Result<StepOnItsPage, ErrorDto> {
        super::change_step_on_its_page_inner(&recipes.ports(), recipe_id, id, change).await
    }

    /// Moves a step of a recipe to a position, and answers every step in the new order as the
    /// page of its recipe shows them.
    #[tauri::command]
    #[specta::specta]
    pub async fn move_step(
        recipes: State<'_, RecipesOfTheStation>,
        recipe_id: Uuid,
        id: Uuid,
        movement: StepMove,
    ) -> Result<StepsOnItsPage, ErrorDto> {
        super::move_step_on_its_page_inner(&recipes.ports(), recipe_id, id, movement).await
    }

    /// Removes a step of a recipe, and answers the steps it keeps, numbered in their order, as the
    /// page of the recipe shows them.
    #[tauri::command]
    #[specta::specta]
    pub async fn remove_step(
        recipes: State<'_, RecipesOfTheStation>,
        recipe_id: Uuid,
        id: Uuid,
    ) -> Result<StepsOnItsPage, ErrorDto> {
        super::remove_step_on_its_page_inner(&recipes.ports(), recipe_id, id).await
    }
}
