use comptoir_kernel::{Amount, Name, Ratio, Refusal, Sign};

use super::assumption::{AssumptionSource, Note};
use super::charge::{Charge, ChargeKind};
use super::charges_of_the_years::MONTHS_IN_THE_YEARS;
use super::forecast::{Forecast, ForecastId};
use super::investment::Investment;
use super::month::Month;

identifier!(
    /// The identifier of a loan or an aid of the forecast, made by the core when it is added (UUID
    /// v7).
    FinancingId
);

/// The longest a loan runs: 30 years.
pub const LONGEST_LOAN_MONTHS: u32 = 360;

/// The longest deferral of a loan: 24 months.
pub const LONGEST_DEFERRAL_MONTHS: u32 = 24;

/// Percent in a whole, and months in a year: a yearly rate in percent over 1 200 is the rate of a
/// month.
const PERCENT_MONTHS_IN_A_YEAR: i64 = 1_200;

/// The message of a name another loan or aid has.
pub const FINANCING_NAME_TAKEN_MESSAGE: &str = "another loan or aid of the forecast has this name";

/// The message of an amount of a loan or an aid below zero.
pub const FINANCING_AMOUNT_MESSAGE: &str =
    "the amount of a loan or an aid is 0 € or more, such as 10 000 €";

/// The message of a loan of a rate, a duration or a deferral that is not one.
pub const LOAN_MESSAGE: &str = "a loan runs from 1 to 360 months after a deferral of 0 to 24 months, at a yearly rate of 0 % or more, such as 60 months at 4 %";

/// The message of an aid in a month outside the three years of the forecast.
pub const AID_MONTH_MESSAGE: &str =
    "an aid is paid in a month of the three years of the forecast, such as April 2027";

/// A loan or an aid of the forecast by its kind (decisions.md, "The forecast, redrawn from a
/// spreadsheet", choices 9 and 14).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FinancingKind {
    /// A loan: its amount, its yearly rate in percent, 4 for 4 %, its duration and its deferral in
    /// months. Its payments start the month after the first month, or after its deferral.
    Loan {
        amount: Amount,
        yearly_rate: Ratio,
        months: u32,
        deferral: u32,
    },
    /// An aid, paid in its month: in the cash plan and the financing plan, not in the result.
    Aid { amount: Amount, month: Month },
}

/// The kinds of a loan or an aid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FinancingKindKey {
    Loan,
    Aid,
}

impl FinancingKindKey {
    /// Every kind, in the order they are listed by.
    pub const ALL: [Self; 2] = [Self::Loan, Self::Aid];

    /// The key of the kind, as it travels and as the journal keeps it.
    pub fn key(self) -> &'static str {
        match self {
            Self::Loan => "loan",
            Self::Aid => "aid",
        }
    }

    /// The kind of a key, none for a text that is not one.
    pub fn of_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.key() == key)
    }

    /// The fields of this kind beside those every loan and aid has, in their order.
    pub fn fields(self) -> &'static [FinancingField] {
        match self {
            Self::Loan => &[
                FinancingField::Amount,
                FinancingField::YearlyRate,
                FinancingField::Months,
                FinancingField::Deferral,
            ],
            Self::Aid => &[FinancingField::Amount, FinancingField::Month],
        }
    }
}

impl FinancingKind {
    pub fn key(&self) -> FinancingKindKey {
        match self {
            Self::Loan { .. } => FinancingKindKey::Loan,
            Self::Aid { .. } => FinancingKindKey::Aid,
        }
    }
}

/// The fields of a loan or an aid, as the journal names them and a refusal names the one it is
/// about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FinancingField {
    ForecastId,
    Name,
    Kind,
    Source,
    Note,
    Amount,
    YearlyRate,
    Months,
    Deferral,
    Month,
}

impl FinancingField {
    /// The fields every loan and aid has, in their order.
    pub const COMMON: [Self; 5] = [
        Self::ForecastId,
        Self::Name,
        Self::Kind,
        Self::Source,
        Self::Note,
    ];

