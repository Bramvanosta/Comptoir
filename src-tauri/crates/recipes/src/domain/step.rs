use comptoir_kernel::{
    Duration, MAXIMUM_NAME_LENGTH, MAXIMUM_TEXT_LENGTH, Name, Refusal, optional_line_of,
    optional_text_of,
};

use super::appliance::{Appliance, ApplianceId};

identifier!(
    /// The identifier of a step, made by the core (UUID v7).
    StepId
);

/// The most characters the text of a step has: the kernel's longest text.
pub const MAXIMUM_STEP_TEXT_LENGTH: usize = MAXIMUM_TEXT_LENGTH;

/// The fields of a step a person sets: those a change judges, in that order, then its position
/// among the steps of its recipe, which a move sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StepField {
    Text,
    WorkingTime,
    Appliance,
    ApplianceTime,
    RestingTime,
    Position,
}

/// The times of a step, the fields a refusal of a time is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TimeField {
    WorkingTime,
    ApplianceTime,
    RestingTime,
}

impl TimeField {
    fn said(self) -> &'static str {
        match self {
            Self::WorkingTime => "the working time of a step",
            Self::ApplianceTime => "the time of the appliance of a step",
            Self::RestingTime => "the resting time of a step",
        }
    }
}

impl From<TimeField> for StepField {
    fn from(field: TimeField) -> Self {
        match field {
            TimeField::WorkingTime => Self::WorkingTime,
            TimeField::ApplianceTime => Self::ApplianceTime,
            TimeField::RestingTime => Self::RestingTime,
        }
    }
}

/// The two halves of an appliance, the fields a refusal of one without the other is about: the
/// one that is missing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApplianceField {
    Appliance,
    ApplianceTime,
}

impl From<ApplianceField> for StepField {
    fn from(field: ApplianceField) -> Self {
        match field {
            ApplianceField::Appliance => Self::Appliance,
            ApplianceField::ApplianceTime => Self::ApplianceTime,
        }
    }
}

/// Why a step is refused, with the field the refusal is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StepOutcome {
    /// `invalid_text`, about the text.
    InvalidText,
    /// `invalid_time`: a time that is not a whole number of minutes from 1 to 30 days.
    InvalidTime { field: TimeField },
    /// `invalid_appliance`, about the appliance: a name that is not one line as a name is, or a
    /// name given with an appliance of the venue.
    InvalidAppliance,
    /// `incomplete_appliance`: an appliance without its time or a time without its appliance,
    /// about the one that is missing.
    IncompleteAppliance { field: ApplianceField },
}

impl StepOutcome {
    /// The field the refusal is about.
    pub fn field(self) -> StepField {
        match self {
            Self::InvalidText => StepField::Text,
            Self::InvalidTime { field } => field.into(),
            Self::InvalidAppliance => StepField::Appliance,
            Self::IncompleteAppliance { field } => field.into(),
        }
    }
}

/// What a person writes of a step: its text and its times, each time in whole minutes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepContent {
    /// The method of the step, which may hold several lines.
    pub text: String,
    /// The time of hands on the product, in minutes.
    pub working_time: Option<i64>,
    /// The name of the appliance the step uses, such as "Four ventilé", given with its time: the
    /// use case links it to the appliance of the venue it matches, or it stays a name without an
    /// appliance.
    pub appliance: Option<String>,
    /// The appliance of the venue the step uses, by its identifier, given with its time, in the
    /// place of a name: never both.
    pub appliance_id: Option<ApplianceId>,
    /// The time of the appliance, in minutes, given with the appliance.
    pub appliance_time: Option<i64>,
    /// The time without work nor appliance, in minutes.
    pub resting_time: Option<i64>,
}

/// What a step is defined with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepDescription {
    pub id: StepId,
    pub content: StepContent,
    /// Where the step comes among those of its recipe, which alone gives it.
    pub position: i64,
}

/// What a person changes of a step: only the fields given (`Some`) change. A time or an appliance
/// given as `Some(None)` is removed; an appliance is removed by giving it and its time both as
/// `Some(None)`, and one of the two given as `Some(None)` alone is refused. The appliance is given
/// by its name (`appliance`) or by its identifier (`appliance_id`): either given replaces the
/// appliance the step had, whichever way it was held.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StepChange {
    pub text: Option<String>,
    pub working_time: Option<Option<i64>>,
    pub appliance: Option<Option<String>>,
    pub appliance_id: Option<Option<ApplianceId>>,
    pub appliance_time: Option<Option<i64>>,
    pub resting_time: Option<Option<i64>>,
}

