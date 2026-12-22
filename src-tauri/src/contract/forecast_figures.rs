//! The wire types of the forecast computed (CPT-27.23): the summary of the first year as
//! `Previsionnel-synthese` and, with a cost missing, `Previsionnel-incomplet` draw it, the year
//! month by month (`Previsionnel-annee`), the cash plan (`Previsionnel-tresorerie`) and the three
//! years (`Previsionnel-trois-ans`), each figure, tone and sentence written by the core.

use serde::Serialize;
use specta::Type;

use super::forecast::{SaleWayKey, ShownCalendar};
use super::forecast_charges::ChangeMonthShown;

/// The tone a figure is shown in: as it is, good against the aim, warn for a bound or a figure
/// under the aim, bad for a figure of trouble under zero; muted for a difference of a scenario
/// that is none, or a change neither better nor worse (CPT-27.24).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum FigureTone {
    Plain,
    Good,
    Warn,
    Bad,
    Muted,
}

/// The toolbar of a screen of the forecast: its title (`Synthèse 2027`) and its subtitle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ForecastToolbar {
    pub title: String,
    pub subtitle: String,
}

/// What a line of the statement counts, which its swatch draws (`Previsionnel-synthese`): the
/// material, the costs of the channels, the charges (fixed and of each year, the staff, the start,
/// the depreciation and the interest), or the contributions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum StatementPart {
    Material,
    ChannelFees,
    Charges,
    Contributions,
}

/// A line of a figure: its label, its detail (`au coût des recettes`), its value written
/// (`− 6 198 €`, `au moins − 6 198 €`), its tone, whether it is a total, and what it counts of the
/// statement, `null` for a total, the turnover or a line of no statement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FigureLine {
    pub label: String,
    pub detail: Option<String>,
    pub value: String,
    pub tone: FigureTone,
    pub total: bool,
    pub part: Option<StatementPart>,
}

/// A section of lines: its title, its subtitle (`en euros, sans TVA`, `null` for none) and its
/// lines.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FigureLines {
    pub title: String,
    pub subtitle: Option<String>,
    pub lines: Vec<FigureLine>,
}

/// What opens the action of something missing: the article to give a price to, the recipe whose
/// step names no appliance, the settings of the venue, or the sale whose cost lacks it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum MissingOpens {
    Article,
    Recipe,
    Settings,
    Sale,
}

/// Something the costs of the sales leave out, as the summary names it: its label (`Purée de
/// framboise`), what is missing and where (`aucune offre, donc aucun prix, dans Entremets
/// framboise pistache`), the action that gives it (`Donner un prix`), what it opens and the
/// identifier of what it opens, `null` for the settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MissingShown {
    pub label: String,
    pub detail: String,
    pub action: String,
    pub opens: MissingOpens,
    pub id: Option<String>,
}

/// The callout of a cost missing above the summary: its title (`Au plus 1 699 € par mois pour
/// toi`), what it says, and each thing missing with what to do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct IncompleteCallout {
    pub title: String,
    pub text: String,
    pub missing: Vec<MissingShown>,
}

/// A mark of the break-even on its ruler: what it says (`28 459 € sans te verser`) and where it
/// stands on a ruler of 100, as a number of SVG (`45.24`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct BreakEvenMark {
    pub label: String,
    pub at: String,
}

/// The break-even of the first year: its title and subtitle, the turnover forecast (`54 614 €
/// prévus`), its tone and how far it fills the ruler of 100, the marks without pay and with the
/// pay aimed for, and its sentence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct BreakEvenShown {
    pub title: String,
    pub subtitle: String,
    pub value: String,
    pub tone: FigureTone,
    pub fill: String,
    pub marks: Vec<BreakEvenMark>,
    pub said: String,
}

/// A sale of the first year beside the others: its name, its way said, its turnover, its
/// variable costs and its margin rate, each written, the margin in its tone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SaleOfTheYearRow {
    pub id: String,
    pub name: String,
    pub way: SaleWayKey,
    pub way_shown: String,
    pub turnover: String,
    pub variable_costs: String,
    pub margin_rate: String,
    pub margin_tone: FigureTone,
}

/// The sales of the first year, each in its row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SalesOfTheYearShown {
    pub title: String,
    pub rows: Vec<SaleOfTheYearRow>,
}

/// What is left against the pay aimed for: what is above or under it (`283 € sous l'objectif`),
/// its tone, and the aim (`objectif 1 800 € net`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AgainstTheAim {
    pub said: String,
    pub tone: FigureTone,
    pub aim: String,
}

/// "Ce qui te reste" in the inspector: its title and subtitle, what is left a month (`1 517 €`)
/// and its bound (`au plus`, `null` for an exact figure), what it is against the pay aimed for,
/// the hourly figure beside the target hourly rate, what it says, and what is missing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct WhatIsLeftShown {
    pub title: String,
    pub subtitle: String,
    pub value: String,
    pub bound: Option<String>,
    pub against_the_aim: Option<AgainstTheAim>,
    pub hourly: Option<String>,
    pub text: String,
    pub missing: Vec<MissingShown>,
}

