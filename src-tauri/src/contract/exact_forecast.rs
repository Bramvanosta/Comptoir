//! The exact values beside the figures of the forecast (CPT-27.17): what the reading tools of the
//! local MCP server answer next to an answer of the screens of Prévisionnel, each amount, rate and
//! number of hours Comptoir computes and writes rounded given as an exact ratio, which the server
//! gives with its decimal text rounded to the hundredth. A value the person typed is answered as
//! its field holds it, which is exact, and has none here. Each amount keeps the sign it is written
//! with (`− 6 198 €` is below zero). The interface never reads them: they cross to the assistant
//! alone, so they have no TypeScript.

use serde::Serialize;

use super::quantity::Ratio;

/// A line of figures, by its label, and the exact value written on it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactFigureLine {
    pub label: String,
    pub value: Ratio,
}

/// A row of a table of figures, by its label, and the exact value of each of its cells in the
/// order of the columns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactFigureRow {
    pub label: String,
    pub cells: Vec<Ratio>,
}

/// A table of figures: each of its rows in their order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactFigureTable {
    pub rows: Vec<ExactFigureRow>,
}

/// A sale listed: its turnover over the first year, in euros.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactListedSale {
    pub turnover: Ratio,
}

/// The sales: the turnover of the first year, then each sale in the order of the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactForecastSales {
    pub turnover: Ratio,
    pub sales: Vec<ExactListedSale>,
}

/// A line of a basket or of a market, by the identifier of its line: what it brings and what it
/// costs for its quantity, in euros.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactSaleLine {
    pub id: String,
    pub value: Ratio,
    pub cost: Ratio,
}

/// One unit of a sale, as its inspector counts it: what a basket, a market, a person of a
/// gathering or an amount brings and costs, in euros, its working time in minutes, and its cost
/// rate in percent for a market or an amount, `null` for the other ways.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactSaleUnit {
    pub value: Ratio,
    pub cost: Ratio,
    pub working_time: Option<Ratio>,
    pub cost_rate: Option<Ratio>,
}

/// One sale's inspector: its turnover over the first year, its unit, `null` when it has none, and
/// each line of its basket or its market.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactForecastSale {
    pub turnover: Ratio,
    pub unit: Option<ExactSaleUnit>,
    pub lines: Vec<ExactSaleLine>,
}

/// A charge listed, by its identifier: the amount kept, a month for a charge of each month, a year
/// for one of each year, at the start for one of the start; its rate in percent for a share of
/// sales.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactListedCharge {
    pub id: String,
    pub value: Ratio,
}

/// A person of the staff listed, by their identifier: their hourly cost and their cost over the
/// first year, in euros.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactListedStaffMember {
    pub id: String,
    pub hourly_cost: Ratio,
    pub year: Ratio,
}

/// The charges: what the first year pays, start aside, each charge, the person's hours of a month
/// on average, `null` until typed, and each person of the staff.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactForecastCharges {
    pub of_the_first_year: Ratio,
    pub charges: Vec<ExactListedCharge>,
    pub hours_a_month: Option<Ratio>,
    pub staff: Vec<ExactListedStaffMember>,
}

/// One person of the staff: their hours over the year and what they cost, in euros.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactStaffMember {
    pub hours_of_the_year: Ratio,
    pub cost_of_the_year: Ratio,
}

/// An investment listed: its amount kept, in euros.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactListedInvestment {
    pub kept: Ratio,
}

/// The investments: the amounts kept, low and high added, then each investment in the order of
/// the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactInvestments {
    pub kept: Ratio,
    pub low: Ratio,
    pub high: Ratio,
    pub investments: Vec<ExactListedInvestment>,
}

/// One investment: its depreciation a year, `null` when it is not depreciated.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactInvestment {
    pub per_year: Option<Ratio>,
}

/// A loan or an aid, by its identifier: its amount, and the payment of a month of a loan, `null`
/// for an aid.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactFinancingRow {
    pub id: String,
    pub amount: Ratio,
    pub payment: Option<Ratio>,
}

/// The financing: the needs at the start, the own contribution, each loan and aid, each line of
/// the start and what is left on the account at the start, and each aid in its month.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactFinancing {
    pub needs: Ratio,
    pub own_contribution: Ratio,
    pub financing: Vec<ExactFinancingRow>,
    pub start: Vec<ExactFigureLine>,
    pub left: Ratio,
    pub aids: Vec<ExactFigureLine>,
}

/// One loan: the payment of a month and the interest over its duration, in euros.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactLoan {
    pub payment: Ratio,
    pub interest: Ratio,
}

/// The break-even of the first year: the turnover forecast, and the turnover that covers the
/// charges without pay and with the pay aimed for, each `null` when none reaches it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactBreakEven {
    pub turnover: Ratio,
    pub without_pay: Option<Ratio>,
    pub with_pay: Option<Ratio>,
}

/// A sale of the first year, by its identifier: its turnover, its variable costs in euros and its
/// margin rate in percent, `null` without turnover.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactSaleOfTheYear {
    pub id: String,
    pub turnover: Ratio,
    pub variable_costs: Ratio,
    pub margin_rate: Option<Ratio>,
}

/// What is left: a month on average, in euros, and an hour over the person's hours, `null` until
/// they are typed or with a cost missing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactWhatIsLeft {
    pub a_month: Ratio,
    pub an_hour: Option<Ratio>,
}

/// The summary of the first year: each line of the statement, the break-even, each sale and what
/// is left.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactForecastSummary {
    pub statement: Vec<ExactFigureLine>,
    pub break_even: ExactBreakEven,
    pub sales: Vec<ExactSaleOfTheYear>,
    pub what_is_left: ExactWhatIsLeft,
}

/// The lowest point of the account over the first year: its month (`2027-03`) and the account at
/// its end, in euros.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactLowestCash {
    pub month: String,
    pub amount: Ratio,
}

/// The cash plan of the first year: its lowest point and the account month by month.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactForecastCash {
    pub lowest: ExactLowestCash,
    pub table: ExactFigureTable,
}

/// A scenario: its comparison with the base, what it leaves a month and its lowest cash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactScenario {
    pub comparison: ExactFigureTable,
    pub left_a_month: Ratio,
    pub lowest: ExactLowestCash,
}
