//! The operations of the recipes: list, read, read expanded, tell what uses one, create, change,
//! duplicate and delete one, each answering the JSON of the route of the TypeScript server it
//! replaced (removed in CPT-07.27) and its refusals as the typed error, with the code of the route
//! as its kind.

use std::fmt::Display;

use comptoir_journal::WriteFailure;
use comptoir_kernel::{
    self as kernel, Dimension, Refusal, Sign, length_of, listed_in_french, optional_line_of,
    shown_number, shown_quantity, shown_quantity_value, shown_unit, shown_with_its_noun,
};
use comptoir_recipes::{
    self as recipes, Appliance, ChangeRecipeOutcome, ChangeRecipePorts, ChangeRecipeRequest,
    ComponentRead, ComponentWithIngredient, ComponentWithNestedRecipe, CreateRecipeOutcome,
    CreateRecipePorts, CreateRecipeRequest, DeleteRecipeOutcome, DeleteRecipePorts,
    DeleteRecipeRequest, DuplicateRecipeOutcome, DuplicateRecipePorts, DuplicateRecipeRequest,
    ExpandedComponent as ExpandedRead, IngredientReading, MAXIMUM_YIELD_NOUN_LENGTH, NamedChannel,
    NamedRecipe, ReadRecipeOutcome, ReadRecipePorts, RecipeAndWhatItHoldsReading, RecipeField,
    RecipeSales, RecipeWithComponents, Yield, YieldDescription, change_recipe, create_recipe,
    delete_recipe, duplicate_recipe, judged_recipe_name, list_recipes, read_expanded_recipe,
    read_recipe, read_recipe_uses, step_totals_of,
};
use uuid::Uuid;

use super::articles::changed_weight;
use super::input::{
    LONGEST_NAME_READ, MARGIN_FOR_THE_SPACES_OF_A_NAME, name_refused, quantity_refused,
    typed_bounded, typed_quantity,
};
use super::steps::{step_totals_shown, steps_on_its_page};
use crate::contract::{
    ApplianceTime, ArticleType, ChannelsNamed, Component, ComponentOnItsPage, ErrorDto,
    ExpandedComponent, ExpandedRecipe, ExpandedRecipeComponent, Ingredient, IngredientComponent,
    IngredientKind, IngredientOnItsPage, ListedRecipe, Named, NestedRecipe, NestedRecipeOnItsPage,
    Quantity, QuantityOfALine, Ratio, Recipe, RecipeAmongExpanded, RecipeById, RecipeChange,
    RecipeComponent, RecipeCreation, RecipeKind, RecipeNameAlreadyUsed, RecipeOnItsPage, RecipeUse,
    RecipeUses, Recipes, ShownWeight, Step, StepTotals, TypedRefusal, UsesAsAComponent,
    sentence_of,
};
use crate::recipes::{RecipesPorts, RecipesUnit};

/// The longest noun of a piece of a yield read, a little above its longest, as a name is.
pub(super) const LONGEST_YIELD_NOUN_READ: usize =
    MAXIMUM_YIELD_NOUN_LENGTH + MARGIN_FOR_THE_SPACES_OF_A_NAME;

/// The field of the weight of a piece after baking, as a refusal names it.
const PIECE_WEIGHT_AFTER_BAKING: &str = "pieceWeightAfterBaking";

/// Why a change that gives the noun of a piece without its yield is refused, as the route said it.
const NOUN_WITHOUT_ITS_YIELD: &str = "the noun of a piece of a yield is given with the yield: a yield is given whole, in `yield` and `yieldNoun`";

/// Every recipe with its name, its yield and its category, without its components, sorted by its
/// name whatever the case of its letters.
pub async fn list_recipes_inner<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
) -> Result<Recipes, ErrorDto>
where
    U: RecipesUnit<E>,
    E: Display,
{
    let listed = list_recipes(ports.unit).await.map_err(ErrorDto::database)?;
    Ok(Recipes {
        recipes: listed.iter().map(listed_recipe_of).collect(),
    })
}

/// The recipe that has the identifier, with its components in their order, each with its
/// ingredient or the recipe it nests, and its steps in their order with their totals.
pub async fn read_recipe_inner<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    id: Uuid,
) -> Result<Recipe, ErrorDto>
where
    U: RecipesUnit<E>,
    S: RecipeAndWhatItHoldsReading<Error = E>,
    E: Display,
{
    let read = read_recipe(&ports.recipe_reading, id.into())
        .await
        .map_err(ErrorDto::database)?;
    read.map(|recipe| recipe_of(&recipe)).map_err(unknown_read)
}

