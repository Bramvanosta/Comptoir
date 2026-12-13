use std::collections::HashMap;

use serde_json::Value;

use super::journal_reading::{ChangeJournalReading, ValueAsked};
use crate::domain::change_entry::RecordedEntry;
use crate::domain::object_naming::{ObjectName, ObjectNaming, ObjectNamings, Reference};

// How many objects deep a name is looked for: a price is named by its offer, which is named by its
// article and its supplier, two levels below the entry. Beyond it the namings loop, a fault of the
// composition.
const DEEPEST_NAMING: usize = 4;

/// An object as it was once the entry of a recording number was recorded.
#[derive(Clone, Debug)]
struct ObjectAt {
    kind: String,
    id: String,
    at: i64,
}

/// The values the journal held, by the value asked, filled as they are read.
#[derive(Default)]
struct ValuesRead(HashMap<ValueAsked, Option<Value>>);

impl ValuesRead {
    fn value_of(&self, object: &ObjectAt, field: &str) -> Option<&Value> {
        self.0
            .get(&asked_of(object, field))
            .and_then(Option::as_ref)
    }

    fn value_before(&self, object: &ObjectAt, field: &str) -> Option<&Value> {
        self.0
            .get(&asked_before(object, field))
            .and_then(Option::as_ref)
    }
}

fn asked_of(object: &ObjectAt, field: &str) -> ValueAsked {
    ValueAsked {
        object_kind: object.kind.clone(),
        object_id: object.id.clone(),
        field: field.to_string(),
        at_or_before: object.at,
    }
}

/// The value of a field of an object just before its entry: in the entries recorded before it.
fn asked_before(object: &ObjectAt, field: &str) -> ValueAsked {
    ValueAsked {
        at_or_before: object.at - 1,
        ..asked_of(object, field)
    }
}

/// The objects an object refers to through the fields of its naming, once their values are read.
fn referred_by(object: &ObjectAt, naming: ObjectNaming, values: &ValuesRead) -> Vec<ObjectAt> {
    let at_the_entry = |kind: &str, value: Option<&Value>| match value {
        Some(Value::String(id)) => Some(ObjectAt {
            kind: kind.to_string(),
            id: id.clone(),
            at: object.at,
        }),
        _ => None,
    };
    let of_kind = |kind: &str, field: &str| at_the_entry(kind, values.value_of(object, field));
    let referred = |references: &[Reference]| -> Vec<ObjectAt> {
        references
            .iter()
            .filter_map(|reference| of_kind(reference.kind, reference.field))
            .collect()
    };
    match naming {
        ObjectNaming::ItsField(_) => Vec::new(),
        ObjectNaming::TheObjectsItRefersTo(references) => referred(references),
        ObjectNaming::TheObjectsItRefersToThenOfAToldKind(references, told) => {
            let kind = match values.value_of(object, told.kind_field) {
                Some(Value::String(value)) => told.kind_told(value),
                _ => None,
            };
            let mut objects = referred(references);
            objects.extend(kind.and_then(|kind| of_kind(kind, told.field)));
            objects
        }
        ObjectNaming::TheObjectsItRefersToThenBeforeAndAfter(references, changing) => {
            let mut objects = referred(references);
            objects.extend(referred(changing));
            objects.extend(changing.iter().filter_map(|reference| {
                at_the_entry(reference.kind, values.value_before(object, reference.field))
            }));
            objects
        }
        ObjectNaming::TheObjectsItRefersToThenThoseItLeft(references) => {
            let mut objects = referred(references);
            objects.extend(references.iter().filter_map(|reference| {
                let before = values.value_before(object, reference.field)?;
                let after = values.value_of(object, reference.field);
                if after == Some(before) {
                    return None;
                }
                at_the_entry(reference.kind, Some(before))
            }));
            objects
        }
    }
}

