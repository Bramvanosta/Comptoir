use comptoir_kernel::{
    Amount, CalendarDay, Name, Ratio, Refusal, Sign, folded_for_a_search, in_french_order,
};

identifier!(
    /// The identifier of a fixed charge, made by the core (UUID v7).
    FixedChargeId
);

identifier!(
    /// The identifier of a dated amount of a fixed charge, made by the core (UUID v7).
    FixedChargeAmountId
);

/// How the name of a fixed charge is called in the refusal of a text that is not a name.
const SAID_OF_THE_NAME: &str = "the name of a fixed charge";

/// The months in a year: a yearly amount counts for a twelfth of it each month.
const MONTHS_IN_A_YEAR: i32 = 12;

/// What an amount of a fixed charge is typed for: a month or a year. Whatever its period, a charge
/// is shown, and counts, per month.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChargePeriod {
    /// `month`: the amount is that of a month.
    Month,
    /// `year`: the amount is that of a year, a twelfth of it each month.
    Year,
}

impl ChargePeriod {
    /// The name of the period, as the change journal and the wire write it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Month => "month",
            Self::Year => "year",
        }
    }
}

/// The fields of a fixed charge and of its amounts a person types, which a refusal is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FixedChargeField {
    Name,
    Date,
    Amount,
    Period,
}

/// Why a write of a fixed charge or of one of its amounts is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FixedChargeOutcome {
    /// `invalid_name`: the text is not a name of one line, or is empty.
    InvalidName,
    /// `name_already_used`: another fixed charge has the name, whatever its accents and the case
    /// of its letters.
    NameAlreadyUsed,
    /// `invalid_amount`: the amount is below zero.
    InvalidAmount,
    /// `date_already_has_an_amount`: the charge has an amount for that date already, the date it
    /// names.
    DateAlreadyHasAnAmount { date: CalendarDay },
    /// `without_amount`: the charge would be left without an amount; a charge that stops is given
    /// an amount of zero from the day it stops instead.
    WithoutAmount,
    /// `unknown_fixed_charge`: no fixed charge has the identifier.
    UnknownFixedCharge,
    /// `unknown_fixed_charge_amount`: the charge has no amount with the identifier.
    UnknownFixedChargeAmount,
}

impl FixedChargeOutcome {
    /// The field the refusal is about, when it is about one.
    pub fn field(self) -> Option<FixedChargeField> {
        match self {
            Self::InvalidName | Self::NameAlreadyUsed => Some(FixedChargeField::Name),
            Self::InvalidAmount | Self::WithoutAmount => Some(FixedChargeField::Amount),
            Self::DateAlreadyHasAnAmount { .. } => Some(FixedChargeField::Date),
            Self::UnknownFixedCharge | Self::UnknownFixedChargeAmount => None,
        }
    }
}

/// The message of a name another fixed charge has already.
pub const NAME_ALREADY_USED_MESSAGE: &str = "the name is already used by another fixed charge, \
     whatever its accents and the case of its letters";

/// The message of an amount below zero.
pub const NEGATIVE_AMOUNT_MESSAGE: &str = "the amount of a fixed charge is zero or more, such \
     as 680,00 €: a charge that stops is given an amount of zero from the day it stops";

/// The message of a charge left without an amount.
pub const WITHOUT_AMOUNT_MESSAGE: &str = "a fixed charge keeps one amount at least: give it an \
     amount of zero from the day it stops, or delete the charge if it was typed by mistake";

/// The message of a second amount of a charge for a date that has one, naming the date.
pub fn date_already_has_an_amount_message(date: &CalendarDay) -> String {
    format!(
        "the fixed charge already has an amount dated {date}: correct that amount, or remove it first"
    )
}

pub fn unknown_fixed_charge_message(id: FixedChargeId) -> String {
    format!("no fixed charge has the identifier {id}")
}

pub fn unknown_fixed_charge_amount_message(id: FixedChargeAmountId) -> String {
    format!("the fixed charge has no amount with the identifier {id}")
}

fn refused<T>(
    outcome: FixedChargeOutcome,
    message: String,
) -> Result<T, Refusal<FixedChargeOutcome>> {
    Err(Refusal { outcome, message })
}

/// What a dated amount of a fixed charge is defined with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixedChargeAmountDescription {
    pub id: FixedChargeAmountId,
    /// The day the amount applies from, which does not change afterwards.
    pub date: CalendarDay,
    /// The amount excluding tax for the period: zero or more.
    pub amount: Amount,
    pub period: ChargePeriod,
}

/// The amount of a fixed charge from a day on: an amount excluding tax, zero or more, per month or
/// per year. Its charge and its date never change, and it is never changed itself: a correction
/// gives another amount.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixedChargeAmount {
    id: FixedChargeAmountId,
    charge_id: FixedChargeId,
    date: CalendarDay,
    amount: Amount,
    period: ChargePeriod,
}

