//! The cash plan and the financing plan of the forecast of the example data over its three years
//! (CPT-27.7 AC1, AC2, AC3 and AC5), read through the use case on the store in memory holding the
//! forecast of the set, its sales, its charges, its staff, its investments and its financing, the
//! costs answered by the in-memory adapter of `ProductsForTheForecast`, the venue of the set made
//! not subject to VAT. Each figure is exact as the third and fourth cases of the fourth part of
//! `reference-cases.md` write it, rounded as the ticket writes it. Every figure is an example of a
//! fictional tea room.

mod support;

use std::sync::Arc;

use comptoir_example_data::rounded;
use comptoir_forecast::testing::{InMemoryForecast, InMemoryProducts, a_forecast};
use comptoir_forecast::{CashMonth, CashPlan, Forecast, Month, ResultPorts, read_cash_plan};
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

fn the_cash_plan_of(store: InMemoryForecast, products: &InMemoryProducts) -> CashPlan {
    let recorder = ChangeRecorder::new(
        Arc::new(FixedClock::at(time(NOW))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    );
    let unit = store.unit(recorder);
    let ports = ResultPorts {
        forecast: &unit,
        products,
        venue: &the_venue_of_the_set(),
    };
    at_once(read_cash_plan(ports))
        .unwrap_or_else(|e| panic!("the cash plan: {e}"))
        .unwrap_or_else(|| panic!("the forecast is started"))
}

/// The cash plan of the set under this forecast.
fn the_cash_plan_with(forecast: Forecast) -> CashPlan {
    let store = InMemoryForecast::holding(forecast)
        .with_sales(the_sales_of_the_set())
        .with_charges(the_charges_of_the_set())
        .with_staff(the_staff_of_the_set())
        .with_investments(the_investments_of_the_set())
        .with_financing(the_financing_of_the_set());
    the_cash_plan_of(store, &the_products_of_the_set())
}

/// The cash plan of the set as it is.
fn the_cash_plan() -> CashPlan {
    the_cash_plan_with(the_forecast_of_the_set())
}

fn month_of(year: i32, of: u32) -> Month {
    Month::of(year, of).unwrap_or_else(|| panic!("a month of the forecast"))
}

fn in_the_month(plan: &CashPlan, year: i32, of: u32) -> &CashMonth {
    plan.month(month_of(year, of))
        .unwrap_or_else(|| panic!("the cash plan has {year}-{of}"))
}

/// An amount to the cent, as the ticket writes it: `cents(677_000)` is 6 770,00 €.
fn cents(value: i64) -> Ratio {
    Ratio::of(value, 100)
}

fn to_the_cent(amount: &Amount) -> Ratio {
    rounded(amount.euros(), 2)
}

// AC1: the first year month by month.

/// AC1: January brings 7 850,00 € of start, the own contribution and the loans less the
/// investments and the whole start, sells nothing, pays the charges of the month and no drawings,
/// and ends at 6 770,00 €.
#[test]
fn january_brings_the_start_and_ends_at_6_770_euros() {
    let plan = the_cash_plan();
    let january = in_the_month(&plan, 2027, 1);

    assert_eq!(january.beginning, Amount::zero());
    assert_eq!(to_the_cent(&january.flows.start), cents(785_000));
    assert_eq!(january.flows.sales, Amount::zero());
    assert_eq!(to_the_cent(&january.flows.charges), cents(108_000));
    assert_eq!(january.flows.drawings, Amount::zero());
    assert_eq!(january.flows.capital, Amount::zero());
    assert_eq!(to_the_cent(&january.end), cents(677_000));
}

/// AC1: February, the first month open, takes 1 800,00 € of drawings and 184,17 € of the bank
/// loan, 33,33 € of interest and 150,84 € of capital, and ends at 6 218,75 €.
#[test]
fn february_draws_the_pay_and_pays_the_loan() {
    let plan = the_cash_plan();
    let february = in_the_month(&plan, 2027, 2);
    let payment = february.flows.interest.plus(&february.flows.capital);

    assert_eq!(to_the_cent(&february.flows.drawings), cents(180_000));
    assert_eq!(to_the_cent(&payment), cents(18_417));
    assert_eq!(to_the_cent(&february.flows.interest), cents(3_333));
    assert_eq!(to_the_cent(&february.flows.sales), cents(381_400));
    assert_eq!(to_the_cent(&february.flows.flow()), cents(-55_125));
    assert_eq!(to_the_cent(&february.end), cents(621_875));
}

/// AC1: March pays the 60 € of the extinguishers in its month, 1 140,00 € of charges, and ends at
/// 5 753,90 €, the lowest of the year; April gets the aid of 1 500,00 € and ends at 6 832,90 €;
/// September is the highest at 10 281,15 €; November ends at 9 386,59 €; December pays the CFE,
/// 1 680,00 € of charges, and ends the year at 8 453,41 €.
#[test]
fn the_lowest_in_march_the_highest_in_september_and_the_year_end() {
    let plan = the_cash_plan();
    let (march, april) = (in_the_month(&plan, 2027, 3), in_the_month(&plan, 2027, 4));
    let december = in_the_month(&plan, 2027, 12);
    let lowest = plan.lowest(0).unwrap_or_else(|| panic!("a lowest month"));
    let highest = plan.highest(0).unwrap_or_else(|| panic!("a highest month"));

    assert_eq!(to_the_cent(&march.flows.charges), cents(114_000));
    assert_eq!(to_the_cent(&march.end), cents(575_390));
    assert_eq!(lowest.month, month_of(2027, 3));
    assert_eq!(to_the_cent(&april.flows.aids), cents(150_000));
    assert_eq!(to_the_cent(&april.end), cents(683_290));
    assert_eq!(highest.month, month_of(2027, 9));
    assert_eq!(to_the_cent(&highest.end), cents(1_028_115));
    assert_eq!(
        to_the_cent(&in_the_month(&plan, 2027, 11).end),
        cents(938_659)
    );
    assert_eq!(to_the_cent(&december.flows.charges), cents(168_000));
    assert_eq!(
        plan.end_of_the_year(0).map(to_the_cent),
        Some(cents(845_341))
    );
}

/// AC1: the drawings start in the first month open, whichever it is, and there are none without
/// a pay aimed for.
#[test]
fn the_drawings_start_in_the_first_month_open() {
    let base = the_forecast_of_the_set().description();
    let mut days_open = base.days_open.clone();
    days_open[1] = Ratio::zero();
    let closed_in_february = Forecast::define(comptoir_forecast::ForecastDescription {
        days_open,
        ..base.clone()
    })
    .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let without_pay = Forecast::define(comptoir_forecast::ForecastDescription {
        net_pay_aimed_for: None,
        ..base
    })
    .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    let from_march = the_cash_plan_with(closed_in_february);
    let drawn = |plan: &CashPlan, of: u32| in_the_month(plan, 2027, of).flows.drawings.clone();
    assert_eq!(drawn(&from_march, 2), Amount::zero());
    assert_eq!(to_the_cent(&drawn(&from_march, 3)), cents(180_000));
    let none = the_cash_plan_with(without_pay);
    assert!((none.months.iter()).all(|month| month.flows.drawings.is_zero()));
}

/// AC1: on equal figures the first month is the lowest and the highest: a forecast that brings
/// and takes nothing ends each month at nothing, its lowest and its highest January.
#[test]
fn on_equal_figures_the_first_month_wins() {
    let plan = the_cash_plan_of(
        InMemoryForecast::holding(a_forecast().build()),
        &InMemoryProducts::default(),
    );

    assert!(plan.months.iter().all(|month| month.end.is_zero()));
    for year in 0..3 {
        let first = plan.year(year).first().map(|month| month.month);
        assert_eq!(plan.lowest(year).map(|month| month.month), first);
        assert_eq!(plan.highest(year).map(|month| month.month), first);
    }
}

// AC2: years 2 and 3.

/// AC2: years 2 and 3 start from the end of the year before and end at 8 030,22 € and
/// 9 059,62 €, the CFE paid each December, the rent at 450 € from January 2029.
#[test]
fn years_2_and_3_start_from_the_year_before() {
    let plan = the_cash_plan();

    assert_eq!(
        in_the_month(&plan, 2028, 1).beginning,
        in_the_month(&plan, 2027, 12).end
    );
    assert_eq!(
        in_the_month(&plan, 2029, 1).beginning,
        in_the_month(&plan, 2028, 12).end
    );
    assert_eq!(
        plan.end_of_the_year(1).map(to_the_cent),
        Some(cents(803_022))
    );
    assert_eq!(
        plan.end_of_the_year(2).map(to_the_cent),
        Some(cents(905_962))
    );
    let charges = |year: i32, of: u32| to_the_cent(&in_the_month(&plan, year, of).flows.charges);
    assert_eq!(charges(2028, 11), cents(108_000));
    assert_eq!(charges(2028, 12), cents(168_000));
    assert_eq!(charges(2029, 11), cents(113_000));
    assert_eq!(charges(2029, 12), cents(173_000));
    let lowest = |year| plan.lowest(year).map(|month| month.month);
    assert_eq!(lowest(1), Some(month_of(2028, 4)));
    assert_eq!(lowest(2), Some(month_of(2029, 4)));
}

/// AC2: the honour loan's payments are counted from August 2027, after its deferral of six
/// months: nothing of it in July 2027, 83,33 € of capital beside the bank loan's from August to the
/// end of the three years.
#[test]
fn the_honour_loan_is_paid_from_august_2027() {
    let plan = the_cash_plan();
    let capital = |year: i32, of: u32| to_the_cent(&in_the_month(&plan, year, of).flows.capital);

    assert_eq!(capital(2027, 7), cents(15_337));
    assert_eq!(capital(2027, 8), cents(15_388 + 8_333));
    assert_eq!(capital(2029, 12), cents(16_891 + 8_333));
    assert_eq!(
        plan.months.last().map(|month| month.month),
        Some(month_of(2029, 12))
    );
}

// AC3: the financing plan.

/// AC3: year 1 needs 35 803,79 €, 12 500,00 € of investments, 1 400,00 € of deposit and stock,
/// 2 103,79 € of capital and 19 800,00 € of drawings, against 44 257,20 € of resources, 8 000,00 €
/// of own contribution, 14 000,00 € of loans, 1 500,00 € of aid and 20 757,20 € of self-financing
/// capacity, a change of 8 453,41 €.
#[test]
fn the_financing_plan_of_the_first_year() {
    let plan = the_cash_plan();
    let first = &plan.financing_plan[0];

    let figures: Vec<Ratio> = [
        first.investments.clone(),
        first.deposit_and_stock.clone(),
        first.capital_repaid.clone(),
        first.drawings.clone(),
        first.needs(),
        first.own_contribution.clone(),
        first.loans.clone(),
        first.aids.clone(),
        first.self_financing_capacity.clone(),
        first.resources(),
        first.change_of_the_cash(),
    ]
    .iter()
    .map(to_the_cent)
    .collect();

    assert_eq!(
        figures,
        [
            cents(1_250_000),
            cents(140_000),
            cents(210_379),
            cents(1_980_000),
            cents(3_580_379),
            cents(800_000),
            cents(1_400_000),
            cents(150_000),
            cents(2_075_720),
            cents(4_425_720),
            cents(845_341),
        ]
    );
}

/// AC3: each year's change of the cash is the change of its cash plan, exactly: 8 453,41 €,
/// -423,19 € and 1 029,40 €, years 2 and 3 needing their capital and their drawings alone.
#[test]
fn each_year_s_change_is_the_change_of_its_cash_plan() {
    let plan = the_cash_plan();

    let mut before = Amount::zero();
    for (year, financing) in plan.financing_plan.iter().enumerate() {
        let end = plan
            .end_of_the_year(year)
            .unwrap_or_else(|| panic!("the year {year} ends"));
        assert_eq!(financing.change_of_the_cash(), end.minus(&before));
        before = end.clone();
    }
    let changes: Vec<Ratio> = (plan.financing_plan.iter())
        .map(|year| to_the_cent(&year.change_of_the_cash()))
        .collect();
    assert_eq!(changes, [cents(845_341), cents(-42_319), cents(102_940)]);
    let second = &plan.financing_plan[1];
    assert_eq!(second.investments, Amount::zero());
    assert_eq!(second.loans, Amount::zero());
    assert_eq!(to_the_cent(&second.drawings), cents(2_160_000));
}

// AC5: the account month by month.

/// AC5: the thirty-six months follow each other from January 2027, none left out; the account at
/// the end of each is the account at its beginning and its flow, exactly, and the account at the
/// beginning of each is the end of the month before, from nothing.
#[test]
fn each_month_ends_at_its_beginning_and_its_flow() {
    let plan = the_cash_plan();

    assert_eq!(plan.months.len(), 36);
    let mut before = Amount::zero();
    for (place, month) in plan.months.iter().enumerate() {
        assert_eq!(Some(month.month), month_of(2027, 1).after(place));
        assert_eq!(month.beginning, before);
        assert_eq!(month.end, month.beginning.plus(&month.flows.flow()));
        before = month.end.clone();
    }
}
