use comptoir_journal::{
    Actor, ChangeAction, ChangeEntry, DeletionReading, Entries, Outcome, OwnedBy, UndoOutcome,
    ValuesBefore, WriteFailure, WriteId, WriteToUndoReading, WriteUnit, undo_refused,
    unless_it_wrote_nothing,
};
use comptoir_kernel::Refusal;
use serde_json::Value;
use uuid::Uuid;

use super::appliance_ports::Appliances;
use super::category_ports::CategoryRepository;
use super::category_writes::{
    CATEGORY_OBJECT_KIND, category_changed, category_created, category_deleted,
};
use super::change_category::{self, ChangeCategoryOutcome};
use super::change_component::{self, ChangeComponentOutcome, ChangeComponentRequest};
use super::change_recipe::{self, ChangeRecipeOutcome};
use super::change_step::{self, ChangeStepOutcome};
use super::delete_recipe::{self, DeleteRecipeOutcome};
use super::ingredient_ports::Ingredients;
use super::move_category::{self, MoveCategoryOutcome};
use super::recipe_ports::RecipeRepository;
use super::recipe_writes::{
    COMPONENT_OBJECT_KIND, RECIPE_OBJECT_KIND, STEP_OBJECT_KIND, component_pointed_at,
    steps_reordered,
};
use super::remove_component::{self, RemoveComponentOutcome};
use super::remove_step::{self, RemoveStepOutcome};
use super::sale_ports::RecipeSales;
use super::undo_deletion::{
    self, Asked, DeletedRecipesObject, gone, refusal_of_an_appliance_gone, unreadable,
};
use crate::domain::category::{
    Category, CategoryChange, CategoryDescription, CategoryField, CategoryId,
};
use crate::domain::category_order::{CategoryOrder, CategoryRemoving, CategoryRestoring};
use crate::domain::component::{ComponentChange, ComponentHeldContent, ComponentId};
use crate::domain::nesting::NamedRecipe;
use crate::domain::recipe::{RecipeChange, RecipeId, StepMoving, YieldDescription};
use crate::domain::step::{StepChange, StepId};

/// Why the undo of a write of Recipes is refused: a refusal of the undo, or the refusal of the
/// deletion of what the write created, or of the change back of what it changed, by the rules of
/// Recipes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UndoRecipesWriteOutcome {
    /// The undo is refused: `changed_since`, `not_undoable`, `nothing_to_undo`, `across_contexts`
    /// and the refusals of the undo of a deletion.
    Undo(UndoOutcome),
    /// The recipe the write created is refused its deletion: another recipe holds it, or it is
    /// sold.
    RecipeNotDeleted(DeleteRecipeOutcome),
    /// The component the write added is refused its removal.
    ComponentNotRemoved(RemoveComponentOutcome),
    /// The step the write added is refused its removal.
    StepNotRemoved(RemoveStepOutcome),
    /// The category the write created is refused its deletion: these recipes are in it, named
    /// each once in the order of their names.
    CategoryInUse { recipes: Vec<NamedRecipe> },
    /// The recipe the write changed is refused its change back.
    RecipeNotChanged(ChangeRecipeOutcome),
    /// The component the write changed is refused its change back.
    ComponentNotChanged(ChangeComponentOutcome),
    /// The step the write changed is refused its change back.
    StepNotChanged(ChangeStepOutcome),
    /// The category the write changed is refused its change back.
    CategoryNotChanged(ChangeCategoryOutcome),
    /// The category the write moved is refused its place back.
    CategoryNotMoved(MoveCategoryOutcome),
}

/// What undoing a write of Recipes goes through: the write unit, the articles of Purchasing a
/// component asks for, where a recipe is sold, and the appliances of Profitability a step uses,
/// each asked through the stores of the unit.
pub struct UndoRecipesWritePorts<'a, U, I, C, A> {
    pub writes: &'a U,
    pub ingredients: &'a I,
    pub sales: &'a C,
    pub appliances: &'a A,
}

/// The write a person undoes, by its identifier, and who undoes it, as the change journal names
/// it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndoRecipesWriteRequest {
    pub write: WriteId,
    pub actor: Actor,
}

type Undoing = Result<(), Refusal<UndoRecipesWriteOutcome>>;

/// What the deletion of an object of Recipes deletes with it, or what it may not be deleted with:
/// the components and the steps of a recipe, the recipes in a category. A later entry of one of
/// them naming an object the write created is about that object (`WriteToUndo::concerns`): a
/// component or a step added since to a recipe the write created, a recipe put since in a category
/// it created. A recipe holding the recipe it created, and its sales, are left to the refusal of
/// the deletion of a recipe.
pub const RECIPES_OWNED: [OwnedBy; 3] = [
    OwnedBy {
        object_kind: COMPONENT_OBJECT_KIND,
        field: "recipeId",
        or_changing: None,
    },
    OwnedBy {
        object_kind: STEP_OBJECT_KIND,
        field: "recipeId",
        or_changing: Some("stepOrder"),
    },
    OwnedBy {
        object_kind: RECIPE_OBJECT_KIND,
        field: "categoryId",
        or_changing: None,
    },
];

