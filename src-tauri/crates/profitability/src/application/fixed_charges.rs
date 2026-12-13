//! The use cases of the fixed charges: create a charge with its first amount, rename it, add,
//! correct and remove an amount, delete a charge with its amounts, and read the charges with their
//! total per month on a day. Each write is journaled: a charge as `fixed-charge` with its field
//! `name`, an amount as `fixed-charge-amount` with its fields `chargeId`, `date`, `amount` and
//! `period`.

use comptoir_journal::{
    Actor, Entries, Journaled, Outcome, UndoOutcome, UnitOfADeletion, ValuesBefore, WriteFailure,
    WriteUnit, journaled_ratio, undo_refused,
};
use comptoir_kernel::{Amount, CalendarDay, IdGenerator, Refusal, StationTime};
use serde_json::{Value, json};

use super::fixed_charge_ports::{
    FixedChargeAddition, FixedChargeAmountAddition, FixedChargeReading, FixedChargeRenaming,
    FixedChargeRepository,
};
use crate::domain::fixed_charge::{
    ChargePeriod, FixedCharge, FixedChargeAmount, FixedChargeAmountDescription,
    FixedChargeAmountId, FixedChargeDescription, FixedChargeField, FixedChargeId,
    FixedChargeOutcome, NAME_ALREADY_USED_MESSAGE, date_already_has_an_amount_message,
    in_the_order_of_their_names, total_per_month_on, unknown_fixed_charge_amount_message,
    unknown_fixed_charge_message,
};

/// The kind of object a fixed charge is in the change journal.
pub const FIXED_CHARGE_OBJECT_KIND: &str = "fixed-charge";

/// The kind of object an amount of a fixed charge is in the change journal.
pub const FIXED_CHARGE_AMOUNT_OBJECT_KIND: &str = "fixed-charge-amount";

/// The field of a fixed charge the change journal names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum JournaledChargeField {
    Name,
}

/// The fields of an amount of a fixed charge the change journal names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum JournaledAmountField {
    ChargeId,
    Date,
    Amount,
    Period,
}

const CHARGE_FIELDS: [JournaledChargeField; 1] = [JournaledChargeField::Name];

/// Every field of an amount, in the order the change journal lists them.
const AMOUNT_FIELDS: [JournaledAmountField; 4] = [
    JournaledAmountField::ChargeId,
    JournaledAmountField::Date,
    JournaledAmountField::Amount,
    JournaledAmountField::Period,
];

const JOURNALED_CHARGE: Journaled<FixedCharge, JournaledChargeField> = Journaled {
    object_kind: FIXED_CHARGE_OBJECT_KIND,
    name_of: |JournaledChargeField::Name| "name",
    value_of: |charge, JournaledChargeField::Name| json!(charge.name().value()),
};

fn amount_field_name(field: JournaledAmountField) -> &'static str {
    match field {
        JournaledAmountField::ChargeId => "chargeId",
        JournaledAmountField::Date => "date",
        JournaledAmountField::Amount => "amount",
        JournaledAmountField::Period => "period",
    }
}

/// The value of a field of an amount as the change journal keeps it: its charge by its identifier,
/// its date as the text of the day, `2026-11-12`, its amount, a number of euros in the exact wire
/// form of a ratio, and its period, `month` or `year`.
fn amount_field_value(amount: &FixedChargeAmount, field: JournaledAmountField) -> Value {
    match field {
        JournaledAmountField::ChargeId => json!(amount.charge_id().to_string()),
        JournaledAmountField::Date => json!(amount.date().to_string()),
        JournaledAmountField::Amount => journaled_ratio(Some(amount.amount().euros())),
        JournaledAmountField::Period => json!(amount.period().name()),
    }
}

const JOURNALED_AMOUNT: Journaled<FixedChargeAmount, JournaledAmountField> = Journaled {
    object_kind: FIXED_CHARGE_AMOUNT_OBJECT_KIND,
    name_of: amount_field_name,
    value_of: amount_field_value,
};

type Written<T> = Result<T, Refusal<FixedChargeOutcome>>;

