//! The export of the forecast as an Excel workbook (CPT-27.15): the sheet "Exporter le
//! prévisionnel" (`Previsionnel-export`, `Previsionnel-export-incomplet`), then the workbook the
//! core writes, one sheet a part in the order of the mockups (`Previsionnel-xl-*`): the summary,
//! the assumptions with their source and their note, the income statement over three years, the
//! cash plan of each year month by month, the financing plan, the break-even, the investments and
//! their depreciation, the loans year by year, and when it is checked the full cost of the products
//! of each channel. Each figure is the core's, exact; the totals and the cells that follow from
//! others are formulas of sums, additions and subtractions written with the core's figure as their
//! result (decisions.md, "The choices of the tickets of M4", 22), the rest values. A cost missing is
//! said in a note of the summary and of each sheet its sale reaches, each bound with "au moins" or
//! "au plus". The file is written where the save dialog of the system says, as "Exporter les
//! données" does (`ExportDialogs`).

use std::collections::HashMap;
use std::fmt::Display;
use std::path::Path;

use comptoir_forecast::{
    AssumptionSource, Charge, ChargeKind, ChargeReading, ContributionBase, DepreciationOfTheYears,
    Financing, FinancingKind, FinancingReading, ForecastReading, InvestmentReading, Month,
    ProductForTheForecast, ProductsForTheForecast, SaleId, SaleReading, SaleUnit, SaleUnitPorts,
    SaleWay, ScenarioReading, SharedSales, StaffReading, TargetHourlyRateOfTheVenue, TheStart,
    VenueVat, list_scenarios, read_sale_unit,
};
use comptoir_journal::WriteUnit;
use comptoir_kernel::{
    Amount, CalendarDay, Ratio, listed_in_french, shown_amount_in_a_sentence,
    shown_amount_to_the_euro, shown_day, shown_month, shown_share,
};
use comptoir_workbook::{Cell, Day, Figure, Row, Sheet, Workbook, cell_name, in_the_sheet};
use uuid::Uuid;

use super::forecast::{
    ForecastOperationPorts, ForecastStores, closed_said, database, month_name, month_said, number,
    percent, source_said, way_said,
};
use super::forecast_charges::{change_said, lower_first, range_of};
use super::forecast_figures::{
    FiguresRead, bound_word, calendar_year_of, counted, every_missing, figures_read, missing_shown,
    with_its_minus, year_heading,
};
use super::forecast_investments::{depreciation_said, loan_said};
use crate::contract::{
    ErrorDto, ForecastExportChoice, ForecastExported, ForecastPageKey, ForecastPageShown,
    ForecastPartKey, ForecastPartShown, ForecastProjectShown, ForecastScenarioShown,
    IncompleteCallout, ShownForecastExport,
};
use crate::export::{ExportDialogs, ExportSaid, THE_FORECAST_WORKBOOK};
use crate::forecast::ForecastNeedsReading;

// ---------- the sheets and their names ----------

const SUMMARY: &str = "Synth\u{E8}se";
const ASSUMPTIONS: &str = "Hypoth\u{E8}ses";
const INCOME_STATEMENT: &str = "Compte de r\u{E9}sultat";
const FINANCING_PLAN: &str = "Plan de financement";
const BREAK_EVEN: &str = "Seuil";
const INVESTMENTS: &str = "Investissements";
const LOANS: &str = "Pr\u{EA}ts";
const FULL_COSTS: &str = "Co\u{FB}ts complets des recettes";

/// The parts in the order of the workbook, each with its label and what it holds on the sheet,
/// and whether it is checked when the sheet opens: every part but the full costs.
const PARTS: [(ForecastPartKey, &str, Option<&str>); 9] = [
    (ForecastPartKey::Summary, SUMMARY, None),
    (
        ForecastPartKey::Assumptions,
        "Hypoth\u{E8}ses et leurs notes",
        Some("ventes, calendrier, charges"),
    ),
    (
        ForecastPartKey::IncomeStatement,
        INCOME_STATEMENT,
        Some("3 ans"),
    ),
    (ForecastPartKey::CashPlan, "Plan de tr\u{E9}sorerie", None),
    (
        ForecastPartKey::FinancingPlan,
        FINANCING_PLAN,
        Some("3 ans"),
    ),
    (
        ForecastPartKey::BreakEven,
        "Seuil de rentabilit\u{E9}",
        None,
    ),
    (
        ForecastPartKey::Investments,
        "Investissements et amortissements",
        None,
    ),
    (
        ForecastPartKey::Loans,
        LOANS,
        Some("les \u{E9}ch\u{E9}anciers"),
    ),
    (
        ForecastPartKey::FullCosts,
        FULL_COSTS,
        Some("le d\u{E9}tail de chaque recette"),
    ),
];

/// The months of a year.
const MONTHS_IN_A_YEAR: usize = 12;

/// The three years of the forecast.
const YEARS: usize = 3;

/// A whole, in percent.
const WHOLE_PERCENT: f64 = 100.0;

// ---------- the figures as the workbook writes them ----------

/// The value of an exact figure, as a cell holds it: as close as a number of the workbook is.
fn value_of_ratio(ratio: &Ratio) -> f64 {
    let numerator: f64 = ratio.numerator().to_string().parse().unwrap_or(f64::NAN);
    let denominator: f64 = ratio.denominator().to_string().parse().unwrap_or(f64::NAN);
    numerator / denominator
}

fn value_of(amount: &Amount) -> f64 {
    value_of_ratio(amount.euros())
}

/// An amount to the unit.
fn amount(amount: &Amount) -> Cell {
    Cell::number(value_of(amount), Figure::Amount)
}

/// An amount the year takes, below zero.
fn taken(amount: &Amount) -> Cell {
    Cell::number(-value_of(amount), Figure::Amount)
}

/// An amount at the cent.
fn cents(amount: &Amount) -> Cell {
    Cell::number(value_of(amount), Figure::Cents)
}

/// A rate in percent, `1,75` for 1,75 %, as a fraction its format shows in percent.
fn rate(percent: &Ratio, decimals: u8) -> Cell {
    Cell::number(
        value_of_ratio(percent) / WHOLE_PERCENT,
        Figure::Percent { decimals },
    )
}

/// A share of the turnover in percent, `54,76`, written as the fraction it is.
fn share(percent: Option<&Ratio>) -> Cell {
    percent.map_or_else(Cell::empty, |percent| {
        Cell::number(value_of_ratio(percent) / WHOLE_PERCENT, Figure::Share)
    })
}

/// A number, its decimals as typed up to two.
fn quantity(value: &Ratio) -> Cell {
    let decimals = if value.denominator().to_string() == "1" {
        0
    } else {
        2
    };
    Cell::number(value_of_ratio(value), Figure::Number { decimals })
}

/// A cell that adds others, with its result: `=SUM(B4:B7)`, `=B8+B9`.
fn formula(text: String, result: &Amount) -> Cell {
    Cell::formula(text, value_of(result), Figure::Amount)
}

/// The same sum as a cell of another sheet, or the figure when that sheet is not written.
fn from_the_sheet(place: Option<(&str, String)>, result: &Amount) -> Cell {
    match place {
        Some((sheet, cell)) => formula(format!("={}", in_the_sheet(sheet, &cell)), result),
        None => amount(result),
    }
}

/// The sum of a column between two rows.
fn sum(column: usize, from: u32, to: u32) -> String {
    format!(
        "=SUM({}:{})",
        cell_name(column, from),
        cell_name(column, to)
    )
}

/// The column of a year on a sheet of three years beside its share: B, D, F.
fn column_with_its_share(year: usize) -> usize {
    1 + 2 * year
}

/// A change of the sales of a year on the one before, with its sign: `+ 8 %`.
fn change_of_a_year(change: &Ratio) -> String {
    let said = with_its_minus(percent(change));
    if said.starts_with('\u{2212}') {
        said
    } else {
        format!("+\u{A0}{said}")
    }
}

/// The note of a figure, its source and its note, as a row of the assumptions writes them.
fn source_and_note(source: AssumptionSource, note: Option<&comptoir_forecast::Note>) -> [Cell; 2] {
    [
        Cell::text(source_said(source)),
        note.map_or_else(Cell::empty, |note| Cell::text(note.value())),
    ]
}

/// A row of the assumptions: its name, its value, its unit, its source and its note.
fn assumption(name: impl Into<String>, value: Cell, unit: &str, said: [Cell; 2]) -> Row {
    let [source, note] = said;
    Row::line(vec![
        Cell::text(name),
        value,
        Cell::text(unit),
        source,
        note,
    ])
}

// ---------- what the workbook reads ----------

/// The forecast read for the workbook: the base scenario and the scenarios chosen, the unit of each
/// sale, the products of each channel sold on with its name, the venue and the day at the station.
pub(super) struct WorkbookRead {
    base: FiguresRead,
    /// The scenarios checked, the base among them when it is.
    scenarios: Vec<FiguresRead>,
    units: HashMap<SaleId, SaleUnit>,
    channels: Vec<(String, Vec<ProductForTheForecast>)>,
    venue: Option<String>,
    today: CalendarDay,
}

