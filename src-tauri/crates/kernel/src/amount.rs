use num_bigint::{BigInt, Sign as BigIntSign};

use crate::ratio::{DivisionOutcome, ParsingOutcome, Ratio, Refusal, Sign, quoted};

const CENTS_IN_A_EURO: i32 = 100;
const HALVES_IN_A_UNIT: i32 = 2;

/// An amount of money in euros, the one currency there is, kept as an exact fraction through every
/// operation: a cost does not drift by rounding. It is rounded only when it is shown, by
/// `rounded_to_cents`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Amount {
    euros: Ratio,
}

impl Amount {
    /// No money.
    pub fn zero() -> Self {
        Self::of_euros(Ratio::zero())
    }

    pub fn of_euros(euros: Ratio) -> Self {
        Self { euros }
    }

    pub fn of_cents(cents: impl Into<BigInt>) -> Self {
        Self::of_euros(Ratio::of(cents, CENTS_IN_A_EURO))
    }

    /// The amount of euros a decimal text holds, as `Ratio::parse` reads it.
    pub fn parse(text: &str) -> Result<Self, Refusal<ParsingOutcome>> {
        match Ratio::parse(text) {
            Ok(euros) => Ok(Self::of_euros(euros)),
            Err(refusal) if refusal.outcome == ParsingOutcome::AmbiguousPoint => Err(refusal),
            Err(_) => Err(Refusal::new(
                ParsingOutcome::NotADecimal,
                format!(
                    "{} is not an amount: expected one such as 9,40 or 1 250,5",
                    quoted(text)
                ),
            )),
        }
    }

    /// The exact number of euros.
    pub fn euros(&self) -> &Ratio {
        &self.euros
    }

    #[must_use]
    pub fn plus(&self, other: &Self) -> Self {
        Self::of_euros(self.euros.plus(&other.euros))
    }

    #[must_use]
    pub fn minus(&self, other: &Self) -> Self {
        Self::of_euros(self.euros.minus(&other.euros))
    }

    #[must_use]
    pub fn times(&self, factor: &Ratio) -> Self {
        Self::of_euros(self.euros.times(factor))
    }

    /// The quotient, or the refusal of a division by zero.
    pub fn divided_by(&self, divisor: &Ratio) -> Result<Self, Refusal<DivisionOutcome>> {
        match self.euros.divided_by(divisor) {
            Ok(euros) => Ok(Self::of_euros(euros)),
            Err(_) => Err(Refusal::new(
                DivisionOutcome::DivisionByZero,
                format!("an amount of {} € cannot be divided by zero", self.euros),
            )),
        }
    }

    pub fn sign(&self) -> Sign {
        self.euros.sign()
    }

    pub fn is_zero(&self) -> bool {
        self.euros.is_zero()
    }

    /// The sign of this amount minus the other: negative when this one is the smaller.
    pub fn compare(&self, other: &Self) -> Sign {
        self.euros.compare(&other.euros)
    }

    /// The amount as it is shown: a whole number of cents, half a cent going away from zero
    /// (0,005 € is 1 cent, -0,005 € is -1 cent). A `BigInt`, since an exact amount has no bound.
    pub fn rounded_to_cents(&self) -> BigInt {
        let cents = self.euros.times(&Ratio::from(CENTS_IN_A_EURO));
        let (numerator, denominator) = (cents.numerator(), cents.denominator());
        let negative = numerator.sign() == BigIntSign::Minus;
        let magnitude = if negative {
            -numerator
        } else {
            numerator.clone()
        };
        // Half up on the magnitude: floor((2n + d) / 2d) is floor(n / d + 1/2).
        let halves = BigInt::from(HALVES_IN_A_UNIT);
        let rounded = (&halves * magnitude + denominator) / (&halves * denominator);
        if negative { -rounded } else { rounded }
    }

    /// The fewest whole cents that are this amount or more: 6,861 € is 687 cents, -0,019 € is -1
    /// cent. A price that must reach a figure, such as a minimum price, is rounded so, never below
    /// it. A `BigInt`, as `rounded_to_cents` gives.
    pub fn rounded_up_to_cents(&self) -> BigInt {
        let cents = self.euros.times(&Ratio::from(CENTS_IN_A_EURO));
        let (numerator, denominator) = (cents.numerator(), cents.denominator());
        // The division of a `BigInt` goes toward zero, which is up below zero; above it, a
        // remainder takes one cent more. The denominator is above zero.
        let truncated = numerator / denominator;
        let remainder = numerator % denominator;
        if remainder.sign() == BigIntSign::Plus {
            truncated + 1
        } else {
            truncated
        }
    }
}
