//! The creation of a recipe from its draft (CPT-24.6): the category the reading proposed when it
//! is new, the recipe, its components and its steps, each through the rules of one typed by hand,
//! written by a work the caller runs inside a unit of its own, beside the articles it creates in
//! the same unit. Recipes never names Purchasing: the app crate composes the two in one unit.

use comptoir_journal::Entries;
use comptoir_kernel::{IdGenerator, Quantity, Refusal, folded_for_a_search};

use super::add_step::{StepNotAdded, add_step_in_a_unit};
use super::appliance_ports::Appliances;
use super::category_ports::{CategoryAddition, CategoryRepository};
use super::category_writes::category_created;
use super::ingredient_ports::Ingredients;
use super::recipe_ports::{RecipeAddition, RecipeRepository};
use super::recipe_writes::{
    component_created, recipe_created, unknown_appliance_message, unknown_article_message,
    unknown_recipe_message,
};
use crate::domain::category::{Category, CategoryId};
use crate::domain::category_order::CategoryOrder;
use crate::domain::ingredient::ArticleId;
use crate::domain::recipe::{
    ComponentAddingOutcome, ComponentAddition, NestedRecipeAddingOutcome, NestedRecipeAddition,
    Recipe, RecipeDescription, RecipeId, RecipeOutcome, StepAddition,
};
use crate::domain::step::{StepContent, StepOutcome};

/// What a line of the draft is a quantity of, once its new ingredient is an article.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DraftLineOf {
    Article(ArticleId),
    Recipe(RecipeId),
}

/// A line of the draft as the person kept it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftLineToCreate {
    pub of: DraftLineOf,
    pub quantity: Quantity,
    pub note: Option<String>,
}

/// The draft as the person kept it: the recipe, the new category it is put in, when it is one,
/// its lines and its steps, in their order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftToCreate {
    pub recipe: RecipeDescription,
    /// A category to create with the recipe and to put it in, its place given by the unit; a
    /// category of that name, folded, is taken instead.
    pub new_category: Option<Category>,
    pub lines: Vec<DraftLineToCreate>,
    pub steps: Vec<StepContent>,
}

/// Why a line of the draft is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DraftLineOutcome {
    UnknownArticle,
    UnknownRecipe,
    Component(ComponentAddingOutcome),
    NestedRecipe(NestedRecipeAddingOutcome),
}

/// Why the creation of a draft is refused, about the field of the first thing refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DraftOutcome {
    Recipe(RecipeOutcome),
    /// `name_already_used`: the new category's name is another category's, whatever the case of
    /// its letters, which the unit did not find folded; only a fault of the stores meets it.
    CategoryNameAlreadyUsed,
    /// `name_already_used`: a recipe has the name, whatever the case of its letters.
    NameAlreadyUsed,
    Line {
        index: usize,
        outcome: DraftLineOutcome,
    },
    Step {
        index: usize,
        outcome: StepOutcome,
    },
    /// `unknown_appliance`: a step gives an appliance by an identifier no appliance of the venue
    /// has.
    UnknownAppliance {
        index: usize,
    },
}