    /// Every field, the order of the journal's names.
    pub const ALL: [Self; 10] = [
        Self::ForecastId,
        Self::Name,
        Self::Kind,
        Self::Source,
        Self::Note,
        Self::Amount,
        Self::YearlyRate,
        Self::Months,
        Self::Deferral,
        Self::Month,
    ];

    /// The fields of a kind: those every loan and aid has, then those of its kind.
    pub fn of_the_kind(kind: FinancingKindKey) -> Vec<Self> {
        let mut fields = Self::COMMON.to_vec();
        fields.extend_from_slice(kind.fields());
        fields
    }
}

/// Why a loan or an aid is refused, by its rules or by those of its use cases.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FinancingOutcome {
    /// `invalid_name`: the name is not a name.
    InvalidName,
    /// `invalid_note`: the note is not one (`Note::parse`).
    InvalidNote,
    /// `invalid_amount`: the amount is below zero.
    InvalidAmount,
    /// `invalid_loan`: a loan of no month or more than 360, a deferral longer than 24 months or a
    /// yearly rate below zero, on its field.
    InvalidLoan(FinancingField),
    /// `invalid_month`: an aid in a month outside the three years of the forecast.
    InvalidMonth,
    /// `name_taken`: another loan or aid of the forecast has the name, whatever the case of its
    /// letters.
    NameTaken,
    /// `no_forecast`: the station has not started its forecast.
    NoForecast,
    /// `unknown_financing`: no loan nor aid of the forecast has the identifier.
    UnknownFinancing,
}

/// What a loan or an aid is defined with, as it is kept, its name and its note as typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FinancingDescription {
    pub id: FinancingId,
    pub forecast_id: ForecastId,
    pub name: String,
    pub kind: FinancingKind,
    pub source: AssumptionSource,
    pub note: Option<String>,
}

/// A loan or an aid of the forecast (glossary, "Loan", "Aid"): what pays the start beside the
/// person's own contribution, its name, unique among the loans and the aids whatever the case of
/// its letters, its kind, its source and its note. Never changed: a change gives another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Financing {
    id: FinancingId,
    forecast_id: ForecastId,
    name: Name,
    kind: FinancingKind,
    source: AssumptionSource,
    note: Option<Note>,
}

impl Financing {
    /// The loan or the aid a description defines, its name and its note made what they keep, or
    /// the refusal of its first field that is not one: the name, the note, then the fields of its
    /// kind in their order. Whether an aid's month is one of the three years of the forecast and
    /// its name free, its use cases read.
    pub fn define(description: FinancingDescription) -> Result<Self, Refusal<FinancingOutcome>> {
        let name = Name::parse(&description.name, "the name of a loan or an aid")
            .map_err(|refused| refusal(FinancingOutcome::InvalidName, refused.message))?;
        let note = Note::parse(description.note.as_deref())
            .map_err(|refused| refusal(FinancingOutcome::InvalidNote, refused.message))?;
        defined_kind(&description.kind)?;
        Ok(Self {
            id: description.id,
            forecast_id: description.forecast_id,
            name,
            kind: description.kind,
            source: description.source,
            note,
        })
    }

    /// What the loan or the aid is defined with.
    pub fn description(&self) -> FinancingDescription {
        FinancingDescription {
            id: self.id,
            forecast_id: self.forecast_id,
            name: self.name.value().to_string(),
            kind: self.kind.clone(),
            source: self.source,
            note: self.note.as_ref().map(|note| note.value().to_string()),
        }
    }

    pub fn id(&self) -> FinancingId {
        self.id
    }

    pub fn forecast_id(&self) -> ForecastId {
        self.forecast_id
    }

    pub fn name(&self) -> &Name {
        &self.name
    }

    pub fn kind(&self) -> &FinancingKind {
        &self.kind
    }

    pub fn source(&self) -> AssumptionSource {
        self.source
    }

    pub fn note(&self) -> Option<&Note> {
        self.note.as_ref()
    }

    /// The amount lent or given.
    pub fn amount(&self) -> &Amount {
        match &self.kind {
            FinancingKind::Loan { amount, .. } | FinancingKind::Aid { amount, .. } => amount,
        }
    }