fn undone<T>(outcome: FixedChargeOutcome, message: String) -> Outcome<Written<T>> {
    Outcome::Undo(Err(Refusal { outcome, message }))
}

fn unknown_charge<T>(id: FixedChargeId) -> Outcome<Written<T>> {
    undone(
        FixedChargeOutcome::UnknownFixedCharge,
        unknown_fixed_charge_message(id),
    )
}

/// What creating a fixed charge, or adding an amount to one, goes through: the write unit, and
/// what gives the identifiers of the charge and of its amount.
pub struct FixedChargeWithIdsPorts<'a, U> {
    pub writes: &'a U,
    pub ids: &'a dyn IdGenerator,
}

/// What renaming or deleting a charge, and correcting or removing one of its amounts, go through:
/// the write unit.
pub struct FixedChargePorts<'a, U> {
    pub writes: &'a U,
}

/// An amount as a person types it: the day it applies from, the amount excluding tax, zero or
/// more, and whether it is that of a month or of a year.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedFixedChargeAmount {
    pub date: CalendarDay,
    pub amount: Amount,
    pub period: ChargePeriod,
}

/// The charge a person creates, with its first amount, and who creates it, as the change journal
/// names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateFixedChargeRequest {
    pub name: String,
    pub first_amount: TypedFixedChargeAmount,
    pub actor: Actor,
}

/// Creates a fixed charge with its first amount, and records the creation of both in the change
/// journal with the value of every field, all as one unit. A name of one line, which no other
/// charge has whatever its accents and the case of its letters, and an amount of zero or more:
/// anything else is refused on its field, and nothing is written. Gives the charge created.
pub async fn create_fixed_charge<U>(
    ports: FixedChargeWithIdsPorts<'_, U>,
    request: CreateFixedChargeRequest,
) -> Result<Written<FixedCharge>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: FixedChargeRepository<Error = U::Error>,
{
    let CreateFixedChargeRequest {
        name,
        first_amount,
        actor,
    } = request;
    let description = FixedChargeDescription {
        id: ports.ids.new_id().into(),
        name,
        amounts: vec![described(ports.ids, first_amount)],
    };
    let charge = match FixedCharge::define(description) {
        Ok(charge) => charge,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        if stores.add_fixed_charge(&charge).await? == FixedChargeAddition::NameAlreadyUsed {
            return Ok(name_already_used());
        }
        let id = charge.id().to_string();
        entries.record(JOURNALED_CHARGE.created(id, &CHARGE_FIELDS, &charge));
        for amount in charge.amounts() {
            let amount_id = amount.id().to_string();
            entries.record(JOURNALED_AMOUNT.created(amount_id, &AMOUNT_FIELDS, amount));
        }
        Ok(Outcome::Commit(Ok(charge.clone())))
    };
    ports.writes.run(&actor, work).await
}

/// The new name of a charge, and who renames it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenameFixedChargeRequest {
    pub id: FixedChargeId,
    pub name: String,
    pub actor: Actor,
}

/// Renames a fixed charge, and records its name before and after in the change journal, both as
/// one unit. A name that is the one it had, as it is written, keeps nothing and records nothing;
/// a change of the case of its letters alone is a change. Refused, writing nothing, when the text
/// is not a name, or when another charge has it whatever its accents and the case of its letters.
pub async fn rename_fixed_charge<U>(
    ports: FixedChargePorts<'_, U>,
    request: RenameFixedChargeRequest,
) -> Result<Written<FixedCharge>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: FixedChargeRepository<Error = U::Error>,
{
    let RenameFixedChargeRequest { id, name, actor } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        rename_with_its_entry(stores, entries, id, &name).await
    };
    ports.writes.run(&actor, work).await
}

