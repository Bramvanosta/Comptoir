//! The use case of the hourly cost of the workshop: read on a day, or today at the venue, through
//! the ports of the fixed charges and of the settings of the work.

use comptoir_kernel::{CalendarDay, StationTime};

use super::fixed_charge_ports::FixedChargeReading;
use super::work_setting_ports::WorkSettingReading;
use crate::domain::work_settings::MissingWorkSetting;
use crate::domain::workshop_hourly_cost::{WorkshopHourlyCost, workshop_hourly_cost_on};

/// What reading the hourly cost of the workshop goes through: the fixed charges, the settings of
/// the work, and the time at the venue, which today is read from when no day is asked.
pub struct ReadWorkshopHourlyCostPorts<'a, C, S> {
    pub charges: &'a C,
    pub settings: &'a S,
    pub station_time: &'a dyn StationTime,
}

/// The hourly cost of the workshop as it stands on a day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkshopHourlyCostOnADay {
    /// The day asked, or today at the venue.
    pub day: CalendarDay,
    /// The cost of that day with its two parts, or the production hours missing that day.
    pub cost: Result<WorkshopHourlyCost, MissingWorkSetting>,
}

/// The hourly cost of the workshop on the day given, or today at the venue when none is: the
/// fixed charges per month of that day divided by the production hours of the month of that day,
/// or the production hours missing that day.
pub async fn read_workshop_hourly_cost<C, S>(
    ports: ReadWorkshopHourlyCostPorts<'_, C, S>,
    day: Option<CalendarDay>,
) -> Result<WorkshopHourlyCostOnADay, C::Error>
where
    C: FixedChargeReading,
    S: WorkSettingReading<Error = C::Error>,
{
    let day = day.unwrap_or_else(|| ports.station_time.today());
    let charges = ports.charges.list_fixed_charges().await?;
    let production_hours = ports.settings.production_hours_history().await?;
    Ok(WorkshopHourlyCostOnADay {
        day,
        cost: workshop_hourly_cost_on(&charges, &production_hours, &day),
    })
}
