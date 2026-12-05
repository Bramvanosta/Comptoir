use super::appliance::{Appliance, ApplianceId};
use super::step::{ApplianceOfAStep, Step};
use comptoir_kernel::{Duration, Name};

/// The time of one appliance over the steps of a recipe: an appliance of the venue under the name
/// it has now, or a name without an appliance as first written. Equal to another when its
/// appliance is, its name as written, and its time.
#[derive(Debug, Clone)]
pub struct ApplianceTotal {
    pub appliance: Name,
    /// The appliance of the venue, by its identifier; none for a name without an appliance.
    pub appliance_id: Option<ApplianceId>,
    pub time: Duration,
}

impl PartialEq for ApplianceTotal {
    fn eq(&self, other: &Self) -> bool {
        self.appliance.value() == other.appliance.value()
            && self.appliance_id == other.appliance_id
            && self.time == other.time
    }
}

impl Eq for ApplianceTotal {}

/// The totals of the steps of a recipe: the working time, the time of each appliance and the
/// resting time, each exact, in whole minutes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepTotals {
    pub working_time: Duration,
    /// One per appliance, in the order it is first met among the steps.
    pub appliance_times: Vec<ApplianceTotal>,
    pub resting_time: Duration,
}

fn sum(times: impl Iterator<Item = Option<Duration>>) -> Duration {
    times
        .flatten()
        .fold(Duration::ZERO, |total, time| total.plus(time))
}

/// Whether a total gathers the times of the appliance of a step: the same appliance of the venue,
/// or, for a name without an appliance, the same name folded as names are.
fn gathers(total: &ApplianceTotal, appliance: &ApplianceOfAStep) -> bool {
    match appliance {
        ApplianceOfAStep::Appliance(id) => total.appliance_id == Some(*id),
        ApplianceOfAStep::NameWithoutAnAppliance(name) => {
            total.appliance_id.is_none() && total.appliance.is_same_as(name)
        }
    }
}

/// The totals of steps, given in their order: the sum of their working times, the sum of the
/// times of each appliance, and the sum of their resting times. The times of an appliance of the
/// venue are grouped under the name it has now, read among `appliances`, the appliances the port
/// answered for the steps; those of a name without an appliance are grouped by the name folded as
/// names are, so "Four exemple" and "four EXEMPLE" are one, answered as the first step that uses
/// it writes it, apart from any appliance of the venue. A recipe without a step, or whose steps
/// have no time, has totals of zero and no appliance.
///
/// # Panics
///
/// When a step uses an appliance that is not among `appliances` (`ApplianceOfAStep::name_among`).
pub fn step_totals_of(steps: &[Step], appliances: &[Appliance]) -> StepTotals {
    let mut appliance_times: Vec<ApplianceTotal> = Vec::new();
    for used in steps.iter().filter_map(Step::appliance) {
        match appliance_times
            .iter_mut()
            .find(|kept| gathers(kept, &used.appliance))
        {
            Some(kept) => kept.time = kept.time.plus(used.time),
            None => appliance_times.push(ApplianceTotal {
                appliance: used.appliance.name_among(appliances).clone(),
                appliance_id: used.appliance.appliance_id(),
                time: used.time,
            }),
        }
    }
    StepTotals {
        working_time: sum(steps.iter().map(Step::working_time)),
        appliance_times,
        resting_time: sum(steps.iter().map(Step::resting_time)),
    }
}
