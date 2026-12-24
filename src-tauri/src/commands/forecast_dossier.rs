//! The export of the forecast as a PDF dossier for the bank (CPT-27.16): the tab "Dossier PDF" of
//! the sheet "Exporter le prévisionnel" (`Previsionnel-export-pdf`), then the dossier the core
//! writes, in A4 landscape, its pages in the order of the mockups (`Previsionnel-pdf-*`): the cover,
//! the project, the sales one by one and month by month, the assumptions of the sales and those of
//! the calendar and the charges, and the charges; the pages from the income statement on come with
//! CPT-27.33. Each page but the cover has the head (the venue's logo, its name, "Dossier
//! prévisionnel 2027 à 2029"), its sentence to retain and the footer ("Établi le <jour>, scénario
//! de base, sans TVA", "n sur N"); the pages left out are not written and the others renumbered.
//! Every figure is the core's as the screens write it, the person written of in the third person,
//! never "you". A cost missing is said in a note of the cover and of each page its sale reaches.
//! Typst lays the pages out (`dossier.typ`, `comptoir-typeset`), in the venue's colour, its logo
//! drawn from the catalogue of the icons; the file is written where the save dialog of the system
//! says, as the workbook is (`ExportDialogs`).

use std::fmt::Display;

use comptoir_forecast::{
    AssumptionSource, CashFlows, CashMonth, ChargeKind, ChargeReading, ContributionBase,
    FiguresOfTheFirstYear, Financing, FinancingKind, FinancingPlanYear, FinancingReading,
    FixedChargesOfTheVenue, ForecastReading, InvestmentReading, ProductsForTheForecast,
    ResultPorts, SaleReading, SaleWay, SalesAt, ScenarioReading, Season, Sensitivity, SharedSales,
    StaffReading, TargetHourlyRateOfTheVenue, TheStart, VenueVat, read_sensitivity,
};
use comptoir_journal::WriteUnit;
use comptoir_kernel::{
    Amount, Ratio, Sign, shown_amount, shown_amount_in_a_sentence, shown_amount_to_the_euro,
    shown_day, shown_month, shown_number_to_the_unit, shown_percentage, shown_share,
};
use comptoir_typeset::{Date, Image, typeset};
use serde_json::{Map, Value, json};
use uuid::Uuid;

use super::forecast::{
    ForecastOperationPorts, ForecastStores, closed_said, database, list_forecast_sales_inner,
    month_name, month_said, no_forecast, number, percent, source_said, way_said,
};
use super::forecast_charges::{change_said, lower_first, range_of};
use super::forecast_figures::{
    FiguresRead, bound_word, bounded, calendar_year_of, euros, figures_read,
    read_forecast_summary_inner, read_forecast_three_years_inner, read_forecast_year_inner,
    sales_of_the_first_year, with_its_minus, year_heading,
};
use super::forecast_investments::{depreciation_said, loan_said};
use super::forecast_scenarios::{SENSITIVITY_SAID, read_scenario_inner, varied_said};
use super::forecast_workbook::{missing_said, project_shown, scenarios_of, written};
use crate::contract::{
    ErrorDto, FigureRow, FigureTone, ForecastDossierChoice, ForecastExported, ForecastPageKey,
    ScenarioChangeOf, ShownScenario,
};
use crate::export::{ExportDialogs, ExportSaid, THE_FORECAST_DOSSIER};
use crate::forecast::ForecastNeedsReading;

/// The source of the dossier, which reads its data as `sys.inputs`.
const SOURCE: &str = include_str!("dossier.typ");

/// The pages in their order, the cover first: a check of the sheet may stand for two.
const ORDER: [ForecastPageKey; 9] = [
    ForecastPageKey::Cover,
    ForecastPageKey::Project,
    ForecastPageKey::Sales,
    ForecastPageKey::Assumptions,
    ForecastPageKey::Charges,
    ForecastPageKey::IncomeStatement,
    ForecastPageKey::CashPlan,
    ForecastPageKey::Financing,
    ForecastPageKey::Scenarios,
];

/// What a cell of a table of the dossier writes for nothing.
const NOTHING: &str = "\u{2013}";

/// The years of the forecast.
const YEARS: usize = 3;

/// The name of the image of the logo in the venue's colour, and of the one in white.
const LOGO: &str = "logo.svg";
const LOGO_IN_WHITE: &str = "logo-white.svg";

// ---------- the figures as the dossier writes them ----------

/// An amount in a table, rounded to the euro without its sign, the table saying "en euros":
/// `29 908`, `− 1 598`.
fn in_euros(amount: &Amount) -> String {
    with_its_minus(shown_number_to_the_unit(amount.euros()))
}

/// A figure the screens write with its euro, as a table of the dossier writes it, without it:
/// `54 614 €` is `54 614`, `au plus 1 517 €` is `au plus 1 517`.
fn without_the_euro(text: &str) -> String {
    let text = text.trim_end();
    text.strip_suffix('\u{20AC}')
        .map_or(text, |rest| {
            rest.trim_end_matches(['\u{A0}', '\u{202F}', ' '])
        })
        .to_string()
}

/// The value of an exact figure, for the length of a bar.
fn value_of(ratio: &Ratio) -> f64 {
    let numerator: f64 = ratio.numerator().to_string().parse().unwrap_or(0.0);
    let denominator: f64 = ratio.denominator().to_string().parse().unwrap_or(1.0);
    numerator / denominator
}

/// A cell of a table: its text, red when it is a figure of trouble below zero.
fn cell(text: impl Into<String>, is_trouble: bool) -> Value {
    json!({ "text": text.into(), "bad": is_trouble })
}

/// A figure of a table to the euro without its sign, a dash for nothing, red when it is a figure of
/// trouble below zero once written: `− 1 080`, `–`.
fn figure(amount: &Amount, trouble: bool) -> Value {
    let shown = shown_number_to_the_unit(amount.euros());
    if shown == "0" {
        return cell(NOTHING, false);
    }
    cell(
        with_its_minus(shown.clone()),
        trouble && shown.starts_with('-'),
    )
}

/// An amount taken, below zero: a charge, black whatever its sign.
fn out(amount: &Amount) -> Amount {
    Amount::zero().minus(amount)
}

/// Whether an amount is below zero once rounded to the euro: a figure of trouble.
fn below_zero(amount: &Amount) -> bool {
    shown_amount_to_the_euro(amount).starts_with('-')
}

/// A row of a table of the dossier: a line, a total or a line under a total, in the soft ink.
fn line_of(kind: &str, label: &str, figures: Vec<Value>) -> Value {
    let mut cells = vec![json!(label)];
    cells.extend(figures);
    json!({ "kind": kind, "cells": cells })
}

/// A figure in a box, as the mockups draw the break-even and the account: its label, its value,
/// what it says.
fn boxed(label: impl Into<String>, value: String, detail: impl Into<String>) -> Value {
    let bad = value.contains('\u{2212}');
    json!({ "label": label.into(), "value": value, "detail": detail.into(), "bad": bad })
}

/// A row of a screen's table as the dossier writes its cells, without their euro.
fn cells_of(row: &FigureRow) -> Vec<Value> {
    (row.cells.iter())
        .map(|figure| {
            cell(
                without_the_euro(&figure.text),
                figure.tone == FigureTone::Bad,
            )
        })
        .collect()
}

