//! The use cases of the scenarios of the forecast: a scenario created, renamed and deleted, a
//! change added to it and removed, and the scenarios listed, each change beside what the base
//! scenario holds. Each write is journaled as `forecast-scenario` (`scenario_journal.rs`), the
//! scenario the lead of its write. A scenario never changes the base: its figures are computed
//! beside it (`scenario_figures.rs`).

use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::Refusal;

use super::charges::list_charges;
use super::financing::list_financing;
use super::forecast::NO_FORECAST_MESSAGE;
use super::investments::list_investments;
use super::ports::{
    ChargeReading, ChargeRepository, FinancingReading, FinancingRepository, ForecastReading,
    ForecastRepository, InvestmentReading, InvestmentRepository, NamedAddition, SaleReading,
    SaleRepository, ScenarioReading, ScenarioRepository,
};
use super::scenario_journal::JOURNALED_SCENARIO;
use crate::domain::forecast::ForecastId;
use crate::domain::scenario::{
    BaseScenario, ChangeBesideTheBase, ChangeOfAScenario, SCENARIO_NAME_TAKEN_MESSAGE, Scenario,
    ScenarioChangeId, ScenarioDescription, ScenarioField, ScenarioId, ScenarioOutcome,
};

/// The message of a scenario none has.
pub const UNKNOWN_SCENARIO_MESSAGE: &str = "no scenario of the forecast has this identifier";

type Written<T> = Result<T, Refusal<ScenarioOutcome>>;

fn refusal(outcome: ScenarioOutcome, message: &str) -> Refusal<ScenarioOutcome> {
    Refusal {
        outcome,
        message: message.to_string(),
    }
}

fn unknown_scenario() -> Refusal<ScenarioOutcome> {
    refusal(ScenarioOutcome::UnknownScenario, UNKNOWN_SCENARIO_MESSAGE)
}

fn name_taken() -> Refusal<ScenarioOutcome> {
    refusal(ScenarioOutcome::NameTaken, SCENARIO_NAME_TAKEN_MESSAGE)
}

fn no_forecast() -> Refusal<ScenarioOutcome> {
    refusal(ScenarioOutcome::NoForecast, NO_FORECAST_MESSAGE)
}

fn name_taken_by_another(scenarios: &[Scenario], scenario: &Scenario) -> bool {
    (scenarios.iter()).any(|other| other.id() != scenario.id() && other.name() == scenario.name())
}

/// What a write of the scenarios goes through: the write unit.
pub struct ScenarioWritePorts<'a, U> {
    pub writes: &'a U,
}

/// The scenario a person creates, under the identifier the core made for it, and who creates it,
/// as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateScenarioRequest {
    pub id: ScenarioId,
    pub name: String,
    pub actor: Actor,
}

/// Creates a scenario of the forecast, after the others, without a change, and records its
/// creation in the change journal with every field, as the lead of the write, both as one unit.
/// Refused `invalid_name`, then a station without a forecast, then a name another scenario has,
/// whatever the case of its letters. Nothing is written on a refusal. Gives the scenario.
pub async fn create_scenario<U>(
    ports: ScenarioWritePorts<'_, U>,
    request: CreateScenarioRequest,
) -> Result<Written<Scenario>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ForecastRepository<Error = U::Error> + ScenarioRepository<Error = U::Error>,
{
    let CreateScenarioRequest { id, name, actor } = request;
    // The forecast is read in the unit: until then, the scenario is checked under none.
    let checked = match Scenario::define(ScenarioDescription {
        id,
        forecast_id: ForecastId::from(uuid::Uuid::nil()),
        name,
        changes: Vec::new(),
    }) {
        Ok(scenario) => scenario,
        Err(refused) => return Ok(Err(refused)),
    };
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let Some(forecast) = stores.find_forecast_for_change().await? else {
            return Ok(Outcome::Undo(Err(no_forecast())));
        };
        let scenarios = stores.find_scenarios_for_change().await?;
        let scenario = checked.clone().in_the_forecast(forecast.id());
        if name_taken_by_another(&scenarios, &scenario)
            || stores.add_scenario(&scenario).await? == NamedAddition::NameTaken
        {
            return Ok(Outcome::Undo(Err(name_taken())));
        }
        let id = scenario.id().to_string();
        entries.record_lead(JOURNALED_SCENARIO.created(id, &ScenarioField::ALL, &scenario));
        Ok(Outcome::Commit(Ok(scenario)))
    };
    ports.writes.run(&actor, work).await
}

