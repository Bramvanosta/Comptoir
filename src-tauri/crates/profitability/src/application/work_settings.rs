//! The use cases of the settings of the work of the venue, the target hourly rate and the
//! production hours, each dated: set a value from a day, correct it, remove it, and read the
//! setting with its history on a day. Each write is journaled: a rate as `target-hourly-rate` with
//! its fields `date` and `amount`, production hours as `production-hours` with their fields
//! `date`, `hoursPerWeek` and `weeksPerYear`.

use comptoir_journal::{
    Actor, Entries, Journaled, Outcome, UndoOutcome, ValuesBefore, WriteFailure, WriteUnit,
    journaled_ratio, undo_refused,
};
use comptoir_kernel::{Amount, CalendarDay, IdGenerator, Ratio, Refusal, StationTime};
use serde_json::{Value, json};

use super::work_setting_ports::{DatedValueAddition, WorkSettingReading, WorkSettingRepository};
use crate::domain::work_settings::{
    Dated, HeldValue, History, MissingWorkSetting, ProductionHours, ProductionHoursId,
    TargetHourlyRate, TargetHourlyRateId, WorkSettingField, WorkSettingOutcome, WorkSettingValue,
    date_already_has_a_value_message, unknown_dated_value_message,
};

/// The kind of object a dated value of the target hourly rate is in the change journal.
pub const TARGET_HOURLY_RATE_OBJECT_KIND: &str = "target-hourly-rate";

/// The kind of object a dated value of the production hours is in the change journal.
pub const PRODUCTION_HOURS_OBJECT_KIND: &str = "production-hours";

pub(super) type Written<T> = Result<T, Refusal<WorkSettingOutcome>>;

/// A setting as the change journal keeps its dated values: its kind of object, its fields in the
/// order the journal lists them, and the value of each field of the value itself.
pub(super) trait JournaledSetting: WorkSettingValue {
    const OBJECT_KIND: &'static str;
    const FIELDS: &'static [WorkSettingField];

    fn value_of(&self, field: WorkSettingField) -> Value;

    /// The value as an entry holds it before, each field it does not hold taken from `now`: every
    /// field of a value created or deleted, the fields a correction changed. A field held neither
    /// way, or a value the setting refuses, is `unreadable`.
    fn read_back(
        before: &ValuesBefore<'_>,
        now: Option<&Self>,
    ) -> Result<Self, Refusal<UndoOutcome>>;
}

/// The value of a field the entry holds before, else the one it has now, else `unreadable`.
pub(super) fn held_or_now<T>(
    before: &ValuesBefore<'_>,
    field: &str,
    read: impl FnOnce(&ValuesBefore<'_>) -> Result<T, Refusal<UndoOutcome>>,
    now: Option<T>,
) -> Result<T, Refusal<UndoOutcome>> {
    if before.holds(field) {
        return read(before);
    }
    now.map_or_else(|| read(before), Ok)
}

/// A value the setting refuses, read back from an entry: only an entry written by a fault holds it.
pub(super) fn unreadable_value<O>(refusal: Refusal<O>) -> Refusal<UndoOutcome> {
    undo_refused(UndoOutcome::Unreadable, refusal.message)
}

impl JournaledSetting for TargetHourlyRate {
    const OBJECT_KIND: &'static str = TARGET_HOURLY_RATE_OBJECT_KIND;
    const FIELDS: &'static [WorkSettingField] = &[WorkSettingField::Date, WorkSettingField::Amount];

    /// Its amount, a number of euros in the exact wire form of a ratio.
    fn value_of(&self, field: WorkSettingField) -> Value {
        match field {
            WorkSettingField::Amount => journaled_ratio(Some(self.amount().euros())),
            WorkSettingField::Date
            | WorkSettingField::HoursPerWeek
            | WorkSettingField::WeeksPerYear => Value::Null,
        }
    }

    fn read_back(
        before: &ValuesBefore<'_>,
        now: Option<&Self>,
    ) -> Result<Self, Refusal<UndoOutcome>> {
        let now = now.map(|now| now.amount().euros().clone());
        let euros = held_or_now(before, "amount", |b| b.ratio("amount"), now)?;
        Self::of(Amount::of_euros(euros)).map_err(unreadable_value)
    }
}

impl JournaledSetting for ProductionHours {
    const OBJECT_KIND: &'static str = PRODUCTION_HOURS_OBJECT_KIND;
    const FIELDS: &'static [WorkSettingField] = &[
        WorkSettingField::Date,
        WorkSettingField::HoursPerWeek,
        WorkSettingField::WeeksPerYear,
    ];

    /// Its hours per week in the exact wire form of a ratio, its weeks per year a whole number.
    fn value_of(&self, field: WorkSettingField) -> Value {
        match field {
            WorkSettingField::HoursPerWeek => journaled_ratio(Some(self.hours_per_week())),
            WorkSettingField::WeeksPerYear => json!(self.weeks_per_year()),
            WorkSettingField::Date | WorkSettingField::Amount => Value::Null,
        }
    }

    fn read_back(
        before: &ValuesBefore<'_>,
        now: Option<&Self>,
    ) -> Result<Self, Refusal<UndoOutcome>> {
        let hours = now.map(|now| now.hours_per_week().clone());
        let hours = held_or_now(before, "hoursPerWeek", |b| b.ratio("hoursPerWeek"), hours)?;
        let weeks = now.map(|now| i64::from(now.weeks_per_year()));
        let weeks = held_or_now(before, "weeksPerYear", |b| b.integer("weeksPerYear"), weeks)?;
        let weeks = u32::try_from(weeks).map_err(|_| {
            undo_refused(
                UndoOutcome::Unreadable,
                "the weeks per year of an entry are no number of weeks",
            )
        })?;
        Self::of(hours, weeks).map_err(unreadable_value)
    }
}