/// The kinds of the objects of Recipes. A write that holds an object of another kind is a write
/// across contexts.
pub const RECIPES_KINDS: [&str; 4] = [
    RECIPE_OBJECT_KIND,
    COMPONENT_OBJECT_KIND,
    STEP_OBJECT_KIND,
    CATEGORY_OBJECT_KIND,
];

/// Undoes a write of Recipes from the change journal (CPT-16.7, on the rule of CPT-16.1), in one
/// unit journaled as the undo of that write, so that undoing the undo brings it back. The write is
/// read inside the unit: it undoes until a later write still in effect, other than its own undo,
/// changed one of its objects, added a component or a step to a recipe it created, or put a recipe
/// in a category it created (`changed_since`); a write of the system does not undo
/// (`not_undoable`).
///
/// A write that deleted a recipe, a component or a step is undone as `undo_recipes_deletion` brings
/// it back, a category back at its place, the categories from it on moving one place further.
/// Otherwise each of its entries is undone, the latest first: what it created is deleted by the
/// rules of its deletion, a recipe with the components and the steps it was created with (a
/// duplication whole), refused as that deletion is (a recipe another holds, a sold recipe), a
/// category no recipe is in, the categories after it moving one place closer; what it changed takes
/// the value each field had before through the use case of its change, refused with the refusal of
/// that change or `name_taken`: the name, the yield, the category and the icon of a recipe, the
/// quantity, the note, the loss, the offer pinned, the variant and whether it is on demand of a
/// component, the text, the times and the appliance of a step, its appliance written back as it
/// was held (by its identifier or as a name, never looked up anew), refused as `gone` when the
/// appliance it held is deleted since (CPT-16.20), the name, the colour and the icon of a category.
/// The steps of a recipe whose order a move changed take their order back, a step added or removed
/// since being a later change (`changed_since`); a category a move moved goes back to its place.
///
/// A write that holds an object of another context, or that points components at another
/// article (a merge), is not undone here (`across_contexts`): its undo goes across the contexts
/// (CPT-16.18).
pub async fn undo_recipes_write<U, I, C, A>(
    ports: UndoRecipesWritePorts<'_, U, I, C, A>,
    request: UndoRecipesWriteRequest,
) -> Result<Undoing, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: RecipeRepository<Error = U::Error>
        + CategoryRepository<Error = U::Error>
        + DeletionReading<Error = U::Error>
        + WriteToUndoReading<Error = U::Error>,
    I: Ingredients<U::Stores, Error = U::Error>,
    C: RecipeSales<U::Stores, Error = U::Error>,
    A: Appliances<U::Stores, Error = U::Error>,
{
    let UndoRecipesWriteRequest { write, actor } = request;
    let through = Through {
        ingredients: ports.ingredients,
        sales: ports.sales,
        appliances: ports.appliances,
        actor: &actor,
    };
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let done = undo_with_their_entries(stores, entries, &through, write).await?;
        Ok(unless_it_wrote_nothing(entries, done, refused))
    };
    ports.writes.run(&actor, work).await
}

/// The ports the work asks beside the stores, and who undoes, whom a change names.
struct Through<'a, I, C, A> {
    ingredients: &'a I,
    sales: &'a C,
    appliances: &'a A,
    actor: &'a Actor,
}

/// The refusal of an undo, as the outcome of this use case.
fn refused(refusal: Refusal<UndoOutcome>) -> Refusal<UndoRecipesWriteOutcome> {
    Refusal {
        outcome: UndoRecipesWriteOutcome::Undo(refusal.outcome),
        message: refusal.message,
    }
}

fn undone_with(refusal: Refusal<UndoOutcome>) -> Outcome<Undoing> {
    Outcome::Undo(Err(refused(refusal)))
}

fn name_taken(what: &str) -> Outcome<Undoing> {
    let message = format!("another {what} has its name since");
    undone_with(undo_refused(UndoOutcome::NameTaken, message))
}

/// A refusal of a use case of Recipes, as a refusal of the undo, or its going on.
fn kept<T, O>(
    done: Outcome<Result<T, Refusal<O>>>,
    outcome: impl FnOnce(O) -> UndoRecipesWriteOutcome,
) -> Outcome<Undoing> {
    match done {
        Outcome::Commit(Ok(_)) => Outcome::Commit(Ok(())),
        Outcome::Commit(Err(refusal)) | Outcome::Undo(Err(refusal)) => {
            Outcome::Undo(Err(Refusal {
                outcome: outcome(refusal.outcome),
                message: refusal.message,
            }))
        }
        Outcome::Undo(Ok(_)) => Outcome::Undo(Ok(())),
    }
}

