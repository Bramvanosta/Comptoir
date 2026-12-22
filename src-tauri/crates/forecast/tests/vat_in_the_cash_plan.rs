//! The VAT in the cash plan of a forecast (CPT-27.7 AC4): one amount of 1 000 € a month excluding
//! VAT, 12 000 € over the year in twelve equal shares, on a channel whose default rate is 10 %,
//! and one charge of 100 € a month excluding VAT at the default 20 %, read through the use case on
//! the store in memory, at a venue subject to VAT and at one that is not. Every figure is an
//! example of a fictional tea room.

use std::sync::Arc;

use comptoir_forecast::testing::{
    InMemoryForecast, InMemoryProducts, InMemoryVenue, a_channel_id, a_charge, a_forecast, a_sale,
    each_month,
};
use comptoir_forecast::{
    BasketLine, CashMonth, CashPlan, ChargeKind, Estimate, Forecast, PieceCost, Product,
    ProductForTheForecast, ResultPorts, SaleWay, VatOnTheChannel, VatPeriod, read_cash_plan,
    unit_on,
};
use comptoir_journal::ChangeRecorder;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, at_once};
use comptoir_kernel::{Amount, Ratio};
use uuid::Uuid;

/// The time of the unit of these cases.
const NOW: &str = "2026-12-22T09:00:00Z";

fn euros(value: i64) -> Amount {
    Amount::of_euros(Ratio::from(value))
}

/// The forecast of these cases, paying the VAT due each month or each quarter.
fn a_forecast_paying_the_vat(period: VatPeriod) -> Forecast {
    a_forecast()
        .paying_the_vat(Ratio::of(11, 2), period)
        .build()
}

