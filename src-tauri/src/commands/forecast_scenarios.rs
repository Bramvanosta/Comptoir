//! The operations of the scenarios and the sensitivity of the forecast (CPT-27.24): list the
//! scenarios as the toolbar of `Previsionnel-scenario` names them; read one scenario with what it
//! changes, each change before and after, its comparison with the base on the first year and its
//! inspector; create, rename and delete a scenario, add a change to it and remove one; and read
//! the sensitivity, the base and every sale at 80, 90, 110 and 120 %. Each figure, tone and
//! sentence is written here: an amount to the euro, a difference in the good tone when it is
//! better for the person and in the bad tone when worse, `aucun` when there is none. Each write
//! answers what the screen shows next.

use std::fmt::Display;

use comptoir_forecast::{
    AddScenarioChangeRequest, Bound, Bounds, ChangeBesideTheBase, ChangeOfAScenario, Charge,
    ChargeKind, ChargeReading, Compared, CreateScenarioRequest, FiguresOfTheFirstYear, Financing,
    FinancingKind, FinancingReading, ForecastReading, InTheScenario, Investment, InvestmentReading,
    OfTheMonths, ProductsForTheForecast, RemoveScenarioChangeRequest, RenameScenarioRequest, Sale,
    SaleId, SaleReading, SaleValue, SaleWay, Scenario, ScenarioChange, ScenarioChanges,
    ScenarioComparison, ScenarioId, ScenarioOutcome, ScenarioReading, ScenarioRequest,
    ScenarioValue, ScenarioWritePorts, StaffReading, TargetHourlyRateOfTheVenue, VenueVat,
    add_scenario_change, create_scenario, delete_scenario, list_charges, list_financing,
    list_investments, list_sales, list_scenarios, read_base_figures, read_forecast, read_scenario,
    read_scenario_comparison, read_sensitivity, remove_scenario_change, rename_scenario,
};
use comptoir_forecast::{Product, ResultPorts};
use comptoir_journal::{WriteFailure, WriteUnit};
use comptoir_kernel::{AT_LEAST, Amount, Ratio, Refusal, Sign, shown_amount_to_the_euro};
use uuid::Uuid;

use super::forecast::{
    ForecastOperationPorts, ForecastStores, database, month_name, no_forecast, number, on, percent,
    twelve, typed_percent, way_key,
};
use super::forecast_charges::lower_first;
use super::input::{name_refused, typed_euros, typed_number};
use crate::contract::Ratio as ExactRatio;
use crate::contract::{
    AgainstTheAim, ErrorDto, ExactFigureRow, ExactFigureTable, ExactLowestCash, ExactScenario,
    FigureCell, FigureLine, FigureRow, FigureTable, FigureTone, ForecastToolbar, SaleValueGiven,
    ScenarioCashShown, ScenarioChangeGiven, ScenarioChangeOf, ScenarioChangeRow,
    ScenarioChangesShown, ScenarioInspector, ScenarioLeftShown, ScenarioSaleValue, ScenarioSubject,
    ScenarioTab, ScenarioValueChoice, ScenarioValueTyped, ShownBaseScenario, ShownScenario,
    ShownScenarioChoices, ShownScenarios, ShownSensitivity, WithExact, sentence_of,
};

/// The bound of a figure at most.
const AT_MOST: &str = "au plus";

/// The minus of a figure below zero, as the screens of the forecast write it, the figure after a
/// space that never breaks: `− 681 €`.
const MINUS: &str = "\u{2212}\u{A0}";

/// The plus of a difference above zero, the figure after a space that never breaks: `+ 7 192 €`.
const PLUS: &str = "+\u{A0}";

/// What a difference of a scenario says when there is none, once rounded to the euro.
const NONE: &str = "aucun";

/// A whole, in percent.
const WHOLE_PERCENT: i64 = 100;

// ---------- the figures written ----------

/// An amount rounded to the euro, with the typographic minus below zero: `54 614 €`, `− 681 €`.
fn euros(amount: &Amount) -> String {
    let shown = shown_amount_to_the_euro(amount);
    match shown.strip_prefix('-') {
        Some(rest) => format!("{MINUS}{rest}"),
        None => shown,
    }
}

/// Whether an amount is below zero once rounded to the euro.
fn below_zero(amount: &Amount) -> bool {
    shown_amount_to_the_euro(amount).starts_with('-')
}

/// A figure with its bound before it: `au plus 836 €`.
fn bounded(text: String, bound: Bound) -> String {
    match bound {
        Bound::Exact => text,
        Bound::AtLeast => format!("{AT_LEAST} {text}"),
        Bound::AtMost => format!("{AT_MOST} {text}"),
    }
}

/// The tone of a figure of the base or of a scenario: bad for the cash below zero, warn for a
/// bound, plain otherwise.
fn figure_tone(amount: &Amount, trouble_below_zero: bool, bound: Bound) -> FigureTone {
    if trouble_below_zero && below_zero(amount) {
        FigureTone::Bad
    } else if bound == Bound::Exact {
        FigureTone::Plain
    } else {
        FigureTone::Warn
    }
}

/// Which way of a figure is better for the person: more turnover, what is left and cash; fewer
/// costs and contributions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Better {
    More,
    Less,
}

/// The tone of a change of a value: good when the way it goes is better for the person, bad when
/// worse, muted when it does not move.
fn tone_of_a_move(moved: Sign, better: Better) -> FigureTone {
    match (moved, better) {
        (Sign::Zero, _) => FigureTone::Muted,
        (Sign::Positive, Better::More) | (Sign::Negative, Better::Less) => FigureTone::Good,
        (Sign::Positive, Better::Less) | (Sign::Negative, Better::More) => FigureTone::Bad,
    }
}

/// A difference of a scenario with the base, its sign before it (`− 11 723 €`, `+ 7 192 €`), or
/// `aucun` when it is none once rounded to the euro; its tone good when it is better for the
/// person, bad when worse, muted for none, and warn when a side is a bound, which a difference
/// cannot tell (decisions.md, "An incomplete cost in the forecast").
fn difference_cell(difference: &Amount, better: Better, both_exact: bool) -> FigureCell {
    let size = shown_amount_to_the_euro(&if below_zero(difference) {
        Amount::zero().minus(difference)
    } else {
        difference.clone()
    });
    if size == shown_amount_to_the_euro(&Amount::zero()) {
        return FigureCell {
            text: NONE.to_string(),
            tone: FigureTone::Muted,
        };
    }
    let (sign, moved) = if below_zero(difference) {
        (MINUS, Sign::Negative)
    } else {
        (PLUS, Sign::Positive)
    };
    FigureCell {
        text: format!("{sign}{size}"),
        tone: if both_exact {
            tone_of_a_move(moved, better)
        } else {
            FigureTone::Warn
        },
    }
}

