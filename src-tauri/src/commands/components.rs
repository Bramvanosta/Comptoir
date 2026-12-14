//! The operations of the components of a recipe: add an ingredient or a nested recipe, change and
//! remove one, each answering the JSON of the route of the TypeScript server it replaced (removed
//! in CPT-07.27) and its refusals as the typed error, with the code of the route as its kind.

use std::fmt::Display;

use comptoir_kernel::{self as kernel, Refusal, Sign, length_of, optional_note_line_of};
use comptoir_recipes::{
    self as recipes, AddComponentOutcome, AddComponentPorts, AddComponentRequest,
    AddNestedRecipeOutcome, AddNestedRecipePorts, AddNestedRecipeRequest, ChangeComponentOutcome,
    ChangeComponentPorts, ChangeComponentRequest, ComponentField, ComponentRead, Ingredients,
    LOSS_OF_A_NESTED_RECIPE, MAXIMUM_COMPONENT_NOTE_LENGTH, NudgeComponentQuantityRequest,
    OFFER_OF_A_NESTED_RECIPE, RemoveComponentOutcome, RemoveComponentPorts, RemoveComponentRequest,
    VARIANT_OF_A_NESTED_RECIPE, add_component, add_nested_recipe, change_component, judged_loss,
    judged_note, judged_quantity, nudge_component_quantity, remove_component,
};
use uuid::Uuid;

use super::input::{
    MARGIN_FOR_THE_SPACES_OF_A_NAME, quantity_refused, typed_bounded, typed_optional_number,
    typed_quantity,
};
use super::recipes::{component_of, component_on_its_page, failed};
use crate::contract::{
    Component, ComponentAddition, ComponentChange, ComponentOnItsPage, ErrorDto, Named,
    QuantityNudge, RecipeWouldContainItself, TypedQuantity, TypedRefusal, sentence_of,
};
use crate::recipes::{RecipesPorts, RecipesUnit};

/// The longest note read, a little above its longest, as a name is.
pub(super) const LONGEST_NOTE_READ: usize =
    MAXIMUM_COMPONENT_NOTE_LENGTH + MARGIN_FOR_THE_SPACES_OF_A_NAME;

/// Why an addition that gives both an article and a recipe, or neither, is refused, as the route
/// said it.
const NOT_ONE_OF_AN_INGREDIENT_AND_A_RECIPE: &str = "a component is an ingredient or a recipe: it is given `articleId` or `recipeId`, exactly one of the two";

/// Adds to the recipe `recipe_id` the ingredient or the nested recipe the addition gives, after
/// the components it has, its creation journaled with the actor of the ports, pinned on the offer
/// or asking for the variant the addition gives. The body is judged whole before the work: a loss,
/// an offer or a variant given with a recipe, then both an article and a recipe or neither, are
/// refused before the recipe, the article or the quantity is.
pub async fn add_component_inner<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    recipe_id: Uuid,
    addition: ComponentAddition,
) -> Result<Component, ErrorDto>
where
    U: RecipesUnit<E>,
    I: Ingredients<U::Stores, Error = E>,
    E: Display,
{
    Ok(component_of(
        &component_added(ports, recipe_id, addition).await?,
    ))
}

/// Adds a component as `add_component_inner` does, and answers it as the page of its recipe shows
/// it.
pub async fn add_component_on_its_page_inner<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    recipe_id: Uuid,
    addition: ComponentAddition,
) -> Result<ComponentOnItsPage, ErrorDto>
where
    U: RecipesUnit<E>,
    I: Ingredients<U::Stores, Error = E>,
    E: Display,
{
    Ok(component_on_its_page(
        &component_added(ports, recipe_id, addition).await?,
    ))
}

