//! The undo of a write of Recipes from the change journal (CPT-16.7, on the rule of CPT-16.1), on
//! the stores of Recipes in memory holding the example data, loaded through the builders, written
//! through the in-memory write unit whose journal the stores read inside a unit, with a clock a
//! test moves. Every name and figure is an example of a fictional pastry shop.

use std::sync::Arc;

use comptoir_example_data::{
    ExampleArticleType, ExampleComponent, ExampleData, category_id, component_id, example_data,
    recipe_id, step_id,
};
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{
    FixedClock, IdsInOrder, InMemoryFailure, InMemoryJournal, InMemoryWriteUnit, a_change_entry,
    at_once,
};
use comptoir_journal::{
    Actor, ChangeAction, ChangeRecorder, Entries, FieldChange, LaterChange, Outcome, RecordedEntry,
    UndoOutcome, WriteFailure, WriteId, WriteUnit,
};
use comptoir_kernel::{Name, Quantity, Refusal, Unit};
use comptoir_recipes::testing::{
    InMemoryAppliances, InMemoryIngredients, InMemoryRecipeSales, InMemoryRecipes, a_component,
    a_recipe, a_step, wheat,
};
use comptoir_recipes::{
    AddComponentPorts, AddComponentRequest, AddNestedRecipePorts, AddNestedRecipeRequest,
    AddStepPorts, AddStepRequest, Appliance, ApplianceId, ApplianceOfAStep, Article, ArticleType,
    Category, CategoryChange, CategoryDescription, CategoryId, CategoryReading,
    ChangeCategoryPorts, ChangeCategoryRequest, ChangeComponentPorts, ChangeComponentRequest,
    ChangeRecipeOutcome, ChangeRecipePorts, ChangeRecipeRequest, ChangeStepPorts,
    ChangeStepRequest, ComponentChange, ComponentId, CreateCategoryPorts, CreateCategoryRequest,
    CreateRecipePorts, CreateRecipeRequest, DeleteRecipeOutcome, DeleteRecipePorts,
    DeleteRecipeRequest, DraftToCreate, DuplicateRecipePorts, DuplicateRecipeRequest,
    LinkStepsPorts, LinkStepsRequest, MoveCategoryPorts, MoveCategoryRequest, MoveStepPorts,
    MoveStepRequest, NamedChannel, NamedRecipe, Recipe, RecipeChange, RecipeDescription, RecipeId,
    RecipeReading, RemoveComponentPorts, RemoveComponentRequest, RemoveStepPorts,
    RemoveStepRequest, StepChange, StepContent, StepId, UndoRecipesWriteOutcome,
    UndoRecipesWritePorts, UndoRecipesWriteRequest, YieldDescription, add_component,
    add_nested_recipe, add_step, change_category, change_component, change_recipe, change_step,
    create_category, create_from_draft_in_a_unit, create_recipe, delete_recipe, duplicate_recipe,
    link_steps_to_appliance, move_category, move_step, remove_component, remove_step,
    undo_recipes_write,
};
use serde_json::Value;
use uuid::Uuid;

/// The example data's today, at 10:00 at the venue.
const NOW: &str = "2026-11-30T09:00:00Z";
/// Later that morning, the time of a second write.
const LATER: &str = "2026-11-30T09:20:00Z";

/// The count of the tart among the recipes of the example data, which names its components and
/// its steps.
const TARTELETTE: u128 = 5;
/// The count of Crème citron, whose second component is Crème pâtissière.
const CREME_CITRON: u128 = 3;

/// The assistant that writes, with the name it declared.
fn assistant() -> Actor {
    Actor::Assistant {
        name: "Assistant exemple".to_string(),
    }
}

fn grams(value: i64) -> Quantity {
    Quantity::of(value, Unit::Gram)
}

/// The stores of Recipes holding the categories and the recipes of the example data, as the
/// loading command keeps them, and the articles their ingredients are.
fn the_example_data(set: &ExampleData) -> (InMemoryRecipes, InMemoryIngredients) {
    let mut stores = InMemoryRecipes::default();
    for (place, category) in (1..).zip(&set.categories) {
        let described = Category::define(&CategoryDescription {
            id: category.id.into(),
            name: category.name.to_string(),
            colour: category.colour.key().to_string(),
            icon: category.icon.key().to_string(),
            position: place,
        })
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
        stores = stores.holding_category(&described);
    }
    for recipe in &set.recipes {
        let components = (1..).zip(&recipe.components).map(|(position, component)| {
            let built = a_component().with_id(component.id().into()).at(position);
            match component {
                ExampleComponent::Ingredient(ingredient) => {
                    let built = built
                        .of(ingredient.article_id.into())
                        .measuring(ingredient.quantity.clone());
                    let built = match ingredient.note {
                        Some(note) => built.noted(note),
                        None => built,
                    };
                    let built = match &ingredient.loss {
                        Some(loss) => built.losing(loss.clone()),
                        None => built,
                    };
                    if ingredient.on_demand {
                        built.on_demand()
                    } else {
                        built
                    }
                }
                ExampleComponent::Recipe(nested) => built
                    .nesting(nested.nested_recipe_id.into())
                    .measuring(nested.quantity.clone()),
            }
        });
        let steps = (1..).zip(&recipe.steps).map(|(position, step)| {
            let built = a_step()
                .with_id(step.id.into())
                .saying(step.text)
                .at(position);
            let built = match step.working_time {
                Some(minutes) => built.working(minutes),
                None => built,
            };
            let built = match (step.appliance, step.appliance_time) {
                (Some(appliance), Some(minutes)) => built.using(appliance, minutes),
                _ => built,
            };
            match step.resting_time {
                Some(minutes) => built.resting(minutes),
                None => built,
            }
        });
        let built = a_recipe()
            .with_id(recipe.id.into())
            .named(recipe.name)
            .yielding(recipe.r#yield.quantity.clone(), recipe.r#yield.noun)
            .in_category(recipe.category_id.into())
            .with(components)
            .with_steps(steps);
        let built = match recipe.icon {
            Some(icon) => built.with_icon(icon),
            None => built,
        };
        stores = stores.holding_recipe(&built.build());
    }
    let mut ingredients = InMemoryIngredients::default();
    for article in &set.articles {
        ingredients = ingredients.holding_article(Article {
            id: article.id.into(),
            name: article.name.to_string(),
            r#type: match article.r#type {
                ExampleArticleType::Ingredient => ArticleType::Ingredient,
                ExampleArticleType::Packaging => ArticleType::Packaging,
                ExampleArticleType::ResoldAsItIs => ArticleType::ResoldAsItIs,
            },
            unit: article.unit,
            icon: wheat(),
            variants: Vec::new(),
        });
    }
    (stores, ingredients)
}

