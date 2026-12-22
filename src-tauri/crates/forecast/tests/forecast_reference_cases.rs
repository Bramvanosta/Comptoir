//! The result of the forecast of the example data against the fourth part of `reference-cases.md`
//! read by its parser (CPT-27.6 AC1 and AC4): every month of the first year and the year, line by
//! line as "The result of the first year" writes it, then the three years as "Years 2 and 3" writes
//! them, each figure computed exact by the use case and compared rounded to the decimals the file
//! writes. Every figure is an example of a fictional tea room.

mod support;

use std::sync::Arc;

use comptoir_example_data::{ForecastCase, ForecastValue, forecast_cases};
use comptoir_forecast::testing::InMemoryForecast;
use comptoir_forecast::{
    Month, ResultFigures, ResultOfTheYears, ResultPorts, read_result_of_the_years,
};
use comptoir_journal::ChangeRecorder;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, at_once};
use comptoir_kernel::{Amount, Ratio};
use support::{
    the_charges_of_the_set, the_financing_of_the_set, the_forecast_of_the_set,
    the_investments_of_the_set, the_products_of_the_set, the_sales_of_the_set,
    the_staff_of_the_set, the_venue_of_the_set,
};

/// The time of the unit of these cases.
const NOW: &str = "2026-12-22T09:00:00Z";

/// The result of the forecast of the set, read through its use case.
fn the_result() -> ResultOfTheYears {
    let store = InMemoryForecast::holding(the_forecast_of_the_set())
        .with_sales(the_sales_of_the_set())
        .with_charges(the_charges_of_the_set())
        .with_staff(the_staff_of_the_set())
        .with_investments(the_investments_of_the_set())
        .with_financing(the_financing_of_the_set());
    let recorder = ChangeRecorder::new(
        Arc::new(FixedClock::at(time(NOW))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    );
    let unit = store.unit(recorder);
    let ports = ResultPorts {
        forecast: &unit,
        products: &the_products_of_the_set(),
        venue: &the_venue_of_the_set(),
    };
    at_once(read_result_of_the_years(ports))
        .unwrap_or_else(|e| panic!("the result: {e}"))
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
