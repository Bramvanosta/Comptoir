use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{IdGenerator, Refusal};

use super::supplier_ports::{SupplierAddition, SupplierReading, SupplierRepository};
use super::supplier_writes::{JOURNALED_SUPPLIER, refused, supplier_name_already_used};
use crate::domain::supplier::{
    Supplier, SupplierDefinitionOutcome, SupplierDescription, SupplierField,
};

/// Why creating a supplier is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CreateSupplierOutcome {
    /// `invalid_name`: the text is not a name.
    InvalidName,
    /// `invalid_note`: the text is not a note.
    InvalidNote,
    /// `name_already_used`: a supplier has the name, whatever the case of its letters; it is
    /// given when it could be read once the unit had ended.
    NameAlreadyUsed { existing: Option<Supplier> },
}

impl CreateSupplierOutcome {
    /// The field the refusal is about, when it is about one.
    pub fn field(&self) -> Option<SupplierField> {
        match self {
            Self::InvalidName => Some(SupplierField::Name),
            Self::InvalidNote => Some(SupplierField::Note),
            Self::NameAlreadyUsed { .. } => None,
        }
    }
}

impl From<SupplierDefinitionOutcome> for CreateSupplierOutcome {
    fn from(outcome: SupplierDefinitionOutcome) -> Self {
        match outcome {
            SupplierDefinitionOutcome::InvalidName => Self::InvalidName,
            SupplierDefinitionOutcome::InvalidNote => Self::InvalidNote,
        }
    }
}

/// What creating a supplier goes through: the suppliers read outside any unit, the write unit,
/// and what gives the identifier of the supplier.
pub struct CreateSupplierPorts<'a, R, U> {
    pub suppliers: &'a R,
    pub writes: &'a U,
    pub ids: &'a dyn IdGenerator,
}

/// What a person creates a supplier with, and who creates it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateSupplierRequest {
    pub name: String,
    /// What a person noted about the supplier. Empty once trimmed, it is no note.
    pub note: Option<String>,
    pub actor: Actor,
}

/// Creates a supplier under a name no supplier has, whatever the case of its letters, and records
/// its creation in the change journal with the value of every field, both as one unit. Gives the
/// supplier created, or the refusal; fails when the unit does.
pub async fn create_supplier<R, U>(
    ports: CreateSupplierPorts<'_, R, U>,
    request: CreateSupplierRequest,
) -> Result<Result<Supplier, Refusal<CreateSupplierOutcome>>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: SupplierRepository<Error = U::Error>,
    R: SupplierReading<Error = U::Error>,
{
    let CreateSupplierRequest { name, note, actor } = request;
    let id = ports.ids.new_id().into();
    let supplier = match Supplier::define(SupplierDescription { id, name, note }) {
        Ok(supplier) => supplier,
        Err(refusal) => return Ok(Err(refused(refusal))),
    };
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        add_with_its_entry(stores, entries, &supplier).await
    };
    let addition = ports.writes.run(&actor, work).await?;
    if addition == SupplierAddition::Added {
        return Ok(Ok(supplier));
    }
    let (message, existing) = supplier_name_already_used(ports.suppliers, supplier.name())
        .await
        .map_err(WriteFailure::Failed)?;
    let outcome = CreateSupplierOutcome::NameAlreadyUsed { existing };
    Ok(Err(Refusal { outcome, message }))
}

/// The work of the unit: keeps the supplier and records its creation, or keeps nothing when its
/// name is used.
async fn add_with_its_entry<S: SupplierRepository>(
    stores: &mut S,
    entries: &mut Entries,
    supplier: &Supplier,
) -> Result<Outcome<SupplierAddition>, S::Error> {
    let addition = stores.add_supplier(supplier).await?;
    if addition != SupplierAddition::Added {
        return Ok(Outcome::Undo(addition));
    }
    let fields = &SupplierField::ALL;
    entries.record(JOURNALED_SUPPLIER.created(supplier.id().to_string(), fields, supplier));
    Ok(Outcome::Commit(addition))
}