type Undone = Result<Result<(), Refusal<UndoRecipesWriteOutcome>>, WriteFailure<InMemoryFailure>>;

/// The stores holding the example data, the unit whose journal they read, and the clock.
struct Given {
    unit: InMemoryWriteUnit<InMemoryRecipes>,
    ingredients: InMemoryIngredients,
    appliances: InMemoryAppliances,
    sales: InMemoryRecipeSales,
    clock: Arc<FixedClock>,
    ids: Arc<IdsInOrder>,
}

impl Given {
    fn new() -> Self {
        Self::selling(InMemoryRecipeSales::default())
    }

    /// The example data, its recipes sold as `sales` tells.
    fn selling(sales: InMemoryRecipeSales) -> Self {
        let journal = InMemoryJournal::default();
        let clock = Arc::new(FixedClock::at(time(NOW)));
        let ids = Arc::new(IdsInOrder::default());
        let recorder = ChangeRecorder::new(clock.clone(), ids.clone(), example_station());
        let (stores, ingredients) = the_example_data(&example_data());
        Self {
            unit: InMemoryWriteUnit::on(journal.clone(), stores.reading(journal), recorder),
            ingredients,
            appliances: InMemoryAppliances::default(),
            sales,
            clock,
            ids,
        }
    }

    /// The clock at another instant, for the writes after.
    fn at(&self, instant: &str) {
        self.clock.set(time(instant));
    }

    /// The write of the latest entry of the journal.
    fn latest_write(&self) -> WriteId {
        self.latest()
            .entry
            .write()
            .expect("the write of the latest entry")
    }

    fn latest(&self) -> RecordedEntry {
        self.unit.recorded().pop().expect("an entry")
    }

    /// The entries of a write, in the order of their recording.
    fn entries_of(&self, write: WriteId) -> Vec<RecordedEntry> {
        let recorded = self.unit.recorded();
        recorded
            .into_iter()
            .filter(|recorded| recorded.entry.write() == Some(write))
            .collect()
    }

    /// Undoes the write by the person at the station.
    fn undo(&self, write: WriteId) -> Undone {
        let ports = UndoRecipesWritePorts {
            writes: &self.unit,
            ingredients: &self.ingredients,
            sales: &self.sales,
            appliances: &self.appliances,
        };
        let request = UndoRecipesWriteRequest {
            write,
            actor: Actor::Person,
        };
        at_once(undo_recipes_write(ports, request))
    }

    /// Undoes the write, which the undo accepts.
    fn undone(&self, write: WriteId) {
        match self.undo(write).expect("no failure") {
            Ok(()) => {}
            Err(refusal) => panic!("the undo was refused: {}", refusal.message),
        }
    }

    /// The write of an undo refused, and why.
    fn refused(&self, write: WriteId) -> Refusal<UndoRecipesWriteOutcome> {
        self.undo(write)
            .expect("no failure")
            .expect_err("the undo is refused")
    }

    fn recipe(&self, id: RecipeId) -> Option<Recipe> {
        at_once(self.unit.find_recipe(id)).expect("the recipe")
    }

    fn the_recipe(&self, id: RecipeId) -> Recipe {
        self.recipe(id).expect("the recipe is kept")
    }

    fn categories(&self) -> Vec<Category> {
        at_once(self.unit.list_categories()).expect("the categories")
    }

    fn quantity_of(&self, recipe: RecipeId, component: ComponentId) -> Quantity {
        let recipe = self.the_recipe(recipe);
        let found = recipe.find(component).expect("the component");
        found.quantity().clone()
    }

    fn steps_of(&self, recipe: RecipeId) -> Vec<(StepId, i64)> {
        let recipe = self.the_recipe(recipe);
        recipe
            .steps()
            .iter()
            .map(|s| (s.id(), s.position()))
            .collect()
    }

    /// Changes the quantity of a component, by the assistant, and gives its write.
    fn change_quantity(&self, recipe: RecipeId, component: ComponentId, to: Quantity) -> WriteId {
        let ports = ChangeComponentPorts {
            writes: &self.unit,
            ingredients: &self.ingredients,
        };
        let request = ChangeComponentRequest {
            recipe_id: recipe,
            component_id: component,
            change: ComponentChange {
                quantity: Some(to),
                ..ComponentChange::default()
            },
            actor: assistant(),
        };
        at_once(change_component(ports, request))
            .expect("no failure")
            .unwrap_or_else(|refusal| panic!("the change: {}", refusal.message));
        self.latest_write()
    }

