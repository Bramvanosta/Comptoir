//! The tools of Recipes and of the material cost: the recipes and the categories read in pages, a
//! recipe read with its components, its steps, its category and its material cost with what it
//! misses, and its allergens, values and label (CPT-26.14); a recipe created and changed (its
//! name, its yield, its category, its weight after baking and its mark), a component and a
//! step added and changed (a quantity, a loss, a note, the offer or the variant of its article an
//! ingredient asks for, the text and the times of a step), a recipe duplicated and a step moved, a
//! category created, changed and moved, never deleted (Q-209). Each tool converts its input and
//! calls the same `*_inner` operation as the command of the application, on the Recipes the
//! assistant writes (`ComptoirMcp::recipes`), so every write is journaled with the name its client
//! declared. A quantity and a loss are taken as decimal texts and handed to the operation as they
//! were given, which reads them as it reads what a person typed.

use comptoir_labelling::LabellingPorts;
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, JsonObject};
use rmcp::schemars::JsonSchema;
use rmcp::{ErrorData, tool, tool_router};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::answers::{
    IdInput, PageInput, QuantityInput, answer_of, input_of, input_schema_of, page_of, refused,
};
use super::server::ComptoirMcp;
use crate::commands::{
    add_component_inner, add_step_inner, change_category_inner, change_component_inner,
    change_recipe_inner, change_step_inner, create_category_inner, create_recipe_inner,
    duplicate_recipe_inner, list_categories_inner, list_recipes_inner, move_category_inner,
    move_step_inner, read_recipe_cost_and_its_prices_inner, read_recipe_inner,
    read_recipe_label_with_exact_inner,
};
use crate::contract::{
    Category, CategoryChange, CategoryColour, CategoryCreation, CategoryMove, ComponentAddition,
    ComponentChange, DatedPrice, ListedRecipe, Recipe, RecipeChange, RecipeCost, RecipeCreation,
    StepAddition, StepChange, StepMove, given, present,
};
use crate::labelling::LabellingOnSqlite;
use crate::profitability::CostsPorts;

/// A new recipe, without a component.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct RecipeCreationInput {
    pub name: String,
    /// What a batch of the recipe yields, above zero: a mass, a volume or a number of pieces.
    #[serde(rename = "yield")]
    pub recipe_yield: QuantityInput,
    /// What a piece of a yield in pieces is called, such as `parts`; left out otherwise.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub yield_noun: Option<String>,
    /// The identifier of the category the recipe is created in, as a tool gave it; left out for
    /// none.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub category_id: Option<Uuid>,
    /// The key of its icon, `layers` or one of the catalogue of the icons, as a recipe read gives
    /// it (`tartelette`, `chou`); left out for the icon its name suggests, or else its category's.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub icon: Option<String>,
}

/// A change of a recipe: only the fields given change.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct RecipeChangeInput {
    /// The identifier of the recipe, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub id: Uuid,
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub name: Option<String>,
    /// The yield, given whole: with `yieldNoun` when it is in pieces.
    #[serde(rename = "yield", default, deserialize_with = "present")]
    #[schemars(with = "QuantityInput")]
    pub recipe_yield: Option<QuantityInput>,
    /// What a piece of the yield is called, given with `yield`; `null` for none.
    #[serde(default, deserialize_with = "given")]
    #[schemars(with = "Option<String>")]
    pub yield_noun: Option<Option<String>>,
    /// The identifier of the category the recipe goes into, as a tool gave it; `null` takes it out
    /// of its category.
    #[serde(default, deserialize_with = "given")]
    #[schemars(with = "Option<String>", extend("format" = "uuid"))]
    pub category_id: Option<Option<Uuid>>,
    /// The key of its icon, `layers` or one of the catalogue of the icons, as a recipe read gives
    /// it (`tartelette`, `chou`).
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub icon: Option<String>,
    /// What one piece of a yield in pieces weighs after baking, weighed once, a mass above zero
    /// such as 100 g: its values per 100 g wait for it; `null` removes it.
    #[serde(default, deserialize_with = "given")]
    #[schemars(with = "Option<QuantityInput>")]
    pub piece_weight_after_baking: Option<Option<QuantityInput>>,
    /// Whether the recipe is marked without nutrition values, its allergens alone given, such as
    /// a tea; `false` takes the mark away.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "bool")]
    pub without_nutrition_values: Option<bool>,
}

