use comptoir_kernel::{Amount, Name, Ratio, Refusal, Sign};

use super::assumption::{AssumptionSource, Note};
use super::charge::Estimate;
use super::charges_of_the_years::MONTHS_IN_THE_YEARS;
use super::forecast::ForecastId;
use super::month::{MONTHS_IN_A_YEAR, Month};
use super::vat::{VAT_RATE_MESSAGE, is_a_vat_rate};

identifier!(
    /// The identifier of an investment of the forecast, made by the core when it is added (UUID
    /// v7).
    InvestmentId
);

/// The message of a name another investment has.
pub const INVESTMENT_NAME_TAKEN_MESSAGE: &str = "another investment of the forecast has this name";

/// The message of an amount of an investment below zero.
pub const INVESTMENT_AMOUNT_MESSAGE: &str =
    "an amount of an investment is 0 € or more, such as 2 400 €";

/// The message of a low estimate of an investment above its high one.
pub const INVESTMENT_RANGE_MESSAGE: &str =
    "the low estimate of an investment is at most its high one, such as 1 500 € to 4 500 €";

/// The message of a depreciation period of no year.
pub const DEPRECIATION_MESSAGE: &str =
    "an investment is depreciated over one year or more, such as 5 years, or not at all";

/// The fields of an investment, as the journal names them and a refusal names the one it is
/// about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InvestmentField {
    ForecastId,
    Name,
    Category,
    Low,
    High,
    Kept,
    Source,
    Note,
    DepreciationYears,
    /// The rate of VAT the investment carries, at a venue subject to VAT.
    VatRate,
}

impl InvestmentField {
    /// Every field of an investment, in their order.
    pub const ALL: [Self; 10] = [
        Self::ForecastId,
        Self::Name,
        Self::Category,
        Self::Low,
        Self::High,
        Self::Kept,
        Self::Source,
        Self::Note,
        Self::DepreciationYears,
        Self::VatRate,
    ];
}

/// Why an investment is refused, by its rules or by those of its use cases.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InvestmentOutcome {
    /// `invalid_name`: the name of the investment is not a name.
    InvalidName,
    /// `invalid_category`: the category is not a name.
    InvalidCategory,
    /// `invalid_amount`: an amount below zero, on its field.
    InvalidAmount(InvestmentField),
    /// `invalid_range`: the low estimate is above the high one.
    InvalidRange,
    /// `invalid_note`: the note is not one (`Note::parse`).
    InvalidNote,
    /// `invalid_depreciation`: the depreciation period is of no year.
    InvalidDepreciation,
    /// `invalid_vat_rate`: the rate of VAT is below zero, or 100 % or more.
    InvalidVatRate,
    /// `name_taken`: another investment of the forecast has the name, whatever the case of its
    /// letters.
    NameTaken,
    /// `no_forecast`: the station has not started its forecast.
    NoForecast,
    /// `unknown_investment`: no investment of the forecast has the identifier.
    UnknownInvestment,
}

/// What an investment is defined with, as it is kept, its name, its category and its note as
/// typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvestmentDescription {
    pub id: InvestmentId,
    pub forecast_id: ForecastId,
    pub name: String,
    pub category: String,
    pub estimate: Estimate,
    pub source: AssumptionSource,
    pub note: Option<String>,
    /// The years it is depreciated over; none for an investment not depreciated.
    pub depreciation_years: Option<u32>,
    /// In percent, 20 for 20 %.
    pub vat_rate: Ratio,
}

/// What the venue buys to start (glossary, "Investment"; decisions.md, "The forecast, redrawn
/// from a spreadsheet", choice 4): its name, unique among the investments whatever the case of its
/// letters, its category, a low and a high estimate and the amount kept, which may lie outside
/// them, its source, its note, the years it is depreciated over, none for an investment not
/// depreciated, and the rate of VAT it carries, which counts at a venue subject to VAT. Its depreciation counts in the result, never in the cash plan. Never changed: a
/// change gives another investment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Investment {
    id: InvestmentId,
    forecast_id: ForecastId,
    name: Name,
    category: Name,
    estimate: Estimate,
    source: AssumptionSource,
    note: Option<Note>,
    depreciation_years: Option<u32>,
    vat_rate: Ratio,
}

