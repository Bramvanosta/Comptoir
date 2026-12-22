use comptoir_kernel::{Amount, Ratio, Sign};

use super::charge::{Charge, ChargeId, ChargeKind};
use super::charges_of_the_years::{ChargeFigures, ChargesOfTheYears, YEARS};
use super::financing::{Financing, LoanSchedule};
use super::forecast::{ContributionBase, Forecast, HoursOfTheMonths};
use super::incomplete_cost::{Bound, Bounds, MissingInTheForecast};
use super::investment::{DepreciationOfTheYears, Investment};
use super::month::{MONTHS_IN_A_YEAR, Month};
use super::sale::SaleId;
use super::sales_of_the_year::SalesOfTheYear;
use super::staff::StaffMember;

/// A whole, in percent.
const WHOLE_PERCENT: i64 = 100;

fn percent(rate: &Ratio) -> Ratio {
    rate.times(&Ratio::of(1, WHOLE_PERCENT))
}

fn a_twelfth(amount: &Amount) -> Amount {
    amount.times(&Ratio::of(1, MONTHS_IN_A_YEAR))
}

fn added<'a>(amounts: impl IntoIterator<Item = &'a Amount>) -> Amount {
    (amounts.into_iter()).fold(Amount::zero(), |sum, amount| sum.plus(amount))
}

/// What the forecast brings, costs and leaves over a period, a month or a year (`Previsionnel-
/// synthese`, `Previsionnel-annee`): the turnover of each sale, the variable costs, the charges, the
/// staff, the start, the depreciation, the interest and the contributions, every figure exact,
/// never rounded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultFigures {
    pub turnover: Amount,
    /// Each sale with its turnover, in the order of the sales.
    pub sales: Vec<(SaleId, Amount)>,
    /// The material, the packaging and the energy of the pieces.
    pub material: Amount,
    pub flat_amounts: Amount,
    pub placement: Amount,
    /// Each share of sales with what it takes, in the order of the charges.
    pub shares_of_sales: Vec<(ChargeId, Amount)>,
    /// The charges of each month as dated, and those of each year spread evenly over its months.
    pub charges: Amount,
    /// The part of the charges that are taxes: the charges of each year marked a tax.
    pub taxes: Amount,
    /// The staff paid by the hour and the helpers of the gatherings.
    pub staff: Amount,
    /// The start that is a charge of the first year, in its first month.
    pub start: Amount,
    pub depreciation: Amount,
    /// The interest of the loans, as their schedules give it.
    pub interest: Amount,
    /// The person's contributions, on the turnover of the period or a share of the year's result.
    pub contributions: Amount,
    /// The VAT the sales collect beside their turnover at a venue subject to VAT, out of the
    /// result, for the cash plan; nothing otherwise.
    pub vat_collected: Amount,
}

impl ResultFigures {
    fn nothing() -> Self {
        Self {
            turnover: Amount::zero(),
            sales: Vec::new(),
            material: Amount::zero(),
            flat_amounts: Amount::zero(),
            placement: Amount::zero(),
            shares_of_sales: Vec::new(),
            charges: Amount::zero(),
            taxes: Amount::zero(),
            staff: Amount::zero(),
            start: Amount::zero(),
            depreciation: Amount::zero(),
            interest: Amount::zero(),
            contributions: Amount::zero(),
            vat_collected: Amount::zero(),
        }
    }

    /// These figures and others added, each sale and each share with its own.
    fn plus(&self, other: &Self) -> Self {
        Self {
            turnover: self.turnover.plus(&other.turnover),
            sales: merged(&self.sales, &other.sales),
            material: self.material.plus(&other.material),
            flat_amounts: self.flat_amounts.plus(&other.flat_amounts),
            placement: self.placement.plus(&other.placement),
            shares_of_sales: merged(&self.shares_of_sales, &other.shares_of_sales),
            charges: self.charges.plus(&other.charges),
            taxes: self.taxes.plus(&other.taxes),
            staff: self.staff.plus(&other.staff),
            start: self.start.plus(&other.start),
            depreciation: self.depreciation.plus(&other.depreciation),
            interest: self.interest.plus(&other.interest),
            contributions: self.contributions.plus(&other.contributions),
            vat_collected: self.vat_collected.plus(&other.vat_collected),
        }
    }