/// A new category of recipes, last of the order.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct CategoryCreationInput {
    /// Its name, unique whatever the case of its letters.
    pub name: String,
    pub colour: CategoryColour,
    /// The key of its icon in the catalogue of the icons, as a category read gives it
    /// (`tartelette`, `croissant`).
    pub icon: String,
}

/// A change of a category: only the fields given change. Its place is changed by
/// `move_category`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct CategoryChangeInput {
    /// The identifier of the category, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub id: Uuid,
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "CategoryColour")]
    pub colour: Option<CategoryColour>,
    /// The key of its icon in the catalogue of the icons.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub icon: Option<String>,
}

/// A category moved to a place of the order.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct CategoryMoveInput {
    /// The identifier of the category, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub id: Uuid,
    /// Its place, from 1, the first, to the number of categories.
    #[schemars(range(min = 1))]
    pub position: i32,
}

/// A new component of a recipe: an ingredient by `articleId` or a nested recipe by
/// `nestedRecipeId`, exactly one of the two.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct ComponentAdditionInput {
    /// The identifier of the recipe the component is added to, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub recipe_id: Uuid,
    /// The identifier of the article of an ingredient, as a tool gave it.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub article_id: Option<Uuid>,
    /// The identifier of the recipe the component nests, as a tool gave it.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub nested_recipe_id: Option<Uuid>,
    /// How much goes into the recipe, above zero: in the dimension of the article's unit, or of
    /// the nested recipe's yield.
    pub quantity: QuantityInput,
    /// A note of at most 120 characters.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub note: Option<String>,
    /// The percentage of an ingredient lost in its preparation, at least 0 and below 100, as a
    /// decimal text such as `12,5`; never for a nested recipe.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub loss: Option<String>,
    /// The identifier of the offer of its article the ingredient is pinned on, as `read_article`
    /// gives it, costed at that offer alone in place of the preferred one; never beside
    /// `variantId`, never for a nested recipe.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub offer_id: Option<Uuid>,
    /// The identifier of the variant of its article the ingredient asks for, as `read_article`
    /// gives it, costed at the preferred offer of that variant; never beside `offerId`, never for
    /// a nested recipe.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub variant_id: Option<Uuid>,
}

/// A change of a component of a recipe: only the fields given change.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct ComponentChangeInput {
    /// The identifier of the recipe, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub recipe_id: Uuid,
    /// The identifier of the component, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub id: Uuid,
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "QuantityInput")]
    pub quantity: Option<QuantityInput>,
    /// The note; `null` removes it.
    #[serde(default, deserialize_with = "given")]
    #[schemars(with = "Option<String>")]
    pub note: Option<Option<String>>,
    /// The percentage lost of an ingredient, as a decimal text; `null` removes it.
    #[serde(default, deserialize_with = "given")]
    #[schemars(with = "Option<String>")]
    pub loss: Option<Option<String>>,
    /// The identifier of the offer of its article an ingredient is pinned on, as `read_article`
    /// gives it, costed at that offer alone in place of the preferred one; `null` goes back to the
    /// preferred offer.
    #[serde(default, deserialize_with = "given")]
    #[schemars(with = "Option<String>", extend("format" = "uuid"))]
    pub offer_id: Option<Option<Uuid>>,
    /// The identifier of the variant of its article an ingredient asks for, as `read_article`
    /// gives it, costed at the preferred offer of that variant; `null` asks for any variant, costed
    /// at the preferred offer of the article.
    #[serde(default, deserialize_with = "given")]
    #[schemars(with = "Option<String>", extend("format" = "uuid"))]
    pub variant_id: Option<Option<Uuid>>,
    /// `true` offers the component on demand, out of the cost, as the milk with a tea: it stays on
    /// the recipe with its own cost, and counts in no cost of the recipe nor of a recipe that holds
    /// it; `false` counts it again.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "bool")]
    pub on_demand: Option<bool>,
}

/// A new step of the method of a recipe, after those it has.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct StepAdditionInput {
    /// The identifier of the recipe, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub recipe_id: Uuid,
    pub text: String,
    /// Whole minutes of work, from 1 to 43200.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "i32", range(min = 1, max = 43200))]
    pub working_time: Option<i32>,
    /// The appliance the step uses by its name, such as `four`, given with its time: the
    /// appliance of the venue of that name, whatever its accents and case, or else a name without
    /// an appliance. Left out when `applianceId` is given.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub appliance: Option<String>,
    /// The identifier of the appliance of the venue the step uses, as a tool gave it, given with
    /// its time in the place of `appliance`.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub appliance_id: Option<Uuid>,
    /// Whole minutes in the appliance, from 1 to 43200, given with the appliance.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "i32", range(min = 1, max = 43200))]
    pub appliance_time: Option<i32>,
    /// Whole minutes of rest, from 1 to 43200.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "i32", range(min = 1, max = 43200))]
    pub resting_time: Option<i32>,
}

