//! The operations of the settings of the work: read the target hourly rate and the production
//! hours with their histories and the hourly cost of the workshop they give, today at the venue;
//! set a value from a day, correct one and remove one. Each write answers the settings read again,
//! what Établissement shows next.

use std::fmt::Display;

use comptoir_journal::WriteFailure;
use comptoir_kernel::{
    BigInt, CalendarDay, Ratio, Refusal, Sign, said_day, said_day_beside, shown_amount,
    shown_amount_in_a_sentence, shown_amount_value, shown_quantity_value,
};
use comptoir_profitability::{
    CorrectProductionHoursRequest, CorrectTargetHourlyRateRequest, HeldValue, ProductionHours,
    ReadFixedChargesPorts, ReadWorkSettingPorts, ReadWorkshopHourlyCostPorts,
    RemoveProductionHoursRequest, RemoveTargetHourlyRateRequest, SetProductionHoursRequest,
    SetTargetHourlyRateRequest, TargetHourlyRate, WEEKS_PER_YEAR_MESSAGE, WorkSettingOutcome,
    WorkSettingPorts, WorkSettingWithIdsPorts, correct_production_hours,
    correct_target_hourly_rate, read_fixed_charges, read_production_hours, read_target_hourly_rate,
    read_workshop_hourly_cost, remove_production_hours, remove_target_hourly_rate,
    set_production_hours, set_target_hourly_rate,
};
use uuid::Uuid;

use super::input::{typed_date, typed_euros, typed_number};
use crate::contract::{
    DateTaken, ErrorDto, ExactDatedAmount, ExactProductionHours, ExactWorkSettings,
    ExactWorkshopHourlyCost, HeldStanding, HoursCorrection, HoursSetting, RateCorrection,
    RateSetting, Ratio as ExactRatio, ShownHours, ShownProductionHours, ShownRate,
    ShownTargetHourlyRate, ShownWorkSettings, ShownWorkshopHourlyCost, TypedRefusal, WithExact,
    sentence_of,
};
use crate::venue::{VenueSettingsPorts, VenueSettingsUnit};

/// What is said of the hourly cost of the workshop, and of the production hours, without
/// production hours on its day.
const NO_PRODUCTION_HOURS: &str =
    "Saisis les heures de production pour calculer le coût horaire de l'atelier.";

/// What is said of the target hourly rate without one on its day.
const NO_TARGET_HOURLY_RATE: &str =
    "Saisis un taux horaire cible pour compter le travail dans le coût complet des recettes.";

/// What the weeks of closing do, said after how the hours of a month are counted.
const WEEKS_OF_CLOSING: &str = "Les semaines de fermeture ne produisent rien, mais le loyer court \
     quand même : elles comptent dans le coût de l'atelier.";

/// The months the weeks worked in a year are shared over.
const MONTHS_OF_A_YEAR: u32 = 12;

/// The days a dated value holds, as its line says them: `depuis le 1er nov. 2026` for the latest
/// once its day has come, `à partir du 1er janv. 2027` for the latest that waits, `du 1er sept. au
/// 31 oct.` for one followed by another, its days without their year in the year of today.
pub(super) fn held_said(
    from: &CalendarDay,
    until: Option<&CalendarDay>,
    today: &CalendarDay,
) -> String {
    match until {
        None if from.compare(today) == Sign::Positive => {
            format!("à partir du {}", said_day(from))
        }
        None => format!("depuis le {}", said_day(from)),
        Some(until) => format!(
            "du {} au {}",
            said_day_beside(from, today),
            said_day_beside(until, today)
        ),
    }
}

/// Where a dated value holding from a day to another, or on, stands on today.
pub(super) fn standing_of(
    from: &CalendarDay,
    until: Option<&CalendarDay>,
    today: &CalendarDay,
) -> HeldStanding {
    if from.compare(today) == Sign::Positive {
        HeldStanding::Waiting
    } else if until.is_some_and(|until| until.compare(today) == Sign::Negative) {
        HeldStanding::Past
    } else {
        HeldStanding::Current
    }
}

/// Hours as a sentence says them: `115 h`, `37,5 h`.
fn hours_said(hours: &Ratio) -> String {
    format!("{} h", shown_quantity_value(hours))
}

