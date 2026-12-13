use std::future::Future;

use comptoir_kernel::Name;

use crate::domain::category::{CategoryIcon, CategoryId};
use crate::domain::component::{Component, ComponentId};
use crate::domain::ingredient::{ArticleId, OfferId, VariantId};
use crate::domain::nesting::{NamedRecipe, Nesting};
use crate::domain::recipe::{NestedRecipe, Recipe, RecipeId};
use crate::domain::recipe_yield::Yield;
use crate::domain::step::{Step, StepId};

/// What adding a recipe gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RecipeAddition {
    Added,
    NameAlreadyUsed,
}

/// What replacing a recipe gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RecipeReplacement {
    Replaced,
    NameAlreadyUsed,
    UnknownRecipe,
}

/// A recipe as it is listed beside the others: its name, its yield, its category and its icon, without its
/// components. Equal to another when every field is, its name compared as written.
#[derive(Debug, Clone)]
pub struct ListedRecipe {
    pub id: RecipeId,
    pub name: Name,
    pub r#yield: Yield,
    /// The category the recipe is in, by its identifier; none when it is in none.
    pub category_id: Option<CategoryId>,
    pub icon: CategoryIcon,
}

impl PartialEq for ListedRecipe {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
            && self.name.value() == other.name.value()
            && self.r#yield == other.r#yield
            && self.category_id == other.category_id
            && self.icon == other.icon
    }
}

impl Eq for ListedRecipe {}

/// A step that has an appliance, read with the recipe it is a step of, by its identifier and its
/// name as it is written: what the appliances of the steps are read and linked by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepOfARecipe {
    pub recipe: NamedRecipe,
    pub step: Step,
}

impl From<&Recipe> for ListedRecipe {
    fn from(recipe: &Recipe) -> Self {
        Self {
            id: recipe.id(),
            name: recipe.name().clone(),
            r#yield: recipe.r#yield().clone(),
            category_id: recipe.category_id(),
            icon: recipe.icon(),
        }
    }
}

/// The recipes as a use case reads them outside any write unit. It offers no write, so that a
/// write made without its entry in the change journal does not compile:
///
/// ```compile_fail
/// # use comptoir_recipes::{Recipe, RecipeReading};
/// async fn adds(recipes: &impl RecipeReading, recipe: &Recipe) {
///     let _ = recipes.add_recipe(recipe).await;
/// }
/// ```
///
/// ```compile_fail
/// # use comptoir_recipes::{Recipe, RecipeReading};
/// async fn replaces(recipes: &impl RecipeReading, recipe: &Recipe) {
///     let _ = recipes.replace_recipe(recipe).await;
/// }
/// ```
///
/// ```compile_fail
/// # use comptoir_recipes::{RecipeId, RecipeReading};
/// async fn removes(recipes: &impl RecipeReading, id: RecipeId) {
///     let _ = recipes.remove_recipe(id).await;
/// }
/// ```
///
/// ```compile_fail
/// # use comptoir_recipes::{Component, RecipeId, RecipeReading};
/// async fn adds_a_component(recipes: &impl RecipeReading, id: RecipeId, component: &Component) {
///     let _ = recipes.add_component(id, component).await;
/// }
/// ```
///
/// ```compile_fail
/// # use comptoir_recipes::{Component, RecipeId, RecipeReading};
/// async fn replaces_a_component(recipes: &impl RecipeReading, id: RecipeId, component: &Component) {
///     let _ = recipes.replace_component(id, component).await;
/// }
/// ```
///
/// ```compile_fail
/// # use comptoir_recipes::{ComponentId, RecipeId, RecipeReading};
/// async fn removes_a_component(recipes: &impl RecipeReading, id: RecipeId, component: ComponentId) {
///     let _ = recipes.remove_component(id, component).await;
/// }
/// ```
///
/// ```compile_fail
/// # use comptoir_recipes::{RecipeId, RecipeReading, Step};
/// async fn adds_a_step(recipes: &impl RecipeReading, id: RecipeId, step: &Step) {
///     let _ = recipes.add_step(id, step).await;
/// }
/// ```
///
/// ```compile_fail
/// # use comptoir_recipes::{RecipeId, RecipeReading, Step};
/// async fn replaces_a_step(recipes: &impl RecipeReading, id: RecipeId, step: &Step) {
///     let _ = recipes.replace_step(id, step).await;
/// }
/// ```
///
/// ```compile_fail
/// # use comptoir_recipes::{RecipeId, RecipeReading, StepId};
/// async fn removes_a_step(recipes: &impl RecipeReading, id: RecipeId, step: StepId) {
///     let _ = recipes.remove_step(id, step).await;
/// }
/// ```
///
/// ```compile_fail
/// # use comptoir_recipes::{RecipeId, RecipeReading, Step};
/// async fn repositions_steps(recipes: &impl RecipeReading, id: RecipeId, steps: &[Step]) {
///     let _ = recipes.reposition_steps(id, steps).await;
/// }
/// ```
///
/// ```compile_fail
/// # use comptoir_recipes::{RecipeId, RecipeReading};
/// async fn reads_for_a_change(recipes: &impl RecipeReading, id: RecipeId) {
///     let _ = recipes.find_recipe_for_change(id).await;
/// }
/// ```
pub trait RecipeReading {
    type Error;

