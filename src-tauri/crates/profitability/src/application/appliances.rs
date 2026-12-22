//! The use cases of the appliances of the venue: create an appliance, rename it, change its power,
//! its utilisation and its icon, delete one no step uses (CPT-16.20), and read the appliances. Its
//! deletion, and the undo of its creation (CPT-16.8), are undone back under its identifier. Each
//! write is journaled as `appliance` with its fields `name`, `power`, in kW, `utilisation`, in
//! percent, the two numbers in the exact wire form of a ratio, and `icon`, the key of its icon; an
//! entry kept before the icon holds none, and an appliance it brings back takes the icon its name
//! suggests.

use comptoir_journal::{
    Actor, Entries, Journaled, Outcome, UndoOutcome, ValuesBefore, WriteFailure, WriteUnit,
    journaled_ratio, undo_refused,
};
use comptoir_kernel::{IdGenerator, Ratio, Refusal, in_french_order, said_in_use};
use serde_json::{Value, json};

use super::appliance_ports::{
    ApplianceAddition, ApplianceReading, ApplianceRenaming, ApplianceRepository,
    RecipeUsingAnAppliance, RecipesUsingAnAppliance,
};
use crate::domain::appliance::{
    APPLIANCE_NAME_ALREADY_USED_MESSAGE, Appliance, ApplianceDescription, ApplianceField,
    ApplianceId, ApplianceOutcome, in_the_order_of_their_names, unknown_appliance_message,
};

/// The kind of object an appliance is in the change journal.
pub const APPLIANCE_OBJECT_KIND: &str = "appliance";

/// Every field of an appliance, in the order the change journal lists them.
const APPLIANCE_FIELDS: [ApplianceField; 4] = [
    ApplianceField::Name,
    ApplianceField::Power,
    ApplianceField::Utilisation,
    ApplianceField::Icon,
];

fn field_name(field: ApplianceField) -> &'static str {
    match field {
        ApplianceField::Name => "name",
        ApplianceField::Power => "power",
        ApplianceField::Utilisation => "utilisation",
        ApplianceField::Icon => "icon",
    }
}

/// The value of a field of an appliance as the change journal keeps it: its name as it is
/// written, its power in kW and its utilisation in percent, each in the exact wire form of a
/// ratio, and the key of its icon.
fn field_value(appliance: &Appliance, field: ApplianceField) -> Value {
    match field {
        ApplianceField::Name => json!(appliance.name().value()),
        ApplianceField::Power => journaled_ratio(Some(appliance.power())),
        ApplianceField::Utilisation => journaled_ratio(Some(appliance.utilisation())),
        ApplianceField::Icon => json!(appliance.icon().as_str()),
    }
}

const JOURNALED_APPLIANCE: Journaled<Appliance, ApplianceField> = Journaled {
    object_kind: APPLIANCE_OBJECT_KIND,
    name_of: field_name,
    value_of: field_value,
};

type Written<T> = Result<T, Refusal<ApplianceOutcome>>;

fn unknown_appliance(id: ApplianceId) -> Refusal<ApplianceOutcome> {
    Refusal {
        outcome: ApplianceOutcome::UnknownAppliance,
        message: unknown_appliance_message(id),
    }
}

fn name_already_used() -> Refusal<ApplianceOutcome> {
    Refusal {
        outcome: ApplianceOutcome::NameAlreadyUsed,
        message: APPLIANCE_NAME_ALREADY_USED_MESSAGE.to_string(),
    }
}

/// What creating an appliance goes through: the write unit, and what gives its identifier.
pub struct ApplianceWithIdsPorts<'a, U> {
    pub writes: &'a U,
    pub ids: &'a dyn IdGenerator,
}

/// What renaming an appliance or changing it goes through: the write unit.
pub struct AppliancePorts<'a, U> {
    pub writes: &'a U,
}

/// The appliance a person creates, and who creates it, as the change journal names it: its name,
/// its rated power in kW, and its utilisation in percent, 100 when it is not given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateApplianceRequest {
    pub name: String,
    pub power: Ratio,
    pub utilisation: Option<Ratio>,
    pub actor: Actor,
}

