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
    AssumptionSource, ChargeKind, ChargeReading, ContributionBase, FinancingReading,
    FixedChargesOfTheVenue, ForecastReading, InvestmentReading, ProductsForTheForecast,
    SaleReading, SaleWay, ScenarioReading, Season, SharedSales, StaffReading,
    TargetHourlyRateOfTheVenue, TheStart, VenueVat,
};
use comptoir_journal::WriteUnit;
use comptoir_kernel::{
    Amount, Ratio, Sign, shown_amount, shown_amount_in_a_sentence, shown_day,
    shown_number_to_the_unit, shown_share,
};
use comptoir_typeset::{Date, Image, typeset};
use serde_json::{Map, Value, json};

use super::forecast::{
    ForecastOperationPorts, ForecastStores, closed_said, database, list_forecast_sales_inner,
    month_name, month_said, no_forecast, number, percent, source_said, way_said,
};
use super::forecast_charges::{change_said, lower_first, range_of};
use super::forecast_figures::{
    FiguresRead, bound_word, bounded, euros, figures_read, read_forecast_summary_inner,
    read_forecast_three_years_inner, read_forecast_year_inner, sales_of_the_first_year,
    with_its_minus, year_heading,
};
use super::forecast_workbook::{missing_said, project_shown, scenarios_of, written};
use crate::contract::{
    ErrorDto, FigureRow, FigureTone, ForecastDossierChoice, ForecastExported, ForecastPageKey,
};
use crate::export::{ExportDialogs, ExportSaid, THE_FORECAST_DOSSIER};
use crate::forecast::ForecastNeedsReading;

/// The source of the dossier, which reads its data as `sys.inputs`.
const SOURCE: &str = include_str!("dossier.typ");

/// The pages in their order, the cover first: a check of the sheet may stand for two.
const ORDER: [ForecastPageKey; 5] = [
    ForecastPageKey::Cover,
    ForecastPageKey::Project,
    ForecastPageKey::Sales,
    ForecastPageKey::Assumptions,
    ForecastPageKey::Charges,
];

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
    Ok(DossierRead {
        base: figures_read(ports, None).await?,
        summary: read_forecast_summary_inner(ports, None).await?,
        year: read_forecast_year_inner(ports, None).await?,
        three: read_forecast_three_years_inner(ports, None).await?,
        sales: list_forecast_sales_inner(ports, None).await?,
        venue: database(ports.around.venue_name().await)?,
        mark: database(ports.around.venue_mark().await)?,
        today: ports.station_time.today(),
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

// ---------- the dossier ----------

/// The data of the dossier as its source reads it: the venue, its colour and its logo, the head
/// and the footer of every page, and the pages chosen in their order, numbered.
fn data_of(read: &DossierRead, chosen: &[ForecastPageKey]) -> Result<Map<String, Value>, ErrorDto> {
    let mut pages = Vec::new();
    for key in ORDER {
        if !chosen.contains(&key) {
            continue;
        }
        match key {
            ForecastPageKey::Cover => pages.push(cover(read, chosen)?),
            ForecastPageKey::Project => pages.push(project(read)),
            // The sales, the assumptions and the charges come with the next step.
            _ => {}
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
    data.insert("total".to_string(), json!(pages.len()));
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
    // The scenarios are one choice with the workbook's; the pages of this dossier read the base.
    scenarios_of(&choice.scenarios)?;
    let read = dossier_read(ports).await?;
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
