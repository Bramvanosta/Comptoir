//! The wire types of the purchase prices, in the shape of the JSON of the routes of the TypeScript
//! server they replaced (removed in CPT-06.20). A date is a day of the calendar written as the
//! year, the month and the day (`2025-11-12`), read as a text whose shape the operation checks; an
//! amount is an exact number of euros, excluding tax, as a ratio.

use serde::{Deserialize, Serialize};
use specta::Type;

use super::quantity::Ratio;

/// A purchase price: the dated price of an offer, the amount of its pack from `date`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PurchasePrice {
    pub id: String,
    pub offer_id: String,
    pub date: String,
    pub amount: Ratio,
}

/// The purchase prices of one offer, from the latest to the earliest, a price dated after today
/// included, which waits. `currentPriceId` names its current price, the first dated today or
/// before, `null` without one; `today` is the day at the venue the current price is read for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct OfferPurchasePrices {
    pub prices: Vec<PurchasePrice>,
    pub current_price_id: Option<String>,
    pub today: String,
}

/// Where a price stands in time: past, the current price, or waiting for its day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum PriceStanding {
    Past,
    Current,
    Waiting,
}

/// A purchase price as the panel of the prices shows it: where it stands, its amount written
/// (`9,40 €`) and as a field holds it (`9,40`), its day written (`12 nov. 2026`) and without its
/// year (`12 nov.`), and what its point is drawn with, never shown: its day as a whole number of
/// days since 1 January 1970 and its amount as a whole number of cents, rounded half away from
/// zero.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownPurchasePrice {
    pub id: String,
    pub standing: PriceStanding,
    pub amount: String,
    pub value: String,
    pub day: String,
    pub day_of_the_year: String,
    pub drawn_day: i32,
    pub drawn_amount: i32,
}

/// The purchase prices of one offer as the panel of the prices shows them, from the earliest to the
/// latest, a price that waits included; `today`, the day at the venue the standings are read for,
/// as the wire writes it (`2026-11-30`), the same written as the field of the day of a price holds
/// it (`30 nov. 2026`), and as a number of days to draw with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownPurchasePrices {
    pub prices: Vec<ShownPurchasePrice>,
    pub today: String,
    pub today_shown: String,
    pub drawn_today: i32,
}

/// What adds a purchase price to an offer: the day it applies from, as typed in French
/// (`30 nov. 2026`, `30 novembre 2026`, `30/11/2026`, `30/11`, `30 nov.`, without a year this
/// year at the venue) or as the wire writes it (`2026-11-30`), 2000-01-01 or later and the day
/// after today at the venue at the latest, one price per day, and the amount of the pack in
/// euros as typed, zero or more, such as `9,40`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct PurchasePriceAddition {
    pub date: String,
    pub amount: String,
}

/// What corrects a purchase price: its amount in euros as typed, such as `9,40`. Its date and its
/// offer do not change.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct PurchasePriceCorrection {
    pub amount: String,
}

/// The date that already has a purchase price of the offer, and its day written (`12 nov. 2026`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct DateAlreadyPriced {
    pub date: String,
    pub day: String,
}
