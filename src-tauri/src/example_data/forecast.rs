//! The forecast of the example data (CPT-27.20), written through the use cases of the forecast as
//! a person would enter it, after the channels and what they sell: the forecast started on the
//! set's first month without the charges a start proposes (decisions.md, "The choices of the
//! tickets of M4"), then its settings and its calendar, its sales in their order, its charges
//! each with its dated changes, its staff, its investments, its loans then its aids, and its
//! scenarios each with its changes. Each object keeps the identifier the set gives it: the use
//! cases of the forecast take it in their request and draw none.

use comptoir_example_data::{
    ExampleChargeKind, ExampleContributionBase, ExampleData, ExampleEstimate, ExampleForecast,
    ExampleMonth, ExampleProduct, ExampleSaleWay, ExampleScenarioChange, ExampleSharedSales,
    ExampleSource,
};
use comptoir_forecast::{
    AddChargeChangeRequest, AddChargeRequest, AddFinancingRequest, AddInvestmentRequest,
    AddSalePorts, AddSaleRequest, AddScenarioChangeRequest, AddStaffMemberRequest,
    AssumptionSource, BasketLine, ChangeForecastPorts, ChangeForecastRequest, ChangeOfAScenario,
    ChargeKind, ChargeWritePorts, ContributionBase, CreateScenarioRequest, DatedChange, Estimate,
    FinancingKind, FixedChargesOfTheVenue, ForecastChange, Helper, InvestmentWritePorts,
    MarketPieces, Month, OfTheMonths, Product, SaleValue, SaleWay, ScenarioChange,
    ScenarioWritePorts, Season, SharedSales, StartForecastPorts, StartForecastRequest,
    VenueFixedCharge, add_charge, add_charge_change, add_financing, add_investment, add_sale,
    add_scenario_change, add_staff_member, change_forecast, create_scenario, start_forecast,
};
use comptoir_kernel::{CalendarDay, Ratio};
use uuid::Uuid;

use super::{LoadFailure, Loader, drawing_for, written};
use crate::forecast::ProductsOfProfitability;
use crate::profitability::{CostsPorts, FullCostsPorts};
use crate::purchasing::SqliteFailure;

/// Every identifier of the forecast of the set, each object's: the rows of a month, of a share and
/// of a sale a share is taken on are under the identifier of what they belong to.
pub(super) fn identifiers_of_the_forecast(forecast: &ExampleForecast) -> Vec<Uuid> {
    let sales = forecast.sales.iter().flat_map(|sale| {
        let lines: Vec<Uuid> = match &sale.way {
            ExampleSaleWay::VisitorsAndBasket { basket, .. } => {
                basket.iter().map(|line| line.id).collect()
            }
            ExampleSaleWay::ByMarket { pieces, .. } => {
                pieces.iter().map(|pieces| pieces.id).collect()
            }
            ExampleSaleWay::Gathering { .. } | ExampleSaleWay::AmountOverTheYear { .. } => {
                Vec::new()
            }
        };
        std::iter::once(sale.id).chain(lines)
    });
    let charges = forecast.charges.iter().flat_map(|charge| {
        let changes: Vec<Uuid> = match &charge.kind {
            ExampleChargeKind::EachMonth { changes, .. } => {
                changes.iter().map(|change| change.id).collect()
            }
            _ => Vec::new(),
        };
        std::iter::once(charge.id).chain(changes)
    });
    let staff = forecast.staff.iter().map(|member| member.id);
    let investments = forecast.investments.iter().map(|investment| investment.id);
    let loans = forecast.financing.loans.iter().map(|loan| loan.id);
    let aids = forecast.financing.aids.iter().map(|aid| aid.id);
    let scenarios = forecast.scenarios.iter().flat_map(|scenario| {
        std::iter::once(scenario.id).chain(scenario.changes.iter().map(|change| change.id))
    });
    std::iter::once(forecast.id)
        .chain(sales)
        .chain(charges)
        .chain(staff)
        .chain(investments)
        .chain(loans)
        .chain(aids)
        .chain(scenarios)
        .collect()
}

/// The venue as a start of the loader reads it: without a fixed charge, so that the start proposes
/// none and the forecast holds the set's own charges alone.
struct WithoutFixedCharges;

impl FixedChargesOfTheVenue for WithoutFixedCharges {
    type Error = SqliteFailure;

    async fn fixed_charges_on(&self, _: CalendarDay) -> Result<Vec<VenueFixedCharge>, Self::Error> {
        Ok(Vec::new())
    }
}

fn twelve(values: &[Ratio], object: &str) -> Result<OfTheMonths, LoadFailure> {
    values
        .to_vec()
        .try_into()
        .map_err(|_| LoadFailure::Refused {
            object: object.to_string(),
            message: "the set does not give twelve months".to_string(),
        })
}

fn month_of(month: ExampleMonth, object: &str) -> Result<Month, LoadFailure> {
    Month::of(month.year, month.month).ok_or_else(|| LoadFailure::Refused {
        object: object.to_string(),
        message: format!("{}-{} is no month", month.year, month.month),
    })
}

