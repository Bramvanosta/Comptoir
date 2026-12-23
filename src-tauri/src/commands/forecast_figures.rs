//! The operations of the forecast computed (CPT-27.23): the summary of the first year as
//! `Previsionnel-synthese` draws it, its statement, its break-even, each sale, what is left
//! against the pay aimed for and the target hourly rate, the busiest month and what the forecast
//! rests on, and with a cost missing the callout of `Previsionnel-incomplet` and every bound; the
//! year month by month (`Previsionnel-annee`), the cash plan with its lowest point said first
//! (`Previsionnel-tresorerie`) and the three years (`Previsionnel-trois-ans`). Each reads the base
//! scenario or the scenario given (`InTheScenario`, CPT-27.24) in as many statements whatever the
//! number of the sales, and each figure, tone and sentence is written here: an amount to the
//! euro, a figure of trouble under zero in the bad tone with its minus sign, a bound with "au
//! moins" or "au plus" in the warn tone, and nothing said "hors taxes" at a venue not subject to
//! VAT (Q-1103).

use std::fmt::Display;

use comptoir_forecast::{
    AssumptionSource, Bound, CashMonth, CashPlan, CashPlanOf, Charge, ChargeKind, ChargeReading,
    ChargesOfTheYears, ContributionBase, Financing, FinancingKind, FinancingReading, Forecast,
    ForecastReading, InTheScenario, Investment, InvestmentReading, MissingInAUnit,
    MissingInTheForecast, MissingReason, Month, ProductsForTheForecast, ResultFigures,
    ResultOfTheYears, Sale, SaleId, SaleReading, SaleWay, SalesOfTheYear, SalesOfTheYearPorts,
    ScenarioReading, Season, StaffMember, StaffReading, TargetHourlyRateOfTheVenue, VenueVat,
    YEARS, list_charges, list_financing, list_investments, list_sales, list_scenarios, list_staff,
    read_forecast, read_sales_of_the_year,
};
use comptoir_journal::WriteUnit;
use comptoir_kernel::{
    AT_LEAST, Amount, BEFORE_A_COLON, CalendarDay, Ratio, Sign, listed_in_french,
    share_for_drawing, shown_amount, shown_amount_in_a_sentence, shown_amount_to_the_euro,
    shown_count, shown_day, shown_month, shown_number, shown_number_to_the_unit, shown_percentage,
    shown_percentage_to_the_unit, shown_share,
};
use uuid::Uuid;

use super::forecast::{
    ForecastOperationPorts, ForecastStores, calendar_of, closed_said, database, in_the_scenario_of,
    month_name, month_said, no_forecast, number, percent, reason_said, way_key, way_said,
};
use super::forecast_charges::{change_said, lower_first};
use crate::contract::Ratio as ExactRatio;
use crate::contract::{
    AgainstTheAim, BreakEvenMark, BreakEvenShown, BusiestMonthShown, CashCallout, CashCalloutTone,
    ChangeMonthShown, ChangeOfAYearShown, DatedChangeSaid, DatedChangesSaid, ErrorDto,
    ExactBreakEven, ExactFigureLine, ExactFigureRow, ExactFigureTable, ExactForecastCash,
    ExactForecastSummary, ExactLowestCash, ExactSaleOfTheYear, ExactWhatIsLeft, FigureCell,
    FigureLine, FigureLines, FigureRow, FigureTable, FigureTone, FirstMonthShown, ForecastToolbar,
    IncompleteCallout, MissingOpens, MissingShown, SaleOfTheYearRow, SalesOfTheYearShown,
    ShownForecastCash, ShownForecastSummary, ShownForecastThreeYears, ShownForecastYear,
    StatementPart, WhatChangesShown, WhatIsLeftShown, WithExact,
};
use crate::forecast::ForecastNeedsReading;

/// The bound of a figure at most.
const AT_MOST: &str = "au plus";

/// What a cell of a table writes for nothing.
const NOTHING: &str = "\u{2013}";

/// The minus of a figure below zero, as the screens of the forecast write it, the figure after a
/// space that never breaks: `− 1 598`.
const MINUS: &str = "\u{2212}\u{A0}";

/// A share of the spending under which it is said in the warn tone, in percent.
const FIRM_SHARE_IN_THE_WARN_TONE: i64 = 50;

/// The ruler of the break-even reaches past the largest of its figures by this share, in percent,
/// then up to the next step.
const RULER_BEYOND: i64 = 115;

/// The step of the end of the ruler of the break-even, in euros.
const RULER_STEP: i64 = 10_000;

/// The cents in a euro.
const CENTS: i64 = 100;

/// What the forecast leaves aside of what a sale costs, as the summary's text says it.
const WORK_SAID: &str =
    "Le travail des \u{E9}tapes de tes recettes et de tes rendez-vous, sans le service en salle.";

// ---------- the figures written ----------

/// A figure written with the typographic minus of the forecast when it is below zero once
/// written: `-1 598` is `− 1 598`.
pub(super) fn with_its_minus(shown: String) -> String {
    match shown.strip_prefix('-') {
        Some(rest) => format!("{MINUS}{rest}"),
        None => shown,
    }
}

/// An amount rounded to the euro: `54 614 €`, `− 1 598 €`.
pub(super) fn euros(amount: &Amount) -> String {
    with_its_minus(shown_amount_to_the_euro(amount))
}

/// An amount the year takes, written below zero: `− 6 198 €`.
fn taken(amount: &Amount) -> String {
    euros(&Amount::zero().minus(amount))
}

/// An amount at the cent, with its minus: `13,19 €`.
fn at_the_cent(amount: &Amount) -> String {
    with_its_minus(shown_amount(amount))
}

/// Whether an amount is below zero once rounded to the euro: a figure of trouble.
fn below_zero(amount: &Amount) -> bool {
    shown_amount_to_the_euro(amount).starts_with('-')
}

/// A figure with its bound before it: `au moins − 6 198 €`, `au plus 18 204 €`.
pub(super) fn bounded(text: String, bound: Bound) -> String {
    match bound {
        Bound::Exact => text,
        Bound::AtLeast => format!("{AT_LEAST} {text}"),
        Bound::AtMost => format!("{AT_MOST} {text}"),
    }
}

/// The word of a bound alone, none for an exact figure.
pub(super) fn bound_word(bound: Bound) -> Option<String> {
    match bound {
        Bound::Exact => None,
        Bound::AtLeast => Some(AT_LEAST.to_string()),
        Bound::AtMost => Some(AT_MOST.to_string()),
    }
}

/// The tone of a figure: bad when it is a figure of trouble below zero, warn when it is a bound.
fn tone_of(amount: &Amount, trouble_below_zero: bool, bound: Bound) -> FigureTone {
    if trouble_below_zero && below_zero(amount) {
        FigureTone::Bad
    } else if bound == Bound::Exact {
        FigureTone::Plain
    } else {
        FigureTone::Warn
    }
}

/// A cell of a table of the months: the amount to the euro without its symbol, a dash for nothing.
fn cell(amount: &Amount, trouble_below_zero: bool, bound: Bound) -> FigureCell {
    let shown = shown_number_to_the_unit(amount.euros());
    FigureCell {
        text: if shown == "0" {
            NOTHING.to_string()
        } else {
            with_its_minus(shown)
        },
        tone: tone_of(amount, trouble_below_zero, bound),
    }
}

/// A cell of the table of the years: the amount to the euro with its symbol.
fn cell_in_euros(amount: &Amount, trouble_below_zero: bool, bound: Bound) -> FigureCell {
    FigureCell {
        text: euros(amount),
        tone: tone_of(amount, trouble_below_zero, bound),
    }
}

/// The cells of a row, each with the amount it is written from.
struct Cells {
    shown: Vec<FigureCell>,
    amounts: Vec<Amount>,
}

impl Cells {
    /// Each amount in a cell written by `written`.
    fn of(amounts: Vec<Amount>, written: impl Fn(&Amount) -> FigureCell) -> Self {
        Self {
            shown: amounts.iter().map(written).collect(),
            amounts,
        }
    }
}

/// A row of a table, with the amount of each of its cells: the assistant reads them exactly
/// beside the cells (CPT-27.17).
struct RowOf {
    shown: FigureRow,
    amounts: Vec<Amount>,
}

impl RowOf {
    /// The row as a total.
    fn total(mut self) -> Self {
        self.shown.total = true;
        self
    }

    /// The row whose cells are figures in the display face.
    fn figure(mut self) -> Self {
        self.shown.figure = true;
        self
    }
}

