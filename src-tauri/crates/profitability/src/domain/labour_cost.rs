//! The working time of a recipe and its labour cost: the working time of its reference batch, its
//! own steps plus, for each recipe it contains, that recipe's working time pro rata of what it
//! takes of its batch, through every level, exact, with what comes from each base (Q-305, Q-1003);
//! and that time at the target hourly rate (Q-304), or what makes it incomplete: no working time at
//! all (Q-1008), or the rate missing while labour is included (Q-1106). Pure: the recipes and the
//! rate are given.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use comptoir_kernel::{Amount, Duration, Ratio};

use super::RecipeId;
use super::appliance::Appliance;
use super::material_cost::{ComponentToCost, CostFault, NestedRecipeToCost, RecipeToCost};
use super::work_settings::{MissingWorkSetting, TargetHourlyRate};

/// The minutes of an hour, which a rate is given for.
const MINUTES_IN_AN_HOUR: i32 = 60;

/// The appliance of a step, as Recipes holds it: an appliance of the venue, with its power and its
/// utilisation as Profitability keeps them, or a name that matches none (a name without an
/// appliance).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplianceOfAStepToCost {
    Appliance(Appliance),
    NameWithoutAnAppliance(String),
}

/// The appliance a step uses, with the time it is used for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepApplianceToCost {
    pub appliance: ApplianceOfAStepToCost,
    pub time: Duration,
}

/// The times of a step of a recipe to cost, each optional: its working time, which gives labour
/// and the share of the workshop, and its appliance with its time, which gives energy. Its resting
/// time costs nothing, so it is not given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepToCost {
    pub working_time: Option<Duration>,
    pub appliance: Option<StepApplianceToCost>,
}

/// What a recipe brings of its working time to a recipe that contains it: the working time of its
/// batch times what the recipe takes of that batch, the quantity used over its yield.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeFromABase {
    /// The component that holds the base.
    pub component: NestedRecipeToCost,
    /// The name of the base, as the page says where a minute comes from.
    pub name: String,
    /// What the recipe takes of the batch of the base: the quantity used over its yield, exact.
    pub share_of_its_batch: Ratio,
    /// The minutes the base brings, exact: its working time times the share of its batch.
    pub minutes: Ratio,
    /// The working time of the batch of the base, the one the working times of the recipes given
    /// hold.
    pub base: Arc<WorkingTime>,
}

impl TimeFromABase {
    /// The minutes the steps of the base bring themselves, at the share of its batch the recipe
    /// takes.
    pub fn own_minutes(&self) -> Ratio {
        self.base.own_minutes().times(&self.share_of_its_batch)
    }

    /// What comes of its minutes from each recipe the base contains, at the share the recipe takes
    /// of each batch through the base, in the order of the components of the base: the crème
    /// pâtissière of a crème citron, for example, as a tart holding that crème citron carries it.
    pub fn from_its_bases(&self) -> Vec<TimeFromABase> {
        self.base
            .from_bases
            .iter()
            .map(|below| TimeFromABase {
                share_of_its_batch: below.share_of_its_batch.times(&self.share_of_its_batch),
                minutes: below.minutes.times(&self.share_of_its_batch),
                ..below.clone()
            })
            .collect()
    }
}

/// The working time of the reference batch of a recipe, exact and never rounded, in minutes: the
/// working times of its own steps, a step without one counting for nothing, and what each recipe it
/// contains brings, one per component holding a recipe, in their order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkingTime {
    pub recipe_id: RecipeId,
    /// The sum of the working times of its own steps.
    pub own: Duration,
    /// What each recipe it contains brings, in the order of its components.
    pub from_bases: Vec<TimeFromABase>,
    /// The working time of the batch, in minutes: its own and what its bases bring.
    pub minutes: Ratio,
}

impl WorkingTime {
    /// The minutes of its own steps, as a ratio.
    pub fn own_minutes(&self) -> Ratio {
        Ratio::from(self.own.minutes())
    }

    /// The minutes its bases bring, together.
    pub fn minutes_from_bases(&self) -> Ratio {
        self.from_bases
            .iter()
            .fold(Ratio::zero(), |sum, base| sum.plus(&base.minutes))
    }

    /// Whether the recipe has no working time at all, of its steps nor of its bases.
    pub fn is_none(&self) -> bool {
        self.minutes.is_zero()
    }
}

