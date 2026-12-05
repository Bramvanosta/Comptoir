//! The energy of a recipe and its cost (CPT-11.4 AC1 to AC4): a step using an appliance of the
//! venue draws its rated power for its time at its utilisation, costed at the price of the kWh,
//! exact; a recipe carries the energy of its bases pro rata of what it takes of their batch; a step
//! whose appliance is a name without an appliance is left out and makes the cost incomplete,
//! naming the recipe, the step and the name; a missing price of the kWh makes it incomplete,
//! naming the setting. Examples of a fictional tea room.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::sync::Arc;

use comptoir_example_data::recipe_id;
use comptoir_kernel::{Amount, CalendarDay, Duration, Quantity, Ratio, Unit};
use comptoir_profitability::testing::{an_appliance, an_appliance_id, kwh_price_of};
use comptoir_profitability::{
    Appliance, CostFault, Dated, Energy, EnergyCause, EnergyCost, History, KwhPrice,
    MissingWorkSetting, RecipeId, StepWithoutAnAppliance, WorkSetting, energies_of, energy_cost_of,
};
use support::example_set::{appliances_of_the_set, example_set_to_cost, linked_to};
use support::{a_nested_recipe, a_recipe_to_cost, euros, id};
use uuid::Uuid;

const BASE: u128 = 0xe2;
const TART: u128 = 0xe3;

fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).unwrap_or_else(|refusal| panic!("{text}: {}", refusal.message))
}

/// The oven of the example data, "Four ventilé", 6 kW at 60 %.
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