/// What an entry holds, read back, or the refusal that ends the undo.
macro_rules! read_or_refuse {
    ($read:expr) => {
        match $read {
            Ok(value) => value,
            Err(refusal) => return Ok(undone_with(refusal)),
        }
    };
}

/// Whether the entry changed the field.
fn holds(entry: &ChangeEntry, field: &str) -> bool {
    entry.fields().iter().any(|told| told.name() == field)
}

/// The identifier a created entry holds in a field, after.
fn uuid_after(entry: &ChangeEntry, field: &str) -> Option<Uuid> {
    let told = entry.fields().iter().find(|told| told.name() == field)?;
    told.after()
        .and_then(Value::as_str)
        .and_then(|text| Uuid::parse_str(text).ok())
}

/// Whether the entry moves a category in the order.
fn moves_a_category(entry: &ChangeEntry) -> bool {
    entry.object_kind() == CATEGORY_OBJECT_KIND
        && entry.action() == ChangeAction::Changed
        && holds(entry, "position")
}

/// Whether the entry points a component at another article, as a merge of two articles does.
fn points_a_component(entry: &ChangeEntry) -> bool {
    entry.object_kind() == COMPONENT_OBJECT_KIND
        && entry.action() == ChangeAction::Changed
        && holds(entry, "articleId")
}

/// The work of the unit: reads the write and whether it undoes, then undoes it, its entries
/// recorded as the undo of it.
async fn undo_with_their_entries<S, I, C, A, E>(
    stores: &mut S,
    entries: &mut Entries,
    through: &Through<'_, I, C, A>,
    write: WriteId,
) -> Result<Outcome<Undoing>, E>
where
    S: RecipeRepository<Error = E>
        + CategoryRepository<Error = E>
        + DeletionReading<Error = E>
        + WriteToUndoReading<Error = E>,
    I: Ingredients<S, Error = E>,
    C: RecipeSales<S, Error = E>,
    A: Appliances<S, Error = E>,
{
    let Some(to_undo) = stores.write_to_undo(write, &RECIPES_OWNED).await? else {
        let message = format!("no write has the identifier {write}");
        return Ok(undone_with(undo_refused(
            UndoOutcome::NothingToUndo,
            message,
        )));
    };
    let undone = match to_undo.undoable() {
        Ok(undone) => undone,
        Err(refusal) => return Ok(undone_with(refusal)),
    };
    let written: Vec<ChangeEntry> = undone
        .into_entries()
        .into_iter()
        .map(|recorded| recorded.entry)
        .collect();
    if written
        .iter()
        .any(|entry| !RECIPES_KINDS.contains(&entry.object_kind()))
    {
        return Ok(undone_with(undo_refused(
            UndoOutcome::AcrossContexts,
            "the write holds an object of another context: it is undone across the contexts",
        )));
    }
    if written.iter().any(points_a_component) {
        return Ok(undone_with(undo_refused(
            UndoOutcome::AcrossContexts,
            "the write points components at another article: it is undone through the rules of a merge",
        )));
    }
    entries.undoing(write);
    entries_undone(stores, entries, through, &written).await
}

/// Undoes entries of Recipes of a write, in the unit that undoes it, whose entries are recorded
/// as the undo of it already (`Entries::undoing`): those of a write of Recipes, or those of
/// Recipes in a write across contexts, which the app crate undoes context by context (CPT-16.18).
/// Each is undone as `undo_recipes_write` says, a component a merge pointed at another article
/// pointed at the article it named again, by its identifier, every other field of it kept. Whether
/// the write undoes is not read here: the caller read it.
pub async fn undo_recipes_entries<S, I, C, A, E>(
    stores: &mut S,
    entries: &mut Entries,
    (ingredients, sales, appliances): (&I, &C, &A),
    actor: &Actor,
    written: &[ChangeEntry],
) -> Result<Outcome<Undoing>, E>
where
    S: RecipeRepository<Error = E> + CategoryRepository<Error = E> + DeletionReading<Error = E>,
    I: Ingredients<S, Error = E>,
    C: RecipeSales<S, Error = E>,
    A: Appliances<S, Error = E>,
{
    let through = Through {
        ingredients,
        sales,
        appliances,
        actor,
    };
    entries_undone(stores, entries, &through, written).await
}

