//! The working time of a recipe and its labour cost (CPT-11.3 AC1 to AC4): the tart of the example
//! data carries the working time of its bases pro rata of what it takes of their batch, through
//! every level, exact, and its labour is that time at the target hourly rate; a recipe without any
//! working time is incomplete; a missing rate is a cause with labour included and none without.
//! Examples of a fictional tea room.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::sync::Arc;

use comptoir_example_data::recipe_id;
use comptoir_kernel::{Amount, CalendarDay, Duration, Quantity, Ratio, Unit};
use comptoir_profitability::testing::target_hourly_rate_from;
use comptoir_profitability::{
    CostFault, Dated, History, Labour, LabourCause, LabourCost, MissingWorkSetting, RecipeId,
    TargetHourlyRate, TimeFromABase, WorkSetting, WorkingTime, labour_cost_of, working_times_of,
};
use support::example_set::example_set_to_cost;
use support::{a_nested_recipe, a_recipe_to_cost, id, line_of};
use uuid::Uuid;

fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).unwrap_or_else(|refusal| panic!("{text}: {}", refusal.message))
}

fn minutes(whole: i64) -> Ratio {
    Ratio::of(whole, 1)
}

/// A target hourly rate of 20,00 € from 1 September 2026.
fn twenty_euros_an_hour() -> History<TargetHourlyRate> {
    History::of(vec![target_hourly_rate_from(1, "2026-09-01", 2000)])
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// The working time of each recipe of the example data set.
fn working_times_of_the_set() -> Vec<Arc<WorkingTime>> {
    working_times_of(&example_set_to_cost(None).recipes).unwrap_or_else(|fault| panic!("{fault}"))
}

fn time_of(id: Uuid, times: &[Arc<WorkingTime>]) -> Arc<WorkingTime> {
    let id = RecipeId::from(id);
    let found = times.iter().find(|time| time.recipe_id == id);
    Arc::clone(found.unwrap_or_else(|| panic!("the working time of the recipe {id}")))
}

/// What a base brings, by its name.
fn from_the_base<'a>(name: &str, bases: &'a [TimeFromABase]) -> &'a TimeFromABase {
    bases
        .iter()
        .find(|base| base.name == name)
        .unwrap_or_else(|| panic!("{name} among {bases:?}"))
}

/// The names and the minutes of what the bases bring, in their order.
fn brought(bases: &[TimeFromABase]) -> Vec<(String, Ratio)> {
    bases
        .iter()
        .map(|base| (base.name.clone(), base.minutes.clone()))
        .collect()
}

fn labour_on(working_time: Arc<WorkingTime>, on: &str, labour: Labour) -> LabourCost {
    let rates = twenty_euros_an_hour();
    labour_cost_of(working_time, rates.on(&day(on)).map(Dated::value), labour)
}

#[test]
fn ac1_the_tart_works_72_minutes_32_of_them_from_its_bases_and_costs_24_euros_of_labour_at_20_euros_an_hour()
 {
    let tart = time_of(recipe_id::TARTELETTE, &working_times_of_the_set());

    let labour = labour_on(Arc::clone(&tart), "2026-11-30", Labour::Included);

    assert_eq!(tart.own, Duration::of_minutes(40, "").expect("40 minutes"));
    assert_eq!(tart.minutes_from_bases(), minutes(32));
    assert_eq!(
        brought(&tart.from_bases),
        [
            ("Crème citron".to_string(), minutes(12)),
            ("Pâte sucrée".to_string(), minutes(6)),
            ("Meringue italienne".to_string(), minutes(14)),
        ]
    );
    let pastry = from_the_base("Pâte sucrée", &tart.from_bases);
    assert_eq!(pastry.base.minutes, minutes(20));
    assert_eq!(pastry.share_of_its_batch, Ratio::of(3, 10));
    assert_eq!(
        from_the_base("Meringue italienne", &tart.from_bases).share_of_its_batch,
        Ratio::of(1, 2)
    );
    assert_eq!(tart.minutes, minutes(72));
    assert_eq!(labour.amount, Amount::of_cents(2400));
    assert_eq!(
        labour.rate.as_ref().map(TargetHourlyRate::amount),
        Some(&Amount::of_cents(2000))
    );
    assert!(labour.is_complete(), "{:?}", labour.missing);
}

#[test]
fn ac2_the_creme_patissiere_brings_5_of_the_30_minutes_of_the_creme_citron_and_2_of_the_12_it_brings_to_the_tart()
 {
    let times = working_times_of_the_set();
    let lemon_cream = time_of(recipe_id::CREME_CITRON, &times);
    let tart = time_of(recipe_id::TARTELETTE, &times);

    let in_the_tart = from_the_base("Crème citron", &tart.from_bases);

    assert_eq!(lemon_cream.minutes, minutes(30));
    assert_eq!(lemon_cream.own_minutes(), minutes(25));
    assert_eq!(
        brought(&lemon_cream.from_bases),
        [("Crème pâtissière vanille".to_string(), minutes(5))]
    );
    assert_eq!(in_the_tart.minutes, minutes(12));
    assert_eq!(in_the_tart.own_minutes(), minutes(10));
    assert_eq!(
        brought(&in_the_tart.from_its_bases()),
        [("Crème pâtissière vanille".to_string(), minutes(2))]
    );
    assert_eq!(
        in_the_tart.from_its_bases()[0].share_of_its_batch,
        Ratio::of(2, 25),
        "360 g of 1,8 kg in the 600 g of 1,5 kg the tart takes"
    );
}