/// A line of the comparison with the base: its label, the base's, the scenario's and their
/// difference.
fn compared_row(
    label: &str,
    figure: &Compared<Amount>,
    bounds: (Bound, Bound),
    better: Better,
    trouble_below_zero: bool,
) -> FigureRow {
    let side = |amount: &Amount, bound: Bound| FigureCell {
        text: bounded(euros(amount), bound),
        tone: figure_tone(amount, trouble_below_zero, bound),
    };
    let both_exact = bounds == (Bound::Exact, Bound::Exact);
    FigureRow {
        label: label.to_string(),
        detail: None,
        cells: vec![
            side(&figure.base, bounds.0),
            side(&figure.scenario, bounds.1),
            difference_cell(&figure.difference(), better, both_exact),
        ],
        total: false,
        figure: false,
    }
}

/// The comparison of a scenario with the base on the first year, as `Comparé à la base` writes it,
/// and the exact values of each row: the base's, the scenario's and their difference.
fn comparison_table(
    name: &str,
    comparison: &ScenarioComparison,
) -> (FigureTable, ExactFigureTable) {
    let bounds = &comparison.bounds;
    let each = |bound: fn(Bounds) -> Bound| (bound(bounds.base), bound(bounds.scenario));
    let exact = (Bound::Exact, Bound::Exact);
    let lowest = Compared {
        base: comparison.lowest_cash.base.amount.clone(),
        scenario: comparison.lowest_cash.scenario.amount.clone(),
    };
    let compared = [
        &comparison.turnover,
        &comparison.variable_costs,
        &comparison.contributions,
        &comparison.left_a_month,
        &lowest,
    ];
    let table = FigureTable {
        title: "Compar\u{E9} \u{E0} la base".to_string(),
        subtitle: "la premi\u{E8}re ann\u{E9}e".to_string(),
        // Named for assistive technology, as the head of Sur 3 ans: the mockup draws it empty.
        head: "Les chiffres".to_string(),
        columns: vec![
            "Base".to_string(),
            name.to_string(),
            "\u{C9}cart".to_string(),
        ],
        rows: vec![
            compared_row(
                "Chiffre d'affaires",
                &comparison.turnover,
                exact,
                Better::More,
                false,
            ),
            compared_row(
                "Co\u{FB}ts variables",
                &comparison.variable_costs,
                each(Bounds::of_the_costs),
                Better::Less,
                false,
            ),
            compared_row(
                "Cotisations",
                &comparison.contributions,
                each(Bounds::of_the_contributions),
                Better::Less,
                false,
            ),
            compared_row(
                "Ce qui te reste, par mois",
                &comparison.left_a_month,
                each(Bounds::of_what_is_left),
                Better::More,
                false,
            ),
            compared_row(
                "Tr\u{E9}sorerie au plus bas",
                &lowest,
                each(Bounds::of_the_cash),
                Better::More,
                true,
            ),
        ],
    };
    let exact = ExactFigureTable {
        rows: (table.rows.iter().zip(compared))
            .map(|(row, figure)| ExactFigureRow {
                label: row.label.clone(),
                cells: [&figure.base, &figure.scenario, &figure.difference()]
                    .into_iter()
                    .map(|amount| ExactRatio::of(amount.euros()))
                    .collect(),
            })
            .collect(),
    };
    (table, exact)
}

// ---------- the scenarios ----------

/// The toolbar of the scenarios and each scenario in the order it was created.
fn scenarios_shown(scenarios: &[Scenario]) -> ShownScenarios {
    let subtitle = match scenarios.len() {
        0 => "Aucun sc\u{E9}nario \u{E0} c\u{F4}t\u{E9} de la base".to_string(),
        1 => "1 sc\u{E9}nario \u{E0} c\u{F4}t\u{E9} de la base".to_string(),
        count => format!("{count} sc\u{E9}narios \u{E0} c\u{F4}t\u{E9} de la base"),
    };
    ShownScenarios {
        toolbar: ForecastToolbar {
            title: "Sc\u{E9}narios".to_string(),
            subtitle,
        },
        scenarios: (scenarios.iter())
            .map(|scenario| ScenarioTab {
                id: scenario.id().to_string(),
                name: scenario.name().value().to_string(),
            })
            .collect(),
    }
}

/// The scenarios of the forecast, refused `no_forecast` before it is started.
async fn scenarios_read<U, E>(unit: &U) -> Result<Vec<Scenario>, ErrorDto>
where
    U: ForecastReading<Error = E> + ScenarioReading<Error = E>,
    E: Display,
{
    if database(read_forecast(unit).await)?.is_none() {
        return Err(no_forecast());
    }
    database(list_scenarios(unit).await)
}

/// The scenarios of the forecast, with the toolbar's title and subtitle.
pub async fn list_scenarios_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
) -> Result<ShownScenarios, ErrorDto>
where
    U: WriteUnit<Error = E> + ForecastReading<Error = E> + ScenarioReading<Error = E>,
    U::Stores: ForecastStores<E>,
    E: Display,
{
    Ok(scenarios_shown(&scenarios_read(ports.unit).await?))
}

// ---------- what a scenario changes ----------

/// The base scenario as the words of the changes read it: its sales, its charges, its investments
/// and its loans and aids, and the names of the products of the channels of the sales.
struct BaseRead {
    sales: Vec<Sale>,
    charges: Vec<Charge>,
    investments: Vec<Investment>,
    financing: Vec<Financing>,
    products: Vec<(Product, String)>,
}

async fn base_read<U, P, E>(unit: &U, products: &P) -> Result<BaseRead, ErrorDto>
where
    U: SaleReading<Error = E>
        + ForecastReading<Error = E>
        + ChargeReading<Error = E>
        + InvestmentReading<Error = E>
        + FinancingReading<Error = E>,
    P: ProductsForTheForecast<Error = E>,
    E: Display,
{
    let sales = database(list_sales(unit).await)?;
    let mut channels = Vec::new();
    for sale in &sales {
        if !channels.contains(&sale.channel_id()) {
            channels.push(sale.channel_id());
        }
    }
    let mut named = Vec::new();
    for channel in channels {
        let sold = database(products.products_of_channel(channel).await)?.unwrap_or_default();
        named.extend(sold.into_iter().map(|one| (one.product, one.name)));
    }
    Ok(BaseRead {
        sales,
        charges: database(list_charges(unit).await)?,
        investments: database(list_investments(unit).await)?,
        financing: database(list_financing(unit).await)?,
        products: named,
    })
}

