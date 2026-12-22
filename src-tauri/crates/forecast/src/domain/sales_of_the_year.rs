use comptoir_kernel::{Amount, Ratio, Sign};

use super::calendar::Season;
use super::forecast::Forecast;
use super::incomplete_cost::{Bound, MissingInTheForecast, gathered};
use super::month::Month;
use super::sale::{Sale, SaleId, SaleWay};
use super::sale_unit::{MissingInAUnit, SaleUnit};

/// A whole, in percent.
const WHOLE_PERCENT: i64 = 100;
/// The value of the unit of an amount over the year.
const EUROS_OF_THE_UNIT_OF_AN_AMOUNT: i64 = 100;
const MINUTES_IN_AN_HOUR: i64 = 60;

/// What a sale brings, costs and takes over a period, a month or the first year, every figure
/// exact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaleFigures {
    /// The visitors, the markets or the people of a gathering; none for an amount over the year,
    /// which counts no unit.
    pub units: Option<Ratio>,
    /// The dates of a gathering held; none for the other ways.
    pub dates: Option<Ratio>,
    /// At the prices as typed, without their VAT at a venue subject to it.
    pub turnover: Amount,
    /// The VAT the sales collect beside their turnover at a venue subject to VAT; nothing
    /// otherwise.
    pub vat: Amount,
    /// The material, the packaging and the energy; for an amount over the year, its turnover at
    /// its cost rate.
    pub cost: Amount,
    pub flat_amounts: Amount,
    pub placement: Amount,
    /// The helper of a gathering, paid at each date held, counted in the staff.
    pub helper: Amount,
    /// The hours of work: the working time of the units, a gathering's hours a date alone.
    pub hours: Ratio,
}

impl SaleFigures {
    fn nothing(units: Option<Ratio>, dates: Option<Ratio>) -> Self {
        Self {
            units,
            dates,
            turnover: Amount::zero(),
            vat: Amount::zero(),
            cost: Amount::zero(),
            flat_amounts: Amount::zero(),
            placement: Amount::zero(),
            helper: Amount::zero(),
            hours: Ratio::zero(),
        }
    }

    /// These figures and others added, a count kept when either has one.
    fn plus(&self, other: &Self) -> Self {
        let count = |one: &Option<Ratio>, another: &Option<Ratio>| match (one, another) {
            (None, None) => None,
            _ => Some((one.iter().chain(another.iter())).fold(Ratio::zero(), |sum, n| sum.plus(n))),
        };
        Self {
            units: count(&self.units, &other.units),
            dates: count(&self.dates, &other.dates),
            turnover: self.turnover.plus(&other.turnover),
            vat: self.vat.plus(&other.vat),
            cost: self.cost.plus(&other.cost),
            flat_amounts: self.flat_amounts.plus(&other.flat_amounts),
            placement: self.placement.plus(&other.placement),
            helper: self.helper.plus(&other.helper),
            hours: self.hours.plus(&other.hours),
        }
    }
}

/// A sale of the forecast over the first year, month by month from its first month.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaleOfTheYear {
    pub sale: SaleId,
    /// The twelve months of the first year, each with its figures.
    pub months: Vec<(Month, SaleFigures)>,
    /// What its unit lacks (`SaleUnit::missing`).
    pub missing: Vec<MissingInAUnit>,
}

impl SaleOfTheYear {
    /// Whether its cost leaves nothing out (`SaleUnit::cost_is_complete`).
    pub fn cost_is_complete(&self) -> bool {
        !(self.missing.iter()).any(MissingInAUnit::leaves_the_cost_incomplete)
    }

    /// The bound of its cost each month and over the year, whatever it sells: at least when its
    /// cost leaves something out ("Coût incomplet").
    pub fn bound_of_the_cost(&self) -> Bound {
        match self.cost_is_complete() {
            true => Bound::Exact,
            false => Bound::AtLeast,
        }
    }

    /// The figures of the first year: those of its months added.
    pub fn year(&self) -> SaleFigures {
        let mut months = self.months.iter().map(|(_, figures)| figures);
        let first = months
            .next()
            .cloned()
            .unwrap_or_else(|| SaleFigures::nothing(None, None));
        months.fold(first, |year, month| year.plus(month))
    }
}

/// The sales together in a month of the first year, under its days open and its season.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthOfTheSales {
    pub month: Month,
    pub days_open: Ratio,
    /// None for a month closed.
    pub season: Option<Season>,
    pub turnover: Amount,
    /// The visitors of the sales by visitors and a basket.
    pub visitors: Ratio,
    /// The hours of work of every sale.
    pub hours: Ratio,
}

/// The sales of the forecast month by month over the first year (`Previsionnel-annee`), each the
/// way it is sold, then the months together, every figure exact, never rounded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SalesOfTheYear {
    /// In the order the sales were given.
    pub sales: Vec<SaleOfTheYear>,
    /// The twelve months of the first year.
    pub months: Vec<MonthOfTheSales>,
}

