//! A supplier invoice: its file, its state, the readings by AI it took, and what they read of it,
//! its supplier, its number, its date, its three totals and its lines, each with its label as
//! printed, its quantity, its pack, its unit price, its amount and its VAT rate. Kept outside the
//! change journal until its recording, which alone is journaled (decisions.md, "The choices of the
//! tickets of M5", 2). The price a line gives follows the venue: its unit price excluding VAT at a
//! venue subject to VAT, that price times one plus its rate, rounded to the cent, at one that is
//! not (7).

use std::fmt;

use chrono::{DateTime, Utc};
use comptoir_journal::WriteId;
use comptoir_kernel::{
    Amount, CalendarDay, Ratio, Refusal, Sign, fitted_line_of, optional_line_of, typed_day,
};
use uuid::Uuid;

use super::invoice_as_read::{InvoiceAsRead, InvoiceLineAsRead, InvoiceReadingFailure};
use super::invoice_file::{InvoiceFile, InvoiceFileKind, MAXIMUM_FILE_NAME_LENGTH};
use super::invoice_line_link::InvoiceLineLink;
use super::invoice_line_proposal::InvoiceLineProposal;
use super::supplier::SupplierId;

/// The most characters a text of an invoice keeps: a label, a name, a number, a pack.
pub const MAXIMUM_INVOICE_TEXT_LENGTH: usize = 200;

/// The percent a rate is written in: 5,5 is 5,5 hundredths of the price excluding VAT.
const PERCENT: i32 = 100;

/// The identifier of an invoice, made by the core (UUID v7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InvoiceId(Uuid);

impl From<Uuid> for InvoiceId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<InvoiceId> for Uuid {
    fn from(id: InvoiceId) -> Self {
        id.0
    }
}

impl fmt::Display for InvoiceId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// The identifier of a line of an invoice, made by the core (UUID v7) when the line is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InvoiceLineId(Uuid);

impl From<Uuid> for InvoiceLineId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<InvoiceLineId> for Uuid {
    fn from(id: InvoiceLineId) -> Self {
        id.0
    }
}

impl fmt::Display for InvoiceLineId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// A reading by AI an invoice took: its identifier among the readings the assistant keeps, and
/// its cost then, in millionths of a dollar, which is the reading's own (`AiReading` of
/// `comptoir-assistant`), never computed again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ReadingByAi {
    pub id: Uuid,
    /// In millionths of a dollar.
    pub cost: u64,
}

/// Where an invoice stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InvoiceState {
    /// Its file waits to be read, with why its last reading failed if one did.
    ToRead {
        failure: Option<InvoiceReadingFailure>,
    },
    /// Read, for the person to review, correct and record.
    ToReview,
    /// Recorded, by the write of the change journal that recorded it, at the time of that write.
    Recorded { write: WriteId, at: DateTime<Utc> },
}

impl InvoiceState {
    /// Its word on the wire and in a store.
    pub fn word(&self) -> &'static str {
        match self {
            Self::ToRead { .. } => "to_read",
            Self::ToReview => "to_review",
            Self::Recorded { .. } => "recorded",
        }
    }

    pub fn is_recorded(&self) -> bool {
        matches!(self, Self::Recorded { .. })
    }
}

/// Why a line gives no price.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LinePriceOutcome {
    /// `line_price_missing`: its unit price is empty.
    LinePriceMissing,
    /// `vat_rate_missing`: at a venue not subject to VAT, its VAT rate is empty.
    VatRateMissing,
}

impl LinePriceOutcome {
    /// Its word on the wire.
    pub fn word(self) -> &'static str {
        match self {
            Self::LinePriceMissing => "line_price_missing",
            Self::VatRateMissing => "vat_rate_missing",
        }
    }
}

/// What a line of an invoice is defined with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvoiceLineDescription {
    pub id: InvoiceLineId,
    /// The label as printed.
    pub label: String,
    /// The count of packs.
    pub quantity: Option<Ratio>,
    /// The pack as printed.
    pub pack_name: Option<String>,
    /// Excluding VAT.
    pub unit_price: Option<Amount>,
    /// Excluding VAT, as printed.
    pub amount: Option<Amount>,
    /// In percent, 0 or more and below 100.
    pub vat_rate: Option<Ratio>,
    /// The article the reading proposed, by its name.
    pub article_proposed: Option<String>,
    /// What the reading proposed to create of it; none from a reading kept before the proposals.
    pub proposal: Option<InvoiceLineProposal>,
    /// What it is linked to.
    pub link: InvoiceLineLink,
}

