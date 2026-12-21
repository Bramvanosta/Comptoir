//! The sales of the forecast of the example data month by month over its first year (CPT-27.3 AC2,
//! AC3 and AC5): each sale the way it is sold under the calendar of the set, from its unit and the
//! products of the set in memory, then the months together, the hours and the busiest month, each
//! figure exact as the fourth part of `reference-cases.md` writes it and rounded as the ticket
//! writes it. Every figure is an example of a fictional tea room.

mod support;

use comptoir_example_data::rounded;
use comptoir_forecast::{
    Month, ProductsForTheForecast, Sale, SaleFigures, SaleId, SaleUnit, SaleWay, SalesOfTheYear,
    unit_of,
};
use comptoir_journal::testing::at_once;
use comptoir_kernel::{Amount, Ratio};
use support::{
    brunch, gouters, marche, salon, the_forecast_of_the_set, the_products_of_the_set,
    the_sales_of_the_set,
};

/// The unit of a sale, from the products of its channel and the cost of its formula.
fn unit(sale: &Sale) -> SaleUnit {
    let products = the_products_of_the_set();
    let of_the_channel = at_once(products.products_of_channel(sale.channel_id()))
        .unwrap_or_else(|e| panic!("the products: {e}"))
        .unwrap_or_default();
    let formula = match sale.way() {
        SaleWay::Gathering { formula, .. } => at_once(products.cost_of_a_recipe(*formula))
            .unwrap_or_else(|e| panic!("the formula: {e}")),
        _ => None,
    };
    unit_of(sale, &of_the_channel, formula.as_ref())
}

/// The sales of the set, each with its unit, in the order given.
fn with_their_units(sales: Vec<Sale>) -> Vec<(Sale, SaleUnit)> {
    sales
        .into_iter()
        .map(|sale| {
            let unit = unit(&sale);
            (sale, unit)
        })
        .collect()
}

/// The sales of the set month by month, in their order.
fn the_year() -> SalesOfTheYear {
    SalesOfTheYear::of(
        &the_forecast_of_the_set(),
        &with_their_units(the_sales_of_the_set()),
    )
}

fn month(of: u32) -> Month {
    Month::of(2027, of).unwrap_or_else(|| panic!("a month of 2027"))
}

/// The figures of a sale in a month of 2027.
fn in_the_month(year: &SalesOfTheYear, sale: SaleId, of: u32) -> SaleFigures {
    let found = year
        .sale(sale)
        .unwrap_or_else(|| panic!("the year has the sale {sale}"));
    let (_, figures) = found
        .months
        .iter()
        .find(|(its, _)| *its == month(of))
        .unwrap_or_else(|| panic!("the sale has the month {of}"));
    figures.clone()
}

/// An amount to the cent, as the ticket writes it: `cents(190_800)` is 1 908,00 €.
fn cents(value: i64) -> Ratio {
    Ratio::of(value, 100)
}

fn to_the_cent(amount: &Amount) -> Ratio {
    rounded(amount.euros(), 2)
}

/// Hours to the hundredth.
fn to_the_hundredth(hours: &Ratio) -> Ratio {
    rounded(hours, 2)
}

// AC2: the turnover of the months.

/// AC2: February sells 240 visitors of the salon, 1 908,00 €, 4 markets, 1 396,00 €, 14 people at
/// the brunch, 350,00 €, and 160,00 € of goûters, 3 814,00 € in all.
#[test]
fn february_sells_each_sale_the_way_it_is_sold() {
    let year = the_year();

    let sold: Vec<(Option<Ratio>, Ratio)> = [salon(), marche(), brunch(), gouters()]
        .into_iter()
        .map(|sale| {
            let figures = in_the_month(&year, sale, 2);
            (figures.units, to_the_cent(&figures.turnover))
        })
        .collect();

    assert_eq!(
        sold,
        [
            (Some(Ratio::from(240)), cents(190_800)),
            (Some(Ratio::from(4)), cents(139_600)),
            (Some(Ratio::from(14)), cents(35_000)),
            (None, cents(16_000)),
        ]
    );
    let february = &year.months[1];
    assert_eq!(february.month, month(2));
    assert_eq!(february.turnover.euros(), &Ratio::from(3_814));
    assert_eq!(february.visitors, Ratio::from(240));
}

/// AC2: July sells 6 326,60 €, January nothing, and the year 54 613,90 € to 3 762 visitors.
#[test]
fn july_january_and_the_year() {
    let year = the_year();

    assert_eq!(year.months[6].turnover.euros(), &cents(632_660));
    let january = &year.months[0];
    assert_eq!(
        (
            january.month,
            january.turnover.is_zero(),
            january.hours.is_zero()
        ),
        (month(1), true, true)
    );
    for sale in &year.sales {
        let (_, figures) = &sale.months[0];
        assert!(figures.turnover.is_zero() && figures.cost.is_zero());
    }
    assert_eq!(year.turnover().euros(), &cents(5_461_390));
    assert_eq!(year.visitors(), Ratio::from(3_762));
}