fn row(label: &str, detail: Option<String>, cells: Cells) -> RowOf {
    RowOf {
        shown: FigureRow {
            label: label.to_string(),
            detail,
            cells: cells.shown,
            total: false,
            figure: false,
        },
        amounts: cells.amounts,
    }
}

/// The rows of a table as a screen shows them, and their exact values by their labels.
fn rows_and_exact(rows: Vec<RowOf>) -> (Vec<FigureRow>, ExactFigureTable) {
    let exact = ExactFigureTable {
        rows: (rows.iter())
            .map(|row| ExactFigureRow {
                label: row.shown.label.clone(),
                cells: (row.amounts.iter())
                    .map(|amount| ExactRatio::of(amount.euros()))
                    .collect(),
            })
            .collect(),
    };
    (rows.into_iter().map(|row| row.shown).collect(), exact)
}

/// A detail and the bound of its figures said after it: `objectif 1 800 €, au plus`.
fn with_its_bound(detail: Option<String>, bound: Bound) -> Option<String> {
    match (detail, bound_word(bound)) {
        (Some(detail), Some(word)) => Some(format!("{detail}, {word}")),
        (detail, word) => detail.or(word),
    }
}

fn line(label: &str, detail: Option<String>, value: String) -> FigureLine {
    FigureLine {
        label: label.to_string(),
        detail,
        value,
        tone: FigureTone::Plain,
        total: false,
        part: None,
    }
}

/// A line of the statement that counts a part of it, drawn with its swatch.
fn part_of(part: StatementPart, line: FigureLine) -> FigureLine {
    FigureLine {
        part: Some(part),
        ..line
    }
}

/// The year of the first month when the forecast starts in January, the first year then being
/// that calendar year; none otherwise, the year then spanning two.
pub(super) fn calendar_year_of(forecast: &Forecast, year: usize) -> Option<i32> {
    let first = forecast.first_month();
    let offset = i32::try_from(year).ok()?;
    (first.month() == 1).then(|| first.year() + offset)
}

/// A whole number of things a sentence counts: `2 manquent`, `1 manque`.
pub(super) fn counted(count: usize, singular: &str, plural: &str) -> String {
    shown_count(u64::try_from(count).unwrap_or(u64::MAX), singular, plural)
}

// ---------- the forecast read ----------

/// The forecast of the base scenario or of a scenario, read once with what it holds, and computed:
/// its sales of the first year, its result and its cash plan over the three years.
pub(super) struct FiguresRead {
    /// The name of the scenario read, none for the base scenario.
    pub(super) scenario: Option<String>,
    pub(super) forecast: Forecast,
    pub(super) sales: Vec<Sale>,
    pub(super) year: SalesOfTheYear,
    pub(super) charges: Vec<Charge>,
    pub(super) staff: Vec<StaffMember>,
    pub(super) investments: Vec<Investment>,
    pub(super) financing: Vec<Financing>,
    pub(super) result: ResultOfTheYears,
    pub(super) cash: CashPlan,
    pub(super) subject_to_vat: bool,
}

pub(super) async fn figures_read<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    scenario: Option<Uuid>,
) -> Result<FiguresRead, ErrorDto>
where
    U: ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>
        + InvestmentReading<Error = E>
        + FinancingReading<Error = E>
        + ScenarioReading<Error = E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + TargetHourlyRateOfTheVenue<Error = E>,
    E: Display,
{
    let base: InTheScenario<'_, U> = in_the_scenario_of(ports.unit, scenario).await?;
    let scenario = match scenario {
        Some(id) => (database(list_scenarios(ports.unit).await)?.into_iter())
            .find(|one| Uuid::from(one.id()) == id)
            .map(|one| one.name().value().to_string()),
        None => None,
    };
    let Some(forecast) = database(read_forecast(&base).await)? else {
        return Err(no_forecast());
    };
    let year_ports = SalesOfTheYearPorts {
        forecast: &base,
        products: ports.products,
        venue: ports.venue,
    };
    let Some(year) = database(read_sales_of_the_year(year_ports).await)? else {
        return Err(no_forecast());
    };
    let sales = database(list_sales(&base).await)?;
    let charges = database(list_charges(&base).await)?;
    let staff = database(list_staff(&base).await)?;
    let investments = database(list_investments(&base).await)?;
    let financing = database(list_financing(&base).await)?;
    let subject_to_vat = database(ports.venue.venue_is_subject_to_vat().await)?;
    let target_hourly_rate = match forecast.first_month().first_day() {
        Some(day) => database(ports.venue.target_hourly_rate_on(day).await)?,
        None => None,
    };
    let result = ResultOfTheYears::of(
        &forecast,
        &year,
        &charges,
        &staff,
        &investments,
        &financing,
        target_hourly_rate,
    );
    let of_the_years = ChargesOfTheYears::of(&forecast, &charges, &staff, &year);
    let cash = CashPlan::of(CashPlanOf {
        forecast: &forecast,
        result: &result,
        of_the_years: &of_the_years,
        charges: &charges,
        investments: &investments,
        financing: &financing,
        subject_to_vat,
    });
    Ok(FiguresRead {
        scenario,
        forecast,
        sales,
        year,
        charges,
        staff,
        investments,
        financing,
        result,
        cash,
        subject_to_vat,
    })
}

impl FiguresRead {
    /// The figures of a year, from 0 for the first.
    pub(super) fn year_figures(&self, year: usize) -> Result<&ResultFigures, ErrorDto> {
        self.result.year(year).ok_or_else(no_forecast)
    }

    pub(super) fn bounds_of_the_costs(&self) -> Bound {
        self.result.bounds.of_the_costs()
    }

    pub(super) fn bounds_of_what_is_left(&self) -> Bound {
        self.result.bounds.of_what_is_left()
    }

    pub(super) fn cost_is_complete(&self) -> bool {
        self.result.bounds.cost_is_complete()
    }

    /// The name of a sale of the forecast.
    pub(super) fn sale_name(&self, id: SaleId) -> Option<&str> {
        (self.sales.iter())
            .find(|sale| sale.id() == id)
            .map(|sale| sale.name().value())
    }

    /// The sales whose cost leaves something out, in their order.
    pub(super) fn incomplete_sales(&self) -> Vec<&Sale> {
        (self.sales.iter())
            .filter(|sale| (self.year.sale(sale.id())).is_some_and(|year| !year.cost_is_complete()))
            .collect()
    }

    /// The net pay aimed for, as a sentence says it: `1 800 €`.
    pub(super) fn pay_said(&self) -> Option<String> {
        (self.result.net_pay_aimed_for.as_ref()).map(shown_amount_in_a_sentence)
    }

    /// The person's hours of a month on average over the year, none until they are typed.
    fn hours_a_month(&self) -> Option<Ratio> {
        let hours = self.result.hours_of_a_year()?;
        Some(hours.times(&Ratio::of(1, 12)))
    }

    /// Whether a loan of the forecast carries interest.
    pub(super) fn has_loans(&self) -> bool {
        (self.financing.iter())
            .any(|financing| matches!(financing.kind(), FinancingKind::Loan { .. }))
    }

    /// The month headings of the first year: `janv.`, `févr.`.
    pub(super) fn months_of_the_first_year(&self) -> Vec<String> {
        (self.forecast.months().into_iter())
            .map(|month| {
                month
                    .first_day()
                    .map_or_else(|| month.to_string(), |day| shown_month(&day).to_string())
            })
            .collect()
    }

    fn some_loan_has_interest(&self) -> bool {
        (self.financing.iter()).any(|financing| {
            matches!(financing.kind(), FinancingKind::Loan { yearly_rate, .. } if !yearly_rate.is_zero())
        })
    }

    /// The contributions as a detail says them: `13 % du chiffre d'affaires`.
    fn rate_said(&self, of_the_turnover: &str, of_the_result: &str) -> Option<String> {
        let rate = self.forecast.contribution_rate()?;
        let of = match self.forecast.contribution_base() {
            ContributionBase::Turnover => of_the_turnover,
            ContributionBase::Result => of_the_result,
        };
        Some(format!("{} {of}", percent(rate)))
    }
}

// ---------- what is missing ----------

