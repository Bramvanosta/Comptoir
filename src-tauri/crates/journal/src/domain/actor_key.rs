use std::fmt;

use comptoir_kernel::{Refusal, optional_line_of};
use uuid::Uuid;

use super::actor::Actor;
use super::change_entry::{ChangeEntry, MAXIMUM_ACTOR_NAME_LENGTH};
use super::station::StationId;

/// One actor of the journal, as it is listed and filtered by: the person at a station, an
/// assistant on a station with the name it declared, or the system with its name, whatever the
/// station. Its text, its key, is `person:<station>`, `assistant:<station>:<declared name>` or
/// `system:<name>`, opaque to the interface, which reads it from a listing and gives it back.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ActorKey {
    Person { station: StationId },
    Assistant { station: StationId, name: String },
    System { name: String },
}

/// Why a key is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActorKeyOutcome {
    /// The text is no key of an actor the journal can hold.
    NamesNoActor,
}

const PERSON: &str = "person:";
const ASSISTANT: &str = "assistant:";
const SYSTEM: &str = "system:";

/// A station as a key writes it: its identifier in lower case with its hyphens, and no other
/// spelling, so that one station has one key.
fn station_of(text: &str) -> Option<StationId> {
    let id = Uuid::try_parse(text).ok()?;
    (id.hyphenated().to_string() == text).then(|| StationId::new(id))
}

/// A name as an entry keeps it: one line, trimmed, with no control or format character, which the
/// journal refuses in a name, so that a key whose name the journal would not keep names no actor.
fn name_of(text: &str) -> Option<String> {
    match optional_line_of(Some(text), MAXIMUM_ACTOR_NAME_LENGTH) {
        Ok(Some(line)) if line == text => Some(line),
        _ => None,
    }
}

impl ActorKey {
    /// The actor of an entry, written on a station.
    pub fn of(actor: &Actor, station: StationId) -> Self {
        match actor {
            Actor::Person => Self::Person { station },
            Actor::Assistant { name } => Self::Assistant {
                station,
                name: name.clone(),
            },
            Actor::System { name } => Self::System { name: name.clone() },
        }
    }

    /// The actor of an entry.
    pub fn of_entry(entry: &ChangeEntry) -> Self {
        Self::of(entry.actor(), entry.station())
    }

    /// The actor a key names, or its refusal, which never repeats the text.
    pub fn parse(key: &str) -> Result<Self, Refusal<ActorKeyOutcome>> {
        let parsed = if let Some(station) = key.strip_prefix(PERSON) {
            station_of(station).map(|station| Self::Person { station })
        } else if let Some(rest) = key.strip_prefix(ASSISTANT) {
            rest.split_once(':').and_then(|(station, name)| {
                Some(Self::Assistant {
                    station: station_of(station)?,
                    name: name_of(name)?,
                })
            })
        } else if let Some(name) = key.strip_prefix(SYSTEM) {
            name_of(name).map(|name| Self::System { name })
        } else {
            None
        };
        parsed.ok_or_else(|| Refusal {
            outcome: ActorKeyOutcome::NamesNoActor,
            message: "the key of an actor names no actor of the journal: it is person:<station>, \
                      assistant:<station>:<name> or system:<name>, as a listing gives it"
                .to_string(),
        })
    }

    /// The actor, as an entry holds it.
    pub fn actor(&self) -> Actor {
        match self {
            Self::Person { .. } => Actor::Person,
            Self::Assistant { name, .. } => Actor::Assistant { name: name.clone() },
            Self::System { name } => Actor::System { name: name.clone() },
        }
    }

    /// The station of the person or of the assistant; the system has none.
    pub fn station(&self) -> Option<StationId> {
        match self {
            Self::Person { station } | Self::Assistant { station, .. } => Some(*station),
            Self::System { .. } => None,
        }
    }

    /// Whether the entry was made by this actor.
    pub fn made(&self, entry: &ChangeEntry) -> bool {
        Self::of_entry(entry) == *self
    }
}

impl fmt::Display for ActorKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Person { station } => write!(f, "{PERSON}{}", station.uuid().hyphenated()),
            Self::Assistant { station, name } => {
                write!(f, "{ASSISTANT}{}:{name}", station.uuid().hyphenated())
            }
            Self::System { name } => write!(f, "{SYSTEM}{name}"),
        }
    }
}
