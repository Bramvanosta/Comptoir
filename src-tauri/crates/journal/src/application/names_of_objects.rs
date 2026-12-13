use std::collections::HashMap;

use comptoir_kernel::folded_for_a_search;
use serde_json::Value;

use super::journal_reading::{ChangeJournalReading, EntryNamingValues, NamingField, ValueAsked};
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

/// Where the values that name objects are looked up: the value a field of an object had once the
/// entry of a recording number was recorded, from the latest entry of the object up to it that
/// holds the field.
trait NamingValues {
    fn value_at(&self, object: &ObjectAt, field: &str, at: i64) -> Option<&Value>;
}

fn value_of<'v>(
    values: &'v impl NamingValues,
    object: &ObjectAt,
    field: &str,
) -> Option<&'v Value> {
    values.value_at(object, field, object.at)
}

/// The value of a field of an object just before its entry: in the entries recorded before it.
fn value_before<'v>(
    values: &'v impl NamingValues,
    object: &ObjectAt,
    field: &str,
) -> Option<&'v Value> {
    values.value_at(object, field, object.at - 1)
}

/// The values the journal held, by the value asked, filled as they are read level by level.
#[derive(Default)]
struct ValuesRead(HashMap<ValueAsked, Option<Value>>);

impl NamingValues for ValuesRead {
    fn value_at(&self, object: &ObjectAt, field: &str, at: i64) -> Option<&Value> {
        self.0
            .get(&ValueAsked {
                at_or_before: at,
                ..asked_of(object, field)
            })
            .and_then(Option::as_ref)
    }
}

/// The values a field held, each with the recording number of the entry that holds it.
type ValuesHeld = Vec<(i64, Option<Value>)>;

/// The values of the fields of the objects of one kind, by the identifier of the object, then by
/// the name of the field.
type ValuesOfAKind = HashMap<String, HashMap<String, ValuesHeld>>;

/// The values of the fields that name objects as every entry of the journal holds them, by the
/// kind of the object, its identifier and the field, in the order of their recording: read at
/// once for a search, and looked up by borrowed names, without a key built for each lookup.
#[derive(Default)]
struct ValuesOfTheJournal(HashMap<String, ValuesOfAKind>);