/// Writes the draft through the stores of a unit the caller runs: the recipe, recorded created,
/// then each line as a component, then each step, each recorded, in their order, each through the
/// rules of a recipe typed by hand. Gives the recipe, or the refusal of the first thing refused,
/// after which the caller undoes the unit: nothing of it is kept. The recipe is read for a change
/// before each component and each step, so that each takes the position after the one before.
/// A step is written as a step typed by hand is (`add_step_in_a_unit`): the name of its appliance
/// that matches an appliance of the venue is that appliance.
pub async fn create_from_draft_in_a_unit<S, I, A>(
    stores: &mut S,
    entries: &mut Entries,
    ingredients: &I,
    appliances: &A,
    ids: &dyn IdGenerator,
    draft: &DraftToCreate,
) -> Result<Result<Recipe, Refusal<DraftOutcome>>, <S as RecipeRepository>::Error>
where
    S: RecipeRepository + CategoryRepository<Error = <S as RecipeRepository>::Error>,
    I: Ingredients<S, Error = <S as RecipeRepository>::Error>,
    A: Appliances<S, Error = <S as RecipeRepository>::Error>,
{
    let category_id = match &draft.new_category {
        Some(defined) => match category_created_or_taken(stores, entries, defined).await? {
            Some(id) => Some(id),
            None => {
                let message = format!("a category is already named {}", defined.name().value());
                return Ok(refused(DraftOutcome::CategoryNameAlreadyUsed, message));
            }
        },
        None => draft.recipe.category_id,
    };
    // The category the draft is put in gives the recipe its icon when its name suggests none; one
    // no longer kept gives none, and the foreign key refuses the recipe as before.
    let category_icon = match category_id {
        Some(id) => stores
            .find_category_kept_from_deletion(id)
            .await?
            .map(|category| category.icon()),
        None => None,
    };
    let description = RecipeDescription {
        category_id,
        category_icon,
        ..draft.recipe.clone()
    };
    let recipe = match Recipe::define(&description) {
        Ok(recipe) => recipe,
        Err(refusal) => {
            return Ok(refused(
                DraftOutcome::Recipe(refusal.outcome),
                refusal.message,
            ));
        }
    };
    if stores.add_recipe(&recipe).await? != RecipeAddition::Added {
        let message = format!("a recipe is already named {}", recipe.name().value());
        return Ok(refused(DraftOutcome::NameAlreadyUsed, message));
    }
    entries.record_lead(recipe_created(&recipe));
    let id = recipe.id();
    for (index, line) in draft.lines.iter().enumerate() {
        let current = read_for_a_change(stores, id).await?;
        let added = match line.of {
            DraftLineOf::Article(article_id) => {
                let found = ingredients
                    .find_article_kept_from_deletion(stores, article_id)
                    .await?;
                let Some(article) = found else {
                    let message = unknown_article_message(article_id);
                    return Ok(line_refused(
                        index,
                        DraftLineOutcome::UnknownArticle,
                        message,
                    ));
                };
                current
                    .add_component(&ComponentAddition {
                        id: ids.new_id().into(),
                        article,
                        quantity: line.quantity.clone(),
                        note: line.note.clone(),
                        loss: None,
                        offer_id: None,
                        variant_id: None,
                    })
                    .map_err(|refusal| {
                        (
                            DraftLineOutcome::Component(refusal.outcome),
                            refusal.message,
                        )
                    })
            }
            DraftLineOf::Recipe(nested_id) => {
                let found = stores
                    .find_nested_recipe_kept_from_deletion(nested_id)
                    .await?;
                let Some(nested_recipe) = found else {
                    let message = unknown_recipe_message(nested_id);
                    return Ok(line_refused(
                        index,
                        DraftLineOutcome::UnknownRecipe,
                        message,
                    ));
                };
                current
                    .add_nested_recipe(&NestedRecipeAddition {
                        id: ids.new_id().into(),
                        nested_recipe,
                        quantity: line.quantity.clone(),
                        note: line.note.clone(),
                    })
                    .map_err(|refusal| {
                        (
                            DraftLineOutcome::NestedRecipe(refusal.outcome),
                            refusal.message,
                        )
                    })
            }
        };
        let component = match added {
            Ok(component) => component,
            Err((outcome, message)) => return Ok(line_refused(index, outcome, message)),
        };
        stores.add_component(id, &component).await?;
        entries.record(component_created(id, &component));
    }
    for (index, content) in draft.steps.iter().enumerate() {
        let current = read_for_a_change(stores, id).await?;
        let addition = StepAddition {
            id: ids.new_id().into(),
            content: content.clone(),
        };
        match add_step_in_a_unit(stores, entries, appliances, &current, &addition).await? {
            Ok(_) => {}
            Err(StepNotAdded::Step(refusal)) => {
                let outcome = DraftOutcome::Step {
                    index,
                    outcome: refusal.outcome,
                };
                return Ok(refused(outcome, refusal.message));
            }
            Err(StepNotAdded::UnknownAppliance(appliance_id)) => {
                let outcome = DraftOutcome::UnknownAppliance { index };
                return Ok(refused(outcome, unknown_appliance_message(appliance_id)));
            }
        }
    }
    Ok(Ok(read_for_a_change(stores, id).await?))
}

/// The identifier of the category of the station whose name, folded, is the new one's; or else of
/// the new one, placed last of the order, kept and recorded created. None when the stores refuse
/// its name all the same.
async fn category_created_or_taken<S: CategoryRepository>(
    stores: &mut S,
    entries: &mut Entries,
    defined: &Category,
) -> Result<Option<CategoryId>, S::Error> {
    let listed = stores.list_categories_for_change().await?;
    let folded = folded_for_a_search(defined.name().value());
    if let Some(existing) = listed.iter().find(|category| {
        category.name().folded() == defined.name().folded()
            || folded_for_a_search(category.name().value()) == folded
    }) {
        return Ok(Some(existing.id()));
    }
    let category = CategoryOrder::of(listed).place_last(defined);
    if stores.add_category(&category).await? != CategoryAddition::Added {
        return Ok(None);
    }
    entries.record(category_created(&category));
    Ok(Some(category.id()))
}

/// The recipe this unit kept, read for a change.
///
/// # Panics
///
/// When the unit does not read the recipe it kept: only a fault of the stores meets it.
async fn read_for_a_change<S: RecipeRepository>(
    stores: &mut S,
    id: RecipeId,
) -> Result<Recipe, S::Error> {
    let found = stores.find_recipe_for_change(id).await?;
    Ok(found.unwrap_or_else(|| panic!("The unit does not read the recipe {id} it kept.")))
}

fn refused(outcome: DraftOutcome, message: String) -> Result<Recipe, Refusal<DraftOutcome>> {
    Err(Refusal { outcome, message })
}

fn line_refused(
    index: usize,
    outcome: DraftLineOutcome,
    message: String,
) -> Result<Recipe, Refusal<DraftOutcome>> {
    refused(DraftOutcome::Line { index, outcome }, message)
}
