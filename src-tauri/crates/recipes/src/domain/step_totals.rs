use super::step::Step;
use comptoir_kernel::{Duration, Name};

/// The time of one appliance over the steps of a recipe, under its name as first written.
/// Equal to another when its name is, as written, and its time.
#[derive(Debug, Clone)]
pub struct ApplianceTotal {
    pub appliance: Name,
    pub time: Duration,
}

impl PartialEq for ApplianceTotal {
    fn eq(&self, other: &Self) -> bool {
        self.appliance.value() == other.appliance.value() && self.time == other.time
    }
}

impl Eq for ApplianceTotal {}

/// The totals of the steps of a recipe: the working time, the time of each appliance and the
/// resting time, each exact, in whole minutes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepTotals {
    pub working_time: Duration,
    /// One per appliance, in the order its name is first met among the steps.
    pub appliance_times: Vec<ApplianceTotal>,
    pub resting_time: Duration,
}

fn sum(times: impl Iterator<Item = Option<Duration>>) -> Duration {
    times
        .flatten()
        .fold(Duration::ZERO, |total, time| total.plus(time))
}

/// The totals of steps, given in their order: the sum of their working times, the sum of the
/// times of each appliance, and the sum of their resting times. The times of one appliance are
/// grouped by its name folded as names are, so "Four exemple" and "four EXEMPLE" are one
/// appliance, answered under the name as the first step that uses it writes it. A recipe without a
/// step, or whose steps have no time, has totals of zero and no appliance.
pub fn step_totals_of(steps: &[Step]) -> StepTotals {
    let mut appliance_times: Vec<ApplianceTotal> = Vec::new();
    for appliance in steps.iter().filter_map(Step::appliance) {
        match appliance_times
            .iter_mut()
            .find(|kept| kept.appliance.is_same_as(&appliance.name))
        {
            Some(kept) => kept.time = kept.time.plus(appliance.time),
            None => appliance_times.push(ApplianceTotal {
                appliance: appliance.name.clone(),
                time: appliance.time,
            }),
        }
    }
    StepTotals {
        working_time: sum(steps.iter().map(Step::working_time)),
        appliance_times,
        resting_time: sum(steps.iter().map(Step::resting_time)),
    }
}
