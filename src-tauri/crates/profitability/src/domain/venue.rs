use comptoir_kernel::{Name, Refusal, TimeZone};

identifier!(
    /// The identifier of the venue, made by the core with it (UUID v7).
    VenueId
);

/// How the name of the venue is called in the refusal of a text that is not a name.
const SAID_OF_THE_NAME: &str = "the name of the venue";

/// What is said of a time zone of the venue the tz database does not know.
pub const SAID_OF_AN_UNKNOWN_TIME_ZONE: &str = "the time zone of the venue is not the IANA name \
     of a zone the tz database knows, such as Europe/Paris";

/// The fields of the venue a person sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VenueField {
    Name,
    TimeZone,
    SubjectToVat,
}

impl VenueField {
    /// Every field, in the order a change lists those that differ.
    pub const ALL: [Self; 3] = [Self::Name, Self::TimeZone, Self::SubjectToVat];
}

/// Why the venue is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VenueDefinitionOutcome {
    /// `invalid_name`: the text is not a name of one line, or is empty.
    InvalidName,
    /// `invalid_time_zone`: the text is not the IANA name of a zone the tz database knows.
    InvalidTimeZone,
}

impl VenueDefinitionOutcome {
    /// The field the refusal is about.
    pub fn field(self) -> VenueField {
        match self {
            Self::InvalidName => VenueField::Name,
            Self::InvalidTimeZone => VenueField::TimeZone,
        }
    }
}

/// What the venue is defined with, as it is kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VenueDescription {
    pub id: VenueId,
    /// The name of the venue, none until one is typed.
    pub name: Option<String>,
    /// The IANA name of its time zone.
    pub time_zone: String,
    pub subject_to_vat: bool,
}

/// What a person changes of the venue: only the fields given change. A name, once given, is
/// changed, never removed: an empty name is refused.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VenueChange {
    pub name: Option<String>,
    pub time_zone: Option<String>,
    pub subject_to_vat: Option<bool>,
}

/// The venue once changed, with the fields whose value differs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VenueChanging {
    pub venue: Venue,
    pub changed_fields: Vec<VenueField>,
}

/// The business Comptoir is used for, one per station: its name, none until one is typed, its time
/// zone, which tells today there, and whether it is subject to VAT. Never changed: a change gives
/// another venue.
#[derive(Debug, Clone)]
pub struct Venue {
    id: VenueId,
    name: Option<Name>,
    time_zone: TimeZone,
    subject_to_vat: bool,
}

/// Two venues are equal when every field is, the name as it is written: `Name` alone is equal
/// whatever the case of its letters.
impl PartialEq for Venue {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && VenueField::ALL.iter().all(|&f| self.has_same(f, other))
    }
}

impl Eq for Venue {}

impl Venue {
    /// The venue the core makes for a station that has none: in the time zone it is given (the
    /// system's), subject to VAT, without a name.
    pub fn made(id: VenueId, time_zone: TimeZone) -> Self {
        Self {
            id,
            name: None,
            time_zone,
            subject_to_vat: true,
        }
    }

    /// The venue a description defines, or the refusal of a name that is not one of one line, or
    /// of a time zone the tz database does not know. A refusal never repeats the text.
    pub fn define(description: VenueDescription) -> Result<Self, Refusal<VenueDefinitionOutcome>> {
        let name = description.name.as_deref().map(name_of).transpose()?;
        let time_zone = time_zone_of(&description.time_zone)?;
        Ok(Self {
            id: description.id,
            name,
            time_zone,
            subject_to_vat: description.subject_to_vat,
        })
    }

    pub fn id(&self) -> VenueId {
        self.id
    }

    /// The name, of one line of 1 to 120 characters; none until one is typed.
    pub fn name(&self) -> Option<&Name> {
        self.name.as_ref()
    }

    pub fn time_zone(&self) -> &TimeZone {
        &self.time_zone
    }

    pub fn is_subject_to_vat(&self) -> bool {
        self.subject_to_vat
    }

    /// This venue with the fields a change gives, and which of them differ: none when every field
    /// given has the value it had, and the venue is then this one. Refused as a definition is, an
    /// empty name too.
    pub fn changed_by(
        &self,
        change: VenueChange,
    ) -> Result<VenueChanging, Refusal<VenueDefinitionOutcome>> {
        let name = match change.name.as_deref() {
            Some(text) => Some(name_of(text)?),
            None => self.name.clone(),
        };
        let time_zone = match change.time_zone.as_deref() {
            Some(text) => time_zone_of(text)?,
            None => self.time_zone.clone(),
        };
        let venue = Self {
            id: self.id,
            name,
            time_zone,
            subject_to_vat: change.subject_to_vat.unwrap_or(self.subject_to_vat),
        };
        let changed_fields: Vec<VenueField> = VenueField::ALL
            .into_iter()
            .filter(|&field| !self.has_same(field, &venue))
            .collect();
        Ok(VenueChanging {
            venue: if changed_fields.is_empty() {
                self.clone()
            } else {
                venue
            },
            changed_fields,
        })
    }

    fn has_same(&self, field: VenueField, other: &Self) -> bool {
        match field {
            VenueField::Name => {
                self.name.as_ref().map(Name::value) == other.name().map(Name::value)
            }
            VenueField::TimeZone => self.time_zone == other.time_zone,
            VenueField::SubjectToVat => self.subject_to_vat == other.subject_to_vat,
        }
    }
}

fn name_of(text: &str) -> Result<Name, Refusal<VenueDefinitionOutcome>> {
    Name::parse(text, SAID_OF_THE_NAME).map_err(|refusal| Refusal {
        outcome: VenueDefinitionOutcome::InvalidName,
        message: refusal.message,
    })
}

fn time_zone_of(text: &str) -> Result<TimeZone, Refusal<VenueDefinitionOutcome>> {
    TimeZone::parse(text).map_err(|_| Refusal {
        outcome: VenueDefinitionOutcome::InvalidTimeZone,
        message: SAID_OF_AN_UNKNOWN_TIME_ZONE.to_string(),
    })
}