    fn move_step(&self, recipe: RecipeId, step: StepId, position: i64) -> WriteId {
        let ports = MoveStepPorts { writes: &self.unit };
        let request = MoveStepRequest {
            recipe_id: recipe,
            step_id: step,
            position,
            actor: assistant(),
        };
        at_once(move_step(ports, request))
            .expect("no failure")
            .unwrap_or_else(|refusal| panic!("the move: {}", refusal.message));
        self.latest_write()
    }

    fn add_step(&self, recipe: RecipeId, text: &str) -> StepId {
        let ports = AddStepPorts {
            writes: &self.unit,
            ids: self.ids.as_ref(),
            appliances: &self.appliances,
        };
        let request = AddStepRequest {
            recipe_id: recipe,
            content: StepContent {
                text: text.to_string(),
                working_time: Some(5),
                appliance: None,
                appliance_id: None,
                appliance_time: None,
                resting_time: None,
            },
            actor: assistant(),
        };
        at_once(add_step(ports, request))
            .expect("no failure")
            .unwrap_or_else(|refusal| panic!("the step: {}", refusal.message))
            .id()
    }

    fn duplicate(&self, recipe: RecipeId) -> Recipe {
        let ports = DuplicateRecipePorts {
            writes: &self.unit,
            sales: &self.sales,
            ids: self.ids.as_ref(),
        };
        let request = DuplicateRecipeRequest {
            id: recipe,
            actor: assistant(),
        };
        at_once(duplicate_recipe(ports, request))
            .expect("no failure")
            .unwrap_or_else(|refusal| panic!("the duplication: {}", refusal.message))
    }

    fn create_recipe(&self, name: &str, quantity: Quantity, noun: Option<&str>) -> Recipe {
        let ports = CreateRecipePorts {
            recipes: &self.unit,
            writes: &self.unit,
            ids: self.ids.as_ref(),
        };
        let request = CreateRecipeRequest {
            name: name.to_string(),
            r#yield: YieldDescription {
                quantity,
                noun: noun.map(str::to_string),
            },
            category_id: None,
            icon: None,
            actor: assistant(),
        };
        at_once(create_recipe(ports, request))
            .expect("no failure")
            .unwrap_or_else(|refusal| panic!("the creation: {}", refusal.message))
    }

    fn change_recipe(&self, id: RecipeId, change: RecipeChange) -> WriteId {
        let ports = ChangeRecipePorts {
            recipes: &self.unit,
            writes: &self.unit,
            sales: &self.sales,
        };
        let request = ChangeRecipeRequest {
            id,
            change,
            actor: assistant(),
        };
        at_once(change_recipe(ports, request))
            .expect("no failure")
            .unwrap_or_else(|refusal| panic!("the change: {}", refusal.message));
        self.latest_write()
    }

    fn nest(&self, recipe: RecipeId, nested: RecipeId, quantity: Quantity) -> WriteId {
        let ports = AddNestedRecipePorts {
            writes: &self.unit,
            ids: self.ids.as_ref(),
        };
        let request = AddNestedRecipeRequest {
            recipe_id: recipe,
            nested_recipe_id: nested,
            quantity,
            note: None,
            actor: assistant(),
        };
        at_once(add_nested_recipe(ports, request))
            .expect("no failure")
            .unwrap_or_else(|refusal| panic!("the nesting: {}", refusal.message));
        self.latest_write()
    }

    fn create_category(&self, name: &str) -> Category {
        let ports = CreateCategoryPorts {
            categories: &self.unit,
            writes: &self.unit,
            ids: self.ids.as_ref(),
        };
        let request = CreateCategoryRequest {
            name: name.to_string(),
            colour: "gold".to_string(),
            icon: "citrus".to_string(),
            actor: assistant(),
        };
        at_once(create_category(ports, request))
            .expect("no failure")
            .unwrap_or_else(|refusal| panic!("the category: {}", refusal.message))
    }
}

/// The tart of the example data.
fn tart() -> RecipeId {
    recipe_id::TARTELETTE.into()
}

/// Crème citron, the first component of the tart: 600 g.
fn creme_citron_in_the_tart() -> ComponentId {
    component_id(TARTELETTE, 1).into()
}

/// AC1: Crème citron changed from 600 g to 650 g in the tart, undone: it reads 600 g, the entry an
/// undo of that write, by the person.
#[test]
fn ac1_a_quantity_changed_reads_as_it_was_once_undone() {
    let given = Given::new();
    let write = given.change_quantity(tart(), creme_citron_in_the_tart(), grams(650));

    given.undone(write);

    assert_eq!(
        given.quantity_of(tart(), creme_citron_in_the_tart()),
        grams(600)
    );
    let entry = given.latest().entry;
    assert_eq!(
        (entry.object_kind(), entry.object_id(), entry.action()),
        (
            "recipe-component",
            creme_citron_in_the_tart().to_string().as_str(),
            ChangeAction::Changed
        )
    );
    assert_eq!(entry.undoes(), Some(write));
    assert_eq!(entry.actor(), &Actor::Person);
}

