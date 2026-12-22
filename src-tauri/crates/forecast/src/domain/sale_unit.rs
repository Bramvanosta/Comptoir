use comptoir_kernel::{Amount, Ratio, Sign};

use super::product::{MissingItem, ProductForTheForecast, RecipeCost};
use super::sale::{ChannelId, Product, RecipeId, Sale, SaleWay};
use super::vat::vat_on;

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

/// Whether the sales of a channel collect VAT (decisions.md, "The choices of the tickets of M4"):
/// not at a venue not subject to it; at one subject to it, each product at its rate on the channel,
/// and an amount over the year, a gathering and a market as one amount at the default rate of the
/// channel, none for a channel without one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VatOnTheChannel {
    NotSubjectToVat,
    SubjectToVat {
        /// In percent; none for a channel without a default rate.
        default_rate: Option<Ratio>,
    },
}

impl VatOnTheChannel {
    /// The VAT the default rate of the channel collects on an amount without it; nothing at a
    /// venue not subject to VAT or on a channel without a default rate.
    fn on_an_amount(&self, amount: &Amount) -> Amount {
        match self {
            Self::SubjectToVat {
                default_rate: Some(rate),
            } => vat_on(amount, rate),
            Self::SubjectToVat { default_rate: None } | Self::NotSubjectToVat => Amount::zero(),
        }
    }

    /// What a piece of a product brings without its VAT, and the VAT it collects.
    fn of_a_piece(&self, product: &ProductForTheForecast) -> (Amount, Amount) {
        match self {
            Self::NotSubjectToVat => (product.price.clone(), Amount::zero()),
            Self::SubjectToVat { .. } => {
                let excluding = product.price_excluding_vat();
                let vat = product.price.minus(&excluding);
                (excluding, vat)
            }
        }
    }

    /// The cost rate of a product: over its price without its VAT at a venue subject to it.
    fn cost_rate_of(&self, product: &ProductForTheForecast) -> Option<Ratio> {
        match self {
            Self::NotSubjectToVat => product.cost_rate(),
            Self::SubjectToVat { .. } => product.cost_rate_excluding_vat(),
        }
    }
}

/// What a unit of a sale lacks to be complete.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MissingInAUnit {
    /// What the cost of a product of the channel, or of the formula of a gathering, leaves out:
    /// the product whose cost misses it, and the item with its reason and the recipe that holds it.
    Item { product: Product, item: MissingItem },
    /// The channel of an amount over the year sells no product ("aucun produit sur ce canal"), so
    /// no cost rate: its 100 € cost nothing, at least.
    NoProductOnTheChannel(ChannelId),
    /// A product of the basket or of the market no longer sold on the channel: its value and its
    /// cost are left out.
    ProductNotOnTheChannel(Product),
    /// The formula of a gathering, which no recipe of the station is any longer: its cost is left
    /// out.
    Formula(RecipeId),
}

impl MissingInAUnit {
    /// Whether it leaves the cost of the unit incomplete, what the unit costs at least: anything
    /// but a product no longer on the channel, which leaves out its value with its cost, so that
    /// the unit is exact for what it still sells (decisions.md, "An incomplete cost in the
    /// forecast").
    pub fn leaves_the_cost_incomplete(&self) -> bool {
        !matches!(self, Self::ProductNotOnTheChannel(_))
    }
}

/// What a product of a basket or of a market brings and costs in one unit: a visitor's quantity
/// or a market's pieces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitLine {
    pub product: Product,
    pub name: String,
    pub quantity: Ratio,
    /// At the price of the channel as typed, without its VAT at a venue subject to it.
    pub value: Amount,
    /// The VAT its price holds at a venue subject to VAT; nothing otherwise.
    pub vat: Amount,
    /// The material, the packaging and the energy.
    pub cost: Amount,
    pub flat_amounts: Amount,
    /// In minutes.
    pub working_time: Ratio,
}

/// The value and the cost of one unit of a sale (glossary, "Forecast sale"), every figure exact:
/// what it brings at the prices as typed, without their VAT at a venue subject to it, and the VAT
/// it collects; its cost, the material, the packaging and the energy, or
/// for an amount its value at its cost rate; the flat amounts of its pieces and the placement of a
/// market, the fees of its channel; and its working time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaleUnit {
    pub kind: SaleUnitKind,
    pub value: Amount,
    /// The VAT the unit collects at a venue subject to VAT, beside its value; nothing otherwise.
    pub vat: Amount,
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
    /// What the unit lacks, each once: what the costs of its products or of its formula leave
    /// out, in their order, a product no longer on the channel, the formula no longer a recipe, or
    /// no product on the channel of an amount.
    pub missing: Vec<MissingInAUnit>,
}

impl SaleUnit {
    /// Whether its cost leaves nothing out; otherwise its cost is what it costs at least
    /// (`MissingInAUnit::leaves_the_cost_incomplete`).
    pub fn cost_is_complete(&self) -> bool {
        !(self.missing.iter()).any(MissingInAUnit::leaves_the_cost_incomplete)
    }
}

