//! The operations of the fixed charges: list them with their total per month today at the venue
//! and the hourly cost of the workshop they give; create, rename and delete a charge; add, correct
//! and remove an amount; and check an amount being typed into its amount per month. Each write
//! answers the charges read again, what Établissement shows next.

use std::fmt::Display;

use comptoir_journal::WriteFailure;
use comptoir_kernel::{
    Amount, CalendarDay, Ratio, Refusal, Sign, said_day, said_day_beside, shown_amount,
    shown_amount_in_a_sentence, shown_amount_value,
};
use comptoir_profitability::{
    self as profitability, AddFixedChargeAmountRequest, CorrectFixedChargeAmountRequest,
    CreateFixedChargeRequest, DeleteFixedChargeRequest, FixedChargeOutcome, FixedChargePorts,
    FixedChargeWithIdsPorts, NEGATIVE_AMOUNT_MESSAGE, ReadFixedChargesPorts,
    RemoveFixedChargeAmountRequest, RenameFixedChargeRequest, TypedFixedChargeAmount,
    add_fixed_charge_amount, correct_fixed_charge_amount, create_fixed_charge, delete_fixed_charge,
    read_fixed_charges, remove_fixed_charge_amount, rename_fixed_charge,
};
use uuid::Uuid;

use super::input::{name_refused, typed_date, typed_euros};
use super::work_settings::{held_said, standing_of, workshop_hourly_cost_shown};
use crate::contract::{
    ChargePeriod, CheckedChargeAmount, DateTaken, ErrorDto, ExactFixedCharge,
    ExactFixedChargeAmount, ExactFixedCharges, FixedChargeAmountAddition, FixedChargeCreation,
    FixedChargeRenaming, Ratio as ExactRatio, RefusedField, ShownFixedCharge,
    ShownFixedChargeAmount, ShownFixedCharges, TypedChargeAmount, TypedRefusal, WithExact,
    sentence_of,
};
use crate::venue::{VenueSettingsPorts, VenueSettingsUnit};

/// The months in a year: a yearly amount counts for a twelfth of it each month.
const MONTHS_IN_A_YEAR: i32 = 12;

impl From<ChargePeriod> for profitability::ChargePeriod {
    fn from(period: ChargePeriod) -> Self {
        match period {
            ChargePeriod::Month => Self::Month,
            ChargePeriod::Year => Self::Year,
        }
    }
}

impl From<profitability::ChargePeriod> for ChargePeriod {
    fn from(period: profitability::ChargePeriod) -> Self {
        match period {
            profitability::ChargePeriod::Month => Self::Month,
            profitability::ChargePeriod::Year => Self::Year,
        }
    }
}

/// A period as a sentence says it after an amount.
fn period_said(period: profitability::ChargePeriod) -> &'static str {
    match period {
        profitability::ChargePeriod::Month => "par mois",
        profitability::ChargePeriod::Year => "par an",
    }
}

/// What the line of a charge says beneath its name on a day: the amount of a year as it was typed
/// (`576,00 € par an`); the day of an amount of a month and what the charge counted before it
/// (`depuis le 1er nov., 90 € avant`), or its day alone for the first (`depuis le 1er sept.
/// 2026`); the day of the first amount of a charge that waits for it (`à partir du 1er janv.
/// 2027`).
fn charge_said(charge: &profitability::FixedCharge, today: &CalendarDay) -> String {
    let amounts = charge.amounts();
    let Some(current) = charge.amount_on(today) else {
        let first = amounts.last().map(|amount| *amount.date());
        return first.map_or_else(String::new, |first| {
            format!("à partir du {}", said_day(&first))
        });
    };
    if current.period() == profitability::ChargePeriod::Year {
        return format!(
            "{} {}",
            shown_amount(current.amount()),
            period_said(current.period())
        );
    }
    let before = amounts
        .iter()
        .find(|amount| amount.date().compare(current.date()) == Sign::Negative);
    match before {
        Some(before) => format!(
            "depuis le {}, {} avant",
            said_day_beside(current.date(), today),
            shown_amount_in_a_sentence(&before.per_month())
        ),
        None => format!("depuis le {}", said_day(current.date())),
    }
}