/// AC2: that change, then a second to 700 g; the first undone is refused as `changed_since`,
/// naming Crème citron and the time of the second, and the quantity stays 700 g.
#[test]
fn ac2_a_change_changed_again_since_is_refused_naming_the_later_one() {
    let given = Given::new();
    let first = given.change_quantity(tart(), creme_citron_in_the_tart(), grams(650));
    given.at(LATER);
    let second = given.change_quantity(tart(), creme_citron_in_the_tart(), grams(700));

    let refusal = given.refused(first);

    assert_eq!(
        refusal.outcome,
        UndoRecipesWriteOutcome::Undo(UndoOutcome::ChangedSince(LaterChange {
            write: second,
            object_kind: "recipe-component".to_string(),
            object_id: creme_citron_in_the_tart().to_string(),
            happened_at: time(LATER),
        }))
    );
    assert_eq!(
        given.quantity_of(tart(), creme_citron_in_the_tart()),
        grams(700)
    );
}

/// AC3: Pâte sucrée duplicated as "Pâte sucrée (copie)", undone: the copy, its 4 components and
/// its 2 steps are deleted; the undo of that undo brings them back with their identifiers.
#[test]
fn ac3_a_duplication_undoes_whole_and_comes_back_with_its_identifiers() {
    let given = Given::new();
    let copy = given.duplicate(recipe_id::PATE_SUCREE.into());
    let duplication = given.latest_write();
    assert_eq!(copy.name().value(), "Pâte sucrée (copie)");
    assert_eq!((copy.components().len(), copy.steps().len()), (4, 2));

    given.undone(duplication);

    assert_eq!(given.recipe(copy.id()), None);
    let undo = given.latest_write();
    let deleted: Vec<(String, ChangeAction)> = given
        .entries_of(undo)
        .iter()
        .map(|r| (r.entry.object_kind().to_string(), r.entry.action()))
        .collect();
    let count = |kind: &str| deleted.iter().filter(|(k, _)| k == kind).count();
    assert_eq!(
        (
            count("recipe"),
            count("recipe-component"),
            count("recipe-step")
        ),
        (1, 4, 2)
    );
    assert!(
        deleted
            .iter()
            .all(|(_, action)| *action == ChangeAction::Deleted)
    );
    assert_eq!(undo, given.lead_of(undo, "recipe"));

    given.undone(undo);

    assert_eq!(given.recipe(copy.id()), Some(copy));
}

impl Given {
    /// The write of the entry of a kind among those of the write: the lead, when it is the one
    /// whose identifier names the write.
    fn lead_of(&self, write: WriteId, kind: &str) -> WriteId {
        let entries = self.entries_of(write);
        let lead = entries
            .iter()
            .find(|r| r.entry.object_kind() == kind)
            .expect("an entry of the kind");
        WriteId::new(lead.entry.id())
    }
}

/// AC4: the second of the tart's steps moved to the first place, undone: the steps are in their
/// order of the example data again.
#[test]
fn ac4_a_step_moved_goes_back_to_its_place() {
    let given = Given::new();
    let in_their_order = given.steps_of(tart());
    let write = given.move_step(tart(), step_id(TARTELETTE, 2).into(), 1);
    assert_ne!(given.steps_of(tart()), in_their_order);

    given.undone(write);

    assert_eq!(given.steps_of(tart()), in_their_order);
    let expected: Vec<StepId> = (1..=6)
        .map(|place| step_id(TARTELETTE, place).into())
        .collect();
    let ids: Vec<StepId> = given
        .steps_of(tart())
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    assert_eq!(ids, expected);
}

/// A later write undone no longer blocks: 650 g, then 700 g, the second undone, the first undone
/// after it reads 600 g.
#[test]
fn a_later_write_undone_no_longer_keeps_the_write_from_its_undo() {
    let given = Given::new();
    let first = given.change_quantity(tart(), creme_citron_in_the_tart(), grams(650));
    given.at(LATER);
    let second = given.change_quantity(tart(), creme_citron_in_the_tart(), grams(700));
    given.undone(second);

    given.undone(first);

    assert_eq!(
        given.quantity_of(tart(), creme_citron_in_the_tart()),
        grams(600)
    );
}

/// A recipe created, a component added to it since: its creation is refused as changed since,
/// naming the component added, and nothing is deleted.
#[test]
fn a_creation_with_a_component_added_since_is_refused_and_deletes_nothing() {
    let given = Given::new();
    let created = given.create_recipe(
        "Sablé exemple",
        Quantity::of(20, Unit::Piece),
        Some("pièces"),
    );
    let creation = given.latest_write();
    given.at(LATER);
    let ports = AddComponentPorts {
        writes: &given.unit,
        ingredients: &given.ingredients,
        ids: given.ids.as_ref(),
    };
    let request = AddComponentRequest {
        recipe_id: created.id(),
        article_id: comptoir_example_data::article_id::FARINE.into(),
        quantity: grams(250),
        note: None,
        loss: None,
        offer_id: None,
        variant_id: None,
        actor: assistant(),
    };
    let added = at_once(add_component(ports, request))
        .expect("no failure")
        .expect("the component");
    let addition = given.latest_write();

    let refusal = given.refused(creation);

    assert_eq!(
        refusal.outcome,
        UndoRecipesWriteOutcome::Undo(UndoOutcome::ChangedSince(LaterChange {
            write: addition,
            object_kind: "recipe-component".to_string(),
            object_id: added.component.id().to_string(),
            happened_at: time(LATER),
        }))
    );
    assert_eq!(given.the_recipe(created.id()).components().len(), 1);
}

