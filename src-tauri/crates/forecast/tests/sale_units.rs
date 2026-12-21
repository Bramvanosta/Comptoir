//! The unit of each sale of the forecast of the example data (CPT-27.2 AC2 and AC3): its value and
//! its cost for a visitor, a market, a person and 100 €, from the products of the set in memory,
//! each figure exact as the fourth part of `reference-cases.md` writes it, and rounded as the
//! ticket writes it. Every figure is an example of a fictional tea room.

mod support;

use comptoir_example_data::rounded;
use comptoir_forecast::{
    MarketAmount, ProductsForTheForecast, Sale, SaleId, SaleUnit, SaleUnitKind, SaleWay, unit_of,
};
use comptoir_journal::testing::at_once;
use comptoir_kernel::{Amount, Ratio};
use support::{brunch, channel, gouters, marche, product, salon, the_products_of_the_set};

fn the_sale(id: SaleId) -> Sale {
    support::the_sales_of_the_set()
        .into_iter()
        .find(|sale| sale.id() == id)
        .unwrap_or_else(|| panic!("the set has the sale {id}"))
}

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

fn euros(amount: &Amount) -> Ratio {
    amount.euros().clone()
}

fn of(numerator: i64, denominator: i64) -> Ratio {
    Ratio::of(numerator, denominator)
}

/// A decimal written with its decimals: `decimal(5975, 4)` is 0,5975.
fn decimal(digits: i64, decimals: u32) -> Ratio {
    Ratio::of(digits, 10_i64.pow(decimals))
}

/// AC2: a visitor of the salon takes a tea and half a tart, 7,95 €, 0,5975 € of cost (the tea
/// 0,1754 €, half the tart 0,4220 €) and 4 min of work.
#[test]
fn a_visitor_of_the_salon_buys_its_basket_at_its_value_its_cost_and_its_time() {
    let unit = unit(&the_sale(salon()));

    assert_eq!(unit.kind, SaleUnitKind::Visitor);
    assert_eq!(euros(&unit.value), of(795, 100));
    assert_eq!(euros(&unit.cost), of(286_777, 480_000));
    assert_eq!(rounded(&euros(&unit.cost), 4), decimal(5975, 4));
    let lines: Vec<_> = unit
        .lines
        .iter()
        .map(|line| (line.product, rounded(&euros(&line.cost), 4)))
        .collect();
    assert_eq!(
        lines,
        [
            (product("Thé vert sencha"), decimal(1754, 4)),
            (product("Tartelette citron meringuée"), decimal(4220, 4)),
        ]
    );
    assert_eq!(unit.working_time, Some(Ratio::from(4)));
    assert_eq!(
        (euros(&unit.flat_amounts), euros(&unit.placement)),
        (Ratio::zero(), Ratio::zero())
    );
    assert!(unit.missing.is_empty());
}

/// AC2: a market product by product brings 349,00 € for 69,34 € of material, packaging and
/// energy, 17,10 € of flat amounts and 30,00 € of placement, and takes 208,67 min.
#[test]
fn a_market_product_by_product_brings_its_pieces_at_the_prices_of_the_channel() {
    let unit = unit(&the_sale(marche()));

    assert_eq!(unit.kind, SaleUnitKind::Market);
    assert_eq!(euros(&unit.value), Ratio::from(349));
    assert_eq!(euros(&unit.cost), decimal(693_402, 4));
    assert_eq!(rounded(&euros(&unit.cost), 2), decimal(6934, 2));
    assert_eq!(euros(&unit.flat_amounts), decimal(1710, 2));
    assert_eq!(euros(&unit.placement), Ratio::from(30));
    let time = unit.working_time.unwrap_or_else(Ratio::zero);
    assert_eq!(time, of(626, 3));
    assert_eq!(rounded(&time, 2), decimal(20_867, 2));
    assert_eq!(unit.lines.len(), 4);
}

