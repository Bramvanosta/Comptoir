//! The undo of a deletion (decisions.md, "A deletion written at once, undone from the journal"):
//! the entries of the unit that deleted an object, which hold the value every field of what it
//! deleted had, read back field by field, and why an undo is refused, the undo of any write
//! (CPT-16.1) included.

use chrono::{DateTime, Utc};
use comptoir_kernel::{CalendarDay, Quantity, QuantityWireForm, Ratio, RatioWireForm, Refusal};
use serde_json::Value;
use uuid::Uuid;

use super::change_entry::{ChangeAction, ChangeEntry, FieldChange};
use super::write::{JournalWrite, WriteId};

/// The later write that changed one of the objects of a write to undo: its first entry about one
/// of them names the object, and its time is when it changed.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LaterChange {
    /// The later write.
    pub write: WriteId,
    /// The kind of the object it changed, as the journal names it.
    pub object_kind: String,
    /// The identifier of the object it changed.
    pub object_id: String,
    /// The time of the later write.
    pub happened_at: DateTime<Utc>,
}

/// Why an undo is refused.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UndoOutcome {
    /// `nothing_to_undo`: the latest entry of the object is not its deletion: it came back since,
    /// or it was never deleted; no write has the identifier, or it was undone; or its undo would
    /// write nothing (`unless_it_wrote_nothing`).
    NothingToUndo,
    /// `name_taken`: another object has its name since, whatever the case of its letters.
    NameTaken,
    /// `gone`: what it belongs to, or what it names, is gone since.
    Gone,
    /// `place_taken`: its place is taken since: a price on its day, a sale of its product on its
    /// channel, the preferred offer of its article.
    PlaceTaken,
    /// `unreadable`: an entry of its deletion does not hold what it needs, which only an entry
    /// written by a fault meets.
    Unreadable,
    /// `changed_since`: a later write, other than its own undo, changed one of its objects; it
    /// names that write, the object and its time: that write is undone first.
    ChangedSince(LaterChange),
    /// `not_undoable`: a write of the system (the example data, an import) does not undo.
    NotUndoable,
    /// `across_contexts`: the write moves an offer between articles, merges two, or holds objects
    /// of more than one context: the undo of one context does not undo it, the undo of a write
    /// across contexts does, back through the rules of the move and of the merge (CPT-16.18).
    AcrossContexts,
}

/// The refusal of an undo, with its message.
pub fn undo_refused(outcome: UndoOutcome, message: impl Into<String>) -> Refusal<UndoOutcome> {
    Refusal {
        outcome,
        message: message.into(),
    }
}

/// The refusal of an object whose latest entry is not its deletion.
pub fn nothing_to_undo(object_kind: &str, object_id: &str) -> Refusal<UndoOutcome> {
    undo_refused(
        UndoOutcome::NothingToUndo,
        format!("the {object_kind} {object_id} has no deletion to undo: it is back already"),
    )
}

/// The entries one write unit recorded, the deletion of an object among them, in the order of
/// their recording: what the undo of that deletion reads, the objects deleted with it included
/// (the prices of an offer, the components and the steps of a recipe), and the identifier of the
/// write, which the undo names as the write it undoes.
#[derive(Clone, Debug, PartialEq)]
pub struct UnitOfADeletion {
    write: WriteId,
    entries: Vec<ChangeEntry>,
}

impl UnitOfADeletion {
    pub fn of(write: JournalWrite) -> Self {
        Self {
            write: write.id(),
            entries: write
                .into_entries()
                .into_iter()
                .map(|recorded| recorded.entry)
                .collect(),
        }
    }

    /// The identifier of the write that deleted the object.
    pub fn write(&self) -> WriteId {
        self.write
    }

    /// Every entry of the write, in the order of their recording: what tells whether the write
    /// deleted the object alone, with what it carries, or did more.
    pub fn entries(&self) -> &[ChangeEntry] {
        &self.entries
    }

