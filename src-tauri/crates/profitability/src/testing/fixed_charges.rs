//! The builder of a fixed charge and the store of the charges in memory, written through the
//! in-memory write unit of the journal.

use comptoir_journal::testing::{InMemoryFailure, InMemoryWriteUnit};
use comptoir_kernel::{Amount, CalendarDay};
use uuid::Uuid;

use crate::{
    ChargePeriod, FixedCharge, FixedChargeAddition, FixedChargeAmount, FixedChargeAmountAddition,
    FixedChargeAmountDescription, FixedChargeAmountId, FixedChargeDescription, FixedChargeId,
    FixedChargeReading, FixedChargeRenaming, FixedChargeRepository,
};

/// An example charge, valid as it is: `Loyer exemple`, 680,00 € per month from 1 September 2026.
/// `a_fixed_charge().named("Assurance exemple").with_amount(0xa2, "2026-09-01", 57600, ChargePeriod::Year).build()`
/// gives it its own amounts in the place of the example's.
pub fn a_fixed_charge() -> FixedChargeBuilder {
    FixedChargeBuilder {
        description: FixedChargeDescription {
            id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0c01).into(),
            name: "Loyer exemple".to_string(),
            amounts: Vec::new(),
        },
    }
}

pub struct FixedChargeBuilder {
    description: FixedChargeDescription,
}

impl FixedChargeBuilder {
    pub fn with_id(mut self, id: FixedChargeId) -> Self {
        self.description.id = id;
        self
    }

    pub fn named(mut self, name: &str) -> Self {
        self.description.name = name.to_string();
        self
    }

    /// One more amount, under the identifier `0x…0a00` plus `number`, of `cents` excluding tax, from
    /// a day written `2026-09-01`.
    pub fn with_amount(mut self, number: u16, day: &str, cents: i64, period: ChargePeriod) -> Self {
        self.description.amounts.push(FixedChargeAmountDescription {
            id: an_amount_id(number),
            date: CalendarDay::parse(day).unwrap_or_else(|refusal| panic!("{}", refusal.message)),
            amount: Amount::of_cents(cents),
            period,
        });
        self
    }

    /// The charge, or a panic: a builder builds no charge the domain refuses. Without an amount
    /// given, the example's: 680,00 € per month from 1 September 2026.
    pub fn build(self) -> FixedCharge {
        let mut description = self.description;
        if description.amounts.is_empty() {
            description.amounts.push(FixedChargeAmountDescription {
                id: an_amount_id(1),
                date: CalendarDay::parse("2026-09-01").expect("a calendar day"),
                amount: Amount::of_cents(68000),
                period: ChargePeriod::Month,
            });
        }
        FixedCharge::define(description).unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }
}

/// The identifier of an example amount: `0x…0a00` plus `number`.
pub fn an_amount_id(number: u16) -> FixedChargeAmountId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0a00 + u128::from(number)).into()
}

/// A fixed charge as the store keeps it: its identifier and its name, its amounts apart.
#[derive(Debug, Clone, PartialEq, Eq)]
struct KeptCharge {
    id: FixedChargeId,
    name: String,
    folded_name: String,
}

/// The fixed charges kept in memory, as the units committed them: the charges and their amounts
/// apart, as a database keeps them, a charge read with its amounts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InMemoryFixedCharges {
    charges: Vec<KeptCharge>,
    amounts: Vec<FixedChargeAmount>,
}

impl InMemoryFixedCharges {
    /// The store holding charges, as if units had added them.
    pub fn holding(charges: &[FixedCharge]) -> Self {
        let mut store = Self::default();
        for charge in charges {
            store.keep(charge);
        }
        store
    }

    fn keep(&mut self, charge: &FixedCharge) {
        self.charges.push(KeptCharge {
            id: charge.id(),
            name: charge.name().value().to_string(),
            folded_name: charge.folded_name(),
        });
        self.amounts.extend(charge.amounts().iter().cloned());
    }

    fn position_of(&self, id: FixedChargeId) -> Option<usize> {
        self.charges.iter().position(|charge| charge.id == id)
    }

    fn position_of_amount(&self, id: FixedChargeAmountId) -> Option<usize> {
        self.amounts.iter().position(|amount| amount.id() == id)
    }

    fn name_used_by_another(&self, charge: &FixedCharge) -> bool {
        let folded_name = charge.folded_name();
        self.charges
            .iter()
            .any(|kept| kept.id != charge.id() && kept.folded_name == folded_name)
    }

    /// A charge kept, read with its amounts; a charge kept without an amount fails its read, as a
    /// corrupted row does.
    fn read(&self, kept: &KeptCharge) -> Result<FixedCharge, InMemoryFailure> {
        let amounts = self
            .amounts
            .iter()
            .filter(|amount| amount.charge_id() == kept.id)
            .map(description_of)
            .collect();
        FixedCharge::define(FixedChargeDescription {
            id: kept.id,
            name: kept.name.clone(),
            amounts,
        })
        .map_err(|refusal| {
            InMemoryFailure(format!("the fixed charge {}: {}", kept.id, refusal.message))
        })
    }

