//! The wire types of the purchase prices, in the shape of the JSON of the routes of the TypeScript
//! server they replaced (removed in CPT-06.20). A date is a day of the calendar written as the
//! year, the month and the day (`2025-11-12`), read as a text whose shape the operation checks; an
//! amount is an exact number of euros, excluding tax, as a ratio.

use serde::{Deserialize, Serialize};
use specta::Type;

use super::offers::DifferenceWay;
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

/// A purchase price as the panel of the prices shows it: where it stands, the amount of its pack
/// written (`2,23 €`) and as a field holds it (`2,23`), its day written (`12 nov. 2026`), without
/// its year (`12 nov.`) and as a line writes it beside a figure, without its year when it is of
/// this year at the venue; its amount in the unit of the figure of the section (`8,92 €`, for
/// the reference quantity of the article, the amount of the pack when the pack does not convert),
/// its change from the price before it in that unit, `null` for the first; and what its point
/// is drawn with, never shown: its day as a whole number of days since 1 January 1970 and its
/// amount in the unit of the figure as a whole number of hundredths of a cent, rounded half away
/// from zero. Its source, for a price an invoice recorded wrote or corrected (CPT-29.17), `null`
/// for a price typed by hand and on the curves of the supplier report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownPurchasePrice {
    pub id: String,
    pub standing: PriceStanding,
    pub amount: String,
    pub value: String,
    pub day: String,
    pub day_of_the_year: String,
    pub day_beside: String,
    pub shown: String,
    pub change: Option<PriceChange>,
    pub drawn_day: i32,
    pub drawn_shown: i32,
    pub source: Option<ShownPriceSource>,
}

/// Where a price came from, as "D'où vient ce prix" shows it (`M5-prix-enregistres`): the invoice
/// whose recording wrote or corrected it, which the line opens, its title (`Facture EX-2041`), its
/// supplier and its day (`Laiterie exemple, 28 nov. 2026`); and, as "Enregistré par" shows it, who
/// recorded it (`Ce poste`) and when (`aujourd'hui à 14:12`), `null` when the journal holds no
/// write of the recording, an invoice of the example data loaded without one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownPriceSource {
    pub invoice_id: String,
    pub title: String,
    pub detail: String,
    pub recorded_by: Option<String>,
    pub recorded_when: Option<String>,
}

/// How a price changed from the one before it, in the unit of the figure: its way, up, down or
/// the same once its percentage is written to one decimal, and its difference written with its
/// sign, in euros (`-0,18 €`, `+1,30 €`) and in percent of the price before it (`-4,1 %`),
/// `null` when the price before it was zero, which no percentage compares with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct PriceChange {
    pub way: DifferenceWay,
    pub amount: String,
    pub percent: Option<String>,
}

/// A day the axis of the curve of the prices may mark, the first or the fifteenth of a month:
/// the number it is drawn at, as the days of the prices are, the day without its year (`1 mars`),
/// its month alone (`mars`) and with its year (`mars 2026`), whether it is the first of its
/// month, and its year as a number, never shown, which tells the marks of two years apart.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MarkOfTheAxis {
    pub drawn_day: i32,
    pub day: String,
    pub month: String,
    pub month_of_the_year: String,
    pub is_first_of_a_month: bool,
    pub drawn_year: i32,
}

/// The purchase prices of one offer as the panel of the prices shows them, from the earliest to the
/// latest, a price that waits included, and how many they are, written (`30`); the word of the
/// reference unit of the article their amounts in the unit of the figure are for (`kg`, `l`,
/// `pièce`), `null` when the pack does not convert and those amounts are the pack's; `today`, the
/// day at the venue the standings are read for, as the wire writes it (`2026-11-30`), the same
/// written as the field of the day of a price holds it (`30 nov. 2026`), and as a number of days
/// to draw with; and the days the axis of the curve may mark, from the first price to today.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownPurchasePrices {
    pub prices: Vec<ShownPurchasePrice>,
    pub count_shown: String,
    pub per: Option<String>,
    pub today: String,
    pub today_shown: String,
    pub drawn_today: i32,
    pub marks: Vec<MarkOfTheAxis>,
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
