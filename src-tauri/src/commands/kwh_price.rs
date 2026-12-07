//! The operations of the price of the kWh: read it with its history today at the venue; set a
//! price from a day, correct one and remove one. Each write answers the price read again. The
//! price is a dated setting of the venue, refused as the settings of the work are.

use std::fmt::Display;

use comptoir_kernel::{CalendarDay, shown_amount_of_a_bill, shown_amount_of_a_bill_value};
use comptoir_profitability::{
    CorrectKwhPriceRequest, HeldValue, KwhPrice, ReadWorkSettingPorts, RemoveKwhPriceRequest,
    SetKwhPriceRequest, correct_kwh_price, read_kwh_price, remove_kwh_price, set_kwh_price,
};
use uuid::Uuid;

use super::input::{typed_date, typed_euros};
use super::work_settings::{held_said, standing_of, with_ids, writes, written};
use crate::contract::{
    ErrorDto, ExactDatedAmount, ExactKwhPrice, KwhPriceCorrection, KwhPriceSetting,
    Ratio as ExactRatio, ShownKwhPrice, ShownKwhPriceValue, WithExact,
};
use crate::venue::{VenueSettingsPorts, VenueSettingsUnit};

fn shown_value(held: &HeldValue<KwhPrice>, today: &CalendarDay) -> ShownKwhPriceValue {
    let amount = held.value.value().amount();
    ShownKwhPriceValue {
        id: held.value.id().to_string(),
        date: held.value.date().to_string(),
        amount: shown_amount_of_a_bill(amount),
        value: shown_amount_of_a_bill_value(amount),
        held: held_said(&held.from, held.until.as_ref(), today),
        standing: standing_of(&held.from, held.until.as_ref(), today),
    }
}

/// The price of the kWh today at the venue, with its history.
pub async fn read_kwh_price_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
) -> Result<ShownKwhPrice, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    Ok(read_kwh_price_with_exact_inner(ports).await?.shown)
}

/// The price of the kWh as `read_kwh_price_inner` reads it, with the exact values of its amounts
/// beside it.
pub async fn read_kwh_price_with_exact_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
) -> Result<WithExact<ShownKwhPrice, ExactKwhPrice>, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let reading = ReadWorkSettingPorts {
        settings: ports.unit,
        station_time: ports.station_time,
    };
    let price = read_kwh_price(reading, None)
        .await
        .map_err(ErrorDto::database)?;
    let today = price.day;
    let exact = ExactKwhPrice {
        amount: price
            .value
            .as_ref()
            .ok()
            .map(|dated| ExactRatio::of(dated.value().amount().euros())),
        values: price
            .history
            .iter()
            .map(|held| ExactDatedAmount {
                id: held.value.id().to_string(),
                amount: ExactRatio::of(held.value.value().amount().euros()),
            })
            .collect(),
    };
    let shown = ShownKwhPrice {
        day: today.to_string(),
        amount: price
            .value
            .as_ref()
            .ok()
            .map(|dated| shown_amount_of_a_bill(dated.value().amount())),
        values: price
            .history
            .iter()
            .map(|held| shown_value(held, &today))
            .collect(),
    };
    Ok(WithExact { shown, exact })
}

/// Sets the price of the kWh from a day, the days before keeping theirs, its creation journaled
/// with the actor of the ports.
pub async fn set_kwh_price_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    setting: KwhPriceSetting,
) -> Result<ShownKwhPrice, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let date = typed_date("date", &setting.date, &ports.station_time.today())?;
    let request = SetKwhPriceRequest {
        date,
        amount: typed_euros("amount", &setting.amount)?,
        actor: ports.actor.clone(),
    };
    written(set_kwh_price(with_ids(ports), request).await, None)?;
    read_kwh_price_inner(ports).await
}

/// Corrects the amount of a dated price of the kWh, its date kept, journaled with the actor of the
/// ports.
pub async fn correct_kwh_price_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    id: Uuid,
    correction: KwhPriceCorrection,
) -> Result<ShownKwhPrice, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let request = CorrectKwhPriceRequest {
        id: id.into(),
        amount: typed_euros("amount", &correction.amount)?,
        actor: ports.actor.clone(),
    };
    written(correct_kwh_price(writes(ports), request).await, None)?;
    read_kwh_price_inner(ports).await
}

/// Removes a dated price of the kWh from the history, journaled with the actor of the ports.
pub async fn remove_kwh_price_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    id: Uuid,
) -> Result<ShownKwhPrice, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let request = RemoveKwhPriceRequest {
        id: id.into(),
        actor: ports.actor.clone(),
    };
    written(remove_kwh_price(writes(ports), request).await, None)?;
    read_kwh_price_inner(ports).await
}

/// The Tauri commands of the price of the kWh, each its operation on the venue settings of the
/// application, the actor of each write the one they are composed with.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{ErrorDto, KwhPriceCorrection, KwhPriceSetting, ShownKwhPrice};
    use crate::venue::VenueSettings;

    /// The price of the kWh today at the venue, with its history.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_kwh_price(
        venue: State<'_, VenueSettings>,
    ) -> Result<ShownKwhPrice, ErrorDto> {
        super::read_kwh_price_inner(&venue.ports().await).await
    }

    /// Sets the price of the kWh from a day.
    #[tauri::command]
    #[specta::specta]
    pub async fn set_kwh_price(
        venue: State<'_, VenueSettings>,
        setting: KwhPriceSetting,
    ) -> Result<ShownKwhPrice, ErrorDto> {
        super::set_kwh_price_inner(&venue.ports().await, setting).await
    }

    /// Corrects the amount of a dated price of the kWh.
    #[tauri::command]
    #[specta::specta]
    pub async fn correct_kwh_price(
        venue: State<'_, VenueSettings>,
        id: Uuid,
        correction: KwhPriceCorrection,
    ) -> Result<ShownKwhPrice, ErrorDto> {
        super::correct_kwh_price_inner(&venue.ports().await, id, correction).await
    }

    /// Removes a dated price of the kWh.
    #[tauri::command]
    #[specta::specta]
    pub async fn remove_kwh_price(
        venue: State<'_, VenueSettings>,
        id: Uuid,
    ) -> Result<ShownKwhPrice, ErrorDto> {
        super::remove_kwh_price_inner(&venue.ports().await, id).await
    }
}