/// The entries of the write undone, each as `undo_recipes_write` says.
async fn entries_undone<S, I, C, A, E>(
    stores: &mut S,
    entries: &mut Entries,
    through: &Through<'_, I, C, A>,
    written: &[ChangeEntry],
) -> Result<Outcome<Undoing>, E>
where
    S: RecipeRepository<Error = E> + CategoryRepository<Error = E> + DeletionReading<Error = E>,
    I: Ingredients<S, Error = E>,
    C: RecipeSales<S, Error = E>,
    A: Appliances<S, Error = E>,
{
    if written
        .iter()
        .any(|entry| entry.action() == ChangeAction::Deleted)
    {
        let asked = (through.ingredients, through.appliances);
        return undo_the_deletions(stores, entries, asked, written).await;
    }
    let created_a_category = written.iter().any(|entry| {
        entry.object_kind() == CATEGORY_OBJECT_KIND && entry.action() == ChangeAction::Created
    });
    let recipes_created: Vec<String> = written
        .iter()
        .filter(|entry| {
            entry.object_kind() == RECIPE_OBJECT_KIND && entry.action() == ChangeAction::Created
        })
        .map(|entry| entry.object_id().to_string())
        .collect();
    let mut categories_moved_back = false;
    for entry in written.iter().rev() {
        let undone = match entry.action() {
            ChangeAction::Created => {
                let of_a_recipe_created = uuid_after(entry, "recipeId")
                    .is_some_and(|recipe| recipes_created.contains(&recipe.to_string()));
                if of_a_recipe_created {
                    // Deleted with its recipe, as the deletion of a recipe deletes them.
                    continue;
                }
                delete_what_it_created(stores, entries, through.sales, entry).await?
            }
            ChangeAction::Changed if moves_a_category(entry) => {
                // A category created or deleted moves the others with it: their places follow
                // from it. A move is undone once, by its category moved back.
                if created_a_category || categories_moved_back {
                    continue;
                }
                categories_moved_back = true;
                move_the_category_back(stores, entries, written).await?
            }
            ChangeAction::Changed if points_a_component(entry) => {
                point_the_component_back(stores, entries, entry).await?
            }
            ChangeAction::Changed => change_back(stores, entries, through, entry).await?,
            ChangeAction::Deleted => Outcome::Commit(Ok(())),
        };
        if let Outcome::Undo(refusal) = undone {
            return Ok(Outcome::Undo(refusal));
        }
    }
    Ok(Outcome::Commit(Ok(())))
}

/// The identifier of the object of an entry, or the refusal of an entry that holds none.
fn id_of(entry: &ChangeEntry) -> Result<Uuid, Refusal<UndoOutcome>> {
    ValuesBefore::of_the_entry(entry).id()
}

/// A write that deleted objects of Recipes is undone as the undo of each deletion brings it back:
/// the categories first, each at its place, then the recipes with the components and the steps
/// deleted with them, then the components and the steps deleted alone, each step at its position.
/// The places of the categories the deletion of a category moved follow from bringing it back.
async fn undo_the_deletions<S, I, A, E>(
    stores: &mut S,
    entries: &mut Entries,
    asked: Asked<'_, I, A>,
    written: &[ChangeEntry],
) -> Result<Outcome<Undoing>, E>
where
    S: RecipeRepository<Error = E> + CategoryRepository<Error = E> + DeletionReading<Error = E>,
    I: Ingredients<S, Error = E>,
    A: Appliances<S, Error = E>,
{
    let deleted_a_category = written.iter().any(|entry| {
        entry.object_kind() == CATEGORY_OBJECT_KIND && entry.action() == ChangeAction::Deleted
    });
    let else_than_deletions = written.iter().any(|entry| {
        entry.action() != ChangeAction::Deleted && !(deleted_a_category && moves_a_category(entry))
    });
    if else_than_deletions {
        return Ok(undone_with(undo_refused(
            UndoOutcome::Unreadable,
            "the write deletes objects of Recipes and writes others: no write of Recipes does",
        )));
    }
    let deleted = |kind: &'static str| {
        written
            .iter()
            .filter(move |entry| entry.object_kind() == kind)
            .filter(|entry| entry.action() == ChangeAction::Deleted)
    };
    let mut categories: Vec<Category> = Vec::new();
    for entry in deleted(CATEGORY_OBJECT_KIND) {
        categories.push(read_or_refuse!(category_of(&ValuesBefore::of_the_entry(
            entry
        ))));
    }
    categories.sort_by_key(Category::position);
    for category in categories {
        let restored = restore_category(stores, entries, category).await?;
        if let Outcome::Undo(refusal) = restored {
            return Ok(Outcome::Undo(refusal));
        }
    }
    let mut objects: Vec<DeletedRecipesObject> = Vec::new();
    let mut recipes: Vec<Uuid> = Vec::new();
    for entry in deleted(RECIPE_OBJECT_KIND) {
        let id = read_or_refuse!(id_of(entry));
        recipes.push(id);
        objects.push(DeletedRecipesObject::Recipe(id.into()));
    }
    let of_no_recipe_deleted = |entry: &&ChangeEntry| {
        let recipe = ValuesBefore::of_the_entry(entry).uuid("recipeId");
        !recipe.is_ok_and(|recipe| recipes.contains(&recipe))
    };
    for entry in deleted(COMPONENT_OBJECT_KIND).filter(of_no_recipe_deleted) {
        let id = read_or_refuse!(id_of(entry));
        objects.push(DeletedRecipesObject::Component(id.into()));
    }
    let mut steps: Vec<(i64, Uuid)> = Vec::new();
    for entry in deleted(STEP_OBJECT_KIND).filter(of_no_recipe_deleted) {
        let before = ValuesBefore::of_the_entry(entry);
        let position = read_or_refuse!(before.integer("position"));
        steps.push((position, read_or_refuse!(before.id())));
    }
    steps.sort_by_key(|(position, _)| *position);
    objects.extend(
        steps
            .into_iter()
            .map(|(_, id)| DeletedRecipesObject::Step(id.into())),
    );
    for object in objects {
        let undone = undo_deletion::undo_with_its_entries(stores, entries, asked, object).await?;
        let undone = kept(undone, UndoRecipesWriteOutcome::Undo);
        if let Outcome::Undo(refusal) = undone {
            return Ok(Outcome::Undo(refusal));
        }
    }
    Ok(Outcome::Commit(Ok(())))
}

