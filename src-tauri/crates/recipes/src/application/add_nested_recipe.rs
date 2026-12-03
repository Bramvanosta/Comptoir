use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{IdGenerator, Quantity, Refusal};

use super::components_read::ComponentWithNestedRecipe;
use super::recipe_ports::RecipeRepository;
use super::recipe_writes::{component_created, unknown_recipe_message};
use crate::domain::component::{ComponentField, ComponentId};
use crate::domain::nesting::{NamedRecipe, NestingOutcome, nesting_of};
use crate::domain::recipe::{NestedRecipeAddingOutcome, NestedRecipeAddition, RecipeId};

/// Why adding a recipe to another as a component is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddNestedRecipeOutcome {
    /// `invalid_quantity`: the quantity is not above zero, or not of the dimension of the yield of
    /// the nested recipe.
    InvalidQuantity,
    /// `invalid_note`: the note is not one line of 1 to 120 characters.
    InvalidNote,
    /// `unknown_recipe`: no recipe has the identifier, the recipe or the one it would nest.
    UnknownRecipe,
    /// `recipe_would_contain_itself`: the nested recipe is the recipe, or contains it at any
    /// depth; the path goes from the recipe back to itself.
    RecipeWouldContainItself { path: Vec<NamedRecipe> },
}

impl AddNestedRecipeOutcome {
    /// The field the refusal is about, when it is about one.
    pub fn field(&self) -> Option<ComponentField> {
        match self {
            Self::InvalidQuantity => Some(ComponentField::Quantity),
            Self::InvalidNote => Some(ComponentField::Note),
            Self::UnknownRecipe | Self::RecipeWouldContainItself { .. } => None,
        }
    }
}

impl From<NestedRecipeAddingOutcome> for AddNestedRecipeOutcome {
    fn from(outcome: NestedRecipeAddingOutcome) -> Self {
        match outcome {
            NestedRecipeAddingOutcome::InvalidQuantity => Self::InvalidQuantity,
            NestedRecipeAddingOutcome::InvalidNote => Self::InvalidNote,
        }
    }
}

impl From<NestingOutcome> for AddNestedRecipeOutcome {
    fn from(outcome: NestingOutcome) -> Self {
        match outcome {
            NestingOutcome::RecipeWouldContainItself { path } => {
                Self::RecipeWouldContainItself { path }
            }
        }
    }
}

/// What adding a nested recipe goes through: the write unit, and what gives the identifier of the
/// component.
pub struct AddNestedRecipePorts<'a, U> {
    pub writes: &'a U,
    pub ids: &'a dyn IdGenerator,
}

/// The recipe a person adds to another, and who adds it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddNestedRecipeRequest {
    pub recipe_id: RecipeId,
    /// The recipe that becomes a component of the first.
    pub nested_recipe_id: RecipeId,
    /// How much of it goes into the recipe, above zero, in a unit of the dimension of its yield.
    pub quantity: Quantity,
    /// What a person noted on the line. Empty once trimmed, it is no note.
    pub note: Option<String>,
    pub actor: Actor,
}

type Adding = Result<ComponentWithNestedRecipe, Refusal<AddNestedRecipeOutcome>>;

/// Adds a recipe to another as a component, after the components it has, and records the creation
/// of the component in the change journal with the value of every field, both as one unit. A
/// recipe never contains itself: the addition is refused when the nested recipe is the recipe, or
/// contains it at any depth, and the refusal names the path from the recipe back to itself.
///
/// The unit reads the recipe for a change, decides on what the nested recipe contains as it is
/// then kept, and only then reads the nested recipe kept from deletion and from a change of its
/// yield. A write unit holds the write lock of SQLite from its start, so two additions that could
/// close a cycle between them follow each other, and the second reads the nesting the first kept:
/// no lock of their own orders them, as the advisory lock did on PostgreSQL. When several refusals
/// could apply, the order is the one of the work: the recipe, the path, the nested recipe, then
/// its quantity (above zero, then the dimension of the yield) and its note.
pub async fn add_nested_recipe<U>(
    ports: AddNestedRecipePorts<'_, U>,
    request: AddNestedRecipeRequest,
) -> Result<Adding, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: RecipeRepository<Error = U::Error>,
{
    let id: ComponentId = ports.ids.new_id().into();
    let actor = request.actor.clone();
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        add_with_its_entry(stores, entries, id, request).await
    };
    ports.writes.run(&actor, work).await
}

/// The work of the unit: reads the recipe for a change and the nestings below the nested recipe,
/// then the nested recipe kept from deletion, adds the component unless it is refused, and records
/// its creation.
async fn add_with_its_entry<S: RecipeRepository>(
    stores: &mut S,
    entries: &mut Entries,
    id: ComponentId,
    request: AddNestedRecipeRequest,
) -> Result<Outcome<Adding>, S::Error> {
    let AddNestedRecipeRequest {
        recipe_id,
        nested_recipe_id,
        quantity,
        note,
        actor: _,
    } = request;
    let Some(recipe) = stores.find_recipe_for_change(recipe_id).await? else {
        return Ok(unknown_recipe(recipe_id));
    };
    let named = NamedRecipe {
        id: recipe_id,
        name: recipe.name().value().to_string(),
    };
    let below = stores.nestings_below(nested_recipe_id).await?;
    if let Err(refusal) = nesting_of(&named, nested_recipe_id, &below) {
        return Ok(refused(refusal.outcome.into(), refusal.message));
    }
    let found = stores
        .find_nested_recipe_kept_from_deletion(nested_recipe_id)
        .await?;
    let Some(nested_recipe) = found else {
        return Ok(unknown_recipe(nested_recipe_id));
    };
    let addition = NestedRecipeAddition {
        id,
        nested_recipe,
        quantity,
        note,
    };
    let added = match recipe.add_nested_recipe(&addition) {
        Ok(added) => added,
        Err(refusal) => return Ok(refused(refusal.outcome.into(), refusal.message)),
    };
    stores.add_component(recipe_id, &added).await?;
    entries.record(component_created(recipe_id, &added));
    Ok(Outcome::Commit(Ok(ComponentWithNestedRecipe {
        component: added,
        nested_recipe: addition.nested_recipe,
    })))
}

fn refused(outcome: AddNestedRecipeOutcome, message: String) -> Outcome<Adding> {
    Outcome::Undo(Err(Refusal { outcome, message }))
}

fn unknown_recipe(id: RecipeId) -> Outcome<Adding> {
    refused(
        AddNestedRecipeOutcome::UnknownRecipe,
        unknown_recipe_message(id),
    )
}
