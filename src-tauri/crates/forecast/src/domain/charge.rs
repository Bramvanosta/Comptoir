use comptoir_kernel::{Amount, Name, Ratio, Refusal, Sign};

use super::assumption::{AssumptionSource, Note};
use super::forecast::ForecastId;
use super::month::{MONTHS_IN_A_YEAR, Month};
use super::sale::SaleId;
use super::vat::{VAT_RATE_MESSAGE, default_vat_rate, is_a_vat_rate};

identifier!(
    /// The identifier of a charge of the forecast, made by the core when it is added (UUID v7).
    ChargeId
);

identifier!(
    /// The identifier of a dated change of a charge of each month, made by the core when it is
    /// added (UUID v7).
    ChargeChangeId
);

/// A whole, in percent.
const WHOLE_PERCENT: i64 = 100;

/// The message of a name another charge has.
pub const CHARGE_NAME_TAKEN_MESSAGE: &str = "another charge of the forecast has this name";

/// The message of an amount of a charge below zero.
pub const CHARGE_AMOUNT_MESSAGE: &str = "an amount of a charge is 0 € or more, such as 180 €";

/// The message of a low estimate above the high one.
pub const RANGE_MESSAGE: &str =
    "the low estimate of a charge is at most its high one, such as 120 € to 240 €";

/// The message of a rate of a share of sales below 0 % or above 100 %.
pub const SHARE_RATE_MESSAGE: &str =
    "the rate of a share of sales is from 0 % to 100 %, such as 1,75 %";

/// The message of a month of a charge of each year that is not one of the twelve.
pub const MONTH_OF_THE_YEAR_MESSAGE: &str =
    "a charge of each year is paid in a month from 1, January, to 12, December";

/// The message of a second dated change of a charge on one month.
pub const MONTH_ALREADY_CHANGED_MESSAGE: &str = "the charge has a change from this month already";

/// The message of a sale listed twice in a share of sales.
pub const SALE_TWICE_MESSAGE: &str = "a sale is listed once in a share of sales";

/// What a charge of each month or of each year is estimated at: a low and a high estimate found,
/// and the amount kept, which may lie outside them (decisions.md, "The forecast, redrawn from a
/// spreadsheet", choice 11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Estimate {
    pub low: Amount,
    pub kept: Amount,
    pub high: Amount,
}

impl Estimate {
    /// The same amount low, kept and high: an amount known.
    pub fn exactly(amount: Amount) -> Self {
        Self {
            low: amount.clone(),
            kept: amount.clone(),
            high: amount,
        }
    }

    /// Whether the amount kept lies below the low estimate or above the high one.
    pub fn is_outside_its_range(&self) -> bool {
        self.kept.compare(&self.low) == Sign::Negative
            || self.kept.compare(&self.high) == Sign::Positive
    }
}

/// Another amount of a charge of each month from a month on, a rent that rises (choice 5):
/// "dès janv. 2029".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatedChange {
    pub id: ChargeChangeId,
    pub from: Month,
    pub amount: Amount,
}

/// The sales a share of sales is taken on (choice 13).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SharedSales {
    /// Every sale of the forecast, those added later too: hygiene and upkeep.
    Every,
    /// The sales named, in their order: the card. A sale deleted since is no longer counted.
    Named(Vec<SaleId>),
}

/// A charge of the forecast by its kind (choices 5, 11 and 13), each kind with what it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChargeKind {
    /// Paid each month, its amount kept until a dated change, in the order of their months.
    EachMonth {
        estimate: Estimate,
        changes: Vec<DatedChange>,
    },
    /// Paid once a year in its month, 1 for January; a tax or not.
    EachYear {
        estimate: Estimate,
        month: u32,
        is_a_tax: bool,
    },
    /// A rate in percent, 1,75 for 1,75 %, of the turnover of the sales it is taken on.
    ShareOfSales { rate: Ratio, sales: SharedSales },
    /// Paid before the venue opens: a charge of the first year, or in cash only.
    Start { amount: Amount, is_a_charge: bool },
}