    /// The schedule of a loan from the first month of the forecast; none for an aid.
    pub fn schedule(&self, first_month: Month) -> Option<LoanSchedule> {
        let FinancingKind::Loan {
            amount,
            yearly_rate,
            months,
            deferral,
        } = &self.kind
        else {
            return None;
        };
        Some(LoanSchedule::of(
            amount,
            yearly_rate,
            *months,
            *deferral,
            first_month,
        ))
    }

    /// This loan or aid with another description of the same identifier and forecast, refused as a
    /// definition is.
    pub fn redefined(
        &self,
        description: FinancingDescription,
    ) -> Result<Self, Refusal<FinancingOutcome>> {
        Self::define(FinancingDescription {
            id: self.id,
            forecast_id: self.forecast_id,
            ..description
        })
    }

    /// This loan or aid in a forecast.
    pub(crate) fn in_the_forecast(self, forecast_id: ForecastId) -> Self {
        Self {
            forecast_id,
            ..self
        }
    }

    /// Whether an aid is paid in a month of the three years from the first month; a loan always is.
    pub fn is_in_the_years_from(&self, first_month: Month) -> bool {
        let FinancingKind::Aid { month, .. } = &self.kind else {
            return true;
        };
        let last = first_month.after(MONTHS_IN_THE_YEARS - 1);
        *month >= first_month && last.is_some_and(|last| *month <= last)
    }

    /// The fields whose value differs from another's, in the order of the fields of both kinds,
    /// those every loan and aid has first.
    pub fn fields_that_differ(&self, other: &Self) -> Vec<FinancingField> {
        let mut fields = FinancingField::of_the_kind(self.kind.key());
        for field in other.kind.key().fields() {
            if !fields.contains(field) {
                fields.push(*field);
            }
        }
        fields
            .into_iter()
            .filter(|&field| !self.has_same(field, other))
            .collect()
    }

    fn has_same(&self, field: FinancingField, other: &Self) -> bool {
        match field {
            FinancingField::ForecastId => self.forecast_id == other.forecast_id,
            FinancingField::Name => self.name.value() == other.name.value(),
            FinancingField::Kind => self.kind.key() == other.kind.key(),
            FinancingField::Source => self.source == other.source,
            FinancingField::Note => self.note == other.note,
            _ => kind_field(&self.kind, field) == kind_field(&other.kind, field),
        }
    }
}

/// What a field of a kind holds, to tell whether two kinds differ on it; none for a field of
/// another kind.
#[derive(Debug, PartialEq)]
enum KindValue<'a> {
    Amount(&'a Amount),
    Rate(&'a Ratio),
    Count(u32),
    Month(Month),
}

fn kind_field(kind: &FinancingKind, field: FinancingField) -> Option<KindValue<'_>> {
    match (kind, field) {
        (
            FinancingKind::Loan { amount, .. } | FinancingKind::Aid { amount, .. },
            FinancingField::Amount,
        ) => Some(KindValue::Amount(amount)),
        (FinancingKind::Loan { yearly_rate, .. }, FinancingField::YearlyRate) => {
            Some(KindValue::Rate(yearly_rate))
        }
        (FinancingKind::Loan { months, .. }, FinancingField::Months) => {
            Some(KindValue::Count(*months))
        }
        (FinancingKind::Loan { deferral, .. }, FinancingField::Deferral) => {
            Some(KindValue::Count(*deferral))
        }
        (FinancingKind::Aid { month, .. }, FinancingField::Month) => Some(KindValue::Month(*month)),
        _ => None,
    }
}

fn refusal(outcome: FinancingOutcome, message: impl Into<String>) -> Refusal<FinancingOutcome> {
    Refusal {
        outcome,
        message: message.into(),
    }
}