async fn workbook_read<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    scenarios: &[Option<Uuid>],
    with_the_full_costs: bool,
) -> Result<WorkbookRead, ErrorDto>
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
    N: ForecastNeedsReading<Error = E>,
    E: Display,
{
    let base = figures_read(ports, None).await?;
    let mut chosen = Vec::new();
    for scenario in scenarios {
        chosen.push(figures_read(ports, *scenario).await?);
    }
    let mut units = HashMap::new();
    for sale in &base.sales {
        let unit_ports = SaleUnitPorts {
            sales: ports.unit,
            products: ports.products,
            venue: ports.venue,
        };
        if let Ok(unit) = database(read_sale_unit(unit_ports, sale.id()).await)? {
            units.insert(sale.id(), unit);
        }
    }
    let mut channels = Vec::new();
    if with_the_full_costs {
        let names = database(ports.around.channel_names().await)?;
        let mut seen = Vec::new();
        for sale in &base.sales {
            let channel = sale.channel_id();
            if seen.contains(&channel) {
                continue;
            }
            seen.push(channel);
            let products = database(ports.products.products_of_channel(channel).await)?;
            let name = (names.iter())
                .find(|(id, _)| *id == Uuid::from(channel))
                .map_or_else(String::new, |(_, name)| name.clone());
            channels.push((name, products.unwrap_or_default()));
        }
    }
    Ok(WorkbookRead {
        base,
        scenarios: chosen,
        units,
        channels,
        venue: database(ports.around.venue_name().await)?,
        today: ports.station_time.today(),
    })
}

// ---------- what a cost missing is said in ----------

/// What a cost missing leaves out, said once at the head of each note: `Un coût manque : le coût
/// de « Commandes de fêtes » est compté sans « Purée de framboise ».`
pub(super) fn missing_said(read: &FiguresRead) -> Option<String> {
    if read.cost_is_complete() {
        return None;
    }
    let sales: Vec<&str> = (read.incomplete_sales().into_iter())
        .map(|sale| sale.name().value())
        .collect();
    let missing: Vec<String> = (read.result.missing.iter())
        .map(|missing| missing_shown(read, missing).label)
        .collect();
    Some(format!(
        "Un co\u{FB}t manque : le co\u{FB}t de {} est compt\u{E9} sans {}.",
        listed_in_french(&sales),
        listed_in_french(&missing)
    ))
}

/// The bound of a figure as a note says it: `au moins`, `au plus`, nothing when it is exact.
fn word(bound: comptoir_forecast::Bound) -> String {
    bound_word(bound).unwrap_or_default()
}

/// The note of a cost missing on a sheet: what is missing, then the bound of its figures.
fn missing_note(
    read: &FiguresRead,
    of_the_sheet: impl FnOnce(&FiguresRead) -> String,
) -> Option<Row> {
    missing_said(read).map(|said| Row::note(format!("{said} {}", of_the_sheet(read))))
}

// ---------- the income statement ----------

/// Where the figures of the income statement are, which the summary and the financing plan take.
struct IncomePlaces {
    turnover: u32,
    result: u32,
    self_financing: u32,
}

fn income_statement(read: &FiguresRead) -> Result<(Sheet, IncomePlaces), ErrorDto> {
    let changes = format!(
        "Les ann\u{E9}es 2 et 3 : {} puis {} de ventes, chaque ann\u{E9}e sur la pr\u{E9}c\u{E9}dente.",
        change_of_a_year(read.forecast.change_of_the_second_year()),
        change_of_a_year(read.forecast.change_of_the_third_year())
    );
    let in_euros = if read.subject_to_vat {
        "En euros, hors taxes."
    } else {
        "En euros, sans TVA."
    };
    let mut sheet = Sheet::new(INCOME_STATEMENT, INCOME_STATEMENT)
        .with_subtitle(format!("{in_euros} {changes}"));
    let statements: Vec<_> = (0..YEARS)
        .map(|year| {
            read.year_figures(year)
                .map(|figures| figures.income_statement())
        })
        .collect::<Result<_, _>>()?;
    let mut head = vec![Cell::empty()];
    for year in 0..YEARS {
        head.push(Cell::text(year_heading(read, year)));
        head.push(Cell::text("%"));
    }
    sheet.push(Row::head(head));

    // A row of the three years, each amount beside its share.
    let row_of = |name: &str, line: &dyn Fn(usize) -> (Cell, Option<Ratio>)| {
        let mut cells = vec![Cell::text(name)];
        for year in 0..YEARS {
            let (cell, its_share) = line(year);
            cells.push(cell);
            cells.push(share(its_share.as_ref()));
        }
        cells
    };

    let first_sale = sheet.next_row();
    for sale in &read.sales {
        let name = sale.name().value();
        let cells = row_of(name, &|year| {
            let line = (statements[year].sales.iter()).find(|(id, _)| *id == sale.id());
            match line {
                Some((_, line)) => (amount(&line.amount), line.share.clone()),
                None => (amount(&Amount::zero()), None),
            }
        });
        sheet.push(Row::line(cells));
    }
    let last_sale = sheet.next_row() - 1;
    let turnover = sheet.push(Row::total(row_of("Chiffre d'affaires", &|year| {
        let line = &statements[year].turnover;
        let cell = if read.sales.is_empty() {
            amount(&line.amount)
        } else {
            formula(
                sum(column_with_its_share(year), first_sale, last_sale),
                &line.amount,
            )
        };
        (cell, line.share.clone())
    })));
    let purchases = sheet.push(Row::line(row_of("Achats consomm\u{E9}s", &|year| {
        let line = &statements[year].purchases_consumed;
        (taken(&line.amount), line.share.clone())
    })));
    let gross_margin = sheet.push(Row::total(row_of("Marge brute", &|year| {
        let line = &statements[year].gross_margin;
        let column = column_with_its_share(year);
        let text = format!(
            "={}+{}",
            cell_name(column, turnover),
            cell_name(column, purchases)
        );
        (formula(text, &line.amount), line.share.clone())
    })));
    sheet.push(Row::line(row_of("Charges externes", &|year| {
        let line = &statements[year].external_charges;
        (taken(&line.amount), line.share.clone())
    })));
    sheet.push(Row::line(row_of("Imp\u{F4}ts et taxes", &|year| {
        let line = &statements[year].taxes;
        (taken(&line.amount), line.share.clone())
    })));
    if statements
        .iter()
        .any(|statement| !statement.staff.amount.is_zero())
    {
        sheet.push(Row::line(row_of("Charges de personnel", &|year| {
            let line = &statements[year].staff;
            (taken(&line.amount), line.share.clone())
        })));
    }
    let contributions = sheet.push(Row::line(row_of("Cotisations de l'exploitant", &|year| {
        let line = &statements[year].contributions;
        (taken(&line.amount), line.share.clone())
    })));
    let surplus = sheet.push(Row::total(row_of(
        "Exc\u{E9}dent brut d'exploitation",
        &|year| {
            let line = &statements[year].gross_operating_surplus;
            let column = column_with_its_share(year);
            (
                formula(sum(column, gross_margin, contributions), &line.amount),
                line.share.clone(),
            )
        },
    )));
    let depreciation = sheet.push(Row::line(row_of("Dotations aux amortissements", &|year| {
        let line = &statements[year].depreciation;
        (taken(&line.amount), line.share.clone())
    })));
    let operating = sheet.push(Row::total(row_of(
        "R\u{E9}sultat d'exploitation",
        &|year| {
            let line = &statements[year].operating_result;
            let column = column_with_its_share(year);
            let text = format!(
                "={}+{}",
                cell_name(column, surplus),
                cell_name(column, depreciation)
            );
            (formula(text, &line.amount), line.share.clone())
        },
    )));
    let financial = sheet.push(Row::line(row_of("Charges financi\u{E8}res", &|year| {
        let line = &statements[year].financial_charges;
        (taken(&line.amount), line.share.clone())
    })));
    let mut result_cells = row_of("R\u{E9}sultat de l'exercice", &|year| {
        let line = &statements[year].result_of_the_year;
        let column = column_with_its_share(year);
        let text = format!(
            "={}+{}",
            cell_name(column, operating),
            cell_name(column, financial)
        );
        (formula(text, &line.amount), line.share.clone())
    });
    for year in 0..YEARS {
        let at = column_with_its_share(year);
        result_cells[at] = result_cells[at].clone().trouble();
    }
    let result = sheet.push(Row::total(result_cells));
    sheet.push(Row::gap());
    let mut capacity = vec![Cell::text("Capacit\u{E9} d'autofinancement")];
    for (year, statement) in statements.iter().enumerate() {
        let column = column_with_its_share(year);
        let text = format!(
            "={}-{}",
            cell_name(column, result),
            cell_name(column, depreciation)
        );
        capacity.push(formula(text, &statement.self_financing_capacity.amount));
        capacity.push(Cell::empty());
    }
    let self_financing = sheet.push(Row::line(capacity));
    sheet.push(Row::note(
        "Les cotisations suivent le taux donn\u{E9} ; l'imp\u{F4}t sur le revenu n'est pas compt\u{E9}.",
    ));
    if let Some(note) = missing_note(read, |read| {
        let bounds = read.result.bounds;
        format!(
            "Les achats consomm\u{E9}s et les charges externes sont {} ce qui est \u{E9}crit ; les marges, les r\u{E9}sultats et la capacit\u{E9} d'autofinancement {}.",
            word(bounds.of_the_costs()),
            word(bounds.of_what_is_left())
        )
    }) {
        sheet.push(note);
    }
    Ok((
        sheet,
        IncomePlaces {
            turnover,
            result,
            self_financing,
        },
    ))
}

// ---------- the cash plan ----------

/// Where the account at the end of each month is on the sheet of a year.
struct CashPlaces {
    sheet: String,
    end: u32,
}

/// The column of the last month of a year on a sheet of the cash plan: M.
const LAST_MONTH: usize = MONTHS_IN_A_YEAR;