/// A line of an invoice, as read and as the person corrected it: a figure not read is none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvoiceLine {
    id: InvoiceLineId,
    label: String,
    quantity: Option<Ratio>,
    pack_name: Option<String>,
    unit_price: Option<Amount>,
    amount: Option<Amount>,
    vat_rate: Option<Ratio>,
    article_proposed: Option<String>,
    proposal: Option<InvoiceLineProposal>,
    link: InvoiceLineLink,
}

impl InvoiceLine {
    pub fn id(&self) -> InvoiceLineId {
        self.id
    }

    /// The label as printed: `BEURRE DX 82% PLQ 1KG`.
    pub fn label(&self) -> &str {
        &self.label
    }

    /// The count of packs.
    pub fn quantity(&self) -> Option<&Ratio> {
        self.quantity.as_ref()
    }

    /// The pack as printed: `plaque`.
    pub fn pack_name(&self) -> Option<&str> {
        self.pack_name.as_deref()
    }

    /// Excluding VAT.
    pub fn unit_price(&self) -> Option<&Amount> {
        self.unit_price.as_ref()
    }

    /// Excluding VAT, as printed.
    pub fn amount(&self) -> Option<&Amount> {
        self.amount.as_ref()
    }

    /// In percent: 5,5 for 5,5 %.
    pub fn vat_rate(&self) -> Option<&Ratio> {
        self.vat_rate.as_ref()
    }

    /// The article the reading proposed, by its name.
    pub fn article_proposed(&self) -> Option<&str> {
        self.article_proposed.as_deref()
    }

    /// What the reading proposed to create of it.
    pub fn proposal(&self) -> Option<&InvoiceLineProposal> {
        self.proposal.as_ref()
    }

    /// What it is linked to.
    pub fn link(&self) -> &InvoiceLineLink {
        &self.link
    }

    /// Whether it is a discount: its amount is below zero, or, without an amount, its unit price
    /// (decisions.md, "The choices of the tickets of M5", 8).
    pub fn is_a_discount(&self) -> bool {
        self.amount
            .as_ref()
            .or(self.unit_price.as_ref())
            .is_some_and(|amount| amount.sign() == Sign::Negative)
    }

    /// The price of one pack the line gives at the venue: its unit price at a venue subject to
    /// VAT, which recovers it; at one that is not, its unit price times one plus its rate, rounded
    /// to the cent, half a cent away from zero (9,60 € at 5,5 % gives 10,13 €). None while its unit
    /// price is empty, `line_price_missing`, or, at a venue not subject to VAT, its rate,
    /// `vat_rate_missing`.
    pub fn price_given(
        &self,
        venue_is_subject_to_vat: bool,
    ) -> Result<Amount, Refusal<LinePriceOutcome>> {
        let Some(unit_price) = &self.unit_price else {
            return Err(Refusal {
                outcome: LinePriceOutcome::LinePriceMissing,
                message: format!(
                    "the line \"{}\" has no unit price: type the one the invoice prints",
                    self.label
                ),
            });
        };
        if venue_is_subject_to_vat {
            return Ok(unit_price.clone());
        }
        let Some(rate) = &self.vat_rate else {
            return Err(Refusal {
                outcome: LinePriceOutcome::VatRateMissing,
                message: format!(
                    "the line \"{}\" has no VAT rate, which its price includes at a venue not \
                     subject to VAT: type the one the invoice prints",
                    self.label
                ),
            });
        };
        let with_its_vat =
            unit_price.times(&Ratio::one().plus(&rate.times(&Ratio::of(1, PERCENT))));
        Ok(Amount::of_cents(with_its_vat.rounded_to_cents()))
    }

    /// Whether its amount is its quantity times its unit price to the cent, as printed (3 at
    /// 1,2345 € agrees with 3,70 €); none while one of the three is empty.
    pub fn amount_agrees(&self) -> Option<bool> {
        let (Some(quantity), Some(unit_price), Some(amount)) =
            (&self.quantity, &self.unit_price, &self.amount)
        else {
            return None;
        };
        Some(Amount::of_cents(unit_price.times(quantity).rounded_to_cents()) == *amount)
    }