/// What the appliance of a step is: an appliance of the venue, held by its identifier and read by
/// its name of today through the port of the appliances, or a name that matches none, kept as it
/// is written (a name without an appliance), which makes its recipe incomplete. Equal to another
/// when it is the same appliance, or the same name as written.
#[derive(Debug, Clone)]
pub enum ApplianceOfAStep {
    Appliance(ApplianceId),
    NameWithoutAnAppliance(Name),
}

impl PartialEq for ApplianceOfAStep {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Appliance(first), Self::Appliance(second)) => first == second,
            (Self::NameWithoutAnAppliance(first), Self::NameWithoutAnAppliance(second)) => {
                first.value() == second.value()
            }
            _ => false,
        }
    }
}

impl Eq for ApplianceOfAStep {}

impl ApplianceOfAStep {
    /// The appliance of the venue, by its identifier; none for a name without an appliance.
    pub fn appliance_id(&self) -> Option<ApplianceId> {
        match self {
            Self::Appliance(id) => Some(*id),
            Self::NameWithoutAnAppliance(_) => None,
        }
    }

    /// The name a step shows: the name the appliance has now, among the appliances read with the
    /// step, or the name without an appliance as it is written.
    ///
    /// # Panics
    ///
    /// When the appliance is not among those read: the port of the appliances answers every
    /// identifier asked or fails, so only a fault of an adapter meets it.
    pub fn name_among<'a>(&'a self, appliances: &'a [Appliance]) -> &'a Name {
        match self {
            Self::Appliance(id) => appliances
                .iter()
                .find(|appliance| appliance.id == *id)
                .map(|appliance| &appliance.name)
                .unwrap_or_else(|| panic!("the port of the appliances answered no appliance {id}")),
            Self::NameWithoutAnAppliance(name) => name,
        }
    }
}

/// The appliance a step uses, with the time it is used for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepAppliance {
    pub appliance: ApplianceOfAStep,
    pub time: Duration,
}

/// A step once changed, with the fields whose value differs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepChanging {
    pub step: Step,
    /// The fields whose value differs: none when every field given has the value it had.
    pub changed_fields: Vec<StepField>,
}

const SAID_OF_THE_TEXT: &str = "the text of a step";
const SAID_OF_THE_APPLIANCE: &str = "the appliance of a step";
const ZERO_WIDTH_JOINER: char = '\u{200D}';

fn refused(outcome: StepOutcome, message: String) -> Refusal<StepOutcome> {
    Refusal { outcome, message }
}

/// Whether a text shows something once the zero width joiners, which a text keeps between the
/// parts of an emoji, the spaces and the line breaks are set aside.
fn holds_a_visible_character(text: &str) -> bool {
    text.chars()
        .any(|c| c != ZERO_WIDTH_JOINER && !c.is_whitespace())
}

/// The text of a step a text holds: required, so a text that shows nothing is empty.
fn text_of(text: &str) -> Result<String, Refusal<StepOutcome>> {
    let text = optional_text_of(Some(text), MAXIMUM_STEP_TEXT_LENGTH).map_err(|said| {
        refused(
            StepOutcome::InvalidText,
            format!("{SAID_OF_THE_TEXT} {said}"),
        )
    })?;
    text.filter(|text| holds_a_visible_character(text))
        .ok_or_else(|| {
            refused(
                StepOutcome::InvalidText,
                format!(
                    "{SAID_OF_THE_TEXT} is empty: expected 1 to {MAXIMUM_STEP_TEXT_LENGTH} characters"
                ),
            )
        })
}

fn time_of(
    minutes: Option<i64>,
    field: TimeField,
) -> Result<Option<Duration>, Refusal<StepOutcome>> {
    minutes
        .map(|minutes| {
            Duration::of_minutes(minutes, field.said())
                .map_err(|refusal| refused(StepOutcome::InvalidTime { field }, refusal.message))
        })
        .transpose()
}

