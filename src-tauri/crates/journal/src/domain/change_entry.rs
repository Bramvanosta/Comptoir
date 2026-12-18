use chrono::{DateTime, Utc};
use comptoir_kernel::{Refusal, optional_line_of};
use serde_json::Value;
use uuid::Uuid;

use super::actor::Actor;
use super::station::StationId;
use super::write::WriteId;

/// The kind of the objects an assistant asks the person to validate, as the journal names them:
/// the word of the glossary for a request (CPT-16.10). Its creation is an asking
/// (`ChangeEntry::is_an_asking`).
pub const ASKED_OBJECT_KIND: &str = "request";

/// What happened to an object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeAction {
    Created,
    Changed,
    Deleted,
}

impl ChangeAction {
    /// The word the journal keeps for the action.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Created => "created",
            Self::Changed => "changed",
            Self::Deleted => "deleted",
        }
    }

    /// What a field of an object that went through the action holds, in a few words.
    fn values_said(self) -> &'static str {
        match self {
            Self::Created => "its value after and none before",
            Self::Changed => "its value before and its value after",
            Self::Deleted => "its value before and none after",
        }
    }
}

/// Where a write started, beside its actor: a closed list, noted in the detail of its entries. A
/// write that started as a draft read from a photo is the person's, from a photo; the recording of
/// an invoice read by AI is the person's, from an invoice (CPT-29.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Photo,
    Invoice,
}

impl Source {
    /// The word the journal keeps for the source.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Photo => "photo",
            Self::Invoice => "invoice",
        }
    }

    /// The source of a word the journal keeps, none for a word outside the list.
    pub fn of_word(word: &str) -> Option<Self> {
        match word {
            "photo" => Some(Self::Photo),
            "invoice" => Some(Self::Invoice),
            _ => None,
        }
    }
}

/// A field with its values: none before for a created object, none after for a deleted one. A
/// value is the one its owner gives, kept as JSON and never interpreted by the journal.
#[derive(Clone, Debug, PartialEq)]
pub struct FieldChange {
    name: String,
    before: Option<Value>,
    after: Option<Value>,
}

impl FieldChange {
    /// A field of a created object, with its value.
    pub fn created(name: &str, after: Value) -> Self {
        Self {
            name: name.to_string(),
            before: None,
            after: Some(after),
        }
    }

    /// A field of a changed object, with its value before and its value after.
    pub fn changed(name: &str, before: Value, after: Value) -> Self {
        Self {
            name: name.to_string(),
            before: Some(before),
            after: Some(after),
        }
    }

    /// A field of a deleted object, with the value it had.
    pub fn deleted(name: &str, before: Value) -> Self {
        Self {
            name: name.to_string(),
            before: Some(before),
            after: None,
        }
    }