fn cash_plan(read: &FiguresRead, year: usize, before: Option<&CashPlaces>) -> (Sheet, CashPlaces) {
    let heading = year_heading(read, year);
    let name = format!("Tr\u{E9}sorerie {heading}");
    let subtitle = if year == 0 {
        "En euros, mois par mois. Les charges de l'ann\u{E9}e sont pay\u{E9}es dans leur mois."
            .to_string()
    } else {
        let change = if year == 1 {
            read.forecast.change_of_the_second_year()
        } else {
            read.forecast.change_of_the_third_year()
        };
        format!(
            "En euros, mois par mois. Le compte part de la fin {} ; les ventes {} sur l'ann\u{E9}e d'avant.",
            year_heading(read, year - 1),
            change_of_a_year(change)
        )
    };
    let mut sheet =
        Sheet::new(&name, format!("Plan de tr\u{E9}sorerie {heading}")).with_subtitle(subtitle);
    let months = read.cash.year(year);
    let mut head = vec![Cell::empty()];
    head.extend(months.iter().map(|month| {
        Cell::text(month.month.first_day().map_or_else(
            || month.month.to_string(),
            |day| shown_month(&day).to_string(),
        ))
    }));
    head.push(Cell::text("Total"));
    sheet.push(Row::head(head));

    // The rows are numbered before they are written: the beginning of a month is the end of the
    // month before, the end the sum of the column.
    let has_aids = (read.cash.months.iter()).any(|month| !month.flows.aids.is_zero());
    let has_staff = (read.cash.months.iter()).any(|month| !month.flows.staff.is_zero());
    let has_loans = read.has_loans();
    type Flow = fn(&comptoir_forecast::CashFlows) -> Amount;
    let mut flows: Vec<(&str, Flow)> = vec![("D\u{E9}marrage", |flows| flows.start.clone())];
    if has_aids {
        flows.push(("Aides", |flows| flows.aids.clone()));
    }
    flows.push(("Ventes encaiss\u{E9}es", |flows| flows.sales.clone()));
    flows.push(("Co\u{FB}ts variables", |flows| {
        Amount::zero().minus(&flows.variable_costs)
    }));
    if has_staff {
        flows.push(("Personnel", |flows| Amount::zero().minus(&flows.staff)));
    }
    flows.push(("Charges pay\u{E9}es", |flows| {
        Amount::zero().minus(&flows.charges)
    }));
    flows.push(("Cotisations", |flows| {
        Amount::zero().minus(&flows.contributions)
    }));
    if has_loans {
        flows.push(("\u{C9}ch\u{E9}ances des pr\u{EA}ts", |flows| {
            Amount::zero().minus(&flows.interest.plus(&flows.capital))
        }));
    }
    flows.push(("Pr\u{E9}l\u{E8}vements", |flows| {
        Amount::zero().minus(&flows.drawings)
    }));
    if read.subject_to_vat {
        flows.push(("TVA revers\u{E9}e", |flows| {
            Amount::zero().minus(&flows.vat)
        }));
    }
    let beginning = sheet.next_row();
    let first_flow = beginning + 1;
    let end = first_flow + u32::try_from(flows.len()).unwrap_or(0);

    let mut cells = vec![Cell::text("D\u{E9}but du mois")];
    for (at, month) in months.iter().enumerate() {
        let cell = match (at, before) {
            (0, Some(before)) => formula(
                format!(
                    "={}",
                    in_the_sheet(&before.sheet, &cell_name(LAST_MONTH, before.end))
                ),
                &month.beginning,
            ),
            (0, None) => amount(&month.beginning),
            (at, _) => formula(format!("={}", cell_name(at, end)), &month.beginning),
        };
        cells.push(cell);
    }
    sheet.push(Row::line(cells));
    for (label, flow) in &flows {
        let row = sheet.next_row();
        let mut cells = vec![Cell::text(*label)];
        let mut total = Amount::zero();
        for month in months {
            let figure = flow(&month.flows);
            total = total.plus(&figure);
            cells.push(amount(&figure));
        }
        cells.push(formula(
            sum(1, row, row).replace(
                &format!(":{}", cell_name(1, row)),
                &format!(":{}", cell_name(LAST_MONTH, row)),
            ),
            &total,
        ));
        sheet.push(Row::line(cells));
    }
    let mut cells = vec![Cell::text("Fin du mois")];
    for (at, month) in months.iter().enumerate() {
        cells.push(formula(sum(at + 1, beginning, end - 1), &month.end).trouble());
    }
    sheet.push(Row::total(cells));
    if let Some(note) = missing_note(read, |read| {
        let bounds = read.result.bounds;
        format!(
            "Les co\u{FB}ts variables sont {} ce qui est \u{E9}crit ; la tr\u{E9}sorerie {}.",
            word(bounds.of_the_costs()),
            word(bounds.of_the_cash())
        )
    }) {
        sheet.push(note);
    }
    (sheet, CashPlaces { sheet: name, end })
}

// ---------- the investments ----------

/// The row of the total of the investments, whose amounts kept the summary and the financing plan
/// take.
fn investments(read: &FiguresRead) -> (Sheet, u32) {
    let first = read.forecast.first_month();
    let mut sheet =
        Sheet::new(INVESTMENTS, "Investissements et amortissements").with_subtitle(format!(
            "Le montant retenu de chaque poste, amorti en ligne droite \u{E0} partir de {}.",
            month_said(first)
        ));
    let mut head = vec![
        Cell::text("Poste"),
        Cell::text("Basse"),
        Cell::text("Retenu"),
        Cell::text("Dur\u{E9}e"),
    ];
    head.extend((0..YEARS).map(|year| Cell::text(year_heading(read, year))));
    head.push(Cell::text("Reste \u{E0} amortir"));
    sheet.push(Row::head(head));
    let depreciation = DepreciationOfTheYears::of(first, &read.investments);
    let first_row = sheet.next_row();
    let mut low = Amount::zero();
    let mut kept = Amount::zero();
    let mut of_the_years = [Amount::zero(), Amount::zero(), Amount::zero()];
    for (investment, of) in read.investments.iter().zip(&depreciation) {
        let row = sheet.next_row();
        let years: Vec<Amount> = (0..YEARS).map(|year| of.year(year)).collect();
        let left = (years.iter()).fold(investment.kept().clone(), |left, year| left.minus(year));
        low = low.plus(&investment.estimate().low);
        kept = kept.plus(investment.kept());
        for (sum, year) in of_the_years.iter_mut().zip(&years) {
            *sum = sum.plus(year);
        }
        let mut cells = vec![
            Cell::text(format!(
                "{} ({})",
                investment.name().value(),
                lower_first(investment.category().value())
            )),
            amount(&investment.estimate().low).typed(),
            amount(investment.kept()).typed(),
            Cell::text(depreciation_said(investment.depreciation_years())),
        ];
        cells.extend(years.iter().map(amount));
        cells.push(formula(
            format!(
                "={}-SUM({}:{})",
                cell_name(2, row),
                cell_name(4, row),
                cell_name(6, row)
            ),
            &left,
        ));
        sheet.push(Row::line(cells));
    }
    let last_row = sheet.next_row() - 1;
    let total_left = (of_the_years.iter()).fold(kept.clone(), |left, year| left.minus(year));
    let sum_of = |column: usize, result: &Amount| {
        if read.investments.is_empty() {
            amount(result)
        } else {
            formula(sum(column, first_row, last_row), result)
        }
    };
    let mut total = vec![
        Cell::text("Total"),
        sum_of(1, &low),
        sum_of(2, &kept),
        Cell::empty(),
    ];
    for (year, of_the_year) in of_the_years.iter().enumerate() {
        total.push(sum_of(4 + year, of_the_year));
    }
    total.push(sum_of(7, &total_left));
    let total = sheet.push(Row::total(total));
    (sheet, total)
}

// ---------- the financing plan ----------

/// An amount of a year of the plan of financing, as a line of its needs reads it.
type AmountOfTheYear = fn(&comptoir_forecast::FinancingPlanYear) -> &Amount;

