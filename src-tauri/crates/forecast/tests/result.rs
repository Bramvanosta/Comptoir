//! The result of the forecast of the example data over its three years (CPT-27.6 AC1 to AC5): its
//! first year month by month, the contributions on the turnover or on the result, years 2 and 3, the
//! income statement and the break-even, read through the use case on the store in memory holding
//! the forecast of the set, its sales, its charges, its staff, its investments and its financing,
//! the costs answered by the in-memory adapter of `ProductsForTheForecast` and the target hourly
//! rate by the venue of the set in memory. Each figure is exact as the second case of the fourth
//! part of `reference-cases.md` writes it, rounded as the ticket writes it. Every figure is an
//! example of a fictional tea room.

mod support;

use std::sync::Arc;

use comptoir_example_data::rounded;
use comptoir_forecast::testing::InMemoryForecast;
use comptoir_forecast::{
    ContributionBase, Forecast, Month, ResultFigures, ResultOfTheYears, ResultPorts,
    read_result_of_the_years,
};
use comptoir_journal::ChangeRecorder;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, at_once};
use comptoir_kernel::{Amount, Ratio, Sign};
use support::{
    the_charges_of_the_set, the_financing_of_the_set, the_forecast_of_the_set,
    the_investments_of_the_set, the_products_of_the_set, the_sales_of_the_set,
    the_staff_of_the_set, the_venue_of_the_set,
};

/// The time of the unit of these cases.
const NOW: &str = "2026-12-22T09:00:00Z";

