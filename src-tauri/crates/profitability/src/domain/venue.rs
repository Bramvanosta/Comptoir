use comptoir_icons::IconKey;
use comptoir_kernel::{Name, Refusal, TimeZone};

use super::venue_colour::VenueColour;

identifier!(
    /// The identifier of the venue, made by the core with it (UUID v7).
    VenueId
);

/// How the name of the venue is called in the refusal of a text that is not a name.
const SAID_OF_THE_NAME: &str = "the name of the venue";

/// What is said of a time zone of the venue the tz database does not know.
pub const SAID_OF_AN_UNKNOWN_TIME_ZONE: &str = "the time zone of the venue is not the IANA name \
     of a zone the tz database knows, such as Europe/Paris";

/// What is said of a colour of the venue that is none of the set.
pub const SAID_OF_AN_UNKNOWN_COLOUR: &str = "the colour of the venue is none of the set of eight: \
     plum, raspberry, brick, caramel, olive, forest, teal or navy";

/// The key of the icon a venue shows when it has neither a logo nor a name: the shop.
pub const ICON_OF_A_VENUE_WITHOUT_A_NAME: &str = "store";

/// What is said of a logo whose key is none of the catalogue of the icons, the key repeated as an
/// identifier is.
pub fn said_of_an_unknown_icon(key: &str) -> String {
    format!("the logo \"{key}\" is none of the catalogue of the icons")
}

/// The fields of the venue a person sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VenueField {
    Name,
    TimeZone,
    SubjectToVat,
    /// Its logo, an icon of the catalogue.
    Logo,
    /// Its colour, one of the set.
    Colour,
}

impl VenueField {
    /// Every field, in the order a change lists those that differ.
    pub const ALL: [Self; 5] = [
        Self::Name,
        Self::TimeZone,
        Self::SubjectToVat,
        Self::Logo,
        Self::Colour,
    ];
}

/// Why the venue is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VenueDefinitionOutcome {
    /// `invalid_name`: the text is not a name of one line, or is empty.
    InvalidName,
    /// `invalid_time_zone`: the text is not the IANA name of a zone the tz database knows.
    InvalidTimeZone,
    /// `unknown_icon`: the logo is none of the catalogue of the icons.
    UnknownIcon,
    /// `unknown_colour`: the colour is none of the set.
    UnknownColour,
}

impl VenueDefinitionOutcome {
    /// The field the refusal is about.
    pub fn field(self) -> VenueField {
        match self {
            Self::InvalidName => VenueField::Name,
            Self::InvalidTimeZone => VenueField::TimeZone,
            Self::UnknownIcon => VenueField::Logo,
            Self::UnknownColour => VenueField::Colour,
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
    /// The key of its logo in the catalogue of the icons, none until one is chosen.
    pub logo: Option<String>,
    /// The key of its colour in the set, none until one is chosen.
    pub colour: Option<String>,
}

/// What a person changes of the venue: only the fields given change. A name, once given, is
/// changed, never removed: an empty name is refused. A logo or a colour is changed by its key,
/// and taken away (`Some(None)`) only when the write that gave the first one is undone.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VenueChange {
    pub name: Option<String>,
    pub time_zone: Option<String>,
    pub subject_to_vat: Option<bool>,
    pub logo: Option<Option<String>>,
    pub colour: Option<Option<String>>,
}

/// How the venue shows where its logo goes, in a page's head or on the cover of the dossier: its
/// logo, or the first letter of its name, or the shop when it has neither, in white on its colour,
/// or on the plum when it has none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VenueMark {
    /// The icon drawn: its logo, or the shop when it has neither a logo nor a name.
    pub icon: Option<IconKey>,
    /// The first letter of its name, as a capital, when it has a name and no logo.
    pub letter: Option<String>,
    pub colour: VenueColour,
}

/// The venue once changed, with the fields whose value differs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VenueChanging {
    pub venue: Venue,
    pub changed_fields: Vec<VenueField>,
}

/// The business Comptoir is used for, one per station: its name, none until one is typed, its time
/// zone, which tells today there, whether it is subject to VAT, and its logo and its colour, each
/// none until one is chosen. Never changed: a change gives another venue.
#[derive(Debug, Clone)]
pub struct Venue {
    id: VenueId,
    name: Option<Name>,
    time_zone: TimeZone,
    subject_to_vat: bool,
    logo: Option<IconKey>,
    colour: Option<VenueColour>,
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
            logo: None,
            colour: None,
        }
    }

    /// The venue a description defines, or the refusal of a name that is not one of one line, of
    /// a time zone the tz database does not know, of a logo none of the catalogue or of a colour
    /// none of the set. A refusal never repeats a text typed.
    pub fn define(description: VenueDescription) -> Result<Self, Refusal<VenueDefinitionOutcome>> {
        let name = description.name.as_deref().map(name_of).transpose()?;
        let time_zone = time_zone_of(&description.time_zone)?;
        let logo = description.logo.as_deref().map(logo_of).transpose()?;
        let colour = description.colour.as_deref().map(colour_of).transpose()?;
        Ok(Self {
            id: description.id,
            name,
            time_zone,
            subject_to_vat: description.subject_to_vat,
            logo,
            colour,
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

    /// Its logo, an icon of the catalogue; none until one is chosen.
    pub fn logo(&self) -> Option<IconKey> {
        self.logo
    }

    /// Its colour, one of the set; none until one is chosen.
    pub fn colour(&self) -> Option<VenueColour> {
        self.colour
    }

    /// How it shows where its logo goes: its logo, or else the first letter of its name, or else
    /// the shop, in white on its colour, or on the plum.
    pub fn mark(&self) -> VenueMark {
        let letter = || {
            let first = self.name.as_ref()?.value().chars().next()?;
            Some(first.to_uppercase().collect::<String>())
        };
        let (icon, letter) = match (self.logo, letter()) {
            (Some(logo), _) => (Some(logo), None),
            (None, Some(letter)) => (None, Some(letter)),
            (None, None) => (IconKey::of(ICON_OF_A_VENUE_WITHOUT_A_NAME), None),
        };
        VenueMark {
            icon,
            letter,
            colour: self.colour.unwrap_or(VenueColour::OF_A_VENUE_WITHOUT_ONE),
        }
    }

    /// This venue with the fields a change gives, and which of them differ: none when every field
    /// given has the value it had, and the venue is then this one. Refused as a definition is, an
    /// empty name too. A logo or a colour given as none is taken away.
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
        let logo = match change.logo {
            Some(key) => key.as_deref().map(logo_of).transpose()?,
            None => self.logo,
        };
        let colour = match change.colour {
            Some(key) => key.as_deref().map(colour_of).transpose()?,
            None => self.colour,
        };
        let venue = Self {
            id: self.id,
            name,
            time_zone,
            subject_to_vat: change.subject_to_vat.unwrap_or(self.subject_to_vat),
            logo,
            colour,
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
            VenueField::Logo => self.logo == other.logo,
            VenueField::Colour => self.colour == other.colour,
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

fn logo_of(key: &str) -> Result<IconKey, Refusal<VenueDefinitionOutcome>> {
    IconKey::of(key).ok_or_else(|| Refusal {
        outcome: VenueDefinitionOutcome::UnknownIcon,
        message: said_of_an_unknown_icon(key),
    })
}

fn colour_of(key: &str) -> Result<VenueColour, Refusal<VenueDefinitionOutcome>> {
    VenueColour::of(key).ok_or_else(|| Refusal {
        outcome: VenueDefinitionOutcome::UnknownColour,
        message: SAID_OF_AN_UNKNOWN_COLOUR.to_string(),
    })
}