/// The name of an appliance a text holds, one line as a name is; none for an empty one.
///
/// # Panics
///
/// When a line read as one is not a name: a fault of this code, never of what a person types.
fn appliance_name_of(text: Option<&str>) -> Result<Option<Name>, Refusal<StepOutcome>> {
    let line = optional_line_of(text, MAXIMUM_NAME_LENGTH).map_err(|said| {
        refused(
            StepOutcome::InvalidAppliance,
            format!("{SAID_OF_THE_APPLIANCE} {said}"),
        )
    })?;
    Ok(line.map(|line| {
        Name::parse(&line, SAID_OF_THE_APPLIANCE).unwrap_or_else(|refusal| {
            panic!("A line read as one is not a name: {}.", refusal.message)
        })
    }))
}

/// The appliance of a step with its time, none without either, or the refusal of the name, of a
/// name given with an appliance of the venue, of the time, then of one given without the other,
/// which names the one missing.
fn appliance_of(content: &StepContent) -> Result<Option<StepAppliance>, Refusal<StepOutcome>> {
    let name = appliance_name_of(content.appliance.as_deref())?;
    let appliance = match (name, content.appliance_id) {
        (Some(_), Some(_)) => {
            return Err(refused(
                StepOutcome::InvalidAppliance,
                format!(
                    "{SAID_OF_THE_APPLIANCE} is an appliance of the venue or a name, never both"
                ),
            ));
        }
        (Some(name), None) => Some(ApplianceOfAStep::NameWithoutAnAppliance(name)),
        (None, Some(id)) => Some(ApplianceOfAStep::Appliance(id)),
        (None, None) => None,
    };
    let time = time_of(content.appliance_time, TimeField::ApplianceTime)?;
    match (appliance, time) {
        (Some(appliance), Some(time)) => Ok(Some(StepAppliance { appliance, time })),
        (None, None) => Ok(None),
        (Some(_), None) => Err(refused(
            StepOutcome::IncompleteAppliance {
                field: ApplianceField::ApplianceTime,
            },
            "the time of the appliance of a step is missing: an appliance is given with its time, such as 25 minutes of an oven".to_string(),
        )),
        (None, Some(_)) => Err(refused(
            StepOutcome::IncompleteAppliance {
                field: ApplianceField::Appliance,
            },
            "the appliance of a step is missing: a time of an appliance is given with the appliance, such as an oven".to_string(),
        )),
    }
}

/// The minutes of a time, which is at most 30 days.
fn minutes_of(time: Duration) -> i64 {
    i64::try_from(time.minutes()).expect("a time of a step is at most 30 days")
}

/// One step of the method of a recipe: a text, which may hold several lines, and three times, each
/// optional (Q-304): the working time, the time of an appliance with the name of that appliance,
/// the one never without the other, and the resting time. A time is a whole number of minutes,
/// from 1 to 30 days. The appliance is an appliance of the venue, by its identifier, or a name
/// without an appliance, one line as a name is. Its position among the steps of its recipe is
/// given by the recipe, which alone holds their order. Never changed: a change gives another step.
/// Equal to another when every field is, a name without an appliance compared as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    id: StepId,
    text: String,
    working_time: Option<Duration>,
    appliance: Option<StepAppliance>,
    resting_time: Option<Duration>,
    position: i64,
}

impl Step {
    /// The step a description defines, or the refusal of the first field that is wrong, in this
    /// order: the text, the working time, the appliance, the time of the appliance, one of the two
    /// given without the other, then the resting time.
    pub fn define(description: &StepDescription) -> Result<Self, Refusal<StepOutcome>> {
        let content = &description.content;
        let text = text_of(&content.text)?;
        let working_time = time_of(content.working_time, TimeField::WorkingTime)?;
        let appliance = appliance_of(content)?;
        let resting_time = time_of(content.resting_time, TimeField::RestingTime)?;
        Ok(Self {
            id: description.id,
            text,
            working_time,
            appliance,
            resting_time,
            position: description.position,
        })
    }

    pub fn id(&self) -> StepId {
        self.id
    }

    /// This step under another identifier, the same otherwise: a step of the copy of a recipe.
    pub fn copied_as(&self, id: StepId) -> Self {
        Self { id, ..self.clone() }
    }