/// The kinds of a charge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ChargeKindKey {
    EachMonth,
    EachYear,
    ShareOfSales,
    Start,
}

impl ChargeKindKey {
    /// Every kind, in the order the charges are listed by.
    pub const ALL: [Self; 4] = [
        Self::EachMonth,
        Self::EachYear,
        Self::ShareOfSales,
        Self::Start,
    ];

    /// The key of the kind, as it travels and as the journal keeps it.
    pub fn key(self) -> &'static str {
        match self {
            Self::EachMonth => "each_month",
            Self::EachYear => "each_year",
            Self::ShareOfSales => "share_of_sales",
            Self::Start => "start",
        }
    }

    /// The kind of a key, none for a text that is not one.
    pub fn of_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.key() == key)
    }

    /// The fields of a charge of this kind beside those every charge has, in their order.
    pub fn fields(self) -> &'static [ChargeField] {
        match self {
            Self::EachMonth => &[
                ChargeField::Low,
                ChargeField::High,
                ChargeField::Kept,
                ChargeField::Changes,
            ],
            Self::EachYear => &[
                ChargeField::Low,
                ChargeField::High,
                ChargeField::Kept,
                ChargeField::Month,
                ChargeField::IsATax,
            ],
            Self::ShareOfSales => &[ChargeField::Rate, ChargeField::Sales],
            Self::Start => &[ChargeField::Amount, ChargeField::IsACharge],
        }
    }
}

impl ChargeKind {
    pub fn key(&self) -> ChargeKindKey {
        match self {
            Self::EachMonth { .. } => ChargeKindKey::EachMonth,
            Self::EachYear { .. } => ChargeKindKey::EachYear,
            Self::ShareOfSales { .. } => ChargeKindKey::ShareOfSales,
            Self::Start { .. } => ChargeKindKey::Start,
        }
    }
}

/// The fields of a charge, as the journal names them and a refusal names the one it is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChargeField {
    ForecastId,
    Name,
    Kind,
    Source,
    Note,
    /// The rate of VAT the charge carries, at a venue subject to VAT.
    VatRate,
    Low,
    High,
    Kept,
    Changes,
    Month,
    IsATax,
    Rate,
    Sales,
    Amount,
    IsACharge,
}

impl ChargeField {
    /// The fields every charge has, in their order.
    pub const COMMON: [Self; 6] = [
        Self::ForecastId,
        Self::Name,
        Self::Kind,
        Self::Source,
        Self::Note,
        Self::VatRate,
    ];

    /// Every field of a charge, the order of the journal's names.
    pub const ALL: [Self; 16] = [
        Self::ForecastId,
        Self::Name,
        Self::Kind,
        Self::Source,
        Self::Note,
        Self::VatRate,
        Self::Low,
        Self::High,
        Self::Kept,
        Self::Changes,
        Self::Month,
        Self::IsATax,
        Self::Rate,
        Self::Sales,
        Self::Amount,
        Self::IsACharge,
    ];

    /// The fields of a charge of a kind: those every charge has, then those of its kind.
    pub fn of_the_kind(kind: ChargeKindKey) -> Vec<Self> {
        let mut fields = Self::COMMON.to_vec();
        fields.extend_from_slice(kind.fields());
        fields
    }
}

/// Why a charge is refused, by its rules or by those of its use cases.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChargeOutcome {
    /// `invalid_name`: the name of the charge is not a name.
    InvalidName,
    /// `invalid_note`: the note is not one (`Note::parse`).
    InvalidNote,
    /// `invalid_vat_rate`: the rate of VAT is below zero, or 100 % or more.
    InvalidVatRate,
    /// `invalid_amount`: an amount below zero, on its field.
    InvalidAmount(ChargeField),
    /// `invalid_range`: the low estimate is above the high one.
    InvalidRange,
    /// `invalid_rate`: the rate of a share of sales is below 0 % or above 100 %.
    InvalidRate,
    /// `invalid_month`: the month of a charge of each year is not one from 1 to 12.
    InvalidMonth,
    /// `month_already_changed`: the charge has a dated change from that month already.
    MonthAlreadyChanged,
    /// `sale_listed_twice`: a sale is listed twice in a share of sales.
    SaleListedTwice,
    /// `name_taken`: another charge of the forecast has the name, whatever the case of its
    /// letters.
    NameTaken,
    /// `no_forecast`: the station has not started its forecast.
    NoForecast,
    /// `unknown_charge`: no charge of the forecast has the identifier.
    UnknownCharge,
    /// `unknown_sale`: a share of sales names a sale none has.
    UnknownSale,
    /// `unknown_change`: the charge has no dated change of the identifier.
    UnknownChange,
    /// `not_a_charge_of_each_month`: a dated change is given to a charge of another kind.
    NotAChargeOfEachMonth,
}