fn field_name(field: WorkSettingField) -> &'static str {
    match field {
        WorkSettingField::Date => "date",
        WorkSettingField::Amount => "amount",
        WorkSettingField::HoursPerWeek => "hoursPerWeek",
        WorkSettingField::WeeksPerYear => "weeksPerYear",
    }
}

/// The value of a field of a dated value as the change journal keeps it, its date as the text of
/// the day, `2026-11-01`.
fn journaled_value<V: JournaledSetting>(dated: &Dated<V>, field: WorkSettingField) -> Value {
    match field {
        WorkSettingField::Date => json!(dated.date().to_string()),
        other => dated.value().value_of(other),
    }
}

fn journaled<V: JournaledSetting>() -> Journaled<Dated<V>, WorkSettingField> {
    Journaled {
        object_kind: V::OBJECT_KIND,
        name_of: field_name,
        value_of: journaled_value::<V>,
    }
}

/// The stores of a unit for one setting, which the use cases of both write through.
pub(super) trait SettingStores<V: WorkSettingValue> {
    type Error;

    async fn history_for_change(&mut self) -> Result<History<V>, Self::Error>;
    async fn add(&mut self, value: &Dated<V>) -> Result<DatedValueAddition, Self::Error>;
    async fn replace(&mut self, value: &Dated<V>) -> Result<bool, Self::Error>;
    async fn remove(&mut self, id: V::Id) -> Result<bool, Self::Error>;
}

impl<S: WorkSettingRepository> SettingStores<TargetHourlyRate> for S {
    type Error = S::Error;

    async fn history_for_change(&mut self) -> Result<History<TargetHourlyRate>, S::Error> {
        self.find_target_hourly_rate_history_for_change().await
    }

    async fn add(
        &mut self,
        value: &Dated<TargetHourlyRate>,
    ) -> Result<DatedValueAddition, S::Error> {
        self.add_target_hourly_rate(value).await
    }

    async fn replace(&mut self, value: &Dated<TargetHourlyRate>) -> Result<bool, S::Error> {
        self.replace_target_hourly_rate(value).await
    }

    async fn remove(&mut self, id: TargetHourlyRateId) -> Result<bool, S::Error> {
        self.remove_target_hourly_rate(id).await
    }
}

impl<S: WorkSettingRepository> SettingStores<ProductionHours> for S {
    type Error = S::Error;

    async fn history_for_change(&mut self) -> Result<History<ProductionHours>, S::Error> {
        self.find_production_hours_history_for_change().await
    }

    async fn add(
        &mut self,
        value: &Dated<ProductionHours>,
    ) -> Result<DatedValueAddition, S::Error> {
        self.add_production_hours(value).await
    }

    async fn replace(&mut self, value: &Dated<ProductionHours>) -> Result<bool, S::Error> {
        self.replace_production_hours(value).await
    }

    async fn remove(&mut self, id: ProductionHoursId) -> Result<bool, S::Error> {
        self.remove_production_hours(id).await
    }
}

/// What setting a value from a day goes through: the write unit, and what gives the identifier of
/// the dated value.
pub struct WorkSettingWithIdsPorts<'a, U> {
    pub writes: &'a U,
    pub ids: &'a dyn IdGenerator,
}

