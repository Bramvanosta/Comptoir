//! The check of a full cost against its reference case of M2: each line of its working time and of
//! its energy, each part with its basis and its rate, what is missing, and the totals with and
//! without labour, exact for the batch and rounded to the cent per unit, as the file writes them.

use std::collections::HashMap;

use comptoir_example_data::{
    Bound, Bounded, CostPart, FullCostCase, MissingReason, PartLine, PerUnit, ProductKind,
    full_cost_cases,
};
use comptoir_kernel::{Amount, BigInt, Quantity, Ratio, Unit};
use comptoir_profitability::{
    CountedParts, Energy, FullCost, FullCostCause, FullCostTotal, MissingItemReason, PathToCost,
    RecipeId, RecipeToCost, WorkingTime,
};

/// The cents of a euro, which an amount per unit is rounded to.
const CENTS_IN_A_EURO: i32 = 100;

/// The reference case of the product named.
pub fn case_of(product: &str) -> FullCostCase {
    full_cost_cases()
        .into_iter()
        .find(|case| case.product == product)
        .unwrap_or_else(|| panic!("The example data set has no full cost case of {product}."))
}

/// Every reference case of a recipe: an article resold as it is has no full cost of a recipe.
pub fn cases_of_recipes() -> Vec<FullCostCase> {
    full_cost_cases()
        .into_iter()
        .filter(|case| case.kind == ProductKind::Recipe)
        .collect()
}

/// An amount as a French screen shows it, such as `3,74 €`.
pub fn shown(amount: &Amount) -> String {
    let cents = amount.rounded_to_cents();
    let hundred = BigInt::from(CENTS_IN_A_EURO);
    format!("{},{:0>2} €", &cents / &hundred, &cents % &hundred)
}

/// A quantity in the reference unit of its dimension, so that 144 g and 0,144 kg compare equal.
fn normal(quantity: Option<&Quantity>) -> Option<(Unit, Ratio)> {
    quantity.map(|quantity| {
        let unit = quantity.unit().reference_quantity().unit();
        let value = quantity
            .in_unit(unit, None)
            .unwrap_or_else(|refusal| panic!("{}", refusal.message));
        (unit, value.value().clone())
    })
}

/// A line of the working time as the test reads it: the recipe, through, taken, of its batch, its
/// own working time and what it brings, the quantities in the reference unit of their dimension.
type TimeRow = (
    String,
    Option<String>,
    Option<(Unit, Ratio)>,
    Option<(Unit, Ratio)>,
    Ratio,
    Ratio,
);

/// A line of the energy as the test reads it: the appliance, the recipe, through, the step, the
/// power, the time, the utilisation, taken, of its batch, the kWh brought and their cost.
type EnergyRow = (
    String,
    String,
    Option<String>,
    u32,
    Ratio,
    Ratio,
    Ratio,
    Option<(Unit, Ratio)>,
    Option<(Unit, Ratio)>,
    Ratio,
    Amount,
);

/// What the product takes of a base: its share of the batch times the yield of the base.
fn taken_of(share: &Ratio, r#yield: &Quantity) -> Quantity {
    r#yield.times(share)
}

/// The rows of the working time of a recipe, its own steps first, then each base in the order of
/// its components, each followed by the bases it holds, through the base that holds them.
fn time_rows(
    product: &str,
    time: &WorkingTime,
    yields: &HashMap<RecipeId, Quantity>,
) -> Vec<TimeRow> {
    let own = time.own_minutes();
    let mut rows = vec![(product.to_string(), None, None, None, own.clone(), own)];
    for base in &time.from_bases {
        let of_its_batch = &yields[&base.base.recipe_id];
        rows.push((
            base.name.clone(),
            None,
            normal(Some(&taken_of(&base.share_of_its_batch, of_its_batch))),
            normal(Some(of_its_batch)),
            base.base.own_minutes(),
            base.own_minutes(),
        ));
        for below in base.from_its_bases() {
            let of_its_batch = &yields[&below.base.recipe_id];
            rows.push((
                below.name.clone(),
                Some(base.name.clone()),
                normal(Some(&taken_of(&below.share_of_its_batch, of_its_batch))),
                normal(Some(of_its_batch)),
                below.base.own_minutes(),
                below.own_minutes(),
            ));
        }
    }
    rows
}