    /// A field with the values an adapter of the journal reads back of a recorded entry.
    pub fn with_values(name: &str, before: Option<Value>, after: Option<Value>) -> Self {
        Self {
            name: name.to_string(),
            before,
            after,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn before(&self) -> Option<&Value> {
        self.before.as_ref()
    }

    pub fn after(&self) -> Option<&Value> {
        self.after.as_ref()
    }

    fn holds_what(&self, action: ChangeAction) -> bool {
        let (before, after) = match action {
            ChangeAction::Created => (false, true),
            ChangeAction::Changed => (true, true),
            ChangeAction::Deleted => (true, false),
        };
        self.before.is_some() == before && self.after.is_some() == after
    }
}

/// One change of one object, as a use case gives it: the entry is made of it by the write unit,
/// with its identifier, its actor, its station and its time.
#[derive(Clone, Debug, PartialEq)]
pub struct ObjectChange {
    /// The word of the glossary for the object, chosen by the context that owns it, in lower
    /// case: `recipe`, `supplier-offer`.
    pub object_kind: String,
    pub object_id: String,
    pub action: ChangeAction,
    pub fields: Vec<FieldChange>,
}

/// Why an entry cannot be made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryOutcome {
    /// The kind of the object is not a word of the glossary in lower case.
    InvalidObjectKind,
    /// A text of the entry is empty.
    EmptyText,
    /// A text of the entry is longer than the journal keeps, or holds a character nobody sees.
    InvalidText,
    /// A change names no field: nothing happened.
    NothingChanged,
    /// A field does not hold the values of the action.
    ValuesAgainstAction,
    /// A value is nested deeper than the journal keeps.
    UnsupportedValue,
}

/// The longest kind of an object.
pub const MAXIMUM_OBJECT_KIND_LENGTH: usize = 40;
// The longest texts an entry keeps for ever, in UTF-16 code units, as the TypeScript journal:
// well above what an identifier or a name is, so that nobody stores a document through one.
pub const MAXIMUM_OBJECT_ID_LENGTH: usize = 200;
pub const MAXIMUM_FIELD_NAME_LENGTH: usize = 100;
pub const MAXIMUM_ACTOR_NAME_LENGTH: usize = 100;
/// How deep a value may nest lists and objects, as the TypeScript journal: deeper than any object
/// of the product, and shallow enough that reading a value back never exhausts the stack.
pub const MAXIMUM_VALUE_DEPTH: usize = 32;

/// Whether a value nests lists and objects deeper than a number of levels; it reads no deeper.
fn is_nested_deeper_than(levels: usize, value: &Value) -> bool {
    match value {
        Value::Array(list) => {
            levels == 0
                || list
                    .iter()
                    .any(|part| is_nested_deeper_than(levels - 1, part))
        }
        Value::Object(object) => {
            levels == 0
                || object
                    .values()
                    .any(|part| is_nested_deeper_than(levels - 1, part))
        }
        _ => false,
    }
}

/// One change of one object in the journal: who, on which station, when, what, and the fields
/// changed. Never changed afterwards.
#[derive(Clone, Debug, PartialEq)]
pub struct ChangeEntry {
    id: Uuid,
    actor: Actor,
    station: StationId,
    happened_at: DateTime<Utc>,
    object_kind: String,
    object_id: String,
    action: ChangeAction,
    fields: Vec<FieldChange>,
    source: Option<Source>,
    write: Option<WriteId>,
    undoes: Option<WriteId>,
}

/// An entry with its recording number, given by the journal when it is recorded: the order of
/// insertion, above the number of every entry recorded before it. Neither the time, which comes
/// from the clock of a station, nor the identifier says which of two entries was recorded first.
#[derive(Clone, Debug, PartialEq)]
pub struct RecordedEntry {
    pub recording_number: i64,
    pub entry: ChangeEntry,
}

fn refused(outcome: EntryOutcome, message: String) -> Refusal<EntryOutcome> {
    Refusal { outcome, message }
}

/// The text kept of a text of the entry, as one line (composed, its runs of spaces made one,
/// trimmed), or its refusal; `said` names which text, and the text is never repeated.
fn line_of(text: &str, said: &str, longest: usize) -> Result<String, Refusal<EntryOutcome>> {
    match optional_line_of(Some(text), longest) {
        Ok(Some(line)) => Ok(line),
        Ok(None) => Err(refused(EntryOutcome::EmptyText, format!("{said} is empty"))),
        Err(what) => Err(refused(EntryOutcome::InvalidText, format!("{said} {what}"))),
    }
}

/// Lower-case words joined by hyphens: `recipe`, `supplier-offer`.
fn is_an_object_kind(kind: &str) -> bool {
    kind.len() <= MAXIMUM_OBJECT_KIND_LENGTH
        && kind
            .split('-')
            .all(|word| !word.is_empty() && word.chars().all(|c| c.is_ascii_lowercase()))
}

fn actor_kept(actor: &Actor) -> Result<Actor, Refusal<EntryOutcome>> {
    Ok(match actor {
        Actor::Person => Actor::Person,
        Actor::Assistant { name } => Actor::Assistant {
            name: line_of(
                name,
                "the name the assistant declared",
                MAXIMUM_ACTOR_NAME_LENGTH,
            )?,
        },
        Actor::System { name } => Actor::System {
            name: line_of(name, "the name of the system", MAXIMUM_ACTOR_NAME_LENGTH)?,
        },
    })
}

impl ChangeEntry {
    /// The entry of a change, or its refusal: a kind of object that is not a lower-case word, a
    /// text of the entry (the identifier of the object, the name of a field, of an assistant or of
    /// the system) empty, too long or holding a control or format character, a change that names
    /// no field, a field whose values are not those of the action, a value nested deeper than
    /// `MAXIMUM_VALUE_DEPTH` levels. The message names the object by its kind and its identifier
    /// and the field by its name, once they are accepted; it never repeats a value, the text it
    /// refuses, nor the name of the actor. The texts are kept as one line.
    pub fn of(
        id: Uuid,
        actor: &Actor,
        station: StationId,
        happened_at: DateTime<Utc>,
        change: ObjectChange,
    ) -> Result<Self, Refusal<EntryOutcome>> {
        let ObjectChange {
            object_kind,
            object_id,
            action,
            fields,
        } = change;
        if !is_an_object_kind(&object_kind) {
            return Err(refused(
                EntryOutcome::InvalidObjectKind,
                format!(
                    "the kind of an object is not a word of the glossary in lower case, at most \
                     {MAXIMUM_OBJECT_KIND_LENGTH} characters, such as recipe or supplier-offer"
                ),
            ));
        }
        let object_id = line_of(
            &object_id,
            &format!("the identifier of the {object_kind}"),
            MAXIMUM_OBJECT_ID_LENGTH,
        )?;
        let actor = actor_kept(actor)?;
        if action == ChangeAction::Changed && fields.is_empty() {
            return Err(refused(
                EntryOutcome::NothingChanged,
                format!(
                    "the change of the {object_kind} {object_id} names no field: nothing \
                     happened, so nothing is recorded"
                ),
            ));
        }
        let mut kept = Vec::with_capacity(fields.len());
        for field in fields {
            let name = line_of(
                &field.name,
                &format!("the name of a field of the {object_kind} {object_id}"),
                MAXIMUM_FIELD_NAME_LENGTH,
            )?;
            if !field.holds_what(action) {
                return Err(refused(
                    EntryOutcome::ValuesAgainstAction,
                    format!(
                        "the field {name} of the {object_kind} {object_id} does not hold what a \
                         {} object has: {}",
                        action.as_str(),
                        action.values_said()
                    ),
                ));
            }
            let values = [&field.before, &field.after];
            if values
                .into_iter()
                .flatten()
                .any(|value| is_nested_deeper_than(MAXIMUM_VALUE_DEPTH, value))
            {
                return Err(refused(
                    EntryOutcome::UnsupportedValue,
                    format!(
                        "the field {name} of the {object_kind} {object_id} holds a value the \
                         journal cannot keep: a value nested deeper than {MAXIMUM_VALUE_DEPTH} \
                         levels"
                    ),
                ));
            }
            kept.push(FieldChange { name, ..field });
        }
        Ok(Self {
            id,
            actor,
            station,
            happened_at,
            object_kind,
            object_id,
            action,
            fields: kept,
            source: None,
            write: None,
            undoes: None,
        })
    }

