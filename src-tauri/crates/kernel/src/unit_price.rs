use crate::amount::Amount;
use crate::quantity::{Conversion, Quantity, QuantityOutcome, Unit};
use crate::ratio::{Ratio, Refusal, Sign};

/// Why an amount for a quantity defines no unit price.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnitPriceDefinitionOutcome {
    /// The quantity is not above zero.
    NotPositive,
}

/// An amount for a quantity, such as 9,40 € per kg, kept as the exact amount of one of its unit:
/// 18,80 € for 2 kg is the same unit price.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitPrice {
    amount: Amount,
    unit: Unit,
}

impl UnitPrice {
    /// The unit price of an amount for a quantity, or the refusal of a quantity that is not above
    /// zero. The amount may be negative, as a credit note writes it.
    pub fn of(
        amount: &Amount,
        quantity: &Quantity,
    ) -> Result<Self, Refusal<UnitPriceDefinitionOutcome>> {
        let value = quantity.value();
        if value.sign() != Sign::Positive {
            return Err(Refusal::new(
                UnitPriceDefinitionOutcome::NotPositive,
                "a unit price is an amount for a quantity above zero, such as 9,40 € for 1 kg"
                    .to_string(),
            ));
        }
        // Never a division by zero: the quantity is above zero.
        let amount_of_one = amount.times(&Ratio::of(
            value.denominator().clone(),
            value.numerator().clone(),
        ));
        Ok(Self {
            amount: amount_of_one,
            unit: quantity.unit(),
        })
    }

    /// The exact amount of one of the unit.
    pub fn amount(&self) -> &Amount {
        &self.amount
    }

    pub fn unit(&self) -> Unit {
        self.unit
    }

    /// The exact amount of a quantity at this price, whatever unit it is written in. A quantity of
    /// another dimension needs the conversion that links the two.
    pub fn amount_for(
        &self,
        quantity: &Quantity,
        conversion: Option<&Conversion>,
    ) -> Result<Amount, Refusal<QuantityOutcome>> {
        let converted = quantity.in_unit(self.unit, conversion)?;
        Ok(self.amount.times(converted.value()))
    }
}