    /// The deletions of objects of a kind the unit recorded, in the order of their recording.
    pub fn deletions_of<'a>(
        &'a self,
        object_kind: &'a str,
    ) -> impl Iterator<Item = ValuesBefore<'a>> + 'a {
        self.entries
            .iter()
            .filter(move |entry| {
                entry.object_kind() == object_kind && entry.action() == ChangeAction::Deleted
            })
            .map(ValuesBefore::of_the_entry)
    }

    /// The deletion of the object the unit recorded, if any.
    pub fn deletion_of<'a>(
        &'a self,
        object_kind: &'a str,
        object_id: &str,
    ) -> Option<ValuesBefore<'a>> {
        self.deletions_of(object_kind)
            .find(|deleted| deleted.object_id() == object_id)
    }
}

/// The values the fields of an object had before an entry, as the entry keeps them, read back as
/// the context journaled them: every field of a deleted object, the fields a change changed. A
/// field missing or of another shape is refused as `unreadable`, naming the field and never its
/// value.
#[derive(Clone, Copy, Debug)]
pub struct ValuesBefore<'a> {
    object_kind: &'a str,
    object_id: &'a str,
    fields: &'a [FieldChange],
}

impl<'a> ValuesBefore<'a> {
    /// The values before of the fields the entry holds.
    pub fn of_the_entry(entry: &'a ChangeEntry) -> Self {
        Self::of(entry.object_kind(), entry.object_id(), entry.fields())
    }

    /// The values before of these fields of the object: those of an entry, or those a context
    /// gathers of an object to write it back as it was.
    pub fn of(object_kind: &'a str, object_id: &'a str, fields: &'a [FieldChange]) -> Self {
        Self {
            object_kind,
            object_id,
            fields,
        }
    }

