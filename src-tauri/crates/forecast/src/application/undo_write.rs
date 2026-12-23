//! The undo of a write of the forecast from the change journal (CPT-16.1), which each later ticket
//! of the forecast extends to its objects.

use comptoir_journal::{
    Actor, ChangeAction, ChangeEntry, DeletionReading, Entries, JournalWrite, LatestWriteReading,
    Outcome, OwnedBy, UndoOutcome, ValuesBefore, WriteFailure, WriteId, WriteToUndoReading,
    WriteUnit, nothing_to_undo, undo_refused, unless_it_wrote_nothing,
};
use comptoir_kernel::{Amount, Refusal};
use serde_json::Value;

use super::charge_journal::{CHARGE_OBJECT_KIND, STAFF_MEMBER_OBJECT_KIND};
use super::forecast::{
    ChangeForecastOutcome, FORECAST_OBJECT_KIND, JOURNALED_FORECAST, change_with_its_entry,
};
use super::investment_journal::{FINANCING_OBJECT_KIND, INVESTMENT_OBJECT_KIND};
use super::ports::{
    ChargeRepository, FinancingRepository, ForecastAddition, ForecastRepository,
    InvestmentRepository, SaleAddition, SaleRepository, ScenarioRepository, StaffRepository,
};
use super::sale_journal::{
    ALL_FIELDS, FlatSale, JOURNALED_SALE, SALE_OBJECT_KIND, months_of, name_of as sale_field_name,
};
use super::scenario_journal::SCENARIO_OBJECT_KIND;
use crate::domain::calendar::{Season, SeasonsOfTheMonths};
use crate::domain::charge::{ChargeId, ChargeOutcome};
use crate::domain::financing::{FinancingId, FinancingOutcome};
use crate::domain::forecast::{
    ContributionBase, Forecast, ForecastChange, ForecastField, HoursOfTheMonths,
};
use crate::domain::investment::{InvestmentId, InvestmentOutcome};
use crate::domain::month::Month;
use crate::domain::sale::{Sale, SaleField, SaleId, SaleOutcome};
use crate::domain::scenario::{ScenarioChangeId, ScenarioId, ScenarioOutcome};
use crate::domain::staff::{StaffMemberId, StaffOutcome};
use crate::domain::vat::VatPeriod;

/// Why the undo of a write of the forecast is refused: a refusal of the undo, or the refusal of
/// the change back of what it changed, by the rules of the forecast.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UndoForecastWriteOutcome {
    /// The undo is refused: `changed_since`, `not_undoable`, `nothing_to_undo`, `across_contexts`,
    /// `gone`, `place_taken` and `unreadable`.
    Undo(UndoOutcome),
    /// The forecast the write changed is refused its change back.
    ForecastNotChanged(ChangeForecastOutcome),
    /// The sale the write changed or deleted is refused its change back, by the rules of a sale.
    SaleNotChanged(SaleOutcome),
    /// The charge the write changed or deleted is refused its change back, by the rules of a
    /// charge.
    ChargeNotChanged(ChargeOutcome),
    /// The person of the staff the write changed or deleted is refused their change back, by the
    /// rules of a person of the staff.
    StaffMemberNotChanged(StaffOutcome),
    /// The investment the write changed or deleted is refused its change back, by the rules of an
    /// investment.
    InvestmentNotChanged(InvestmentOutcome),
    /// The loan or the aid the write changed or deleted is refused its change back, by its rules.
    FinancingNotChanged(FinancingOutcome),
    /// The scenario the write changed or deleted is refused its change back, by the rules of a
    /// scenario.
    ScenarioNotChanged(ScenarioOutcome),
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

/// What belongs to an object of the forecast, each later ticket adding the objects the forecast
/// holds: a sale, a charge, a person of the staff, an investment, a loan and an aid name their
/// forecast by `forecastId`, so that one added since the forecast was started is a later change of
/// that start; so does a scenario.
pub const FORECAST_OWNED: [OwnedBy; 6] = [
    OwnedBy {
        object_kind: SALE_OBJECT_KIND,
        field: "forecastId",
        or_changing: None,
    },
    OwnedBy {
        object_kind: CHARGE_OBJECT_KIND,
        field: "forecastId",
        or_changing: None,
    },
    OwnedBy {
        object_kind: STAFF_MEMBER_OBJECT_KIND,
        field: "forecastId",
        or_changing: None,
    },
    OwnedBy {
        object_kind: INVESTMENT_OBJECT_KIND,
        field: "forecastId",
        or_changing: None,
    },
    OwnedBy {
        object_kind: FINANCING_OBJECT_KIND,
        field: "forecastId",
        or_changing: None,
    },
    OwnedBy {
        object_kind: SCENARIO_OBJECT_KIND,
        field: "forecastId",
        or_changing: None,
    },
];

