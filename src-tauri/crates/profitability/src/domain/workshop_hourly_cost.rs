use comptoir_kernel::{Amount, CalendarDay, Ratio};

use super::fixed_charge::{FixedCharge, total_per_month_on};
use super::work_settings::{History, MissingWorkSetting, ProductionHours};

/// The hourly cost of the workshop on a day: the fixed charges of the month divided by the
/// production hours of the month, each the value of that day, exact and never rounded. Carried by
/// working time only, the same time as labour (Q-1002).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkshopHourlyCost {
    fixed_charges_per_month: Amount,
    production_hours_per_month: Ratio,
    per_hour: Amount,
}

impl WorkshopHourlyCost {
    /// The hourly cost of fixed charges per month over production hours, whose hours of a month
    /// are above zero, so the division always has an answer.
    pub fn of(fixed_charges_per_month: Amount, production_hours: &ProductionHours) -> Self {
        let production_hours_per_month = production_hours.hours_of_a_month();
        let per_hour = fixed_charges_per_month
            .divided_by(&production_hours_per_month)
            .expect("the production hours of a month are above zero");
        Self {
            fixed_charges_per_month,
            production_hours_per_month,
            per_hour,
        }
    }

    /// The fixed charges per month of the day, the first part.
    pub fn fixed_charges_per_month(&self) -> &Amount {
        &self.fixed_charges_per_month
    }

    /// The production hours of the month of the day, the second part.
    pub fn production_hours_per_month(&self) -> &Ratio {
        &self.production_hours_per_month
    }

    /// What an hour of work carries of the workshop, exact.
    pub fn per_hour(&self) -> &Amount {
        &self.per_hour
    }
}

/// The hourly cost of the workshop on a day, from the charges and the production hours of that
/// day, or the production hours missing that day. Without a fixed charge, or with charges whose
/// first amount comes later, it is zero per hour.
pub fn workshop_hourly_cost_on(
    charges: &[FixedCharge],
    production_hours: &History<ProductionHours>,
    day: &CalendarDay,
) -> Result<WorkshopHourlyCost, MissingWorkSetting> {
    let hours = production_hours.on(day)?;
    Ok(WorkshopHourlyCost::of(
        total_per_month_on(charges, day),
        hours.value(),
    ))
}
