use comptoir_kernel::{Amount, Sign};

use super::charges_of_the_years::{ChargeFigures, ChargesOfTheYears, YEARS};
use super::financing::{Financing, LoanSchedule, TheStart};
use super::forecast::Forecast;
use super::month::{MONTHS_IN_A_YEAR, Month};
use super::result::ResultOfTheYears;

fn added<'a>(amounts: impl IntoIterator<Item = &'a Amount>) -> Amount {
    (amounts.into_iter()).fold(Amount::zero(), |sum, amount| sum.plus(amount))
}

/// What comes in and goes out of the account in a month of the cash plan (`Previsionnel-
/// tresorerie`), every figure exact, never rounded, each written as what it brings or takes, the
/// start alone signed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CashFlows {
    /// In the first month: the own contribution and the loans less the investments and the whole
    /// start, below zero when the needs are more.
    pub start: Amount,
    /// The aids paid in the month.
    pub aids: Amount,
    /// The turnover of the month.
    pub sales: Amount,
    /// The material, the packaging and the energy of the pieces, and the fees of the channels.
    pub variable_costs: Amount,
    /// The staff paid by the hour and the helpers of the gatherings.
    pub staff: Amount,
    /// The charges of each month as dated and those of each year in their month.
    pub charges: Amount,
    /// The person's contributions, as the result counts them.
    pub contributions: Amount,
    /// The interest of the loans' payments.
    pub interest: Amount,
    /// The capital of the loans' payments.
    pub capital: Amount,
    /// The net pay aimed for, from the first month open.
    pub drawings: Amount,
}

impl CashFlows {
    /// What comes in: the start, the aids and the sales.
    pub fn coming_in(&self) -> Amount {
        self.start.plus(&self.aids).plus(&self.sales)
    }

    /// What goes out: the variable costs, the staff, the charges, the contributions, the loans'
    /// payments and the drawings.
    pub fn going_out(&self) -> Amount {
        added([
            &self.variable_costs,
            &self.staff,
            &self.charges,
            &self.contributions,
            &self.interest,
            &self.capital,
            &self.drawings,
        ])
    }

    /// What the month adds to the account, below zero when it takes more than it brings.
    pub fn flow(&self) -> Amount {
        self.coming_in().minus(&self.going_out())
    }
}

/// A month of the cash plan: the account at its beginning, what comes in and goes out, and the
/// account at its end, its beginning and its flow.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CashMonth {
    pub month: Month,
    pub beginning: Amount,
    pub flows: CashFlows,
    pub end: Amount,
}

/// The financing plan of a year (`Previsionnel-xl-financement`): its needs against its resources,
/// and the change of the cash they give, the change of the cash plan over the year.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FinancingPlanYear {
    /// The amounts kept of the investments, in the first year.
    pub investments: Amount,
    /// The start in cash only, the deposit and the starting stock, in the first year.
    pub deposit_and_stock: Amount,
    /// The capital of the loans repaid over the year.
    pub capital_repaid: Amount,
    /// The drawings of the year.
    pub drawings: Amount,
    /// In the first year.
    pub own_contribution: Amount,
    /// The amounts of the loans, in the first year.
    pub loans: Amount,
    /// The aids paid in the year.
    pub aids: Amount,
    /// What is left of the year and its depreciation.
    pub self_financing_capacity: Amount,
}

impl FinancingPlanYear {
    /// The investments, the deposit and the stock, the capital repaid and the drawings.
    pub fn needs(&self) -> Amount {
        added([
            &self.investments,
            &self.deposit_and_stock,
            &self.capital_repaid,
            &self.drawings,
        ])
    }

    /// The own contribution, the loans, the aids and the self-financing capacity.
    pub fn resources(&self) -> Amount {
        added([
            &self.own_contribution,
            &self.loans,
            &self.aids,
            &self.self_financing_capacity,
        ])
    }

    /// The resources less the needs: the change of the cash over the year.
    pub fn change_of_the_cash(&self) -> Amount {
        self.resources().minus(&self.needs())
    }
}

/// The cash plan of the forecast (glossary, "Cash plan"; `Previsionnel-tresorerie`,
/// `Previsionnel-xl-tresorerie`): the thirty-six months from the first month, the account at the
/// beginning and the end of each, from nothing before the start; and the financing plan of each
/// year (glossary, "Financing plan"). It counts what the result does not, the start, the aids, the
/// capital of the loans and the drawings, the charges of each year in their month rather than
/// spread, and no depreciation (decisions.md, "The forecast, redrawn from a spreadsheet", choices
/// 4, 9 and 14). Every figure exact, never rounded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CashPlan {
    /// The thirty-six months from the first month.
    pub months: Vec<CashMonth>,
    /// The three years.
    pub financing_plan: Vec<FinancingPlanYear>,
}

