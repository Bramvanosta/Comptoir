//! The full cost of a recipe before the costs of a channel, on a day: its material, its labour,
//! its energy and its share of the workshop, each with what it is made of, and the total of the
//! batch and per unit of the yield with and without labour, exact and never rounded (Q-105,
//! Q-405); the share of the workshop is the working time at the hourly cost of the workshop
//! (Q-1002), the bases included pro rata (Q-1003). What is missing gathers the causes of the four
//! parts, each with its path through the nested recipes, its step or its setting (Q-407); without
//! labour, a missing target hourly rate is no cause (Q-1106). Pure: the recipes, the articles and
//! the settings of the venue are given.

use std::sync::Arc;

use comptoir_kernel::{Amount, CalendarDay, Quantity, Ratio, UnitPrice};

use super::RecipeId;
use super::energy_cost::{
    Energy, EnergyCause, EnergyCost, StepWithoutAnAppliance, energies_of, energy_cost_of,
};
use super::fixed_charge::FixedCharge;
use super::incomplete_cost::{MissingItem, NamedToCost, PathToCost};
use super::kwh_price::KwhPrice;
use super::labour_cost::{
    Labour, LabourCause, LabourCost, WorkingTime, labour_cost_of, working_times_of,
};
use super::material_cost::{
    ArticleToCost, CostFault, MaterialCost, RecipeToCost, material_costs_of, per_unit_of,
};
use super::work_settings::{Dated, History, MissingWorkSetting, ProductionHours, TargetHourlyRate};
use super::workshop_hourly_cost::{WorkshopHourlyCost, workshop_hourly_cost_on};

/// The minutes of an hour, which an hourly cost is given for.
const MINUTES_IN_AN_HOUR: i32 = 60;

/// The settings of the venue the full cost needs, each with its history, as the venue keeps them:
/// the value of the day costed is read from each.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SettingsToCost {
    /// What the labour is valued at.
    pub target_hourly_rate: History<TargetHourlyRate>,
    /// What the hourly cost of the workshop divides the fixed charges by.
    pub production_hours: History<ProductionHours>,
    /// What the hourly cost of the workshop is made of.
    pub fixed_charges: Vec<FixedCharge>,
    /// What the energy is valued at.
    pub kwh_price: History<KwhPrice>,
}

/// The share of the workshop of the reference batch of a recipe: its working time, the same as
/// its labour's, at the hourly cost of the workshop of the day, exact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkshopShare {
    pub working_time: Arc<WorkingTime>,
    /// The hourly cost of the workshop of the day with its two parts, or the production hours
    /// missing that day.
    pub hourly_cost: Result<WorkshopHourlyCost, MissingWorkSetting>,
    /// The working time in hours times the hourly cost; zero without production hours.
    pub amount: Amount,
}

/// What makes a full cost incomplete, with where it is: the recipe through the nested recipes,
/// the step, or the setting and its day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FullCostCause {
    /// Material: an article counts for nothing, for its reason, with every path to a recipe
    /// holding it.
    Article(MissingItem),
    /// Labour and workshop: the recipe has no working time at all (Q-1008).
    NoWorkingTime,
    /// Energy: a step uses a name without an appliance, its energy left out, with every path to
    /// the recipe of the step.
    NameWithoutAnAppliance {
        step: StepWithoutAnAppliance,
        paths: Vec<PathToCost>,
    },
    /// A setting of the venue is missing on the day: the target hourly rate (labour, only when it
    /// is included), the price of the kWh (energy) or the production hours (workshop).
    MissingSetting(MissingWorkSetting),
}

/// The full cost of the batch and per unit of the yield, with labour or without it, and what it
/// misses: empty when it is complete, otherwise it is what the recipe costs at least.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FullCostTotal {
    /// The sum of the parts counted, exact.
    pub batch: Amount,
    /// The batch for the reference quantity of the yield: per kilogram, per litre or per piece.
    pub per_unit: UnitPrice,
    /// In this order: the material, the labour, the energy, then the share of the workshop.
    pub missing: Vec<FullCostCause>,
}

impl FullCostTotal {
    /// Whether nothing is missing.
    pub fn is_complete(&self) -> bool {
        self.missing.is_empty()
    }
}

/// The full cost of a recipe before the costs of a channel, on a day, exact: a screen rounds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FullCost {
    pub recipe_id: RecipeId,
    /// The day whose prices and settings it is computed with.
    pub day: CalendarDay,
    /// The reference batch the parts are those of.
    pub r#yield: Quantity,
    pub material: Arc<MaterialCost>,
    /// The working time at the target hourly rate, labour included, or the rate missing.
    pub labour: LabourCost,
    pub energy: EnergyCost,
    pub workshop: WorkshopShare,
    /// The material, the labour, the energy and the share of the workshop.
    pub with_labour: FullCostTotal,
    /// The same without its labour, the share of the workshop kept.
    pub without_labour: FullCostTotal,
}

impl FullCost {
    /// The total with labour or without it, as the labour switch says (Q-1006).
    pub fn total(&self, labour: Labour) -> &FullCostTotal {
        match labour {
            Labour::Included => &self.with_labour,
            Labour::LeftOut => &self.without_labour,
        }
    }

    /// An amount of the batch, a part for example, for the reference quantity of the yield.
    pub fn per_unit_of(&self, amount: &Amount) -> UnitPrice {
        let reference = self.r#yield.unit().reference_quantity();
        let in_reference = self
            .r#yield
            .in_unit(reference.unit(), None)
            .expect("a yield is in a unit of its own dimension");
        UnitPrice::of(amount, &in_reference).expect("a yield costed is above zero")
    }
}