fn defined_kind(kind: &FinancingKind) -> Result<(), Refusal<FinancingOutcome>> {
    let (FinancingKind::Loan { amount, .. } | FinancingKind::Aid { amount, .. }) = kind;
    if amount.sign() == Sign::Negative {
        let outcome = FinancingOutcome::InvalidAmount;
        return Err(refusal(outcome, FINANCING_AMOUNT_MESSAGE));
    }
    if let FinancingKind::Loan {
        yearly_rate,
        months,
        deferral,
        ..
    } = kind
    {
        let invalid = |field| Err(refusal(FinancingOutcome::InvalidLoan(field), LOAN_MESSAGE));
        if yearly_rate.sign() == Sign::Negative {
            return invalid(FinancingField::YearlyRate);
        }
        if !(1..=LONGEST_LOAN_MONTHS).contains(months) {
            return invalid(FinancingField::Months);
        }
        if *deferral > LONGEST_DEFERRAL_MONTHS {
            return invalid(FinancingField::Deferral);
        }
    }
    Ok(())
}

/// The loans and the aids listed by kind: the loans, then the aids, each kind in the order they
/// were added.
pub fn by_kind(financing: Vec<Financing>) -> Vec<Financing> {
    let mut listed = financing;
    listed.sort_by_key(|financing| financing.kind().key());
    listed
}

/// A month of the schedule of a loan: its payment, its interest and its capital, each to the
/// cent, and what is left to pay at its end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleMonth {
    pub month: Month,
    pub payment: Amount,
    pub interest: Amount,
    pub capital: Amount,
    pub left: Amount,
}

/// The schedule of a loan (glossary, "Schedule"), from the first month of the forecast to its last
/// payment: nothing paid the first month nor during its deferral, then each month the payment,
/// rounded to the cent as a bank's schedule is, the interest of the month on what is left to pay,
/// rounded to the cent, and the capital, the payment less the interest; the last payment takes
/// what is left (decisions.md, "The choices of the tickets of M4", 10). No interest runs during
/// the deferral.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoanSchedule {
    /// The payment of each month but the last: the amount × r ÷ (1 - (1 + r) to the power of minus
    /// its months), r the yearly rate over 12, or the amount over its months without interest.
    pub payment: Amount,
    /// From the first month of the forecast.
    pub months: Vec<ScheduleMonth>,
}

impl LoanSchedule {
    /// The schedule of a loan of an amount at a yearly rate in percent, over its months after its
    /// deferral, from the first month of the forecast. The months past December 9999 are left out.
    pub fn of(
        amount: &Amount,
        yearly_rate: &Ratio,
        months: u32,
        deferral: u32,
        first_month: Month,
    ) -> Self {
        let rate = yearly_rate.times(&Ratio::of(1, PERCENT_MONTHS_IN_A_YEAR));
        let payment = to_the_cent(&payment_of(amount, &rate, months));
        let wait = usize::try_from(deferral).map_or(usize::MAX, |d| d.saturating_add(1));
        let paid = usize::try_from(months).unwrap_or(usize::MAX);
        let mut left = amount.clone();
        let mut schedule = Vec::new();
        for place in 0..wait.saturating_add(paid) {
            let Some(month) = first_month.after(place) else {
                break;
            };
            let (interest, capital) = if place < wait {
                (Amount::zero(), Amount::zero())
            } else {
                let interest = to_the_cent(&left.times(&rate));
                let capital = if place + 1 == wait.saturating_add(paid) {
                    left.clone()
                } else {
                    between_zero_and(&payment.minus(&interest), &left)
                };
                (interest, capital)
            };
            left = left.minus(&capital);
            schedule.push(ScheduleMonth {
                month,
                payment: interest.plus(&capital),
                interest,
                capital,
                left: left.clone(),
            });
        }
        Self {
            payment,
            months: schedule,
        }
    }

    /// The month of the first payment; none for a loan whose payments fall past December 9999.
    pub fn first_payment(&self) -> Option<&ScheduleMonth> {
        (self.months.iter()).find(|month| !month.payment.is_zero())
    }

    /// The month of the last payment, which takes what is left.
    pub fn last_payment(&self) -> Option<&ScheduleMonth> {
        self.months.last()
    }

    /// The month of the schedule, none for a month before the first month of the forecast or
    /// after the last payment.
    pub fn in_the_month(&self, month: Month) -> Option<&ScheduleMonth> {
        self.months.iter().find(|of| of.month == month)
    }