    /// The recipe with its components and its steps in their order.
    fn find_recipe(
        &self,
        id: RecipeId,
    ) -> impl Future<Output = Result<Option<Recipe>, Self::Error>>;

    /// The recipe that has the name, whatever the case of its letters, as it is listed.
    fn find_recipe_by_name(
        &self,
        name: &Name,
    ) -> impl Future<Output = Result<Option<ListedRecipe>, Self::Error>>;

    /// Every recipe as it is listed, in no order that is promised.
    fn list_recipes(&self) -> impl Future<Output = Result<Vec<ListedRecipe>, Self::Error>>;

    /// The recipes the components of a recipe nest, each once, as a recipe reads one before it
    /// holds it, in no order that is promised, all in one read so that an adapter reads them as
    /// they are at one time. It fails when an identifier has no recipe: a component keeps the
    /// recipe it nests from deletion, so only a store kept corrupted meets it.
    fn nested_recipes_of_components(
        &self,
        ids: &[RecipeId],
    ) -> impl Future<Output = Result<Vec<NestedRecipe>, Self::Error>>;

    /// The recipe that has the identifier and every recipe it contains, at any depth, each once
    /// with its components and its steps however many paths lead to it, in no order that is
    /// promised, all in one read so that an adapter reads them as they are at one time, in as
    /// many statements whatever the number of recipes. None when no recipe has the identifier.
    fn find_recipe_and_every_recipe_below(
        &self,
        id: RecipeId,
    ) -> impl Future<Output = Result<Vec<Recipe>, Self::Error>>;

    /// Every recipe with its components and its steps, in no order that is promised, all in one
    /// read so that an adapter reads them as they are at one time, in as many statements whatever
    /// the number of recipes.
    fn list_recipes_with_components(
        &self,
    ) -> impl Future<Output = Result<Vec<Recipe>, Self::Error>>;

    /// The recipes that hold the recipe as a component, directly, each once however many of its
    /// components are the recipe, in the order of their names whatever the case of their letters:
    /// what the unit that changes a recipe asks of the stores, read here outside any unit.
    fn recipes_holding(
        &self,
        id: RecipeId,
    ) -> impl Future<Output = Result<Vec<NamedRecipe>, Self::Error>>;

    /// Every step that has an appliance, an appliance of the venue or a name without an
    /// appliance, with its recipe, in no order that is promised, in one read whatever the number of
    /// recipes.
    fn steps_with_an_appliance(
        &self,
    ) -> impl Future<Output = Result<Vec<StepOfARecipe>, Self::Error>>;
}

/// The recipes and their components as a use case writes them, a port of the stores of a write
/// unit, where a write is kept with its entry in the change journal. Every use case that writes a
/// recipe or one of its components first reads the recipe for a change. Its methods name their
/// object, so that one type of stores implements the ports of every object.
pub trait RecipeRepository {
    type Error;

    /// The recipe with its components and its steps as it is now, kept from any other change
    /// until the unit ends, so that two changes each journal the true value before and two
    /// components or two steps added each get a position of their own.
    fn find_recipe_for_change(
        &mut self,
        id: RecipeId,
    ) -> impl Future<Output = Result<Option<Recipe>, Self::Error>>;

    /// The recipe a component of the recipe read for a change nests, as a recipe reads it before
    /// it holds it. It fails when no recipe has the identifier: the component keeps it from
    /// deletion, so only a store kept corrupted meets it.
    fn nested_recipe_of_component_for_change(
        &mut self,
        id: RecipeId,
    ) -> impl Future<Output = Result<NestedRecipe, Self::Error>>;