/// What the share of the batch of a nested recipe is: the quantity used, in the unit of the yield,
/// over the yield.
pub(super) fn share_of_the_batch(
    recipe: &RecipeToCost,
    component: &NestedRecipeToCost,
    nested: &RecipeToCost,
) -> Result<Ratio, CostFault> {
    let used = component
        .quantity
        .in_unit(nested.r#yield.unit(), None)
        .map_err(|_| CostFault::NestedQuantityOfAnotherDimension {
            recipe: recipe.id,
            nested: nested.id,
        })?;
    used.value()
        .divided_by(nested.r#yield.value())
        .map_err(|_| CostFault::YieldNotAboveZero { recipe: nested.id })
}

/// The working times of recipes given with every recipe they hold, each computed once.
struct WorkingTimes<'a> {
    recipes: HashMap<RecipeId, &'a RecipeToCost>,
    times: HashMap<RecipeId, Arc<WorkingTime>>,
    /// The recipes whose time was started: met again before their time is known, they hold
    /// themselves.
    started: HashSet<RecipeId>,
}

impl<'a> WorkingTimes<'a> {
    fn new(recipes: &'a [RecipeToCost]) -> Self {
        Self {
            recipes: recipes.iter().map(|recipe| (recipe.id, recipe)).collect(),
            times: HashMap::new(),
            started: HashSet::new(),
        }
    }

    fn time_of(&mut self, recipe: &RecipeToCost) -> Result<Arc<WorkingTime>, CostFault> {
        if let Some(known) = self.times.get(&recipe.id) {
            return Ok(Arc::clone(known));
        }
        if !self.started.insert(recipe.id) {
            return Err(CostFault::Cycle { recipe: recipe.id });
        }
        let own = recipe
            .steps
            .iter()
            .filter_map(|step| step.working_time)
            .fold(Duration::ZERO, |sum, time| sum.plus(time));
        let mut from_bases = Vec::new();
        for component in &recipe.components {
            if let ComponentToCost::Recipe(component) = component {
                from_bases.push(self.brought_by(recipe, component)?);
            }
        }
        let minutes = from_bases
            .iter()
            .fold(Ratio::from(own.minutes()), |sum, base| {
                sum.plus(&base.minutes)
            });
        let time = Arc::new(WorkingTime {
            recipe_id: recipe.id,
            own,
            from_bases,
            minutes,
        });
        self.times.insert(recipe.id, Arc::clone(&time));
        Ok(time)
    }

    fn brought_by(
        &mut self,
        recipe: &RecipeToCost,
        component: &NestedRecipeToCost,
    ) -> Result<TimeFromABase, CostFault> {
        let nested = *self
            .recipes
            .get(&component.recipe_id)
            .ok_or(CostFault::RecipeNotGiven {
                recipe: recipe.id,
                nested: component.recipe_id,
            })?;
        let base = self.time_of(nested)?;
        let share_of_its_batch = share_of_the_batch(recipe, component, nested)?;
        Ok(TimeFromABase {
            component: component.clone(),
            name: nested.name.clone(),
            minutes: base.minutes.times(&share_of_its_batch),
            share_of_its_batch,
            base,
        })
    }
}

/// The working time of each recipe given, in their order: the working times of its own steps plus,
/// for each component holding a recipe, that recipe's working time times the quantity used over its
/// yield, through every level, exact. Every recipe a recipe nests is given among the recipes, as
/// the expanded read of Recipes gives them, and is computed once however many recipes hold it. A
/// fault, as for the material cost, when a recipe a recipe holds is not given, when the recipes
/// hold one another, when the quantity of a nested recipe is not of the dimension of its yield, or
/// when a yield is not above zero, which Recipes never reads.
pub fn working_times_of(recipes: &[RecipeToCost]) -> Result<Vec<Arc<WorkingTime>>, CostFault> {
    let mut times = WorkingTimes::new(recipes);
    recipes.iter().map(|recipe| times.time_of(recipe)).collect()
}

/// Whether the cost counts labour: the labour switch (Q-1006).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Labour {
    Included,
    LeftOut,
}

/// What makes the labour cost of a recipe incomplete.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LabourCause {
    /// `no_working_time`: the recipe has no working time at all, of its steps nor of its bases
    /// (Q-1008), whether labour is included or not, since the share of the workshop is carried by
    /// the same time.
    NoWorkingTime,
    /// A setting the labour needs is missing on the day: the target hourly rate, a cause only when
    /// labour is included (Q-1106).
    MissingSetting(MissingWorkSetting),
}

/// The message of a recipe without any working time.
pub const NO_WORKING_TIME_MESSAGE: &str =
    "the recipe has no working time: type the working time of its steps, such as 15 min";

impl LabourCause {
    /// What a person reads of it, naming the setting and its day when one is missing.
    pub fn message(&self) -> String {
        match self {
            Self::NoWorkingTime => NO_WORKING_TIME_MESSAGE.to_string(),
            Self::MissingSetting(missing) => missing.message(),
        }
    }
}

/// The labour cost of the reference batch of a recipe: its working time at the target hourly
/// rate, exact and never rounded, and what makes it incomplete, nothing when it is complete.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LabourCost {
    pub working_time: Arc<WorkingTime>,
    /// Whether the cost counts labour.
    pub labour: Labour,
    /// The rate the time is valued at; none when it is missing or labour is left out.
    pub rate: Option<TargetHourlyRate>,
    /// The working time in hours times the rate; zero without a rate or without labour.
    pub amount: Amount,
    /// What makes it incomplete, in this order: no working time, then the setting missing.
    pub missing: Vec<LabourCause>,
}

impl LabourCost {
    /// Whether nothing is missing.
    pub fn is_complete(&self) -> bool {
        self.missing.is_empty()
    }
}

/// The labour cost of a working time at the target hourly rate of a day, or that rate missing that
/// day: the time in hours times the rate, exact. Incomplete when the recipe has no working time at
/// all, 0,00 € then, and when the rate is missing while labour is included, 0,00 € too. With labour
/// left out, nothing is valued and the rate is no cause.
pub fn labour_cost_of(
    working_time: Arc<WorkingTime>,
    rate: Result<&TargetHourlyRate, MissingWorkSetting>,
    labour: Labour,
) -> LabourCost {
    let mut missing = Vec::new();
    if working_time.is_none() {
        missing.push(LabourCause::NoWorkingTime);
    }
    let rate = match (labour, rate) {
        (Labour::LeftOut, _) => None,
        (Labour::Included, Ok(rate)) => Some(rate.clone()),
        (Labour::Included, Err(setting)) => {
            missing.push(LabourCause::MissingSetting(setting));
            None
        }
    };
    let amount = rate.as_ref().map_or_else(Amount::zero, |rate| {
        rate.amount()
            .times(&working_time.minutes)
            .times(&Ratio::of(1, MINUTES_IN_AN_HOUR))
    });
    LabourCost {
        working_time,
        labour,
        rate,
        amount,
        missing,
    }
}