    fn define(
        description: InvoiceLineDescription,
    ) -> Result<Self, Refusal<InvoiceDefinitionOutcome>> {
        let label = kept_text(&description.label, "the label of a line")?;
        let pack_name = optional_kept_text(description.pack_name.as_deref(), "the pack of a line")?;
        let article_proposed = optional_kept_text(
            description.article_proposed.as_deref(),
            "the article proposed of a line",
        )?;
        if let Some(rate) = &description.vat_rate
            && !is_a_vat_rate(rate)
        {
            return Err(Refusal {
                outcome: InvoiceDefinitionOutcome::InvalidVatRate,
                message: INVALID_VAT_RATE.to_string(),
            });
        }
        Ok(Self {
            id: description.id,
            label: label.unwrap_or_default(),
            quantity: description.quantity,
            pack_name,
            unit_price: description.unit_price,
            amount: description.amount,
            vat_rate: description.vat_rate,
            article_proposed,
            proposal: description.proposal,
            link: description.link,
        })
    }

    /// The line as a reading answers it: each figure read as French writes it, or none, never
    /// guessed; a rate out of its bounds is none.
    fn read_as(id: InvoiceLineId, line: &InvoiceLineAsRead) -> Self {
        Self {
            id,
            label: fitted(Some(&line.label)).unwrap_or_default(),
            quantity: read_ratio(line.quantity.as_deref()),
            pack_name: fitted(line.pack_name.as_deref()),
            unit_price: read_amount(line.unit_price.as_deref()),
            amount: read_amount(line.amount.as_deref()),
            vat_rate: read_ratio(line.vat_rate.as_deref()).filter(is_a_vat_rate),
            article_proposed: fitted(line.article_proposed.as_deref()),
            proposal: line
                .proposal
                .as_ref()
                .and_then(InvoiceLineProposal::read_as),
            link: InvoiceLineLink::ToLink,
        }
    }
}

/// Why an invoice is not defined.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InvoiceDefinitionOutcome {
    /// `invalid_text`: a text is not one line of 200 characters at most, or the file's name of
    /// 255.
    InvalidText,
    /// `invalid_vat_rate`: a rate is below zero, or 100 % or more.
    InvalidVatRate,
}

/// What an invoice is defined with, as a store keeps it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvoiceDescription {
    pub id: InvoiceId,
    pub file_name: String,
    pub file_kind: InvoiceFileKind,
    /// When its file came to the station.
    pub added_at: DateTime<Utc>,
    pub state: InvoiceState,
    /// In the order they were taken.
    pub readings: Vec<ReadingByAi>,
    /// The supplier of the station, once chosen.
    pub supplier_id: Option<SupplierId>,
    /// The supplier as the invoice writes it.
    pub supplier_written: Option<String>,
    /// The supplier the reading proposed, by its name.
    pub supplier_proposed: Option<String>,
    pub number: Option<String>,
    pub date: Option<CalendarDay>,
    pub amount_excluding_vat: Option<Amount>,
    pub vat: Option<Amount>,
    pub amount_including_vat: Option<Amount>,
    /// In the order the invoice prints them.
    pub lines: Vec<InvoiceLineDescription>,
}

/// The fields of an invoice a person corrects.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InvoiceField {
    Supplier,
    Number,
    Date,
    AmountExcludingVat,
    Vat,
    AmountIncludingVat,
}

/// The fields of a line a person corrects.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InvoiceLineField {
    Quantity,
    UnitPrice,
    VatRate,
}

/// What a person corrects of an invoice, each as typed: only the fields given change, and a text
/// empty once trimmed empties its field.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InvoiceChange {
    pub supplier_id: Option<SupplierId>,
    pub number: Option<String>,
    /// As French writes a day: `27/11/2026`, `27 nov. 2026`.
    pub date: Option<String>,
    pub amount_excluding_vat: Option<String>,
    pub vat: Option<String>,
    pub amount_including_vat: Option<String>,
}

/// What a person corrects of a line, each as typed: only the fields given change, and a text
/// empty once trimmed empties its field.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InvoiceLineCorrection {
    pub quantity: Option<String>,
    pub unit_price: Option<String>,
    /// In percent: `5,5`.
    pub vat_rate: Option<String>,
}