    /// The recipe as it is now, without its components, kept from deletion and from a change
    /// until the unit ends, so that a component never lacks the recipe it nests and is dosed in
    /// the dimension of the yield that recipe keeps. None when no recipe has the identifier.
    fn find_nested_recipe_kept_from_deletion(
        &mut self,
        id: RecipeId,
    ) -> impl Future<Output = Result<Option<NestedRecipe>, Self::Error>>;

    /// The recipes components nest, each once, as a recipe reads one before it holds it, in no
    /// order that is promised, all in one read through the stores, so that a read transaction
    /// reads them at its one time. It fails when an identifier has no recipe: a component keeps
    /// the recipe it nests from deletion, so only a store kept corrupted meets it.
    fn nested_recipes_of_components_for_change(
        &mut self,
        ids: &[RecipeId],
    ) -> impl Future<Output = Result<Vec<NestedRecipe>, Self::Error>>;

    /// What a recipe contains: one nesting for every recipe it holds as a component, and for
    /// every one those hold, at any depth, each once however many components make it. None for a
    /// recipe that holds no other, and for an identifier no recipe has. Read inside the unit that
    /// adds a nested recipe: a write unit holds the write lock of SQLite from its start, so two
    /// additions that could close a cycle between them follow each other, and the second reads
    /// the nesting the first kept.
    fn nestings_below(
        &mut self,
        id: RecipeId,
    ) -> impl Future<Output = Result<Vec<Nesting>, Self::Error>>;

    /// The recipes that hold the recipe as a component, directly, each once however many of its
    /// components are the recipe, in the order of their names whatever the case of their letters.
    /// Asked by the unit that changes the recipe, after reading it for a change.
    fn recipes_holding_for_change(
        &mut self,
        id: RecipeId,
    ) -> impl Future<Output = Result<Vec<NamedRecipe>, Self::Error>>;

    /// The recipes that have the article among their components, each once however many of its
    /// components are the article, in the order of their names whatever the case of their
    /// letters: none when no recipe uses it. Purchasing asks it, through the app crate, before the
    /// article is deleted or becomes packaging, inside the unit that holds the article, and to
    /// show where the article is used (CPT-07.31).
    fn recipes_using_article(
        &mut self,
        id: ArticleId,
    ) -> impl Future<Output = Result<Vec<NamedRecipe>, Self::Error>>;

    /// The recipes, each once, one of whose ingredients is pinned on the offer, in the order of
    /// their names whatever the case of their letters: none when no recipe is. Purchasing asks it,
    /// through the app crate, before the offer is deleted, inside the unit that holds its article.
    fn recipes_pinned_on_offer(
        &mut self,
        id: OfferId,
    ) -> impl Future<Output = Result<Vec<NamedRecipe>, Self::Error>>;

    /// The recipes, each once, one of whose ingredients asks for the variant, in the order of
    /// their names whatever the case of their letters: none when no recipe does. Purchasing asks
    /// it, through the app crate, before the variant is deleted, inside the unit that holds its
    /// article.
    fn recipes_asking_for_variant(
        &mut self,
        id: VariantId,
    ) -> impl Future<Output = Result<Vec<NamedRecipe>, Self::Error>>;

    /// Points every component that names the article `from` at the article `to`, and nothing
    /// else: every other field of each is kept, its recipe, its quantity, its note, its loss, the
    /// offer it is pinned on, the variant it asks for, whether it is on demand and its position.
    /// Gives the components it pointed, in the order of their identifiers: none when no component
    /// names `from`. Purchasing asks it, through the app crate, in the unit that merges two
    /// articles, under the lock that unit holds on both (CPT-15.10). On a database it fails when
    /// it points a component at an article that is not kept, as the foreign key of the table
    /// refuses it; with no component naming `from`, it points none and fails for none.
    fn point_components_at_article(
        &mut self,
        from: ArticleId,
        to: ArticleId,
    ) -> impl Future<Output = Result<Vec<ComponentId>, Self::Error>>;

    /// Points the component of this identifier at the article `to`, and nothing else: every other
    /// field of it is kept, as `point_components_at_article` keeps them. What the undo of a merge
    /// asks, in its unit, for each component the merge pointed (CPT-16.18). Only a component of
    /// an article is pointed: false when no component has the identifier, or when it nests a
    /// recipe, which is left as it is. On a database it fails when `to` is not kept, as the foreign
    /// key of the table refuses it.
    fn point_component_at_article(
        &mut self,
        id: ComponentId,
        to: ArticleId,
    ) -> impl Future<Output = Result<bool, Self::Error>>;