impl Investment {
    /// The investment a description defines, its name, its category and its note made what they
    /// keep, or the refusal of its first field that is not one, in the order of
    /// `InvestmentField::ALL`. Whether its name is free, its use cases read.
    pub fn define(description: InvestmentDescription) -> Result<Self, Refusal<InvestmentOutcome>> {
        let name = Name::parse(&description.name, "the name of an investment")
            .map_err(|refused| refusal(InvestmentOutcome::InvalidName, refused.message))?;
        let category = Name::parse(&description.category, "the category of an investment")
            .map_err(|refused| refusal(InvestmentOutcome::InvalidCategory, refused.message))?;
        let estimate = &description.estimate;
        for (amount, field) in [
            (&estimate.low, InvestmentField::Low),
            (&estimate.high, InvestmentField::High),
            (&estimate.kept, InvestmentField::Kept),
        ] {
            if amount.sign() == Sign::Negative {
                let outcome = InvestmentOutcome::InvalidAmount(field);
                return Err(refusal(outcome, INVESTMENT_AMOUNT_MESSAGE));
            }
        }
        if estimate.low.compare(&estimate.high) == Sign::Positive {
            let outcome = InvestmentOutcome::InvalidRange;
            return Err(refusal(outcome, INVESTMENT_RANGE_MESSAGE));
        }
        let note = Note::parse(description.note.as_deref())
            .map_err(|refused| refusal(InvestmentOutcome::InvalidNote, refused.message))?;
        if description.depreciation_years == Some(0) {
            let outcome = InvestmentOutcome::InvalidDepreciation;
            return Err(refusal(outcome, DEPRECIATION_MESSAGE));
        }
        if !is_a_vat_rate(&description.vat_rate) {
            let outcome = InvestmentOutcome::InvalidVatRate;
            return Err(refusal(outcome, VAT_RATE_MESSAGE));
        }
        Ok(Self {
            id: description.id,
            forecast_id: description.forecast_id,
            name,
            category,
            estimate: description.estimate,
            source: description.source,
            note,
            depreciation_years: description.depreciation_years,
            vat_rate: description.vat_rate,
        })
    }

    /// What the investment is defined with.
    pub fn description(&self) -> InvestmentDescription {
        InvestmentDescription {
            id: self.id,
            forecast_id: self.forecast_id,
            name: self.name.value().to_string(),
            category: self.category.value().to_string(),
            estimate: self.estimate.clone(),
            source: self.source,
            note: self.note.as_ref().map(|note| note.value().to_string()),
            depreciation_years: self.depreciation_years,
            vat_rate: self.vat_rate.clone(),
        }
    }

    pub fn id(&self) -> InvestmentId {
        self.id
    }

    pub fn forecast_id(&self) -> ForecastId {
        self.forecast_id
    }

    pub fn name(&self) -> &Name {
        &self.name
    }

    pub fn category(&self) -> &Name {
        &self.category
    }

    pub fn estimate(&self) -> &Estimate {
        &self.estimate
    }

    /// The amount kept, what the venue pays and what is depreciated.
    pub fn kept(&self) -> &Amount {
        &self.estimate.kept
    }

    /// Whether the amount kept lies outside the low and the high estimates: kept all the same, and
    /// said.
    pub fn is_outside_its_range(&self) -> bool {
        self.estimate.is_outside_its_range()
    }

    pub fn source(&self) -> AssumptionSource {
        self.source
    }

    pub fn note(&self) -> Option<&Note> {
        self.note.as_ref()
    }

    /// The rate of VAT the investment carries, in percent.
    pub fn vat_rate(&self) -> &Ratio {
        &self.vat_rate
    }

    /// The years it is depreciated over, none for an investment not depreciated.
    pub fn depreciation_years(&self) -> Option<u32> {
        self.depreciation_years
    }

    /// What the investment depreciates in a year: the amount kept over its years; nothing for an
    /// investment not depreciated. 2 400 € over 5 years is 480 € a year.
    pub fn depreciation_of_a_year(&self) -> Amount {
        match self.depreciation_years {
            Some(years) => (self.kept())
                .divided_by(&Ratio::from(years))
                .unwrap_or_else(|_| Amount::zero()),
            None => Amount::zero(),
        }
    }