/// The share of the workshop of a working time at the hourly cost of a day, or the production
/// hours missing that day, zero then.
fn workshop_share_of(
    working_time: Arc<WorkingTime>,
    hourly_cost: Result<WorkshopHourlyCost, MissingWorkSetting>,
) -> WorkshopShare {
    let amount = hourly_cost.as_ref().map_or_else(
        |_| Amount::zero(),
        |cost| {
            cost.per_hour()
                .times(&working_time.minutes)
                .times(&Ratio::of(1, MINUTES_IN_AN_HOUR))
        },
    );
    WorkshopShare {
        working_time,
        hourly_cost,
        amount,
    }
}

/// Every path from the recipe of an energy to the recipe of a step left out, both included, each
/// once, in the order of the components.
fn paths_to_the_step(
    energy: &Energy,
    named: &NamedToCost<RecipeId>,
    step: &StepWithoutAnAppliance,
) -> Vec<PathToCost> {
    if step.recipe_id == energy.recipe_id {
        return vec![vec![named.clone()]];
    }
    let mut paths: Vec<PathToCost> = Vec::new();
    for base in &energy.from_bases {
        if !base.base.without_an_appliance.contains(step) {
            continue;
        }
        let below = NamedToCost {
            id: base.base.recipe_id,
            name: base.name.clone(),
        };
        for path in paths_to_the_step(&base.base, &below, step) {
            let path: PathToCost = std::iter::once(named.clone()).chain(path).collect();
            if !paths.contains(&path) {
                paths.push(path);
            }
        }
    }
    paths
}

/// What the full cost misses, with labour or without it, in the order of the parts.
fn missing_of(
    recipe: &RecipeToCost,
    material: &MaterialCost,
    labour: &LabourCost,
    energy: &EnergyCost,
    workshop: &WorkshopShare,
    counted: Labour,
) -> Vec<FullCostCause> {
    let named = NamedToCost {
        id: recipe.id,
        name: recipe.name.clone(),
    };
    let material = material.missing.iter().cloned().map(FullCostCause::Article);
    let labour = labour.missing.iter().filter_map(|cause| match cause {
        LabourCause::NoWorkingTime => Some(FullCostCause::NoWorkingTime),
        LabourCause::MissingSetting(setting) => {
            (counted == Labour::Included).then_some(FullCostCause::MissingSetting(*setting))
        }
    });
    let energy = energy.missing.iter().map(|cause| match cause {
        EnergyCause::NameWithoutAnAppliance(step) => FullCostCause::NameWithoutAnAppliance {
            paths: paths_to_the_step(&energy.energy, &named, step),
            step: step.clone(),
        },
        EnergyCause::MissingSetting(setting) => FullCostCause::MissingSetting(*setting),
    });
    let workshop = workshop
        .hourly_cost
        .as_ref()
        .err()
        .map(|setting| FullCostCause::MissingSetting(*setting));
    material
        .chain(labour)
        .chain(energy)
        .chain(workshop)
        .collect()
}

/// The total of parts, per unit of the yield of the recipe, with what it misses.
fn total_of(
    recipe: &RecipeToCost,
    parts: &[&Amount],
    missing: Vec<FullCostCause>,
) -> Result<FullCostTotal, CostFault> {
    let batch = parts
        .iter()
        .fold(Amount::zero(), |sum, part| sum.plus(part));
    Ok(FullCostTotal {
        per_unit: per_unit_of(recipe, &batch)?,
        batch,
        missing,
    })
}

/// The full cost of each recipe given, in their order, on a day: its material at the unit prices
/// of the articles given, its working time at the target hourly rate of the day, its energy at the
/// price of the kWh of the day, and its working time again at the hourly cost of the workshop of
/// the day, each part with its bases pro rata of what the recipe takes of their batch, through
/// every level, exact. The total of the batch is the sum of the parts, with labour or without it;
/// per unit, that total over the yield. A part whose setting is missing counts zero and the cost
/// says so, as it says each article without a price and each step whose appliance is a name
/// without an appliance, with their paths. Every recipe a recipe nests is given among the
/// recipes, as the expanded read of Recipes gives them, and is computed once however many recipes
/// hold it. The faults are those of the material cost (`material_costs_of`).
pub fn full_costs_of(
    recipes: &[RecipeToCost],
    articles: &[ArticleToCost],
    settings: &SettingsToCost,
    day: &CalendarDay,
) -> Result<Vec<FullCost>, CostFault> {
    let materials = material_costs_of(recipes, articles)?;
    let times = working_times_of(recipes)?;
    let energies = energies_of(recipes)?;
    let rate = settings.target_hourly_rate.on(day).map(Dated::value);
    let kwh_price = settings.kwh_price.on(day).map(Dated::value);
    let hourly_cost =
        workshop_hourly_cost_on(&settings.fixed_charges, &settings.production_hours, day);
    recipes
        .iter()
        .zip(materials)
        .zip(times)
        .zip(energies)
        .map(|(((recipe, material), time), energy)| {
            let labour = labour_cost_of(Arc::clone(&time), rate, Labour::Included);
            let energy = energy_cost_of(energy, kwh_price);
            let workshop = workshop_share_of(time, hourly_cost.clone());
            let missing =
                |counted| missing_of(recipe, &material, &labour, &energy, &workshop, counted);
            let with_labour = total_of(
                recipe,
                &[
                    &material.total,
                    &labour.amount,
                    &energy.amount,
                    &workshop.amount,
                ],
                missing(Labour::Included),
            )?;
            let without_labour = total_of(
                recipe,
                &[&material.total, &energy.amount, &workshop.amount],
                missing(Labour::LeftOut),
            )?;
            Ok(FullCost {
                recipe_id: recipe.id,
                day: *day,
                r#yield: recipe.r#yield.clone(),
                material,
                labour,
                energy,
                workshop,
                with_labour,
                without_labour,
            })
        })
        .collect()
}
