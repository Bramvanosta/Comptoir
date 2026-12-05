//! The operations of the purchase prices: list the prices of an offer, add one, correct one and
//! remove one, each answering the JSON of the route of the TypeScript server it replaced (removed
//! in CPT-06.20) and its refusals as the typed error, with the code of the route as its kind.

use std::fmt::Display;

use comptoir_journal::WriteFailure;
use comptoir_kernel::{
    Amount, Sign, shown_amount, shown_amount_value, shown_day, shown_day_of_the_year, typed_day,
};
use comptoir_purchasing::{
    self as purchasing, AddPurchasePriceOutcome, AddPurchasePricePorts, AddPurchasePriceRequest,
    CorrectPurchasePriceOutcome, CorrectPurchasePricePorts, CorrectPurchasePriceRequest,
    ListPurchasePricesOfOfferPorts, ListPurchasePricesOutcome, RemovePurchasePriceOutcome,
    RemovePurchasePricePorts, RemovePurchasePriceRequest, add_purchase_price,
    correct_purchase_price, list_purchase_prices_of_offer, remove_purchase_price,
};
use uuid::Uuid;

use super::input::typed_amount;
use crate::contract::{
    DateAlreadyPriced, ErrorDto, OfferPurchasePrices, PriceStanding, PurchasePrice,
    PurchasePriceAddition, PurchasePriceCorrection, Ratio, ShownPurchasePrice, ShownPurchasePrices,
    TypedRefusal, sentence_of,
};
use crate::purchasing::{PurchasingPorts, PurchasingUnit};

/// The purchase prices of the offer that has the identifier, from the latest to the earliest, the
/// one that is its current price today at the venue, and that day.
pub async fn list_purchase_prices_of_offer_inner<U, A, R, E>(
    ports: &PurchasingPorts<'_, U, A, R>,
    offer_id: Uuid,
) -> Result<OfferPurchasePrices, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    let of_the_offer = prices_of_offer(ports, offer_id).await?;
    Ok(OfferPurchasePrices {
        prices: of_the_offer.prices.iter().map(price_of).collect(),
        current_price_id: of_the_offer
            .current_price
            .map(|price| price.id().to_string()),
        today: of_the_offer.today.to_string(),
    })
}

/// The purchase prices of the offer that has the identifier as the panel of the prices shows them,
/// from the earliest to the latest, each with where it stands today at the venue, its values
/// written and what its point is drawn with: the current price, the prices before it past, and
/// those after it waiting, every price waiting when none is current.
pub async fn list_shown_purchase_prices_of_offer_inner<U, A, R, E>(
    ports: &PurchasingPorts<'_, U, A, R>,
    offer_id: Uuid,
) -> Result<ShownPurchasePrices, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    let of_the_offer = prices_of_offer(ports, offer_id).await?;
    let current = of_the_offer.current_price.as_ref().and_then(|current| {
        of_the_offer
            .prices
            .iter()
            .position(|price| price.id() == current.id())
    });
    // Listed from the latest: those before the current price wait, those after it are past.
    let mut prices: Vec<ShownPurchasePrice> = of_the_offer
        .prices
        .iter()
        .enumerate()
        .map(|(place, price)| {
            let standing = match current {
                Some(current) if place == current => PriceStanding::Current,
                Some(current) if place > current => PriceStanding::Past,
                _ => PriceStanding::Waiting,
            };
            shown_price(price, standing)
        })
        .collect();
    prices.reverse();
    Ok(ShownPurchasePrices {
        prices,
        today: of_the_offer.today.to_string(),
        today_shown: shown_day(&of_the_offer.today),
        drawn_today: of_the_offer.today.days_since_1970(),
    })
}