/// What correcting or removing a dated value goes through: the write unit.
pub struct WorkSettingPorts<'a, U> {
    pub writes: &'a U,
}

/// The target hourly rate a person sets from a day, the days before keeping theirs, and who sets
/// it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetTargetHourlyRateRequest {
    pub date: CalendarDay,
    pub amount: Amount,
    pub actor: Actor,
}

/// Sets the target hourly rate from a day, the days before keeping theirs, and records its
/// creation in the change journal with its date and its amount, both as one unit. An amount of
/// zero or below is refused on the amount; a second value from a day that has one on the date,
/// naming it; nothing is written then. Gives the dated rate.
pub async fn set_target_hourly_rate<U>(
    ports: WorkSettingWithIdsPorts<'_, U>,
    request: SetTargetHourlyRateRequest,
) -> Result<Written<Dated<TargetHourlyRate>>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: WorkSettingRepository<Error = U::Error>,
{
    let SetTargetHourlyRateRequest {
        date,
        amount,
        actor,
    } = request;
    set(ports, date, TargetHourlyRate::of(amount), actor).await
}

/// A dated rate a person corrects to another amount, its date kept, and who corrects it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorrectTargetHourlyRateRequest {
    pub id: TargetHourlyRateId,
    pub amount: Amount,
    pub actor: Actor,
}

/// Corrects the amount of a dated rate, its date kept, and records it before and after in the
/// change journal, both as one unit. The amount it had keeps and records nothing; an amount of
/// zero or below is refused on the amount, and nothing is written. Gives the dated rate after.
pub async fn correct_target_hourly_rate<U>(
    ports: WorkSettingPorts<'_, U>,
    request: CorrectTargetHourlyRateRequest,
) -> Result<Written<Dated<TargetHourlyRate>>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: WorkSettingRepository<Error = U::Error>,
{
    let CorrectTargetHourlyRateRequest { id, amount, actor } = request;
    correct(ports, id, TargetHourlyRate::of(amount), actor).await
}

/// A dated rate a person removes from the history, and who removes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoveTargetHourlyRateRequest {
    pub id: TargetHourlyRateId,
    pub actor: Actor,
}

/// Removes a dated rate from the history, the days it held taking the value before it or none,
/// and records its deletion in the change journal with the value each field had, both as one
/// unit.
pub async fn remove_target_hourly_rate<U>(
    ports: WorkSettingPorts<'_, U>,
    request: RemoveTargetHourlyRateRequest,
) -> Result<Written<()>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: WorkSettingRepository<Error = U::Error>,
{
    remove::<U, TargetHourlyRate>(ports, request.id, request.actor).await
}

/// The production hours a person sets from a day, the days before keeping theirs, and who sets
/// them, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetProductionHoursRequest {
    pub date: CalendarDay,
    pub hours_per_week: Ratio,
    pub weeks_per_year: u32,
    pub actor: Actor,
}

/// Sets the production hours from a day, the days before keeping theirs, and records their
/// creation in the change journal with their date, their hours per week and their weeks per year,
/// both as one unit. Hours per week of zero or below or above 168 are refused on the hours, weeks
/// outside 1 to 52 on the weeks, a second value from a day that has one on the date, naming it;
/// nothing is written then. Gives the dated production hours.
pub async fn set_production_hours<U>(
    ports: WorkSettingWithIdsPorts<'_, U>,
    request: SetProductionHoursRequest,
) -> Result<Written<Dated<ProductionHours>>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: WorkSettingRepository<Error = U::Error>,
{
    let SetProductionHoursRequest {
        date,
        hours_per_week,
        weeks_per_year,
        actor,
    } = request;
    let hours = ProductionHours::of(hours_per_week, weeks_per_year);
    set(ports, date, hours, actor).await
}

/// Dated production hours a person corrects, their date kept, and who corrects them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorrectProductionHoursRequest {
    pub id: ProductionHoursId,
    pub hours_per_week: Ratio,
    pub weeks_per_year: u32,
    pub actor: Actor,
}

/// Corrects the hours per week and the weeks per year of dated production hours, their date
/// kept, and records the fields that differ before and after in the change journal, both as one
/// unit. The values they had keep and record nothing; values out of their bounds are refused on
/// their field, and nothing is written. Gives the dated production hours after.
pub async fn correct_production_hours<U>(
    ports: WorkSettingPorts<'_, U>,
    request: CorrectProductionHoursRequest,
) -> Result<Written<Dated<ProductionHours>>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: WorkSettingRepository<Error = U::Error>,
{
    let CorrectProductionHoursRequest {
        id,
        hours_per_week,
        weeks_per_year,
        actor,
    } = request;
    let hours = ProductionHours::of(hours_per_week, weeks_per_year);
    correct(ports, id, hours, actor).await
}

