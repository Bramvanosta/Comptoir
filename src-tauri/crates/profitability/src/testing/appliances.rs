//! The builder of an appliance and the store of the appliances in memory, written through the
//! in-memory write unit of the journal.

use std::marker::PhantomData;

use comptoir_journal::testing::{InMemoryFailure, InMemoryWriteUnit};
use comptoir_kernel::Ratio;
use uuid::Uuid;

use crate::{
    Appliance, ApplianceAddition, ApplianceDescription, ApplianceId, ApplianceReading,
    ApplianceRenaming, ApplianceRepository, RecipeUsingAnAppliance, RecipesUsingAnAppliance,
};

/// The identifier of an example appliance: `0x…0f00` plus `number`.
pub fn an_appliance_id(number: u16) -> ApplianceId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0f00 + u128::from(number)).into()
}

/// An example appliance, valid as it is: `Four exemple`, 6 kW, 100 % of utilisation, under the
/// identifier `an_appliance_id(1)`, with the icon its name suggests, the oven. `an_appliance().named("Plaque exemple").of_power(Ratio::of(7, 2)).used_at(Ratio::of(60, 1)).build()`
/// gives it its own fields.
pub fn an_appliance() -> ApplianceBuilder {
    ApplianceBuilder {
        description: ApplianceDescription {
            id: an_appliance_id(1),
            name: "Four exemple".to_string(),
            power: Ratio::of(6, 1),
            utilisation: None,
            icon: None,
        },
    }
}

pub struct ApplianceBuilder {
    description: ApplianceDescription,
}

impl ApplianceBuilder {
    pub fn with_id(mut self, id: ApplianceId) -> Self {
        self.description.id = id;
        self
    }

    pub fn named(mut self, name: &str) -> Self {
        self.description.name = name.to_string();
        self
    }

    /// The rated power, in kW.
    pub fn of_power(mut self, power: Ratio) -> Self {
        self.description.power = power;
        self
    }

    /// The utilisation, in percent.
    pub fn used_at(mut self, utilisation: Ratio) -> Self {
        self.description.utilisation = Some(utilisation);
        self
    }

    /// The key of its icon in the catalogue.
    pub fn with_icon(mut self, icon: &str) -> Self {
        self.description.icon = Some(icon.to_string());
        self
    }

    /// The appliance, or a panic: a builder builds no appliance the domain refuses.
    pub fn build(self) -> Appliance {
        Appliance::define(self.description).unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }
}

/// The appliances kept in memory, as the units committed them, in the order they were kept; a name
/// belongs to one appliance, whatever its accents and the case of its letters.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InMemoryAppliances {
    appliances: Vec<Appliance>,
}

impl InMemoryAppliances {
    /// The store holding appliances, as if units had added them.
    pub fn holding(appliances: &[Appliance]) -> Self {
        Self {
            appliances: appliances.to_vec(),
        }
    }

    fn position_of(&self, id: ApplianceId) -> Option<usize> {
        self.appliances
            .iter()
            .position(|appliance| appliance.id() == id)
    }

    fn name_used_by_another(&self, appliance: &Appliance) -> bool {
        self.appliances
            .iter()
            .any(|kept| kept.id() != appliance.id() && kept.has_the_name_of(appliance))
    }

    pub(super) fn every_appliance(&self) -> Vec<Appliance> {
        self.appliances.clone()
    }
}

impl ApplianceRepository for InMemoryAppliances {
    type Error = InMemoryFailure;

    async fn find_appliance_for_change(
        &mut self,
        id: ApplianceId,
    ) -> Result<Option<Appliance>, InMemoryFailure> {
        Ok(self
            .position_of(id)
            .map(|position| self.appliances[position].clone()))
    }

    async fn every_appliance_for_change(&mut self) -> Result<Vec<Appliance>, InMemoryFailure> {
        Ok(self.every_appliance())
    }

    async fn add_appliance(
        &mut self,
        appliance: &Appliance,
    ) -> Result<ApplianceAddition, InMemoryFailure> {
        if self.position_of(appliance.id()).is_some() {
            return Err(InMemoryFailure(format!(
                "an appliance has the identifier {} already",
                appliance.id()
            )));
        }
        if self.name_used_by_another(appliance) {
            return Ok(ApplianceAddition::NameAlreadyUsed);
        }
        self.appliances.push(appliance.clone());
        Ok(ApplianceAddition::Added)
    }