/// A category as its entry of a deletion holds it, at its place.
fn category_of(before: &ValuesBefore<'_>) -> Result<Category, Refusal<UndoOutcome>> {
    Category::define(&CategoryDescription {
        id: before.id()?.into(),
        name: before.text("name")?.to_string(),
        colour: before.text("colour")?.to_string(),
        icon: before.text("icon")?.to_string(),
        position: before.integer("position")?,
    })
    .map_err(unreadable)
}

/// A category comes back under its name at its place, the categories from it on moving one place
/// further, each with its entry.
async fn restore_category<S: CategoryRepository>(
    stores: &mut S,
    entries: &mut Entries,
    category: Category,
) -> Result<Outcome<Undoing>, S::Error> {
    let order = CategoryOrder::of(stores.list_categories_for_change().await?);
    let CategoryRestoring { restored, moved } = order.restore(&category);
    if !moved.is_empty() {
        let after: Vec<Category> = moved.iter().map(|moved| moved.after.clone()).collect();
        stores.reposition_categories(&after).await?;
    }
    if stores.add_category(&restored).await? != super::category_ports::CategoryAddition::Added {
        return Ok(name_taken("category"));
    }
    entries.record_lead(category_created(&restored));
    for moved in &moved {
        entries.record(category_changed(
            &moved.before,
            &moved.after,
            &[CategoryField::Position],
        ));
    }
    Ok(Outcome::Commit(Ok(())))
}

/// What an entry created is deleted, by the rules of its deletion.
async fn delete_what_it_created<S, C, E>(
    stores: &mut S,
    entries: &mut Entries,
    sales: &C,
    entry: &ChangeEntry,
) -> Result<Outcome<Undoing>, E>
where
    S: RecipeRepository<Error = E> + CategoryRepository<Error = E>,
    C: RecipeSales<S, Error = E>,
{
    let id = read_or_refuse!(id_of(entry));
    match entry.object_kind() {
        RECIPE_OBJECT_KIND => Ok(kept(
            delete_recipe::delete_with_its_entries(stores, entries, sales, id.into()).await?,
            UndoRecipesWriteOutcome::RecipeNotDeleted,
        )),
        COMPONENT_OBJECT_KIND => {
            let Some(recipe_id) = uuid_after(entry, "recipeId") else {
                return Ok(undone_with(unreadable_field(entry, "recipeId")));
            };
            let removing = remove_component::remove_with_its_entry(
                stores,
                entries,
                recipe_id.into(),
                id.into(),
            );
            Ok(kept(
                removing.await?,
                UndoRecipesWriteOutcome::ComponentNotRemoved,
            ))
        }
        STEP_OBJECT_KIND => {
            let Some(recipe_id) = uuid_after(entry, "recipeId") else {
                return Ok(undone_with(unreadable_field(entry, "recipeId")));
            };
            let removing =
                remove_step::remove_with_its_entry(stores, entries, recipe_id.into(), id.into());
            Ok(kept(
                removing.await?,
                UndoRecipesWriteOutcome::StepNotRemoved,
            ))
        }
        _ => delete_the_category(stores, entries, id.into()).await,
    }
}

