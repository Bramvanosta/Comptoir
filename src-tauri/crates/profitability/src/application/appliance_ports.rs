use std::future::Future;

use crate::domain::RecipeId;
use crate::domain::appliance::{Appliance, ApplianceId};

/// A recipe one of whose steps uses an appliance, by the name a person knows it by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeUsingAnAppliance {
    pub id: RecipeId,
    pub name: String,
}

/// The recipes whose steps use an appliance, as the unit that deletes it reads them, through the
/// stores `S` of the unit. A port beside the stores, not one of them: Profitability never reads
/// the steps, which are Recipes', and the app crate composes it from Recipes (CPT-16.20).
pub trait RecipesUsingAnAppliance<S> {
    type Error;

    /// The recipes one step at least of which uses the appliance, as they are now, kept from any
    /// change until the unit ends, each once, in no order that is promised: none when no step
    /// uses it.
    fn recipes_using_appliance(
        &self,
        stores: &mut S,
        id: ApplianceId,
    ) -> impl Future<Output = Result<Vec<RecipeUsingAnAppliance>, Self::Error>>;
}

/// What adding an appliance gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApplianceAddition {
    Added,
    /// `name_already_used`: an appliance has its name already, whatever its accents and the case
    /// of its letters.
    NameAlreadyUsed,
}

/// What renaming an appliance gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApplianceRenaming {
    Renamed,
    /// `name_already_used`: another appliance has the name already, whatever its accents and the
    /// case of its letters.
    NameAlreadyUsed,
    /// No appliance has the identifier.
    UnknownAppliance,
}

/// The appliances of the venue as a use case reads them outside any write unit. It offers no
/// write, so that a write made without its entry in the change journal does not compile:
///
/// ```compile_fail
/// # use comptoir_profitability::{Appliance, ApplianceReading};
/// async fn adds(appliances: &impl ApplianceReading, appliance: &Appliance) {
///     let _ = appliances.add_appliance(appliance).await;
/// }
/// ```
///
/// ```compile_fail
/// # use comptoir_profitability::{Appliance, ApplianceReading};
/// async fn replaces(appliances: &impl ApplianceReading, appliance: &Appliance) {
///     let _ = appliances.replace_appliance(appliance).await;
/// }
/// ```
pub trait ApplianceReading {
    type Error;

    /// Every appliance of the venue, in no order that is promised.
    fn list_appliances(&self) -> impl Future<Output = Result<Vec<Appliance>, Self::Error>>;
}

/// The appliances as a use case writes them, a port of the stores of a write unit, where a write
/// is kept with its entry in the change journal. Its methods name the appliance, so that one type
/// of stores implements the ports of every object.
pub trait ApplianceRepository {
    type Error;

    /// The appliance as it is now, kept from any other change until the unit ends. Every write of
    /// an appliance reads the value before through it, so that it journals the true value before.
    fn find_appliance_for_change(
        &mut self,
        id: ApplianceId,
    ) -> impl Future<Output = Result<Option<Appliance>, Self::Error>>;

    /// Every appliance of the venue as it is now, in no order that is promised, each kept from any
    /// other change until the unit ends, in one read: what a step written in the unit is matched
    /// against by its name, and what the steps of a recipe read in one transaction are named by.
    fn every_appliance_for_change(
        &mut self,
    ) -> impl Future<Output = Result<Vec<Appliance>, Self::Error>>;

    /// Keeps the appliance, unless one has its name already, whatever its accents and the case of
    /// its letters (`Appliance::folded_name`): the stores hold that a name belongs to one
    /// appliance, and answer it as a value. An identifier another appliance has already is a
    /// fault, an error of the stores.
    fn add_appliance(
        &mut self,
        appliance: &Appliance,
    ) -> impl Future<Output = Result<ApplianceAddition, Self::Error>>;

    /// Keeps the name of the appliance in the place of that of the one that has its identifier,
    /// unless another has it already, and says so when none has the identifier, so that nothing
    /// is journaled for a change that did not happen. Its power and its utilisation are not
    /// written.
    fn rename_appliance(
        &mut self,
        appliance: &Appliance,
    ) -> impl Future<Output = Result<ApplianceRenaming, Self::Error>>;

    /// Keeps the power and the utilisation of the appliance in the place of those of the one that
    /// has its identifier, and says whether it did: `false` when none has it. Its name is not
    /// written.
    fn replace_appliance(
        &mut self,
        appliance: &Appliance,
    ) -> impl Future<Output = Result<bool, Self::Error>>;

    /// Removes the appliance, and says whether it did: `false` when none has the identifier. The
    /// steps that use an appliance are Recipes', which this port does not read: a store that keeps
    /// them beside the appliances fails on one a step uses, as an error. Its deletion asks the
    /// recipes that use it first (`RecipesUsingAnAppliance`, CPT-16.20), and the undo of its
    /// creation (CPT-16.8) is refused first by the journal for an appliance a step uses since.
    fn remove_appliance(
        &mut self,
        id: ApplianceId,
    ) -> impl Future<Output = Result<bool, Self::Error>>;
}
