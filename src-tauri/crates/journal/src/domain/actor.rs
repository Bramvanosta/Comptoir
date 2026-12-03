/// Who made a change. There is no account: the person at the station, an assistant, named as it
/// declared itself, or the system, named after the command or the task that acted. A name is a
/// value copied into each entry, so an entry names its actor whatever becomes of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Actor {
    /// The person at the station.
    Person,
    /// An assistant, with the name it declared, such as `Assistant exemple`.
    Assistant { name: String },
    /// The system, with the name of the command or the task that acted, such as `import`.
    System { name: String },
}

/// The kind of an actor, as the journal keeps it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActorKind {
    Person,
    Assistant,
    System,
}

impl ActorKind {
    /// The word the journal keeps for the kind.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Person => "person",
            Self::Assistant => "assistant",
            Self::System => "system",
        }
    }
}

impl Actor {
    pub fn kind(&self) -> ActorKind {
        match self {
            Self::Person => ActorKind::Person,
            Self::Assistant { .. } => ActorKind::Assistant,
            Self::System { .. } => ActorKind::System,
        }
    }

    /// The name of an assistant or of the system; the person at the station has none.
    pub fn name(&self) -> Option<&str> {
        match self {
            Self::Person => None,
            Self::Assistant { name } | Self::System { name } => Some(name),
        }
    }
}