/// The names of an object, from the values read: its own, or those of the objects it refers to.
fn names_of(object: &ObjectAt, namings: ObjectNamings, values: &ValuesRead) -> Vec<ObjectName> {
    let Some(naming) = namings.of_kind(&object.kind) else {
        return Vec::new();
    };
    match naming {
        ObjectNaming::ItsField(field) => vec![ObjectName {
            kind: object.kind.clone(),
            id: object.id.clone(),
            name: match values.value_of(object, field) {
                Some(Value::String(name)) => Some(name.clone()),
                _ => None,
            },
        }],
        ObjectNaming::TheObjectsItRefersTo(_)
        | ObjectNaming::TheObjectsItRefersToThenOfAToldKind(..)
        | ObjectNaming::TheObjectsItRefersToThenBeforeAndAfter(..)
        | ObjectNaming::TheObjectsItRefersToThenThoseItLeft(_) => {
            referred_by(object, naming, values)
                .iter()
                .flat_map(|referred| names_of(referred, namings, values))
                .collect()
        }
    }
}

/// The names each entry gives its object, as they were once it was recorded, read from the
/// journal alone, each value from the latest entry of its object up to the entry listed, that
/// entry included: one read of the journal per level of naming (at most three today: a price, its
/// offer, then its article and its supplier), whatever the number of entries. An object renamed
/// or deleted since keeps its name of then.
pub(crate) async fn names_at_their_entries<J: ChangeJournalReading>(
    journal: &J,
    namings: ObjectNamings,
    recorded: &[RecordedEntry],
) -> Result<Vec<Vec<ObjectName>>, J::Error> {
    let objects: Vec<ObjectAt> = recorded
        .iter()
        .map(|recorded| ObjectAt {
            kind: recorded.entry.object_kind().to_string(),
            id: recorded.entry.object_id().to_string(),
            at: recorded.recording_number,
        })
        .collect();
    let mut values = ValuesRead::default();
    read_level_by_level(journal, namings, &mut values, objects.clone()).await?;
    Ok(objects
        .iter()
        .map(|object| names_of(object, namings, &values))
        .collect())
}

async fn read_level_by_level<J: ChangeJournalReading>(
    journal: &J,
    namings: ObjectNamings,
    values: &mut ValuesRead,
    objects: Vec<ObjectAt>,
) -> Result<(), J::Error> {
    let mut level = objects;
    let mut depth = 0;
    while !level.is_empty() {
        if depth >= DEEPEST_NAMING {
            panic!("The namings of the journal refer deeper than {DEEPEST_NAMING} objects.");
        }
        read_values_naming(journal, namings, values, &level).await?;
        level = level
            .iter()
            .flat_map(|object| {
                namings
                    .of_kind(&object.kind)
                    .map(|naming| referred_by(object, naming, values))
                    .unwrap_or_default()
            })
            .collect();
        depth += 1;
    }
    Ok(())
}

/// Reads in one read the values that name these objects. No value is asked twice: one entry tells
/// one object, and the objects it refers to, of other kinds or ids, share its recording number;
/// a value just before the entry is asked at the number before it.
async fn read_values_naming<J: ChangeJournalReading>(
    journal: &J,
    namings: ObjectNamings,
    values: &mut ValuesRead,
    objects: &[ObjectAt],
) -> Result<(), J::Error> {
    let asked: Vec<ValueAsked> = objects
        .iter()
        .flat_map(|object| {
            let naming = namings.of_kind(&object.kind);
            let fields = naming.map(|naming| naming.fields()).unwrap_or_default();
            let before = naming
                .map(|naming| naming.fields_before())
                .unwrap_or_default();
            fields
                .into_iter()
                .map(|field| asked_of(object, field))
                .chain(before.into_iter().map(|field| asked_before(object, field)))
        })
        .collect();
    if asked.is_empty() {
        return Ok(());
    }
    let answers = journal.entry_values_at(&asked).await?;
    let mut answers = answers.into_iter();
    for one in asked {
        values.0.insert(one, answers.next().flatten());
    }
    Ok(())
}
