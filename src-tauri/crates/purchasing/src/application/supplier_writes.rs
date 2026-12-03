use comptoir_journal::Journaled;
use comptoir_kernel::{Name, Refusal};
use serde_json::{Value, json};

use super::supplier_ports::SupplierReading;
use crate::domain::supplier::{Supplier, SupplierDefinitionOutcome, SupplierField, SupplierId};

/// The kind of object a supplier is in the change journal.
pub const SUPPLIER_OBJECT_KIND: &str = "supplier";

fn name_of(field: SupplierField) -> &'static str {
    match field {
        SupplierField::Name => "name",
        SupplierField::Note => "note",
    }
}

/// The value of a field of a supplier as the change journal keeps it: the name as it is written,
/// the note as it is written, or `null` when the supplier has none.
fn value_of(supplier: &Supplier, field: SupplierField) -> Value {
    match field {
        SupplierField::Name => json!(supplier.name().value()),
        SupplierField::Note => supplier.note().map_or(Value::Null, |note| json!(note)),
    }
}

/// How the change journal tells the changes of a supplier.
pub const JOURNALED_SUPPLIER: Journaled<Supplier, SupplierField> = Journaled {
    object_kind: SUPPLIER_OBJECT_KIND,
    name_of,
    value_of,
};

/// The refusal of a definition, as the outcome of a use case that refuses it.
pub fn refused<O: From<SupplierDefinitionOutcome>>(
    refusal: Refusal<SupplierDefinitionOutcome>,
) -> Refusal<O> {
    Refusal {
        outcome: refusal.outcome.into(),
        message: refusal.message,
    }
}

pub fn unknown_supplier_message(id: SupplierId) -> String {
    format!("no supplier has the identifier {id}")
}

/// The message of the refusal of a name a supplier has already, which names that supplier as it is
/// written, and that supplier. It is read once the unit that refused has ended; when it is gone by
/// then, the name asked for stands for it.
pub async fn supplier_name_already_used<R: SupplierReading>(
    suppliers: &R,
    name: &Name,
) -> Result<(String, Option<Supplier>), R::Error> {
    let existing = suppliers.find_supplier_by_name(name).await?;
    let said = existing.as_ref().map_or(name, Supplier::name).value();
    Ok((
        format!("the name is already used by the supplier \"{said}\""),
        existing,
    ))
}