/// The hourly cost of the workshop on the day read, today at the venue, with the fixed charges per
/// month of that day, read through the unit outside any write, with its exact values.
pub(super) async fn workshop_hourly_cost_shown<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
) -> Result<WithExact<ShownWorkshopHourlyCost, ExactWorkshopHourlyCost>, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let read = read_workshop_hourly_cost(
        ReadWorkshopHourlyCostPorts {
            charges: ports.unit,
            settings: ports.unit,
            station_time: ports.station_time,
        },
        None,
    )
    .await
    .map_err(ErrorDto::database)?;
    let day = read.day;
    let fixed_charges = match &read.cost {
        Ok(cost) => cost.fixed_charges_per_month().clone(),
        Err(_) => {
            let charges = ReadFixedChargesPorts {
                charges: ports.unit,
                station_time: ports.station_time,
            };
            read_fixed_charges(charges, Some(day))
                .await
                .map_err(ErrorDto::database)?
                .total_per_month
        }
    };
    let fixed_charges_per_month = shown_amount_in_a_sentence(&fixed_charges);
    let (per_hour, hours, explanation, missing) = match &read.cost {
        Ok(cost) => {
            let hours = hours_said(cost.production_hours_per_month());
            let explanation = format!(
                "{fixed_charges_per_month} de charges fixes par mois ÷ {hours} de production"
            );
            (
                Some(shown_amount(cost.per_hour())),
                Some(hours),
                Some(explanation),
                None,
            )
        }
        Err(_) => (None, None, None, Some(NO_PRODUCTION_HOURS.to_string())),
    };
    let exact = ExactWorkshopHourlyCost {
        fixed_charges_per_month: ExactRatio::of(fixed_charges.euros()),
        production_hours_per_month: read
            .cost
            .as_ref()
            .ok()
            .map(|cost| ExactRatio::of(cost.production_hours_per_month())),
        per_hour: read
            .cost
            .as_ref()
            .ok()
            .map(|cost| ExactRatio::of(cost.per_hour().euros())),
    };
    Ok(WithExact {
        shown: ShownWorkshopHourlyCost {
            day: day.to_string(),
            day_shown: said_day(&day),
            per_hour,
            fixed_charges_per_month,
            production_hours_per_month: hours,
            explanation,
            missing,
        },
        exact,
    })
}

fn shown_rate(held: &HeldValue<TargetHourlyRate>, today: &CalendarDay) -> ShownRate {
    let amount = held.value.value().amount();
    let shown = shown_amount(amount);
    ShownRate {
        id: held.value.id().to_string(),
        date: held.value.date().to_string(),
        label: format!("{shown} de l'heure"),
        amount: shown,
        value: shown_amount_value(amount),
        held: held_said(&held.from, held.until.as_ref(), today),
        standing: standing_of(&held.from, held.until.as_ref(), today),
    }
}

fn shown_hours(held: &HeldValue<ProductionHours>, today: &CalendarDay) -> ShownHours {
    let hours = held.value.value();
    let per_week = shown_quantity_value(hours.hours_per_week());
    let weeks = hours.weeks_per_year();
    ShownHours {
        id: held.value.id().to_string(),
        date: held.value.date().to_string(),
        label: format!("{per_week} h par semaine, {weeks} semaines par an"),
        hours_per_week: per_week,
        weeks_per_year: weeks.to_string(),
        held: held_said(&held.from, held.until.as_ref(), today),
        standing: standing_of(&held.from, held.until.as_ref(), today),
    }
}

/// How production hours give the hours of a month, and what the weeks of closing do: `30 h par
/// semaine × 46 semaines travaillées ÷ 12 mois. Les semaines de fermeture…`.
fn hours_explained(hours: &ProductionHours) -> String {
    format!(
        "{per_week} h par semaine × {weeks} semaines travaillées ÷ {MONTHS_OF_A_YEAR} mois. \
         {WEEKS_OF_CLOSING}",
        per_week = shown_quantity_value(hours.hours_per_week()),
        weeks = hours.weeks_per_year(),
    )
}