fn source_of(source: ExampleSource) -> AssumptionSource {
    AssumptionSource::of_key(source.key()).unwrap_or(AssumptionSource::Estimated)
}

fn estimate_of(estimate: &ExampleEstimate) -> Estimate {
    Estimate {
        low: estimate.low.clone(),
        kept: estimate.kept.clone(),
        high: estimate.high.clone(),
    }
}

fn product_of(product: ExampleProduct) -> Product {
    match product {
        ExampleProduct::Recipe(id) => Product::Recipe(id.into()),
        ExampleProduct::Article(id) => Product::Article(id.into()),
    }
}

fn way_of(way: &ExampleSaleWay, object: &str) -> Result<SaleWay, LoadFailure> {
    Ok(match way {
        ExampleSaleWay::VisitorsAndBasket {
            visitors_in_winter,
            visitors_in_summer,
            basket,
        } => SaleWay::VisitorsAndBasket {
            visitors_in_winter: visitors_in_winter.clone(),
            visitors_in_summer: visitors_in_summer.clone(),
            basket: (basket.iter())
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
            pieces: (pieces.iter())
                .map(|piece| MarketPieces {
                    id: piece.id.into(),
                    product: product_of(piece.product),
                    pieces: piece.pieces.clone(),
                })
                .collect(),
            placement: placement.clone(),
            one_amount: None,
            markets: twelve(markets, object)?,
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
            dates: twelve(dates, object)?,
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
            shares: twelve(shares, object)?,
            hours_per_100_euros: hours_per_100_euros.clone(),
            last_year_shares: match last_year_shares {
                Some(shares) => Some(Box::new(twelve(shares, object)?)),
                None => None,
            },
        },
    })
}