    async fn rename_appliance(
        &mut self,
        appliance: &Appliance,
    ) -> Result<ApplianceRenaming, InMemoryFailure> {
        let Some(position) = self.position_of(appliance.id()) else {
            return Ok(ApplianceRenaming::UnknownAppliance);
        };
        if self.name_used_by_another(appliance) {
            return Ok(ApplianceRenaming::NameAlreadyUsed);
        }
        let kept = &self.appliances[position];
        let renamed = kept
            .renamed(appliance.name().value())
            .map_err(|refusal| InMemoryFailure(refusal.message))?
            .0;
        self.appliances[position] = renamed;
        Ok(ApplianceRenaming::Renamed)
    }

    async fn replace_appliance(&mut self, appliance: &Appliance) -> Result<bool, InMemoryFailure> {
        let Some(position) = self.position_of(appliance.id()) else {
            return Ok(false);
        };
        let kept = &self.appliances[position];
        let changed = kept
            .with_power_utilisation_and_icon(
                appliance.power().clone(),
                appliance.utilisation().clone(),
                appliance.icon().as_str(),
            )
            .map_err(|refusal| InMemoryFailure(refusal.message))?
            .appliance;
        self.appliances[position] = changed;
        Ok(true)
    }

    /// The steps that use an appliance are those of Recipes, which this store does not keep: no
    /// step uses one here.
    async fn remove_appliance(&mut self, id: ApplianceId) -> Result<bool, InMemoryFailure> {
        let Some(position) = self.position_of(id) else {
            return Ok(false);
        };
        self.appliances.remove(position);
        Ok(true)
    }
}

/// The appliances as the units committed them, read outside any unit.
impl ApplianceReading for InMemoryWriteUnit<InMemoryAppliances> {
    type Error = InMemoryFailure;

    async fn list_appliances(&self) -> Result<Vec<Appliance>, InMemoryFailure> {
        Ok(self.stores().every_appliance())
    }
}

/// The recipes whose steps use an appliance, as Recipes would give them inside the unit that
/// deletes it, as a test tells them: none until a test says a recipe uses one. It reads nothing of
/// the stores it is given, where the app crate's reads the steps of the recipes, and so fails with
/// the error `E` of any stores, a contract case's included.
pub struct InMemoryRecipesUsingAppliances<E = InMemoryFailure> {
    uses: Vec<(ApplianceId, RecipeUsingAnAppliance)>,
    error: PhantomData<fn() -> E>,
}

impl<E> Default for InMemoryRecipesUsingAppliances<E> {
    fn default() -> Self {
        Self {
            uses: Vec::new(),
            error: PhantomData,
        }
    }
}

impl<E> Clone for InMemoryRecipesUsingAppliances<E> {
    fn clone(&self) -> Self {
        Self {
            uses: self.uses.clone(),
            error: PhantomData,
        }
    }
}

impl<E> std::fmt::Debug for InMemoryRecipesUsingAppliances<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InMemoryRecipesUsingAppliances")
            .field("uses", &self.uses)
            .finish()
    }
}

impl<E> InMemoryRecipesUsingAppliances<E> {
    /// These uses, and steps of `recipe` using `appliance` too.
    pub fn using(mut self, appliance: ApplianceId, recipe: RecipeUsingAnAppliance) -> Self {
        self.uses.push((appliance, recipe));
        self
    }
}

/// In memory the units run one after the other: no step changes meanwhile.
impl<S, E> RecipesUsingAnAppliance<S> for InMemoryRecipesUsingAppliances<E> {
    type Error = E;

    async fn recipes_using_appliance(
        &self,
        _: &mut S,
        id: ApplianceId,
    ) -> Result<Vec<RecipeUsingAnAppliance>, E> {
        Ok(self
            .uses
            .iter()
            .filter(|(appliance, _)| *appliance == id)
            .map(|(_, recipe)| recipe.clone())
            .collect())
    }
}
