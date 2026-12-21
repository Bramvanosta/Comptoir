//! The charges and the staff of the forecast of the example data over its three years (CPT-27.4
//! AC2 and AC3): a charge of each month as dated, its change counting from its month, removed or
//! refused on a month changed already; a share of sales from the sales of its month, a sale deleted
//! no longer counted; a charge of each year, the start and the staff, each figure exact as the
//! fourth part of `reference-cases.md` writes it and rounded as the ticket writes it. Every figure
//! is an example of a fictional tea room.

mod support;

use comptoir_example_data::{forecast_id, rounded};
use comptoir_forecast::{
    Charge, ChargeFigures, ChargeId, ChargeOutcome, ChargesOfTheYears, DatedChange, Month,
    ProductsForTheForecast, Sale, SaleUnit, SaleWay, SalesOfTheYear, unit_of,
};
use comptoir_journal::testing::at_once;
use comptoir_kernel::{Amount, Ratio};
use support::{
    brunch, carte_bancaire, charge_of_the_set, hygiene, loyer, renfort, the_charges_of_the_set,
    the_forecast_of_the_set, the_products_of_the_set, the_sales_of_the_set, the_staff_of_the_set,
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

/// These sales of the set month by month over the first year.
fn the_year_of(sales: Vec<Sale>) -> SalesOfTheYear {
    let with_units: Vec<(Sale, SaleUnit)> = sales
        .into_iter()
        .map(|sale| {
            let unit = unit(&sale);
            (sale, unit)
        })
        .collect();
    SalesOfTheYear::of(&the_forecast_of_the_set(), &with_units)
}

/// These charges of the set and its staff over the three years, on these sales.
fn the_years_of(charges: &[Charge], sales: Vec<Sale>) -> ChargesOfTheYears {
    ChargesOfTheYears::of(
        &the_forecast_of_the_set(),
        charges,
        &the_staff_of_the_set(),
        &the_year_of(sales),
    )
}

fn the_years() -> ChargesOfTheYears {
    the_years_of(&the_charges_of_the_set(), the_sales_of_the_set())
}

fn the_charge(id: ChargeId) -> Charge {
    the_charges_of_the_set()
        .into_iter()
        .find(|charge| charge.id() == id)
        .unwrap_or_else(|| panic!("the set has the charge {id}"))
}

fn month(year: i32, of: u32) -> Month {
    Month::of(year, of).unwrap_or_else(|| panic!("{year}-{of} is a month"))
}

fn euros(value: i64) -> Amount {
    Amount::of_euros(Ratio::from(value))
}

/// An amount to the cent, as the ticket writes it: `cents(4_232)` is 42,32 €.
fn cents(value: i64) -> Ratio {
    Ratio::of(value, 100)
}

fn to_the_cent(amount: &Amount) -> Ratio {
    rounded(amount.euros(), 2)
}

/// What a charge counts each month of the three years.
fn each_month(years: &ChargesOfTheYears, id: ChargeId) -> Vec<(Month, Amount)> {
    let charge = years
        .charge(id)
        .unwrap_or_else(|| panic!("the years have the charge {id}"));
    let ChargeFigures::EachMonth(months) = &charge.figures else {
        panic!("a charge of each month");
    };
    months.clone()
}

/// The rent: 400 € each month of 2027 and 2028, 450 € each month of 2029.
fn the_rent_as_dated() -> Vec<(Month, Amount)> {
    (2027..=2029)
        .flat_map(|year| (1..=12).map(move |of| (year, of)))
        .map(|(year, of)| {
            let amount = if year < 2029 { 400 } else { 450 };
            (month(year, of), euros(amount))
        })
        .collect()
}

// AC2: a charge of each month as dated.

/// AC2: the rent is 400 € each month of 2027 and 2028 and 450 € from January 2029, its change
/// counting from its month.
#[test]
fn the_rent_rises_from_the_month_of_its_change() {
    let years = the_years();

    let rent = each_month(&years, loyer());

    assert_eq!(rent.len(), 36);
    assert_eq!(rent, the_rent_as_dated());
    let by_year: Vec<Option<Amount>> = (0..3)
        .map(|year| years.charge(loyer()).and_then(|rent| rent.year(year)))
        .collect();
    assert_eq!(
        by_year,
        [Some(euros(4_800)), Some(euros(4_800)), Some(euros(5_400))]
    );
}

/// AC2: the rent without its change is 400 € every month of the three years.
#[test]
fn the_rent_without_its_change_stays_at_400_euros() {
    let rent = the_charge(loyer());
    let change = rent.changes()[0].id;

    let without = rent
        .without_change(change)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let years = the_years_of(std::slice::from_ref(&without), the_sales_of_the_set());

    assert!(without.changes().is_empty());
    let months = each_month(&years, loyer());
    assert_eq!(months.len(), 36);
    assert!(months.iter().all(|(_, amount)| *amount == euros(400)));
    let refused = without.without_change(change).expect_err("no such change");
    assert_eq!(refused.outcome, ChargeOutcome::UnknownChange);
}

/// AC2: a second change of the rent from January 2029 is refused `month_already_changed`; one from
/// another month is kept in the order of the months.
#[test]
fn refuses_a_second_change_on_the_same_month() {
    let rent = the_charge(loyer());
    let second = |from: Month| DatedChange {
        id: forecast_id::charge_change(2).into(),
        from,
        amount: euros(500),
    };

    let refused = rent
        .with_change(second(month(2029, 1)))
        .expect_err("the month is changed already");
    let earlier = rent
        .with_change(second(month(2028, 7)))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    assert_eq!(refused.outcome, ChargeOutcome::MonthAlreadyChanged);
    let froms: Vec<Month> = earlier.changes().iter().map(|change| change.from).collect();
    assert_eq!(froms, [month(2028, 7), month(2029, 1)]);
    assert_eq!(earlier.amount_in(month(2028, 6)), Some(euros(400)));
    assert_eq!(earlier.amount_in(month(2028, 7)), Some(euros(500)));
    assert_eq!(earlier.amount_in(month(2029, 1)), Some(euros(450)));
    let insurance = the_charge(charge_of_the_set(3));
    let not_of_each_month = the_charge(carte_bancaire())
        .with_change(second(month(2028, 1)))
        .expect_err("a share has no change");
    assert_eq!(
        not_of_each_month.outcome,
        ChargeOutcome::NotAChargeOfEachMonth
    );
    assert_eq!(insurance.amount_in(month(2029, 12)), Some(euros(170)));
}

// AC3: the shares of sales from the sales of their month.

/// AC3: in February the card is 1,75 % of the salon, the brunch and the goûters, 42,32 €, and
/// hygiene and upkeep 1 % of all, 38,14 €; over the year 687,01 € and 546,14 €.
#[test]
fn the_shares_of_february_and_of_the_year() {
    let years = the_years();
    let in_february = |id: ChargeId| {
        let share = years
            .charge(id)
            .and_then(|c| c.in_the_month(month(2027, 2)));
        share
            .unwrap_or_else(|| panic!("the share {id} in February"))
            .clone()
    };

    let card = in_february(carte_bancaire());
    let hygiene_and_upkeep = in_february(hygiene());

    assert_eq!(card.euros(), &Ratio::of(42_315, 1_000));
    assert_eq!(to_the_cent(&card), cents(4_232));
    assert_eq!(hygiene_and_upkeep.euros(), &cents(3_814));
    let of_the_year = |id: ChargeId| {
        let year = years.charge(id).and_then(|c| c.year(0));
        to_the_cent(&year.unwrap_or_else(|| panic!("the share {id} over the year")))
    };
    assert_eq!(of_the_year(carte_bancaire()), cents(68_701));
    assert_eq!(of_the_year(hygiene()), cents(54_614));
}

/// AC3: once the brunch is deleted, the card no longer counts it: 1,75 % of the salon and the
/// goûters in February, 36,19 €, and hygiene and upkeep 1 % of what is left, 34,64 €.
#[test]
fn a_share_no_longer_counts_a_sale_deleted() {
    let without_the_brunch: Vec<Sale> = the_sales_of_the_set()
        .into_iter()
        .filter(|sale| sale.id() != brunch())
        .collect();

    let years = the_years_of(&the_charges_of_the_set(), without_the_brunch);
    let in_february = |id: ChargeId| {
        let share = years
            .charge(id)
            .and_then(|c| c.in_the_month(month(2027, 2)));
        to_the_cent(share.unwrap_or_else(|| panic!("the share {id} in February")))
    };

    assert_eq!(in_february(carte_bancaire()), cents(3_619));
    assert_eq!(in_february(hygiene()), cents(3_464));
}

// The other kinds and the staff over the three years.

/// The CFE is 600 € each year, paid in December; the start is 1 650 € in January 2027, 250 € of
/// it a charge; the five charges of each month keep 1 080 € a month in 2027 and 1 130 € from 2029.
#[test]
fn the_charges_of_each_year_the_start_and_those_of_each_month() {
    let years = the_years();

    let cfe = years
        .charge(charge_of_the_set(6))
        .map(|c| c.figures.clone());
    assert_eq!(
        cfe,
        Some(ChargeFigures::EachYear {
            month: 12,
            years: [euros(600), euros(600), euros(600)],
        })
    );
    let starts: Vec<(Amount, bool)> = (10..=12)
        .filter_map(
            |count| match &years.charge(charge_of_the_set(count))?.figures {
                ChargeFigures::Start {
                    month: of,
                    amount,
                    is_a_charge,
                } if *of == month(2027, 1) => Some((amount.clone(), *is_a_charge)),
                _ => None,
            },
        )
        .collect();
    assert_eq!(
        starts,
        [(euros(800), false), (euros(600), false), (euros(250), true)]
    );
    let of_each_month = |of: Month| {
        (1..=5)
            .filter_map(|count| years.charge(charge_of_the_set(count))?.in_the_month(of))
            .fold(Amount::zero(), |total, amount| total.plus(amount))
    };
    assert_eq!(of_each_month(month(2027, 1)), euros(1_080));
    assert_eq!(of_each_month(month(2028, 12)), euros(1_080));
    assert_eq!(of_each_month(month(2029, 1)), euros(1_130));
}

/// The summer help works 65 h in July and in August, 1 137,50 € each, 130 h and 2 275,00 € in the
/// first year, and the same in years 2 and 3.
#[test]
fn the_staff_each_month_of_the_three_years() {
    let years = the_years();
    let help = years
        .staff_member(renfort())
        .unwrap_or_else(|| panic!("the staff of the set"));

    let worked: Vec<(Month, Ratio, Ratio)> = (help.months.iter())
        .filter(|month| !month.hours.is_zero())
        .map(|of| (of.month, of.hours.clone(), of.cost.euros().clone()))
        .collect();

    let expected: Vec<(Month, Ratio, Ratio)> = (2027..=2029)
        .flat_map(|year| [month(year, 7), month(year, 8)])
        .map(|of| (of, Ratio::from(65), cents(113_750)))
        .collect();
    assert_eq!(worked, expected);
    assert_eq!(help.months.len(), 36);
    for year in 0..3 {
        assert_eq!(help.year(year), (Ratio::from(130), euros(2_275)));
    }
}
