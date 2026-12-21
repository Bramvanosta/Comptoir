//! The undo of the entries of an investment, a loan and an aid of the forecast: one the write
//! added is removed, one it changed takes back the value each field had before, through its rules,
//! and one it deleted comes back after the others under its identifier, refused `name_taken` when
//! another has its name since and `gone` when the forecast is. Whether an aid's month is still one
//! of the three years is not read: an aid outside them is paid in none.

use comptoir_journal::{ChangeAction, ChangeEntry, Entries, Outcome, UndoOutcome, ValuesBefore};
use comptoir_kernel::Refusal;

use super::charges::{before_of, gone, name_taken, not_changed, place_taken};
use super::{UndoForecastWriteOutcome, Undone, undone_with, unreadable};
use crate::application::investment_journal::{
    FINANCING_OBJECT_KIND, FlatFinancing, FlatInvestment, JOURNALED_FINANCING,
    JOURNALED_INVESTMENT, financing_field_name, investment_field_name,
};
use crate::application::ports::{
    FinancingRepository, ForecastRepository, InvestmentRepository, NamedAddition,
};
use crate::domain::financing::{Financing, FinancingField};
use crate::domain::investment::{Investment, InvestmentField};

const AN_INVESTMENT: &str = "investment";
const THE_INVESTMENT: &str = "the investment";

/// Undoes an entry of an investment, a loan or an aid.
pub(super) async fn undo_the_entry<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    entry: &ChangeEntry,
) -> Result<Outcome<Undone>, E>
where
    S: ForecastRepository<Error = E>
        + InvestmentRepository<Error = E>
        + FinancingRepository<Error = E>,
{
    let of_a_financing = entry.object_kind() == FINANCING_OBJECT_KIND;
    match (of_a_financing, entry.action()) {
        (false, ChangeAction::Created) => remove_the_investment(stores, entries, entry).await,
        (false, ChangeAction::Changed) => change_the_investment_back(stores, entries, entry).await,
        (false, ChangeAction::Deleted) => bring_the_investment_back(stores, entries, entry).await,
        (true, ChangeAction::Created) => remove_the_financing(stores, entries, entry).await,
        (true, ChangeAction::Changed) => change_the_financing_back(stores, entries, entry).await,
        (true, ChangeAction::Deleted) => bring_the_financing_back(stores, entries, entry).await,
    }
}

async fn the_investment<S: InvestmentRepository>(
    stores: &mut S,
    entry: &ChangeEntry,
) -> Result<Option<Investment>, S::Error> {
    let investments = stores.find_investments_for_change().await?;
    Ok(investments
        .into_iter()
        .find(|investment| investment.id().to_string() == entry.object_id()))
}

/// The fields of an investment, as they are, with the values an entry holds before it set on them.
fn with_the_values_before(
    mut flat: FlatInvestment,
    entry: &ChangeEntry,
) -> Result<FlatInvestment, Refusal<UndoOutcome>> {
    for told in entry.fields() {
        let Some(field) =
            (InvestmentField::ALL.into_iter()).find(|&f| investment_field_name(f) == told.name())
        else {
            return Err(unreadable(entry, told.name()));
        };
        flat.set(field, before_of(told))
            .ok_or_else(|| unreadable(entry, told.name()))?;
    }
    Ok(flat)
}

/// The investment the fields hold under the identifier of the entry, by the rules of an
/// investment.
fn investment_of(
    flat: FlatInvestment,
    entry: &ChangeEntry,
) -> Result<Result<Investment, Outcome<Undone>>, Refusal<UndoOutcome>> {
    let id = ValuesBefore::of_the_entry(entry).id()?;
    let Some(description) = flat.description(id.into()) else {
        return Err(unreadable(
            entry,
            investment_field_name(InvestmentField::Name),
        ));
    };
    Ok(Investment::define(description).map_err(|refusal| {
        not_changed(
            UndoForecastWriteOutcome::InvestmentNotChanged(refusal.outcome),
            refusal.message,
        )
    }))
}

