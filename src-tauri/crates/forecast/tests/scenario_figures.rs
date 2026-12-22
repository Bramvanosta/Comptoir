//! The figures of a scenario and of the sensitivity (CPT-27.8 AC2 and AC3): what the changes of a
//! scenario make of the sales of the base, the values set first and the percentage on top whatever
//! their order, and what a percentage of every sale scales; then "Prudent" and "Ambitieux" compared
//! with the base and the sensitivity of the base, on the store in memory holding the forecast of the
//! example data at its venue made not subject to VAT. Every figure is an example of a fictional
//! tea room.

mod support;

use std::sync::Arc;

use comptoir_example_data::rounded;
use comptoir_forecast::testing::InMemoryForecast;
use comptoir_forecast::{
    ChangeOfAScenario, Compared, FiguresOfTheFirstYear, LowestCash, Month, ResultPorts, Sale,
    SaleValue, SaleWay, ScenarioChange, ScenarioChanges, ScenarioComparison, ScenarioId,
    Sensitivity, read_base_figures, read_scenario_comparison, read_sensitivity,
};
use comptoir_journal::ChangeRecorder;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit, at_once};
use comptoir_kernel::{Amount, Ratio};
use support::{
    ambitieux, brunch, gouters, marche, prudent, salon, the_charges_of_the_set,
    the_financing_of_the_set, the_forecast_of_the_set, the_investments_of_the_set,
    the_products_of_the_set, the_sales_of_the_set, the_scenarios_of_the_set, the_staff_of_the_set,
    the_venue_of_the_set,
};
use uuid::Uuid;

/// The time of the unit of these cases.
const NOW: &str = "2026-12-22T09:00:00Z";

