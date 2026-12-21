use comptoir_kernel::{Amount, Ratio, Sign};

use super::product::{ProductForTheForecast, RecipeCost};
use super::sale::{Product, RecipeId, Sale, SaleWay};

/// A whole, in percent.
const WHOLE_PERCENT: i64 = 100;
/// The value of the unit of an amount over the year.
const EUROS_OF_THE_UNIT_OF_AN_AMOUNT: i64 = 100;
const MINUTES_IN_AN_HOUR: i64 = 60;

/// What one unit of a sale is: a visitor, a market, a person at a gathering, or 100 € of an
/// amount over the year.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SaleUnitKind {
    Visitor,
    Market,
    Person,
    HundredEuros,
}

impl SaleUnitKind {
    /// The key of the unit, as it travels.
    pub fn key(self) -> &'static str {
        match self {
            Self::Visitor => "visitor",
            Self::Market => "market",
            Self::Person => "person",
            Self::HundredEuros => "hundred_euros",
        }
    }
}

/// What a unit of a sale lacks to be complete.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MissingInAUnit {
    /// What lacks a price, by its name, in a product or in the formula.
    Price(String),
    /// A product of the basket or of the market no longer sold on the channel: its value and its
    /// cost are left out.
    ProductNotOnTheChannel(Product),
    /// The formula of a gathering, which no recipe of the station is any longer: its cost is left
    /// out.
    Formula(RecipeId),
}

/// What a product of a basket or of a market brings and costs in one unit: a visitor's quantity
/// or a market's pieces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitLine {
    pub product: Product,
    pub name: String,
    pub quantity: Ratio,
    /// At the price of the channel as typed.
    pub value: Amount,
    /// The material, the packaging and the energy.
    pub cost: Amount,
    pub flat_amounts: Amount,
    /// In minutes.
    pub working_time: Ratio,
}

/// The value and the cost of one unit of a sale (glossary, "Forecast sale"), every figure exact:
/// what it brings at the prices as typed; its cost, the material, the packaging and the energy, or
/// for an amount its value at its cost rate; the flat amounts of its pieces and the placement of a
/// market, the fees of its channel; and its working time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaleUnit {
    pub kind: SaleUnitKind,
    pub value: Amount,
    pub cost: Amount,
    pub flat_amounts: Amount,
    pub placement: Amount,
    /// In minutes a unit; none for a gathering, whose hours are its hours a date alone
    /// (decisions.md, "The choices of the tickets of M4", 4).
    pub working_time: Option<Ratio>,
    /// In percent: for a market, the cost and the flat amounts of its pieces over their value, or
    /// the rate of its one amount; for an amount over the year, the mean of the cost rates of the
    /// products of its channel, each counted once. None for the other ways, and when no product
    /// gives one.
    pub cost_rate: Option<Ratio>,
    /// The products of a basket or of a market forecast product by product, in their order.
    pub lines: Vec<UnitLine>,
    pub missing: Vec<MissingInAUnit>,
}

/// The unit of a sale, from the products of its channel and, for a gathering, the cost of its
/// formula, none when no recipe has its identifier.
pub fn unit_of(
    sale: &Sale,
    products: &[ProductForTheForecast],
    formula: Option<&RecipeCost>,
) -> SaleUnit {
    match sale.way() {
        SaleWay::VisitorsAndBasket { basket, .. } => {
            let given: Vec<(Product, &Ratio)> =
                basket.iter().map(|l| (l.product, &l.quantity)).collect();
            of_the_lines(SaleUnitKind::Visitor, &given, products)
        }
        SaleWay::ByMarket {
            pieces,
            placement,
            one_amount,
            ..
        } => {
            let given: Vec<(Product, &Ratio)> =
                pieces.iter().map(|p| (p.product, &p.pieces)).collect();
            let of_the_pieces = of_the_lines(SaleUnitKind::Market, &given, products);
            let unit = SaleUnit {
                placement: placement.clone(),
                ..of_the_pieces
            };
            match one_amount {
                None => unit,
                Some(one) => SaleUnit {
                    value: one.amount.clone(),
                    cost: one.amount.times(&percent(&one.cost_rate)),
                    flat_amounts: Amount::zero(),
                    cost_rate: Some(one.cost_rate.clone()),
                    lines: Vec::new(),
                    missing: Vec::new(),
                    ..unit
                },
            }
        }
        SaleWay::Gathering {
            price_per_person,
            formula: recipe,
            ..
        } => SaleUnit {
            kind: SaleUnitKind::Person,
            value: price_per_person.clone(),
            cost: formula.map_or_else(Amount::zero, RecipeCost::of_a_piece),
            flat_amounts: Amount::zero(),
            placement: Amount::zero(),
            working_time: None,
            cost_rate: None,
            lines: Vec::new(),
            missing: formula.map_or_else(
                || vec![MissingInAUnit::Formula(*recipe)],
                |cost| prices_missing(&cost.missing),
            ),
        },
        SaleWay::AmountOverTheYear {
            hours_per_100_euros,
            ..
        } => {
            let value = Amount::of_euros(Ratio::from(EUROS_OF_THE_UNIT_OF_AN_AMOUNT));
            let cost_rate = mean_cost_rate(products);
            let cost = cost_rate
                .as_ref()
                .map_or_else(Amount::zero, |rate| value.times(&percent(rate)));
            let mut missing = Vec::new();
            for product in products {
                add_missing(&mut missing, &product.cost.missing);
            }
            SaleUnit {
                kind: SaleUnitKind::HundredEuros,
                value,
                cost,
                flat_amounts: Amount::zero(),
                placement: Amount::zero(),
                working_time: Some(hours_per_100_euros.times(&Ratio::from(MINUTES_IN_AN_HOUR))),
                cost_rate,
                lines: Vec::new(),
                missing,
            }
        }
    }
}

