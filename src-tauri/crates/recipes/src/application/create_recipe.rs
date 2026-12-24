use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{IdGenerator, Refusal};

use super::category_ports::CategoryRepository;
use super::category_writes::unknown_category_message;
use super::recipe_ports::{ListedRecipe, RecipeAddition, RecipeReading, RecipeRepository};
use super::recipe_writes::{name_already_used, recipe_created, refused};
use crate::domain::category::CategoryId;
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
    /// `invalid_icon`: the icon is neither `layers` nor a key of the catalogue of the icons.
    InvalidIcon,
    /// `unknown_category`: no category has the identifier the recipe is created in.
    UnknownCategory,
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
            Self::InvalidIcon => Some(RecipeField::Icon),
            Self::UnknownCategory | Self::NameAlreadyUsed { .. } => None,
        }
    }
}

impl From<RecipeOutcome> for CreateRecipeOutcome {
    fn from(outcome: RecipeOutcome) -> Self {
        match outcome {
            RecipeOutcome::InvalidName => Self::InvalidName,
            RecipeOutcome::InvalidYield => Self::InvalidYield,
            RecipeOutcome::InvalidYieldNoun => Self::InvalidYieldNoun,
            RecipeOutcome::InvalidIcon => Self::InvalidIcon,
            RecipeOutcome::InvalidWeight | RecipeOutcome::NotInPieces => {
                unreachable!("a recipe is created without a weight of a piece after baking")
            }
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
    /// The category it is created in; none for none.
    pub category_id: Option<CategoryId>,
    /// The key of its icon; none for the one its name suggests, or else its category's.
    pub icon: Option<String>,
    pub actor: Actor,
}

/// Creates a recipe, without a component, under a name no recipe has, whatever the case of its
/// letters, in the category given or in none, and records its creation in the change journal with
/// the value of every field, both as one unit. Given no icon, the recipe takes the one its name
/// suggests, or its category's, read in the unit and kept from deletion until it ends. Gives the
/// recipe created, or the refusal; fails when the unit does.
pub async fn create_recipe<R, U>(
    ports: CreateRecipePorts<'_, R, U>,
    request: CreateRecipeRequest,
) -> Result<Result<Recipe, Refusal<CreateRecipeOutcome>>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: RecipeRepository<Error = U::Error> + CategoryRepository<Error = U::Error>,
    R: RecipeReading<Error = U::Error>,
{
    let CreateRecipeRequest {
        name,
        r#yield,
        category_id,
        icon,
        actor,
    } = request;
    let description = RecipeDescription {
        id: ports.ids.new_id().into(),
        name,
        r#yield,
        category_id,
        icon,
        category_icon: None,
        piece_weight_after_baking: None,
        without_nutrition_values: false,
    };
    let recipe = match Recipe::define(&description) {
        Ok(recipe) => recipe,
        Err(refusal) => return Ok(Err(refused(refusal))),
    };
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        add_with_its_entry(stores, entries, &description, recipe.clone()).await
    };
    let recipe = match ports.writes.run(&actor, work).await? {
        Creation::Added(recipe) => return Ok(Ok(*recipe)),
        Creation::UnknownCategory(id) => {
            return Ok(Err(Refusal {
                outcome: CreateRecipeOutcome::UnknownCategory,
                message: unknown_category_message(id),
            }));
        }
        Creation::NameTaken(recipe) => recipe,
    };
    let (message, existing) = name_already_used(ports.recipes, recipe.name())
        .await
        .map_err(WriteFailure::Failed)?;
    let outcome = CreateRecipeOutcome::NameAlreadyUsed { existing };
    Ok(Err(Refusal { outcome, message }))
}

/// What the unit gives back: the recipe created, the category it was to be created in and that no
/// one has, or the recipe whose name another has. Boxed, as a recipe is far larger.
enum Creation {
    Added(Box<Recipe>),
    UnknownCategory(CategoryId),
    NameTaken(Box<Recipe>),
}

/// The work of the unit: reads the category the recipe is created in, which gives it its icon when
/// it has none of its own, keeps the recipe and records its creation, or keeps nothing when the
/// category is unknown or the name used.
async fn add_with_its_entry<S>(
    stores: &mut S,
    entries: &mut Entries,
    description: &RecipeDescription,
    recipe: Recipe,
) -> Result<Outcome<Creation>, <S as RecipeRepository>::Error>
where
    S: RecipeRepository + CategoryRepository<Error = <S as RecipeRepository>::Error>,
{
    let recipe = match description.category_id {
        None => recipe,
        Some(id) => {
            let Some(category) = stores.find_category_kept_from_deletion(id).await? else {
                return Ok(Outcome::Undo(Creation::UnknownCategory(id)));
            };
            Recipe::define(&RecipeDescription {
                category_icon: Some(category.icon()),
                ..description.clone()
            })
            .unwrap_or(recipe)
        }
    };
    if stores.add_recipe(&recipe).await? != RecipeAddition::Added {
        return Ok(Outcome::Undo(Creation::NameTaken(Box::new(recipe))));
    }
    entries.record(recipe_created(&recipe));
    Ok(Outcome::Commit(Creation::Added(Box::new(recipe))))
}
