//! The result of the forecast of the example data against the fourth part of `reference-cases.md`
//! read by its parser (CPT-27.6 AC1 and AC4): every month of the first year and the year, line by
//! line as "The result of the first year" writes it, then the three years as "Years 2 and 3" writes
//! them, each figure computed exact by the use case and compared rounded to the decimals the file
//! writes; and the cash plan and the financing plan as "The loans and the cash plan of the first
//! year" and "Years 2 and 3" write them (CPT-27.7 AC1 to AC3 and AC5); and the first year of the
//! base, of each scenario of the set and of the sensitivity as "Scenarios, the sensitivity and an
//! incomplete cost" writes them (CPT-27.8 AC2 and AC3), and the base with "Commandes de fêtes"
//! added, each figure with the bound the case writes, the sale month by month and the cost rate of
//! an amount on Commande (CPT-27.9 AC2 and AC3). Every figure is an example of a fictional tea
//! room.

mod support;

use std::sync::Arc;

use comptoir_example_data::{ForecastCase, ForecastValue, forecast_cases};
use comptoir_forecast::Bound;
use comptoir_forecast::testing::InMemoryForecast;
use comptoir_forecast::{
    CashFlows, CashPlan, InTheScenario, Month, ResultFigures, ResultOfTheYears, ResultPorts,
    SENSITIVITY_PERCENTAGES, SaleUnitPorts, SalesOfTheYearPorts, ScenarioChanges, read_cash_plan,
    read_result_of_the_years, read_sale_unit, read_sales_of_the_year,
};
use comptoir_journal::ChangeRecorder;
use comptoir_journal::testing::InMemoryWriteUnit;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, at_once};
use comptoir_kernel::{Amount, Ratio};
use support::{
    fetes, the_charges_of_the_set, the_charges_with_the_card_on_fetes, the_financing_of_the_set,
    the_forecast_of_the_set, the_investments_of_the_set, the_products_of_the_set,
    the_sales_of_the_set, the_sales_with_fetes, the_scenarios_of_the_set, the_staff_of_the_set,
    the_venue_of_the_set,
};

/// The time of the unit of these cases.
const NOW: &str = "2026-12-22T09:00:00Z";

/// The forecast of the set in a unit of the store in memory.
fn the_forecast_in_a_unit() -> InMemoryWriteUnit<InMemoryForecast> {
    a_unit_holding(the_sales_of_the_set(), the_charges_of_the_set())
}

/// The forecast of the set with "Commandes de fêtes", the card taken on it too, in a unit.
fn the_forecast_with_fetes_in_a_unit() -> InMemoryWriteUnit<InMemoryForecast> {
    a_unit_holding(the_sales_with_fetes(), the_charges_with_the_card_on_fetes())
}