    /// The entry with the source its write started from, none for a write from nowhere else.
    #[must_use]
    pub fn from_source(mut self, source: Option<Source>) -> Self {
        self.source = source;
        self
    }

    /// Where the write started, none for an entry written before sources were kept.
    pub fn source(&self) -> Option<Source> {
        self.source
    }

    /// The entry in the write `write`, none for an entry written before writes were kept.
    #[must_use]
    pub fn in_write(mut self, write: Option<WriteId>) -> Self {
        self.write = write;
        self
    }

    /// The write the entry belongs to, none for an entry written before writes were kept, whose
    /// write `JournalWrite` reads by its time, its station and its actor.
    pub fn write(&self) -> Option<WriteId> {
        self.write
    }

    /// The entry of a write that undoes the write `undone`, none for any other write.
    #[must_use]
    pub fn undoing(mut self, undone: Option<WriteId>) -> Self {
        self.undoes = undone;
        self
    }

    /// The write the entry's write undoes, none for a write that undoes none and for every entry
    /// written before writes were kept: a restore made by the banner then reads as creations.
    pub fn undoes(&self) -> Option<WriteId> {
        self.undoes
    }

    pub fn id(&self) -> Uuid {
        self.id
    }

    pub fn actor(&self) -> &Actor {
        &self.actor
    }

    pub fn station(&self) -> StationId {
        self.station
    }

    pub fn happened_at(&self) -> DateTime<Utc> {
        self.happened_at
    }

    /// Whether the entry is an asking: an object of the kind `ASKED_OBJECT_KIND` created, which
    /// asks the person to change the data rather than changes it. The pages of the journal, its
    /// search and the count of its actors leave it out; the decision on it is the change they say
    /// (CPT-16.11).
    pub fn is_an_asking(&self) -> bool {
        self.object_kind() == ASKED_OBJECT_KIND && self.action() == ChangeAction::Created
    }

    pub fn object_kind(&self) -> &str {
        &self.object_kind
    }

    pub fn object_id(&self) -> &str {
        &self.object_id
    }

    pub fn action(&self) -> ChangeAction {
        self.action
    }

    pub fn fields(&self) -> &[FieldChange] {
        &self.fields
    }

    /// The change of one object the entry tells.
    pub fn object_change(&self) -> ObjectChange {
        ObjectChange {
            object_kind: self.object_kind.clone(),
            object_id: self.object_id.clone(),
            action: self.action,
            fields: self.fields.clone(),
        }
    }
}