/// Why a correction of an invoice or of a line is refused, on the field it is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InvoiceCorrectionOutcome {
    /// `invalid_number`: the number is not one line of 200 characters at most.
    InvalidNumber,
    /// `invalid_date`: no day is read from the text, or it is after today at the venue.
    InvalidDate,
    /// `invalid_amount`: the text is not an amount, or an amount of the invoice below zero; the
    /// unit price of a line, a discount's, may be below zero.
    InvalidAmount(CorrectedField),
    /// `invalid_quantity`: the text is not a number above zero.
    InvalidQuantity,
    /// `invalid_vat_rate`: the text is not a rate 0 or more and below 100.
    InvalidVatRate,
}

/// The field of an invoice or of one of its lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CorrectedField {
    Invoice(InvoiceField),
    Line(InvoiceLineField),
}

impl InvoiceCorrectionOutcome {
    /// Its word on the wire.
    pub fn word(self) -> &'static str {
        match self {
            Self::InvalidNumber => "invalid_number",
            Self::InvalidDate => "invalid_date",
            Self::InvalidAmount(_) => "invalid_amount",
            Self::InvalidQuantity => "invalid_quantity",
            Self::InvalidVatRate => "invalid_vat_rate",
        }
    }

    /// The field the refusal is about.
    pub fn field(self) -> CorrectedField {
        match self {
            Self::InvalidNumber => CorrectedField::Invoice(InvoiceField::Number),
            Self::InvalidDate => CorrectedField::Invoice(InvoiceField::Date),
            Self::InvalidAmount(field) => field,
            Self::InvalidQuantity => CorrectedField::Line(InvoiceLineField::Quantity),
            Self::InvalidVatRate => CorrectedField::Line(InvoiceLineField::VatRate),
        }
    }
}

const INVALID_VAT_RATE: &str = "a VAT rate is 0 % or more and below 100 %, such as 5,5";

/// A supplier invoice: its file's name and kind, its state, the readings by AI it took, and what
/// they read of it, as the person corrected it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invoice {
    id: InvoiceId,
    file_name: String,
    file_kind: InvoiceFileKind,
    added_at: DateTime<Utc>,
    state: InvoiceState,
    readings: Vec<ReadingByAi>,
    supplier_id: Option<SupplierId>,
    supplier_written: Option<String>,
    supplier_proposed: Option<String>,
    number: Option<String>,
    date: Option<CalendarDay>,
    amount_excluding_vat: Option<Amount>,
    vat: Option<Amount>,
    amount_including_vat: Option<Amount>,
    lines: Vec<InvoiceLine>,
}

