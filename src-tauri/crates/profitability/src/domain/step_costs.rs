//! What the steps of one recipe cost at the values of a day, as the page of the recipe says them
//! (CPT-11.10): each step's labour, its working time at the target hourly rate, and its energy,
//! the kWh of its appliance at the price of the kWh, or its appliance a name without an appliance,
//! whose energy is not counted; and the totals the heading of the steps says, the working time with
//! its labour, each appliance with its time and its energy, in the order the steps first use them,
//! and the time of the names without an appliance. And the energy of a step for an appliance not
//! yet created, from a power, a utilisation and a time. Only the steps of the recipe itself, never
//! what its bases bring: the full cost carries those. Pure: the steps, the rate and the price are
//! given.

use comptoir_kernel::{Amount, Duration, Ratio, Refusal};

use super::appliance::{
    Appliance, ApplianceOutcome, FULL_UTILISATION_PERCENT, power_and_utilisation,
};
use super::counted_parts::CountedParts;
use super::energy_cost::kwh_of_a_power;
use super::kwh_price::KwhPrice;
use super::labour_cost::{ApplianceOfAStepToCost, StepToCost};
use super::work_settings::{MissingWorkSetting, TargetHourlyRate};

/// The minutes of an hour, which a rate is given for.
const MINUTES_IN_AN_HOUR: i32 = 60;

/// An amount valued at a setting of the venue on a day, exact, or that setting missing that day.
pub type Valued = Result<Amount, MissingWorkSetting>;

/// An appliance of the venue used for a time: the kWh it draws then, and their cost at the price
/// of the kWh, or that price missing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplianceUse {
    pub appliance: Appliance,
    pub time: Duration,
    pub kwh: Ratio,
    pub cost: Valued,
}

/// The energy of a step that uses an appliance: of an appliance of the venue, or of a name without
/// an appliance, whose energy is not counted, with the time of the step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnergyOfAStep {
    OfAnAppliance(Box<ApplianceUse>),
    NameWithoutAnAppliance { name: String, time: Duration },
}

/// What one step costs: its labour, none without a working time or with labour left out, and its
/// energy, none without an appliance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CostOfAStep {
    pub labour: Option<Valued>,
    pub energy: Option<EnergyOfAStep>,
}

/// What the steps of a recipe cost, each in their order, and their totals: the working time and
/// its labour, none without a working time or with labour left out; each appliance of the venue
/// with its time and its energy, in the order the steps first use it; the time of the names
/// without an appliance, whatever the name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CostsOfTheSteps {
    pub steps: Vec<CostOfAStep>,
    pub working_time: Duration,
    pub labour: Option<Valued>,
    pub appliances: Vec<ApplianceUse>,
    pub without_an_appliance: Duration,
}

/// A working time at the rate of a day: the minutes in hours times the rate, exact.
fn labour_of(time: Duration, rate: Result<&TargetHourlyRate, MissingWorkSetting>) -> Valued {
    rate.map(|rate| {
        rate.amount()
            .times(&Ratio::of(time.minutes(), MINUTES_IN_AN_HOUR))
    })
}

/// The kWh at the price of a day, exact.
fn energy_of(kwh: &Ratio, price: Result<&KwhPrice, MissingWorkSetting>) -> Valued {
    price.map(|price| price.amount().times(kwh))
}

/// What the steps of one recipe cost at the target hourly rate and the price of the kWh of a day,
/// each missing that day or given, the labour of each step and of the whole only when labour is
/// counted; the energy is given counted or not, the page saying when it is not.
pub fn costs_of_the_steps(
    steps: &[StepToCost],
    rate: Result<&TargetHourlyRate, MissingWorkSetting>,
    price: Result<&KwhPrice, MissingWorkSetting>,
    counted: CountedParts,
) -> CostsOfTheSteps {
    let mut working_time = Duration::ZERO;
    let mut without_an_appliance = Duration::ZERO;
    let mut appliances: Vec<(Appliance, Duration, Ratio)> = Vec::new();
    let costs = steps
        .iter()
        .map(|step| {
            let labour_of_the_step = step
                .working_time
                .filter(|_| counted.labour)
                .map(|time| labour_of(time, rate));
            if let Some(time) = step.working_time {
                working_time = working_time.plus(time);
            }
            let energy = step.appliance.as_ref().map(|used| match &used.appliance {
                ApplianceOfAStepToCost::Appliance(appliance) => {
                    let kwh = kwh_of_a_power(appliance.power(), appliance.utilisation(), used.time);
                    match appliances
                        .iter_mut()
                        .find(|(kept, _, _)| kept.id() == appliance.id())
                    {
                        Some((_, time, total)) => {
                            *time = time.plus(used.time);
                            *total = total.plus(&kwh);
                        }
                        None => appliances.push((appliance.clone(), used.time, kwh.clone())),
                    }
                    EnergyOfAStep::OfAnAppliance(Box::new(ApplianceUse {
                        appliance: appliance.clone(),
                        time: used.time,
                        cost: energy_of(&kwh, price),
                        kwh,
                    }))
                }
                ApplianceOfAStepToCost::NameWithoutAnAppliance(name) => {
                    without_an_appliance = without_an_appliance.plus(used.time);
                    EnergyOfAStep::NameWithoutAnAppliance {
                        name: name.clone(),
                        time: used.time,
                    }
                }
            });
            CostOfAStep {
                labour: labour_of_the_step,
                energy,
            }
        })
        .collect();
    let labour =
        (counted.labour && working_time.minutes() > 0).then(|| labour_of(working_time, rate));
    CostsOfTheSteps {
        steps: costs,
        working_time,
        labour,
        appliances: appliances
            .into_iter()
            .map(|(appliance, time, kwh)| ApplianceUse {
                appliance,
                time,
                cost: energy_of(&kwh, price),
                kwh,
            })
            .collect(),
        without_an_appliance,
    }
}

/// The energy of a step for an appliance not yet created: its power and its utilisation as the
/// appliance would hold them, the time of the step, the kWh drawn and their cost at the price of
/// the kWh, or that price missing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnergyOfAnApplianceToCreate {
    pub power: Ratio,
    pub utilisation: Ratio,
    pub time: Duration,
    pub kwh: Ratio,
    pub cost: Valued,
}

/// The energy of a step of `time` for an appliance not yet created of `power` kW used at
/// `utilisation` percent, 100 % when none is given; refused as an appliance's power and
/// utilisation are, the power first, so that nothing is computed of an appliance the venue could
/// not create.
pub fn energy_of_an_appliance_to_create(
    power: Ratio,
    utilisation: Option<Ratio>,
    time: Duration,
    price: Result<&KwhPrice, MissingWorkSetting>,
) -> Result<EnergyOfAnApplianceToCreate, Refusal<ApplianceOutcome>> {
    let utilisation = utilisation.unwrap_or_else(|| Ratio::of(FULL_UTILISATION_PERCENT, 1));
    let (power, utilisation) = power_and_utilisation(power, utilisation)?;
    let kwh = kwh_of_a_power(&power, &utilisation, time);
    Ok(EnergyOfAnApplianceToCreate {
        cost: energy_of(&kwh, price),
        power,
        utilisation,
        time,
        kwh,
    })
}