/// The target hourly rate, the production hours and the hourly cost of the workshop, today at the
/// venue, as Établissement shows them.
pub async fn read_work_settings_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
) -> Result<ShownWorkSettings, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    Ok(read_work_settings_with_exact_inner(ports).await?.shown)
}

/// The settings of the work as `read_work_settings_inner` reads them, with the exact values of
/// their figures beside them: the amounts of the target hourly rate, the production hours and the
/// hourly cost of the workshop.
pub async fn read_work_settings_with_exact_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
) -> Result<WithExact<ShownWorkSettings, ExactWorkSettings>, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let reading = || ReadWorkSettingPorts {
        settings: ports.unit,
        station_time: ports.station_time,
    };
    let rate = read_target_hourly_rate(reading(), None)
        .await
        .map_err(ErrorDto::database)?;
    let hours = read_production_hours(reading(), Some(rate.day))
        .await
        .map_err(ErrorDto::database)?;
    let today = rate.day;
    let rate_today = rate.value.as_ref().ok();
    let hours_today = hours.value.as_ref().ok();
    let workshop = workshop_hourly_cost_shown(ports).await?;
    let exact = ExactWorkSettings {
        target_hourly_rate: rate_today.map(|dated| ExactRatio::of(dated.value().amount().euros())),
        target_hourly_rates: rate
            .history
            .iter()
            .map(|held| ExactDatedAmount {
                id: held.value.id().to_string(),
                amount: ExactRatio::of(held.value.value().amount().euros()),
            })
            .collect(),
        production_hours_per_month: hours_today
            .map(|dated| ExactRatio::of(&dated.value().hours_of_a_month())),
        production_hours: hours
            .history
            .iter()
            .map(|held| {
                let value = held.value.value();
                ExactProductionHours {
                    id: held.value.id().to_string(),
                    hours_per_week: ExactRatio::of(value.hours_per_week()),
                    weeks_per_year: value.weeks_per_year(),
                    hours_per_month: ExactRatio::of(&value.hours_of_a_month()),
                }
            })
            .collect(),
        workshop_hourly_cost: workshop.exact,
    };
    let shown = ShownWorkSettings {
        day: today.to_string(),
        day_shown: said_day(&today),
        target_hourly_rate: ShownTargetHourlyRate {
            amount: rate_today.map(|dated| shown_amount(dated.value().amount())),
            missing: rate_today
                .is_none()
                .then(|| NO_TARGET_HOURLY_RATE.to_string()),
            values: rate
                .history
                .iter()
                .map(|held| shown_rate(held, &today))
                .collect(),
        },
        production_hours: ShownProductionHours {
            per_month: hours_today.map(|dated| hours_said(&dated.value().hours_of_a_month())),
            explanation: hours_today.map(|dated| hours_explained(dated.value())),
            missing: hours_today
                .is_none()
                .then(|| NO_PRODUCTION_HOURS.to_string()),
            values: hours
                .history
                .iter()
                .map(|held| shown_hours(held, &today))
                .collect(),
        },
        workshop_hourly_cost: workshop.shown,
    };
    Ok(WithExact { shown, exact })
}

/// Sets the target hourly rate from a day, the days before keeping theirs, its creation journaled
/// with the actor of the ports.
pub async fn set_target_hourly_rate_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    setting: RateSetting,
) -> Result<ShownWorkSettings, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let date = typed_date("date", &setting.date, &ports.station_time.today())?;
    let request = SetTargetHourlyRateRequest {
        date,
        amount: typed_euros("amount", &setting.amount)?,
        actor: ports.actor.clone(),
    };
    let set = set_target_hourly_rate(with_ids(ports), request).await;
    written(set, None)?;
    read_work_settings_inner(ports).await
}

/// Corrects the amount of a dated rate, its date kept, journaled with the actor of the ports.
pub async fn correct_target_hourly_rate_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    id: Uuid,
    correction: RateCorrection,
) -> Result<ShownWorkSettings, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let request = CorrectTargetHourlyRateRequest {
        id: id.into(),
        amount: typed_euros("amount", &correction.amount)?,
        actor: ports.actor.clone(),
    };
    let corrected = correct_target_hourly_rate(writes(ports), request).await;
    written(corrected, None)?;
    read_work_settings_inner(ports).await
}