fn financing_plan(
    read: &FiguresRead,
    income: Option<&IncomePlaces>,
    investments_total: Option<u32>,
) -> Sheet {
    let mut sheet = Sheet::new(FINANCING_PLAN, FINANCING_PLAN)
        .with_subtitle("Les besoins et ce qui les paie, ann\u{E9}e par ann\u{E9}e.");
    let plan = &read.cash.financing_plan;
    let heading = |first: &str| {
        let mut head = vec![Cell::text(first)];
        head.extend((0..YEARS).map(|year| Cell::text(year_heading(read, year))));
        Row::head(head)
    };
    sheet.push(heading("Besoins"));
    let first_need = sheet.next_row();
    let mut investments = vec![Cell::text("Investissements")];
    for (year, of) in plan.iter().enumerate() {
        let place = match (year, investments_total) {
            (0, Some(total)) => Some((INVESTMENTS, cell_name(2, total))),
            _ => None,
        };
        investments.push(from_the_sheet(place, &of.investments));
    }
    sheet.push(Row::line(investments));
    let rows: [(&str, AmountOfTheYear); 3] = [
        (
            "D\u{E9}p\u{F4}t de garantie et stock de d\u{E9}part",
            |of| &of.deposit_and_stock,
        ),
        ("Remboursement des pr\u{EA}ts", |of| &of.capital_repaid),
        ("Pr\u{E9}l\u{E8}vements", |of| &of.drawings),
    ];
    for (label, of_the_year) in rows {
        let mut cells = vec![Cell::text(label)];
        cells.extend(plan.iter().map(|of| amount(of_the_year(of))));
        sheet.push(Row::line(cells));
    }
    let last_need = sheet.next_row() - 1;
    let mut cells = vec![Cell::text("Total des besoins")];
    for (year, of) in plan.iter().enumerate() {
        cells.push(formula(sum(1 + year, first_need, last_need), &of.needs()));
    }
    let needs = sheet.push(Row::total(cells));
    sheet.push(Row::gap());
    sheet.push(heading("Ressources"));
    let first_resource = sheet.next_row();
    let mut own = vec![Cell::text("Apport")];
    own.extend(plan.iter().enumerate().map(|(year, of)| {
        let cell = amount(&of.own_contribution);
        if year == 0 { cell.typed() } else { cell }
    }));
    sheet.push(Row::line(own));
    for loan in (read.financing.iter())
        .filter(|financing| matches!(financing.kind(), FinancingKind::Loan { .. }))
    {
        let mut cells = vec![Cell::text(loan.name().value())];
        cells.push(amount(loan.amount()).typed());
        cells.extend((1..YEARS).map(|_| amount(&Amount::zero())));
        sheet.push(Row::line(cells));
    }
    let aids: Vec<&Financing> = (read.financing.iter())
        .filter(|financing| matches!(financing.kind(), FinancingKind::Aid { .. }))
        .collect();
    if !aids.is_empty() {
        let label = match aids.as_slice() {
            [one] => one.name().value().to_string(),
            _ => "Aides".to_string(),
        };
        let mut cells = vec![Cell::text(label)];
        cells.extend(plan.iter().map(|of| amount(&of.aids)));
        sheet.push(Row::line(cells));
    }
    let mut capacity = vec![Cell::text("Capacit\u{E9} d'autofinancement")];
    for (year, of) in plan.iter().enumerate() {
        let place = income.map(|income| {
            (
                INCOME_STATEMENT,
                cell_name(column_with_its_share(year), income.self_financing),
            )
        });
        capacity.push(from_the_sheet(place, &of.self_financing_capacity));
    }
    sheet.push(Row::line(capacity));
    if read.subject_to_vat {
        let mut cells = vec![Cell::text("TVA restant due")];
        cells.extend(plan.iter().map(|of| amount(&of.vat_owed)));
        sheet.push(Row::line(cells));
    }
    let last_resource = sheet.next_row() - 1;
    let mut cells = vec![Cell::text("Total des ressources")];
    for (year, of) in plan.iter().enumerate() {
        cells.push(formula(
            sum(1 + year, first_resource, last_resource),
            &of.resources(),
        ));
    }
    let resources = sheet.push(Row::total(cells));
    sheet.push(Row::gap());
    let mut cells = vec![Cell::text("Variation de tr\u{E9}sorerie")];
    for (year, of) in plan.iter().enumerate() {
        let text = format!(
            "={}-{}",
            cell_name(1 + year, resources),
            cell_name(1 + year, needs)
        );
        cells.push(formula(text, &of.change_of_the_cash()));
    }
    let change = sheet.push(Row::total(cells));
    let end = sheet.next_row();
    let mut cells = vec![Cell::text("Tr\u{E9}sorerie en fin d'ann\u{E9}e")];
    for year in 0..plan.len() {
        let account = read
            .cash
            .end_of_the_year(year)
            .cloned()
            .unwrap_or_else(Amount::zero);
        let text = if year == 0 {
            format!("={}", cell_name(1, change))
        } else {
            format!("={}+{}", cell_name(year, end), cell_name(1 + year, change))
        };
        cells.push(formula(text, &account).trouble());
    }
    sheet.push(Row::line(cells));
    if let Some(note) = missing_note(read, |read| {
        format!(
            "La capacit\u{E9} d'autofinancement, les ressources et la tr\u{E9}sorerie sont {} ce qui est \u{E9}crit.",
            word(read.result.bounds.of_the_cash())
        )
    }) {
        sheet.push(note);
    }
    sheet
}

// ---------- the break-even ----------

/// Where the break-even without pay and with it are, which the summary takes.
struct BreakEvenPlaces {
    without_pay: Option<u32>,
    with_pay: Option<u32>,
}

fn break_even(
    read: &FiguresRead,
    income: Option<&IncomePlaces>,
) -> Result<(Sheet, BreakEvenPlaces), ErrorDto> {
    let first = read.year_figures(0)?;
    let heading = year_heading(read, 0);
    let mut sheet = Sheet::new(BREAK_EVEN, format!("Seuil de rentabilit\u{E9} {heading}"))
        .with_subtitle("Le chiffre d'affaires qui couvre les charges, puis la r\u{E9}mun\u{E9}ration vis\u{E9}e.");
    sheet.push(Row::head(vec![
        Cell::empty(),
        Cell::text("Montant"),
        Cell::text("Lecture"),
    ]));
    let place = income.map(|income| (INCOME_STATEMENT, cell_name(1, income.turnover)));
    sheet.push(Row::line(vec![
        Cell::text("Chiffre d'affaires pr\u{E9}vu"),
        from_the_sheet(place, &first.turnover),
    ]));
    let variable = first.variable_costs();
    sheet.push(Row::line(vec![
        Cell::text("Co\u{FB}ts variables"),
        taken(&variable),
        Cell::text(
            shown_share(variable.euros(), first.turnover.euros())
                .map(|share| format!("{share} du chiffre d'affaires"))
                .unwrap_or_default(),
        ),
    ]));
    let contribution_rate = &read.result.contribution_rate;
    if let Some(margin_rate) = first.margin_rate() {
        let (label, kept) = match read.result.contribution_base {
            ContributionBase::Turnover => (
                "Taux de marge, cotisations d\u{E9}duites",
                margin_rate.minus(contribution_rate),
            ),
            ContributionBase::Result => ("Taux de marge", margin_rate),
        };
        sheet.push(Row::line(vec![
            Cell::text(label),
            rate(&kept, 1),
            Cell::text("ce qui reste de chaque euro vendu"),
        ]));
    }
    let fixed = first.margin().minus(&first.result_before_contributions());
    sheet.push(Row::line(vec![
        Cell::text("Charges fixes, amortissements, int\u{E9}r\u{EA}ts"),
        taken(&fixed),
    ]));
    let mut places = BreakEvenPlaces {
        without_pay: None,
        with_pay: None,
    };
    let reached_said =
        |reached: &Option<(Month, Amount)>, missing: &Option<Amount>| match (reached, missing) {
            (Some((month, _)), _) => format!("atteint fin {}", month_name(*month)),
            (None, Some(missing)) => format!("il manque {}", shown_amount_to_the_euro(missing)),
            (None, None) => "pas atteint dans l'ann\u{E9}e".to_string(),
        };
    if let Some(without) = read.result.break_even_without_pay() {
        places.without_pay = Some(sheet.push(Row::total(vec![
            Cell::text("Seuil sans r\u{E9}mun\u{E9}ration"),
            amount(&without.turnover),
            Cell::text(reached_said(&without.reached, &without.missing)),
        ])));
    }
    if let (Some(pay), Some(with)) = (
        read.result.net_pay_aimed_for.as_ref(),
        read.result.break_even_with_pay(),
    ) {
        sheet.push(Row::line(vec![
            Cell::text(format!(
                "R\u{E9}mun\u{E9}ration vis\u{E9}e, {} par mois",
                shown_amount_in_a_sentence(pay)
            )),
            taken(&pay.times(&Ratio::from(MONTHS_IN_A_YEAR as i64))),
        ]));
        let said = match &with.missing {
            Some(missing) => format!("il manque {}", shown_amount_to_the_euro(missing)),
            None => format!(
                "d\u{E9}pass\u{E9} de {}",
                shown_amount_to_the_euro(&first.turnover.minus(&with.turnover))
            ),
        };
        places.with_pay = Some(sheet.push(Row::total(vec![
            Cell::text("Seuil avec la r\u{E9}mun\u{E9}ration vis\u{E9}e"),
            amount(&with.turnover),
            Cell::text(said),
        ])));
    }
    if let Some(note) = missing_note(read, |read| {
        let bounds = read.result.bounds;
        format!(
            "Les co\u{FB}ts variables sont {} ce qui est \u{E9}crit, le seuil {}.",
            word(bounds.of_the_costs()),
            word(bounds.of_the_break_even())
        )
    }) {
        sheet.push(note);
    }
    Ok((sheet, places))
}

// ---------- the loans ----------

