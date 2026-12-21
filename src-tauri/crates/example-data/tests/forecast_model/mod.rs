//! The forecast of the set worked out again from the set alone, exact, so that the fourth part of
//! `reference-cases.md` is proven against it (CPT-27.19): the cost of each product from its
//! recipe's case of the first part, its steps and its channel, then each sale month by month, the
//! result, the loans, the cash plan and the financing plan of three years, under a scenario.

use comptoir_example_data::{
    ExampleChargeKind, ExampleData, ExampleForecast, ExampleMonth, ExampleProduct, ExampleRecipe,
    ExampleSaleWay, ExampleScenario, ExampleScenarioChange, ExampleSeason, ExampleSharedSales,
    reference_cases,
};
use comptoir_kernel::{Amount, CalendarDay, Quantity, Ratio, Sign, Unit, UnitPrice};
use uuid::Uuid;

const MINUTES_IN_AN_HOUR: i64 = 60;
const MONTHS_IN_A_YEAR: usize = 12;
const YEARS: usize = 3;
const HUNDRED: i64 = 100;

pub fn percent(value: &Ratio) -> Ratio {
    value.times(&Ratio::of(1, HUNDRED))
}

fn over(value: &Ratio, divisor: &Ratio) -> Ratio {
    value.divided_by(divisor).expect("a divisor above zero")
}

fn sum<'value>(values: impl IntoIterator<Item = &'value Ratio>) -> Ratio {
    values
        .into_iter()
        .fold(Ratio::zero(), |total, value| total.plus(value))
}

/// An amount rounded half away from zero to the cent, as a loan's payment and interest are.
pub fn to_the_cent(value: &Ratio) -> Ratio {
    Ratio::of(Amount::of_euros(value.clone()).rounded_to_cents(), HUNDRED)
}

fn on_today<'set, T>(
    data: &ExampleData,
    dated: impl Iterator<Item = (&'set CalendarDay, &'set T)>,
) -> &'set T {
    dated
        .filter(|(date, _)| date.compare(&data.today) != Sign::Positive)
        .max_by(|first, second| first.0.compare(second.0).into())
        .map(|(_, value)| value)
        .expect("a setting on the set's today")
}

/// The cost of one piece of an article of the set on its today, by its preferred offer.
fn article_piece(data: &ExampleData, article_id: Uuid) -> Option<Ratio> {
    let offer = data
        .offers
        .iter()
        .find(|offer| offer.article_id == article_id && offer.is_preferred)?;
    let price = on_today(
        data,
        data.purchase_prices
            .iter()
            .filter(|price| price.offer_id == offer.id)
            .map(|price| (&price.date, &price.amount)),
    );
    let unit_price = UnitPrice::of(price, &offer.pack_size).expect("a unit price");
    Some(
        unit_price
            .amount_for(&Quantity::of(1, Unit::Piece), None)
            .expect("an amount for a piece")
            .euros()
            .clone(),
    )
}

fn recipe_of(data: &ExampleData, id: Uuid) -> &ExampleRecipe {
    data.recipes
        .iter()
        .find(|recipe| recipe.id == id)
        .unwrap_or_else(|| panic!("the example data has no recipe {id}"))
}

