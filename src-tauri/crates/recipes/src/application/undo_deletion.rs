use comptoir_journal::{
    Actor, DeletionReading, Entries, Outcome, UndoOutcome, UnitOfADeletion, ValuesBefore,
    WriteFailure, WriteUnit, nothing_to_undo, undo_refused,
};
use comptoir_kernel::Refusal;

use super::appliance_ports::Appliances;
use super::ingredient_ports::Ingredients;
use super::recipe_ports::{RecipeAddition, RecipeRepository};
use super::recipe_writes::{
    COMPONENT_OBJECT_KIND, RECIPE_OBJECT_KIND, STEP_OBJECT_KIND, component_created, recipe_created,
    step_created,
};
use crate::domain::appliance::ApplianceId;
use crate::domain::component::{Component, ComponentContent, ComponentDescription, ComponentId};
use crate::domain::nesting::{NamedRecipe, nesting_of};
use crate::domain::recipe::{Recipe, RecipeDescription, RecipeId, StepRestoring, YieldDescription};
use crate::domain::step::{Step, StepContent, StepDescription, StepId};

/// What of Recipes a person deleted and wants back, by its identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DeletedRecipesObject {
    Recipe(RecipeId),
    Component(ComponentId),
    Step(StepId),
}

impl DeletedRecipesObject {
    /// The kind and the identifier the change journal names it by.
    fn journaled(self) -> (&'static str, String) {
        match self {
            Self::Recipe(id) => (RECIPE_OBJECT_KIND, id.to_string()),
            Self::Component(id) => (COMPONENT_OBJECT_KIND, id.to_string()),
            Self::Step(id) => (STEP_OBJECT_KIND, id.to_string()),
        }
    }
}

/// What undoing a deletion of Recipes goes through: the write unit, the articles of Purchasing a
/// component asks for, and the appliances of Profitability a step uses, read through its stores.
pub struct UndoRecipesDeletionPorts<'a, U, I, A> {
    pub writes: &'a U,
    pub ingredients: &'a I,
    pub appliances: &'a A,
}

/// The deletion a person undoes, and who undoes it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndoRecipesDeletionRequest {
    pub object: DeletedRecipesObject,
    pub actor: Actor,
}

pub(crate) type Undoing = Result<(), Refusal<UndoOutcome>>;

/// Undoes the deletion of a recipe, a component or a step from the change journal (decisions.md,
/// "A deletion written at once, undone from the journal"): what the unit that deleted it removed
/// comes back under its identifiers with the value every field had, a recipe with its components
/// and its steps, and the creation of each is recorded in the change journal with the value of
/// every field, all as one unit. The deletion is read inside the unit: it must be the latest entry
/// of the object, or there is nothing to undo. A recipe takes its name back unless another has it
/// since (`name_taken`); what a component is a quantity of, its offer and its variant, the
/// appliance a step uses and the recipe of a component or a step must still be there (`gone`),
/// read inside the unit, and a nested recipe must not
/// hold the recipe since. A component takes its position back unless another took it, then comes
/// last; a step takes its position back, the steps from it on moving one further, or comes last
/// when the recipe has fewer steps since.
pub async fn undo_recipes_deletion<U, I, A>(
    ports: UndoRecipesDeletionPorts<'_, U, I, A>,
    request: UndoRecipesDeletionRequest,
) -> Result<Undoing, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: RecipeRepository<Error = U::Error> + DeletionReading<Error = U::Error>,
    I: Ingredients<U::Stores, Error = U::Error>,
    A: Appliances<U::Stores, Error = U::Error>,
{
    let UndoRecipesDeletionRequest { object, actor } = request;
    let asked = (ports.ingredients, ports.appliances);
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        undo_with_its_entries(stores, entries, asked, object).await
    };
    ports.writes.run(&actor, work).await
}

/// The ports a restore asks beside the stores: the articles of Purchasing and the appliances of
/// Profitability.
pub(crate) type Asked<'a, I, A> = (&'a I, &'a A);