/// A price of the kWh of 0,25 € from 1 September 2026.
fn a_quarter_euro_a_kwh() -> History<KwhPrice> {
    History::of(vec![kwh_price_of(1, "2026-09-01", euros(1, 4))])
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

fn cost_on(energy: Arc<Energy>, on: &str) -> EnergyCost {
    let prices = a_quarter_euro_a_kwh();
    energy_cost_of(energy, prices.on(&day(on)).map(Dated::value))
}

fn energy_of(id: Uuid, energies: &[Arc<Energy>]) -> Arc<Energy> {
    let id = RecipeId::from(id);
    let found = energies.iter().find(|energy| energy.recipe_id == id);
    Arc::clone(found.unwrap_or_else(|| panic!("the energy of the recipe {id}")))
}

fn energies(recipes: &[comptoir_profitability::RecipeToCost]) -> Vec<Arc<Energy>> {
    energies_of(recipes).unwrap_or_else(|fault| panic!("{fault}"))
}

/// A base of 1,5 kg whose own energy is 0,8 kWh, 0,20 € at 0,25 €: 12 minutes of the hob; and a
/// tart using the oven for 25 minutes and 600 g of the base.
fn a_tart_and_its_base() -> Vec<comptoir_profitability::RecipeToCost> {
    let base = a_recipe_to_cost()
        .with_id(id(BASE))
        .named("Crème exemple")
        .yielding(Quantity::of(1500, Unit::Gram))
        .using(&the_hob(), 12)
        .build();
    let tart = a_recipe_to_cost()
        .with_id(id(TART))
        .named("Tarte exemple")
        .using(&the_oven(), 25)
        .with(
            a_nested_recipe()
                .of(id(BASE))
                .using(Quantity::of(600, Unit::Gram)),
        )
        .build();
    vec![base, tart]
}

#[test]
fn ac1_the_oven_of_the_example_data_6_kw_at_60_percent_for_25_minutes_costs_0_375_euros_at_0_25_euros_a_kwh()
 {
    let recipes = linked_to(example_set_to_cost(None).recipes, &appliances_of_the_set());
    let tart = energy_of(recipe_id::TARTELETTE, &energies(&recipes));

    let cost = cost_on(Arc::clone(&tart), "2026-11-30");

    let [step] = tart.steps.as_slice() else {
        panic!("the oven step alone: {:?}", tart.steps);
    };
    assert_eq!(step.number, 2);
    assert_eq!(step.appliance.name().value(), the_oven().name().value());
    assert_eq!(
        (step.appliance.power(), step.appliance.utilisation()),
        (the_oven().power(), the_oven().utilisation())
    );
    assert_eq!(step.time, Duration::of_minutes(25, "").expect("25 minutes"));
    assert_eq!(step.kwh, Ratio::of(3, 2));
    assert_eq!(cost.of_kwh(&step.kwh), euros(375, 1000));
    // Since CPT-14.9 its bases cook on the hob and whip in the mixer: 0,625 kWh more, 0,15625 €.
    assert_eq!(tart.kwh_from_bases(), Ratio::of(5, 8));
    assert_eq!(cost.amount, euros(53_125, 100_000));
    assert!(cost.is_complete(), "{:?}", cost.missing);
}

#[test]
fn ac2_a_recipe_with_that_step_and_600_g_of_a_base_of_1_5_kg_costing_0_20_euros_costs_0_455_euros_the_base_bringing_0_08()
 {
    let recipes = a_tart_and_its_base();
    let tart = energy_of(id(TART), &energies(&recipes));

    let cost = cost_on(Arc::clone(&tart), "2026-11-30");

    let [base] = tart.from_bases.as_slice() else {
        panic!("one base: {:?}", tart.from_bases);
    };
    assert_eq!(base.name, "Crème exemple");
    assert_eq!(base.share_of_its_batch, Ratio::of(2, 5));
    assert_eq!(cost.of_kwh(&base.base.kwh), euros(20, 100));
    assert_eq!(cost.of_kwh(&base.kwh), euros(8, 100));
    assert_eq!(cost.of_kwh(&tart.own_kwh()), euros(375, 1000));
    assert_eq!(cost.amount, euros(455, 1000));
    assert!(cost.is_complete(), "{:?}", cost.missing);
}

#[test]
fn ac3_a_step_naming_four_a_sole_without_an_appliance_is_left_out_and_the_cost_is_incomplete_naming_the_recipe_the_step_and_the_name()
 {
    let tart = a_recipe_to_cost()
        .with_id(id(TART))
        .named("Tarte exemple")
        .working(Some(15))
        .using(&the_oven(), 25)
        .naming("Four à sole", 15)
        .build();
    let energy = energy_of(id(TART), &energies(&[tart]));

    let cost = cost_on(energy, "2026-11-30");

    let left_out = StepWithoutAnAppliance {
        recipe_id: RecipeId::from(id(TART)),
        recipe_name: "Tarte exemple".to_string(),
        number: 3,
        name: "Four à sole".to_string(),
    };
    assert_eq!(
        cost.missing,
        [EnergyCause::NameWithoutAnAppliance(left_out)]
    );
    assert!(!cost.is_complete());
    assert_eq!(cost.amount, euros(375, 1000));
    let message = cost.missing[0].message();
    for named in ["step 3", "Tarte exemple", "Four à sole"] {
        assert!(message.contains(named), "{named} in {message}");
    }
}

#[test]
fn ac3_a_step_without_an_appliance_in_a_base_makes_the_recipe_holding_it_incomplete_naming_the_base_once()
 {
    let base = a_recipe_to_cost()
        .with_id(id(BASE))
        .named("Crème exemple")
        .yielding(Quantity::of(1500, Unit::Gram))
        .naming("Four à sole", 10)
        .build();
    let nested = |grams: i64| {
        a_nested_recipe()
            .of(id(BASE))
            .using(Quantity::of(grams, Unit::Gram))
    };
    let tart = a_recipe_to_cost()
        .with_id(id(TART))
        .named("Tarte exemple")
        .using(&the_oven(), 25)
        .with(nested(600))
        .with(nested(300))
        .build();
    let tart = energy_of(id(TART), &energies(&[base, tart]));

    let cost = cost_on(tart, "2026-11-30");

    assert_eq!(
        cost.missing,
        [EnergyCause::NameWithoutAnAppliance(
            StepWithoutAnAppliance {
                recipe_id: RecipeId::from(id(BASE)),
                recipe_name: "Crème exemple".to_string(),
                number: 1,
                name: "Four à sole".to_string(),
            }
        )]
    );
    assert_eq!(cost.amount, euros(375, 1000));
}

#[test]
fn ac4_without_a_price_of_the_kwh_the_energy_is_incomplete_naming_the_setting() {
    let tart = energy_of(id(TART), &energies(&a_tart_and_its_base()));

    let cost = cost_on(Arc::clone(&tart), "2026-08-31");

    let missing = MissingWorkSetting {
        setting: WorkSetting::KwhPrice,
        day: day("2026-08-31"),
    };
    assert_eq!(cost.missing, [EnergyCause::MissingSetting(missing)]);
    assert_eq!(cost.amount, Amount::zero());
    assert_eq!(cost.price, None);
    // 1,5 kWh of the oven and 0,32 of the base: known, without a price to value them.
    assert_eq!(tart.kwh, Ratio::of(182, 100));
    let message = cost.missing[0].message();
    assert!(message.contains("price of the kWh"), "{message}");
}

#[test]
fn a_recipe_without_any_appliance_has_no_energy_and_is_complete() {
    let recipe = a_recipe_to_cost().working(Some(20)).build();
    let energy = energy_of(recipe.id.into(), &energies(&[recipe]));

    let cost = cost_on(energy, "2026-11-30");

    assert_eq!(cost.amount, Amount::zero());
    assert!(cost.is_complete(), "{:?}", cost.missing);
}

#[test]
fn an_energy_brought_pro_rata_is_exact_never_rounded() {
    let base = a_recipe_to_cost()
        .with_id(id(BASE))
        .named("Crème exemple")
        .yielding(Quantity::of(3, Unit::Kilogram))
        .using(&the_oven(), 10)
        .build();
    let tart = a_recipe_to_cost()
        .with_id(id(TART))
        .with(
            a_nested_recipe()
                .of(id(BASE))
                .using(Quantity::of(1, Unit::Kilogram)),
        )
        .build();
    let tart = energy_of(id(TART), &energies(&[base, tart]));

    let cost = cost_on(Arc::clone(&tart), "2026-11-30");

    // 6 kW for 10 minutes at 60 %: 0,6 kWh, a third of it brought.
    assert_eq!(tart.kwh, Ratio::of(1, 5));
    assert_eq!(cost.amount, euros(1, 20));
}

#[test]
fn a_recipe_holding_itself_is_a_fault_of_the_inputs() {
    let recipe = a_recipe_to_cost()
        .with_id(id(TART))
        .yielding(Quantity::of(1, Unit::Kilogram))
        .with(a_nested_recipe().of(id(TART)))
        .build();

    let fault = energies_of(&[recipe]).expect_err("a cycle");

    assert_eq!(
        fault,
        CostFault::Cycle {
            recipe: RecipeId::from(id(TART))
        }
    );
}