/// The component added, with what it is a quantity of, or why it is not.
async fn component_added<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    recipe_id: Uuid,
    addition: ComponentAddition,
) -> Result<ComponentRead, ErrorDto>
where
    U: RecipesUnit<E>,
    I: Ingredients<U::Stores, Error = E>,
    E: Display,
{
    if let Some(note) = &addition.note {
        typed_bounded("note", note, LONGEST_NOTE_READ)?;
    }
    let loss = match &addition.loss {
        Some(loss) => typed_optional_number("loss", loss)?,
        None => None,
    };
    judged_before_the_quantity(addition.note.as_deref(), loss.as_ref())?;
    let quantity = typed_quantity("quantity", &addition.quantity)?;
    let typed = Typed {
        quantity: Some(quantity.clone()),
        note: addition.note.clone(),
        loss: loss.clone(),
    };
    match (addition.article_id, addition.recipe_id) {
        (None, Some(_)) if loss.is_some() => {
            Err(ErrorDto::invalid_input("loss", LOSS_OF_A_NESTED_RECIPE))
        }
        (None, Some(_)) if addition.offer_id.is_some() => {
            Err(ErrorDto::invalid_input("offerId", OFFER_OF_A_NESTED_RECIPE))
        }
        (None, Some(_)) if addition.variant_id.is_some() => Err(ErrorDto::invalid_input(
            "variantId",
            VARIANT_OF_A_NESTED_RECIPE,
        )),
        (Some(article_id), None) => {
            let request = AddComponentRequest {
                recipe_id: recipe_id.into(),
                article_id: article_id.into(),
                quantity,
                note: addition.note,
                loss,
                offer_id: addition.offer_id.map(Into::into),
                variant_id: addition.variant_id.map(Into::into),
                actor: ports.actor.clone(),
            };
            let add_ports = AddComponentPorts {
                writes: ports.unit,
                ingredients: ports.ingredients,
                ids: ports.ids,
            };
            let added = add_component(add_ports, request).await.map_err(failed)?;
            let added = added.map_err(|refusal| {
                let message = sentence_of(&refusal.message);
                match refusal.outcome {
                    AddComponentOutcome::InvalidQuantity => {
                        typed.refused(ComponentField::Quantity, &refusal.message)
                    }
                    AddComponentOutcome::InvalidNote => {
                        typed.refused(ComponentField::Note, &refusal.message)
                    }
                    AddComponentOutcome::InvalidLoss => {
                        typed.refused(ComponentField::Loss, &refusal.message)
                    }
                    AddComponentOutcome::UnknownOffer => {
                        typed.refused(ComponentField::Offer, &refusal.message)
                    }
                    AddComponentOutcome::InvalidVariant | AddComponentOutcome::UnknownVariant => {
                        typed.refused(ComponentField::Variant, &refusal.message)
                    }
                    AddComponentOutcome::ArticleIsPackaging => {
                        ErrorDto::ArticleIsPackaging { message }
                    }
                    AddComponentOutcome::UnknownRecipe => ErrorDto::UnknownRecipe { message },
                    AddComponentOutcome::UnknownArticle => ErrorDto::UnknownArticle { message },
                }
            })?;
            Ok(ComponentRead::WithIngredient(added))
        }
        (None, Some(nested_recipe_id)) => {
            let request = AddNestedRecipeRequest {
                recipe_id: recipe_id.into(),
                nested_recipe_id: nested_recipe_id.into(),
                quantity,
                note: addition.note,
                actor: ports.actor.clone(),
            };
            let add_ports = AddNestedRecipePorts {
                writes: ports.unit,
                ids: ports.ids,
            };
            let added = add_nested_recipe(add_ports, request)
                .await
                .map_err(failed)?;
            let added = added.map_err(|refusal| {
                let message = sentence_of(&refusal.message);
                match refusal.outcome {
                    AddNestedRecipeOutcome::InvalidQuantity => {
                        typed.refused(ComponentField::Quantity, &refusal.message)
                    }
                    AddNestedRecipeOutcome::InvalidNote => {
                        typed.refused(ComponentField::Note, &refusal.message)
                    }
                    AddNestedRecipeOutcome::UnknownRecipe => ErrorDto::UnknownRecipe { message },
                    AddNestedRecipeOutcome::RecipeWouldContainItself { path } => {
                        ErrorDto::RecipeWouldContainItself {
                            message,
                            data: RecipeWouldContainItself {
                                path: path
                                    .into_iter()
                                    .map(|recipe| Named {
                                        id: recipe.id.to_string(),
                                        name: recipe.name,
                                    })
                                    .collect(),
                            },
                        }
                    }
                }
            })?;
            Ok(ComponentRead::WithNestedRecipe(added))
        }
        (Some(_), Some(_)) | (None, None) => Err(ErrorDto::invalid_input(
            "articleId",
            NOT_ONE_OF_AN_INGREDIENT_AND_A_RECIPE,
        )),
    }
}