/// A change of a step: only the fields given change, where the step is.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct StepChangeInput {
    /// The identifier of the recipe, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub recipe_id: Uuid,
    /// The identifier of the step, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub id: Uuid,
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub text: Option<String>,
    /// Whole minutes of work; `null` removes them.
    #[serde(default, deserialize_with = "given")]
    #[schemars(with = "Option<i32>", range(min = 1, max = 43200))]
    pub working_time: Option<Option<i32>>,
    /// The appliance by its name: the appliance of the venue of that name, whatever its accents
    /// and case, or else a name without an appliance; `null` removes it, with its time given
    /// `null` too. Left out when `applianceId` is given.
    #[serde(default, deserialize_with = "given")]
    #[schemars(with = "Option<String>")]
    pub appliance: Option<Option<String>>,
    /// The identifier of the appliance of the venue the step uses from now on, as a tool gave it,
    /// in the place of `appliance`.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub appliance_id: Option<Uuid>,
    /// Whole minutes in the appliance; `null` removes them, with the appliance.
    #[serde(default, deserialize_with = "given")]
    #[schemars(with = "Option<i32>", range(min = 1, max = 43200))]
    pub appliance_time: Option<Option<i32>>,
    /// Whole minutes of rest; `null` removes them.
    #[serde(default, deserialize_with = "given")]
    #[schemars(with = "Option<i32>", range(min = 1, max = 43200))]
    pub resting_time: Option<Option<i32>>,
}

/// A step moved to a place of the method of its recipe.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct StepMoveInput {
    /// The identifier of the recipe, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub recipe_id: Uuid,
    /// The identifier of the step, as `read_recipe` gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub id: Uuid,
    /// Its place, from 1, the first, to the number of steps of the recipe.
    #[schemars(range(min = 1))]
    pub position: i32,
}

/// A page of the recipes.
#[derive(Debug, Serialize)]
struct RecipesPage {
    recipes: Vec<ListedRecipe>,
    next: Option<String>,
}

/// A page of the categories.
#[derive(Debug, Serialize)]
struct CategoriesPage {
    categories: Vec<Category>,
    next: Option<String>,
}

/// A recipe with its material cost today and the purchase prices it is costed at.
#[derive(Debug, Serialize)]
struct RecipeWithItsCost {
    recipe: Recipe,
    cost: RecipeCost,
    prices: Vec<DatedPrice>,
}

impl ComptoirMcp {
    /// The router of the tools of Recipes and of the material cost.
    pub(super) fn recipes_tools() -> ToolRouter<Self> {
        Self::recipes_router()
    }
}

