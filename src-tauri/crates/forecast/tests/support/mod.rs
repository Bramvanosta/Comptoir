//! The sales of the forecast of the example data and the products they sell, as the forecast reads
//! them: the four sales of `comptoir-example-data`, and the products in memory answering from the
//! example data, each product of the table of the products of the fourth part of
//! `reference-cases.md` on its channel at its price, with its VAT rate there, its material, its
//! energy, its packaging and the flat amount of its channel, and its working time, and the cost of
//! a piece of "Formule brunch"; then the five products of Commande as "Scenarios, the sensitivity
//! and an incomplete cost" writes them, the entremets missing what its full cost case misses, and
//! Événement selling none; and "Commandes de fêtes", the sale that case adds. The venue is made not
//! subject to VAT, as the reference cases are: a price is the price typed. Every figure is an
//! example of a fictional tea room.

#![allow(dead_code)]

use comptoir_example_data::{
    Bound, ExampleAid, ExampleChargeKind, ExampleChargePeriod, ExampleContributionBase,
    ExampleData, ExampleEstimate, ExampleForecastCharge, ExampleForecastSale, ExampleInvestment,
    ExampleLoan, ExampleMonth, ExampleProduct, ExampleSaleWay, ExampleScenario,
    ExampleScenarioChange, ExampleSharedSales, ExampleSource, ExampleStaff, ForecastValue,
    MissingLine, example_data, forecast_cases, forecast_id, full_cost_cases,
};
use comptoir_forecast::testing::{InMemoryProducts, InMemoryVenue};
use comptoir_forecast::{
    AssumptionSource, BasketLine, ChangeOfAScenario, ChannelId, Charge, ChargeDescription,
    ChargeId, ChargeKind, ContributionBase, DatedChange, Estimate, Financing, FinancingDescription,
    FinancingId, FinancingKind, Forecast, ForecastDescription, ForecastId, Helper, Investment,
    InvestmentDescription, InvestmentId, MarketPieces, MissingItem, MissingReason, Month,
    NamedRecipe, OfTheMonths, PieceCost, Product, ProductForTheForecast, RecipeCost, Sale,
    SaleDescription, SaleId, SaleValue, SaleWay, Scenario, ScenarioChange, ScenarioChangeId,
    ScenarioDescription, ScenarioId, Season, SharedSales, StaffMember, StaffMemberDescription,
    StaffMemberId, default_vat_rate,
};
use comptoir_kernel::{Amount, Ratio};
use uuid::Uuid;

/// The identifier of the forecast of the set.
pub fn the_forecast_id() -> ForecastId {
    forecast_id::FORECAST.into()
}