/// Deletes the investment the write added, with its entry.
async fn remove_the_investment<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    entry: &ChangeEntry,
) -> Result<Outcome<Undone>, E>
where
    S: InvestmentRepository<Error = E>,
{
    let Some(investment) = the_investment(stores, entry).await? else {
        return Ok(gone(THE_INVESTMENT));
    };
    if !stores.remove_investment(investment.id()).await? {
        return Ok(gone(THE_INVESTMENT));
    }
    let id = investment.id().to_string();
    entries.record_lead(JOURNALED_INVESTMENT.deleted(id, &InvestmentField::ALL, &investment));
    Ok(Outcome::Commit(Ok(())))
}

/// Gives the fields of the investment the write changed the value each had before, with its
/// entry.
async fn change_the_investment_back<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    entry: &ChangeEntry,
) -> Result<Outcome<Undone>, E>
where
    S: InvestmentRepository<Error = E>,
{
    let Some(now) = the_investment(stores, entry).await? else {
        return Ok(gone(THE_INVESTMENT));
    };
    let flat = read_or_refuse!(with_the_values_before(FlatInvestment::of(&now), entry));
    let before = match read_or_refuse!(investment_of(flat, entry)) {
        Ok(investment) => investment,
        Err(refused) => return Ok(refused),
    };
    let investments = stores.find_investments_for_change().await?;
    if (investments.iter()).any(|other| other.id() != before.id() && other.name() == before.name())
    {
        return Ok(name_taken(AN_INVESTMENT));
    }
    let fields = now.fields_that_differ(&before);
    if fields.is_empty() {
        return Ok(Outcome::Commit(Ok(())));
    }
    if !stores.replace_investment(&before).await? {
        return Ok(gone(THE_INVESTMENT));
    }
    let id = before.id().to_string();
    entries.record_lead(JOURNALED_INVESTMENT.changed(id, &fields, &now, &before));
    Ok(Outcome::Commit(Ok(())))
}

/// Brings back the investment the write deleted, under its identifier and with every field it
/// had, with its entry.
async fn bring_the_investment_back<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    entry: &ChangeEntry,
) -> Result<Outcome<Undone>, E>
where
    S: ForecastRepository<Error = E> + InvestmentRepository<Error = E>,
{
    let flat = read_or_refuse!(with_the_values_before(FlatInvestment::default(), entry));
    let investment = match read_or_refuse!(investment_of(flat, entry)) {
        Ok(investment) => investment,
        Err(refused) => return Ok(refused),
    };
    let forecast = stores.find_forecast_for_change().await?;
    if forecast.is_none_or(|forecast| forecast.id() != investment.forecast_id()) {
        return Ok(gone("the forecast"));
    }
    let investments = stores.find_investments_for_change().await?;
    if investments
        .iter()
        .any(|other| other.id() == investment.id())
    {
        return Ok(place_taken());
    }
    if investments
        .iter()
        .any(|other| other.name() == investment.name())
        || stores.add_investment(&investment).await? == NamedAddition::NameTaken
    {
        return Ok(name_taken(AN_INVESTMENT));
    }
    let id = investment.id().to_string();
    entries.record_lead(JOURNALED_INVESTMENT.created(id, &InvestmentField::ALL, &investment));
    Ok(Outcome::Commit(Ok(())))
}

// The loans and the aids.

const A_LOAN_OR_AN_AID: &str = "loan or aid";
const THE_FINANCING: &str = "the loan or the aid";

async fn the_financing<S: FinancingRepository>(
    stores: &mut S,
    entry: &ChangeEntry,
) -> Result<Option<Financing>, S::Error> {
    let kept = stores.find_financing_for_change().await?;
    Ok(kept
        .into_iter()
        .find(|one| one.id().to_string() == entry.object_id()))
}

fn financing_with_the_values_before(
    mut flat: FlatFinancing,
    entry: &ChangeEntry,
) -> Result<FlatFinancing, Refusal<UndoOutcome>> {
    for told in entry.fields() {
        let Some(field) =
            (FinancingField::ALL.into_iter()).find(|&f| financing_field_name(f) == told.name())
        else {
            return Err(unreadable(entry, told.name()));
        };
        flat.set(field, before_of(told))
            .ok_or_else(|| unreadable(entry, told.name()))?;
    }
    Ok(flat)
}