impl CashPlan {
    /// The cash plan of a forecast from its result, its charges over the three years, its loans
    /// and its aids and its start. In the first month the start comes in, the own contribution and
    /// the loans less the investments and the whole start; an aid in its month; then each month the
    /// sales of the result come in, and go out its variable costs, its staff, the charges of each
    /// month as dated and those of each year in their month, its contributions, the loans'
    /// payments, and the drawings, the net pay aimed for each month from the first month of the
    /// first year with a day open (decisions.md, "The choices of the tickets of M4", 11).
    pub fn of(
        forecast: &Forecast,
        result: &ResultOfTheYears,
        of_the_years: &ChargesOfTheYears,
        financing: &[Financing],
        the_start: &TheStart,
    ) -> Self {
        let schedules: Vec<LoanSchedule> = (financing.iter())
            .filter_map(|financing| financing.schedule(forecast.first_month()))
            .collect();
        let first_open = forecast.days_open().iter().position(|days| !days.is_zero());
        let mut account = Amount::zero();
        let months: Vec<CashMonth> = (result.months.iter().enumerate())
            .map(|(place, (month, figures))| {
                let year = place / MONTHS_IN_A_YEAR;
                let drawn = first_open.is_some_and(|first| place >= first);
                let flows = CashFlows {
                    start: match place {
                        0 => the_start.left(),
                        _ => Amount::zero(),
                    },
                    aids: added(
                        (the_start.aids.iter())
                            .filter(|(_, paid, _)| paid == month)
                            .map(|(_, _, amount)| amount),
                    ),
                    sales: figures.turnover.clone(),
                    variable_costs: figures.variable_costs(),
                    staff: figures.staff.clone(),
                    charges: charges_paid(of_the_years, *month, year),
                    contributions: figures.contributions.clone(),
                    interest: figures.interest.clone(),
                    capital: added(
                        (schedules.iter())
                            .filter_map(|schedule| schedule.in_the_month(*month))
                            .map(|paid| &paid.capital),
                    ),
                    drawings: match (forecast.net_pay_aimed_for(), drawn) {
                        (Some(pay), true) => pay.clone(),
                        _ => Amount::zero(),
                    },
                };
                let beginning = account.clone();
                account = account.plus(&flows.flow());
                CashMonth {
                    month: *month,
                    beginning,
                    flows,
                    end: account.clone(),
                }
            })
            .collect();
        let financing_plan = (0..YEARS)
            .map(|year| financing_plan_of(year, &months, result, of_the_years, the_start))
            .collect();
        Self {
            months,
            financing_plan,
        }
    }

    /// The twelve months of a year, from 0 for the first; none past the third.
    pub fn year(&self, year: usize) -> &[CashMonth] {
        let from = (year * MONTHS_IN_A_YEAR).min(self.months.len());
        let to = (from + MONTHS_IN_A_YEAR).min(self.months.len());
        &self.months[from..to]
    }

    /// The month of a year whose end is the lowest, the first of them on equal figures
    /// (decisions.md, "The choices of the tickets of M4", 19); none past the third year.
    pub fn lowest(&self, year: usize) -> Option<&CashMonth> {
        first_of(self.year(year), Sign::Negative)
    }

    /// The month of a year whose end is the highest, the first of them on equal figures; none past
    /// the third year.
    pub fn highest(&self, year: usize) -> Option<&CashMonth> {
        first_of(self.year(year), Sign::Positive)
    }

    /// The account at the end of a year, from 0 for the first; none past the third.
    pub fn end_of_the_year(&self, year: usize) -> Option<&Amount> {
        self.year(year).last().map(|month| &month.end)
    }

    /// The month of the cash plan, none for a month outside the three years.
    pub fn month(&self, month: Month) -> Option<&CashMonth> {
        self.months.iter().find(|of| of.month == month)
    }
}

/// The month whose end is furthest the way of the sign, the first of them on equal figures.
fn first_of(months: &[CashMonth], way: Sign) -> Option<&CashMonth> {
    months.iter().fold(None, |kept, month| match kept {
        Some(kept) if month.end.compare(&kept.end) != way => Some(kept),
        _ => Some(month),
    })
}

/// The charges paid in a month of a year: each charge of each month as dated, each charge of each
/// year in its month. The shares of sales are in the variable costs, the start in the start.
fn charges_paid(of_the_years: &ChargesOfTheYears, month: Month, year: usize) -> Amount {
    (of_the_years.charges.iter()).fold(Amount::zero(), |paid, charge| {
        let of_the_month = match &charge.figures {
            ChargeFigures::EachMonth(_) => charge.in_the_month(month).cloned(),
            ChargeFigures::EachYear {
                month: of_the_year,
                years,
            } => (*of_the_year == month.month())
                .then(|| years.get(year).cloned())
                .flatten(),
            ChargeFigures::ShareOfSales(_) | ChargeFigures::Start { .. } => None,
        };
        paid.plus(&of_the_month.unwrap_or_else(Amount::zero))
    })
}

/// The financing plan of a year from the months of its cash plan, its result and the start.
fn financing_plan_of(
    year: usize,
    months: &[CashMonth],
    result: &ResultOfTheYears,
    of_the_years: &ChargesOfTheYears,
    the_start: &TheStart,
) -> FinancingPlanYear {
    let of_the_year: Vec<&CashMonth> = months
        .iter()
        .skip(year * MONTHS_IN_A_YEAR)
        .take(MONTHS_IN_A_YEAR)
        .collect();
    let in_the_first = |amount: Amount| match year {
        0 => amount,
        _ => Amount::zero(),
    };
    let deposit_and_stock =
        added(
            (of_the_years.charges.iter()).filter_map(|charge| match &charge.figures {
                ChargeFigures::Start {
                    amount,
                    is_a_charge: false,
                    ..
                } => Some(amount),
                _ => None,
            }),
        );
    let self_financing_capacity = result.year(year).map_or_else(Amount::zero, |figures| {
        figures.income_statement().self_financing_capacity.amount
    });
    FinancingPlanYear {
        investments: in_the_first(the_start.investments.clone()),
        deposit_and_stock: in_the_first(deposit_and_stock),
        capital_repaid: added(of_the_year.iter().map(|month| &month.flows.capital)),
        drawings: added(of_the_year.iter().map(|month| &month.flows.drawings)),
        own_contribution: in_the_first(the_start.own_contribution.clone()),
        loans: in_the_first(the_start.loans.clone()),
        aids: added(of_the_year.iter().map(|month| &month.flows.aids)),
        self_financing_capacity,
    }
}