fn shown_charge(charge: &profitability::FixedCharge, today: &CalendarDay) -> ShownFixedCharge {
    let mut next: Option<CalendarDay> = None;
    let mut amounts = Vec::with_capacity(charge.amounts().len());
    for amount in charge.amounts() {
        let from = *amount.date();
        let until = next.map(|day| day.previous());
        amounts.push(ShownFixedChargeAmount {
            id: amount.id().to_string(),
            date: from.to_string(),
            day: said_day(&from),
            amount: shown_amount(amount.amount()),
            value: shown_amount_value(amount.amount()),
            period: amount.period().into(),
            label: format!(
                "{} {}",
                shown_amount(amount.amount()),
                period_said(amount.period())
            ),
            per_month: shown_amount(&amount.per_month()),
            held: held_said(&from, until.as_ref(), today),
            standing: standing_of(&from, until.as_ref(), today),
        });
        next = Some(from);
    }
    ShownFixedCharge {
        id: charge.id().to_string(),
        name: charge.name().value().to_string(),
        per_month: shown_amount(&charge.per_month_on(today).unwrap_or_else(Amount::zero)),
        said: charge_said(charge, today),
        amounts,
    }
}

/// Every fixed charge with its amounts, in the order of their names, their total per month today
/// at the venue and the hourly cost of the workshop, as Établissement shows them.
pub async fn list_fixed_charges_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
) -> Result<ShownFixedCharges, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    Ok(list_fixed_charges_with_exact_inner(ports).await?.shown)
}

/// The fixed charges as `list_fixed_charges_inner` reads them, with the exact values of their
/// amounts beside them.
pub async fn list_fixed_charges_with_exact_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
) -> Result<WithExact<ShownFixedCharges, ExactFixedCharges>, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let read = read_fixed_charges(
        ReadFixedChargesPorts {
            charges: ports.unit,
            station_time: ports.station_time,
        },
        None,
    )
    .await
    .map_err(ErrorDto::database)?;
    let total = shown_amount_in_a_sentence(&read.total_per_month);
    let workshop = workshop_hourly_cost_shown(ports).await?;
    let exact = ExactFixedCharges {
        total_per_month: ExactRatio::of(read.total_per_month.euros()),
        charges: read
            .charges
            .iter()
            .map(|charge| exact_charge(charge, &read.day))
            .collect(),
        workshop_hourly_cost: workshop.exact,
    };
    let shown = ShownFixedCharges {
        day: read.day.to_string(),
        total_said: format!("{total} par mois"),
        total_per_month: total,
        charges: read
            .charges
            .iter()
            .map(|charge| shown_charge(charge, &read.day))
            .collect(),
        workshop_hourly_cost: workshop.shown,
    };
    Ok(WithExact { shown, exact })
}

/// The exact values of a charge on a day: what it counts for a month, and each of its amounts.
fn exact_charge(charge: &profitability::FixedCharge, today: &CalendarDay) -> ExactFixedCharge {
    ExactFixedCharge {
        id: charge.id().to_string(),
        per_month: ExactRatio::of(
            charge
                .per_month_on(today)
                .unwrap_or_else(Amount::zero)
                .euros(),
        ),
        amounts: charge
            .amounts()
            .iter()
            .map(|amount| ExactFixedChargeAmount {
                id: amount.id().to_string(),
                amount: ExactRatio::of(amount.amount().euros()),
                per_month: ExactRatio::of(amount.per_month().euros()),
            })
            .collect(),
    }
}

/// An amount as a person typed it, read: its amount, its period and its day.
fn typed_charge_amount<U, L>(
    ports: &VenueSettingsPorts<'_, U, L>,
    amount: &str,
    period: ChargePeriod,
    date: &str,
) -> Result<TypedFixedChargeAmount, ErrorDto> {
    Ok(TypedFixedChargeAmount {
        amount: typed_euros("amount", amount)?,
        period: period.into(),
        date: typed_date("date", date, &ports.station_time.today())?,
    })
}

/// Creates a fixed charge with its first amount, each journaled with the actor of the ports.
pub async fn create_fixed_charge_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    creation: FixedChargeCreation,
) -> Result<ShownFixedCharges, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let first_amount =
        typed_charge_amount(ports, &creation.amount, creation.period, &creation.date)?;
    let request = CreateFixedChargeRequest {
        name: creation.name.clone(),
        first_amount,
        actor: ports.actor.clone(),
    };
    written(
        create_fixed_charge(with_ids(ports), request).await,
        &creation.name,
    )?;
    list_fixed_charges_inner(ports).await
}

/// Renames a fixed charge, journaled with the actor of the ports.
pub async fn rename_fixed_charge_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    id: Uuid,
    renaming: FixedChargeRenaming,
) -> Result<ShownFixedCharges, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let request = RenameFixedChargeRequest {
        id: id.into(),
        name: renaming.name.clone(),
        actor: ports.actor.clone(),
    };
    written(
        rename_fixed_charge(writes(ports), request).await,
        &renaming.name,
    )?;
    list_fixed_charges_inner(ports).await
}

