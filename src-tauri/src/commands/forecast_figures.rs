//! The operations of the forecast computed (CPT-27.23): the summary of the first year as
//! `Previsionnel-synthese` draws it, its statement, its break-even, each sale, what is left
//! against the pay aimed for and the target hourly rate, the busiest month and what the forecast
//! rests on, and with a cost missing the callout of `Previsionnel-incomplet` and every bound; the
//! year month by month (`Previsionnel-annee`), the cash plan with its lowest point said first
//! (`Previsionnel-tresorerie`) and the three years (`Previsionnel-trois-ans`). Each reads the base
//! scenario (`InTheScenario`) in as many statements whatever the number of the sales, and each
//! figure, tone and sentence is written here: an amount to the euro, a figure of trouble under zero
//! in the bad tone with its minus sign, a bound with "au moins" or "au plus" in the warn tone, and
//! nothing said "hors taxes" at a venue not subject to VAT (Q-1103).

use std::fmt::Display;

use comptoir_forecast::{
    AssumptionSource, Bound, Charge, ChargeKind, ChargeReading, ContributionBase, Financing,
    FinancingKind, FinancingReading, Forecast, ForecastReading, InTheScenario, Investment,
    InvestmentReading, MissingInAUnit, MissingInTheForecast, MissingReason, ProductsForTheForecast,
    ResultFigures, ResultOfTheYears, Sale, SaleId, SaleReading, SaleWay, SalesOfTheYear,
    SalesOfTheYearPorts, StaffMember, StaffReading, TargetHourlyRateOfTheVenue, VenueVat,
    list_charges, list_financing, list_investments, list_sales, list_staff, read_forecast,
    read_sales_of_the_year,
};
use comptoir_journal::WriteUnit;
use comptoir_kernel::{
    AT_LEAST, Amount, BEFORE_A_COLON, Ratio, Sign, listed_in_french, share_for_drawing,
    shown_amount, shown_amount_in_a_sentence, shown_amount_to_the_euro, shown_count, shown_day,
    shown_number, shown_number_to_the_unit, shown_percentage, shown_percentage_to_the_unit,
    shown_share,
};
use uuid::Uuid;