    /// What is left to pay at the end of a month: the amount before the first month, nothing after
    /// the last payment.
    pub fn left_at_the_end_of(&self, month: Month) -> Amount {
        let paid = self.months.iter().rev().find(|of| of.month <= month);
        match paid {
            Some(of) => of.left.clone(),
            None => (self.months.first())
                .map(|first| first.left.plus(&first.capital))
                .unwrap_or_else(Amount::zero),
        }
    }

    /// The interest paid over the life of the loan.
    pub fn interest(&self) -> Amount {
        (self.months.iter()).fold(Amount::zero(), |sum, month| sum.plus(&month.interest))
    }
}

/// The payment of a loan before it is rounded.
fn payment_of(amount: &Amount, rate: &Ratio, months: u32) -> Amount {
    let months_as_ratio = Ratio::from(months);
    if rate.is_zero() {
        return (amount.divided_by(&months_as_ratio)).unwrap_or_else(|_| amount.clone());
    }
    // amount × r ÷ (1 - (1 + r)^-n) = amount × r × (1 + r)^n ÷ ((1 + r)^n - 1)
    let growth = Ratio::one().plus(rate);
    let compounded = (0..months).fold(Ratio::one(), |power, _| power.times(&growth));
    let factor = (rate.times(&compounded))
        .divided_by(&compounded.minus(&Ratio::one()))
        .unwrap_or_else(|_| Ratio::zero());
    amount.times(&factor)
}

/// An amount to the cent, half a cent away from zero.
fn to_the_cent(amount: &Amount) -> Amount {
    Amount::of_cents(amount.rounded_to_cents())
}

/// The amount, no less than zero and no more than the highest.
fn between_zero_and(amount: &Amount, highest: &Amount) -> Amount {
    if amount.sign() == Sign::Negative {
        return Amount::zero();
    }
    if amount.compare(highest) == Sign::Positive {
        return highest.clone();
    }
    amount.clone()
}

/// The start of the forecast (`Previsionnel-financement`, "Au départ"): what it needs, the
/// investments kept and the start of the charges, in cash and as a charge; what pays them, the
/// person's own contribution and the loans; and what is left on the account at the start. The
/// aids come in their months.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TheStart {
    /// The amounts kept of the investments.
    pub investments: Amount,
    /// The charges of the start, in cash only and as a charge of the first year.
    pub start: Amount,
    pub own_contribution: Amount,
    /// The amounts of the loans.
    pub loans: Amount,
    /// Each aid, in the order of the financing, with its month and its amount.
    pub aids: Vec<(FinancingId, Month, Amount)>,
}

impl TheStart {
    /// The start of a forecast, from its investments, its charges and its loans and aids.
    pub fn of(
        forecast: &Forecast,
        investments: &[Investment],
        charges: &[Charge],
        financing: &[Financing],
    ) -> Self {
        let added = |amounts: Vec<&Amount>| {
            (amounts.into_iter()).fold(Amount::zero(), |sum, amount| sum.plus(amount))
        };
        let start = (charges.iter())
            .filter_map(|charge| match charge.kind() {
                ChargeKind::Start { amount, .. } => Some(amount),
                _ => None,
            })
            .collect();
        let loans = (financing.iter())
            .filter(|financing| financing.kind().key() == FinancingKindKey::Loan)
            .map(Financing::amount)
            .collect();
        Self {
            investments: added(investments.iter().map(Investment::kept).collect()),
            start: added(start),
            own_contribution: forecast.own_contribution().clone(),
            loans: added(loans),
            aids: (financing.iter())
                .filter_map(|financing| match financing.kind() {
                    FinancingKind::Aid { amount, month } => {
                        Some((financing.id(), *month, amount.clone()))
                    }
                    FinancingKind::Loan { .. } => None,
                })
                .collect(),
        }
    }

    /// What the venue needs at the start: the investments and the start.
    pub fn needs(&self) -> Amount {
        self.investments.plus(&self.start)
    }

    /// What pays the start: the own contribution and the loans.
    pub fn resources(&self) -> Amount {
        self.own_contribution.plus(&self.loans)
    }

    /// What is left on the account at the start, below zero when the needs are more.
    pub fn left(&self) -> Amount {
        self.resources().minus(&self.needs())
    }
}
