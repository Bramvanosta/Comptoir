//! The builder of an entry of the change journal, for the tests of the crate and the contract of
//! the reading of the journal, which the adapters run.

use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::contract::example_station;
use crate::domain::actor::Actor;
use crate::domain::change_entry::{ChangeAction, ChangeEntry, FieldChange, ObjectChange};
use crate::domain::station::StationId;
use crate::domain::write::WriteId;

/// An example entry, valid as it is: the person at the example station changed the name of an
/// example recipe. `a_change_entry().with_id(id).by(actor).on(station).at(time)
/// .of_object("article", id).creating([field]).build()`.
pub fn a_change_entry() -> ChangeEntryBuilder {
    ChangeEntryBuilder {
        id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00e1),
        actor: Actor::Person,
        station: example_station(),
        happened_at: DateTime::parse_from_rfc3339("2026-03-02T08:30:00Z")
            .expect("an example time")
            .to_utc(),
        write: None,
        undoes: None,
        change: ObjectChange {
            object_kind: "recipe".to_string(),
            object_id: "00000000-0000-4000-8000-0000000000b1".to_string(),
            action: ChangeAction::Changed,
            fields: vec![FieldChange::changed(
                "name",
                "Scone exemple".into(),
                "Scone nature exemple".into(),
            )],
        },
    }
}

pub struct ChangeEntryBuilder {
    id: Uuid,
    actor: Actor,
    station: StationId,
    happened_at: DateTime<Utc>,
    write: Option<WriteId>,
    undoes: Option<WriteId>,
    change: ObjectChange,
}

impl ChangeEntryBuilder {
    pub fn with_id(mut self, id: Uuid) -> Self {
        self.id = id;
        self
    }

    pub fn by(mut self, actor: &Actor) -> Self {
        self.actor = actor.clone();
        self
    }

    /// Written on this station.
    pub fn on(mut self, station: StationId) -> Self {
        self.station = station;
        self
    }

    pub fn at(mut self, happened_at: DateTime<Utc>) -> Self {
        self.happened_at = happened_at;
        self
    }

    /// In the write `write`; an entry holds none unless given one, as an entry written before
    /// writes were kept.
    pub fn in_write(mut self, write: WriteId) -> Self {
        self.write = Some(write);
        self
    }

    /// Of a write that undoes the write `undone`.
    pub fn undoing(mut self, undone: WriteId) -> Self {
        self.undoes = Some(undone);
        self
    }

    pub fn of_object(mut self, kind: &str, id: &str) -> Self {
        self.change.object_kind = kind.to_string();
        self.change.object_id = id.to_string();
        self
    }

    /// The object is created, with these fields.
    pub fn creating(self, fields: impl IntoIterator<Item = FieldChange>) -> Self {
        self.doing(ChangeAction::Created, fields)
    }

    /// The object is changed in these fields.
    pub fn changing(self, fields: impl IntoIterator<Item = FieldChange>) -> Self {
        self.doing(ChangeAction::Changed, fields)
    }

    /// The object is deleted, with these fields.
    pub fn deleting(self, fields: impl IntoIterator<Item = FieldChange>) -> Self {
        self.doing(ChangeAction::Deleted, fields)
    }

    fn doing(
        mut self,
        action: ChangeAction,
        fields: impl IntoIterator<Item = FieldChange>,
    ) -> Self {
        self.change.action = action;
        self.change.fields = fields.into_iter().collect();
        self
    }

    /// The entry, or a panic: a builder builds no entry the journal refuses.
    pub fn build(self) -> ChangeEntry {
        ChangeEntry::of(
            self.id,
            &self.actor,
            self.station,
            self.happened_at,
            self.change,
        )
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
        .in_write(self.write)
        .undoing(self.undoes)
    }
}