/// Removes a dated rate from the history, journaled with the actor of the ports.
pub async fn remove_target_hourly_rate_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    id: Uuid,
) -> Result<ShownWorkSettings, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let request = RemoveTargetHourlyRateRequest {
        id: id.into(),
        actor: ports.actor.clone(),
    };
    written(
        remove_target_hourly_rate(writes(ports), request).await,
        None,
    )?;
    read_work_settings_inner(ports).await
}

/// Sets the production hours from a day, the days before keeping theirs, their creation journaled
/// with the actor of the ports.
pub async fn set_production_hours_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    setting: HoursSetting,
) -> Result<ShownWorkSettings, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let date = typed_date("date", &setting.date, &ports.station_time.today())?;
    let (hours_per_week, weeks_per_year) =
        typed_hours(&setting.hours_per_week, &setting.weeks_per_year)?;
    let request = SetProductionHoursRequest {
        date,
        hours_per_week: hours_per_week.clone(),
        weeks_per_year,
        actor: ports.actor.clone(),
    };
    let set = set_production_hours(with_ids(ports), request).await;
    written(set, Some(&hours_per_week))?;
    read_work_settings_inner(ports).await
}

/// Corrects dated production hours, their date kept, journaled with the actor of the ports.
pub async fn correct_production_hours_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    id: Uuid,
    correction: HoursCorrection,
) -> Result<ShownWorkSettings, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let (hours_per_week, weeks_per_year) =
        typed_hours(&correction.hours_per_week, &correction.weeks_per_year)?;
    let request = CorrectProductionHoursRequest {
        id: id.into(),
        hours_per_week: hours_per_week.clone(),
        weeks_per_year,
        actor: ports.actor.clone(),
    };
    let corrected = correct_production_hours(writes(ports), request).await;
    written(corrected, Some(&hours_per_week))?;
    read_work_settings_inner(ports).await
}

/// Removes dated production hours from the history, journaled with the actor of the ports.
pub async fn remove_production_hours_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    id: Uuid,
) -> Result<ShownWorkSettings, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let request = RemoveProductionHoursRequest {
        id: id.into(),
        actor: ports.actor.clone(),
    };
    written(remove_production_hours(writes(ports), request).await, None)?;
    read_work_settings_inner(ports).await
}

pub(super) fn with_ids<'a, U, L>(
    ports: &VenueSettingsPorts<'a, U, L>,
) -> WorkSettingWithIdsPorts<'a, U> {
    WorkSettingWithIdsPorts {
        writes: ports.unit,
        ids: ports.ids,
    }
}

pub(super) fn writes<'a, U, L>(ports: &VenueSettingsPorts<'a, U, L>) -> WorkSettingPorts<'a, U> {
    WorkSettingPorts { writes: ports.unit }
}

/// The hours per week and the weeks per year a person typed, read as numbers: the hours checked by
/// the domain, the weeks a whole number, or their refusal on their field.
fn typed_hours(hours_per_week: &str, weeks_per_year: &str) -> Result<(Ratio, u32), ErrorDto> {
    let hours = typed_number("hoursPerWeek", hours_per_week)?;
    let weeks = typed_number("weeksPerYear", weeks_per_year)?;
    if *weeks.denominator() != BigInt::from(1) {
        return Err(ErrorDto::refused_as_typed(
            "weeksPerYear",
            TypedRefusal::NotAWholeNumber,
            WEEKS_PER_YEAR_MESSAGE,
        ));
    }
    // A whole number beyond those a `u32` holds is out of the bounds of the weeks of a year, 0 is.
    let weeks = u32::try_from(weeks.numerator()).unwrap_or(0);
    Ok((hours, weeks))
}

/// What a write of a setting did: nothing to answer, or its refusal as the typed error, the hours
/// per week typed telling why hours are refused.
pub(super) fn written<T, E: Display>(
    done: Result<Result<T, Refusal<WorkSettingOutcome>>, WriteFailure<E>>,
    hours_per_week: Option<&Ratio>,
) -> Result<(), ErrorDto> {
    let done = done.map_err(ErrorDto::database)?;
    done.map(|_| ())
        .map_err(|refusal| refused(&refusal, hours_per_week))
}