impl BaseRead {
    fn sale(&self, id: SaleId) -> Option<&Sale> {
        self.sales.iter().find(|sale| sale.id() == id)
    }

    fn product_name(&self, product: Product) -> Option<&str> {
        (self.products.iter())
            .find(|(one, _)| *one == product)
            .map(|(_, name)| name.as_str())
    }

    /// The product of a line of a basket or of a market of a sale, by the identifier of its line.
    fn product_of_the_line(&self, sale: &Sale, line: Uuid) -> Option<Product> {
        match sale.way() {
            SaleWay::VisitorsAndBasket { basket, .. } => (basket.iter())
                .find(|kept| Uuid::from(kept.id) == line)
                .map(|kept| kept.product),
            SaleWay::ByMarket { pieces, .. } => (pieces.iter())
                .find(|kept| Uuid::from(kept.id) == line)
                .map(|kept| kept.product),
            _ => None,
        }
    }
}

/// The sum of the twelve months of a sale.
fn sum_of(months: &OfTheMonths) -> Ratio {
    months
        .iter()
        .fold(Ratio::zero(), |sum, month| sum.plus(month))
}

/// A value a change finds in the base or sets, as a row writes it: `80 %`, `35`, `36`, `3 000 €`,
/// `à donner` for no pay aimed for.
fn value_said(value: &ScenarioValue) -> String {
    match value {
        ScenarioValue::Percentage(ratio) => percent(ratio),
        ScenarioValue::Number(ratio) => number(ratio),
        ScenarioValue::Months(months) => number(&sum_of(months)),
        ScenarioValue::Amount(amount) => euros(amount),
        ScenarioValue::NoAmount => "\u{E0} donner".to_string(),
    }
}

/// How far a value set moves from the base's: up, down or not at all; none for no amount.
fn moved(before: &ScenarioValue, after: &ScenarioValue) -> Option<Sign> {
    let size = |value: &ScenarioValue| match value {
        ScenarioValue::Percentage(ratio) | ScenarioValue::Number(ratio) => Some(ratio.clone()),
        ScenarioValue::Months(months) => Some(sum_of(months)),
        ScenarioValue::Amount(amount) => Some(amount.euros().clone()),
        ScenarioValue::NoAmount => None,
    };
    Some(size(after)?.minus(&size(before)?).sign())
}

/// What a change of a sale is about, said: `montant sur l'année`, `clients par jour en hiver`.
fn sale_value_said(base: &BaseRead, sale: Option<&Sale>, value: &SaleValue) -> String {
    let product = |line: Uuid| {
        sale.and_then(|sale| base.product_of_the_line(sale, line))
            .and_then(|product| base.product_name(product))
            .map_or_else(|| "un produit".to_string(), lower_first)
    };
    match value {
        SaleValue::VisitorsInWinter(_) => "clients par jour en hiver".to_string(),
        SaleValue::VisitorsInSummer(_) => "clients par jour en \u{E9}t\u{E9}".to_string(),
        SaleValue::BasketLine { line, .. } => format!("{} par client", product((*line).into())),
        SaleValue::MarketPieces { line, .. } => {
            format!("{} par march\u{E9}", product((*line).into()))
        }
        SaleValue::Markets(_) => "march\u{E9}s sur l'ann\u{E9}e".to_string(),
        SaleValue::PeopleInWinter(_) => "participants en hiver".to_string(),
        SaleValue::PeopleInSummer(_) => "participants en \u{E9}t\u{E9}".to_string(),
        SaleValue::Dates(_) => "dates sur l'ann\u{E9}e".to_string(),
        SaleValue::Amount(_) => match sale.map(Sale::way) {
            Some(SaleWay::ByMarket { .. }) => "montant par march\u{E9}".to_string(),
            _ => "montant sur l'ann\u{E9}e".to_string(),
        },
    }
}

/// What a change of a charge is about, said by the kind of the charge.
fn charge_value_said(charge: Option<&Charge>) -> String {
    match charge.map(Charge::kind) {
        Some(ChargeKind::EachYear { .. }) => "montant retenu par an".to_string(),
        Some(ChargeKind::Start { .. }) => "montant au d\u{E9}marrage".to_string(),
        _ => "montant retenu par mois".to_string(),
    }
}

/// A row of "Ce qui change": what the change is about, its title and subtitle, the base's value
/// and the one it sets, and its tone. A change whose sale, line, charge, investment or loan is
/// deleted since has nothing in the base and says it has nothing left to change.
fn change_row(base: &BaseRead, beside: &ChangeBesideTheBase) -> ScenarioChangeRow {
    let ChangeOfAScenario { id, change } = &beside.change;
    let (of, object_id, way, title, subtitle, better) = match change {
        ScenarioChange::EverySale { .. } => (
            ScenarioChangeOf::EverySale,
            None,
            None,
            "Toutes les ventes".to_string(),
            "clients, volumes, participants".to_string(),
            Some(Better::More),
        ),
        ScenarioChange::OfASale { sale, value } => {
            let found = base.sale(*sale);
            (
                ScenarioChangeOf::Sale,
                Some(sale.to_string()),
                found.map(|sale| way_key(sale.way().kind())),
                found.map_or_else(
                    || "Vente supprim\u{E9}e".to_string(),
                    |sale| sale.name().value().to_string(),
                ),
                sale_value_said(base, found, value),
                Some(Better::More),
            )
        }
        ScenarioChange::ChargeKept { charge, .. } => {
            let found = (base.charges.iter()).find(|one| one.id() == *charge);
            (
                ScenarioChangeOf::Charge,
                Some(charge.to_string()),
                None,
                found.map_or_else(
                    || "Charge supprim\u{E9}e".to_string(),
                    |one| one.name().value().to_string(),
                ),
                charge_value_said(found),
                Some(Better::Less),
            )
        }
        ScenarioChange::InvestmentKept { investment, .. } => {
            let found = (base.investments.iter()).find(|one| one.id() == *investment);
            (
                ScenarioChangeOf::Investment,
                Some(investment.to_string()),
                None,
                found.map_or_else(
                    || "Investissement supprim\u{E9}".to_string(),
                    |one| one.name().value().to_string(),
                ),
                "montant retenu".to_string(),
                Some(Better::Less),
            )
        }
        ScenarioChange::LoanAmount { loan, .. } => {
            let found = (base.financing.iter()).find(|one| one.id() == *loan);
            (
                ScenarioChangeOf::Loan,
                Some(loan.to_string()),
                None,
                found.map_or_else(
                    || "Pr\u{EA}t supprim\u{E9}".to_string(),
                    |one| one.name().value().to_string(),
                ),
                "montant emprunt\u{E9}".to_string(),
                None,
            )
        }
        ScenarioChange::NetPayAimedFor { .. } => (
            ScenarioChangeOf::NetPayAimedFor,
            None,
            None,
            "R\u{E9}mun\u{E9}ration vis\u{E9}e".to_string(),
            "net par mois".to_string(),
            None,
        ),
    };
    let after = change.value();
    let (subtitle, tone) = match &beside.in_the_base {
        None => (
            format!("{subtitle}, plus rien \u{E0} changer"),
            FigureTone::Muted,
        ),
        Some(before) => {
            let tone = match (moved(before, &after), better) {
                (Some(moved), Some(better)) => tone_of_a_move(moved, better),
                _ => FigureTone::Muted,
            };
            (subtitle, tone)
        }
    };
    ScenarioChangeRow {
        id: id.to_string(),
        of,
        object_id,
        way,
        title,
        subtitle,
        before: beside.in_the_base.as_ref().map(value_said),
        after: value_said(&after),
        tone,
    }
}