/// The mean of the cost rates of the products of a channel, each counted once (decisions.md, "The
/// choices of the tickets of M4", 3), in percent; none when no product has a price.
pub fn mean_cost_rate(products: &[ProductForTheForecast]) -> Option<Ratio> {
    let mut counted: Vec<Product> = Vec::new();
    let mut rates: Vec<Ratio> = Vec::new();
    for product in products {
        if counted.contains(&product.product) {
            continue;
        }
        counted.push(product.product);
        rates.extend(product.cost_rate());
    }
    let total = rates.iter().fold(Ratio::zero(), |sum, rate| sum.plus(rate));
    total.divided_by(&Ratio::from(rates.len())).ok()
}

fn percent(rate: &Ratio) -> Ratio {
    rate.times(&Ratio::of(1, WHOLE_PERCENT))
}

fn prices_missing(names: &[String]) -> Vec<MissingInAUnit> {
    let mut missing = Vec::new();
    add_missing(&mut missing, names);
    missing
}

fn add_missing(missing: &mut Vec<MissingInAUnit>, names: &[String]) {
    for name in names {
        let lacking = MissingInAUnit::Price(name.clone());
        if !missing.contains(&lacking) {
            missing.push(lacking);
        }
    }
}

/// A unit of products, each at a quantity: a visitor's basket or a market's pieces.
fn of_the_lines(
    kind: SaleUnitKind,
    given: &[(Product, &Ratio)],
    products: &[ProductForTheForecast],
) -> SaleUnit {
    let mut lines = Vec::new();
    let mut missing = Vec::new();
    for &(product, quantity) in given {
        let Some(found) = products.iter().find(|p| p.product == product) else {
            missing.push(MissingInAUnit::ProductNotOnTheChannel(product));
            continue;
        };
        add_missing(&mut missing, &found.cost.missing);
        lines.push(UnitLine {
            product,
            name: found.name.clone(),
            quantity: quantity.clone(),
            value: found.price.times(quantity),
            cost: found.cost.before_the_fees().times(quantity),
            flat_amounts: found.cost.flat_amount.times(quantity),
            working_time: found.cost.working_time.times(quantity),
        });
    }
    let sum = |part: fn(&UnitLine) -> &Amount| {
        lines
            .iter()
            .fold(Amount::zero(), |total, line| total.plus(part(line)))
    };
    let (value, cost, flat_amounts) = (
        sum(|line| &line.value),
        sum(|line| &line.cost),
        sum(|line| &line.flat_amounts),
    );
    let working_time = lines
        .iter()
        .fold(Ratio::zero(), |total, line| total.plus(&line.working_time));
    let cost_rate = (kind == SaleUnitKind::Market && value.sign() == Sign::Positive)
        .then(|| {
            let spent = cost.plus(&flat_amounts);
            spent.euros().divided_by(value.euros()).ok()
        })
        .flatten()
        .map(|rate| rate.times(&Ratio::from(WHOLE_PERCENT)));
    SaleUnit {
        kind,
        value,
        cost,
        flat_amounts,
        placement: Amount::zero(),
        working_time: Some(working_time),
        cost_rate,
        lines,
        missing,
    }
}
