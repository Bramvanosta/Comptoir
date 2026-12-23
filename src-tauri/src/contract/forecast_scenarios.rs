//! The wire types of the scenarios and the sensitivity of the forecast (CPT-27.24): the scenarios
//! as the toolbar of `Previsionnel-scenario` lists them, one scenario with what it changes, each
//! change before and after, its comparison with the base on the first year and its inspector,
//! and the sensitivity, each figure, tone and sentence written by the core; and what a person
//! sends, as typed.

use rmcp::schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use specta::Type;
use uuid::Uuid;

use super::forecast::SaleWayKey;
use super::forecast_figures::{
    AgainstTheAim, FigureLine, FigureTable, FigureTone, ForecastToolbar,
};

/// A scenario as the toolbar's segmented control names it, after "Base": its identifier and its
/// name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ScenarioTab {
    pub id: String,
    pub name: String,
}

/// The scenarios of the forecast: the toolbar's title and subtitle (`Scénarios`, `2 scénarios à
/// côté de la base`), and each scenario in the order it was created.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownScenarios {
    pub toolbar: ForecastToolbar,
    pub scenarios: Vec<ScenarioTab>,
}

/// What a change of a scenario is about: every sale, one sale, a charge, an investment, a loan,
/// or the net pay aimed for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ScenarioChangeOf {
    EverySale,
    Sale,
    Charge,
    Investment,
    Loan,
    NetPayAimedFor,
}

/// A row of "Ce qui change", as the mockup writes it: the identifier of the change, what it is
/// about and the identifier of its sale, charge, investment or loan (`null` for every sale and
/// the pay), the way of its sale (`null` otherwise), its title (`Goûters d'entreprise`), its
/// subtitle (`montant sur l'année`), the value of the base (`4 000 €`, `null` when the base no
/// longer holds what it changes), the value it sets (`3 000 €`), and the tone of the change, good
/// when it is better for the person, bad when worse, muted when neither.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ScenarioChangeRow {
    pub id: String,
    pub of: ScenarioChangeOf,
    pub object_id: Option<String>,
    pub way: Option<SaleWayKey>,
    pub title: String,
    pub subtitle: String,
    pub before: Option<String>,
    pub after: String,
    pub tone: FigureTone,
}

/// "Ce qui change": its title, its subtitle (`2 changements`) and each change in the order it was
/// made.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ScenarioChangesShown {
    pub title: String,
    pub subtitle: String,
    pub rows: Vec<ScenarioChangeRow>,
}

/// "Ce qui te reste" in the inspector of a scenario: its title, its subtitle (`par mois,
/// prudent`), what is left a month (`836 €`) and its tone, and what it is against the pay aimed
/// for (`964 € sous l'objectif`), `null` without a pay aimed for or with a cost missing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ScenarioLeftShown {
    pub title: String,
    pub subtitle: String,
    pub value: String,
    pub tone: FigureTone,
    pub against_the_aim: Option<AgainstTheAim>,
}

/// "La trésorerie" in the inspector of a scenario: its title, its subtitle (`prudent`), its lowest
/// point (`Au plus bas, fin décembre`, `281 €`) and what it says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ScenarioCashShown {
    pub title: String,
    pub subtitle: String,
    pub lowest: FigureLine,
    pub text: String,
}

/// The inspector of a scenario: what is left a month, and the cash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ScenarioInspector {
    pub left: ScenarioLeftShown,
    pub cash: ScenarioCashShown,
}

/// One scenario as `Previsionnel-scenario` draws it: its identifier and its name, the scenarios of
/// the toolbar, what it changes, its comparison with the base on the first year (`Comparé à la
/// base`, the base's, the scenario's and the difference of each line, `aucun` for none), and its
/// inspector.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownScenario {
    pub id: String,
    pub name: String,
    pub scenarios: ShownScenarios,
    pub changes: ScenarioChangesShown,
    pub comparison: FigureTable,
    pub inspector: ScenarioInspector,
}

/// What the pay and the cash become when the sales vary: the first year of the base scenario and
/// with every sale at 80, 90, 110 and 120 %, each row its turnover, what is left a month and its
/// lowest cash, and what it says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownSensitivity {
    pub table: FigureTable,
    pub text: String,
}