/// A step added since to a copy keeps its duplication from being undone: the copy keeps it.
#[test]
fn a_duplication_with_a_step_added_since_is_refused() {
    let given = Given::new();
    let copy = given.duplicate(recipe_id::PATE_SUCREE.into());
    let duplication = given.latest_write();
    given.add_step(copy.id(), "Abaisser la pâte exemple.");

    let refusal = given.refused(duplication);

    assert!(matches!(
        refusal.outcome,
        UndoRecipesWriteOutcome::Undo(UndoOutcome::ChangedSince(_))
    ));
    assert_eq!(given.the_recipe(copy.id()).steps().len(), 3);
}

/// A category created, a recipe put in it since: its creation is refused as changed since, and the
/// category stays.
#[test]
fn a_category_with_a_recipe_put_in_it_since_is_refused() {
    let given = Given::new();
    let category = given.create_category("Glaces exemple");
    let creation = given.latest_write();
    given.change_recipe(
        recipe_id::FLAN.into(),
        RecipeChange {
            category_id: Some(Some(category.id())),
            ..RecipeChange::default()
        },
    );

    let refusal = given.refused(creation);

    assert!(matches!(
        refusal.outcome,
        UndoRecipesWriteOutcome::Undo(UndoOutcome::ChangedSince(_))
    ));
    assert!(given.categories().iter().any(|c| c.id() == category.id()));
}

/// A copy another recipe holds since is refused its deletion, as the deletion of a recipe is.
#[test]
fn a_copy_another_recipe_holds_is_refused_as_its_deletion_is() {
    let given = Given::new();
    let copy = given.duplicate(recipe_id::PATE_SUCREE.into());
    let duplication = given.latest_write();
    given.nest(recipe_id::FLAN.into(), copy.id(), grams(200));

    let refusal = given.refused(duplication);

    assert_eq!(
        refusal.outcome,
        UndoRecipesWriteOutcome::RecipeNotDeleted(DeleteRecipeOutcome::RecipeInUse {
            uses: vec![NamedRecipe {
                id: recipe_id::FLAN.into(),
                name: "Flan vanille".to_string(),
            }]
        })
    );
    assert!(given.recipe(copy.id()).is_some());
}

/// The copy of a sold recipe is sold where it is: its duplication holds sales, objects of another
/// context, and is undone across the contexts.
#[test]
fn a_duplication_that_copied_sales_is_undone_across_the_contexts() {
    let channel = NamedChannel {
        id: comptoir_example_data::channel_id::SALON_DE_THE.into(),
        name: "Salon de thé".to_string(),
    };
    let given = Given::selling(
        InMemoryRecipeSales::default().sold_on(tart(), std::slice::from_ref(&channel)),
    );
    let copy = given.duplicate(tart());
    let duplication = given.latest_write();

    let refusal = given.refused(duplication);

    assert_eq!(
        refusal.outcome,
        UndoRecipesWriteOutcome::Undo(UndoOutcome::AcrossContexts)
    );
    assert!(given.recipe(copy.id()).is_some());
}

/// A yield changed from a mass to pieces, the recipe held in pieces by another since: its change
/// back is refused by the rule of the yield of a recipe held, and the yield stays.
#[test]
fn a_yield_changed_back_keeps_the_rule_of_a_recipe_held() {
    let given = Given::new();
    let syrup = given.create_recipe("Sirop exemple", Quantity::of(1, Unit::Kilogram), None);
    let change = given.change_recipe(
        syrup.id(),
        RecipeChange {
            r#yield: Some(YieldDescription {
                quantity: Quantity::of(10, Unit::Piece),
                noun: Some("doses".to_string()),
            }),
            ..RecipeChange::default()
        },
    );
    given.nest(
        recipe_id::FLAN.into(),
        syrup.id(),
        Quantity::of(2, Unit::Piece),
    );

    let refusal = given.refused(change);

    assert!(matches!(
        refusal.outcome,
        UndoRecipesWriteOutcome::RecipeNotChanged(
            ChangeRecipeOutcome::RecipeUsedAsAComponent { .. }
        )
    ));
    let kept = given.the_recipe(syrup.id());
    assert_eq!(kept.r#yield().quantity(), &Quantity::of(10, Unit::Piece));
}

/// A step moved, then a step added to its recipe: the step added names the move, which is refused
/// as `changed_since`, naming the step, and the steps stay as they are.
#[test]
fn a_move_undone_after_a_step_added_is_refused_naming_the_step() {
    let given = Given::new();
    let move_write = given.move_step(tart(), step_id(TARTELETTE, 2).into(), 1);
    given.at(LATER);
    let added = given.add_step(tart(), "Dresser sur plat exemple.");
    let addition = given.latest_write();
    let before = given.steps_of(tart());

    let refusal = given.refused(move_write);

    assert_eq!(
        refusal.outcome,
        UndoRecipesWriteOutcome::Undo(UndoOutcome::ChangedSince(LaterChange {
            write: addition,
            object_kind: "recipe-step".to_string(),
            object_id: added.to_string(),
            happened_at: time(LATER),
        }))
    );
    assert_eq!(given.steps_of(tart()), before);
}