/// The result of the set over its three years under this forecast.
fn the_result_of(forecast: Forecast) -> ResultOfTheYears {
    let store = InMemoryForecast::holding(forecast)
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

/// The result of the set as it is.
fn the_result() -> ResultOfTheYears {
    the_result_of(the_forecast_of_the_set())
}

fn year(result: &ResultOfTheYears, year: usize) -> &ResultFigures {
    result
        .year(year)
        .unwrap_or_else(|| panic!("the result has the year {year}"))
}

fn month(of: u32) -> Month {
    Month::of(2027, of).unwrap_or_else(|| panic!("a month of 2027"))
}

fn in_the_month(result: &ResultOfTheYears, of: u32) -> &ResultFigures {
    result
        .month(month(of))
        .unwrap_or_else(|| panic!("the result has the month {of}"))
}

/// An amount to the cent, as the ticket writes it: `cents(2_530_368)` is 25 303,68 €.
fn cents(value: i64) -> Ratio {
    Ratio::of(value, 100)
}

fn to_the_cent(amount: &Amount) -> Ratio {
    rounded(amount.euros(), 2)
}

// AC1: the first year.

/// AC1: the first year sells 54 613,90 €, its variable costs 9 503,16 €, a margin of 45 110,74 €,
/// a result of 25 303,68 €, 7 099,81 € of contributions and 18 203,87 € left.
#[test]
fn the_first_year_leaves_18_203_87_euros() {
    let result = the_result();
    let first = year(&result, 0);

    let figures: Vec<Ratio> = [
        first.turnover.clone(),
        first.variable_costs(),
        first.margin(),
        first.result_before_contributions(),
        first.contributions.clone(),
        first.left(),
    ]
    .iter()
    .map(to_the_cent)
    .collect();

    assert_eq!(
        figures,
        [
            cents(5_461_390),
            cents(950_316),
            cents(4_511_074),
            cents(2_530_368),
            cents(709_981),
            cents(1_820_387),
        ]
    );
}

/// AC1: 18 203,87 € left is 1 516,99 € a month, 283,01 € under the 1 800 € aimed for, and 13,19 €
/// an hour over 115 h a month, beside the target hourly rate of the venue, 20,00 €.
#[test]
fn the_first_year_leaves_1_516_99_euros_a_month_and_13_19_euros_an_hour() {
    let result = the_result();

    let a_month = result.left_a_month(0).map(|left| to_the_cent(&left));
    let short = result.short_of_the_pay(0).map(|short| to_the_cent(&short));
    let an_hour = result.left_an_hour(0).map(|left| to_the_cent(&left));

    assert_eq!(a_month, Some(cents(151_699)));
    assert_eq!(short, Some(cents(28_301)));
    assert_eq!(an_hour, Some(cents(1_319)));
    assert_eq!(result.hours_of_a_year(), Some(Ratio::from(1_380)));
    assert_eq!(result.target_hourly_rate, Some(Amount::of_cents(2_000)));
}

/// AC1: the variable costs are the material, packaging and energy, 6 197,61 €, and the channel
/// fees: 752,40 € of flat amounts, 1 320,00 € of placements and 1 233,15 € of shares of sales.
#[test]
fn the_variable_costs_are_the_pieces_and_the_channel_fees() {
    let result = the_result();
    let first = year(&result, 0);

    let parts: Vec<Ratio> = [
        first.material.clone(),
        first.flat_amounts.clone(),
        first.placement.clone(),
        first.shares(),
        first.channel_fees(),
    ]
    .iter()
    .map(to_the_cent)
    .collect();

    assert_eq!(
        parts,
        [
            cents(619_761),
            cents(75_240),
            cents(132_000),
            cents(123_315),
            cents(330_555),
        ]
    );
    let shares: Vec<Ratio> = (first.shares_of_sales.iter())
        .map(|(_, share)| to_the_cent(share))
        .collect();
    assert_eq!(shares, [cents(68_701), cents(54_614)]);
}

// AC3: the months.

/// AC3: January, closed, leaves − 1 597,78 €: the charges, 1 135 €, the start, 250 €, and the
/// depreciation, 212,78 €; February leaves 1 131,81 €; July 1 904,34 €, its staff 1 207,50 €.
#[test]
fn january_february_and_july() {
    let result = the_result();

    let january = in_the_month(&result, 1);
    assert_eq!(
        [
            to_the_cent(&january.turnover),
            to_the_cent(&january.charges),
            to_the_cent(&january.start),
            to_the_cent(&january.depreciation),
            to_the_cent(&january.left()),
        ],
        [
            cents(0),
            cents(113_500),
            cents(25_000),
            cents(21_278),
            cents(-159_778),
        ]
    );
    assert_eq!(
        to_the_cent(&in_the_month(&result, 2).left()),
        cents(113_181)
    );
    let july = in_the_month(&result, 7);
    assert_eq!(
        [to_the_cent(&july.left()), to_the_cent(&july.staff)],
        [cents(190_434), cents(120_750)]
    );
}

/// AC3: the twelve months of the first year add up to the year, exactly.
#[test]
fn the_twelve_months_add_up_to_the_year() {
    let result = the_result();
    let months = result.first_year();

    let added = |figure: fn(&ResultFigures) -> Amount| {
        (months.iter()).fold(Amount::zero(), |sum, (_, month)| sum.plus(&figure(month)))
    };
    let first = year(&result, 0);

    assert_eq!(months.len(), 12);
    assert_eq!(added(|m| m.turnover.clone()), first.turnover);
    assert_eq!(added(ResultFigures::variable_costs), first.variable_costs());
    assert_eq!(added(|m| m.contributions.clone()), first.contributions);
    assert_eq!(added(ResultFigures::left), first.left());
}

/// AC3: on the result at 22 %, the contributions of the first year are 5 566,81 €, 463,90 € each
/// month, and 19 736,87 € is left.
#[test]
fn on_the_result_the_contributions_are_spread_over_the_year() {
    let mut description = the_forecast_of_the_set().description();
    description.contribution_rate = Some(Ratio::from(22));
    description.contribution_base = ContributionBase::Result;
    let forecast = Forecast::define(description).unwrap_or_else(|r| panic!("{}", r.message));

    let result = the_result_of(forecast);
    let first = year(&result, 0);

    assert_eq!(to_the_cent(&first.contributions), cents(556_681));
    assert_eq!(to_the_cent(&first.left()), cents(1_973_687));
    for (_, month) in result.first_year() {
        assert_eq!(to_the_cent(&month.contributions), cents(46_390));
    }
}

/// AC3: on the result, a year whose result is under zero pays no contribution.
#[test]
fn on_a_result_under_zero_no_contribution_is_paid() {
    let mut description = the_forecast_of_the_set().description();
    description.contribution_rate = Some(Ratio::from(22));
    description.contribution_base = ContributionBase::Result;
    description.change_of_the_second_year = Ratio::from(-100);
    let forecast = Forecast::define(description).unwrap_or_else(|r| panic!("{}", r.message));

    let result = the_result_of(forecast);
    let second = year(&result, 1);

    assert_eq!(second.result_before_contributions().sign(), Sign::Negative);
    assert!(second.contributions.is_zero());
    assert_eq!(second.left(), second.result_before_contributions());
}

// AC4: years 2 and 3.

/// AC4: years 2 and 3 sell 58 983,01 € and 61 932,16 €, pay 297,70 € and 219,79 € of interest and
/// 13 620,00 € then 14 220,00 € of charges, the rent at 450 € from January 2029, and leave
/// 21 535,77 € and 23 066,27 €.
#[test]
fn years_2_and_3() {
    let result = the_result();

    let of_the_year = |figures: &ResultFigures| {
        [
            to_the_cent(&figures.turnover),
            to_the_cent(&figures.interest),
            to_the_cent(&figures.charges),
            to_the_cent(&figures.left()),
        ]
    };

    assert_eq!(
        of_the_year(year(&result, 1)),
        [
            cents(5_898_301),
            cents(29_770),
            cents(1_362_000),
            cents(2_153_577),
        ]
    );
    assert_eq!(
        of_the_year(year(&result, 2)),
        [
            cents(6_193_216),
            cents(21_979),
            cents(1_422_000),
            cents(2_306_627),
        ]
    );
}

/// AC4: years 2 and 3 keep the staff and the helpers' dates, and the start counts in the first
/// year alone: 3 045,00 € of staff each year.
#[test]
fn years_2_and_3_keep_the_staff_and_the_helpers_dates() {
    let result = the_result();

    let staff: Vec<Ratio> = (0..3)
        .map(|y| to_the_cent(&year(&result, y).staff))
        .collect();
    let start: Vec<Ratio> = (0..3)
        .map(|y| to_the_cent(&year(&result, y).start))
        .collect();

    assert_eq!(staff, vec![cents(304_500); 3]);
    assert_eq!(start, [cents(25_000), cents(0), cents(0)]);
}

// AC2: the income statement.

/// AC2: the first year as an accountant reads it: 6 197,61 € of purchases consumed, 48 416,29 € of
/// gross margin, 16 575,55 € of external charges, 600,00 € of taxes, 3 045,00 € of staff,
/// 7 099,81 € of contributions, 21 095,93 € of gross operating surplus, 2 553,33 € of
/// depreciation, 338,73 € of financial charges, a result of 18 203,87 € and 20 757,20 € of
/// self-financing capacity.
#[test]
fn the_income_statement_of_the_first_year() {
    let result = the_result();
    let statement = year(&result, 0).income_statement();

    let lines: Vec<Ratio> = [
        &statement.turnover,
        &statement.purchases_consumed,
        &statement.gross_margin,
        &statement.external_charges,
        &statement.taxes,
        &statement.staff,
        &statement.contributions,
        &statement.gross_operating_surplus,
        &statement.depreciation,
        &statement.financial_charges,
        &statement.result_of_the_year,
        &statement.self_financing_capacity,
    ]
    .iter()
    .map(|line| to_the_cent(&line.amount))
    .collect();

    assert_eq!(
        lines,
        [
            cents(5_461_390),
            cents(619_761),
            cents(4_841_629),
            cents(1_657_555),
            cents(60_000),
            cents(304_500),
            cents(709_981),
            cents(2_109_593),
            cents(255_333),
            cents(33_873),
            cents(1_820_387),
            cents(2_075_720),
        ]
    );
    assert_eq!(
        to_the_cent(&statement.operating_result.amount),
        cents(1_854_260)
    );
}

/// AC2: each line carries its share of the turnover: the turnover 100 %, the gross margin 88,65 %,
/// the external charges 30,35 %, the result 33,33 %; each sale its own, the salon 54,76 %.
#[test]
fn each_line_carries_its_share_of_the_turnover() {
    let result = the_result();
    let statement = year(&result, 0).income_statement();
    let share = |line: &comptoir_forecast::IncomeStatementLine| {
        line.share.as_ref().map(|share| rounded(share, 2))
    };

    assert_eq!(share(&statement.turnover), Some(Ratio::from(100)));
    assert_eq!(share(&statement.gross_margin), Some(cents(8_865)));
    assert_eq!(share(&statement.external_charges), Some(cents(3_035)));
    assert_eq!(share(&statement.result_of_the_year), Some(cents(3_333)));
    let sales: Vec<Option<Ratio>> = (statement.sales.iter())
        .map(|(_, line)| share(line))
        .collect();
    assert_eq!(
        sales,
        [
            Some(cents(5_476)),
            Some(cents(2_812)),
            Some(cents(980)),
            Some(cents(732)),
        ]
    );
}

// AC5: the break-even.

/// AC5: without pay, the first year breaks even at 28 458,68 €, reached at the end of July when
/// 29 958,70 € have been sold.
#[test]
fn without_pay_the_break_even_is_reached_in_july() {
    let result = the_result();

    let break_even = result
        .break_even_without_pay()
        .unwrap_or_else(|| panic!("the first year breaks even"));

    assert_eq!(to_the_cent(&break_even.turnover), cents(2_845_868));
    let reached = (break_even.reached.as_ref()).map(|(at, sold)| (*at, to_the_cent(sold)));
    assert_eq!(reached, Some((month(7), cents(2_995_870))));
    assert_eq!(break_even.missing, None);
}

/// AC5: with 1 800 € a month, the first year breaks even at 59 493,44 €, not reached, 4 879,54 €
/// more than the turnover forecast.
#[test]
fn with_the_pay_aimed_for_the_break_even_is_not_reached() {
    let result = the_result();

    let break_even = result
        .break_even_with_pay()
        .unwrap_or_else(|| panic!("the first year breaks even"));

    assert_eq!(to_the_cent(&break_even.turnover), cents(5_949_344));
    assert_eq!(break_even.reached, None);
    assert_eq!(
        break_even.missing.as_ref().map(to_the_cent),
        Some(cents(487_954))
    );
}

/// AC5: on the result at 22 %, what is left is the pay aimed for at the break-even with pay, and
/// nothing at the one without: the break-even computed is the turnover that leaves it.
#[test]
fn on_the_result_the_break_even_leaves_the_pay_aimed_for() {
    let mut description = the_forecast_of_the_set().description();
    description.contribution_rate = Some(Ratio::from(22));
    description.contribution_base = ContributionBase::Result;
    let forecast = Forecast::define(description).unwrap_or_else(|r| panic!("{}", r.message));
    let result = the_result_of(forecast);
    let first = year(&result, 0);
    let rate = first
        .margin_rate()
        .unwrap_or_else(|| panic!("the first year sells"))
        .times(&Ratio::of(1, 100));
    let fixed = first.margin().minus(&first.result_before_contributions());
    let left_at = |turnover: &Amount| {
        let before = turnover.times(&rate).minus(&fixed);
        before.minus(&before.times(&Ratio::of(22, 100)))
    };

    let without = result
        .break_even_without_pay()
        .unwrap_or_else(|| panic!("the first year breaks even"));
    let with = result
        .break_even_with_pay()
        .unwrap_or_else(|| panic!("the first year breaks even"));

    assert!(left_at(&without.turnover).is_zero());
    assert_eq!(left_at(&with.turnover), Amount::of_cents(2_160_000));
}

/// AC5: a margin rate on variable costs no higher than the contribution rate on the turnover never
/// breaks even.
#[test]
fn a_margin_rate_under_the_contribution_rate_never_breaks_even() {
    let mut description = the_forecast_of_the_set().description();
    description.contribution_rate = Some(Ratio::from(90));
    let forecast = Forecast::define(description).unwrap_or_else(|r| panic!("{}", r.message));

    let result = the_result_of(forecast);

    assert_eq!(result.break_even_without_pay(), None);
    assert_eq!(result.break_even_with_pay(), None);
}