/// A component a merge pointed at another article names the article it named before again, by
/// its identifier, every other field of it kept, its quantity, its note and its pin among them,
/// as the merge pointed it (`point_components_at_article`), and the entry of its change is
/// recorded. It must name the article the merge pointed it at, or it is gone as the merge left
/// it. Nothing is judged of the article: the merge judged it, and the app crate that composes its
/// undo restores that article first and checks the pins once every context undid its part.
async fn point_the_component_back<S: RecipeRepository>(
    stores: &mut S,
    entries: &mut Entries,
    entry: &ChangeEntry,
) -> Result<Outcome<Undoing>, S::Error> {
    let id = read_or_refuse!(id_of(entry));
    let was = read_or_refuse!(ValuesBefore::of_the_entry(entry).uuid("articleId"));
    let Some(now) = uuid_after(entry, "articleId") else {
        return Ok(undone_with(unreadable_field(entry, "articleId")));
    };
    let component_id: ComponentId = id.into();
    let Some(recipe_id) = stores.recipe_of_component_for_change(component_id).await? else {
        return Ok(undone_with(gone("the component")));
    };
    let Some(recipe) = stores.find_recipe_for_change(recipe_id).await? else {
        return Ok(undone_with(gone("its recipe")));
    };
    let names_it = recipe.find(component_id).is_some_and(|component| {
        matches!(component.content(), ComponentHeldContent::Ingredient { article_id, .. }
            if Uuid::from(*article_id) == now)
    });
    if !names_it
        || !stores
            .point_component_at_article(component_id, was.into())
            .await?
    {
        return Ok(undone_with(gone("the component as the merge pointed it")));
    }
    entries.record(component_pointed_at(component_id, now.into(), was.into()));
    Ok(Outcome::Commit(Ok(())))
}

fn unreadable_field(entry: &ChangeEntry, field: &str) -> Refusal<UndoOutcome> {
    undo_refused(
        UndoOutcome::Unreadable,
        format!(
            "the entry of the {} {} does not hold the field {field} as it is journaled",
            entry.object_kind(),
            entry.object_id()
        ),
    )
}

/// A category no recipe is in is deleted, the categories after it moving one place closer, each
/// with its entry.
async fn delete_the_category<S: CategoryRepository>(
    stores: &mut S,
    entries: &mut Entries,
    id: CategoryId,
) -> Result<Outcome<Undoing>, S::Error> {
    let order = CategoryOrder::of(stores.list_categories_for_change().await?);
    let Ok(CategoryRemoving { removed, moved, .. }) = order.remove(id) else {
        return Ok(undone_with(gone("the category")));
    };
    let recipes = stores.recipes_in_category_for_change(id).await?;
    if !recipes.is_empty() {
        let message = format!(
            "the category \"{}\" cannot be deleted: a recipe is in it",
            removed.name().value()
        );
        return Ok(Outcome::Undo(Err(Refusal {
            outcome: UndoRecipesWriteOutcome::CategoryInUse { recipes },
            message,
        })));
    }
    stores.remove_category(id).await?;
    entries.record(category_deleted(&removed));
    if !moved.is_empty() {
        let after: Vec<Category> = moved.iter().map(|moved| moved.after.clone()).collect();
        stores.reposition_categories(&after).await?;
        for moved in &moved {
            entries.record(category_changed(
                &moved.before,
                &moved.after,
                &[CategoryField::Position],
            ));
        }
    }
    Ok(Outcome::Commit(Ok(())))
}

/// The category a move moved goes back to its place, by the rules of a move: of the categories
/// whose place the write changed, the one that went furthest, either of two that swapped places.
async fn move_the_category_back<S: CategoryRepository>(
    stores: &mut S,
    entries: &mut Entries,
    written: &[ChangeEntry],
) -> Result<Outcome<Undoing>, S::Error> {
    let mut furthest: Option<(i64, Uuid, i64)> = None;
    for entry in written.iter().filter(|entry| moves_a_category(entry)) {
        let id = read_or_refuse!(id_of(entry));
        let before = read_or_refuse!(ValuesBefore::of_the_entry(entry).integer("position"));
        let Some(after) = entry
            .fields()
            .iter()
            .find(|told| told.name() == "position")
            .and_then(|told| told.after())
            .and_then(Value::as_i64)
        else {
            return Ok(undone_with(unreadable_field(entry, "position")));
        };
        let distance = (after - before).abs();
        if furthest.is_none_or(|(most, _, _)| distance > most) {
            furthest = Some((distance, id, before));
        }
    }
    let Some((_, id, place)) = furthest else {
        return Ok(Outcome::Commit(Ok(())));
    };
    let moving = move_category::move_with_their_entries(stores, entries, id.into(), place);
    Ok(kept(
        moving.await?,
        UndoRecipesWriteOutcome::CategoryNotMoved,
    ))
}

