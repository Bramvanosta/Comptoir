//! The investments and the financing of the forecast through their use cases (CPT-27.5 AC1, AC4
//! and AC5): the investments listed by category and depreciated, the loans and the aid, refused,
//! deleted and undone, and the start, on the store in memory holding the forecast of
//! the example data, its charges, its investments and its financing. Every figure is an example of
//! a fictional tea room.

mod support;

use std::sync::Arc;

use comptoir_forecast::testing::InMemoryForecast;
use comptoir_forecast::{
    AddFinancingRequest, ChangeForecastPorts, ChangeForecastRequest, Financing, FinancingField,
    FinancingKind, FinancingOutcome, FinancingRequest, ForecastChange, Month, TheStart,
    add_financing, change_forecast, delete_financing, list_financing, read_the_start,
};
use comptoir_forecast::{
    AddInvestmentRequest, AssumptionSource, ChangeInvestmentRequest, Estimate, Investment,
    InvestmentChange, InvestmentOutcome, InvestmentRequest, InvestmentWritePorts,
    UndoForecastWriteOutcome, UndoForecastWritePorts, UndoForecastWriteRequest, add_investment,
    change_investment, delete_investment, list_investments, read_depreciation_of_the_years,
    undo_forecast_write,
};
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit, at_once};
use comptoir_journal::{Actor, ChangeRecorder, WriteId};
use comptoir_kernel::{Amount, Ratio, Refusal};
use support::{
    aide_a_la_creation, emprunt_bancaire, investment_of_the_set, pret_d_honneur,
    the_charges_of_the_set, the_financing_of_the_set, the_forecast_of_the_set,
    the_investments_of_the_set,
};
use uuid::Uuid;

/// The time of the entries of these cases.
const NOW: &str = "2026-12-21T09:00:00Z";

type TheForecast = InMemoryWriteUnit<InMemoryForecast>;

/// The store and the unit whose journal it reads.
struct Given {
    unit: TheForecast,
}

impl Given {
    /// The forecast of the set with its charges, its investments and its financing.
    fn the_set() -> Self {
        let store = InMemoryForecast::holding(the_forecast_of_the_set())
            .with_charges(the_charges_of_the_set())
            .with_investments(the_investments_of_the_set())
            .with_financing(the_financing_of_the_set());
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(IdsInOrder::default()),
            example_station(),
        );
        Self {
            unit: store.unit(recorder),
        }
    }

    fn ports(&self) -> InvestmentWritePorts<'_, TheForecast> {
        InvestmentWritePorts { writes: &self.unit }
    }

    fn investments(&self) -> Vec<Investment> {
        at_once(list_investments(&self.unit)).unwrap_or_else(|e| panic!("the investments: {e}"))
    }

    fn investment(&self, name: &str) -> Investment {
        (self.investments().into_iter())
            .find(|investment| investment.name().value() == name)
            .unwrap_or_else(|| panic!("the forecast has the investment {name}"))
    }

    fn add_investment(
        &self,
        request: AddInvestmentRequest,
    ) -> Result<Investment, Refusal<InvestmentOutcome>> {
        at_once(add_investment(self.ports(), request))
            .unwrap_or_else(|e| panic!("the addition: {e}"))
    }

    fn financing(&self) -> Vec<Financing> {
        at_once(list_financing(&self.unit)).unwrap_or_else(|e| panic!("the financing: {e}"))
    }

    fn the_start(&self) -> TheStart {
        at_once(read_the_start(&self.unit))
            .unwrap_or_else(|e| panic!("the start: {e}"))
            .unwrap_or_else(|| panic!("the forecast is started"))
    }

    fn add_financing(
        &self,
        request: AddFinancingRequest,
    ) -> Result<Financing, Refusal<FinancingOutcome>> {
        at_once(add_financing(self.ports(), request))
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

    fn entries(&self) -> usize {
        self.unit.recorded().len()
    }
}

fn euros(value: i64) -> Amount {
    Amount::of_euros(Ratio::from(value))
}