/// Something missing with what to do, opening what gives it.
pub(super) fn missing_shown(read: &FiguresRead, missing: &MissingInTheForecast) -> MissingShown {
    let first_sale = missing.sales.first().map(|id| Uuid::from(*id).to_string());
    let see_the_sale = |label: &str, detail: &str| MissingShown {
        label: label.to_string(),
        detail: detail.to_string(),
        action: "Voir la vente".to_string(),
        opens: MissingOpens::Sale,
        id: first_sale.clone(),
    };
    match &missing.missing {
        MissingInAUnit::Item { item, .. } => {
            let detail = match &item.recipe {
                Some(recipe) => format!("{}, dans {}", reason_said(item.reason), recipe.name),
                None => reason_said(item.reason),
            };
            let (action, opens, id) = match (item.article, item.reason, &item.recipe) {
                (Some(article), _, _) => (
                    "Donner un prix",
                    MissingOpens::Article,
                    Some(Uuid::from(article).to_string()),
                ),
                (None, MissingReason::MissingSetting, _) => {
                    ("Voir les r\u{E9}glages", MissingOpens::Settings, None)
                }
                (None, _, Some(recipe)) => (
                    "Voir la recette",
                    MissingOpens::Recipe,
                    Some(Uuid::from(recipe.id).to_string()),
                ),
                (None, _, None) => ("Voir la vente", MissingOpens::Sale, first_sale.clone()),
            };
            MissingShown {
                label: item.name.clone(),
                detail,
                action: action.to_string(),
                opens,
                id,
            }
        }
        MissingInAUnit::NoProductOnTheChannel(_) => {
            let named = missing.sales.first().and_then(|id| read.sale_name(*id));
            see_the_sale(
                named.unwrap_or("Co\u{FB}ts variables"),
                "aucun produit sur ce canal",
            )
        }
        MissingInAUnit::Formula(_) => see_the_sale("Formule", "n'est plus une recette"),
        MissingInAUnit::ProductNotOnTheChannel(_) => {
            see_the_sale("Un produit", "plus vendu sur ce canal")
        }
    }
}

pub(super) fn every_missing(read: &FiguresRead) -> Vec<MissingShown> {
    (read.result.missing.iter())
        .map(|missing| missing_shown(read, missing))
        .collect()
}

// ---------- the summary ----------

/// The title of a screen of the first year: `Synthèse 2027`, or `Synthèse de la première année`
/// when the year spans two.
fn title_of_the_first_year(read: &FiguresRead, of: &str) -> String {
    match calendar_year_of(&read.forecast, 0) {
        Some(year) => format!("{of} {year}"),
        None => format!("{of} de la premi\u{E8}re ann\u{E9}e"),
    }
}

/// The first year as a statement, from the turnover to what is left, with the exact amount of
/// each line, its sign as written.
fn statement(read: &FiguresRead, first: &ResultFigures) -> (FigureLines, Vec<ExactFigureLine>) {
    let costs = read.bounds_of_the_costs();
    let left = read.bounds_of_what_is_left();
    let missing_names: Vec<String> = (read.result.missing.iter())
        .map(|missing| missing_shown(read, missing).label)
        .collect();
    let material_detail = if missing_names.is_empty() {
        "au co\u{FB}t des recettes".to_string()
    } else {
        format!(
            "au co\u{FB}t des recettes, sans {}",
            listed_in_french(&missing_names)
        )
    };
    let mut fees = Vec::new();
    if !first.placement.is_zero() {
        fees.push("emplacements".to_string());
    }
    if !first.flat_amounts.is_zero() {
        fees.push("forfaits par pi\u{E8}ce".to_string());
    }
    for charge in &read.charges {
        if let ChargeKind::ShareOfSales { rate, .. } = charge.kind() {
            fees.push(format!(
                "{} {}",
                lower_first(charge.name().value()),
                percent(rate)
            ));
        }
    }
    let each_year: Vec<String> = (read.charges.iter())
        .filter(|charge| matches!(charge.kind(), ChargeKind::EachYear { .. }))
        .map(|charge| charge.name().value().to_string())
        .collect();
    let staff_names: Vec<String> = (read.staff.iter())
        .map(|member| lower_first(member.name().value()))
        .chain(read.sales.iter().filter_map(|sale| match sale.way() {
            SaleWay::Gathering {
                helper: Some(helper),
                ..
            } => Some(lower_first(&helper.name)),
            _ => None,
        }))
        .collect();
    let kept = (read.investments.iter()).fold(Amount::zero(), |sum, investment| {
        sum.plus(&investment.estimate().kept)
    });
    let mut start_detail = format!("{} d'investissements", euros(&kept));
    if read.some_loan_has_interest() {
        start_detail.push_str(", les int\u{E9}r\u{EA}ts");
    }
    let result = first.result_before_contributions();
    let what_is_left = first.left();
    let left_a_month = read.result.left_a_month(0).unwrap_or_else(Amount::zero);
    let short_of_the_pay =
        (read.result.short_of_the_pay(0)).is_some_and(|short| short.sign() == Sign::Positive);
    let contributions = read.result.bounds.of_the_contributions();
    let mut lines: Vec<(FigureLine, Amount)> = vec![
        (
            line(
                "Chiffre d'affaires",
                Some(format!(
                    "{} sur {}",
                    counted(read.sales.len(), "vente", "ventes"),
                    counted(read.forecast.months_open(), "mois ouvert", "mois ouverts")
                )),
                euros(&first.turnover),
            ),
            first.turnover.clone(),
        ),
        (
            part_of(
                StatementPart::Material,
                FigureLine {
                    tone: tone_of(&first.material, false, costs),
                    ..line(
                        "Mati\u{E8}re, emballages et \u{E9}nergie",
                        Some(material_detail),
                        bounded(taken(&first.material), costs),
                    )
                },
            ),
            out(&first.material),
        ),
        (
            part_of(
                StatementPart::ChannelFees,
                line(
                    "Frais des canaux",
                    (!fees.is_empty()).then(|| fees.join(", ")),
                    taken(&first.channel_fees()),
                ),
            ),
            out(&first.channel_fees()),
        ),
        (
            FigureLine {
                tone: tone_of(&first.margin(), true, left),
                total: true,
                ..line(
                    "Marge sur co\u{FB}ts variables",
                    (first.margin_rate().as_ref()).map(|rate| {
                        format!(
                            "{} du chiffre d'affaires",
                            bounded(shown_percentage(rate), left)
                        )
                    }),
                    bounded(euros(&first.margin()), left),
                )
            },
            first.margin(),
        ),
        (
            part_of(
                StatementPart::Charges,
                line(
                    "Charges fixes et annuelles",
                    Some(
                        std::iter::once("celles de l'\u{E9}tablissement".to_string())
                            .chain(each_year)
                            .collect::<Vec<_>>()
                            .join(", "),
                    ),
                    taken(&first.charges),
                ),
            ),
            out(&first.charges),
        ),
    ];
    if !first.staff.is_zero() {
        lines.push((
            part_of(
                StatementPart::Charges,
                line(
                    "Personnel",
                    Some(format!("{}, cotisations comprises", staff_names.join(", "))),
                    taken(&first.staff),
                ),
            ),
            out(&first.staff),
        ));
    }
    let start_and_after = first.start.plus(&first.depreciation).plus(&first.interest);
    lines.extend([
        (
            part_of(
                StatementPart::Charges,
                line(
                    "D\u{E9}marrage, amortissements, int\u{E9}r\u{EA}ts",
                    Some(start_detail),
                    taken(&start_and_after),
                ),
            ),
            out(&start_and_after),
        ),
        (
            FigureLine {
                tone: tone_of(&result, true, left),
                total: true,
                ..line(
                    "R\u{E9}sultat avant cotisations",
                    None,
                    bounded(euros(&result), left),
                )
            },
            result.clone(),
        ),
        (
            FigureLine {
                tone: match read.forecast.contribution_rate() {
                    None => FigureTone::Warn,
                    Some(_) => tone_of(&first.contributions, false, contributions),
                },
                part: Some(StatementPart::Contributions),
                ..line(
                    "Cotisations",
                    Some(
                        match read.rate_said("du chiffre d'affaires", "du r\u{E9}sultat") {
                            Some(rate) => format!("{rate}, le taux que tu as donn\u{E9}"),
                            None => "taux \u{E0} donner".to_string(),
                        },
                    ),
                    bounded(taken(&first.contributions), contributions),
                )
            },
            out(&first.contributions),
        ),
        (
            FigureLine {
                tone: if below_zero(&what_is_left) {
                    FigureTone::Bad
                } else if left != Bound::Exact || short_of_the_pay {
                    FigureTone::Warn
                } else {
                    FigureTone::Plain
                },
                total: true,
                ..line(
                    "Ce qui te reste",
                    Some(format!(
                        "{} par mois en moyenne",
                        bounded(euros(&left_a_month), left)
                    )),
                    bounded(euros(&what_is_left), left),
                )
            },
            what_is_left.clone(),
        ),
    ]);
    let exact = (lines.iter())
        .map(|(line, amount)| ExactFigureLine {
            label: line.label.clone(),
            value: ExactRatio::of(amount.euros()),
        })
        .collect();
    let shown = FigureLines {
        title: "La premi\u{E8}re ann\u{E9}e".to_string(),
        subtitle: Some(if read.subject_to_vat {
            "en euros, hors taxes".to_string()
        } else {
            "en euros, sans TVA".to_string()
        }),
        lines: lines.into_iter().map(|(line, _)| line).collect(),
    };
    (shown, exact)
}