/// A text with its first letter as a capital: a fact at the head of a line.
fn upper_first(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

/// Whether a source is firm: a contract, a quote or measured, its chip then filled.
fn is_firm(source: AssumptionSource) -> bool {
    matches!(
        source,
        AssumptionSource::Contract | AssumptionSource::Quote | AssumptionSource::Measured
    )
}

/// The chip of a source: its word, filled when it is firm.
fn chip(source: AssumptionSource) -> Value {
    json!({ "text": source_said(source), "firm": is_firm(source) })
}

/// A count of things with its word: `1 vente`, `3 ventes`.
fn many(count: usize, singular: &str, plural: &str) -> String {
    if count == 1 {
        format!("1 {singular}")
    } else {
        format!("{count} {plural}")
    }
}

/// "de" before a month, elided before a vowel: `de mai`, `d'avril`.
fn of_month(name: &str) -> String {
    if name.starts_with(['a', 'e', 'i', 'o', 'u', '\u{E9}']) {
        format!("d'{name}")
    } else {
        format!("de {name}")
    }
}

/// The runs of months of a season, each from its first month to its last: `de février à avril et
/// d'octobre à décembre`, `en juillet` for one month.
fn runs_said(runs: &[(String, String)]) -> String {
    let said: Vec<String> = (runs.iter())
        .map(|(first, last)| {
            if first == last {
                format!("en {first}")
            } else {
                format!("{} \u{E0} {last}", of_month(first))
            }
        })
        .collect();
    match said.split_last() {
        Some((last, [])) => last.clone(),
        Some((last, before)) => format!("{} et {last}", before.join(", ")),
        None => String::new(),
    }
}

// ---------- the dossier read ----------

/// The forecast read for the dossier: its base scenario computed, and the screens that write what
/// it says.
struct DossierRead {
    base: FiguresRead,
    summary: crate::contract::ShownForecastSummary,
    year: crate::contract::ShownForecastYear,
    three: crate::contract::ShownForecastThreeYears,
    sales: crate::contract::ShownForecastSales,
    venue: Option<String>,
    mark: comptoir_profitability::VenueMark,
    today: comptoir_kernel::CalendarDay,
    /// The scenarios chosen, each computed and as its screen shows it, in the order of the choice.
    scenarios: Vec<(FiguresRead, ShownScenario)>,
    /// The sensitivity of the base, read only for the page of the scenarios.
    sensitivity: Option<Sensitivity>,
}

impl DossierRead {
    /// The runs of the months of a season in the first year, each its first and its last month.
    fn runs_of(&self, season: Season) -> Vec<(String, String)> {
        let mut runs: Vec<(String, String)> = Vec::new();
        let mut in_a_run = false;
        for month in &self.base.year.months {
            let name = month_name(month.month).to_string();
            if month.season == Some(season) {
                match (in_a_run, runs.last_mut()) {
                    (true, Some(run)) => run.1 = name,
                    _ => runs.push((name.clone(), name)),
                }
                in_a_run = true;
            } else {
                in_a_run = false;
            }
        }
        runs
    }

    /// A line of the summary's "Sur quoi il repose" by its label.
    fn rests_on(&self, label: &str) -> Option<String> {
        (self.summary.rests_on.lines.iter())
            .find(|line| line.label == label)
            .map(|line| line.value.clone())
    }

    /// A row of the table of Sur 3 ans: by its label, or the figure of the month.
    fn three_row(&self, wanted: impl Fn(&FigureRow) -> bool) -> Option<&FigureRow> {
        self.three.table.rows.iter().find(|row| wanted(row))
    }

    /// The VAT as the footer says it.
    fn vat_said(&self) -> &'static str {
        if self.base.subject_to_vat {
            "hors TVA"
        } else {
            "sans TVA"
        }
    }

    /// The three years: `2027 à 2029`.
    fn years(&self) -> String {
        format!(
            "{} \u{E0} {}",
            year_heading(&self.base, 0),
            year_heading(&self.base, 2)
        )
    }

    /// What a cost missing leaves out and how the figures it reaches are written, none when the
    /// cost is complete.
    fn missing_note(&self) -> Option<String> {
        let said = missing_said(&self.base)?;
        let costs = bound_word(self.base.result.bounds.of_the_costs()).unwrap_or_default();
        let left = bound_word(self.base.result.bounds.of_what_is_left()).unwrap_or_default();
        Some(format!(
            "{said} Les chiffres qu'il touche sont \u{E9}crits \u{AB}\u{A0}{costs}\u{A0}\u{BB} ou \u{AB}\u{A0}{left}\u{A0}\u{BB}."
        ))
    }
}

async fn dossier_read<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    scenarios: Option<&[Uuid]>,
) -> Result<DossierRead, ErrorDto>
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
    V: VenueVat<Error = E>
        + TargetHourlyRateOfTheVenue<Error = E>
        + FixedChargesOfTheVenue<Error = E>,
    N: ForecastNeedsReading<Error = E>,
    E: Display,
{
    // Each read is boxed: unboxed, a debug build keeps every one of them in the frame that polls
    // this read, which the journeys' shell polls on the stack of its thread.
    let mut chosen = Vec::new();
    let mut sensitivity = None;
    if let Some(scenarios) = scenarios {
        for id in scenarios {
            chosen.push((
                Box::pin(figures_read(ports, Some(*id))).await?,
                Box::pin(read_scenario_inner(ports, *id)).await?,
            ));
        }
        let result_ports = ResultPorts {
            forecast: ports.unit,
            products: ports.products,
            venue: ports.venue,
        };
        sensitivity = Some(
            database(Box::pin(read_sensitivity(result_ports)).await)?.ok_or_else(no_forecast)?,
        );
    }
    Ok(DossierRead {
        base: Box::pin(figures_read(ports, None)).await?,
        summary: Box::pin(read_forecast_summary_inner(ports, None)).await?,
        year: Box::pin(read_forecast_year_inner(ports, None)).await?,
        three: Box::pin(read_forecast_three_years_inner(ports, None)).await?,
        sales: Box::pin(list_forecast_sales_inner(ports, None)).await?,
        venue: database(ports.around.venue_name().await)?,
        mark: database(ports.around.venue_mark().await)?,
        today: ports.station_time.today(),
        scenarios: chosen,
        sensitivity,
    })
}

// ---------- the pages ----------

/// The cover (`Previsionnel-pdf-couverture`): the venue, the years and the activity on its colour,
/// what is essential in four figures, what the forecast rests on, the three years and what the
/// dossier holds.
fn cover(read: &DossierRead, chosen: &[ForecastPageKey]) -> Result<Value, ErrorDto> {
    let base = &read.base;
    let first = base.year_figures(0)?;
    let project = project_shown(base);
    let activity = project
        .activity
        .clone()
        .unwrap_or(project.activity_by_default.clone());
    let days = number(&base.forecast.days_open_in_the_year());
    let pay = base.pay_said();
    let start = TheStart::of(
        &base.forecast,
        &base.investments,
        &base.charges,
        &base.financing,
    );
    let lowest = base.cash.lowest(0).ok_or_else(no_forecast)?;
    let lowest_said = bounded(euros(&lowest.end), base.cash.bounds.of_the_cash());
    let essential = vec![
        json!({
            "label": format!("Chiffre d'affaires {}", year_heading(base, 0)),
            "value": euros(&first.turnover),
            "detail": format!("{}, {days} jours ouverts", many(base.sales.len(), "vente", "ventes")),
            "bad": false,
        }),
        json!({
            "label": "R\u{E9}mun\u{E9}ration, par mois",
            "value": read.summary.what_is_left.value,
            "detail": match &pay {
                Some(pay) => format!("apr\u{E8}s cotisations, {pay} vis\u{E9}s"),
                None => "apr\u{E8}s cotisations".to_string(),
            },
            "bad": read.summary.what_is_left.value.starts_with('\u{2212}'),
        }),
        json!({
            "label": "Besoins au d\u{E9}part",
            "value": euros(&start.needs()),
            "detail": format!(
                "apport {}, pr\u{EA}ts {}",
                shown_amount_in_a_sentence(&start.own_contribution),
                shown_amount_in_a_sentence(&start.loans)
            ),
            "bad": false,
        }),
        json!({
            "label": "Tr\u{E9}sorerie au plus bas",
            "value": lowest_said,
            "detail": format!("fin {}", month_said(lowest.month)),
            "bad": lowest_said.contains('\u{2212}'),
        }),
    ];
    let mut rests = Vec::new();
    if let Some(measured) = read.rests_on("Ventes mesur\u{E9}es") {
        rests.push(json!([
            measured,
            "des ventes mesur\u{E9}es sur l'an pass\u{E9}"
        ]));
    }
    if let Some(firm) = read.rests_on("D\u{E9}penses sur devis ou contrat") {
        rests.push(json!([firm, "des d\u{E9}penses sur devis ou contrat"]));
    }
    if let Some(without) = base.result.break_even_without_pay() {
        let mut said = "de seuil de rentabilit\u{E9}".to_string();
        if let (Some(with), Some(_)) = (base.result.break_even_with_pay(), &pay) {
            said.push_str(&format!(
                ", {} avec la r\u{E9}mun\u{E9}ration vis\u{E9}e",
                bounded(euros(&with.turnover), with.bound)
            ));
        }
        rests.push(json!([
            bounded(euros(&without.turnover), without.bound),
            said
        ]));
    }
    let three_rows = [
        (
            "Chiffre d'affaires",
            read.three_row(|row| row.label == "Chiffre d'affaires"),
        ),
        (
            "R\u{E9}mun\u{E9}ration, par mois",
            read.three_row(|row| row.figure),
        ),
        (
            "Tr\u{E9}sorerie en fin d'ann\u{E9}e",
            read.three_row(|row| row.label == "Tr\u{E9}sorerie en fin d'ann\u{E9}e"),
        ),
    ];
    let three: Vec<Value> = (three_rows.iter())
        .filter_map(|(label, row)| row.map(|row| json!({ "label": label, "cells": cells_of(row) })))
        .collect();
    let contents: Vec<&str> = (chosen.iter())
        .filter_map(|key| match key {
            ForecastPageKey::Cover => None,
            ForecastPageKey::Project => Some("le projet"),
            ForecastPageKey::Sales => Some("les ventes"),
            ForecastPageKey::Assumptions => Some("les hypoth\u{E8}ses"),
            ForecastPageKey::Charges => Some("les charges"),
            ForecastPageKey::IncomeStatement => Some("le compte de r\u{E9}sultat"),
            ForecastPageKey::CashPlan => Some("la tr\u{E9}sorerie"),
            ForecastPageKey::Financing => Some("le financement"),
            ForecastPageKey::Scenarios => Some("les sc\u{E9}narios"),
        })
        .collect();
    Ok(json!({
        "kind": "cover",
        "activity": upper_first(&activity),
        "drawn_up": format!("\u{C9}tabli le {}", shown_day(&read.today)),
        "essential": essential,
        "rests": rests,
        "columns": read.three.table.columns,
        "three": three,
        "contents": if contents.is_empty() {
            Value::Null
        } else {
            Value::String(format!("Sommaire\u{A0}: {}.", contents.join(", ")))
        },
        "note": read.missing_note(),
    }))
}