/// The cash plan of the amount and the charge, the channel at 10 %, at this venue.
fn the_cash_plan(forecast: Forecast, venue: &InMemoryVenue) -> CashPlan {
    let amount = a_sale()
        .sold(SaleWay::AmountOverTheYear {
            amount: euros(12_000),
            shares: each_month(Ratio::of(25, 3)),
            hours_per_100_euros: Ratio::zero(),
            last_year_shares: None,
        })
        .build();
    let charge = a_charge()
        .named("Abonnement exemple")
        .of_kind(ChargeKind::EachMonth {
            estimate: Estimate::exactly(euros(100)),
            changes: Vec::new(),
        })
        .build();
    let store = InMemoryForecast::holding(forecast)
        .with_sales(vec![amount])
        .with_charges(vec![charge]);
    let recorder = ChangeRecorder::new(
        Arc::new(FixedClock::at(time(NOW))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    );
    let unit = store.unit(recorder);
    let products = InMemoryProducts::default().taxing(a_channel_id(), Ratio::from(10));
    let ports = ResultPorts {
        forecast: &unit,
        products: &products,
        venue,
    };
    at_once(read_cash_plan(ports))
        .unwrap_or_else(|e| panic!("the cash plan: {e}"))
        .unwrap_or_else(|| panic!("the forecast is started"))
}

fn subject_to_vat() -> InMemoryVenue {
    InMemoryVenue::default().subject_to_vat()
}

/// The VAT paid in each month of a year of the cash plan, from 0 for the first.
fn vat_paid_in(plan: &CashPlan, year: usize) -> Vec<Amount> {
    let paid = |month: &CashMonth| month.flows.vat.clone();
    plan.year(year).iter().map(paid).collect()
}

/// AC4: each month 1 100 € comes in and 120 € goes out, and the 80 € of VAT due of each month is
/// paid the month after: nothing in the first month, 80 € in each other.
#[test]
fn the_vat_of_each_month_is_paid_the_month_after() {
    let plan = the_cash_plan(
        a_forecast_paying_the_vat(VatPeriod::Month),
        &subject_to_vat(),
    );

    for month in &plan.months {
        assert_eq!(month.flows.sales, euros(1_100), "{:?}", month.month);
        assert_eq!(month.flows.charges, euros(120), "{:?}", month.month);
        let vat = month
            .vat
            .as_ref()
            .expect("the VAT of a venue subject to it");
        assert_eq!((&vat.collected, &vat.deductible), (&euros(100), &euros(20)));
    }
    let mut expected = vec![euros(80); 12];
    expected[0] = Amount::zero();
    assert_eq!(vat_paid_in(&plan, 0), expected);
    assert_eq!(vat_paid_in(&plan, 1), vec![euros(80); 12]);
    assert_eq!(vat_paid_in(&plan, 2), vec![euros(80); 12]);
    assert_eq!(plan.end_of_the_year(0), Some(&euros(12 * 980 - 11 * 80)));
}

/// AC4: by quarter, the 240 € due of each quarter of the calendar is paid in April, July and
/// October, then in January of the year after; nothing in the other months.
#[test]
fn the_vat_of_each_quarter_is_paid_in_april_july_and_october() {
    let plan = the_cash_plan(
        a_forecast_paying_the_vat(VatPeriod::Quarter),
        &subject_to_vat(),
    );

    let mut first_year = vec![Amount::zero(); 12];
    for april_july_october in [3, 6, 9] {
        first_year[april_july_october] = euros(240);
    }
    assert_eq!(vat_paid_in(&plan, 0), first_year);
    let mut second_year = first_year.clone();
    second_year[0] = euros(240);
    assert_eq!(vat_paid_in(&plan, 1), second_year);
    let december = plan.year(0).last().and_then(|month| month.vat.as_ref());
    assert_eq!(december.map(|vat| vat.owed.clone()), Some(euros(240)));
}

/// AC4: at a venue not subject to VAT, no VAT is computed: 1 000 € comes in and 100 € goes out
/// each month, nothing is paid.
#[test]
fn a_venue_not_subject_to_vat_computes_no_vat() {
    let plan = the_cash_plan(
        a_forecast_paying_the_vat(VatPeriod::Month),
        &InMemoryVenue::default(),
    );

    for month in &plan.months {
        assert_eq!(month.flows.sales, euros(1_000));
        assert_eq!(month.flows.charges, euros(100));
        assert_eq!(month.flows.vat, Amount::zero());
        assert_eq!(month.vat, None);
    }
    assert!(
        plan.financing_plan
            .iter()
            .all(|year| year.vat_owed.is_zero())
    );
}

/// AC3 and AC5 at a venue subject to VAT: each month ends at its beginning and its flow, and each
/// year's financing plan, counting the VAT owed over the year, changes the cash as its cash plan
/// does.
#[test]
fn the_financing_plan_counts_the_vat_owed_over_the_year() {
    for period in [VatPeriod::Month, VatPeriod::Quarter] {
        let plan = the_cash_plan(a_forecast_paying_the_vat(period), &subject_to_vat());

        for month in &plan.months {
            assert_eq!(month.end, month.beginning.plus(&month.flows.flow()));
        }
        for (year, financing) in plan.financing_plan.iter().enumerate() {
            let of_the_year = plan.year(year);
            let change = (of_the_year.last().map(|last| &last.end))
                .map(|end| end.minus(&of_the_year[0].beginning));
            assert_eq!(
                Some(financing.change_of_the_cash()),
                change,
                "{period:?} {year}"
            );
        }
        let first = &plan.financing_plan[0];
        let owed = match period {
            VatPeriod::Month => euros(80),
            VatPeriod::Quarter => euros(240),
        };
        assert_eq!(first.vat_owed, owed);
    }
}

/// The glossary's turnover at a venue subject to VAT: a product priced 6,90 € at 10 % on its
/// channel brings 6,90 € / 1,1 and collects the rest; at a venue not subject to VAT, 6,90 €.
#[test]
fn a_product_brings_its_price_without_its_vat() {
    let tart = Product::Recipe(Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0f31).into());
    let products = [ProductForTheForecast {
        product: tart,
        name: "Tartelette exemple".to_string(),
        price: Amount::of_cents(690),
        vat_rate: Ratio::from(10),
        cost: PieceCost {
            material: Amount::of_cents(110),
            energy: Amount::zero(),
            packaging: Amount::zero(),
            flat_amount: Amount::zero(),
            working_time: Ratio::zero(),
            missing: Vec::new(),
        },
    }];
    let sale = a_sale()
        .sold(SaleWay::VisitorsAndBasket {
            visitors_in_winter: Ratio::from(10),
            visitors_in_summer: Ratio::from(10),
            basket: vec![BasketLine {
                id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0f32).into(),
                product: tart,
                quantity: Ratio::one(),
            }],
        })
        .build();
    let subject = VatOnTheChannel::SubjectToVat {
        default_rate: Some(Ratio::from(10)),
    };

    let at_a_vat_venue = unit_on(&sale, &products, None, &subject);
    let elsewhere = unit_on(&sale, &products, None, &VatOnTheChannel::NotSubjectToVat);

    let excluding = Amount::of_euros(Ratio::of(69, 11));
    assert_eq!(at_a_vat_venue.value, excluding);
    assert_eq!(at_a_vat_venue.vat, Amount::of_cents(690).minus(&excluding));
    assert_eq!(elsewhere.value, Amount::of_cents(690));
    assert_eq!(elsewhere.vat, Amount::zero());
}