/// Dated production hours a person removes from the history, and who removes them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoveProductionHoursRequest {
    pub id: ProductionHoursId,
    pub actor: Actor,
}

/// Removes dated production hours from the history, the days they held taking the value before
/// them or none, and records their deletion in the change journal with the value each field had,
/// both as one unit.
pub async fn remove_production_hours<U>(
    ports: WorkSettingPorts<'_, U>,
    request: RemoveProductionHoursRequest,
) -> Result<Written<()>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: WorkSettingRepository<Error = U::Error>,
{
    remove::<U, ProductionHours>(ports, request.id, request.actor).await
}

pub(super) async fn set<U, V>(
    ports: WorkSettingWithIdsPorts<'_, U>,
    date: CalendarDay,
    value: Written<V>,
    actor: Actor,
) -> Result<Written<Dated<V>>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: SettingStores<V, Error = U::Error>,
    V: JournaledSetting,
{
    let value = match value {
        Ok(value) => value,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let dated = Dated::new(ports.ids.new_id().into(), date, value);
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        set_with_its_entry(stores, entries, &dated).await
    };
    ports.writes.run(&actor, work).await
}

/// Keeps a dated value under its identifier, from its date, and records its creation with every
/// field, through the stores of a unit: a value set, or a value removed brought back as it was.
/// A date that has a value already is refused, naming it, and nothing is kept.
pub(super) async fn set_with_its_entry<S, V>(
    stores: &mut S,
    entries: &mut Entries,
    dated: &Dated<V>,
) -> Result<Outcome<Written<Dated<V>>>, S::Error>
where
    S: SettingStores<V>,
    V: JournaledSetting,
{
    let history = SettingStores::<V>::history_for_change(stores).await?;
    if let Err(refusal) = history.with(dated.clone()) {
        return Ok(Outcome::Undo(Err(refusal)));
    }
    if SettingStores::<V>::add(stores, dated).await? == DatedValueAddition::DateAlreadyHasAValue {
        let date = *dated.date();
        return Ok(Outcome::Undo(Err(Refusal {
            outcome: WorkSettingOutcome::DateAlreadyHasAValue { date },
            message: date_already_has_a_value_message(V::SETTING, &date),
        })));
    }
    let id = dated.id().to_string();
    entries.record(journaled::<V>().created(id, V::FIELDS, dated));
    Ok(Outcome::Commit(Ok(dated.clone())))
}

pub(super) async fn correct<U, V>(
    ports: WorkSettingPorts<'_, U>,
    id: V::Id,
    value: Written<V>,
    actor: Actor,
) -> Result<Written<Dated<V>>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: SettingStores<V, Error = U::Error>,
    V: JournaledSetting,
{
    let value = match value {
        Ok(value) => value,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        correct_with_its_entry(stores, entries, id, value.clone()).await
    };
    ports.writes.run(&actor, work).await
}

/// Corrects a dated value to another, its date kept, and records the fields that differ before
/// and after, through the stores of a unit. The value it has keeps and records nothing.
pub(super) async fn correct_with_its_entry<S, V>(
    stores: &mut S,
    entries: &mut Entries,
    id: V::Id,
    value: V,
) -> Result<Outcome<Written<Dated<V>>>, S::Error>
where
    S: SettingStores<V>,
    V: JournaledSetting,
{
    let history = SettingStores::<V>::history_for_change(stores).await?;
    let correction = match history.with_corrected(id, value) {
        Ok(correction) => correction,
        Err(refusal) => return Ok(Outcome::Undo(Err(refusal))),
    };
    if correction.changed_fields.is_empty() {
        return Ok(Outcome::Commit(Ok(correction.after)));
    }
    if !SettingStores::<V>::replace(stores, &correction.after).await? {
        return Ok(unknown::<V, _>(id));
    }
    let (before, after) = (&correction.before, &correction.after);
    let fields = &correction.changed_fields;
    entries.record(journaled::<V>().changed(id.to_string(), fields, before, after));
    Ok(Outcome::Commit(Ok(correction.after)))
}

pub(super) async fn remove<U, V>(
    ports: WorkSettingPorts<'_, U>,
    id: V::Id,
    actor: Actor,
) -> Result<Written<()>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: SettingStores<V, Error = U::Error>,
    V: JournaledSetting,
{
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        remove_with_its_entry::<_, V>(stores, entries, id).await
    };
    ports.writes.run(&actor, work).await
}