/// "Ce qui change": each change in the order it was made.
fn changes_shown(base: &BaseRead, changes: &[ChangeBesideTheBase]) -> ScenarioChangesShown {
    let subtitle = match changes.len() {
        0 => "aucun changement".to_string(),
        1 => "1 changement".to_string(),
        count => format!("{count} changements"),
    };
    ScenarioChangesShown {
        title: CHANGES_TITLE.to_string(),
        subtitle,
        rows: (changes.iter()).map(|one| change_row(base, one)).collect(),
    }
}

/// The title of "Ce qui change".
const CHANGES_TITLE: &str = "Ce qui change";

/// What the cash of a scenario says under its lowest point.
const CASH_OF_A_SCENARIO: &str = "Avec les m\u{EA}mes pr\u{E9}l\u{E8}vements. Le sc\u{E9}nario dit \
                                  combien baisser, ou combien emprunter de plus.";

/// The inspector of a scenario: what it leaves a month against its pay aimed for, and its lowest
/// cash.
fn inspector(
    name: &str,
    figures: &FiguresOfTheFirstYear,
    pay: Option<&Amount>,
    cash_said: &str,
) -> ScenarioInspector {
    let left_bound = figures.bounds.of_what_is_left();
    let cash_bound = figures.bounds.of_the_cash();
    let a_month = &figures.left_a_month;
    let against_the_aim = match (left_bound, pay) {
        (Bound::Exact, Some(pay)) => {
            let short = pay.minus(a_month);
            Some(if short.sign() == Sign::Positive {
                AgainstTheAim {
                    said: format!("{} sous l'objectif", euros(&short)),
                    tone: FigureTone::Bad,
                    aim: format!("objectif {} net", euros(pay)),
                }
            } else {
                AgainstTheAim {
                    said: format!("{} au-dessus", euros(&Amount::zero().minus(&short))),
                    tone: FigureTone::Good,
                    aim: format!("objectif {} net", euros(pay)),
                }
            })
        }
        _ => None,
    };
    let lowest = &figures.lowest_cash;
    let lower = lower_first(name);
    ScenarioInspector {
        left: ScenarioLeftShown {
            title: "Ce qui te reste".to_string(),
            subtitle: format!("par mois, {lower}"),
            value: bounded(euros(a_month), left_bound),
            tone: figure_tone(a_month, false, left_bound),
            against_the_aim,
        },
        cash: ScenarioCashShown {
            title: "La tr\u{E9}sorerie".to_string(),
            subtitle: lower,
            lowest: FigureLine {
                label: format!("Au plus bas, fin {}", month_name(lowest.month)),
                detail: None,
                value: bounded(euros(&lowest.amount), cash_bound),
                tone: figure_tone(&lowest.amount, true, cash_bound),
                total: false,
                part: None,
            },
            text: cash_said.to_string(),
        },
    }
}

fn scenario_refused(refusal: &Refusal<ScenarioOutcome>, typed_name: &str, field: &str) -> ErrorDto {
    let message = sentence_of(&refusal.message);
    match refusal.outcome {
        ScenarioOutcome::InvalidName => name_refused("name", typed_name, &refusal.message),
        ScenarioOutcome::NameTaken => ErrorDto::NameTaken {
            message,
            data: on("name"),
        },
        ScenarioOutcome::InvalidChange => ErrorDto::InvalidChange {
            message,
            data: on(field),
        },
        ScenarioOutcome::NothingToChange => ErrorDto::NothingToChange { message },
        ScenarioOutcome::AlreadyChanged => ErrorDto::AlreadyChanged { message },
        ScenarioOutcome::NoForecast => ErrorDto::NoForecast { message },
        ScenarioOutcome::UnknownScenario => ErrorDto::UnknownScenario { message },
        ScenarioOutcome::UnknownChange => ErrorDto::UnknownChange { message },
    }
}

/// What a read or a write of a scenario did, or its refusal as the typed error.
pub(super) fn scenario_done<T, E: Display>(
    done: Result<Result<T, Refusal<ScenarioOutcome>>, E>,
    typed_name: &str,
    field: &str,
) -> Result<T, ErrorDto> {
    database(done)?.map_err(|refusal| scenario_refused(&refusal, typed_name, field))
}

/// One scenario with what it changes, its comparison with the base and its inspector.
pub async fn read_scenario_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
) -> Result<ShownScenario, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>
        + InvestmentReading<Error = E>
        + FinancingReading<Error = E>
        + ScenarioReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + TargetHourlyRateOfTheVenue<Error = E>,
    E: Display,
{
    Ok(read_scenario_with_exact_inner(ports, id).await?.shown)
}