/// The recipe that has the identifier as its page shows it: its yield and its batch written, and
/// each component with its quantity written and whether minus can take a nudge from it.
pub async fn read_recipe_on_its_page_inner<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    id: Uuid,
) -> Result<RecipeOnItsPage, ErrorDto>
where
    U: RecipesUnit<E>,
    S: RecipeAndWhatItHoldsReading<Error = E>,
    E: Display,
{
    let read = read_recipe(&ports.recipe_reading, id.into())
        .await
        .map_err(ErrorDto::database)?;
    read.map(|recipe| recipe_on_its_page(&recipe))
        .map_err(unknown_read)
}

/// The recipe that has the identifier, expanded: it and every recipe it contains, each once with
/// its own components, a nested recipe by its identifier.
pub async fn read_expanded_recipe_inner<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    id: Uuid,
) -> Result<ExpandedRecipe, ErrorDto>
where
    U: RecipesUnit<E>,
    R: IngredientReading<Error = E>,
    E: Display,
{
    let read_ports = ReadRecipePorts {
        recipes: ports.unit,
        ingredients: &ports.ingredient_reading,
        // A read expanded carries no step: it reads no appliance.
        appliances: &(),
    };
    let read = read_expanded_recipe(read_ports, id.into())
        .await
        .map_err(ErrorDto::database)?;
    let expanded = read.map_err(unknown_read)?;
    Ok(ExpandedRecipe {
        recipe: expanded.recipe_id.to_string(),
        recipes: expanded
            .recipes
            .iter()
            .map(|recipe| RecipeAmongExpanded {
                id: recipe.id.to_string(),
                name: recipe.name.value().to_string(),
                r#yield: Quantity::of(recipe.r#yield.quantity()),
                yield_noun: recipe.r#yield.noun().map(str::to_string),
                components: recipe
                    .components
                    .iter()
                    .map(expanded_component_of)
                    .collect(),
            })
            .collect(),
    })
}

/// What uses the recipe that has the identifier: the recipes that hold it as a component,
/// directly, each once, in the order of their names.
pub async fn read_recipe_uses_inner<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    id: Uuid,
) -> Result<RecipeUses, ErrorDto>
where
    U: RecipesUnit<E>,
    E: Display,
{
    let read = read_recipe_uses(ports.unit, id.into())
        .await
        .map_err(ErrorDto::database)?;
    read.map(|uses| uses_of(&uses)).map_err(unknown_read)
}

/// Creates a recipe without a component, its creation journaled with the actor of the ports.
pub async fn create_recipe_inner<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    creation: RecipeCreation,
) -> Result<Recipe, ErrorDto>
where
    U: RecipesUnit<E>,
    E: Display,
{
    typed_bounded("name", &creation.name, LONGEST_NAME_READ)?;
    name_judged(&creation.name)?;
    let quantity = typed_quantity("yield", &creation.r#yield)?;
    if let Some(noun) = &creation.yield_noun {
        typed_bounded("yieldNoun", noun, LONGEST_YIELD_NOUN_READ)?;
    }
    let typed = Typed {
        name: Some(creation.name.clone()),
        quantity: Some(quantity.clone()),
        noun: creation.yield_noun.clone(),
        weight: None,
    };
    let request = CreateRecipeRequest {
        name: creation.name,
        r#yield: YieldDescription {
            quantity,
            noun: creation.yield_noun,
        },
        category_id: creation.category_id.map(Into::into),
        icon: creation.icon,
        actor: ports.actor.clone(),
    };
    let create_ports = CreateRecipePorts {
        recipes: ports.unit,
        writes: ports.unit,
        ids: ports.ids,
    };
    let created = create_recipe(create_ports, request).await.map_err(failed)?;
    let recipe = created.map_err(|refusal| {
        let message = sentence_of(&refusal.message);
        match refusal.outcome {
            CreateRecipeOutcome::InvalidName => typed.refused(RecipeField::Name, &refusal.message),
            CreateRecipeOutcome::InvalidYield => {
                typed.refused(RecipeField::Yield, &refusal.message)
            }
            CreateRecipeOutcome::InvalidYieldNoun => {
                typed.refused(RecipeField::YieldNoun, &refusal.message)
            }
            CreateRecipeOutcome::InvalidIcon => typed.refused(RecipeField::Icon, &refusal.message),
            CreateRecipeOutcome::UnknownCategory => ErrorDto::UnknownCategory { message },
            CreateRecipeOutcome::NameAlreadyUsed { existing } => {
                name_already_used(message, existing.as_deref())
            }
        }
    })?;
    // A recipe created has no component: nothing is read of Purchasing.
    Ok(recipe_of(&RecipeWithComponents {
        id: recipe.id(),
        name: recipe.name().clone(),
        r#yield: recipe.r#yield().clone(),
        category_id: recipe.category_id(),
        icon: recipe.icon(),
        piece_weight_after_baking: None,
        without_nutrition_values: false,
        components: Vec::new(),
        steps: recipe.steps().to_vec(),
        appliances: Vec::new(),
    }))
}