/// What a charge is defined with, as it is kept, its name and its note as typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChargeDescription {
    pub id: ChargeId,
    pub forecast_id: ForecastId,
    pub name: String,
    pub kind: ChargeKind,
    pub source: AssumptionSource,
    pub note: Option<String>,
    /// In percent, 20 for 20 %.
    pub vat_rate: Ratio,
}

/// A charge of the forecast (glossary, "Charge of each month", "Charge of each year", "Share of
/// sales", "Start"): its name, unique in the forecast whatever the case of its letters, its kind,
/// its source, its note and the rate of VAT it carries, which counts at a venue subject to VAT. The forecast keeps its own charges, of a venue that may not be open
/// yet (decisions.md, "The choices of the tickets of M4", 7). Never changed: a change gives
/// another charge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Charge {
    id: ChargeId,
    forecast_id: ForecastId,
    name: Name,
    kind: ChargeKind,
    source: AssumptionSource,
    note: Option<Note>,
    vat_rate: Ratio,
}

impl Charge {
    /// The charge a description defines, its name and its note made what they keep and its dated
    /// changes put in the order of their months, or the refusal of its first field that is not
    /// one: the name, the note, the rate of VAT, then the fields of its kind in their order.
    /// Whether the sales of a
    /// share are some of the forecast and its name free, its use cases read.
    pub fn define(description: ChargeDescription) -> Result<Self, Refusal<ChargeOutcome>> {
        let name = Name::parse(&description.name, "the name of a charge")
            .map_err(|refused| refusal(ChargeOutcome::InvalidName, refused.message))?;
        let note = Note::parse(description.note.as_deref())
            .map_err(|refused| refusal(ChargeOutcome::InvalidNote, refused.message))?;
        if !is_a_vat_rate(&description.vat_rate) {
            return Err(refusal(ChargeOutcome::InvalidVatRate, VAT_RATE_MESSAGE));
        }
        let kind = defined_kind(description.kind)?;
        Ok(Self {
            id: description.id,
            forecast_id: description.forecast_id,
            name,
            kind,
            source: description.source,
            note,
            vat_rate: description.vat_rate,
        })
    }

    /// What the charge is defined with.
    pub fn description(&self) -> ChargeDescription {
        ChargeDescription {
            id: self.id,
            forecast_id: self.forecast_id,
            name: self.name.value().to_string(),
            kind: self.kind.clone(),
            source: self.source,
            note: self.note.as_ref().map(|note| note.value().to_string()),
            vat_rate: self.vat_rate.clone(),
        }
    }

    pub fn id(&self) -> ChargeId {
        self.id
    }

    /// The rate of VAT the charge carries, in percent.
    pub fn vat_rate(&self) -> &Ratio {
        &self.vat_rate
    }

    pub fn forecast_id(&self) -> ForecastId {
        self.forecast_id
    }

    pub fn name(&self) -> &Name {
        &self.name
    }

    pub fn kind(&self) -> &ChargeKind {
        &self.kind
    }

    pub fn source(&self) -> AssumptionSource {
        self.source
    }

    pub fn note(&self) -> Option<&Note> {
        self.note.as_ref()
    }

