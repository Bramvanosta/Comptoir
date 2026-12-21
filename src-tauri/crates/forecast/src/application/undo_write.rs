//! The undo of a write of the forecast from the change journal (CPT-16.1), which each later ticket
//! of the forecast extends to its objects.

use comptoir_journal::{
    Actor, ChangeAction, ChangeEntry, Entries, Outcome, OwnedBy, UndoOutcome, ValuesBefore,
    WriteFailure, WriteId, WriteToUndoReading, WriteUnit, undo_refused, unless_it_wrote_nothing,
};
use comptoir_kernel::{Amount, Ratio, RatioWireForm, Refusal};
use serde_json::Value;

use super::forecast::{
    ChangeForecastOutcome, FORECAST_OBJECT_KIND, JOURNALED_FORECAST, change_with_its_entry,
};
use super::ports::{ForecastAddition, ForecastRepository};
use crate::domain::forecast::{
    ContributionBase, Forecast, ForecastChange, ForecastField, HoursOfTheMonths,
};
use crate::domain::month::{MONTHS_IN_A_YEAR, Month};

/// Why the undo of a write of the forecast is refused: a refusal of the undo, or the refusal of
/// the change back of what it changed, by the rules of the forecast.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UndoForecastWriteOutcome {
    /// The undo is refused: `changed_since`, `not_undoable`, `nothing_to_undo`, `across_contexts`,
    /// `gone`, `place_taken` and `unreadable`.
    Undo(UndoOutcome),
    /// The forecast the write changed is refused its change back.
    ForecastNotChanged(ChangeForecastOutcome),
}

/// What undoing a write of the forecast goes through: the write unit.
pub struct UndoForecastWritePorts<'a, U> {
    pub writes: &'a U,
}

/// The write a person undoes, by its identifier, and who undoes it, as the change journal names
/// it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndoForecastWriteRequest {
    pub write: WriteId,
    pub actor: Actor,
}

type Undone = Result<(), Refusal<UndoForecastWriteOutcome>>;

/// What the deletion of an object of the forecast deletes with it: nothing yet, each later ticket
/// adding the objects the forecast holds.
pub const FORECAST_OWNED: [OwnedBy; 0] = [];

/// The kinds of the objects of the forecast. A write that holds an object of another kind is a
/// write across contexts.
pub const FORECAST_KINDS: [&str; 1] = [FORECAST_OBJECT_KIND];

/// Undoes a write of the forecast from the change journal (CPT-16.1), in one unit journaled as the
/// undo of that write, so that undoing the undo brings it back. The write is read inside the unit:
/// it undoes until a later write still in effect, other than its own undo, changed one of its
/// objects (`changed_since`, naming that write); a write of the system does not undo
/// (`not_undoable`).
///
/// Each entry of the write is undone, the latest first: the forecast it started is removed, the
/// settings it changed take the value each had before, and the forecast it removed comes back
/// under its identifier, refused `place_taken` when the station has started another since. A write
/// that holds an object of another context is not undone here (`across_contexts`): its undo goes
/// across the contexts (CPT-16.18).
pub async fn undo_forecast_write<U>(
    ports: UndoForecastWritePorts<'_, U>,
    request: UndoForecastWriteRequest,
) -> Result<Undone, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ForecastRepository<Error = U::Error> + WriteToUndoReading<Error = U::Error>,
{
    let UndoForecastWriteRequest { write, actor } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let done = undo_with_their_entries(stores, entries, write).await?;
        Ok(unless_it_wrote_nothing(entries, done, refused))
    };
    ports.writes.run(&actor, work).await
}

/// The refusal of an undo, as the outcome of this use case.
fn refused(refusal: Refusal<UndoOutcome>) -> Refusal<UndoForecastWriteOutcome> {
    Refusal {
        outcome: UndoForecastWriteOutcome::Undo(refusal.outcome),
        message: refusal.message,
    }
}

fn undone_with(refusal: Refusal<UndoOutcome>) -> Outcome<Undone> {
    Outcome::Undo(Err(refused(refusal)))
}

/// What an entry holds, read back, or the refusal that ends the undo.
macro_rules! read_or_refuse {
    ($read:expr) => {
        match $read {
            Ok(value) => value,
            Err(refusal) => return Ok(undone_with(refusal)),
        }
    };
}

