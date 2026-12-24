use comptoir_journal::testing::{InMemoryFailure, InMemoryJournal, InMemoryWriteUnit};
use comptoir_journal::{
    ChangeAction, DeletionReading, Entries, FieldChange, ObjectChange, OwnedBy, UnitOfADeletion,
    WriteId, WriteToUndo, WriteToUndoReading,
};
use comptoir_kernel::{IdGenerator, Name};
use serde_json::json;

use std::cmp::Ordering;
use std::marker::PhantomData;

use crate::domain::channel::in_the_order_of_their_names;
use crate::{
    Appliance, ApplianceId, ApplianceReading, Appliances, Article, ArticleId, Category,
    CategoryAddition, CategoryDescription, CategoryId, CategoryReading, CategoryReplacement,
    CategoryRepository, Component, ComponentContent, ComponentDescription, ComponentHeldContent,
    ComponentId, Ingredient, IngredientReading, Ingredients, ListedRecipe, NamedChannel,
    NamedRecipe, NestedRecipe, Nesting, OfferId, Recipe, RecipeAddition, RecipeDescription,
    RecipeId, RecipeReading, RecipeReplacement, RecipeRepository, RecipeSales, SalesNotCopied,
    Step, StepDescription, StepId, StepOfARecipe, VariantId, YieldDescription,
};
use comptoir_kernel::folded_for_a_search;

/// The stores of Recipes in memory, as the tables of the database will be: the recipes, the
/// components and the steps each with its recipe, and the categories, in the order they were kept,
/// behind one in-memory write unit of the journal, which reads them outside a unit too. They
/// implement every port of the stores. What a test keeps before the unit is composed is given to
/// `holding_recipe` and `holding_category`: once the unit holds them, they are written only
/// through a unit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InMemoryRecipes {
    recipes: Vec<RecipeDescription>,
    components: Vec<(RecipeId, ComponentDescription)>,
    steps: Vec<(RecipeId, StepDescription)>,
    categories: Vec<CategoryDescription>,
    /// The journal of the unit, read inside a unit by the undo of a deletion and of a write.
    journal: InMemoryJournal,
}

fn description_of_recipe(recipe: &Recipe) -> RecipeDescription {
    RecipeDescription {
        id: recipe.id(),
        name: recipe.name().value().to_string(),
        r#yield: YieldDescription {
            quantity: recipe.r#yield().quantity().clone(),
            noun: recipe.r#yield().noun().map(str::to_string),
        },
        category_id: recipe.category_id(),
        icon: Some(recipe.icon().name().to_string()),
        category_icon: None,
        piece_weight_after_baking: recipe.piece_weight_after_baking().cloned(),
        without_nutrition_values: recipe.without_nutrition_values(),
    }
}

fn description_of_category(category: &Category) -> CategoryDescription {
    CategoryDescription {
        id: category.id(),
        name: category.name().value().to_string(),
        colour: category.colour().name().to_string(),
        icon: category.icon().name().to_string(),
        position: category.position(),
    }
}

fn description_of_component(component: &Component) -> ComponentDescription {
    let (content, loss) = match component.content() {
        ComponentHeldContent::Ingredient {
            article_id, loss, ..
        } => (
            ComponentContent::Ingredient {
                article_id: *article_id,
            },
            loss.as_ref().map(|loss| loss.percentage().clone()),
        ),
        ComponentHeldContent::Recipe { nested_recipe_id } => (
            ComponentContent::Recipe {
                nested_recipe_id: *nested_recipe_id,
            },
            None,
        ),
    };
    ComponentDescription {
        id: component.id(),
        content,
        quantity: component.quantity().clone(),
        note: component.note().map(str::to_string),
        loss,
        offer_id: component.offer_id(),
        variant_id: component.variant_id(),
        on_demand: component.is_on_demand(),
        position: component.position(),
    }
}

fn description_of_step(step: &Step) -> StepDescription {
    StepDescription {
        id: step.id(),
        content: step.content(),
        position: step.position(),
    }
}

/// The recipes in an order a read promises none of: the first given last, so that it is neither
/// the order they were reached or kept in nor its reverse, and what orders them is the use case.
fn in_no_order_promised(mut recipes: Vec<Recipe>) -> Vec<Recipe> {
    if !recipes.is_empty() {
        recipes.rotate_left(1);
    }
    recipes
}

fn nested_recipe_of(recipe: &Recipe) -> NestedRecipe {
    NestedRecipe {
        id: recipe.id(),
        name: recipe.name().clone(),
        r#yield: recipe.r#yield().clone(),
        category_id: recipe.category_id(),
        icon: recipe.icon(),
    }
}

/// The identifiers given, each once, in the order first given.
fn each_once<Id: Copy + PartialEq>(ids: &[Id]) -> impl Iterator<Item = Id> {
    let mut met: Vec<Id> = Vec::with_capacity(ids.len());
    for &id in ids {
        if !met.contains(&id) {
            met.push(id);
        }
    }
    met.into_iter()
}

fn failure(message: String) -> InMemoryFailure {
    InMemoryFailure(message)
}