/// The kinds of the objects of the forecast. A write that holds an object of another kind is a
/// write across contexts.
pub const FORECAST_KINDS: [&str; 7] = [
    FORECAST_OBJECT_KIND,
    SALE_OBJECT_KIND,
    CHARGE_OBJECT_KIND,
    STAFF_MEMBER_OBJECT_KIND,
    INVESTMENT_OBJECT_KIND,
    FINANCING_OBJECT_KIND,
    SCENARIO_OBJECT_KIND,
];

/// Undoes a write of the forecast from the change journal (CPT-16.1), in one unit journaled as the
/// undo of that write, so that undoing the undo brings it back. The write is read inside the unit:
/// it undoes until a later write still in effect, other than its own undo, changed one of its
/// objects (`changed_since`, naming that write); a write of the system does not undo
/// (`not_undoable`).
///
/// Each entry of the write is undone, the latest first: the forecast it started is removed, the
/// settings it changed take the value each had before, and the forecast it removed comes back
/// under its identifier, refused `place_taken` when the station has started another since. A sale
/// it added is deleted; a sale it changed takes back the value each field had before, through the
/// rules of a sale; a sale it deleted comes back after the others with its basket, its pieces or
/// its shares under their identifiers, refused `name_taken` when another sale has its name since
/// and `gone` when the forecast is. Whether the products of a sale are still sold on its channel
/// is not read: its unit says those that are not. A charge or a person of the staff is undone as a
/// sale is, a charge deleted coming back with its dated changes under their identifiers (`charges`
/// below), and an investment, a loan and an aid as a person of the staff is (`investments`
/// below), and a scenario as a charge is, a scenario deleted coming back with its changes under
/// their identifiers (`scenarios` below). A write that holds an object of another context is not undone here
/// (`across_contexts`): its undo goes across the contexts (CPT-16.18).
pub async fn undo_forecast_write<U>(
    ports: UndoForecastWritePorts<'_, U>,
    request: UndoForecastWriteRequest,
) -> Result<Undone, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ForecastRepository<Error = U::Error>
        + SaleRepository<Error = U::Error>
        + ChargeRepository<Error = U::Error>
        + StaffRepository<Error = U::Error>
        + InvestmentRepository<Error = U::Error>
        + FinancingRepository<Error = U::Error>
        + ScenarioRepository<Error = U::Error>
        + WriteToUndoReading<Error = U::Error>,
{
    let UndoForecastWriteRequest { write, actor } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let done = undo_with_their_entries(stores, entries, write).await?;
        Ok(unless_it_wrote_nothing(entries, done, refused))
    };
    ports.writes.run(&actor, work).await
}

/// What a deletion undone from its banner removed: a sale, a charge, a person of the staff, an
/// investment, a loan or an aid, or a scenario of the forecast, by its identifier; or a change of
/// a scenario (CPT-27.24), by its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeletedForecastObject {
    Sale(SaleId),
    Charge(ChargeId),
    StaffMember(StaffMemberId),
    Investment(InvestmentId),
    Financing(FinancingId),
    Scenario(ScenarioId),
    ScenarioChange(ScenarioChangeId),
}

/// The kind of a change of a scenario as the refusal of its undo names it: a change is no object
/// of the journal, its scenario is.
const SCENARIO_CHANGE_KIND: &str = "forecast-scenario-change";

impl DeletedForecastObject {
    /// The kind of the object as the change journal names it, and its identifier.
    fn told(self) -> (&'static str, String) {
        match self {
            Self::Sale(id) => (SALE_OBJECT_KIND, id.to_string()),
            Self::Charge(id) => (CHARGE_OBJECT_KIND, id.to_string()),
            Self::StaffMember(id) => (STAFF_MEMBER_OBJECT_KIND, id.to_string()),
            Self::Investment(id) => (INVESTMENT_OBJECT_KIND, id.to_string()),
            Self::Financing(id) => (FINANCING_OBJECT_KIND, id.to_string()),
            Self::Scenario(id) => (SCENARIO_OBJECT_KIND, id.to_string()),
            Self::ScenarioChange(id) => (SCENARIO_CHANGE_KIND, id.to_string()),
        }
    }
}

