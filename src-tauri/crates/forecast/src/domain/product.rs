use comptoir_kernel::{Amount, Ratio};

use super::sale::{ArticleId, Product, RecipeId};

/// A whole, in percent.
const WHOLE_PERCENT: i64 = 100;

/// Why a cost of the forecast leaves something out, as Profitability gives it (glossary, "Missing
/// item").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MissingReason {
    /// `no_offer` ("aucune offre"): the article has no offer, so no price.
    NoOffer,
    /// `no_price`: the preferred offer of the article has no current price.
    NoPrice,
    /// `does_not_convert`: the pack of the preferred offer, or a quantity of the article in a
    /// recipe, does not convert to the unit of its price.
    DoesNotConvert,
    /// `name_without_an_appliance` ("appareil inconnu, étape 3"): the step, numbered from 1, names
    /// an appliance the venue does not have, so its energy is left out.
    NameWithoutAnAppliance { step: u32 },
    /// `missing_setting`: a setting of the venue the cost needs, the price of the kWh, has no value
    /// on the day.
    MissingSetting,
}

impl MissingReason {
    /// The key of the reason, as it travels.
    pub fn key(self) -> &'static str {
        match self {
            Self::NoOffer => "no_offer",
            Self::NoPrice => "no_price",
            Self::DoesNotConvert => "does_not_convert",
            Self::NameWithoutAnAppliance { .. } => "name_without_an_appliance",
            Self::MissingSetting => "missing_setting",
        }
    }
}

/// A recipe as what is missing names it: its identifier and its name.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NamedRecipe {
    pub id: RecipeId,
    pub name: String,
}

/// One thing a cost of the forecast leaves out (glossary, "Missing item"), with its reason and the
/// recipe that holds it: the cost is then what the rest costs, at least.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MissingItem {
    /// What is missing by its name: an article, the name a step holds, or a setting of the venue.
    pub name: String,
    /// The article whose price is missing, so that it can be given one; none for a step or a
    /// setting.
    pub article: Option<ArticleId>,
    pub reason: MissingReason,
    /// The recipe whose line or step holds it, the product's own or one nested in it; none for an
    /// article resold as it is and for a setting.
    pub recipe: Option<NamedRecipe>,
}

/// What a piece of a product costs in the forecast (decisions.md, "The choices of the tickets of
/// M4", 2): its material, its energy and the costs of its channel, the packaging it takes and the
/// flat amount of the channel; its working time counts in hours, never in its cost, the workshop
/// and the labour staying with the forecast's own charges. What it leaves out is named, each with
/// its reason, its part left out of what is known: the cost is then what the piece costs at least.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PieceCost {
    pub material: Amount,
    pub energy: Amount,
    pub packaging: Amount,
    pub flat_amount: Amount,
    /// In minutes a piece.
    pub working_time: Ratio,
    /// What the cost leaves out, each once in the order Profitability gives them; none when it is
    /// complete.
    pub missing: Vec<MissingItem>,
}

impl PieceCost {
    /// Whether nothing is missing.
    pub fn is_complete(&self) -> bool {
        self.missing.is_empty()
    }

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
/// a gathering: no channel, so no channel cost. What it leaves out is named with its reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeCost {
    pub recipe: RecipeId,
    pub name: String,
    pub material: Amount,
    pub energy: Amount,
    /// What the cost leaves out; none when it is complete.
    pub missing: Vec<MissingItem>,
}

impl RecipeCost {
    /// Whether nothing is missing.
    pub fn is_complete(&self) -> bool {
        self.missing.is_empty()
    }

    /// The cost of a piece: its material and its energy.
    pub fn of_a_piece(&self) -> Amount {
        self.material.plus(&self.energy)
    }
}