impl NamingValues for ValuesOfTheJournal {
    fn value_at(&self, object: &ObjectAt, field: &str, at: i64) -> Option<&Value> {
        let held = self
            .0
            .get(object.kind.as_str())?
            .get(object.id.as_str())?
            .get(field)?;
        let up_to = held.partition_point(|(number, _)| *number <= at);
        up_to
            .checked_sub(1)
            .and_then(|latest| held[latest].1.as_ref())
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

/// The value of a field of an object just before its entry, as it is asked of the journal.
fn asked_before(object: &ObjectAt, field: &str) -> ValueAsked {
    ValueAsked {
        at_or_before: object.at - 1,
        ..asked_of(object, field)
    }
}

/// The objects an object refers to through the fields of its naming, once their values are read.
fn referred_by(
    object: &ObjectAt,
    naming: ObjectNaming,
    values: &impl NamingValues,
) -> Vec<ObjectAt> {
    let at_the_entry = |kind: &str, value: Option<&Value>| match value {
        Some(Value::String(id)) => Some(ObjectAt {
            kind: kind.to_string(),
            id: id.clone(),
            at: object.at,
        }),
        _ => None,
    };
    let of_kind = |kind: &str, field: &str| at_the_entry(kind, value_of(values, object, field));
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
            let kind = match value_of(values, object, told.kind_field) {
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
                at_the_entry(
                    reference.kind,
                    value_before(values, object, reference.field),
                )
            }));
            objects
        }
        ObjectNaming::TheObjectsItRefersToThenThoseItLeft(references) => {
            let mut objects = referred(references);
            objects.extend(references.iter().filter_map(|reference| {
                let before = value_before(values, object, reference.field)?;
                let after = value_of(values, object, reference.field);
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
fn names_of(
    object: &ObjectAt,
    namings: ObjectNamings,
    values: &impl NamingValues,
) -> Vec<ObjectName> {
    names_below(object, namings, values, 0)
}

fn names_below(
    object: &ObjectAt,
    namings: ObjectNamings,
    values: &impl NamingValues,
    depth: usize,
) -> Vec<ObjectName> {
    if depth >= DEEPEST_NAMING {
        panic!("The namings of the journal refer deeper than {DEEPEST_NAMING} objects.");
    }
    let Some(naming) = namings.of_kind(&object.kind) else {
        return Vec::new();
    };
    match naming {
        ObjectNaming::ItsField(field) => vec![ObjectName {
            kind: object.kind.clone(),
            id: object.id.clone(),
            name: match value_of(values, object, field) {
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
                .flat_map(|referred| names_below(referred, namings, values, depth + 1))
                .collect()
        }
    }
}

fn object_at(recorded: &RecordedEntry) -> ObjectAt {
    ObjectAt {
        kind: recorded.entry.object_kind().to_string(),
        id: recorded.entry.object_id().to_string(),
        at: recorded.recording_number,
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
    let objects: Vec<ObjectAt> = recorded.iter().map(object_at).collect();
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

/// What names the objects of the whole journal, read in one read: every entry of a kind that is
/// named, and the values of the fields that name the objects, as each entry holds them. A search
/// judges the names of every entry on it, and the page it finds is named from it, with no read
/// more: one read whatever the journal holds, though that read, and the judging of every entry,
/// take a time that grows with the journal (on SQLite, 0.3 s to read 200,000 entries).
pub(crate) struct NamesOfTheJournal {
    namings: ObjectNamings,
    entries: Vec<ObjectAt>,
    values: ValuesOfTheJournal,
}

impl NamesOfTheJournal {
    pub(crate) async fn read<J: ChangeJournalReading>(
        journal: &J,
        namings: ObjectNamings,
    ) -> Result<Self, J::Error> {
        let mut fields: Vec<NamingField> = Vec::new();
        for named in namings.0 {
            for field in named.naming.fields() {
                let naming = NamingField {
                    object_kind: named.kind,
                    field,
                };
                if !fields.contains(&naming) {
                    fields.push(naming);
                }
            }
        }
        let read = journal.naming_values(&fields).await?;
        let mut values = ValuesOfTheJournal::default();
        let mut entries = Vec::with_capacity(read.len());
        for EntryNamingValues {
            recording_number,
            object_kind,
            object_id,
            values: held,
        } in read
        {
            if !held.is_empty() {
                let of_the_object = values
                    .0
                    .entry(object_kind.clone())
                    .or_default()
                    .entry(object_id.clone())
                    .or_default();
                for (field, value) in held {
                    of_the_object
                        .entry(field)
                        .or_default()
                        .push((recording_number, value));
                }
            }
            entries.push(ObjectAt {
                kind: object_kind,
                id: object_id,
                at: recording_number,
            });
        }
        Ok(Self {
            namings,
            entries,
            values,
        })
    }

    /// The recording numbers of the entries one of whose names at the entry holds the search,
    /// whatever its accents, its ligatures and its case, in the order of their recording.
    pub(crate) fn entries_named_with(&self, search: &str) -> Vec<i64> {
        let searched = folded_for_a_search(search);
        self.entries
            .iter()
            .filter(|object| {
                names_of(object, self.namings, &self.values)
                    .iter()
                    .filter_map(|named| named.name.as_deref())
                    .any(|name| folded_for_a_search(name).contains(&searched))
            })
            .map(|object| object.at)
            .collect()
    }

    /// The names each entry gives its object, as they were once it was recorded, as
    /// `names_at_their_entries` reads them.
    pub(crate) fn names_at_their_entries(
        &self,
        recorded: &[RecordedEntry],
    ) -> Vec<Vec<ObjectName>> {
        recorded
            .iter()
            .map(|recorded| names_of(&object_at(recorded), self.namings, &self.values))
            .collect()
    }
}