/// The forecast of the example data, its settings and its calendar as the set gives them.
pub fn the_forecast_of_the_set() -> Forecast {
    let forecast = example_data().forecast;
    let settings = forecast.settings;
    let ExampleMonth { year, month } = settings.first_month;
    let hours = months(&settings.hours);
    let [second, third]: [Ratio; 2] = settings
        .changes_of_the_years
        .try_into()
        .unwrap_or_else(|_| panic!("the set changes years 2 and 3"));
    let days_open: Vec<Ratio> = forecast
        .calendar
        .iter()
        .map(|m| m.days_open.clone())
        .collect();
    let seasons: Vec<Option<Season>> = (forecast.calendar.iter())
        .map(|m| m.season.and_then(|season| Season::of_key(season.key())))
        .collect();
    let first_month = Month::of(year, month).unwrap_or_else(|| panic!("the set's first month"));
    Forecast::define(ForecastDescription {
        id: forecast.id.into(),
        first_month,
        contribution_rate: Some(settings.contribution_rate),
        contribution_base: match settings.contribution_base {
            ExampleContributionBase::Turnover => ContributionBase::Turnover,
            ExampleContributionBase::Result => ContributionBase::Result,
        },
        net_pay_aimed_for: Some(settings.net_pay_aimed_for),
        hours: Some(hours),
        change_of_the_second_year: second,
        change_of_the_third_year: third,
        days_open: months(&days_open),
        seasons: seasons
            .try_into()
            .unwrap_or_else(|_| panic!("the set gives the seasons of twelve months")),
        own_contribution: forecast.financing.own_contribution,
        ..Forecast::started(forecast.id.into(), first_month).description()
    })
    .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// The identifier of the sale of the set at its place, from 1.
pub fn sale_of_the_set(count: u128) -> SaleId {
    forecast_id::sale(count).into()
}

pub fn salon() -> SaleId {
    sale_of_the_set(1)
}

pub fn marche() -> SaleId {
    sale_of_the_set(2)
}

pub fn brunch() -> SaleId {
    sale_of_the_set(3)
}

pub fn gouters() -> SaleId {
    sale_of_the_set(4)
}

/// The channel of the set of this name.
pub fn channel(name: &str) -> ChannelId {
    let data = example_data();
    let found = data.channels.iter().find(|channel| channel.name == name);
    found
        .unwrap_or_else(|| panic!("the set has the channel {name}"))
        .id
        .into()
}

/// The recipe or the article of the set of this name, a recipe first.
pub fn product(name: &str) -> Product {
    let data = example_data();
    if let Some(recipe) = data.recipes.iter().find(|recipe| recipe.name == name) {
        return Product::Recipe(recipe.id.into());
    }
    let article = data.articles.iter().find(|article| article.name == name);
    Product::Article(
        article
            .unwrap_or_else(|| panic!("the set has the product {name}"))
            .id
            .into(),
    )
}

fn product_of(product: ExampleProduct) -> Product {
    match product {
        ExampleProduct::Recipe(id) => Product::Recipe(id.into()),
        ExampleProduct::Article(id) => Product::Article(id.into()),
    }
}

/// Twelve months as the set writes them.
pub fn months(values: &[Ratio]) -> OfTheMonths {
    values
        .to_vec()
        .try_into()
        .unwrap_or_else(|_| panic!("the set writes twelve months"))
}

fn source_of(source: ExampleSource) -> AssumptionSource {
    AssumptionSource::of_key(source.key()).unwrap_or_else(|| panic!("a source of the set"))
}

fn way_of(way: &ExampleSaleWay) -> SaleWay {
    match way {
        ExampleSaleWay::VisitorsAndBasket {
            visitors_in_winter,
            visitors_in_summer,
            basket,
        } => SaleWay::VisitorsAndBasket {
            visitors_in_winter: visitors_in_winter.clone(),
            visitors_in_summer: visitors_in_summer.clone(),
            basket: basket
                .iter()
                .map(|line| BasketLine {
                    id: line.id.into(),
                    product: product_of(line.product),
                    quantity: line.quantity.clone(),
                })
                .collect(),
        },
        ExampleSaleWay::ByMarket {
            pieces,
            placement,
            markets,
        } => SaleWay::ByMarket {
            pieces: pieces
                .iter()
                .map(|piece| MarketPieces {
                    id: piece.id.into(),
                    product: product_of(piece.product),
                    pieces: piece.pieces.clone(),
                })
                .collect(),
            placement: placement.clone(),
            one_amount: None,
            markets: months(markets),
        },
        ExampleSaleWay::Gathering {
            price_per_person,
            people_in_winter,
            people_in_summer,
            formula,
            dates,
            hours_per_date,
            helper,
        } => SaleWay::Gathering {
            price_per_person: price_per_person.clone(),
            people_in_winter: people_in_winter.clone(),
            people_in_summer: people_in_summer.clone(),
            formula: (*formula).into(),
            dates: months(dates),
            hours_per_date: hours_per_date.clone(),
            helper: helper.as_ref().map(|helper| {
                Box::new(Helper {
                    name: helper.name.to_string(),
                    description: Some(helper.description.to_string()),
                    cost_per_date: helper.cost_per_date.clone(),
                })
            }),
        },
        ExampleSaleWay::AmountOverTheYear {
            amount,
            shares,
            hours_per_100_euros,
            last_year_shares,
        } => SaleWay::AmountOverTheYear {
            amount: amount.clone(),
            shares: months(shares),
            hours_per_100_euros: hours_per_100_euros.clone(),
            last_year_shares: last_year_shares
                .as_deref()
                .map(|shares| Box::new(months(shares))),
        },
    }
}

fn sale_of(sale: &ExampleForecastSale) -> Sale {
    Sale::define(SaleDescription {
        id: sale.id.into(),
        forecast_id: the_forecast_id(),
        name: sale.name.to_string(),
        channel_id: sale.channel_id.into(),
        way: way_of(&sale.way),
        source: source_of(sale.source),
        note: sale.note.map(str::to_string),
        last_year: sale.last_year.clone(),
    })
    .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// The four sales of the forecast of the set, in their order.
pub fn the_sales_of_the_set() -> Vec<Sale> {
    example_data().forecast.sales.iter().map(sale_of).collect()
}

fn euros(value: &ForecastValue) -> Amount {
    Amount::of_euros(figure(value))
}

fn figure(value: &ForecastValue) -> Ratio {
    value
        .figure()
        .unwrap_or_else(|| panic!("the table writes a figure: {value:?}"))
        .value
        .clone()
}

/// The VAT rate of a product on a channel: its own there, or else the channel's.
fn vat_rate_of(data: &ExampleData, product: Product, channel_id: Uuid) -> Ratio {
    let own = data
        .sales
        .iter()
        .find(|sale| sale.channel_id == channel_id && product_of(sale.product) == product);
    let of_the_channel = data.channels.iter().find(|c| c.id == channel_id);
    own.and_then(|sale| sale.vat_rate.clone())
        .or_else(|| of_the_channel.and_then(|c| c.default_vat_rate.clone()))
        .unwrap_or_else(Ratio::zero)
}

/// The recipe of the set of this name, with its identifier.
fn named_recipe(name: &str) -> NamedRecipe {
    let Product::Recipe(id) = product(name) else {
        panic!("{name} is a recipe of the set");
    };
    NamedRecipe {
        id,
        name: name.to_string(),
    }
}

/// What the full cost of a product misses as the reference cases of the full cost write it, each
/// line an item held by the recipe it goes through, or else by the product's own.
pub fn missing_of(product_name: &str) -> Vec<MissingItem> {
    let cases = full_cost_cases();
    let case = (cases.iter())
        .find(|case| case.product == product_name)
        .unwrap_or_else(|| panic!("the reference cases hold the full cost of {product_name}"));
    (case.missing.iter()).map(item_of).collect()
}

fn item_of(line: &MissingLine) -> MissingItem {
    let holder = line.through.as_deref().unwrap_or(&line.recipe);
    let (article, reason) = match line.reason {
        comptoir_example_data::MissingReason::NoOffer => {
            let Product::Article(article) = product(&line.missing) else {
                panic!("{} is an article of the set", line.missing);
            };
            (Some(article), MissingReason::NoOffer)
        }
        comptoir_example_data::MissingReason::NameWithoutAnAppliance => {
            let step = line
                .step
                .unwrap_or_else(|| panic!("a name without an appliance is at a step"));
            (None, MissingReason::NameWithoutAnAppliance { step })
        }
    };
    MissingItem {
        name: line.missing.clone(),
        article,
        reason,
        recipe: Some(named_recipe(holder)),
    }
}

/// The products of the set in memory, from the tables of the products of the reference cases of
/// the forecast: each on its channel, "Formule brunch", written on no channel, as a recipe, and
/// the five products of Commande, the entremets missing what its full cost case misses; Événement
/// sells none.
pub fn the_products_of_the_set() -> InMemoryProducts {
    the_products_of_the_set_where(|_| {})
}

/// The products of the set, each product of a channel as a change makes it.
pub fn the_products_of_the_set_where(
    change: impl Fn(&mut ProductForTheForecast),
) -> InMemoryProducts {
    let products = products_of_the_case(
        InMemoryProducts::default(),
        "The sales of the first year",
        &change,
    );
    let products = products_of_the_case(
        products,
        "Scenarios, the sensitivity and an incomplete cost",
        &change,
    );
    products.selling(channel("Événement"), Vec::new())
}

/// The products of the table of a case of the forecast, after those given, each as the change
/// makes it.
fn products_of_the_case(
    mut products: InMemoryProducts,
    name: &str,
    change: &impl Fn(&mut ProductForTheForecast),
) -> InMemoryProducts {
    let data = example_data();
    let cases = forecast_cases();
    let case = cases
        .iter()
        .find(|case| case.name == name)
        .unwrap_or_else(|| panic!("the reference cases hold {name}"));
    let table = case
        .table("Product")
        .unwrap_or_else(|| panic!("the case holds the table of the products"));
    let cell = |row: &[ForecastValue], name: &str| {
        table
            .cell(row, name)
            .unwrap_or_else(|| panic!("the table has the column {name}"))
            .clone()
    };
    for row in &table.rows {
        let name = cell(row, "Product").text().unwrap_or_default().to_string();
        let found = product(&name);
        let (material, energy) = (euros(&cell(row, "Material")), euros(&cell(row, "Energy")));
        let Some(channel_name) = cell(row, "Channel").text().map(str::to_string) else {
            let Product::Recipe(recipe) = found else {
                panic!("a product on no channel is a recipe");
            };
            products = products.costing(RecipeCost {
                recipe,
                name,
                material,
                energy,
                missing: Vec::new(),
            });
            continue;
        };
        let channel_of_the_set = data
            .channels
            .iter()
            .find(|channel| channel.name == channel_name)
            .unwrap_or_else(|| panic!("the set has the channel {channel_name}"));
        let flat_amount = channel_of_the_set
            .flat_amount_per_piece
            .clone()
            .unwrap_or_else(Amount::zero);
        let packaging = euros(&cell(row, "Channel costs")).minus(&flat_amount);
        let missing = match cell(row, "Cost").bound() {
            Bound::AtLeast => missing_of(&name),
            _ => Vec::new(),
        };
        let mut on_the_channel = ProductForTheForecast {
            product: found,
            name,
            price: euros(&cell(row, "Price")),
            vat_rate: vat_rate_of(&data, found, channel_of_the_set.id),
            cost: PieceCost {
                material,
                energy,
                packaging,
                flat_amount,
                working_time: figure(&cell(row, "Working time")),
                missing,
            },
        };
        change(&mut on_the_channel);
        products = products.selling(channel_of_the_set.id.into(), vec![on_the_channel]);
    }
    products
}

/// The identifier of the charge of the set at its place, from 1: the rent is the first, the card
/// the eighth.
pub fn charge_of_the_set(count: u128) -> ChargeId {
    forecast_id::charge(count).into()
}

pub fn loyer() -> ChargeId {
    charge_of_the_set(1)
}

pub fn carte_bancaire() -> ChargeId {
    charge_of_the_set(8)
}

pub fn hygiene() -> ChargeId {
    charge_of_the_set(9)
}

/// The person of the staff of the set, "Renfort d'été".
pub fn renfort() -> StaffMemberId {
    forecast_id::staff(1).into()
}

fn month_of(month: ExampleMonth) -> Month {
    Month::of(month.year, month.month).unwrap_or_else(|| panic!("a month of the set"))
}

fn estimate_of(estimate: &ExampleEstimate) -> Estimate {
    Estimate {
        low: estimate.low.clone(),
        kept: estimate.kept.clone(),
        high: estimate.high.clone(),
    }
}

fn kind_of(kind: &ExampleChargeKind) -> ChargeKind {
    match kind {
        ExampleChargeKind::EachMonth { estimate, changes } => ChargeKind::EachMonth {
            estimate: estimate_of(estimate),
            changes: changes
                .iter()
                .map(|change| DatedChange {
                    id: change.id.into(),
                    from: month_of(change.from),
                    amount: change.amount.clone(),
                })
                .collect(),
        },
        ExampleChargeKind::EachYear {
            estimate,
            month,
            is_a_tax,
        } => ChargeKind::EachYear {
            estimate: estimate_of(estimate),
            month: *month,
            is_a_tax: *is_a_tax,
        },
        ExampleChargeKind::ShareOfSales { rate, sales } => ChargeKind::ShareOfSales {
            rate: rate.clone(),
            sales: match sales {
                ExampleSharedSales::Every => SharedSales::Every,
                ExampleSharedSales::Named(named) => {
                    SharedSales::Named(named.iter().map(|&id| id.into()).collect())
                }
            },
        },
        ExampleChargeKind::Start {
            amount,
            is_a_charge,
        } => ChargeKind::Start {
            amount: amount.clone(),
            is_a_charge: *is_a_charge,
        },
    }
}

fn charge_of(charge: &ExampleForecastCharge) -> Charge {
    Charge::define(ChargeDescription {
        id: charge.id.into(),
        forecast_id: the_forecast_id(),
        name: charge.name.to_string(),
        kind: kind_of(&charge.kind),
        source: source_of(charge.source),
        note: charge.note.map(str::to_string),
        vat_rate: default_vat_rate(),
    })
    .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// The twelve charges of the forecast of the set, in their order.
pub fn the_charges_of_the_set() -> Vec<Charge> {
    example_data()
        .forecast
        .charges
        .iter()
        .map(charge_of)
        .collect()
}

fn staff_member_of(member: &ExampleStaff) -> StaffMember {
    StaffMember::define(StaffMemberDescription {
        id: member.id.into(),
        forecast_id: the_forecast_id(),
        name: member.name.to_string(),
        description: Some(member.description.to_string()),
        hourly_cost: member.hourly_cost.clone(),
        hours: months(&member.hours),
        source: source_of(member.source),
        note: member.note.map(str::to_string),
    })
    .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// The staff of the forecast of the set, "Renfort d'été".
pub fn the_staff_of_the_set() -> Vec<StaffMember> {
    example_data()
        .forecast
        .staff
        .iter()
        .map(staff_member_of)
        .collect()
}

/// The fixed charges of the venue of the set in memory, each with what it counts for a month from
/// each of its days, a yearly amount a twelfth: 1 035 € a month on the set's today; and its target
/// hourly rate from each of its days, 20,00 € from 1 November 2026.
pub fn the_venue_of_the_set() -> InMemoryVenue {
    let twelfth = Ratio::of(1, 12);
    let data = example_data();
    let rated = (data.target_hourly_rates.iter()).fold(InMemoryVenue::default(), |venue, rate| {
        venue.valuing_an_hour(rate.date, rate.amount.clone())
    });
    data.fixed_charges.iter().fold(rated, |venue, charge| {
        let amounts = (charge.amounts.iter())
            .map(|amount| {
                let per_month = match amount.period {
                    ExampleChargePeriod::Month => amount.amount.clone(),
                    ExampleChargePeriod::Year => amount.amount.times(&twelfth),
                };
                (amount.date, per_month)
            })
            .collect();
        venue.charging(charge.name, amounts)
    })
}

/// The identifier of the investment of the set at its place, from 1: "Machine à café, d'occasion"
/// is the third.
pub fn investment_of_the_set(count: u128) -> InvestmentId {
    forecast_id::investment(count).into()
}

fn investment_of(investment: &ExampleInvestment) -> Investment {
    Investment::define(InvestmentDescription {
        id: investment.id.into(),
        forecast_id: the_forecast_id(),
        name: investment.name.to_string(),
        category: investment.category.to_string(),
        estimate: estimate_of(&investment.estimate),
        source: source_of(investment.source),
        note: investment.note.map(str::to_string),
        depreciation_years: investment.depreciation_years,
        vat_rate: default_vat_rate(),
    })
    .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// The nine investments of the forecast of the set, in their order.
pub fn the_investments_of_the_set() -> Vec<Investment> {
    (example_data().forecast.investments.iter())
        .map(investment_of)
        .collect()
}

/// The bank loan of the set, "Emprunt bancaire".
pub fn emprunt_bancaire() -> FinancingId {
    forecast_id::loan(1).into()
}

/// The honour loan of the set, "Prêt d'honneur".
pub fn pret_d_honneur() -> FinancingId {
    forecast_id::loan(2).into()
}

/// The aid of the set, "Aide à la création".
pub fn aide_a_la_creation() -> FinancingId {
    forecast_id::aid(1).into()
}

fn loan_of(loan: &ExampleLoan) -> Financing {
    Financing::define(FinancingDescription {
        id: loan.id.into(),
        forecast_id: the_forecast_id(),
        name: loan.name.to_string(),
        kind: FinancingKind::Loan {
            amount: loan.amount.clone(),
            yearly_rate: loan.yearly_rate.clone(),
            months: loan.months,
            deferral: loan.deferral_months,
        },
        source: source_of(loan.source),
        note: loan.note.map(str::to_string),
    })
    .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

fn aid_of(aid: &ExampleAid) -> Financing {
    Financing::define(FinancingDescription {
        id: aid.id.into(),
        forecast_id: the_forecast_id(),
        name: aid.name.to_string(),
        kind: FinancingKind::Aid {
            amount: aid.amount.clone(),
            month: month_of(aid.month),
        },
        source: source_of(aid.source),
        note: aid.note.map(str::to_string),
    })
    .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// The two loans and the aid of the forecast of the set, in their order; its own contribution is a
/// setting of its forecast.
pub fn the_financing_of_the_set() -> Vec<Financing> {
    let financing = example_data().forecast.financing;
    let loans = financing.loans.iter().map(loan_of);
    loans.chain(financing.aids.iter().map(aid_of)).collect()
}

/// "Prudent", the first scenario of the set.
pub fn prudent() -> ScenarioId {
    forecast_id::scenario(1).into()
}

/// "Ambitieux", the second scenario of the set.
pub fn ambitieux() -> ScenarioId {
    forecast_id::scenario(2).into()
}

/// The change of a scenario of the set at its place, from 1: "Prudent" sets every sale at 80 %
/// first, then the goûters at 3 000 €, the second.
pub fn change_of_the_set(count: u128) -> ScenarioChangeId {
    forecast_id::scenario_change(count).into()
}

fn scenario_of(scenario: &ExampleScenario) -> Scenario {
    let changes = (scenario.changes.iter())
        .map(|one| ChangeOfAScenario {
            id: one.id.into(),
            change: match &one.change {
                ExampleScenarioChange::EverySale { percentage } => ScenarioChange::EverySale {
                    percentage: percentage.clone(),
                },
                ExampleScenarioChange::AmountOfASale { sale_id, amount } => {
                    ScenarioChange::OfASale {
                        sale: (*sale_id).into(),
                        value: SaleValue::Amount(amount.clone()),
                    }
                }
            },
        })
        .collect();
    Scenario::define(ScenarioDescription {
        id: scenario.id.into(),
        forecast_id: the_forecast_id(),
        name: scenario.name.to_string(),
        changes,
    })
    .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// The two scenarios of the forecast of the set, "Prudent" then "Ambitieux".
pub fn the_scenarios_of_the_set() -> Vec<Scenario> {
    (example_data().forecast.scenarios.iter())
        .map(scenario_of)
        .collect()
}

/// "Commandes de fêtes", the sale "Scenarios, the sensitivity and an incomplete cost" adds to the
/// set: 3 600 € over the year on Commande, 0, 4, 6, 14, 14, 8, 4, 2, 4, 6, 8 and 30 % from January
/// to December, 1 h for each 100 €, estimated, the fifth sale. Its cost follows the five products
/// of Commande, the entremets among them.
pub fn commandes_de_fetes() -> Sale {
    let shares = [0, 4, 6, 14, 14, 8, 4, 2, 4, 6, 8, 30].map(Ratio::from);
    Sale::define(SaleDescription {
        id: fetes(),
        forecast_id: the_forecast_id(),
        name: "Commandes de fêtes".to_string(),
        channel_id: channel("Commande"),
        way: SaleWay::AmountOverTheYear {
            amount: Amount::of_euros(Ratio::from(3600)),
            shares: months(&shares),
            hours_per_100_euros: Ratio::one(),
            last_year_shares: None,
        },
        source: AssumptionSource::Estimated,
        note: None,
        last_year: None,
    })
    .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

pub fn fetes() -> SaleId {
    sale_of_the_set(5)
}

/// The sales of the set, then "Commandes de fêtes".
pub fn the_sales_with_fetes() -> Vec<Sale> {
    let mut sales = the_sales_of_the_set();
    sales.push(commandes_de_fetes());
    sales
}

/// The charges of the set, the card taken on "Commandes de fêtes" too, as a sale added later joins
/// the sales the card is taken on (decisions.md, "The choices of the tickets of M4", 6).
pub fn the_charges_with_the_card_on_fetes() -> Vec<Charge> {
    (the_charges_of_the_set().into_iter())
        .map(|charge| {
            let description = charge.description();
            let ChargeKind::ShareOfSales {
                rate,
                sales: SharedSales::Named(mut named),
            } = description.kind.clone()
            else {
                return charge;
            };
            if charge.id() != carte_bancaire() {
                return charge;
            }
            named.push(fetes());
            Charge::define(ChargeDescription {
                kind: ChargeKind::ShareOfSales {
                    rate,
                    sales: SharedSales::Named(named),
                },
                ..description
            })
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
        })
        .collect()
}
