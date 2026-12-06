//! The energy of a recipe and its cost: the energy of each step that uses an appliance of the
//! venue, its rated power times the time it is used times its utilisation, in kWh (Q-304, Q-107);
//! the energy of the reference batch of a recipe, its own steps plus, for each recipe it contains,
//! that recipe's energy pro rata of what it takes of its batch, through every level, exact, with
//! what comes from each base (Q-1003); and that energy at the price of the kWh (Q-1001), or what
//! makes it incomplete: a step whose appliance is a name without an appliance, which is left out
//! ("Mockups of M2"), or the price of the kWh missing. Pure: the recipes, their appliances and the
//! price are given.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use comptoir_kernel::{Amount, Duration, Ratio};

use super::RecipeId;
use super::appliance::Appliance;
use super::kwh_price::KwhPrice;
use super::labour_cost::{ApplianceOfAStepToCost, share_of_the_batch};
use super::material_cost::{ComponentToCost, CostFault, NestedRecipeToCost, RecipeToCost};
use super::work_settings::MissingWorkSetting;

/// The minutes of an hour, which a power in kW is used for to give a kWh.
const MINUTES_IN_AN_HOUR: i32 = 60;

/// A utilisation is given in percent.
const PERCENT: i32 = 100;

/// The energy of a step that uses an appliance of the venue: the appliance, the time it is used
/// and the kWh it draws, its rated power times that time in hours times its utilisation, exact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepEnergy {
    /// The number of the step in its recipe, from 1.
    pub number: u32,
    pub appliance: Appliance,
    pub time: Duration,
    pub kwh: Ratio,
}

/// A step whose appliance is a name without an appliance: its energy is not known, so it is left
/// out and the cost is incomplete, naming the recipe, the step and the name.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct StepWithoutAnAppliance {
    pub recipe_id: RecipeId,
    /// The name of the recipe of the step.
    pub recipe_name: String,
    /// The number of the step in its recipe, from 1.
    pub number: u32,
    /// The name of the appliance as it is written, which matches no appliance of the venue.
    pub name: String,
}

/// What a recipe brings of its energy to a recipe that contains it: the energy of its batch times
/// what the recipe takes of that batch, the quantity used over its yield.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnergyFromABase {
    /// The component that holds the base.
    pub component: NestedRecipeToCost,
    /// The name of the base.
    pub name: String,
    /// What the recipe takes of the batch of the base: the quantity used over its yield, exact.
    pub share_of_its_batch: Ratio,
    /// The kWh the base brings, exact: its energy times the share of its batch.
    pub kwh: Ratio,
    /// The energy of the batch of the base, the one the energies of the recipes given hold.
    pub base: Arc<Energy>,
}

/// The energy of the reference batch of a recipe, in kWh, exact and never rounded: the energy of
/// each of its own steps that uses an appliance of the venue, and what each recipe it contains
/// brings, one per component holding a recipe, in their order; and the steps left out, its own and
/// those of every recipe below it, whose appliance is a name without an appliance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Energy {
    pub recipe_id: RecipeId,
    /// The energy of each of its own steps that uses an appliance, in their order.
    pub steps: Vec<StepEnergy>,
    /// What each recipe it contains brings, in the order of its components.
    pub from_bases: Vec<EnergyFromABase>,
    /// The energy of the batch, in kWh: its own steps and what its bases bring.
    pub kwh: Ratio,
    /// The steps left out, its own in their order, then those of its bases in the order of its
    /// components, each once however many components lead to it.
    pub without_an_appliance: Vec<StepWithoutAnAppliance>,
}

impl Energy {
    /// The kWh of its own steps.
    pub fn own_kwh(&self) -> Ratio {
        self.steps
            .iter()
            .fold(Ratio::zero(), |sum, step| sum.plus(&step.kwh))
    }

    /// The kWh its bases bring, together.
    pub fn kwh_from_bases(&self) -> Ratio {
        self.from_bases
            .iter()
            .fold(Ratio::zero(), |sum, base| sum.plus(&base.kwh))
    }
}

/// The kWh an appliance draws for a time: its rated power in kW times the time in hours times its
/// utilisation, exact.
pub fn kwh_of(appliance: &Appliance, time: Duration) -> Ratio {
    kwh_of_a_power(appliance.power(), appliance.utilisation(), time)
}

/// The kWh a rated power in kW draws for a time at a utilisation in percent, exact.
pub(crate) fn kwh_of_a_power(power: &Ratio, utilisation: &Ratio, time: Duration) -> Ratio {
    power
        .times(&Ratio::of(time.minutes(), MINUTES_IN_AN_HOUR))
        .times(&utilisation.times(&Ratio::of(1, PERCENT)))
}

/// The energies of recipes given with every recipe they hold, each computed once.
struct Energies<'a> {
    recipes: HashMap<RecipeId, &'a RecipeToCost>,
    energies: HashMap<RecipeId, Arc<Energy>>,
    /// The recipes whose energy was started: met again before it is known, they hold themselves.
    started: HashSet<RecipeId>,
}

impl<'a> Energies<'a> {
    fn new(recipes: &'a [RecipeToCost]) -> Self {
        Self {
            recipes: recipes.iter().map(|recipe| (recipe.id, recipe)).collect(),
            energies: HashMap::new(),
            started: HashSet::new(),
        }
    }

