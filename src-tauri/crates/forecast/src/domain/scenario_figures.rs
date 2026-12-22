use comptoir_kernel::{Amount, Ratio};

use super::cash_plan::CashPlan;
use super::incomplete_cost::Bounds;
use super::month::Month;
use super::result::ResultOfTheYears;

/// The percentages of every sale the sensitivity gives beside the base scenario: 20 and 10 %
/// under, 10 and 20 % over (decisions.md, "The choices of the tickets of M4", 16).
pub const SENSITIVITY_PERCENTAGES: [i64; 4] = [80, 90, 110, 120];

/// The lowest point of the cash of a year: the month whose end is the lowest, the first of them on
/// equal figures, and the account then.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LowestCash {
    pub month: Month,
    pub amount: Amount,
}

/// What a scenario and the sensitivity tell of the first year: its turnover, its variable costs,
/// its contributions, what it leaves a month and its lowest cash, each with its bound when a cost of
/// the sales leaves something out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FiguresOfTheFirstYear {
    pub turnover: Amount,
    pub variable_costs: Amount,
    pub contributions: Amount,
    pub left_a_month: Amount,
    pub lowest_cash: LowestCash,
    /// The variable costs at least, the contributions on the result, what is left and the cash at
    /// most, when a cost leaves something out.
    pub bounds: Bounds,
}

impl FiguresOfTheFirstYear {
    /// The figures of the first year of a result and its cash plan; none without a first year.
    pub fn of(result: &ResultOfTheYears, cash_plan: &CashPlan) -> Option<Self> {
        let first = result.year(0)?;
        let lowest = cash_plan.lowest(0)?;
        Some(Self {
            turnover: first.turnover.clone(),
            variable_costs: first.variable_costs(),
            contributions: first.contributions.clone(),
            left_a_month: result.left_a_month(0)?,
            lowest_cash: LowestCash {
                month: lowest.month,
                amount: lowest.end.clone(),
            },
            bounds: result.bounds,
        })
    }
}

/// A figure of the base scenario beside that of a scenario.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Compared<T> {
    pub base: T,
    pub scenario: T,
}

impl Compared<Amount> {
    /// The scenario's less the base's: below zero when the scenario's is less.
    pub fn difference(&self) -> Amount {
        self.scenario.minus(&self.base)
    }
}

impl Compared<LowestCash> {
    /// The scenario's account at its lowest less the base's, whatever their months.
    pub fn difference(&self) -> Amount {
        self.scenario.amount.minus(&self.base.amount)
    }
}

/// A scenario compared with the base scenario on the first year (glossary, "Comparison with the
/// base"): each line's base, scenario and difference. Each figure of the base and of the scenario
/// keeps its bound; their difference is exact only when both are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScenarioComparison {
    pub turnover: Compared<Amount>,
    pub variable_costs: Compared<Amount>,
    pub contributions: Compared<Amount>,
    pub left_a_month: Compared<Amount>,
    pub lowest_cash: Compared<LowestCash>,
    pub bounds: Compared<Bounds>,
}

impl ScenarioComparison {
    /// The figures of the base scenario beside those of a scenario, line by line.
    pub fn of(base: FiguresOfTheFirstYear, scenario: FiguresOfTheFirstYear) -> Self {
        Self {
            turnover: Compared {
                base: base.turnover,
                scenario: scenario.turnover,
            },
            variable_costs: Compared {
                base: base.variable_costs,
                scenario: scenario.variable_costs,
            },
            contributions: Compared {
                base: base.contributions,
                scenario: scenario.contributions,
            },
            left_a_month: Compared {
                base: base.left_a_month,
                scenario: scenario.left_a_month,
            },
            lowest_cash: Compared {
                base: base.lowest_cash,
                scenario: scenario.lowest_cash,
            },
            bounds: Compared {
                base: base.bounds,
                scenario: scenario.bounds,
            },
        }
    }
}

/// The first year with every sale at a percentage of the base scenario's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SalesAt {
    /// In percent, 80 for 80 %.
    pub percentage: Ratio,
    pub figures: FiguresOfTheFirstYear,
}

/// What the pay and the cash become when the sales vary (glossary, "Sensitivity"): the first year
/// of the base scenario, then with every sale at each percentage of `SENSITIVITY_PERCENTAGES`, in
/// their order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sensitivity {
    pub base: FiguresOfTheFirstYear,
    pub sales_at: Vec<SalesAt>,
}