    pub(super) fn every_charge(&self) -> Result<Vec<FixedCharge>, InMemoryFailure> {
        self.charges.iter().map(|kept| self.read(kept)).collect()
    }
}

impl FixedChargeRepository for InMemoryFixedCharges {
    type Error = InMemoryFailure;

    async fn find_fixed_charge_for_change(
        &mut self,
        id: FixedChargeId,
    ) -> Result<Option<FixedCharge>, InMemoryFailure> {
        self.position_of(id)
            .map(|position| self.read(&self.charges[position]))
            .transpose()
    }

    async fn charge_of_amount_for_change(
        &mut self,
        id: FixedChargeAmountId,
    ) -> Result<Option<FixedChargeId>, InMemoryFailure> {
        let holding = self.amounts.iter().find(|amount| amount.id() == id);
        Ok(holding.map(FixedChargeAmount::charge_id))
    }

    async fn add_fixed_charge(
        &mut self,
        charge: &FixedCharge,
    ) -> Result<FixedChargeAddition, InMemoryFailure> {
        let amount_held = charge
            .amounts()
            .iter()
            .any(|amount| self.position_of_amount(amount.id()).is_some());
        if self.position_of(charge.id()).is_some() || amount_held {
            return Err(InMemoryFailure(format!(
                "a fixed charge or an amount has an identifier of the charge {} already",
                charge.id()
            )));
        }
        if self.name_used_by_another(charge) {
            return Ok(FixedChargeAddition::NameAlreadyUsed);
        }
        self.keep(charge);
        Ok(FixedChargeAddition::Added)
    }

    async fn rename_fixed_charge(
        &mut self,
        charge: &FixedCharge,
    ) -> Result<FixedChargeRenaming, InMemoryFailure> {
        let Some(position) = self.position_of(charge.id()) else {
            return Ok(FixedChargeRenaming::UnknownFixedCharge);
        };
        if self.name_used_by_another(charge) {
            return Ok(FixedChargeRenaming::NameAlreadyUsed);
        }
        let kept = &mut self.charges[position];
        kept.name = charge.name().value().to_string();
        kept.folded_name = charge.folded_name();
        Ok(FixedChargeRenaming::Renamed)
    }

    async fn remove_fixed_charge(&mut self, id: FixedChargeId) -> Result<bool, InMemoryFailure> {
        let Some(position) = self.position_of(id) else {
            return Ok(false);
        };
        self.charges.remove(position);
        self.amounts.retain(|amount| amount.charge_id() != id);
        Ok(true)
    }

    async fn add_fixed_charge_amount(
        &mut self,
        amount: &FixedChargeAmount,
    ) -> Result<FixedChargeAmountAddition, InMemoryFailure> {
        if self.position_of_amount(amount.id()).is_some() {
            return Err(InMemoryFailure(format!(
                "an amount of a fixed charge has the identifier {} already",
                amount.id()
            )));
        }
        if self.position_of(amount.charge_id()).is_none() {
            return Err(InMemoryFailure(format!(
                "no fixed charge has the identifier {}",
                amount.charge_id()
            )));
        }
        let date_held = self
            .amounts
            .iter()
            .any(|held| held.charge_id() == amount.charge_id() && held.date() == amount.date());
        if date_held {
            return Ok(FixedChargeAmountAddition::DateAlreadyHasAnAmount);
        }
        self.amounts.push(amount.clone());
        Ok(FixedChargeAmountAddition::Added)
    }

    async fn replace_fixed_charge_amount(
        &mut self,
        amount: &FixedChargeAmount,
    ) -> Result<bool, InMemoryFailure> {
        let Some(position) = self.position_of_amount(amount.id()) else {
            return Ok(false);
        };
        self.amounts[position] = amount.clone();
        Ok(true)
    }

    async fn remove_fixed_charge_amount(
        &mut self,
        id: FixedChargeAmountId,
    ) -> Result<bool, InMemoryFailure> {
        let Some(position) = self.position_of_amount(id) else {
            return Ok(false);
        };
        self.amounts.remove(position);
        Ok(true)
    }
}

fn description_of(amount: &FixedChargeAmount) -> FixedChargeAmountDescription {
    FixedChargeAmountDescription {
        id: amount.id(),
        date: *amount.date(),
        amount: amount.amount().clone(),
        period: amount.period(),
    }
}

/// The charges as the units committed them, read outside any unit.
impl FixedChargeReading for InMemoryWriteUnit<InMemoryFixedCharges> {
    type Error = InMemoryFailure;

    async fn list_fixed_charges(&self) -> Result<Vec<FixedCharge>, InMemoryFailure> {
        self.stores().every_charge()
    }
}