/// The prices of the offer that has the identifier, or its refusal.
async fn prices_of_offer<U, A, R, E>(
    ports: &PurchasingPorts<'_, U, A, R>,
    offer_id: Uuid,
) -> Result<purchasing::PurchasePricesOfOffer, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    let listed = list_purchase_prices_of_offer(
        ListPurchasePricesOfOfferPorts {
            offers: ports.unit,
            prices: ports.unit,
            station_time: ports.station_time,
        },
        offer_id.into(),
    )
    .await
    .map_err(ErrorDto::database)?;
    listed.map_err(|refusal| match refusal.outcome {
        ListPurchasePricesOutcome::UnknownOffer => ErrorDto::UnknownOffer {
            message: sentence_of(&refusal.message),
        },
    })
}

/// Adds a dated purchase price to the offer that has the identifier, its creation journaled with
/// the actor of the ports.
pub async fn add_purchase_price_inner<U, A, R, E>(
    ports: &PurchasingPorts<'_, U, A, R>,
    offer_id: Uuid,
    addition: PurchasePriceAddition,
) -> Result<PurchasePrice, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    // The day is sent as typed, in French (`30 nov. 2026`, `30/11`) or as the wire writes it, and
    // read against today at the venue; a day left empty, or one no day is read from, is said so.
    let date = typed_day(&addition.date, &ports.station_time.today()).map_err(|refusal| {
        let reason = if addition.date.trim().is_empty() {
            TypedRefusal::Empty
        } else {
            TypedRefusal::NotADay
        };
        ErrorDto::refused_as_typed("date", reason, &refusal.message)
    })?;
    let request = AddPurchasePriceRequest {
        offer_id: offer_id.into(),
        date,
        amount: typed_amount("amount", &addition.amount)?,
        actor: ports.actor.clone(),
    };
    let ports = AddPurchasePricePorts {
        writes: ports.unit,
        ids: ports.ids,
        station_time: ports.station_time,
    };
    let added = add_purchase_price(ports, request).await.map_err(failed)?;
    added.map(|price| price_of(&price)).map_err(|refusal| {
        let message = sentence_of(&refusal.message);
        match refusal.outcome {
            AddPurchasePriceOutcome::InvalidDate => {
                ErrorDto::invalid_input("date", &refusal.message)
            }
            AddPurchasePriceOutcome::InvalidAmount => amount_refused(&refusal.message),
            AddPurchasePriceOutcome::UnknownOffer => ErrorDto::UnknownOffer { message },
            AddPurchasePriceOutcome::DateAlreadyPriced { date } => ErrorDto::DateAlreadyPriced {
                message,
                data: DateAlreadyPriced {
                    date: date.to_string(),
                    day: shown_day(&date),
                },
            },
        }
    })
}

/// Corrects the amount of the purchase price that has the identifier, the correction journaled
/// with the actor of the ports.
pub async fn correct_purchase_price_inner<U, A, R, E>(
    ports: &PurchasingPorts<'_, U, A, R>,
    id: Uuid,
    correction: PurchasePriceCorrection,
) -> Result<PurchasePrice, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    let request = CorrectPurchasePriceRequest {
        id: id.into(),
        amount: typed_amount("amount", &correction.amount)?,
        actor: ports.actor.clone(),
    };
    let ports = CorrectPurchasePricePorts { writes: ports.unit };
    let corrected = correct_purchase_price(ports, request)
        .await
        .map_err(failed)?;
    corrected
        .map(|correction| price_of(&correction.price))
        .map_err(|refusal| match refusal.outcome {
            CorrectPurchasePriceOutcome::InvalidAmount => amount_refused(&refusal.message),
            CorrectPurchasePriceOutcome::UnknownPurchasePrice => ErrorDto::UnknownPurchasePrice {
                message: sentence_of(&refusal.message),
            },
        })
}

/// The refusal of an amount the domain refused with its message: one below zero.
pub(super) fn amount_refused(message: &str) -> ErrorDto {
    ErrorDto::refused_as_typed("amount", TypedRefusal::BelowZero, message)
}

