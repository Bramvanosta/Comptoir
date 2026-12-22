//! An incomplete cost in the forecast (CPT-27.9 AC1 to AC5): the forecast of the example data in
//! the store in memory, its venue made not subject to VAT, with and without "Commandes de fêtes",
//! an amount over the year on Commande whose cost follows the entremets, which misses the purée de
//! framboise without an offer and the step of "Four à sole", a name without an appliance. A sale
//! whose cost leaves something out is computed with what the rest costs, and every figure computed
//! from it says its bound. Every figure is an example of a fictional tea room.

mod support;

use std::sync::Arc;

use comptoir_example_data::rounded;
use comptoir_forecast::testing::{InMemoryForecast, InMemoryProducts};
use comptoir_forecast::{
    AssumptionSource, Bound, Bounds, CashPlan, Charge, ContributionBase, Forecast,
    ForecastDescription, MissingInAUnit, MissingInTheForecast, MissingItem, MissingReason, Product,
    ResultOfTheYears, ResultPorts, Sale, SaleDescription, SaleId, SaleUnit, SaleUnitPorts, SaleWay,
    SalesOfTheYear, SalesOfTheYearPorts, ScenarioComparison, Sensitivity, read_cash_plan,
    read_result_of_the_years, read_sale_unit, read_sales_of_the_year, read_scenario_comparison,
    read_sensitivity,
};
use comptoir_journal::ChangeRecorder;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit, at_once};
use comptoir_kernel::{Amount, Ratio};
use support::{
    channel, fetes, gouters, months, product, prudent, sale_of_the_set, salon,
    the_charges_of_the_set, the_charges_with_the_card_on_fetes, the_financing_of_the_set,
    the_forecast_of_the_set, the_investments_of_the_set, the_products_of_the_set,
    the_products_of_the_set_where, the_sales_of_the_set, the_sales_with_fetes,
    the_scenarios_of_the_set, the_staff_of_the_set, the_venue_of_the_set,
};

/// The time of the unit of these cases.
const NOW: &str = "2026-12-22T09:00:00Z";

/// What the store holds: the forecast, its sales and its charges; the rest is the set's.
struct Held {
    forecast: Forecast,
    sales: Vec<Sale>,
    charges: Vec<Charge>,
}

/// The forecast of the set as it is.
fn the_base() -> Held {
    Held {
        forecast: the_forecast_of_the_set(),
        sales: the_sales_of_the_set(),
        charges: the_charges_of_the_set(),
    }
}

/// The forecast of the set with "Commandes de fêtes", the card taken on it too.
fn with_fetes() -> Held {
    Held {
        forecast: the_forecast_of_the_set(),
        sales: the_sales_with_fetes(),
        charges: the_charges_with_the_card_on_fetes(),
    }
}

