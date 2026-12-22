use comptoir_kernel::{Amount, Ratio};

use super::sale::{Product, RecipeId};

/// A whole, in percent.
const WHOLE_PERCENT: i64 = 100;

/// What a piece of a product costs in the forecast (decisions.md, "The choices of the tickets of
/// M4", 2): its material, its energy and the costs of its channel, the packaging it takes and the
/// flat amount of the channel; its working time counts in hours, never in its cost, the workshop
/// and the labour staying with the forecast's own charges. What lacks a price is named, its part
/// left out of what is known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PieceCost {
    pub material: Amount,
    pub energy: Amount,
    pub packaging: Amount,
    pub flat_amount: Amount,
    /// In minutes a piece.
    pub working_time: Ratio,
    /// The names of what lacks a price, none when the cost is complete.
    pub missing: Vec<String>,
}

impl PieceCost {
    /// The material, the packaging and the energy of a piece: its cost before the fees of its
    /// channel.
    pub fn before_the_fees(&self) -> Amount {
        self.material.plus(&self.energy).plus(&self.packaging)
    }

    /// The whole cost of a piece in the forecast, the flat amount of its channel included.
    pub fn whole(&self) -> Amount {
        self.before_the_fees().plus(&self.flat_amount)
    }
}

/// A product of a channel as the forecast reads it from Profitability: its name, its price as
/// typed, its VAT rate there in percent, and what a piece costs in the forecast.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductForTheForecast {
    pub product: Product,
    pub name: String,
    pub price: Amount,
    /// In percent: 10 for 10 %.
    pub vat_rate: Ratio,
    pub cost: PieceCost,
}

impl ProductForTheForecast {
    /// The cost of a piece over its price, in percent; none for a product at no price.
    pub fn cost_rate(&self) -> Option<Ratio> {
        self.cost_rate_over(&self.price)
    }

    /// The price of a piece without its VAT, at its rate: 6,90 € at 10 % is 69/11 €.
    pub fn price_excluding_vat(&self) -> Amount {
        let factor = Ratio::one().plus(&self.vat_rate.times(&Ratio::of(1, WHOLE_PERCENT)));
        (self.price.divided_by(&factor)).unwrap_or_else(|_| self.price.clone())
    }

    /// The cost of a piece over its price without its VAT, in percent, at a venue subject to VAT,
    /// where the costs are without it; none for a product at no price.
    pub fn cost_rate_excluding_vat(&self) -> Option<Ratio> {
        self.cost_rate_over(&self.price_excluding_vat())
    }

    fn cost_rate_over(&self, price: &Amount) -> Option<Ratio> {
        let rate = self.cost.whole().euros().divided_by(price.euros()).ok()?;
        Some(rate.times(&Ratio::from(WHOLE_PERCENT)))
    }
}

/// What one piece of a recipe of the station costs, its material and its energy, as the formula of
/// a gathering: no channel, so no channel cost. What lacks a price is named.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeCost {
    pub recipe: RecipeId,
    pub name: String,
    pub material: Amount,
    pub energy: Amount,
    pub missing: Vec<String>,
}

impl RecipeCost {
    /// The cost of a piece: its material and its energy.
    pub fn of_a_piece(&self) -> Amount {
        self.material.plus(&self.energy)
    }
}