/// Deletes a fixed charge typed by mistake with its amounts, journaled with the actor of the
/// ports.
pub async fn delete_fixed_charge_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    id: Uuid,
) -> Result<ShownFixedCharges, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let request = DeleteFixedChargeRequest {
        id: id.into(),
        actor: ports.actor.clone(),
    };
    written(delete_fixed_charge(writes(ports), request).await, "")?;
    list_fixed_charges_inner(ports).await
}

/// Adds a dated amount to a fixed charge, journaled with the actor of the ports.
pub async fn add_fixed_charge_amount_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    charge_id: Uuid,
    addition: FixedChargeAmountAddition,
) -> Result<ShownFixedCharges, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let amount = typed_charge_amount(ports, &addition.amount, addition.period, &addition.date)?;
    let request = AddFixedChargeAmountRequest {
        charge_id: charge_id.into(),
        amount,
        actor: ports.actor.clone(),
    };
    written(add_fixed_charge_amount(with_ids(ports), request).await, "")?;
    list_fixed_charges_inner(ports).await
}

/// Corrects the amount and the period of an amount of a fixed charge, its date kept, journaled
/// with the actor of the ports.
pub async fn correct_fixed_charge_amount_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    charge_id: Uuid,
    id: Uuid,
    correction: TypedChargeAmount,
) -> Result<ShownFixedCharges, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let request = CorrectFixedChargeAmountRequest {
        charge_id: charge_id.into(),
        amount_id: id.into(),
        amount: typed_euros("amount", &correction.amount)?,
        period: correction.period.into(),
        actor: ports.actor.clone(),
    };
    written(
        correct_fixed_charge_amount(writes(ports), request).await,
        "",
    )?;
    list_fixed_charges_inner(ports).await
}

/// Removes an amount of a fixed charge typed by mistake, journaled with the actor of the ports.
pub async fn remove_fixed_charge_amount_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    charge_id: Uuid,
    id: Uuid,
) -> Result<ShownFixedCharges, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let request = RemoveFixedChargeAmountRequest {
        charge_id: charge_id.into(),
        amount_id: id.into(),
        actor: ports.actor.clone(),
    };
    written(remove_fixed_charge_amount(writes(ports), request).await, "")?;
    list_fixed_charges_inner(ports).await
}

/// Checks an amount being typed, before anything is written: read as an amount is, zero or more,
/// and answered per month, a yearly amount a twelfth of it, as the charge will count it.
pub fn check_fixed_charge_amount_inner(
    typed: TypedChargeAmount,
) -> Result<CheckedChargeAmount, ErrorDto> {
    let amount = typed_euros("amount", &typed.amount)?;
    if amount.sign() == Sign::Negative {
        return Err(ErrorDto::refused_as_typed(
            "amount",
            TypedRefusal::BelowZero,
            NEGATIVE_AMOUNT_MESSAGE,
        ));
    }
    let per_month = match profitability::ChargePeriod::from(typed.period) {
        profitability::ChargePeriod::Month => amount,
        profitability::ChargePeriod::Year => amount.times(&Ratio::of(1, MONTHS_IN_A_YEAR)),
    };
    let shown = shown_amount(&per_month);
    Ok(CheckedChargeAmount {
        said: format!(
            "{shown} {}",
            period_said(profitability::ChargePeriod::Month)
        ),
        per_month: shown,
    })
}

fn with_ids<'a, U, L>(ports: &VenueSettingsPorts<'a, U, L>) -> FixedChargeWithIdsPorts<'a, U> {
    FixedChargeWithIdsPorts {
        writes: ports.unit,
        ids: ports.ids,
    }
}

fn writes<'a, U, L>(ports: &VenueSettingsPorts<'a, U, L>) -> FixedChargePorts<'a, U> {
    FixedChargePorts { writes: ports.unit }
}

/// What a write of a charge did: nothing to answer, or its refusal as the typed error, the name
/// typed telling why a name is refused.
pub(super) fn written<T, E: Display>(
    done: Result<Result<T, Refusal<FixedChargeOutcome>>, WriteFailure<E>>,
    typed_name: &str,
) -> Result<(), ErrorDto> {
    let done = done.map_err(ErrorDto::database)?;
    done.map(|_| ())
        .map_err(|refusal| refused(&refusal, typed_name))
}