fn in_a_unit(held: Held) -> InMemoryWriteUnit<InMemoryForecast> {
    let store = InMemoryForecast::holding(held.forecast)
        .with_sales(held.sales)
        .with_charges(held.charges)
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

fn the_unit_of(held: Held, products: &InMemoryProducts, sale: SaleId) -> SaleUnit {
    let unit = in_a_unit(held);
    let ports = SaleUnitPorts {
        sales: &unit,
        products,
        venue: &the_venue_of_the_set(),
    };
    at_once(read_sale_unit(ports, sale))
        .unwrap_or_else(|e| panic!("the unit: {e}"))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

fn the_sales_of_the_year(held: Held) -> SalesOfTheYear {
    let unit = in_a_unit(held);
    let ports = SalesOfTheYearPorts {
        forecast: &unit,
        products: &the_products_of_the_set(),
        venue: &the_venue_of_the_set(),
    };
    at_once(read_sales_of_the_year(ports))
        .unwrap_or_else(|e| panic!("the sales of the year: {e}"))
        .unwrap_or_else(|| panic!("the forecast is started"))
}

fn the_result_and_the_cash_plan(held: Held) -> (ResultOfTheYears, CashPlan) {
    let unit = in_a_unit(held);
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
    (result, plan)
}

fn compared_with_the_base(held: Held) -> (ScenarioComparison, Sensitivity) {
    let unit = in_a_unit(held);
    let (products, venue) = (the_products_of_the_set(), the_venue_of_the_set());
    let ports = || ResultPorts {
        forecast: &unit,
        products: &products,
        venue: &venue,
    };
    let comparison = at_once(read_scenario_comparison(ports(), prudent()))
        .unwrap_or_else(|e| panic!("the comparison: {e}"))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let sensitivity = at_once(read_sensitivity(ports()))
        .unwrap_or_else(|e| panic!("the sensitivity: {e}"))
        .unwrap_or_else(|| panic!("the forecast is started"));
    (comparison, sensitivity)
}

/// An amount rounded to the cent, as the criteria write it.
fn cents(amount: &Amount) -> Ratio {
    rounded(amount.euros(), 2)
}

/// An amount the criteria write in cents: `written(5_821_390)` is 58 213,90 €.
fn written(cents: i64) -> Ratio {
    Ratio::of(cents, 100)
}

fn entremets() -> Product {
    product("Entremets framboise pistache")
}

/// The two items the entremets misses, as the set's full cost case writes them.
fn puree_and_four() -> (MissingItem, MissingItem) {
    let [puree, four]: [MissingItem; 2] = support::missing_of("Entremets framboise pistache")
        .try_into()
        .unwrap_or_else(|_| panic!("the entremets misses two items"));
    (puree, four)
}

/// Every bound of a forecast whose costs are all complete.
fn exact(bounds: Bounds) -> bool {
    [
        bounds.of_the_costs(),
        bounds.of_what_is_left(),
        bounds.of_the_contributions(),
        bounds.of_the_break_even(),
        bounds.of_the_cash(),
    ]
    .iter()
    .all(|bound| *bound == Bound::Exact)
}

/// AC1: the base of the set is complete: every sale's cost, the result, its break-even, the cash
/// plan, each scenario and the sensitivity, every figure exact and nothing missing.
#[test]
fn the_base_of_the_set_is_complete_and_misses_nothing() {
    let sales = the_sales_of_the_year(the_base());
    let (result, plan) = the_result_and_the_cash_plan(the_base());
    let (comparison, sensitivity) = compared_with_the_base(the_base());
    let lacking = || panic!("the first year breaks even");

    assert!(sales.cost_is_complete());
    assert!(sales.missing().is_empty());
    assert!(
        (sales.sales.iter()).all(|sale| sale.bound_of_the_cost() == Bound::Exact),
        "{:?}",
        sales.sales
    );
    assert!(result.bounds.cost_is_complete());
    assert!(exact(result.bounds));
    assert!(result.missing.is_empty());
    assert_eq!(
        result
            .break_even_without_pay()
            .unwrap_or_else(lacking)
            .bound,
        Bound::Exact
    );
    assert_eq!(
        result.break_even_with_pay().unwrap_or_else(lacking).bound,
        Bound::Exact
    );
    assert!(exact(plan.bounds));
    assert!(exact(comparison.bounds.base) && exact(comparison.bounds.scenario));
    assert!(exact(sensitivity.base.bounds));
    assert!(
        sensitivity
            .sales_at
            .iter()
            .all(|at| exact(at.figures.bounds))
    );
}

/// AC2: the cost of "Commandes de fêtes" follows the five products of Commande at a cost rate of
/// at least 23,56 %, the entremets counted without the purée de framboise and without the oven;
/// what it misses is the purée, without an offer, and "Four à sole", a name without an appliance,
/// at its third step, both held by the entremets and reaching the sale through it.
#[test]
fn the_cost_of_commandes_de_fetes_is_at_least_and_names_what_it_misses() {
    let unit = the_unit_of(with_fetes(), &the_products_of_the_set(), fetes());
    let (puree, four) = puree_and_four();

    let rate = unit
        .cost_rate
        .clone()
        .unwrap_or_else(|| panic!("Commande sells products"));
    assert_eq!(rate, Ratio::of(103_383_083, 4_389_000));
    assert_eq!(rounded(&rate, 2), written(2356));
    assert_eq!(cents(&unit.cost), written(2356));
    assert!(!unit.cost_is_complete());
    assert_eq!(
        (puree.name.as_str(), four.name.as_str()),
        ("Purée de framboise", "Four à sole")
    );
    assert_eq!(puree.reason, MissingReason::NoOffer);
    assert_eq!(
        puree.article.map(Product::Article),
        Some(product("Purée de framboise"))
    );
    assert_eq!(
        four.reason,
        MissingReason::NameWithoutAnAppliance { step: 3 }
    );
    let held_by = |item: &MissingItem| item.recipe.as_ref().map(|recipe| recipe.name.clone());
    assert_eq!(
        held_by(&puree).as_deref(),
        Some("Entremets framboise pistache")
    );
    assert_eq!(
        held_by(&four).as_deref(),
        Some("Entremets framboise pistache")
    );
    let through_the_entremets = |item: &MissingItem| MissingInAUnit::Item {
        product: entremets(),
        item: item.clone(),
    };
    assert_eq!(
        unit.missing,
        [through_the_entremets(&puree), through_the_entremets(&four)]
    );

    let sales = the_sales_of_the_year(with_fetes());
    let of_fetes = sales
        .sale(fetes())
        .unwrap_or_else(|| panic!("the forecast sells the fêtes"));
    assert_eq!(of_fetes.bound_of_the_cost(), Bound::AtLeast);
    assert_eq!(
        sales.sale(salon()).map(|sale| sale.bound_of_the_cost()),
        Some(Bound::Exact)
    );
    assert_eq!(
        sales.missing(),
        [
            MissingInTheForecast {
                missing: through_the_entremets(&puree),
                sales: vec![fetes()],
            },
            MissingInTheForecast {
                missing: through_the_entremets(&four),
                sales: vec![fetes()],
            },
        ]
    );
}

/// AC3: with "Commandes de fêtes", the first year turns over 58 213,90 €, its variable costs at
/// least 10 450,14 €, what is left at most 20 388,89 €, 1 699,07 € a month at most, and its
/// break-even at least 28 685,64 € without pay and 59 967,90 € with it; the cash plan, its lowest
/// at most 5 972,40 € in March, and every year after carry the same bounds.
#[test]
fn the_first_year_with_commandes_de_fetes_is_bounded() {
    let (result, plan) = the_result_and_the_cash_plan(with_fetes());
    let first = result
        .year(0)
        .unwrap_or_else(|| panic!("the result has its first year"));
    let lacking = || panic!("the first year breaks even");
    let without = result.break_even_without_pay().unwrap_or_else(lacking);
    let with = result.break_even_with_pay().unwrap_or_else(lacking);
    let bounds = result.bounds;

    assert!(!bounds.cost_is_complete());
    assert_eq!(cents(&first.turnover), written(5_821_390));
    assert_eq!(
        (bounds.of_the_costs(), cents(&first.variable_costs())),
        (Bound::AtLeast, written(1_045_014))
    );
    assert_eq!(
        (bounds.of_what_is_left(), cents(&first.left())),
        (Bound::AtMost, written(2_038_889))
    );
    let a_month = result.left_a_month(0).unwrap_or_else(|| panic!("a month"));
    assert_eq!(cents(&a_month), written(169_907));
    assert_eq!(
        (without.bound, cents(&without.turnover)),
        (Bound::AtLeast, written(2_868_564))
    );
    assert_eq!(
        (with.bound, cents(&with.turnover)),
        (Bound::AtLeast, written(5_996_790))
    );
    assert_eq!(bounds.of_the_contributions(), Bound::Exact);
    assert_eq!(cents(&first.contributions), written(756_781));
    assert_eq!(result.missing.len(), 2);

    let lowest = plan
        .lowest(0)
        .unwrap_or_else(|| panic!("the first year's months"));
    assert_eq!(plan.bounds, bounds);
    assert_eq!(plan.bounds.of_the_cash(), Bound::AtMost);
    assert_eq!(cents(&lowest.end), written(597_240));
    assert_eq!(lowest.month.to_string(), "2027-03");
    assert_eq!((result.years.len(), plan.financing_plan.len()), (3, 3));
    assert_eq!(result.months.len(), plan.months.len());
}

/// AC3: on the result, the person's contributions are at most, as the result is; on the turnover
/// they stay exact.
#[test]
fn the_contributions_on_the_result_are_at_most() {
    let forecast = the_forecast_of_the_set();
    let on_the_result = Forecast::define(ForecastDescription {
        contribution_base: ContributionBase::Result,
        ..forecast.description()
    })
    .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let (result, plan) = the_result_and_the_cash_plan(Held {
        forecast: on_the_result,
        ..with_fetes()
    });

    assert_eq!(result.bounds.of_the_contributions(), Bound::AtMost);
    assert_eq!(plan.bounds.of_the_contributions(), Bound::AtMost);
    assert_eq!(result.bounds.of_what_is_left(), Bound::AtMost);
}

/// AC4: "Prudent" compared with the base, with "Commandes de fêtes", keeps the bounds of each
/// figure, the base's and the scenario's, as the sensitivity does; and once the purée de framboise
/// is given an offer and a price, the cost of "Commandes de fêtes" is complete but for the oven.
#[test]
fn a_scenario_keeps_the_bounds_and_the_oven_stays_missing_once_the_puree_has_a_price() {
    let (comparison, sensitivity) = compared_with_the_base(with_fetes());
    for bounds in [comparison.bounds.base, comparison.bounds.scenario] {
        assert_eq!(
            (
                bounds.of_the_costs(),
                bounds.of_what_is_left(),
                bounds.of_the_cash()
            ),
            (Bound::AtLeast, Bound::AtMost, Bound::AtMost)
        );
    }
    assert!(!sensitivity.base.bounds.cost_is_complete());
    assert!(
        (sensitivity.sales_at.iter()).all(|at| !at.figures.bounds.cost_is_complete()),
        "{sensitivity:?}"
    );

    // An offer of the purée at 12,00 € the kilogram, an example: its 400 g, 4,80 € a batch of two
    // pieces, add 2,40 € to a piece of the entremets.
    let (puree, four) = puree_and_four();
    let priced = the_products_of_the_set_where(|product| {
        if product.product == entremets() {
            product.cost.material = product.cost.material.plus(&Amount::of_cents(240));
            product.cost.missing.retain(|item| *item != puree);
        }
    });
    let unit = the_unit_of(with_fetes(), &priced, fetes());

    assert!(!unit.cost_is_complete());
    assert_eq!(
        unit.missing,
        [MissingInAUnit::Item {
            product: entremets(),
            item: four,
        }]
    );
}

/// AC5: a sale on Événement, which sells no product in the set, costs nothing at least, missing
/// "aucun produit sur ce canal".
#[test]
fn a_sale_on_a_channel_without_a_product_costs_nothing_at_least() {
    let evenement = channel("Événement");
    let on_evenement = Sale::define(SaleDescription {
        id: sale_of_the_set(6),
        name: "Privatisations".to_string(),
        channel_id: evenement,
        way: SaleWay::AmountOverTheYear {
            amount: Amount::of_euros(Ratio::from(2000)),
            shares: months(&vec![Ratio::of(100, 12); 12]),
            hours_per_100_euros: Ratio::one(),
            last_year_shares: None,
        },
        source: AssumptionSource::ToEstimate,
        note: None,
        last_year: None,
        ..the_sale(gouters()).description()
    })
    .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let mut sales = the_sales_of_the_set();
    sales.push(on_evenement.clone());
    let held = || Held {
        sales: sales.clone(),
        ..the_base()
    };

    let unit = the_unit_of(held(), &the_products_of_the_set(), on_evenement.id());

    assert_eq!(unit.cost, Amount::zero());
    assert_eq!(unit.cost_rate, None);
    assert!(!unit.cost_is_complete());
    assert_eq!(
        unit.missing,
        [MissingInAUnit::NoProductOnTheChannel(evenement)]
    );
    let (result, _) = the_result_and_the_cash_plan(held());
    assert_eq!(
        result.missing,
        [MissingInTheForecast {
            missing: MissingInAUnit::NoProductOnTheChannel(evenement),
            sales: vec![on_evenement.id()],
        }]
    );
    assert_eq!(result.bounds.of_the_costs(), Bound::AtLeast);
}

fn the_sale(id: SaleId) -> Sale {
    (the_sales_of_the_set().into_iter())
        .find(|sale| sale.id() == id)
        .unwrap_or_else(|| panic!("the set has the sale {id}"))
}
