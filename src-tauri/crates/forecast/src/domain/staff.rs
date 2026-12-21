use comptoir_kernel::{Amount, MAXIMUM_NAME_LENGTH, Name, Ratio, Refusal, Sign, optional_line_of};

use super::assumption::{AssumptionSource, Note};
use super::forecast::ForecastId;
use super::month::MONTHS_IN_A_YEAR;
use super::sale::OfTheMonths;

identifier!(
    /// The identifier of a person of the staff, made by the core when they are added (UUID v7).
    StaffMemberId
);

/// The message of a name another person of the staff has.
pub const STAFF_NAME_TAKEN_MESSAGE: &str = "another person of the staff has this name";

/// The message of an hourly cost or hours below zero.
pub const STAFF_AMOUNT_MESSAGE: &str = "the hourly cost and the hours of a person of the staff are 0 or more, such as 17,50 € and 65 h";

/// The fields of a person of the staff, as the journal names them and a refusal names the one it
/// is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StaffField {
    ForecastId,
    Name,
    Description,
    HourlyCost,
    Hours,
    Source,
    Note,
}

impl StaffField {
    /// Every field of a person of the staff, in their order.
    pub const ALL: [Self; 7] = [
        Self::ForecastId,
        Self::Name,
        Self::Description,
        Self::HourlyCost,
        Self::Hours,
        Self::Source,
        Self::Note,
    ];
}

/// Why a person of the staff is refused, by their rules or by those of their use cases.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StaffOutcome {
    /// `invalid_name`: the name is not a name.
    InvalidName,
    /// `invalid_description`: the description is not one line, or is longer than a name.
    InvalidDescription,
    /// `invalid_note`: the note is not one (`Note::parse`).
    InvalidNote,
    /// `invalid_amount`: the hourly cost or the hours of a month are below zero, on its field.
    InvalidAmount(StaffField),
    /// `name_taken`: another person of the staff has the name, whatever the case of its letters.
    NameTaken,
    /// `no_forecast`: the station has not started its forecast.
    NoForecast,
    /// `unknown_staff_member`: no person of the staff has the identifier.
    UnknownStaffMember,
}

/// What a person of the staff is defined with, as it is kept, the name, the description and the
/// note as typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaffMemberDescription {
    pub id: StaffMemberId,
    pub forecast_id: ForecastId,
    pub name: String,
    pub description: Option<String>,
    /// With its contributions.
    pub hourly_cost: Amount,
    /// The hours of each month of the first year, from its first month.
    pub hours: OfTheMonths,
    pub source: AssumptionSource,
    pub note: Option<String>,
}

/// A person of the staff paid by the hour (glossary, "Staff"; decisions.md, "The forecast, redrawn
/// from a spreadsheet", choice 12): a name, unique among the staff whatever the case of its
/// letters, a description of one line, an hourly cost with its contributions and the hours of
/// each month of the first year, which years 2 and 3 keep; a line of their own in the result and
/// the cash plan. The helper of a gathering is its sale's. Never changed: a change gives another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaffMember {
    id: StaffMemberId,
    forecast_id: ForecastId,
    name: Name,
    description: Option<String>,
    hourly_cost: Amount,
    hours: OfTheMonths,
    source: AssumptionSource,
    note: Option<Note>,
}

impl StaffMember {
    /// The person a description defines, the name, the description and the note made what they
    /// keep, or the refusal of the first field that is not one, in the order of `StaffField::ALL`.
    pub fn define(description: StaffMemberDescription) -> Result<Self, Refusal<StaffOutcome>> {
        let name = Name::parse(&description.name, "the name of a person of the staff")
            .map_err(|refused| refusal(StaffOutcome::InvalidName, refused.message))?;
        let described = optional_line_of(description.description.as_deref(), MAXIMUM_NAME_LENGTH)
            .map_err(|said| {
            let message = format!("the description of a person of the staff {said}");
            refusal(StaffOutcome::InvalidDescription, message)
        })?;
        if description.hourly_cost.sign() == Sign::Negative {
            return Err(invalid_amount(StaffField::HourlyCost));
        }
        if description.hours.iter().any(|h| h.sign() == Sign::Negative) {
            return Err(invalid_amount(StaffField::Hours));
        }
        let note = Note::parse(description.note.as_deref())
            .map_err(|refused| refusal(StaffOutcome::InvalidNote, refused.message))?;
        Ok(Self {
            id: description.id,
            forecast_id: description.forecast_id,
            name,
            description: described,
            hourly_cost: description.hourly_cost,
            hours: description.hours,
            source: description.source,
            note,
        })
    }