/// Changes the fields the change gives of the recipe that has the identifier, each change
/// journaled with the actor of the ports, then reads the recipe as `read_recipe_inner` reads it.
pub async fn change_recipe_inner<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    id: Uuid,
    change: RecipeChange,
) -> Result<Recipe, ErrorDto>
where
    U: RecipesUnit<E>,
    C: RecipeSales<U::Stores, Error = E>,
    S: RecipeAndWhatItHoldsReading<Error = E>,
    E: Display,
{
    recipe_changed(ports, id, change).await?;
    // The change answers the recipe without the names of its ingredients: it is read again.
    read_recipe_inner(ports, id).await
}

/// Changes the fields the change gives of the recipe that has the identifier as
/// `change_recipe_inner` does, then reads it as its page shows it.
pub async fn change_recipe_on_its_page_inner<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    id: Uuid,
    change: RecipeChange,
) -> Result<RecipeOnItsPage, ErrorDto>
where
    U: RecipesUnit<E>,
    C: RecipeSales<U::Stores, Error = E>,
    S: RecipeAndWhatItHoldsReading<Error = E>,
    E: Display,
{
    recipe_changed(ports, id, change).await?;
    read_recipe_on_its_page_inner(ports, id).await
}

/// Judges the change whole, then changes the recipe, or answers why not.
async fn recipe_changed<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    id: Uuid,
    change: RecipeChange,
) -> Result<(), ErrorDto>
where
    U: RecipesUnit<E>,
    C: RecipeSales<U::Stores, Error = E>,
    E: Display,
{
    if let Some(name) = &change.name {
        typed_bounded("name", name, LONGEST_NAME_READ)?;
        name_judged(name)?;
    }
    let quantity = change
        .r#yield
        .as_ref()
        .map(|quantity| typed_quantity("yield", quantity))
        .transpose()?;
    if let Some(Some(noun)) = &change.yield_noun {
        typed_bounded("yieldNoun", noun, LONGEST_YIELD_NOUN_READ)?;
    }
    if quantity.is_none() && change.yield_noun.is_some() {
        return Err(ErrorDto::invalid_input("yieldNoun", NOUN_WITHOUT_ITS_YIELD));
    }
    let piece_weight_after_baking =
        changed_weight(PIECE_WEIGHT_AFTER_BAKING, change.piece_weight_after_baking)?;
    let typed = Typed {
        name: change.name.clone(),
        quantity: quantity.clone(),
        noun: change.yield_noun.clone().flatten(),
        weight: piece_weight_after_baking.clone().flatten(),
    };
    let request = ChangeRecipeRequest {
        id: id.into(),
        change: recipes::RecipeChange {
            name: change.name,
            r#yield: quantity.map(|quantity| YieldDescription {
                quantity,
                noun: change.yield_noun.flatten(),
            }),
            category_id: change
                .category_id
                .map(|category_id| category_id.map(Into::into)),
            icon: change.icon,
            piece_weight_after_baking,
            without_nutrition_values: change.without_nutrition_values,
        },
        actor: ports.actor.clone(),
    };
    let change_ports = ChangeRecipePorts {
        recipes: ports.unit,
        writes: ports.unit,
        sales: ports.sales,
    };
    let changed = change_recipe(change_ports, request).await.map_err(failed)?;
    changed.map_err(|refusal| {
        let message = sentence_of(&refusal.message);
        match refusal.outcome {
            ChangeRecipeOutcome::InvalidName => typed.refused(RecipeField::Name, &refusal.message),
            ChangeRecipeOutcome::InvalidYield => {
                typed.refused(RecipeField::Yield, &refusal.message)
            }
            ChangeRecipeOutcome::InvalidYieldNoun => {
                typed.refused(RecipeField::YieldNoun, &refusal.message)
            }
            ChangeRecipeOutcome::InvalidIcon => typed.refused(RecipeField::Icon, &refusal.message),
            ChangeRecipeOutcome::InvalidWeight | ChangeRecipeOutcome::NotInPieces => {
                typed.refused(RecipeField::PieceWeightAfterBaking, &refusal.message)
            }
            ChangeRecipeOutcome::NameAlreadyUsed { existing } => {
                name_already_used(message, existing.as_deref())
            }
            ChangeRecipeOutcome::RecipeUsedAsAComponent { uses } => {
                ErrorDto::RecipeUsedAsAComponent {
                    message,
                    data: {
                        let RecipeUses { uses, uses_shown } = uses_of(&uses);
                        UsesAsAComponent { uses, uses_shown }
                    },
                }
            }
            ChangeRecipeOutcome::RecipeSold { channels } => ErrorDto::RecipeSold {
                message,
                data: channels_named(&channels),
            },
            ChangeRecipeOutcome::UnknownRecipe => ErrorDto::UnknownRecipe { message },
            ChangeRecipeOutcome::UnknownCategory => ErrorDto::UnknownCategory { message },
        }
    })?;
    Ok(())
}