/// Renames a charge and records its name before and after, as `rename_fixed_charge` does,
/// through the stores of a unit.
pub(super) async fn rename_with_its_entry<S>(
    stores: &mut S,
    entries: &mut Entries,
    id: FixedChargeId,
    name: &str,
) -> Result<Outcome<Written<FixedCharge>>, S::Error>
where
    S: FixedChargeRepository,
{
    let Some(before) = stores.find_fixed_charge_for_change(id).await? else {
        return Ok(unknown_charge(id));
    };
    let (after, differs) = match before.renamed(name) {
        Ok(renaming) => renaming,
        Err(refusal) => return Ok(Outcome::Undo(Err(refusal))),
    };
    if !differs {
        return Ok(Outcome::Commit(Ok(before)));
    }
    match stores.rename_fixed_charge(&after).await? {
        FixedChargeRenaming::Renamed => {}
        FixedChargeRenaming::NameAlreadyUsed => return Ok(name_already_used()),
        FixedChargeRenaming::UnknownFixedCharge => return Ok(unknown_charge(id)),
    }
    let journaled_id = id.to_string();
    entries.record(JOURNALED_CHARGE.changed(journaled_id, &CHARGE_FIELDS, &before, &after));
    Ok(Outcome::Commit(Ok(after)))
}

/// The charge a person deletes, and who deletes it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeleteFixedChargeRequest {
    pub id: FixedChargeId,
    pub actor: Actor,
}

/// Deletes a fixed charge typed by mistake with every amount it has, and records in the change
/// journal the deletion of each amount, from the latest, then of the charge, each with the value
/// every field had, all as one unit. A charge that stops is given an amount of zero from the day
/// it stops instead, so that the days before keep it.
pub async fn delete_fixed_charge<U>(
    ports: FixedChargePorts<'_, U>,
    request: DeleteFixedChargeRequest,
) -> Result<Written<()>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: FixedChargeRepository<Error = U::Error>,
{
    let DeleteFixedChargeRequest { id, actor } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        delete_with_its_entries(stores, entries, id).await
    };
    ports.writes.run(&actor, work).await
}

/// Deletes a charge with every amount it has and records each deletion, the charge as the lead,
/// as `delete_fixed_charge` does, through the stores of a unit.
pub(super) async fn delete_with_its_entries<S>(
    stores: &mut S,
    entries: &mut Entries,
    id: FixedChargeId,
) -> Result<Outcome<Written<()>>, S::Error>
where
    S: FixedChargeRepository,
{
    let Some(before) = stores.find_fixed_charge_for_change(id).await? else {
        return Ok(unknown_charge(id));
    };
    if !stores.remove_fixed_charge(id).await? {
        return Ok(unknown_charge(id));
    }
    for amount in before.amounts() {
        let amount_id = amount.id().to_string();
        entries.record(JOURNALED_AMOUNT.deleted(amount_id, &AMOUNT_FIELDS, amount));
    }
    entries.record_lead(JOURNALED_CHARGE.deleted(id.to_string(), &CHARGE_FIELDS, &before));
    Ok(Outcome::Commit(Ok(())))
}

/// The amount a person adds to a charge, and who adds it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddFixedChargeAmountRequest {
    pub charge_id: FixedChargeId,
    pub amount: TypedFixedChargeAmount,
    pub actor: Actor,
}

/// Adds a dated amount to a fixed charge, and records its creation in the change journal with the
/// value of every field, both as one unit. A charge has one amount per day: a second one for a
/// date that has one is refused on the date, naming it; an amount below zero is refused on the
/// amount; nothing is written then. Gives the amount added.
pub async fn add_fixed_charge_amount<U>(
    ports: FixedChargeWithIdsPorts<'_, U>,
    request: AddFixedChargeAmountRequest,
) -> Result<Written<FixedChargeAmount>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: FixedChargeRepository<Error = U::Error>,
{
    let AddFixedChargeAmountRequest {
        charge_id,
        amount,
        actor,
    } = request;
    let description = described(ports.ids, amount);
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        add_amount_with_its_entry(stores, entries, charge_id, description.clone()).await
    };
    ports.writes.run(&actor, work).await
}

