use comptoir_kernel::{Quantity, Ratio, Refusal, Sign};

/// Why a loss is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LossOutcome {
    /// `invalid_loss`: the percentage is below 0, or 100 or more.
    InvalidLoss,
}

/// The rule of a loss, as a refusal says it.
pub const RULE_OF_A_LOSS: &str =
    "the loss of an ingredient is a percentage of at least 0 and below 100, such as 20 for 20 %";

const HUNDRED: i32 = 100;

/// What is lost of an ingredient in its preparation, as a percentage of what is bought: at least 0
/// and below 100, exact, never rounded. The quantity a recipe holds is what goes into it; the loss
/// is added on top to find what is bought. Two losses of the same percentage are equal, however it
/// was written. Never changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loss {
    percentage: Ratio,
}

impl Loss {
    /// The loss of a percentage, such as 20 for 20 %, or the refusal of one below 0, or of 100 or
    /// more.
    pub fn of(percentage: Ratio) -> Result<Self, Refusal<LossOutcome>> {
        if percentage.sign() == Sign::Negative
            || percentage.compare(&Ratio::from(HUNDRED)) != Sign::Negative
        {
            return Err(Refusal {
                outcome: LossOutcome::InvalidLoss,
                message: RULE_OF_A_LOSS.to_string(),
            });
        }
        Ok(Self { percentage })
    }

    /// The percentage, such as 20 for 20 %.
    pub fn percentage(&self) -> &Ratio {
        &self.percentage
    }

    /// Whether nothing is lost: a loss of 0 %.
    pub fn is_zero(&self) -> bool {
        self.percentage.is_zero()
    }

    /// What is bought for a quantity to go into a recipe: the quantity divided by one minus the
    /// loss, in the unit of the quantity, exact. 80 g with a loss of 20 % is 100 g.
    pub fn quantity_bought_for(&self, quantity: &Quantity) -> Quantity {
        let kept = Ratio::from(HUNDRED).minus(&self.percentage);
        // Above zero, since a loss is below 100: the inverse of what is kept is a ratio.
        let hundred_over_kept = Ratio::of(kept.denominator() * HUNDRED, kept.numerator().clone());
        quantity.times(&hundred_over_kept)
    }
}