/// AC2: each sale over the year, its units, its turnover and its costs, as the reference cases
/// write them: the salon 3 762 visitors, 29 907,90 €, 2 247,61 €; the market 44 markets,
/// 15 356,00 €, 3 050,97 € of pieces, 752,40 € of flat amounts, 1 320,00 € of placement; the brunch
/// 214 people over 11 dates, 5 350,00 €, 381,52 €; the goûters 4 000,00 €, 517,50 €.
#[test]
fn each_sale_over_the_year() {
    let year = the_year();

    let figures: Vec<_> = [salon(), marche(), brunch(), gouters()]
        .into_iter()
        .map(|id| {
            let sale = year.sale(id).unwrap_or_else(|| panic!("the sale {id}"));
            let figures = sale.year();
            (
                figures.units,
                figures.dates,
                to_the_cent(&figures.turnover),
                to_the_cent(&figures.cost),
                to_the_cent(&figures.flat_amounts),
                to_the_cent(&figures.placement),
            )
        })
        .collect();

    let zero = Ratio::zero();
    assert_eq!(
        figures,
        [
            (
                Some(Ratio::from(3_762)),
                None,
                cents(2_990_790),
                cents(224_761),
                zero.clone(),
                zero.clone()
            ),
            (
                Some(Ratio::from(44)),
                None,
                cents(1_535_600),
                cents(305_097),
                cents(75_240),
                cents(132_000)
            ),
            (
                Some(Ratio::from(214)),
                Some(Ratio::from(11)),
                cents(535_000),
                cents(38_152),
                zero.clone(),
                zero.clone()
            ),
            (
                None,
                None,
                cents(400_000),
                cents(51_750),
                zero.clone(),
                zero
            ),
        ]
    );
}

// AC3: the hours, the busiest month and the helper.

/// AC3: February takes 37,51 h, July and August 56,71 h each, the same exact figure, July the
/// busiest month as the first of the two, and the year 509,82 h.
#[test]
fn the_hours_of_the_months_and_the_busiest_month() {
    let year = the_year();

    assert_eq!(to_the_hundredth(&year.months[1].hours), cents(3_751));
    assert_eq!(year.months[6].hours, year.months[7].hours);
    assert_eq!(to_the_hundredth(&year.months[6].hours), cents(5_671));
    let busiest = year
        .busiest_month()
        .unwrap_or_else(|| panic!("a busiest month"));
    assert_eq!(busiest.month, month(7));
    assert_eq!(to_the_hundredth(&year.hours()), cents(50_982));
}

/// AC3: the brunch's helper is paid 70,00 € each month open, none in January, 770,00 € in the
/// year; no other sale has one.
#[test]
fn the_helper_of_the_brunch_each_month_open() {
    let year = the_year();

    let brunch_of_the_year = year.sale(brunch()).unwrap_or_else(|| panic!("the brunch"));
    let helper: Vec<Ratio> = (brunch_of_the_year.months.iter())
        .map(|(_, figures)| figures.helper.euros().clone())
        .collect();
    let mut expected = vec![Ratio::from(70); 12];
    expected[0] = Ratio::zero();
    assert_eq!(helper, expected);
    assert_eq!(brunch_of_the_year.year().helper.euros(), &Ratio::from(770));
    for other in [salon(), marche(), gouters()] {
        let sale = year
            .sale(other)
            .unwrap_or_else(|| panic!("the sale {other}"));
        assert!(sale.year().helper.is_zero());
    }
}

// AC5: the same exact figures, whatever the reading.

/// AC5: the months read twice, or from the sales in another order, give the same exact figures,
/// each sale's and the months together.
#[test]
fn gives_the_same_exact_figures_twice_and_in_another_order() {
    let year = the_year();
    let again = the_year();
    let mut reversed_sales = the_sales_of_the_set();
    reversed_sales.reverse();
    let reversed = SalesOfTheYear::of(
        &the_forecast_of_the_set(),
        &with_their_units(reversed_sales),
    );

    assert_eq!(year, again);
    assert_eq!(year.months, reversed.months);
    for sale in &year.sales {
        assert_eq!(Some(sale), reversed.sale(sale.sale));
    }
    assert_eq!(year.busiest_month(), reversed.busiest_month());
    assert_eq!(year.hours(), reversed.hours());
}