    fn energy_of(&mut self, recipe: &RecipeToCost) -> Result<Arc<Energy>, CostFault> {
        if let Some(known) = self.energies.get(&recipe.id) {
            return Ok(Arc::clone(known));
        }
        if !self.started.insert(recipe.id) {
            return Err(CostFault::Cycle { recipe: recipe.id });
        }
        let mut steps = Vec::new();
        let mut without_an_appliance = Vec::new();
        for (number, step) in (1..).zip(&recipe.steps) {
            let Some(used) = &step.appliance else {
                continue;
            };
            match &used.appliance {
                ApplianceOfAStepToCost::Appliance(appliance) => steps.push(StepEnergy {
                    number,
                    appliance: appliance.clone(),
                    time: used.time,
                    kwh: kwh_of(appliance, used.time),
                }),
                ApplianceOfAStepToCost::NameWithoutAnAppliance(name) => {
                    without_an_appliance.push(StepWithoutAnAppliance {
                        recipe_id: recipe.id,
                        recipe_name: recipe.name.clone(),
                        number,
                        name: name.clone(),
                    });
                }
            }
        }
        let mut from_bases = Vec::new();
        for component in &recipe.components {
            if let ComponentToCost::Recipe(component) = component {
                from_bases.push(self.brought_by(recipe, component)?);
            }
        }
        for base in &from_bases {
            for left_out in &base.base.without_an_appliance {
                if !without_an_appliance.contains(left_out) {
                    without_an_appliance.push(left_out.clone());
                }
            }
        }
        let own = steps
            .iter()
            .fold(Ratio::zero(), |sum, step| sum.plus(&step.kwh));
        let kwh = from_bases.iter().fold(own, |sum, base| sum.plus(&base.kwh));
        let energy = Arc::new(Energy {
            recipe_id: recipe.id,
            steps,
            from_bases,
            kwh,
            without_an_appliance,
        });
        self.energies.insert(recipe.id, Arc::clone(&energy));
        Ok(energy)
    }

    fn brought_by(
        &mut self,
        recipe: &RecipeToCost,
        component: &NestedRecipeToCost,
    ) -> Result<EnergyFromABase, CostFault> {
        let nested = *self
            .recipes
            .get(&component.recipe_id)
            .ok_or(CostFault::RecipeNotGiven {
                recipe: recipe.id,
                nested: component.recipe_id,
            })?;
        let base = self.energy_of(nested)?;
        let share_of_its_batch = share_of_the_batch(recipe, component, nested)?;
        Ok(EnergyFromABase {
            component: component.clone(),
            name: nested.name.clone(),
            kwh: base.kwh.times(&share_of_its_batch),
            share_of_its_batch,
            base,
        })
    }
}

/// The energy of each recipe given, in their order: the energy of each of its own steps that uses
/// an appliance of the venue plus, for each component holding a recipe, that recipe's energy times
/// the quantity used over its yield, through every level, exact. Every recipe a recipe nests is
/// given among the recipes, as the expanded read of Recipes gives them, and is computed once
/// however many recipes hold it. The faults are those of the working time (`working_times_of`).
pub fn energies_of(recipes: &[RecipeToCost]) -> Result<Vec<Arc<Energy>>, CostFault> {
    let mut energies = Energies::new(recipes);
    recipes
        .iter()
        .map(|recipe| energies.energy_of(recipe))
        .collect()
}

/// What makes the energy cost of a recipe incomplete.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EnergyCause {
    /// A step of the recipe or of a recipe below it uses a name without an appliance: its energy
    /// is left out.
    NameWithoutAnAppliance(StepWithoutAnAppliance),
    /// The price of the kWh is missing on the day.
    MissingSetting(MissingWorkSetting),
}

impl EnergyCause {
    /// What a person reads of it, naming the recipe, the step and the name, or the setting and
    /// its day.
    pub fn message(&self) -> String {
        match self {
            Self::NameWithoutAnAppliance(step) => format!(
                "step {} of {} uses \"{}\", which is no appliance of the venue: create it or link \
                 the name to one, so that its energy counts",
                step.number, step.recipe_name, step.name
            ),
            Self::MissingSetting(missing) => missing.message(),
        }
    }
}

/// The energy cost of the reference batch of a recipe: its energy at the price of the kWh, exact
/// and never rounded, and what makes it incomplete, nothing when it is complete.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnergyCost {
    pub energy: Arc<Energy>,
    /// The price the energy is valued at; none when it is missing.
    pub price: Option<KwhPrice>,
    /// The energy in kWh times the price, the steps left out not counted; zero without a price.
    pub amount: Amount,
    /// What makes it incomplete, in this order: the steps left out, then the setting missing.
    pub missing: Vec<EnergyCause>,
}

impl EnergyCost {
    /// Whether nothing is missing.
    pub fn is_complete(&self) -> bool {
        self.missing.is_empty()
    }

    /// The cost of an energy at the price of this cost, exact: of a step or of what a base brings,
    /// for example. Zero without a price.
    pub fn of_kwh(&self, kwh: &Ratio) -> Amount {
        self.price
            .as_ref()
            .map_or_else(Amount::zero, |price| price.amount().times(kwh))
    }
}

/// The energy cost of an energy at the price of the kWh of a day, or that price missing that day:
/// the kWh times the price, exact. Incomplete when a step of the recipe or of a recipe below it
/// uses a name without an appliance, that step left out, and when the price is missing, 0,00 €
/// then.
pub fn energy_cost_of(
    energy: Arc<Energy>,
    price: Result<&KwhPrice, MissingWorkSetting>,
) -> EnergyCost {
    let mut missing: Vec<EnergyCause> = energy
        .without_an_appliance
        .iter()
        .cloned()
        .map(EnergyCause::NameWithoutAnAppliance)
        .collect();
    let price = match price {
        Ok(price) => Some(price.clone()),
        Err(setting) => {
            missing.push(EnergyCause::MissingSetting(setting));
            None
        }
    };
    let amount = price
        .as_ref()
        .map_or_else(Amount::zero, |price| price.amount().times(&energy.kwh));
    EnergyCost {
        energy,
        price,
        amount,
        missing,
    }
}
