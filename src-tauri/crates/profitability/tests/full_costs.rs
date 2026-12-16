//! The use cases of the full costs (CPT-14.1 AC1 to AC4) on the adapters in memory: the recipes
//! and the articles of the example data set to cost, and its venue's fixed charges, settings of the
//! work and price of the kWh kept as the units commit them, read today at the venue. Every recipe
//! case of M2 is computed as the file writes it. Examples of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::sync::Arc;

use comptoir_example_data::recipe_id;
use comptoir_journal::ChangeRecorder;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit, at_once};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Amount, CalendarDay, Refusal};
use comptoir_profitability::testing::{
    InMemoryCostsToRead, InMemoryFixedCharges, InMemoryKwhPrices, InMemoryVenueSettings,
    InMemoryWorkSettings,
};
use comptoir_profitability::{
    CostReadFailure, CountedParts, FullCost, FullCostCause, MissingWorkSetting,
    ReadRecipeCostOutcome, RecipeId, RecipeToCost, SettingsToCost, WorkSetting, list_full_costs,
    read_full_cost, unknown_recipe_to_cost_message,
};
use support::example_set::{example_set_to_cost, recipes_of_the_set_linked, settings_of_the_set};
use support::full_cost_cases::{
    assert_costs_as_the_case_writes, case_of, cases_of_recipes, missing_rows, shown,
};
use support::id;

type TheVenue = InMemoryWriteUnit<InMemoryVenueSettings>;

fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).unwrap_or_else(|refusal| panic!("{text}: {}", refusal.message))
}

/// The venue in Paris, one hour ahead of UTC in winter, on the set's today, 30 November 2026.
fn on_the_sets_today() -> FixedStationTime {
    FixedStationTime::at(time("2026-11-30T10:00:00Z"), 1)
}

/// The recipes of the set, their steps linked to its appliances, and its articles priced on its
/// today.
fn the_example_set() -> InMemoryCostsToRead {
    InMemoryCostsToRead::holding(
        recipes_of_the_set_linked(),
        example_set_to_cost(None).articles,
    )
}