/// The end of the ruler of the break-even: the largest of its figures and some more, up to the
/// next step of 10 000 €.
fn end_of_the_ruler(figures: &[&Amount]) -> Amount {
    let largest = (figures.iter()).fold(Amount::zero(), |largest, figure| {
        if figure.compare(&largest) == Sign::Positive {
            (*figure).clone()
        } else {
            largest
        }
    });
    // In steps of 10 000 € written as cents of a euro: the fewest cents is the fewest steps.
    let in_steps = largest.times(&Ratio::of(RULER_BEYOND, CENTS * RULER_STEP * CENTS));
    let steps = Ratio::of(in_steps.rounded_up_to_cents(), 1);
    Amount::of_euros(steps.times(&Ratio::from(RULER_STEP)))
}

/// Where a figure stands on a ruler of 100.
fn at_on_the_ruler(figure: &Amount, end: &Amount) -> String {
    let within = if figure.compare(end) == Sign::Positive {
        end
    } else {
        figure
    };
    share_for_drawing(within.euros(), end.euros()).unwrap_or_else(|| "0".to_string())
}

/// The break-even of the first year, on its ruler.
fn break_even(read: &FiguresRead, first: &ResultFigures) -> BreakEvenShown {
    let without = read.result.break_even_without_pay();
    let with = read.result.break_even_with_pay();
    let pay = read.pay_said();
    let turnover = &first.turnover;
    let mut figures = vec![turnover];
    figures.extend(without.iter().map(|even| &even.turnover));
    figures.extend(with.iter().map(|even| &even.turnover));
    let end = end_of_the_ruler(&figures);
    let mut marks = Vec::new();
    if let Some(even) = &without {
        marks.push(BreakEvenMark {
            label: format!(
                "{} sans te verser",
                bounded(euros(&even.turnover), even.bound)
            ),
            at: at_on_the_ruler(&even.turnover, &end),
        });
    }
    if let (Some(even), Some(pay)) = (&with, &pay) {
        marks.push(BreakEvenMark {
            label: format!(
                "{} pour {pay} net par mois",
                bounded(euros(&even.turnover), even.bound)
            ),
            at: at_on_the_ruler(&even.turnover, &end),
        });
    }
    let aimed = with.as_ref().or(without.as_ref());
    let reached = aimed.is_some_and(|even| even.missing.is_none());
    let said = match (read.cost_is_complete(), aimed, &with, &pay) {
        (false, _, _, _) => format!(
            "Le seuil attend ce qui manque{BEFORE_A_COLON} sans lui, il ne peut qu'\u{EA}tre plus haut."
        ),
        (true, None, _, _) => format!(
            "Aucun chiffre d'affaires n'atteint le seuil{BEFORE_A_COLON} la marge ne couvre pas les \
             cotisations."
        ),
        (true, Some(even), Some(_), Some(pay)) => match &even.missing {
            Some(missing) => format!(
                "Il manque {} de ventes sur l'ann\u{E9}e pour te verser {pay} par mois.",
                euros(missing)
            ),
            None => format!(
                "Au-dessus du seuil de {} sur l'ann\u{E9}e.",
                euros(&turnover.minus(&even.turnover))
            ),
        },
        (true, Some(even), _, _) => match &even.missing {
            Some(missing) => format!(
                "Il manque {} de ventes sur l'ann\u{E9}e pour couvrir tes charges.",
                euros(missing)
            ),
            None => format!(
                "Au-dessus du seuil de {} sur l'ann\u{E9}e, sans te verser.",
                euros(&turnover.minus(&even.turnover))
            ),
        },
    };
    BreakEvenShown {
        title: "Seuil de rentabilit\u{E9}".to_string(),
        subtitle: "chiffre d'affaires sur l'ann\u{E9}e".to_string(),
        value: format!("{} pr\u{E9}vus", euros(turnover)),
        tone: if read.cost_is_complete() && reached {
            FigureTone::Good
        } else {
            FigureTone::Warn
        },
        fill: at_on_the_ruler(turnover, &end),
        marks,
        said,
    }
}

/// A sale over the first year: its turnover, its variable costs with the shares of sales taken on
/// it, the bound of its cost, its margin and its margin rate in percent, none without turnover.
pub(super) struct SaleOfTheFirstYear {
    pub(super) turnover: Amount,
    pub(super) variable: Amount,
    pub(super) bound: Bound,
    pub(super) margin: Amount,
    pub(super) rate: Option<Ratio>,
}

/// Each sale of the forecast over the first year, in their order.
pub(super) fn sales_of_the_first_year(read: &FiguresRead) -> Vec<(&Sale, SaleOfTheFirstYear)> {
    (read.sales.iter())
        .filter_map(|sale| {
            let of_the_year = read.year.sale(sale.id())?;
            let figures = of_the_year.year();
            let turnover = figures.turnover;
            let on_it = [(sale.id(), turnover.clone())];
            let shares = (read.charges.iter())
                .filter_map(|charge| charge.share_of(&on_it))
                .fold(Amount::zero(), |sum, share| sum.plus(&share));
            let variable = (figures.cost)
                .plus(&figures.flat_amounts)
                .plus(&figures.placement)
                .plus(&shares);
            let margin = turnover.minus(&variable);
            let rate = (margin.euros().divided_by(turnover.euros()).ok())
                .map(|rate| rate.times(&Ratio::from(CENTS)));
            Some((
                sale,
                SaleOfTheFirstYear {
                    turnover,
                    variable,
                    bound: of_the_year.bound_of_the_cost(),
                    margin,
                    rate,
                },
            ))
        })
        .collect()
}

/// Each sale of the first year: its turnover, its variable costs with the shares of sales taken
/// on it, and its margin rate.
fn sales_of_the_year(read: &FiguresRead) -> SalesOfTheYearShown {
    let rows = (sales_of_the_first_year(read).into_iter())
        .map(|(sale, of_the_year)| {
            let SaleOfTheFirstYear {
                turnover,
                variable,
                bound,
                margin,
                rate,
            } = of_the_year;
            let (margin_rate, margin_tone) = match rate {
                None => (NOTHING.to_string(), FigureTone::Plain),
                Some(rate) => {
                    let tone = if bound != Bound::Exact {
                        FigureTone::Warn
                    } else if below_zero(&margin) {
                        FigureTone::Bad
                    } else {
                        FigureTone::Good
                    };
                    let written = with_its_minus(shown_percentage_to_the_unit(&rate));
                    let margin_bound = match bound {
                        Bound::Exact => Bound::Exact,
                        _ => Bound::AtMost,
                    };
                    (bounded(written, margin_bound), tone)
                }
            };
            let kind = sale.way().kind();
            SaleOfTheYearRow {
                id: sale.id().to_string(),
                name: sale.name().value().to_string(),
                way: way_key(kind),
                way_shown: way_said(kind).to_string(),
                turnover: euros(&turnover),
                variable_costs: bounded(euros(&variable), bound),
                margin_rate,
                margin_tone,
            }
        })
        .collect();
    SalesOfTheYearShown {
        title: "Par vente".to_string(),
        rows,
    }
}

/// The exact turnover of the break-even, without pay and with the pay aimed for, as its marks
/// say them.
fn exact_break_even(read: &FiguresRead, first: &ResultFigures) -> ExactBreakEven {
    let with = read.result.break_even_with_pay();
    ExactBreakEven {
        turnover: ExactRatio::of(first.turnover.euros()),
        without_pay: (read.result.break_even_without_pay())
            .map(|even| ExactRatio::of(even.turnover.euros())),
        with_pay: (with.filter(|_| read.result.net_pay_aimed_for.is_some()))
            .map(|even| ExactRatio::of(even.turnover.euros())),
    }
}

/// The exact figures of each sale of the first year.
fn exact_sales_of_the_year(read: &FiguresRead) -> Vec<ExactSaleOfTheYear> {
    (sales_of_the_first_year(read).into_iter())
        .map(|(sale, of_the_year)| ExactSaleOfTheYear {
            id: sale.id().to_string(),
            turnover: ExactRatio::of(of_the_year.turnover.euros()),
            variable_costs: ExactRatio::of(of_the_year.variable.euros()),
            margin_rate: of_the_year.rate.as_ref().map(ExactRatio::of),
        })
        .collect()
}

