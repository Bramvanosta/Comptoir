use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::Refusal;

use super::components_read::{ComponentRead, ComponentWithIngredient, ComponentWithNestedRecipe};
use super::ingredient_ports::{Ingredient, Ingredients};
use super::recipe_ports::RecipeRepository;
use super::recipe_writes::{component_changed, unknown_component_message, unknown_recipe_message};
use crate::domain::component::{
    ComponentChange, ComponentField, ComponentHeldContent, ComponentId, ComponentOutcome,
    QuantityNudge,
};
use crate::domain::recipe::{
    ComponentChanged, ComponentChangedOutcome, NestedRecipe, Recipe, RecipeId,
};

/// Why changing a component of a recipe is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChangeComponentOutcome {
    /// `invalid_quantity`: the quantity is not above zero, or, for a nested recipe, not of the
    /// dimension of its yield.
    InvalidQuantity,
    /// `invalid_note`: the note is not one line of 1 to 120 characters.
    InvalidNote,
    /// `invalid_loss`: the loss is below 0, or 100 or more, or given to a nested recipe.
    InvalidLoss,
    /// `invalid_offer`: an offer given to a nested recipe.
    InvalidOffer,
    /// `unknown_offer`: the offer given is not one of the article of the ingredient.
    UnknownOffer,
    /// `invalid_variant`: a variant given to a nested recipe, or beside an offer.
    InvalidVariant,
    /// `unknown_variant`: the variant given is not one of the article of the ingredient.
    UnknownVariant,
    /// `unknown_recipe`: no recipe has the identifier.
    UnknownRecipe,
    /// `unknown_component`: the recipe has no component with the identifier, one of another
    /// recipe included.
    UnknownComponent,
}

impl ChangeComponentOutcome {
    /// The field the refusal is about, when it is about one.
    pub fn field(self) -> Option<ComponentField> {
        match self {
            Self::InvalidQuantity => Some(ComponentField::Quantity),
            Self::InvalidNote => Some(ComponentField::Note),
            Self::InvalidLoss => Some(ComponentField::Loss),
            Self::InvalidOffer | Self::UnknownOffer => Some(ComponentField::Offer),
            Self::InvalidVariant | Self::UnknownVariant => Some(ComponentField::Variant),
            Self::UnknownRecipe | Self::UnknownComponent => None,
        }
    }
}

impl From<ComponentOutcome> for ChangeComponentOutcome {
    fn from(outcome: ComponentOutcome) -> Self {
        match outcome {
            ComponentOutcome::InvalidQuantity => Self::InvalidQuantity,
            ComponentOutcome::InvalidNote => Self::InvalidNote,
            ComponentOutcome::InvalidLoss => Self::InvalidLoss,
            ComponentOutcome::InvalidOffer => Self::InvalidOffer,
            ComponentOutcome::InvalidVariant => Self::InvalidVariant,
        }
    }
}

/// What changing a component goes through: the write unit, and the articles of Purchasing asked
/// through the stores of the unit.
pub struct ChangeComponentPorts<'a, U, I> {
    pub writes: &'a U,
    pub ingredients: &'a I,
}

/// The component a person changes, what changes of it, and who changes it, as the change journal
/// names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeComponentRequest {
    pub recipe_id: RecipeId,
    pub component_id: ComponentId,
    /// Only the fields given change; a note or a loss given as `Some(None)` is removed.
    pub change: ComponentChange,
    pub actor: Actor,
}

/// The component as it is kept now, with its ingredient or with the recipe it nests, and the
/// fields whose value differs: none when the change gave every field the value it had.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedComponent {
    pub component: ComponentRead,
    pub changed_fields: Vec<ComponentField>,
}

/// The component whose quantity a person moves one nudge of its unit down or up, and who moves it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NudgeComponentQuantityRequest {
    pub recipe_id: RecipeId,
    pub component_id: ComponentId,
    pub nudge: QuantityNudge,
    pub actor: Actor,
}