impl Invoice {
    /// The invoice a store keeps, or why it is not one.
    pub fn define(
        description: InvoiceDescription,
    ) -> Result<Self, Refusal<InvoiceDefinitionOutcome>> {
        let Some(file_name) = fitted_line_of(&description.file_name, MAXIMUM_FILE_NAME_LENGTH)
            .filter(|name| *name == description.file_name)
        else {
            return Err(Refusal {
                outcome: InvoiceDefinitionOutcome::InvalidText,
                message: format!(
                    "the name of the file of an invoice is one line of {MAXIMUM_FILE_NAME_LENGTH} \
                     characters at most"
                ),
            });
        };
        let lines = description
            .lines
            .into_iter()
            .map(InvoiceLine::define)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            id: description.id,
            file_name,
            file_kind: description.file_kind,
            added_at: description.added_at,
            state: description.state,
            readings: description.readings,
            supplier_id: description.supplier_id,
            supplier_written: optional_kept_text(
                description.supplier_written.as_deref(),
                "the supplier written",
            )?,
            supplier_proposed: optional_kept_text(
                description.supplier_proposed.as_deref(),
                "the supplier proposed",
            )?,
            number: optional_kept_text(description.number.as_deref(), "the number")?,
            date: description.date,
            amount_excluding_vat: description.amount_excluding_vat,
            vat: description.vat,
            amount_including_vat: description.amount_including_vat,
            lines,
        })
    }

    /// An invoice whose file waits to be read, come at `added_at`: nothing read of it yet.
    pub fn to_read(id: InvoiceId, file: &InvoiceFile, added_at: DateTime<Utc>) -> Self {
        Self {
            id,
            file_name: file.name().to_string(),
            file_kind: file.kind(),
            added_at,
            state: InvoiceState::ToRead { failure: None },
            readings: Vec::new(),
            supplier_id: None,
            supplier_written: None,
            supplier_proposed: None,
            number: None,
            date: None,
            amount_excluding_vat: None,
            vat: None,
            amount_including_vat: None,
            lines: Vec::new(),
        }
    }

    /// The invoice as a reading answers it, to review: every number, day and rate read as French
    /// writes it, `today` at the venue giving the year of a day written without one, each line
    /// under the identifier `line_id` makes for it; a figure that cannot be read is none, never
    /// guessed. A file that shows no invoice keeps it to read, failed `not_an_invoice`.
    #[must_use]
    pub fn read_as(
        &self,
        answer: &InvoiceAsRead,
        today: &CalendarDay,
        mut line_id: impl FnMut() -> InvoiceLineId,
    ) -> Self {
        if !answer.is_an_invoice {
            return self.failed(InvoiceReadingFailure::NotAnInvoice);
        }
        Self {
            state: InvoiceState::ToReview,
            supplier_written: fitted(answer.supplier_written.as_deref()),
            supplier_proposed: fitted(answer.supplier_proposed.as_deref()),
            number: fitted(answer.number.as_deref()),
            date: answer
                .date
                .as_deref()
                .and_then(|text| typed_day(text, today).ok()),
            amount_excluding_vat: read_amount(answer.amount_excluding_vat.as_deref()),
            vat: read_amount(answer.vat.as_deref()),
            amount_including_vat: read_amount(answer.amount_including_vat.as_deref()),
            lines: answer
                .lines
                .iter()
                .map(|line| InvoiceLine::read_as(line_id(), line))
                .collect(),
            ..self.clone()
        }
    }

    /// The invoice still to read, its last reading failed so.
    #[must_use]
    pub fn failed(&self, failure: InvoiceReadingFailure) -> Self {
        Self {
            state: InvoiceState::ToRead {
                failure: Some(failure),
            },
            ..self.clone()
        }
    }

    /// The invoice with one more reading by AI, after those it took.
    #[must_use]
    pub fn with_reading(&self, reading: ReadingByAi) -> Self {
        let mut readings = self.readings.clone();
        readings.push(reading);
        Self {
            readings,
            ..self.clone()
        }
    }

    /// The invoice with the fields a change gives, each read as typed, `today` at the venue the
    /// latest day it may be dated: the supplier as given, which the use case knows the station
    /// has. A text empty once trimmed empties its field.
    pub fn changed_by(
        &self,
        change: &InvoiceChange,
        today: &CalendarDay,
    ) -> Result<Self, Refusal<InvoiceCorrectionOutcome>> {
        let mut changed = self.clone();
        if let Some(supplier_id) = change.supplier_id {
            changed.supplier_id = Some(supplier_id);
        }
        if let Some(number) = &change.number {
            changed.number =
                optional_line_of(Some(number), MAXIMUM_INVOICE_TEXT_LENGTH).map_err(|said| {
                    Refusal {
                        outcome: InvoiceCorrectionOutcome::InvalidNumber,
                        message: format!("the number of an invoice {said}"),
                    }
                })?;
        }
        if let Some(date) = &change.date {
            changed.date = typed_date(date, today)?;
        }
        let amounts = [
            (
                &change.amount_excluding_vat,
                InvoiceField::AmountExcludingVat,
            ),
            (&change.vat, InvoiceField::Vat),
            (
                &change.amount_including_vat,
                InvoiceField::AmountIncludingVat,
            ),
        ];
        for (typed, field) in amounts {
            if let Some(typed) = typed {
                let amount = typed_amount(typed, CorrectedField::Invoice(field))?;
                match field {
                    InvoiceField::AmountExcludingVat => changed.amount_excluding_vat = amount,
                    InvoiceField::Vat => changed.vat = amount,
                    _ => changed.amount_including_vat = amount,
                }
            }
        }
        Ok(changed)
    }

    /// The invoice with the line corrected as typed, or none when it has no such line. A text
    /// empty once trimmed empties its field; the amount printed stays, checked again against the
    /// quantity and the unit price (`InvoiceLine::amount_agrees`).
    pub fn line_corrected(
        &self,
        line_id: InvoiceLineId,
        correction: &InvoiceLineCorrection,
    ) -> Option<Result<Self, Refusal<InvoiceCorrectionOutcome>>> {
        let at = self.lines.iter().position(|line| line.id == line_id)?;
        let mut line = self.lines[at].clone();
        let corrected = (|| {
            if let Some(quantity) = &correction.quantity {
                line.quantity = typed_quantity(quantity)?;
            }
            if let Some(unit_price) = &correction.unit_price {
                let field = CorrectedField::Line(InvoiceLineField::UnitPrice);
                line.unit_price = typed_amount(unit_price, field)?;
            }
            if let Some(rate) = &correction.vat_rate {
                line.vat_rate = typed_vat_rate(rate)?;
            }
            let mut changed = self.clone();
            changed.lines[at] = line;
            Ok(changed)
        })();
        Some(corrected)
    }

    pub fn id(&self) -> InvoiceId {
        self.id
    }

    /// The name its file was given under.
    pub fn file_name(&self) -> &str {
        &self.file_name
    }

    pub fn file_kind(&self) -> InvoiceFileKind {
        self.file_kind
    }

    /// When its file came to the station.
    pub fn added_at(&self) -> DateTime<Utc> {
        self.added_at
    }

    pub fn state(&self) -> &InvoiceState {
        &self.state
    }

    /// The readings by AI it took, in their order.
    pub fn readings(&self) -> &[ReadingByAi] {
        &self.readings
    }

    /// What its readings by AI cost, in millionths of a dollar: the sum of theirs.
    pub fn cost(&self) -> u64 {
        self.readings
            .iter()
            .fold(0, |sum, reading| sum.saturating_add(reading.cost))
    }

    /// The supplier of the station, once chosen.
    pub fn supplier_id(&self) -> Option<SupplierId> {
        self.supplier_id
    }

    /// The supplier as the invoice writes it.
    pub fn supplier_written(&self) -> Option<&str> {
        self.supplier_written.as_deref()
    }

    /// The supplier the reading proposed, by its name.
    pub fn supplier_proposed(&self) -> Option<&str> {
        self.supplier_proposed.as_deref()
    }

    pub fn number(&self) -> Option<&str> {
        self.number.as_deref()
    }

    pub fn date(&self) -> Option<&CalendarDay> {
        self.date.as_ref()
    }

    pub fn amount_excluding_vat(&self) -> Option<&Amount> {
        self.amount_excluding_vat.as_ref()
    }

    pub fn vat(&self) -> Option<&Amount> {
        self.vat.as_ref()
    }

    pub fn amount_including_vat(&self) -> Option<&Amount> {
        self.amount_including_vat.as_ref()
    }

    /// Its lines, in the order the invoice prints them.
    pub fn lines(&self) -> &[InvoiceLine] {
        &self.lines
    }

    /// The line of the identifier, if it has one.
    pub fn line(&self, line_id: InvoiceLineId) -> Option<&InvoiceLine> {
        self.lines.iter().find(|line| line.id == line_id)
    }

    /// The invoice of the supplier given, none to choose, each line linked as given, in the order
    /// of its lines: what the matching of its lines proposes (CPT-29.3).
    #[must_use]
    pub fn matched(&self, supplier_id: Option<SupplierId>, links: Vec<InvoiceLineLink>) -> Self {
        let lines = self
            .lines
            .iter()
            .zip(links)
            .map(|(line, link)| InvoiceLine {
                link,
                ..line.clone()
            })
            .collect();
        Self {
            supplier_id,
            lines,
            ..self.clone()
        }
    }

    /// The invoice in this state, nothing else changed: recorded by a write, or put back to review
    /// by the undo of its recording (CPT-29.4).
    #[must_use]
    pub fn in_the_state(&self, state: InvoiceState) -> Self {
        Self {
            state,
            ..self.clone()
        }
    }

    /// The invoice with the line linked as given, or none when it has no such line.
    #[must_use]
    pub fn with_line_linked(&self, line_id: InvoiceLineId, link: InvoiceLineLink) -> Option<Self> {
        let at = self.lines.iter().position(|line| line.id == line_id)?;
        let mut changed = self.clone();
        changed.lines[at].link = link;
        Some(changed)
    }
}

