use std::fmt;

use comptoir_kernel::{Amount, CalendarDay, Refusal, Sign};
use uuid::Uuid;

use super::invoice::InvoiceId;
use super::offer::OfferId;

/// The identifier of a purchase price, made by the core (UUID v7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PurchasePriceId(Uuid);

impl From<Uuid> for PurchasePriceId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<PurchasePriceId> for Uuid {
    fn from(id: PurchasePriceId) -> Self {
        id.0
    }
}

impl fmt::Display for PurchasePriceId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// The fields of a purchase price, those the change journal names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PurchasePriceField {
    OfferId,
    Date,
    Amount,
    /// The invoice whose recording wrote or corrected it, journaled only when it has one.
    Invoice,
}

/// Why a purchase price is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PurchasePriceDefinitionOutcome {
    /// `invalid_date`: the date is before 2000-01-01, or later than the day after the day it is
    /// entered on.
    InvalidDate,
    /// `invalid_amount`: the amount is below zero.
    InvalidAmount,
}

impl PurchasePriceDefinitionOutcome {
    /// The field the refusal is about.
    pub fn field(self) -> PurchasePriceField {
        match self {
            Self::InvalidDate => PurchasePriceField::Date,
            Self::InvalidAmount => PurchasePriceField::Amount,
        }
    }
}

/// Why the correction of a purchase price is refused: its amount alone changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PurchasePriceCorrectionOutcome {
    /// `invalid_amount`: the amount is below zero.
    InvalidAmount,
}

impl PurchasePriceCorrectionOutcome {
    /// The field the refusal is about.
    pub fn field(self) -> PurchasePriceField {
        match self {
            Self::InvalidAmount => PurchasePriceField::Amount,
        }
    }
}

/// What a purchase price is defined with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurchasePriceDescription {
    pub id: PurchasePriceId,
    /// The offer the price is of, which does not change afterwards.
    pub offer_id: OfferId,
    /// The day the price applies from, 2000-01-01 or later, which does not change afterwards.
    pub date: CalendarDay,
    /// The amount of the pack, excluding tax: zero or more.
    pub amount: Amount,
    /// The invoice whose recording wrote or corrected it, none for a price typed by hand
    /// (glossary, "Purchase price").
    pub invoice_id: Option<InvoiceId>,
}

/// The price once corrected, with the fields whose value differs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurchasePriceCorrection {
    pub price: PurchasePrice,
    pub changed_fields: Vec<PurchasePriceField>,
}

/// The earliest date of a purchase price: nothing a venue keeps was bought before.
fn earliest_purchase_price_date() -> CalendarDay {
    CalendarDay::parse("2000-01-01").expect("2000-01-01 is a calendar day")
}

fn negative_amount<O>(outcome: O) -> Refusal<O> {
    Refusal {
        outcome,
        message: "the amount of a purchase price is zero or more, such as 89,00 €".to_string(),
    }
}

fn refused_date(message: String) -> Refusal<PurchasePriceDefinitionOutcome> {
    Refusal {
        outcome: PurchasePriceDefinitionOutcome::InvalidDate,
        message,
    }
}

/// The dated price of an offer: the amount of its pack, excluding tax, from a day on, and the
/// invoice whose recording wrote or corrected it, its source, none for a price typed by hand. A free
/// sample has a price of zero. Its offer and its date never change, and it is never changed
/// itself: a correction gives another price. That an offer has one price per day is held by the
/// table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurchasePrice {
    id: PurchasePriceId,
    offer_id: OfferId,
    date: CalendarDay,
    amount: Amount,
    invoice_id: Option<InvoiceId>,
}

impl PurchasePrice {
    /// The price a description defines, as it is kept, or the refusal of a date before 2000-01-01
    /// or of an amount below zero.
    pub fn define(
        description: PurchasePriceDescription,
    ) -> Result<Self, Refusal<PurchasePriceDefinitionOutcome>> {
        let earliest = earliest_purchase_price_date();
        if description.date.compare(&earliest) == Sign::Negative {
            return Err(refused_date(format!(
                "the date of a purchase price is {earliest} or later"
            )));
        }
        if description.amount.sign() == Sign::Negative {
            return Err(negative_amount(
                PurchasePriceDefinitionOutcome::InvalidAmount,
            ));
        }
        Ok(Self {
            id: description.id,
            offer_id: description.offer_id,
            date: description.date,
            amount: description.amount,
            invoice_id: description.invoice_id,
        })
    }

