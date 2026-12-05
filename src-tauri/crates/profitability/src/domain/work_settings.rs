use std::fmt;
use std::hash::Hash;

use comptoir_kernel::{Amount, CalendarDay, Ratio, Refusal, Sign};
use uuid::Uuid;

identifier!(
    /// The identifier of a dated value of the target hourly rate, made by the core (UUID v7).
    TargetHourlyRateId
);

identifier!(
    /// The identifier of a dated value of the production hours, made by the core (UUID v7).
    ProductionHoursId
);

/// The hours a week has: the production hours of a week are that many at most.
const HOURS_IN_A_WEEK: i32 = 168;

/// The most weeks worked a year counts.
const MOST_WEEKS_IN_A_YEAR: u32 = 52;

/// The months in a year: the production hours of a month are those of a year divided by twelve.
const MONTHS_IN_A_YEAR: i32 = 12;

/// A dated setting of the venue, typed with its date of change: a setting of its work, or the
/// price of the energy it buys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WorkSetting {
    /// `targetHourlyRate`: what an hour of work is valued at.
    TargetHourlyRate,
    /// `productionHours`: the hours of work planned per week, with the weeks worked per year.
    ProductionHours,
    /// `kwhPrice`: the price of a kWh excluding tax (`KwhPrice`).
    KwhPrice,
}

impl WorkSetting {
    /// The name of the setting, as the wire writes it.
    pub fn name(self) -> &'static str {
        match self {
            Self::TargetHourlyRate => "targetHourlyRate",
            Self::ProductionHours => "productionHours",
            Self::KwhPrice => "kwhPrice",
        }
    }

    /// The setting as a message says it.
    fn said(self) -> &'static str {
        match self {
            Self::TargetHourlyRate => "target hourly rate",
            Self::ProductionHours => "production hours",
            Self::KwhPrice => "price of the kWh",
        }
    }
}

/// The fields of a dated value of a setting of the work a person types, which a refusal is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WorkSettingField {
    Date,
    Amount,
    HoursPerWeek,
    WeeksPerYear,
}

/// Why a write of a dated value of a setting of the work is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WorkSettingOutcome {
    /// `invalid_amount`: the target hourly rate, or the price of the kWh, is zero or below.
    InvalidAmount,
    /// `invalid_hours_per_week`: the hours per week are zero or below, or above 168.
    InvalidHoursPerWeek,
    /// `invalid_weeks_per_year`: the weeks worked per year are not from 1 to 52.
    InvalidWeeksPerYear,
    /// `date_already_has_a_value`: the setting has a value from that date already, the date it
    /// names.
    DateAlreadyHasAValue { date: CalendarDay },
    /// `unknown_dated_value`: the setting has no dated value with the identifier.
    UnknownDatedValue { setting: WorkSetting },
}

impl WorkSettingOutcome {
    /// The field the refusal is about, when it is about one.
    pub fn field(self) -> Option<WorkSettingField> {
        match self {
            Self::InvalidAmount => Some(WorkSettingField::Amount),
            Self::InvalidHoursPerWeek => Some(WorkSettingField::HoursPerWeek),
            Self::InvalidWeeksPerYear => Some(WorkSettingField::WeeksPerYear),
            Self::DateAlreadyHasAValue { .. } => Some(WorkSettingField::Date),
            Self::UnknownDatedValue { .. } => None,
        }
    }
}

/// The message of a target hourly rate of zero or below.
pub const RATE_NOT_ABOVE_ZERO_MESSAGE: &str =
    "the target hourly rate is above zero, such as 20,00 € an hour";

/// The message of hours per week of zero or below, or above the hours of a week.
pub const HOURS_PER_WEEK_MESSAGE: &str = "the production hours are above zero and 168 at most \
     per week, the hours a week has, such as 30 h";

/// The message of weeks worked per year outside 1 to 52.
pub const WEEKS_PER_YEAR_MESSAGE: &str =
    "the weeks worked per year are a whole number from 1 to 52, such as 46";

/// The message of a second value of a setting from a date that has one, naming the date.
pub fn date_already_has_a_value_message(setting: WorkSetting, date: &CalendarDay) -> String {
    format!(
        "the venue already has a {} from {date}: correct that value, or remove it first",
        setting.said()
    )
}

/// The message of a dated value the setting does not have.
pub fn unknown_dated_value_message(setting: WorkSetting, id: impl fmt::Display) -> String {
    format!(
        "the venue has no {} with the identifier {id}",
        setting.said()
    )
}

fn refused<T>(
    outcome: WorkSettingOutcome,
    message: String,
) -> Result<T, Refusal<WorkSettingOutcome>> {
    Err(Refusal { outcome, message })
}