    /// What the person is defined with.
    pub fn description(&self) -> StaffMemberDescription {
        StaffMemberDescription {
            id: self.id,
            forecast_id: self.forecast_id,
            name: self.name.value().to_string(),
            description: self.description.clone(),
            hourly_cost: self.hourly_cost.clone(),
            hours: self.hours.clone(),
            source: self.source,
            note: self.note.as_ref().map(|note| note.value().to_string()),
        }
    }

    pub fn id(&self) -> StaffMemberId {
        self.id
    }

    pub fn forecast_id(&self) -> ForecastId {
        self.forecast_id
    }

    pub fn name(&self) -> &Name {
        &self.name
    }

    /// One line, none when the person gives none.
    pub fn about(&self) -> Option<&str> {
        self.description.as_deref()
    }

    pub fn hourly_cost(&self) -> &Amount {
        &self.hourly_cost
    }

    /// The hours of each month of the first year, from its first month.
    pub fn hours(&self) -> &OfTheMonths {
        &self.hours
    }

    pub fn source(&self) -> AssumptionSource {
        self.source
    }

    pub fn note(&self) -> Option<&Note> {
        self.note.as_ref()
    }

    /// The hours of the month at a place from the first month of the forecast, from 0: those of
    /// the same month of the first year, years 2 and 3 keeping the staff.
    pub fn hours_at(&self, place: usize) -> &Ratio {
        &self.hours[place % MONTHS_IN_A_YEAR]
    }

    /// What the person costs in the month at a place from the first month: its hours at the
    /// hourly cost.
    pub fn cost_at(&self, place: usize) -> Amount {
        self.hourly_cost.times(self.hours_at(place))
    }

    /// The hours of the first year.
    pub fn hours_of_the_year(&self) -> Ratio {
        (self.hours.iter()).fold(Ratio::zero(), |total, hours| total.plus(hours))
    }

    /// What the person costs over a year: the hours of the year at the hourly cost.
    pub fn cost_of_the_year(&self) -> Amount {
        self.hourly_cost.times(&self.hours_of_the_year())
    }

    /// This person with another description of the same identifier and forecast, refused as a
    /// definition is.
    pub fn redefined(
        &self,
        description: StaffMemberDescription,
    ) -> Result<Self, Refusal<StaffOutcome>> {
        Self::define(StaffMemberDescription {
            id: self.id,
            forecast_id: self.forecast_id,
            ..description
        })
    }

    /// This person in a forecast.
    pub(crate) fn in_the_forecast(self, forecast_id: ForecastId) -> Self {
        Self {
            forecast_id,
            ..self
        }
    }

    /// The fields whose value differs from another person's, in their order.
    pub fn fields_that_differ(&self, other: &Self) -> Vec<StaffField> {
        StaffField::ALL
            .into_iter()
            .filter(|&field| !self.has_same(field, other))
            .collect()
    }

    fn has_same(&self, field: StaffField, other: &Self) -> bool {
        match field {
            StaffField::ForecastId => self.forecast_id == other.forecast_id,
            StaffField::Name => self.name.value() == other.name.value(),
            StaffField::Description => self.description == other.description,
            StaffField::HourlyCost => self.hourly_cost == other.hourly_cost,
            StaffField::Hours => self.hours == other.hours,
            StaffField::Source => self.source == other.source,
            StaffField::Note => self.note == other.note,
        }
    }
}

fn refusal(outcome: StaffOutcome, message: impl Into<String>) -> Refusal<StaffOutcome> {
    Refusal {
        outcome,
        message: message.into(),
    }
}

fn invalid_amount(field: StaffField) -> Refusal<StaffOutcome> {
    refusal(StaffOutcome::InvalidAmount(field), STAFF_AMOUNT_MESSAGE)
}