/// Adds a dated amount under its identifier to a charge and records its creation, as
/// `add_fixed_charge_amount` does, through the stores of a unit: an amount added, or one removed
/// brought back as it was.
pub(super) async fn add_amount_with_its_entry<S>(
    stores: &mut S,
    entries: &mut Entries,
    charge_id: FixedChargeId,
    description: FixedChargeAmountDescription,
) -> Result<Outcome<Written<FixedChargeAmount>>, S::Error>
where
    S: FixedChargeRepository,
{
    let Some(charge) = stores.find_fixed_charge_for_change(charge_id).await? else {
        return Ok(unknown_charge(charge_id));
    };
    let added = match charge.with_amount(description) {
        Ok((_, added)) => added,
        Err(refusal) => return Ok(Outcome::Undo(Err(refusal))),
    };
    match stores.add_fixed_charge_amount(&added).await? {
        FixedChargeAmountAddition::Added => {}
        FixedChargeAmountAddition::DateAlreadyHasAnAmount => {
            let date = *added.date();
            return Ok(undone(
                FixedChargeOutcome::DateAlreadyHasAnAmount { date },
                date_already_has_an_amount_message(&date),
            ));
        }
    }
    let id = added.id().to_string();
    entries.record(JOURNALED_AMOUNT.created(id, &AMOUNT_FIELDS, &added));
    Ok(Outcome::Commit(Ok(added)))
}

/// The amount of a charge a person corrects, its new amount and period, its date kept, and who
/// corrects it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorrectFixedChargeAmountRequest {
    pub charge_id: FixedChargeId,
    pub amount_id: FixedChargeAmountId,
    pub amount: Amount,
    pub period: ChargePeriod,
    pub actor: Actor,
}

/// Corrects the amount and the period of an amount of a fixed charge, its date kept, and records
/// in the change journal the fields whose value differs, each with its value before and after,
/// both as one unit. A correction that changes nothing keeps nothing and records nothing; an
/// amount below zero is refused on the amount, and nothing is written. Gives the amount after.
pub async fn correct_fixed_charge_amount<U>(
    ports: FixedChargePorts<'_, U>,
    request: CorrectFixedChargeAmountRequest,
) -> Result<Written<FixedChargeAmount>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: FixedChargeRepository<Error = U::Error>,
{
    let CorrectFixedChargeAmountRequest {
        charge_id,
        amount_id,
        amount,
        period,
        actor,
    } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        correct_amount_with_its_entry(
            stores,
            entries,
            charge_id,
            amount_id,
            amount.clone(),
            period,
        )
        .await
    };
    ports.writes.run(&actor, work).await
}

/// Corrects an amount of a charge, its date kept, and records the fields that differ, as
/// `correct_fixed_charge_amount` does, through the stores of a unit.
pub(super) async fn correct_amount_with_its_entry<S>(
    stores: &mut S,
    entries: &mut Entries,
    charge_id: FixedChargeId,
    amount_id: FixedChargeAmountId,
    amount: Amount,
    period: ChargePeriod,
) -> Result<Outcome<Written<FixedChargeAmount>>, S::Error>
where
    S: FixedChargeRepository,
{
    let Some(charge) = stores.find_fixed_charge_for_change(charge_id).await? else {
        return Ok(unknown_charge(charge_id));
    };
    let correction = match charge.with_amount_corrected(amount_id, amount, period) {
        Ok(correction) => correction,
        Err(refusal) => return Ok(Outcome::Undo(Err(refusal))),
    };
    if correction.changed_fields.is_empty() {
        return Ok(Outcome::Commit(Ok(correction.after)));
    }
    if !stores
        .replace_fixed_charge_amount(&correction.after)
        .await?
    {
        return Ok(unknown_amount(amount_id));
    }
    let fields: Vec<JournaledAmountField> = correction
        .changed_fields
        .iter()
        .filter_map(|field| match field {
            FixedChargeField::Amount => Some(JournaledAmountField::Amount),
            FixedChargeField::Period => Some(JournaledAmountField::Period),
            FixedChargeField::Name | FixedChargeField::Date => None,
        })
        .collect();
    let id = amount_id.to_string();
    let (before, after) = (&correction.before, &correction.after);
    entries.record(JOURNALED_AMOUNT.changed(id, &fields, before, after));
    Ok(Outcome::Commit(Ok(correction.after)))
}

/// The amount of a charge a person removes, and who removes it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoveFixedChargeAmountRequest {
    pub charge_id: FixedChargeId,
    pub amount_id: FixedChargeAmountId,
    pub actor: Actor,
}