fn loans(read: &FiguresRead) -> Sheet {
    let first_month = read.forecast.first_month();
    let loans: Vec<&Financing> = (read.financing.iter())
        .filter(|financing| matches!(financing.kind(), FinancingKind::Loan { .. }))
        .collect();
    let subtitle = if loans.is_empty() {
        "Aucun pr\u{EA}t."
    } else {
        "Chaque pr\u{EA}t ann\u{E9}e par ann\u{E9}e : \u{E9}ch\u{E9}ances, int\u{E9}r\u{EA}ts, capital et restant d\u{FB}."
    };
    let mut sheet = Sheet::new(LOANS, LOANS).with_subtitle(subtitle);
    sheet.push(Row::head(vec![
        Cell::text("Ann\u{E9}e"),
        Cell::text("\u{C9}ch\u{E9}ances"),
        Cell::text("Pay\u{E9}"),
        Cell::text("Int\u{E9}r\u{EA}ts"),
        Cell::text("Capital"),
        Cell::text("Restant d\u{FB}"),
        Cell::empty(),
    ]));
    for loan in loans {
        let Some(schedule) = loan.schedule(first_month) else {
            continue;
        };
        sheet.push(Row::section(vec![
            Cell::text(loan.name().value()),
            Cell::empty(),
            Cell::empty(),
            Cell::empty(),
            Cell::empty(),
            Cell::empty(),
            Cell::text(loan_said(&read.forecast, loan)),
        ]));
        let first_row = sheet.next_row();
        let (mut payments, mut paid, mut interest, mut capital) =
            (0_i64, Amount::zero(), Amount::zero(), Amount::zero());
        for (year, months) in schedule.months.chunks(MONTHS_IN_A_YEAR).enumerate() {
            let count = (months.iter())
                .filter(|month| !month.capital.is_zero())
                .count();
            if count == 0 {
                continue;
            }
            let of = |amount: fn(&comptoir_forecast::ScheduleMonth) -> &Amount| {
                (months.iter()).fold(Amount::zero(), |sum, month| sum.plus(amount(month)))
            };
            let (year_interest, year_capital) = (of(|m| &m.interest), of(|m| &m.capital));
            let year_paid = year_interest.plus(&year_capital);
            let count = i64::try_from(count).unwrap_or(0);
            payments += count;
            paid = paid.plus(&year_paid);
            interest = interest.plus(&year_interest);
            capital = capital.plus(&year_capital);
            let left = months
                .last()
                .map_or_else(Amount::zero, |month| month.left.clone());
            let label = calendar_year_of(&read.forecast, year).map_or_else(
                || format!("Ann\u{E9}e {}", year + 1),
                |year| year.to_string(),
            );
            let row = sheet.next_row();
            sheet.push(Row::line(vec![
                Cell::text(label),
                Cell::number(count as f64, Figure::Number { decimals: 0 }),
                formula(
                    format!("={}+{}", cell_name(3, row), cell_name(4, row)),
                    &year_paid,
                ),
                cents(&year_interest),
                cents(&year_capital),
                cents(&left),
            ]));
        }
        let last_row = sheet.next_row() - 1;
        sheet.push(Row::total(vec![
            Cell::text("Total"),
            Cell::formula(
                sum(1, first_row, last_row),
                payments as f64,
                Figure::Number { decimals: 0 },
            ),
            formula(sum(2, first_row, last_row), &paid),
            Cell::formula(
                sum(3, first_row, last_row),
                value_of(&interest),
                Figure::Cents,
            ),
            Cell::formula(
                sum(4, first_row, last_row),
                value_of(&capital),
                Figure::Cents,
            ),
            Cell::empty(),
        ]));
        sheet.push(Row::gap());
    }
    for aid in &read.financing {
        if let FinancingKind::Aid { amount, month } = aid.kind() {
            sheet.push(Row::note(format!(
                "{} : {} vers\u{E9}s en {}, rien \u{E0} rembourser.",
                aid.name().value(),
                shown_amount_in_a_sentence(amount),
                month_said(*month)
            )));
        }
    }
    sheet
}

// ---------- the assumptions ----------

fn assumptions(read: &WorkbookRead) -> Sheet {
    let base = &read.base;
    let mut sheet = Sheet::new(ASSUMPTIONS, ASSUMPTIONS).with_subtitle(
        "Chaque valeur avec sa source (mesur\u{E9}, contrat, devis, sondage, estim\u{E9}) et sa note.",
    );
    sheet.push(Row::head(vec![
        Cell::text("Hypoth\u{E8}se"),
        Cell::text("Valeur"),
        Cell::text("Unit\u{E9}"),
        Cell::text("Source"),
        Cell::text("Note"),
    ]));
    let nothing = || [Cell::empty(), Cell::empty()];
    let section = |name: &str, source: &str, note: &str| {
        Row::section(vec![
            Cell::text(name),
            Cell::empty(),
            Cell::empty(),
            Cell::text(source),
            Cell::text(note),
        ])
    };
    sheet.push(section("Calendrier", "", ""));
    sheet.push(assumption(
        "Jours ouverts",
        quantity(&base.forecast.days_open_in_the_year()),
        "jours",
        [Cell::empty(), Cell::text(closed_said(&base.forecast))],
    ));

    for sale in &base.sales {
        sheet.push(section(
            sale.name().value(),
            source_said(sale.source()),
            way_said(sale.way().kind()),
        ));
        let unit = read.units.get(&sale.id());
        let mut rows: Vec<Row> = Vec::new();
        match sale.way() {
            SaleWay::VisitorsAndBasket {
                visitors_in_winter,
                visitors_in_summer,
                ..
            } => {
                rows.push(assumption(
                    "Clients par jour, hiver",
                    quantity(visitors_in_winter).typed(),
                    "clients",
                    nothing(),
                ));
                rows.push(assumption(
                    "Clients par jour, \u{E9}t\u{E9}",
                    quantity(visitors_in_summer).typed(),
                    "clients",
                    nothing(),
                ));
                for line in unit.map(|unit| unit.lines.as_slice()).unwrap_or_default() {
                    rows.push(assumption(
                        line.name.clone(),
                        quantity(&line.quantity).typed(),
                        "par client",
                        nothing(),
                    ));
                }
                if let Some(unit) = unit {
                    rows.push(assumption(
                        "Panier moyen",
                        cents(&unit.value),
                        "par client",
                        nothing(),
                    ));
                    rows.push(assumption(
                        "Co\u{FB}t du panier",
                        cents(&unit.cost),
                        "d'apr\u{E8}s les recettes",
                        nothing(),
                    ));
                }
            }
            SaleWay::ByMarket {
                placement,
                one_amount,
                markets,
                ..
            } => {
                let most = (markets.iter())
                    .max_by(|one, other| one.compare(other).into())
                    .cloned()
                    .unwrap_or_else(Ratio::zero);
                rows.push(assumption(
                    "March\u{E9}s par mois, au plus",
                    quantity(&most).typed(),
                    "march\u{E9}s",
                    nothing(),
                ));
                match one_amount {
                    Some(one) => {
                        rows.push(assumption(
                            "Montant par march\u{E9}",
                            amount(&one.amount).typed(),
                            "",
                            nothing(),
                        ));
                        rows.push(assumption(
                            "Co\u{FB}ts variables",
                            rate(&one.cost_rate, 1).typed(),
                            "du montant",
                            nothing(),
                        ));
                    }
                    None => {
                        for line in unit.map(|unit| unit.lines.as_slice()).unwrap_or_default() {
                            let price = (line.value.euros().divided_by(&line.quantity).ok())
                                .map(|price| {
                                    format!(
                                        "pi\u{E8}ces \u{E0} {}",
                                        with_its_minus(comptoir_kernel::shown_amount(
                                            &Amount::of_euros(price)
                                        ))
                                    )
                                })
                                .unwrap_or_else(|| "pi\u{E8}ces".to_string());
                            rows.push(assumption(
                                line.name.clone(),
                                quantity(&line.quantity).typed(),
                                &price,
                                nothing(),
                            ));
                        }
                    }
                }
                rows.push(assumption(
                    "Placement",
                    cents(placement).typed(),
                    "par march\u{E9}",
                    nothing(),
                ));
            }
            SaleWay::Gathering {
                price_per_person,
                people_in_winter,
                people_in_summer,
                dates,
                hours_per_date,
                ..
            } => {
                rows.push(assumption(
                    "Prix par personne",
                    cents(price_per_person).typed(),
                    "",
                    nothing(),
                ));
                rows.push(assumption(
                    "Participants, hiver",
                    quantity(people_in_winter).typed(),
                    "par date",
                    nothing(),
                ));
                rows.push(assumption(
                    "Participants, \u{E9}t\u{E9}",
                    quantity(people_in_summer).typed(),
                    "par date",
                    nothing(),
                ));
                let all = (dates.iter()).fold(Ratio::zero(), |sum, dates| sum.plus(dates));
                rows.push(assumption(
                    "Dates",
                    quantity(&all),
                    "sur l'ann\u{E9}e",
                    nothing(),
                ));
                rows.push(assumption(
                    "Heures par date",
                    quantity(hours_per_date).typed(),
                    "heures",
                    nothing(),
                ));
            }
            SaleWay::AmountOverTheYear {
                amount: over_the_year,
                hours_per_100_euros,
                ..
            } => {
                let last_year = sale.last_year().map(|last| {
                    format!("{} l'ann\u{E9}e d'avant", shown_amount_in_a_sentence(last))
                });
                rows.push(assumption(
                    "Montant sur l'ann\u{E9}e",
                    amount(over_the_year).typed(),
                    "r\u{E9}parti par mois",
                    [
                        Cell::empty(),
                        last_year.map_or_else(Cell::empty, Cell::text),
                    ],
                ));
                if let Some(cost_rate) = unit.and_then(|unit| unit.cost_rate.as_ref()) {
                    rows.push(assumption(
                        "Co\u{FB}ts variables",
                        rate(cost_rate, 1),
                        "du montant",
                        nothing(),
                    ));
                }
                rows.push(assumption(
                    "Heures pour 100 \u{20AC}",
                    quantity(hours_per_100_euros).typed(),
                    "heures",
                    nothing(),
                ));
            }
        }
        // The note of the sale on its first row, and what its cost leaves out.
        let mut note = sale.note().map(|note| note.value().to_string());
        if (base.year.sale(sale.id())).is_some_and(|year| !year.cost_is_complete()) {
            let missing: Vec<String> = (base.result.missing.iter())
                .filter(|missing| missing.sales.contains(&sale.id()))
                .map(|missing| missing_shown(base, missing).label)
                .collect();
            let said = format!(
                "Un co\u{FB}t manque : compt\u{E9} sans {}, son co\u{FB}t est {} ce qui est \u{E9}crit.",
                listed_in_french(&missing),
                word(base.result.bounds.of_the_costs())
            );
            note = Some(match note {
                Some(note) => format!("{note} {said}"),
                None => said,
            });
        }
        if let (Some(first), Some(note)) = (rows.first_mut(), note) {
            first.cells.resize(5, Cell::empty());
            first.cells[4] = Cell::text(note);
        }
        for row in rows {
            sheet.push(row);
        }
    }

    sheet.push(section("Charges", "", ""));
    for charge in &base.charges {
        sheet.push(charge_row(base, charge));
    }
    for member in &base.staff {
        let hours = member.hours_of_the_year();
        sheet.push(assumption(
            member.name().value(),
            cents(member.hourly_cost()).typed(),
            &format!("de l'heure, {} h sur l'ann\u{E9}e", number(&hours)),
            source_and_note(member.source(), member.note()),
        ));
    }
    for sale in &base.sales {
        if let SaleWay::Gathering {
            helper: Some(helper),
            ..
        } = sale.way()
        {
            sheet.push(assumption(
                helper.name.clone(),
                amount(&helper.cost_per_date).typed(),
                "par date",
                [
                    Cell::empty(),
                    helper
                        .description
                        .as_deref()
                        .map_or_else(Cell::empty, Cell::text),
                ],
            ));
        }
    }

    if !base.investments.is_empty() {
        sheet.push(section(INVESTMENTS, "", ""));
        for investment in &base.investments {
            let range = range_of(investment.estimate())
                .map(|range| format!("de {range}"))
                .unwrap_or_default();
            sheet.push(assumption(
                investment.name().value(),
                amount(investment.kept()).typed(),
                &range,
                source_and_note(investment.source(), investment.note()),
            ));
        }
    }

    sheet.push(section("Financement", "", ""));
    sheet.push(assumption(
        "Apport",
        amount(base.forecast.own_contribution()).typed(),
        "le tien",
        nothing(),
    ));
    for financing in &base.financing {
        let unit = match financing.kind() {
            FinancingKind::Loan { .. } => loan_said(&base.forecast, financing),
            FinancingKind::Aid { month, .. } => {
                format!("vers\u{E9}e en {}", month_said(*month))
            }
        };
        sheet.push(assumption(
            financing.name().value(),
            amount(financing.amount()).typed(),
            &unit,
            source_and_note(financing.source(), financing.note()),
        ));
    }

    sheet.push(section("L'exploitant", "", ""));
    if let Some(contribution) = base.forecast.contribution_rate() {
        let of = match base.forecast.contribution_base() {
            ContributionBase::Turnover => "du chiffre d'affaires",
            ContributionBase::Result => "du r\u{E9}sultat",
        };
        sheet.push(assumption(
            "Cotisations",
            rate(contribution, 1).typed(),
            of,
            [Cell::empty(), Cell::text("le taux donn\u{E9}")],
        ));
    }
    if let Some(pay) = base.forecast.net_pay_aimed_for() {
        sheet.push(assumption(
            "R\u{E9}mun\u{E9}ration vis\u{E9}e",
            amount(pay).typed(),
            "net par mois",
            nothing(),
        ));
    }
    for (year, change) in [
        (1, base.forecast.change_of_the_second_year()),
        (2, base.forecast.change_of_the_third_year()),
    ] {
        sheet.push(assumption(
            format!("Ventes {}", year_heading(base, year)),
            rate(change, 1).typed(),
            "sur l'ann\u{E9}e d'avant",
            nothing(),
        ));
    }
    sheet
}