/// Each recipe a recipe holds at any depth with the share of its batch taken, itself first.
fn shares_of<'set>(
    data: &'set ExampleData,
    recipe: &'set ExampleRecipe,
    share_of_it: &Ratio,
) -> Vec<(&'set ExampleRecipe, Ratio)> {
    let mut shares = vec![(recipe, share_of_it.clone())];
    for component in &recipe.components {
        if let comptoir_example_data::ExampleComponent::Recipe(nested) = component {
            let inside = recipe_of(data, nested.nested_recipe_id);
            let taken = nested
                .quantity
                .in_unit(inside.r#yield.quantity.unit(), None)
                .expect("the unit of its yield");
            let share = over(taken.value(), inside.r#yield.quantity.value());
            shares.extend(shares_of(data, inside, &share.times(share_of_it)));
        }
    }
    shares
}

/// What one piece of a recipe or of an article costs and takes, before its channel: its material,
/// its energy, its working time in minutes, and whether nothing of it is missing.
#[derive(Debug, Clone)]
pub struct Piece {
    pub material: Ratio,
    pub energy: Ratio,
    pub minutes: Ratio,
    pub complete: bool,
}

/// One piece of a recipe: the total of its case of the first part over its yield, the energy of
/// its steps and of its bases' at the venue's price of a kWh, and their working time.
pub fn piece_of_recipe(data: &ExampleData, recipe: &ExampleRecipe) -> Piece {
    let case = reference_cases()
        .into_iter()
        .find(|case| case.recipe == recipe.name)
        .unwrap_or_else(|| panic!("no material cost of {}", recipe.name));
    let pieces = recipe.r#yield.quantity.value();
    assert_eq!(
        recipe.r#yield.quantity.unit(),
        Unit::Piece,
        "{}",
        recipe.name
    );
    let kwh_price = on_today(
        data,
        data.kwh_prices
            .iter()
            .map(|price| (&price.date, &price.amount)),
    )
    .euros()
    .clone();
    let (mut kwh, mut minutes, mut every_appliance) = (Ratio::zero(), Ratio::zero(), true);
    for (inside, share) in shares_of(data, recipe, &Ratio::one()) {
        for step in &inside.steps {
            minutes = minutes.plus(&Ratio::from(step.working_time.unwrap_or(0)).times(&share));
            let Some(name) = step.appliance else {
                continue;
            };
            let Some(appliance) = data.appliances.iter().find(|one| one.name == name) else {
                every_appliance = false;
                continue;
            };
            let hours = Ratio::of(step.appliance_time.expect("its time"), MINUTES_IN_AN_HOUR);
            kwh = kwh.plus(
                &appliance
                    .power
                    .times(&hours)
                    .times(&percent(&appliance.utilisation))
                    .times(&share),
            );
        }
    }
    Piece {
        material: over(case.total.euros(), pieces),
        energy: over(&kwh.times(&kwh_price), pieces),
        minutes: over(&minutes, pieces),
        complete: every_appliance
            && case
                .lines
                .iter()
                .all(|line| line.on_demand || line.cost.is_some()),
    }
}

fn piece_of(data: &ExampleData, product: ExampleProduct) -> Piece {
    match product {
        ExampleProduct::Recipe(id) => piece_of_recipe(data, recipe_of(data, id)),
        ExampleProduct::Article(id) => Piece {
            material: article_piece(data, id).expect("a price of the article"),
            energy: Ratio::zero(),
            minutes: Ratio::zero(),
            complete: true,
        },
    }
}

pub fn name_of(data: &ExampleData, product: ExampleProduct) -> &'static str {
    match product {
        ExampleProduct::Recipe(id) => recipe_of(data, id).name,
        ExampleProduct::Article(id) => {
            data.articles
                .iter()
                .find(|article| article.id == id)
                .expect("its article")
                .name
        }
    }
}

/// A product sold on a channel: its price, its piece, and the costs of its channel for a piece,
/// the packaging it takes and the channel's flat amount.
#[derive(Debug, Clone)]
pub struct Product {
    pub name: &'static str,
    pub channel: &'static str,
    pub price: Ratio,
    pub piece: Piece,
    pub packaging: Ratio,
    pub flat: Ratio,
}

impl Product {
    pub fn channel_costs(&self) -> Ratio {
        self.packaging.plus(&self.flat)
    }

    /// The material, the energy and the costs of its channel.
    pub fn cost(&self) -> Ratio {
        self.piece
            .material
            .plus(&self.piece.energy)
            .plus(&self.channel_costs())
    }

    /// What a variable cost counts of a piece: its cost but the flat amount, a channel fee.
    pub fn cost_of_the_piece(&self) -> Ratio {
        self.cost().minus(&self.flat)
    }

    /// Its cost over its price, in percent.
    pub fn cost_rate(&self) -> Ratio {
        over(&self.cost(), &self.price).times(&Ratio::from(HUNDRED))
    }
}

pub fn product_on(data: &ExampleData, product: ExampleProduct, channel_id: Uuid) -> Product {
    let sale = data
        .sales
        .iter()
        .find(|sale| sale.channel_id == channel_id && sale.product == product)
        .unwrap_or_else(|| panic!("{} is not sold on its channel", name_of(data, product)));
    let channel = data
        .channels
        .iter()
        .find(|channel| channel.id == channel_id)
        .expect("its channel");
    let packaging = sale
        .packaging
        .iter()
        .fold(Ratio::zero(), |total, packaging| {
            total.plus(
                &article_piece(data, packaging.article_id)
                    .expect("a price of the packaging")
                    .times(&packaging.quantity_per_piece),
            )
        });
    Product {
        name: name_of(data, product),
        channel: channel.name,
        price: sale.price.euros().clone(),
        piece: piece_of(data, product),
        packaging,
        flat: channel
            .flat_amount_per_piece
            .as_ref()
            .map_or_else(Ratio::zero, |flat| flat.euros().clone()),
    }
}

/// The products of a channel, each once, in the order of the set's sales.
pub fn products_of_the_channel(data: &ExampleData, channel_id: Uuid) -> Vec<Product> {
    let mut products: Vec<ExampleProduct> = Vec::new();
    for sale in data
        .sales
        .iter()
        .filter(|sale| sale.channel_id == channel_id)
    {
        if !products.contains(&sale.product) {
            products.push(sale.product);
        }
    }
    products
        .into_iter()
        .map(|product| product_on(data, product, channel_id))
        .collect()
}

/// The mean of the cost rates of the products of a channel, in percent, and whether every cost of
/// them is complete.
pub fn cost_rate_of_the_channel(data: &ExampleData, channel_id: Uuid) -> (Ratio, bool) {
    let products = products_of_the_channel(data, channel_id);
    let rates: Vec<Ratio> = products.iter().map(Product::cost_rate).collect();
    (
        over(
            &sum(&rates),
            &Ratio::from(i64::try_from(rates.len()).expect("a count")),
        ),
        products.iter().all(|product| product.piece.complete),
    )
}

/// A sale the base does not hold, added by a case: an amount over the year on a channel.
#[derive(Debug, Clone)]
pub struct AddedSale {
    pub name: &'static str,
    pub channel_id: Uuid,
    pub amount: Ratio,
    pub shares: Vec<Ratio>,
    pub hours_per_100_euros: Ratio,
    /// Whether the shares of sales that name their sales take it.
    pub in_the_named_shares: bool,
}

/// What a scenario changes: every sale at a percentage, on top of the amounts it sets.
#[derive(Debug, Clone)]
pub struct Changes {
    pub every_sale: Ratio,
    pub amounts: Vec<(Uuid, Ratio)>,
    pub added: Option<AddedSale>,
}

impl Changes {
    pub fn none() -> Self {
        Self {
            every_sale: Ratio::one(),
            amounts: Vec::new(),
            added: None,
        }
    }

    pub fn of(scenario: &ExampleScenario) -> Self {
        let mut changes = Self::none();
        for change in &scenario.changes {
            match &change.change {
                ExampleScenarioChange::EverySale { percentage } => {
                    changes.every_sale = changes.every_sale.times(&percent(percentage));
                }
                ExampleScenarioChange::AmountOfASale { sale_id, amount } => {
                    changes.amounts.push((*sale_id, amount.euros().clone()));
                }
            }
        }
        changes
    }

    pub fn at(percentage: i64) -> Self {
        Self {
            every_sale: Ratio::of(percentage, HUNDRED),
            ..Self::none()
        }
    }
}

/// A sale in a month.
#[derive(Debug, Clone)]
pub struct SaleMonth {
    pub units: Ratio,
    pub dates: Ratio,
    pub turnover: Ratio,
    /// The material, the packaging and the energy.
    pub cost: Ratio,
    pub flat: Ratio,
    pub placement: Ratio,
    pub helper: Ratio,
    pub hours: Ratio,
}

impl SaleMonth {
    fn zero() -> Self {
        Self {
            units: Ratio::zero(),
            dates: Ratio::zero(),
            turnover: Ratio::zero(),
            cost: Ratio::zero(),
            flat: Ratio::zero(),
            placement: Ratio::zero(),
            helper: Ratio::zero(),
            hours: Ratio::zero(),
        }
    }
}

/// A sale's unit: what a visitor, a market, a person or 100 € of an amount sells and costs.
#[derive(Debug, Clone)]
pub struct SaleUnit {
    pub value: Ratio,
    pub cost: Ratio,
    pub flat: Ratio,
    pub placement: Ratio,
    /// None for a gathering, whose hours are those of its date.
    pub minutes: Option<Ratio>,
}

/// A sale of the forecast, whatever its way: its name, whether the shares that name their sales
/// take it, its unit and its months.
#[derive(Debug, Clone)]
pub struct Sale {
    pub name: &'static str,
    pub unit: SaleUnit,
    pub months: Vec<SaleMonth>,
    pub complete: bool,
    pub in_the_named_shares: bool,
}

/// A month of the forecast, its sales, its result and its cash.
#[derive(Debug, Clone)]
pub struct Month {
    pub month: ExampleMonth,
    pub sales: Vec<SaleMonth>,
    pub turnover: Ratio,
    pub cost: Ratio,
    pub flat: Ratio,
    pub placement: Ratio,
    /// The share of sales of each charge that takes one, in the order of the charges.
    pub shares: Vec<Ratio>,
    pub variable: Ratio,
    pub charges: Ratio,
    pub charges_paid: Ratio,
    pub staff: Ratio,
    pub start: Ratio,
    pub depreciation: Ratio,
    pub interest: Ratio,
    pub capital: Ratio,
    pub result: Ratio,
    pub contributions: Ratio,
    pub left: Ratio,
    pub start_flow: Ratio,
    pub aid: Ratio,
    pub drawings: Ratio,
    pub flow: Ratio,
    pub end: Ratio,
    pub hours: Ratio,
}

impl Month {
    pub fn channel_fees(&self) -> Ratio {
        self.flat.plus(&self.placement).plus(&sum(&self.shares))
    }

    pub fn margin(&self) -> Ratio {
        self.turnover.minus(&self.variable)
    }
}

/// A payment of a loan.
#[derive(Debug, Clone)]
pub struct Payment {
    pub month: usize,
    pub payment: Ratio,
    pub interest: Ratio,
    pub capital: Ratio,
    pub left: Ratio,
}

/// A loan's payment a month and its schedule, each payment at its month counted from the first.
pub fn schedule(
    amount: &Ratio,
    yearly_rate: &Ratio,
    months: u32,
    deferral: u32,
) -> (Ratio, Vec<Payment>) {
    let rate = percent(yearly_rate).times(&Ratio::of(1, 12));
    let payment = if rate.is_zero() {
        to_the_cent(&over(amount, &Ratio::from(months)))
    } else {
        let grown = (0..months).fold(Ratio::one(), |power, _| {
            power.times(&Ratio::one().plus(&rate))
        });
        to_the_cent(&over(
            &amount.times(&rate).times(&grown),
            &grown.minus(&Ratio::one()),
        ))
    };
    let mut left = amount.clone();
    let payments = (0..months)
        .map(|paid| {
            let interest = to_the_cent(&left.times(&rate));
            let capital = if paid + 1 == months {
                left.clone()
            } else {
                payment.minus(&interest)
            };
            left = left.minus(&capital);
            Payment {
                month: usize::try_from(1 + deferral + paid).expect("a month"),
                payment: interest.plus(&capital),
                interest,
                capital,
                left: left.clone(),
            }
        })
        .collect();
    (payment, payments)
}

/// The month a place of the forecast is, from its first month.
pub fn month_at(first: ExampleMonth, place: usize) -> ExampleMonth {
    let months = usize::try_from(first.month).expect("a month") - 1 + place;
    ExampleMonth {
        year: first.year + i32::try_from(months / MONTHS_IN_A_YEAR).expect("a year"),
        month: u32::try_from(months % MONTHS_IN_A_YEAR).expect("a month") + 1,
    }
}

fn place_of(first: ExampleMonth, month: ExampleMonth) -> usize {
    usize::try_from((month.year - first.year) * 12 + i32::try_from(month.month).expect("a month"))
        .expect("a month after the first")
        - usize::try_from(first.month).expect("a month")
}

fn sales_of(data: &ExampleData, forecast: &ExampleForecast, changes: &Changes) -> Vec<Sale> {
    let settings = &forecast.settings;
    let growth: Vec<Ratio> = (0..YEARS)
        .map(|year| {
            settings.changes_of_the_years[..year]
                .iter()
                .fold(Ratio::one(), |growth, change| {
                    growth.times(&Ratio::one().plus(&percent(change)))
                })
        })
        .collect();
    let factor = |place: usize| growth[place / MONTHS_IN_A_YEAR].times(&changes.every_sale);
    let calendar = |place: usize| &forecast.calendar[place % MONTHS_IN_A_YEAR];
    let of_the_season = |place: usize, winter: &Ratio, summer: &Ratio| match calendar(place).season
    {
        Some(ExampleSeason::Winter) => winter.clone(),
        Some(ExampleSeason::Summer) => summer.clone(),
        None => Ratio::zero(),
    };
    let places = 0..YEARS * MONTHS_IN_A_YEAR;
    let mut sales: Vec<Sale> = forecast
        .sales
        .iter()
        .map(|sale| {
            let in_the_named_shares = forecast.charges.iter().any(|charge| {
                matches!(&charge.kind, ExampleChargeKind::ShareOfSales { sales: ExampleSharedSales::Named(ids), .. } if ids.contains(&sale.id))
            });
            let (unit, complete, months): (SaleUnit, bool, Vec<SaleMonth>) = match &sale.way {
                ExampleSaleWay::VisitorsAndBasket {
                    visitors_in_winter,
                    visitors_in_summer,
                    basket,
                } => {
                    let lines: Vec<(Product, &Ratio)> = basket
                        .iter()
                        .map(|line| (product_on(data, line.product, sale.channel_id), &line.quantity))
                        .collect();
                    let of = |figure: fn(&Product) -> Ratio| {
                        lines.iter().fold(Ratio::zero(), |total, (product, quantity)| {
                            total.plus(&figure(product).times(quantity))
                        })
                    };
                    let unit = SaleUnit {
                        value: of(|product| product.price.clone()),
                        cost: of(Product::cost_of_the_piece),
                        flat: of(|product| product.flat.clone()),
                        placement: Ratio::zero(),
                        minutes: Some(of(|product| product.piece.minutes.clone())),
                    };
                    let months = places
                        .clone()
                        .map(|place| {
                            let visitors = calendar(place)
                                .days_open
                                .times(&of_the_season(place, visitors_in_winter, visitors_in_summer))
                                .times(&factor(place));
                            per_units(&unit, &visitors)
                        })
                        .collect();
                    (unit, lines.iter().all(|(product, _)| product.piece.complete), months)
                }
                ExampleSaleWay::ByMarket {
                    pieces,
                    placement,
                    markets,
                } => {
                    let lines: Vec<(Product, &Ratio)> = pieces
                        .iter()
                        .map(|line| (product_on(data, line.product, sale.channel_id), &line.pieces))
                        .collect();
                    let of = |figure: fn(&Product) -> Ratio| {
                        lines.iter().fold(Ratio::zero(), |total, (product, pieces)| {
                            total.plus(&figure(product).times(pieces))
                        })
                    };
                    let unit = SaleUnit {
                        value: of(|product| product.price.clone()),
                        cost: of(Product::cost_of_the_piece),
                        flat: of(|product| product.flat.clone()),
                        placement: placement.euros().clone(),
                        minutes: Some(of(|product| product.piece.minutes.clone())),
                    };
                    let months = places
                        .clone()
                        .map(|place| {
                            per_units(
                                &unit,
                                &markets[place % MONTHS_IN_A_YEAR].times(&factor(place)),
                            )
                        })
                        .collect();
                    (unit, lines.iter().all(|(product, _)| product.piece.complete), months)
                }
                ExampleSaleWay::Gathering {
                    price_per_person,
                    people_in_winter,
                    people_in_summer,
                    formula,
                    dates,
                    hours_per_date,
                    helper,
                } => {
                    let piece = piece_of_recipe(data, recipe_of(data, *formula));
                    let unit = SaleUnit {
                        value: price_per_person.euros().clone(),
                        cost: piece.material.plus(&piece.energy),
                        flat: Ratio::zero(),
                        placement: Ratio::zero(),
                        minutes: None,
                    };
                    let helper_a_date = helper
                        .as_ref()
                        .map_or_else(Ratio::zero, |helper| helper.cost_per_date.euros().clone());
                    let months = places
                        .clone()
                        .map(|place| {
                            let dates_of_the_month = if calendar(place).season.is_some() {
                                dates[place % MONTHS_IN_A_YEAR].clone()
                            } else {
                                Ratio::zero()
                            };
                            let people = dates_of_the_month
                                .times(&of_the_season(place, people_in_winter, people_in_summer))
                                .times(&factor(place));
                            SaleMonth {
                                dates: dates_of_the_month.clone(),
                                helper: dates_of_the_month.times(&helper_a_date),
                                hours: dates_of_the_month.times(hours_per_date),
                                ..per_units(&unit, &people)
                            }
                        })
                        .collect();
                    (unit, piece.complete, months)
                }
                ExampleSaleWay::AmountOverTheYear {
                    amount,
                    shares,
                    hours_per_100_euros,
                    ..
                } => {
                    let base = changes
                        .amounts
                        .iter()
                        .find(|(id, _)| *id == sale.id)
                        .map_or_else(|| amount.euros().clone(), |(_, set)| set.clone());
                    over_the_year(data, sale.channel_id, &base, shares, hours_per_100_euros, &factor)
                }
            };
            Sale {
                name: sale.name,
                unit,
                months,
                complete,
                in_the_named_shares,
            }
        })
        .collect();
    if let Some(added) = &changes.added {
        let (unit, complete, months) = over_the_year(
            data,
            added.channel_id,
            &added.amount,
            &added.shares,
            &added.hours_per_100_euros,
            &factor,
        );
        sales.push(Sale {
            name: added.name,
            unit,
            months,
            complete,
            in_the_named_shares: added.in_the_named_shares,
        });
    }
    sales
}

fn per_units(unit: &SaleUnit, units: &Ratio) -> SaleMonth {
    SaleMonth {
        units: units.clone(),
        dates: Ratio::zero(),
        turnover: unit.value.times(units),
        cost: unit.cost.times(units),
        flat: unit.flat.times(units),
        placement: unit.placement.times(units),
        helper: Ratio::zero(),
        hours: unit.minutes.as_ref().map_or_else(Ratio::zero, |minutes| {
            minutes
                .times(units)
                .times(&Ratio::of(1, MINUTES_IN_AN_HOUR))
        }),
    }
}

fn over_the_year(
    data: &ExampleData,
    channel_id: Uuid,
    amount: &Ratio,
    shares: &[Ratio],
    hours_per_100_euros: &Ratio,
    factor: &dyn Fn(usize) -> Ratio,
) -> (SaleUnit, bool, Vec<SaleMonth>) {
    let (rate, complete) = cost_rate_of_the_channel(data, channel_id);
    let hundred = Ratio::from(HUNDRED);
    let unit = SaleUnit {
        value: hundred.clone(),
        cost: rate.clone(),
        flat: Ratio::zero(),
        placement: Ratio::zero(),
        minutes: Some(hours_per_100_euros.times(&Ratio::from(MINUTES_IN_AN_HOUR))),
    };
    let months = (0..YEARS * MONTHS_IN_A_YEAR)
        .map(|place| {
            let turnover = amount
                .times(&factor(place))
                .times(&percent(&shares[place % MONTHS_IN_A_YEAR]));
            SaleMonth {
                turnover: turnover.clone(),
                cost: turnover.times(&percent(&rate)),
                hours: over(&turnover, &hundred).times(hours_per_100_euros),
                ..SaleMonth::zero()
            }
        })
        .collect();
    (unit, complete, months)
}

/// The forecast worked out over its three years under some changes.
#[derive(Debug, Clone)]
pub struct Worked {
    pub sales: Vec<Sale>,
    pub months: Vec<Month>,
    pub loans: Vec<(Ratio, Vec<Payment>)>,
    pub complete: bool,
}

impl Worked {
    pub fn year(&self, year: usize) -> &[Month] {
        &self.months[year * MONTHS_IN_A_YEAR..(year + 1) * MONTHS_IN_A_YEAR]
    }
}

pub fn total(months: &[Month], figure: fn(&Month) -> Ratio) -> Ratio {
    months
        .iter()
        .fold(Ratio::zero(), |sum, month| sum.plus(&figure(month)))
}

pub fn work_out(data: &ExampleData, changes: &Changes) -> Worked {
    let forecast = &data.forecast;
    let settings = &forecast.settings;
    let first = settings.first_month;
    let sales = sales_of(data, forecast, changes);
    let loans: Vec<(Ratio, Vec<Payment>)> = forecast
        .financing
        .loans
        .iter()
        .map(|loan| {
            schedule(
                loan.amount.euros(),
                &loan.yearly_rate,
                loan.months,
                loan.deferral_months,
            )
        })
        .collect();
    let first_open = forecast
        .calendar
        .iter()
        .position(|month| !month.days_open.is_zero())
        .expect("a month open");
    let depreciation = forecast
        .investments
        .iter()
        .filter_map(|investment| {
            investment
                .depreciation_years
                .map(|years| over(investment.estimate.kept.euros(), &Ratio::from(years * 12)))
        })
        .fold(Ratio::zero(), |total, a_month| total.plus(&a_month));
    let mut end = Ratio::zero();
    let months = (0..YEARS * MONTHS_IN_A_YEAR)
        .map(|place| {
            let month = month_at(first, place);
            let of_the_month: Vec<SaleMonth> = sales
                .iter()
                .map(|sale| sale.months[place].clone())
                .collect();
            let of = |figure: fn(&SaleMonth) -> &Ratio| sum(of_the_month.iter().map(figure));
            let turnover = of(|sale| &sale.turnover);
            let (mut charges, mut charges_paid, mut start, mut start_flow) =
                (Ratio::zero(), Ratio::zero(), Ratio::zero(), Ratio::zero());
            let mut shares = Vec::new();
            for charge in &forecast.charges {
                match &charge.kind {
                    ExampleChargeKind::EachMonth { estimate, changes } => {
                        let amount = changes
                            .iter()
                            .filter(|change| change.from <= month)
                            .max_by_key(|change| change.from)
                            .map_or(&estimate.kept, |change| &change.amount)
                            .euros();
                        charges = charges.plus(amount);
                        charges_paid = charges_paid.plus(amount);
                    }
                    ExampleChargeKind::EachYear {
                        estimate,
                        month: paid_in,
                        ..
                    } => {
                        charges = charges.plus(&over(estimate.kept.euros(), &Ratio::from(12)));
                        if *paid_in == month.month {
                            charges_paid = charges_paid.plus(estimate.kept.euros());
                        }
                    }
                    ExampleChargeKind::ShareOfSales { rate, sales: on } => {
                        let base = sales
                            .iter()
                            .zip(&of_the_month)
                            .filter(|(sale, _)| match on {
                                ExampleSharedSales::Every => true,
                                ExampleSharedSales::Named(_) => sale.in_the_named_shares,
                            })
                            .fold(Ratio::zero(), |total, (_, month)| {
                                total.plus(&month.turnover)
                            });
                        shares.push(base.times(&percent(rate)));
                    }
                    ExampleChargeKind::Start {
                        amount,
                        is_a_charge,
                    } => {
                        if place == 0 {
                            start_flow = start_flow.minus(amount.euros());
                            if *is_a_charge {
                                start = start.plus(amount.euros());
                            }
                        }
                    }
                }
            }
            if place == 0 {
                start_flow = start_flow
                    .plus(forecast.financing.own_contribution.euros())
                    .plus(&sum(forecast
                        .financing
                        .loans
                        .iter()
                        .map(|loan| loan.amount.euros())))
                    .minus(&sum(forecast
                        .investments
                        .iter()
                        .map(|investment| investment.estimate.kept.euros())));
            }
            let aid = sum(forecast
                .financing
                .aids
                .iter()
                .filter(|aid| place_of(first, aid.month) == place)
                .map(|aid| aid.amount.euros()));
            let staff = forecast
                .staff
                .iter()
                .fold(of(|sale| &sale.helper), |total, person| {
                    total.plus(
                        &person
                            .hourly_cost
                            .euros()
                            .times(&person.hours[place % MONTHS_IN_A_YEAR]),
                    )
                });
            let paid: Vec<&Payment> = loans
                .iter()
                .filter_map(|(_, payments)| payments.iter().find(|payment| payment.month == place))
                .collect();
            let interest = sum(paid.iter().map(|payment| &payment.interest));
            let capital = sum(paid.iter().map(|payment| &payment.capital));
            let cost = of(|sale| &sale.cost);
            let flat = of(|sale| &sale.flat);
            let placement = of(|sale| &sale.placement);
            let variable = cost.plus(&flat).plus(&placement).plus(&sum(&shares));
            let result = turnover
                .minus(&variable)
                .minus(&charges)
                .minus(&staff)
                .minus(&start)
                .minus(&depreciation)
                .minus(&interest);
            let contributions = turnover.times(&percent(&settings.contribution_rate));
            let drawings = if place >= first_open {
                settings.net_pay_aimed_for.euros().clone()
            } else {
                Ratio::zero()
            };
            let flow = start_flow
                .plus(&aid)
                .plus(&turnover)
                .minus(&variable)
                .minus(&staff)
                .minus(&charges_paid)
                .minus(&contributions)
                .minus(&interest)
                .minus(&capital)
                .minus(&drawings);
            end = end.plus(&flow);
            Month {
                month,
                hours: of(|sale| &sale.hours),
                sales: of_the_month,
                turnover: turnover.clone(),
                cost,
                flat,
                placement,
                shares,
                variable,
                charges,
                charges_paid,
                staff,
                start,
                depreciation: depreciation.clone(),
                interest,
                capital,
                left: result.minus(&contributions),
                result,
                contributions,
                start_flow,
                aid,
                drawings,
                flow,
                end: end.clone(),
            }
        })
        .collect();
    Worked {
        complete: sales.iter().all(|sale| sale.complete),
        sales,
        months,
        loans,
    }
}

/// The turnover a year breaks even at, with the pay aimed for or without it: what it does not
/// vary with over its margin rate on variable costs less the rate of the contributions.
pub fn break_even(data: &ExampleData, months: &[Month], with_pay: bool) -> Ratio {
    let turnover = total(months, |month| month.turnover.clone());
    let margin = total(months, Month::margin);
    let fixed = margin.minus(&total(months, |month| month.result.clone()));
    let pay = if with_pay {
        data.forecast
            .settings
            .net_pay_aimed_for
            .euros()
            .times(&Ratio::from(12))
    } else {
        Ratio::zero()
    };
    over(
        &fixed.plus(&pay),
        &over(&margin, &turnover).minus(&percent(&data.forecast.settings.contribution_rate)),
    )
}

/// The month the turnover added since the first month of a year reaches an amount, if one does.
pub fn reached(months: &[Month], amount: &Ratio) -> Option<ExampleMonth> {
    let mut added = Ratio::zero();
    months.iter().find_map(|month| {
        added = added.plus(&month.turnover);
        (added.compare(amount) != Sign::Negative).then_some(month.month)
    })
}

/// The month a figure is lowest or highest, the first on equal figures.
pub fn first_extreme(months: &[Month], figure: fn(&Month) -> Ratio, highest: bool) -> &Month {
    let wanted = if highest {
        Sign::Positive
    } else {
        Sign::Negative
    };
    months.iter().fold(&months[0], |kept, month| {
        if figure(month).compare(&figure(kept)) == wanted {
            month
        } else {
            kept
        }
    })
}