fn the_forecast_in_a_unit() -> InMemoryWriteUnit<InMemoryForecast> {
    let store = InMemoryForecast::holding(the_forecast_of_the_set())
        .with_sales(the_sales_of_the_set())
        .with_charges(the_charges_of_the_set())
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

fn compared_with_the_base(scenario: ScenarioId) -> ScenarioComparison {
    let unit = the_forecast_in_a_unit();
    let ports = ResultPorts {
        forecast: &unit,
        products: &the_products_of_the_set(),
        venue: &the_venue_of_the_set(),
    };
    at_once(read_scenario_comparison(ports, scenario))
        .unwrap_or_else(|e| panic!("the comparison: {e}"))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

fn the_sensitivity() -> Sensitivity {
    let unit = the_forecast_in_a_unit();
    let ports = ResultPorts {
        forecast: &unit,
        products: &the_products_of_the_set(),
        venue: &the_venue_of_the_set(),
    };
    at_once(read_sensitivity(ports))
        .unwrap_or_else(|e| panic!("the sensitivity: {e}"))
        .unwrap_or_else(|| panic!("the forecast is started"))
}

/// An amount in cents, rounded half away from zero, as the criteria write it.
fn cents(amount: &Amount) -> Ratio {
    rounded(amount.euros(), 2).times(&Ratio::from(100))
}

fn written(value: i64) -> Ratio {
    Ratio::from(value)
}

fn month(month: u32) -> Month {
    Month::of(2027, month).unwrap_or_else(|| panic!("a month of 2027"))
}

fn compared(figure: &Compared<Amount>) -> (Ratio, Ratio) {
    (cents(&figure.base), cents(&figure.scenario))
}

fn lowest(cash: &LowestCash) -> (Month, Ratio) {
    (cash.month, cents(&cash.amount))
}

fn change(count: u128, change: ScenarioChange) -> ChangeOfAScenario {
    ChangeOfAScenario {
        id: Uuid::from_u128(count).into(),
        change,
    }
}

fn the_sale(sales: &[Sale], id: comptoir_forecast::SaleId) -> &SaleWay {
    sales
        .iter()
        .find(|sale| sale.id() == id)
        .unwrap_or_else(|| panic!("the set has the sale"))
        .way()
}

fn changes(changes: Vec<ChangeOfAScenario>) -> ScenarioChanges {
    let scenario = comptoir_forecast::testing::a_scenario()
        .changing(changes)
        .build();
    ScenarioChanges::of(&scenario)
}

/// Decision 15: the goûters set at 3 000 € and every sale at 80 % give 2 400 € of goûters,
/// whichever change was made first.
#[test]
fn a_value_set_applies_first_and_the_percentage_on_top_whatever_their_order() {
    let at_80 = ScenarioChange::EverySale {
        percentage: Ratio::from(80),
    };
    let gouters_at_3_000 = ScenarioChange::OfASale {
        sale: gouters(),
        value: SaleValue::Amount(Amount::of_euros(Ratio::from(3_000))),
    };

    let first_the_percentage = changes(vec![
        change(1, at_80.clone()),
        change(2, gouters_at_3_000.clone()),
    ])
    .applied_to_the_sales(the_sales_of_the_set());
    let first_the_value = changes(vec![change(2, gouters_at_3_000), change(1, at_80)])
        .applied_to_the_sales(the_sales_of_the_set());

    assert_eq!(first_the_percentage, first_the_value);
    assert!(matches!(
        the_sale(&first_the_percentage, gouters()),
        SaleWay::AmountOverTheYear { amount, .. } if *amount == Amount::of_euros(Ratio::from(2_400))
    ));
}

/// Every sale at a percentage scales the visitors a day, the markets of each month, the
/// participants and the amount over the year; the basket, the pieces, the placement, the dates,
/// the hours a date and the helper stay.
#[test]
fn every_sale_at_a_percentage_scales_the_units_of_each_way() {
    let at_80 = changes(vec![change(
        1,
        ScenarioChange::EverySale {
            percentage: Ratio::from(80),
        },
    )]);
    let base = the_sales_of_the_set();
    let at_80 = at_80.applied_to_the_sales(base.clone());

    let (
        SaleWay::VisitorsAndBasket {
            visitors_in_winter,
            visitors_in_summer,
            basket,
        },
        SaleWay::VisitorsAndBasket {
            basket: base_basket,
            ..
        },
    ) = (the_sale(&at_80, salon()), the_sale(&base, salon()))
    else {
        panic!("the salon sells by visitors");
    };
    assert_eq!(
        (visitors_in_winter, visitors_in_summer),
        (&Ratio::of(48, 5), &Ratio::of(72, 5))
    );
    assert_eq!(basket, base_basket);
    let (
        SaleWay::ByMarket {
            pieces,
            placement,
            markets,
            ..
        },
        SaleWay::ByMarket {
            pieces: base_pieces,
            placement: base_placement,
            ..
        },
    ) = (the_sale(&at_80, marche()), the_sale(&base, marche()))
    else {
        panic!("the market sells by market");
    };
    assert_eq!((pieces, placement), (base_pieces, base_placement));
    assert_eq!(markets[1], Ratio::of(16, 5));
    let (
        SaleWay::Gathering {
            people_in_winter,
            people_in_summer,
            dates,
            hours_per_date,
            helper,
            ..
        },
        SaleWay::Gathering {
            dates: base_dates,
            hours_per_date: base_hours,
            helper: base_helper,
            ..
        },
    ) = (the_sale(&at_80, brunch()), the_sale(&base, brunch()))
    else {
        panic!("the brunch is a gathering");
    };
    assert_eq!(
        (people_in_winter, people_in_summer),
        (&Ratio::of(56, 5), &Ratio::of(104, 5))
    );
    assert_eq!(
        (dates, hours_per_date, helper),
        (base_dates, base_hours, base_helper)
    );
}

/// AC2: "Prudent" against the base: 42 891,12 € of turnover against 54 613,90 €, 7 477,03 € of
/// variable costs against 9 503,16 €, 835,93 € left a month against 1 516,99 €, and the lowest
/// cash 280,73 € at the end of December against 5 753,90 € at the end of March.
#[test]
fn prudent_compared_with_the_base() {
    let comparison = compared_with_the_base(prudent());

    assert_eq!(
        compared(&comparison.turnover),
        (written(5_461_390), written(4_289_112))
    );
    assert_eq!(
        compared(&comparison.variable_costs),
        (written(950_316), written(747_703))
    );
    assert_eq!(
        compared(&comparison.left_a_month),
        (written(151_699), written(83_593))
    );
    assert_eq!(
        lowest(&comparison.lowest_cash.base),
        (month(3), written(575_390))
    );
    assert_eq!(
        lowest(&comparison.lowest_cash.scenario),
        (month(12), written(28_073))
    );
    assert_eq!(
        cents(&comparison.turnover.difference()),
        written(-1_172_278)
    );
    assert_eq!(
        cents(&comparison.lowest_cash.difference()),
        written(-547_318)
    );
}

/// AC2: "Ambitieux", every sale at 115 %, gives 62 805,99 € of turnover and 1 992,13 € a month.
#[test]
fn ambitieux_compared_with_the_base() {
    let comparison = compared_with_the_base(ambitieux());

    assert_eq!(cents(&comparison.turnover.scenario), written(6_280_599));
    assert_eq!(cents(&comparison.left_a_month.scenario), written(199_213));
}

fn left_and_lowest(figures: &FiguresOfTheFirstYear) -> (Ratio, Ratio) {
    (
        cents(&figures.left_a_month),
        cents(&figures.lowest_cash.amount),
    )
}

/// AC3: the base leaves 1 516,99 € a month and 5 753,90 € at the lowest; sales at 80, 90, 110 and
/// 120 % leave 883,47, 1 200,23, 1 833,75 and 2 150,50 € a month, their lowest cash 851,23,
/// 4 652,32, 6 285,13 and 6 735,33 €.
#[test]
fn the_sensitivity_of_the_base() {
    let sensitivity = the_sensitivity();

    assert_eq!(
        left_and_lowest(&sensitivity.base),
        (written(151_699), written(575_390))
    );
    let varied: Vec<(Ratio, (Ratio, Ratio))> = (sensitivity.sales_at.iter())
        .map(|at| (at.percentage.clone(), left_and_lowest(&at.figures)))
        .collect();
    assert_eq!(
        varied,
        [
            (Ratio::from(80), (written(88_347), written(85_123))),
            (Ratio::from(90), (written(120_023), written(465_232))),
            (Ratio::from(110), (written(183_375), written(628_513))),
            (Ratio::from(120), (written(215_050), written(673_533))),
        ]
    );
}

/// CPT-27.14: the base chosen on Scénarios reads its own figures, those the comparison of
/// "Prudent" and the sensitivity give the base: 1 516,99 € left a month, 5 753,90 € at the lowest.
#[test]
fn the_figures_of_the_base_are_those_of_the_comparison_and_the_sensitivity() {
    let unit = the_forecast_in_a_unit();
    let ports = ResultPorts {
        forecast: &unit,
        products: &the_products_of_the_set(),
        venue: &the_venue_of_the_set(),
    };
    let base = at_once(read_base_figures(ports))
        .unwrap_or_else(|e| panic!("the base: {e}"))
        .unwrap_or_else(|| panic!("the forecast is started"));

    assert_eq!(left_and_lowest(&base), (written(151_699), written(575_390)));
    assert_eq!(base, the_sensitivity().base);
    let prudent = compared_with_the_base(prudent());
    assert_eq!(base.turnover, prudent.turnover.base);
    assert_eq!(base.lowest_cash, prudent.lowest_cash.base);
}
