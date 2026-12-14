use std::future::Future;

use comptoir_kernel::Name;

use crate::domain::appliance::{Appliance, ApplianceId};

/// The appliances of the venue as a step asks for them when it is written, read through the
/// stores `S` of the write unit. A port beside the stores, not one of them, as the port of the
/// ingredients is: Profitability keeps the appliances and the app crate composes the two (CPT-11.9),
/// so that Recipes never names Profitability. An appliance is deleted only once no step uses it
/// (CPT-16.20), so a step never lacks the appliance it holds: the undo of a write or of a deletion
/// that would put a step back on an appliance deleted since asks it here, and is refused as `gone`.
pub trait Appliances<S> {
    type Error;

    /// The appliance that has the identifier, with its name now; none when no appliance has it.
    fn find_appliance(
        &self,
        stores: &mut S,
        id: ApplianceId,
    ) -> impl Future<Output = Result<Option<Appliance>, Self::Error>>;

    /// The appliance whose name is the one given, without regard to its accents or the case of its
    /// letters, as the names of the appliances are told apart; none when no appliance has it.
    fn find_appliance_named(
        &self,
        stores: &mut S,
        name: &Name,
    ) -> impl Future<Output = Result<Option<Appliance>, Self::Error>>;
}

/// The appliances of the venue as a recipe shows them beside its steps, read outside any write
/// unit. Profitability fulfils it and the app crate composes it (CPT-11.9): Recipes reads no table
/// of Profitability itself.
pub trait ApplianceReading {
    type Error;

    /// The appliances the steps of a recipe use, each once with its name now, in no order that is
    /// promised, all in one read so that an adapter reads them as they are at one time. It fails
    /// when an identifier has no appliance: an appliance a step uses is never deleted, so only a
    /// store kept corrupted meets it.
    fn appliances_of_steps(
        &self,
        ids: &[ApplianceId],
    ) -> impl Future<Output = Result<Vec<Appliance>, Self::Error>>;
}