    pub fn object_id(&self) -> &'a str {
        self.object_id
    }

    /// The identifier of the object.
    pub fn id(&self) -> Result<Uuid, Refusal<UndoOutcome>> {
        Uuid::parse_str(self.object_id).map_err(|_| self.unreadable("its identifier"))
    }

    /// Whether the entry holds the field: a field a context journals only when it is set (the
    /// offer of a component) is none when absent.
    pub fn holds(&self, field: &str) -> bool {
        self.value(field).is_some()
    }

    /// The value of a field as the entry holds it, none when it is absent or `null`, for a value a
    /// context reads itself, such as a list or an object.
    pub fn optional_value(&self, field: &str) -> Option<&'a Value> {
        self.value(field).filter(|value| !value.is_null())
    }

    fn value(&self, field: &str) -> Option<&'a Value> {
        self.fields
            .iter()
            .find(|told| told.name() == field)
            .and_then(|told| told.before())
    }

    fn unreadable(&self, what: &str) -> Refusal<UndoOutcome> {
        undo_refused(
            UndoOutcome::Unreadable,
            format!(
                "the entry of the {} {} does not hold {what} as it is journaled",
                self.object_kind, self.object_id
            ),
        )
    }

    fn field_unreadable(&self, field: &str) -> Refusal<UndoOutcome> {
        self.unreadable(&format!("the field {field}"))
    }

    /// The value of a field that may be `null`, or absent, read by `read`.
    fn optional<T>(
        &self,
        field: &str,
        read: impl FnOnce(&'a Value) -> Option<T>,
    ) -> Result<Option<T>, Refusal<UndoOutcome>> {
        match self.value(field) {
            None | Some(Value::Null) => Ok(None),
            Some(value) => read(value)
                .map(Some)
                .ok_or_else(|| self.field_unreadable(field)),
        }
    }

    fn required<T>(&self, field: &str, found: Option<T>) -> Result<T, Refusal<UndoOutcome>> {
        found.ok_or_else(|| self.field_unreadable(field))
    }

    /// A text, as it is written.
    pub fn text(&self, field: &str) -> Result<&'a str, Refusal<UndoOutcome>> {
        let found = self.optional(field, Value::as_str)?;
        self.required(field, found)
    }

    /// A text, or none when it is `null`.
    pub fn optional_text(&self, field: &str) -> Result<Option<&'a str>, Refusal<UndoOutcome>> {
        self.optional(field, Value::as_str)
    }

    /// A yes or no, `false` when the entry does not hold it.
    pub fn flag(&self, field: &str) -> Result<bool, Refusal<UndoOutcome>> {
        Ok(self.optional(field, Value::as_bool)?.unwrap_or(false))
    }

    /// A whole number.
    pub fn integer(&self, field: &str) -> Result<i64, Refusal<UndoOutcome>> {
        let found = self.optional_integer(field)?;
        self.required(field, found)
    }

    /// A whole number, or none when it is `null`.
    pub fn optional_integer(&self, field: &str) -> Result<Option<i64>, Refusal<UndoOutcome>> {
        self.optional(field, Value::as_i64)
    }

    /// An identifier.
    pub fn uuid(&self, field: &str) -> Result<Uuid, Refusal<UndoOutcome>> {
        let found = self.optional_uuid(field)?;
        self.required(field, found)
    }

    /// An identifier, or none when it is `null`.
    pub fn optional_uuid(&self, field: &str) -> Result<Option<Uuid>, Refusal<UndoOutcome>> {
        self.optional(field, |value| {
            value.as_str().and_then(|text| Uuid::parse_str(text).ok())
        })
    }

    /// A day, as the text of the day.
    pub fn day(&self, field: &str) -> Result<CalendarDay, Refusal<UndoOutcome>> {
        let found = self.optional(field, |value| {
            value
                .as_str()
                .and_then(|text| CalendarDay::parse(text).ok())
        })?;
        self.required(field, found)
    }

    /// A ratio, in the exact wire form `journaled_ratio` writes.
    pub fn ratio(&self, field: &str) -> Result<Ratio, Refusal<UndoOutcome>> {
        let found = self.optional_ratio(field)?;
        self.required(field, found)
    }

    /// A ratio, or none when it is `null`.
    pub fn optional_ratio(&self, field: &str) -> Result<Option<Ratio>, Refusal<UndoOutcome>> {
        self.optional(field, ratio_of)
    }

    /// A quantity, in the exact wire form `journaled_quantity` writes.
    pub fn quantity(&self, field: &str) -> Result<Quantity, Refusal<UndoOutcome>> {
        let found = self.optional_quantity(field)?;
        self.required(field, found)
    }

    /// A quantity, or none when it is `null`.
    pub fn optional_quantity(&self, field: &str) -> Result<Option<Quantity>, Refusal<UndoOutcome>> {
        self.optional(field, |value| {
            let wire = QuantityWireForm {
                value: ratio_wire_of(value.get("value")?)?,
                unit: value.get("unit")?.as_str()?.to_string(),
            };
            wire.read().ok()
        })
    }
}

fn ratio_wire_of(value: &Value) -> Option<RatioWireForm> {
    Some(RatioWireForm {
        numerator: value.get("numerator")?.as_str()?.to_string(),
        denominator: value.get("denominator")?.as_str()?.to_string(),
    })
}