/// An amount in cents, rounded as it is shown.
fn cents(amount: &Amount) -> String {
    amount.rounded_to_cents().to_string()
}

fn total(amounts: impl Iterator<Item = Amount>) -> Amount {
    amounts.fold(Amount::zero(), |sum, amount| sum.plus(&amount))
}

fn an_investment_to_add(name: &str, category: &str, years: Option<u32>) -> AddInvestmentRequest {
    AddInvestmentRequest {
        id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0e81).into(),
        name: name.to_string(),
        category: category.to_string(),
        estimate: Estimate::exactly(euros(300)),
        source: AssumptionSource::Estimated,
        note: None,
        depreciation_years: years,
        vat_rate: None,
        actor: Actor::Person,
    }
}

#[test]
fn lists_the_nine_investments_of_the_set_by_category() {
    let given = Given::the_set();

    let investments = given.investments();

    assert_eq!(investments.len(), 9);
    let kept = total(investments.iter().map(|i| i.kept().clone()));
    let low = total(investments.iter().map(|i| i.estimate().low.clone()));
    let high = total(investments.iter().map(|i| i.estimate().high.clone()));
    assert_eq!(
        (kept, low, high),
        (euros(12_500), euros(7_250), euros(20_800))
    );
    let categories: Vec<&str> = investments.iter().map(|i| i.category().value()).collect();
    assert_eq!(
        categories,
        [
            "Aménagement",
            "Aménagement",
            "Matériel",
            "Matériel",
            "Matériel",
            "Matériel",
            "Vaisselle",
            "Informatique",
            "Informatique",
        ]
    );
    let coffee = given.investment("Machine à café, d'occasion");
    assert_eq!(coffee.id(), investment_of_the_set(3));
    assert_eq!(
        (coffee.kept(), coffee.depreciation_years()),
        (&euros(2_400), Some(5))
    );
    assert_eq!(coffee.depreciation_of_a_year(), euros(480));
    assert_eq!(coffee.source(), AssumptionSource::Quote);
    assert_eq!(
        coffee.note().map(|note| note.value()),
        Some("Moulin intégré, devis exemple du 12 nov.")
    );
}

#[test]
fn an_investment_added_joins_its_category_as_it_is_written() {
    let given = Given::the_set();

    let added = given.add_investment(an_investment_to_add("Bouilloire exemple", "matériel", None));

    assert_eq!(
        added.map(|i| i.category().value().to_string()),
        Ok("Matériel".to_string())
    );
    let names: Vec<String> = (given.investments().iter())
        .map(|i| i.name().value().to_string())
        .collect();
    assert_eq!(names[6], "Bouilloire exemple");
}

#[test]
fn depreciates_2_553_33_euros_each_year_212_78_euros_a_month() {
    let given = Given::the_set();

    let depreciation = at_once(read_depreciation_of_the_years(&given.unit))
        .unwrap_or_else(|e| panic!("the depreciation: {e}"))
        .unwrap_or_else(|| panic!("the forecast is started"));

    let of_the_month = |place: usize| {
        total(
            depreciation
                .iter()
                .map(|investment| investment.months[place].1.clone()),
        )
    };
    let of_the_year = |year: usize| total(depreciation.iter().map(|i| i.year(year)));
    assert_eq!(
        [of_the_year(0), of_the_year(1), of_the_year(2)].map(|year| cents(&year)),
        ["255333", "255333", "255333"]
    );
    assert_eq!(of_the_year(0), Amount::of_euros(Ratio::of(7_660, 3)));
    assert_eq!(
        [0, 11, 35].map(|place| cents(&of_the_month(place))),
        ["21278", "21278", "21278"]
    );
    let coffee = depreciation
        .iter()
        .find(|investment| investment.investment == investment_of_the_set(3))
        .unwrap_or_else(|| panic!("the coffee machine is depreciated"));
    assert_eq!(coffee.months[0].1, euros(40));
    assert_eq!(coffee.months.len(), 36);
}