/// Whether the change of a scenario identified `change` is in a list of changes as the journal
/// keeps it.
fn holds_the_change(changes: Option<&Value>, change: &str) -> bool {
    (changes.and_then(Value::as_array)).is_some_and(|changes| {
        (changes.iter()).any(|one| one.get("id").and_then(Value::as_str) == Some(change))
    })
}

/// Whether a write removed the change `change` from the scenario `scenario`: its entry of the
/// scenario changed its changes from a list that held it to one that does not.
fn removed_the_change(write: &JournalWrite, scenario: &str, change: &str) -> bool {
    (write.entries().iter()).any(|recorded| {
        let entry = &recorded.entry;
        entry.object_kind() == SCENARIO_OBJECT_KIND
            && entry.object_id() == scenario
            && entry.action() == ChangeAction::Changed
            && (entry.fields().iter()).any(|field| {
                field.name() == "changes"
                    && holds_the_change(field.before(), change)
                    && !holds_the_change(field.after(), change)
            })
    })
}

/// The deletion a person undoes from its banner, by what it removed, and who undoes it, as the
/// change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndoForecastDeletionRequest {
    pub object: DeletedForecastObject,
    pub actor: Actor,
}

/// Undoes the deletion of a sale (CPT-27.21), a charge or a person of the staff (CPT-27.22), an
/// investment, a loan or an aid (CPT-27.32), or a scenario (CPT-27.24) from its banner: the write
/// that deleted it, read inside the unit, is undone whole as `undo_forecast_write` undoes it,
/// journaled as its undo, a charge coming back with its dated changes and a scenario with its
/// changes under their identifiers. Refused `nothing_to_undo` when the journal holds no deletion
/// of the object, or when it came back since. A change removed from a scenario (CPT-27.24) comes
/// back the same way, by the write that removed it, while that write is the latest of its
/// scenario; refused `nothing_to_undo` otherwise.
pub async fn undo_forecast_deletion<U>(
    ports: UndoForecastWritePorts<'_, U>,
    request: UndoForecastDeletionRequest,
) -> Result<Undone, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ForecastRepository<Error = U::Error>
        + SaleRepository<Error = U::Error>
        + ChargeRepository<Error = U::Error>
        + StaffRepository<Error = U::Error>
        + InvestmentRepository<Error = U::Error>
        + FinancingRepository<Error = U::Error>
        + ScenarioRepository<Error = U::Error>
        + WriteToUndoReading<Error = U::Error>
        + DeletionReading<Error = U::Error>
        + LatestWriteReading<Error = U::Error>,
{
    let UndoForecastDeletionRequest { object, actor } = request;
    let (kind, id) = object.told();
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let write = match object {
            DeletedForecastObject::ScenarioChange(_) => {
                let mut removal = None;
                for scenario in stores.find_scenarios_for_change().await? {
                    let scenario = scenario.id().to_string();
                    let latest = stores
                        .latest_write_of(SCENARIO_OBJECT_KIND, &scenario)
                        .await?;
                    if let Some(latest) = latest
                        && removed_the_change(&latest, &scenario, &id)
                    {
                        removal = Some(latest.id());
                        break;
                    }
                }
                removal
            }
            _ => (stores.unit_of_the_deletion_of(kind, &id).await?).map(|unit| unit.write()),
        };
        let Some(write) = write else {
            return Ok(undone_with(nothing_to_undo(kind, &id)));
        };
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
    S: ForecastRepository<Error = E>
        + SaleRepository<Error = E>
        + ChargeRepository<Error = E>
        + StaffRepository<Error = E>
        + InvestmentRepository<Error = E>
        + FinancingRepository<Error = E>
        + ScenarioRepository<Error = E>
        + WriteToUndoReading<Error = E>,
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
    S: ForecastRepository<Error = E>
        + SaleRepository<Error = E>
        + ChargeRepository<Error = E>
        + StaffRepository<Error = E>
        + InvestmentRepository<Error = E>
        + FinancingRepository<Error = E>
        + ScenarioRepository<Error = E>,
{
    for entry in written.iter().rev() {
        let undone = match (entry.object_kind(), entry.action()) {
            (SALE_OBJECT_KIND, ChangeAction::Created) => {
                remove_the_sale(stores, entries, entry).await?
            }
            (SALE_OBJECT_KIND, ChangeAction::Changed) => {
                change_the_sale_back(stores, entries, entry).await?
            }
            (SALE_OBJECT_KIND, ChangeAction::Deleted) => {
                bring_the_sale_back(stores, entries, entry).await?
            }
            (CHARGE_OBJECT_KIND | STAFF_MEMBER_OBJECT_KIND, _) => {
                charges::undo_the_entry(stores, entries, entry).await?
            }
            (INVESTMENT_OBJECT_KIND | FINANCING_OBJECT_KIND, _) => {
                investments::undo_the_entry(stores, entries, entry).await?
            }
            (SCENARIO_OBJECT_KIND, _) => scenarios::undo_the_entry(stores, entries, entry).await?,
            (_, ChangeAction::Created) => remove_what_it_started(stores, entries, entry).await?,
            (_, ChangeAction::Changed) => change_back(stores, entries, entry).await?,
            (_, ChangeAction::Deleted) => bring_back(stores, entries, entry).await?,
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
            ForecastField::DaysOpen => {
                let told = the_value_before(entry, name).ok_or_else(unreadable)?;
                change.days_open = Some(months_of(told).ok_or_else(unreadable)?);
            }
            ForecastField::Seasons => {
                let told = the_value_before(entry, name).ok_or_else(unreadable)?;
                change.seasons = Some(seasons_of(told).ok_or_else(unreadable)?);
            }
            ForecastField::OwnContribution => {
                change.own_contribution = Some(Amount::of_euros(before.ratio(name)?));
            }
            ForecastField::PurchasesVatRate => {
                change.purchases_vat_rate = Some(before.ratio(name)?);
            }
            ForecastField::VatPeriod => {
                let period = VatPeriod::of_key(before.text(name)?).ok_or_else(unreadable)?;
                change.vat_period = Some(period);
            }
            ForecastField::Presentation => {
                change.presentation = Some(before.optional_text(name)?.map(str::to_string));
            }
            ForecastField::Activity => {
                change.activity = Some(before.optional_text(name)?.map(str::to_string));
            }
            ForecastField::Place => {
                change.place = Some(before.optional_text(name)?.map(str::to_string));
            }
            ForecastField::Opening => {
                change.opening = Some(before.optional_text(name)?.map(str::to_string));
            }
            ForecastField::Status => {
                change.status = Some(before.optional_text(name)?.map(str::to_string));
            }
        }
    }
    Ok(change)
}

/// The value a field of an entry holds before it.
fn the_value_before<'a>(entry: &'a ChangeEntry, name: &str) -> Option<&'a Value> {
    let told = entry.fields().iter().find(|told| told.name() == name)?;
    told.before()
}

