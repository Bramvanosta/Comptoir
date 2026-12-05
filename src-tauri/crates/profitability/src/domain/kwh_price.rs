use comptoir_kernel::{Amount, Refusal, Sign};

use super::work_settings::{WorkSetting, WorkSettingField, WorkSettingOutcome, WorkSettingValue};

identifier!(
    /// The identifier of a dated price of the kWh, made by the core (UUID v7).
    KwhPriceId
);

/// The message of a price of the kWh of zero or below.
pub const KWH_PRICE_NOT_ABOVE_ZERO_MESSAGE: &str =
    "the price of the kWh is above zero, excluding tax, such as 0,25 €";

/// The price of a kWh of electricity excluding tax, an amount above zero, exact: it is typed with
/// as many decimals as the bill gives it. Dated with its history (`History<KwhPrice>`), as the
/// target hourly rate is, the energy of a day costed at the price of that day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KwhPrice {
    amount: Amount,
}

impl KwhPrice {
    /// The price of an amount per kWh, or the refusal of an amount of zero or below.
    pub fn of(amount: Amount) -> Result<Self, Refusal<WorkSettingOutcome>> {
        if amount.sign() != Sign::Positive {
            return Err(Refusal {
                outcome: WorkSettingOutcome::InvalidAmount,
                message: KWH_PRICE_NOT_ABOVE_ZERO_MESSAGE.to_string(),
            });
        }
        Ok(Self { amount })
    }

    /// The amount of a kWh excluding tax, as it was typed.
    pub fn amount(&self) -> &Amount {
        &self.amount
    }
}

impl WorkSettingValue for KwhPrice {
    type Id = KwhPriceId;
    const SETTING: WorkSetting = WorkSetting::KwhPrice;

    fn fields_differing_from(&self, other: &Self) -> Vec<WorkSettingField> {
        if self.amount == other.amount {
            Vec::new()
        } else {
            vec![WorkSettingField::Amount]
        }
    }
}