/// Removes a dated value from the history and records its deletion with every field, through the
/// stores of a unit.
pub(super) async fn remove_with_its_entry<S, V>(
    stores: &mut S,
    entries: &mut Entries,
    id: V::Id,
) -> Result<Outcome<Written<()>>, S::Error>
where
    S: SettingStores<V>,
    V: JournaledSetting,
{
    let history = SettingStores::<V>::history_for_change(stores).await?;
    let removed = match history.without(id) {
        Ok((_, removed)) => removed,
        Err(refusal) => return Ok(Outcome::Undo(Err(refusal))),
    };
    if !SettingStores::<V>::remove(stores, id).await? {
        return Ok(unknown::<V, _>(id));
    }
    entries.record(journaled::<V>().deleted(id.to_string(), V::FIELDS, &removed));
    Ok(Outcome::Commit(Ok(())))
}

/// A dated value a removal took off the history, back under its identifier on its date with the
/// value it had, with the entry of its creation, as setting it records it; a value of the setting
/// from that date since refuses it (`place_taken`), its date never moved.
pub(super) async fn restore_dated<S, V>(
    stores: &mut S,
    entries: &mut Entries,
    before: ValuesBefore<'_>,
) -> Result<Result<(), Refusal<UndoOutcome>>, S::Error>
where
    S: SettingStores<V>,
    V: JournaledSetting,
{
    let read = (|| {
        let value = V::read_back(&before, None)?;
        Ok::<_, Refusal<UndoOutcome>>(Dated::new(before.id()?.into(), before.day("date")?, value))
    })();
    let dated = match read {
        Ok(dated) => dated,
        Err(refusal) => return Ok(Err(refusal)),
    };
    Ok(match set_with_its_entry(stores, entries, &dated).await? {
        Outcome::Commit(Ok(_)) | Outcome::Undo(Ok(_)) => Ok(()),
        Outcome::Commit(Err(refusal)) | Outcome::Undo(Err(refusal)) => {
            let outcome = match refusal.outcome {
                WorkSettingOutcome::DateAlreadyHasAValue { .. } => UndoOutcome::PlaceTaken,
                _ => UndoOutcome::Unreadable,
            };
            Err(undo_refused(outcome, refusal.message))
        }
    })
}

fn unknown<V: WorkSettingValue, T>(id: V::Id) -> Outcome<Written<T>> {
    Outcome::Undo(Err(Refusal {
        outcome: WorkSettingOutcome::UnknownDatedValue {
            setting: V::SETTING,
        },
        message: unknown_dated_value_message(V::SETTING, id),
    }))
}

/// What reading a setting of the work goes through: the settings, and the time at the venue, which
/// today is read from when no day is asked.
pub struct ReadWorkSettingPorts<'a, R> {
    pub settings: &'a R,
    pub station_time: &'a dyn StationTime,
}

/// A setting of the work as it stands on a day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkSettingOnADay<V: WorkSettingValue> {
    /// The day asked, or today at the venue.
    pub day: CalendarDay,
    /// The value of that day, the latest dated that day or before, or the setting missing.
    pub value: Result<Dated<V>, MissingWorkSetting>,
    /// Each value with the days it held, from the latest.
    pub history: Vec<HeldValue<V>>,
}

/// The target hourly rate on the day given, or today at the venue when none is, or the rate
/// missing that day, with its history.
pub async fn read_target_hourly_rate<R: WorkSettingReading>(
    ports: ReadWorkSettingPorts<'_, R>,
    day: Option<CalendarDay>,
) -> Result<WorkSettingOnADay<TargetHourlyRate>, R::Error> {
    let history = ports.settings.target_hourly_rate_history().await?;
    Ok(on_a_day(history, day, ports.station_time))
}

/// The production hours on the day given, or today at the venue when none is, or the hours
/// missing that day, with their history.
pub async fn read_production_hours<R: WorkSettingReading>(
    ports: ReadWorkSettingPorts<'_, R>,
    day: Option<CalendarDay>,
) -> Result<WorkSettingOnADay<ProductionHours>, R::Error> {
    let history = ports.settings.production_hours_history().await?;
    Ok(on_a_day(history, day, ports.station_time))
}

pub(super) fn on_a_day<V: WorkSettingValue>(
    history: History<V>,
    day: Option<CalendarDay>,
    station_time: &dyn StationTime,
) -> WorkSettingOnADay<V> {
    let day = day.unwrap_or_else(|| station_time.today());
    WorkSettingOnADay {
        day,
        value: history.on(&day).cloned(),
        history: history.held_values(),
    }
}
