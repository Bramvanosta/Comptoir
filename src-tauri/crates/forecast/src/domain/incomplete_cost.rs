//! An incomplete cost in the forecast (decisions.md, "The forecast, redrawn from a spreadsheet",
//! "Le redessiner"): a sale whose cost leaves something out is computed with what the rest costs,
//! and every figure computed from it says its bound, the costs at least and what they are taken
//! from at most; the forecast gathers what is missing, each once with the sales it reaches.

use super::forecast::ContributionBase;
use super::sale::SaleId;
use super::sale_unit::MissingInAUnit;

/// Whether a figure is exact, or a bound of what it would be were nothing missing (glossary,
/// "Bound"): at least ("au moins"), or at most ("au plus").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Bound {
    Exact,
    AtLeast,
    AtMost,
}

impl Bound {
    /// The key of the bound, as it travels.
    pub fn key(self) -> &'static str {
        match self {
            Self::Exact => "exact",
            Self::AtLeast => "at_least",
            Self::AtMost => "at_most",
        }
    }
}

/// The bounds of the figures of the forecast, the base or a scenario, as the costs of its sales
/// make them: every figure exact while no cost leaves anything out; otherwise the costs are what
/// is known, at least, and what is taken from them at most. The turnover stays exact, as do the
/// charges, the staff, the depreciation, the interest and what the loans and the aids bring.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bounds {
    cost_is_complete: bool,
    contribution_base: ContributionBase,
}

impl Bounds {
    pub fn of(cost_is_complete: bool, contribution_base: ContributionBase) -> Self {
        Self {
            cost_is_complete,
            contribution_base,
        }
    }

    /// Whether the cost of every sale is complete, so every figure exact.
    pub fn cost_is_complete(self) -> bool {
        self.cost_is_complete
    }

    fn incomplete(self, bound: Bound) -> Bound {
        match self.cost_is_complete {
            true => Bound::Exact,
            false => bound,
        }
    }

    /// Of the costs: the material, the packaging and the energy, the variable costs, the purchases
    /// consumed, and what goes out of the account for them; at least.
    pub fn of_the_costs(self) -> Bound {
        self.incomplete(Bound::AtLeast)
    }

    /// Of what is left once the costs are taken: the margin on variable costs and its rate, the
    /// gross margin, the result before contributions, the surplus and the results of the income
    /// statement, what is left of a year, a month or an hour, and the self-financing capacity;
    /// at most.
    pub fn of_what_is_left(self) -> Bound {
        self.incomplete(Bound::AtMost)
    }

    /// Of the person's contributions: at most on the result, which is at most; exact on the
    /// turnover.
    pub fn of_the_contributions(self) -> Bound {
        match self.contribution_base {
            ContributionBase::Turnover => Bound::Exact,
            ContributionBase::Result => self.of_what_is_left(),
        }
    }

    /// Of the break-even, without pay or with it, what the turnover lacks to reach it and what a
    /// month leaves under the pay aimed for: they can only be higher, at least.
    pub fn of_the_break_even(self) -> Bound {
        self.incomplete(Bound::AtLeast)
    }

    /// Of the account, its beginning and its end each month, its lowest, its highest and each year
    /// end, of what a month adds to it, and of the resources and the change of the cash of the
    /// financing plan; at most. At a venue subject to VAT, the VAT due is at most too, the VAT
    /// deductible on the costs being at least.
    pub fn of_the_cash(self) -> Bound {
        self.incomplete(Bound::AtMost)
    }
}

/// One thing the costs of the sales of the forecast leave out, once, with the sales it reaches in
/// their order (glossary, "Missing in the forecast"): what the summary names with "Donner un
/// prix".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingInTheForecast {
    pub missing: MissingInAUnit,
    pub sales: Vec<SaleId>,
}

/// What the units of the sales leave out of their costs, each once in the order first met, with
/// the sales it reaches; a product no longer on the channel, which leaves no cost incomplete, is
/// left to its sale.
pub(crate) fn gathered<'a>(
    units: impl IntoIterator<Item = (SaleId, &'a [MissingInAUnit])>,
) -> Vec<MissingInTheForecast> {
    let mut gathered: Vec<MissingInTheForecast> = Vec::new();
    for (sale, missing) in units {
        for one in missing
            .iter()
            .filter(|one| one.leaves_the_cost_incomplete())
        {
            match gathered.iter_mut().find(|known| known.missing == *one) {
                Some(known) if known.sales.contains(&sale) => {}
                Some(known) => known.sales.push(sale),
                None => gathered.push(MissingInTheForecast {
                    missing: one.clone(),
                    sales: vec![sale],
                }),
            }
        }
    }
    gathered
}
