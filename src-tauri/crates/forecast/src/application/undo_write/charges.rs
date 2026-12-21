//! The undo of the entries of a charge and of a person of the staff of the forecast: a charge or a
//! person the write added is removed, one it changed takes back the value each field had before,
//! through their rules, and one it deleted comes back after the others under its identifier, a
//! charge with its dated changes under theirs, refused `name_taken` when another has its name
//! since and `gone` when the forecast is. Whether the sales a share names are still sales is not
//! read: a sale no longer there counts for nothing.

use comptoir_journal::{
    ChangeAction, ChangeEntry, Entries, Outcome, UndoOutcome, ValuesBefore, undo_refused,
};
use comptoir_kernel::Refusal;
use serde_json::Value;

use super::{UndoForecastWriteOutcome, Undone, undone_with, unreadable};
use crate::application::charge_journal::{
    CHARGE_OBJECT_KIND, FlatCharge, FlatStaffMember, JOURNALED_CHARGE, JOURNALED_STAFF_MEMBER,
    charge_field_name, staff_field_name,
};
use crate::application::ports::{
    ChargeRepository, ForecastRepository, NamedAddition, StaffRepository,
};
use crate::domain::charge::{Charge, ChargeField};
use crate::domain::staff::{StaffField, StaffMember};

/// Undoes an entry of a charge or of a person of the staff.
pub(super) async fn undo_the_entry<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    entry: &ChangeEntry,
) -> Result<Outcome<Undone>, E>
where
    S: ForecastRepository<Error = E> + ChargeRepository<Error = E> + StaffRepository<Error = E>,
{
    let of_a_charge = entry.object_kind() == CHARGE_OBJECT_KIND;
    match (of_a_charge, entry.action()) {
        (true, ChangeAction::Created) => remove_the_charge(stores, entries, entry).await,
        (true, ChangeAction::Changed) => change_the_charge_back(stores, entries, entry).await,
        (true, ChangeAction::Deleted) => bring_the_charge_back(stores, entries, entry).await,
        (false, ChangeAction::Created) => remove_the_member(stores, entries, entry).await,
        (false, ChangeAction::Changed) => change_the_member_back(stores, entries, entry).await,
        (false, ChangeAction::Deleted) => bring_the_member_back(stores, entries, entry).await,
    }
}

pub(super) fn gone(what: &str) -> Outcome<Undone> {
    undone_with(undo_refused(
        UndoOutcome::Gone,
        format!("{what} is gone since"),
    ))
}

pub(super) fn name_taken(what: &str) -> Outcome<Undone> {
    let message = format!("another {what} of the forecast has its name since");
    undone_with(undo_refused(UndoOutcome::NameTaken, message))
}

pub(super) fn place_taken() -> Outcome<Undone> {
    let message = "an object of this identifier is back already";
    undone_with(undo_refused(UndoOutcome::PlaceTaken, message))
}

pub(super) fn not_changed(outcome: UndoForecastWriteOutcome, message: String) -> Outcome<Undone> {
    Outcome::Undo(Err(Refusal { outcome, message }))
}

/// The value a field of an entry holds before it, `null` for none.
pub(super) fn before_of(told: &comptoir_journal::FieldChange) -> &Value {
    told.before().unwrap_or(&Value::Null)
}

// The charges.

const A_CHARGE: &str = "charge";

async fn the_charge<S: ChargeRepository>(
    stores: &mut S,
    entry: &ChangeEntry,
) -> Result<Option<Charge>, S::Error> {
    let charges = stores.find_charges_for_change().await?;
    Ok(charges
        .into_iter()
        .find(|charge| charge.id().to_string() == entry.object_id()))
}

/// The fields of a charge, as they are, with the values an entry holds before it set on them.
fn charge_with_the_values_before(
    mut flat: FlatCharge,
    entry: &ChangeEntry,
) -> Result<FlatCharge, Refusal<UndoOutcome>> {
    for told in entry.fields() {
        let Some(field) =
            (ChargeField::ALL.into_iter()).find(|&f| charge_field_name(f) == told.name())
        else {
            return Err(unreadable(entry, told.name()));
        };
        flat.set(field, before_of(told))
            .ok_or_else(|| unreadable(entry, told.name()))?;
    }
    Ok(flat)
}