    /// The price a person enters on a day, today at the venue: the one the description defines,
    /// refused too when its date is later than the day after that day. A price is entered once it
    /// applies, or the day before, so that a change of tariff announced for tomorrow is entered
    /// today: it waits, and becomes the current price at midnight of the venue.
    pub fn entered_on(
        today: &CalendarDay,
        description: PurchasePriceDescription,
    ) -> Result<Self, Refusal<PurchasePriceDefinitionOutcome>> {
        let latest = today.next();
        if description.date.compare(&latest) == Sign::Positive {
            return Err(refused_date(format!(
                "the date of a purchase price is {latest} at the latest: a price is entered once it applies"
            )));
        }
        Self::define(description)
    }

    pub fn id(&self) -> PurchasePriceId {
        self.id
    }

    pub fn offer_id(&self) -> OfferId {
        self.offer_id
    }

    /// The day the price applies from.
    pub fn date(&self) -> &CalendarDay {
        &self.date
    }

    /// The amount of the pack, excluding tax.
    pub fn amount(&self) -> &Amount {
        &self.amount
    }

    /// The invoice whose recording wrote or corrected it, its source; none for a price typed by
    /// hand.
    pub fn invoice_id(&self) -> Option<InvoiceId> {
        self.invoice_id
    }

    /// This price corrected by the recording of an invoice: its amount the one the invoice gives,
    /// its source that invoice, and which of its fields differ. A price is corrected so only when
    /// its amount differs (decisions.md, "The choices of the tickets of M5", 3).
    pub fn corrected_by_the_invoice(
        &self,
        amount: Amount,
        invoice_id: InvoiceId,
    ) -> Result<PurchasePriceCorrection, Refusal<PurchasePriceCorrectionOutcome>> {
        let PurchasePriceCorrection {
            price,
            mut changed_fields,
        } = self.corrected_to(amount)?;
        if price.invoice_id != Some(invoice_id) {
            changed_fields.push(PurchasePriceField::Invoice);
        }
        Ok(PurchasePriceCorrection {
            price: Self {
                invoice_id: Some(invoice_id),
                ..price
            },
            changed_fields,
        })
    }

    /// This price with the amount a correction gives, and which of its fields differ: none when
    /// the amount is the one it had, however it is written, and the price is then this one.
    pub fn corrected_to(
        &self,
        amount: Amount,
    ) -> Result<PurchasePriceCorrection, Refusal<PurchasePriceCorrectionOutcome>> {
        if amount.sign() == Sign::Negative {
            return Err(negative_amount(
                PurchasePriceCorrectionOutcome::InvalidAmount,
            ));
        }
        if self.amount == amount {
            return Ok(PurchasePriceCorrection {
                price: self.clone(),
                changed_fields: Vec::new(),
            });
        }
        Ok(PurchasePriceCorrection {
            price: Self {
                amount,
                ..self.clone()
            },
            changed_fields: vec![PurchasePriceField::Amount],
        })
    }
}

/// The prices of one offer from the latest to the earliest, the order they are listed in. An
/// offer has one price per day, so the order is total.
pub fn from_the_latest(prices: &[PurchasePrice]) -> Vec<&PurchasePrice> {
    let mut sorted: Vec<&PurchasePrice> = prices.iter().collect();
    sorted.sort_by(|first, second| second.date.compare(&first.date).into());
    sorted
}

/// The current price among the prices of one offer: the one with the latest date up to today, a
/// price counting from its date only; none when it has no price, or only prices dated after
/// today, which wait.
pub fn current_price_among<'prices>(
    prices: &'prices [PurchasePrice],
    today: &CalendarDay,
) -> Option<&'prices PurchasePrice> {
    from_the_latest(prices)
        .into_iter()
        .find(|price| price.date.compare(today) != Sign::Positive)
}
