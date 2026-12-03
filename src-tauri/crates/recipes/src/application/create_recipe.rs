use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{IdGenerator, Refusal};

use super::recipe_ports::{ListedRecipe, RecipeAddition, RecipeReading, RecipeRepository};
use super::recipe_writes::{name_already_used, recipe_created, refused};
use crate::domain::recipe::{
    Recipe, RecipeDescription, RecipeField, RecipeOutcome, YieldDescription,
};

/// Why creating a recipe is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CreateRecipeOutcome {
    /// `invalid_name`: the text is not a name.
    InvalidName,
    /// `invalid_yield`: the yield is not a quantity above zero.
    InvalidYield,
    /// `invalid_yield_noun`: the noun of a piece is missing for pieces, given otherwise, or not
    /// one line of 1 to 40 characters.
    InvalidYieldNoun,
    /// `name_already_used`: a recipe has the name, whatever the case of its letters; it is given
    /// when it could be read once the unit had ended, boxed as it is far larger than the other
    /// refusals.
    NameAlreadyUsed { existing: Option<Box<ListedRecipe>> },
}

impl CreateRecipeOutcome {
    /// The field the refusal is about, when it is about one.
    pub fn field(&self) -> Option<RecipeField> {
        match self {
            Self::InvalidName => Some(RecipeField::Name),
            Self::InvalidYield => Some(RecipeField::Yield),
            Self::InvalidYieldNoun => Some(RecipeField::YieldNoun),
            Self::NameAlreadyUsed { .. } => None,
        }
    }
}

impl From<RecipeOutcome> for CreateRecipeOutcome {
    fn from(outcome: RecipeOutcome) -> Self {
        match outcome {
            RecipeOutcome::InvalidName => Self::InvalidName,
            RecipeOutcome::InvalidYield => Self::InvalidYield,
            RecipeOutcome::InvalidYieldNoun => Self::InvalidYieldNoun,
        }
    }
}

/// What creating a recipe goes through: the recipes read outside any unit, the write unit, and
/// what gives the identifier of the recipe.
pub struct CreateRecipePorts<'a, R, U> {
    pub recipes: &'a R,
    pub writes: &'a U,
    pub ids: &'a dyn IdGenerator,
}

/// What a person creates a recipe with, and who creates it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateRecipeRequest {
    pub name: String,
    /// What the recipe really produces, with the noun of a piece when it is in pieces.
    pub r#yield: YieldDescription,
    pub actor: Actor,
}

/// Creates a recipe, without a component, under a name no recipe has, whatever the case of its
/// letters, and records its creation in the change journal with the value of every field, both as
/// one unit. Gives the recipe created, or the refusal; fails when the unit does.
pub async fn create_recipe<R, U>(
    ports: CreateRecipePorts<'_, R, U>,
    request: CreateRecipeRequest,
) -> Result<Result<Recipe, Refusal<CreateRecipeOutcome>>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: RecipeRepository<Error = U::Error>,
    R: RecipeReading<Error = U::Error>,
{
    let CreateRecipeRequest {
        name,
        r#yield,
        actor,
    } = request;
    let description = RecipeDescription {
        id: ports.ids.new_id().into(),
        name,
        r#yield,
        category_id: None,
    };
    let recipe = match Recipe::define(&description) {
        Ok(recipe) => recipe,
        Err(refusal) => return Ok(Err(refused(refusal))),
    };
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        add_with_its_entry(stores, entries, &recipe).await
    };
    let addition = ports.writes.run(&actor, work).await?;
    if addition == RecipeAddition::Added {
        return Ok(Ok(recipe));
    }
    let (message, existing) = name_already_used(ports.recipes, recipe.name())
        .await
        .map_err(WriteFailure::Failed)?;
    let outcome = CreateRecipeOutcome::NameAlreadyUsed { existing };
    Ok(Err(Refusal { outcome, message }))
}

/// The work of the unit: keeps the recipe and records its creation, or keeps nothing when its name
/// is used.
async fn add_with_its_entry<S: RecipeRepository>(
    stores: &mut S,
    entries: &mut Entries,
    recipe: &Recipe,
) -> Result<Outcome<RecipeAddition>, S::Error> {
    let addition = stores.add_recipe(recipe).await?;
    if addition != RecipeAddition::Added {
        return Ok(Outcome::Undo(addition));
    }
    entries.record(recipe_created(recipe));
    Ok(Outcome::Commit(addition))
}