/// A text a reading answered, kept whatever it holds as one line of 200 characters at most.
fn fitted(text: Option<&str>) -> Option<String> {
    text.and_then(|text| fitted_line_of(text, MAXIMUM_INVOICE_TEXT_LENGTH))
}

/// A text a store gives back, which is one line of 200 characters at most, as kept.
fn optional_kept_text(
    text: Option<&str>,
    what: &str,
) -> Result<Option<String>, Refusal<InvoiceDefinitionOutcome>> {
    match text {
        None => Ok(None),
        Some(text) => kept_text(text, what),
    }
}

fn kept_text(text: &str, what: &str) -> Result<Option<String>, Refusal<InvoiceDefinitionOutcome>> {
    if text.is_empty() {
        return Ok(None);
    }
    match fitted_line_of(text, MAXIMUM_INVOICE_TEXT_LENGTH) {
        Some(line) if line == text => Ok(Some(line)),
        _ => Err(Refusal {
            outcome: InvoiceDefinitionOutcome::InvalidText,
            message: format!(
                "{what} of an invoice is one line of {MAXIMUM_INVOICE_TEXT_LENGTH} characters at \
                 most"
            ),
        }),
    }
}

/// An amount a reading answered, or none when it is not one.
fn read_amount(text: Option<&str>) -> Option<Amount> {
    text.and_then(|text| Amount::parse(text).ok())
}