/// Changes the fields the change gives of the component `id` of the recipe `recipe_id`, each
/// change journaled with the actor of the ports.
pub async fn change_component_inner<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    recipe_id: Uuid,
    id: Uuid,
    change: ComponentChange,
) -> Result<Component, ErrorDto>
where
    U: RecipesUnit<E>,
    I: Ingredients<U::Stores, Error = E>,
    E: Display,
{
    Ok(component_of(
        &component_changed(ports, recipe_id, id, change).await?,
    ))
}

/// Changes a component as `change_component_inner` does, and answers it as the page of its recipe
/// shows it.
pub async fn change_component_on_its_page_inner<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    recipe_id: Uuid,
    id: Uuid,
    change: ComponentChange,
) -> Result<ComponentOnItsPage, ErrorDto>
where
    U: RecipesUnit<E>,
    I: Ingredients<U::Stores, Error = E>,
    E: Display,
{
    Ok(component_on_its_page(
        &component_changed(ports, recipe_id, id, change).await?,
    ))
}

/// Moves the quantity of the component `id` of the recipe `recipe_id` one nudge down or up, of
/// the size of its value or the finest of its unit, as minus and plus ask, from the quantity it has when the step is made: two steps sent one
/// after the other make two steps. The step is journaled as a change of the quantity with the
/// actor of the ports; a nudge down that would leave nothing is refused on the quantity, as its
/// change would be. Answers the component as the page of its recipe shows it.
pub async fn nudge_component_quantity_inner<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    recipe_id: Uuid,
    id: Uuid,
    nudge: QuantityNudge,
) -> Result<ComponentOnItsPage, ErrorDto>
where
    U: RecipesUnit<E>,
    I: Ingredients<U::Stores, Error = E>,
    E: Display,
{
    let request = NudgeComponentQuantityRequest {
        recipe_id: recipe_id.into(),
        component_id: id.into(),
        nudge: match nudge {
            QuantityNudge::Down => recipes::QuantityNudge::Down,
            QuantityNudge::Up => recipes::QuantityNudge::Up,
            QuantityNudge::FineDown => recipes::QuantityNudge::FineDown,
            QuantityNudge::FineUp => recipes::QuantityNudge::FineUp,
        },
        actor: ports.actor.clone(),
    };
    let change_ports = ChangeComponentPorts {
        writes: ports.unit,
        ingredients: ports.ingredients,
    };
    let nudged = nudge_component_quantity(change_ports, request)
        .await
        .map_err(failed)?;
    let nudged = nudged.map_err(|refusal| change_refused(&Typed::default(), refusal))?;
    Ok(component_on_its_page(&nudged.component))
}

/// The component changed, with what it is a quantity of, or why it is not.
async fn component_changed<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    recipe_id: Uuid,
    id: Uuid,
    change: ComponentChange,
) -> Result<ComponentRead, ErrorDto>
where
    U: RecipesUnit<E>,
    I: Ingredients<U::Stores, Error = E>,
    E: Display,
{
    if let Some(Some(note)) = &change.note {
        typed_bounded("note", note, LONGEST_NOTE_READ)?;
    }
    let loss = match &change.loss {
        Some(Some(loss)) => Some(typed_optional_number("loss", loss)?),
        Some(None) => Some(None),
        None => None,
    };
    judged_before_the_quantity(
        change.note.as_ref().and_then(Option::as_deref),
        loss.as_ref().and_then(Option::as_ref),
    )?;
    let quantity = change
        .quantity
        .as_ref()
        .map(|quantity| typed_quantity("quantity", quantity))
        .transpose()?;
    let typed = Typed {
        quantity: quantity.clone(),
        note: change.note.clone().flatten(),
        loss: loss.clone().flatten(),
    };
    let request = ChangeComponentRequest {
        recipe_id: recipe_id.into(),
        component_id: id.into(),
        change: recipes::ComponentChange {
            quantity,
            note: change.note,
            loss,
            offer: change.offer_id.map(|offer_id| offer_id.map(Into::into)),
            variant: change
                .variant_id
                .map(|variant_id| variant_id.map(Into::into)),
            on_demand: change.on_demand,
        },
        actor: ports.actor.clone(),
    };
    let change_ports = ChangeComponentPorts {
        writes: ports.unit,
        ingredients: ports.ingredients,
    };
    let changed = change_component(change_ports, request)
        .await
        .map_err(failed)?;
    let changed = changed.map_err(|refusal| change_refused(&typed, refusal))?;
    Ok(changed.component)
}