/// A step moved first, then removed: the move undone is refused as `changed_since`, naming the
/// removal, rather than writing nothing.
#[test]
fn a_move_undone_after_the_step_removed_is_refused_naming_the_removal() {
    let given = Given::new();
    let moved: StepId = step_id(TARTELETTE, 3).into();
    let move_write = given.move_step(tart(), moved, 1);
    given.at(LATER);
    let ports = RemoveStepPorts {
        writes: &given.unit,
    };
    let request = RemoveStepRequest {
        recipe_id: tart(),
        step_id: moved,
        actor: assistant(),
    };
    at_once(remove_step(ports, request))
        .expect("no failure")
        .expect("the removal");
    let removal = given.latest_write();
    let entries = given.unit.recorded().len();

    let refusal = given.refused(move_write);

    assert_eq!(
        refusal.outcome,
        UndoRecipesWriteOutcome::Undo(UndoOutcome::ChangedSince(LaterChange {
            write: removal,
            object_kind: "recipe-step".to_string(),
            object_id: moved.to_string(),
            happened_at: time(LATER),
        }))
    );
    assert_eq!(given.unit.recorded().len(), entries);
}

/// A component removed, then its recipe nested in the recipe it was: its removal undone would make
/// a recipe contain itself, and is refused.
#[test]
fn a_removal_undone_is_refused_when_it_would_make_a_cycle() {
    let given = Given::new();
    let creme_citron: RecipeId = recipe_id::CREME_CITRON.into();
    let creme_patissiere: RecipeId = recipe_id::CREME_PATISSIERE.into();
    let ports = RemoveComponentPorts {
        writes: &given.unit,
    };
    let request = RemoveComponentRequest {
        recipe_id: creme_citron,
        component_id: component_id(CREME_CITRON, 2).into(),
        actor: assistant(),
    };
    at_once(remove_component(ports, request))
        .expect("no failure")
        .expect("the removal");
    let removal = given.latest_write();
    given.nest(creme_patissiere, creme_citron, grams(100));

    let refusal = given.refused(removal);

    assert_eq!(
        refusal.outcome,
        UndoRecipesWriteOutcome::Undo(UndoOutcome::PlaceTaken)
    );
    let components = given.the_recipe(creme_citron).components().len();
    assert_eq!(components, 4);
}

/// A step's text and times changed, undone: they read as they were.
#[test]
fn a_step_changed_reads_as_it_was_once_undone() {
    let given = Given::new();
    let first_step: StepId = step_id(TARTELETTE, 1).into();
    let before = given.the_recipe(tart()).find_step(first_step).cloned();
    let ports = ChangeStepPorts {
        writes: &given.unit,
        appliances: &given.appliances,
    };
    let request = ChangeStepRequest {
        recipe_id: tart(),
        step_id: first_step,
        change: StepChange {
            text: Some("Abaisser la pâte exemple à 3 mm.".to_string()),
            working_time: Some(Some(20)),
            resting_time: Some(Some(30)),
            ..StepChange::default()
        },
        actor: assistant(),
    };
    at_once(change_step(ports, request))
        .expect("no failure")
        .expect("the change");
    let write = given.latest_write();

    given.undone(write);

    assert_eq!(
        given.the_recipe(tart()).find_step(first_step).cloned(),
        before
    );
}

/// A category created, undone: it is deleted; the undo of that undo brings it back at its place.
#[test]
fn a_category_created_is_deleted_by_its_undo_and_comes_back_by_the_undo_of_that() {
    let given = Given::new();
    let before = given.categories();
    let category = given.create_category("Glaces exemple");
    let creation = given.latest_write();

    given.undone(creation);

    assert_eq!(given.categories(), before);
    let undo = given.latest_write();

    given.undone(undo);

    let mut with_it = before.clone();
    with_it.push(category);
    assert_eq!(given.categories(), with_it);
}

/// The categories by their identifiers and their places, in their order.
fn places_of(categories: &[Category]) -> Vec<(CategoryId, i64)> {
    categories
        .iter()
        .map(|category| (category.id(), category.position()))
        .collect()
}

/// A category created, then another after it; the first undone: it is deleted and the second
/// moves one place closer, with the entry of its place; the undo of that undo brings the first back
/// at its place and the second one place further.
#[test]
fn a_category_created_before_another_undone_brings_the_other_closer_and_back() {
    let given = Given::new();
    let before = given.categories();
    let last = i64::try_from(before.len()).expect("a few categories");
    let first = given.create_category("Glaces exemple");
    let creation = given.latest_write();
    let second = given.create_category("Sorbets exemple");

    given.undone(creation);

    let mut without_the_first = places_of(&before);
    without_the_first.push((second.id(), last + 1));
    assert_eq!(places_of(&given.categories()), without_the_first);
    let undo = given.latest_write();
    let place_of_the_second: Vec<(Option<Value>, Option<Value>)> = given
        .entries_of(undo)
        .iter()
        .filter(|recorded| recorded.entry.object_id() == second.id().to_string())
        .flat_map(|recorded| recorded.entry.fields().to_vec())
        .filter(|field| field.name() == "position")
        .map(|field| (field.before().cloned(), field.after().cloned()))
        .collect();
    assert_eq!(
        place_of_the_second,
        vec![(Some(Value::from(last + 2)), Some(Value::from(last + 1)))]
    );

    given.undone(undo);

    let mut with_both = places_of(&before);
    with_both.extend([(first.id(), last + 1), (second.id(), last + 2)]);
    assert_eq!(places_of(&given.categories()), with_both);
}