/// What is left exactly: a month on average, and an hour once the person's hours are typed with
/// a cost complete, as the inspector says it.
fn exact_what_is_left(read: &FiguresRead) -> ExactWhatIsLeft {
    let a_month = read.result.left_a_month(0).unwrap_or_else(Amount::zero);
    let an_hour = match (
        read.cost_is_complete(),
        read.result.left_an_hour(0),
        read.hours_a_month(),
    ) {
        (true, Some(an_hour), Some(_)) => Some(ExactRatio::of(an_hour.euros())),
        _ => None,
    };
    ExactWhatIsLeft {
        a_month: ExactRatio::of(a_month.euros()),
        an_hour,
    }
}

/// What is left in the inspector, against the pay aimed for and the target hourly rate.
fn what_is_left(read: &FiguresRead) -> WhatIsLeftShown {
    let complete = read.cost_is_complete();
    let left = read.bounds_of_what_is_left();
    let a_month = read.result.left_a_month(0).unwrap_or_else(Amount::zero);
    let pay = read.pay_said();
    let against_the_aim = match (complete, read.result.short_of_the_pay(0), &pay) {
        (true, Some(short), Some(pay)) => Some(if short.sign() == Sign::Positive {
            AgainstTheAim {
                said: format!("{} sous l'objectif", euros(&short)),
                tone: FigureTone::Warn,
                aim: format!("objectif {pay} net"),
            }
        } else {
            AgainstTheAim {
                said: format!("{} au-dessus", euros(&Amount::zero().minus(&short))),
                tone: FigureTone::Good,
                aim: format!("objectif {pay} net"),
            }
        }),
        _ => None,
    };
    let hourly = match (complete, read.result.left_an_hour(0), read.hours_a_month()) {
        (true, Some(an_hour), Some(hours)) => {
            let target = (read.result.target_hourly_rate.as_ref())
                .map(|target| format!(", pour {} vis\u{E9}s", shown_amount(target)))
                .unwrap_or_default();
            Some(format!(
                "Soit {} de l'heure sur {} h{target}.",
                at_the_cent(&an_hour),
                shown_number_to_the_unit(&hours)
            ))
        }
        _ => None,
    };
    let text = match (complete, &pay) {
        (true, _) => {
            "Les amortissements sont compt\u{E9}s, ils ne sortent pas du compte.".to_string()
        }
        (false, Some(pay)) => {
            format!("Compar\u{E9} \u{E0} l'objectif de {pay} net une fois le prix donn\u{E9}.")
        }
        (false, None) => "Le chiffre exact attend ce qui manque.".to_string(),
    };
    WhatIsLeftShown {
        title: "Ce qui te reste".to_string(),
        subtitle: if complete {
            "par mois en moyenne".to_string()
        } else {
            "par mois en moyenne, incomplet".to_string()
        },
        value: euros(&a_month),
        bound: bound_word(left),
        against_the_aim,
        hourly,
        text,
        missing: if complete {
            Vec::new()
        } else {
            every_missing(read)
        },
    }
}

/// The busiest month against the person's hours of that month, once they are typed.
fn busiest_month(read: &FiguresRead) -> Option<BusiestMonthShown> {
    let hours = read.forecast.hours()?;
    let busiest = read.year.busiest_month()?;
    let at = (read.year.months.iter()).position(|month| month.month == busiest.month)?;
    let of_the_person = hours.get(at)?;
    let worked = shown_number_to_the_unit(&busiest.hours);
    let against = shown_number_to_the_unit(of_the_person);
    let within = if busiest.hours.compare(of_the_person) == Sign::Positive {
        of_the_person
    } else {
        &busiest.hours
    };
    Some(BusiestMonthShown {
        title: "Le temps de travail".to_string(),
        subtitle: "le mois le plus charg\u{E9}".to_string(),
        value: format!("{worked} h"),
        unit: format!("en {}, sur {against} h", month_name(busiest.month)),
        fill: share_for_drawing(within, of_the_person).unwrap_or_else(|| "0".to_string()),
        bar_label: format!("{worked} h de travail sur {against} h"),
        text: WORK_SAID.to_string(),
    })
}

/// Whether a source is firm: a contract, a quote or measured.
fn is_firm(source: AssumptionSource) -> bool {
    matches!(
        source,
        AssumptionSource::Contract | AssumptionSource::Quote | AssumptionSource::Measured
    )
}

/// What the forecast rests on: its costs, the status of the venue, the share of the turnover
/// measured, the share of the spending firm, and its days open.
fn rests_on(
    read: &FiguresRead,
    first: &ResultFigures,
    today: String,
    recipes_said: Option<String>,
) -> FigureLines {
    let measured = (read.sales.iter())
        .filter(|sale| sale.source() == AssumptionSource::Measured)
        .filter_map(|sale| read.year.sale(sale.id()))
        .fold(Amount::zero(), |sum, sale| sum.plus(&sale.year().turnover));
    // The charges of each month at their amount kept, and the investments spread over twelve
    // months, as the mockup computes it (`FIRM`, `FIX_ALL`).
    let a_twelfth = Ratio::of(1, 12);
    let mut all = Amount::zero();
    let mut firm = Amount::zero();
    for charge in &read.charges {
        if let ChargeKind::EachMonth { estimate, .. } = charge.kind() {
            all = all.plus(&estimate.kept);
            if is_firm(charge.source()) {
                firm = firm.plus(&estimate.kept);
            }
        }
    }
    for investment in &read.investments {
        let spread = investment.estimate().kept.times(&a_twelfth);
        all = all.plus(&spread);
        if is_firm(investment.source()) {
            firm = firm.plus(&spread);
        }
    }
    let firm_is_low = firm
        .times(&Ratio::from(CENTS))
        .compare(&all.times(&Ratio::from(FIRM_SHARE_IN_THE_WARN_TONE)))
        == Sign::Negative;
    let costs = match recipes_said {
        None => line(
            "Co\u{FB}ts",
            Some("au co\u{FB}t complet des recettes".to_string()),
            "\u{E0} jour".to_string(),
        ),
        Some(recipes) => FigureLine {
            tone: FigureTone::Warn,
            ..line(
                "Co\u{FB}ts",
                Some(recipes),
                counted(read.result.missing.len(), "manque", "manquent"),
            )
        },
    };
    let status = if read.subject_to_vat {
        line(
            "Statut",
            Some("avec TVA, \u{C9}tablissement".to_string()),
            "assujetti".to_string(),
        )
    } else {
        line(
            "Statut",
            Some("sans TVA, \u{C9}tablissement".to_string()),
            "franchise".to_string(),
        )
    };
    FigureLines {
        title: "Sur quoi il repose".to_string(),
        subtitle: Some(format!("au {today}")),
        lines: vec![
            costs,
            status,
            line(
                "Ventes mesur\u{E9}es",
                Some("sur tes ventes pass\u{E9}es".to_string()),
                shown_share(measured.euros(), first.turnover.euros())
                    .unwrap_or_else(|| NOTHING.to_string()),
            ),
            FigureLine {
                tone: if firm_is_low {
                    FigureTone::Warn
                } else {
                    FigureTone::Plain
                },
                ..line(
                    "D\u{E9}penses sur devis ou contrat",
                    Some("charges et investissements".to_string()),
                    shown_share(firm.euros(), all.euros()).unwrap_or_else(|| NOTHING.to_string()),
                )
            },
            line(
                "Jours d'ouverture",
                Some(closed_said(&read.forecast)),
                format!("{} jours", number(&read.forecast.days_open_in_the_year())),
            ),
        ],
    }
}

/// The callout of a cost missing: what is left at most, the sales whose cost leaves something out,
/// and each thing missing with what to do.
fn incomplete_callout(read: &FiguresRead) -> Option<IncompleteCallout> {
    if read.cost_is_complete() {
        return None;
    }
    let a_month = read.result.left_a_month(0).unwrap_or_else(Amount::zero);
    let names: Vec<&str> = (read.incomplete_sales().into_iter())
        .map(|sale| sale.name().value())
        .collect();
    Some(IncompleteCallout {
        title: format!("Au plus {} par mois pour toi", euros(&a_month)),
        text: format!(
            "Le co\u{FB}t de {} est compt\u{E9} sans ce qui manque.",
            listed_in_french(&names)
        ),
        missing: every_missing(read),
    })
}