/// The value of a setting of the work, valid as it is, which a dated value holds.
pub trait WorkSettingValue: fmt::Debug + Clone + PartialEq + Eq {
    /// The identifier of a dated value of the setting.
    type Id: fmt::Debug + fmt::Display + Copy + Eq + Hash + From<Uuid> + Into<Uuid>;
    /// The setting the value is of.
    const SETTING: WorkSetting;

    /// The fields of the value that differ from those of another, none when it is the same.
    fn fields_differing_from(&self, other: &Self) -> Vec<WorkSettingField>;
}

/// The target hourly rate: what an hour of the work is valued at, an amount above zero. Never a
/// salary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetHourlyRate {
    amount: Amount,
}

impl TargetHourlyRate {
    /// The rate of an amount per hour, or the refusal of an amount of zero or below.
    pub fn of(amount: Amount) -> Result<Self, Refusal<WorkSettingOutcome>> {
        if amount.sign() != Sign::Positive {
            return refused(
                WorkSettingOutcome::InvalidAmount,
                RATE_NOT_ABOVE_ZERO_MESSAGE.to_string(),
            );
        }
        Ok(Self { amount })
    }

    /// The amount of an hour, as it was typed.
    pub fn amount(&self) -> &Amount {
        &self.amount
    }
}

impl WorkSettingValue for TargetHourlyRate {
    type Id = TargetHourlyRateId;
    const SETTING: WorkSetting = WorkSetting::TargetHourlyRate;

    fn fields_differing_from(&self, other: &Self) -> Vec<WorkSettingField> {
        if self.amount == other.amount {
            Vec::new()
        } else {
            vec![WorkSettingField::Amount]
        }
    }
}

/// The production hours: the hours of work planned per week, above zero and 168 at most, and the
/// weeks worked per year, from 1 to 52, so that the weeks of closure are carried by the hours of
/// a month.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductionHours {
    hours_per_week: Ratio,
    weeks_per_year: u32,
}

impl ProductionHours {
    /// The production hours of hours per week and weeks worked per year, or the refusal of hours
    /// per week of zero or below or above 168, then of weeks outside 1 to 52.
    pub fn of(
        hours_per_week: Ratio,
        weeks_per_year: u32,
    ) -> Result<Self, Refusal<WorkSettingOutcome>> {
        let above_zero = hours_per_week.sign() == Sign::Positive;
        let within_a_week =
            hours_per_week.compare(&Ratio::of(HOURS_IN_A_WEEK, 1)) != Sign::Positive;
        if !(above_zero && within_a_week) {
            return refused(
                WorkSettingOutcome::InvalidHoursPerWeek,
                HOURS_PER_WEEK_MESSAGE.to_string(),
            );
        }
        if !(1..=MOST_WEEKS_IN_A_YEAR).contains(&weeks_per_year) {
            return refused(
                WorkSettingOutcome::InvalidWeeksPerYear,
                WEEKS_PER_YEAR_MESSAGE.to_string(),
            );
        }
        Ok(Self {
            hours_per_week,
            weeks_per_year,
        })
    }

    /// The hours of work planned per week, as they were typed.
    pub fn hours_per_week(&self) -> &Ratio {
        &self.hours_per_week
    }

    /// The weeks worked per year.
    pub fn weeks_per_year(&self) -> u32 {
        self.weeks_per_year
    }

    /// The production hours of a month, exact and never rounded: the hours per week times the
    /// weeks worked per year, divided by twelve.
    pub fn hours_of_a_month(&self) -> Ratio {
        self.hours_per_week
            .times(&Ratio::of(self.weeks_per_year, MONTHS_IN_A_YEAR))
    }
}

impl WorkSettingValue for ProductionHours {
    type Id = ProductionHoursId;
    const SETTING: WorkSetting = WorkSetting::ProductionHours;

    fn fields_differing_from(&self, other: &Self) -> Vec<WorkSettingField> {
        [
            (
                WorkSettingField::HoursPerWeek,
                self.hours_per_week != other.hours_per_week,
            ),
            (
                WorkSettingField::WeeksPerYear,
                self.weeks_per_year != other.weeks_per_year,
            ),
        ]
        .into_iter()
        .filter_map(|(field, differs)| differs.then_some(field))
        .collect()
    }
}

/// A value of a setting from a day on, its identifier and its date never changed: a correction
/// changes its value alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dated<V: WorkSettingValue> {
    id: V::Id,
    date: CalendarDay,
    value: V,
}

impl<V: WorkSettingValue> Dated<V> {
    /// The value from the day given, under its identifier.
    pub fn new(id: V::Id, date: CalendarDay, value: V) -> Self {
        Self { id, date, value }
    }

    pub fn id(&self) -> V::Id {
        self.id
    }

    /// The day the value applies from.
    pub fn date(&self) -> &CalendarDay {
        &self.date
    }

    pub fn value(&self) -> &V {
        &self.value
    }
}