pub(crate) async fn undo_with_its_entries<S, I, A, E>(
    stores: &mut S,
    entries: &mut Entries,
    (ingredients, appliances): Asked<'_, I, A>,
    object: DeletedRecipesObject,
) -> Result<Outcome<Undoing>, E>
where
    S: RecipeRepository<Error = E> + DeletionReading<Error = E>,
    I: Ingredients<S, Error = E>,
    A: Appliances<S, Error = E>,
{
    let (kind, id) = object.journaled();
    let Some(unit) = stores.unit_of_the_deletion_of(kind, &id).await? else {
        return Ok(Outcome::Undo(Err(nothing_to_undo(kind, &id))));
    };
    let Some(before) = unit.deletion_of(kind, &id) else {
        return Ok(Outcome::Undo(Err(nothing_to_undo(kind, &id))));
    };
    // The restore is journaled as the undo of the deletion's write (CPT-16.6).
    entries.undoing(unit.write());
    let restored = match object {
        DeletedRecipesObject::Recipe(_) => {
            let asked = (ingredients, appliances);
            restore_recipe(stores, entries, asked, &unit, before).await?
        }
        DeletedRecipesObject::Component(_) => {
            restore_component(stores, entries, ingredients, before).await?
        }
        DeletedRecipesObject::Step(_) => restore_step(stores, entries, appliances, before).await?,
    };
    Ok(match restored {
        Ok(()) => Outcome::Commit(Ok(())),
        Err(refusal) => Outcome::Undo(Err(refusal)),
    })
}

/// The refusal of what an entry holds that the domain no longer accepts as it.
pub(crate) fn unreadable<O>(refusal: Refusal<O>) -> Refusal<UndoOutcome> {
    undo_refused(UndoOutcome::Unreadable, refusal.message)
}

pub(crate) fn gone(what: &str) -> Refusal<UndoOutcome> {
    undo_refused(UndoOutcome::Gone, format!("{what} is gone since"))
}

/// What an entry holds, read back, or the refusal that ends the undo.
macro_rules! read_or_refuse {
    ($read:expr) => {
        match $read {
            Ok(value) => value,
            Err(refusal) => return Ok(Err(refusal)),
        }
    };
}

/// A recipe as its row is kept, without its components and its steps.
fn recipe_of(before: &ValuesBefore<'_>) -> Result<Recipe, Refusal<UndoOutcome>> {
    Recipe::define(&RecipeDescription {
        id: before.id()?.into(),
        name: before.text("name")?.to_string(),
        r#yield: YieldDescription {
            quantity: before.quantity("yield")?,
            noun: before.optional_text("yieldNoun")?.map(str::to_string),
        },
        category_id: before.optional_uuid("categoryId")?.map(Into::into),
        icon: before.optional_text("icon")?.map(str::to_string),
        category_icon: None,
        // An entry written before these fields (CPT-26.18) holds neither.
        piece_weight_after_baking: if before.holds("pieceWeightAfterBaking") {
            before.optional_quantity("pieceWeightAfterBaking")?
        } else {
            None
        },
        without_nutrition_values: before.holds("withoutNutritionValues")
            && before.flag("withoutNutritionValues")?,
    })
    .map_err(unreadable)
}

/// A component, with its recipe, at the position its entry holds.
fn component_of(
    before: &ValuesBefore<'_>,
) -> Result<(RecipeId, ComponentDescription), Refusal<UndoOutcome>> {
    let content = match (
        before.optional_uuid("articleId")?,
        before.optional_uuid("nestedRecipeId")?,
    ) {
        (Some(article_id), None) => ComponentContent::Ingredient {
            article_id: article_id.into(),
        },
        (None, Some(nested_recipe_id)) => ComponentContent::Recipe {
            nested_recipe_id: nested_recipe_id.into(),
        },
        _ => {
            return Err(undo_refused(
                UndoOutcome::Unreadable,
                "a component is a quantity of an article or of a recipe",
            ));
        }
    };
    let description = ComponentDescription {
        id: before.id()?.into(),
        content,
        quantity: before.quantity("quantity")?,
        note: before.optional_text("note")?.map(str::to_string),
        loss: before.optional_ratio("loss")?,
        offer_id: before.optional_uuid("offerId")?.map(Into::into),
        variant_id: before.optional_uuid("variantId")?.map(Into::into),
        on_demand: before.flag("onDemand")?,
        position: before.integer("position")?,
    };
    Ok((before.uuid("recipeId")?.into(), description))
}