/// The seasons of the twelve months as the journal keeps them, each a key or `null`; nothing when
/// they are of another shape.
fn seasons_of(value: &Value) -> Option<SeasonsOfTheMonths> {
    let months = value.as_array()?;
    let read: Option<Vec<Option<Season>>> = months
        .iter()
        .map(|season| match season {
            Value::Null => Some(None),
            key => Season::of_key(key.as_str()?).map(Some),
        })
        .collect();
    read?.try_into().ok()
}

/// The hours of the twelve months an entry holds before it, as `journaled_ratio` writes each, or
/// none for `null`; nothing when they are of another shape.
fn hours_before(entry: &ChangeEntry, name: &str) -> Option<Option<HoursOfTheMonths>> {
    let told = entry.fields().iter().find(|told| told.name() == name)?;
    match told.before()? {
        Value::Null => Some(None),
        months => months_of(months).map(Some),
    }
}

// The sales of the forecast.

fn sale_not_changed(refusal: Refusal<SaleOutcome>) -> Outcome<Undone> {
    Outcome::Undo(Err(Refusal {
        outcome: UndoForecastWriteOutcome::SaleNotChanged(refusal.outcome),
        message: refusal.message,
    }))
}

fn sale_gone() -> Outcome<Undone> {
    undone_with(undo_refused(UndoOutcome::Gone, "the sale is gone since"))
}

fn sale_name_taken() -> Outcome<Undone> {
    undone_with(undo_refused(
        UndoOutcome::NameTaken,
        "another sale of the forecast has its name since",
    ))
}

/// The sale an entry is about, as the stores hold it now.
async fn the_sale<S: SaleRepository>(
    stores: &mut S,
    entry: &ChangeEntry,
) -> Result<Option<Sale>, S::Error> {
    let sales = stores.find_sales_for_change().await?;
    Ok(sales
        .into_iter()
        .find(|sale| sale.id().to_string() == entry.object_id()))
}

