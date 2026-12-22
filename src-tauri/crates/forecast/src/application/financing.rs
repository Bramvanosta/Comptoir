//! The use cases of the financing of the forecast: a loan or an aid added, changed, deleted and
//! listed, the loans then the aids, and the start read, what it needs and what pays it. Each
//! write is journaled as `forecast-financing` (`investment_journal.rs`), the loan or the aid the
//! lead of its write. The own contribution is a setting of the forecast (`change_forecast`).

use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::Refusal;

use super::charges::list_charges;
use super::forecast::NO_FORECAST_MESSAGE;
use super::investment_journal::JOURNALED_FINANCING;
use super::investments::{InvestmentWritePorts, list_investments};
use super::ports::{
    ChargeReading, FinancingReading, FinancingRepository, ForecastReading, ForecastRepository,
    InvestmentReading, NamedAddition,
};
use crate::domain::assumption::AssumptionSource;
use crate::domain::financing::{
    AID_MONTH_MESSAGE, FINANCING_NAME_TAKEN_MESSAGE, Financing, FinancingDescription,
    FinancingField, FinancingId, FinancingKind, FinancingOutcome, TheStart, by_kind,
};
use crate::domain::forecast::{Forecast, ForecastId};

/// The message of a loan or an aid none has.
pub const UNKNOWN_FINANCING_MESSAGE: &str = "no loan nor aid of the forecast has this identifier";

type Written<T> = Result<T, Refusal<FinancingOutcome>>;

fn refusal(outcome: FinancingOutcome, message: &str) -> Refusal<FinancingOutcome> {
    Refusal {
        outcome,
        message: message.to_string(),
    }
}

fn unknown_financing() -> Refusal<FinancingOutcome> {
    refusal(
        FinancingOutcome::UnknownFinancing,
        UNKNOWN_FINANCING_MESSAGE,
    )
}

fn name_taken() -> Refusal<FinancingOutcome> {
    refusal(FinancingOutcome::NameTaken, FINANCING_NAME_TAKEN_MESSAGE)
}

fn name_taken_by_another(financing: &[Financing], one: &Financing) -> bool {
    (financing.iter()).any(|other| other.id() != one.id() && other.name() == one.name())
}

/// An aid paid in a month of the three years of the forecast, refused `invalid_month` otherwise.
fn in_the_years_of(forecast: &Forecast, financing: &Financing) -> Written<()> {
    if financing.is_in_the_years_from(forecast.first_month()) {
        return Ok(());
    }
    Err(refusal(FinancingOutcome::InvalidMonth, AID_MONTH_MESSAGE))
}

/// The loan or the aid a person adds, under the identifier the core made for it, and who adds it,
/// as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddFinancingRequest {
    pub id: FinancingId,
    pub name: String,
    pub kind: FinancingKind,
    pub source: AssumptionSource,
    pub note: Option<String>,
    pub actor: Actor,
}

/// Adds a loan or an aid to the forecast, after the others, and records its creation in the
/// change journal with every field of its kind, as the lead of the write, both as one unit.
/// Refused by the rules of a loan or an aid first (`Financing::define`: `invalid_loan` for a loan
/// of no month, a deferral longer than 24 months or a rate below zero), then a station without a
/// forecast, an aid in a month outside the three years of the forecast (`invalid_month`) and a
/// name another loan or aid has. Nothing is written on a refusal. Gives the loan or the aid.
pub async fn add_financing<U>(
    ports: InvestmentWritePorts<'_, U>,
    request: AddFinancingRequest,
) -> Result<Written<Financing>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ForecastRepository<Error = U::Error> + FinancingRepository<Error = U::Error>,
{
    let AddFinancingRequest {
        id,
        name,
        kind,
        source,
        note,
        actor,
    } = request;
    // The forecast is read in the unit: until then, the loan or the aid is checked under none.
    let checked = match Financing::define(FinancingDescription {
        id,
        forecast_id: ForecastId::from(uuid::Uuid::nil()),
        name,
        kind,
        source,
        note,
    }) {
        Ok(financing) => financing,
        Err(refused) => return Ok(Err(refused)),
    };
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let Some(forecast) = stores.find_forecast_for_change().await? else {
            let no_forecast = refusal(FinancingOutcome::NoForecast, NO_FORECAST_MESSAGE);
            return Ok(Outcome::Undo(Err(no_forecast)));
        };
        let financing = checked.clone().in_the_forecast(forecast.id());
        if let Err(refused) = in_the_years_of(&forecast, &financing) {
            return Ok(Outcome::Undo(Err(refused)));
        }
        let kept = stores.find_financing_for_change().await?;
        if name_taken_by_another(&kept, &financing)
            || stores.add_financing(&financing).await? == NamedAddition::NameTaken
        {
            return Ok(Outcome::Undo(Err(name_taken())));
        }
        let fields = FinancingField::of_the_kind(financing.kind().key());
        let id = financing.id().to_string();
        entries.record_lead(JOURNALED_FINANCING.created(id, &fields, &financing));
        Ok(Outcome::Commit(Ok(financing)))
    };
    ports.writes.run(&actor, work).await
}

/// What a person changes of a loan or an aid: only what is given changes. A note given as none is
/// taken away; a kind given replaces the whole kind.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FinancingChange {
    pub name: Option<String>,
    pub kind: Option<FinancingKind>,
    pub source: Option<AssumptionSource>,
    pub note: Option<Option<String>>,
}