    /// What the shares of sales take together.
    pub fn shares(&self) -> Amount {
        added(self.shares_of_sales.iter().map(|(_, amount)| amount))
    }

    /// The fees of the channels: the flat amounts, the placements and the shares of sales.
    pub fn channel_fees(&self) -> Amount {
        self.flat_amounts.plus(&self.placement).plus(&self.shares())
    }

    /// The material, the packaging and the energy, and the fees of the channels.
    pub fn variable_costs(&self) -> Amount {
        self.material.plus(&self.channel_fees())
    }

    /// The margin on variable costs: the turnover less the variable costs.
    pub fn margin(&self) -> Amount {
        self.turnover.minus(&self.variable_costs())
    }

    /// The margin on variable costs over the turnover, in percent; none without turnover.
    pub fn margin_rate(&self) -> Option<Ratio> {
        share_of(&self.margin(), &self.turnover)
    }

    /// The result before contributions: the margin less the charges, the staff, the start, the
    /// depreciation and the interest.
    pub fn result_before_contributions(&self) -> Amount {
        (self.margin())
            .minus(&self.charges)
            .minus(&self.staff)
            .minus(&self.start)
            .minus(&self.depreciation)
            .minus(&self.interest)
    }

    /// What is left: the result before contributions less the contributions.
    pub fn left(&self) -> Amount {
        self.result_before_contributions()
            .minus(&self.contributions)
    }

    /// The period as an accountant reads it (`Previsionnel-xl-resultat`), each line with its share
    /// of the turnover: the purchases consumed, the material, the packaging and the energy; the
    /// external charges, the charges that are not taxes, the fees of the channels and the start;
    /// the taxes, the charges of each year marked a tax; then the staff, the person's
    /// contributions, the depreciation and the interest as financial charges. The result of the
    /// year is what is left.
    pub fn income_statement(&self) -> IncomeStatement {
        let line = |amount: Amount| IncomeStatementLine {
            share: share_of(&amount, &self.turnover),
            amount,
        };
        let gross_margin = self.turnover.minus(&self.material);
        let external_charges = (self.charges.minus(&self.taxes))
            .plus(&self.channel_fees())
            .plus(&self.start);
        let gross_operating_surplus = (gross_margin.minus(&external_charges))
            .minus(&self.taxes)
            .minus(&self.staff)
            .minus(&self.contributions);
        let operating_result = gross_operating_surplus.minus(&self.depreciation);
        let result_of_the_year = operating_result.minus(&self.interest);
        IncomeStatement {
            sales: (self.sales.iter())
                .map(|(sale, turnover)| (*sale, line(turnover.clone())))
                .collect(),
            turnover: line(self.turnover.clone()),
            purchases_consumed: line(self.material.clone()),
            gross_margin: line(gross_margin),
            external_charges: line(external_charges),
            taxes: line(self.taxes.clone()),
            staff: line(self.staff.clone()),
            contributions: line(self.contributions.clone()),
            gross_operating_surplus: line(gross_operating_surplus),
            depreciation: line(self.depreciation.clone()),
            operating_result: line(operating_result),
            financial_charges: line(self.interest.clone()),
            self_financing_capacity: line(result_of_the_year.plus(&self.depreciation)),
            result_of_the_year: line(result_of_the_year),
        }
    }
}

/// A line of the income statement: its amount and its share of the turnover, in percent; none
/// without turnover.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncomeStatementLine {
    pub amount: Amount,
    pub share: Option<Ratio>,
}