async fn scenario_for_change<S: ScenarioRepository>(
    stores: &mut S,
    id: ScenarioId,
) -> Result<Option<Scenario>, S::Error> {
    let scenarios = stores.find_scenarios_for_change().await?;
    Ok(scenarios.into_iter().find(|scenario| scenario.id() == id))
}

/// Keeps the scenario changed in the place of the one before, and records the fields that differ,
/// each before and after; nothing when nothing differs.
async fn scenario_replaced_with_its_entry<S: ScenarioRepository>(
    stores: &mut S,
    entries: &mut Entries,
    before: Scenario,
    after: Scenario,
) -> Result<Outcome<Written<Scenario>>, S::Error> {
    let fields = before.fields_that_differ(&after);
    if fields.is_empty() {
        return Ok(Outcome::Commit(Ok(before)));
    }
    if !stores.replace_scenario(&after).await? {
        return Ok(Outcome::Undo(Err(unknown_scenario())));
    }
    let id = after.id().to_string();
    entries.record_lead(JOURNALED_SCENARIO.changed(id, &fields, &before, &after));
    Ok(Outcome::Commit(Ok(after)))
}

/// The scenario a person renames, its new name, and who renames it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenameScenarioRequest {
    pub id: ScenarioId,
    pub name: String,
    pub actor: Actor,
}

/// Renames a scenario, and records its name before and after in the change journal, both as one
/// unit. Refused `unknown_scenario`, `invalid_name`, then a name another scenario has. A name
/// that changes nothing records nothing; a refused one writes nothing.
pub async fn rename_scenario<U>(
    ports: ScenarioWritePorts<'_, U>,
    request: RenameScenarioRequest,
) -> Result<Written<Scenario>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ScenarioRepository<Error = U::Error>,
{
    let RenameScenarioRequest { id, name, actor } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let scenarios = stores.find_scenarios_for_change().await?;
        let Some(before) = scenarios.iter().find(|s| s.id() == id).cloned() else {
            return Ok(Outcome::Undo(Err(unknown_scenario())));
        };
        let after = match before.renamed(&name) {
            Ok(after) => after,
            Err(refused) => return Ok(Outcome::Undo(Err(refused))),
        };
        if name_taken_by_another(&scenarios, &after) {
            return Ok(Outcome::Undo(Err(name_taken())));
        }
        scenario_replaced_with_its_entry(stores, entries, before, after).await
    };
    ports.writes.run(&actor, work).await
}

/// The change a person adds to a scenario, under the identifier the core made for it, and who
/// adds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddScenarioChangeRequest {
    pub scenario: ScenarioId,
    pub change: ChangeOfAScenario,
    pub actor: Actor,
}

/// Adds a change to a scenario, after its others, and records the change of its `changes`, before
/// and after, both as one unit, so that the undo of the write takes it away. Refused
/// `unknown_scenario`, then by the rules of a scenario read against the base scenario as the unit
/// holds it (`Scenario::with_change`: `invalid_change`, `nothing_to_change`, `already_changed`).
/// Gives the scenario.
pub async fn add_scenario_change<U>(
    ports: ScenarioWritePorts<'_, U>,
    request: AddScenarioChangeRequest,
) -> Result<Written<Scenario>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ForecastRepository<Error = U::Error>
        + SaleRepository<Error = U::Error>
        + ChargeRepository<Error = U::Error>
        + InvestmentRepository<Error = U::Error>
        + FinancingRepository<Error = U::Error>
        + ScenarioRepository<Error = U::Error>,
{
    let AddScenarioChangeRequest {
        scenario,
        change,
        actor,
    } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let Some(before) = scenario_for_change(stores, scenario).await? else {
            return Ok(Outcome::Undo(Err(unknown_scenario())));
        };
        let Some(forecast) = stores.find_forecast_for_change().await? else {
            return Ok(Outcome::Undo(Err(no_forecast())));
        };
        let sales = stores.find_sales_for_change().await?;
        let charges = stores.find_charges_for_change().await?;
        let investments = stores.find_investments_for_change().await?;
        let financing = stores.find_financing_for_change().await?;
        let base = BaseScenario {
            forecast: &forecast,
            sales: &sales,
            charges: &charges,
            investments: &investments,
            financing: &financing,
        };
        let after = match before.with_change(change.clone(), &base) {
            Ok(after) => after,
            Err(refused) => return Ok(Outcome::Undo(Err(refused))),
        };
        scenario_replaced_with_its_entry(stores, entries, before, after).await
    };
    ports.writes.run(&actor, work).await
}