/// Creates an appliance of the venue, 100 % of utilisation unless one is given, and records its
/// creation in the change journal with the value of every field, both as one unit. A name of one
/// line, which no other appliance has whatever its accents and the case of its letters, a power
/// above zero and a utilisation above 0 and 100 % at most: anything else is refused on its field,
/// and nothing is written. Gives the appliance created.
pub async fn create_appliance<U>(
    ports: ApplianceWithIdsPorts<'_, U>,
    request: CreateApplianceRequest,
) -> Result<Written<Appliance>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ApplianceRepository<Error = U::Error>,
{
    let CreateApplianceRequest {
        name,
        power,
        utilisation,
        actor,
    } = request;
    let description = ApplianceDescription {
        id: ports.ids.new_id().into(),
        name,
        power,
        utilisation,
        icon: None,
    };
    let appliance = match Appliance::define(description) {
        Ok(appliance) => appliance,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        Ok(
            match create_appliance_in_a_unit(stores, entries, &appliance).await? {
                ApplianceAddition::Added => Outcome::Commit(Ok(appliance.clone())),
                ApplianceAddition::NameAlreadyUsed => Outcome::Undo(Err(name_already_used())),
            },
        )
    };
    ports.writes.run(&actor, work).await
}

/// Keeps an appliance defined already (`Appliance::define`) and records its creation with the
/// value of every field, through the stores of a unit the caller runs beside writes of its own,
/// such as the steps of its name linked to it (CPT-11.9). Gives `NameAlreadyUsed` and keeps nothing
/// when an appliance has its name, whatever its accents and the case of its letters: the caller
/// then undoes the unit.
pub async fn create_appliance_in_a_unit<S: ApplianceRepository>(
    stores: &mut S,
    entries: &mut Entries,
    appliance: &Appliance,
) -> Result<ApplianceAddition, S::Error> {
    let addition = stores.add_appliance(appliance).await?;
    if addition == ApplianceAddition::Added {
        let id = appliance.id().to_string();
        entries.record(JOURNALED_APPLIANCE.created(id, &APPLIANCE_FIELDS, appliance));
    }
    Ok(addition)
}

/// The new name of an appliance, and who renames it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenameApplianceRequest {
    pub id: ApplianceId,
    pub name: String,
    pub actor: Actor,
}

/// Renames an appliance, and records its name before and after in the change journal, both as one
/// unit. A name that is the one it had, as it is written, keeps nothing and records nothing; a
/// change of the case of its letters alone is a change. Refused, writing nothing, when the text is
/// not a name, or when another appliance has it whatever its accents and the case of its letters.
pub async fn rename_appliance<U>(
    ports: AppliancePorts<'_, U>,
    request: RenameApplianceRequest,
) -> Result<Written<Appliance>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ApplianceRepository<Error = U::Error>,
{
    let RenameApplianceRequest { id, name, actor } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        Ok(
            match rename_appliance_in_a_unit(stores, entries, id, &name).await? {
                Ok(renamed) => Outcome::Commit(Ok(renamed)),
                Err(refusal) => Outcome::Undo(Err(refusal)),
            },
        )
    };
    ports.writes.run(&actor, work).await
}

/// Renames an appliance and records its name before and after, as `rename_appliance` does,
/// through the stores of a unit the caller runs beside writes of its own, such as the steps of its
/// new name linked to it (CPT-11.9). Gives the appliance after, or the refusal, which writes
/// nothing: the caller then undoes the unit.
pub async fn rename_appliance_in_a_unit<S: ApplianceRepository>(
    stores: &mut S,
    entries: &mut Entries,
    id: ApplianceId,
    name: &str,
) -> Result<Result<Appliance, Refusal<ApplianceOutcome>>, S::Error> {
    let Some(before) = stores.find_appliance_for_change(id).await? else {
        return Ok(Err(unknown_appliance(id)));
    };
    let (after, differs) = match before.renamed(name) {
        Ok(renaming) => renaming,
        Err(refusal) => return Ok(Err(refusal)),
    };
    if !differs {
        return Ok(Ok(before));
    }
    match stores.rename_appliance(&after).await? {
        ApplianceRenaming::Renamed => {}
        ApplianceRenaming::NameAlreadyUsed => return Ok(Err(name_already_used())),
        ApplianceRenaming::UnknownAppliance => return Ok(Err(unknown_appliance(id))),
    }
    let fields = [ApplianceField::Name];
    entries.record(JOURNALED_APPLIANCE.changed(id.to_string(), &fields, &before, &after));
    Ok(Ok(after))
}