/// The busiest month in the inspector: its hours of work (`57 h`), when and against what
/// (`en juillet, sur 115 h`), how far it fills a bar of 100, what the bar says, and the text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct BusiestMonthShown {
    pub title: String,
    pub subtitle: String,
    pub value: String,
    pub unit: String,
    pub fill: String,
    pub bar_label: String,
    pub text: String,
}

/// The summary of the first year (`Previsionnel-synthese`, `Previsionnel-incomplet`): the
/// toolbar, the callout of a cost missing, the first year as a statement, the break-even, each
/// sale, and the inspector: what is left, the busiest month once the person's hours are given,
/// and what the forecast rests on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownForecastSummary {
    pub toolbar: ForecastToolbar,
    pub incomplete: Option<IncompleteCallout>,
    pub statement: FigureLines,
    pub break_even: BreakEvenShown,
    pub sales: SalesOfTheYearShown,
    pub what_is_left: WhatIsLeftShown,
    pub busiest_month: Option<BusiestMonthShown>,
    pub rests_on: FigureLines,
}

/// A cell of a table of figures: its text (`− 1 598`, `–` for nothing) and its tone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FigureCell {
    pub text: String,
    pub tone: FigureTone,
}

/// A row of a table of figures: its label, its detail (`et amortissements`), its cells in the
/// order of the columns, whether it is a total, and whether its cells are figures in the display
/// face (`Par mois, objectif 1 800 €` over the three years), left out when they are not.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FigureRow {
    pub label: String,
    pub detail: Option<String>,
    pub cells: Vec<FigureCell>,
    pub total: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    #[specta(optional)]
    pub figure: bool,
}

/// A table of figures: its title and subtitle, the heading of its first column, the headings of
/// the others (`janv.`, `2027`) and its rows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FigureTable {
    pub title: String,
    pub subtitle: String,
    pub head: String,
    pub columns: Vec<String>,
    pub rows: Vec<FigureRow>,
}

/// The first year month by month (`Previsionnel-annee`): the toolbar, the calendar the days open
/// and the seasons are changed in, and each sale and what is left, month by month.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownForecastYear {
    pub toolbar: ForecastToolbar,
    pub calendar: ShownCalendar,
    pub table: FigureTable,
}

/// The tone of the callout of the cash plan: an information, or the account under zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum CashCalloutTone {
    Info,
    Bad,
}

/// The callout of the cash plan: its tone, its title (`Au plus bas fin mars : 5 754 €`) and what
/// it says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CashCallout {
    pub tone: CashCalloutTone,
    pub title: String,
    pub text: String,
}

/// The cash plan of the first year (`Previsionnel-tresorerie`): the toolbar, the account's
/// lowest point said first, and the account month by month.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownForecastCash {
    pub toolbar: ForecastToolbar,
    pub callout: CashCallout,
    pub table: FigureTable,
}

/// A change of the years as its field shows it: its label (`Ventes 2028, sur 2027`) and its value
/// as the field holds it, in percent (`8`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ChangeOfAYearShown {
    pub label: String,
    pub value: String,
}

/// The first month of the forecast as "Premier mois" shows it (CPT-27.29): its label, the month
/// as the wire writes it (`2027-01`) and said (`janvier 2027`), and the months it may be changed
/// to, those of the two years after today, the first month among them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FirstMonthShown {
    pub label: String,
    pub month: String,
    pub shown: String,
    pub choices: Vec<ChangeMonthShown>,
}

/// A dated change of a charge as "Charges datées" says it (`Loyer à 450 € dès janv. 2029`), and
/// the charge it opens on Charges.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DatedChangeSaid {
    pub charge_id: String,
    pub said: String,
}

/// "Charges datées": its label, its detail (`se changent dans Charges`), each dated change of the
/// charges in the order of the charges then of their months, and what it says without one
/// (`aucune`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DatedChangesSaid {
    pub label: String,
    pub detail: String,
    pub changes: Vec<DatedChangeSaid>,
    pub none_said: String,
}

/// What the three years change: the first month, the sales of years 2 and 3, each on the year
/// before, and the dated changes of the charges, changed in Charges.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct WhatChangesShown {
    pub title: String,
    pub first_month: FirstMonthShown,
    pub second_year: ChangeOfAYearShown,
    pub third_year: ChangeOfAYearShown,
    pub dated_changes: DatedChangesSaid,
}

/// The three years (`Previsionnel-trois-ans`): the toolbar, what changes over them, and the
/// figures year by year.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownForecastThreeYears {
    pub toolbar: ForecastToolbar,
    pub what_changes: WhatChangesShown,
    pub table: FigureTable,
}