    /// The text, of 1 to 2000 characters, its lines apart by a line feed.
    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn working_time(&self) -> Option<Duration> {
        self.working_time
    }

    pub fn appliance(&self) -> Option<&StepAppliance> {
        self.appliance.as_ref()
    }

    pub fn resting_time(&self) -> Option<Duration> {
        self.resting_time
    }

    pub fn position(&self) -> i64 {
        self.position
    }

    /// This step at another position among those of its recipe, which is what judges the
    /// position.
    pub(crate) fn at(&self, position: i64) -> Self {
        Self {
            position,
            ..self.clone()
        }
    }

    /// This step using the appliance of the venue in the place of the appliance it had, its time
    /// kept; the same step when it has no appliance.
    pub(crate) fn using(&self, id: ApplianceId) -> Self {
        let appliance = self.appliance.as_ref().map(|appliance| StepAppliance {
            appliance: ApplianceOfAStep::Appliance(id),
            time: appliance.time,
        });
        Self {
            appliance,
            ..self.clone()
        }
    }

    /// The name without an appliance this step holds; none when it uses an appliance of the
    /// venue or none.
    pub fn name_without_an_appliance(&self) -> Option<&Name> {
        match self
            .appliance
            .as_ref()
            .map(|appliance| &appliance.appliance)
        {
            Some(ApplianceOfAStep::NameWithoutAnAppliance(name)) => Some(name),
            _ => None,
        }
    }

    /// What a person wrote of this step, each time in minutes, its appliance by its identifier or
    /// by its name without an appliance.
    pub fn content(&self) -> StepContent {
        let appliance = self
            .appliance
            .as_ref()
            .map(|appliance| &appliance.appliance);
        StepContent {
            text: self.text.clone(),
            working_time: self.working_time.map(minutes_of),
            appliance: self
                .name_without_an_appliance()
                .map(|name| name.value().to_string()),
            appliance_id: appliance.and_then(ApplianceOfAStep::appliance_id),
            appliance_time: self
                .appliance
                .as_ref()
                .map(|appliance| minutes_of(appliance.time)),
            resting_time: self.resting_time.map(minutes_of),
        }
    }

    /// This step with the fields a change gives, and which of them differ: none when every field
    /// given has the value it had, and the step is then equal to this one. Its position stays.
    pub fn changed_by(&self, change: &StepChange) -> Result<StepChanging, Refusal<StepOutcome>> {
        let content = self.content();
        let (appliance, appliance_id) =
            if change.appliance.is_some() || change.appliance_id.is_some() {
                (
                    change.appliance.clone().flatten(),
                    change.appliance_id.flatten(),
                )
            } else {
                (content.appliance, content.appliance_id)
            };
        let step = Self::define(&StepDescription {
            id: self.id,
            content: StepContent {
                text: change.text.clone().unwrap_or(content.text),
                working_time: change.working_time.unwrap_or(content.working_time),
                appliance,
                appliance_id,
                appliance_time: change.appliance_time.unwrap_or(content.appliance_time),
                resting_time: change.resting_time.unwrap_or(content.resting_time),
            },
            position: self.position,
        })?;
        let changed_fields = self.fields_that_differ_in(&step);
        Ok(StepChanging {
            step,
            changed_fields,
        })
    }

    /// The fields a person sets whose value differs in another step, in the order a change judges
    /// them: the appliance differs when it is another appliance, or another name as written.
    pub(crate) fn fields_that_differ_in(&self, step: &Self) -> Vec<StepField> {
        [
            (self.text != step.text).then_some(StepField::Text),
            (self.working_time != step.working_time).then_some(StepField::WorkingTime),
            (self.appliance_held() != step.appliance_held()).then_some(StepField::Appliance),
            (self.appliance_time() != step.appliance_time()).then_some(StepField::ApplianceTime),
            (self.resting_time != step.resting_time).then_some(StepField::RestingTime),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    fn appliance_held(&self) -> Option<&ApplianceOfAStep> {
        self.appliance
            .as_ref()
            .map(|appliance| &appliance.appliance)
    }

    fn appliance_time(&self) -> Option<Duration> {
        self.appliance.as_ref().map(|appliance| appliance.time)
    }
}