/// A loan or an aid once changed, with the fields whose value differs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FinancingChanging {
    pub financing: Financing,
    pub changed_fields: Vec<FinancingField>,
}

/// What changes of a loan or an aid, and who changes it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeFinancingRequest {
    pub id: FinancingId,
    pub change: FinancingChange,
    pub actor: Actor,
}

/// Changes what a change gives of a loan or an aid, and records in the change journal the fields
/// whose value differs, each before and after, both as one unit. Refused `unknown_financing`,
/// then by the rules of a loan or an aid, then, when a kind is given, an aid in a month outside
/// the three years, and a name another has. A change that changes nothing records nothing; a
/// refused one writes nothing.
pub async fn change_financing<U>(
    ports: InvestmentWritePorts<'_, U>,
    request: ChangeFinancingRequest,
) -> Result<Written<FinancingChanging>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ForecastRepository<Error = U::Error> + FinancingRepository<Error = U::Error>,
{
    let ChangeFinancingRequest { id, change, actor } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let kept = stores.find_financing_for_change().await?;
        let Some(before) = kept.iter().find(|one| one.id() == id).cloned() else {
            return Ok(Outcome::Undo(Err(unknown_financing())));
        };
        let was = before.description();
        let after = match before.redefined(FinancingDescription {
            name: change.name.clone().unwrap_or(was.name.clone()),
            kind: change.kind.clone().unwrap_or(was.kind.clone()),
            source: change.source.unwrap_or(was.source),
            note: change.note.clone().unwrap_or(was.note.clone()),
            ..was
        }) {
            Ok(after) => after,
            Err(refused) => return Ok(Outcome::Undo(Err(refused))),
        };
        if change.kind.is_some() {
            let Some(forecast) = stores.find_forecast_for_change().await? else {
                let no_forecast = refusal(FinancingOutcome::NoForecast, NO_FORECAST_MESSAGE);
                return Ok(Outcome::Undo(Err(no_forecast)));
            };
            if let Err(refused) = in_the_years_of(&forecast, &after) {
                return Ok(Outcome::Undo(Err(refused)));
            }
        }
        if name_taken_by_another(&kept, &after) {
            return Ok(Outcome::Undo(Err(name_taken())));
        }
        let changed_fields = before.fields_that_differ(&after);
        if changed_fields.is_empty() {
            return Ok(Outcome::Commit(Ok(FinancingChanging {
                financing: before,
                changed_fields,
            })));
        }
        if !stores.replace_financing(&after).await? {
            return Ok(Outcome::Undo(Err(unknown_financing())));
        }
        let id = after.id().to_string();
        entries.record_lead(JOURNALED_FINANCING.changed(id, &changed_fields, &before, &after));
        Ok(Outcome::Commit(Ok(FinancingChanging {
            financing: after,
            changed_fields,
        })))
    };
    ports.writes.run(&actor, work).await
}

/// The loan or the aid a person names, and who writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FinancingRequest {
    pub id: FinancingId,
    pub actor: Actor,
}

/// Deletes a loan or an aid, and records its deletion in the change journal with every field of
/// its kind, both as one unit, so that the undo of the write brings it back under its identifier.
/// Refused `unknown_financing`, nothing written. Gives it as it was.
pub async fn delete_financing<U>(
    ports: InvestmentWritePorts<'_, U>,
    request: FinancingRequest,
) -> Result<Written<Financing>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: FinancingRepository<Error = U::Error>,
{
    let FinancingRequest { id, actor } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let kept = stores.find_financing_for_change().await?;
        let Some(financing) = kept.into_iter().find(|one| one.id() == id) else {
            return Ok(Outcome::Undo(Err(unknown_financing())));
        };
        if !stores.remove_financing(id).await? {
            return Ok(Outcome::Undo(Err(unknown_financing())));
        }
        let fields = FinancingField::of_the_kind(financing.kind().key());
        entries.record_lead(JOURNALED_FINANCING.deleted(id.to_string(), &fields, &financing));
        Ok(Outcome::Commit(Ok(financing)))
    };
    ports.writes.run(&actor, work).await
}

/// The loans and the aids of the forecast, read outside any unit: the loans, then the aids, each
/// in the order they were added.
pub async fn list_financing<R: FinancingReading>(
    financing: &R,
) -> Result<Vec<Financing>, R::Error> {
    Ok(by_kind(financing.list_financing().await?))
}

/// The start of the forecast (`TheStart::of`): the investments kept and the start of the charges,
/// the own contribution and the loans, what is left on the account and the aids in their months;
/// none before the forecast is started.
pub async fn read_the_start<R, E>(forecast: &R) -> Result<Option<TheStart>, E>
where
    R: ForecastReading<Error = E>
        + InvestmentReading<Error = E>
        + ChargeReading<Error = E>
        + FinancingReading<Error = E>,
{
    let Some(started) = forecast.find_forecast().await? else {
        return Ok(None);
    };
    let investments = list_investments(forecast).await?;
    let charges = list_charges(forecast).await?;
    let financing = list_financing(forecast).await?;
    Ok(Some(TheStart::of(
        &started,
        &investments,
        &charges,
        &financing,
    )))
}
