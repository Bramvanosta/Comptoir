//! The use cases of the venue: made by the core for a station that has none, read, and changed,
//! each write journaled as `venue` with its fields `name`, `timeZone`, `subjectToVat`, `logo` and
//! `colour`.

use comptoir_journal::{Actor, Entries, Journaled, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{Refusal, TimeZone};
use serde_json::{Value, json};

use super::venue_ports::{VenueAddition, VenueReading, VenueRepository};
use crate::domain::venue::{
    Venue, VenueChange, VenueChanging, VenueDefinitionOutcome, VenueField, VenueId,
};

/// The kind of object the venue is in the change journal.
pub const VENUE_OBJECT_KIND: &str = "venue";

fn name_of(field: VenueField) -> &'static str {
    match field {
        VenueField::Name => "name",
        VenueField::TimeZone => "timeZone",
        VenueField::SubjectToVat => "subjectToVat",
        VenueField::Logo => "logo",
        VenueField::Colour => "colour",
    }
}

/// The value of a field of the venue as the change journal keeps it: the name as it is written, or
/// `null` when it has none, the IANA name of its time zone, whether it is subject to VAT, and the
/// keys of its logo and of its colour, `null` when it has none.
fn value_of(venue: &Venue, field: VenueField) -> Value {
    match field {
        VenueField::Name => venue.name().map_or(Value::Null, |name| json!(name.value())),
        VenueField::TimeZone => json!(venue.time_zone().name()),
        VenueField::SubjectToVat => json!(venue.is_subject_to_vat()),
        VenueField::Logo => venue
            .logo()
            .map_or(Value::Null, |logo| json!(logo.as_str())),
        VenueField::Colour => venue
            .colour()
            .map_or(Value::Null, |colour| json!(colour.key())),
    }
}

/// How the change journal tells the changes of the venue.
pub const JOURNALED_VENUE: Journaled<Venue, VenueField> = Journaled {
    object_kind: VENUE_OBJECT_KIND,
    name_of,
    value_of,
};

/// The message of the refusal of a change of a venue the station does not have.
pub const NO_VENUE_MESSAGE: &str = "the station has no venue yet";

/// What making the venue goes through: the write unit.
pub struct MakeVenuePorts<'a, U> {
    pub writes: &'a U,
}

/// The venue the core makes, under the identifier and in the time zone it is given (the system's),
/// and who makes it, as the change journal names it: the system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MakeVenueRequest {
    pub id: VenueId,
    pub time_zone: TimeZone,
    pub actor: Actor,
}

/// What making the venue did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VenueMaking {
    /// The station had no venue: this one is made, and journaled.
    Made(Venue),
    /// The station has a venue already, which is left as it is: nothing is written.
    AlreadyMade,
}

/// Makes the venue of a station that has none, in the time zone given, subject to VAT and without
/// a name, and records its creation in the change journal, both as one unit. A station that has a
/// venue keeps it as it is, whatever the zone given: nothing is written, nothing recorded.
pub async fn make_the_venue<U>(
    ports: MakeVenuePorts<'_, U>,
    request: MakeVenueRequest,
) -> Result<VenueMaking, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: VenueRepository<Error = U::Error>,
{
    let MakeVenueRequest {
        id,
        time_zone,
        actor,
    } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        if stores.find_venue_for_change().await?.is_some() {
            return Ok(Outcome::Commit(VenueMaking::AlreadyMade));
        }
        let venue = Venue::made(id, time_zone);
        if stores.add_venue(&venue).await? == VenueAddition::AlreadyMade {
            return Ok(Outcome::Undo(VenueMaking::AlreadyMade));
        }
        entries.record(JOURNALED_VENUE.created(id.to_string(), &VenueField::ALL, &venue));
        Ok(Outcome::Commit(VenueMaking::Made(venue)))
    };
    ports.writes.run(&actor, work).await
}

/// The venue of the station, read outside any unit: none before the core made it.
pub async fn read_the_venue<R: VenueReading>(venue: &R) -> Result<Option<Venue>, R::Error> {
    venue.find_venue().await
}