/// The kind of a charge as it is added, without its dated changes, each added after it.
fn kind_of(kind: &ExampleChargeKind) -> ChargeKind {
    match kind {
        ExampleChargeKind::EachMonth { estimate, .. } => ChargeKind::EachMonth {
            estimate: estimate_of(estimate),
            changes: Vec::new(),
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

impl Loader {
    /// Writes the forecast of the set, each object through its use case under the set's
    /// identifier, none drawn.
    pub(super) async fn load_the_forecast(&self, set: &ExampleData) -> Result<(), LoadFailure> {
        let forecast = &set.forecast;
        let writes = self.forecast.ports().await;
        let unit = writes.unit;
        let first_month = month_of(forecast.settings.first_month, "the forecast")?;
        let start = StartForecastPorts {
            writes: unit,
            station_time: writes.station_time,
            ids: &self.ids,
            venue: &WithoutFixedCharges,
        };
        let request = StartForecastRequest {
            id: forecast.id.into(),
            first_month: Some(first_month),
            actor: self.actor(),
        };
        let started = start_forecast(start, request);
        drawing_for(&self.ids, forecast.id, &[], "the forecast", started).await?;
        self.change_the_forecast(forecast).await?;
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        let venue = self.venue.ports().await;
        let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let products = ProductsOfProfitability::of(&costs);
        for sale in &forecast.sales {
            let object = "the sale of the forecast";
            let request = AddSaleRequest {
                id: sale.id.into(),
                name: sale.name.to_string(),
                channel_id: sale.channel_id.into(),
                way: way_of(&sale.way, object)?,
                source: source_of(sale.source),
                note: sale.note.map(str::to_string),
                last_year: sale.last_year.clone(),
                actor: self.actor(),
            };
            let ports = AddSalePorts {
                writes: unit,
                products: &products,
            };
            written(sale.id, object, add_sale(ports, request).await)?;
        }
        for charge in &forecast.charges {
            let request = AddChargeRequest {
                id: charge.id.into(),
                name: charge.name.to_string(),
                kind: kind_of(&charge.kind),
                source: source_of(charge.source),
                note: charge.note.map(str::to_string),
                vat_rate: None,
                actor: self.actor(),
            };
            let added = add_charge(ChargeWritePorts { writes: unit }, request).await;
            written(charge.id, "the charge of the forecast", added)?;
            let ExampleChargeKind::EachMonth { changes, .. } = &charge.kind else {
                continue;
            };
            for change in changes {
                let object = "the dated change of a charge";
                let request = AddChargeChangeRequest {
                    charge: charge.id.into(),
                    change: DatedChange {
                        id: change.id.into(),
                        from: month_of(change.from, object)?,
                        amount: change.amount.clone(),
                    },
                    actor: self.actor(),
                };
                let added = add_charge_change(ChargeWritePorts { writes: unit }, request).await;
                written(change.id, object, added)?;
            }
        }
        for member in &forecast.staff {
            let object = "the staff member of the forecast";
            let request = AddStaffMemberRequest {
                id: member.id.into(),
                name: member.name.to_string(),
                description: Some(member.description.to_string()),
                hourly_cost: member.hourly_cost.clone(),
                hours: twelve(&member.hours, object)?,
                source: source_of(member.source),
                note: member.note.map(str::to_string),
                actor: self.actor(),
            };
            let added = add_staff_member(ChargeWritePorts { writes: unit }, request).await;
            written(member.id, object, added)?;
        }
        for investment in &forecast.investments {
            let request = AddInvestmentRequest {
                id: investment.id.into(),
                name: investment.name.to_string(),
                category: investment.category.to_string(),
                estimate: estimate_of(&investment.estimate),
                source: source_of(investment.source),
                note: investment.note.map(str::to_string),
                depreciation_years: investment.depreciation_years,
                vat_rate: None,
                actor: self.actor(),
            };
            let added = add_investment(InvestmentWritePorts { writes: unit }, request).await;
            written(investment.id, "the investment of the forecast", added)?;
        }
        for loan in &forecast.financing.loans {
            let request = AddFinancingRequest {
                id: loan.id.into(),
                name: loan.name.to_string(),
                kind: FinancingKind::Loan {
                    amount: loan.amount.clone(),
                    yearly_rate: loan.yearly_rate.clone(),
                    months: loan.months,
                    deferral: loan.deferral_months,
                },
                source: source_of(loan.source),
                note: loan.note.map(str::to_string),
                actor: self.actor(),
            };
            let added = add_financing(InvestmentWritePorts { writes: unit }, request).await;
            written(loan.id, "the loan of the forecast", added)?;
        }
        for aid in &forecast.financing.aids {
            let object = "the aid of the forecast";
            let request = AddFinancingRequest {
                id: aid.id.into(),
                name: aid.name.to_string(),
                kind: FinancingKind::Aid {
                    amount: aid.amount.clone(),
                    month: month_of(aid.month, object)?,
                },
                source: source_of(aid.source),
                note: aid.note.map(str::to_string),
                actor: self.actor(),
            };
            let added = add_financing(InvestmentWritePorts { writes: unit }, request).await;
            written(aid.id, object, added)?;
        }
        for scenario in &forecast.scenarios {
            let request = CreateScenarioRequest {
                id: scenario.id.into(),
                name: scenario.name.to_string(),
                actor: self.actor(),
            };
            let created = create_scenario(ScenarioWritePorts { writes: unit }, request).await;
            written(scenario.id, "the scenario", created)?;
            for one in &scenario.changes {
                let change = match &one.change {
                    ExampleScenarioChange::EverySale { percentage } => ScenarioChange::EverySale {
                        percentage: percentage.clone(),
                    },
                    ExampleScenarioChange::AmountOfASale { sale_id, amount } => {
                        ScenarioChange::OfASale {
                            sale: (*sale_id).into(),
                            value: SaleValue::Amount(amount.clone()),
                        }
                    }
                };
                let request = AddScenarioChangeRequest {
                    scenario: scenario.id.into(),
                    change: ChangeOfAScenario {
                        id: one.id.into(),
                        change,
                    },
                    actor: self.actor(),
                };
                let ports = ScenarioWritePorts { writes: unit };
                let added = add_scenario_change(ports, request).await;
                written(one.id, "the change of a scenario", added)?;
            }
        }
        Ok(())
    }

    /// The settings and the calendar of the forecast as the set gives them, one change.
    async fn change_the_forecast(&self, forecast: &ExampleForecast) -> Result<(), LoadFailure> {
        let object = "the settings of the forecast";
        let settings = &forecast.settings;
        let [second, third]: [Ratio; 2] = (settings.changes_of_the_years.clone())
            .try_into()
            .map_err(|_| LoadFailure::Refused {
                object: object.to_string(),
                message: "the set does not change years 2 and 3".to_string(),
            })?;
        let days: Vec<Ratio> = (forecast.calendar.iter())
            .map(|month| month.days_open.clone())
            .collect();
        let seasons: Vec<Option<Season>> = (forecast.calendar.iter())
            .map(|month| month.season.and_then(|season| Season::of_key(season.key())))
            .collect();
        let seasons = seasons.try_into().map_err(|_| LoadFailure::Refused {
            object: object.to_string(),
            message: "the set does not give twelve months".to_string(),
        })?;
        let request = ChangeForecastRequest {
            change: ForecastChange {
                contribution_rate: Some(Some(settings.contribution_rate.clone())),
                contribution_base: Some(match settings.contribution_base {
                    ExampleContributionBase::Turnover => ContributionBase::Turnover,
                    ExampleContributionBase::Result => ContributionBase::Result,
                }),
                net_pay_aimed_for: Some(Some(settings.net_pay_aimed_for.clone())),
                hours: Some(Some(twelve(&settings.hours, object)?)),
                change_of_the_second_year: Some(second),
                change_of_the_third_year: Some(third),
                days_open: Some(twelve(&days, object)?),
                seasons: Some(seasons),
                own_contribution: Some(forecast.financing.own_contribution.clone()),
                ..ForecastChange::default()
            },
            actor: self.actor(),
        };
        let writes = self.forecast.ports().await;
        let ports = ChangeForecastPorts {
            writes: writes.unit,
        };
        written(forecast.id, object, change_forecast(ports, request).await)
    }
}
