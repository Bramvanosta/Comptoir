//! The builder of the venue and its store in memory, written through the in-memory write unit of
//! the journal.

use comptoir_journal::testing::{InMemoryFailure, InMemoryWriteUnit};
use uuid::Uuid;

use crate::{Venue, VenueAddition, VenueDescription, VenueId, VenueReading, VenueRepository};

/// An example venue, valid as it is: in Paris, subject to VAT, without a name, a logo or a colour.
/// `a_venue().named("Salon de thé exemple").in_zone("America/Montreal").without_vat().build()`.
pub fn a_venue() -> VenueBuilder {
    VenueBuilder(VenueDescription {
        id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0e01).into(),
        name: None,
        time_zone: "Europe/Paris".to_string(),
        subject_to_vat: true,
        logo: None,
        colour: None,
    })
}

pub struct VenueBuilder(VenueDescription);

impl VenueBuilder {
    pub fn with_id(mut self, id: VenueId) -> Self {
        self.0.id = id;
        self
    }

    pub fn named(mut self, name: &str) -> Self {
        self.0.name = Some(name.to_string());
        self
    }

    pub fn in_zone(mut self, time_zone: &str) -> Self {
        self.0.time_zone = time_zone.to_string();
        self
    }

    pub fn without_vat(mut self) -> Self {
        self.0.subject_to_vat = false;
        self
    }

    /// With the logo of this key of the catalogue, and the colour of this key of the set.
    pub fn with_logo(mut self, icon: &str, colour: &str) -> Self {
        self.0.logo = Some(icon.to_string());
        self.0.colour = Some(colour.to_string());
        self
    }

    /// The venue, or a panic: a builder builds no venue the domain refuses.
    pub fn build(self) -> Venue {
        Venue::define(self.0).unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }
}

/// The venue kept in memory, as the units committed it: none until one is added.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InMemoryVenue {
    pub(super) venue: Option<Venue>,
}

impl InMemoryVenue {
    /// The store holding a venue, as if a unit had added it.
    pub fn holding(venue: Venue) -> Self {
        Self { venue: Some(venue) }
    }
}

impl VenueRepository for InMemoryVenue {
    type Error = InMemoryFailure;

    async fn find_venue_for_change(&mut self) -> Result<Option<Venue>, InMemoryFailure> {
        Ok(self.venue.clone())
    }

    async fn add_venue(&mut self, venue: &Venue) -> Result<VenueAddition, InMemoryFailure> {
        if self.venue.is_some() {
            return Ok(VenueAddition::AlreadyMade);
        }
        self.venue = Some(venue.clone());
        Ok(VenueAddition::Added)
    }

    async fn replace_venue(&mut self, venue: &Venue) -> Result<bool, InMemoryFailure> {
        match &mut self.venue {
            Some(kept) if kept.id() == venue.id() => {
                *kept = venue.clone();
                Ok(true)
            }
            _ => Ok(false),
        }
    }
}

/// The venue as the units committed it, read outside any unit.
impl VenueReading for InMemoryWriteUnit<InMemoryVenue> {
    type Error = InMemoryFailure;

    async fn find_venue(&self) -> Result<Option<Venue>, InMemoryFailure> {
        Ok(self.stores().venue)
    }
}