/// Makes a copy of the recipe that has the identifier, with its category, its yield, its
/// components and its steps, sold wherever the original is at the same prices, with the same VAT
/// rates of its own and the same packaging (Q-1107), each creation journaled with the actor of the
/// ports, then reads the copy as `read_recipe_inner` reads it. Sales not copied are a failure of
/// the stores, as only a store kept corrupted meets them: the operation keeps its refusals.
pub async fn duplicate_recipe_inner<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    id: Uuid,
) -> Result<Recipe, ErrorDto>
where
    U: RecipesUnit<E>,
    S: RecipeAndWhatItHoldsReading<Error = E>,
    C: RecipeSales<U::Stores, Error = E>,
    E: Display,
{
    let request = DuplicateRecipeRequest {
        id: id.into(),
        actor: ports.actor.clone(),
    };
    let duplicate_ports = DuplicateRecipePorts {
        writes: ports.unit,
        sales: ports.sales,
        ids: ports.ids,
    };
    let duplicated = duplicate_recipe(duplicate_ports, request)
        .await
        .map_err(failed)?;
    let copy = duplicated.map_err(|refusal| match refusal.outcome {
        DuplicateRecipeOutcome::UnknownRecipe => ErrorDto::UnknownRecipe {
            message: sentence_of(&refusal.message),
        },
        DuplicateRecipeOutcome::SalesNotCopied => ErrorDto::database(&refusal.message),
    })?;
    // The copy is answered with the names of its ingredients: it is read as a recipe is read.
    read_recipe_inner(ports, copy.id().into()).await
}

/// Deletes the recipe that has the identifier when no other holds it, with its components and its
/// steps, each deletion journaled with the actor of the ports.
pub async fn delete_recipe_inner<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    id: Uuid,
) -> Result<(), ErrorDto>
where
    U: RecipesUnit<E>,
    C: RecipeSales<U::Stores, Error = E>,
    E: Display,
{
    let request = DeleteRecipeRequest {
        id: id.into(),
        actor: ports.actor.clone(),
    };
    let delete_ports = DeleteRecipePorts {
        writes: ports.unit,
        sales: ports.sales,
    };
    let deleted = delete_recipe(delete_ports, request).await.map_err(failed)?;
    deleted.map_err(recipe_not_deleted)
}

/// The refusal of the deletion of a recipe as the typed error.
pub(super) fn recipe_not_deleted(
    refusal: comptoir_kernel::Refusal<DeleteRecipeOutcome>,
) -> ErrorDto {
    let message = sentence_of(&refusal.message);
    match refusal.outcome {
        DeleteRecipeOutcome::UnknownRecipe => ErrorDto::UnknownRecipe { message },
        DeleteRecipeOutcome::RecipeInUse { uses } => ErrorDto::RecipeInUse {
            message,
            data: uses_of(&uses),
        },
        DeleteRecipeOutcome::RecipeSold { channels } => ErrorDto::RecipeSold {
            message,
            data: channels_named(&channels),
        },
    }
}

/// The channels a refusal of a recipe sold names, in the order the refusal gives them: each once,
/// in the order of their names.
fn channels_named(channels: &[NamedChannel]) -> ChannelsNamed {
    ChannelsNamed::of(
        channels
            .iter()
            .map(|channel| (channel.id.to_string(), channel.name.as_str())),
    )
}

/// The failure of a unit, which the database's message says.
pub(super) fn failed<E: Display>(failure: WriteFailure<E>) -> ErrorDto {
    ErrorDto::database(failure)
}

pub(super) fn unknown_read(refusal: Refusal<ReadRecipeOutcome>) -> ErrorDto {
    match refusal.outcome {
        ReadRecipeOutcome::UnknownRecipe => ErrorDto::UnknownRecipe {
            message: sentence_of(&refusal.message),
        },
    }
}

/// What a person typed of a recipe, by which a refusal of the domain says why it refused: its
/// name, its yield read, and the noun of a piece, each when it was given.
/// Judges the name a person typed before the yield beside it is read, in the order of the fields
/// of the form, so that a form is refused on its first field.
pub(super) fn name_judged(name: &str) -> Result<(), ErrorDto> {
    judged_recipe_name(name)
        .map(|_| ())
        .map_err(|refusal| name_refused("name", name, &refusal.message))
}

struct Typed {
    name: Option<String>,
    quantity: Option<kernel::Quantity>,
    noun: Option<String>,
    weight: Option<kernel::Quantity>,
}

