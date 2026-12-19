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

/// A full cost of the parts counted: the batch and the reference quantity of the yield, in
/// euros, at least that much when it misses something, and its four parts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactFullCost {
    pub batch: Ratio,
    pub per_unit: Ratio,
    pub parts: Vec<ExactFullCostPart>,
}

/// The margin of one piece on a channel, on the parts counted: its price including tax, its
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

/// The supplier report (CPT-16.5): each article cheaper elsewhere and each price changed, by its
/// offer, in the order of the report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactSupplierReport {
    pub cheaper_elsewhere: Vec<ExactCheaperElsewhere>,
    pub changed_prices: Vec<ExactChangedPrice>,
}

/// An article cheaper elsewhere, by the offer cheapest: the unit price of its preferred offer and
/// of the cheapest, how much less the cheapest costs, in euros for the reference quantity, and
/// that difference in percent of the preferred unit price, `null` against a preferred unit price of
/// zero.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactCheaperElsewhere {
    pub offer_id: String,
    pub preferred_unit_price: Ratio,
    pub cheapest_unit_price: Ratio,
    pub difference: Ratio,
    pub difference_percent: Option<Ratio>,
}

/// A price changed, by its offer: the amount of its pack now and before, in euros, the unit price
/// each gives, `null` when the pack does not convert, and the change in percent of the price
/// before, `null` from a price of zero.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactChangedPrice {
    pub offer_id: String,
    pub amount: Ratio,
    pub amount_before: Ratio,
    pub unit_price: Option<Ratio>,
    pub unit_price_before: Option<Ratio>,
    pub change_percent: Option<Ratio>,
}

/// The purchases of one supplier (CPT-16.5): each offer and each curve, by its offer, in their
/// order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactPurchasesOfSupplier {
    pub offers: Vec<ExactOfferBought>,
    pub curves: Vec<ExactPriceCurve>,
}

/// An offer of a supplier: the amount of its pack today and the unit price it gives, in euros,
/// each `null` without a price or a pack that converts, and its change since the day in percent,
/// `null` when it did not change or changed from zero.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactOfferBought {
    pub offer_id: String,
    pub amount: Option<Ratio>,
    pub unit_price: Option<Ratio>,
    pub change_percent: Option<Ratio>,
}

/// The curve of an offer: each price by its identifier, from the earliest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactPriceCurve {
    pub offer_id: String,
    pub prices: Vec<ExactCurvePrice>,
}

/// A price of a curve: the amount of its pack and the figure the curve draws, the unit price it
/// gives or the amount of the pack when the pack does not convert, in euros.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactCurvePrice {
    pub id: String,
    pub amount: Ratio,
    pub figure: Ratio,
}

/// The offers of an article compared (CPT-16.5): each offer, in their order, and what retaining
/// the one selected would change, `null` for the preferred one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactOfferComparison {
    pub offers: Vec<ExactComparedOffer>,
    pub if_chosen: Option<ExactIfChosen>,
}

/// An offer compared: the amount of its pack and the unit price it gives, in euros, each `null`
/// without a price or a pack that converts, and its difference per unit with the preferred one, in
/// euros and in percent of the preferred unit price, `null` where there is none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactComparedOffer {
    pub offer_id: String,
    pub amount: Option<Ratio>,
    pub unit_price: Option<Ratio>,
    pub difference: Option<Ratio>,
    pub difference_percent: Option<Ratio>,
}

/// What retaining an offer would change: each recipe whose cost changes, in their order, with its
/// rate on the channel in percent, `null` where it has none there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactIfChosen {
    pub recipes: Vec<ExactRecipeCostChanged>,
}

/// A recipe whose cost changes: its cost per unit before and after, in euros, and its rate on the
/// channel after, in percent, `null` where it has none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactRecipeCostChanged {
    pub recipe_id: String,
    pub before: Ratio,
    pub after: Ratio,
    pub rate: Option<Ratio>,
}