/// A write that points a component at another article, as a merge of two articles does, is
/// refused `across_contexts`: its undo goes through the rules of a merge (CPT-16.18).
#[test]
fn a_merge_is_refused_across_contexts() {
    let given = Given::new();
    let merge = WriteId::new(Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0f03));
    let component = creme_citron_in_the_tart().to_string();
    let _ = given.unit.clone().holding_entries([a_change_entry()
        .with_id(merge.uuid())
        .in_write(merge)
        .of_object("recipe-component", &component)
        .changing([FieldChange::changed(
            "articleId",
            Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0a01)
                .to_string()
                .into(),
            Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0a02)
                .to_string()
                .into(),
        )])
        .build()]);

    let refusal = given.refused(merge);

    assert_eq!(
        refusal.outcome,
        UndoRecipesWriteOutcome::Undo(UndoOutcome::AcrossContexts)
    );
}

/// A draft created with a new category in the same write, undone: the recipe and the category are
/// deleted, and the undo of that undo brings both back.
#[test]
fn a_draft_created_with_its_category_is_undone_whole() {
    let given = Given::new();
    let before = given.categories();
    let place = i64::try_from(before.len()).expect("a few categories") + 1;
    let category = Category::define(&CategoryDescription {
        id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0c01).into(),
        name: "Glaces exemple".to_string(),
        colour: "gold".to_string(),
        icon: "citrus".to_string(),
        position: place,
    })
    .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let sorbet: RecipeId = Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0e01).into();
    let draft = DraftToCreate {
        recipe: RecipeDescription {
            id: sorbet,
            name: "Sorbet exemple".to_string(),
            r#yield: YieldDescription {
                quantity: Quantity::of(10, Unit::Piece),
                noun: Some("boules".to_string()),
            },
            category_id: None,
            icon: None,
            category_icon: None,
            piece_weight_after_baking: None,
            without_nutrition_values: false,
        },
        new_category: Some(category.clone()),
        lines: vec![],
        steps: vec![StepContent {
            text: "Turbiner exemple.".to_string(),
            working_time: Some(20),
            appliance: None,
            appliance_id: None,
            appliance_time: None,
            resting_time: None,
        }],
    };
    let (ingredients, appliances, ids) =
        (&given.ingredients, &given.appliances, given.ids.as_ref());
    at_once(given.unit.run(
        &assistant(),
        async |stores: &mut InMemoryRecipes, entries: &mut Entries| {
            let created =
                create_from_draft_in_a_unit(stores, entries, ingredients, appliances, ids, &draft)
                    .await?;
            Ok(match created {
                Ok(recipe) => Outcome::Commit(Ok(recipe)),
                Err(refusal) => Outcome::Undo(Err(refusal)),
            })
        },
    ))
    .expect("no failure")
    .unwrap_or_else(|refusal| panic!("the draft: {}", refusal.message));
    let creation = given.latest_write();
    assert_eq!(given.lead_of(creation, "recipe"), creation);
    let created = given.the_recipe(sorbet);

    given.undone(creation);

    assert_eq!(given.recipe(sorbet), None);
    assert_eq!(given.categories(), before);
    let undo = given.latest_write();

    given.undone(undo);

    assert_eq!(given.the_recipe(sorbet), created);
    let mut with_it = before.clone();
    with_it.push(category);
    assert_eq!(given.categories(), with_it);
}

/// A category moved, then renamed, each undone the latest first: the order and the name read as
/// they were.
#[test]
fn a_category_moved_and_renamed_reads_as_it_was_once_both_are_undone() {
    let given = Given::new();
    let before = given.categories();
    let bases: CategoryId = category_id::BASES.into();
    let ports = MoveCategoryPorts {
        writes: &given.unit,
    };
    let request = MoveCategoryRequest {
        id: bases,
        position: 1,
        actor: assistant(),
    };
    at_once(move_category(ports, request))
        .expect("no failure")
        .expect("the move");
    let moved = given.latest_write();
    let ports = ChangeCategoryPorts {
        categories: &given.unit,
        writes: &given.unit,
    };
    let request = ChangeCategoryRequest {
        id: bases,
        change: CategoryChange {
            name: Some("Bases exemple".to_string()),
            ..CategoryChange::default()
        },
        actor: assistant(),
    };
    at_once(change_category(ports, request))
        .expect("no failure")
        .expect("the change");
    let renamed = given.latest_write();
    assert!(matches!(
        given.refused(moved).outcome,
        UndoRecipesWriteOutcome::Undo(UndoOutcome::ChangedSince(_))
    ));

    given.undone(renamed);
    given.undone(moved);

    assert_eq!(given.categories(), before);
}

/// The steps of a name linked to an appliance of that name, undone: each holds the name without an
/// appliance again, with an entry that undoes the linking, though an appliance of the venue has
/// that name.
#[test]
fn a_linking_of_steps_undone_gives_them_their_name_back() {
    let mut given = Given::new();
    let deck_oven: ApplianceId = Uuid::from_u128(0xd2).into();
    let name = Name::parse("Four à sole", "an example name")
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    given.appliances = InMemoryAppliances::default().holding_appliance(Appliance {
        id: deck_oven,
        name: name.clone(),
    });
    let entremets: RecipeId = recipe_id::ENTREMETS.into();
    let baking: StepId = step_id(10, 3).into();
    let ports = LinkStepsPorts {
        writes: &given.unit,
        appliances: &given.appliances,
    };
    let request = LinkStepsRequest {
        name: "Four à sole".to_string(),
        appliance_id: deck_oven,
        actor: assistant(),
    };
    at_once(link_steps_to_appliance(ports, request))
        .expect("no failure")
        .expect("the linking");
    let linking = given.latest_write();
    let appliance_of = |given: &Given| {
        let recipe = given.the_recipe(entremets);
        let step = recipe.find_step(baking).expect("the step");
        step.appliance().map(|used| used.appliance.clone())
    };
    assert_eq!(
        appliance_of(&given),
        Some(ApplianceOfAStep::Appliance(deck_oven))
    );

    given.undone(linking);

    assert_eq!(
        appliance_of(&given),
        Some(ApplianceOfAStep::NameWithoutAnAppliance(name))
    );
    let undo = given.latest();
    assert_eq!(undo.entry.undoes(), Some(linking));
    assert_eq!(undo.entry.object_id(), baking.to_string());
}