/// A change of a component refused, as the typed error, why by what was typed.
fn change_refused(typed: &Typed, refusal: Refusal<ChangeComponentOutcome>) -> ErrorDto {
    let message = sentence_of(&refusal.message);
    match refusal.outcome {
        ChangeComponentOutcome::InvalidQuantity => {
            typed.refused(ComponentField::Quantity, &refusal.message)
        }
        ChangeComponentOutcome::InvalidNote => {
            typed.refused(ComponentField::Note, &refusal.message)
        }
        ChangeComponentOutcome::InvalidLoss => {
            typed.refused(ComponentField::Loss, &refusal.message)
        }
        ChangeComponentOutcome::InvalidOffer | ChangeComponentOutcome::UnknownOffer => {
            typed.refused(ComponentField::Offer, &refusal.message)
        }
        ChangeComponentOutcome::InvalidVariant | ChangeComponentOutcome::UnknownVariant => {
            typed.refused(ComponentField::Variant, &refusal.message)
        }
        ChangeComponentOutcome::UnknownRecipe => ErrorDto::UnknownRecipe { message },
        ChangeComponentOutcome::UnknownComponent => ErrorDto::UnknownComponent { message },
    }
}

/// Removes the component `id` of the recipe `recipe_id`, its deletion journaled with the actor of
/// the ports; the other components keep their order.
pub async fn remove_component_inner<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    recipe_id: Uuid,
    id: Uuid,
) -> Result<(), ErrorDto>
where
    U: RecipesUnit<E>,
    E: Display,
{
    let request = RemoveComponentRequest {
        recipe_id: recipe_id.into(),
        component_id: id.into(),
        actor: ports.actor.clone(),
    };
    let removed = remove_component(RemoveComponentPorts { writes: ports.unit }, request)
        .await
        .map_err(failed)?;
    removed.map_err(component_not_removed)
}

/// The refusal of the removal of a component as the typed error.
pub(super) fn component_not_removed(refusal: Refusal<RemoveComponentOutcome>) -> ErrorDto {
    let message = sentence_of(&refusal.message);
    match refusal.outcome {
        RemoveComponentOutcome::UnknownRecipe => ErrorDto::UnknownRecipe { message },
        RemoveComponentOutcome::UnknownComponent => ErrorDto::UnknownComponent { message },
    }
}

/// Judges the quantity a person typed for a component before anything is written for it, as an
/// addition judges it: read as a number typed is read, and above zero. What the adder asks before it
/// creates the ingredient of a name typed, so that nothing is created for a quantity no component
/// takes.
pub fn check_component_quantity_inner(quantity: TypedQuantity) -> Result<(), ErrorDto> {
    let quantity = typed_quantity("quantity", &quantity)?;
    judged_quantity(&quantity)
        .map_err(|refusal| quantity_refused("quantity", &quantity, &refusal.message))
}

/// Judges the note, then the loss, a person typed before the quantity beside them is read, in the
/// order of the fields of a line, so that a line is refused on its first field.
fn judged_before_the_quantity(
    note: Option<&str>,
    loss: Option<&kernel::Ratio>,
) -> Result<(), ErrorDto> {
    let typed = Typed {
        quantity: None,
        note: note.map(str::to_string),
        loss: loss.cloned(),
    };
    judged_note(note).map_err(|refusal| typed.refused(ComponentField::Note, &refusal.message))?;
    if let Some(loss) = loss {
        judged_loss(loss)
            .map_err(|refusal| typed.refused(ComponentField::Loss, &refusal.message))?;
    }
    Ok(())
}

/// The percentage a loss stays below.
const A_HUNDRED: i32 = 100;

/// What a person typed of a component, by which a refusal of the domain says why it refused: its
/// quantity read, its note and its loss read, each when it was given.
#[derive(Default)]
struct Typed {
    quantity: Option<kernel::Quantity>,
    note: Option<String>,
    loss: Option<kernel::Ratio>,
}