fn ratio_of(value: &Value) -> Option<Ratio> {
    ratio_wire_of(value)?.read().ok()
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, Utc};
    use serde_json::json;

    use super::*;
    use crate::domain::actor::Actor;
    use crate::domain::change_entry::{FieldChange, ObjectChange, RecordedEntry};
    use crate::domain::journaled::{journaled_quantity, journaled_ratio};
    use crate::domain::station::StationId;
    use comptoir_kernel::Unit;

    fn entry(kind: &str, id: &str, action: ChangeAction, fields: Vec<FieldChange>) -> ChangeEntry {
        let at: DateTime<Utc> = "2026-12-07T10:00:00Z".parse().expect("a time");
        ChangeEntry::of(
            Uuid::nil(),
            &Actor::Person,
            StationId::new(Uuid::nil()),
            at,
            ObjectChange {
                object_kind: kind.to_string(),
                object_id: id.to_string(),
                action,
                fields,
            },
        )
        .expect("an entry")
    }

    const ID: &str = "00000000-0000-4000-8000-000000000001";

    /// The unit of these entries, recorded one after the other as one write.
    fn unit_of(entries: Vec<ChangeEntry>) -> UnitOfADeletion {
        let recorded: Vec<RecordedEntry> = (1..)
            .zip(entries)
            .map(|(recording_number, entry)| RecordedEntry {
                recording_number,
                entry,
            })
            .collect();
        UnitOfADeletion::of(JournalWrite::of_the_entry(1, &recorded).expect("its write"))
    }

    #[test]
    fn reads_back_every_value_a_context_journals() {
        let quantity = Quantity::of(Ratio::of(103, 100), Unit::Kilogram);
        let unit = unit_of(vec![entry(
            "example",
            ID,
            ChangeAction::Deleted,
            vec![
                FieldChange::deleted("name", json!("Exemple")),
                FieldChange::deleted("note", Value::Null),
                FieldChange::deleted("isPreferred", json!(true)),
                FieldChange::deleted("position", json!(3)),
                FieldChange::deleted("offerId", json!(ID)),
                FieldChange::deleted("date", json!("2026-12-04")),
                FieldChange::deleted("amount", journaled_ratio(Some(&Ratio::of(47, 5)))),
                FieldChange::deleted("size", journaled_quantity(Some(&quantity))),
                FieldChange::deleted("weight", journaled_quantity(None)),
            ],
        )]);
        let before = unit.deletion_of("example", ID).expect("its deletion");
        assert_eq!(before.id(), Ok(Uuid::parse_str(ID).expect("an id")));
        assert_eq!(before.text("name"), Ok("Exemple"));
        assert_eq!(before.optional_text("note"), Ok(None));
        assert_eq!(before.flag("isPreferred"), Ok(true));
        assert_eq!(before.flag("onDemand"), Ok(false));
        assert_eq!(before.integer("position"), Ok(3));
        assert_eq!(before.optional_uuid("variantId"), Ok(None));
        assert_eq!(
            before.uuid("offerId"),
            Ok(Uuid::parse_str(ID).expect("an id"))
        );
        assert_eq!(
            before.day("date").map(|day| day.to_string()),
            Ok("2026-12-04".to_string())
        );
        assert_eq!(before.ratio("amount"), Ok(Ratio::of(47, 5)));
        assert_eq!(before.quantity("size"), Ok(quantity));
        assert_eq!(before.optional_quantity("weight"), Ok(None));
    }

    #[test]
    fn refuses_a_value_of_another_shape_naming_its_field_and_not_its_value() {
        let unit = unit_of(vec![entry(
            "example",
            ID,
            ChangeAction::Deleted,
            vec![FieldChange::deleted("amount", json!("secret"))],
        )]);
        let before = unit.deletion_of("example", ID).expect("its deletion");
        let refusal = before.ratio("amount").expect_err("refused");
        assert_eq!(refusal.outcome, UndoOutcome::Unreadable);
        assert!(refusal.message.contains("amount"));
        assert!(!refusal.message.contains("secret"));
        assert_eq!(
            before.text("name").expect_err("missing").outcome,
            UndoOutcome::Unreadable
        );
    }

    #[test]
    fn lists_the_deletions_of_a_kind_alone() {
        let other = "00000000-0000-4000-8000-000000000002";
        let field = || vec![FieldChange::deleted("name", json!("Exemple"))];
        let unit = unit_of(vec![
            entry("price", ID, ChangeAction::Deleted, field()),
            entry(
                "offer",
                other,
                ChangeAction::Changed,
                vec![FieldChange::changed("name", json!("A"), json!("B"))],
            ),
            entry("price", other, ChangeAction::Deleted, field()),
            entry("offer", ID, ChangeAction::Deleted, field()),
        ]);
        let prices: Vec<&str> = unit.deletions_of("price").map(|d| d.object_id()).collect();
        assert_eq!(prices, vec![ID, other]);
        assert!(unit.deletion_of("offer", other).is_none());
        assert!(unit.deletion_of("offer", ID).is_some());
    }
}
