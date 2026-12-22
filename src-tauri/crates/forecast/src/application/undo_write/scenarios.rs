//! The undo of the entries of a scenario of the forecast: one the write created is removed, one it
//! changed takes back its name and its changes as they were, a change removed coming back at its
//! place under its identifier, and one it deleted comes back after the others with its changes
//! under their identifiers, refused `name_taken` when another has its name since and `gone` when
//! the forecast is. Whether what its changes name is still held by the forecast is not read: a
//! change with nothing left to change does nothing.

use comptoir_journal::{ChangeAction, ChangeEntry, Entries, Outcome, UndoOutcome, ValuesBefore};
use comptoir_kernel::Refusal;

use super::charges::{before_of, gone, name_taken, not_changed, place_taken};
use super::{UndoForecastWriteOutcome, Undone, undone_with, unreadable};
use crate::application::ports::{ForecastRepository, NamedAddition, ScenarioRepository};
use crate::application::scenario_journal::{FlatScenario, JOURNALED_SCENARIO, scenario_field_name};
use crate::domain::scenario::{Scenario, ScenarioField};

const A_SCENARIO: &str = "scenario";
const THE_SCENARIO: &str = "the scenario";

/// Undoes an entry of a scenario.
pub(super) async fn undo_the_entry<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    entry: &ChangeEntry,
) -> Result<Outcome<Undone>, E>
where
    S: ForecastRepository<Error = E> + ScenarioRepository<Error = E>,
{
    match entry.action() {
        ChangeAction::Created => remove_the_scenario(stores, entries, entry).await,
        ChangeAction::Changed => change_the_scenario_back(stores, entries, entry).await,
        ChangeAction::Deleted => bring_the_scenario_back(stores, entries, entry).await,
    }
}

async fn the_scenario<S: ScenarioRepository>(
    stores: &mut S,
    entry: &ChangeEntry,
) -> Result<Option<Scenario>, S::Error> {
    let scenarios = stores.find_scenarios_for_change().await?;
    Ok(scenarios
        .into_iter()
        .find(|scenario| scenario.id().to_string() == entry.object_id()))
}

/// The fields of a scenario, as they are, with the values an entry holds before it set on them.
fn with_the_values_before(
    mut flat: FlatScenario,
    entry: &ChangeEntry,
) -> Result<FlatScenario, Refusal<UndoOutcome>> {
    for told in entry.fields() {
        let Some(field) =
            (ScenarioField::ALL.into_iter()).find(|&f| scenario_field_name(f) == told.name())
        else {
            return Err(unreadable(entry, told.name()));
        };
        flat.set(field, before_of(told))
            .ok_or_else(|| unreadable(entry, told.name()))?;
    }
    Ok(flat)
}

/// The scenario the fields hold under the identifier of the entry, by the rules of a scenario.
fn scenario_of(
    flat: FlatScenario,
    entry: &ChangeEntry,
) -> Result<Result<Scenario, Outcome<Undone>>, Refusal<UndoOutcome>> {
    let id = ValuesBefore::of_the_entry(entry).id()?;
    let Some(description) = flat.description(id.into()) else {
        return Err(unreadable(entry, scenario_field_name(ScenarioField::Name)));
    };
    Ok(Scenario::define(description).map_err(|refusal| {
        not_changed(
            UndoForecastWriteOutcome::ScenarioNotChanged(refusal.outcome),
            refusal.message,
        )
    }))
}

/// Deletes the scenario the write created, with its entry.
async fn remove_the_scenario<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    entry: &ChangeEntry,
) -> Result<Outcome<Undone>, E>
where
    S: ScenarioRepository<Error = E>,
{
    let Some(scenario) = the_scenario(stores, entry).await? else {
        return Ok(gone(THE_SCENARIO));
    };
    if !stores.remove_scenario(scenario.id()).await? {
        return Ok(gone(THE_SCENARIO));
    }
    let id = scenario.id().to_string();
    entries.record_lead(JOURNALED_SCENARIO.deleted(id, &ScenarioField::ALL, &scenario));
    Ok(Outcome::Commit(Ok(())))
}

/// Gives the fields of the scenario the write changed the value each had before, with its entry.
async fn change_the_scenario_back<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    entry: &ChangeEntry,
) -> Result<Outcome<Undone>, E>
where
    S: ScenarioRepository<Error = E>,
{
    let Some(now) = the_scenario(stores, entry).await? else {
        return Ok(gone(THE_SCENARIO));
    };
    let flat = read_or_refuse!(with_the_values_before(FlatScenario::of(&now), entry));
    let before = match read_or_refuse!(scenario_of(flat, entry)) {
        Ok(scenario) => scenario,
        Err(refused) => return Ok(refused),
    };
    let scenarios = stores.find_scenarios_for_change().await?;
    if (scenarios.iter()).any(|other| other.id() != before.id() && other.name() == before.name()) {
        return Ok(name_taken(A_SCENARIO));
    }
    let fields = now.fields_that_differ(&before);
    if fields.is_empty() {
        return Ok(Outcome::Commit(Ok(())));
    }
    if !stores.replace_scenario(&before).await? {
        return Ok(gone(THE_SCENARIO));
    }
    let id = before.id().to_string();
    entries.record_lead(JOURNALED_SCENARIO.changed(id, &fields, &now, &before));
    Ok(Outcome::Commit(Ok(())))
}

/// Brings back the scenario the write deleted, under its identifier and with its changes under
/// theirs, with its entry.
async fn bring_the_scenario_back<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    entry: &ChangeEntry,
) -> Result<Outcome<Undone>, E>
where
    S: ForecastRepository<Error = E> + ScenarioRepository<Error = E>,
{
    let flat = read_or_refuse!(with_the_values_before(FlatScenario::default(), entry));
    let scenario = match read_or_refuse!(scenario_of(flat, entry)) {
        Ok(scenario) => scenario,
        Err(refused) => return Ok(refused),
    };
    let forecast = stores.find_forecast_for_change().await?;
    if forecast.is_none_or(|forecast| forecast.id() != scenario.forecast_id()) {
        return Ok(gone("the forecast"));
    }
    let scenarios = stores.find_scenarios_for_change().await?;
    if scenarios.iter().any(|other| other.id() == scenario.id()) {
        return Ok(place_taken());
    }
    if scenarios
        .iter()
        .any(|other| other.name() == scenario.name())
        || stores.add_scenario(&scenario).await? == NamedAddition::NameTaken
    {
        return Ok(name_taken(A_SCENARIO));
    }
    let id = scenario.id().to_string();
    entries.record_lead(JOURNALED_SCENARIO.created(id, &ScenarioField::ALL, &scenario));
    Ok(Outcome::Commit(Ok(())))
}