/// A charge as a row of the assumptions writes it, its amount kept and its range, its month or
/// its rate, its source and its note.
fn charge_row(read: &FiguresRead, charge: &Charge) -> Row {
    let said = source_and_note(charge.source(), charge.note());
    let name = charge.name().value();
    match charge.kind() {
        ChargeKind::EachMonth { estimate, changes } => {
            let mut unit = match range_of(estimate) {
                Some(range) => format!("par mois, de {range}"),
                None => "par mois".to_string(),
            };
            for change in changes {
                unit.push_str(&format!(", puis {}", change_said(change)));
            }
            assumption(name, amount(&estimate.kept).typed(), &unit, said)
        }
        ChargeKind::EachYear {
            estimate,
            month,
            is_a_tax,
        } => {
            let in_the_month = (read.forecast.months().into_iter())
                .find(|of| of.month() == *month)
                .map(month_name)
                .unwrap_or_default();
            let mut unit = format!("par an, en {in_the_month}");
            if let Some(range) = range_of(estimate) {
                unit.push_str(&format!(", de {range}"));
            }
            if *is_a_tax {
                unit.push_str(", un imp\u{F4}t");
            }
            assumption(name, amount(&estimate.kept).typed(), &unit, said)
        }
        ChargeKind::ShareOfSales { rate: of, sales } => {
            let unit = match sales {
                SharedSales::Every => "de toutes les ventes".to_string(),
                SharedSales::Named(named) => {
                    let names: Vec<&str> =
                        named.iter().filter_map(|id| read.sale_name(*id)).collect();
                    format!("de {}", listed_in_french(&names))
                }
            };
            assumption(name, rate(of, 2).typed(), &unit, said)
        }
        ChargeKind::Start {
            amount: start,
            is_a_charge,
        } => {
            let unit = if *is_a_charge {
                "au d\u{E9}marrage, une charge"
            } else {
                "au d\u{E9}marrage, en tr\u{E9}sorerie"
            };
            assumption(name, amount(start).typed(), unit, said)
        }
    }
}

// ---------- the full costs ----------

fn full_costs(read: &WorkbookRead) -> Sheet {
    let mut sheet = Sheet::new(FULL_COSTS, FULL_COSTS).with_subtitle(
        "Ce que co\u{FB}te une pi\u{E8}ce de chaque produit des canaux vendus : mati\u{E8}re, \u{E9}nergie, emballage et forfait du canal.",
    );
    sheet.push(Row::head(vec![
        Cell::text("Produit"),
        Cell::text("Prix"),
        Cell::text("Mati\u{E8}re"),
        Cell::text("\u{C9}nergie"),
        Cell::text("Emballage"),
        Cell::text("Forfait"),
        Cell::text("Co\u{FB}t d'une pi\u{E8}ce"),
        Cell::text("Note"),
    ]));
    for (channel, products) in &read.channels {
        sheet.push(Row::section(vec![Cell::text(channel.clone())]));
        for product in products {
            let cost = &product.cost;
            let row = sheet.next_row();
            let whole = cost.before_the_fees().plus(&cost.flat_amount);
            let note = if cost.missing.is_empty() {
                Cell::empty()
            } else {
                let names: Vec<&str> = cost.missing.iter().map(|item| item.name.as_str()).collect();
                Cell::text(format!(
                    "au moins : compt\u{E9} sans {}",
                    listed_in_french(&names)
                ))
            };
            sheet.push(Row::line(vec![
                Cell::text(product.name.clone()),
                cents(&product.price).typed(),
                cents(&cost.material),
                cents(&cost.energy),
                cents(&cost.packaging),
                cents(&cost.flat_amount),
                Cell::formula(
                    sum(2, row, row).replace(
                        &format!(":{}", cell_name(2, row)),
                        &format!(":{}", cell_name(5, row)),
                    ),
                    value_of(&whole),
                    Figure::Cents,
                ),
                note,
            ]));
        }
    }
    sheet
}

// ---------- the summary ----------

/// Where the summary finds the figures of the other sheets, those written.
struct Places {
    income: Option<IncomePlaces>,
    cash: Vec<CashPlaces>,
    investments: Option<u32>,
    break_even: Option<BreakEvenPlaces>,
}

/// The title of the workbook: `Prévisionnel 2027 à 2029, Pâtisserie exemple`.
fn title_of(read: &WorkbookRead) -> String {
    let base = &read.base;
    let years = match (
        calendar_year_of(&base.forecast, 0),
        calendar_year_of(&base.forecast, 2),
    ) {
        (Some(first), Some(last)) => format!("Pr\u{E9}visionnel {first} \u{E0} {last}"),
        _ => format!(
            "Pr\u{E9}visionnel sur 3 ans d\u{E8}s {}",
            month_said(base.forecast.first_month())
        ),
    };
    match &read.venue {
        Some(venue) => format!("{years}, {venue}"),
        None => years,
    }
}