/// AC3: the cost rate of the market's pieces, their cost and flat amounts over their value, is
/// 24,8 %; as one amount at that rate, a market brings 349,00 € and costs what its pieces cost, its
/// placement kept.
#[test]
fn a_market_as_one_amount_brings_its_amount_at_the_cost_rate_of_its_pieces() {
    let sale = the_sale(marche());
    let of_the_pieces = unit(&sale);
    let rate = of_the_pieces
        .cost_rate
        .clone()
        .unwrap_or_else(|| panic!("the pieces have a cost rate"));
    assert_eq!(rate, of(864_402, 3_490_000).times(&Ratio::from(100)));
    assert_eq!(rounded(&rate, 1), decimal(248, 1));

    let SaleWay::ByMarket {
        pieces,
        placement,
        markets,
        ..
    } = sale.way().clone()
    else {
        panic!("the market is by market");
    };
    let as_one_amount = sale
        .redefined(comptoir_forecast::SaleDescription {
            way: SaleWay::ByMarket {
                pieces,
                placement,
                one_amount: Some(MarketAmount {
                    amount: Amount::of_euros(Ratio::from(349)),
                    cost_rate: rate.clone(),
                }),
                markets,
            },
            ..sale.description()
        })
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let unit = unit(&as_one_amount);

    assert_eq!(euros(&unit.value), Ratio::from(349));
    assert_eq!(unit.cost_rate, Some(rate));
    assert_eq!(
        euros(&unit.cost).plus(&euros(&unit.flat_amounts)),
        euros(&of_the_pieces.cost).plus(&euros(&of_the_pieces.flat_amounts))
    );
    assert_eq!(euros(&unit.placement), Ratio::from(30));
}

/// AC3: a person at the brunch brings 25,00 € and costs a piece of "Formule brunch", 1,7828 €,
/// its working time left out; the brunch takes 6 h a date.
#[test]
fn a_person_at_the_brunch_costs_a_piece_of_its_formula() {
    let sale = the_sale(brunch());
    let unit = unit(&sale);

    assert_eq!(unit.kind, SaleUnitKind::Person);
    assert_eq!(euros(&unit.value), Ratio::from(25));
    assert_eq!(euros(&unit.cost), of(427_877, 240_000));
    assert_eq!(rounded(&euros(&unit.cost), 4), decimal(17_828, 4));
    assert_eq!(unit.working_time, None);
    let SaleWay::Gathering { hours_per_date, .. } = sale.way() else {
        panic!("the brunch is a gathering");
    };
    assert_eq!(hours_per_date, &Ratio::from(6));
}

/// AC3: 100 € of the goûters cost the mean of the cost rates of the six products of Salon de thé,
/// each counted once, 12,94 %, and take 60 min.
#[test]
fn an_amount_over_the_year_costs_the_mean_cost_rate_of_the_products_of_its_channel() {
    let unit = unit(&the_sale(gouters()));

    assert_eq!(unit.kind, SaleUnitKind::HundredEuros);
    assert_eq!(euros(&unit.value), Ratio::from(100));
    let rate = of(5_398_979, 417_312);
    assert_eq!(unit.cost_rate, Some(rate.clone()));
    assert_eq!(rounded(&rate, 2), decimal(1294, 2));
    assert_eq!(euros(&unit.cost), rate);
    assert_eq!(unit.working_time, Some(Ratio::from(60)));
}

/// AC3: a product listed twice on its channel counts once in the mean of the cost rates.
#[test]
fn counts_each_product_of_the_channel_once_in_the_mean_cost_rate() {
    let products = the_products_of_the_set();
    let on_the_salon = at_once(products.products_of_channel(channel("Salon de thé")))
        .unwrap_or_else(|e| panic!("the products: {e}"))
        .unwrap_or_default();
    let mut twice = on_the_salon.clone();
    twice.push(on_the_salon[0].clone());

    assert_eq!(
        comptoir_forecast::mean_cost_rate(&twice),
        comptoir_forecast::mean_cost_rate(&on_the_salon)
    );
    assert_eq!(on_the_salon.len(), 6);
}