/// The charge the fields hold under the identifier of the entry, by the rules of a charge.
fn charge_of(
    flat: FlatCharge,
    entry: &ChangeEntry,
) -> Result<Result<Charge, Outcome<Undone>>, Refusal<UndoOutcome>> {
    let id = ValuesBefore::of_the_entry(entry).id()?;
    let Some(description) = flat.description(id.into()) else {
        return Err(unreadable(entry, charge_field_name(ChargeField::Kind)));
    };
    Ok(Charge::define(description).map_err(|refusal| {
        not_changed(
            UndoForecastWriteOutcome::ChargeNotChanged(refusal.outcome),
            refusal.message,
        )
    }))
}

/// Deletes the charge the write added, with its entry.
async fn remove_the_charge<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    entry: &ChangeEntry,
) -> Result<Outcome<Undone>, E>
where
    S: ChargeRepository<Error = E>,
{
    let Some(charge) = the_charge(stores, entry).await? else {
        return Ok(gone("the charge"));
    };
    if !stores.remove_charge(charge.id()).await? {
        return Ok(gone("the charge"));
    }
    let fields = ChargeField::of_the_kind(charge.kind().key());
    entries.record_lead(JOURNALED_CHARGE.deleted(charge.id().to_string(), &fields, &charge));
    Ok(Outcome::Commit(Ok(())))
}

/// Gives the fields of the charge the write changed the value each had before, with its entry.
async fn change_the_charge_back<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    entry: &ChangeEntry,
) -> Result<Outcome<Undone>, E>
where
    S: ChargeRepository<Error = E>,
{
    let Some(now) = the_charge(stores, entry).await? else {
        return Ok(gone("the charge"));
    };
    let flat = read_or_refuse!(charge_with_the_values_before(FlatCharge::of(&now), entry));
    let before = match read_or_refuse!(charge_of(flat, entry)) {
        Ok(charge) => charge,
        Err(refused) => return Ok(refused),
    };
    let charges = stores.find_charges_for_change().await?;
    if (charges.iter()).any(|other| other.id() != before.id() && other.name() == before.name()) {
        return Ok(name_taken(A_CHARGE));
    }
    let fields = now.fields_that_differ(&before);
    if fields.is_empty() {
        return Ok(Outcome::Commit(Ok(())));
    }
    if !stores.replace_charge(&before).await? {
        return Ok(gone("the charge"));
    }
    let id = before.id().to_string();
    entries.record_lead(JOURNALED_CHARGE.changed(id, &fields, &now, &before));
    Ok(Outcome::Commit(Ok(())))
}

/// Brings back the charge the write deleted, under its identifier and with every field it had,
/// its dated changes under theirs, with its entry.
async fn bring_the_charge_back<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    entry: &ChangeEntry,
) -> Result<Outcome<Undone>, E>
where
    S: ForecastRepository<Error = E> + ChargeRepository<Error = E>,
{
    let flat = read_or_refuse!(charge_with_the_values_before(FlatCharge::default(), entry));
    let charge = match read_or_refuse!(charge_of(flat, entry)) {
        Ok(charge) => charge,
        Err(refused) => return Ok(refused),
    };
    let forecast = stores.find_forecast_for_change().await?;
    if forecast.is_none_or(|forecast| forecast.id() != charge.forecast_id()) {
        return Ok(gone("the forecast"));
    }
    let charges = stores.find_charges_for_change().await?;
    if charges.iter().any(|other| other.id() == charge.id()) {
        return Ok(place_taken());
    }
    if charges.iter().any(|other| other.name() == charge.name())
        || stores.add_charge(&charge).await? == NamedAddition::NameTaken
    {
        return Ok(name_taken(A_CHARGE));
    }
    let fields = ChargeField::of_the_kind(charge.kind().key());
    entries.record_lead(JOURNALED_CHARGE.created(charge.id().to_string(), &fields, &charge));
    Ok(Outcome::Commit(Ok(())))
}

// The staff.

const A_PERSON: &str = "person of the staff";

async fn the_member<S: StaffRepository>(
    stores: &mut S,
    entry: &ChangeEntry,
) -> Result<Option<StaffMember>, S::Error> {
    let staff = stores.find_staff_for_change().await?;
    Ok(staff
        .into_iter()
        .find(|member| member.id().to_string() == entry.object_id()))
}

