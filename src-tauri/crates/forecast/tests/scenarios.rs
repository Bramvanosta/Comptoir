//! The scenarios of the forecast through their use cases (CPT-27.8 AC1, AC4 and AC5): listed with
//! their changes beside the base, a change removed and its removal undone, a change whose sale is
//! deleted since, the refusals, and a scenario deleted and its deletion undone, on the store in
//! memory holding the forecast of the example data, its sales, its charges, its investments, its
//! financing and its scenarios. Every figure is an example of a fictional tea room.

mod support;

use std::sync::Arc;

use comptoir_example_data::rounded;
use comptoir_forecast::testing::InMemoryForecast;
use comptoir_forecast::{
    AddScenarioChangeRequest, ChangeOfAScenario, CreateScenarioRequest, Forecast, ForecastReading,
    RemoveScenarioChangeRequest, ResultPorts, Sale, SaleReading, SaleRequest, SaleValue,
    SaleWritePorts, Scenario, ScenarioBesideTheBase, ScenarioChange, ScenarioId, ScenarioOutcome,
    ScenarioRequest, ScenarioValue, ScenarioWritePorts, UndoForecastWriteOutcome,
    UndoForecastWritePorts, UndoForecastWriteRequest, add_scenario_change, create_scenario,
    delete_sale, delete_scenario, list_scenarios, read_scenario, read_scenario_comparison,
    remove_scenario_change, undo_forecast_write,
};
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit, at_once};
use comptoir_journal::{Actor, ChangeRecorder, WriteId};
use comptoir_kernel::{Amount, Ratio, Refusal};
use support::{
    ambitieux, carte_bancaire, change_of_the_set, gouters, prudent, the_charges_of_the_set,
    the_financing_of_the_set, the_forecast_of_the_set, the_investments_of_the_set,
    the_products_of_the_set, the_sales_of_the_set, the_scenarios_of_the_set, the_staff_of_the_set,
    the_venue_of_the_set,
};
use uuid::Uuid;

/// The time of the entries of these cases.
const NOW: &str = "2026-12-22T09:00:00Z";

type TheForecast = InMemoryWriteUnit<InMemoryForecast>;

/// The store and the unit whose journal it reads.
struct Given {
    unit: TheForecast,
}

