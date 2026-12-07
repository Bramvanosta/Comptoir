//! The exact values beside the figures the core writes (CPT-14.5): what the tools of the local MCP
//! server answer next to an answer of the screens of M2, each amount, rate and number of hours as
//! an exact ratio, which the server gives with its decimal text rounded to the hundredth. The
//! interface never reads them: they cross to the assistant alone, so they have no TypeScript.

use serde::Serialize;

use super::full_costs::FullCostPartKind;
use super::products_to_sell::ProductSoldOnChannel;
use super::quantity::Ratio;

/// An answer as a screen shows it, every figure written, with the exact values of its figures
/// beside it under `exact`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WithExact<S, X> {
    #[serde(flatten)]
    pub shown: S,
    pub exact: X,
}

/// A dated amount of a setting of the venue, by its identifier: in euros.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactDatedAmount {
    pub id: String,
    pub amount: Ratio,
}

/// Dated production hours, by their identifier: the hours of a week, the weeks worked in a year
/// and the hours of a month they give.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactProductionHours {
    pub id: String,
    pub hours_per_week: Ratio,
    pub weeks_per_year: u32,
    pub hours_per_month: Ratio,
}

/// The hourly cost of the workshop on its day: the fixed charges of a month, the production hours
/// of a month and the cost of an hour, both `null` without production hours on that day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactWorkshopHourlyCost {
    pub fixed_charges_per_month: Ratio,
    pub production_hours_per_month: Option<Ratio>,
    pub per_hour: Option<Ratio>,
}

/// The settings of the work: the target hourly rate of today and each of its history, the
/// production hours of a month today and each of their history, and the hourly cost of the
/// workshop.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactWorkSettings {
    pub target_hourly_rate: Option<Ratio>,
    pub target_hourly_rates: Vec<ExactDatedAmount>,
    pub production_hours_per_month: Option<Ratio>,
    pub production_hours: Vec<ExactProductionHours>,
    pub workshop_hourly_cost: ExactWorkshopHourlyCost,
}

/// The price of the kWh of today and each of its history, in euros.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactKwhPrice {
    pub amount: Option<Ratio>,
    pub values: Vec<ExactDatedAmount>,
}

/// An amount of a fixed charge, by its identifier: as typed for its period, and for a month.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactFixedChargeAmount {
    pub id: String,
    pub amount: Ratio,
    pub per_month: Ratio,
}

/// A fixed charge, by its identifier: what it counts for a month today, and each of its amounts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactFixedCharge {
    pub id: String,
    pub per_month: Ratio,
    pub amounts: Vec<ExactFixedChargeAmount>,
}

/// The fixed charges: their total for a month today, each charge, and the hourly cost of the
/// workshop they give.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactFixedCharges {
    pub total_per_month: Ratio,
    pub charges: Vec<ExactFixedCharge>,
    pub workshop_hourly_cost: ExactWorkshopHourlyCost,
}

/// An appliance, by its identifier: its rated power in kilowatts and its utilisation in percent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactAppliance {
    pub id: String,
    pub power: Ratio,
    pub utilisation: Ratio,
}

/// The appliances of the venue and the price of the kWh of today, in euros.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactAppliances {
    pub appliances: Vec<ExactAppliance>,
    pub kwh_price: Option<Ratio>,
}

/// A channel, by its identifier: its default VAT rate and its target margin rate in percent, its
/// flat amount per piece in euros, each `null` until typed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactChannel {
    pub id: String,
    pub default_vat_rate: Option<Ratio>,
    pub flat_amount_per_piece: Option<Ratio>,
    pub target_margin_rate: Option<Ratio>,
}

/// A part of a full cost: its amount for the batch and for the reference quantity of the yield, in
/// euros, counted in the total or not.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactFullCostPart {
    pub part: FullCostPartKind,
    pub batch: Ratio,
    pub per_unit: Ratio,
}

/// A full cost with labour or without it: the batch and the reference quantity of the yield, in
/// euros, at least that much when it misses something, and its four parts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactFullCost {
    pub batch: Ratio,
    pub per_unit: Ratio,
    pub parts: Vec<ExactFullCostPart>,
}

/// The margin of one piece on a channel, with labour or without it: its price including tax, its
/// VAT rate and its price excluding tax, the cost before the channel, its packaging and the flat
/// amount of the channel, its full cost on the channel, its margin, its rate and its minimum price
/// including tax, and the target of the channel. Amounts in euros, rates in percent; the VAT rate,
/// the price excluding tax, the margin and its rate `null` when the VAT rate is missing, the
/// minimum price `null` without a target or when the cost is incomplete.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactMargin {
    pub price_including_tax: Ratio,
    pub vat_rate: Option<Ratio>,
    pub price_excluding_tax: Option<Ratio>,
    pub cost_before_the_channel: Ratio,
    pub packaging: Ratio,
    pub flat_amount: Option<Ratio>,
    pub full_cost: Ratio,
    pub margin: Option<Ratio>,
    pub rate: Option<Ratio>,
    pub minimum_price: Option<Ratio>,
    pub target: Option<Ratio>,
}

/// A channel as the page of a product shows it: its target in percent, `null` until typed, and the
/// margin of the product on it, `null` where it is not sold.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactChannelOfAProduct {
    pub target: Option<Ratio>,
    pub margin: Option<ExactMargin>,
}

/// The products sold on a channel as its table shows them, each with the exact values of its
/// margin beside it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductsSoldOnChannelWithExact {
    pub subject_to_vat: bool,
    pub products_shown: String,
    pub products: Vec<WithExact<ProductSoldOnChannel, ExactMargin>>,
}