/// Removes an amount of a fixed charge typed by mistake, and records its deletion in the change
/// journal with the value every field had, both as one unit. A charge keeps one amount at least:
/// the removal of its only amount is refused on the amount, and nothing is written.
pub async fn remove_fixed_charge_amount<U>(
    ports: FixedChargePorts<'_, U>,
    request: RemoveFixedChargeAmountRequest,
) -> Result<Written<()>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: FixedChargeRepository<Error = U::Error>,
{
    let RemoveFixedChargeAmountRequest {
        charge_id,
        amount_id,
        actor,
    } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        remove_amount_with_its_entry(stores, entries, charge_id, amount_id).await
    };
    ports.writes.run(&actor, work).await
}

/// Removes an amount of a charge, which keeps one at least, and records its deletion, as
/// `remove_fixed_charge_amount` does, through the stores of a unit.
pub(super) async fn remove_amount_with_its_entry<S>(
    stores: &mut S,
    entries: &mut Entries,
    charge_id: FixedChargeId,
    amount_id: FixedChargeAmountId,
) -> Result<Outcome<Written<()>>, S::Error>
where
    S: FixedChargeRepository,
{
    let Some(charge) = stores.find_fixed_charge_for_change(charge_id).await? else {
        return Ok(unknown_charge(charge_id));
    };
    let removal = match charge.without_amount(amount_id) {
        Ok(removal) => removal,
        Err(refusal) => return Ok(Outcome::Undo(Err(refusal))),
    };
    if !stores.remove_fixed_charge_amount(amount_id).await? {
        return Ok(unknown_amount(amount_id));
    }
    let id = amount_id.to_string();
    entries.record(JOURNALED_AMOUNT.deleted(id, &AMOUNT_FIELDS, &removal.removed));
    Ok(Outcome::Commit(Ok(())))
}

/// What reading the fixed charges goes through: the charges, and the time at the venue, which
/// today is read from when no day is asked.
pub struct ReadFixedChargesPorts<'a, R> {
    pub charges: &'a R,
    pub station_time: &'a dyn StationTime,
}

/// The fixed charges as they stand on a day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixedChargesOnADay {
    /// The day asked, or today at the venue.
    pub day: CalendarDay,
    /// Every charge with all its amounts, in the order of their names.
    pub charges: Vec<FixedCharge>,
    /// The charges per month on that day, exact: `total_per_month_on`.
    pub total_per_month: Amount,
}

/// Every fixed charge with its amounts, in the order of their names, and their total per month on
/// the day given, or today at the venue when none is: for each charge its amount of that day or
/// before, a yearly amount divided by twelve.
pub async fn read_fixed_charges<R: FixedChargeReading>(
    ports: ReadFixedChargesPorts<'_, R>,
    day: Option<CalendarDay>,
) -> Result<FixedChargesOnADay, R::Error> {
    let day = day.unwrap_or_else(|| ports.station_time.today());
    let charges = in_the_order_of_their_names(ports.charges.list_fixed_charges().await?);
    let total_per_month = total_per_month_on(&charges, &day);
    Ok(FixedChargesOnADay {
        day,
        charges,
        total_per_month,
    })
}

fn described(ids: &dyn IdGenerator, typed: TypedFixedChargeAmount) -> FixedChargeAmountDescription {
    FixedChargeAmountDescription {
        id: ids.new_id().into(),
        date: typed.date,
        amount: typed.amount,
        period: typed.period,
    }
}

fn name_already_used<T>() -> Outcome<Written<T>> {
    undone(
        FixedChargeOutcome::NameAlreadyUsed,
        NAME_ALREADY_USED_MESSAGE.to_string(),
    )
}

fn unknown_amount<T>(id: FixedChargeAmountId) -> Outcome<Written<T>> {
    undone(
        FixedChargeOutcome::UnknownFixedChargeAmount,
        unknown_fixed_charge_amount_message(id),
    )
}

