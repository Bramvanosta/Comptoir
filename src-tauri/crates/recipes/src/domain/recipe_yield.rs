use comptoir_kernel::{Dimension, Quantity, Refusal, Sign, optional_line_of};

/// The most characters the noun of a piece has.
pub const MAXIMUM_YIELD_NOUN_LENGTH: usize = 40;

/// Why a yield is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum YieldOutcome {
    /// `invalid_yield`: the quantity is not above zero.
    InvalidYield,
    /// `invalid_yield_noun`: the noun of a piece is not one line of 1 to 40 characters, is missing
    /// for pieces or is given for a mass or a volume.
    InvalidYieldNoun,
}

const SAID_OF_THE_NOUN: &str = "the noun of a piece of a yield";

fn refused_noun(what: &str) -> Refusal<YieldOutcome> {
    Refusal {
        outcome: YieldOutcome::InvalidYieldNoun,
        message: format!("{SAID_OF_THE_NOUN} {what}"),
    }
}

/// What a recipe really produces: a quantity above zero, a mass, a volume or a number of pieces,
/// and, for pieces alone, the noun of a piece, such as "parts" or "entremets". Never changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Yield {
    quantity: Quantity,
    noun: Option<String>,
}

impl Yield {
    /// The yield of a quantity and of the noun of a piece, or the refusal of the quantity, then of
    /// the noun: required for pieces, refused otherwise, one line of 1 to 40 characters, and none
    /// when it is empty once trimmed.
    pub fn define(quantity: Quantity, noun: Option<&str>) -> Result<Self, Refusal<YieldOutcome>> {
        if quantity.value().sign() != Sign::Positive {
            return Err(Refusal {
                outcome: YieldOutcome::InvalidYield,
                message:
                    "the yield of a recipe is a quantity above zero, such as 8 pieces or 1,2 kg"
                        .to_string(),
            });
        }
        let noun = optional_line_of(noun, MAXIMUM_YIELD_NOUN_LENGTH)
            .map_err(|said| refused_noun(&said))?;
        let is_in_pieces = quantity.dimension() == Dimension::Piece;
        match (is_in_pieces, noun) {
            (true, None) => Err(refused_noun(&format!(
                "is required for a yield in pieces: expected 1 to {MAXIMUM_YIELD_NOUN_LENGTH} characters, such as \"parts\""
            ))),
            (false, Some(_)) => Err(refused_noun(&format!(
                "is given for a yield in pieces only: this yield is in {}",
                quantity.unit()
            ))),
            (_, noun) => Ok(Self { quantity, noun }),
        }
    }

    pub fn quantity(&self) -> &Quantity {
        &self.quantity
    }

    /// The noun of a piece, one line of 1 to 40 characters: a yield in pieces has one, no other.
    pub fn noun(&self) -> Option<&str> {
        self.noun.as_deref()
    }

    /// What the yield measures, as a refusal says it: "a mass", "a volume", "a number of pieces".
    pub fn said_dimension(&self) -> &'static str {
        match self.quantity.dimension() {
            Dimension::Mass => "a mass",
            Dimension::Volume => "a volume",
            Dimension::Piece => "a number of pieces",
        }
    }

    /// Whether the two yields measure the same thing: two masses, two volumes or two numbers of
    /// pieces, whatever their units.
    pub fn has_same_dimension_as(&self, other: &Self) -> bool {
        self.quantity.dimension() == other.quantity.dimension()
    }

    /// Whether the two yields are the same quantity, written in the same unit.
    pub fn has_same_quantity_as(&self, other: &Self) -> bool {
        self.quantity == other.quantity
    }
}