/// Why changing the venue is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChangeVenueOutcome {
    /// `invalid_name`: the text is not a name of one line, or is empty.
    InvalidName,
    /// `invalid_time_zone`: the text is not the IANA name of a zone the tz database knows.
    InvalidTimeZone,
    /// `unknown_icon`: the logo is none of the catalogue of the icons.
    UnknownIcon,
    /// `unknown_colour`: the colour is none of the set.
    UnknownColour,
    /// `no_venue`: the station has no venue yet.
    NoVenue,
}

impl ChangeVenueOutcome {
    /// The field the refusal is about, when it is about one.
    pub fn field(self) -> Option<VenueField> {
        match self {
            Self::InvalidName => Some(VenueField::Name),
            Self::InvalidTimeZone => Some(VenueField::TimeZone),
            Self::UnknownIcon => Some(VenueField::Logo),
            Self::UnknownColour => Some(VenueField::Colour),
            Self::NoVenue => None,
        }
    }
}

impl From<VenueDefinitionOutcome> for ChangeVenueOutcome {
    fn from(outcome: VenueDefinitionOutcome) -> Self {
        match outcome {
            VenueDefinitionOutcome::InvalidName => Self::InvalidName,
            VenueDefinitionOutcome::InvalidTimeZone => Self::InvalidTimeZone,
            VenueDefinitionOutcome::UnknownIcon => Self::UnknownIcon,
            VenueDefinitionOutcome::UnknownColour => Self::UnknownColour,
        }
    }
}

/// What changing the venue goes through: the write unit.
pub struct ChangeVenuePorts<'a, U> {
    pub writes: &'a U,
}

/// What changes of the venue, and who changes it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeVenueRequest {
    /// Only the fields given change.
    pub change: VenueChange,
    pub actor: Actor,
}

/// Changes the fields of the venue that a change gives, and records in the change journal the
/// fields whose value differs, each with its value before and after, both as one unit. The value
/// before is read inside the unit, the venue kept from any other change until it ends. A change
/// that gives every field the value it had keeps nothing and records nothing; a refused one
/// writes nothing.
pub async fn change_the_venue<U>(
    ports: ChangeVenuePorts<'_, U>,
    request: ChangeVenueRequest,
) -> Result<Result<VenueChanging, Refusal<ChangeVenueOutcome>>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: VenueRepository<Error = U::Error>,
{
    let ChangeVenueRequest { change, actor } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        change_with_its_entry(stores, entries, change.clone()).await
    };
    ports.writes.run(&actor, work).await
}

/// Changes the fields of the venue a change gives and records those that differ, as
/// `change_the_venue` does, through the stores of a unit.
pub(super) async fn change_with_its_entry<S>(
    stores: &mut S,
    entries: &mut Entries,
    change: VenueChange,
) -> Result<Outcome<Result<VenueChanging, Refusal<ChangeVenueOutcome>>>, S::Error>
where
    S: VenueRepository,
{
    let Some(before) = stores.find_venue_for_change().await? else {
        return Ok(Outcome::Undo(Err(no_venue())));
    };
    let changing = match before.changed_by(change) {
        Ok(changing) => changing,
        Err(refusal) => {
            return Ok(Outcome::Undo(Err(Refusal {
                outcome: refusal.outcome.into(),
                message: refusal.message,
            })));
        }
    };
    if changing.changed_fields.is_empty() {
        return Ok(Outcome::Commit(Ok(changing)));
    }
    if !stores.replace_venue(&changing.venue).await? {
        return Ok(Outcome::Undo(Err(no_venue())));
    }
    let id = before.id().to_string();
    let fields = &changing.changed_fields;
    entries.record(JOURNALED_VENUE.changed(id, fields, &before, &changing.venue));
    Ok(Outcome::Commit(Ok(changing)))
}

fn no_venue() -> Refusal<ChangeVenueOutcome> {
    Refusal {
        outcome: ChangeVenueOutcome::NoVenue,
        message: NO_VENUE_MESSAGE.to_string(),
    }
}