/// The change a person removes from a scenario, and who removes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoveScenarioChangeRequest {
    pub scenario: ScenarioId,
    pub change: ScenarioChangeId,
    pub actor: Actor,
}

/// Removes a change of a scenario, and records the change of its `changes` as adding one does, so
/// that the undo of the write brings it back at its place under its identifier. Refused
/// `unknown_scenario` and `unknown_change`. Gives the scenario.
pub async fn remove_scenario_change<U>(
    ports: ScenarioWritePorts<'_, U>,
    request: RemoveScenarioChangeRequest,
) -> Result<Written<Scenario>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ScenarioRepository<Error = U::Error>,
{
    let RemoveScenarioChangeRequest {
        scenario,
        change,
        actor,
    } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let Some(before) = scenario_for_change(stores, scenario).await? else {
            return Ok(Outcome::Undo(Err(unknown_scenario())));
        };
        let after = match before.without_change(change) {
            Ok(after) => after,
            Err(refused) => return Ok(Outcome::Undo(Err(refused))),
        };
        scenario_replaced_with_its_entry(stores, entries, before, after).await
    };
    ports.writes.run(&actor, work).await
}

/// The scenario a person names, and who writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScenarioRequest {
    pub id: ScenarioId,
    pub actor: Actor,
}

/// Deletes a scenario with its changes, and records its deletion in the change journal with every
/// field, both as one unit, so that the undo of the write brings it back whole, its changes under
/// their identifiers. Refused `unknown_scenario`, nothing written. Gives the scenario as it was.
pub async fn delete_scenario<U>(
    ports: ScenarioWritePorts<'_, U>,
    request: ScenarioRequest,
) -> Result<Written<Scenario>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ScenarioRepository<Error = U::Error>,
{
    let ScenarioRequest { id, actor } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let Some(scenario) = scenario_for_change(stores, id).await? else {
            return Ok(Outcome::Undo(Err(unknown_scenario())));
        };
        if !stores.remove_scenario(id).await? {
            return Ok(Outcome::Undo(Err(unknown_scenario())));
        }
        let told = JOURNALED_SCENARIO.deleted(id.to_string(), &ScenarioField::ALL, &scenario);
        entries.record_lead(told);
        Ok(Outcome::Commit(Ok(scenario)))
    };
    ports.writes.run(&actor, work).await
}

/// The scenarios of the forecast, read outside any unit, in the order they were created.
pub async fn list_scenarios<R: ScenarioReading>(scenarios: &R) -> Result<Vec<Scenario>, R::Error> {
    scenarios.list_scenarios().await
}

/// A scenario with each of its changes beside what the base scenario holds where it sets its
/// value, in the order they were made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScenarioBesideTheBase {
    pub scenario: Scenario,
    pub changes: Vec<ChangeBesideTheBase>,
}

/// A scenario of the forecast, read outside any unit, with each of its changes beside the base
/// scenario as the forecast holds it now (`Scenario::beside_the_base`): a change whose sale, line,
/// charge, investment or loan is deleted since has nothing in the base, and nothing left to
/// change. Refused `no_forecast` before the forecast is started, and `unknown_scenario`.
pub async fn read_scenario<R, E>(
    forecast: &R,
    id: ScenarioId,
) -> Result<Written<ScenarioBesideTheBase>, E>
where
    R: ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + InvestmentReading<Error = E>
        + FinancingReading<Error = E>
        + ScenarioReading<Error = E>,
{
    let Some(started) = forecast.find_forecast().await? else {
        return Ok(Err(no_forecast()));
    };
    let scenarios = forecast.list_scenarios().await?;
    let Some(scenario) = scenarios.into_iter().find(|scenario| scenario.id() == id) else {
        return Ok(Err(unknown_scenario()));
    };
    let sales = forecast.list_sales().await?;
    let charges = list_charges(forecast).await?;
    let investments = list_investments(forecast).await?;
    let financing = list_financing(forecast).await?;
    let base = BaseScenario {
        forecast: &started,
        sales: &sales,
        charges: &charges,
        investments: &investments,
        financing: &financing,
    };
    let changes = scenario.beside_the_base(&base);
    Ok(Ok(ScenarioBesideTheBase { scenario, changes }))
}