#[test]
fn ac3_a_recipe_whose_steps_and_bases_have_no_working_time_costs_0_euros_of_labour_incomplete_for_no_working_time()
 {
    let base = a_recipe_to_cost()
        .with_id(id(0xe2))
        .named("Base exemple")
        .yielding(Quantity::of(1, Unit::Kilogram))
        .working(None)
        .build();
    let recipe = a_recipe_to_cost()
        .with_id(id(0xe1))
        .with(
            a_nested_recipe()
                .with_id(line_of(id(0xe2)))
                .of(id(0xe2))
                .using(Quantity::of(250, Unit::Gram)),
        )
        .working(None)
        .working(None)
        .build();
    let times = working_times_of(&[recipe, base]).unwrap_or_else(|fault| panic!("{fault}"));

    let labour = labour_on(Arc::clone(&times[0]), "2026-11-30", Labour::Included);

    assert!(times[0].is_none(), "{:?}", times[0]);
    assert_eq!(
        brought(&times[0].from_bases),
        [("Base exemple".to_string(), minutes(0))]
    );
    assert_eq!(labour.amount, Amount::zero());
    assert_eq!(labour.missing, [LabourCause::NoWorkingTime]);
    assert_eq!(
        labour.missing[0].message(),
        "the recipe has no working time: type the working time of its steps, such as 15 min"
    );
}

#[test]
fn ac3_a_step_without_time_counts_for_nothing_beside_one_with_a_time() {
    let recipe = a_recipe_to_cost()
        .working(Some(15))
        .working(None)
        .working(Some(10))
        .build();

    let times = working_times_of(&[recipe]).unwrap_or_else(|fault| panic!("{fault}"));

    assert_eq!(times[0].minutes, minutes(25));
    assert!(!times[0].is_none());
}

#[test]
fn ac4_without_a_target_hourly_rate_the_labour_is_incomplete_naming_the_setting_and_without_labour_the_rate_is_no_cause()
 {
    let tart = time_of(recipe_id::TARTELETTE, &working_times_of_the_set());

    let with_labour = labour_on(Arc::clone(&tart), "2026-08-31", Labour::Included);
    let without_labour = labour_on(Arc::clone(&tart), "2026-08-31", Labour::LeftOut);

    let missing = MissingWorkSetting {
        setting: WorkSetting::TargetHourlyRate,
        day: day("2026-08-31"),
    };
    assert_eq!(with_labour.missing, [LabourCause::MissingSetting(missing)]);
    assert_eq!(
        with_labour.missing[0].message(),
        "the venue has no target hourly rate on 2026-08-31: type one from that day or before"
    );
    assert_eq!(with_labour.amount, Amount::zero());
    assert_eq!(with_labour.rate, None);
    assert!(without_labour.is_complete(), "{:?}", without_labour.missing);
    assert_eq!(without_labour.amount, Amount::zero());
    assert_eq!(without_labour.working_time.minutes, minutes(72));
}

#[test]
fn ac4_without_labour_a_recipe_with_no_working_time_stays_incomplete_for_it_alone() {
    let times = working_times_of(&[a_recipe_to_cost().working(None).build()])
        .unwrap_or_else(|fault| panic!("{fault}"));

    let labour = labour_on(Arc::clone(&times[0]), "2026-08-31", Labour::LeftOut);

    assert_eq!(labour.missing, [LabourCause::NoWorkingTime]);
}

#[test]
fn a_working_time_brought_pro_rata_is_exact_never_rounded() {
    let base = a_recipe_to_cost()
        .with_id(id(0xe2))
        .yielding(Quantity::of(3, Unit::Kilogram))
        .working(Some(10))
        .build();
    let recipe = a_recipe_to_cost()
        .with(
            a_nested_recipe()
                .of(id(0xe2))
                .using(Quantity::of(1, Unit::Kilogram)),
        )
        .build();

    let times = working_times_of(&[recipe, base]).unwrap_or_else(|fault| panic!("{fault}"));
    let labour = labour_on(Arc::clone(&times[0]), "2026-11-30", Labour::Included);

    assert_eq!(times[0].minutes, Ratio::of(10, 3));
    assert_eq!(labour.amount, Amount::of_euros(Ratio::of(10, 9)));
}

#[test]
fn a_recipe_holding_itself_or_a_quantity_of_another_dimension_is_a_fault_of_the_inputs() {
    let holding_itself = a_recipe_to_cost()
        .with(
            a_nested_recipe()
                .of(id(0xe1))
                .using(Quantity::of(2, Unit::Piece)),
        )
        .build();
    let base = a_recipe_to_cost()
        .with_id(id(0xe2))
        .yielding(Quantity::of(1, Unit::Kilogram))
        .build();
    let in_pieces = a_recipe_to_cost()
        .with(
            a_nested_recipe()
                .of(id(0xe2))
                .using(Quantity::of(2, Unit::Piece)),
        )
        .build();

    assert_eq!(
        working_times_of(&[holding_itself]),
        Err(CostFault::Cycle {
            recipe: RecipeId::from(id(0xe1))
        })
    );
    assert_eq!(
        working_times_of(&[in_pieces, base]),
        Err(CostFault::NestedQuantityOfAnotherDimension {
            recipe: RecipeId::from(id(0xe1)),
            nested: RecipeId::from(id(0xe2)),
        })
    );
}