/// An example oven of the venue, which the cases of an appliance deleted since keep, then delete.
fn an_example_oven() -> Appliance {
    let name = Name::parse("Four exemple", "an example name")
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    Appliance {
        id: Uuid::from_u128(0xf0).into(),
        name,
    }
}

/// A recipe created for the case with one step that uses the example oven, which the venue keeps.
fn a_step_on_the_oven(given: &mut Given) -> (RecipeId, StepId) {
    let oven = an_example_oven();
    given.appliances = InMemoryAppliances::default().holding_appliance(oven.clone());
    let recipe = given.create_recipe("Gâteau exemple", grams(800), None).id();
    let step = given.add_step(recipe, "Cuire 25 minutes.");
    given.change_step_appliance(recipe, step, Some(oven.id));
    (recipe, step)
}

impl Given {
    /// The appliance of a step changed by its identifier, or taken off it.
    fn change_step_appliance(&self, recipe: RecipeId, step: StepId, to: Option<ApplianceId>) {
        let ports = ChangeStepPorts {
            writes: &self.unit,
            appliances: &self.appliances,
        };
        let request = ChangeStepRequest {
            recipe_id: recipe,
            step_id: step,
            change: StepChange {
                appliance_id: Some(to),
                appliance_time: Some(to.map(|_| 25)),
                ..StepChange::default()
            },
            actor: assistant(),
        };
        at_once(change_step(ports, request))
            .expect("no failure")
            .unwrap_or_else(|refusal| panic!("the change: {}", refusal.message));
    }

    /// The undo refused as `gone`, its appliance named, and nothing written.
    fn refused_as_its_appliance_gone(&self, write: WriteId) {
        let entries = self.unit.recorded().len();

        let refusal = self.refused(write);

        assert_eq!(
            (refusal.outcome, refusal.message.as_str()),
            (
                UndoRecipesWriteOutcome::Undo(UndoOutcome::Gone),
                "its appliance is gone since"
            )
        );
        assert_eq!(self.unit.recorded().len(), entries);
    }
}

/// CPT-16.20: a step that used an appliance removed, then the appliance deleted, as Profitability
/// deletes one no step uses: the removal undone would put the step back on an appliance that is
/// no more, and is refused as `gone`, nothing written; once the appliance is kept again, it
/// undoes.
#[test]
fn a_step_removed_does_not_come_back_on_an_appliance_deleted_since() {
    let mut given = Given::new();
    let (recipe, step) = a_step_on_the_oven(&mut given);
    let ports = RemoveStepPorts {
        writes: &given.unit,
    };
    let request = RemoveStepRequest {
        recipe_id: recipe,
        step_id: step,
        actor: assistant(),
    };
    at_once(remove_step(ports, request))
        .expect("no failure")
        .expect("the removal");
    let removal = given.latest_write();
    given.appliances = InMemoryAppliances::default();

    given.refused_as_its_appliance_gone(removal);

    assert!(given.the_recipe(recipe).find_step(step).is_none());
    given.appliances = InMemoryAppliances::default().holding_appliance(an_example_oven());
    given.undone(removal);
    assert!(given.the_recipe(recipe).find_step(step).is_some());
}

/// CPT-16.20: a step changed off an appliance, then the appliance deleted: the change undone
/// would put it back on the appliance, and is refused as `gone`, the step left as it is.
#[test]
fn a_step_changed_off_an_appliance_deleted_since_does_not_go_back_on_it() {
    let mut given = Given::new();
    let (recipe, step) = a_step_on_the_oven(&mut given);
    given.change_step_appliance(recipe, step, None);
    let change = given.latest_write();
    given.appliances = InMemoryAppliances::default();

    given.refused_as_its_appliance_gone(change);

    let now = given.the_recipe(recipe).find_step(step).cloned();
    assert_eq!(now.and_then(|step| step.content().appliance_id), None);
}

/// CPT-16.20: a recipe deleted with a step that used an appliance, then the appliance deleted:
/// the deletion undone, which brings the whole recipe back, is refused as `gone`, the recipe left
/// deleted.
#[test]
fn a_recipe_deleted_does_not_come_back_with_a_step_on_an_appliance_deleted_since() {
    let mut given = Given::new();
    let (recipe, _) = a_step_on_the_oven(&mut given);
    let ports = DeleteRecipePorts {
        writes: &given.unit,
        sales: &given.sales,
    };
    let request = DeleteRecipeRequest {
        id: recipe,
        actor: assistant(),
    };
    at_once(delete_recipe(ports, request))
        .expect("no failure")
        .expect("the deletion");
    let deletion = given.latest_write();
    given.appliances = InMemoryAppliances::default();

    given.refused_as_its_appliance_gone(deletion);

    assert!(given.recipe(recipe).is_none());
}