/// A charge a deletion removed, back under its name with the amounts its deletion removed, each
/// with the entry of its creation, as `create_fixed_charge` records them; another charge with its
/// name since refuses it (`name_taken`).
pub(super) async fn restore_fixed_charge<S: FixedChargeRepository>(
    stores: &mut S,
    entries: &mut Entries,
    unit: &UnitOfADeletion,
    before: ValuesBefore<'_>,
) -> Result<Result<(), Refusal<UndoOutcome>>, S::Error> {
    let charge = match charge_of(unit, &before) {
        Ok(charge) => charge,
        Err(refusal) => return Ok(Err(refusal)),
    };
    if stores.add_fixed_charge(&charge).await? == FixedChargeAddition::NameAlreadyUsed {
        return Ok(Err(undo_refused(
            UndoOutcome::NameTaken,
            "another fixed charge has its name since",
        )));
    }
    let id = charge.id().to_string();
    entries.record_lead(JOURNALED_CHARGE.created(id, &CHARGE_FIELDS, &charge));
    for amount in charge.amounts() {
        let amount_id = amount.id().to_string();
        entries.record(JOURNALED_AMOUNT.created(amount_id, &AMOUNT_FIELDS, amount));
    }
    Ok(Ok(()))
}

/// An amount a removal took off its charge, back under its identifier on its date with the
/// amount and the period it had, with the entry of its creation, as `add_fixed_charge_amount`
/// records it. Its charge gone since refuses it (`gone`), an amount of its charge on its date since
/// (`place_taken`).
pub(super) async fn restore_amount<S: FixedChargeRepository>(
    stores: &mut S,
    entries: &mut Entries,
    before: ValuesBefore<'_>,
) -> Result<Result<(), Refusal<UndoOutcome>>, S::Error> {
    let (charge_id, description) = match amount_of(&before) {
        Ok(read) => read,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let added = add_amount_with_its_entry(stores, entries, charge_id.into(), description).await?;
    Ok(match added {
        Outcome::Commit(Ok(_)) | Outcome::Undo(Ok(_)) => Ok(()),
        Outcome::Commit(Err(refusal)) | Outcome::Undo(Err(refusal)) => {
            let outcome = match refusal.outcome {
                FixedChargeOutcome::UnknownFixedCharge => UndoOutcome::Gone,
                FixedChargeOutcome::DateAlreadyHasAnAmount { .. } => UndoOutcome::PlaceTaken,
                _ => UndoOutcome::Unreadable,
            };
            Err(undo_refused(outcome, refusal.message))
        }
    })
}

/// The period an entry holds, by its word.
pub(super) fn period_of(word: &str) -> Result<ChargePeriod, Refusal<UndoOutcome>> {
    [ChargePeriod::Month, ChargePeriod::Year]
        .into_iter()
        .find(|period| period.name() == word)
        .ok_or_else(|| undo_refused(UndoOutcome::Unreadable, "the period of an amount is none"))
}

/// An amount as its entry of a creation or a deletion holds it: its charge, and what it is.
fn amount_of(
    amount: &ValuesBefore<'_>,
) -> Result<(uuid::Uuid, FixedChargeAmountDescription), Refusal<UndoOutcome>> {
    Ok((
        amount.uuid("chargeId")?,
        FixedChargeAmountDescription {
            id: amount.id()?.into(),
            date: amount.day("date")?,
            amount: Amount::of_euros(amount.ratio("amount")?),
            period: period_of(amount.text("period")?)?,
        },
    ))
}

/// The charge its deletion journaled, with the amounts its unit removed.
fn charge_of(
    unit: &UnitOfADeletion,
    before: &ValuesBefore<'_>,
) -> Result<FixedCharge, Refusal<UndoOutcome>> {
    let id = before.id()?;
    let mut amounts = Vec::new();
    for amount in unit.deletions_of(FIXED_CHARGE_AMOUNT_OBJECT_KIND) {
        let (charge_id, description) = amount_of(&amount)?;
        if charge_id != id {
            continue;
        }
        amounts.push(description);
    }
    FixedCharge::define(FixedChargeDescription {
        id: id.into(),
        name: before.text("name")?.to_string(),
        amounts,
    })
    .map_err(|refusal| undo_refused(UndoOutcome::Unreadable, refusal.message))
}