impl Typed {
    /// The refusal of the field the domain refused with its message, and why: the name as a name is
    /// refused, the yield not above zero, the noun as `noun_refused` says it, the weight of a piece
    /// after baking not a mass or not above zero, or given for a yield that is not in pieces.
    fn refused(&self, field: RecipeField, message: &str) -> ErrorDto {
        match field {
            RecipeField::Name => {
                name_refused("name", self.name.as_deref().unwrap_or_default(), message)
            }
            RecipeField::Yield => match &self.quantity {
                Some(quantity) => quantity_refused("yield", quantity, message),
                None => ErrorDto::invalid_input("yield", message),
            },
            RecipeField::YieldNoun => noun_refused(self.noun.as_deref(), message),
            RecipeField::CategoryId => ErrorDto::invalid_input("categoryId", message),
            RecipeField::Icon => ErrorDto::invalid_input("icon", message),
            RecipeField::PieceWeightAfterBaking => {
                let reason = match &self.weight {
                    Some(weight) if weight.dimension() != Dimension::Mass => {
                        Some(TypedRefusal::NotAMass)
                    }
                    Some(weight) if weight.value().sign() != Sign::Positive => {
                        Some(TypedRefusal::NotAboveZero)
                    }
                    _ => None,
                };
                match reason {
                    Some(reason) => {
                        ErrorDto::refused_as_typed(PIECE_WEIGHT_AFTER_BAKING, reason, message)
                    }
                    None => ErrorDto::invalid_input(PIECE_WEIGHT_AFTER_BAKING, message),
                }
            }
            RecipeField::WithoutNutritionValues => {
                ErrorDto::invalid_input("withoutNutritionValues", message)
            }
        }
    }
}

/// The refusal of the noun of a piece the domain refused with its message, and why: missing, empty
/// once trimmed, for a yield in pieces, longer than a noun is, or holding what a line never holds;
/// without a reason when it was given for a yield that is not in pieces, which no text typed
/// changes.
pub(super) fn noun_refused(typed: Option<&str>, message: &str) -> ErrorDto {
    let reason = match optional_line_of(Some(typed.unwrap_or_default()), usize::MAX) {
        Ok(None) => Some(TypedRefusal::Empty),
        Ok(Some(line)) if length_of(&line) > MAXIMUM_YIELD_NOUN_LENGTH => {
            Some(TypedRefusal::TooLong)
        }
        Ok(Some(_)) => None,
        Err(_) => Some(TypedRefusal::NotOneLine),
    };
    match reason {
        Some(reason) => ErrorDto::refused_as_typed("yieldNoun", reason, message),
        None => ErrorDto::invalid_input("yieldNoun", message),
    }
}

pub(super) fn name_already_used(
    message: String,
    existing: Option<&recipes::ListedRecipe>,
) -> ErrorDto {
    ErrorDto::RecipeNameAlreadyUsed {
        message,
        data: RecipeNameAlreadyUsed {
            recipe: existing.map(|recipe| Named {
                id: recipe.id.to_string(),
                name: recipe.name.value().to_string(),
            }),
        },
    }
}

/// The recipes that use one, as the routes named them: by their names.
pub(super) fn uses_of(uses: &[NamedRecipe]) -> RecipeUses {
    RecipeUses {
        uses: uses
            .iter()
            .map(|recipe| RecipeUse {
                kind: RecipeKind::Recipe,
                name: recipe.name.clone(),
            })
            .collect(),
        uses_shown: listed_in_french(&uses.iter().map(|recipe| &recipe.name).collect::<Vec<_>>()),
    }
}

/// A recipe as it is listed.
pub(super) fn listed_recipe_of(recipe: &recipes::ListedRecipe) -> ListedRecipe {
    ListedRecipe {
        id: recipe.id.to_string(),
        name: recipe.name.value().to_string(),
        r#yield: Quantity::of(recipe.r#yield.quantity()),
        yield_noun: recipe.r#yield.noun().map(str::to_string),
        category_id: recipe.category_id.map(|id| id.to_string()),
        icon: recipe.icon.name().to_string(),
    }
}

/// A recipe as the routes answered it, with its components, its steps and their totals.
fn recipe_of(recipe: &RecipeWithComponents) -> Recipe {
    Recipe {
        id: recipe.id.to_string(),
        name: recipe.name.value().to_string(),
        r#yield: Quantity::of(recipe.r#yield.quantity()),
        yield_noun: recipe.r#yield.noun().map(str::to_string),
        category_id: recipe.category_id.map(|id| id.to_string()),
        icon: recipe.icon.name().to_string(),
        piece_weight_after_baking: recipe.piece_weight_after_baking.as_ref().map(Quantity::of),
        without_nutrition_values: recipe.without_nutrition_values,
        components: recipe.components.iter().map(component_of).collect(),
        steps: recipe
            .steps
            .iter()
            .map(|step| step_of(step, &recipe.appliances))
            .collect(),
        step_totals: step_totals(&recipe.steps, &recipe.appliances),
    }
}