impl FixedChargeAmount {
    fn define(
        charge_id: FixedChargeId,
        description: FixedChargeAmountDescription,
    ) -> Result<Self, Refusal<FixedChargeOutcome>> {
        if description.amount.sign() == Sign::Negative {
            return refused(
                FixedChargeOutcome::InvalidAmount,
                NEGATIVE_AMOUNT_MESSAGE.to_string(),
            );
        }
        Ok(Self {
            id: description.id,
            charge_id,
            date: description.date,
            amount: description.amount,
            period: description.period,
        })
    }

    pub fn id(&self) -> FixedChargeAmountId {
        self.id
    }

    pub fn charge_id(&self) -> FixedChargeId {
        self.charge_id
    }

    /// The day the amount applies from.
    pub fn date(&self) -> &CalendarDay {
        &self.date
    }

    /// The amount excluding tax, for its period, as it was typed.
    pub fn amount(&self) -> &Amount {
        &self.amount
    }

    pub fn period(&self) -> ChargePeriod {
        self.period
    }

    /// The amount of a month, exact: the amount itself per month, a twelfth of it per year.
    pub fn per_month(&self) -> Amount {
        match self.period {
            ChargePeriod::Month => self.amount.clone(),
            ChargePeriod::Year => self.amount.times(&Ratio::of(1, MONTHS_IN_A_YEAR)),
        }
    }
}

/// What a fixed charge is defined with: its name and its amounts, one at least.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixedChargeDescription {
    pub id: FixedChargeId,
    pub name: String,
    pub amounts: Vec<FixedChargeAmountDescription>,
}

/// The charge once an amount is corrected: the amount before and after, and which of its fields
/// differ, none when it is the amount it was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixedChargeAmountCorrection {
    pub charge: FixedCharge,
    pub before: FixedChargeAmount,
    pub after: FixedChargeAmount,
    pub changed_fields: Vec<FixedChargeField>,
}

/// The charge once an amount is removed, and the amount removed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixedChargeAmountRemoval {
    pub charge: FixedCharge,
    pub removed: FixedChargeAmount,
}

/// A cost of the venue that does not depend on what is made, such as the rent or the insurance: a
/// name, which belongs to one charge whatever its accents and the case of its letters, and its
/// dated amounts, one per day and one at least, listed from the latest. A charge counts on a day
/// for its amount of that day or before; a charge that stops is given an amount of zero from the
/// day it stops, so that the days before keep it. Never changed: a change gives another charge.
#[derive(Debug, Clone)]
pub struct FixedCharge {
    id: FixedChargeId,
    name: Name,
    amounts: Vec<FixedChargeAmount>,
}

/// Two charges are equal when every field is, the name as it is written: `Name` alone is equal
/// whatever the case of its letters.
impl PartialEq for FixedCharge {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
            && self.name.value() == other.name.value()
            && self.amounts == other.amounts
    }
}

impl Eq for FixedCharge {}

impl FixedCharge {
    /// The charge a description defines, its amounts from the latest, or the refusal of a name
    /// that is not one of one line, of an amount below zero, of two amounts on one day, or of no
    /// amount at all. A refusal never repeats the name.
    pub fn define(
        description: FixedChargeDescription,
    ) -> Result<Self, Refusal<FixedChargeOutcome>> {
        let name = name_of(&description.name)?;
        if description.amounts.is_empty() {
            return refused(
                FixedChargeOutcome::WithoutAmount,
                WITHOUT_AMOUNT_MESSAGE.to_string(),
            );
        }
        let mut charge = Self {
            id: description.id,
            name,
            amounts: Vec::new(),
        };
        for amount in description.amounts {
            charge = charge.with_amount(amount)?.0;
        }
        Ok(charge)
    }

    pub fn id(&self) -> FixedChargeId {
        self.id
    }

    /// The name, of one line of 1 to 120 characters.
    pub fn name(&self) -> &Name {
        &self.name
    }

    /// The name as two charges are told apart by: without its accents, in lower case, its
    /// ligatures as two letters, as a search folds it.
    pub fn folded_name(&self) -> String {
        folded_for_a_search(self.name.value())
    }

    /// Whether the two charges have the same name, whatever its accents and the case of its
    /// letters.
    pub fn has_the_name_of(&self, other: &Self) -> bool {
        self.folded_name() == other.folded_name()
    }

    /// The amounts, from the latest to the earliest: one per day, so the order is total.
    pub fn amounts(&self) -> &[FixedChargeAmount] {
        &self.amounts
    }

    /// The amount of a day: the one with the latest date up to that day, an amount counting from
    /// its date only; none before the first.
    pub fn amount_on(&self, day: &CalendarDay) -> Option<&FixedChargeAmount> {
        self.amounts
            .iter()
            .find(|amount| amount.date.compare(day) != Sign::Positive)
    }

    /// What the charge counts for in a month on a day, exact: none before its first amount.
    pub fn per_month_on(&self, day: &CalendarDay) -> Option<Amount> {
        self.amount_on(day).map(FixedChargeAmount::per_month)
    }