/// What an entry changed takes the value each field had before, through the use case of its
/// change.
async fn change_back<S, I, C, A, E>(
    stores: &mut S,
    entries: &mut Entries,
    through: &Through<'_, I, C, A>,
    entry: &ChangeEntry,
) -> Result<Outcome<Undoing>, E>
where
    S: RecipeRepository<Error = E> + CategoryRepository<Error = E>,
    I: Ingredients<S, Error = E>,
    C: RecipeSales<S, Error = E>,
    A: Appliances<S, Error = E>,
{
    let id = read_or_refuse!(id_of(entry));
    let before = ValuesBefore::of_the_entry(entry);
    match entry.object_kind() {
        RECIPE_OBJECT_KIND if holds(entry, "stepOrder") => {
            order_the_steps_back(stores, entries, id.into(), entry).await
        }
        RECIPE_OBJECT_KIND => {
            let Some(now) = stores.find_recipe_for_change(id.into()).await? else {
                return Ok(undone_with(gone("the recipe")));
            };
            let r#yield = if holds(entry, "yield") || holds(entry, "yieldNoun") {
                let quantity = if holds(entry, "yield") {
                    read_or_refuse!(before.quantity("yield"))
                } else {
                    now.r#yield().quantity().clone()
                };
                let noun = if holds(entry, "yieldNoun") {
                    read_or_refuse!(before.optional_text("yieldNoun")).map(str::to_string)
                } else {
                    now.r#yield().noun().map(str::to_string)
                };
                Some(YieldDescription { quantity, noun })
            } else {
                None
            };
            let change = RecipeChange {
                name: if holds(entry, "name") {
                    Some(read_or_refuse!(before.text("name")).to_string())
                } else {
                    None
                },
                r#yield,
                category_id: if holds(entry, "categoryId") {
                    Some(read_or_refuse!(before.optional_uuid("categoryId")).map(Into::into))
                } else {
                    None
                },
                icon: if holds(entry, "icon") {
                    Some(read_or_refuse!(before.text("icon")).to_string())
                } else {
                    None
                },
                piece_weight_after_baking: if holds(entry, "pieceWeightAfterBaking") {
                    Some(read_or_refuse!(
                        before.optional_quantity("pieceWeightAfterBaking")
                    ))
                } else {
                    None
                },
                without_nutrition_values: if holds(entry, "withoutNutritionValues") {
                    Some(read_or_refuse!(before.flag("withoutNutritionValues")))
                } else {
                    None
                },
            };
            let changing = change_recipe::change_with_its_entry(
                stores,
                entries,
                through.sales,
                id.into(),
                &change,
            )
            .await?;
            let (Outcome::Commit(changing) | Outcome::Undo(changing)) = changing;
            Ok(match changing {
                change_recipe::Changing::Changed(_) => Outcome::Commit(Ok(())),
                change_recipe::Changing::Refused(refusal) => Outcome::Undo(Err(Refusal {
                    outcome: UndoRecipesWriteOutcome::RecipeNotChanged(refusal.outcome),
                    message: refusal.message,
                })),
                change_recipe::Changing::NameTaken(_) => name_taken("recipe"),
            })
        }
        COMPONENT_OBJECT_KIND => {
            let component_id: ComponentId = id.into();
            let Some(recipe_id) = stores.recipe_of_component_for_change(component_id).await? else {
                return Ok(undone_with(gone("the component")));
            };
            let Some(recipe) = stores.find_recipe_for_change(recipe_id).await? else {
                return Ok(undone_with(gone("its recipe")));
            };
            let Some(now) = recipe.find(component_id) else {
                return Ok(undone_with(gone("the component")));
            };
            let pinned = holds(entry, "offerId") || holds(entry, "variantId");
            let (offer_now, variant_now) = match now.content() {
                ComponentHeldContent::Ingredient { .. } => (now.offer_id(), now.variant_id()),
                ComponentHeldContent::Recipe { .. } => (None, None),
            };
            let change = ComponentChange {
                quantity: if holds(entry, "quantity") {
                    Some(read_or_refuse!(before.quantity("quantity")))
                } else {
                    None
                },
                note: if holds(entry, "note") {
                    Some(read_or_refuse!(before.optional_text("note")).map(str::to_string))
                } else {
                    None
                },
                loss: if holds(entry, "loss") {
                    Some(read_or_refuse!(before.optional_ratio("loss")))
                } else {
                    None
                },
                offer: pinned.then_some(if holds(entry, "offerId") {
                    read_or_refuse!(before.optional_uuid("offerId")).map(Into::into)
                } else {
                    offer_now
                }),
                variant: pinned.then_some(if holds(entry, "variantId") {
                    read_or_refuse!(before.optional_uuid("variantId")).map(Into::into)
                } else {
                    variant_now
                }),
                on_demand: if holds(entry, "onDemand") {
                    Some(read_or_refuse!(before.flag("onDemand")))
                } else {
                    None
                },
            };
            let request = ChangeComponentRequest {
                recipe_id,
                component_id,
                change,
                actor: through.actor.clone(),
            };
            let changing = change_component::change_with_its_entry(
                stores,
                entries,
                through.ingredients,
                &request,
            );
            Ok(kept(
                changing.await?,
                UndoRecipesWriteOutcome::ComponentNotChanged,
            ))
        }
        STEP_OBJECT_KIND => {
            let step_id: StepId = id.into();
            let Some(recipe_id) = stores.recipe_of_step_for_change(step_id).await? else {
                return Ok(undone_with(gone("the step")));
            };
            let Some(recipe) = stores.find_recipe_for_change(recipe_id).await? else {
                return Ok(undone_with(gone("its recipe")));
            };
            let Some(now) = recipe.find_step(step_id).map(|step| step.content()) else {
                return Ok(undone_with(gone("the step")));
            };
            let time = |field: &str, now: Option<i64>| -> Result<Option<Option<i64>>, _> {
                if holds(entry, field) {
                    before.optional_integer(field).map(Some)
                } else {
                    Ok(Some(now))
                }
            };
            // The appliance goes back as it was held, by its identifier or as a name without an
            // appliance, both halves given together; untouched when the write did not change it.
            let held = holds(entry, "appliance") || holds(entry, "applianceId");
            let (appliance, appliance_id) = if held {
                let appliance = if holds(entry, "appliance") {
                    read_or_refuse!(before.optional_text("appliance")).map(str::to_string)
                } else {
                    now.appliance.clone()
                };
                let appliance_id = if holds(entry, "applianceId") {
                    read_or_refuse!(before.optional_uuid("applianceId")).map(Into::into)
                } else {
                    now.appliance_id
                };
                (Some(appliance), Some(appliance_id))
            } else {
                (None, None)
            };
            // An appliance deleted since a step was changed off it does not come back on it
            // (CPT-16.20): the undo is refused as `gone`, read inside the unit.
            let restored = appliance_id.flatten();
            let gone_since =
                refusal_of_an_appliance_gone(stores, through.appliances, restored).await?;
            if let Some(refusal) = gone_since {
                return Ok(undone_with(refusal));
            }
            let change = StepChange {
                text: Some(if holds(entry, "text") {
                    read_or_refuse!(before.text("text")).to_string()
                } else {
                    now.text.clone()
                }),
                working_time: read_or_refuse!(time("workingTime", now.working_time)),
                appliance,
                appliance_id,
                appliance_time: read_or_refuse!(time("applianceTime", now.appliance_time)),
                resting_time: read_or_refuse!(time("restingTime", now.resting_time)),
            };
            let changing =
                change_step::change_as_it_was(stores, entries, recipe_id, step_id, &change);
            Ok(kept(
                changing.await?,
                UndoRecipesWriteOutcome::StepNotChanged,
            ))
        }
        _ => {
            let change = CategoryChange {
                name: if holds(entry, "name") {
                    Some(read_or_refuse!(before.text("name")).to_string())
                } else {
                    None
                },
                colour: if holds(entry, "colour") {
                    Some(read_or_refuse!(before.text("colour")).to_string())
                } else {
                    None
                },
                icon: if holds(entry, "icon") {
                    Some(read_or_refuse!(before.text("icon")).to_string())
                } else {
                    None
                },
            };
            let changing =
                change_category::change_with_its_entry(stores, entries, id.into(), &change).await?;
            let (Outcome::Commit(changing) | Outcome::Undo(changing)) = changing;
            Ok(match changing {
                change_category::Changing::Changed(_) => Outcome::Commit(Ok(())),
                change_category::Changing::Refused(refusal) => Outcome::Undo(Err(Refusal {
                    outcome: UndoRecipesWriteOutcome::CategoryNotChanged(refusal.outcome),
                    message: refusal.message,
                })),
                change_category::Changing::NameTaken(_) => name_taken("category"),
            })
        }
    }
}