/// A dated value with the days it held: from its date to the day before the next value, or on
/// with no end when it is the latest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldValue<V: WorkSettingValue> {
    pub value: Dated<V>,
    /// The first day it held: its date.
    pub from: CalendarDay,
    /// The last day it held, the day before the next value; none for the latest.
    pub until: Option<CalendarDay>,
}

/// A setting the venue has no value of on a day: none dated that day or before.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MissingWorkSetting {
    pub setting: WorkSetting,
    pub day: CalendarDay,
}

impl MissingWorkSetting {
    /// What a person reads of it, naming the setting and the day.
    pub fn message(&self) -> String {
        format!(
            "the venue has no {} on {}: type one from that day or before",
            self.setting.said(),
            self.day
        )
    }
}

/// A dated value once corrected: the value before and after, and which of its fields differ,
/// none when it is the value it had.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatedCorrection<V: WorkSettingValue> {
    pub before: Dated<V>,
    pub after: Dated<V>,
    pub changed_fields: Vec<WorkSettingField>,
}

/// The history of a setting of the work of the venue: its dated values, one per day, from the
/// latest. The value on a day is the latest dated that day or before; the days before the first
/// have none. A history may be empty: the venue has no value of the setting then.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct History<V: WorkSettingValue> {
    values: Vec<Dated<V>>,
}

impl<V: WorkSettingValue> Default for History<V> {
    fn default() -> Self {
        Self { values: Vec::new() }
    }
}

impl<V: WorkSettingValue> History<V> {
    /// The history of dated values given in any order, or the refusal of two on one day.
    pub fn of(values: Vec<Dated<V>>) -> Result<Self, Refusal<WorkSettingOutcome>> {
        values
            .into_iter()
            .try_fold(Self::default(), |history, value| history.with(value))
    }

    /// The dated values, from the latest to the earliest: one per day, so the order is total.
    pub fn values(&self) -> &[Dated<V>] {
        &self.values
    }

    /// The value of a day, the latest dated that day or before, or the setting missing that day.
    pub fn on(&self, day: &CalendarDay) -> Result<&Dated<V>, MissingWorkSetting> {
        self.values
            .iter()
            .find(|value| value.date.compare(day) != Sign::Positive)
            .ok_or(MissingWorkSetting {
                setting: V::SETTING,
                day: *day,
            })
    }

    /// Each value with the days it held, from the latest: from its date to the day before the
    /// next, the latest with no end.
    pub fn held_values(&self) -> Vec<HeldValue<V>> {
        let mut next: Option<CalendarDay> = None;
        let mut held = Vec::with_capacity(self.values.len());
        for value in &self.values {
            held.push(HeldValue {
                value: value.clone(),
                from: value.date,
                until: next.map(|day| day.previous()),
            });
            next = Some(value.date);
        }
        held
    }

    /// This history with one more value, or the refusal of a date that has one already.
    pub fn with(&self, value: Dated<V>) -> Result<Self, Refusal<WorkSettingOutcome>> {
        if self.values.iter().any(|kept| kept.date == value.date) {
            let date = value.date;
            return refused(
                WorkSettingOutcome::DateAlreadyHasAValue { date },
                date_already_has_a_value_message(V::SETTING, &date),
            );
        }
        let mut values = self.values.clone();
        values.push(value);
        values.sort_by(|first, second| second.date.compare(&first.date).into());
        Ok(Self { values })
    }

    /// One of its values corrected to another, its date kept, and which fields differ: none when
    /// it is the value it had. Refused when the history has no such value.
    pub fn with_corrected(
        &self,
        id: V::Id,
        value: V,
    ) -> Result<DatedCorrection<V>, Refusal<WorkSettingOutcome>> {
        let before = self.value_of(id)?.clone();
        let changed_fields = value.fields_differing_from(&before.value);
        let after = Dated {
            value,
            ..before.clone()
        };
        Ok(DatedCorrection {
            before,
            after,
            changed_fields,
        })
    }

    /// This history without one of its values, and the value removed: the days it held take the
    /// value before it, or none. Refused when the history has no such value.
    pub fn without(&self, id: V::Id) -> Result<(Self, Dated<V>), Refusal<WorkSettingOutcome>> {
        let removed = self.value_of(id)?.clone();
        let values = self
            .values
            .iter()
            .filter(|kept| kept.id != id)
            .cloned()
            .collect();
        Ok((Self { values }, removed))
    }

    fn value_of(&self, id: V::Id) -> Result<&Dated<V>, Refusal<WorkSettingOutcome>> {
        self.values
            .iter()
            .find(|value| value.id == id)
            .ok_or_else(|| Refusal {
                outcome: WorkSettingOutcome::UnknownDatedValue {
                    setting: V::SETTING,
                },
                message: unknown_dated_value_message(V::SETTING, id),
            })
    }
}