/// A refusal of a charge or of an amount as the typed error, on its field.
fn refused(refusal: &Refusal<FixedChargeOutcome>, typed_name: &str) -> ErrorDto {
    let message = &refusal.message;
    let on = |field: &str| RefusedField {
        field: field.to_string(),
    };
    match refusal.outcome {
        FixedChargeOutcome::InvalidName => name_refused("name", typed_name, message),
        FixedChargeOutcome::NameAlreadyUsed => ErrorDto::FixedChargeNameAlreadyUsed {
            message: sentence_of(message),
            data: on("name"),
        },
        FixedChargeOutcome::InvalidAmount => {
            ErrorDto::refused_as_typed("amount", TypedRefusal::BelowZero, message)
        }
        FixedChargeOutcome::DateAlreadyHasAnAmount { date } => ErrorDto::DateAlreadyHasAnAmount {
            message: sentence_of(message),
            data: DateTaken {
                field: "date".to_string(),
                date: date.to_string(),
                day: said_day(&date),
            },
        },
        FixedChargeOutcome::WithoutAmount => ErrorDto::ChargeWithoutAmount {
            message: sentence_of(message),
            data: on("amount"),
        },
        FixedChargeOutcome::UnknownFixedCharge => ErrorDto::UnknownFixedCharge {
            message: sentence_of(message),
        },
        FixedChargeOutcome::UnknownFixedChargeAmount => ErrorDto::UnknownFixedChargeAmount {
            message: sentence_of(message),
        },
    }
}

/// The Tauri commands of the fixed charges, each its operation on the venue settings of the
/// application, the actor of each write the one they are composed with.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{
        CheckedChargeAmount, ErrorDto, FixedChargeAmountAddition, FixedChargeCreation,
        FixedChargeRenaming, ShownFixedCharges, TypedChargeAmount,
    };
    use crate::venue::VenueSettings;

    /// The fixed charges with their total per month and the hourly cost of the workshop.
    #[tauri::command]
    #[specta::specta]
    pub async fn list_fixed_charges(
        venue: State<'_, VenueSettings>,
    ) -> Result<ShownFixedCharges, ErrorDto> {
        super::list_fixed_charges_inner(&venue.ports().await).await
    }

    /// Creates a fixed charge with its first amount.
    #[tauri::command]
    #[specta::specta]
    pub async fn create_fixed_charge(
        venue: State<'_, VenueSettings>,
        creation: FixedChargeCreation,
    ) -> Result<ShownFixedCharges, ErrorDto> {
        super::create_fixed_charge_inner(&venue.ports().await, creation).await
    }

    /// Renames a fixed charge.
    #[tauri::command]
    #[specta::specta]
    pub async fn rename_fixed_charge(
        venue: State<'_, VenueSettings>,
        id: Uuid,
        renaming: FixedChargeRenaming,
    ) -> Result<ShownFixedCharges, ErrorDto> {
        super::rename_fixed_charge_inner(&venue.ports().await, id, renaming).await
    }

    /// Deletes a fixed charge with its amounts.
    #[tauri::command]
    #[specta::specta]
    pub async fn delete_fixed_charge(
        venue: State<'_, VenueSettings>,
        id: Uuid,
    ) -> Result<ShownFixedCharges, ErrorDto> {
        super::delete_fixed_charge_inner(&venue.ports().await, id).await
    }

    /// Adds a dated amount to a fixed charge.
    #[tauri::command]
    #[specta::specta]
    pub async fn add_fixed_charge_amount(
        venue: State<'_, VenueSettings>,
        charge_id: Uuid,
        addition: FixedChargeAmountAddition,
    ) -> Result<ShownFixedCharges, ErrorDto> {
        super::add_fixed_charge_amount_inner(&venue.ports().await, charge_id, addition).await
    }

    /// Corrects an amount of a fixed charge and its period.
    #[tauri::command]
    #[specta::specta]
    pub async fn correct_fixed_charge_amount(
        venue: State<'_, VenueSettings>,
        charge_id: Uuid,
        id: Uuid,
        correction: TypedChargeAmount,
    ) -> Result<ShownFixedCharges, ErrorDto> {
        let ports = venue.ports().await;
        super::correct_fixed_charge_amount_inner(&ports, charge_id, id, correction).await
    }

    /// Removes an amount of a fixed charge.
    #[tauri::command]
    #[specta::specta]
    pub async fn remove_fixed_charge_amount(
        venue: State<'_, VenueSettings>,
        charge_id: Uuid,
        id: Uuid,
    ) -> Result<ShownFixedCharges, ErrorDto> {
        super::remove_fixed_charge_amount_inner(&venue.ports().await, charge_id, id).await
    }

    /// Checks an amount being typed into its amount per month; writes nothing.
    #[tauri::command]
    #[specta::specta]
    pub async fn check_fixed_charge_amount(
        amount: TypedChargeAmount,
    ) -> Result<CheckedChargeAmount, ErrorDto> {
        super::check_fixed_charge_amount_inner(amount)
    }
}