/// The project (`Previsionnel-pdf-projet`): the presentation, its paragraphs as typed, the facts of
/// the project beside it, and the turnover of the first year month by month.
fn project(read: &DossierRead) -> Value {
    let base = &read.base;
    let shown = project_shown(base);
    let mut facts = vec![json!([
        "Activit\u{E9}",
        shown
            .activity
            .clone()
            .unwrap_or(shown.activity_by_default.clone())
    ])];
    if let Some(place) = &shown.place {
        facts.push(json!(["Lieu", place]));
    }
    if let Some(opening) = shown.opening.clone().or(shown.opening_by_default.clone()) {
        facts.push(json!(["Ouverture", opening]));
    }
    if let Some(status) = &shown.status {
        facts.push(json!(["Statut", status]));
    }
    facts.push(json!([
        "TVA",
        if base.subject_to_vat {
            "assujetti, les chiffres hors TVA"
        } else {
            "franchise en base, sans TVA"
        }
    ]));
    facts.push(json!([
        "Jours ouverts",
        format!(
            "{} par an, {}",
            number(&base.forecast.days_open_in_the_year()),
            closed_said(&base.forecast)
        )
    ]));
    let mut people: Vec<String> = (base.staff.iter())
        .map(|member| lower_first(member.name().value()))
        .collect();
    people.extend(
        helpers(base)
            .into_iter()
            .map(|(name, _)| lower_first(&name)),
    );
    if !people.is_empty() {
        facts.push(json!(["Personnel", people.join(", ")]));
    }
    if let Some(pay) = base.pay_said() {
        facts.push(json!([
            "R\u{E9}mun\u{E9}ration vis\u{E9}e",
            format!("{pay} net par mois")
        ]));
    }
    let paragraphs: Vec<&str> = (shown.presentation.as_deref().unwrap_or_default().lines())
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    let months = &base.year.months;
    let largest = (months.iter())
        .map(|month| value_of(month.turnover.euros()))
        .fold(0.0_f64, f64::max);
    let bars: Vec<Value> = (read.year.table.columns.iter().zip(months))
        .map(|(heading, month)| {
            let is_open = month.season.is_some();
            json!({
                "month": heading,
                "text": if is_open { in_euros(&month.turnover) } else { "ferm\u{E9}".to_string() },
                "value": if is_open && largest > 0.0 {
                    (value_of(month.turnover.euros()) / largest).clamp(0.0, 1.0)
                } else {
                    0.0
                },
            })
        })
        .collect();
    json!({
        "kind": "project",
        "title": "Le projet",
        "lead": Value::Null,
        "paragraphs": paragraphs,
        "facts": facts,
        "chart": format!("Le chiffre d'affaires de {}, mois par mois", year_heading(base, 0)),
        "bars": bars,
    })
}

/// The helpers of the sales by date, each with its cost a date: `Extra du brunch`, 70 €.
fn helpers(base: &FiguresRead) -> Vec<(String, Amount)> {
    (base.sales.iter())
        .filter_map(|sale| match sale.way() {
            SaleWay::Gathering {
                helper: Some(helper),
                ..
            } => Some((helper.name.clone(), helper.cost_per_date.clone())),
            _ => None,
        })
        .collect()
}

/// The sales one by one (`Previsionnel-pdf-ventes`): how each is forecast and on what, its
/// turnover, its share of the year, what it keeps and its source.
fn sales(read: &DossierRead) -> Value {
    let base = &read.base;
    let of_the_year = sales_of_the_first_year(base);
    let total = of_the_year
        .iter()
        .fold(Amount::zero(), |sum, (_, sale)| sum.plus(&sale.turnover));
    let kept = of_the_year
        .iter()
        .fold(Amount::zero(), |sum, (_, sale)| sum.plus(&sale.margin));
    let share = |part: &Amount| shown_share(part.euros(), total.euros()).unwrap_or_default();
    let rows: Vec<Value> = (of_the_year.iter().enumerate())
        .map(|(at, (sale, figures))| {
            let margin = (read.summary.sales.rows.get(at))
                .map(|row| row.margin_rate.clone())
                .unwrap_or_default();
            json!({
                "name": sale.name().value(),
                "way": way_said(sale.way().kind()),
                "assumption": read.sales.sales.get(at).map(|listed| listed.subtitle.clone()),
                "turnover": in_euros(&figures.turnover),
                "share": share(&figures.turnover),
                "margin": cell(margin.clone(), margin.starts_with('\u{2212}')),
                "source": source_said(sale.source()),
            })
        })
        .collect();
    let top = of_the_year
        .iter()
        .max_by(|one, other| one.1.turnover.compare(&other.1.turnover).into());
    let measured = read.rests_on("Ventes mesur\u{E9}es").unwrap_or_default();
    let lead = top.map(|(sale, figures)| {
        format!(
            "{} fait {} du chiffre d'affaires\u{A0}; {measured} des ventes sont mesur\u{E9}es sur l'an pass\u{E9}.",
            sale.name().value(),
            share(&figures.turnover)
        )
    });
    let bound = base.bounds_of_what_is_left();
    let margin_total = bounded(
        shown_share(kept.euros(), total.euros()).unwrap_or_default(),
        bound,
    );
    json!({
        "kind": "sales",
        "title": "Les ventes",
        "lead": lead,
        "rows": rows,
        "total": {
            "turnover": in_euros(&total),
            "share": if rows.is_empty() { String::new() } else { "100\u{A0}%".to_string() },
            "margin": margin_total,
        },
        "note": read.missing_note(),
    })
}

/// The sales month by month (`Previsionnel-pdf-ventes-mois`): what each sale brings and what it
/// keeps, the largest first, then the table of the months of the first year.
fn sales_by_month(read: &DossierRead) -> Value {
    let base = &read.base;
    let mut of_the_year = sales_of_the_first_year(base);
    let total = of_the_year
        .iter()
        .fold(Amount::zero(), |sum, (_, sale)| sum.plus(&sale.turnover));
    let kept = of_the_year
        .iter()
        .fold(Amount::zero(), |sum, (_, sale)| sum.plus(&sale.margin));
    let bound = base.bounds_of_what_is_left();
    let largest = (of_the_year.iter())
        .map(|(_, sale)| value_of(sale.turnover.euros()))
        .fold(0.0_f64, f64::max);
    of_the_year.sort_by(|one, other| other.1.turnover.compare(&one.1.turnover).into());
    let to_draw = |amount: &Amount| -> f64 {
        if largest > 0.0 {
            (value_of(amount.euros()) / largest).clamp(0.0, 1.0)
        } else {
            0.0
        }
    };
    let bars: Vec<Value> = (of_the_year.iter())
        .map(|(sale, figures)| {
            let margin = if figures.margin.compare(&Amount::zero()) == Sign::Negative {
                Amount::zero()
            } else {
                figures.margin.clone()
            };
            json!({
                "name": sale.name().value(),
                "turnover": to_draw(&figures.turnover),
                "margin": to_draw(&margin),
                "said": format!(
                    "{}, dont {} de marge",
                    euros(&figures.turnover),
                    bounded(euros(&figures.margin), bound)
                ),
            })
        })
        .collect();
    // The months of the summer, one run from its first month to its last, or the summer.
    let summer = read.runs_of(Season::Summer);
    let in_the_summer = (base.year.months.iter())
        .filter(|month| month.season == Some(Season::Summer))
        .fold(Amount::zero(), |sum, month| sum.plus(&month.turnover));
    let summer_said = match summer.as_slice() {
        [] => None,
        [(first, last)] if first != last => Some(format!("{first} \u{E0} {last} font")),
        _ => Some("l'\u{E9}t\u{E9} fait".to_string()),
    };
    let summer_share = summer_said.and_then(|said| {
        let share = shown_share(in_the_summer.euros(), total.euros())?;
        Some(format!("\u{A0}; {said} {share} de l'ann\u{E9}e"))
    });
    let lead = format!(
        "{} de marge sur {} de ventes, soit {}{}.",
        bounded(euros(&kept), bound),
        euros(&total),
        bounded(
            shown_share(kept.euros(), total.euros()).unwrap_or_default(),
            bound
        ),
        summer_share.unwrap_or_default()
    );
    let mut rows = Vec::new();
    for row in &read.year.table.rows {
        let is_a_sale = base
            .sales
            .iter()
            .any(|sale| sale.name().value() == row.label);
        if !is_a_sale && !(row.total && row.label == "Chiffre d'affaires") {
            continue;
        }
        let of_the_row = if is_a_sale {
            (base.sales.iter())
                .find(|sale| sale.name().value() == row.label)
                .and_then(|sale| base.year.sale(sale.id()))
                .map(|sale| sale.year().turnover)
        } else {
            Some(total.clone())
        };
        rows.push(json!({
            "label": row.label,
            "total": row.total,
            "cells": cells_of(row),
            "year": of_the_row.as_ref().map(in_euros).unwrap_or_default(),
        }));
    }
    json!({
        "kind": "sales-months",
        "title": "Les ventes, mois par mois",
        "lead": lead,
        "bars": bars,
        "columns": read.year.table.columns,
        "rows": rows,
        "note": read.missing_note(),
    })
}