/// The steps of the recipe take the order they had before the move (a step added or removed since
/// is a later change, refused before), by the rules of the order of the steps, with the entry of
/// the order before and after.
async fn order_the_steps_back<S: RecipeRepository>(
    stores: &mut S,
    entries: &mut Entries,
    recipe_id: RecipeId,
    entry: &ChangeEntry,
) -> Result<Outcome<Undoing>, S::Error> {
    let order: Option<Vec<StepId>> = entry
        .fields()
        .iter()
        .find(|told| told.name() == "stepOrder")
        .and_then(|told| told.before())
        .and_then(Value::as_array)
        .and_then(|ids| {
            ids.iter()
                .map(|id| {
                    id.as_str()
                        .and_then(|text| Uuid::parse_str(text).ok())
                        .map(StepId::from)
                })
                .collect()
        });
    let Some(order) = order else {
        return Ok(undone_with(unreadable_field(entry, "stepOrder")));
    };
    let Some(recipe) = stores.find_recipe_for_change(recipe_id).await? else {
        return Ok(undone_with(gone("the recipe")));
    };
    let StepMoving { steps, moved } = recipe.steps_in_the_order(&order);
    if !moved.is_empty() {
        stores.reposition_steps(recipe_id, &moved).await?;
        entries.record(steps_reordered(recipe_id, recipe.steps(), &steps));
    }
    Ok(Outcome::Commit(Ok(())))
}
