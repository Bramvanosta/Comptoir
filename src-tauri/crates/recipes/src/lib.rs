//! Recipes: a recipe, its yield and its ordered components, an ingredient by its article or a
//! nested recipe, with the loss of an ingredient and the quantity bought, the name of the copy of
//! a recipe, whether a recipe may hold another without containing itself, the steps of a recipe
//! and their totals, and the categories in their order. The domain is pure: an article is known
//! by its identifier and by what Purchasing answers of it, an appliance of the venue by its
//! identifier and by the name Profitability answers of it. Its application: the use cases that
//! create, change, duplicate, delete and read a recipe, alone or expanded with every recipe it
//! contains, add, change and remove an ingredient with its loss or a nested recipe, tell the
//! recipes a recipe may nest, those that hold a recipe and those that use an article, add, change,
//! move and remove a step, link the steps of a name to an appliance of the venue, list the names
//! without an appliance and count the recipes that use each appliance, create, change and move a
//! category, list the categories and the recipes
//! by category, each write with its entries in the change journal, and the ports they read and
//! write through. And the port a photo of a sheet is read through, its answer a sheet as written,
//! and the draft of a recipe the core makes of it. A recipe sold on a channel is neither deleted
//! nor given a yield of a mass or a volume (Q-1102), and its copy is sold where it is (Q-1107):
//! where it is sold is asked of Profitability through a port of its own, which copies its sales
//! too.

mod application;
mod domain;
#[cfg(feature = "test-support")]
pub mod testing;