/// The assumptions of the sales (`Previsionnel-pdf-hypotheses`): each sale, its source, what it is
/// forecast on and its turnover, then its note.
fn assumptions_of_the_sales(read: &DossierRead) -> Value {
    let base = &read.base;
    let of_the_year = sales_of_the_first_year(base);
    let sales: Vec<Value> = (of_the_year.iter().enumerate())
        .map(|(at, (sale, figures))| {
            let on = read
                .sales
                .sales
                .get(at)
                .map(|listed| listed.subtitle.clone())
                .unwrap_or_default();
            json!({
                "name": sale.name().value(),
                "chip": chip(sale.source()),
                "said": format!(
                    "{on}\u{A0}: {} sur l'ann\u{E9}e.",
                    euros(&figures.turnover)
                ),
                "note": sale.note().map(|note| note.value().to_string()),
            })
        })
        .collect();
    let mut by_source: Vec<String> = Vec::new();
    for (source, singular, plural) in [
        (
            AssumptionSource::Measured,
            "vente mesur\u{E9}e",
            "ventes mesur\u{E9}es",
        ),
        (
            AssumptionSource::Contract,
            "vente sur contrat",
            "ventes sur contrat",
        ),
        (
            AssumptionSource::Quote,
            "vente sur devis",
            "ventes sur devis",
        ),
        (
            AssumptionSource::Survey,
            "vente d'apr\u{E8}s un sondage",
            "ventes d'apr\u{E8}s un sondage",
        ),
        (
            AssumptionSource::Estimated,
            "vente estim\u{E9}e",
            "ventes estim\u{E9}es",
        ),
        (
            AssumptionSource::ToEstimate,
            "vente \u{E0} estimer",
            "ventes \u{E0} estimer",
        ),
    ] {
        let count = base
            .sales
            .iter()
            .filter(|sale| sale.source() == source)
            .count();
        if count > 0 {
            by_source.push(many(count, singular, plural));
        }
    }
    json!({
        "kind": "assumptions",
        "title": "Les hypoth\u{E8}ses, les ventes",
        "lead": format!("Chaque chiffre dit d'o\u{F9} il vient\u{A0}: {}.", by_source.join(", ")),
        "sales": sales,
        "note": read.missing_note(),
    })
}

/// The charges of each month: their amount kept in all, and how many of them rest on a quote or
/// a contract out of how many.
fn of_each_month(base: &FiguresRead) -> (Amount, usize, usize) {
    let mut all = Amount::zero();
    let (mut firm, mut count) = (0, 0);
    for charge in &base.charges {
        if let ChargeKind::EachMonth { estimate, .. } = charge.kind() {
            all = all.plus(&estimate.kept);
            count += 1;
            if is_firm(charge.source()) {
                firm += 1;
            }
        }
    }
    (all, firm, count)
}

/// The contributions as a sentence says them: `à 13 % du chiffre d'affaires`.
fn contributions_said(base: &FiguresRead) -> Option<String> {
    let rate = base.forecast.contribution_rate()?;
    let of = match base.forecast.contribution_base() {
        ContributionBase::Turnover => "du chiffre d'affaires",
        ContributionBase::Result => "du r\u{E9}sultat",
    };
    Some(format!("\u{E0} {} {of}", percent(rate)))
}

/// The dated changes of the charges of each month, as Sur 3 ans says them: `Loyer à 450 € dès
/// janv. 2029`.
fn dated_changes(base: &FiguresRead) -> Vec<String> {
    let mut said = Vec::new();
    for charge in &base.charges {
        if let ChargeKind::EachMonth { changes, .. } = charge.kind() {
            for change in changes {
                said.push(format!(
                    "{} \u{E0} {}",
                    charge.name().value(),
                    change_said(change)
                ));
            }
        }
    }
    said
}

/// The people paid by the hour and the helpers of the sales, as a sentence says them: `renfort
/// d'été, 130 h à 17,50 € de l'heure cotisations comprises`, `extra du brunch, 70 € par date`.
fn people_said(base: &FiguresRead) -> Vec<String> {
    let mut said: Vec<String> = (base.staff.iter())
        .map(|member| {
            format!(
                "{}, {} h \u{E0} {} de l'heure cotisations comprises",
                lower_first(member.name().value()),
                number(&member.hours_of_the_year()),
                shown_amount(member.hourly_cost())
            )
        })
        .collect();
    said.extend(helpers(base).into_iter().map(|(name, cost)| {
        format!(
            "{}, {} par date",
            lower_first(&name),
            shown_amount_in_a_sentence(&cost)
        )
    }));
    said
}

/// What a share of sales is taken on: `de toutes les ventes`, `salon de thé, brunch du dimanche`.
fn shared_said(base: &FiguresRead, sales: &SharedSales) -> String {
    match sales {
        SharedSales::Every => "toutes les ventes".to_string(),
        SharedSales::Named(named) => {
            let names: Vec<String> = (named.iter())
                .filter_map(|id| base.sale_name(*id))
                .map(lower_first)
                .collect();
            names.join(", ")
        }
    }
}

/// The assumptions of the calendar and the charges (`Previsionnel-pdf-hypotheses-charges`): the
/// days open and the seasons, the charges of each month and the staff; the shares of sales, the
/// contributions and the pay aimed for, and the years after the first.
fn assumptions_of_the_charges(read: &DossierRead) -> Value {
    let base = &read.base;
    let days = number(&base.forecast.days_open_in_the_year());
    let mut seasons = Vec::new();
    let winter = read.runs_of(Season::Winter);
    let summer = read.runs_of(Season::Summer);
    if !winter.is_empty() {
        seasons.push(format!("l'hiver {}", runs_said(&winter)));
    }
    if !summer.is_empty() {
        seasons.push(format!("l'\u{E9}t\u{E9} {}", runs_said(&summer)));
    }
    let mut calendar = format!(
        "{days} jours sur l'ann\u{E9}e, {}.",
        closed_said(&base.forecast)
    );
    if !seasons.is_empty() {
        calendar.push_str(&format!(" {}.", upper_first(&seasons.join(", "))));
    }
    let (each_month, firm, count) = of_each_month(base);
    let mut charges: Vec<String> = Vec::new();
    for charge in &base.charges {
        if let ChargeKind::EachMonth { estimate, .. } = charge.kind() {
            charges.push(format!(
                "{} {}",
                lower_first(charge.name().value()),
                shown_amount_in_a_sentence(&estimate.kept)
            ));
        }
    }
    let mut monthly = format!(
        "{}\u{A0}: {}.",
        shown_amount_in_a_sentence(&each_month),
        charges.join(", ")
    );
    for change in dated_changes(base) {
        monthly.push_str(&format!(" {change}."));
    }
    let shares: Vec<String> = (base.charges.iter())
        .filter_map(|charge| match charge.kind() {
            ChargeKind::ShareOfSales { rate, sales } => Some(match sales {
                SharedSales::Every => format!(
                    "{} {} de toutes les ventes",
                    lower_first(charge.name().value()),
                    percent(rate)
                ),
                SharedSales::Named(_) => format!(
                    "{} {} ({})",
                    lower_first(charge.name().value()),
                    percent(rate),
                    shared_said(base, sales)
                ),
            }),
            _ => None,
        })
        .collect();
    let mut left = vec![
        json!({ "heading": "Le calendrier" }),
        json!({ "name": "Jours ouverts", "said": calendar }),
        json!({ "heading": "Les charges" }),
    ];
    if count > 0 {
        left.push(json!({
            "name": "Chaque mois",
            "chip": { "text": format!("{firm} sur {count} sur devis ou contrat"), "firm": false },
            "said": monthly,
        }));
    }
    let people = people_said(base);
    if !people.is_empty() {
        left.push(json!({ "name": "Personnel", "said": format!("{}.", people.join("\u{A0}; ")) }));
    }
    let mut right = Vec::new();
    if !shares.is_empty() {
        right.push(
            json!({ "name": "En part des ventes", "said": format!("{}.", shares.join(", ")) }),
        );
    }
    let mut pay_and_contributions = Vec::new();
    if let Some(contributions) = contributions_said(base) {
        pay_and_contributions.push(format!("Cotisations {contributions}, le taux donn\u{E9}."));
    }
    if let Some(pay) = base.pay_said() {
        pay_and_contributions.push(format!(
            "R\u{E9}mun\u{E9}ration vis\u{E9}e de {pay} net par mois."
        ));
    }
    if !pay_and_contributions.is_empty() {
        right.push(json!({
            "name": "Cotisations et r\u{E9}mun\u{E9}ration",
            "said": pay_and_contributions.join(" "),
        }));
    }
    let change = |change: &Ratio| {
        let written = percent(change);
        if written.starts_with('-') || written.starts_with('\u{2212}') {
            with_its_minus(written)
        } else {
            format!("+\u{A0}{written}")
        }
    };
    right.push(json!({
        "name": "Les ann\u{E9}es 2 et 3",
        "said": format!(
            "Ventes {} en {}, {} en {}, chaque ann\u{E9}e sur la pr\u{E9}c\u{E9}dente.",
            change(base.forecast.change_of_the_second_year()),
            year_heading(base, 1),
            change(base.forecast.change_of_the_third_year()),
            year_heading(base, 2)
        ),
    }));
    let mut lead = format!("{days} jours ouverts sur l'ann\u{E9}e");
    match (contributions_said(base), base.pay_said()) {
        (Some(contributions), Some(pay)) => lead.push_str(&format!(
            "\u{A0}; cotisations {contributions} et {pay} de r\u{E9}mun\u{E9}ration vis\u{E9}e par mois."
        )),
        (Some(contributions), None) => {
            lead.push_str(&format!("\u{A0}; cotisations {contributions}."));
        }
        (None, Some(pay)) => lead.push_str(&format!(
            "\u{A0}; {pay} de r\u{E9}mun\u{E9}ration vis\u{E9}e par mois."
        )),
        (None, None) => lead.push('.'),
    }
    json!({
        "kind": "assumptions-charges",
        "title": "Les hypoth\u{E8}ses, le calendrier et les charges",
        "lead": lead,
        "left": left,
        "right": right,
    })
}