/// The failure of a read of a recipe a component nests and that is not kept.
fn not_kept(id: RecipeId) -> InMemoryFailure {
    failure(format!(
        "a component is kept in memory without the recipe {id} it nests"
    ))
}

impl InMemoryRecipes {
    /// These stores with the recipe, its components and its steps kept, as if they had been
    /// written: its steps from the last, so that the order they are kept in is not theirs.
    pub fn holding_recipe(mut self, recipe: &Recipe) -> Self {
        self.recipes.push(description_of_recipe(recipe));
        let components = recipe.components().iter().map(description_of_component);
        self.components
            .extend(components.map(|component| (recipe.id(), component)));
        let steps = recipe.steps().iter().rev().map(description_of_step);
        self.steps.extend(steps.map(|step| (recipe.id(), step)));
        self
    }

    /// The recipe with its components and its steps, as the domain reads it back, or the failure
    /// of a row it refuses.
    fn recipe(&self, description: &RecipeDescription) -> Result<Recipe, InMemoryFailure> {
        let of_the_recipe = self
            .components
            .iter()
            .filter(|(id, _)| *id == description.id);
        let components: Vec<ComponentDescription> = of_the_recipe
            .map(|(_, component)| component.clone())
            .collect();
        let steps: Vec<StepDescription> = self
            .steps
            .iter()
            .filter(|(id, _)| *id == description.id)
            .map(|(_, step)| step.clone())
            .collect();
        Recipe::of(description, &components, &steps).map_err(|refusal| {
            failure(format!(
                "the recipe {} is kept in memory refused: {}",
                description.id, refusal.message
            ))
        })
    }

    fn find(&self, id: RecipeId) -> Result<Option<Recipe>, InMemoryFailure> {
        let found = self.recipes.iter().find(|recipe| recipe.id == id);
        found
            .map(|description| self.recipe(description))
            .transpose()
    }

    fn all(&self) -> Result<Vec<Recipe>, InMemoryFailure> {
        let recipes = self.recipes.iter();
        recipes
            .map(|description| self.recipe(description))
            .collect()
    }

    /// Every step that has an appliance with its recipe, the last kept first, so that the order
    /// is not the one they were kept in.
    fn steps_with_an_appliance(&self) -> Result<Vec<StepOfARecipe>, InMemoryFailure> {
        let mut steps: Vec<StepOfARecipe> = Vec::new();
        for recipe in self.all()?.iter().rev() {
            let named = NamedRecipe {
                id: recipe.id(),
                name: recipe.name().value().to_string(),
            };
            let with_an_appliance = recipe
                .steps()
                .iter()
                .filter(|step| step.appliance().is_some());
            steps.extend(with_an_appliance.map(|step| StepOfARecipe {
                recipe: named.clone(),
                step: step.clone(),
            }));
        }
        Ok(steps)
    }

    fn listed(&self) -> Result<Vec<ListedRecipe>, InMemoryFailure> {
        let all = self.all()?;
        Ok(all.iter().map(ListedRecipe::from).collect())
    }

    /// The recipe that has the identifier and every recipe it contains, each once, in the order
    /// first reached; none when no recipe has the identifier. It fails when a component nests a
    /// recipe that is not kept, as the adapter of the database does.
    fn every_recipe_from(&self, id: RecipeId) -> Result<Vec<Recipe>, InMemoryFailure> {
        let Some(first) = self.find(id)? else {
            return Ok(Vec::new());
        };
        let mut reached: Vec<Recipe> = vec![first];
        let mut index = 0;
        while let Some(recipe) = reached.get(index) {
            index += 1;
            let nested_ids: Vec<RecipeId> = recipe
                .components()
                .iter()
                .filter_map(Component::nested_recipe_id)
                .collect();
            for nested_id in nested_ids {
                if !reached.iter().any(|recipe| recipe.id() == nested_id) {
                    reached.push(self.nested_recipe(nested_id)?);
                }
            }
        }
        Ok(reached)
    }

    /// Every recipe; it fails when a component nests a recipe that is not kept, as the adapter of
    /// the database does.
    fn all_with_every_recipe_nested(&self) -> Result<Vec<Recipe>, InMemoryFailure> {
        let all = self.all()?;
        for recipe in &all {
            let nested_ids = recipe
                .components()
                .iter()
                .filter_map(Component::nested_recipe_id);
            for nested_id in nested_ids {
                if !all.iter().any(|one| one.id() == nested_id) {
                    return Err(not_kept(nested_id));
                }
            }
        }
        Ok(all)
    }

    /// The recipe a component nests, with its components; it fails when it is not kept.
    fn nested_recipe(&self, id: RecipeId) -> Result<Recipe, InMemoryFailure> {
        self.find(id)?.ok_or_else(|| not_kept(id))
    }

    fn nestings_from(&self, id: RecipeId) -> Result<Vec<Nesting>, InMemoryFailure> {
        let all = self.every_recipe_from(id)?;
        let named = |recipe: &Recipe| NamedRecipe {
            id: recipe.id(),
            name: recipe.name().value().to_string(),
        };
        let mut nestings = Vec::new();
        for holder in &all {
            let nested_ids = holder
                .components()
                .iter()
                .filter_map(Component::nested_recipe_id);
            for nested_id in each_once(&nested_ids.collect::<Vec<_>>()) {
                if let Some(nested) = all.iter().find(|recipe| recipe.id() == nested_id) {
                    nestings.push(Nesting {
                        holder: named(holder),
                        nested: named(nested),
                    });
                }
            }
        }
        Ok(nestings)
    }