pub use application::add_component::{
    AddComponentOutcome, AddComponentPorts, AddComponentRequest, add_component,
};
pub use application::add_nested_recipe::{
    AddNestedRecipeOutcome, AddNestedRecipePorts, AddNestedRecipeRequest, add_nested_recipe,
};
pub use application::add_step::{AddStepOutcome, AddStepPorts, AddStepRequest, add_step};
pub use application::appliance_ports::{ApplianceReading, Appliances};
pub use application::category_ports::{
    CategoryAddition, CategoryReading, CategoryReplacement, CategoryRepository,
};
pub use application::category_writes::CATEGORY_OBJECT_KIND;
pub use application::change_category::{
    ChangeCategoryOutcome, ChangeCategoryPorts, ChangeCategoryRequest, change_category,
};
pub use application::change_component::{
    ChangeComponentOutcome, ChangeComponentPorts, ChangeComponentRequest, ChangedComponent,
    NudgeComponentQuantityRequest, change_component, nudge_component_quantity,
};
pub use application::change_recipe::{
    ChangeRecipeOutcome, ChangeRecipePorts, ChangeRecipeRequest, change_recipe,
};
pub use application::change_step::{
    ChangeStepOutcome, ChangeStepPorts, ChangeStepRequest, change_step,
};
pub use application::components_read::{
    ComponentRead, ComponentWithIngredient, ComponentWithNestedRecipe, ComponentWithNestedRecipeId,
    ExpandedComponent, ExpandedRecipe, RecipeAmongExpanded, RecipeWithComponents,
};
pub use application::create_category::{
    CreateCategoryOutcome, CreateCategoryPorts, CreateCategoryRequest, create_category,
};
pub use application::create_from_draft::{
    DraftLineOf, DraftLineOutcome, DraftLineToCreate, DraftOutcome, DraftToCreate,
    create_from_draft_in_a_unit,
};
pub use application::create_recipe::{
    CreateRecipeOutcome, CreateRecipePorts, CreateRecipeRequest, create_recipe,
};
pub use application::delete_recipe::{
    DeleteRecipeOutcome, DeleteRecipePorts, DeleteRecipeRequest, delete_recipe,
};
pub use application::duplicate_recipe::{
    DuplicateRecipeOutcome, DuplicateRecipePorts, DuplicateRecipeRequest, duplicate_recipe,
};
pub use application::ingredient_ports::{Ingredient, IngredientReading, Ingredients};
pub use application::move_category::{
    MoveCategoryOutcome, MoveCategoryPorts, MoveCategoryRequest, move_category,
};
pub use application::move_step::{MoveStepOutcome, MoveStepPorts, MoveStepRequest, move_step};
pub use application::nestable_recipes::recipes_nestable_in;
pub use application::point_components::{point_components_at_article, requantify_components};
pub use application::read_categories::{
    CategoryWithRecipes, ListRecipesByCategoryPorts, RecipesByCategory, list_categories,
    list_recipes_by_category,
};
pub use application::read_recipes::{
    ReadRecipeOutcome, ReadRecipePorts, RecipeAndWhatItHolds, RecipeAndWhatItHoldsReading,
    appliance_ids_of, article_ids_of, list_expanded_recipes, list_recipes, nested_recipe_ids_of,
    read_expanded_recipe, read_recipe, read_recipe_uses,
};
pub use application::recipe_ports::{
    ListedRecipe, RecipeAddition, RecipeReading, RecipeReplacement, RecipeRepository, StepOfARecipe,
};
pub use application::recipe_writes::{
    COMPONENT_OBJECT_KIND, RECIPE_OBJECT_KIND, STEP_OBJECT_KIND, unknown_recipe_message,
};
pub use application::remove_component::{
    RemoveComponentOutcome, RemoveComponentPorts, RemoveComponentRequest, remove_component,
};
pub use application::remove_step::{
    RemoveStepOutcome, RemoveStepPorts, RemoveStepRequest, remove_step,
};
pub use application::sale_ports::{RecipeSales, SalesNotCopied};
pub use application::sheet_reading::{
    NamesKnown, ReadingFailure, RecipeSheetReading, read_recipe_sheet,
};
pub use application::step_appliances::{
    LinkStepsOutcome, LinkStepsPorts, LinkStepsRequest, Linking, NameWithoutAnAppliance,
    StepHoldingAName, StepUsingAnAppliance, StepsWithAnAppliance, count_recipes_using_appliances,
    link_steps_in_a_unit, link_steps_to_appliance, list_names_without_an_appliance,
    read_steps_with_an_appliance,
};
pub use application::undo_deletion::{
    DeletedRecipesObject, UndoRecipesDeletionPorts, UndoRecipesDeletionRequest,
    undo_recipes_deletion,
};
pub use application::undo_write::{
    RECIPES_KINDS, RECIPES_OWNED, UndoRecipesWriteOutcome, UndoRecipesWritePorts,
    UndoRecipesWriteRequest, undo_recipes_entries, undo_recipes_write,
};
pub use domain::appliance::{Appliance, ApplianceId};
pub use domain::category::{
    Category, CategoryChange, CategoryChanging, CategoryColour, CategoryDescription, CategoryField,
    CategoryIcon, CategoryId, CategoryOutcome, look_of_a_new_category,
};
pub use domain::category_order::{
    CategoryMoved, CategoryMoving, CategoryMovingOutcome, CategoryOrder, CategoryRemoving,
    CategoryRestoring,
};
pub use domain::channel::{ChannelId, NamedChannel};
pub use domain::component::{
    Component, ComponentChange, ComponentChanging, ComponentContent, ComponentDescription,
    ComponentField, ComponentHeldContent, ComponentId, ComponentOutcome, LOSS_OF_A_NESTED_RECIPE,
    MAXIMUM_COMPONENT_NOTE_LENGTH, OFFER_OF_A_NESTED_RECIPE, QuantityNudge,
    VARIANT_BESIDE_AN_OFFER, VARIANT_OF_A_NESTED_RECIPE, judged_loss, judged_note, judged_quantity,
};
pub use domain::ingredient::{Article, ArticleId, ArticleType, ArticleVariant, OfferId, VariantId};
pub use domain::loss::{Loss, LossOutcome, RULE_OF_A_LOSS};
pub use domain::name_of_a_copy::{FIRST_COPY, name_of_a_copy};
pub use domain::nesting::{NamedRecipe, Nesting, NestingOutcome, nesting_of};
pub use domain::recipe::{
    ComponentAddingOutcome, ComponentAddition, ComponentChanged, ComponentChangedOutcome,
    ComponentRemovingOutcome, ICON_OF_A_RECIPE, NestedRecipe, NestedRecipeAddingOutcome,
    NestedRecipeAddition, Recipe, RecipeChange, RecipeChanging, RecipeDescription, RecipeField,
    RecipeId, RecipeOutcome, RecipeWithComponentsOutcome, StepAddition, StepChanged,
    StepChangedOutcome, StepMoving, StepMovingOutcome, StepRemoving, StepRemovingOutcome,
    StepRestoring, YieldDescription, icon_suggested_for_a_recipe, judged_recipe_name,
};
pub use domain::recipe_draft::{
    CategoryNamed, DraftAppliance, DraftCategory, DraftContent, DraftLine, DraftStep, DraftYield,
    Known, RecipeDraft, RecipeNamed, ReviewReason, draft_of,
};
pub use domain::recipe_yield::{MAXIMUM_YIELD_NOUN_LENGTH, Yield, YieldOutcome};
pub use domain::sheet_as_read::{
    ApplianceAsRead, LineAsRead, PhotoShows, ReadAndProposed, SheetAsRead, StepAsRead, TimeAsRead,
};
pub use domain::step::{
    ApplianceField, ApplianceOfAStep, MAXIMUM_STEP_TEXT_LENGTH, Step, StepAppliance, StepChange,
    StepChanging, StepContent, StepDescription, StepField, StepId, StepOutcome, TimeField,
};
pub use domain::step_totals::{ApplianceTotal, StepTotals, step_totals_of};