    /// This charge under another name, and whether its name as written differs: a change of the
    /// case of its letters is a change. Refused when the text is not a name.
    pub fn renamed(&self, name: &str) -> Result<(Self, bool), Refusal<FixedChargeOutcome>> {
        let name = name_of(name)?;
        let differs = name.value() != self.name.value();
        Ok((
            Self {
                name,
                ..self.clone()
            },
            differs,
        ))
    }

    /// This charge with one more amount, and that amount, or the refusal of an amount below zero
    /// or of a date that has one already.
    pub fn with_amount(
        &self,
        description: FixedChargeAmountDescription,
    ) -> Result<(Self, FixedChargeAmount), Refusal<FixedChargeOutcome>> {
        let amount = FixedChargeAmount::define(self.id, description)?;
        if self.amounts.iter().any(|kept| kept.date == amount.date) {
            let date = amount.date;
            return refused(
                FixedChargeOutcome::DateAlreadyHasAnAmount { date },
                date_already_has_an_amount_message(&date),
            );
        }
        let mut amounts = self.amounts.clone();
        amounts.push(amount.clone());
        amounts.sort_by(|first, second| second.date.compare(&first.date).into());
        Ok((
            Self {
                amounts,
                ..self.clone()
            },
            amount,
        ))
    }

    /// This charge with one of its amounts corrected to another amount and period, its date kept,
    /// and which fields differ: none when both are those it had, however the amount is written.
    /// Refused when the charge has no such amount, or when the amount is below zero.
    pub fn with_amount_corrected(
        &self,
        id: FixedChargeAmountId,
        amount: Amount,
        period: ChargePeriod,
    ) -> Result<FixedChargeAmountCorrection, Refusal<FixedChargeOutcome>> {
        let before = self.amount_of(id)?.clone();
        let after = FixedChargeAmount::define(
            self.id,
            FixedChargeAmountDescription {
                id,
                date: before.date,
                amount,
                period,
            },
        )?;
        let changed_fields: Vec<FixedChargeField> = [
            (FixedChargeField::Amount, before.amount != after.amount),
            (FixedChargeField::Period, before.period != after.period),
        ]
        .into_iter()
        .filter_map(|(field, differs)| differs.then_some(field))
        .collect();
        let amounts = self
            .amounts
            .iter()
            .map(|kept| {
                if kept.id == id {
                    after.clone()
                } else {
                    kept.clone()
                }
            })
            .collect();
        Ok(FixedChargeAmountCorrection {
            charge: Self {
                amounts,
                ..self.clone()
            },
            before,
            after,
            changed_fields,
        })
    }

    /// This charge without one of its amounts, and the amount removed. Refused when the charge has
    /// no such amount, or when it is its only one: a charge keeps one amount at least.
    pub fn without_amount(
        &self,
        id: FixedChargeAmountId,
    ) -> Result<FixedChargeAmountRemoval, Refusal<FixedChargeOutcome>> {
        let removed = self.amount_of(id)?.clone();
        if self.amounts.len() == 1 {
            return refused(
                FixedChargeOutcome::WithoutAmount,
                WITHOUT_AMOUNT_MESSAGE.to_string(),
            );
        }
        let amounts = self
            .amounts
            .iter()
            .filter(|kept| kept.id != id)
            .cloned()
            .collect();
        Ok(FixedChargeAmountRemoval {
            charge: Self {
                amounts,
                ..self.clone()
            },
            removed,
        })
    }

    fn amount_of(
        &self,
        id: FixedChargeAmountId,
    ) -> Result<&FixedChargeAmount, Refusal<FixedChargeOutcome>> {
        self.amounts
            .iter()
            .find(|amount| amount.id == id)
            .ok_or_else(|| Refusal {
                outcome: FixedChargeOutcome::UnknownFixedChargeAmount,
                message: unknown_fixed_charge_amount_message(id),
            })
    }
}

/// The fixed charges per month on a day, exact and never rounded: for each charge its amount of
/// that day or before, a yearly amount divided by twelve; a charge whose first amount comes later
/// counts for nothing.
pub fn total_per_month_on(charges: &[FixedCharge], day: &CalendarDay) -> Amount {
    charges
        .iter()
        .filter_map(|charge| charge.per_month_on(day))
        .fold(Amount::zero(), |total, amount| total.plus(&amount))
}

/// The charges in the order they are listed: by their names in the order of French, two that
/// compare the same by their identifiers.
pub fn in_the_order_of_their_names(mut charges: Vec<FixedCharge>) -> Vec<FixedCharge> {
    charges.sort_by(|first, second| {
        std::cmp::Ordering::from(in_french_order(first.name.value(), second.name.value()))
            .then_with(|| first.id.to_string().cmp(&second.id.to_string()))
    });
    charges
}

fn name_of(text: &str) -> Result<Name, Refusal<FixedChargeOutcome>> {
    Name::parse(text, SAID_OF_THE_NAME).map_err(|refusal| Refusal {
        outcome: FixedChargeOutcome::InvalidName,
        message: refusal.message,
    })
}