/// The charges (`Previsionnel-pdf-charges`): those of each month and of each year with their range,
/// their amount a month and a year and their source, the dated changes; the staff, the shares of
/// sales and the start.
fn charges(read: &DossierRead) -> Value {
    let base = &read.base;
    let months = Ratio::from(i64::try_from(base.forecast.months().len()).unwrap_or(12));
    let mut rows = Vec::new();
    let (mut a_month, mut a_year) = (Amount::zero(), Amount::zero());
    for charge in &base.charges {
        if let ChargeKind::EachMonth { estimate, .. } = charge.kind() {
            let year = estimate.kept.times(&months);
            a_month = a_month.plus(&estimate.kept);
            a_year = a_year.plus(&year);
            rows.push(json!({
                "name": charge.name().value(),
                "range": range_of(estimate).map(|range| without_the_euro(&range)),
                "month": in_euros(&estimate.kept),
                "year": in_euros(&year),
                "source": source_said(charge.source()),
            }));
        }
    }
    for charge in &base.charges {
        if let ChargeKind::EachYear {
            estimate, month, ..
        } = charge.kind()
        {
            a_year = a_year.plus(&estimate.kept);
            let in_the_month = (base.forecast.months().into_iter())
                .find(|of| of.month() == *month)
                .map(month_name)
                .unwrap_or_default();
            rows.push(json!({
                "name": format!("{}, en {in_the_month}", charge.name().value()),
                "range": range_of(estimate).map(|range| without_the_euro(&range)),
                "month": "",
                "year": in_euros(&estimate.kept),
                "source": source_said(charge.source()),
            }));
        }
    }
    let staff: Vec<Value> = (base.staff.iter())
        .map(|member| {
            let hours = member.hours_of_the_year();
            json!({
                "name": format!("{}, {} h", member.name().value(), number(&hours)),
                "cost": format!("{} de l'heure", shown_amount(member.hourly_cost())),
                "year": in_euros(&member.hourly_cost().times(&hours)),
            })
        })
        .chain(base.sales.iter().filter_map(|sale| match sale.way() {
            SaleWay::Gathering {
                helper: Some(helper),
                ..
            } => {
                let year = base.year.sale(sale.id()).map(|of| of.year().helper);
                Some(json!({
                    "name": helper.name,
                    "cost": format!("{} par date", shown_amount_in_a_sentence(&helper.cost_per_date)),
                    "year": year.as_ref().map(in_euros).unwrap_or_default(),
                }))
            }
            _ => None,
        }))
        .collect();
    let shares: Vec<Value> = (base.charges.iter())
        .filter_map(|charge| match charge.kind() {
            ChargeKind::ShareOfSales { rate, sales } => Some(json!({
                "name": charge.name().value(),
                "rate": percent(rate),
                "on": shared_said(base, sales),
            })),
            _ => None,
        })
        .collect();
    let start: Vec<Value> = (base.charges.iter())
        .filter_map(|charge| match charge.kind() {
            ChargeKind::Start { amount, .. } => Some(json!({
                "name": charge.name().value(),
                "amount": in_euros(amount),
            })),
            _ => None,
        })
        .collect();
    let (each_month, firm, count) = of_each_month(base);
    let changes: Vec<String> = dated_changes(base)
        .into_iter()
        .map(|change| format!("{change}."))
        .collect();
    json!({
        "kind": "charges",
        "title": "Les charges",
        "lead": format!(
            "{} de charges chaque mois, dont {firm} sur {count} sur devis ou contrat.",
            shown_amount_in_a_sentence(&each_month)
        ),
        "rows": rows,
        "total": { "month": in_euros(&a_month), "year": in_euros(&a_year) },
        "changes": changes.join(" "),
        "staff": staff,
        "shares": shares,
        "start": start,
    })
}

/// The months of a year of the cash plan as the head of a table writes them: `janv.`, `févr.`.
fn months_of(read: &DossierRead, year: usize) -> Vec<String> {
    (read.base.cash.year(year).iter())
        .map(|month| {
            month.month.first_day().map_or_else(
                || month.month.to_string(),
                |day| shown_month(&day).to_string(),
            )
        })
        .collect()
}

/// The income statement and the break-even (`Previsionnel-pdf-resultat`): the three years as an
/// accountant reads them, then the break-even without pay and with the pay aimed for, and the
/// margin rate it rests on.
fn income_statement(read: &DossierRead) -> Result<Value, ErrorDto> {
    let base = &read.base;
    let figures = (0..YEARS)
        .map(|year| base.year_figures(year))
        .collect::<Result<Vec<_>, _>>()?;
    let statements: Vec<_> = figures.iter().map(|of| of.income_statement()).collect();
    let each = |amount: &dyn Fn(usize) -> Amount, trouble: bool| -> Vec<Value> {
        (0..YEARS)
            .map(|year| figure(&amount(year), trouble))
            .collect()
    };
    let mut rows = vec![
        line_of(
            "row",
            "Chiffre d'affaires",
            each(&|year| statements[year].turnover.amount.clone(), false),
        ),
        line_of(
            "row",
            "Achats consomm\u{E9}s",
            each(
                &|year| out(&statements[year].purchases_consumed.amount),
                false,
            ),
        ),
        line_of(
            "row",
            "Charges externes",
            each(
                &|year| out(&statements[year].external_charges.amount),
                false,
            ),
        ),
        line_of(
            "row",
            "Imp\u{F4}ts et taxes",
            each(&|year| out(&statements[year].taxes.amount), false),
        ),
    ];
    if (statements.iter()).any(|statement| !statement.staff.amount.is_zero()) {
        rows.push(line_of(
            "row",
            "Charges de personnel",
            each(&|year| out(&statements[year].staff.amount), false),
        ));
    }
    rows.extend([
        line_of(
            "row",
            "Cotisations de l'exploitant",
            each(&|year| out(&statements[year].contributions.amount), false),
        ),
        line_of(
            "total",
            "Exc\u{E9}dent brut d'exploitation",
            each(
                &|year| statements[year].gross_operating_surplus.amount.clone(),
                false,
            ),
        ),
        line_of(
            "row",
            "Dotations aux amortissements",
            each(&|year| out(&statements[year].depreciation.amount), false),
        ),
        line_of(
            "row",
            "Charges financi\u{E8}res",
            each(
                &|year| out(&statements[year].financial_charges.amount),
                false,
            ),
        ),
        line_of(
            "total",
            "R\u{E9}sultat de l'exercice",
            each(
                &|year| statements[year].result_of_the_year.amount.clone(),
                true,
            ),
        ),
        line_of(
            "sub",
            "Par mois",
            each(
                &|year| base.result.left_a_month(year).unwrap_or_else(Amount::zero),
                true,
            ),
        ),
        line_of(
            "row",
            "Capacit\u{E9} d'autofinancement",
            each(
                &|year| statements[year].self_financing_capacity.amount.clone(),
                false,
            ),
        ),
    ]);
    let left = base.bounds_of_what_is_left();
    let a_month = |year: usize| {
        bounded(
            euros(&base.result.left_a_month(year).unwrap_or_else(Amount::zero)),
            left,
        )
    };
    let first = &figures[0];
    let without = base.result.break_even_without_pay();
    let reached = match without
        .as_ref()
        .and_then(|without| without.reached.as_ref())
    {
        Some((month, _)) => format!("atteint fin {}", month_name(*month)),
        None => "pas atteint la premi\u{E8}re ann\u{E9}e".to_string(),
    };
    let mut boxes = Vec::new();
    if let Some(without) = &without {
        boxes.push(boxed(
            "Seuil sans r\u{E9}mun\u{E9}ration",
            bounded(euros(&without.turnover), without.bound),
            match (&without.reached, &without.missing) {
                (Some((month, _)), _) => format!("atteint fin {}", month_said(*month)),
                (None, Some(missing)) => format!("il manque {}", euros(missing)),
                (None, None) => "pas atteint dans l'ann\u{E9}e".to_string(),
            },
        ));
    }
    if let (Some(pay), Some(with)) = (base.pay_said(), base.result.break_even_with_pay()) {
        boxes.push(boxed(
            format!("Seuil avec {pay} par mois"),
            bounded(euros(&with.turnover), with.bound),
            match &with.missing {
                Some(missing) => format!("il manque {}", euros(missing)),
                None => format!(
                    "d\u{E9}pass\u{E9} de {}",
                    euros(&first.turnover.minus(&with.turnover))
                ),
            },
        ));
    }
    if let Some(margin_rate) = first.margin_rate() {
        let (kept, said) = match base.result.contribution_base {
            ContributionBase::Turnover => (
                margin_rate.minus(&base.result.contribution_rate),
                "cotisations d\u{E9}duites",
            ),
            ContributionBase::Result => (margin_rate, "avant cotisations"),
        };
        boxes.push(boxed(
            "Taux de marge",
            bounded(shown_percentage(&kept), left),
            said,
        ));
    }
    Ok(json!({
        "kind": "income",
        "title": "Compte de r\u{E9}sultat et seuil",
        "lead": format!(
            "{} de r\u{E9}mun\u{E9}ration par mois la premi\u{E8}re ann\u{E9}e, {} la troisi\u{E8}me\u{A0}; sans r\u{E9}mun\u{E9}ration, le seuil est {reached}.",
            a_month(0),
            a_month(2)
        ),
        "columns": (0..YEARS).map(|year| year_heading(base, year)).collect::<Vec<_>>(),
        "rows": rows,
        "boxes": boxes,
        "note": read.missing_note(),
    }))
}

