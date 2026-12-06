use std::future::Future;

use crate::domain::venue::Venue;

/// What making the venue gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VenueAddition {
    Added,
    /// The station has a venue already: there is one.
    AlreadyMade,
}

/// The venue as a use case reads it outside any write unit. It offers no write, so that a write
/// made without its entry in the change journal does not compile:
///
/// ```compile_fail
/// # use comptoir_profitability::{Venue, VenueReading};
/// async fn replaces(venue: &impl VenueReading, changed: &Venue) {
///     let _ = venue.replace_venue(changed).await;
/// }
/// ```
pub trait VenueReading {
    type Error;

    /// The venue of the station: none before the core made it.
    fn find_venue(&self) -> impl Future<Output = Result<Option<Venue>, Self::Error>>;
}

/// The venue as a use case writes it, a port of the stores of a write unit, where a write is kept
/// with its entry in the change journal. Its methods name the venue, so that one type of stores
/// implements the ports of every object.
pub trait VenueRepository {
    type Error;

    /// The venue as it is now, kept from any other change until the unit ends. A change reads the
    /// value before through it, so that it journals the true value before.
    fn find_venue_for_change(&mut self)
    -> impl Future<Output = Result<Option<Venue>, Self::Error>>;

    /// Keeps the venue, unless the station has one already: there is one venue. The repository
    /// itself holds it.
    fn add_venue(
        &mut self,
        venue: &Venue,
    ) -> impl Future<Output = Result<VenueAddition, Self::Error>>;

    /// Keeps the venue in the place of the one that has its identifier, and says whether it did:
    /// `false` when none has it, so that nothing is journaled for a change that did not happen.
    fn replace_venue(&mut self, venue: &Venue) -> impl Future<Output = Result<bool, Self::Error>>;
}