/// The summary of the first year of the base scenario, or of the scenario given.
pub async fn read_forecast_summary_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    scenario: Option<Uuid>,
) -> Result<ShownForecastSummary, ErrorDto>
where
    U: ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>
        + InvestmentReading<Error = E>
        + FinancingReading<Error = E>
        + ScenarioReading<Error = E>,
    U: WriteUnit<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + TargetHourlyRateOfTheVenue<Error = E>,
    N: ForecastNeedsReading<Error = E>,
    E: Display,
{
    Ok(read_forecast_summary_with_exact_inner(ports, scenario)
        .await?
        .shown)
}

/// The summary as `read_forecast_summary_inner` reads it, with the exact values of its statement,
/// its break-even, its sales and what is left beside it (CPT-27.17).
pub async fn read_forecast_summary_with_exact_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    scenario: Option<Uuid>,
) -> Result<WithExact<ShownForecastSummary, ExactForecastSummary>, ErrorDto>
where
    U: ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>
        + InvestmentReading<Error = E>
        + FinancingReading<Error = E>
        + ScenarioReading<Error = E>,
    U: WriteUnit<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + TargetHourlyRateOfTheVenue<Error = E>,
    N: ForecastNeedsReading<Error = E>,
    E: Display,
{
    let read = figures_read(ports, scenario).await?;
    let first = read.year_figures(0)?;
    let recipes_said = if read.cost_is_complete() {
        None
    } else {
        let needs = database(ports.around.what_the_forecast_needs().await)?;
        Some(format!(
            "{} sur {} recettes au co\u{FB}t complet",
            shown_number(needs.recipes_at_full_cost),
            shown_number(needs.recipes)
        ))
    };
    let incomplete = read.incomplete_sales().len();
    let mut subtitle = match &read.scenario {
        Some(name) => format!("La premi\u{E8}re ann\u{E9}e, sc\u{E9}nario {name}"),
        None => "La premi\u{E8}re ann\u{E9}e, sc\u{E9}nario de base".to_string(),
    };
    if incomplete > 0 {
        subtitle.push_str(&format!(
            ", {}",
            counted(incomplete, "co\u{FB}t incomplet", "co\u{FB}ts incomplets")
        ));
    }
    let (statement, exact_statement) = statement(&read, first);
    let shown = ShownForecastSummary {
        toolbar: ForecastToolbar {
            title: title_of_the_first_year(&read, "Synth\u{E8}se"),
            subtitle,
        },
        incomplete: incomplete_callout(&read),
        statement,
        break_even: break_even(&read, first),
        sales: sales_of_the_year(&read),
        what_is_left: what_is_left(&read),
        busiest_month: busiest_month(&read),
        rests_on: rests_on(
            &read,
            first,
            shown_day(&ports.station_time.today()),
            recipes_said,
        ),
    };
    let exact = ExactForecastSummary {
        statement: exact_statement,
        break_even: exact_break_even(&read, first),
        sales: exact_sales_of_the_year(&read),
        what_is_left: exact_what_is_left(&read),
    };
    Ok(WithExact { shown, exact })
}

// ---------- the year ----------

/// The title of a screen of the first year, or `La première année` when the year spans two.
fn the_year_said(read: &FiguresRead, of: &str, otherwise: &str) -> String {
    match calendar_year_of(&read.forecast, 0) {
        Some(year) => format!("{of} {year}"),
        None => otherwise.to_string(),
    }
}

/// The subtitle of a table of the first year, in euros, said "hors taxes" at a venue subject to
/// VAT alone.
fn in_euros(read: &FiguresRead, subject_to_vat: &str, otherwise: &str) -> String {
    if read.subject_to_vat {
        subject_to_vat.to_string()
    } else {
        otherwise.to_string()
    }
}

/// The amount a month or a year takes, below zero.
fn out(amount: &Amount) -> Amount {
    Amount::zero().minus(amount)
}

/// The rows of the first year month by month: each sale, the turnover, the variable costs, the
/// staff, the charges with the depreciation, the contributions and what is left.
fn rows_of_the_year(read: &FiguresRead) -> Vec<RowOf> {
    let months = read.result.first_year();
    let costs = read.bounds_of_the_costs();
    let left = read.bounds_of_what_is_left();
    let contributions = read.result.bounds.of_the_contributions();
    let each = |figure: &dyn Fn(&ResultFigures) -> Amount, trouble: bool, bound: Bound| {
        Cells::of(
            (months.iter())
                .map(|(_, figures)| figure(figures))
                .collect(),
            |amount| cell(amount, trouble, bound),
        )
    };
    let mut rows: Vec<RowOf> = (read.sales.iter())
        .map(|sale| {
            let of_the_sale = |figures: &ResultFigures| {
                (figures.sales.iter())
                    .find(|(id, _)| *id == sale.id())
                    .map_or_else(Amount::zero, |(_, turnover)| turnover.clone())
            };
            row(
                sale.name().value(),
                None,
                each(&of_the_sale, false, Bound::Exact),
            )
        })
        .collect();
    rows.push(
        row(
            "Chiffre d'affaires",
            None,
            each(&|figures| figures.turnover.clone(), false, Bound::Exact),
        )
        .total(),
    );
    rows.push(row(
        "Co\u{FB}ts variables",
        bound_word(costs),
        each(&|figures| out(&figures.variable_costs()), false, costs),
    ));
    if (months.iter()).any(|(_, figures)| !figures.staff.is_zero()) {
        rows.push(row(
            "Personnel",
            None,
            each(&|figures| out(&figures.staff), false, Bound::Exact),
        ));
    }
    rows.push(row(
        "Charges",
        Some("et amortissements".to_string()),
        each(
            &|figures| {
                out(&(figures.charges)
                    .plus(&figures.start)
                    .plus(&figures.depreciation)
                    .plus(&figures.interest))
            },
            false,
            Bound::Exact,
        ),
    ));
    rows.push(row(
        "Cotisations",
        with_its_bound(
            read.rate_said("du chiffre", "du r\u{E9}sultat"),
            contributions,
        ),
        each(&|figures| out(&figures.contributions), false, contributions),
    ));
    rows.push(
        row(
            "Ce qui te reste",
            with_its_bound(read.pay_said().map(|pay| format!("objectif {pay}")), left),
            each(&ResultFigures::left, true, left),
        )
        .total(),
    );
    rows
}

/// The first year month by month of the base scenario or of the scenario given: its calendar, each sale and what is left.
pub async fn read_forecast_year_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    scenario: Option<Uuid>,
) -> Result<ShownForecastYear, ErrorDto>
where
    U: ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>
        + InvestmentReading<Error = E>
        + FinancingReading<Error = E>
        + ScenarioReading<Error = E>,
    U: WriteUnit<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + TargetHourlyRateOfTheVenue<Error = E>,
    E: Display,
{
    Ok(read_forecast_year_with_exact_inner(ports, scenario)
        .await?
        .shown)
}

/// The year as `read_forecast_year_inner` reads it, with the exact value of each cell of its table
/// beside it (CPT-27.17).
pub async fn read_forecast_year_with_exact_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    scenario: Option<Uuid>,
) -> Result<WithExact<ShownForecastYear, ExactFigureTable>, ErrorDto>
where
    U: ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>
        + InvestmentReading<Error = E>
        + FinancingReading<Error = E>
        + ScenarioReading<Error = E>,
    U: WriteUnit<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + TargetHourlyRateOfTheVenue<Error = E>,
    E: Display,
{
    let read = figures_read(ports, scenario).await?;
    let first = read.year_figures(0)?;
    let (rows, exact) = rows_and_exact(rows_of_the_year(&read));
    let shown = ShownForecastYear {
        toolbar: ForecastToolbar {
            title: the_year_said(&read, "L'ann\u{E9}e", "La premi\u{E8}re ann\u{E9}e"),
            subtitle: format!(
                "{} de chiffre d'affaires, {} pour toi",
                euros(&first.turnover),
                bounded(euros(&first.left()), read.bounds_of_what_is_left())
            ),
        },
        calendar: calendar_of(&read.forecast),
        table: FigureTable {
            title: "Mois par mois".to_string(),
            subtitle: in_euros(
                &read,
                "en euros hors taxes, selon les jours ouverts et la saison",
                "en euros, selon les jours ouverts et la saison",
            ),
            head: "Calendrier et ventes".to_string(),
            columns: read.months_of_the_first_year(),
            rows,
        },
    };
    Ok(WithExact { shown, exact })
}

// ---------- the cash plan ----------

