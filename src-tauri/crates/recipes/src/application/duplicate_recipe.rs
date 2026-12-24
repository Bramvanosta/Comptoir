use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{IdGenerator, Name, Refusal};

use super::recipe_ports::{RecipeAddition, RecipeRepository};
use super::recipe_writes::{
    component_created, recipe_created, step_created, unknown_recipe_message,
};
use super::sale_ports::RecipeSales;
use crate::domain::name_of_a_copy::{FIRST_COPY, name_of_a_copy};
use crate::domain::recipe::{Recipe, RecipeDescription, RecipeId, YieldDescription};

/// Why duplicating a recipe is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DuplicateRecipeOutcome {
    /// `unknown_recipe`: no recipe has the identifier.
    UnknownRecipe,
    /// The sales of the original were not copied onto the copy: the refusal of the context that
    /// keeps them, which its message says. Only a store kept corrupted meets it.
    SalesNotCopied,
}

/// What duplicating a recipe goes through: the write unit, where a recipe is sold, whose sales are
/// copied through the stores of the unit, and what gives the identifiers of the copy, of its
/// components, of its steps and of its sales.
pub struct DuplicateRecipePorts<'a, U, C> {
    pub writes: &'a U,
    pub sales: &'a C,
    pub ids: &'a dyn IdGenerator,
}

/// The recipe a person copies, the original, and who duplicates it, as the change journal names
/// it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuplicateRecipeRequest {
    pub id: RecipeId,
    pub actor: Actor,
}

type Duplication = Result<Recipe, Refusal<DuplicateRecipeOutcome>>;

/// Makes a copy of a recipe, a new recipe with identifiers of its own: its category, its yield, its
/// components with their notes and their losses, and its steps with their times, in their order,
/// named after the original (`name_of_a_copy`) under the first of " (copie)", " (copie 2)" and so
/// on that no recipe has, whatever the case of its letters; then sells the copy wherever the
/// original is sold, at the same prices, with the same VAT rates of its own and the same packaging
/// (Q-1107), through the port of the sales. Records the creation of the copy, then of each of its
/// components, then of each of its steps, then of each of its sales, in the change journal with
/// the value of every field, all as one unit. Gives the copy as it is kept, or the refusal of an
/// unknown recipe, or of sales not copied, which keeps neither the copy nor any entry.
///
/// The original is read for a change, so that the copy is the recipe as it was at one moment. The
/// store decides which name is free: a name already kept is refused, and the next is tried. The
/// recipes the copy nests are held by the original already, which keeps them from deletion and
/// their yields from another dimension while the unit holds it.
pub async fn duplicate_recipe<U, C>(
    ports: DuplicateRecipePorts<'_, U, C>,
    request: DuplicateRecipeRequest,
) -> Result<Duplication, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: RecipeRepository<Error = U::Error>,
    C: RecipeSales<U::Stores, Error = U::Error>,
{
    let DuplicateRecipeRequest { id, actor } = request;
    let (ids, sales) = (ports.ids, ports.sales);
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        duplicate_with_its_entries(stores, entries, sales, ids, id).await
    };
    ports.writes.run(&actor, work).await
}

/// The work of the unit: reads the original for a change, keeps the copy under a free name, then
/// its components and its steps, each with the entry of its creation, then its sales.
async fn duplicate_with_its_entries<S, C>(
    stores: &mut S,
    entries: &mut Entries,
    sales: &C,
    ids: &dyn IdGenerator,
    id: RecipeId,
) -> Result<Outcome<Duplication>, S::Error>
where
    S: RecipeRepository,
    C: RecipeSales<S, Error = S::Error>,
{
    let Some(original) = stores.find_recipe_for_change(id).await? else {
        let refusal = Refusal {
            outcome: DuplicateRecipeOutcome::UnknownRecipe,
            message: unknown_recipe_message(id),
        };
        return Ok(Outcome::Undo(Err(refusal)));
    };
    let copy_id = ids.new_id().into();
    let name = kept_under_a_free_name(stores, &original, copy_id).await?;
    let copy = original.copied_as(copy_id, name, || ids.new_id());
    entries.record(recipe_created(&copy));
    for component in copy.components() {
        stores.add_component(copy_id, component).await?;
        entries.record(component_created(copy_id, component));
    }
    for step in copy.steps() {
        stores.add_step(copy_id, step).await?;
        entries.record(step_created(copy_id, step));
    }
    if let Err(refused) = sales.copy_sales(stores, entries, ids, id, copy_id).await? {
        let refusal = Refusal {
            outcome: DuplicateRecipeOutcome::SalesNotCopied,
            message: refused.message,
        };
        return Ok(Outcome::Undo(Err(refusal)));
    }
    Ok(Outcome::Commit(Ok(copy)))
}

/// Keeps the copy, without its components and its steps yet, under the first name of a copy of
/// the original that no recipe has, and gives that name. It ends: each name refused is the name of
/// a recipe kept, and there are as many names to try as there are recipes, plus one.
async fn kept_under_a_free_name<S: RecipeRepository>(
    stores: &mut S,
    original: &Recipe,
    copy_id: RecipeId,
) -> Result<Name, S::Error> {
    let mut number = FIRST_COPY;
    loop {
        let name = name_of_a_copy(original.name(), number);
        let row = without_components(original, copy_id, &name);
        if stores.add_recipe(&row).await? == RecipeAddition::Added {
            return Ok(name);
        }
        number += 1;
    }
}

/// The copy of the original as its row is kept: its name, its yield, its category and its icon
/// alone.
///
/// # Panics
///
/// When the copy is no recipe: its name is a name and its yield the yield of a recipe, so only a
/// fault of this code meets it.
fn without_components(original: &Recipe, copy_id: RecipeId, name: &Name) -> Recipe {
    let description = RecipeDescription {
        id: copy_id,
        name: name.value().to_string(),
        r#yield: YieldDescription {
            quantity: original.r#yield().quantity().clone(),
            noun: original.r#yield().noun().map(str::to_string),
        },
        category_id: original.category_id(),
        icon: Some(original.icon().name().to_string()),
        category_icon: None,
        piece_weight_after_baking: original.piece_weight_after_baking().cloned(),
        without_nutrition_values: original.without_nutrition_values(),
    };
    Recipe::define(&description).unwrap_or_else(|refusal| {
        panic!(
            "The copy of the recipe {} is no recipe: {}.",
            original.id(),
            refusal.message
        )
    })
}