/// The fields a change gives an appliance, its name kept: each not given keeps the value it had.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ApplianceFieldsGiven {
    /// The rated power, in kW.
    pub power: Option<Ratio>,
    /// The utilisation, in percent.
    pub utilisation: Option<Ratio>,
    /// The key of its icon in the catalogue.
    pub icon: Option<String>,
}

/// The power, the utilisation and the icon a person gives an appliance, its name kept, and who
/// changes it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeApplianceRequest {
    pub id: ApplianceId,
    pub given: ApplianceFieldsGiven,
    pub actor: Actor,
}

/// Changes the power, the utilisation or the icon of an appliance, its name kept, and records in
/// the change journal the fields whose value differs, each with its value before and after, both
/// as one unit. A field not given keeps the value it had. A change that changes nothing keeps
/// nothing and records nothing; a power of zero or below, a utilisation of zero or below or above
/// 100 %, or a key none of the catalogue, is refused on its field, and nothing is written. Gives
/// the appliance after.
pub async fn change_appliance<U>(
    ports: AppliancePorts<'_, U>,
    request: ChangeApplianceRequest,
) -> Result<Written<Appliance>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ApplianceRepository<Error = U::Error>,
{
    let ChangeApplianceRequest { id, given, actor } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        change_with_its_entry(stores, entries, id, given.clone()).await
    };
    ports.writes.run(&actor, work).await
}

/// Changes the power, the utilisation or the icon of an appliance and records the fields that
/// differ, as `change_appliance` does, through the stores of a unit.
pub(super) async fn change_with_its_entry<S>(
    stores: &mut S,
    entries: &mut Entries,
    id: ApplianceId,
    given: ApplianceFieldsGiven,
) -> Result<Outcome<Written<Appliance>>, S::Error>
where
    S: ApplianceRepository,
{
    let Some(before) = stores.find_appliance_for_change(id).await? else {
        return Ok(Outcome::Undo(Err(unknown_appliance(id))));
    };
    let power = given.power.unwrap_or_else(|| before.power().clone());
    let utilisation = given
        .utilisation
        .unwrap_or_else(|| before.utilisation().clone());
    let icon = given
        .icon
        .unwrap_or_else(|| before.icon().as_str().to_string());
    let change = match before.with_power_utilisation_and_icon(power, utilisation, &icon) {
        Ok(change) => change,
        Err(refusal) => return Ok(Outcome::Undo(Err(refusal))),
    };
    if change.changed_fields.is_empty() {
        return Ok(Outcome::Commit(Ok(change.appliance)));
    }
    if !stores.replace_appliance(&change.appliance).await? {
        return Ok(Outcome::Undo(Err(unknown_appliance(id))));
    }
    let (fields, after) = (&change.changed_fields, &change.appliance);
    entries.record(JOURNALED_APPLIANCE.changed(id.to_string(), fields, &before, after));
    Ok(Outcome::Commit(Ok(change.appliance)))
}

/// Why deleting an appliance is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeleteApplianceOutcome {
    /// `appliance_in_use`: steps of these recipes use the appliance; they are named each once, in
    /// the order of their names in French.
    ApplianceInUse {
        recipes: Vec<RecipeUsingAnAppliance>,
    },
    /// `unknown_appliance`: no appliance has the identifier.
    UnknownAppliance,
}

/// What deleting an appliance goes through: the write unit, and the recipes whose steps use it,
/// read through its stores.
pub struct DeleteAppliancePorts<'a, U, R> {
    pub writes: &'a U,
    pub recipes: &'a R,
}

/// The appliance a person deletes, and who deletes it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeleteApplianceRequest {
    pub id: ApplianceId,
    pub actor: Actor,
}

type Deletion = Result<(), Refusal<DeleteApplianceOutcome>>;