/// The batch of a recipe, its yield: in pieces with the noun of a piece (`12 pièces`, `8 parts`),
/// otherwise with the word of its unit (`1,2 kg`).
pub(super) fn batch_shown(r#yield: &Yield) -> String {
    let quantity = r#yield.quantity();
    match r#yield.noun() {
        Some(noun) => shown_with_its_noun(quantity.value(), noun),
        None => shown_quantity(quantity),
    }
}

/// The batch of a recipe as its page and its sheet say it: its yield, then what a piece weighs
/// after baking once it is weighed (`12 pièces de 100 g`).
pub(super) fn batch_with_its_weight_shown(
    r#yield: &Yield,
    piece_weight_after_baking: Option<&kernel::Quantity>,
) -> String {
    let batch = batch_shown(r#yield);
    match piece_weight_after_baking {
        Some(weight) => format!("{batch} de {}", shown_quantity(weight)),
        None => batch,
    }
}

/// A recipe as its page shows it.
fn recipe_on_its_page(recipe: &RecipeWithComponents) -> RecipeOnItsPage {
    let quantity = recipe.r#yield.quantity();
    RecipeOnItsPage {
        id: recipe.id.to_string(),
        name: recipe.name.value().to_string(),
        yield_value: shown_quantity_value(quantity.value()),
        yield_unit: quantity.unit().into(),
        yield_noun: recipe.r#yield.noun().map(str::to_string),
        batch_shown: batch_with_its_weight_shown(
            &recipe.r#yield,
            recipe.piece_weight_after_baking.as_ref(),
        ),
        piece_weight_after_baking: recipe.piece_weight_after_baking.as_ref().map(|weight| {
            ShownWeight {
                value: shown_quantity_value(weight.value()),
                unit: weight.unit().into(),
            }
        }),
        without_nutrition_values: recipe.without_nutrition_values,
        category_id: recipe.category_id.map(|id| id.to_string()),
        icon: recipe.icon.name().to_string(),
        components_shown: shown_number(
            u64::try_from(recipe.components.len()).expect("a count fits a u64"),
        ),
        components: recipe
            .components
            .iter()
            .map(component_on_its_page)
            .collect(),
        steps: steps_on_its_page(&recipe.steps, &recipe.appliances),
        step_totals: step_totals_shown(&recipe.steps, &recipe.appliances),
    }
}

/// The quantity of a component as the line of its recipe shows it.
pub(super) fn quantity_of_a_line(quantity: &comptoir_kernel::Quantity) -> QuantityOfALine {
    QuantityOfALine {
        value: shown_quantity_value(quantity.value()),
        unit: quantity.unit().into(),
        unit_shown: shown_unit(quantity).to_string(),
    }
}

/// A component read with what it is a quantity of, as the page of its recipe shows it.
pub(super) fn component_on_its_page(read: &ComponentRead) -> ComponentOnItsPage {
    match read {
        ComponentRead::WithIngredient(ComponentWithIngredient {
            component,
            ingredient,
        }) => ComponentOnItsPage::Ingredient(IngredientOnItsPage {
            id: component.id().to_string(),
            kind: IngredientKind::Ingredient,
            ingredient: Ingredient {
                id: ingredient.id.to_string(),
                name: ingredient.name.clone(),
                unit: ingredient.unit.into(),
                icon: ingredient.icon.as_str().to_string(),
            },
            article_type: article_type_of(ingredient.r#type),
            quantity: quantity_of_a_line(component.quantity()),
            can_nudge_down: component.can_nudge_down(),
            note: component.note().map(str::to_string),
            loss_value: component
                .loss()
                .map(|loss| shown_quantity_value(loss.percentage())),
            offer_id: component.offer_id().map(|id| id.to_string()),
            // The component keeps its variant from deletion: it is among those of its article.
            variant: component.variant_id().map(|id| Named {
                id: id.to_string(),
                name: ingredient
                    .variant_name(id)
                    .map(str::to_string)
                    .unwrap_or_default(),
            }),
            on_demand_shown: on_demand_shown(component),
        }),
        ComponentRead::WithNestedRecipe(ComponentWithNestedRecipe {
            component,
            nested_recipe,
        }) => ComponentOnItsPage::Recipe(NestedRecipeOnItsPage {
            id: component.id().to_string(),
            kind: RecipeKind::Recipe,
            recipe: NestedRecipe {
                id: nested_recipe.id.to_string(),
                name: nested_recipe.name.value().to_string(),
                r#yield: Quantity::of(nested_recipe.r#yield.quantity()),
                yield_noun: nested_recipe.r#yield.noun().map(str::to_string),
                icon: nested_recipe.icon.name().to_string(),
            },
            category_id: nested_recipe.category_id.map(|id| id.to_string()),
            quantity: quantity_of_a_line(component.quantity()),
            can_nudge_down: component.can_nudge_down(),
            note: component.note().map(str::to_string),
            on_demand_shown: on_demand_shown(component),
        }),
    }
}

/// What the line of a component offered on demand says of it, after what it is: its own cost is
/// shown, and it counts in no cost of the recipe.
const ON_DEMAND_SHOWN: &str = "sur demande, hors co\u{FB}t";

/// What the line of a component says of it when it is offered on demand, none when it counts in
/// the cost.
fn on_demand_shown(component: &recipes::Component) -> Option<String> {
    component
        .is_on_demand()
        .then(|| ON_DEMAND_SHOWN.to_string())
}

/// The type of an article as a line of a recipe says it.
pub(super) fn article_type_of(article_type: recipes::ArticleType) -> ArticleType {
    match article_type {
        recipes::ArticleType::Ingredient => ArticleType::Ingredient,
        recipes::ArticleType::Packaging => ArticleType::Packaging,
        recipes::ArticleType::ResoldAsItIs => ArticleType::ResoldAsItIs,
    }
}

/// A component read with what it is a quantity of, as the routes answered it.
pub(super) fn component_of(read: &ComponentRead) -> Component {
    match read {
        ComponentRead::WithIngredient(read) => Component::Ingredient(ingredient_component_of(read)),
        ComponentRead::WithNestedRecipe(read) => Component::Recipe(nested_component_of(read)),
    }
}

/// A component that is an ingredient, with its ingredient and its loss.
pub(super) fn ingredient_component_of(read: &ComponentWithIngredient) -> IngredientComponent {
    let ComponentWithIngredient {
        component,
        ingredient,
    } = read;
    IngredientComponent {
        id: component.id().to_string(),
        quantity: Quantity::of(component.quantity()),
        note: component.note().map(str::to_string),
        kind: IngredientKind::Ingredient,
        ingredient: Ingredient {
            id: ingredient.id.to_string(),
            name: ingredient.name.clone(),
            unit: ingredient.unit.into(),
            icon: ingredient.icon.as_str().to_string(),
        },
        loss: component.loss().map(|loss| Ratio::of(loss.percentage())),
        offer_id: component.offer_id().map(|id| id.to_string()),
        variant_id: component.variant_id().map(|id| id.to_string()),
        on_demand: component.is_on_demand(),
    }
}

/// A component that is a nested recipe, with that recipe without its own components.
pub(super) fn nested_component_of(read: &ComponentWithNestedRecipe) -> RecipeComponent {
    let ComponentWithNestedRecipe {
        component,
        nested_recipe,
    } = read;
    RecipeComponent {
        id: component.id().to_string(),
        quantity: Quantity::of(component.quantity()),
        note: component.note().map(str::to_string),
        kind: RecipeKind::Recipe,
        recipe: NestedRecipe {
            id: nested_recipe.id.to_string(),
            name: nested_recipe.name.value().to_string(),
            r#yield: Quantity::of(nested_recipe.r#yield.quantity()),
            yield_noun: nested_recipe.r#yield.noun().map(str::to_string),
            icon: nested_recipe.icon.name().to_string(),
        },
        on_demand: component.is_on_demand(),
    }
}

fn expanded_component_of(read: &ExpandedRead) -> ExpandedComponent {
    match read {
        ExpandedRead::WithIngredient(read) => {
            ExpandedComponent::Ingredient(ingredient_component_of(read))
        }
        ExpandedRead::WithNestedRecipeId(read) => {
            let component = &read.component;
            ExpandedComponent::Recipe(ExpandedRecipeComponent {
                id: component.id().to_string(),
                quantity: Quantity::of(component.quantity()),
                note: component.note().map(str::to_string),
                kind: RecipeKind::Recipe,
                recipe: RecipeById {
                    id: read.nested_recipe_id.to_string(),
                },
                on_demand: component.is_on_demand(),
            })
        }
    }
}

/// A time of a step in whole minutes, which the domain bounds to 30 days.
fn minutes(time: i64) -> u32 {
    u32::try_from(time).expect("a time of a step is from 1 to 43200 minutes")
}

/// A total of times in whole minutes, of steps a person writes one by one.
fn total_minutes(total: u64) -> u32 {
    u32::try_from(total).expect("the steps of a recipe last far fewer than 2^32 minutes")
}

/// A step as the JSON of its route answers it, its appliance by the name it has now among
/// `appliances`, or its name without an appliance.
pub(super) fn step_of(step: &recipes::Step, appliances: &[Appliance]) -> Step {
    let content = step.content();
    Step {
        id: step.id().to_string(),
        text: content.text,
        working_time: content.working_time.map(minutes),
        appliance: step
            .appliance()
            .map(|used| used.appliance.name_among(appliances).value().to_string()),
        appliance_id: content.appliance_id.map(|id| id.to_string()),
        appliance_time: content.appliance_time.map(minutes),
        resting_time: content.resting_time.map(minutes),
    }
}

/// The totals of the steps, computed by Recipes and answered in whole minutes.
fn step_totals(steps: &[recipes::Step], appliances: &[Appliance]) -> StepTotals {
    let totals = step_totals_of(steps, appliances);
    StepTotals {
        working_time: total_minutes(totals.working_time.minutes()),
        appliance_times: totals
            .appliance_times
            .iter()
            .map(|total| ApplianceTime {
                appliance: total.appliance.value().to_string(),
                time: total_minutes(total.time.minutes()),
            })
            .collect(),
        resting_time: total_minutes(totals.resting_time.minutes()),
    }
}

/// The Tauri commands of the recipes, each its operation on the Recipes of the application, the
/// actor of each write the one Recipes is composed with.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{
        CountedParts, ErrorDto, ExpandedRecipe, Recipe, RecipeChange, RecipeCreation,
        RecipeOnItsPage, RecipeTiles, RecipeTilesFilter, RecipeUses,
    };
    use crate::profitability::{CostsPorts, FullCostsPorts};
    use crate::purchasing::Purchasing;
    use crate::recipes::Recipes as RecipesOfTheStation;
    use crate::venue::VenueSettings;

    /// The recipes the filter keeps, under their categories, each with its batch and its tile on
    /// the channel asked, or on the first created, of the parts counted, and the counts of the
    /// list (CPT-14.4).
    #[tauri::command]
    #[specta::specta]
    pub async fn list_recipes(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, RecipesOfTheStation>,
        venue: State<'_, VenueSettings>,
        filter: RecipeTilesFilter,
        channel_id: Option<Uuid>,
        counted_parts: CountedParts,
    ) -> Result<RecipeTiles, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        crate::commands::list_recipe_tiles_inner(&ports, filter, channel_id, counted_parts).await
    }

    /// One recipe as its page shows it, its yield, its batch and its components written.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_recipe(
        recipes: State<'_, RecipesOfTheStation>,
        id: Uuid,
    ) -> Result<RecipeOnItsPage, ErrorDto> {
        super::read_recipe_on_its_page_inner(&recipes.ports(), id).await
    }

    /// One recipe expanded, with every recipe it contains.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_expanded_recipe(
        recipes: State<'_, RecipesOfTheStation>,
        id: Uuid,
    ) -> Result<ExpandedRecipe, ErrorDto> {
        super::read_expanded_recipe_inner(&recipes.ports(), id).await
    }

    /// The recipes that hold a recipe as a component.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_recipe_uses(
        recipes: State<'_, RecipesOfTheStation>,
        id: Uuid,
    ) -> Result<RecipeUses, ErrorDto> {
        super::read_recipe_uses_inner(&recipes.ports(), id).await
    }

    /// Creates a recipe.
    #[tauri::command]
    #[specta::specta]
    pub async fn create_recipe(
        recipes: State<'_, RecipesOfTheStation>,
        creation: RecipeCreation,
    ) -> Result<Recipe, ErrorDto> {
        super::create_recipe_inner(&recipes.ports(), creation).await
    }

    /// Changes the fields given of a recipe, and answers it as its page shows it.
    #[tauri::command]
    #[specta::specta]
    pub async fn change_recipe(
        recipes: State<'_, RecipesOfTheStation>,
        id: Uuid,
        change: RecipeChange,
    ) -> Result<RecipeOnItsPage, ErrorDto> {
        super::change_recipe_on_its_page_inner(&recipes.ports(), id, change).await
    }

    /// Makes a copy of a recipe.
    #[tauri::command]
    #[specta::specta]
    pub async fn duplicate_recipe(
        recipes: State<'_, RecipesOfTheStation>,
        id: Uuid,
    ) -> Result<Recipe, ErrorDto> {
        super::duplicate_recipe_inner(&recipes.ports(), id).await
    }

    /// Deletes a recipe no other holds.
    #[tauri::command]
    #[specta::specta]
    pub async fn delete_recipe(
        recipes: State<'_, RecipesOfTheStation>,
        id: Uuid,
    ) -> Result<(), ErrorDto> {
        super::delete_recipe_inner(&recipes.ports(), id).await
    }
}