    /// The estimate of a charge of each month or of each year; none for the other kinds.
    pub fn estimate(&self) -> Option<&Estimate> {
        match &self.kind {
            ChargeKind::EachMonth { estimate, .. } | ChargeKind::EachYear { estimate, .. } => {
                Some(estimate)
            }
            ChargeKind::ShareOfSales { .. } | ChargeKind::Start { .. } => None,
        }
    }

    /// Whether the amount kept lies outside the low and the high estimates: kept all the same, and
    /// said.
    pub fn is_outside_its_range(&self) -> bool {
        self.estimate().is_some_and(Estimate::is_outside_its_range)
    }

    /// The dated changes of a charge of each month, in the order of their months; none for the
    /// other kinds.
    pub fn changes(&self) -> &[DatedChange] {
        match &self.kind {
            ChargeKind::EachMonth { changes, .. } => changes,
            _ => &[],
        }
    }

    /// What a charge of each month counts in a month: the amount of its latest change from that
    /// month or before, else the amount kept; none for the other kinds.
    pub fn amount_in(&self, month: Month) -> Option<Amount> {
        let ChargeKind::EachMonth { estimate, changes } = &self.kind else {
            return None;
        };
        let latest = (changes.iter().rev()).find(|change| change.from <= month);
        Some(latest.map_or_else(|| estimate.kept.clone(), |change| change.amount.clone()))
    }

    /// What a share of sales takes of the sales of a period, each given with its turnover: its
    /// rate of those it is taken on, a sale it names that is not given counting for nothing; none
    /// for the other kinds.
    pub fn share_of(&self, sales: &[(SaleId, Amount)]) -> Option<Amount> {
        let ChargeKind::ShareOfSales { rate, sales: on } = &self.kind else {
            return None;
        };
        let counted = |sale: &SaleId| match on {
            SharedSales::Every => true,
            SharedSales::Named(named) => named.contains(sale),
        };
        let turnover = (sales.iter())
            .filter(|(sale, _)| counted(sale))
            .fold(Amount::zero(), |total, (_, turnover)| total.plus(turnover));
        Some(turnover.times(&rate.times(&Ratio::of(1, WHOLE_PERCENT))))
    }

    /// This charge with one more dated change, refused `not_a_charge_of_each_month` for a charge of
    /// another kind, `month_already_changed` when it has one from that month, and an amount below
    /// zero.
    pub fn with_change(&self, change: DatedChange) -> Result<Self, Refusal<ChargeOutcome>> {
        let ChargeKind::EachMonth { estimate, changes } = &self.kind else {
            return Err(not_of_each_month());
        };
        let mut changes = changes.clone();
        changes.push(change);
        self.redefined(ChargeDescription {
            kind: ChargeKind::EachMonth {
                estimate: estimate.clone(),
                changes,
            },
            ..self.description()
        })
    }

    /// This charge without one of its dated changes, refused `not_a_charge_of_each_month` for a
    /// charge of another kind and `unknown_change` for a change it does not have.
    pub fn without_change(&self, id: ChargeChangeId) -> Result<Self, Refusal<ChargeOutcome>> {
        let ChargeKind::EachMonth { estimate, changes } = &self.kind else {
            return Err(not_of_each_month());
        };
        if !changes.iter().any(|change| change.id == id) {
            return Err(refusal(
                ChargeOutcome::UnknownChange,
                UNKNOWN_CHANGE_MESSAGE,
            ));
        }
        let changes = (changes.iter())
            .filter(|change| change.id != id)
            .cloned()
            .collect();
        self.redefined(ChargeDescription {
            kind: ChargeKind::EachMonth {
                estimate: estimate.clone(),
                changes,
            },
            ..self.description()
        })
    }

    /// This charge with another description of the same identifier and forecast, refused as a
    /// definition is.
    pub fn redefined(
        &self,
        description: ChargeDescription,
    ) -> Result<Self, Refusal<ChargeOutcome>> {
        Self::define(ChargeDescription {
            id: self.id,
            forecast_id: self.forecast_id,
            ..description
        })
    }

    /// This charge in a forecast.
    pub(crate) fn in_the_forecast(self, forecast_id: ForecastId) -> Self {
        Self {
            forecast_id,
            ..self
        }
    }

