use comptoir_kernel::{Amount, Ratio};

use super::charge::{Charge, ChargeId, ChargeKind};
use super::forecast::Forecast;
use super::month::{MONTHS_IN_A_YEAR, Month};
use super::sale::SaleId;
use super::sales_of_the_year::SalesOfTheYear;
use super::staff::{StaffMember, StaffMemberId};

/// The years of the forecast: the first month by month, the next two by a change on the year
/// before (decisions.md, "The forecast, redrawn from a spreadsheet", choice 7).
pub const YEARS: usize = 3;

/// The months of the three years.
pub const MONTHS_IN_THE_YEARS: usize = YEARS * MONTHS_IN_A_YEAR;

/// What a charge counts over the three years, by its kind. Where a charge of each year is spread
/// or paid is the result's and the cash plan's (CPT-27.6, CPT-27.7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChargeFigures {
    /// Each month of the three years, its amount kept or that of its latest dated change from that
    /// month or before.
    EachMonth(Vec<(Month, Amount)>),
    /// Each of the three years, the amount kept, paid in its month of the year, 1 for January.
    EachYear { month: u32, years: [Amount; YEARS] },
    /// Each month of the first year, its rate of the turnover of the month of the sales it is
    /// taken on; years 2 and 3 take it of theirs (`Charge::share_of`).
    ShareOfSales(Vec<(Month, Amount)>),
    /// In the first month: a charge of the first year, or in cash only.
    Start {
        month: Month,
        amount: Amount,
        is_a_charge: bool,
    },
}

/// A charge of the forecast over the three years.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChargeOfTheYears {
    pub charge: ChargeId,
    pub figures: ChargeFigures,
}

impl ChargeOfTheYears {
    /// What the charge counts in a month, for a charge of each month or a share of sales; none for
    /// a month outside its months and for the other kinds.
    pub fn in_the_month(&self, month: Month) -> Option<&Amount> {
        let months = match &self.figures {
            ChargeFigures::EachMonth(months) | ChargeFigures::ShareOfSales(months) => months,
            ChargeFigures::EachYear { .. } | ChargeFigures::Start { .. } => return None,
        };
        let found = months.iter().find(|(of, _)| *of == month);
        found.map(|(_, amount)| amount)
    }

    /// What the charge counts over a year, from 0 for the first: its months added, a charge of
    /// each year's amount, the start in the first year; a share of sales is computed over the
    /// first year alone, none for the next two.
    pub fn year(&self, year: usize) -> Option<Amount> {
        let added = |months: &[(Month, Amount)]| {
            let of_the_year = months.iter().skip(year * MONTHS_IN_A_YEAR);
            (of_the_year.take(MONTHS_IN_A_YEAR)).fold(Amount::zero(), |sum, (_, a)| sum.plus(a))
        };
        match &self.figures {
            ChargeFigures::EachMonth(months) => (year < YEARS).then(|| added(months)),
            ChargeFigures::EachYear { years, .. } => years.get(year).cloned(),
            ChargeFigures::ShareOfSales(months) => (year == 0).then(|| added(months)),
            ChargeFigures::Start { amount, .. } => match year {
                0 => Some(amount.clone()),
                _ if year < YEARS => Some(Amount::zero()),
                _ => None,
            },
        }
    }
}

/// A month of a person of the staff: their hours and what they cost.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaffMonth {
    pub month: Month,
    pub hours: Ratio,
    pub cost: Amount,
}

/// A person of the staff over the three years, month by month, years 2 and 3 keeping the hours
/// of the first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaffOfTheYears {
    pub member: StaffMemberId,
    pub months: Vec<StaffMonth>,
}

impl StaffOfTheYears {
    /// The hours and the cost of a year, from 0 for the first.
    pub fn year(&self, year: usize) -> (Ratio, Amount) {
        let of_the_year = self.months.iter().skip(year * MONTHS_IN_A_YEAR);
        (of_the_year.take(MONTHS_IN_A_YEAR))
            .fold((Ratio::zero(), Amount::zero()), |(hours, cost), month| {
                (hours.plus(&month.hours), cost.plus(&month.cost))
            })
    }
}

