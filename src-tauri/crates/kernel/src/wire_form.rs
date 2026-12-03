use num_bigint::BigInt;

use crate::quantity::{Quantity, Unit};
use crate::ratio::{Ratio, Refusal};

/// The most digits of a whole number that is read, its sign apart: what a table keeps, far more
/// than a quantity or an amount of the product needs, and little enough that reading one costs
/// nothing. The bound is on what is read from outside and stored. Writing has none: a ratio the
/// product computed (a cost) may be longer than what a table keeps, and the first ticket that
/// stores a computed ratio decides what it rounds.
pub const MOST_DIGITS_OF_A_WIRE_FORM: usize = 40;

/// Why a wire form is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WireFormOutcome {
    /// What was given is not the wire form of a ratio.
    NotARatio,
    /// What was given is not the wire form of a quantity: its unit is none.
    NotAQuantity,
}

/// A ratio as it travels, in a request, an answer or an entry of the change journal: two whole
/// numbers in base ten written as texts, since a number would round.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RatioWireForm {
    pub numerator: String,
    pub denominator: String,
}

/// Whether a text is a whole number of forty digits at most, after an optional minus when
/// `signed`. Its length is looked at first: a long text costs nothing.
fn is_whole_number(text: &str, signed: bool) -> bool {
    let digits = if signed {
        text.strip_prefix('-').unwrap_or(text)
    } else {
        text
    };
    (1..=MOST_DIGITS_OF_A_WIRE_FORM).contains(&digits.len())
        && digits.bytes().all(|byte| byte.is_ascii_digit())
}

impl RatioWireForm {
    /// A ratio as it travels: `47/5` is `{ numerator: "47", denominator: "5" }`.
    pub fn of(ratio: &Ratio) -> Self {
        Self {
            numerator: ratio.numerator().to_string(),
            denominator: ratio.denominator().to_string(),
        }
    }

    /// The ratio this wire form holds, in lowest terms: `2/4` reads as `1/2`. What is not the wire
    /// form of a ratio (a text that is not a whole number of forty digits at most, a denominator
    /// that is not above zero) is refused with a message that repeats nothing of it.
    pub fn read(&self) -> Result<Ratio, Refusal<WireFormOutcome>> {
        let numerator = is_whole_number(&self.numerator, true)
            .then(|| self.numerator.parse::<BigInt>().ok())
            .flatten();
        let denominator = is_whole_number(&self.denominator, false)
            .then(|| self.denominator.parse::<BigInt>().ok())
            .flatten()
            .filter(|denominator| denominator.sign() != num_bigint::Sign::NoSign);
        match (numerator, denominator) {
            (Some(numerator), Some(denominator)) => Ok(Ratio::of(numerator, denominator)),
            _ => Err(Refusal::new(
                WireFormOutcome::NotARatio,
                format!(
                    "a ratio travels as {{ numerator, denominator }}, two whole numbers in base ten written as texts of at most {MOST_DIGITS_OF_A_WIRE_FORM} digits, the denominator above zero, such as {{ \"numerator\": \"47\", \"denominator\": \"5\" }}"
                ),
            )),
        }
    }
}

/// A quantity as it travels: its value as a ratio travels, and the name of its unit.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct QuantityWireForm {
    pub value: RatioWireForm,
    pub unit: String,
}

impl QuantityWireForm {
    /// A quantity as it travels: a third of a litre is `{ value: { "1", "3" }, unit: "litre" }`.
    pub fn of(quantity: &Quantity) -> Self {
        Self {
            value: RatioWireForm::of(quantity.value()),
            unit: quantity.unit().name().to_string(),
        }
    }

    /// The quantity this wire form holds, in the unit it was written in. A unit that is none is
    /// refused, then a value that is not the wire form of a ratio as a ratio is refused, each with
    /// a message that repeats nothing of it.
    pub fn read(&self) -> Result<Quantity, Refusal<WireFormOutcome>> {
        let Some(unit) = Unit::ALL
            .into_iter()
            .find(|known| known.name() == self.unit)
        else {
            let units: Vec<&str> = Unit::ALL.into_iter().map(Unit::name).collect();
            return Err(Refusal::new(
                WireFormOutcome::NotAQuantity,
                format!(
                    "a quantity travels as {{ value, unit }}, a ratio and one of {}, such as {{ \"value\": {{ \"numerator\": \"60\", \"denominator\": \"1\" }}, \"unit\": \"gram\" }}",
                    units.join(", ")
                ),
            ));
        };
        Ok(Quantity::of(self.value.read()?, unit))
    }
}