/// The account's lowest point of the first year, said first: over zero, whether the winter months
/// are made up by the summer; under zero, in the bad tone (gap G-27.29-3).
fn cash_callout(read: &FiguresRead) -> Result<CashCallout, ErrorDto> {
    let months = read.cash.year(0);
    let lowest = read.cash.lowest(0).ok_or_else(no_forecast)?;
    let at = (months.iter())
        .position(|month| month.month == lowest.month)
        .unwrap_or_default();
    let month = month_name(lowest.month);
    let low = bounded(euros(&lowest.end), read.cash.bounds.of_the_cash());
    let pay = read.pay_said();
    if below_zero(&lowest.end) {
        return Ok(CashCallout {
            tone: CashCalloutTone::Bad,
            title: format!("Sous z\u{E9}ro fin {month}"),
            text: match pay {
                Some(pay) => format!(
                    "Au plus bas, {low}. Les mois d'hiver ne couvrent pas tes {pay} de \
                     pr\u{E9}l\u{E8}vement."
                ),
                None => format!("Au plus bas, {low}."),
            },
        });
    }
    let in_winter = read.forecast.seasons().get(at) == Some(&Some(Season::Winter));
    let made_up =
        (months.iter().skip(at + 1)).any(|month| month.end.compare(&lowest.end) == Sign::Positive);
    let text = match (in_winter && made_up, pay) {
        (true, Some(pay)) => format!(
            "Les mois d'hiver ne couvrent pas tes {pay} de pr\u{E9}l\u{E8}vement\u{202F}; l'\u{E9}t\u{E9} \
             les rattrape."
        ),
        (true, None) => "Les mois d'hiver ne couvrent pas ce qui sort du compte\u{202F}; \
                         l'\u{E9}t\u{E9} les rattrape."
            .to_string(),
        (false, _) => "Le compte reste au-dessus de z\u{E9}ro toute l'ann\u{E9}e.".to_string(),
    };
    Ok(CashCallout {
        tone: CashCalloutTone::Info,
        title: format!("Au plus bas fin {month}{BEFORE_A_COLON} {low}"),
        text,
    })
}

/// The rows of the account month by month over the first year: its beginning, the start, the
/// aids, what comes in and what goes out, and its end.
fn rows_of_the_cash(read: &FiguresRead) -> Vec<RowOf> {
    let months = read.cash.year(0);
    let bounds = read.cash.bounds;
    let (cash, costs, contributions) = (
        bounds.of_the_cash(),
        bounds.of_the_costs(),
        bounds.of_the_contributions(),
    );
    let each = |figure: &dyn Fn(&CashMonth) -> Amount, trouble: bool, bound: Bound| {
        Cells::of(months.iter().map(figure).collect(), |amount| {
            cell(amount, trouble, bound)
        })
    };
    let flowing = |figure: &dyn Fn(&CashMonth) -> &Amount| {
        (months.iter()).any(|month| !figure(month).is_zero())
    };
    let mut rows = vec![
        row(
            "D\u{E9}but du mois",
            bound_word(cash),
            each(&|month| month.beginning.clone(), true, cash),
        ),
        row(
            "D\u{E9}marrage",
            Some(if read.has_loans() {
                "apport, pr\u{EA}ts, achats".to_string()
            } else {
                "apport, achats".to_string()
            }),
            each(&|month| month.flows.start.clone(), false, Bound::Exact),
        ),
    ];
    if flowing(&|month| &month.flows.aids) {
        rows.push(row(
            "Aides",
            None,
            each(&|month| month.flows.aids.clone(), false, Bound::Exact),
        ));
    }
    rows.push(row(
        "Ventes encaiss\u{E9}es",
        None,
        each(&|month| month.flows.sales.clone(), false, Bound::Exact),
    ));
    rows.push(row(
        "Co\u{FB}ts variables",
        bound_word(costs),
        each(&|month| out(&month.flows.variable_costs), false, costs),
    ));
    if flowing(&|month| &month.flows.staff) {
        rows.push(row(
            "Personnel",
            None,
            each(&|month| out(&month.flows.staff), false, Bound::Exact),
        ));
    }
    rows.push(row(
        "Charges pay\u{E9}es",
        None,
        each(&|month| out(&month.flows.charges), false, Bound::Exact),
    ));
    rows.push(row(
        "Cotisations",
        bound_word(contributions),
        each(
            &|month| out(&month.flows.contributions),
            false,
            contributions,
        ),
    ));
    if read.has_loans() {
        rows.push(row(
            "Pr\u{EA}ts",
            Some("\u{E9}ch\u{E9}ances".to_string()),
            each(
                &|month| out(&month.flows.interest.plus(&month.flows.capital)),
                false,
                Bound::Exact,
            ),
        ));
    }
    rows.push(row(
        "Tes pr\u{E9}l\u{E8}vements",
        None,
        each(&|month| out(&month.flows.drawings), false, Bound::Exact),
    ));
    if read.subject_to_vat {
        rows.push(row(
            "TVA revers\u{E9}e",
            bound_word(cash),
            each(&|month| out(&month.flows.vat), false, cash),
        ));
    }
    rows.push(
        row(
            "Fin du mois",
            bound_word(cash),
            each(&|month| month.end.clone(), true, cash),
        )
        .total(),
    );
    rows
}

/// The cash plan of the first year of the base scenario or of the scenario given, its lowest
/// point said first.
pub async fn read_forecast_cash_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    scenario: Option<Uuid>,
) -> Result<ShownForecastCash, ErrorDto>
where
    U: ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>
        + InvestmentReading<Error = E>
        + FinancingReading<Error = E>
        + ScenarioReading<Error = E>,
    U: WriteUnit<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + TargetHourlyRateOfTheVenue<Error = E>,
    E: Display,
{
    Ok(read_forecast_cash_with_exact_inner(ports, scenario)
        .await?
        .shown)
}

/// The cash plan as `read_forecast_cash_inner` reads it, with its exact lowest point and the exact
/// value of each cell of its table beside it (CPT-27.17).
pub async fn read_forecast_cash_with_exact_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    scenario: Option<Uuid>,
) -> Result<WithExact<ShownForecastCash, ExactForecastCash>, ErrorDto>
where
    U: ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>
        + InvestmentReading<Error = E>
        + FinancingReading<Error = E>
        + ScenarioReading<Error = E>,
    U: WriteUnit<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + TargetHourlyRateOfTheVenue<Error = E>,
    E: Display,
{
    let read = figures_read(ports, scenario).await?;
    let (rows, table) = rows_and_exact(rows_of_the_cash(&read));
    let lowest = read.cash.lowest(0).ok_or_else(no_forecast)?;
    let exact = ExactForecastCash {
        lowest: ExactLowestCash {
            month: lowest.month.to_string(),
            amount: ExactRatio::of(lowest.end.euros()),
        },
        table,
    };
    let shown = ShownForecastCash {
        toolbar: ForecastToolbar {
            title: the_year_said(
                &read,
                "Tr\u{E9}sorerie",
                "Tr\u{E9}sorerie de la premi\u{E8}re ann\u{E9}e",
            ),
            subtitle: "Ce qui reste sur le compte \u{E0} chaque fin de mois".to_string(),
        },
        callout: cash_callout(&read)?,
        table: FigureTable {
            title: "Mois par mois".to_string(),
            subtitle: in_euros(&read, "en euros, TVA comprise", "en euros"),
            head: "Le compte".to_string(),
            columns: read.months_of_the_first_year(),
            rows,
        },
    };
    Ok(WithExact { shown, exact })
}

// ---------- the three years ----------

/// The months "Premier mois" proposes: those of the two years after today.
const MONTHS_OF_TWO_YEARS: usize = 24;

/// The heading of a year from 0: its calendar year (`2028`), or `Année 2` when the years span two.
pub(super) fn year_heading(read: &FiguresRead, year: usize) -> String {
    calendar_year_of(&read.forecast, year).map_or_else(
        || format!("Ann\u{E9}e {}", year + 1),
        |year| year.to_string(),
    )
}

/// The months the first month may be changed to: the 24 of the two years after today, from
/// January after it, the first month first when it is not among them.
fn first_month_choices(first: Month, today: CalendarDay) -> Vec<ChangeMonthShown> {
    let from = Month::january_after(today);
    let months: Vec<Month> = (0..MONTHS_OF_TWO_YEARS)
        .filter_map(|at| from.after(at))
        .collect();
    let kept = (!months.contains(&first)).then_some(first);
    (kept.into_iter().chain(months))
        .map(|month| ChangeMonthShown {
            month: month.to_string(),
            shown: month_said(month),
        })
        .collect()
}