fn financing_of(
    flat: FlatFinancing,
    entry: &ChangeEntry,
) -> Result<Result<Financing, Outcome<Undone>>, Refusal<UndoOutcome>> {
    let id = ValuesBefore::of_the_entry(entry).id()?;
    let Some(description) = flat.description(id.into()) else {
        return Err(unreadable(
            entry,
            financing_field_name(FinancingField::Kind),
        ));
    };
    Ok(Financing::define(description).map_err(|refusal| {
        not_changed(
            UndoForecastWriteOutcome::FinancingNotChanged(refusal.outcome),
            refusal.message,
        )
    }))
}

async fn remove_the_financing<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    entry: &ChangeEntry,
) -> Result<Outcome<Undone>, E>
where
    S: FinancingRepository<Error = E>,
{
    let Some(financing) = the_financing(stores, entry).await? else {
        return Ok(gone(THE_FINANCING));
    };
    if !stores.remove_financing(financing.id()).await? {
        return Ok(gone(THE_FINANCING));
    }
    let fields = FinancingField::of_the_kind(financing.kind().key());
    let id = financing.id().to_string();
    entries.record_lead(JOURNALED_FINANCING.deleted(id, &fields, &financing));
    Ok(Outcome::Commit(Ok(())))
}

async fn change_the_financing_back<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    entry: &ChangeEntry,
) -> Result<Outcome<Undone>, E>
where
    S: FinancingRepository<Error = E>,
{
    let Some(now) = the_financing(stores, entry).await? else {
        return Ok(gone(THE_FINANCING));
    };
    let flat = read_or_refuse!(financing_with_the_values_before(
        FlatFinancing::of(&now),
        entry
    ));
    let before = match read_or_refuse!(financing_of(flat, entry)) {
        Ok(financing) => financing,
        Err(refused) => return Ok(refused),
    };
    let kept = stores.find_financing_for_change().await?;
    if (kept.iter()).any(|other| other.id() != before.id() && other.name() == before.name()) {
        return Ok(name_taken(A_LOAN_OR_AN_AID));
    }
    let fields = now.fields_that_differ(&before);
    if fields.is_empty() {
        return Ok(Outcome::Commit(Ok(())));
    }
    if !stores.replace_financing(&before).await? {
        return Ok(gone(THE_FINANCING));
    }
    let id = before.id().to_string();
    entries.record_lead(JOURNALED_FINANCING.changed(id, &fields, &now, &before));
    Ok(Outcome::Commit(Ok(())))
}

async fn bring_the_financing_back<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    entry: &ChangeEntry,
) -> Result<Outcome<Undone>, E>
where
    S: ForecastRepository<Error = E> + FinancingRepository<Error = E>,
{
    let flat = read_or_refuse!(financing_with_the_values_before(
        FlatFinancing::default(),
        entry
    ));
    let financing = match read_or_refuse!(financing_of(flat, entry)) {
        Ok(financing) => financing,
        Err(refused) => return Ok(refused),
    };
    let forecast = stores.find_forecast_for_change().await?;
    if forecast.is_none_or(|forecast| forecast.id() != financing.forecast_id()) {
        return Ok(gone("the forecast"));
    }
    let kept = stores.find_financing_for_change().await?;
    if kept.iter().any(|other| other.id() == financing.id()) {
        return Ok(place_taken());
    }
    if kept.iter().any(|other| other.name() == financing.name())
        || stores.add_financing(&financing).await? == NamedAddition::NameTaken
    {
        return Ok(name_taken(A_LOAN_OR_AN_AID));
    }
    let fields = FinancingField::of_the_kind(financing.kind().key());
    let id = financing.id().to_string();
    entries.record_lead(JOURNALED_FINANCING.created(id, &fields, &financing));
    Ok(Outcome::Commit(Ok(())))
}