/// Removes the purchase price that has the identifier, its deletion journaled with the actor of
/// the ports.
pub async fn remove_purchase_price_inner<U, A, R, E>(
    ports: &PurchasingPorts<'_, U, A, R>,
    id: Uuid,
) -> Result<(), ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    let request = RemovePurchasePriceRequest {
        id: id.into(),
        actor: ports.actor.clone(),
    };
    let removed = remove_purchase_price(RemovePurchasePricePorts { writes: ports.unit }, request)
        .await
        .map_err(failed)?;
    removed.map_err(|refusal| match refusal.outcome {
        RemovePurchasePriceOutcome::UnknownPurchasePrice => ErrorDto::UnknownPurchasePrice {
            message: sentence_of(&refusal.message),
        },
    })
}

/// The failure of a unit, which the database's message says.
fn failed<E: Display>(failure: WriteFailure<E>) -> ErrorDto {
    ErrorDto::database(failure)
}

/// A purchase price as the routes answered it.
fn price_of(price: &purchasing::PurchasePrice) -> PurchasePrice {
    PurchasePrice {
        id: price.id().to_string(),
        offer_id: price.offer_id().to_string(),
        date: price.date().to_string(),
        amount: Ratio::of(price.amount().euros()),
    }
}

/// A purchase price as the panel of the prices shows it, where it stands given.
fn shown_price(price: &purchasing::PurchasePrice, standing: PriceStanding) -> ShownPurchasePrice {
    ShownPurchasePrice {
        id: price.id().to_string(),
        standing,
        amount: shown_amount(price.amount()),
        value: shown_amount_value(price.amount()),
        day: shown_day(price.date()),
        day_of_the_year: shown_day_of_the_year(price.date()),
        drawn_day: price.date().days_since_1970(),
        drawn_amount: drawn_cents(price.amount()),
    }
}

/// An amount as a curve is drawn with: its whole number of cents, rounded half away from zero,
/// held at the bounds of an `i32` past them, which no price reaches.
fn drawn_cents(amount: &Amount) -> i32 {
    let cents = amount.rounded_to_cents();
    i32::try_from(&cents).unwrap_or(if amount.sign() == Sign::Negative {
        i32::MIN
    } else {
        i32::MAX
    })
}

/// The Tauri commands of the purchase prices, each its operation on the Purchasing of the
/// application, the actor of each write the one Purchasing is composed with.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{
        ErrorDto, PurchasePrice, PurchasePriceAddition, PurchasePriceCorrection,
        ShownPurchasePrices,
    };
    use crate::purchasing::Purchasing;

    /// The purchase prices of an offer as the panel of the prices shows them, from the earliest.
    #[tauri::command]
    #[specta::specta]
    pub async fn list_purchase_prices_of_offer(
        purchasing: State<'_, Purchasing>,
        offer_id: Uuid,
    ) -> Result<ShownPurchasePrices, ErrorDto> {
        super::list_shown_purchase_prices_of_offer_inner(&purchasing.ports().await, offer_id).await
    }

    /// Adds a dated purchase price to an offer.
    #[tauri::command]
    #[specta::specta]
    pub async fn add_purchase_price(
        purchasing: State<'_, Purchasing>,
        offer_id: Uuid,
        addition: PurchasePriceAddition,
    ) -> Result<PurchasePrice, ErrorDto> {
        super::add_purchase_price_inner(&purchasing.ports().await, offer_id, addition).await
    }

    /// Corrects the amount of a purchase price.
    #[tauri::command]
    #[specta::specta]
    pub async fn correct_purchase_price(
        purchasing: State<'_, Purchasing>,
        id: Uuid,
        correction: PurchasePriceCorrection,
    ) -> Result<PurchasePrice, ErrorDto> {
        super::correct_purchase_price_inner(&purchasing.ports().await, id, correction).await
    }

    /// Removes a purchase price.
    #[tauri::command]
    #[specta::specta]
    pub async fn remove_purchase_price(
        purchasing: State<'_, Purchasing>,
        id: Uuid,
    ) -> Result<(), ErrorDto> {
        super::remove_purchase_price_inner(&purchasing.ports().await, id).await
    }
}