    /// Every step that has an appliance, with its recipe, in no order that is promised, kept from
    /// any other change until the unit ends: what the unit that links the steps of a name to an
    /// appliance reads before it changes them.
    fn steps_with_an_appliance_for_change(
        &mut self,
    ) -> impl Future<Output = Result<Vec<StepOfARecipe>, Self::Error>>;

    /// The recipe the component is a line of, by its identifier, read inside the unit that undoes
    /// a change of the component, whose entry does not name its recipe, before it reads that
    /// recipe for a change. None when no recipe has a component with the identifier.
    fn recipe_of_component_for_change(
        &mut self,
        id: ComponentId,
    ) -> impl Future<Output = Result<Option<RecipeId>, Self::Error>>;

    /// The recipe the step is a step of, by its identifier, read inside the unit that undoes a
    /// change of the step, whose entry does not name its recipe, before it reads that recipe for a
    /// change. None when no recipe has a step with the identifier.
    fn recipe_of_step_for_change(
        &mut self,
        id: StepId,
    ) -> impl Future<Output = Result<Option<RecipeId>, Self::Error>>;

    /// Keeps the recipe, which has no component yet, unless one has its name already, whatever
    /// the case of its letters. The repository itself holds that a name belongs to one recipe. It
    /// fails when the recipe is in a category that is not kept, as the foreign key of the table.
    fn add_recipe(
        &mut self,
        recipe: &Recipe,
    ) -> impl Future<Output = Result<RecipeAddition, Self::Error>>;

    /// Keeps the name, the yield and the category of the recipe in the place of those of the one
    /// that has its identifier, unless another has its name already, and says so when none has
    /// the identifier, so that nothing is journaled for a change that did not happen. It writes no
    /// component. It fails when the recipe is in a category that is not kept: the unit read the
    /// category kept from deletion before, so only a fault meets it.
    fn replace_recipe(
        &mut self,
        recipe: &Recipe,
    ) -> impl Future<Output = Result<RecipeReplacement, Self::Error>>;

    /// Removes the recipe, read for a change before by the unit, once its components and its
    /// steps are removed. It fails when no recipe has the identifier, as `replace_component` does,
    /// and when the recipe still has a component or a step, or another recipe holds it, as the
    /// foreign keys of its table, which have no cascade, refuse it.
    fn remove_recipe(&mut self, id: RecipeId) -> impl Future<Output = Result<(), Self::Error>>;

    /// Keeps the component among those of the recipe, read for a change before by the unit.
    fn add_component(
        &mut self,
        recipe_id: RecipeId,
        component: &Component,
    ) -> impl Future<Output = Result<(), Self::Error>>;

    /// Keeps the quantity, the note and the loss of the component in the place of those of the
    /// component of the recipe that has its identifier. It fails when the recipe has none: the
    /// unit read the component under the lock of its recipe, so only a fault meets it.
    fn replace_component(
        &mut self,
        recipe_id: RecipeId,
        component: &Component,
    ) -> impl Future<Output = Result<(), Self::Error>>;

    /// Removes the component of the recipe; no other moves. It fails when the recipe has none,
    /// as `replace_component` does.
    fn remove_component(
        &mut self,
        recipe_id: RecipeId,
        component_id: ComponentId,
    ) -> impl Future<Output = Result<(), Self::Error>>;

    /// Keeps the step among those of the recipe, read for a change before by the unit, at the
    /// position it has.
    fn add_step(
        &mut self,
        recipe_id: RecipeId,
        step: &Step,
    ) -> impl Future<Output = Result<(), Self::Error>>;

    /// Keeps the text, the times and the appliance of the step in the place of those of the step
    /// of the recipe that has its identifier; its position stays. It fails when the recipe has none: the unit
    /// read the step under the lock of its recipe, so only a fault meets it.
    fn replace_step(
        &mut self,
        recipe_id: RecipeId,
        step: &Step,
    ) -> impl Future<Output = Result<(), Self::Error>>;

    /// Removes the step of the recipe; it moves no other. It fails when the recipe has none, as
    /// `replace_step` does.
    fn remove_step(
        &mut self,
        recipe_id: RecipeId,
        step_id: StepId,
    ) -> impl Future<Output = Result<(), Self::Error>>;

    /// Keeps the steps of the recipe given at their positions, and nothing else of them, all at
    /// once, so that two steps never hold one position on the way. It fails when one is not a
    /// step of the recipe, as `replace_step` does.
    fn reposition_steps(
        &mut self,
        recipe_id: RecipeId,
        steps: &[Step],
    ) -> impl Future<Output = Result<(), Self::Error>>;
}