/// The venue keeping the settings given, as the units committed them.
fn a_venue_keeping(settings: &SettingsToCost) -> TheVenue {
    let stores = InMemoryVenueSettings {
        charges: InMemoryFixedCharges::holding(&settings.fixed_charges),
        work: InMemoryWorkSettings::holding(
            settings.target_hourly_rate.values(),
            settings.production_hours.values(),
        ),
        kwh_prices: InMemoryKwhPrices::holding(settings.kwh_price.values()),
        ..InMemoryVenueSettings::default()
    };
    let recorder = ChangeRecorder::new(
        Arc::new(FixedClock::at(time("2026-11-30T10:00:00Z"))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    );
    InMemoryWriteUnit::new(stores, recorder)
}

fn list(kept: &InMemoryCostsToRead, venue: &TheVenue, today: &FixedStationTime) -> Vec<FullCost> {
    match at_once(list_full_costs(kept.full_cost_ports(venue, today))) {
        Ok(costs) => costs,
        Err(CostReadFailure::Reading(error)) => panic!("the read: {error}"),
        Err(CostReadFailure::Fault(fault)) => panic!("{fault}"),
    }
}

fn read(
    kept: &InMemoryCostsToRead,
    venue: &TheVenue,
    today: &FixedStationTime,
    id: RecipeId,
) -> Result<FullCost, Refusal<ReadRecipeCostOutcome>> {
    match at_once(read_full_cost(kept.full_cost_ports(venue, today), id)) {
        Ok(read) => read,
        Err(CostReadFailure::Reading(error)) => panic!("the read: {error}"),
        Err(CostReadFailure::Fault(fault)) => panic!("{fault}"),
    }
}

fn recipes() -> Vec<RecipeToCost> {
    recipes_of_the_set_linked()
}

#[test]
fn ac1_to_ac3_the_full_cost_of_the_tart_read_today_at_the_venue_is_its_reference_case() {
    let kept = the_example_set();
    let venue = a_venue_keeping(&settings_of_the_set());

    let tart = read(
        &kept,
        &venue,
        &on_the_sets_today(),
        RecipeId::from(recipe_id::TARTELETTE),
    )
    .expect("the tart is found");

    assert_eq!(tart.day, day("2026-11-30"));
    assert_eq!(
        shown(tart.total(CountedParts::ALL).per_unit.amount()),
        "3,74 €"
    );
    assert_eq!(shown(&tart.total(CountedParts::ALL).batch), "44,93 €");
    assert_eq!(
        shown(
            tart.total(CountedParts::ALL.without_labour())
                .per_unit
                .amount()
        ),
        "1,74 €"
    );
    assert_eq!(
        shown(&tart.total(CountedParts::ALL.without_labour()).batch),
        "20,93 €"
    );
    assert_costs_as_the_case_writes(&tart, &case_of("Tartelette citron meringuée"), &recipes());
}

#[test]
fn ac1_to_ac4_every_recipe_case_of_m2_is_listed_as_the_file_writes_it() {
    let kept = the_example_set();
    let venue = a_venue_keeping(&settings_of_the_set());

    let costs = list(&kept, &venue, &on_the_sets_today());

    assert_eq!(costs.len(), recipes().len());
    let cases = cases_of_recipes();
    assert!(!cases.is_empty());
    for case in &cases {
        let recipe = recipes()
            .into_iter()
            .find(|recipe| recipe.name == case.product)
            .unwrap_or_else(|| panic!("the recipe {}", case.product));
        let cost = costs
            .iter()
            .find(|cost| cost.recipe_id == recipe.id)
            .unwrap_or_else(|| panic!("the full cost of {}", case.product));
        assert_costs_as_the_case_writes(cost, case, &recipes());
    }
}

#[test]
fn ac4_on_a_venue_without_production_hours_the_entremets_names_its_puree_its_step_and_the_setting()
{
    let kept = the_example_set();
    let settings = SettingsToCost {
        production_hours: Default::default(),
        ..settings_of_the_set()
    };
    let venue = a_venue_keeping(&settings);

    let entremets = read(
        &kept,
        &venue,
        &on_the_sets_today(),
        RecipeId::from(recipe_id::ENTREMETS),
    )
    .expect("the entremets is found");

    let every_part = entremets.total(CountedParts::ALL);
    let (in_the_file, setting) = every_part.missing.split_at(2);
    let total = comptoir_profitability::FullCostTotal {
        missing: in_the_file.to_vec(),
        ..every_part.clone()
    };
    let case = case_of("Entremets framboise pistache");
    let rows = missing_rows(&total);
    assert_eq!(rows.len(), case.missing.len());
    for (row, line) in rows.iter().zip(&case.missing) {
        assert_eq!(
            row,
            &(
                line.missing.clone(),
                line.recipe.clone(),
                line.through.clone(),
                line.step,
                line.reason
            )
        );
    }
    assert_eq!(
        setting,
        [FullCostCause::MissingSetting(MissingWorkSetting {
            setting: WorkSetting::ProductionHours,
            day: day("2026-11-30"),
        })]
    );
    // Without the share of the workshop, the entremets costs 4,50 € less than its case.
    assert_eq!(
        entremets.total(CountedParts::ALL).batch,
        Amount::of_cents(2880)
    );
}

#[test]
fn reads_the_settings_of_today_at_the_venue_the_rate_of_18_euros_on_15_october() {
    let kept = the_example_set();
    let venue = a_venue_keeping(&settings_of_the_set());
    let on_15_october = FixedStationTime::at(time("2026-10-15T10:00:00Z"), 2);

    let tart = read(
        &kept,
        &venue,
        &on_15_october,
        RecipeId::from(recipe_id::TARTELETTE),
    )
    .expect("the tart is found");

    assert_eq!(tart.day, day("2026-10-15"));
    // 72 minutes at 18,00 € an hour.
    assert_eq!(tart.labour.amount, Amount::of_cents(2160));
}

#[test]
fn refuses_an_identifier_no_recipe_has() {
    let kept = the_example_set();
    let venue = a_venue_keeping(&settings_of_the_set());
    let unknown = RecipeId::from(id(0xe9));

    let refusal = read(&kept, &venue, &on_the_sets_today(), unknown).expect_err("no such recipe");

    assert_eq!(refusal.outcome, ReadRecipeCostOutcome::UnknownRecipe);
    assert_eq!(refusal.message, unknown_recipe_to_cost_message(unknown));
}