/// One scenario as `read_scenario_inner` reads it, with the exact values of its comparison, what it
/// leaves a month and its lowest cash beside it (CPT-27.17).
pub async fn read_scenario_with_exact_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
) -> Result<WithExact<ShownScenario, ExactScenario>, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>
        + InvestmentReading<Error = E>
        + FinancingReading<Error = E>
        + ScenarioReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + TargetHourlyRateOfTheVenue<Error = E>,
    E: Display,
{
    let id = ScenarioId::from(id);
    let beside = scenario_done(read_scenario(ports.unit, id).await, "", "")?;
    let result_ports = ResultPorts {
        forecast: ports.unit,
        products: ports.products,
        venue: ports.venue,
    };
    let comparison = scenario_done(read_scenario_comparison(result_ports, id).await, "", "")?;
    let changed = InTheScenario::changed_by(ports.unit, ScenarioChanges::of(&beside.scenario));
    let pay = (database(read_forecast(&changed).await)?)
        .and_then(|forecast| forecast.net_pay_aimed_for().cloned());
    let base = base_read(ports.unit, ports.products).await?;
    let scenarios = database(list_scenarios(ports.unit).await)?;
    let name = beside.scenario.name().value().to_string();
    let figures = FiguresOfTheFirstYear {
        turnover: comparison.turnover.scenario.clone(),
        variable_costs: comparison.variable_costs.scenario.clone(),
        contributions: comparison.contributions.scenario.clone(),
        left_a_month: comparison.left_a_month.scenario.clone(),
        lowest_cash: comparison.lowest_cash.scenario.clone(),
        bounds: comparison.bounds.scenario,
    };
    let (table, exact_table) = comparison_table(&name, &comparison);
    let exact = ExactScenario {
        comparison: exact_table,
        left_a_month: ExactRatio::of(figures.left_a_month.euros()),
        lowest: ExactLowestCash {
            month: figures.lowest_cash.month.to_string(),
            amount: ExactRatio::of(figures.lowest_cash.amount.euros()),
        },
    };
    let shown = ShownScenario {
        id: beside.scenario.id().to_string(),
        scenarios: scenarios_shown(&scenarios),
        changes: changes_shown(&base, &beside.changes),
        comparison: table,
        inspector: inspector(&name, &figures, pay.as_ref(), CASH_OF_A_SCENARIO),
        name,
    };
    Ok(WithExact { shown, exact })
}

// ---------- the base chosen ----------

/// What "Ce qui change" says of the base, which changes nothing.
const THE_BASE_SAID: &str = "La base est ton pr\u{E9}visionnel tel que tu l'as \u{E9}crit\u{202F}: \
                             elle ne change rien. Un sc\u{E9}nario en est une copie avec ce qu'il \
                             change, compar\u{E9}e \u{E0} elle ligne \u{E0} ligne.";

/// What the cash of the base says under its lowest point.
const CASH_OF_THE_BASE: &str = "Avec tes pr\u{E9}l\u{E8}vements. Un sc\u{E9}nario dit combien \
                                baisser, ou combien emprunter de plus.";

/// The base scenario chosen on Scénarios (CPT-27.14): the scenarios of the toolbar, "Ce qui
/// change" without a change and what it says, and the inspector of the base. Refused
/// `no_forecast` before the forecast is started.
pub async fn read_base_scenario_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
) -> Result<ShownBaseScenario, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>
        + InvestmentReading<Error = E>
        + FinancingReading<Error = E>
        + ScenarioReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + TargetHourlyRateOfTheVenue<Error = E>,
    E: Display,
{
    let scenarios = scenarios_read(ports.unit).await?;
    let result_ports = ResultPorts {
        forecast: ports.unit,
        products: ports.products,
        venue: ports.venue,
    };
    let Some(figures) = database(read_base_figures(result_ports).await)? else {
        return Err(no_forecast());
    };
    let pay = (database(read_forecast(ports.unit).await)?)
        .and_then(|forecast| forecast.net_pay_aimed_for().cloned());
    Ok(ShownBaseScenario {
        scenarios: scenarios_shown(&scenarios),
        changes: ScenarioChangesShown {
            title: CHANGES_TITLE.to_string(),
            subtitle: "aucun changement".to_string(),
            rows: Vec::new(),
        },
        said: THE_BASE_SAID.to_string(),
        inspector: inspector("Base", &figures, pay.as_ref(), CASH_OF_THE_BASE),
    })
}

// ---------- what a change can set ----------

/// A value a change can set, said as a row of "Ce qui change" says it, beside its value in the base.
fn choice(
    sale_value: Option<ScenarioSaleValue>,
    line: Option<Uuid>,
    label: String,
    before: &ScenarioValue,
) -> ScenarioValueChoice {
    let typed = match before {
        ScenarioValue::Percentage(_) => ScenarioValueTyped::Percentage,
        ScenarioValue::Number(_) => ScenarioValueTyped::Number,
        ScenarioValue::Months(_) => ScenarioValueTyped::Months,
        ScenarioValue::Amount(_) | ScenarioValue::NoAmount => ScenarioValueTyped::Amount,
    };
    ScenarioValueChoice {
        sale_value,
        line_id: line.map(|line| line.to_string()),
        label,
        before: value_said(before),
        typed,
    }
}

/// The values a change of a sale can set, by its way: the visitors of each season and each line
/// of its basket; the pieces of each product of a market, or its amount, and its markets; the
/// participants of each season and the dates of a gathering; the amount over the year.
fn sale_choices(base: &BaseRead, sale: &Sale) -> Vec<ScenarioValueChoice> {
    let said = |value: &SaleValue| sale_value_said(base, Some(sale), value);
    let number = |ratio: &Ratio| ScenarioValue::Number(ratio.clone());
    let months = |months: &OfTheMonths| ScenarioValue::Months(Box::new(months.clone()));
    match sale.way() {
        SaleWay::VisitorsAndBasket {
            visitors_in_winter,
            visitors_in_summer,
            basket,
        } => [
            choice(
                Some(ScenarioSaleValue::VisitorsInWinter),
                None,
                said(&SaleValue::VisitorsInWinter(visitors_in_winter.clone())),
                &number(visitors_in_winter),
            ),
            choice(
                Some(ScenarioSaleValue::VisitorsInSummer),
                None,
                said(&SaleValue::VisitorsInSummer(visitors_in_summer.clone())),
                &number(visitors_in_summer),
            ),
        ]
        .into_iter()
        .chain(basket.iter().map(|line| {
            choice(
                Some(ScenarioSaleValue::BasketLine),
                Some(line.id.into()),
                said(&SaleValue::BasketLine {
                    line: line.id,
                    quantity: line.quantity.clone(),
                }),
                &number(&line.quantity),
            )
        }))
        .collect(),
        SaleWay::ByMarket {
            pieces,
            one_amount,
            markets,
            ..
        } => {
            let mut values: Vec<ScenarioValueChoice> = match one_amount {
                Some(one) => vec![choice(
                    Some(ScenarioSaleValue::Amount),
                    None,
                    said(&SaleValue::Amount(one.amount.clone())),
                    &ScenarioValue::Amount(one.amount.clone()),
                )],
                None => (pieces.iter())
                    .map(|line| {
                        choice(
                            Some(ScenarioSaleValue::MarketPieces),
                            Some(line.id.into()),
                            said(&SaleValue::MarketPieces {
                                line: line.id,
                                pieces: line.pieces.clone(),
                            }),
                            &number(&line.pieces),
                        )
                    })
                    .collect(),
            };
            values.push(choice(
                Some(ScenarioSaleValue::Markets),
                None,
                said(&SaleValue::Markets(Box::new(markets.clone()))),
                &months(markets),
            ));
            values
        }
        SaleWay::Gathering {
            people_in_winter,
            people_in_summer,
            dates,
            ..
        } => vec![
            choice(
                Some(ScenarioSaleValue::PeopleInWinter),
                None,
                said(&SaleValue::PeopleInWinter(people_in_winter.clone())),
                &number(people_in_winter),
            ),
            choice(
                Some(ScenarioSaleValue::PeopleInSummer),
                None,
                said(&SaleValue::PeopleInSummer(people_in_summer.clone())),
                &number(people_in_summer),
            ),
            choice(
                Some(ScenarioSaleValue::Dates),
                None,
                said(&SaleValue::Dates(Box::new(dates.clone()))),
                &months(dates),
            ),
        ],
        SaleWay::AmountOverTheYear { amount, .. } => vec![choice(
            Some(ScenarioSaleValue::Amount),
            None,
            said(&SaleValue::Amount(amount.clone())),
            &ScenarioValue::Amount(amount.clone()),
        )],
    }
}