/// What the three years change: the first month, the sales of years 2 and 3, each on the year
/// before, and the dated changes of the charges, each opening its charge.
fn what_changes(read: &FiguresRead, today: CalendarDay) -> WhatChangesShown {
    let on = |year: usize| match calendar_year_of(&read.forecast, year) {
        Some(_) => format!(
            "Ventes {}, sur {}",
            year_heading(read, year),
            year_heading(read, year - 1)
        ),
        None => format!(
            "Ventes de l'ann\u{E9}e {}, sur l'ann\u{E9}e {}",
            year + 1,
            year
        ),
    };
    let first = read.forecast.first_month();
    let changes: Vec<DatedChangeSaid> = (read.charges.iter())
        .flat_map(|charge| {
            (charge.changes().iter()).map(move |change| DatedChangeSaid {
                charge_id: charge.id().to_string(),
                said: format!("{} \u{E0} {}", charge.name().value(), change_said(change)),
            })
        })
        .collect();
    WhatChangesShown {
        title: "Ce que tu fais \u{E9}voluer".to_string(),
        first_month: FirstMonthShown {
            label: "Premier mois".to_string(),
            month: first.to_string(),
            shown: month_said(first),
            choices: first_month_choices(first, today),
        },
        second_year: ChangeOfAYearShown {
            label: on(1),
            value: number(read.forecast.change_of_the_second_year()),
        },
        third_year: ChangeOfAYearShown {
            label: on(2),
            value: number(read.forecast.change_of_the_third_year()),
        },
        dated_changes: DatedChangesSaid {
            label: "Charges dat\u{E9}es".to_string(),
            detail: "se changent dans Charges".to_string(),
            changes,
            none_said: "aucune".to_string(),
        },
    }
}

/// The rows of the three years: what they sell, cost and leave, a month against the pay aimed for,
/// and the account at the end of each.
fn rows_of_the_years(read: &FiguresRead) -> Vec<RowOf> {
    let years: Vec<(usize, &ResultFigures)> = (0..YEARS)
        .filter_map(|year| Some((year, read.result.year(year)?)))
        .collect();
    let costs = read.bounds_of_the_costs();
    let left = read.bounds_of_what_is_left();
    let contributions = read.result.bounds.of_the_contributions();
    let cash = read.cash.bounds.of_the_cash();
    let each = |figure: &dyn Fn(&ResultFigures) -> Amount, trouble: bool, bound: Bound| {
        Cells::of(
            (years.iter()).map(|(_, figures)| figure(figures)).collect(),
            |amount| cell_in_euros(amount, trouble, bound),
        )
    };
    let mut rows = vec![
        row(
            "Chiffre d'affaires",
            None,
            each(&|figures| figures.turnover.clone(), false, Bound::Exact),
        ),
        row(
            "Co\u{FB}ts variables",
            bound_word(costs),
            each(&|figures| out(&figures.variable_costs()), false, costs),
        ),
    ];
    if (years.iter()).any(|(_, figures)| !figures.staff.is_zero()) {
        rows.push(row(
            "Personnel",
            None,
            each(&|figures| out(&figures.staff), false, Bound::Exact),
        ));
    }
    rows.extend([
        row(
            "Charges fixes, annuelles, d\u{E9}marrage",
            None,
            each(
                &|figures| out(&figures.charges.plus(&figures.start)),
                false,
                Bound::Exact,
            ),
        ),
        row(
            "Amortissements",
            None,
            each(&|figures| out(&figures.depreciation), false, Bound::Exact),
        ),
        row(
            "Int\u{E9}r\u{EA}ts",
            None,
            each(&|figures| out(&figures.interest), false, Bound::Exact),
        ),
        row(
            "Cotisations",
            bound_word(contributions),
            each(&|figures| out(&figures.contributions), false, contributions),
        ),
        // Drawn as the mockup draws it, without the weight of a total: the month below it is the
        // figure of the three years.
        row(
            "Ce qui te reste",
            bound_word(left),
            each(&ResultFigures::left, true, left),
        ),
    ]);
    let pay = read.result.net_pay_aimed_for.as_ref();
    let months: Vec<Amount> = (years.iter())
        .map(|&(year, _)| read.result.left_a_month(year).unwrap_or_else(Amount::zero))
        .collect();
    let a_month = Cells::of(months, |figure| {
        let tone = if below_zero(figure) {
            FigureTone::Bad
        } else if left != Bound::Exact {
            FigureTone::Warn
        } else {
            match pay {
                Some(pay) if figure.compare(pay) == Sign::Negative => FigureTone::Warn,
                Some(_) => FigureTone::Good,
                None => FigureTone::Plain,
            }
        };
        FigureCell {
            text: euros(figure),
            tone,
        }
    });
    rows.push(
        row(
            &match read.pay_said() {
                Some(pay) => format!("Par mois, objectif {pay}"),
                None => "Par mois".to_string(),
            },
            bound_word(left),
            a_month,
        )
        .figure(),
    );
    let ends: Vec<Amount> = (years.iter())
        .map(|&(year, _)| {
            read.cash
                .end_of_the_year(year)
                .cloned()
                .unwrap_or_else(Amount::zero)
        })
        .collect();
    rows.push(row(
        "Tr\u{E9}sorerie en fin d'ann\u{E9}e",
        bound_word(cash),
        Cells::of(ends, |end| cell_in_euros(end, true, cash)),
    ));
    rows
}

/// The three years of the base scenario or of the scenario given, the first month by month: what changes over them, and
/// the figures year by year.
pub async fn read_forecast_three_years_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    scenario: Option<Uuid>,
) -> Result<ShownForecastThreeYears, ErrorDto>
where
    U: ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>
        + InvestmentReading<Error = E>
        + FinancingReading<Error = E>
        + ScenarioReading<Error = E>,
    U: WriteUnit<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + TargetHourlyRateOfTheVenue<Error = E>,
    E: Display,
{
    Ok(read_forecast_three_years_with_exact_inner(ports, scenario)
        .await?
        .shown)
}

/// The three years as `read_forecast_three_years_inner` reads them, with the exact value of each
/// cell of their table beside them (CPT-27.17).
pub async fn read_forecast_three_years_with_exact_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    scenario: Option<Uuid>,
) -> Result<WithExact<ShownForecastThreeYears, ExactFigureTable>, ErrorDto>
where
    U: ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>
        + InvestmentReading<Error = E>
        + FinancingReading<Error = E>
        + ScenarioReading<Error = E>,
    U: WriteUnit<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + TargetHourlyRateOfTheVenue<Error = E>,
    E: Display,
{
    let read = figures_read(ports, scenario).await?;
    let span = match (
        calendar_year_of(&read.forecast, 0),
        calendar_year_of(&read.forecast, YEARS - 1),
    ) {
        (Some(first), Some(last)) => format!("{first} \u{E0} {last}"),
        _ => "Trois ann\u{E9}es".to_string(),
    };
    let (rows, exact) = rows_and_exact(rows_of_the_years(&read));
    let shown = ShownForecastThreeYears {
        toolbar: ForecastToolbar {
            title: "Sur 3 ans".to_string(),
            subtitle: format!("{span}, la premi\u{E8}re mois par mois"),
        },
        what_changes: what_changes(&read, ports.station_time.today()),
        table: FigureTable {
            title: "Ann\u{E9}e par ann\u{E9}e".to_string(),
            subtitle: in_euros(&read, "en euros hors taxes", "en euros"),
            // The mockup leaves the head empty: the screen hides it, assistive technology reads it.
            head: "Les chiffres".to_string(),
            columns: (0..YEARS).map(|year| year_heading(&read, year)).collect(),
            rows,
        },
    };
    Ok(WithExact { shown, exact })
}

/// The Tauri commands of the forecast computed, each its operation on the forecast of the
/// application read with Purchasing, Recipes and the venue.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{
        ErrorDto, ShownForecastCash, ShownForecastSummary, ShownForecastThreeYears,
        ShownForecastYear,
    };
    use crate::forecast::ForecastOfTheStation;
    use crate::purchasing::Purchasing;
    use crate::recipes::Recipes;
    use crate::venue::VenueSettings;

    /// The summary of the first year.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_forecast_summary(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        scenario: Option<Uuid>,
    ) -> Result<ShownForecastSummary, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::read_forecast_summary_inner(&ports, scenario).await
        })
    }

    /// The first year month by month.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_forecast_year(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        scenario: Option<Uuid>,
    ) -> Result<ShownForecastYear, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::read_forecast_year_inner(&ports, scenario).await
        })
    }

    /// The cash plan of the first year.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_forecast_cash(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        scenario: Option<Uuid>,
    ) -> Result<ShownForecastCash, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::read_forecast_cash_inner(&ports, scenario).await
        })
    }

    /// The three years.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_forecast_three_years(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        scenario: Option<Uuid>,
    ) -> Result<ShownForecastThreeYears, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::read_forecast_three_years_inner(&ports, scenario).await
        })
    }
}