/// The last change of a price (CPT-16.5): the amount of the pack before and now, in euros, and each
/// recipe whose cost changed, in their order, its rate `null`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactPriceChange {
    pub amount_before: Ratio,
    pub amount: Ratio,
    pub recipes: Vec<ExactRecipeCostChanged>,
}

/// The list of the invoices (CPT-29.10): the amount of each invoice, by its identifier, in the
/// order of the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactInvoices {
    pub invoices: Vec<ExactListedInvoice>,
}

/// An invoice of the list: the amount the venue counts, excluding VAT at a venue subject to VAT,
/// including it at one that is not, in euros, `null` before its reading.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactListedInvoice {
    pub invoice_id: String,
    pub amount: Option<Ratio>,
}

/// One invoice (CPT-29.10): the amount the venue counts and the total of its lines, in euros,
/// each `null` when there is none, and each line in their order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactInvoice {
    pub amount: Option<Ratio>,
    pub lines_total: Option<Ratio>,
    pub lines: Vec<ExactInvoiceLine>,
}

/// A line of an invoice, by its identifier: its quantity, its unit price and its amount as
/// printed or corrected, the amount computed when none is printed, each `null` when there is
/// none; and the price it gives the offer it is linked to, `null` for a line that gives none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactInvoiceLine {
    pub line_id: String,
    pub quantity: Option<Ratio>,
    pub unit_price: Option<Ratio>,
    pub amount: Option<Ratio>,
    pub price: Option<ExactLinePrice>,
}

/// The price a line gives its offer, as the venue counts it: one pack of the offer and the unit
/// price it gives (`null` when the pack does not convert), in euros; the price of the offer before
/// the invoice's day, `null` for a first price; the price the recording of this invoice wrote,
/// once it is recorded, or the price of the offer the line matched, for which nothing is written,
/// each `null` otherwise; and whether recording the invoice writes it, for an invoice to review.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactLinePrice {
    pub amount: Ratio,
    pub unit_price: Option<Ratio>,
    pub before: Option<Ratio>,
    pub wrote: Option<ExactPurchasePriceOfALine>,
    pub matched: Option<ExactPurchasePriceOfALine>,
    pub to_write: bool,
}

/// A purchase price of the offer of a line: its identifier, its day (`2026-11-17`) and the amount
/// of its pack, in euros.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactPurchasePriceOfALine {
    pub purchase_price_id: String,
    pub day: String,
    pub amount: Ratio,
}

/// The spending of a period (CPT-29.10): its total and each supplier in the order of the list, in
/// euros, with its share of the total in percent, `null` without an invoice or while the total is
/// zero.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactSpending {
    pub total: Ratio,
    pub suppliers: Vec<ExactSupplierSpending>,
}

/// A supplier of the spending, by its identifier.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactSupplierSpending {
    pub supplier_id: String,
    pub amount: Ratio,
    pub share_percent: Option<Ratio>,
}

/// The spending of one supplier (CPT-29.10): its amount over the period and its share of the
/// period's total in percent, `null` without an invoice or while the total is zero; each month of
/// the period by its month (`2026-11`) and their total; each article bought there most by its
/// identifier, in their order; and the rest, without the lines gone since, and those lines, as
/// the inspector shows them, each `null` when it shows none; in euros.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactSpendingOfSupplier {
    pub amount: Ratio,
    pub share_percent: Option<Ratio>,
    pub months: Vec<ExactMonthSpent>,
    pub months_total: Ratio,
    pub bought_most: Vec<ExactArticleBought>,
    pub rest: Option<Ratio>,
    pub lines_gone: Option<Ratio>,
}

/// A month of a supplier's spending.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactMonthSpent {
    pub month: String,
    pub amount: Ratio,
}

/// An article bought from a supplier, by its identifier.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactArticleBought {
    pub article_id: String,
    pub amount: Ratio,
}