/// The income statement of a year as an accountant reads it (`Previsionnel-xl-resultat`), every
/// figure exact, each line with its share of the turnover. A charge is written as the amount it
/// takes, never below zero.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncomeStatement {
    /// Each sale with its turnover, in the order of the sales.
    pub sales: Vec<(SaleId, IncomeStatementLine)>,
    pub turnover: IncomeStatementLine,
    /// The material, the packaging and the energy of the pieces.
    pub purchases_consumed: IncomeStatementLine,
    /// The turnover less the purchases consumed.
    pub gross_margin: IncomeStatementLine,
    /// The charges that are not taxes, the fees of the channels and the start that is a charge.
    pub external_charges: IncomeStatementLine,
    /// The charges of each year marked a tax.
    pub taxes: IncomeStatementLine,
    pub staff: IncomeStatementLine,
    /// The person's contributions.
    pub contributions: IncomeStatementLine,
    /// The gross margin less the external charges, the taxes, the staff and the contributions.
    pub gross_operating_surplus: IncomeStatementLine,
    pub depreciation: IncomeStatementLine,
    /// The gross operating surplus less the depreciation.
    pub operating_result: IncomeStatementLine,
    /// The interest of the loans.
    pub financial_charges: IncomeStatementLine,
    /// The operating result less the financial charges: what is left.
    pub result_of_the_year: IncomeStatementLine,
    /// The result of the year and the depreciation.
    pub self_financing_capacity: IncomeStatementLine,
}

/// The turnover of the first year at which what is left is nothing, or the net pay aimed for each
/// month, and the month the turnover added since the first month reaches it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BreakEven {
    /// At least when a cost of the sales leaves something out, as what the turnover lacks is.
    pub bound: Bound,
    pub turnover: Amount,
    /// The month the turnover added since the first month reaches the break-even, with the
    /// turnover added by its end; none when the first year does not reach it.
    pub reached: Option<(Month, Amount)>,
    /// What the turnover of the first year lacks to reach it; none when it reaches it.
    pub missing: Option<Amount>,
}

/// Two lists of amounts by identifier added, those of the first in their order, then those only
/// the second has.
fn merged<Id: Copy + PartialEq>(
    one: &[(Id, Amount)],
    another: &[(Id, Amount)],
) -> Vec<(Id, Amount)> {
    let mut together: Vec<(Id, Amount)> = one.to_vec();
    for (id, amount) in another {
        match together.iter_mut().find(|(its, _)| its == id) {
            Some((_, kept)) => *kept = kept.plus(amount),
            None => together.push((*id, amount.clone())),
        }
    }
    together
}

/// An amount over the turnover, in percent; none without turnover.
fn share_of(amount: &Amount, turnover: &Amount) -> Option<Ratio> {
    let share = amount.euros().divided_by(turnover.euros()).ok()?;
    Some(share.times(&Ratio::from(WHOLE_PERCENT)))
}

/// The result of the forecast over its three years (`Previsionnel-synthese`, `Previsionnel-annee`,
/// `Previsionnel-3ans`): the thirty-six months from the first month, the first year month by month
/// and years 2 and 3 by each year's change on the units of the year before, keeping the prices,
/// the charges as dated, the staff and the helpers' dates (decisions.md, "The forecast, redrawn
/// from a spreadsheet", choices 7 and 17); then each year, against the net pay aimed for and the
/// target hourly rate of the venue. Depreciation and interest count in it, the capital of a loan
/// and an aid do not (choices 4, 9 and 14). Every figure exact, never rounded; when a cost of the
/// sales leaves something out, each is computed with what the rest costs and says its bound
/// (`Bounds`), and what is missing is gathered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultOfTheYears {
    /// The thirty-six months from the first month, each with its figures.
    pub months: Vec<(Month, ResultFigures)>,
    /// The three years, each its twelve months added.
    pub years: Vec<ResultFigures>,
    /// The contribution rate, in percent: 0 % until the person gives one.
    pub contribution_rate: Ratio,
    pub contribution_base: ContributionBase,
    /// Each month; none until the person gives it.
    pub net_pay_aimed_for: Option<Amount>,
    /// The person's hours of each month, the same each year; none until the person types them.
    pub hours: Option<HoursOfTheMonths>,
    /// The target hourly rate of the venue, none when it has none.
    pub target_hourly_rate: Option<Amount>,
    /// The bound of each figure of each month and each year, the same for all: the costs of the
    /// sales are those of the first year's units.
    pub bounds: Bounds,
    /// What the costs of the sales leave out, each once with the sales it reaches.
    pub missing: Vec<MissingInTheForecast>,
}