#[test]
fn an_investment_without_a_period_depreciates_nothing() {
    let given = Given::the_set();
    let added = given
        .add_investment(an_investment_to_add("Bouilloire exemple", "Matériel", None))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let one_year = given
        .add_investment(AddInvestmentRequest {
            id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0e82).into(),
            ..an_investment_to_add("Balance exemple", "Matériel", Some(1))
        })
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    let depreciation = at_once(read_depreciation_of_the_years(&given.unit))
        .unwrap_or_else(|e| panic!("the depreciation: {e}"))
        .unwrap_or_else(|| panic!("the forecast is started"));

    let of = |id| {
        (depreciation.iter())
            .find(|investment| investment.investment == id)
            .unwrap_or_else(|| panic!("each investment is given"))
    };
    assert_eq!(added.depreciation_of_a_year(), Amount::zero());
    assert!(of(added.id()).months.iter().all(|(_, a)| a.is_zero()));
    assert_eq!(
        [0, 1, 2].map(|year| of(one_year.id()).year(year)),
        [euros(300), Amount::zero(), Amount::zero()]
    );
}

#[test]
fn refuses_a_depreciation_period_of_no_year_and_a_low_estimate_above_the_high_one() {
    let given = Given::the_set();
    let before = given.entries();

    let no_year = given.add_investment(an_investment_to_add("Four exemple", "Matériel", Some(0)));
    let range = given.add_investment(AddInvestmentRequest {
        estimate: Estimate {
            low: euros(500),
            kept: euros(400),
            high: euros(450),
        },
        ..an_investment_to_add("Four exemple", "Matériel", Some(5))
    });
    let twin = given.add_investment(an_investment_to_add("LAVE-VAISSELLE", "Matériel", Some(5)));

    let outcome = |refused: Result<Investment, Refusal<InvestmentOutcome>>| {
        refused.map(|_| ()).map_err(|refusal| refusal.outcome)
    };
    assert_eq!(
        outcome(no_year),
        Err(InvestmentOutcome::InvalidDepreciation)
    );
    assert_eq!(outcome(range), Err(InvestmentOutcome::InvalidRange));
    assert_eq!(outcome(twin), Err(InvestmentOutcome::NameTaken));
    assert_eq!(given.entries(), before);
}

#[test]
fn brings_back_an_investment_deleted_and_the_change_of_its_period() {
    let given = Given::the_set();
    let coffee = given.investment("Machine à café, d'occasion");
    let change = ChangeInvestmentRequest {
        id: coffee.id(),
        change: InvestmentChange {
            depreciation_years: Some(None),
            ..InvestmentChange::default()
        },
        actor: Actor::Person,
    };
    at_once(change_investment(given.ports(), change))
        .unwrap_or_else(|e| panic!("the change: {e}"))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let changed = given.latest_write();
    let request = InvestmentRequest {
        id: coffee.id(),
        actor: Actor::Person,
    };
    at_once(delete_investment(given.ports(), request))
        .unwrap_or_else(|e| panic!("the deletion: {e}"))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(given.investments().len(), 8);

    assert_eq!(given.undo(given.latest_write()), Ok(()));
    assert_eq!(given.undo(changed), Ok(()));

    assert_eq!(given.investment("Machine à café, d'occasion"), coffee);
}

fn month(year: i32, month: u32) -> Month {
    Month::of(year, month).unwrap_or_else(|| panic!("{year}-{month} is a month"))
}

fn a_loan_to_add(months: u32, deferral: u32, yearly_rate: Ratio) -> AddFinancingRequest {
    AddFinancingRequest {
        id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0e91).into(),
        name: "Prêt exemple".to_string(),
        kind: FinancingKind::Loan {
            amount: euros(3_000),
            yearly_rate,
            months,
            deferral,
        },
        source: AssumptionSource::Quote,
        note: None,
        actor: Actor::Person,
    }
}

fn an_aid_to_add(of: Month) -> AddFinancingRequest {
    AddFinancingRequest {
        name: "Aide exemple".to_string(),
        kind: FinancingKind::Aid {
            amount: euros(500),
            month: of,
        },
        ..a_loan_to_add(12, 0, Ratio::zero())
    }
}