/// A subject of one value: a charge, an investment, a loan.
fn one_amount_subject(
    of: ScenarioChangeOf,
    id: impl Display,
    title: &str,
    label: String,
    amount: &Amount,
) -> ScenarioSubject {
    ScenarioSubject {
        of,
        object_id: Some(id.to_string()),
        way: None,
        title: title.to_string(),
        values: vec![choice(
            None,
            None,
            label,
            &ScenarioValue::Amount(amount.clone()),
        )],
    }
}

/// What a change of a scenario can set (CPT-27.14), as "Ajouter un changement" offers it: every
/// sale by a percentage, each sale and its values, each charge with an amount (a share of sales
/// has none), each investment, each loan (an aid has no amount a scenario changes) and the pay
/// aimed for, each value beside its value in the base. Refused `no_forecast` before the forecast
/// is started.
pub async fn list_scenario_choices_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
) -> Result<ShownScenarioChoices, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + InvestmentReading<Error = E>
        + FinancingReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    E: Display,
{
    let Some(forecast) = database(read_forecast(ports.unit).await)? else {
        return Err(no_forecast());
    };
    let base = base_read(ports.unit, ports.products).await?;
    let mut subjects = vec![ScenarioSubject {
        of: ScenarioChangeOf::EverySale,
        object_id: None,
        way: None,
        title: "Toutes les ventes".to_string(),
        values: vec![choice(
            None,
            None,
            "clients, volumes, participants".to_string(),
            &ScenarioValue::Percentage(Ratio::from(WHOLE_PERCENT)),
        )],
    }];
    subjects.extend(base.sales.iter().map(|sale| ScenarioSubject {
        of: ScenarioChangeOf::Sale,
        object_id: Some(sale.id().to_string()),
        way: Some(way_key(sale.way().kind())),
        title: sale.name().value().to_string(),
        values: sale_choices(&base, sale),
    }));
    for charge in &base.charges {
        let amount = match charge.kind() {
            ChargeKind::EachMonth { estimate, .. } | ChargeKind::EachYear { estimate, .. } => {
                &estimate.kept
            }
            ChargeKind::Start { amount, .. } => amount,
            ChargeKind::ShareOfSales { .. } => continue,
        };
        subjects.push(one_amount_subject(
            ScenarioChangeOf::Charge,
            charge.id(),
            charge.name().value(),
            charge_value_said(Some(charge)),
            amount,
        ));
    }
    subjects.extend(base.investments.iter().map(|investment| {
        one_amount_subject(
            ScenarioChangeOf::Investment,
            investment.id(),
            investment.name().value(),
            "montant retenu".to_string(),
            &investment.estimate().kept,
        )
    }));
    for financing in &base.financing {
        if let FinancingKind::Loan { amount, .. } = financing.kind() {
            subjects.push(one_amount_subject(
                ScenarioChangeOf::Loan,
                financing.id(),
                financing.name().value(),
                "montant emprunt\u{E9}".to_string(),
                amount,
            ));
        }
    }
    let pay = forecast
        .net_pay_aimed_for()
        .map_or(ScenarioValue::NoAmount, |pay| {
            ScenarioValue::Amount(pay.clone())
        });
    subjects.push(ScenarioSubject {
        of: ScenarioChangeOf::NetPayAimedFor,
        object_id: None,
        way: None,
        title: "R\u{E9}mun\u{E9}ration vis\u{E9}e".to_string(),
        values: vec![choice(None, None, "net par mois".to_string(), &pay)],
    });
    Ok(ShownScenarioChoices { subjects })
}

/// Creates a scenario of the name typed, without a change, and answers it.
pub async fn create_scenario_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    name: String,
) -> Result<ShownScenario, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>
        + InvestmentReading<Error = E>
        + FinancingReading<Error = E>
        + ScenarioReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + TargetHourlyRateOfTheVenue<Error = E>,
    E: Display,
{
    let request = CreateScenarioRequest {
        id: ports.ids.new_id().into(),
        name: name.clone(),
        actor: ports.actor.clone(),
    };
    let writes = ScenarioWritePorts { writes: ports.unit };
    let done: Result<_, WriteFailure<E>> = create_scenario(writes, request).await;
    let scenario = scenario_done(done, &name, "")?;
    read_scenario_inner(ports, scenario.id().into()).await
}

/// Renames a scenario as typed, and answers it.
pub async fn rename_scenario_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
    name: String,
) -> Result<ShownScenario, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>
        + InvestmentReading<Error = E>
        + FinancingReading<Error = E>
        + ScenarioReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + TargetHourlyRateOfTheVenue<Error = E>,
    E: Display,
{
    let request = RenameScenarioRequest {
        id: id.into(),
        name: name.clone(),
        actor: ports.actor.clone(),
    };
    let writes = ScenarioWritePorts { writes: ports.unit };
    scenario_done(rename_scenario(writes, request).await, &name, "")?;
    read_scenario_inner(ports, id).await
}

/// Deletes a scenario with its changes at once, undone from its banner or from Activité, and
/// answers the scenarios listed again.
pub async fn delete_scenario_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
) -> Result<ShownScenarios, ErrorDto>
where
    U: WriteUnit<Error = E> + ForecastReading<Error = E> + ScenarioReading<Error = E>,
    U::Stores: ForecastStores<E>,
    E: Display,
{
    let request = ScenarioRequest {
        id: id.into(),
        actor: ports.actor.clone(),
    };
    let writes = ScenarioWritePorts { writes: ports.unit };
    scenario_done(delete_scenario(writes, request).await, "", "")?;
    list_scenarios_inner(ports).await
}