use super::forecast::{
    ForecastOperationPorts, ForecastStores, closed_said, database, month_name, no_forecast, number,
    percent, reason_said, way_key, way_said,
};
use super::forecast_charges::lower_first;
use crate::contract::{
    AgainstTheAim, BreakEvenMark, BreakEvenShown, BusiestMonthShown, ErrorDto, FigureLine,
    FigureLines, FigureTone, ForecastToolbar, IncompleteCallout, MissingOpens, MissingShown,
    SaleOfTheYearRow, SalesOfTheYearShown, ShownForecastSummary, WhatIsLeftShown,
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
fn with_its_minus(shown: String) -> String {
    match shown.strip_prefix('-') {
        Some(rest) => format!("{MINUS}{rest}"),
        None => shown,
    }
}

/// An amount rounded to the euro: `54 614 €`, `− 1 598 €`.
fn euros(amount: &Amount) -> String {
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
fn bounded(text: String, bound: Bound) -> String {
    match bound {
        Bound::Exact => text,
        Bound::AtLeast => format!("{AT_LEAST} {text}"),
        Bound::AtMost => format!("{AT_MOST} {text}"),
    }
}

/// The word of a bound alone, none for an exact figure.
fn bound_word(bound: Bound) -> Option<String> {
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

fn line(label: &str, detail: Option<String>, value: String) -> FigureLine {
    FigureLine {
        label: label.to_string(),
        detail,
        value,
        tone: FigureTone::Plain,
        total: false,
    }
}

/// The year of the first month when the forecast starts in January, the first year then being
/// that calendar year; none otherwise, the year then spanning two.
fn calendar_year_of(forecast: &Forecast, year: usize) -> Option<i32> {
    let first = forecast.first_month();
    let offset = i32::try_from(year).ok()?;
    (first.month() == 1).then(|| first.year() + offset)
}

/// A whole number of things a sentence counts: `2 manquent`, `1 manque`.
fn counted(count: usize, singular: &str, plural: &str) -> String {
    shown_count(u64::try_from(count).unwrap_or(u64::MAX), singular, plural)
}

// ---------- the forecast read ----------

/// The forecast of the base scenario, read once with what it holds, and computed: its sales of the
/// first year, its result and its cash plan over the three years.
struct FiguresRead {
    forecast: Forecast,
    sales: Vec<Sale>,
    year: SalesOfTheYear,
    charges: Vec<Charge>,
    staff: Vec<StaffMember>,
    investments: Vec<Investment>,
    financing: Vec<Financing>,
    result: ResultOfTheYears,
    subject_to_vat: bool,
}

async fn figures_read<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
) -> Result<FiguresRead, ErrorDto>
where
    U: ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>
        + InvestmentReading<Error = E>
        + FinancingReading<Error = E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + TargetHourlyRateOfTheVenue<Error = E>,
    E: Display,
{
    let base = InTheScenario::base(ports.unit);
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
    Ok(FiguresRead {
        forecast,
        sales,
        year,
        charges,
        staff,
        investments,
        financing,
        result,
        subject_to_vat,
    })
}

impl FiguresRead {
    /// The figures of a year, from 0 for the first.
    fn year_figures(&self, year: usize) -> Result<&ResultFigures, ErrorDto> {
        self.result.year(year).ok_or_else(no_forecast)
    }

    fn bounds_of_the_costs(&self) -> Bound {
        self.result.bounds.of_the_costs()
    }

    fn bounds_of_what_is_left(&self) -> Bound {
        self.result.bounds.of_what_is_left()
    }

    fn cost_is_complete(&self) -> bool {
        self.result.bounds.cost_is_complete()
    }

    /// The name of a sale of the forecast.
    fn sale_name(&self, id: SaleId) -> Option<&str> {
        (self.sales.iter())
            .find(|sale| sale.id() == id)
            .map(|sale| sale.name().value())
    }

    /// The sales whose cost leaves something out, in their order.
    fn incomplete_sales(&self) -> Vec<&Sale> {
        (self.sales.iter())
            .filter(|sale| (self.year.sale(sale.id())).is_some_and(|year| !year.cost_is_complete()))
            .collect()
    }

    /// The net pay aimed for, as a sentence says it: `1 800 €`.
    fn pay_said(&self) -> Option<String> {
        (self.result.net_pay_aimed_for.as_ref()).map(shown_amount_in_a_sentence)
    }

    /// The person's hours of a month on average over the year, none until they are typed.
    fn hours_a_month(&self) -> Option<Ratio> {
        let hours = self.result.hours_of_a_year()?;
        Some(hours.times(&Ratio::of(1, 12)))
    }

    /// Whether a loan of the forecast carries interest.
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
fn missing_shown(read: &FiguresRead, missing: &MissingInTheForecast) -> MissingShown {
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

fn every_missing(read: &FiguresRead) -> Vec<MissingShown> {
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

/// The first year as a statement, from the turnover to what is left.
fn statement(read: &FiguresRead, first: &ResultFigures) -> FigureLines {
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
    let mut lines = vec![
        line(
            "Chiffre d'affaires",
            Some(format!(
                "{} sur {}",
                counted(read.sales.len(), "vente", "ventes"),
                counted(read.forecast.months_open(), "mois ouvert", "mois ouverts")
            )),
            euros(&first.turnover),
        ),
        FigureLine {
            tone: tone_of(&first.material, false, costs),
            ..line(
                "Mati\u{E8}re, emballages et \u{E9}nergie",
                Some(material_detail),
                bounded(taken(&first.material), costs),
            )
        },
        line(
            "Frais des canaux",
            (!fees.is_empty()).then(|| fees.join(", ")),
            taken(&first.channel_fees()),
        ),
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
    ];
    if !first.staff.is_zero() {
        lines.push(line(
            "Personnel",
            Some(format!("{}, cotisations comprises", staff_names.join(", "))),
            taken(&first.staff),
        ));
    }
    lines.extend([
        line(
            "D\u{E9}marrage, amortissements, int\u{E9}r\u{EA}ts",
            Some(start_detail),
            taken(&first.start.plus(&first.depreciation).plus(&first.interest)),
        ),
        FigureLine {
            tone: tone_of(&result, true, left),
            total: true,
            ..line(
                "R\u{E9}sultat avant cotisations",
                None,
                bounded(euros(&result), left),
            )
        },
        FigureLine {
            tone: match read.forecast.contribution_rate() {
                None => FigureTone::Warn,
                Some(_) => tone_of(&first.contributions, false, contributions),
            },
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
    ]);
    FigureLines {
        title: "La premi\u{E8}re ann\u{E9}e".to_string(),
        subtitle: Some(if read.subject_to_vat {
            "en euros, hors taxes".to_string()
        } else {
            "en euros, sans TVA".to_string()
        }),
        lines,
    }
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

/// Each sale of the first year: its turnover, its variable costs with the shares of sales taken
/// on it, and its margin rate.
fn sales_of_the_year(read: &FiguresRead) -> SalesOfTheYearShown {
    let rows = (read.sales.iter())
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
            let bound = of_the_year.bound_of_the_cost();
            let margin = turnover.minus(&variable);
            let rate = (margin.euros().divided_by(turnover.euros()).ok())
                .map(|rate| rate.times(&Ratio::from(CENTS)));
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
            Some(SaleOfTheYearRow {
                id: sale.id().to_string(),
                name: sale.name().value().to_string(),
                way: way_key(kind),
                way_shown: way_said(kind).to_string(),
                turnover: euros(&turnover),
                variable_costs: bounded(euros(&variable), bound),
                margin_rate,
                margin_tone,
            })
        })
        .collect();
    SalesOfTheYearShown {
        title: "Par vente".to_string(),
        rows,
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

/// The summary of the first year of the base scenario.
pub async fn read_forecast_summary_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
) -> Result<ShownForecastSummary, ErrorDto>
where
    U: ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>
        + InvestmentReading<Error = E>
        + FinancingReading<Error = E>,
    U: WriteUnit<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + TargetHourlyRateOfTheVenue<Error = E>,
    N: ForecastNeedsReading<Error = E>,
    E: Display,
{
    let read = figures_read(ports).await?;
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
    let mut subtitle = "La premi\u{E8}re ann\u{E9}e, sc\u{E9}nario de base".to_string();
    if incomplete > 0 {
        subtitle.push_str(&format!(
            ", {}",
            counted(incomplete, "co\u{FB}t incomplet", "co\u{FB}ts incomplets")
        ));
    }
    Ok(ShownForecastSummary {
        toolbar: ForecastToolbar {
            title: title_of_the_first_year(&read, "Synth\u{E8}se"),
            subtitle,
        },
        incomplete: incomplete_callout(&read),
        statement: statement(&read, first),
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
    })
}