fn summary(read: &WorkbookRead, places: &Places) -> Result<Sheet, ErrorDto> {
    let base = &read.base;
    let vat = if base.subject_to_vat {
        "Avec TVA (assujetti)."
    } else {
        "Sans TVA (franchise en base)."
    };
    let mut sheet = Sheet::new(SUMMARY, title_of(read)).with_subtitle(format!(
        "\u{C9}tabli le {}, sc\u{E9}nario de base. {vat}",
        shown_day(&read.today)
    ));
    sheet.push(Row::gap());
    let mut head = vec![Cell::text("En bref")];
    head.extend((0..YEARS).map(|year| Cell::text(year_heading(base, year))));
    head.push(Cell::text("Lecture"));
    sheet.push(Row::head(head));

    let figures: Vec<_> = (0..YEARS)
        .map(|year| {
            base.year_figures(year)
                .map(|figures| figures.income_statement())
        })
        .collect::<Result<_, _>>()?;
    let in_the_income = |row: fn(&IncomePlaces) -> u32, year: usize| {
        (places.income.as_ref()).map(|income| {
            (
                INCOME_STATEMENT,
                cell_name(column_with_its_share(year), row(income)),
            )
        })
    };
    let mut cells = vec![Cell::text("Chiffre d'affaires")];
    for (year, statement) in figures.iter().enumerate() {
        cells.push(from_the_sheet(
            in_the_income(|income| income.turnover, year),
            &statement.turnover.amount,
        ));
    }
    cells.push(Cell::text(format!(
        "{}, {} la premi\u{E8}re ann\u{E9}e",
        counted(base.sales.len(), "vente", "ventes"),
        counted(base.forecast.months_open(), "mois ouvert", "mois ouverts")
    )));
    sheet.push(Row::line(cells));
    let mut cells = vec![Cell::text("R\u{E9}sultat apr\u{E8}s cotisations")];
    for (year, statement) in figures.iter().enumerate() {
        cells.push(
            from_the_sheet(
                in_the_income(|income| income.result, year),
                &statement.result_of_the_year.amount,
            )
            .trouble(),
        );
    }
    cells.push(Cell::text("la r\u{E9}mun\u{E9}ration de l'exploitant"));
    sheet.push(Row::line(cells));
    let mut cells = vec![Cell::text("Par mois")];
    for year in 0..YEARS {
        let a_month = base.result.left_a_month(year).unwrap_or_else(Amount::zero);
        cells.push(amount(&a_month).trouble());
    }
    cells.push(
        base.pay_said()
            .map_or_else(Cell::empty, |pay| Cell::text(format!("objectif {pay} net"))),
    );
    sheet.push(Row::line(cells));
    let mut cells = vec![Cell::text("Capacit\u{E9} d'autofinancement")];
    for (year, statement) in figures.iter().enumerate() {
        cells.push(from_the_sheet(
            in_the_income(|income| income.self_financing, year),
            &statement.self_financing_capacity.amount,
        ));
    }
    cells.push(Cell::text("r\u{E9}sultat et amortissements"));
    sheet.push(Row::line(cells));
    let mut cells = vec![Cell::text("Tr\u{E9}sorerie en fin d'ann\u{E9}e")];
    for year in 0..YEARS {
        let account = (base.cash.end_of_the_year(year).cloned()).unwrap_or_else(Amount::zero);
        let place = (places.cash.get(year))
            .map(|cash| (cash.sheet.as_str(), cell_name(LAST_MONTH, cash.end)));
        cells.push(from_the_sheet(place, &account).trouble());
    }
    sheet.push(Row::line(cells));

    sheet.push(Row::gap());
    sheet.push(Row::head(vec![
        Cell::text("Le d\u{E9}marrage"),
        Cell::text("Montant"),
        Cell::empty(),
        Cell::empty(),
        Cell::empty(),
    ]));
    let start = TheStart::of(
        &base.forecast,
        &base.investments,
        &base.charges,
        &base.financing,
    );
    let place = places
        .investments
        .map(|total| (INVESTMENTS, cell_name(2, total)));
    sheet.push(Row::line(vec![
        Cell::text(INVESTMENTS),
        from_the_sheet(place, &start.investments),
    ]));
    sheet.push(Row::line(vec![
        Cell::text("D\u{E9}p\u{F4}t, stock, frais de cr\u{E9}ation"),
        amount(&start.start),
    ]));
    sheet.push(Row::line(vec![
        Cell::text("Apport"),
        amount(&start.own_contribution).typed(),
    ]));
    for financing in &base.financing {
        let detail = match financing.kind() {
            FinancingKind::Loan { .. } => loan_said(&base.forecast, financing),
            FinancingKind::Aid { month, .. } => {
                format!("vers\u{E9}e en {}", month_said(*month))
            }
        };
        sheet.push(Row::line(vec![
            Cell::text(financing.name().value()),
            amount(financing.amount()).typed(),
            Cell::empty(),
            Cell::empty(),
            Cell::text(detail),
        ]));
    }

    let without = base.result.break_even_without_pay();
    let with = base.result.break_even_with_pay();
    if without.is_some() || with.is_some() {
        sheet.push(Row::gap());
        sheet.push(Row::head(vec![
            Cell::text("Seuil de rentabilit\u{E9}"),
            Cell::text(year_heading(base, 0)),
            Cell::empty(),
            Cell::empty(),
            Cell::empty(),
        ]));
        let in_the_break_even = |row: Option<u32>| row.map(|row| (BREAK_EVEN, cell_name(1, row)));
        let break_even_places = places.break_even.as_ref();
        if let Some(without) = without {
            let place = in_the_break_even(break_even_places.and_then(|places| places.without_pay));
            sheet.push(Row::line(vec![
                Cell::text("Sans r\u{E9}mun\u{E9}ration"),
                from_the_sheet(place, &without.turnover),
                Cell::empty(),
                Cell::empty(),
                Cell::text("chiffre d'affaires sur l'ann\u{E9}e"),
            ]));
        }
        if let (Some(with), Some(pay)) = (with, base.pay_said()) {
            let place = in_the_break_even(break_even_places.and_then(|places| places.with_pay));
            sheet.push(Row::line(vec![
                Cell::text(format!("Avec {pay} de r\u{E9}mun\u{E9}ration par mois")),
                from_the_sheet(place, &with.turnover),
            ]));
        }
    }

    if !read.scenarios.is_empty() {
        sheet.push(Row::gap());
        let mut head = vec![Cell::text("Les sc\u{E9}narios")];
        head.extend((read.scenarios.iter()).map(|scenario| {
            Cell::text(
                scenario
                    .scenario
                    .clone()
                    .unwrap_or_else(|| "Base".to_string()),
            )
        }));
        sheet.push(Row::head(head));
        let mut turnover = vec![Cell::text("Chiffre d'affaires")];
        let mut left = vec![Cell::text("R\u{E9}sultat apr\u{E8}s cotisations")];
        let mut lowest = vec![Cell::text("Tr\u{E9}sorerie au plus bas")];
        for scenario in &read.scenarios {
            let first = scenario.year_figures(0)?;
            turnover.push(amount(&first.turnover));
            left.push(amount(&first.left()).trouble());
            let low =
                (scenario.cash.lowest(0)).map_or_else(Amount::zero, |month| month.end.clone());
            lowest.push(amount(&low).trouble());
        }
        sheet.push(Row::line(turnover));
        sheet.push(Row::line(left));
        sheet.push(Row::line(lowest));
    }

    if let Some(said) = missing_said(base) {
        let bounds = base.result.bounds;
        sheet.push(Row::gap());
        sheet.push(Row::note(said));
        sheet.push(Row::note(format!(
            "Les co\u{FB}ts sont {} ce qui est \u{E9}crit ; le r\u{E9}sultat, la capacit\u{E9} d'autofinancement et la tr\u{E9}sorerie {} ; le seuil {}.",
            word(bounds.of_the_costs()),
            word(bounds.of_what_is_left()),
            word(bounds.of_the_break_even())
        )));
    }
    Ok(sheet)
}

// ---------- the workbook ----------

/// The workbook of the parts checked, in the order of the mockups; the summary takes the figures
/// of the sheets written as formulas, the others as values.
fn workbook_of(read: &WorkbookRead, parts: &[ForecastPartKey]) -> Result<Workbook, ErrorDto> {
    let has = |part: ForecastPartKey| parts.contains(&part);
    let base = &read.base;
    let (income, income_places) = match has(ForecastPartKey::IncomeStatement) {
        true => {
            let (sheet, places) = income_statement(base)?;
            (Some(sheet), Some(places))
        }
        false => (None, None),
    };
    let mut cash = Vec::new();
    let mut cash_places: Vec<CashPlaces> = Vec::new();
    if has(ForecastPartKey::CashPlan) {
        for year in 0..YEARS {
            let (sheet, places) = cash_plan(base, year, cash_places.last());
            cash.push(sheet);
            cash_places.push(places);
        }
    }
    let (investments_sheet, investments_total) = match has(ForecastPartKey::Investments) {
        true => {
            let (sheet, total) = investments(base);
            (Some(sheet), Some(total))
        }
        false => (None, None),
    };
    let financing = has(ForecastPartKey::FinancingPlan)
        .then(|| financing_plan(base, income_places.as_ref(), investments_total));
    let (break_even_sheet, break_even_places) = match has(ForecastPartKey::BreakEven) {
        true => {
            let (sheet, places) = break_even(base, income_places.as_ref())?;
            (Some(sheet), Some(places))
        }
        false => (None, None),
    };
    let places = Places {
        income: income_places,
        cash: cash_places,
        investments: investments_total,
        break_even: break_even_places,
    };
    let summary_sheet = match has(ForecastPartKey::Summary) {
        true => Some(summary(read, &places)?),
        false => None,
    };
    let assumptions_sheet = has(ForecastPartKey::Assumptions).then(|| assumptions(read));
    let loans_sheet = has(ForecastPartKey::Loans).then(|| loans(base));
    let full_costs_sheet = has(ForecastPartKey::FullCosts).then(|| full_costs(read));

    let mut sheets: Vec<Sheet> = Vec::new();
    sheets.extend(summary_sheet);
    sheets.extend(assumptions_sheet);
    sheets.extend(income);
    sheets.extend(cash);
    sheets.extend(financing);
    sheets.extend(break_even_sheet);
    sheets.extend(investments_sheet);
    sheets.extend(loans_sheet);
    sheets.extend(full_costs_sheet);
    let created = Day {
        year: u16::try_from(read.today.year()).unwrap_or(1970),
        month: u8::try_from(read.today.month()).unwrap_or(1),
        day: u8::try_from(read.today.day()).unwrap_or(1),
    };
    Ok(Workbook { sheets, created })
}

/// The name the save dialog offers: `Prévisionnel 2027, Pâtisserie exemple.xlsx`, the year of the
/// first month; a character a file name cannot hold is replaced by a hyphen.
fn file_name_of(read: &FiguresRead, venue: Option<&str>) -> String {
    let year = read.forecast.first_month().year();
    let name = match venue {
        Some(venue) => format!("Pr\u{E9}visionnel {year}, {venue}"),
        None => format!("Pr\u{E9}visionnel {year}"),
    };
    let name: String = name
        .chars()
        .map(|c| {
            if matches!(c, '/' | ':' | '\\') {
                '-'
            } else {
                c
            }
        })
        .collect();
    format!("{name}.{}", THE_FORECAST_WORKBOOK.extension)
}

