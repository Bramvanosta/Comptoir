use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{IdGenerator, Quantity, Ratio, Refusal};

use super::components_read::ComponentWithIngredient;
use super::ingredient_ports::{Ingredient, Ingredients};
use super::recipe_ports::RecipeRepository;
use super::recipe_writes::{component_created, unknown_article_message, unknown_recipe_message};
use crate::domain::component::{ComponentField, ComponentId, ComponentOutcome};
use crate::domain::ingredient::ArticleId;
use crate::domain::recipe::{ComponentAddingOutcome, ComponentAddition, RecipeId};

/// Why adding an ingredient to a recipe is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AddComponentOutcome {
    /// `invalid_quantity`: the quantity is not above zero.
    InvalidQuantity,
    /// `invalid_note`: the note is not one line of 1 to 120 characters.
    InvalidNote,
    /// `invalid_loss`: the loss is below 0, or 100 or more.
    InvalidLoss,
    /// `article_is_packaging`: packaging belongs to the channels.
    ArticleIsPackaging,
    /// `unknown_recipe`: no recipe has the identifier.
    UnknownRecipe,
    /// `unknown_article`: no article has the identifier.
    UnknownArticle,
}

impl AddComponentOutcome {
    /// The field the refusal is about, when it is about one.
    pub fn field(self) -> Option<ComponentField> {
        match self {
            Self::InvalidQuantity => Some(ComponentField::Quantity),
            Self::InvalidNote => Some(ComponentField::Note),
            Self::InvalidLoss => Some(ComponentField::Loss),
            Self::ArticleIsPackaging | Self::UnknownRecipe | Self::UnknownArticle => None,
        }
    }
}

impl From<ComponentAddingOutcome> for AddComponentOutcome {
    fn from(outcome: ComponentAddingOutcome) -> Self {
        match outcome {
            ComponentAddingOutcome::ArticleIsPackaging => Self::ArticleIsPackaging,
            ComponentAddingOutcome::Component(ComponentOutcome::InvalidQuantity) => {
                Self::InvalidQuantity
            }
            ComponentAddingOutcome::Component(ComponentOutcome::InvalidNote) => Self::InvalidNote,
            ComponentAddingOutcome::Component(ComponentOutcome::InvalidLoss) => Self::InvalidLoss,
            ComponentAddingOutcome::Component(
                ComponentOutcome::InvalidOffer | ComponentOutcome::InvalidVariant,
            ) => {
                unreachable!("an ingredient is added on the preferred offer of its article")
            }
        }
    }
}

/// What adding an ingredient goes through: the write unit, the articles of Purchasing asked
/// through the stores of the unit, and what gives the identifier of the component.
pub struct AddComponentPorts<'a, U, I> {
    pub writes: &'a U,
    pub ingredients: &'a I,
    pub ids: &'a dyn IdGenerator,
}

/// The ingredient a person adds to a recipe, and who adds it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddComponentRequest {
    pub recipe_id: RecipeId,
    /// The article that is the ingredient.
    pub article_id: ArticleId,
    /// How much of it goes into the recipe, above zero, in any unit.
    pub quantity: Quantity,
    /// What a person noted on the line. Empty once trimmed, it is no note.
    pub note: Option<String>,
    /// The percentage of it lost in preparation, such as 20 for 20 %: 0 is no loss.
    pub loss: Option<Ratio>,
    pub actor: Actor,
}

type Adding = Result<ComponentWithIngredient, Refusal<AddComponentOutcome>>;

/// Adds an ingredient to a recipe, after the components it has, and records the creation of the
/// component in the change journal with the value of every field, both as one unit. The unit
/// reads the recipe for a change, so that of two components added to one recipe each gets a
/// position of its own, then the article kept from deletion, so that a component never lacks its
/// article: always the recipe, then the article. When several refusals could apply, the order is
/// the one of the work: the recipe, the article, then what the recipe refuses of the component,
/// an article that is packaging before a quantity, a note and a loss.
pub async fn add_component<U, I>(
    ports: AddComponentPorts<'_, U, I>,
    request: AddComponentRequest,
) -> Result<Adding, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: RecipeRepository<Error = U::Error>,
    I: Ingredients<U::Stores, Error = U::Error>,
{
    let id: ComponentId = ports.ids.new_id().into();
    let actor = request.actor.clone();
    let ingredients = ports.ingredients;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        add_with_its_entry(stores, entries, ingredients, id, request).await
    };
    ports.writes.run(&actor, work).await
}

/// The work of the unit: reads the recipe for a change and the article kept from deletion, adds
/// the component unless it is refused, and records its creation.
async fn add_with_its_entry<S, I>(
    stores: &mut S,
    entries: &mut Entries,
    ingredients: &I,
    id: ComponentId,
    request: AddComponentRequest,
) -> Result<Outcome<Adding>, S::Error>
where
    S: RecipeRepository,
    I: Ingredients<S, Error = S::Error>,
{
    let AddComponentRequest {
        recipe_id,
        article_id,
        quantity,
        note,
        loss,
        actor: _,
    } = request;
    let Some(recipe) = stores.find_recipe_for_change(recipe_id).await? else {
        let message = unknown_recipe_message(recipe_id);
        return Ok(refused(AddComponentOutcome::UnknownRecipe, message));
    };
    let found = ingredients
        .find_article_kept_from_deletion(stores, article_id)
        .await?;
    let Some(article) = found else {
        let message = unknown_article_message(article_id);
        return Ok(refused(AddComponentOutcome::UnknownArticle, message));
    };
    let addition = ComponentAddition {
        id,
        article,
        quantity,
        note,
        loss,
    };
    let added = match recipe.add_component(&addition) {
        Ok(added) => added,
        Err(refusal) => return Ok(refused(refusal.outcome.into(), refusal.message)),
    };
    stores.add_component(recipe_id, &added).await?;
    entries.record(component_created(recipe_id, &added));
    Ok(Outcome::Commit(Ok(ComponentWithIngredient {
        component: added,
        ingredient: Ingredient::from(&addition.article),
    })))
}

fn refused(outcome: AddComponentOutcome, message: String) -> Outcome<Adding> {
    Outcome::Undo(Err(Refusal { outcome, message }))
}