    /// What the investment depreciates in the month at a place from the first month of the
    /// forecast, from 0: a twelfth of a year's, each month of its years from the first month, and
    /// nothing once they are over.
    pub fn depreciation_at(&self, place: usize) -> Amount {
        let Some(years) = self.depreciation_years else {
            return Amount::zero();
        };
        let months = usize::try_from(years)
            .map_or(usize::MAX, |years| years.saturating_mul(MONTHS_IN_A_YEAR));
        if place >= months {
            return Amount::zero();
        }
        (self.depreciation_of_a_year())
            .divided_by(&Ratio::from(MONTHS_IN_A_YEAR))
            .unwrap_or_else(|_| Amount::zero())
    }

    /// This investment with another description of the same identifier and forecast, refused as a
    /// definition is.
    pub fn redefined(
        &self,
        description: InvestmentDescription,
    ) -> Result<Self, Refusal<InvestmentOutcome>> {
        Self::define(InvestmentDescription {
            id: self.id,
            forecast_id: self.forecast_id,
            ..description
        })
    }

    /// This investment in a forecast.
    pub(crate) fn in_the_forecast(self, forecast_id: ForecastId) -> Self {
        Self {
            forecast_id,
            ..self
        }
    }

    /// This investment in the category of another written as the other writes it: the category
    /// of one already used, whatever the case of its letters, is that one.
    pub(crate) fn in_the_category_of(self, used: &Name) -> Self {
        Self {
            category: used.clone(),
            ..self
        }
    }

    /// The fields whose value differs from another investment's, in their order.
    pub fn fields_that_differ(&self, other: &Self) -> Vec<InvestmentField> {
        InvestmentField::ALL
            .into_iter()
            .filter(|&field| !self.has_same(field, other))
            .collect()
    }

    fn has_same(&self, field: InvestmentField, other: &Self) -> bool {
        match field {
            InvestmentField::ForecastId => self.forecast_id == other.forecast_id,
            InvestmentField::Name => self.name.value() == other.name.value(),
            InvestmentField::Category => self.category.value() == other.category.value(),
            InvestmentField::Low => self.estimate.low == other.estimate.low,
            InvestmentField::High => self.estimate.high == other.estimate.high,
            InvestmentField::Kept => self.estimate.kept == other.estimate.kept,
            InvestmentField::Source => self.source == other.source,
            InvestmentField::Note => self.note == other.note,
            InvestmentField::DepreciationYears => {
                self.depreciation_years == other.depreciation_years
            }
            InvestmentField::VatRate => self.vat_rate == other.vat_rate,
        }
    }
}

fn refusal(outcome: InvestmentOutcome, message: impl Into<String>) -> Refusal<InvestmentOutcome> {
    Refusal {
        outcome,
        message: message.into(),
    }
}

/// The investments listed by category: the categories in the order the first investment of each
/// was added, and each category's investments in the order they were added.
pub fn by_category(investments: Vec<Investment>) -> Vec<Investment> {
    let mut categories: Vec<Name> = Vec::new();
    for investment in &investments {
        if !categories.contains(investment.category()) {
            categories.push(investment.category().clone());
        }
    }
    let mut listed = investments;
    listed.sort_by_key(|investment| {
        (categories.iter()).position(|category| category == investment.category())
    });
    listed
}

/// An investment's depreciation each month of the three years from the first month.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DepreciationOfTheYears {
    pub investment: InvestmentId,
    /// The thirty-six months from the first month, each with what it depreciates, exact.
    pub months: Vec<(Month, Amount)>,
}

impl DepreciationOfTheYears {
    /// The depreciation of each investment, in their order, each month of the three years from
    /// the first month.
    pub fn of(first_month: Month, investments: &[Investment]) -> Vec<Self> {
        let months: Vec<Month> = (0..MONTHS_IN_THE_YEARS)
            .filter_map(|months| first_month.after(months))
            .collect();
        (investments.iter())
            .map(|investment| Self {
                investment: investment.id(),
                months: (months.iter().enumerate())
                    .map(|(place, &month)| (month, investment.depreciation_at(place)))
                    .collect(),
            })
            .collect()
    }

    /// What it depreciates over a year, from 0 for the first.
    pub fn year(&self, year: usize) -> Amount {
        let of_the_year = self.months.iter().skip(year * MONTHS_IN_A_YEAR);
        (of_the_year.take(MONTHS_IN_A_YEAR)).fold(Amount::zero(), |sum, (_, a)| sum.plus(a))
    }
}