    /// The recipes that have a component that answers the test, each once, in the order of their
    /// names whatever the case of their letters.
    fn named_having(
        &self,
        test: impl Fn(&Component) -> bool,
    ) -> Result<Vec<NamedRecipe>, InMemoryFailure> {
        let mut having: Vec<Recipe> = self.all()?;
        having.retain(|recipe| recipe.components().iter().any(&test));
        having.sort_by(|first, second| Ordering::from(first.name().compare(second.name())));
        let named = having.iter().map(|recipe| NamedRecipe {
            id: recipe.id(),
            name: recipe.name().value().to_string(),
        });
        Ok(named.collect())
    }

    fn holding(&self, id: RecipeId) -> Result<Vec<NamedRecipe>, InMemoryFailure> {
        self.named_having(|component| component.nested_recipe_id() == Some(id))
    }

    fn named(&self, name: &Name) -> Result<Option<ListedRecipe>, InMemoryFailure> {
        let listed = self.listed()?;
        Ok(listed
            .into_iter()
            .find(|recipe| recipe.name.is_same_as(name)))
    }

    fn nested(&self, id: RecipeId) -> Result<NestedRecipe, InMemoryFailure> {
        self.nested_recipe(id)
            .map(|recipe| nested_recipe_of(&recipe))
    }

    fn component_at(
        &self,
        recipe_id: RecipeId,
        component_id: ComponentId,
    ) -> Result<usize, InMemoryFailure> {
        let at = self
            .components
            .iter()
            .position(|(id, component)| *id == recipe_id && component.id == component_id);
        at.ok_or_else(|| {
            failure(format!(
                "the recipe {recipe_id} has no component {component_id} in memory"
            ))
        })
    }
}

impl InMemoryRecipes {
    /// These stores, reading the journal of the unit composed on it (`InMemoryWriteUnit::on`),
    /// as the undo of a deletion and of a write read it inside a unit.
    pub fn reading(mut self, journal: InMemoryJournal) -> Self {
        self.journal = journal;
        self
    }

    /// The recipes in the category, each once, in the order of their names whatever the case of
    /// their letters.
    fn named_in_category(&self, id: CategoryId) -> Result<Vec<NamedRecipe>, InMemoryFailure> {
        let mut in_it: Vec<Recipe> = self.all()?;
        in_it.retain(|recipe| recipe.category_id() == Some(id));
        in_it.sort_by(|first, second| Ordering::from(first.name().compare(second.name())));
        let named = in_it.iter().map(|recipe| NamedRecipe {
            id: recipe.id(),
            name: recipe.name().value().to_string(),
        });
        Ok(named.collect())
    }

    /// These stores with the category kept, as if it had been written.
    pub fn holding_category(mut self, category: &Category) -> Self {
        self.categories.push(description_of_category(category));
        self
    }