impl SalesOfTheYear {
    /// Each sale computed month by month from its unit, under the calendar of the forecast: a
    /// visitor sale sells its days open times its visitors a day of the season, none in a month
    /// without a season; a market its markets of the month, whatever the calendar; a gathering
    /// its dates of the month times its people of the season at its price, no date in a month
    /// without a season, its hours a date and its helper at each date held; an amount over the
    /// year its share of the month, whatever the calendar, at its cost rate and its hours for
    /// each 100 €.
    pub fn of(forecast: &Forecast, sales: &[(Sale, SaleUnit)]) -> Self {
        let months = forecast.months();
        let calendar: Vec<(Month, &Ratio, Option<Season>)> = (months.iter().copied())
            .zip(forecast.days_open().iter())
            .zip(forecast.seasons().iter().copied())
            .map(|((month, days), season)| (month, days, season))
            .collect();
        let of_the_year: Vec<SaleOfTheYear> = sales
            .iter()
            .map(|(sale, unit)| SaleOfTheYear {
                sale: sale.id(),
                months: (calendar.iter().enumerate())
                    .map(|(at, &(month, days, season))| {
                        (month, figures_of(sale, unit, at, days, season))
                    })
                    .collect(),
                missing: unit.missing.clone(),
            })
            .collect();
        let together = (calendar.iter().enumerate())
            .map(|(at, &(month, days, season))| {
                let of_the_month = |sale: &SaleOfTheYear| sale.months[at].1.clone();
                let mut turnover = Amount::zero();
                let mut visitors = Ratio::zero();
                let mut hours = Ratio::zero();
                for ((sale, _), its_year) in sales.iter().zip(&of_the_year) {
                    let figures = of_the_month(its_year);
                    turnover = turnover.plus(&figures.turnover);
                    hours = hours.plus(&figures.hours);
                    if let (SaleWay::VisitorsAndBasket { .. }, Some(units)) =
                        (sale.way(), &figures.units)
                    {
                        visitors = visitors.plus(units);
                    }
                }
                MonthOfTheSales {
                    month,
                    days_open: days.clone(),
                    season,
                    turnover,
                    visitors,
                    hours,
                }
            })
            .collect();
        Self {
            sales: of_the_year,
            months: together,
        }
    }

    /// The sale of this identifier over the year, none for a sale not given.
    pub fn sale(&self, id: SaleId) -> Option<&SaleOfTheYear> {
        self.sales.iter().find(|sale| sale.sale == id)
    }

    /// Whether the cost of every sale leaves nothing out.
    pub fn cost_is_complete(&self) -> bool {
        self.sales.iter().all(SaleOfTheYear::cost_is_complete)
    }

    /// What the costs of the sales leave out, each once with the sales it reaches, in the order
    /// of the sales.
    pub fn missing(&self) -> Vec<MissingInTheForecast> {
        gathered((self.sales.iter()).map(|sale| (sale.sale, sale.missing.as_slice())))
    }

    /// The turnover of the first year.
    pub fn turnover(&self) -> Amount {
        (self.months.iter()).fold(Amount::zero(), |total, month| total.plus(&month.turnover))
    }

    /// The visitors of the first year.
    pub fn visitors(&self) -> Ratio {
        (self.months.iter()).fold(Ratio::zero(), |total, month| total.plus(&month.visitors))
    }

    /// The hours of work of the first year.
    pub fn hours(&self) -> Ratio {
        (self.months.iter()).fold(Ratio::zero(), |total, month| total.plus(&month.hours))
    }

    /// The month of the most hours of work, the first of them on equal hours (decisions.md, "The
    /// choices of the tickets of M4", 19): the first month when none has an hour.
    pub fn busiest_month(&self) -> Option<&MonthOfTheSales> {
        self.months
            .iter()
            .fold(None, |busiest, month| match busiest {
                Some(kept) if month.hours.compare(&kept.hours) != Sign::Positive => Some(kept),
                _ => Some(month),
            })
    }
}

/// The units of a month scaled from one unit: what it brings, costs and takes.
fn scaled(unit: &SaleUnit, units: &Ratio) -> SaleFigures {
    let minutes = unit.working_time.clone().unwrap_or_else(Ratio::zero);
    SaleFigures {
        units: Some(units.clone()),
        dates: None,
        turnover: unit.value.times(units),
        vat: unit.vat.times(units),
        cost: unit.cost.times(units),
        flat_amounts: unit.flat_amounts.times(units),
        placement: unit.placement.times(units),
        helper: Amount::zero(),
        hours: minutes
            .times(units)
            .times(&Ratio::of(1, MINUTES_IN_AN_HOUR)),
    }
}

fn of_the_season(season: Option<Season>, winter: &Ratio, summer: &Ratio) -> Ratio {
    match season {
        Some(Season::Winter) => winter.clone(),
        Some(Season::Summer) => summer.clone(),
        None => Ratio::zero(),
    }
}

/// A sale in the month at its place in the first year, under its days open and its season.
fn figures_of(
    sale: &Sale,
    unit: &SaleUnit,
    at: usize,
    days: &Ratio,
    season: Option<Season>,
) -> SaleFigures {
    match sale.way() {
        SaleWay::VisitorsAndBasket {
            visitors_in_winter,
            visitors_in_summer,
            ..
        } => {
            let a_day = of_the_season(season, visitors_in_winter, visitors_in_summer);
            scaled(unit, &days.times(&a_day))
        }
        SaleWay::ByMarket { markets, .. } => scaled(unit, &markets[at]),
        SaleWay::Gathering {
            people_in_winter,
            people_in_summer,
            dates,
            hours_per_date,
            helper,
            ..
        } => {
            let held = match season {
                Some(_) => dates[at].clone(),
                None => Ratio::zero(),
            };
            let people = held.times(&of_the_season(season, people_in_winter, people_in_summer));
            let helper = helper
                .as_ref()
                .map_or_else(Amount::zero, |helper| helper.cost_per_date.times(&held));
            SaleFigures {
                dates: Some(held.clone()),
                helper,
                hours: hours_per_date.times(&held),
                ..scaled(unit, &people)
            }
        }
        SaleWay::AmountOverTheYear { amount, shares, .. } => {
            let share = shares[at].times(&Ratio::of(1, WHOLE_PERCENT));
            let turnover = amount.times(&share);
            let units_of_100 = turnover
                .euros()
                .times(&Ratio::of(1, EUROS_OF_THE_UNIT_OF_AN_AMOUNT));
            SaleFigures {
                units: None,
                ..scaled(unit, &units_of_100)
            }
        }
    }
}