impl ResultOfTheYears {
    /// The result of the forecast from its sales of the first year, its charges and its staff, its
    /// investments and its loans, and the target hourly rate of the venue. Each month of a year
    /// after the first sells each sale's figures of the same month of the first year times the
    /// changes of the years since, its helpers paid at the same dates. The contributions are, on
    /// the turnover, the turnover of each month at the rate; on the result, the rate of the year's
    /// result before contributions spread evenly over its twelve months, nothing when that result
    /// is under zero (decisions.md, "The choices of the tickets of M4", 9). A contribution rate not
    /// given counts as 0 %, the forecast naming it missing.
    pub fn of(
        forecast: &Forecast,
        sales: &SalesOfTheYear,
        charges: &[Charge],
        staff: &[StaffMember],
        investments: &[Investment],
        financing: &[Financing],
        target_hourly_rate: Option<Amount>,
    ) -> Self {
        let of_the_years = ChargesOfTheYears::of(forecast, charges, staff, sales);
        let depreciation = DepreciationOfTheYears::of(forecast.first_month(), investments);
        let schedules: Vec<LoanSchedule> = (financing.iter())
            .filter_map(|financing| financing.schedule(forecast.first_month()))
            .collect();
        let factors = factors_of_the_years(forecast);
        let rate = forecast
            .contribution_rate()
            .cloned()
            .unwrap_or_else(Ratio::zero);
        let mut months: Vec<(Month, ResultFigures)> = (of_the_years.months.iter().enumerate())
            .map(|(place, &month)| {
                let year = place / MONTHS_IN_A_YEAR;
                let figures = MonthFigures {
                    place,
                    month,
                    factor: &factors[year.min(YEARS - 1)],
                    sales,
                    charges,
                    of_the_years: &of_the_years,
                    depreciation: &depreciation,
                    schedules: &schedules,
                }
                .figures();
                (month, figures)
            })
            .collect();
        for year in months.chunks_mut(MONTHS_IN_A_YEAR) {
            contribute(year, &rate, forecast.contribution_base());
        }
        let years = (months.chunks(MONTHS_IN_A_YEAR))
            .map(|year| {
                (year.iter()).fold(ResultFigures::nothing(), |sum, (_, month)| sum.plus(month))
            })
            .collect();
        Self {
            months,
            years,
            contribution_rate: rate,
            contribution_base: forecast.contribution_base(),
            net_pay_aimed_for: forecast.net_pay_aimed_for().cloned(),
            hours: forecast.hours().cloned(),
            target_hourly_rate,
            bounds: Bounds::of(sales.cost_is_complete(), forecast.contribution_base()),
            missing: sales.missing(),
        }
    }

    /// The twelve months of the first year.
    pub fn first_year(&self) -> &[(Month, ResultFigures)] {
        let first = self.months.len().min(MONTHS_IN_A_YEAR);
        &self.months[..first]
    }

    /// The figures of a month, none for a month outside the three years.
    pub fn month(&self, month: Month) -> Option<&ResultFigures> {
        (self.months.iter())
            .find(|(its, _)| *its == month)
            .map(|(_, figures)| figures)
    }

    /// The figures of a year, from 0 for the first; none past the third.
    pub fn year(&self, year: usize) -> Option<&ResultFigures> {
        self.years.get(year)
    }

    /// What is left of a year on average each month: the year's over twelve.
    pub fn left_a_month(&self, year: usize) -> Option<Amount> {
        Some(a_twelfth(&self.year(year)?.left()))
    }