/// The base chosen on `Previsionnel-scenario` (CPT-27.14): the scenarios of the toolbar, "Ce qui
/// change" without a change and what it says of the base, and the inspector of the base, what it
/// leaves a month and its lowest cash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownBaseScenario {
    pub scenarios: ShownScenarios,
    pub changes: ScenarioChangesShown,
    pub said: String,
    pub inspector: ScenarioInspector,
}

/// Which value of a sale a change sets, as `SaleValueGiven` names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ScenarioSaleValue {
    VisitorsInWinter,
    VisitorsInSummer,
    BasketLine,
    MarketPieces,
    Markets,
    PeopleInWinter,
    PeopleInSummer,
    Dates,
    Amount,
}

/// How the value a change sets is typed: a percentage, a number, a figure for each month, an
/// amount.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ScenarioValueTyped {
    Percentage,
    Number,
    Months,
    Amount,
}

/// A value a change can set, as "Ajouter un changement" offers it: which value of a sale (`null`
/// but for a sale), the identifier of its line of a basket or of a market (`null` otherwise), what
/// it is (`clients par jour en hiver`, `montant sur l'année`, as a row of "Ce qui change" says it),
/// its value in the base (`35`, `4 000 €`, `100 %`, `à donner`, the sum of the twelve months for
/// the markets and the dates) and how it is typed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ScenarioValueChoice {
    pub sale_value: Option<ScenarioSaleValue>,
    pub line_id: Option<String>,
    pub label: String,
    pub before: String,
    pub typed: ScenarioValueTyped,
}

/// What a change can be about: every sale, a sale, a charge, an investment, a loan or the pay
/// aimed for, the identifier of what it is (`null` for every sale and the pay), the way of a sale,
/// its title as a row of "Ce qui change" says it, and the values a change of it can set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ScenarioSubject {
    pub of: ScenarioChangeOf,
    pub object_id: Option<String>,
    pub way: Option<SaleWayKey>,
    pub title: String,
    pub values: Vec<ScenarioValueChoice>,
}

/// What a change of a scenario can set (CPT-27.14): every sale by a percentage, then each sale,
/// each charge with an amount, each investment, each loan and the pay aimed for, in the order of
/// their screens, each value beside its value in the base.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownScenarioChoices {
    pub subjects: Vec<ScenarioSubject>,
}

/// A percentage of every sale as typed (`80 %`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct PercentageGiven {
    pub percentage: String,
}

/// A number of a sale as typed: visitors a day, participants.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct NumberGiven {
    pub number: String,
}

/// The quantity of a line of a basket or the pieces of a product at a market, as typed, with the
/// identifier of its line.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct LineNumberGiven {
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub line_id: Uuid,
    pub number: String,
}

/// The twelve months of a sale as typed, from the first month: its markets or its dates.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct MonthsGiven {
    pub months: Vec<String>,
}

/// An amount as typed.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct AmountGiven {
    pub amount: String,
}

/// The value of one sale a change sets, told apart by what it is.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(tag = "of", rename_all = "snake_case")]
#[schemars(crate = "rmcp::schemars")]
pub enum SaleValueGiven {
    VisitorsInWinter(NumberGiven),
    VisitorsInSummer(NumberGiven),
    BasketLine(LineNumberGiven),
    MarketPieces(LineNumberGiven),
    Markets(MonthsGiven),
    PeopleInWinter(NumberGiven),
    PeopleInSummer(NumberGiven),
    Dates(MonthsGiven),
    Amount(AmountGiven),
}

/// A change of one sale: the sale, and the value it sets.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct SaleChangeGiven {
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub sale_id: Uuid,
    pub value: SaleValueGiven,
}

/// The amount kept of a charge or of an investment, or the amount of a loan, a change sets, as
/// typed, with the identifier of what it changes.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct AmountOfGiven {
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub id: Uuid,
    pub amount: String,
}

/// What a change of a scenario sets, as typed, told apart by what it is about.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(tag = "of", rename_all = "snake_case")]
#[schemars(crate = "rmcp::schemars")]
pub enum ScenarioChangeGiven {
    EverySale(PercentageGiven),
    Sale(SaleChangeGiven),
    Charge(AmountOfGiven),
    Investment(AmountOfGiven),
    Loan(AmountOfGiven),
    NetPayAimedFor(AmountGiven),
}