/// A flow of the cash plan: its label, and what it adds to the account in a month.
type Flow = (&'static str, fn(&CashFlows) -> Amount);

/// The flows of the cash plan in the order the mockup lists them, a flow of aids or of the staff
/// only when the forecast has one, the payments of the loans when it has a loan, and the VAT paid
/// at a venue subject to it.
fn flows_of(read: &DossierRead) -> Vec<Flow> {
    let base = &read.base;
    let any = |flow: fn(&CashFlows) -> &Amount| {
        (base.cash.months.iter()).any(|month| !flow(&month.flows).is_zero())
    };
    let mut flows: Vec<Flow> = vec![("D\u{E9}marrage", |flows| flows.start.clone())];
    if any(|flows| &flows.aids) {
        flows.push(("Aides", |flows| flows.aids.clone()));
    }
    flows.push(("Ventes encaiss\u{E9}es", |flows| flows.sales.clone()));
    flows.push(("Co\u{FB}ts variables", |flows| out(&flows.variable_costs)));
    if any(|flows| &flows.staff) {
        flows.push(("Personnel", |flows| out(&flows.staff)));
    }
    flows.push(("Charges pay\u{E9}es", |flows| out(&flows.charges)));
    flows.push(("Cotisations", |flows| out(&flows.contributions)));
    if base.has_loans() {
        flows.push(("\u{C9}ch\u{E9}ances des pr\u{EA}ts", |flows| {
            out(&flows.interest.plus(&flows.capital))
        }));
    }
    flows.push(("Pr\u{E9}l\u{E8}vements", |flows| out(&flows.drawings)));
    if base.subject_to_vat {
        flows.push(("TVA revers\u{E9}e", |flows| out(&flows.vat)));
    }
    flows
}

/// The cash plan of the first year (`Previsionnel-pdf-tresorerie`): each flow month by month and
/// over the year, then the account at the end of each month.
fn cash_plan(read: &DossierRead) -> Value {
    let base = &read.base;
    let months = base.cash.year(0);
    let mut rows: Vec<Value> = (flows_of(read).into_iter())
        .map(|(label, flow)| {
            let mut figures: Vec<Value> = (months.iter())
                .map(|month| figure(&flow(&month.flows), false))
                .collect();
            let year =
                (months.iter()).fold(Amount::zero(), |sum, month| sum.plus(&flow(&month.flows)));
            figures.push(figure(&year, false));
            line_of("row", label, figures)
        })
        .collect();
    let mut ends: Vec<Value> = (months.iter())
        .map(|month| figure(&month.end, true))
        .collect();
    ends.push(json!(""));
    rows.push(line_of("total", "Fin du mois", ends));
    let lead = match base.cash.lowest(0) {
        Some(lowest) => {
            let low = bounded(euros(&lowest.end), base.cash.bounds.of_the_cash());
            let month = month_name(lowest.month);
            if below_zero(&lowest.end) {
                format!(
                    "Le compte passe sous z\u{E9}ro fin {month} ({low})\u{A0}: il faut {} de plus au d\u{E9}part.",
                    euros(&out(&lowest.end))
                )
            } else {
                format!(
                    "Le compte ne passe jamais sous z\u{E9}ro\u{A0}; au plus bas, {low} fin {month}."
                )
            }
        }
        None => String::new(),
    };
    let mut columns = months_of(read, 0);
    columns.push("Total".to_string());
    json!({
        "kind": "cash",
        "title": format!("Plan de tr\u{E9}sorerie {}", year_heading(base, 0)),
        "lead": lead,
        "columns": columns,
        "rows": rows,
        "note": read.missing_note(),
    })
}

/// A line of a curve of the account: its name, and at the end of each month its value to draw,
/// its figure and whether it is under zero.
fn curve_line(name: &str, months: &[CashMonth]) -> Value {
    json!({
        "name": name,
        "values": months.iter().map(|month| value_of(month.end.euros())).collect::<Vec<_>>(),
        "figures": (months.iter())
            .map(|month| cell(in_euros(&month.end), below_zero(&month.end)))
            .collect::<Vec<_>>(),
    })
}

/// The account at the end of each month of the first year (`Previsionnel-pdf-tresorerie-courbe`):
/// its curve with each figure, then its lowest point, its highest and the year end.
fn cash_curve(read: &DossierRead) -> Result<Value, ErrorDto> {
    let base = &read.base;
    let months = base.cash.year(0);
    let bound = base.cash.bounds.of_the_cash();
    let lowest = base.cash.lowest(0).ok_or_else(no_forecast)?;
    let highest = base.cash.highest(0).ok_or_else(no_forecast)?;
    let last = months.last().ok_or_else(no_forecast)?;
    let low = bounded(euros(&lowest.end), bound);
    let high = bounded(euros(&highest.end), bound);
    let season_of = |month: &CashMonth| {
        (months.iter())
            .position(|one| one.month == month.month)
            .and_then(|at| base.year.months.get(at))
            .and_then(|of| of.season)
    };
    let summer_raises =
        season_of(lowest) == Some(Season::Winter) && season_of(highest) == Some(Season::Summer);
    let drawings =
        (months.iter()).fold(Amount::zero(), |sum, month| sum.plus(&month.flows.drawings));
    let boxes = vec![
        boxed(
            "Au plus bas",
            low.clone(),
            format!("fin {}", month_said(lowest.month)),
        ),
        boxed(
            "Au plus haut",
            high.clone(),
            format!("fin {}", month_said(highest.month)),
        ),
        boxed(
            "En fin d'ann\u{E9}e",
            bounded(euros(&last.end), bound),
            if drawings.is_zero() {
                format!("fin {}", month_said(last.month))
            } else {
                format!("apr\u{E8}s {} de pr\u{E9}l\u{E8}vements", euros(&drawings))
            },
        ),
    ];
    Ok(json!({
        "kind": "cash-curve",
        "title": "Le compte en fin de mois",
        "lead": format!(
            "De {low} au plus bas \u{E0} {high} au plus haut{}",
            if summer_raises {
                "\u{A0}: les mois d'\u{E9}t\u{E9} remontent le compte, l'hiver le fait redescendre."
            } else {
                "."
            }
        ),
        "curve": { "months": months_of(read, 0), "lines": [curve_line("", months)] },
        "boxes": boxes,
        "note": read.missing_note(),
    }))
}

/// The end of a year of the account as a sentence says it: `fin 2028`, `fin de l'année 2`.
fn end_of_the_year_said(base: &FiguresRead, year: usize) -> String {
    match calendar_year_of(&base.forecast, year) {
        Some(calendar) => format!("fin {calendar}"),
        None => format!("fin de l'ann\u{E9}e {}", year + 1),
    }
}

/// The years after the first (`Previsionnel-pdf-tresorerie-suivantes`): month by month, what
/// comes in, what goes out and the account at the end of each month; the detail is the workbook's.
fn following_years(read: &DossierRead) -> Result<Value, ErrorDto> {
    let base = &read.base;
    let years: Vec<Value> = (1..YEARS)
        .map(|year| {
            let months = base.cash.year(year);
            let each = |flow: &dyn Fn(&CashMonth) -> Amount| {
                let mut figures: Vec<Value> = (months.iter())
                    .map(|month| figure(&flow(month), false))
                    .collect();
                let all = (months.iter()).fold(Amount::zero(), |sum, month| sum.plus(&flow(month)));
                figures.push(figure(&all, false));
                figures
            };
            let mut ends: Vec<Value> = (months.iter())
                .map(|month| figure(&month.end, true))
                .collect();
            ends.push(json!(""));
            let mut columns = months_of(read, year);
            columns.push("Total".to_string());
            json!({
                "heading": year_heading(base, year),
                "columns": columns,
                "rows": [
                    line_of("row", "Encaissements", each(&|month| month.flows.coming_in())),
                    line_of("row", "D\u{E9}caissements", each(&|month| out(&month.flows.going_out()))),
                    line_of("total", "Fin du mois", ends),
                ],
            })
        })
        .collect();
    let bound = base.cash.bounds.of_the_cash();
    let end_of = |year: usize| {
        bounded(
            euros(base.cash.end_of_the_year(year).unwrap_or(&Amount::zero())),
            bound,
        )
    };
    let lowest = (1..YEARS)
        .filter_map(|year| base.cash.lowest(year))
        .fold(None::<&CashMonth>, |kept, month| match kept {
            Some(kept) if month.end.compare(&kept.end) != Sign::Negative => Some(kept),
            _ => Some(month),
        })
        .ok_or_else(no_forecast)?;
    Ok(json!({
        "kind": "cash-years",
        "title": format!(
            "Tr\u{E9}sorerie {} et {}",
            year_heading(base, 1),
            year_heading(base, 2)
        ),
        "lead": format!(
            "{} sur le compte {}, {} {}\u{A0}; au plus bas, {} fin {}.",
            end_of(1),
            end_of_the_year_said(base, 1),
            end_of(2),
            end_of_the_year_said(base, 2),
            bounded(euros(&lowest.end), bound),
            month_said(lowest.month)
        ),
        "years": years,
        "text": "Le d\u{E9}tail de chaque ligne, mois par mois, est dans le classeur Excel, une feuille par ann\u{E9}e.",
        "note": read.missing_note(),
    }))
}

/// The financing (`Previsionnel-pdf-financement`): the plan of the three years, its needs and what
/// pays them, the terms of each loan under it, and the investments kept with their depreciation.
fn financing(read: &DossierRead) -> Value {
    let base = &read.base;
    let plan = &base.cash.financing_plan;
    let each = |amount: &dyn Fn(&FinancingPlanYear) -> Amount| -> Vec<Value> {
        plan.iter().map(|of| figure(&amount(of), false)).collect()
    };
    let mut rows = vec![
        line_of("row", "Investissements", each(&|of| of.investments.clone())),
        line_of(
            "row",
            "D\u{E9}p\u{F4}t et stock",
            each(&|of| of.deposit_and_stock.clone()),
        ),
        line_of(
            "row",
            "Remboursement des pr\u{EA}ts",
            each(&|of| of.capital_repaid.clone()),
        ),
        line_of(
            "row",
            "Pr\u{E9}l\u{E8}vements",
            each(&|of| of.drawings.clone()),
        ),
        line_of("total", "Besoins", each(&FinancingPlanYear::needs)),
        line_of("row", "Apport", each(&|of| of.own_contribution.clone())),
    ];
    let loans: Vec<&Financing> = (base.financing.iter())
        .filter(|financing| matches!(financing.kind(), FinancingKind::Loan { .. }))
        .collect();
    for loan in &loans {
        let mut figures = vec![figure(loan.amount(), false)];
        figures.extend((1..plan.len()).map(|_| figure(&Amount::zero(), false)));
        rows.push(line_of("row", loan.name().value(), figures));
    }
    if plan.iter().any(|of| !of.aids.is_zero()) {
        rows.push(line_of("row", "Aides", each(&|of| of.aids.clone())));
    }
    rows.push(line_of(
        "row",
        "Capacit\u{E9} d'autofinancement",
        each(&|of| of.self_financing_capacity.clone()),
    ));
    if base.subject_to_vat {
        rows.push(line_of(
            "row",
            "TVA restant due",
            each(&|of| of.vat_owed.clone()),
        ));
    }
    rows.push(line_of(
        "total",
        "Ressources",
        each(&FinancingPlanYear::resources),
    ));
    rows.push(line_of(
        "total",
        "Tr\u{E9}sorerie en fin d'ann\u{E9}e",
        (0..plan.len())
            .map(|year| {
                figure(
                    base.cash.end_of_the_year(year).unwrap_or(&Amount::zero()),
                    true,
                )
            })
            .collect(),
    ));
    let terms: Vec<String> = (loans.iter())
        .map(|loan| {
            format!(
                "{}\u{A0}: {}, {}.",
                loan.name().value(),
                euros(loan.amount()),
                loan_said(&base.forecast, loan)
            )
        })
        .collect();
    let mut kept = Amount::zero();
    let investments: Vec<Value> = (base.investments.iter())
        .map(|investment| {
            kept = kept.plus(investment.kept());
            line_of(
                "row",
                investment.name().value(),
                vec![
                    figure(investment.kept(), false),
                    json!(depreciation_said(investment.depreciation_years())),
                ],
            )
        })
        .collect();
    let mut investments = investments;
    investments.push(line_of(
        "total",
        "Total",
        vec![figure(&kept, false), json!("")],
    ));
    let start = TheStart::of(
        &base.forecast,
        &base.investments,
        &base.charges,
        &base.financing,
    );
    let aids = (start.aids.iter()).fold(Amount::zero(), |sum, (_, _, amount)| sum.plus(amount));
    let mut lead = format!(
        "{} de besoins au d\u{E9}part, couverts par {} d'apport",
        euros(&start.needs()),
        euros(&start.own_contribution)
    );
    if !start.loans.is_zero() {
        lead.push_str(&format!(" et {} de pr\u{EA}ts", euros(&start.loans)));
    }
    if !aids.is_zero() {
        lead.push_str(&format!(", puis {} d'aide", euros(&aids)));
    }
    lead.push('.');
    json!({
        "kind": "financing",
        "title": "Financement",
        "lead": lead,
        "columns": (0..plan.len()).map(|year| year_heading(base, year)).collect::<Vec<_>>(),
        "rows": rows,
        "terms": terms,
        "investments": investments,
        "note": read.missing_note(),
    })
}

/// What a scenario changes, as a sentence says it: `toutes les ventes à 80 %, goûters d'entreprise
/// à 3 000 €`; a change of what the base no longer holds is left out.
fn changes_said(scenario: &ShownScenario) -> String {
    let said: Vec<String> = (scenario.changes.rows.iter())
        .filter(|row| row.before.is_some())
        .map(|row| {
            if row.of == ScenarioChangeOf::EverySale || row.after.ends_with('\u{20AC}') {
                format!("{} \u{E0} {}", lower_first(&row.title), row.after)
            } else {
                format!(
                    "{}, {} \u{E0} {}",
                    lower_first(&row.title),
                    row.subtitle,
                    row.after
                )
            }
        })
        .collect();
    if said.is_empty() {
        "aucun changement".to_string()
    } else {
        said.join(", ")
    }
}

/// What the sensitivity says first: whether the account holds when the sales fall, from which fall
/// it goes under zero, or whether a rise keeps it above when the base is under.
fn sensitivity_lead(sensitivity: &Sensitivity) -> String {
    let whole = Ratio::from(100);
    let apart = |at: &SalesAt| {
        let by = at.percentage.minus(&whole);
        percent(&if by.sign() == Sign::Negative {
            Ratio::zero().minus(&by)
        } else {
            by
        })
    };
    let under = |at: &SalesAt| below_zero(&at.figures.lowest_cash.amount);
    if below_zero(&sensitivity.base.lowest_cash.amount) {
        let up = (sensitivity.sales_at.iter())
            .find(|at| at.percentage.minus(&whole).sign() == Sign::Positive);
        return match up {
            Some(up) if !under(up) => format!(
                "Le compte passe sous z\u{E9}ro d\u{E8}s la base\u{A0}; {} de ventes en plus le gardent au-dessus.",
                apart(up)
            ),
            Some(up) => format!(
                "Le compte passe sous z\u{E9}ro d\u{E8}s la base\u{A0}; m\u{EA}me {} de ventes en plus ne suffisent pas.",
                apart(up)
            ),
            None => "Le compte passe sous z\u{E9}ro d\u{E8}s la base.".to_string(),
        };
    }
    // The falls, the smallest first.
    let mut falls: Vec<&SalesAt> = (sensitivity.sales_at.iter())
        .filter(|at| at.percentage.minus(&whole).sign() == Sign::Negative)
        .collect();
    falls.sort_by(|one, other| other.percentage.compare(&one.percentage).into());
    let Some(first_under) = falls.iter().position(|at| under(at)) else {
        return match falls.last() {
            Some(largest) => format!(
                "M\u{EA}me avec {} de ventes en moins, la tr\u{E9}sorerie reste au-dessus de z\u{E9}ro.",
                apart(largest)
            ),
            None => "La tr\u{E9}sorerie reste au-dessus de z\u{E9}ro.".to_string(),
        };
    };
    match first_under.checked_sub(1).and_then(|held| falls.get(held)) {
        Some(held) => format!(
            "La tr\u{E9}sorerie tient avec {} de ventes en moins\u{A0}; \u{E0} {} de moins, elle passe sous z\u{E9}ro.",
            apart(held),
            apart(falls[first_under])
        ),
        None => format!(
            "Avec {} de ventes en moins, la tr\u{E9}sorerie passe d\u{E9}j\u{E0} sous z\u{E9}ro.",
            apart(falls[first_under])
        ),
    }
}

/// The scenarios and the sensitivity (`Previsionnel-pdf-scenarios`): the base and each scenario
/// chosen side by side, a column each, then what the pay and the cash become when the sales vary,
/// then the account at the end of each month, a line each in its dash with its row of figures.
fn scenarios(read: &DossierRead) -> Result<Value, ErrorDto> {
    let base = &read.base;
    let sensitivity = read.sensitivity.as_ref().ok_or_else(no_forecast)?;
    let mut columns = vec![("Base".to_string(), base)];
    columns.extend((read.scenarios.iter()).map(|(figures, shown)| (shown.name.clone(), figures)));
    let firsts = (columns.iter())
        .map(|(_, figures)| figures.year_figures(0))
        .collect::<Result<Vec<_>, _>>()?;
    let each = |amount: &dyn Fn(usize) -> Amount, trouble: bool| -> Vec<Value> {
        (0..columns.len())
            .map(|at| figure(&amount(at), trouble))
            .collect()
    };
    let lowest = |at: usize| {
        (columns[at].1.cash.lowest(0)).map_or_else(Amount::zero, |month| month.end.clone())
    };
    let compared = vec![
        line_of(
            "row",
            "Chiffre d'affaires",
            each(&|at| firsts[at].turnover.clone(), false),
        ),
        line_of(
            "row",
            "Co\u{FB}ts variables",
            each(&|at| out(&firsts[at].variable_costs()), false),
        ),
        line_of(
            "row",
            "Cotisations",
            each(&|at| out(&firsts[at].contributions), false),
        ),
        line_of(
            "total",
            "R\u{E9}mun\u{E9}ration par mois",
            each(
                &|at| (columns[at].1.result.left_a_month(0)).unwrap_or_else(Amount::zero),
                true,
            ),
        ),
        line_of("row", "Tr\u{E9}sorerie au plus bas", each(&lowest, true)),
    ];
    let named = |first: &str| match read.scenarios.as_slice() {
        [] => format!("{first}, base"),
        [(_, one)] => format!("{first}, base et {}", lower_first(&one.name)),
        _ => format!("{first}, sc\u{E9}nario par sc\u{E9}nario"),
    };
    let whole = Ratio::from(100);
    let mut varied = Vec::new();
    let mut base_written = false;
    let row_of = |label: String, figures: &FiguresOfTheFirstYear, kind: &str| {
        line_of(
            kind,
            &label,
            vec![
                figure(&figures.turnover, false),
                figure(&figures.left_a_month, true),
                figure(&figures.lowest_cash.amount, true),
            ],
        )
    };
    for at in &sensitivity.sales_at {
        if !base_written && at.percentage.minus(&whole).sign() == Sign::Positive {
            varied.push(row_of("Base".to_string(), &sensitivity.base, "total"));
            base_written = true;
        }
        varied.push(row_of(varied_said(&at.percentage), &at.figures, "row"));
    }
    if !base_written {
        varied.push(row_of("Base".to_string(), &sensitivity.base, "total"));
    }
    let lines: Vec<Value> = (columns.iter())
        .map(|(name, figures)| curve_line(name, figures.cash.year(0)))
        .collect();
    Ok(json!({
        "kind": "scenarios",
        "title": "Sc\u{E9}narios et sensibilit\u{E9}",
        "lead": sensitivity_lead(sensitivity),
        "compared": {
            "heading": match read.scenarios.as_slice() {
                [] => "La base".to_string(),
                [(_, one)] => format!("Base et {}", lower_first(&one.name)),
                _ => "La base et les sc\u{E9}narios".to_string(),
            },
            "columns": columns.iter().map(|(name, _)| name.clone()).collect::<Vec<_>>(),
            "rows": compared,
            "said": (read.scenarios.iter())
                .map(|(_, shown)| format!("{}\u{A0}: {}.", shown.name, changes_said(shown)))
                .collect::<Vec<_>>(),
        },
        "varied": {
            "heading": "Si les ventes varient",
            "head": ["Ventes", "Chiffre d'affaires", "R\u{E9}mun\u{E9}ration par mois", "Tr\u{E9}sorerie au plus bas"],
            "rows": varied,
            "text": SENSITIVITY_SAID,
        },
        "curve": {
            "heading": named("Le compte en fin de mois"),
            "months": months_of(read, 0),
            "lines": lines,
        },
        "note": read.missing_note(),
    }))
}

// ---------- the dossier ----------

/// The data of the dossier as its source reads it: the venue, its colour and its logo, the head
/// and the footer of every page, and the pages chosen in their order; the source lays each out on
/// as many pages as it needs and numbers them (CPT-27.30).
fn data_of(read: &DossierRead, chosen: &[ForecastPageKey]) -> Result<Map<String, Value>, ErrorDto> {
    let mut pages = Vec::new();
    for key in ORDER {
        if !chosen.contains(&key) {
            continue;
        }
        match key {
            ForecastPageKey::Cover => pages.push(cover(read, chosen)?),
            ForecastPageKey::Project => pages.push(project(read)),
            ForecastPageKey::Sales => {
                pages.push(sales(read));
                pages.push(sales_by_month(read));
            }
            ForecastPageKey::Assumptions => {
                pages.push(assumptions_of_the_sales(read));
                pages.push(assumptions_of_the_charges(read));
            }
            ForecastPageKey::Charges => pages.push(charges(read)),
            ForecastPageKey::IncomeStatement => pages.push(income_statement(read)?),
            ForecastPageKey::CashPlan => {
                pages.push(cash_plan(read));
                pages.push(cash_curve(read)?);
                pages.push(following_years(read)?);
            }
            ForecastPageKey::Financing => pages.push(financing(read)),
            ForecastPageKey::Scenarios => pages.push(scenarios(read)?),
        }
    }
    let venue = read.venue.clone().unwrap_or_default();
    let logo = match read.mark.icon {
        Some(_) => json!({ "image": LOGO, "white": LOGO_IN_WHITE }),
        None => json!({ "letter": read.mark.letter.clone().unwrap_or_default() }),
    };
    let mut data = Map::new();
    data.insert("colour".to_string(), json!(read.mark.colour.hex()));
    data.insert("logo".to_string(), logo);
    data.insert("venue".to_string(), json!(venue));
    data.insert(
        "head".to_string(),
        json!(format!("Dossier pr\u{E9}visionnel {}", read.years())),
    );
    data.insert("years".to_string(), json!(read.years()));
    data.insert(
        "footer".to_string(),
        json!(format!(
            "\u{C9}tabli le {}, sc\u{E9}nario de base, {}",
            shown_day(&read.today),
            read.vat_said()
        )),
    );
    data.insert("pages".to_string(), Value::Array(pages));
    Ok(data)
}

/// The name the save dialog offers: `Dossier prévisionnel 2027, Pâtisserie exemple.pdf`, a
/// character a file name cannot hold replaced by a dash.
fn file_name_of(read: &DossierRead) -> String {
    let year = read.base.forecast.first_month().year();
    let name = match read.venue.as_deref() {
        Some(venue) => format!("Dossier pr\u{E9}visionnel {year}, {venue}"),
        None => format!("Dossier pr\u{E9}visionnel {year}"),
    };
    let name: String = (name.chars())
        .map(|c| {
            if matches!(c, '/' | ':' | '\\') {
                '-'
            } else {
                c
            }
        })
        .collect();
    format!("{name}.{}", THE_FORECAST_DOSSIER.extension)
}

/// The dossier of the forecast as the choice asks for it, as the bytes of its PDF and the name the
/// save dialog offers; refused `invalid_input` when no page is checked. Dated the day at the
/// station, the same forecast gives the same bytes that day.
pub async fn forecast_dossier_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    choice: &ForecastDossierChoice,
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
    V: VenueVat<Error = E>
        + TargetHourlyRateOfTheVenue<Error = E>
        + FixedChargesOfTheVenue<Error = E>,
    N: ForecastNeedsReading<Error = E>,
    E: Display,
{
    if choice.pages.is_empty() {
        return Err(ErrorDto::invalid_input("pages", "no page is checked"));
    }
    // The scenarios are one choice with the workbook's: the page of the scenarios sets each beside
    // the base, which every other page reads.
    let scenarios: Vec<Uuid> = scenarios_of(&choice.scenarios)?
        .into_iter()
        .flatten()
        .collect();
    let with_scenarios = choice.pages.contains(&ForecastPageKey::Scenarios);
    let read = dossier_read(ports, with_scenarios.then_some(scenarios.as_slice())).await?;
    let data = data_of(&read, &choice.pages)?;
    let colour = read.mark.colour.hex();
    let drawn = read
        .mark
        .icon
        .map(|icon| (icon.svg(&colour), icon.svg("white")));
    let images: Vec<Image<'_>> = match &drawn {
        Some((in_colour, in_white)) => vec![
            Image {
                name: LOGO,
                bytes: in_colour.as_bytes(),
            },
            Image {
                name: LOGO_IN_WHITE,
                bytes: in_white.as_bytes(),
            },
        ],
        None => Vec::new(),
    };
    let today = read.today;
    let date = Date::new(
        today.year(),
        u8::try_from(today.month()).unwrap_or(1),
        u8::try_from(today.day()).unwrap_or(1),
    )
    .ok_or_else(|| ErrorDto::database("the day at the station is no date".to_string()))?;
    let bytes =
        typeset(SOURCE, &data, &images, date).map_err(|e| ErrorDto::database(e.to_string()))?;
    Ok((bytes, file_name_of(&read)))
}