/// The charges and the staff of the forecast over its three years, every figure exact, never
/// rounded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChargesOfTheYears {
    /// The thirty-six months from the first month.
    pub months: Vec<Month>,
    /// In the order the charges were given.
    pub charges: Vec<ChargeOfTheYears>,
    /// In the order the staff was given.
    pub staff: Vec<StaffOfTheYears>,
}

impl ChargesOfTheYears {
    /// Each charge and each person of the staff over the three years from the first month of the
    /// forecast: a charge of each month as dated, a change counting from its month; a charge of
    /// each year its amount kept each year; a share of sales from the turnover of the sales of
    /// each month of the first year; the start in the first month; and the staff at their hours of
    /// the same month of the first year.
    pub fn of(
        forecast: &Forecast,
        charges: &[Charge],
        staff: &[StaffMember],
        sales: &SalesOfTheYear,
    ) -> Self {
        let first_month = forecast.first_month();
        let months: Vec<Month> = (0..MONTHS_IN_THE_YEARS)
            .filter_map(|months| first_month.after(months))
            .collect();
        let charges = charges
            .iter()
            .map(|charge| ChargeOfTheYears {
                charge: charge.id(),
                figures: figures_of(charge, first_month, &months, sales),
            })
            .collect();
        let staff = staff
            .iter()
            .map(|member| StaffOfTheYears {
                member: member.id(),
                months: (months.iter().enumerate())
                    .map(|(place, &month)| StaffMonth {
                        month,
                        hours: member.hours_at(place).clone(),
                        cost: member.cost_at(place),
                    })
                    .collect(),
            })
            .collect();
        Self {
            months,
            charges,
            staff,
        }
    }

    /// The charge of this identifier over the three years, none for a charge not given.
    pub fn charge(&self, id: ChargeId) -> Option<&ChargeOfTheYears> {
        self.charges.iter().find(|charge| charge.charge == id)
    }

    /// The person of the staff of this identifier over the three years, none for one not given.
    pub fn staff_member(&self, id: StaffMemberId) -> Option<&StaffOfTheYears> {
        self.staff.iter().find(|member| member.member == id)
    }
}

/// The sales of a month of the first year, each with its turnover.
fn sales_of_the_month(sales: &SalesOfTheYear, place: usize) -> Vec<(SaleId, Amount)> {
    (sales.sales.iter())
        .filter_map(|sale| {
            let (_, figures) = sale.months.get(place)?;
            Some((sale.sale, figures.turnover.clone()))
        })
        .collect()
}

fn figures_of(
    charge: &Charge,
    first_month: Month,
    months: &[Month],
    sales: &SalesOfTheYear,
) -> ChargeFigures {
    match charge.kind() {
        ChargeKind::EachMonth { .. } => ChargeFigures::EachMonth(
            (months.iter())
                .filter_map(|&month| Some((month, charge.amount_in(month)?)))
                .collect(),
        ),
        ChargeKind::EachYear {
            estimate, month, ..
        } => ChargeFigures::EachYear {
            month: *month,
            years: std::array::from_fn(|_| estimate.kept.clone()),
        },
        ChargeKind::ShareOfSales { .. } => ChargeFigures::ShareOfSales(
            (sales.months.iter().enumerate())
                .filter_map(|(place, of_the_sales)| {
                    let share = charge.share_of(&sales_of_the_month(sales, place))?;
                    Some((of_the_sales.month, share))
                })
                .collect(),
        ),
        ChargeKind::Start {
            amount,
            is_a_charge,
        } => ChargeFigures::Start {
            month: first_month,
            amount: amount.clone(),
            is_a_charge: *is_a_charge,
        },
    }
}