/// The fields of a sale, as they are, with the values an entry holds before it set on them.
fn with_the_values_before(
    mut flat: FlatSale,
    entry: &ChangeEntry,
) -> Result<FlatSale, Refusal<UndoOutcome>> {
    for told in entry.fields() {
        let Some(field) = ALL_FIELDS
            .into_iter()
            .find(|&field| sale_field_name(field) == told.name())
        else {
            return Err(unreadable(entry, told.name()));
        };
        let before = told.before().unwrap_or(&Value::Null);
        flat.set(field, before)
            .ok_or_else(|| unreadable(entry, told.name()))?;
    }
    Ok(flat)
}

/// The sale the fields hold under the identifier of the entry, by the rules of a sale.
fn sale_of(
    flat: FlatSale,
    entry: &ChangeEntry,
) -> Result<Result<Sale, Outcome<Undone>>, Refusal<UndoOutcome>> {
    let id = ValuesBefore::of_the_entry(entry).id()?;
    let Some(description) = flat.description(id.into()) else {
        return Err(unreadable(entry, sale_field_name(SaleField::Way)));
    };
    Ok(Sale::define(description).map_err(sale_not_changed))
}

/// Deletes the sale the write added, with its entry.
async fn remove_the_sale<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    entry: &ChangeEntry,
) -> Result<Outcome<Undone>, E>
where
    S: SaleRepository<Error = E>,
{
    let Some(sale) = the_sale(stores, entry).await? else {
        return Ok(sale_gone());
    };
    if !stores.remove_sale(sale.id()).await? {
        return Ok(sale_gone());
    }
    let fields = SaleField::of_the_way(sale.way().kind());
    entries.record_lead(JOURNALED_SALE.deleted(sale.id().to_string(), &fields, &sale));
    Ok(Outcome::Commit(Ok(())))
}

/// Gives the fields of the sale the write changed the value each had before, with its entry.
async fn change_the_sale_back<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    entry: &ChangeEntry,
) -> Result<Outcome<Undone>, E>
where
    S: SaleRepository<Error = E>,
{
    let Some(now) = the_sale(stores, entry).await? else {
        return Ok(sale_gone());
    };
    let flat = read_or_refuse!(with_the_values_before(FlatSale::of(&now), entry));
    let before = match read_or_refuse!(sale_of(flat, entry)) {
        Ok(sale) => sale,
        Err(refused) => return Ok(refused),
    };
    let sales = stores.find_sales_for_change().await?;
    if sales
        .iter()
        .any(|other| other.id() != before.id() && other.name() == before.name())
    {
        return Ok(sale_name_taken());
    }
    let fields = now.fields_that_differ(&before);
    if fields.is_empty() {
        return Ok(Outcome::Commit(Ok(())));
    }
    if !stores.replace_sale(&before).await? {
        return Ok(sale_gone());
    }
    let id = before.id().to_string();
    entries.record_lead(JOURNALED_SALE.changed(id, &fields, &now, &before));
    Ok(Outcome::Commit(Ok(())))
}

/// Brings back the sale the write deleted, under its identifier and with every field it had, its
/// lines under theirs, with its entry.
async fn bring_the_sale_back<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    entry: &ChangeEntry,
) -> Result<Outcome<Undone>, E>
where
    S: ForecastRepository<Error = E> + SaleRepository<Error = E>,
{
    let flat = read_or_refuse!(with_the_values_before(FlatSale::default(), entry));
    let sale = match read_or_refuse!(sale_of(flat, entry)) {
        Ok(sale) => sale,
        Err(refused) => return Ok(refused),
    };
    let forecast = stores.find_forecast_for_change().await?;
    if forecast.is_none_or(|forecast| forecast.id() != sale.forecast_id()) {
        return Ok(sale_gone());
    }
    let sales = stores.find_sales_for_change().await?;
    if sales.iter().any(|other| other.id() == sale.id()) {
        let message = "a sale of this identifier is back already";
        return Ok(undone_with(undo_refused(UndoOutcome::PlaceTaken, message)));
    }
    if sales.iter().any(|other| other.name() == sale.name())
        || stores.add_sale(&sale).await? == SaleAddition::NameTaken
    {
        return Ok(sale_name_taken());
    }
    let fields = SaleField::of_the_way(sale.way().kind());
    entries.record_lead(JOURNALED_SALE.created(sale.id().to_string(), &fields, &sale));
    Ok(Outcome::Commit(Ok(())))
}

// The charges and the staff of the forecast, which read the macro above.
mod charges;
// The investments and the financing of the forecast, which read the macro above.
mod investments;
// The scenarios of the forecast, which read the macro above.
mod scenarios;