/// Writes the dossier where the save dialog says, as the workbook is: the dialog of the system
/// offers its name, then the file is written and a dialog says it is done, or why it failed.
/// Cancelled, nothing is written nor said.
pub async fn export_forecast_dossier_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    dialogs: &impl ExportDialogs,
    choice: &ForecastDossierChoice,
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
    V: VenueVat<Error = E>
        + TargetHourlyRateOfTheVenue<Error = E>
        + FixedChargesOfTheVenue<Error = E>,
    N: ForecastNeedsReading<Error = E>,
    E: Display,
{
    let (bytes, suggested) = forecast_dossier_inner(ports, choice).await?;
    let Some(destination) = dialogs
        .ask_destination(&THE_FORECAST_DOSSIER, &suggested)
        .await
    else {
        return Ok(ForecastExported::Cancelled);
    };
    let (said, exported) = match written(&destination, &bytes, "Le dossier") {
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
    dialogs.say(&THE_FORECAST_DOSSIER, &said);
    Ok(exported)
}

#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::{AppHandle, State};

    use crate::contract::{ErrorDto, ForecastDossierChoice, ForecastExported};
    use crate::desktop::NativeExportDialogs;
    use crate::forecast::ForecastOfTheStation;
    use crate::purchasing::Purchasing;
    use crate::recipes::Recipes;
    use crate::venue::VenueSettings;

    /// The dossier of the forecast written where the save dialog says; answers once the dialog
    /// that says it is done is shown, or the save dialog cancelled.
    #[tauri::command]
    #[specta::specta]
    pub async fn export_forecast_dossier(
        app: AppHandle,
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        choice: ForecastDossierChoice,
    ) -> Result<ForecastExported, ErrorDto> {
        let dialogs = NativeExportDialogs(app);
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::export_forecast_dossier_inner(&ports, &dialogs, &choice).await
        })
    }
}