async fn undo_with_their_entries<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    write: WriteId,
) -> Result<Outcome<Undone>, E>
where
    S: ForecastRepository<Error = E> + WriteToUndoReading<Error = E>,
{
    let Some(to_undo) = stores.write_to_undo(write, &FORECAST_OWNED).await? else {
        let message = format!("no write has the identifier {write}");
        return Ok(undone_with(undo_refused(
            UndoOutcome::NothingToUndo,
            message,
        )));
    };
    let undone = read_or_refuse!(to_undo.undoable());
    let written: Vec<ChangeEntry> = undone
        .entries()
        .iter()
        .map(|recorded| recorded.entry.clone())
        .collect();
    if written
        .iter()
        .any(|entry| !FORECAST_KINDS.contains(&entry.object_kind()))
    {
        return Ok(undone_with(undo_refused(
            UndoOutcome::AcrossContexts,
            "the write holds an object of another context: it is undone across the contexts",
        )));
    }
    entries.undoing(write);
    undo_forecast_entries(stores, entries, &written).await
}

/// Undoes entries of the forecast of a write, in the unit that undoes it, whose entries are
/// recorded as the undo of it already (`Entries::undoing`): those of a write of the forecast, or
/// those of the forecast in a write across contexts, which the app crate undoes context by context
/// (CPT-16.18). Each is undone as `undo_forecast_write` says. Whether the write undoes is not read
/// here: the caller read it.
pub async fn undo_forecast_entries<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    written: &[ChangeEntry],
) -> Result<Outcome<Undone>, E>
where
    S: ForecastRepository<Error = E>,
{
    for entry in written.iter().rev() {
        let undone = match entry.action() {
            ChangeAction::Created => remove_what_it_started(stores, entries, entry).await?,
            ChangeAction::Changed => change_back(stores, entries, entry).await?,
            ChangeAction::Deleted => bring_back(stores, entries, entry).await?,
        };
        if let Outcome::Undo(refusal) = undone {
            return Ok(Outcome::Undo(refusal));
        }
    }
    Ok(Outcome::Commit(Ok(())))
}

fn gone() -> Outcome<Undone> {
    undone_with(undo_refused(
        UndoOutcome::Gone,
        "the forecast is gone since",
    ))
}

/// Removes the forecast the write started, with its entry.
async fn remove_what_it_started<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    entry: &ChangeEntry,
) -> Result<Outcome<Undone>, E>
where
    S: ForecastRepository<Error = E>,
{
    let id = read_or_refuse!(ValuesBefore::of_the_entry(entry).id());
    let Some(before) = stores.find_forecast_for_change().await? else {
        return Ok(gone());
    };
    if uuid::Uuid::from(before.id()) != id || !stores.remove_forecast(before.id()).await? {
        return Ok(gone());
    }
    let fields = &ForecastField::ALL;
    entries.record_lead(JOURNALED_FORECAST.deleted(id.to_string(), fields, &before));
    Ok(Outcome::Commit(Ok(())))
}

/// Gives the settings the write changed the value each had before, with its entry.
async fn change_back<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    entry: &ChangeEntry,
) -> Result<Outcome<Undone>, E>
where
    S: ForecastRepository<Error = E>,
{
    let change = read_or_refuse!(change_of(entry));
    Ok(
        match change_with_its_entry(stores, entries, change).await? {
            Outcome::Commit(Ok(_)) => Outcome::Commit(Ok(())),
            Outcome::Undo(Ok(_)) => Outcome::Undo(Ok(())),
            Outcome::Commit(Err(refusal)) | Outcome::Undo(Err(refusal)) => match refusal.outcome {
                ChangeForecastOutcome::NoForecast => gone(),
                outcome => Outcome::Undo(Err(Refusal {
                    outcome: UndoForecastWriteOutcome::ForecastNotChanged(outcome),
                    message: refusal.message,
                })),
            },
        },
    )
}

