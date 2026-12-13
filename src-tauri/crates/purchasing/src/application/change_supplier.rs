use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{Name, Refusal};

use super::supplier_ports::{SupplierReading, SupplierReplacement, SupplierRepository};
use super::supplier_writes::{
    JOURNALED_SUPPLIER, refused, supplier_name_already_used, unknown_supplier_message,
};
use crate::domain::supplier::{
    Supplier, SupplierChange, SupplierChanging, SupplierDefinitionOutcome, SupplierField,
    SupplierId,
};

/// Why changing a supplier is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeSupplierOutcome {
    /// `invalid_name`: the text is not a name.
    InvalidName,
    /// `invalid_note`: the text is not a note.
    InvalidNote,
    /// `name_already_used`: another supplier has the name, whatever the case of its letters; it
    /// is given when it could be read once the unit had ended.
    NameAlreadyUsed { existing: Option<Supplier> },
    /// `unknown_supplier`: no supplier has the identifier.
    UnknownSupplier,
}

impl ChangeSupplierOutcome {
    /// The field the refusal is about, when it is about one.
    pub fn field(&self) -> Option<SupplierField> {
        match self {
            Self::InvalidName => Some(SupplierField::Name),
            Self::InvalidNote => Some(SupplierField::Note),
            Self::NameAlreadyUsed { .. } | Self::UnknownSupplier => None,
        }
    }
}

impl From<SupplierDefinitionOutcome> for ChangeSupplierOutcome {
    fn from(outcome: SupplierDefinitionOutcome) -> Self {
        match outcome {
            SupplierDefinitionOutcome::InvalidName => Self::InvalidName,
            SupplierDefinitionOutcome::InvalidNote => Self::InvalidNote,
        }
    }
}

/// What changing a supplier goes through: the suppliers read outside any unit, and the write
/// unit.
pub struct ChangeSupplierPorts<'a, R, U> {
    pub suppliers: &'a R,
    pub writes: &'a U,
}

/// The supplier a person changes, what changes of it, and who changes it, as the change journal
/// names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeSupplierRequest {
    pub id: SupplierId,
    /// Only the fields given change; a note given as `Some(None)` is removed.
    pub change: SupplierChange,
    pub actor: Actor,
}

/// What the unit gives back: the supplier as it is now, a refusal, or the name another supplier
/// has already, to name that supplier once the unit has ended.
pub(super) enum Changing {
    Changed(SupplierChanging),
    Refused(Refusal<ChangeSupplierOutcome>),
    NameTaken(Name),
}

/// Changes the fields of a supplier that a change gives, and records in the change journal the
/// fields whose value differs, each with its value before and after, both as one unit. The value
/// before is read inside the unit, the supplier kept from any other change until it ends. A change
/// that gives every field the value it had keeps nothing and records nothing.
pub async fn change_supplier<R, U>(
    ports: ChangeSupplierPorts<'_, R, U>,
    request: ChangeSupplierRequest,
) -> Result<Result<SupplierChanging, Refusal<ChangeSupplierOutcome>>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: SupplierRepository<Error = U::Error>,
    R: SupplierReading<Error = U::Error>,
{
    let ChangeSupplierRequest { id, change, actor } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        change_with_its_entry(stores, entries, id, change).await
    };
    let changing = ports.writes.run(&actor, work).await?;
    match changing {
        Changing::Changed(changing) => Ok(Ok(changing)),
        Changing::Refused(refusal) => Ok(Err(refusal)),
        Changing::NameTaken(name) => {
            let refusal = name_taken(ports.suppliers, &name).await;
            Ok(Err(refusal.map_err(WriteFailure::Failed)?))
        }
    }
}

/// The work of the unit: reads the supplier for a change, changes it unless it is refused, and
/// records the fields that differ.
pub(super) async fn change_with_its_entry<S: SupplierRepository>(
    stores: &mut S,
    entries: &mut Entries,
    id: SupplierId,
    change: SupplierChange,
) -> Result<Outcome<Changing>, S::Error> {
    let Some(before) = stores.find_supplier_for_change(id).await? else {
        return Ok(undone(unknown_supplier(id)));
    };
    let changing = match before.changed_by(change) {
        Ok(changing) => changing,
        Err(refusal) => return Ok(undone(refused(refusal))),
    };
    if changing.changed_fields.is_empty() {
        return Ok(Outcome::Commit(Changing::Changed(changing)));
    }
    let after = &changing.supplier;
    let replacement = stores.replace_supplier(after).await?;
    if let Some(not_replaced) = not_replaced(replacement, after) {
        return Ok(Outcome::Undo(not_replaced));
    }
    let fields = &changing.changed_fields;
    entries.record(JOURNALED_SUPPLIER.changed(id.to_string(), fields, &before, after));
    Ok(Outcome::Commit(Changing::Changed(changing)))
}

/// The refusal of a name another supplier has, which names that supplier, read once the unit
/// has ended.
async fn name_taken<R: SupplierReading>(
    suppliers: &R,
    name: &Name,
) -> Result<Refusal<ChangeSupplierOutcome>, R::Error> {
    let (message, existing) = supplier_name_already_used(suppliers, name).await?;
    let outcome = ChangeSupplierOutcome::NameAlreadyUsed { existing };
    Ok(Refusal { outcome, message })
}

fn undone(refusal: Refusal<ChangeSupplierOutcome>) -> Outcome<Changing> {
    Outcome::Undo(Changing::Refused(refusal))
}

fn unknown_supplier(id: SupplierId) -> Refusal<ChangeSupplierOutcome> {
    Refusal {
        outcome: ChangeSupplierOutcome::UnknownSupplier,
        message: unknown_supplier_message(id),
    }
}

/// What the unit gives back when the supplier was not replaced, or nothing when it was.
fn not_replaced(replacement: SupplierReplacement, supplier: &Supplier) -> Option<Changing> {
    match replacement {
        SupplierReplacement::Replaced => None,
        SupplierReplacement::NameAlreadyUsed => Some(Changing::NameTaken(supplier.name().clone())),
        SupplierReplacement::UnknownSupplier => {
            Some(Changing::Refused(unknown_supplier(supplier.id())))
        }
    }
}