#[test]
fn the_start_needs_14_150_euros_and_leaves_7_850_euros_on_the_account() {
    let given = Given::the_set();

    let start = given.the_start();

    assert_eq!(
        (start.investments.clone(), start.start.clone()),
        (euros(12_500), euros(1_650))
    );
    assert_eq!(start.needs(), euros(14_150));
    assert_eq!(start.own_contribution, euros(8_000));
    assert_eq!(start.loans, euros(14_000));
    assert_eq!(start.resources(), euros(22_000));
    assert_eq!(start.left(), euros(7_850));
    assert_eq!(
        start.aids,
        [(aide_a_la_creation(), month(2027, 4), euros(1_500))]
    );
    let listed: Vec<_> = given.financing().iter().map(Financing::id).collect();
    assert_eq!(
        listed,
        [emprunt_bancaire(), pret_d_honneur(), aide_a_la_creation()]
    );
}

#[test]
fn the_own_contribution_is_a_setting_of_the_forecast() {
    let given = Given::the_set();
    let change = ChangeForecastRequest {
        change: ForecastChange {
            own_contribution: Some(euros(5_000)),
            ..ForecastChange::default()
        },
        actor: Actor::Person,
    };
    at_once(change_forecast(
        ChangeForecastPorts {
            writes: &given.unit,
        },
        change,
    ))
    .unwrap_or_else(|e| panic!("the change: {e}"))
    .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    assert_eq!(given.the_start().left(), euros(4_850));
    assert_eq!(given.undo(given.latest_write()), Ok(()));
    assert_eq!(given.the_start().left(), euros(7_850));
}

#[test]
fn refuses_a_loan_that_is_not_one_and_an_aid_outside_the_three_years() {
    let given = Given::the_set();
    let before = given.entries();

    let refused = [
        given.add_financing(a_loan_to_add(0, 0, Ratio::from(4))),
        given.add_financing(a_loan_to_add(60, 25, Ratio::from(4))),
        given.add_financing(a_loan_to_add(60, 0, Ratio::of(-1, 10))),
        given.add_financing(an_aid_to_add(month(2026, 12))),
        given.add_financing(an_aid_to_add(month(2030, 1))),
    ]
    .map(|refused| refused.map(|_| ()).map_err(|refusal| refusal.outcome));

    assert_eq!(
        refused,
        [
            Err(FinancingOutcome::InvalidLoan(FinancingField::Months)),
            Err(FinancingOutcome::InvalidLoan(FinancingField::Deferral)),
            Err(FinancingOutcome::InvalidLoan(FinancingField::YearlyRate)),
            Err(FinancingOutcome::InvalidMonth),
            Err(FinancingOutcome::InvalidMonth),
        ]
    );
    assert_eq!(given.entries(), before);
    let kept = [
        given.add_financing(a_loan_to_add(360, 24, Ratio::zero())),
        given.add_financing(an_aid_to_add(month(2029, 12))),
    ]
    .map(|added| added.is_ok());
    assert_eq!(kept, [true, true]);
}

#[test]
fn brings_back_a_loan_deleted_under_its_identifier() {
    let given = Given::the_set();
    let bank_loan = (given.financing().into_iter())
        .find(|financing| financing.id() == emprunt_bancaire())
        .unwrap_or_else(|| panic!("the set has its bank loan"));
    let request = FinancingRequest {
        id: emprunt_bancaire(),
        actor: Actor::Person,
    };
    at_once(delete_financing(given.ports(), request))
        .unwrap_or_else(|e| panic!("the deletion: {e}"))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(given.the_start().loans, euros(4_000));

    assert_eq!(given.undo(given.latest_write()), Ok(()));

    let listed = given.financing();
    let ids: Vec<_> = listed.iter().map(Financing::id).collect();
    assert_eq!(
        ids,
        [pret_d_honneur(), emprunt_bancaire(), aide_a_la_creation()]
    );
    assert_eq!(listed[1], bank_loan);
    assert_eq!(given.the_start().left(), euros(7_850));
}
