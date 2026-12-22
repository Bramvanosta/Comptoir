use comptoir_kernel::{Amount, Ratio, Sign};

use super::month::Month;

/// A whole, in percent.
const WHOLE_PERCENT: i64 = 100;

/// The rate of VAT a charge and an investment carry until the person gives another: 20 %
/// (decisions.md, "The choices of the tickets of M4", 8).
const DEFAULT_RATE_PERCENT: i64 = 20;

/// The rate of VAT of the purchases of the recipes until the person gives another: 5,5 %.
const DEFAULT_PURCHASES_RATE: (i64, i64) = (11, 2);

/// The months of a quarter of the calendar.
const MONTHS_IN_A_QUARTER: u32 = 3;

/// The message of a rate of VAT below 0 %, or of 100 % or more.
pub const VAT_RATE_MESSAGE: &str = "a VAT rate is 0 % or more and below 100 %, such as 20 %";

/// The rate of VAT a charge and an investment carry until the person gives another, in percent.
pub fn default_vat_rate() -> Ratio {
    Ratio::from(DEFAULT_RATE_PERCENT)
}

/// The rate of VAT of the purchases of the recipes until the person gives another, in percent.
pub fn default_purchases_vat_rate() -> Ratio {
    Ratio::of(DEFAULT_PURCHASES_RATE.0, DEFAULT_PURCHASES_RATE.1)
}

/// Whether a rate of VAT in percent is one: 0 % or more and below 100 %, as the default rate of a
/// channel is.
pub fn is_a_vat_rate(rate: &Ratio) -> bool {
    rate.sign() != Sign::Negative && rate.compare(&Ratio::from(WHOLE_PERCENT)) == Sign::Negative
}

/// The VAT at a rate in percent on an amount excluding it.
pub fn vat_on(amount: &Amount, rate: &Ratio) -> Amount {
    amount.times(&rate.times(&Ratio::of(1, WHOLE_PERCENT)))
}

/// How often the venue pays the VAT due (glossary, "VAT period"): the month after each month, or
/// after each quarter of the calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VatPeriod {
    /// `month`: the VAT of each month paid the month after.
    Month,
    /// `quarter`: the VAT of each quarter of the calendar paid the month after it, in April, July,
    /// October and January.
    Quarter,
}

impl VatPeriod {
    /// The key of the period, as it travels and as the journal keeps it.
    pub fn key(self) -> &'static str {
        match self {
            Self::Month => "month",
            Self::Quarter => "quarter",
        }
    }

    /// The period of a key, none for a text that is not one.
    pub fn of_key(key: &str) -> Option<Self> {
        [Self::Month, Self::Quarter]
            .into_iter()
            .find(|period| period.key() == key)
    }

    /// Whether a month ends a period: every month, or March, June, September and December.
    pub fn ends_with(self, month: Month) -> bool {
        match self {
            Self::Month => true,
            Self::Quarter => month.month().is_multiple_of(MONTHS_IN_A_QUARTER),
        }
    }
}

/// The VAT of a month of the cash plan at a venue subject to it (glossary, "VAT due"), every
/// figure exact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VatOfTheMonth {
    /// The VAT the sales of the month collect.
    pub collected: Amount,
    /// The VAT the purchases, the charges and the investments paid in the month carry.
    pub deductible: Amount,
    /// The VAT due of the period before, paid in the month; nothing when it is a credit.
    pub paid: Amount,
    /// What the venue owes the State at the end of the month: the VAT collected less the VAT
    /// deductible not yet paid, below zero for a credit carried to the next payment.
    pub owed: Amount,
}

/// The VAT of each month from the VAT collected and deductible of each: the VAT due of a period,
/// what it collected less what it deducted and the credit carried from before, paid the month
/// after it ends when it is above nothing, a credit carried to the next payment otherwise
/// (decisions.md, "The choices of the tickets of M4", 8). The VAT due of the last period is paid
/// after the months given.
pub fn vat_of_the_months(
    months: &[(Month, Amount, Amount)],
    period: VatPeriod,
) -> Vec<VatOfTheMonth> {
    let mut owed = Amount::zero();
    let mut due = None;
    months
        .iter()
        .map(|(month, collected, deductible)| {
            let paid = due.take().unwrap_or_else(Amount::zero);
            owed = owed.minus(&paid).plus(collected).minus(deductible);
            if period.ends_with(*month) && owed.sign() == Sign::Positive {
                due = Some(owed.clone());
            }
            VatOfTheMonth {
                collected: collected.clone(),
                deductible: deductible.clone(),
                paid,
                owed: owed.clone(),
            }
        })
        .collect()
}