/// A refusal of a setting as the typed error, on its field: hours per week not above zero, or
/// above those of a week, told apart by the hours typed, the domain saying one message for both.
fn refused(refusal: &Refusal<WorkSettingOutcome>, hours_per_week: Option<&Ratio>) -> ErrorDto {
    let message = &refusal.message;
    match refusal.outcome {
        WorkSettingOutcome::InvalidAmount => {
            ErrorDto::refused_as_typed("amount", TypedRefusal::NotAboveZero, message)
        }
        WorkSettingOutcome::InvalidHoursPerWeek => {
            let reason = if hours_per_week.is_some_and(|hours| hours.sign() != Sign::Positive) {
                TypedRefusal::NotAboveZero
            } else {
                TypedRefusal::OutOfRange
            };
            ErrorDto::refused_as_typed("hoursPerWeek", reason, message)
        }
        WorkSettingOutcome::InvalidWeeksPerYear => {
            ErrorDto::refused_as_typed("weeksPerYear", TypedRefusal::OutOfRange, message)
        }
        WorkSettingOutcome::DateAlreadyHasAValue { date } => ErrorDto::DateAlreadyHasAValue {
            message: sentence_of(message),
            data: DateTaken {
                field: "date".to_string(),
                date: date.to_string(),
                day: said_day(&date),
            },
        },
        WorkSettingOutcome::UnknownDatedValue { .. } => ErrorDto::UnknownDatedValue {
            message: sentence_of(message),
        },
    }
}

/// The Tauri commands of the settings of the work, each its operation on the venue settings of the
/// application, the actor of each write the one they are composed with.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{
        ErrorDto, HoursCorrection, HoursSetting, RateCorrection, RateSetting, ShownWorkSettings,
    };
    use crate::venue::VenueSettings;

    /// The target hourly rate, the production hours and the hourly cost of the workshop.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_work_settings(
        venue: State<'_, VenueSettings>,
    ) -> Result<ShownWorkSettings, ErrorDto> {
        super::read_work_settings_inner(&venue.ports().await).await
    }

    /// Sets the target hourly rate from a day.
    #[tauri::command]
    #[specta::specta]
    pub async fn set_target_hourly_rate(
        venue: State<'_, VenueSettings>,
        setting: RateSetting,
    ) -> Result<ShownWorkSettings, ErrorDto> {
        super::set_target_hourly_rate_inner(&venue.ports().await, setting).await
    }

    /// Corrects the amount of a dated rate.
    #[tauri::command]
    #[specta::specta]
    pub async fn correct_target_hourly_rate(
        venue: State<'_, VenueSettings>,
        id: Uuid,
        correction: RateCorrection,
    ) -> Result<ShownWorkSettings, ErrorDto> {
        super::correct_target_hourly_rate_inner(&venue.ports().await, id, correction).await
    }

    /// Removes a dated rate.
    #[tauri::command]
    #[specta::specta]
    pub async fn remove_target_hourly_rate(
        venue: State<'_, VenueSettings>,
        id: Uuid,
    ) -> Result<ShownWorkSettings, ErrorDto> {
        super::remove_target_hourly_rate_inner(&venue.ports().await, id).await
    }

    /// Sets the production hours from a day.
    #[tauri::command]
    #[specta::specta]
    pub async fn set_production_hours(
        venue: State<'_, VenueSettings>,
        setting: HoursSetting,
    ) -> Result<ShownWorkSettings, ErrorDto> {
        super::set_production_hours_inner(&venue.ports().await, setting).await
    }

    /// Corrects dated production hours.
    #[tauri::command]
    #[specta::specta]
    pub async fn correct_production_hours(
        venue: State<'_, VenueSettings>,
        id: Uuid,
        correction: HoursCorrection,
    ) -> Result<ShownWorkSettings, ErrorDto> {
        super::correct_production_hours_inner(&venue.ports().await, id, correction).await
    }

    /// Removes dated production hours.
    #[tauri::command]
    #[specta::specta]
    pub async fn remove_production_hours(
        venue: State<'_, VenueSettings>,
        id: Uuid,
    ) -> Result<ShownWorkSettings, ErrorDto> {
        super::remove_production_hours_inner(&venue.ports().await, id).await
    }
}