/// Deletes an appliance no step uses, and records its deletion in the change journal with the
/// value every field had, both as one unit (CPT-16.20). The recipes whose steps use it are asked
/// inside the unit, through a port Recipes is composed behind; an appliance a step uses is refused
/// as `appliance_in_use`, the refusal naming the recipes, and nothing is written: their steps are
/// given another appliance, or none, first. Its undo (`undo_profitability_deletion`) brings it
/// back under its identifier.
pub async fn delete_appliance<U, R>(
    ports: DeleteAppliancePorts<'_, U, R>,
    request: DeleteApplianceRequest,
) -> Result<Deletion, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ApplianceRepository<Error = U::Error>,
    R: RecipesUsingAnAppliance<U::Stores, Error = U::Error>,
{
    let DeleteApplianceRequest { id, actor } = request;
    let recipes = ports.recipes;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let unknown = || {
            Outcome::Undo(Err(Refusal {
                outcome: DeleteApplianceOutcome::UnknownAppliance,
                message: unknown_appliance_message(id),
            }))
        };
        let Some(appliance) = stores.find_appliance_for_change(id).await? else {
            return Ok(unknown());
        };
        let using = recipes.recipes_using_appliance(stores, id).await?;
        if !using.is_empty() {
            return Ok(Outcome::Undo(Err(appliance_in_use(&appliance, using))));
        }
        Ok(if remove_with_its_entry(stores, entries, id).await? {
            Outcome::Commit(Ok(()))
        } else {
            unknown()
        })
    };
    ports.writes.run(&actor, work).await
}

/// The refusal of an appliance steps use: their recipes, in the order of their names in French.
fn appliance_in_use(
    appliance: &Appliance,
    mut recipes: Vec<RecipeUsingAnAppliance>,
) -> Refusal<DeleteApplianceOutcome> {
    recipes.sort_by(|first, second| {
        std::cmp::Ordering::from(in_french_order(&first.name, &second.name))
            .then_with(|| first.id.to_string().cmp(&second.id.to_string()))
    });
    let said: Vec<String> = recipes
        .iter()
        .map(|recipe| format!("the recipe \"{}\"", recipe.name))
        .collect();
    let said: Vec<&str> = said.iter().map(String::as_str).collect();
    let object = format!("the appliance \"{}\"", appliance.name().value());
    Refusal {
        message: said_in_use(&object, &said),
        outcome: DeleteApplianceOutcome::ApplianceInUse { recipes },
    }
}

/// Removes an appliance and records its deletion with the value every field had, through the
/// stores of a unit: its deletion (CPT-16.20) and the undo of its creation (CPT-16.8). Says
/// whether it removed it, the entry recorded only once removed.
pub(super) async fn remove_with_its_entry<S: ApplianceRepository>(
    stores: &mut S,
    entries: &mut Entries,
    id: ApplianceId,
) -> Result<bool, S::Error> {
    let Some(before) = stores.find_appliance_for_change(id).await? else {
        return Ok(false);
    };
    let removed = stores.remove_appliance(id).await?;
    if removed {
        entries.record(JOURNALED_APPLIANCE.deleted(id.to_string(), &APPLIANCE_FIELDS, &before));
    }
    Ok(removed)
}

/// Brings back an appliance removed, under its identifier, with the value every field had, and
/// records its creation, through the stores of a unit: the undo of the undo of its creation
/// (CPT-16.8). An entry kept before the icon holds none: the appliance takes the one its name
/// suggests. Refused as `name_taken` when another appliance has its name since; a deletion that
/// does not hold what an appliance is, as `unreadable`.
pub(super) async fn restore_with_its_entry<S: ApplianceRepository>(
    stores: &mut S,
    entries: &mut Entries,
    before: ValuesBefore<'_>,
) -> Result<Result<(), Refusal<UndoOutcome>>, S::Error> {
    let read = || -> Result<Appliance, Refusal<UndoOutcome>> {
        let description = ApplianceDescription {
            id: before.id()?.into(),
            name: before.text("name")?.to_string(),
            power: before.ratio("power")?,
            utilisation: Some(before.ratio("utilisation")?),
            icon: before.optional_text("icon")?.map(str::to_string),
        };
        Appliance::define(description)
            .map_err(|refusal| undo_refused(UndoOutcome::Unreadable, refusal.message))
    };
    let appliance = match read() {
        Ok(appliance) => appliance,
        Err(refusal) => return Ok(Err(refusal)),
    };
    Ok(
        match create_appliance_in_a_unit(stores, entries, &appliance).await? {
            ApplianceAddition::Added => Ok(()),
            ApplianceAddition::NameAlreadyUsed => Err(undo_refused(
                UndoOutcome::NameTaken,
                "another appliance has its name since",
            )),
        },
    )
}

/// Every appliance of the venue, in the order of their names in French.
pub async fn read_appliances<R: ApplianceReading>(
    appliances: &R,
) -> Result<Vec<Appliance>, R::Error> {
    Ok(in_the_order_of_their_names(
        appliances.list_appliances().await?,
    ))
}
