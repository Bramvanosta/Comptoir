use comptoir_kernel::{Quantity, Ratio, RatioWireForm};
use serde_json::{Value, json};

use super::change_entry::{ChangeAction, FieldChange, ObjectChange};

/// How a context tells the journal the changes of one kind of object `O`, whose fields are `F`:
/// the word of the glossary for the kind, the name of each field, and the value of a field of an
/// object as the journal keeps it. A context declares one per kind of object it writes, with the
/// names and the values of the TypeScript, so that the Activity page reads both alike.
pub struct Journaled<O, F> {
    pub object_kind: &'static str,
    pub name_of: fn(F) -> &'static str,
    pub value_of: fn(&O, F) -> Value,
}

impl<O, F: Copy> Journaled<O, F> {
    /// The creation of the object, with the value of each field.
    pub fn created(&self, object_id: String, fields: &[F], object: &O) -> ObjectChange {
        self.change(object_id, ChangeAction::Created, fields, |field| {
            FieldChange::created((self.name_of)(field), (self.value_of)(object, field))
        })
    }

    /// The change of the object, with the value before and after of each field that differs.
    pub fn changed(&self, object_id: String, fields: &[F], before: &O, after: &O) -> ObjectChange {
        self.change(object_id, ChangeAction::Changed, fields, |field| {
            FieldChange::changed(
                (self.name_of)(field),
                (self.value_of)(before, field),
                (self.value_of)(after, field),
            )
        })
    }

    /// The deletion of the object, with the value each field had.
    pub fn deleted(&self, object_id: String, fields: &[F], before: &O) -> ObjectChange {
        self.change(object_id, ChangeAction::Deleted, fields, |field| {
            FieldChange::deleted((self.name_of)(field), (self.value_of)(before, field))
        })
    }

    fn change(
        &self,
        object_id: String,
        action: ChangeAction,
        fields: &[F],
        field_change: impl Fn(F) -> FieldChange,
    ) -> ObjectChange {
        ObjectChange {
            object_kind: self.object_kind.to_string(),
            object_id,
            action,
            fields: fields.iter().copied().map(field_change).collect(),
        }
    }
}

/// A ratio as the journal keeps it, in its exact wire form, or `null` when there is none:
/// `{ "numerator": "25", "denominator": "2" }`.
pub fn journaled_ratio(ratio: Option<&Ratio>) -> Value {
    ratio.map_or(Value::Null, |ratio| {
        let wire = RatioWireForm::of(ratio);
        json!({ "numerator": wire.numerator, "denominator": wire.denominator })
    })
}

/// A quantity as the journal keeps it, in its exact wire form, or `null` when there is none:
/// `{ "value": { "numerator": "103", "denominator": "100" }, "unit": "kilogram" }`.
pub fn journaled_quantity(quantity: Option<&Quantity>) -> Value {
    quantity.map_or(Value::Null, |quantity| {
        json!({
            "value": journaled_ratio(Some(quantity.value())),
            "unit": quantity.unit().name(),
        })
    })
}