fn a_unit_holding(
    sales: Vec<comptoir_forecast::Sale>,
    charges: Vec<comptoir_forecast::Charge>,
) -> InMemoryWriteUnit<InMemoryForecast> {
    let store = InMemoryForecast::holding(the_forecast_of_the_set())
        .with_sales(sales)
        .with_charges(charges)
        .with_staff(the_staff_of_the_set())
        .with_investments(the_investments_of_the_set())
        .with_financing(the_financing_of_the_set())
        .with_scenarios(the_scenarios_of_the_set());
    let recorder = ChangeRecorder::new(
        Arc::new(FixedClock::at(time(NOW))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    );
    store.unit(recorder)
}

/// The result of the forecast of the set, read through its use case.
fn the_result() -> ResultOfTheYears {
    let unit = the_forecast_in_a_unit();
    let ports = ResultPorts {
        forecast: &unit,
        products: &the_products_of_the_set(),
        venue: &the_venue_of_the_set(),
    };
    at_once(read_result_of_the_years(ports))
        .unwrap_or_else(|e| panic!("the result: {e}"))
        .unwrap_or_else(|| panic!("the forecast is started"))
}

/// The cash plan of the forecast of the set, read through its use case.
fn the_cash_plan() -> CashPlan {
    let unit = the_forecast_in_a_unit();
    let ports = ResultPorts {
        forecast: &unit,
        products: &the_products_of_the_set(),
        venue: &the_venue_of_the_set(),
    };
    at_once(read_cash_plan(ports))
        .unwrap_or_else(|e| panic!("the cash plan: {e}"))
        .unwrap_or_else(|| panic!("the forecast is started"))
}

fn the_case(name: &str) -> ForecastCase {
    forecast_cases()
        .into_iter()
        .find(|case| case.name == name)
        .unwrap_or_else(|| panic!("the reference cases hold {name}"))
}

/// Whether what the file writes is the figure computed, rounded to the decimals it writes.
fn writes(written: &ForecastValue, computed: &Ratio) -> bool {
    written
        .figure()
        .is_some_and(|figure| figure.is_written_from(computed))
}

/// The figures of a period as the columns of the reference cases name them.
fn columns(figures: &ResultFigures) -> Vec<(&'static str, Amount)> {
    vec![
        ("Turnover", figures.turnover.clone()),
        ("Material", figures.material.clone()),
        ("Channel fees", figures.channel_fees()),
        ("Variable costs", figures.variable_costs()),
        ("Margin", figures.margin()),
        ("Charges", figures.charges.clone()),
        ("Staff", figures.staff.clone()),
        ("Start", figures.start.clone()),
        ("Depreciation", figures.depreciation.clone()),
        ("Interest", figures.interest.clone()),
        ("Result", figures.result_before_contributions()),
        ("Contributions", figures.contributions.clone()),
        ("Left", figures.left()),
    ]
}

/// AC1: each month of the first year, from January to December 2027, is the line the reference
/// cases write: its turnover, its material, its channel fees, its margin, its charges, its staff,
/// its start, its depreciation, its interest, its result, its contributions and what it leaves.
#[test]
fn each_month_of_the_first_year_is_the_reference_case() {
    let result = the_result();
    let case = the_case("The result of the first year");
    let table = case
        .table("Month")
        .unwrap_or_else(|| panic!("the case holds the months"));

    assert_eq!(table.rows.len(), 12);
    let mut differing = Vec::new();
    for row in &table.rows {
        let written = (row.first())
            .and_then(ForecastValue::month)
            .unwrap_or_else(|| panic!("a line of a month"));
        let month =
            Month::of(written.year, written.month).unwrap_or_else(|| panic!("a month of the set"));
        let figures = result
            .month(month)
            .unwrap_or_else(|| panic!("the result has {month}"));
        for (column, computed) in columns(figures) {
            let Some(cell) = table.cell(row, column) else {
                continue;
            };
            if !writes(cell, computed.euros()) {
                differing.push(format!("{month} {column}: {computed:?}"));
            }
        }
    }
    assert!(differing.is_empty(), "{differing:#?}");
}

/// AC1: the first year is the figures the reference cases write: 54 613,90 € of turnover,
/// 9 503,16 € of variable costs, 45 110,74 € of margin, a result of 25 303,68 €, 7 099,81 € of
/// contributions, 18 203,87 € left, 1 516,99 € a month, 283,01 € under the pay aimed for and
/// 13,19 € an hour.
#[test]
fn the_first_year_is_the_reference_case() {
    let result = the_result();
    let case = the_case("The result of the first year");
    let first = result
        .year(0)
        .unwrap_or_else(|| panic!("the result has its first year"));
    let lacking = || panic!("the result says it");

    let computed = [
        ("Turnover", first.turnover.clone()),
        ("Material, packaging and energy", first.material.clone()),
        ("Flat amounts", first.flat_amounts.clone()),
        ("Placement", first.placement.clone()),
        ("Shares of sales", first.shares()),
        ("Channel fees", first.channel_fees()),
        ("Variable costs", first.variable_costs()),
        ("Margin on variable costs", first.margin()),
        ("Charges of each month and each year", first.charges.clone()),
        ("Staff", first.staff.clone()),
        ("Start", first.start.clone()),
        ("Depreciation", first.depreciation.clone()),
        ("Interest", first.interest.clone()),
        ("Result", first.result_before_contributions()),
        ("Contributions", first.contributions.clone()),
        ("Left", first.left()),
        (
            "Left a month",
            result.left_a_month(0).unwrap_or_else(lacking),
        ),
        (
            "Under the pay aimed for",
            result.short_of_the_pay(0).unwrap_or_else(lacking),
        ),
        (
            "Left an hour",
            result.left_an_hour(0).unwrap_or_else(lacking),
        ),
    ];

    let mut differing = Vec::new();
    for (label, amount) in &computed {
        let written = case
            .figure(label)
            .unwrap_or_else(|| panic!("the case writes {label}"));
        if !writes(written, amount.euros()) {
            differing.push(format!("{label}: {amount:?}"));
        }
    }
    let rate = first
        .margin_rate()
        .unwrap_or_else(|| panic!("the first year sells"));
    let written_rate = case
        .figure("Margin rate")
        .unwrap_or_else(|| panic!("the case writes the margin rate"));
    if !writes(written_rate, &rate) {
        differing.push(format!("Margin rate: {rate:?}"));
    }
    assert!(differing.is_empty(), "{differing:#?}");
}

/// AC4: the three years side by side are the lines the reference cases write: the turnover, the
/// variable costs, the margin, the charges, the staff, the depreciation, the interest, the result,
/// the contributions and what each leaves.
#[test]
fn the_three_years_are_the_reference_case() {
    let result = the_result();
    let case = the_case("Years 2 and 3");
    let table = case
        .table("Year")
        .unwrap_or_else(|| panic!("the case holds the years"));

    assert_eq!(table.rows.len(), 3);
    let mut differing = Vec::new();
    for (year, row) in table.rows.iter().enumerate() {
        let figures = result
            .year(year)
            .unwrap_or_else(|| panic!("the result has the year {year}"));
        for (column, computed) in columns(figures) {
            let Some(cell) = table.cell(row, column) else {
                continue;
            };
            if !writes(cell, computed.euros()) {
                differing.push(format!("year {year} {column}: {computed:?}"));
            }
        }
    }
    assert!(differing.is_empty(), "{differing:#?}");
}

/// The break-even of the first year is the one the reference cases write, without pay and with the
/// pay aimed for, the month each is reached or none, and what the turnover lacks.
#[test]
fn the_break_even_is_the_reference_case() {
    let result = the_result();
    let case = the_case("The result of the first year");
    let written = |label: &str| {
        case.figure(label)
            .unwrap_or_else(|| panic!("the case writes {label}"))
    };
    let month_written = |label: &str| {
        written(label)
            .month()
            .and_then(|month| Month::of(month.year, month.month))
    };
    let without = result
        .break_even_without_pay()
        .unwrap_or_else(|| panic!("the first year breaks even"));
    let with = result
        .break_even_with_pay()
        .unwrap_or_else(|| panic!("the first year breaks even"));

    assert!(writes(
        written("Break-even without pay"),
        without.turnover.euros()
    ));
    assert_eq!(
        without.reached.as_ref().map(|(month, _)| *month),
        month_written("Reached without pay")
    );
    assert!(writes(
        written("Break-even with pay"),
        with.turnover.euros()
    ));
    assert_eq!(written("Reached with pay").text(), Some("none"));
    assert_eq!(with.reached, None);
    let missing = with
        .missing
        .unwrap_or_else(|| panic!("the turnover lacks some"));
    assert!(writes(
        written("Missing to the break-even with pay"),
        missing.euros()
    ));
}

/// The flows of a month of the cash plan as the columns of the reference cases name them.
fn cash_columns(flows: &CashFlows) -> Vec<(&'static str, Amount)> {
    vec![
        ("Start", flows.start.clone()),
        ("Aid", flows.aids.clone()),
        ("Sales", flows.sales.clone()),
        ("Variable costs", flows.variable_costs.clone()),
        ("Staff", flows.staff.clone()),
        ("Charges", flows.charges.clone()),
        ("Contributions", flows.contributions.clone()),
        ("Interest", flows.interest.clone()),
        ("Capital", flows.capital.clone()),
        ("Drawings", flows.drawings.clone()),
        ("Flow", flows.flow()),
    ]
}

/// A month the reference cases write, as the core names it.
fn month_written(value: Option<&ForecastValue>) -> Option<Month> {
    let written = value?.month()?;
    Month::of(written.year, written.month)
}

/// CPT-27.7 AC1 and AC5: each month of the first year's cash plan is the line the reference cases
/// write, what comes in and goes out and the account at its end; the start, the lowest and the
/// highest month and the end of the year are the figures they write.
#[test]
fn each_month_of_the_first_year_s_cash_plan_is_the_reference_case() {
    let plan = the_cash_plan();
    let case = the_case("The loans and the cash plan of the first year");
    let table = case
        .table("Month")
        .unwrap_or_else(|| panic!("the case holds the cash plan"));

    assert_eq!(table.rows.len(), 12);
    let mut differing = Vec::new();
    for row in &table.rows {
        let month = month_written(row.first()).unwrap_or_else(|| panic!("a line of a month"));
        let of_the_plan = plan
            .month(month)
            .unwrap_or_else(|| panic!("the cash plan has {month}"));
        let mut computed = cash_columns(&of_the_plan.flows);
        computed.push(("End", of_the_plan.end.clone()));
        for (column, amount) in computed {
            let cell = table
                .cell(row, column)
                .unwrap_or_else(|| panic!("the case writes {column}"));
            if !writes(cell, amount.euros()) {
                differing.push(format!("{month} {column}: {amount:?}"));
            }
        }
    }
    let figure = |label: &str| {
        case.figure(label)
            .unwrap_or_else(|| panic!("the case writes {label}"))
    };
    let (lowest, highest) = (plan.lowest(0), plan.highest(0));
    let lacking = || panic!("the first year has its months");
    let first = plan.months.first().unwrap_or_else(lacking);
    let end = (plan.end_of_the_year(0)).unwrap_or_else(|| panic!("the first year ends"));
    for (label, amount) in [
        ("Start", &first.flows.start),
        ("Lowest", &lowest.unwrap_or_else(lacking).end),
        ("Highest", &highest.unwrap_or_else(lacking).end),
        ("End of the year", end),
    ] {
        if !writes(figure(label), amount.euros()) {
            differing.push(format!("{label}: {amount:?}"));
        }
    }
    assert!(differing.is_empty(), "{differing:#?}");
    assert_eq!(
        lowest.map(|month| month.month),
        month_written(Some(figure("Lowest month")))
    );
    assert_eq!(
        highest.map(|month| month.month),
        month_written(Some(figure("Highest month")))
    );
}

/// CPT-27.7 AC3: the financing plan of each year is the table the reference cases write, its
/// needs, its resources and the change of the cash.
#[test]
fn the_financing_plan_is_the_reference_case() {
    let plan = the_cash_plan();
    let case = the_case("The loans and the cash plan of the first year");
    let table = case
        .table("Financing plan")
        .unwrap_or_else(|| panic!("the case holds the financing plan"));

    let mut differing = Vec::new();
    for (year, column) in ["Year 1", "Year 2", "Year 3"].into_iter().enumerate() {
        let of_the_year = &plan.financing_plan[year];
        for (label, amount) in [
            ("Investments", of_the_year.investments.clone()),
            ("Deposit and stock", of_the_year.deposit_and_stock.clone()),
            ("Capital repaid", of_the_year.capital_repaid.clone()),
            ("Drawings", of_the_year.drawings.clone()),
            ("Needs", of_the_year.needs()),
            ("Own contribution", of_the_year.own_contribution.clone()),
            ("Loans", of_the_year.loans.clone()),
            ("Aids", of_the_year.aids.clone()),
            (
                "Self-financing capacity",
                of_the_year.self_financing_capacity.clone(),
            ),
            ("Resources", of_the_year.resources()),
            ("Change of the cash", of_the_year.change_of_the_cash()),
        ] {
            let row = (table.rows_of(label).first().copied())
                .unwrap_or_else(|| panic!("the financing plan writes {label}"));
            let cell = table
                .cell(row, column)
                .unwrap_or_else(|| panic!("the financing plan has {column}"));
            if !writes(cell, amount.euros()) {
                differing.push(format!("{column} {label}: {amount:?}"));
            }
        }
    }
    assert!(differing.is_empty(), "{differing:#?}");
}

/// CPT-27.7 AC2: the cash plan of each of the three years has the lowest month, its account then
/// and the end the reference cases write.
#[test]
fn the_cash_of_the_three_years_is_the_reference_case() {
    let plan = the_cash_plan();
    let case = the_case("Years 2 and 3");
    let table = case
        .table("Year")
        .unwrap_or_else(|| panic!("the case holds the years"));

    let mut differing = Vec::new();
    for (year, row) in table.rows.iter().enumerate() {
        let lowest = plan
            .lowest(year)
            .unwrap_or_else(|| panic!("the year {year} has its months"));
        let end = plan
            .end_of_the_year(year)
            .unwrap_or_else(|| panic!("the year {year} ends"));
        let cell = |column: &str| {
            table
                .cell(row, column)
                .unwrap_or_else(|| panic!("the case writes {column}"))
        };
        if !writes(cell("Lowest"), lowest.end.euros()) || !writes(cell("End"), end.euros()) {
            differing.push(format!("year {year}: {:?} {end:?}", lowest.end));
        }
        if Some(lowest.month) != month_written(Some(cell("Lowest month"))) {
            differing.push(format!("year {year}: lowest in {}", lowest.month));
        }
    }
    assert!(differing.is_empty(), "{differing:#?}");
}

/// The result and the cash plan of the forecast of the set as changes make it, read through their
/// use cases on the forecast in the scenario.
fn the_result_and_the_cash_plan_changed_by(
    changes: ScenarioChanges,
) -> (ResultOfTheYears, CashPlan) {
    let unit = the_forecast_in_a_unit();
    let in_the_scenario = InTheScenario::changed_by(&unit, changes);
    let products = the_products_of_the_set();
    let venue = the_venue_of_the_set();
    let ports = || ResultPorts {
        forecast: &in_the_scenario,
        products: &products,
        venue: &venue,
    };
    let result = at_once(read_result_of_the_years(ports()))
        .unwrap_or_else(|e| panic!("the result: {e}"))
        .unwrap_or_else(|| panic!("the forecast is started"));
    let plan = at_once(read_cash_plan(ports()))
        .unwrap_or_else(|e| panic!("the cash plan: {e}"))
        .unwrap_or_else(|| panic!("the forecast is started"));
    (result, plan)
}

/// CPT-27.8 AC2 and AC3: the first year of the base, of "Prudent" and "Ambitieux" and of every
/// sale at 80, 90, 110 and 120 % is the line the reference cases write: its turnover, its variable
/// costs, its contributions, what it leaves in the year and a month, its lowest cash and its month,
/// and its break-even without pay and with the pay aimed for.
#[test]
fn the_first_year_of_each_scenario_and_of_the_sensitivity_is_the_reference_case() {
    let case = the_case("Scenarios, the sensitivity and an incomplete cost");
    let table = case
        .table("Scenario")
        .unwrap_or_else(|| panic!("the case holds the scenarios"));
    let mut lines: Vec<(String, ScenarioChanges)> =
        vec![("Base".to_string(), ScenarioChanges::default())];
    for scenario in the_scenarios_of_the_set() {
        lines.push((
            scenario.name().value().to_string(),
            ScenarioChanges::of(&scenario),
        ));
    }
    for percentage in SENSITIVITY_PERCENTAGES {
        let changes = ScenarioChanges::every_sale_at(Ratio::from(percentage));
        lines.push((format!("Sales at {percentage} %"), changes));
    }

    let mut differing = Vec::new();
    for (line, changes) in lines {
        let row = (table.rows_of(&line).first().copied())
            .unwrap_or_else(|| panic!("the case writes {line}"));
        let (result, plan) = the_result_and_the_cash_plan_changed_by(changes);
        let first = result.year(0).unwrap_or_else(|| panic!("the first year"));
        let lowest = plan
            .lowest(0)
            .unwrap_or_else(|| panic!("the first year's months"));
        let lacking = || panic!("the first year breaks even");
        for (column, amount) in [
            ("Turnover", first.turnover.clone()),
            ("Variable costs", first.variable_costs()),
            ("Contributions", first.contributions.clone()),
            ("Left", first.left()),
            (
                "Left a month",
                result.left_a_month(0).unwrap_or_else(|| panic!("a month")),
            ),
            ("Lowest", lowest.end.clone()),
            (
                "Break-even without pay",
                result
                    .break_even_without_pay()
                    .unwrap_or_else(lacking)
                    .turnover,
            ),
            (
                "Break-even with pay",
                result
                    .break_even_with_pay()
                    .unwrap_or_else(lacking)
                    .turnover,
            ),
        ] {
            let cell = table
                .cell(row, column)
                .unwrap_or_else(|| panic!("the case writes {column}"));
            if !writes(cell, amount.euros()) {
                differing.push(format!("{line} {column}: {amount:?}"));
            }
        }
        if Some(lowest.month) != month_written(table.cell(row, "Lowest month")) {
            differing.push(format!("{line}: lowest in {}", lowest.month));
        }
    }
    assert!(differing.is_empty(), "{differing:#?}");
}

/// The bound the reference cases write before a figure: `at least`, `at most` or none.
fn bound_written(value: &ForecastValue) -> Bound {
    match value.bound() {
        comptoir_example_data::Bound::Equal => Bound::Exact,
        comptoir_example_data::Bound::AtLeast => Bound::AtLeast,
        comptoir_example_data::Bound::AtMost => Bound::AtMost,
    }
}

/// CPT-27.9 AC3: the first year of the base with "Commandes de fêtes" is the line the reference
/// cases write, each figure with its bound: the turnover and the contributions on it exact, the
/// variable costs and the break-evens at least, what is left, a month and the cash at most.
#[test]
fn the_first_year_with_commandes_de_fetes_is_the_reference_case() {
    let case = the_case("Scenarios, the sensitivity and an incomplete cost");
    let table = case
        .table("Scenario")
        .unwrap_or_else(|| panic!("the case holds the scenarios"));
    let row = (table.rows_of("With Commandes de fêtes").first().copied())
        .unwrap_or_else(|| panic!("the case writes the base with the fêtes"));
    let unit = the_forecast_with_fetes_in_a_unit();
    let (products, venue) = (the_products_of_the_set(), the_venue_of_the_set());
    let ports = || ResultPorts {
        forecast: &unit,
        products: &products,
        venue: &venue,
    };
    let result = at_once(read_result_of_the_years(ports()))
        .unwrap_or_else(|e| panic!("the result: {e}"))
        .unwrap_or_else(|| panic!("the forecast is started"));
    let plan = at_once(read_cash_plan(ports()))
        .unwrap_or_else(|e| panic!("the cash plan: {e}"))
        .unwrap_or_else(|| panic!("the forecast is started"));
    let first = result.year(0).unwrap_or_else(|| panic!("the first year"));
    let lowest = plan
        .lowest(0)
        .unwrap_or_else(|| panic!("the first year's months"));
    let lacking = || panic!("the first year breaks even");
    let without = result.break_even_without_pay().unwrap_or_else(lacking);
    let with = result.break_even_with_pay().unwrap_or_else(lacking);
    let bounds = result.bounds;

    let mut differing = Vec::new();
    for (column, amount, bound) in [
        ("Turnover", first.turnover.clone(), Bound::Exact),
        (
            "Variable costs",
            first.variable_costs(),
            bounds.of_the_costs(),
        ),
        (
            "Contributions",
            first.contributions.clone(),
            bounds.of_the_contributions(),
        ),
        ("Left", first.left(), bounds.of_what_is_left()),
        (
            "Left a month",
            result.left_a_month(0).unwrap_or_else(|| panic!("a month")),
            bounds.of_what_is_left(),
        ),
        ("Lowest", lowest.end.clone(), plan.bounds.of_the_cash()),
        ("Break-even without pay", without.turnover, without.bound),
        ("Break-even with pay", with.turnover, with.bound),
    ] {
        let cell = table
            .cell(row, column)
            .unwrap_or_else(|| panic!("the case writes {column}"));
        if !writes(cell, amount.euros()) || bound_written(cell) != bound {
            differing.push(format!("{column}: {bound:?} {amount:?}"));
        }
    }
    if Some(lowest.month) != month_written(table.cell(row, "Lowest month")) {
        differing.push(format!("lowest in {}", lowest.month));
    }
    assert!(differing.is_empty(), "{differing:#?}");
}

/// CPT-27.9 AC2: "Commandes de fêtes" costs at least the cost rate of an amount on Commande the
/// reference cases write, and each of its months is the line they write, its cost at least.
#[test]
fn commandes_de_fetes_month_by_month_is_the_reference_case() {
    let case = the_case("Scenarios, the sensitivity and an incomplete cost");
    let unit = the_forecast_with_fetes_in_a_unit();
    let (products, venue) = (the_products_of_the_set(), the_venue_of_the_set());
    let sale_unit = at_once(read_sale_unit(
        SaleUnitPorts {
            sales: &unit,
            products: &products,
            venue: &venue,
        },
        fetes(),
    ))
    .unwrap_or_else(|e| panic!("the unit: {e}"))
    .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let rate_written = case
        .figure("Cost rate of an amount on Commande")
        .unwrap_or_else(|| panic!("the case writes the cost rate"));
    let rate = (sale_unit.cost_rate.clone()).unwrap_or_else(|| panic!("Commande has a rate"));
    assert!(writes(rate_written, &rate), "{rate:?}");
    assert_eq!(bound_written(rate_written), Bound::AtLeast);
    assert!(!sale_unit.cost_is_complete());

    let sales = at_once(read_sales_of_the_year(SalesOfTheYearPorts {
        forecast: &unit,
        products: &products,
        venue: &venue,
    }))
    .unwrap_or_else(|e| panic!("the sales: {e}"))
    .unwrap_or_else(|| panic!("the forecast is started"));
    let of_fetes = sales.sale(fetes()).unwrap_or_else(|| panic!("the fêtes"));
    let table = case
        .table("Month")
        .unwrap_or_else(|| panic!("the case holds the months of the fêtes"));
    assert_eq!(table.rows.len(), 12);
    let mut differing = Vec::new();
    for (row, (month, figures)) in table.rows.iter().zip(&of_fetes.months) {
        if month_written(row.first()) != Some(*month) {
            differing.push(format!("{month}: not the month written"));
        }
        for (column, value, bound) in [
            ("Turnover", figures.turnover.euros().clone(), Bound::Exact),
            (
                "Cost",
                figures.cost.euros().clone(),
                of_fetes.bound_of_the_cost(),
            ),
            ("Hours", figures.hours.clone(), Bound::Exact),
        ] {
            let cell = table
                .cell(row, column)
                .unwrap_or_else(|| panic!("the case writes {column}"));
            if !writes(cell, &value) || bound_written(cell) != bound {
                differing.push(format!("{month} {column}: {bound:?} {value:?}"));
            }
        }
    }
    assert!(differing.is_empty(), "{differing:#?}");
}