/// The rows of the energy of a recipe whose steps are taken at a share of their batch, through
/// the base that holds it, then those of the bases it holds.
fn energy_rows(
    recipe: &str,
    through: Option<&str>,
    energy: &Energy,
    share: Option<&Ratio>,
    price: &Amount,
    yields: &HashMap<RecipeId, Quantity>,
    rows: &mut Vec<EnergyRow>,
) {
    let of_its_batch = share.map(|_| &yields[&energy.recipe_id]);
    for step in &energy.steps {
        let kwh = share.map_or_else(|| step.kwh.clone(), |share| step.kwh.times(share));
        rows.push((
            step.appliance.name().value().to_string(),
            recipe.to_string(),
            through.map(str::to_string),
            step.number,
            step.appliance.power().clone(),
            Ratio::from(step.time.minutes()),
            step.appliance.utilisation().clone(),
            normal(
                share
                    .zip(of_its_batch)
                    .map(|(share, r#yield)| taken_of(share, r#yield))
                    .as_ref(),
            ),
            normal(of_its_batch),
            kwh.clone(),
            price.times(&kwh),
        ));
    }
    for base in &energy.from_bases {
        let below = share.map_or_else(
            || base.share_of_its_batch.clone(),
            |share| base.share_of_its_batch.times(share),
        );
        let through = share.map(|_| recipe);
        energy_rows(
            &base.name,
            through,
            &base.base,
            Some(&below),
            price,
            yields,
            rows,
        );
    }
}

fn time_rows_of_the_case(case: &FullCostCase) -> Vec<TimeRow> {
    case.working_times
        .iter()
        .map(|line| {
            (
                line.recipe.clone(),
                line.through.clone(),
                normal(line.taken.as_ref()),
                normal(line.of_its_batch.as_ref()),
                line.working_time.clone(),
                line.brought.clone(),
            )
        })
        .collect()
}

fn energy_rows_of_the_case(case: &FullCostCase) -> Vec<EnergyRow> {
    case.energies
        .iter()
        .map(|line| {
            (
                line.appliance.clone(),
                line.recipe.clone(),
                line.through.clone(),
                line.step,
                line.power.clone(),
                line.time.clone(),
                line.utilisation.clone(),
                normal(line.taken.as_ref()),
                normal(line.of_its_batch.as_ref()),
                line.kwh.clone(),
                line.cost.clone(),
            )
        })
        .collect()
}

/// A line of what is missing as the file writes it: what, the recipe, through, the step and why.
type MissingRow = (String, String, Option<String>, Option<u32>, MissingReason);

/// The recipe at the end of a path and the one before it, when it is not the product itself.
fn recipe_and_through(path: &PathToCost) -> (String, Option<String>) {
    let recipe = path.last().expect("a path names a recipe").name.clone();
    let through = (path.len() > 2).then(|| path[path.len() - 2].name.clone());
    (recipe, through)
}

/// The causes of a total as the lines of the file write them, one per path; a missing setting,
/// which the file's venue never misses, is no line of it.
pub fn missing_rows(total: &FullCostTotal) -> Vec<MissingRow> {
    let mut rows = Vec::new();
    for cause in &total.missing {
        match cause {
            FullCostCause::Article(item) => {
                let reason = match item.reason {
                    MissingItemReason::NoOffer => MissingReason::NoOffer,
                    other => panic!("no case of the file is missing {other:?}"),
                };
                for path in &item.paths {
                    let (recipe, through) = recipe_and_through(path);
                    rows.push((item.article.name.clone(), recipe, through, None, reason));
                }
            }
            FullCostCause::NameWithoutAnAppliance { step, paths } => {
                for path in paths {
                    let (recipe, through) = recipe_and_through(path);
                    rows.push((
                        step.name.clone(),
                        recipe,
                        through,
                        Some(step.number),
                        MissingReason::NameWithoutAnAppliance,
                    ));
                }
            }
            FullCostCause::NoWorkingTime | FullCostCause::MissingSetting(_) => {
                panic!("no case of the file is missing {cause:?}")
            }
        }
    }
    rows
}

fn missing_rows_of_the_case(case: &FullCostCase) -> Vec<MissingRow> {
    case.missing
        .iter()
        .map(|line| {
            (
                line.missing.clone(),
                line.recipe.clone(),
                line.through.clone(),
                line.step,
                line.reason,
            )
        })
        .collect()
}

fn bound_of(incomplete: bool) -> Bound {
    if incomplete {
        Bound::AtLeast
    } else {
        Bound::Equal
    }
}

/// The amount, the basis, the rate and whether a part of the cost misses something.
fn part_of(cost: &FullCost, part: CostPart) -> (Amount, Option<Ratio>, Option<Amount>, bool) {
    match part {
        CostPart::Material => (
            cost.material.total.clone(),
            None,
            None,
            !cost.material.missing.is_empty(),
        ),
        CostPart::Labour => (
            cost.labour.amount.clone(),
            Some(cost.labour.working_time.minutes.clone()),
            cost.labour.rate.as_ref().map(|rate| rate.amount().clone()),
            !cost.labour.is_complete(),
        ),
        CostPart::Energy => (
            cost.energy.amount.clone(),
            Some(cost.energy.energy.kwh.clone()),
            cost.energy
                .price
                .as_ref()
                .map(|price| price.amount().clone()),
            !cost.energy.is_complete(),
        ),
        CostPart::Workshop => (
            cost.workshop.amount.clone(),
            Some(cost.workshop.working_time.minutes.clone()),
            cost.workshop
                .hourly_cost
                .as_ref()
                .ok()
                .map(|hourly| hourly.per_hour().clone()),
            cost.workshop.hourly_cost.is_err() || cost.workshop.working_time.is_none(),
        ),
        CostPart::PurchasePrice => panic!("a recipe has no purchase price"),
    }
}

/// The figures of a part that differ from those its line writes, by their names.
fn part_differences(cost: &FullCost, line: &PartLine) -> Vec<String> {
    let (amount, basis, rate, incomplete) = part_of(cost, line.part);
    let mut differences = Vec::new();
    if line.batch
        != (Bounded {
            value: amount.clone(),
            bound: bound_of(incomplete),
        })
    {
        differences.push(format!("batch {} ({:?})", amount.euros(), line.part));
    }
    let per_unit = cost.per_unit_of(&amount);
    if per_unit.amount().rounded_to_cents() != line.per_unit.value.rounded_to_cents()
        || line.per_unit.bound != bound_of(incomplete)
    {
        differences.push(format!(
            "per unit {} ({:?})",
            shown(per_unit.amount()),
            line.part
        ));
    }
    if line.basis.as_ref().map(|basis| basis.value.clone()) != basis {
        differences.push(format!("basis ({:?})", line.part));
    }
    if line.rate.as_ref().map(|rate| rate.amount.clone()) != rate {
        differences.push(format!("rate ({:?})", line.part));
    }
    differences
}

fn total_differences(
    name: &str,
    total: &FullCostTotal,
    batch: &Bounded<Amount>,
    per_unit: &Bounded<PerUnit>,
) -> Vec<String> {
    let bound = bound_of(!total.is_complete());
    let mut differences = Vec::new();
    if *batch
        != (Bounded {
            value: total.batch.clone(),
            bound,
        })
    {
        differences.push(format!("{name}: batch {}", total.batch.euros()));
    }
    if total.per_unit.unit() != per_unit.value.unit
        || total.per_unit.amount().rounded_to_cents() != per_unit.value.amount.rounded_to_cents()
        || per_unit.bound != bound
    {
        differences.push(format!(
            "{name}: per unit {}",
            shown(total.per_unit.amount())
        ));
    }
    differences
}

/// Holds that a full cost, computed on the set's today, has every figure its reference case
/// writes: each line of its working time and of its energy, each part, what is missing, and the
/// totals with and without labour. `recipes` are those it was computed from, for the yields of its
/// bases.
#[track_caller]
pub fn assert_costs_as_the_case_writes(
    cost: &FullCost,
    case: &FullCostCase,
    recipes: &[RecipeToCost],
) {
    let yields: HashMap<RecipeId, Quantity> = recipes
        .iter()
        .map(|recipe| (recipe.id, recipe.r#yield.clone()))
        .collect();
    let price = cost
        .energy
        .price
        .as_ref()
        .map_or_else(Amount::zero, |price| price.amount().clone());
    let mut energies = Vec::new();
    energy_rows(
        &case.product,
        None,
        &cost.energy.energy,
        None,
        &price,
        &yields,
        &mut energies,
    );
    assert_eq!(
        time_rows(&case.product, &cost.labour.working_time, &yields),
        time_rows_of_the_case(case),
        "the working time of {}",
        case.product
    );
    assert_eq!(
        energies,
        energy_rows_of_the_case(case),
        "the energy of {}",
        case.product
    );
    assert_eq!(
        missing_rows(&cost.total(CountedParts::ALL)),
        missing_rows_of_the_case(case),
        "what {} misses",
        case.product
    );
    let mut differences: Vec<String> = case
        .parts
        .iter()
        .flat_map(|line| part_differences(cost, line))
        .collect();
    differences.extend(total_differences(
        "with labour",
        &cost.total(CountedParts::ALL),
        &case.batch,
        &case.per_unit,
    ));
    differences.extend(total_differences(
        "without labour",
        &cost.total(CountedParts::ALL.without_labour()),
        &case.batch_without_labour,
        &case.per_unit_without_labour,
    ));
    assert!(
        differences.is_empty(),
        "the full cost of {} differs from the file in: {}",
        case.product,
        differences.join(", ")
    );
}