impl Typed {
    /// The refusal of the field the domain refused with its message, and why: the quantity not above
    /// zero, the note longer than a note is or holding what a note never holds, the loss below zero
    /// or not below a hundred; without a reason when nothing typed is why (a quantity nudged, a
    /// loss given to a nested recipe).
    fn refused(&self, field: ComponentField, message: &str) -> ErrorDto {
        match field {
            ComponentField::Quantity => match &self.quantity {
                Some(quantity) => quantity_refused("quantity", quantity, message),
                None => ErrorDto::invalid_input("quantity", message),
            },
            ComponentField::Note => {
                let note = self.note.as_deref().unwrap_or_default();
                let reason = match optional_note_line_of(Some(note), usize::MAX) {
                    Ok(Some(line)) if length_of(&line) > MAXIMUM_COMPONENT_NOTE_LENGTH => {
                        TypedRefusal::TooLong
                    }
                    _ => TypedRefusal::NotOneLine,
                };
                ErrorDto::refused_as_typed("note", reason, message)
            }
            ComponentField::Loss => match &self.loss {
                Some(loss) if loss.sign() == Sign::Negative => {
                    ErrorDto::refused_as_typed("loss", TypedRefusal::BelowZero, message)
                }
                Some(loss) if loss.compare(&kernel::Ratio::from(A_HUNDRED)) != Sign::Negative => {
                    ErrorDto::refused_as_typed("loss", TypedRefusal::NotBelowAHundred, message)
                }
                _ => ErrorDto::invalid_input("loss", message),
            },
            ComponentField::Offer => ErrorDto::invalid_input("offerId", message),
            ComponentField::Variant => ErrorDto::invalid_input("variantId", message),
            // No refusal is about it: a flag is never refused.
            ComponentField::OnDemand => ErrorDto::invalid_input("onDemand", message),
        }
    }
}

/// The Tauri commands of the components, each its operation on the Recipes of the application,
/// the actor of each write the one Recipes is composed with.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{
        ComponentAddition, ComponentChange, ComponentOnItsPage, ErrorDto, QuantityNudge,
        TypedQuantity,
    };
    use crate::recipes::Recipes;

    /// Judges the quantity typed for a component before the ingredient of a name typed is created
    /// for it, and answers nothing when a component takes it.
    #[tauri::command]
    #[specta::specta]
    pub async fn check_component_quantity(quantity: TypedQuantity) -> Result<(), ErrorDto> {
        super::check_component_quantity_inner(quantity)
    }

    /// Adds an ingredient or a nested recipe to a recipe, after its components, and answers it as
    /// the page of the recipe shows it.
    #[tauri::command]
    #[specta::specta]
    pub async fn add_component(
        recipes: State<'_, Recipes>,
        recipe_id: Uuid,
        addition: ComponentAddition,
    ) -> Result<ComponentOnItsPage, ErrorDto> {
        super::add_component_on_its_page_inner(&recipes.ports(), recipe_id, addition).await
    }

    /// Changes the fields given of a component of a recipe, and answers it as the page of the
    /// recipe shows it.
    #[tauri::command]
    #[specta::specta]
    pub async fn change_component(
        recipes: State<'_, Recipes>,
        recipe_id: Uuid,
        id: Uuid,
        change: ComponentChange,
    ) -> Result<ComponentOnItsPage, ErrorDto> {
        super::change_component_on_its_page_inner(&recipes.ports(), recipe_id, id, change).await
    }

    /// Moves the quantity of a component of a recipe one nudge of its unit down or up, and answers
    /// it as the page of the recipe shows it.
    #[tauri::command]
    #[specta::specta]
    pub async fn nudge_component_quantity(
        recipes: State<'_, Recipes>,
        recipe_id: Uuid,
        id: Uuid,
        nudge: QuantityNudge,
    ) -> Result<ComponentOnItsPage, ErrorDto> {
        super::nudge_component_quantity_inner(&recipes.ports(), recipe_id, id, nudge).await
    }

    /// Removes a component of a recipe.
    #[tauri::command]
    #[specta::specta]
    pub async fn remove_component(
        recipes: State<'_, Recipes>,
        recipe_id: Uuid,
        id: Uuid,
    ) -> Result<(), ErrorDto> {
        super::remove_component_inner(&recipes.ports(), recipe_id, id).await
    }
}