    /// What a month leaves under the net pay aimed for, on average over a year, below zero when it
    /// leaves more; none without a pay aimed for.
    pub fn short_of_the_pay(&self, year: usize) -> Option<Amount> {
        let pay = self.net_pay_aimed_for.as_ref()?;
        Some(pay.minus(&self.left_a_month(year)?))
    }

    /// The person's hours of a year, those of the twelve months; none until they are typed.
    pub fn hours_of_a_year(&self) -> Option<Ratio> {
        let hours = self.hours.as_ref()?;
        Some((hours.iter()).fold(Ratio::zero(), |sum, month| sum.plus(month)))
    }

    /// What is left of a year for each of the person's hours, to set beside the target hourly
    /// rate; none without hours.
    pub fn left_an_hour(&self, year: usize) -> Option<Amount> {
        let hours = self.hours_of_a_year()?;
        self.year(year)?.left().divided_by(&hours).ok()
    }

    /// The break-even of the first year without pay: the turnover at which what is left is
    /// nothing. None when no turnover reaches it.
    pub fn break_even_without_pay(&self) -> Option<BreakEven> {
        self.break_even(&Amount::zero())
    }

    /// The break-even of the first year with the net pay aimed for: the turnover at which what is
    /// left is twelve times the pay. None without a pay aimed for, and when no turnover reaches it.
    pub fn break_even_with_pay(&self) -> Option<BreakEven> {
        let pay = self.net_pay_aimed_for.as_ref()?;
        self.break_even(&pay.times(&Ratio::from(MONTHS_IN_A_YEAR)))
    }

    /// The turnover of the first year at which what is left is an amount: the charges, the staff,
    /// the start, the depreciation and the interest of the year, what the year does not vary with,
    /// with that amount, over the margin rate on variable costs less the contribution rate on the
    /// turnover; on the result, that amount before its contributions over the margin rate alone
    /// (decisions.md, "The choices of the tickets of M4", 19). None without turnover, and when the
    /// margin rate is not above the rate the turnover pays.
    fn break_even(&self, left: &Amount) -> Option<BreakEven> {
        let first = self.year(0)?;
        let margin_rate = first
            .margin()
            .euros()
            .divided_by(first.turnover.euros())
            .ok()?;
        let fixed = first.margin().minus(&first.result_before_contributions());
        let rate = percent(&self.contribution_rate);
        let (needed, over) = match self.contribution_base {
            ContributionBase::Turnover => (left.clone(), margin_rate.minus(&rate)),
            ContributionBase::Result => {
                let before = left.divided_by(&Ratio::one().minus(&rate)).ok()?;
                (before, margin_rate)
            }
        };
        if over.sign() != Sign::Positive {
            return None;
        }
        let turnover = fixed.plus(&needed).divided_by(&over).ok()?;
        let mut sold = Amount::zero();
        let reached = self.first_year().iter().find_map(|(month, figures)| {
            sold = sold.plus(&figures.turnover);
            (sold.compare(&turnover) != Sign::Negative).then(|| (*month, sold.clone()))
        });
        let missing = match reached {
            Some(_) => None,
            None => Some(turnover.minus(&first.turnover)),
        };
        Some(BreakEven {
            bound: self.bounds.of_the_break_even(),
            turnover,
            reached,
            missing,
        })
    }
}

/// The factor of the units of each year on those of the first: 1, then each change on the year
/// before, 108 % then 108 % × 105 % in the set.
fn factors_of_the_years(forecast: &Forecast) -> [Ratio; YEARS] {
    let changed =
        |factor: &Ratio, change: &Ratio| factor.times(&Ratio::one().plus(&percent(change)));
    let second = changed(&Ratio::one(), forecast.change_of_the_second_year());
    let third = changed(&second, forecast.change_of_the_third_year());
    [Ratio::one(), second, third]
}