impl Given {
    /// The forecast of the set with its sales, its charges, its staff, its investments, its
    /// financing and its scenarios.
    fn the_set() -> Self {
        let store = InMemoryForecast::holding(the_forecast_of_the_set())
            .with_sales(the_sales_of_the_set())
            .with_charges(the_charges_of_the_set())
            .with_staff(the_staff_of_the_set())
            .with_investments(the_investments_of_the_set())
            .with_financing(the_financing_of_the_set())
            .with_scenarios(the_scenarios_of_the_set());
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(IdsInOrder::default()),
            example_station(),
        );
        Self {
            unit: store.unit(recorder),
        }
    }

    fn ports(&self) -> ScenarioWritePorts<'_, TheForecast> {
        ScenarioWritePorts { writes: &self.unit }
    }

    fn scenarios(&self) -> Vec<Scenario> {
        at_once(list_scenarios(&self.unit)).unwrap_or_else(|e| panic!("the scenarios: {e}"))
    }

    fn names(&self) -> Vec<String> {
        (self.scenarios().iter())
            .map(|scenario| scenario.name().value().to_string())
            .collect()
    }

    fn read(&self, id: ScenarioId) -> ScenarioBesideTheBase {
        at_once(read_scenario(&self.unit, id))
            .unwrap_or_else(|e| panic!("the scenario: {e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }

    fn create(&self, name: &str) -> Result<Scenario, Refusal<ScenarioOutcome>> {
        let request = CreateScenarioRequest {
            id: Uuid::from_u128(0xdb99).into(),
            name: name.to_string(),
            actor: Actor::Person,
        };
        at_once(create_scenario(self.ports(), request))
            .unwrap_or_else(|e| panic!("the creation: {e}"))
    }

    fn add(
        &self,
        scenario: ScenarioId,
        change: ScenarioChange,
    ) -> Result<Scenario, Refusal<ScenarioOutcome>> {
        let request = AddScenarioChangeRequest {
            scenario,
            change: ChangeOfAScenario {
                id: Uuid::from_u128(0xdc99).into(),
                change,
            },
            actor: Actor::Person,
        };
        at_once(add_scenario_change(self.ports(), request))
            .unwrap_or_else(|e| panic!("the addition: {e}"))
    }

    fn undo(&self, write: WriteId) -> Result<(), Refusal<UndoForecastWriteOutcome>> {
        let ports = UndoForecastWritePorts { writes: &self.unit };
        let request = UndoForecastWriteRequest {
            write,
            actor: Actor::Person,
        };
        at_once(undo_forecast_write(ports, request)).unwrap_or_else(|e| panic!("the undo: {e}"))
    }

    fn latest_write(&self) -> WriteId {
        let recorded = self.unit.recorded();
        let latest = recorded.last().expect("an entry");
        latest.entry.write().expect("the write of the latest entry")
    }

    /// The turnover of the first year of the scenario, as its comparison with the base gives it.
    fn turnover_of(&self, id: ScenarioId) -> Amount {
        let ports = ResultPorts {
            forecast: &self.unit,
            products: &the_products_of_the_set(),
            venue: &the_venue_of_the_set(),
        };
        let comparison = at_once(read_scenario_comparison(ports, id))
            .unwrap_or_else(|e| panic!("the comparison: {e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message));
        comparison.turnover.scenario
    }

    /// The base as the store holds it: the forecast and its sales.
    fn base(&self) -> (Option<Forecast>, Vec<Sale>) {
        let forecast = at_once(self.unit.find_forecast()).unwrap_or_else(|e| panic!("{e}"));
        let sales = at_once(self.unit.list_sales()).unwrap_or_else(|e| panic!("{e}"));
        (forecast, sales)
    }
}

/// An amount in cents, rounded half away from zero, as the criteria write it.
fn in_cents(amount: &Amount) -> Ratio {
    rounded(amount.euros(), 2).times(&Ratio::from(100))
}

fn euros(value: i64) -> Amount {
    Amount::of_euros(Ratio::from(value))
}

/// What each change of a scenario sets, beside what the base holds there.
fn set_beside_the_base(
    read: &ScenarioBesideTheBase,
) -> Vec<(ScenarioValue, Option<ScenarioValue>)> {
    (read.changes.iter())
        .map(|one| (one.change.change.value(), one.in_the_base.clone()))
        .collect()
}

/// AC1: "Prudent" comes first with its two changes in the order they were made, every sale from
/// 100 % to 80 % then the goûters from 4 000 € to 3 000 €, then "Ambitieux".
#[test]
fn the_scenarios_of_the_set_are_listed_prudent_first_with_its_two_changes() {
    let given = Given::the_set();

    let read = given.read(prudent());

    assert_eq!(given.names(), ["Prudent", "Ambitieux"]);
    assert_eq!(
        (read.changes.iter())
            .map(|one| one.change.id)
            .collect::<Vec<_>>(),
        [change_of_the_set(1), change_of_the_set(2)]
    );
    assert_eq!(
        set_beside_the_base(&read),
        [
            (
                ScenarioValue::Percentage(Ratio::from(80)),
                Some(ScenarioValue::Percentage(Ratio::from(100)))
            ),
            (
                ScenarioValue::Amount(euros(3_000)),
                Some(ScenarioValue::Amount(euros(4_000)))
            ),
        ]
    );
    assert!(matches!(
        &read.changes[1].change.change,
        ScenarioChange::OfASale { sale, value: SaleValue::Amount(_) } if *sale == gouters()
    ));
}

/// AC4: the change of the goûters removed from "Prudent" leaves its change of every sale, and its
/// turnover compared again is 43 691,12 €; the write undone brings it back at its place, under its
/// identifier, and the turnover back to 42 891,12 €.
#[test]
fn a_change_removed_comes_back_when_its_removal_is_undone() {
    let given = Given::the_set();
    let before = given.read(prudent()).scenario;

    let request = RemoveScenarioChangeRequest {
        scenario: prudent(),
        change: change_of_the_set(2),
        actor: Actor::Person,
    };
    let removed = at_once(remove_scenario_change(given.ports(), request))
        .unwrap_or_else(|e| panic!("the removal: {e}"))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let after_the_removal = given.read(prudent()).scenario;
    let turnover_without = given.turnover_of(prudent());
    let undone = given.undo(given.latest_write());

    assert_eq!(removed.changes(), &before.changes()[..1]);
    assert_eq!(after_the_removal, removed);
    assert_eq!(undone, Ok(()));
    assert_eq!(given.read(prudent()).scenario, before);
    assert_eq!(in_cents(&turnover_without), Ratio::from(4_369_112));
    assert_eq!(
        in_cents(&given.turnover_of(prudent())),
        Ratio::from(4_289_112)
    );
}

/// AC4: the goûters deleted since, "Prudent" keeps its two changes, the goûters' with nothing left
/// to change, and the change of every sale still beside its 100 %.
#[test]
fn a_change_of_a_sale_deleted_since_has_nothing_left_to_change() {
    let given = Given::the_set();
    let ports = SaleWritePorts {
        writes: &given.unit,
    };
    let request = SaleRequest {
        id: gouters(),
        actor: Actor::Person,
    };

    at_once(delete_sale(ports, request))
        .unwrap_or_else(|e| panic!("the deletion: {e}"))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let read = given.read(prudent());

    assert_eq!(read.scenario.changes().len(), 2);
    assert_eq!(
        set_beside_the_base(&read),
        [
            (
                ScenarioValue::Percentage(Ratio::from(80)),
                Some(ScenarioValue::Percentage(Ratio::from(100)))
            ),
            (ScenarioValue::Amount(euros(3_000)), None),
        ]
    );
}

/// AC5: a scenario named as another, whatever the case of its letters, is refused `name_taken`; a
/// percentage below 0 `invalid_change`; a change of what the forecast does not hold, the amount
/// kept of a share of sales, `nothing_to_change`; a second change of every sale `already_changed`.
/// Nothing is written on a refusal.
#[test]
fn a_name_taken_and_a_change_that_is_not_one_are_refused() {
    let given = Given::the_set();
    let entries = given.unit.recorded().len();

    let twin = given.create("PRUDENT");
    let below_zero = given.add(
        prudent(),
        ScenarioChange::EverySale {
            percentage: Ratio::from(-10),
        },
    );
    let a_share = given.add(
        ambitieux(),
        ScenarioChange::ChargeKept {
            charge: carte_bancaire(),
            kept: euros(100),
        },
    );
    let twice = given.add(
        ambitieux(),
        ScenarioChange::EverySale {
            percentage: Ratio::from(90),
        },
    );

    let outcome = |done: Result<Scenario, Refusal<ScenarioOutcome>>| done.map_err(|r| r.outcome);
    assert_eq!(outcome(twin), Err(ScenarioOutcome::NameTaken));
    assert_eq!(outcome(below_zero), Err(ScenarioOutcome::InvalidChange));
    assert_eq!(outcome(a_share), Err(ScenarioOutcome::NothingToChange));
    assert_eq!(outcome(twice), Err(ScenarioOutcome::AlreadyChanged));
    assert_eq!(given.unit.recorded().len(), entries);
    assert_eq!(given.scenarios(), the_scenarios_of_the_set());
}

/// AC5: "Prudent" deleted with its changes comes back whole when the write is undone, after
/// "Ambitieux"; the base is never changed by a scenario, created, changed, deleted or undone.
#[test]
fn a_scenario_deleted_comes_back_whole_and_the_base_is_never_changed() {
    let given = Given::the_set();
    let base = given.base();
    let prudent_before = given.read(prudent()).scenario;
    let created = given.create("Sans marché");
    let sans_marche = created
        .as_ref()
        .map(Scenario::id)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let added = given.add(
        sans_marche,
        ScenarioChange::NetPayAimedFor { pay: euros(2_000) },
    );

    let request = ScenarioRequest {
        id: prudent(),
        actor: Actor::Person,
    };
    let deleted = at_once(delete_scenario(given.ports(), request))
        .unwrap_or_else(|e| panic!("the deletion: {e}"));
    let names_after_the_deletion = given.names();
    let undone = given.undo(given.latest_write());

    assert!(added.is_ok());
    assert_eq!(deleted, Ok(prudent_before.clone()));
    assert_eq!(names_after_the_deletion, ["Ambitieux", "Sans marché"]);
    assert_eq!(undone, Ok(()));
    assert_eq!(given.names(), ["Ambitieux", "Sans marché", "Prudent"]);
    assert_eq!(given.read(prudent()).scenario, prudent_before);
    assert_eq!(given.base(), base);
}