pub(crate) type Changing = Result<ChangedComponent, Refusal<ChangeComponentOutcome>>;

/// Changes the quantity, the note, the loss, the offer pinned and the variant asked for of a
/// component of a recipe, and records in the
/// change journal the fields whose value differs, each with its value before and after, both as
/// one unit. What it is a quantity of does not change: the component is removed and another
/// added. The unit reads the recipe for a change first, so that two changes of one component
/// follow each other and each journals the true value before, then its article, or the recipe it
/// nests, whose yield judges a quantity given to it. A loss is set on an ingredient only: one
/// given to a nested recipe is refused, after its quantity and its note. A component of another
/// recipe is unknown under this one. A change that gives every field the value it had keeps
/// nothing and records nothing.
pub async fn change_component<U, I>(
    ports: ChangeComponentPorts<'_, U, I>,
    request: ChangeComponentRequest,
) -> Result<Changing, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: RecipeRepository<Error = U::Error>,
    I: Ingredients<U::Stores, Error = U::Error>,
{
    let actor = request.actor.clone();
    let ingredients = ports.ingredients;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        change_with_its_entry(stores, entries, ingredients, &request).await
    };
    ports.writes.run(&actor, work).await
}

/// Moves the quantity of a component one nudge of its unit down or up, as minus and plus ask:
/// 10 grams or millilitres, a tenth of a kilogram or a litre, one piece. It is a change of the
/// quantity, judged and journaled as `change_component` does, in one unit that reads the recipe
/// for a change first, so that two steps sent one after the other start each from the quantity
/// the one before kept. A nudge down that leaves a quantity not above zero is refused as an
/// invalid quantity, and keeps and records nothing.
pub async fn nudge_component_quantity<U, I>(
    ports: ChangeComponentPorts<'_, U, I>,
    request: NudgeComponentQuantityRequest,
) -> Result<Changing, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: RecipeRepository<Error = U::Error>,
    I: Ingredients<U::Stores, Error = U::Error>,
{
    let actor = request.actor.clone();
    let ingredients = ports.ingredients;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let NudgeComponentQuantityRequest {
            recipe_id,
            component_id,
            nudge,
            actor: _,
        } = &request;
        let Some(recipe) = stores.find_recipe_for_change(*recipe_id).await? else {
            return Ok(refused_unknown_recipe(*recipe_id));
        };
        let Some(quantity) = recipe
            .find(*component_id)
            .map(|found| found.quantity_nudged(*nudge))
        else {
            return Ok(refused_unknown_component(*component_id));
        };
        let change = ComponentChange {
            quantity: Some(quantity),
            ..ComponentChange::default()
        };
        change_read_recipe(
            stores,
            entries,
            ingredients,
            &recipe,
            *component_id,
            &change,
        )
        .await
    };
    ports.writes.run(&actor, work).await
}

/// The work of the unit: reads the recipe for a change, then changes its component.
pub(crate) async fn change_with_its_entry<S, I>(
    stores: &mut S,
    entries: &mut Entries,
    ingredients: &I,
    request: &ChangeComponentRequest,
) -> Result<Outcome<Changing>, S::Error>
where
    S: RecipeRepository,
    I: Ingredients<S, Error = S::Error>,
{
    let ChangeComponentRequest {
        recipe_id,
        component_id,
        change,
        actor: _,
    } = request;
    let Some(recipe) = stores.find_recipe_for_change(*recipe_id).await? else {
        return Ok(refused_unknown_recipe(*recipe_id));
    };
    change_read_recipe(stores, entries, ingredients, &recipe, *component_id, change).await
}