    /// The fields whose value differs from another charge's, in the order of the fields of both
    /// kinds, those every charge has first.
    pub fn fields_that_differ(&self, other: &Self) -> Vec<ChargeField> {
        let mut fields = ChargeField::of_the_kind(self.kind.key());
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

    fn has_same(&self, field: ChargeField, other: &Self) -> bool {
        match field {
            ChargeField::ForecastId => self.forecast_id == other.forecast_id,
            ChargeField::Name => self.name.value() == other.name.value(),
            ChargeField::Kind => self.kind.key() == other.kind.key(),
            ChargeField::Source => self.source == other.source,
            ChargeField::Note => self.note == other.note,
            ChargeField::VatRate => self.vat_rate == other.vat_rate,
            _ => kind_field(&self.kind, field) == kind_field(&other.kind, field),
        }
    }
}

/// The message of a dated change a charge does not have.
pub const UNKNOWN_CHANGE_MESSAGE: &str = "the charge has no dated change of this identifier";

/// The message of a dated change given to a charge that is not one of each month.
pub const NOT_OF_EACH_MONTH_MESSAGE: &str = "only a charge of each month has dated changes";

fn not_of_each_month() -> Refusal<ChargeOutcome> {
    refusal(
        ChargeOutcome::NotAChargeOfEachMonth,
        NOT_OF_EACH_MONTH_MESSAGE,
    )
}

/// What a field of a kind holds, to tell whether two kinds differ on it; none for a field of
/// another kind.
#[derive(Debug, PartialEq)]
enum KindValue<'a> {
    Amount(&'a Amount),
    Changes(&'a [DatedChange]),
    Month(u32),
    Flag(bool),
    Rate(&'a Ratio),
    Sales(&'a SharedSales),
}

fn of_the_estimate(estimate: &Estimate, field: ChargeField) -> Option<&Amount> {
    match field {
        ChargeField::Low => Some(&estimate.low),
        ChargeField::High => Some(&estimate.high),
        ChargeField::Kept => Some(&estimate.kept),
        _ => None,
    }
}

fn kind_field(kind: &ChargeKind, field: ChargeField) -> Option<KindValue<'_>> {
    match (kind, field) {
        (
            ChargeKind::EachMonth { estimate, .. } | ChargeKind::EachYear { estimate, .. },
            ChargeField::Low | ChargeField::High | ChargeField::Kept,
        ) => of_the_estimate(estimate, field).map(KindValue::Amount),
        (ChargeKind::EachMonth { changes, .. }, ChargeField::Changes) => {
            Some(KindValue::Changes(changes))
        }
        (ChargeKind::EachYear { month, .. }, ChargeField::Month) => Some(KindValue::Month(*month)),
        (ChargeKind::EachYear { is_a_tax, .. }, ChargeField::IsATax) => {
            Some(KindValue::Flag(*is_a_tax))
        }
        (ChargeKind::ShareOfSales { rate, .. }, ChargeField::Rate) => Some(KindValue::Rate(rate)),
        (ChargeKind::ShareOfSales { sales, .. }, ChargeField::Sales) => {
            Some(KindValue::Sales(sales))
        }
        (ChargeKind::Start { amount, .. }, ChargeField::Amount) => Some(KindValue::Amount(amount)),
        (ChargeKind::Start { is_a_charge, .. }, ChargeField::IsACharge) => {
            Some(KindValue::Flag(*is_a_charge))
        }
        _ => None,
    }
}

fn refusal(outcome: ChargeOutcome, message: impl Into<String>) -> Refusal<ChargeOutcome> {
    Refusal {
        outcome,
        message: message.into(),
    }
}

/// An amount of zero or more, refused `invalid_amount` on its field otherwise.
fn counted(amount: &Amount, field: ChargeField) -> Result<(), Refusal<ChargeOutcome>> {
    if amount.sign() == Sign::Negative {
        return Err(refusal(
            ChargeOutcome::InvalidAmount(field),
            CHARGE_AMOUNT_MESSAGE,
        ));
    }
    Ok(())
}

/// An estimate of amounts of zero or more, its low at most its high; the amount kept may lie
/// outside them.
fn estimated(estimate: &Estimate) -> Result<(), Refusal<ChargeOutcome>> {
    counted(&estimate.low, ChargeField::Low)?;
    counted(&estimate.high, ChargeField::High)?;
    counted(&estimate.kept, ChargeField::Kept)?;
    if estimate.low.compare(&estimate.high) == Sign::Positive {
        return Err(refusal(ChargeOutcome::InvalidRange, RANGE_MESSAGE));
    }
    Ok(())
}

/// The kind, its dated changes in the order of their months, or the refusal of its first field
/// that is not one.
fn defined_kind(kind: ChargeKind) -> Result<ChargeKind, Refusal<ChargeOutcome>> {
    match kind {
        ChargeKind::EachMonth {
            estimate,
            mut changes,
        } => {
            estimated(&estimate)?;
            for change in &changes {
                counted(&change.amount, ChargeField::Changes)?;
            }
            changes.sort_by_key(|change| change.from);
            if changes.windows(2).any(|two| two[0].from == two[1].from) {
                return Err(refusal(
                    ChargeOutcome::MonthAlreadyChanged,
                    MONTH_ALREADY_CHANGED_MESSAGE,
                ));
            }
            Ok(ChargeKind::EachMonth { estimate, changes })
        }
        ChargeKind::EachYear {
            estimate,
            month,
            is_a_tax,
        } => {
            estimated(&estimate)?;
            let months = 1..=u32::try_from(MONTHS_IN_A_YEAR).unwrap_or(u32::MAX);
            if !months.contains(&month) {
                return Err(refusal(
                    ChargeOutcome::InvalidMonth,
                    MONTH_OF_THE_YEAR_MESSAGE,
                ));
            }
            Ok(ChargeKind::EachYear {
                estimate,
                month,
                is_a_tax,
            })
        }
        ChargeKind::ShareOfSales { rate, sales } => {
            let is_a_rate = rate.sign() != Sign::Negative
                && rate.compare(&Ratio::from(WHOLE_PERCENT)) != Sign::Positive;
            if !is_a_rate {
                return Err(refusal(ChargeOutcome::InvalidRate, SHARE_RATE_MESSAGE));
            }
            if let SharedSales::Named(named) = &sales
                && (1..named.len()).any(|at| named[..at].contains(&named[at]))
            {
                return Err(refusal(ChargeOutcome::SaleListedTwice, SALE_TWICE_MESSAGE));
            }
            Ok(ChargeKind::ShareOfSales { rate, sales })
        }
        ChargeKind::Start {
            amount,
            is_a_charge,
        } => {
            counted(&amount, ChargeField::Amount)?;
            Ok(ChargeKind::Start {
                amount,
                is_a_charge,
            })
        }
    }
}

/// A fixed charge of the venue as the forecast reads it (CPT-12.1): its name and what it counts
/// for a month on a day, a yearly amount a twelfth.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VenueFixedCharge {
    pub name: String,
    pub per_month: Amount,
}

impl Charge {
    /// The charge of each month a forecast started proposes for a fixed charge of the venue
    /// (decisions.md, "The choices of the tickets of M4", 7): its name, what it counts for a month
    /// on the first day of the forecast as its low, kept and high amounts, no change, estimated,
    /// without a note, at the rate of VAT of a charge by default. Refused as a definition is, a
    /// name that is not one.
    pub fn proposed(
        id: ChargeId,
        forecast_id: ForecastId,
        fixed: &VenueFixedCharge,
    ) -> Result<Self, Refusal<ChargeOutcome>> {
        Self::define(ChargeDescription {
            id,
            forecast_id,
            name: fixed.name.clone(),
            kind: ChargeKind::EachMonth {
                estimate: Estimate::exactly(fixed.per_month.clone()),
                changes: Vec::new(),
            },
            source: AssumptionSource::Estimated,
            note: None,
            vat_rate: default_vat_rate(),
        })
    }
}