fn member_with_the_values_before(
    mut flat: FlatStaffMember,
    entry: &ChangeEntry,
) -> Result<FlatStaffMember, Refusal<UndoOutcome>> {
    for told in entry.fields() {
        let Some(field) =
            (StaffField::ALL.into_iter()).find(|&f| staff_field_name(f) == told.name())
        else {
            return Err(unreadable(entry, told.name()));
        };
        flat.set(field, before_of(told))
            .ok_or_else(|| unreadable(entry, told.name()))?;
    }
    Ok(flat)
}

fn member_of(
    flat: FlatStaffMember,
    entry: &ChangeEntry,
) -> Result<Result<StaffMember, Outcome<Undone>>, Refusal<UndoOutcome>> {
    let id = ValuesBefore::of_the_entry(entry).id()?;
    let Some(description) = flat.description(id.into()) else {
        return Err(unreadable(entry, staff_field_name(StaffField::Name)));
    };
    Ok(StaffMember::define(description).map_err(|refusal| {
        not_changed(
            UndoForecastWriteOutcome::StaffMemberNotChanged(refusal.outcome),
            refusal.message,
        )
    }))
}

async fn remove_the_member<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    entry: &ChangeEntry,
) -> Result<Outcome<Undone>, E>
where
    S: StaffRepository<Error = E>,
{
    let Some(member) = the_member(stores, entry).await? else {
        return Ok(gone("the person of the staff"));
    };
    if !stores.remove_staff_member(member.id()).await? {
        return Ok(gone("the person of the staff"));
    }
    let id = member.id().to_string();
    entries.record_lead(JOURNALED_STAFF_MEMBER.deleted(id, &StaffField::ALL, &member));
    Ok(Outcome::Commit(Ok(())))
}

async fn change_the_member_back<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    entry: &ChangeEntry,
) -> Result<Outcome<Undone>, E>
where
    S: StaffRepository<Error = E>,
{
    let Some(now) = the_member(stores, entry).await? else {
        return Ok(gone("the person of the staff"));
    };
    let flat = read_or_refuse!(member_with_the_values_before(
        FlatStaffMember::of(&now),
        entry
    ));
    let before = match read_or_refuse!(member_of(flat, entry)) {
        Ok(member) => member,
        Err(refused) => return Ok(refused),
    };
    let staff = stores.find_staff_for_change().await?;
    if (staff.iter()).any(|other| other.id() != before.id() && other.name() == before.name()) {
        return Ok(name_taken(A_PERSON));
    }
    let fields = now.fields_that_differ(&before);
    if fields.is_empty() {
        return Ok(Outcome::Commit(Ok(())));
    }
    if !stores.replace_staff_member(&before).await? {
        return Ok(gone("the person of the staff"));
    }
    let id = before.id().to_string();
    entries.record_lead(JOURNALED_STAFF_MEMBER.changed(id, &fields, &now, &before));
    Ok(Outcome::Commit(Ok(())))
}

async fn bring_the_member_back<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    entry: &ChangeEntry,
) -> Result<Outcome<Undone>, E>
where
    S: ForecastRepository<Error = E> + StaffRepository<Error = E>,
{
    let flat = read_or_refuse!(member_with_the_values_before(
        FlatStaffMember::default(),
        entry
    ));
    let member = match read_or_refuse!(member_of(flat, entry)) {
        Ok(member) => member,
        Err(refused) => return Ok(refused),
    };
    let forecast = stores.find_forecast_for_change().await?;
    if forecast.is_none_or(|forecast| forecast.id() != member.forecast_id()) {
        return Ok(gone("the forecast"));
    }
    let staff = stores.find_staff_for_change().await?;
    if staff.iter().any(|other| other.id() == member.id()) {
        return Ok(place_taken());
    }
    if staff.iter().any(|other| other.name() == member.name())
        || stores.add_staff_member(&member).await? == NamedAddition::NameTaken
    {
        return Ok(name_taken(A_PERSON));
    }
    let id = member.id().to_string();
    entries.record_lead(JOURNALED_STAFF_MEMBER.created(id, &StaffField::ALL, &member));
    Ok(Outcome::Commit(Ok(())))
}