/// Reads what the component of the recipe read for a change is a quantity of, changes the
/// component unless it is refused, and records the fields that differ.
async fn change_read_recipe<S, I>(
    stores: &mut S,
    entries: &mut Entries,
    ingredients: &I,
    recipe: &Recipe,
    component_id: ComponentId,
    change: &ComponentChange,
) -> Result<Outcome<Changing>, S::Error>
where
    S: RecipeRepository,
    I: Ingredients<S, Error = S::Error>,
{
    let recipe_id = recipe.id();
    let content = recipe
        .find(component_id)
        .map(|found| found.content().clone());
    let (changed, read) = match content {
        None => return Ok(refused_unknown_component(component_id)),
        Some(ComponentHeldContent::Ingredient { article_id, .. }) => {
            if let Some(Some(offer_id)) = change.offer
                && !ingredients
                    .offer_of_article_kept_from_deletion(stores, article_id, offer_id)
                    .await?
            {
                return Ok(refused(
                    ChangeComponentOutcome::UnknownOffer,
                    format!("the article of the ingredient has no offer {offer_id}"),
                ));
            }
            if let Some(Some(variant_id)) = change.variant
                && !ingredients
                    .variant_of_article_kept_from_deletion(stores, article_id, variant_id)
                    .await?
            {
                return Ok(refused(
                    ChangeComponentOutcome::UnknownVariant,
                    format!("the article of the ingredient has no variant {variant_id}"),
                ));
            }
            let changed = match recipe.change_component(component_id, change, None) {
                Ok(changed) => changed,
                Err(refusal) => return Ok(refusal_of(refusal, component_id)),
            };
            let article = ingredients.article_of_component(stores, article_id).await?;
            (changed, Read::Ingredient(Ingredient::from(&article)))
        }
        Some(ComponentHeldContent::Recipe { nested_recipe_id }) => {
            let nested_recipe = stores
                .nested_recipe_of_component_for_change(nested_recipe_id)
                .await?;
            let nested = Some(&nested_recipe);
            let changed = match recipe.change_component(component_id, change, nested) {
                Ok(changed) => changed,
                Err(refusal) => return Ok(refusal_of(refusal, component_id)),
            };
            (changed, Read::NestedRecipe(nested_recipe))
        }
    };
    let ComponentChanged {
        before,
        after,
        changed_fields,
    } = changed;
    if !changed_fields.is_empty() {
        stores.replace_component(recipe_id, &after).await?;
        entries.record(component_changed(
            recipe_id,
            &before,
            &after,
            &changed_fields,
        ));
    }
    let component = match read {
        Read::Ingredient(ingredient) => ComponentRead::WithIngredient(ComponentWithIngredient {
            component: after,
            ingredient,
        }),
        Read::NestedRecipe(nested_recipe) => {
            ComponentRead::WithNestedRecipe(ComponentWithNestedRecipe {
                component: after,
                nested_recipe,
            })
        }
    };
    Ok(Outcome::Commit(Ok(ChangedComponent {
        component,
        changed_fields,
    })))
}

/// What a component changed is read with.
enum Read {
    Ingredient(Ingredient),
    NestedRecipe(NestedRecipe),
}

fn refused(outcome: ChangeComponentOutcome, message: String) -> Outcome<Changing> {
    Outcome::Undo(Err(Refusal { outcome, message }))
}

fn refused_unknown_recipe(id: RecipeId) -> Outcome<Changing> {
    refused(
        ChangeComponentOutcome::UnknownRecipe,
        unknown_recipe_message(id),
    )
}

fn refused_unknown_component(id: ComponentId) -> Outcome<Changing> {
    refused(
        ChangeComponentOutcome::UnknownComponent,
        unknown_component_message(id),
    )
}

/// The refusal of the recipe, as the outcome of this use case.
fn refusal_of(refusal: Refusal<ComponentChangedOutcome>, id: ComponentId) -> Outcome<Changing> {
    match refusal.outcome {
        ComponentChangedOutcome::NotAComponentOfTheRecipe => refused_unknown_component(id),
        ComponentChangedOutcome::Component(outcome) => refused(outcome.into(), refusal.message),
    }
}