    /// Every category, as the domain reads it back, in the order of their places, or the failure
    /// of a row it refuses.
    fn categories_in_order(&self) -> Result<Vec<Category>, InMemoryFailure> {
        let mut categories = self
            .categories
            .iter()
            .map(|description| {
                Category::define(description).map_err(|refusal| {
                    failure(format!(
                        "the category {} is kept in memory refused: {}",
                        description.id, refusal.message
                    ))
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        categories.sort_by_key(Category::position);
        Ok(categories)
    }

    fn category(&self, id: CategoryId) -> Result<Option<Category>, InMemoryFailure> {
        let categories = self.categories_in_order()?;
        Ok(categories.into_iter().find(|category| category.id() == id))
    }

    fn category_named(&self, name: &Name) -> Result<Option<Category>, InMemoryFailure> {
        let categories = self.categories_in_order()?;
        Ok(categories
            .into_iter()
            .find(|category| category.name().is_same_as(name)))
    }

    fn category_at(&self, id: CategoryId) -> Result<usize, InMemoryFailure> {
        let at = self.categories.iter().position(|kept| kept.id == id);
        at.ok_or_else(|| failure(format!("the category {id} is not kept in memory")))
    }

    /// As the unique constraint of the table: no two categories at one place.
    fn each_category_at_its_own_place(&self) -> Result<(), InMemoryFailure> {
        let mut positions: Vec<i64> = self
            .categories
            .iter()
            .map(|category| category.position)
            .collect();
        positions.sort_unstable();
        if positions.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(failure(
                "two categories are kept in memory at one place".to_string(),
            ));
        }
        Ok(())
    }

    /// As the foreign key of the table: a recipe is in a category kept, or in none.
    fn in_a_category_kept(&self, recipe: &Recipe) -> Result<(), InMemoryFailure> {
        match recipe.category_id() {
            Some(category_id) if self.category(category_id)?.is_none() => Err(failure(format!(
                "the recipe {} is kept in memory in a category that is not kept",
                recipe.id()
            ))),
            _ => Ok(()),
        }
    }

    fn step_at(&self, recipe_id: RecipeId, step_id: StepId) -> Result<usize, InMemoryFailure> {
        let at = self
            .steps
            .iter()
            .position(|(id, step)| *id == recipe_id && step.id == step_id);
        at.ok_or_else(|| {
            failure(format!(
                "the recipe {recipe_id} has no step {step_id} in memory"
            ))
        })
    }

    /// As the unique constraint of the table: no two steps of a recipe at one position.
    fn each_step_at_its_own_position(&self, recipe_id: RecipeId) -> Result<(), InMemoryFailure> {
        let mut positions: Vec<i64> = self
            .steps
            .iter()
            .filter(|(id, _)| *id == recipe_id)
            .map(|(_, step)| step.position)
            .collect();
        positions.sort_unstable();
        if positions.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(failure(format!(
                "two steps of the recipe {recipe_id} are kept in memory at one position"
            )));
        }
        Ok(())
    }
}

/// In memory the units run one after the other: reading inside one is reading alone.
impl RecipeRepository for InMemoryRecipes {
    type Error = InMemoryFailure;

    async fn find_recipe_for_change(
        &mut self,
        id: RecipeId,
    ) -> Result<Option<Recipe>, InMemoryFailure> {
        self.find(id)
    }

    async fn nested_recipe_of_component_for_change(
        &mut self,
        id: RecipeId,
    ) -> Result<NestedRecipe, InMemoryFailure> {
        self.nested(id)
    }

    async fn find_nested_recipe_kept_from_deletion(
        &mut self,
        id: RecipeId,
    ) -> Result<Option<NestedRecipe>, InMemoryFailure> {
        Ok(self.find(id)?.as_ref().map(nested_recipe_of))
    }

    async fn nested_recipes_of_components_for_change(
        &mut self,
        ids: &[RecipeId],
    ) -> Result<Vec<NestedRecipe>, InMemoryFailure> {
        each_once(ids).map(|id| self.nested(id)).collect()
    }

    async fn nestings_below(&mut self, id: RecipeId) -> Result<Vec<Nesting>, InMemoryFailure> {
        self.nestings_from(id)
    }

    async fn recipes_holding_for_change(
        &mut self,
        id: RecipeId,
    ) -> Result<Vec<NamedRecipe>, InMemoryFailure> {
        self.holding(id)
    }

    async fn recipes_using_article(
        &mut self,
        id: ArticleId,
    ) -> Result<Vec<NamedRecipe>, InMemoryFailure> {
        self.named_having(|component| component.article_id() == Some(id))
    }

    async fn recipes_pinned_on_offer(
        &mut self,
        id: OfferId,
    ) -> Result<Vec<NamedRecipe>, InMemoryFailure> {
        self.named_having(|component| component.offer_id() == Some(id))
    }

    async fn recipes_asking_for_variant(
        &mut self,
        id: VariantId,
    ) -> Result<Vec<NamedRecipe>, InMemoryFailure> {
        self.named_having(|component| component.variant_id() == Some(id))
    }

    /// The stores in memory ask no article of a component: no article `to` is refused here.
    async fn point_components_at_article(
        &mut self,
        from: ArticleId,
        to: ArticleId,
    ) -> Result<Vec<ComponentId>, InMemoryFailure> {
        let mut pointed = Vec::new();
        for (_, component) in &mut self.components {
            if let ComponentContent::Ingredient { article_id } = &mut component.content
                && *article_id == from
            {
                *article_id = to;
                pointed.push(component.id);
            }
        }
        pointed.sort_by_key(|id| uuid::Uuid::from(*id));
        Ok(pointed)
    }

    /// The stores in memory ask no article of a component: no article `to` is refused here.
    async fn point_component_at_article(
        &mut self,
        id: ComponentId,
        to: ArticleId,
    ) -> Result<bool, InMemoryFailure> {
        for (_, component) in &mut self.components {
            if component.id == id
                && let ComponentContent::Ingredient { article_id } = &mut component.content
            {
                *article_id = to;
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// As the table: a name belongs to one recipe, then an identifier is never met twice.
    async fn steps_with_an_appliance_for_change(
        &mut self,
    ) -> Result<Vec<StepOfARecipe>, InMemoryFailure> {
        self.steps_with_an_appliance()
    }

    async fn add_recipe(&mut self, recipe: &Recipe) -> Result<RecipeAddition, InMemoryFailure> {
        self.in_a_category_kept(recipe)?;
        if self.named(recipe.name())?.is_some() {
            return Ok(RecipeAddition::NameAlreadyUsed);
        }
        if self.recipes.iter().any(|kept| kept.id == recipe.id()) {
            let id = recipe.id();
            return Err(failure(format!(
                "the recipe {id} is already kept in memory"
            )));
        }
        self.recipes.push(description_of_recipe(recipe));
        Ok(RecipeAddition::Added)
    }

    async fn replace_recipe(
        &mut self,
        recipe: &Recipe,
    ) -> Result<RecipeReplacement, InMemoryFailure> {
        let Some(at) = self.recipes.iter().position(|kept| kept.id == recipe.id()) else {
            return Ok(RecipeReplacement::UnknownRecipe);
        };
        self.in_a_category_kept(recipe)?;
        let named = self.named(recipe.name())?;
        if named.is_some_and(|same_name| same_name.id != recipe.id()) {
            return Ok(RecipeReplacement::NameAlreadyUsed);
        }
        self.recipes[at] = description_of_recipe(recipe);
        Ok(RecipeReplacement::Replaced)
    }

    async fn recipe_of_component_for_change(
        &mut self,
        id: ComponentId,
    ) -> Result<Option<RecipeId>, InMemoryFailure> {
        let found = self
            .components
            .iter()
            .find(|(_, component)| component.id == id);
        Ok(found.map(|(recipe_id, _)| *recipe_id))
    }

    async fn recipe_of_step_for_change(
        &mut self,
        id: StepId,
    ) -> Result<Option<RecipeId>, InMemoryFailure> {
        let found = self.steps.iter().find(|(_, step)| step.id == id);
        Ok(found.map(|(recipe_id, _)| *recipe_id))
    }

    /// As the table, whose foreign keys have no cascade: a recipe still referred to is a fault.
    async fn remove_recipe(&mut self, id: RecipeId) -> Result<(), InMemoryFailure> {
        let Some(at) = self.recipes.iter().position(|kept| kept.id == id) else {
            return Err(failure(format!("the recipe {id} is not kept in memory")));
        };
        let has_components = self.components.iter().any(|(of, _)| *of == id);
        if has_components || self.steps.iter().any(|(of, _)| *of == id) {
            return Err(failure(format!(
                "the recipe {id} is removed in memory with its components or its steps"
            )));
        }
        if !self.holding(id)?.is_empty() {
            return Err(failure(format!(
                "the recipe {id} is removed in memory while another recipe holds it"
            )));
        }
        self.recipes.remove(at);
        Ok(())
    }

    /// As the table: a component belongs to a recipe kept, under an identifier no other has, at a
    /// position no other component of its recipe has, and nests a recipe kept that is not its own.
    async fn add_component(
        &mut self,
        recipe_id: RecipeId,
        component: &Component,
    ) -> Result<(), InMemoryFailure> {
        if !self.recipes.iter().any(|recipe| recipe.id == recipe_id) {
            let id = component.id();
            return Err(failure(format!(
                "the component {id} is added in memory to no recipe"
            )));
        }
        if self
            .components
            .iter()
            .any(|(_, kept)| kept.id == component.id())
        {
            let id = component.id();
            return Err(failure(format!(
                "the component {id} is already kept in memory"
            )));
        }
        if let Some(nested_recipe_id) = component.nested_recipe_id() {
            let id = component.id();
            if nested_recipe_id == recipe_id {
                return Err(failure(format!(
                    "the component {id} nests in memory its own recipe"
                )));
            }
            if self.find(nested_recipe_id)?.is_none() {
                return Err(failure(format!(
                    "the component {id} nests in memory a recipe that is not kept"
                )));
            }
        }
        let position_taken = self
            .components
            .iter()
            .any(|(id, kept)| *id == recipe_id && kept.position == component.position());
        if position_taken {
            return Err(failure(format!(
                "two components of the recipe {recipe_id} are kept in memory at one position"
            )));
        }
        self.components
            .push((recipe_id, description_of_component(component)));
        Ok(())
    }

    /// Writes the quantity, the note, the loss, the offer, the variant and whether it is on demand
    /// alone, as the table does.
    async fn replace_component(
        &mut self,
        recipe_id: RecipeId,
        component: &Component,
    ) -> Result<(), InMemoryFailure> {
        let at = self.component_at(recipe_id, component.id())?;
        let replacement = description_of_component(component);
        let kept = &mut self.components[at].1;
        kept.quantity = replacement.quantity;
        kept.note = replacement.note;
        kept.loss = replacement.loss;
        kept.offer_id = replacement.offer_id;
        kept.variant_id = replacement.variant_id;
        kept.on_demand = replacement.on_demand;
        Ok(())
    }

    async fn remove_component(
        &mut self,
        recipe_id: RecipeId,
        component_id: ComponentId,
    ) -> Result<(), InMemoryFailure> {
        let at = self.component_at(recipe_id, component_id)?;
        self.components.remove(at);
        Ok(())
    }

    /// As the table: a step belongs to a recipe kept, under an identifier no other has, at a
    /// position no other step of its recipe has.
    async fn add_step(&mut self, recipe_id: RecipeId, step: &Step) -> Result<(), InMemoryFailure> {
        let id = step.id();
        if !self.recipes.iter().any(|recipe| recipe.id == recipe_id) {
            return Err(failure(format!(
                "the step {id} is added in memory to no recipe"
            )));
        }
        if self.steps.iter().any(|(_, kept)| kept.id == id) {
            return Err(failure(format!("the step {id} is already kept in memory")));
        }
        self.steps.push((recipe_id, description_of_step(step)));
        self.each_step_at_its_own_position(recipe_id)
    }

    /// Writes the text, the times and the appliance alone, as the table does.
    async fn replace_step(
        &mut self,
        recipe_id: RecipeId,
        step: &Step,
    ) -> Result<(), InMemoryFailure> {
        let at = self.step_at(recipe_id, step.id())?;
        self.steps[at].1.content = step.content();
        Ok(())
    }

    async fn remove_step(
        &mut self,
        recipe_id: RecipeId,
        step_id: StepId,
    ) -> Result<(), InMemoryFailure> {
        let at = self.step_at(recipe_id, step_id)?;
        self.steps.remove(at);
        Ok(())
    }

    /// Writes the positions alone, all of them before the constraint is checked, as one statement
    /// of the table does.
    async fn reposition_steps(
        &mut self,
        recipe_id: RecipeId,
        steps: &[Step],
    ) -> Result<(), InMemoryFailure> {
        for step in steps {
            let at = self.step_at(recipe_id, step.id())?;
            self.steps[at].1.position = step.position();
        }
        self.each_step_at_its_own_position(recipe_id)
    }
}

/// In memory the units run one after the other: reading inside one is reading alone, and so the
/// writes of the order follow each other.
impl CategoryRepository for InMemoryRecipes {
    type Error = InMemoryFailure;

    async fn list_categories_for_change(&mut self) -> Result<Vec<Category>, InMemoryFailure> {
        self.categories_in_order()
    }

    async fn find_category_for_change(
        &mut self,
        id: CategoryId,
    ) -> Result<Option<Category>, InMemoryFailure> {
        self.category(id)
    }

    async fn find_category_kept_from_deletion(
        &mut self,
        id: CategoryId,
    ) -> Result<Option<Category>, InMemoryFailure> {
        self.category(id)
    }

    /// As the table: a name belongs to one category, an identifier is never met twice, and a
    /// place to one category.
    async fn add_category(
        &mut self,
        category: &Category,
    ) -> Result<CategoryAddition, InMemoryFailure> {
        if self.category_named(category.name())?.is_some() {
            return Ok(CategoryAddition::NameAlreadyUsed);
        }
        if self.categories.iter().any(|kept| kept.id == category.id()) {
            let id = category.id();
            return Err(failure(format!(
                "the category {id} is already kept in memory"
            )));
        }
        self.categories.push(description_of_category(category));
        self.each_category_at_its_own_place()?;
        Ok(CategoryAddition::Added)
    }

    /// As the table: the name, the colour and the icon alone are written, never the place.
    async fn replace_category(
        &mut self,
        category: &Category,
    ) -> Result<CategoryReplacement, InMemoryFailure> {
        let Some(at) = self
            .categories
            .iter()
            .position(|kept| kept.id == category.id())
        else {
            return Ok(CategoryReplacement::UnknownCategory);
        };
        let named = self.category_named(category.name())?;
        if named.is_some_and(|same_name| same_name.id() != category.id()) {
            return Ok(CategoryReplacement::NameAlreadyUsed);
        }
        let replacement = description_of_category(category);
        let kept = &mut self.categories[at];
        kept.name = replacement.name;
        kept.colour = replacement.colour;
        kept.icon = replacement.icon;
        Ok(CategoryReplacement::Replaced)
    }

    async fn recipes_in_category_for_change(
        &mut self,
        id: CategoryId,
    ) -> Result<Vec<NamedRecipe>, InMemoryFailure> {
        self.named_in_category(id)
    }

    /// As the table, whose foreign key of the recipes has no cascade: a category a recipe is in,
    /// or none kept, is a fault.
    async fn remove_category(&mut self, id: CategoryId) -> Result<(), InMemoryFailure> {
        let at = self.category_at(id)?;
        if !self.named_in_category(id)?.is_empty() {
            return Err(failure(format!(
                "the category {id} is removed in memory while a recipe is in it"
            )));
        }
        self.categories.remove(at);
        Ok(())
    }

    /// Writes the places alone, all of them before the constraint is checked, as one statement of
    /// the table does.
    async fn reposition_categories(
        &mut self,
        categories: &[Category],
    ) -> Result<(), InMemoryFailure> {
        for category in categories {
            let at = self.category_at(category.id())?;
            self.categories[at].position = category.position();
        }
        self.each_category_at_its_own_place()
    }
}

/// The journal of the unit, read inside it.
impl DeletionReading for InMemoryRecipes {
    type Error = InMemoryFailure;

    async fn unit_of_the_deletion_of(
        &mut self,
        object_kind: &str,
        object_id: &str,
    ) -> Result<Option<UnitOfADeletion>, InMemoryFailure> {
        self.journal
            .unit_of_the_deletion_of(object_kind, object_id)
            .await
    }
}

/// The journal of the unit, read inside it.
impl WriteToUndoReading for InMemoryRecipes {
    type Error = InMemoryFailure;

    async fn write_to_undo(
        &mut self,
        write: WriteId,
        owned: &[OwnedBy],
    ) -> Result<Option<WriteToUndo>, InMemoryFailure> {
        self.journal.write_to_undo(write, owned).await
    }
}

/// The categories as the units committed them, read outside any unit.
impl CategoryReading for InMemoryWriteUnit<InMemoryRecipes> {
    type Error = InMemoryFailure;

    async fn list_categories(&self) -> Result<Vec<Category>, InMemoryFailure> {
        self.stores().categories_in_order()
    }

    async fn find_category_by_name(
        &self,
        name: &Name,
    ) -> Result<Option<Category>, InMemoryFailure> {
        self.stores().category_named(name)
    }
}

/// The recipes as the units committed them, read outside any unit.
impl RecipeReading for InMemoryWriteUnit<InMemoryRecipes> {
    type Error = InMemoryFailure;

    async fn find_recipe(&self, id: RecipeId) -> Result<Option<Recipe>, InMemoryFailure> {
        self.stores().find(id)
    }

    async fn find_recipe_by_name(
        &self,
        name: &Name,
    ) -> Result<Option<ListedRecipe>, InMemoryFailure> {
        self.stores().named(name)
    }

    async fn list_recipes(&self) -> Result<Vec<ListedRecipe>, InMemoryFailure> {
        self.stores().listed()
    }

    async fn nested_recipes_of_components(
        &self,
        ids: &[RecipeId],
    ) -> Result<Vec<NestedRecipe>, InMemoryFailure> {
        let stores = self.stores();
        each_once(ids).map(|id| stores.nested(id)).collect()
    }

    async fn find_recipe_and_every_recipe_below(
        &self,
        id: RecipeId,
    ) -> Result<Vec<Recipe>, InMemoryFailure> {
        self.stores()
            .every_recipe_from(id)
            .map(in_no_order_promised)
    }

    async fn list_recipes_with_components(&self) -> Result<Vec<Recipe>, InMemoryFailure> {
        let all = self.stores().all_with_every_recipe_nested();
        all.map(in_no_order_promised)
    }

    async fn recipes_holding(&self, id: RecipeId) -> Result<Vec<NamedRecipe>, InMemoryFailure> {
        self.stores().holding(id)
    }

    async fn steps_with_an_appliance(&self) -> Result<Vec<StepOfARecipe>, InMemoryFailure> {
        self.stores().steps_with_an_appliance()
    }
}

/// The articles of Purchasing as the recipes read them, inside a unit and outside any, as a test
/// tells them: none until a test keeps one. It reads nothing of the stores it is given, where the
/// app crate's reads the articles of Purchasing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InMemoryIngredients {
    articles: Vec<Article>,
    offers: Vec<(ArticleId, OfferId)>,
    variants: Vec<(ArticleId, VariantId)>,
}

impl InMemoryIngredients {
    /// These articles, and this one too, in the place of the one that had its identifier.
    pub fn holding_article(mut self, article: Article) -> Self {
        self.articles.retain(|kept| kept.id != article.id);
        self.articles.push(article);
        self
    }

    /// These offers, and this one of the article too.
    pub fn holding_offer(mut self, article_id: ArticleId, offer_id: OfferId) -> Self {
        self.offers.push((article_id, offer_id));
        self
    }

    /// These variants, and this one of the article too.
    pub fn holding_variant(mut self, article_id: ArticleId, variant_id: VariantId) -> Self {
        self.variants.push((article_id, variant_id));
        self
    }

    fn find(&self, id: ArticleId) -> Option<&Article> {
        self.articles.iter().find(|article| article.id == id)
    }

    fn of_component(&self, id: ArticleId) -> Result<&Article, InMemoryFailure> {
        self.find(id).ok_or_else(|| {
            failure(format!(
                "a component is kept in memory without its article {id}"
            ))
        })
    }
}

/// In memory the units run one after the other: nothing deletes an article meanwhile.
impl<S> Ingredients<S> for InMemoryIngredients {
    type Error = InMemoryFailure;

    async fn find_article_kept_from_deletion(
        &self,
        _: &mut S,
        id: ArticleId,
    ) -> Result<Option<Article>, InMemoryFailure> {
        Ok(self.find(id).cloned())
    }

    async fn article_of_component(
        &self,
        _: &mut S,
        id: ArticleId,
    ) -> Result<Article, InMemoryFailure> {
        self.of_component(id).cloned()
    }

    async fn offer_of_article_kept_from_deletion(
        &self,
        _: &mut S,
        article_id: ArticleId,
        offer_id: OfferId,
    ) -> Result<bool, InMemoryFailure> {
        Ok(self.offers.contains(&(article_id, offer_id)))
    }

    async fn variant_of_article_kept_from_deletion(
        &self,
        _: &mut S,
        article_id: ArticleId,
        variant_id: VariantId,
    ) -> Result<bool, InMemoryFailure> {
        Ok(self.variants.contains(&(article_id, variant_id)))
    }
}

impl IngredientReading for InMemoryIngredients {
    type Error = InMemoryFailure;

    async fn ingredients_of_components(
        &self,
        ids: &[ArticleId],
    ) -> Result<Vec<Ingredient>, InMemoryFailure> {
        let ingredients = each_once(ids).map(|id| self.of_component(id).map(Ingredient::from));
        ingredients.collect()
    }
}

/// The appliances of the venue as the recipes read them, inside a unit and outside any, as a test
/// tells them: none until a test keeps one. It reads nothing of the stores it is given, where the
/// app crate's reads the appliances of Profitability. Keeping an appliance again under its
/// identifier is how a test renames it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InMemoryAppliances {
    appliances: Vec<Appliance>,
}

impl InMemoryAppliances {
    /// These appliances, and this one too, in the place of the one that had its identifier.
    pub fn holding_appliance(mut self, appliance: Appliance) -> Self {
        self.appliances.retain(|kept| kept.id != appliance.id);
        self.appliances.push(appliance);
        self
    }

    fn find(&self, id: ApplianceId) -> Option<&Appliance> {
        self.appliances.iter().find(|appliance| appliance.id == id)
    }
}

/// In memory the units run one after the other: nothing renames an appliance meanwhile.
impl<S> Appliances<S> for InMemoryAppliances {
    type Error = InMemoryFailure;

    async fn find_appliance(
        &self,
        _: &mut S,
        id: ApplianceId,
    ) -> Result<Option<Appliance>, InMemoryFailure> {
        Ok(self.find(id).cloned())
    }

    /// The names told apart as Profitability tells them, without their accents and in lower case.
    async fn find_appliance_named(
        &self,
        _: &mut S,
        name: &Name,
    ) -> Result<Option<Appliance>, InMemoryFailure> {
        let folded = folded_for_a_search(name.value());
        Ok(self
            .appliances
            .iter()
            .find(|appliance| folded_for_a_search(appliance.name.value()) == folded)
            .cloned())
    }
}

impl ApplianceReading for InMemoryAppliances {
    type Error = InMemoryFailure;

    async fn appliances_of_steps(
        &self,
        ids: &[ApplianceId],
    ) -> Result<Vec<Appliance>, InMemoryFailure> {
        let appliances = each_once(ids).map(|id| {
            self.find(id).cloned().ok_or_else(|| {
                failure(format!(
                    "a step is kept in memory without its appliance {id}"
                ))
            })
        });
        appliances.collect()
    }
}

/// Where the recipes are sold, as a test tells it: nowhere until a test sells one. It reads
/// nothing of the stores it is given, where the app crate's reads the sales of Profitability, and
/// never fails, so that it answers with the error of any adapter (`E`). A copy of the sales of a
/// recipe is journaled as Profitability journals a sale, its channel and its product alone, one
/// entry per channel in the order of their names, under an identifier taken from the ids given;
/// once a test tells it to refuse, it journals nothing and answers the refusal.
pub struct InMemoryRecipeSales<E = InMemoryFailure> {
    sold: Vec<(RecipeId, NamedChannel)>,
    refusal: Option<String>,
    error: PhantomData<fn() -> E>,
}

/// The kind of object a sale is in the change journal, as Profitability journals it.
const SALE_OBJECT_KIND: &str = "sale";

impl<E> InMemoryRecipeSales<E> {
    /// These sales, and the recipe sold on these channels too, in the order told.
    pub fn sold_on(mut self, recipe_id: RecipeId, channels: &[NamedChannel]) -> Self {
        let told = channels.iter().map(|channel| (recipe_id, channel.clone()));
        self.sold.extend(told);
        self
    }

    /// These sales, whose copy onto a copy is refused with this message.
    pub fn refusing_copies(mut self, message: &str) -> Self {
        self.refusal = Some(message.to_string());
        self
    }

    fn channels_of(&self, id: RecipeId) -> Vec<NamedChannel> {
        let of_the_recipe = self.sold.iter().filter(|(sold, _)| *sold == id);
        of_the_recipe.map(|(_, channel)| channel.clone()).collect()
    }
}

impl<E> Default for InMemoryRecipeSales<E> {
    fn default() -> Self {
        Self {
            sold: Vec::new(),
            refusal: None,
            error: PhantomData,
        }
    }
}

impl<E> Clone for InMemoryRecipeSales<E> {
    fn clone(&self) -> Self {
        Self {
            sold: self.sold.clone(),
            refusal: self.refusal.clone(),
            error: PhantomData,
        }
    }
}

/// In memory the units run one after the other: nothing sells a recipe meanwhile.
impl<S, E> RecipeSales<S> for InMemoryRecipeSales<E> {
    type Error = E;

    async fn channels_selling_recipe(
        &self,
        _: &mut S,
        id: RecipeId,
    ) -> Result<Vec<NamedChannel>, E> {
        Ok(self.channels_of(id))
    }

    async fn copy_sales(
        &self,
        _: &mut S,
        entries: &mut Entries,
        ids: &dyn IdGenerator,
        original: RecipeId,
        copy: RecipeId,
    ) -> Result<Result<(), SalesNotCopied>, E> {
        if let Some(message) = &self.refusal {
            let message = message.clone();
            return Ok(Err(SalesNotCopied { message }));
        }
        for channel in in_the_order_of_their_names(self.channels_of(original)) {
            entries.record(ObjectChange {
                object_kind: SALE_OBJECT_KIND.to_string(),
                object_id: ids.new_id().to_string(),
                action: ChangeAction::Created,
                fields: vec![
                    FieldChange::created("channelId", json!(channel.id.to_string())),
                    FieldChange::created("productKind", json!("recipe")),
                    FieldChange::created("productId", json!(copy.to_string())),
                ],
            });
        }
        Ok(Ok(()))
    }
}