/// The field a value typed is on, as the wire names it.
fn field_of(change: &ScenarioChangeGiven) -> &'static str {
    match change {
        ScenarioChangeGiven::EverySale(_) => "percentage",
        ScenarioChangeGiven::Sale(sale) => match sale.value {
            SaleValueGiven::VisitorsInWinter(_)
            | SaleValueGiven::VisitorsInSummer(_)
            | SaleValueGiven::BasketLine(_)
            | SaleValueGiven::MarketPieces(_)
            | SaleValueGiven::PeopleInWinter(_)
            | SaleValueGiven::PeopleInSummer(_) => "number",
            SaleValueGiven::Markets(_) | SaleValueGiven::Dates(_) => "months",
            SaleValueGiven::Amount(_) => "amount",
        },
        ScenarioChangeGiven::Charge(_)
        | ScenarioChangeGiven::Investment(_)
        | ScenarioChangeGiven::Loan(_)
        | ScenarioChangeGiven::NetPayAimedFor(_) => "amount",
    }
}

/// What a change typed sets, read as the core reads it: a percentage, a number, twelve months or
/// an amount.
fn change_of(given: ScenarioChangeGiven) -> Result<ScenarioChange, ErrorDto> {
    Ok(match given {
        ScenarioChangeGiven::EverySale(every) => ScenarioChange::EverySale {
            percentage: typed_percent("percentage", &every.percentage)?,
        },
        ScenarioChangeGiven::Sale(sale) => {
            let months = |texts: &[String]| -> Result<Box<OfTheMonths>, ErrorDto> {
                Ok(Box::new(twelve("months", texts, typed_number)?))
            };
            let value = match sale.value {
                SaleValueGiven::VisitorsInWinter(given) => {
                    SaleValue::VisitorsInWinter(typed_number("number", &given.number)?)
                }
                SaleValueGiven::VisitorsInSummer(given) => {
                    SaleValue::VisitorsInSummer(typed_number("number", &given.number)?)
                }
                SaleValueGiven::BasketLine(given) => SaleValue::BasketLine {
                    line: given.line_id.into(),
                    quantity: typed_number("number", &given.number)?,
                },
                SaleValueGiven::MarketPieces(given) => SaleValue::MarketPieces {
                    line: given.line_id.into(),
                    pieces: typed_number("number", &given.number)?,
                },
                SaleValueGiven::Markets(given) => SaleValue::Markets(months(&given.months)?),
                SaleValueGiven::PeopleInWinter(given) => {
                    SaleValue::PeopleInWinter(typed_number("number", &given.number)?)
                }
                SaleValueGiven::PeopleInSummer(given) => {
                    SaleValue::PeopleInSummer(typed_number("number", &given.number)?)
                }
                SaleValueGiven::Dates(given) => SaleValue::Dates(months(&given.months)?),
                SaleValueGiven::Amount(given) => {
                    SaleValue::Amount(typed_euros("amount", &given.amount)?)
                }
            };
            ScenarioChange::OfASale {
                sale: sale.sale_id.into(),
                value,
            }
        }
        ScenarioChangeGiven::Charge(given) => ScenarioChange::ChargeKept {
            charge: given.id.into(),
            kept: typed_euros("amount", &given.amount)?,
        },
        ScenarioChangeGiven::Investment(given) => ScenarioChange::InvestmentKept {
            investment: given.id.into(),
            kept: typed_euros("amount", &given.amount)?,
        },
        ScenarioChangeGiven::Loan(given) => ScenarioChange::LoanAmount {
            loan: given.id.into(),
            amount: typed_euros("amount", &given.amount)?,
        },
        ScenarioChangeGiven::NetPayAimedFor(given) => ScenarioChange::NetPayAimedFor {
            pay: typed_euros("amount", &given.amount)?,
        },
    })
}

/// Adds a change as typed to a scenario, after its others, and answers the scenario.
pub async fn add_scenario_change_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    scenario_id: Uuid,
    change: ScenarioChangeGiven,
) -> Result<ShownScenario, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>
        + InvestmentReading<Error = E>
        + FinancingReading<Error = E>
        + ScenarioReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + TargetHourlyRateOfTheVenue<Error = E>,
    E: Display,
{
    let field = field_of(&change);
    let request = AddScenarioChangeRequest {
        scenario: scenario_id.into(),
        change: ChangeOfAScenario {
            id: ports.ids.new_id().into(),
            change: change_of(change)?,
        },
        actor: ports.actor.clone(),
    };
    let writes = ScenarioWritePorts { writes: ports.unit };
    scenario_done(add_scenario_change(writes, request).await, "", field)?;
    read_scenario_inner(ports, scenario_id).await
}

/// Removes a change of a scenario at once, undone from its banner or from Activité, and answers
/// the scenario.
pub async fn remove_scenario_change_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    scenario_id: Uuid,
    change_id: Uuid,
) -> Result<ShownScenario, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>
        + InvestmentReading<Error = E>
        + FinancingReading<Error = E>
        + ScenarioReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + TargetHourlyRateOfTheVenue<Error = E>,
    E: Display,
{
    let request = RemoveScenarioChangeRequest {
        scenario: scenario_id.into(),
        change: change_id.into(),
        actor: ports.actor.clone(),
    };
    let writes = ScenarioWritePorts { writes: ports.unit };
    scenario_done(remove_scenario_change(writes, request).await, "", "")?;
    read_scenario_inner(ports, scenario_id).await
}

// ---------- the sensitivity ----------

/// The exact values of a row of the sensitivity, by its label.
fn exact_sensitivity_row(row: &FigureRow, figures: &FiguresOfTheFirstYear) -> ExactFigureRow {
    ExactFigureRow {
        label: row.label.clone(),
        cells: [
            &figures.turnover,
            &figures.left_a_month,
            &figures.lowest_cash.amount,
        ]
        .into_iter()
        .map(|amount| ExactRatio::of(amount.euros()))
        .collect(),
    }
}