/// A number a reading answered, or none when it is not one.
fn read_ratio(text: Option<&str>) -> Option<Ratio> {
    text.and_then(|text| Ratio::parse(text).ok())
}

fn is_a_vat_rate(rate: &Ratio) -> bool {
    rate.sign() != Sign::Negative && rate.compare(&Ratio::from(PERCENT)) == Sign::Negative
}

/// Whether a typed text empties its field.
fn is_empty(text: &str) -> bool {
    text.trim().is_empty()
}

fn typed_date(
    text: &str,
    today: &CalendarDay,
) -> Result<Option<CalendarDay>, Refusal<InvoiceCorrectionOutcome>> {
    if is_empty(text) {
        return Ok(None);
    }
    let refused = |message: String| Refusal {
        outcome: InvoiceCorrectionOutcome::InvalidDate,
        message,
    };
    let day = typed_day(text, today).map_err(|refusal| refused(refusal.message))?;
    if day.compare(today) == Sign::Positive {
        return Err(refused(format!(
            "an invoice is dated today at the latest, {today}"
        )));
    }
    Ok(Some(day))
}

fn typed_amount(
    text: &str,
    field: CorrectedField,
) -> Result<Option<Amount>, Refusal<InvoiceCorrectionOutcome>> {
    if is_empty(text) {
        return Ok(None);
    }
    let refused = |message: String| Refusal {
        outcome: InvoiceCorrectionOutcome::InvalidAmount(field),
        message,
    };
    let amount = Amount::parse(text).map_err(|refusal| refused(refusal.message))?;
    // The unit price of a discount line is below zero (decisions.md, "The choices of the tickets
    // of M5", 8); an amount of the invoice is not.
    if matches!(field, CorrectedField::Invoice(_)) && amount.sign() == Sign::Negative {
        return Err(refused(
            "an amount of an invoice is 0 or more, such as 9,60".to_string(),
        ));
    }
    Ok(Some(amount))
}

fn typed_quantity(text: &str) -> Result<Option<Ratio>, Refusal<InvoiceCorrectionOutcome>> {
    if is_empty(text) {
        return Ok(None);
    }
    let refused = || Refusal {
        outcome: InvoiceCorrectionOutcome::InvalidQuantity,
        message: "the quantity of a line is a number above zero, such as 10 or 2,5".to_string(),
    };
    let quantity = Ratio::parse(text).map_err(|_| refused())?;
    if quantity.sign() != Sign::Positive {
        return Err(refused());
    }
    Ok(Some(quantity))
}

fn typed_vat_rate(text: &str) -> Result<Option<Ratio>, Refusal<InvoiceCorrectionOutcome>> {
    if is_empty(text) {
        return Ok(None);
    }
    let refused = || Refusal {
        outcome: InvoiceCorrectionOutcome::InvalidVatRate,
        message: INVALID_VAT_RATE.to_string(),
    };
    let rate = Ratio::parse(text).map_err(|_| refused())?;
    if !is_a_vat_rate(&rate) {
        return Err(refused());
    }
    Ok(Some(rate))
}