/// Brings back the forecast the write removed, under its identifier and with every setting it had,
/// with its entry.
async fn bring_back<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    entry: &ChangeEntry,
) -> Result<Outcome<Undone>, E>
where
    S: ForecastRepository<Error = E>,
{
    let id = read_or_refuse!(ValuesBefore::of_the_entry(entry).id());
    let change = read_or_refuse!(change_of(entry));
    let Some(first_month) = change.first_month else {
        return Ok(undone_with(unreadable(
            entry,
            name_of(ForecastField::FirstMonth),
        )));
    };
    let forecast = match Forecast::started(id.into(), first_month).changed_by(change) {
        Ok(changing) => changing.forecast,
        Err(refusal) => {
            return Ok(Outcome::Undo(Err(Refusal {
                outcome: UndoForecastWriteOutcome::ForecastNotChanged(refusal.outcome.into()),
                message: refusal.message,
            })));
        }
    };
    if stores.find_forecast_for_change().await?.is_some()
        || stores.add_forecast(&forecast).await? == ForecastAddition::AlreadyStarted
    {
        let message = "the station has started another forecast since";
        return Ok(undone_with(undo_refused(UndoOutcome::PlaceTaken, message)));
    }
    let fields = &ForecastField::ALL;
    entries.record_lead(JOURNALED_FORECAST.created(id.to_string(), fields, &forecast));
    Ok(Outcome::Commit(Ok(())))
}

fn name_of(field: ForecastField) -> &'static str {
    (JOURNALED_FORECAST.name_of)(field)
}

fn unreadable(entry: &ChangeEntry, field: &str) -> Refusal<UndoOutcome> {
    undo_refused(
        UndoOutcome::Unreadable,
        format!(
            "the entry of the {} {} does not hold the field {field} as it is journaled",
            entry.object_kind(),
            entry.object_id()
        ),
    )
}

/// The settings an entry holds, each with the value it had before the entry: every setting of a
/// forecast removed, those a change changed.
fn change_of(entry: &ChangeEntry) -> Result<ForecastChange, Refusal<UndoOutcome>> {
    let before = ValuesBefore::of_the_entry(entry);
    let mut change = ForecastChange::default();
    for field in ForecastField::ALL {
        let name = name_of(field);
        if !entry.fields().iter().any(|told| told.name() == name) {
            continue;
        }
        let unreadable = || unreadable(entry, name);
        match field {
            ForecastField::FirstMonth => {
                let month = Month::parse(before.text(name)?).ok_or_else(unreadable)?;
                change.first_month = Some(month);
            }
            ForecastField::ContributionRate => {
                change.contribution_rate = Some(before.optional_ratio(name)?);
            }
            ForecastField::ContributionBase => {
                let base = ContributionBase::of_key(before.text(name)?).ok_or_else(unreadable)?;
                change.contribution_base = Some(base);
            }
            ForecastField::NetPayAimedFor => {
                let pay = before.optional_ratio(name)?.map(Amount::of_euros);
                change.net_pay_aimed_for = Some(pay);
            }
            ForecastField::Hours => {
                change.hours = Some(hours_before(entry, name).ok_or_else(unreadable)?);
            }
            ForecastField::ChangeOfTheSecondYear => {
                change.change_of_the_second_year = Some(before.ratio(name)?);
            }
            ForecastField::ChangeOfTheThirdYear => {
                change.change_of_the_third_year = Some(before.ratio(name)?);
            }
        }
    }
    Ok(change)
}

/// The hours of the twelve months an entry holds before it, as `journaled_ratio` writes each, or
/// none for `null`; nothing when they are of another shape.
fn hours_before(entry: &ChangeEntry, name: &str) -> Option<Option<HoursOfTheMonths>> {
    let told = entry.fields().iter().find(|told| told.name() == name)?;
    let months = match told.before()? {
        Value::Null => return Some(None),
        Value::Array(months) if months.len() == MONTHS_IN_A_YEAR => months,
        _ => return None,
    };
    let hours: Option<Vec<Ratio>> = months.iter().map(ratio_of).collect();
    hours?.try_into().ok().map(Some)
}

fn ratio_of(value: &Value) -> Option<Ratio> {
    let wire = RatioWireForm {
        numerator: value.get("numerator")?.as_str()?.to_string(),
        denominator: value.get("denominator")?.as_str()?.to_string(),
    };
    wire.read().ok()
}