/// A row of the sensitivity: its label, and the turnover, what is left a month and the lowest cash
/// of its first year.
fn sensitivity_row(label: String, figures: &FiguresOfTheFirstYear, total: bool) -> FigureRow {
    let bounds = figures.bounds;
    let cell = |amount: &Amount, trouble: bool, bound: Bound| FigureCell {
        text: bounded(euros(amount), bound),
        tone: figure_tone(amount, trouble, bound),
    };
    FigureRow {
        label,
        detail: None,
        cells: vec![
            cell(&figures.turnover, false, Bound::Exact),
            cell(&figures.left_a_month, false, bounds.of_what_is_left()),
            cell(&figures.lowest_cash.amount, true, bounds.of_the_cash()),
        ],
        total,
        figure: false,
    }
}

/// How far sales at a percentage are from the base, said: `− 20 %`, `+ 10 %`.
pub(super) fn varied_said(percentage: &Ratio) -> String {
    let apart = percentage.minus(&Ratio::from(WHOLE_PERCENT));
    match apart.sign() {
        Sign::Negative => format!("{MINUS}{}", percent(&Ratio::zero().minus(&apart))),
        _ => format!("{PLUS}{}", percent(&apart)),
    }
}

/// What the sensitivity says under its table, on the screen and in the dossier.
pub(super) const SENSITIVITY_SAID: &str = "Clients, volumes, participants et montants varient \
                                           ensemble\u{202F}; les charges restent les m\u{EA}mes.";

/// What the pay and the cash become when the sales vary: the base, then every sale at 80, 90, 110
/// and 120 %, in the order of their percentages, the base among them.
pub async fn read_sensitivity_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
) -> Result<ShownSensitivity, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>
        + InvestmentReading<Error = E>
        + FinancingReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + TargetHourlyRateOfTheVenue<Error = E>,
    E: Display,
{
    Ok(read_sensitivity_with_exact_inner(ports).await?.shown)
}

/// The sensitivity as `read_sensitivity_inner` reads it, with the exact value of each cell of its
/// table beside it (CPT-27.17).
pub async fn read_sensitivity_with_exact_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
) -> Result<WithExact<ShownSensitivity, ExactFigureTable>, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>
        + InvestmentReading<Error = E>
        + FinancingReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + TargetHourlyRateOfTheVenue<Error = E>,
    E: Display,
{
    let result_ports = ResultPorts {
        forecast: ports.unit,
        products: ports.products,
        venue: ports.venue,
    };
    let Some(sensitivity) = database(read_sensitivity(result_ports).await)? else {
        return Err(no_forecast());
    };
    let whole = Ratio::from(WHOLE_PERCENT);
    let mut written = Vec::new();
    let mut base_written = false;
    for sales_at in &sensitivity.sales_at {
        if !base_written && sales_at.percentage.minus(&whole).sign() == Sign::Positive {
            written.push(("Base".to_string(), &sensitivity.base, true));
            base_written = true;
        }
        written.push((varied_said(&sales_at.percentage), &sales_at.figures, false));
    }
    if !base_written {
        written.push(("Base".to_string(), &sensitivity.base, true));
    }
    let rows: Vec<FigureRow> = (written.iter())
        .map(|(label, figures, total)| sensitivity_row(label.clone(), figures, *total))
        .collect();
    let exact = ExactFigureTable {
        rows: (rows.iter().zip(&written))
            .map(|(row, (_, figures, _))| exact_sensitivity_row(row, figures))
            .collect(),
    };
    let shown = ShownSensitivity {
        table: FigureTable {
            title: "Si les ventes varient".to_string(),
            subtitle: "la premi\u{E8}re ann\u{E9}e".to_string(),
            head: "Ventes".to_string(),
            columns: vec![
                "Chiffre d'affaires".to_string(),
                "R\u{E9}mun\u{E9}ration par mois".to_string(),
                "Tr\u{E9}sorerie au plus bas".to_string(),
            ],
            rows,
        },
        text: SENSITIVITY_SAID.to_string(),
    };
    Ok(WithExact { shown, exact })
}

/// The Tauri commands of the scenarios and the sensitivity, each its operation on the forecast of
/// the application read with Purchasing, Recipes and the venue.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{
        ErrorDto, ScenarioChangeGiven, ShownBaseScenario, ShownScenario, ShownScenarioChoices,
        ShownScenarios, ShownSensitivity,
    };
    use crate::forecast::ForecastOfTheStation;
    use crate::purchasing::Purchasing;
    use crate::recipes::Recipes;
    use crate::venue::VenueSettings;

    /// The scenarios of the forecast.
    #[tauri::command]
    #[specta::specta]
    pub async fn list_scenarios(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
    ) -> Result<ShownScenarios, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::list_scenarios_inner(&ports).await
        })
    }

    /// Creates a scenario.
    #[tauri::command]
    #[specta::specta]
    pub async fn create_scenario(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        name: String,
    ) -> Result<ShownScenario, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::create_scenario_inner(&ports, name).await
        })
    }

    /// Renames a scenario.
    #[tauri::command]
    #[specta::specta]
    pub async fn rename_scenario(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        id: Uuid,
        name: String,
    ) -> Result<ShownScenario, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::rename_scenario_inner(&ports, id, name).await
        })
    }

    /// Deletes a scenario.
    #[tauri::command]
    #[specta::specta]
    pub async fn delete_scenario(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        id: Uuid,
    ) -> Result<ShownScenarios, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::delete_scenario_inner(&ports, id).await
        })
    }

    /// Adds a change to a scenario.
    #[tauri::command]
    #[specta::specta]
    pub async fn add_scenario_change(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        scenario_id: Uuid,
        change: ScenarioChangeGiven,
    ) -> Result<ShownScenario, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::add_scenario_change_inner(&ports, scenario_id, change).await
        })
    }

    /// Removes a change of a scenario.
    #[tauri::command]
    #[specta::specta]
    pub async fn remove_scenario_change(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        scenario_id: Uuid,
        change_id: Uuid,
    ) -> Result<ShownScenario, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::remove_scenario_change_inner(&ports, scenario_id, change_id).await
        })
    }

    /// One scenario.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_scenario(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        id: Uuid,
    ) -> Result<ShownScenario, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::read_scenario_inner(&ports, id).await
        })
    }

    /// The base scenario as Scénarios shows it chosen.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_base_scenario(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
    ) -> Result<ShownBaseScenario, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::read_base_scenario_inner(&ports).await
        })
    }

    /// What a change of a scenario can set, each value beside its value in the base.
    #[tauri::command]
    #[specta::specta]
    pub async fn list_scenario_choices(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
    ) -> Result<ShownScenarioChoices, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::list_scenario_choices_inner(&ports).await
        })
    }

    /// The sensitivity of the base scenario.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_sensitivity(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
    ) -> Result<ShownSensitivity, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::read_sensitivity_inner(&ports).await
        })
    }
}