fn defined(description: &ComponentDescription) -> Result<Component, Refusal<UndoOutcome>> {
    Component::define(description).map_err(unreadable)
}

/// A step, with its recipe, at the position its entry holds.
fn step_of(before: &ValuesBefore<'_>) -> Result<(RecipeId, Step), Refusal<UndoOutcome>> {
    let step = Step::define(&StepDescription {
        id: before.id()?.into(),
        content: StepContent {
            text: before.text("text")?.to_string(),
            working_time: before.optional_integer("workingTime")?,
            appliance: before.optional_text("appliance")?.map(str::to_string),
            appliance_id: before.optional_uuid("applianceId")?.map(Into::into),
            appliance_time: before.optional_integer("applianceTime")?,
            resting_time: before.optional_integer("restingTime")?,
        },
        position: before.integer("position")?,
    })
    .map_err(unreadable)?;
    Ok((before.uuid("recipeId")?.into(), step))
}

/// Whether what the component is a quantity of is still there, kept from deletion until the unit
/// ends, with its offer and its variant: the refusal of what is gone otherwise.
async fn refusal_of_what_is_gone<S, I>(
    stores: &mut S,
    ingredients: &I,
    component: &Component,
) -> Result<Option<Refusal<UndoOutcome>>, S::Error>
where
    S: RecipeRepository,
    I: Ingredients<S, Error = S::Error>,
{
    if let Some(nested_recipe_id) = component.nested_recipe_id() {
        let found = stores
            .find_nested_recipe_kept_from_deletion(nested_recipe_id)
            .await?;
        return Ok(found.is_none().then(|| gone("a recipe of its components")));
    }
    let Some(article_id) = component.article_id() else {
        return Ok(None);
    };
    if ingredients
        .find_article_kept_from_deletion(stores, article_id)
        .await?
        .is_none()
    {
        return Ok(Some(gone("an article of its components")));
    }
    if let Some(offer_id) = component.offer_id()
        && !ingredients
            .offer_of_article_kept_from_deletion(stores, article_id, offer_id)
            .await?
    {
        return Ok(Some(gone("an offer its components are costed at")));
    }
    if let Some(variant_id) = component.variant_id()
        && !ingredients
            .variant_of_article_kept_from_deletion(stores, article_id, variant_id)
            .await?
    {
        return Ok(Some(gone("a variant its components ask for")));
    }
    Ok(None)
}

/// The refusal of a step whose appliance is gone since (CPT-16.20: an appliance no step uses is
/// deleted, a step deleted or changed off it since): none when it uses none or its appliance is
/// there, read inside the unit.
pub(crate) async fn refusal_of_an_appliance_gone<S, A>(
    stores: &mut S,
    appliances: &A,
    appliance_id: Option<ApplianceId>,
) -> Result<Option<Refusal<UndoOutcome>>, A::Error>
where
    A: Appliances<S>,
{
    let Some(id) = appliance_id else {
        return Ok(None);
    };
    let found = appliances.find_appliance(stores, id).await?;
    Ok(found.is_none().then(|| gone("its appliance")))
}