/// The unit of a sale at a venue not subject to VAT, from the products of its channel and, for a
/// gathering, the cost of its formula, none when no recipe has its identifier.
pub fn unit_of(
    sale: &Sale,
    products: &[ProductForTheForecast],
    formula: Option<&RecipeCost>,
) -> SaleUnit {
    unit_on(sale, products, formula, &VatOnTheChannel::NotSubjectToVat)
}

/// The unit of a sale under the VAT of its channel: at a venue subject to VAT, a product brings
/// its price without its VAT and collects the VAT it holds, and an amount over the year, a
/// gathering and a market as one amount, typed without VAT as every amount of the forecast is,
/// collect the default rate of the channel on top.
pub fn unit_on(
    sale: &Sale,
    products: &[ProductForTheForecast],
    formula: Option<&RecipeCost>,
    vat: &VatOnTheChannel,
) -> SaleUnit {
    match sale.way() {
        SaleWay::VisitorsAndBasket { basket, .. } => {
            let given: Vec<(Product, &Ratio)> =
                basket.iter().map(|l| (l.product, &l.quantity)).collect();
            of_the_lines(SaleUnitKind::Visitor, &given, products, vat)
        }
        SaleWay::ByMarket {
            pieces,
            placement,
            one_amount,
            ..
        } => {
            let given: Vec<(Product, &Ratio)> =
                pieces.iter().map(|p| (p.product, &p.pieces)).collect();
            let of_the_pieces = of_the_lines(SaleUnitKind::Market, &given, products, vat);
            let unit = SaleUnit {
                placement: placement.clone(),
                ..of_the_pieces
            };
            match one_amount {
                None => unit,
                Some(one) => SaleUnit {
                    value: one.amount.clone(),
                    vat: vat.on_an_amount(&one.amount),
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
            vat: vat.on_an_amount(price_per_person),
            cost: formula.map_or_else(Amount::zero, RecipeCost::of_a_piece),
            flat_amounts: Amount::zero(),
            placement: Amount::zero(),
            working_time: None,
            cost_rate: None,
            lines: Vec::new(),
            missing: formula.map_or_else(
                || vec![MissingInAUnit::Formula(*recipe)],
                |cost| {
                    let mut missing = Vec::new();
                    add_missing(&mut missing, Product::Recipe(*recipe), &cost.missing);
                    missing
                },
            ),
        },
        SaleWay::AmountOverTheYear {
            hours_per_100_euros,
            ..
        } => {
            let value = Amount::of_euros(Ratio::from(EUROS_OF_THE_UNIT_OF_AN_AMOUNT));
            let cost_rate = mean_cost_rate_under(products, vat);
            let cost = cost_rate
                .as_ref()
                .map_or_else(Amount::zero, |rate| value.times(&percent(rate)));
            let mut missing = Vec::new();
            if products.is_empty() {
                missing.push(MissingInAUnit::NoProductOnTheChannel(sale.channel_id()));
            }
            for product in products {
                add_missing(&mut missing, product.product, &product.cost.missing);
            }
            SaleUnit {
                kind: SaleUnitKind::HundredEuros,
                vat: vat.on_an_amount(&value),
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
    mean_cost_rate_under(products, &VatOnTheChannel::NotSubjectToVat)
}

/// The mean of the cost rates of the products of a channel, each over its price without its VAT
/// at a venue subject to it.
fn mean_cost_rate_under(
    products: &[ProductForTheForecast],
    vat: &VatOnTheChannel,
) -> Option<Ratio> {
    let mut counted: Vec<Product> = Vec::new();
    let mut rates: Vec<Ratio> = Vec::new();
    for product in products {
        if counted.contains(&product.product) {
            continue;
        }
        counted.push(product.product);
        rates.extend(vat.cost_rate_of(product));
    }
    let total = rates.iter().fold(Ratio::zero(), |sum, rate| sum.plus(rate));
    total.divided_by(&Ratio::from(rates.len())).ok()
}

fn percent(rate: &Ratio) -> Ratio {
    rate.times(&Ratio::of(1, WHOLE_PERCENT))
}

/// What the cost of a product leaves out, each item once.
fn add_missing(missing: &mut Vec<MissingInAUnit>, product: Product, items: &[MissingItem]) {
    for item in items {
        let lacking = MissingInAUnit::Item {
            product,
            item: item.clone(),
        };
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
    vat: &VatOnTheChannel,
) -> SaleUnit {
    let mut lines = Vec::new();
    let mut missing = Vec::new();
    for &(product, quantity) in given {
        let Some(found) = products.iter().find(|p| p.product == product) else {
            missing.push(MissingInAUnit::ProductNotOnTheChannel(product));
            continue;
        };
        add_missing(&mut missing, product, &found.cost.missing);
        let (price, vat_of_a_piece) = vat.of_a_piece(found);
        lines.push(UnitLine {
            product,
            name: found.name.clone(),
            quantity: quantity.clone(),
            value: price.times(quantity),
            vat: vat_of_a_piece.times(quantity),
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
    let (value, vat, cost, flat_amounts) = (
        sum(|line| &line.value),
        sum(|line| &line.vat),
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
        vat,
        cost,
        flat_amounts,
        placement: Amount::zero(),
        working_time: Some(working_time),
        cost_rate,
        lines,
        missing,
    }
}