/// The contributions of the months of one year, at the rate on its base.
fn contribute(year: &mut [(Month, ResultFigures)], rate: &Ratio, base: ContributionBase) {
    match base {
        ContributionBase::Turnover => {
            for (_, month) in year.iter_mut() {
                month.contributions = month.turnover.times(&percent(rate));
            }
        }
        ContributionBase::Result => {
            let result = (year.iter()).fold(Amount::zero(), |sum, (_, month)| {
                sum.plus(&month.result_before_contributions())
            });
            let of_the_year = match result.sign() {
                Sign::Negative => Amount::zero(),
                Sign::Zero | Sign::Positive => result.times(&percent(rate)),
            };
            for (_, month) in year.iter_mut() {
                month.contributions = a_twelfth(&of_the_year);
            }
        }
    }
}

/// What a month of the three years is computed from.
struct MonthFigures<'a> {
    /// From 0 for the first month.
    place: usize,
    month: Month,
    /// The factor of the units of its year on the first.
    factor: &'a Ratio,
    sales: &'a SalesOfTheYear,
    charges: &'a [Charge],
    of_the_years: &'a ChargesOfTheYears,
    depreciation: &'a [DepreciationOfTheYears],
    schedules: &'a [LoanSchedule],
}

impl MonthFigures<'_> {
    /// The figures of the month before its contributions.
    fn figures(&self) -> ResultFigures {
        let year = self.place / MONTHS_IN_A_YEAR;
        let in_the_year = self.place % MONTHS_IN_A_YEAR;
        let mut figures = ResultFigures::nothing();
        let mut helpers = Amount::zero();
        for sale in &self.sales.sales {
            let Some((_, of_the_month)) = sale.months.get(in_the_year) else {
                continue;
            };
            let turnover = of_the_month.turnover.times(self.factor);
            figures.turnover = figures.turnover.plus(&turnover);
            figures.sales.push((sale.sale, turnover));
            figures.vat_collected =
                (figures.vat_collected).plus(&of_the_month.vat.times(self.factor));
            figures.material = (figures.material).plus(&of_the_month.cost.times(self.factor));
            figures.flat_amounts =
                (figures.flat_amounts).plus(&of_the_month.flat_amounts.times(self.factor));
            figures.placement =
                (figures.placement).plus(&of_the_month.placement.times(self.factor));
            helpers = helpers.plus(&of_the_month.helper);
        }
        for (charge, of_the_years) in self.charges.iter().zip(&self.of_the_years.charges) {
            match (&of_the_years.figures, charge.kind()) {
                (ChargeFigures::EachMonth(_), _) => {
                    let amount = of_the_years.in_the_month(self.month);
                    figures.charges = figures
                        .charges
                        .plus(&amount.cloned().unwrap_or_else(Amount::zero));
                }
                (ChargeFigures::EachYear { years, .. }, kind) => {
                    let spread = years.get(year).map_or_else(Amount::zero, a_twelfth);
                    figures.charges = figures.charges.plus(&spread);
                    if let ChargeKind::EachYear { is_a_tax: true, .. } = kind {
                        figures.taxes = figures.taxes.plus(&spread);
                    }
                }
                (ChargeFigures::ShareOfSales(_), _) => {
                    let share = charge.share_of(&figures.sales).unwrap_or_else(Amount::zero);
                    figures.shares_of_sales.push((charge.id(), share));
                }
                (
                    ChargeFigures::Start {
                        amount,
                        is_a_charge,
                        ..
                    },
                    _,
                ) => {
                    if *is_a_charge && self.place == 0 {
                        figures.start = figures.start.plus(amount);
                    }
                }
            }
        }
        let staff = (self.of_the_years.staff.iter())
            .filter_map(|member| member.months.get(self.place))
            .map(|month| &month.cost);
        figures.staff = added(staff).plus(&helpers);
        figures.depreciation = added(
            (self.depreciation.iter())
                .filter_map(|investment| investment.months.get(self.place))
                .map(|(_, amount)| amount),
        );
        figures.interest = added(
            (self.schedules.iter())
                .filter_map(|schedule| schedule.in_the_month(self.month))
                .map(|month| &month.interest),
        );
        figures
    }
}