/// The scenarios a choice names, each by its identifier, none for the base; refused
/// `invalid_input` for an identifier that is not one.
pub(super) fn scenarios_of(scenarios: &[Option<String>]) -> Result<Vec<Option<Uuid>>, ErrorDto> {
    (scenarios.iter())
        .map(|scenario| match scenario {
            None => Ok(None),
            Some(id) => Uuid::parse_str(id)
                .map(Some)
                .map_err(|_| ErrorDto::invalid_input("scenarios", "the scenario is not one")),
        })
        .collect()
}

/// The workbook of the forecast as the choice asks for it, as the bytes of its file and the name
/// the save dialog offers; refused `invalid_input` when no part is checked.
pub async fn forecast_workbook_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    choice: &ForecastExportChoice,
) -> Result<(Vec<u8>, String), ErrorDto>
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
    if choice.parts.is_empty() {
        return Err(ErrorDto::invalid_input("parts", "no part is checked"));
    }
    let scenarios = scenarios_of(&choice.scenarios)?;
    let read = workbook_read(
        ports,
        &scenarios,
        choice.parts.contains(&ForecastPartKey::FullCosts),
    )
    .await?;
    let workbook = workbook_of(&read, &choice.parts)?;
    let bytes = comptoir_workbook::write(&workbook).map_err(|e| ErrorDto::database(e.0))?;
    Ok((bytes, file_name_of(&read.base, read.venue.as_deref())))
}

/// What the dossier says of the project, as kept, and what it writes of the activity and the
/// opening without them: the sales of the forecast in their order, each name with its first letter
/// in lower case, and its first month open.
pub(super) fn project_shown(read: &FiguresRead) -> ForecastProjectShown {
    let project = read.forecast.project();
    let sales: Vec<String> = (read.sales.iter())
        .map(|sale| lower_first(sale.name().value()))
        .collect();
    ForecastProjectShown {
        presentation: project.presentation.clone(),
        activity: project.activity.clone(),
        activity_by_default: sales.join(", "),
        place: project.place.clone(),
        opening: project.opening.clone(),
        opening_by_default: read.forecast.first_month_open().map(month_said),
        status: project.status.clone(),
    }
}

/// The pages of the dossier offered on the tab "Dossier PDF", in its order, each checked; the cash
/// plan says the months of the first year, the scenarios the base and each scenario of the forecast.
fn pages_offered(cash_detail: &str, scenarios: &[ForecastScenarioShown]) -> Vec<ForecastPageShown> {
    let mut named = vec!["base".to_string()];
    named.extend(
        (scenarios.iter())
            .filter(|scenario| scenario.id.is_some())
            .map(|scenario| lower_first(&scenario.name)),
    );
    let scenarios_detail = format!("{}, ventes \u{B1} 10 et 20\u{A0}%", named.join(", "));
    [
        (
            ForecastPageKey::Cover,
            "Couverture",
            "les chiffres cl\u{E9}s",
        ),
        (
            ForecastPageKey::Project,
            "Le projet",
            "ta pr\u{E9}sentation",
        ),
        (
            ForecastPageKey::Sales,
            "Les ventes",
            "une par une, puis mois par mois",
        ),
        (
            ForecastPageKey::Assumptions,
            "Hypoth\u{E8}ses",
            "\u{E9}crites, avec leurs sources",
        ),
        (
            ForecastPageKey::Charges,
            "Les charges",
            "fourchettes et sources",
        ),
        (
            ForecastPageKey::IncomeStatement,
            "Compte de r\u{E9}sultat et seuil",
            "3 ans",
        ),
        (
            ForecastPageKey::CashPlan,
            "Plan de tr\u{E9}sorerie",
            cash_detail,
        ),
        (
            ForecastPageKey::Financing,
            "Financement",
            "plan, investissements, pr\u{EA}ts",
        ),
        (
            ForecastPageKey::Scenarios,
            "Sc\u{E9}narios et sensibilit\u{E9}",
            &scenarios_detail,
        ),
    ]
    .into_iter()
    .map(|(key, label, detail)| ForecastPageShown {
        key,
        label: label.to_string(),
        detail: Some(detail.to_string()),
        checked: true,
    })
    .collect()
}

/// The sheet "Exporter le prévisionnel": the parts checked but the full costs, the base and every
/// scenario checked, and with a cost missing what it leaves out, with "Donner un prix".
pub async fn read_forecast_export_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
) -> Result<ShownForecastExport, ErrorDto>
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
    let read = figures_read(ports, None).await?;
    let cash_detail = format!("les 12 mois de {}", year_heading(&read, 0));
    let parts = (PARTS.iter())
        .map(|(key, label, detail)| ForecastPartShown {
            key: *key,
            label: (*label).to_string(),
            detail: match key {
                ForecastPartKey::CashPlan => Some(cash_detail.clone()),
                _ => detail.map(str::to_string),
            },
            checked: *key != ForecastPartKey::FullCosts,
        })
        .collect();
    let mut scenarios = vec![ForecastScenarioShown {
        id: None,
        name: "Base".to_string(),
        checked: true,
    }];
    scenarios.extend(
        (database(list_scenarios(ports.unit).await)?.into_iter()).map(|scenario| {
            ForecastScenarioShown {
                id: Some(Uuid::from(scenario.id()).to_string()),
                name: scenario.name().value().to_string(),
                checked: true,
            }
        }),
    );
    // What a cost missing leaves out, then where the file says it.
    let incomplete = |where_it_is_said: &str| {
        (!read.cost_is_complete()).then(|| {
            let names: Vec<&str> = (read.incomplete_sales().into_iter())
                .map(|sale| sale.name().value())
                .collect();
            IncompleteCallout {
                title: "Un co\u{FB}t manque".to_string(),
                text: format!(
                    "Le co\u{FB}t de {} est compt\u{E9} sans ce qui manque. {where_it_is_said}",
                    listed_in_french(&names)
                ),
                missing: every_missing(&read),
            }
        })
    };
    Ok(ShownForecastExport {
        incomplete: incomplete(
            "Le classeur le dit en note de la synth\u{E8}se et de chaque chiffre qu'il touche.",
        ),
        incomplete_in_the_dossier: incomplete(
            "Le dossier le dit en note de la couverture et de chaque chiffre qu'il touche.",
        ),
        project: project_shown(&read),
        parts,
        pages: pages_offered(&cash_detail, &scenarios),
        scenarios,
    })
}

/// Writes the workbook where the save dialog says, as "Exporter les données" does: the dialog of
/// the system offers its name, then the file is written and a dialog says it is done, or why it
/// failed. Cancelled, nothing is written nor said.
pub async fn export_forecast_workbook_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    dialogs: &impl ExportDialogs,
    choice: &ForecastExportChoice,
) -> Result<ForecastExported, ErrorDto>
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
    let (bytes, suggested) = forecast_workbook_inner(ports, choice).await?;
    let Some(destination) = dialogs
        .ask_destination(&THE_FORECAST_WORKBOOK, &suggested)
        .await
    else {
        return Ok(ForecastExported::Cancelled);
    };
    let (said, exported) = match written(&destination, &bytes, "Le classeur") {
        Ok(()) => (
            ExportSaid::Done {
                destination: destination.clone(),
            },
            ForecastExported::Written {
                file: destination.to_string_lossy().into_owned(),
            },
        ),
        Err(reason) => (
            ExportSaid::Failed {
                reason: reason.clone(),
            },
            ForecastExported::Failed { reason },
        ),
    };
    dialogs.say(&THE_FORECAST_WORKBOOK, &said);
    Ok(exported)
}

/// Writes the file whole, through a file beside it renamed once written, so that a file already
/// there is replaced only by a whole file; `what` names it when it could not be: `Le classeur`.
pub(super) fn written(destination: &Path, bytes: &[u8], what: &str) -> Result<(), String> {
    let folder = match destination.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => folder,
        _ => Path::new("."),
    };
    let nothing = "Aucun fichier n'a \u{E9}t\u{E9} \u{E9}crit.";
    let Some(name) = destination.file_name() else {
        return Err(format!(
            "L'emplacement choisi ne nomme aucun fichier : {}.\n\n{nothing}",
            destination.display()
        ));
    };
    let beside = folder.join(format!(".{}.part", name.to_string_lossy()));
    let failed = |e: std::io::Error| {
        eprintln!(
            "the export could not be written to {}: {e}",
            destination.display()
        );
        let _ = std::fs::remove_file(&beside);
        format!(
            "{what} n'a pas pu \u{EA}tre \u{E9}crit dans {}.\n\n{nothing}",
            folder.display()
        )
    };
    std::fs::write(&beside, bytes).map_err(failed)?;
    std::fs::rename(&beside, destination).map_err(failed)
}

#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::{AppHandle, State};

    use crate::contract::{ErrorDto, ForecastExportChoice, ForecastExported, ShownForecastExport};
    use crate::desktop::NativeExportDialogs;
    use crate::forecast::ForecastOfTheStation;
    use crate::purchasing::Purchasing;
    use crate::recipes::Recipes;
    use crate::venue::VenueSettings;

    /// The sheet "Exporter le prévisionnel".
    #[tauri::command]
    #[specta::specta]
    pub async fn read_forecast_export(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
    ) -> Result<ShownForecastExport, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::read_forecast_export_inner(&ports).await
        })
    }

    /// The workbook of the forecast written where the save dialog says; answers once the dialog
    /// that says it is done is shown, or the save dialog cancelled.
    #[tauri::command]
    #[specta::specta]
    pub async fn export_forecast_workbook(
        app: AppHandle,
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        choice: ForecastExportChoice,
    ) -> Result<ForecastExported, ErrorDto> {
        let dialogs = NativeExportDialogs(app);
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::export_forecast_workbook_inner(&ports, &dialogs, &choice).await
        })
    }
}