#[tool_router(router = recipes_router)]
impl ComptoirMcp {
    /// `list_recipes_inner`, by page.
    #[tool(
        name = "list_recipes",
        input_schema = input_schema_of::<PageInput>(),
        title = "Recipes",
        description = "The recipes, sorted by name, fifty a page, each with its yield (`yieldNoun` names a piece of a yield in pieces) and its category (`categoryId`, null when it is in none), without its components: `read_recipe` reads one whole. An exact number is given as `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth. `next` is the mark of the next page, null on the last: give it as `after`. Read only.",
        annotations(
            title = "Recipes",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn list_recipes(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: PageInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let listed = list_recipes_inner(&self.recipes().ports()).await;
        answer_of(listed.and_then(|listed| {
            let (recipes, next) = page_of(listed.recipes, input.after.as_deref())?;
            Ok(RecipesPage { recipes, next })
        }))
    }

    /// `list_categories_inner`, by page.
    #[tool(
        name = "list_categories",
        input_schema = input_schema_of::<PageInput>(),
        title = "Categories of recipes",
        description = "The categories of recipes in their order, fifty a page, each with its name, its colour and its icon: a recipe is put in one by `change_recipe` with its `categoryId`. `next` is the mark of the next page, null on the last: give it as `after`. Read only.",
        annotations(
            title = "Categories of recipes",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn list_categories(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: PageInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let listed = list_categories_inner(&self.recipes().ports()).await;
        answer_of(listed.and_then(|listed| {
            let (categories, next) = page_of(listed.categories, input.after.as_deref())?;
            Ok(CategoriesPage { categories, next })
        }))
    }

    /// `create_category_inner`.
    #[tool(
        name = "create_category",
        input_schema = input_schema_of::<CategoryCreationInput>(),
        title = "Create a category of recipes",
        description = "Creates a category of recipes, last of their order, its name unique whatever the case of its letters, with its colour and the key of its icon in the catalogue of the icons (`tartelette`, `croissant`). A recipe is put in it by `change_recipe` with its `categoryId`. Answers the category. Kept in the change journal with your name.",
        annotations(
            title = "Create a category of recipes",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn create_category(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: CategoryCreationInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let creation = CategoryCreation {
            name: input.name,
            colour: input.colour,
            icon: input.icon,
        };
        answer_of(create_category_inner(&self.recipes().ports(), creation).await)
    }

    /// `change_category_inner`.
    #[tool(
        name = "change_category",
        input_schema = input_schema_of::<CategoryChangeInput>(),
        title = "Change a category of recipes",
        description = "Changes the fields given of a category of recipes: its name, unique whatever the case of its letters, its colour, its icon. Its recipes stay in it, and its place in the order is changed by `move_category`. Answers the category. Kept in the change journal with your name.",
        annotations(
            title = "Change a category of recipes",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn change_category(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: CategoryChangeInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let change = CategoryChange {
            name: input.name,
            colour: input.colour,
            icon: input.icon,
        };
        answer_of(change_category_inner(&self.recipes().ports(), input.id, change).await)
    }

    /// `move_category_inner`.
    #[tool(
        name = "move_category",
        input_schema = input_schema_of::<CategoryMoveInput>(),
        title = "Move a category of recipes",
        description = "Moves a category of recipes to a place of their order, from 1, the first, to the number of categories; the others keep their order around it. Answers every category in the new order. Kept in the change journal with your name.",
        annotations(
            title = "Move a category of recipes",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn move_category(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: CategoryMoveInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let movement = CategoryMove {
            position: input.position,
        };
        answer_of(move_category_inner(&self.recipes().ports(), input.id, movement).await)
    }

    /// `read_recipe_inner` and `read_recipe_cost_inner`.
    #[tool(
        name = "read_recipe",
        input_schema = input_schema_of::<IdInput>(),
        title = "A recipe and its material cost",
        description = "One recipe (`recipe`): its yield, its category, its components in their order (`kind` `ingredient` with its article, its quantity, its note, its loss in percent, the offer of its article it is pinned on (`offerId`, null for the preferred one) and the variant it asks for (`variantId`, null for any), or `recipe` with the recipe it nests), its steps in their order with their times in minutes and their totals (`stepTotals`). And its material cost at today's unit prices (`cost`): one line per component, its cost or `outcome` `missing`, the `total` of the batch in euros excluding tax and `perUnit` for one unit of its yield; `missing` lists each article without a price or a conversion with its `reason` and every path of recipes that leads to it, and when it is not empty the total is an at least. Each line names its component by `componentId`, the `id` of a component of `recipe`. And each purchase price the cost is costed at (`prices`), in the order of the lines: the `componentId` of its line, its article, the nested recipes it is reached `through`, its `date` and `daysOld`, how many days before today that date is. An exact number is given as `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth: a value under 0,005 reads 0,00 beside its exact ratio. Read only.",
        annotations(
            title = "A recipe and its material cost",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn read_recipe(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: IdInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let (purchasing, recipes) = (self.purchasing().ports().await, self.recipes().ports());
        let read = async {
            let recipe = read_recipe_inner(&recipes, input.id).await?;
            let costs = CostsPorts::of(&purchasing, &recipes);
            let (cost, prices) = read_recipe_cost_and_its_prices_inner(&costs, input.id).await?;
            Ok(RecipeWithItsCost {
                recipe,
                cost,
                prices,
            })
        };
        answer_of(read.await)
    }

    /// `read_recipe_label_with_exact_inner`.
    #[tool(
        name = "read_recipe_label",
        input_schema = input_schema_of::<IdInput>(),
        title = "A recipe's allergens, values and label",
        description = "The allergens, the values and the label of one recipe, as its tab Étiquette shows them, every word written by the application, which draws them from the facts of the articles it holds at any depth: the allergens it contains (`allergens`), each tag with its cereals or its nuts (`Gluten (blé)`) and what brings it (`broughtBy`), and its traces (`traces`); its values (`values`, `state` `none` for a recipe marked without them, or `drawn` with their table, a column for 100 g and one for a piece); its product label (`label`) with its list of ingredients as runs, the words of an allergen bold, its traces and its declaration; what is to complete before it is whole (`toType`), each article or base with what it misses, or the weight of a piece after baking; and what it does not contain (`notContained`), under what is to complete. `exact` gives its values per 100 g (`perHundredGrams`) and per piece (`perPiece`), the energy in kJ and in kcal and the six others in grams, as exact numbers, `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth, each null where the table has no such column. Read only.",
        annotations(
            title = "A recipe's allergens, values and label",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn read_recipe_label(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: IdInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let purchasing = self.purchasing().ports().await;
        let on = LabellingOnSqlite::on(purchasing.unit, self.database(), purchasing.station_time);
        let (compositions, articles) = (on.compositions(), on.facts());
        let ports = LabellingPorts {
            compositions: &compositions,
            articles: &articles,
        };
        answer_of(
            read_recipe_label_with_exact_inner(
                ports,
                purchasing.unit,
                purchasing.station_time,
                input.id,
            )
            .await,
        )
    }

    /// `create_recipe_inner`.
    #[tool(
        name = "create_recipe",
        input_schema = input_schema_of::<RecipeCreationInput>(),
        title = "Create a recipe",
        description = "Creates a recipe without a component, its name unique whatever the case of its letters, with its yield, a quantity above zero whose value is a decimal text, and the name of a piece of a yield in pieces, in a category or in none. Its icon is the one its name suggests unless one is given, or else its category's. Components are added by `add_component`, steps by `add_step`. Answers the recipe. Kept in the change journal with your name.",
        annotations(
            title = "Create a recipe",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn create_recipe(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: RecipeCreationInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let creation = RecipeCreation {
            r#yield: input.recipe_yield,
            name: input.name,
            yield_noun: input.yield_noun,
            category_id: input.category_id,
            icon: input.icon,
        };
        answer_of(create_recipe_inner(&self.recipes().ports(), creation).await)
    }

    /// `change_recipe_inner`.
    #[tool(
        name = "change_recipe",
        input_schema = input_schema_of::<RecipeChangeInput>(),
        title = "Change a recipe",
        description = "Changes the fields given of a recipe: its name, its yield given whole with `yieldNoun` (a recipe nested in others keeps the dimension of its yield), its category (`categoryId`, null takes it out of its category), its icon, the weight of a piece after baking of a yield in pieces (`pieceWeightAfterBaking`, a mass above zero, null removes it), which its values per 100 g wait for, and whether it is marked without nutrition values (`withoutNutritionValues`). Answers the recipe as `read_recipe` reads it, without its cost. Kept in the change journal with your name.",
        annotations(
            title = "Change a recipe",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn change_recipe(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: RecipeChangeInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let change = RecipeChange {
            r#yield: input.recipe_yield,
            name: input.name,
            yield_noun: input.yield_noun,
            category_id: input.category_id,
            icon: input.icon,
            piece_weight_after_baking: input.piece_weight_after_baking,
            without_nutrition_values: input.without_nutrition_values,
        };
        answer_of(change_recipe_inner(&self.recipes().ports(), input.id, change).await)
    }

    /// `add_component_inner`.
    #[tool(
        name = "add_component",
        input_schema = input_schema_of::<ComponentAdditionInput>(),
        title = "Add a component to a recipe",
        description = "Adds a component after those of a recipe: an ingredient (`articleId`, an article that is no packaging) or a nested recipe (`nestedRecipeId`, which may not contain the recipe), its quantity whose value is a decimal text, a note, and for an ingredient the percentage lost in its preparation, the offer of its article it is pinned on and costed at alone (`offerId`, absent for the preferred offer) or the variant of its article it asks for, costed at the preferred offer of that variant (`variantId`, absent for any variant), not both. Answers the component. Kept in the change journal with your name.",
        annotations(
            title = "Add a component to a recipe",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn add_component(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ComponentAdditionInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let addition = ComponentAddition {
            quantity: input.quantity,
            loss: input.loss,
            article_id: input.article_id,
            recipe_id: input.nested_recipe_id,
            note: input.note,
            offer_id: input.offer_id,
            variant_id: input.variant_id,
        };
        answer_of(add_component_inner(&self.recipes().ports(), input.recipe_id, addition).await)
    }

    /// `change_component_inner`.
    #[tool(
        name = "change_component",
        input_schema = input_schema_of::<ComponentChangeInput>(),
        title = "Change a component of a recipe",
        description = "Changes the fields given of a component of a recipe: its quantity whose value is a decimal text, its note, the loss of an ingredient (null or blank removes either), the offer of its article an ingredient is pinned on and costed at alone (`offerId`, null for the preferred offer), the variant of its article it asks for, costed at the preferred offer of that variant (`variantId`, null for any variant), and whether it is offered on demand, out of the cost (`onDemand`, as the milk with a tea: its own cost is given, and it counts in no cost of the recipe nor of a recipe that holds it). Answers the component. Kept in the change journal with your name.",
        annotations(
            title = "Change a component of a recipe",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn change_component(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ComponentChangeInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let change = ComponentChange {
            quantity: input.quantity,
            loss: input.loss,
            note: input.note,
            offer_id: input.offer_id,
            variant_id: input.variant_id,
            on_demand: input.on_demand,
        };
        answer_of(
            change_component_inner(&self.recipes().ports(), input.recipe_id, input.id, change)
                .await,
        )
    }

    /// `add_step_inner`.
    #[tool(
        name = "add_step",
        input_schema = input_schema_of::<StepAdditionInput>(),
        title = "Add a step to a recipe",
        description = "Adds a step after those of a recipe: its text and, if any, its working time, its appliance with its time in the appliance, and its resting time, each in whole minutes. The appliance is given by its name or by the identifier of an appliance of the venue (`applianceId`), never both; a name that matches no appliance stays on the step as a name without an appliance. Answers the step, its appliance by its name. Kept in the change journal with your name.",
        annotations(
            title = "Add a step to a recipe",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn add_step(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: StepAdditionInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let addition = StepAddition {
            text: input.text,
            working_time: input.working_time,
            appliance: input.appliance,
            appliance_id: input.appliance_id,
            appliance_time: input.appliance_time,
            resting_time: input.resting_time,
        };
        answer_of(add_step_inner(&self.recipes().ports(), input.recipe_id, addition).await)
    }

    /// `change_step_inner`.
    #[tool(
        name = "change_step",
        input_schema = input_schema_of::<StepChangeInput>(),
        title = "Change a step of a recipe",
        description = "Changes the fields given of a step of a recipe, where it is: its text, its times in whole minutes and its appliance, by its name or by the identifier of an appliance of the venue (`applianceId`), never both (null removes one; an appliance is removed with its time). Answers the step, its appliance by its name. Kept in the change journal with your name.",
        annotations(
            title = "Change a step of a recipe",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn change_step(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: StepChangeInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let change = StepChange {
            text: input.text,
            working_time: input.working_time,
            appliance: input.appliance,
            appliance_id: input.appliance_id,
            appliance_time: input.appliance_time,
            resting_time: input.resting_time,
        };
        answer_of(
            change_step_inner(&self.recipes().ports(), input.recipe_id, input.id, change).await,
        )
    }

    /// `duplicate_recipe_inner`.
    #[tool(
        name = "duplicate_recipe",
        input_schema = input_schema_of::<IdInput>(),
        title = "Duplicate a recipe",
        description = "Makes a copy of a recipe (`id`, as `list_recipes` gives it), named after it with ` (copie)`, or ` (copie 2)` and so on when taken, in its category, with its yield, its components and its steps, sold wherever the original is at the same prices, with the same VAT rates of its own and the same packaging; the original is unchanged. Answers the copy as `read_recipe` reads it, without its cost. Kept in the change journal with your name.",
        annotations(
            title = "Duplicate a recipe",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn duplicate_recipe(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: IdInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(duplicate_recipe_inner(&self.recipes().ports(), input.id).await)
    }

    /// `move_step_inner`.
    #[tool(
        name = "move_step",
        input_schema = input_schema_of::<StepMoveInput>(),
        title = "Move a step of a recipe",
        description = "Moves a step of a recipe to a place of its method, from 1, the first, to the number of its steps; the others keep their order around it. Answers every step of the recipe in the new order. Kept in the change journal with your name.",
        annotations(
            title = "Move a step of a recipe",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn move_step(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: StepMoveInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let movement = StepMove {
            position: input.position,
        };
        answer_of(
            move_step_inner(&self.recipes().ports(), input.recipe_id, input.id, movement).await,
        )
    }
}