/// A recipe comes back under its name, with the components and the steps its deletion removed.
async fn restore_recipe<S, I, A>(
    stores: &mut S,
    entries: &mut Entries,
    (ingredients, appliances): Asked<'_, I, A>,
    unit: &UnitOfADeletion,
    before: ValuesBefore<'_>,
) -> Result<Undoing, S::Error>
where
    S: RecipeRepository,
    I: Ingredients<S, Error = S::Error>,
    A: Appliances<S, Error = S::Error>,
{
    let recipe = read_or_refuse!(recipe_of(&before));
    let components = read_or_refuse!(
        unit.deletions_of(COMPONENT_OBJECT_KIND)
            .map(|deleted| component_of(&deleted))
            .filter(|read| !matches!(read, Ok((of, _)) if *of != recipe.id()))
            .map(|read| read.and_then(|(_, description)| defined(&description)))
            .collect::<Result<Vec<_>, _>>()
    );
    let mut steps = read_or_refuse!(
        unit.deletions_of(STEP_OBJECT_KIND)
            .map(|deleted| step_of(&deleted))
            .filter(|read| !matches!(read, Ok((of, _)) if *of != recipe.id()))
            .map(|read| read.map(|(_, step)| step))
            .collect::<Result<Vec<_>, _>>()
    );
    steps.sort_by_key(Step::position);
    for component in &components {
        if let Some(refusal) = refusal_of_what_is_gone(stores, ingredients, component).await? {
            return Ok(Err(refusal));
        }
    }
    for step in &steps {
        let used = step.content().appliance_id;
        if let Some(refusal) = refusal_of_an_appliance_gone(stores, appliances, used).await? {
            return Ok(Err(refusal));
        }
    }
    if stores.add_recipe(&recipe).await? == RecipeAddition::NameAlreadyUsed {
        return Ok(Err(undo_refused(
            UndoOutcome::NameTaken,
            "another recipe has its name since",
        )));
    }
    entries.record_lead(recipe_created(&recipe));
    for component in &components {
        stores.add_component(recipe.id(), component).await?;
        entries.record(component_created(recipe.id(), component));
    }
    for step in &steps {
        stores.add_step(recipe.id(), step).await?;
        entries.record(step_created(recipe.id(), step));
    }
    Ok(Ok(()))
}

/// A component comes back to its recipe, at its position unless another took it.
async fn restore_component<S, I>(
    stores: &mut S,
    entries: &mut Entries,
    ingredients: &I,
    before: ValuesBefore<'_>,
) -> Result<Undoing, S::Error>
where
    S: RecipeRepository,
    I: Ingredients<S, Error = S::Error>,
{
    let (recipe_id, mut description) = read_or_refuse!(component_of(&before));
    let Some(recipe) = stores.find_recipe_for_change(recipe_id).await? else {
        return Ok(Err(gone("its recipe")));
    };
    description.position = recipe.position_of_a_component_back(description.position);
    let component = read_or_refuse!(defined(&description));
    if let Some(nested_recipe_id) = component.nested_recipe_id() {
        let named = NamedRecipe {
            id: recipe_id,
            name: recipe.name().value().to_string(),
        };
        let below = stores.nestings_below(nested_recipe_id).await?;
        if nesting_of(&named, nested_recipe_id, &below).is_err() {
            return Ok(Err(undo_refused(
                UndoOutcome::PlaceTaken,
                "the recipe it nests holds its recipe since",
            )));
        }
    }
    if let Some(refusal) = refusal_of_what_is_gone(stores, ingredients, &component).await? {
        return Ok(Err(refusal));
    }
    stores.add_component(recipe_id, &component).await?;
    entries.record(component_created(recipe_id, &component));
    Ok(Ok(()))
}

/// A step comes back to its recipe at its position, the steps from it on moving one further,
/// unless its appliance is gone since.
async fn restore_step<S, A>(
    stores: &mut S,
    entries: &mut Entries,
    appliances: &A,
    before: ValuesBefore<'_>,
) -> Result<Undoing, S::Error>
where
    S: RecipeRepository,
    A: Appliances<S, Error = S::Error>,
{
    let (recipe_id, step) = read_or_refuse!(step_of(&before));
    let Some(recipe) = stores.find_recipe_for_change(recipe_id).await? else {
        return Ok(Err(gone("its recipe")));
    };
    let used = step.content().appliance_id;
    if let Some(refusal) = refusal_of_an_appliance_gone(stores, appliances, used).await? {
        return Ok(Err(refusal));
    }
    let StepRestoring { restored, moved } = recipe.restore_step(&step);
    if !moved.is_empty() {
        stores.reposition_steps(recipe_id, &moved).await?;
    }
    stores.add_step(recipe_id, &restored).await?;
    entries.record(step_created(recipe_id, &restored));
    Ok(Ok(()))
}
