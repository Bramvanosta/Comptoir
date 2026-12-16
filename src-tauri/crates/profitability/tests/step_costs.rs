//! What the steps of one recipe cost (CPT-11.10): each step's labour at the target hourly rate and
//! its energy at the price of the kWh, exact; the totals by appliance in the order the steps first
//! use them; the time of the names without an appliance, whose energy is not counted; a missing
//! setting said for what it leaves out. And the energy of a step for an appliance not yet created.
//! Examples of a fictional tea room.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use comptoir_kernel::{Amount, CalendarDay, Duration, Ratio};
use comptoir_profitability::testing::{an_appliance, an_appliance_id};
use comptoir_profitability::{
    Appliance, ApplianceOfAStepToCost, ApplianceOutcome, CountedParts, EnergyOfAStep, KwhPrice,
    MissingWorkSetting, StepApplianceToCost, StepToCost, TargetHourlyRate, WorkSetting,
    costs_of_the_steps, energy_of_an_appliance_to_create,
};
use support::euros;

fn minutes(count: i64) -> Duration {
    Duration::of_minutes(count, "the time").unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// The oven of the example, "Four ventilé", 6 kW at 60 %.
fn the_oven() -> Appliance {
    an_appliance()
        .named("Four ventilé")
        .of_power(Ratio::of(6, 1))
        .used_at(Ratio::of(60, 1))
        .build()
}

/// An induction hob of 4 kW at its whole power.
fn the_hob() -> Appliance {
    an_appliance()
        .with_id(an_appliance_id(2))
        .named("Plaque à induction exemple")
        .of_power(Ratio::of(4, 1))
        .build()
}

fn rate() -> TargetHourlyRate {
    TargetHourlyRate::of(euros(20, 1)).unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

fn price() -> KwhPrice {
    KwhPrice::of(euros(1, 4)).unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

fn missing(setting: WorkSetting) -> MissingWorkSetting {
    MissingWorkSetting {
        setting,
        day: CalendarDay::parse("2026-12-05")
            .unwrap_or_else(|refusal| panic!("{}", refusal.message)),
    }
}

fn working(time: i64) -> StepToCost {
    StepToCost {
        working_time: Some(minutes(time)),
        appliance: None,
    }
}

fn using(appliance: ApplianceOfAStepToCost, time: i64) -> StepToCost {
    StepToCost {
        working_time: None,
        appliance: Some(StepApplianceToCost {
            appliance,
            time: minutes(time),
        }),
    }
}

fn the_steps() -> Vec<StepToCost> {
    vec![
        working(15),
        using(ApplianceOfAStepToCost::Appliance(the_oven()), 25),
        using(ApplianceOfAStepToCost::Appliance(the_hob()), 10),
        using(ApplianceOfAStepToCost::Appliance(the_oven()), 15),
        using(
            ApplianceOfAStepToCost::NameWithoutAnAppliance("Four à sole".to_string()),
            40,
        ),
    ]
}

#[test]
fn cpt_11_10_each_step_is_costed_exactly_and_the_appliances_are_totalled_in_the_order_the_steps_first_use_them()
 {
    let costs = costs_of_the_steps(&the_steps(), Ok(&rate()), Ok(&price()), CountedParts::ALL);

    assert_eq!(costs.steps[0].labour, Some(Ok(euros(5, 1))));
    assert_eq!(costs.steps[0].energy, None);
    let Some(EnergyOfAStep::OfAnAppliance(oven)) = &costs.steps[1].energy else {
        panic!("the oven's step: {:?}", costs.steps[1]);
    };
    assert_eq!(oven.kwh, Ratio::of(3, 2));
    assert_eq!(oven.cost, Ok(euros(3, 8)));
    assert_eq!(costs.steps[1].labour, None);
    assert_eq!(
        costs.steps[4].energy,
        Some(EnergyOfAStep::NameWithoutAnAppliance {
            name: "Four à sole".to_string(),
            time: minutes(40),
        })
    );
    assert_eq!(costs.working_time, minutes(15));
    assert_eq!(costs.labour, Some(Ok(euros(5, 1))));
    let totals: Vec<(String, Duration, Ratio, Result<Amount, MissingWorkSetting>)> = costs
        .appliances
        .iter()
        .map(|used| {
            (
                used.appliance.name().value().to_string(),
                used.time,
                used.kwh.clone(),
                used.cost.clone(),
            )
        })
        .collect();
    assert_eq!(
        totals,
        [
            (
                "Four ventilé".to_string(),
                minutes(40),
                Ratio::of(12, 5),
                Ok(euros(3, 5))
            ),
            (
                "Plaque à induction exemple".to_string(),
                minutes(10),
                Ratio::of(2, 3),
                Ok(euros(1, 6))
            ),
        ]
    );
    assert_eq!(costs.without_an_appliance, minutes(40));
}

#[test]
fn cpt_11_10_a_missing_setting_is_said_for_what_it_leaves_out_and_labour_left_out_is_none() {
    let costs = costs_of_the_steps(
        &the_steps(),
        Err(missing(WorkSetting::TargetHourlyRate)),
        Err(missing(WorkSetting::KwhPrice)),
        CountedParts::ALL,
    );
    assert_eq!(
        costs.steps[0].labour,
        Some(Err(missing(WorkSetting::TargetHourlyRate)))
    );
    assert_eq!(
        costs.appliances[0].cost,
        Err(missing(WorkSetting::KwhPrice))
    );
    assert_eq!(costs.appliances[0].kwh, Ratio::of(12, 5));

    let left_out = costs_of_the_steps(
        &the_steps(),
        Ok(&rate()),
        Ok(&price()),
        CountedParts::ALL.without_labour(),
    );
    assert_eq!(left_out.steps[0].labour, None);
    assert_eq!(left_out.labour, None);
    assert_eq!(left_out.working_time, minutes(15));
}

#[test]
fn cpt_11_10_the_energy_of_an_appliance_to_create_is_at_its_whole_power_without_a_utilisation_and_refused_as_the_appliance_would_be()
 {
    let energy = energy_of_an_appliance_to_create(Ratio::of(9, 1), None, minutes(35), Ok(&price()))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(energy.utilisation, Ratio::of(100, 1));
    assert_eq!(energy.kwh, Ratio::of(21, 4));
    assert_eq!(energy.cost, Ok(euros(21, 16)));

    let refused = energy_of_an_appliance_to_create(
        Ratio::of(0, 1),
        Some(Ratio::of(150, 1)),
        minutes(35),
        Ok(&price()),
    )
    .err()
    .map(|refusal| refusal.outcome);
    assert_eq!(refused, Some(ApplianceOutcome::InvalidPower));
}
