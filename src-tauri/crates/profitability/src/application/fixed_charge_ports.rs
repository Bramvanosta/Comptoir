use std::future::Future;

use crate::domain::fixed_charge::{
    FixedCharge, FixedChargeAmount, FixedChargeAmountId, FixedChargeId,
};

/// What adding a fixed charge gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FixedChargeAddition {
    Added,
    /// `name_already_used`: a charge has its name already, whatever its accents and the case of
    /// its letters.
    NameAlreadyUsed,
}

/// What renaming a fixed charge gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FixedChargeRenaming {
    Renamed,
    /// `name_already_used`: another charge has the name already, whatever its accents and the case
    /// of its letters.
    NameAlreadyUsed,
    /// No charge has the identifier.
    UnknownFixedCharge,
}

/// What adding an amount to a fixed charge gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FixedChargeAmountAddition {
    Added,
    /// `date_already_has_an_amount`: the charge has an amount for that date already.
    DateAlreadyHasAnAmount,
}

/// The fixed charges as a use case reads them outside any write unit. It offers no write, so that
/// a write made without its entry in the change journal does not compile:
///
/// ```compile_fail
/// # use comptoir_profitability::{FixedCharge, FixedChargeReading};
/// async fn adds(charges: &impl FixedChargeReading, charge: &FixedCharge) {
///     let _ = charges.add_fixed_charge(charge).await;
/// }
/// ```
///
/// ```compile_fail
/// # use comptoir_profitability::{FixedChargeAmount, FixedChargeReading};
/// async fn replaces(charges: &impl FixedChargeReading, amount: &FixedChargeAmount) {
///     let _ = charges.replace_fixed_charge_amount(amount).await;
/// }
/// ```
///
/// ```compile_fail
/// # use comptoir_profitability::{FixedChargeId, FixedChargeReading};
/// async fn removes(charges: &impl FixedChargeReading, id: FixedChargeId) {
///     let _ = charges.remove_fixed_charge(id).await;
/// }
/// ```
pub trait FixedChargeReading {
    type Error;

    /// Every fixed charge with its amounts, in no order that is promised.
    fn list_fixed_charges(&self) -> impl Future<Output = Result<Vec<FixedCharge>, Self::Error>>;
}

/// The fixed charges as a use case writes them, a port of the stores of a write unit, where a
/// write is kept with its entry in the change journal. Its methods name the charge, so that one
/// type of stores implements the ports of every object.
pub trait FixedChargeRepository {
    type Error;

    /// The charge with its amounts as it is now, kept from any other change until the unit ends.
    /// Every write of a charge or of its amounts reads the value before through it, so that it
    /// journals the true value before.
    fn find_fixed_charge_for_change(
        &mut self,
        id: FixedChargeId,
    ) -> impl Future<Output = Result<Option<FixedCharge>, Self::Error>>;

    /// The charge that has the amount, kept from any other change until the unit ends; none when
    /// no amount has the identifier.
    fn charge_of_amount_for_change(
        &mut self,
        id: FixedChargeAmountId,
    ) -> impl Future<Output = Result<Option<FixedChargeId>, Self::Error>>;

    /// Keeps the charge with its amounts, unless a charge has its name already, whatever its
    /// accents and the case of its letters (`FixedCharge::folded_name`): the stores hold that a
    /// name belongs to one charge, and answer it as a value. An identifier another charge or amount
    /// has already is a fault, an error of the stores.
    fn add_fixed_charge(
        &mut self,
        charge: &FixedCharge,
    ) -> impl Future<Output = Result<FixedChargeAddition, Self::Error>>;

    /// Keeps the name of the charge in the place of that of the one that has its identifier,
    /// unless another has it already, and says so when none has the identifier, so that nothing
    /// is journaled for a change that did not happen. Its amounts are not written.
    fn rename_fixed_charge(
        &mut self,
        charge: &FixedCharge,
    ) -> impl Future<Output = Result<FixedChargeRenaming, Self::Error>>;

    /// Removes the charge with every amount it has, and says whether it did: `false` when none has
    /// the identifier.
    fn remove_fixed_charge(
        &mut self,
        id: FixedChargeId,
    ) -> impl Future<Output = Result<bool, Self::Error>>;

    /// Keeps the amount with its charge, read by the unit before, unless the charge has one for
    /// its date already: the stores hold that a charge has one amount per day, and answer it as a
    /// value.
    fn add_fixed_charge_amount(
        &mut self,
        amount: &FixedChargeAmount,
    ) -> impl Future<Output = Result<FixedChargeAmountAddition, Self::Error>>;

    /// Keeps the amount in the place of the one that has its identifier, and says whether it did:
    /// `false` when none has it.
    fn replace_fixed_charge_amount(
        &mut self,
        amount: &FixedChargeAmount,
    ) -> impl Future<Output = Result<bool, Self::Error>>;

    /// Removes the amount, and says whether it did: `false` when none has the identifier.
    fn remove_fixed_charge_amount(
        &mut self,
        id: FixedChargeAmountId,
    ) -> impl Future<Output = Result<bool, Self::Error>>;
}
