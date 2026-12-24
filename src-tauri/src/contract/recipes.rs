//! The wire types of the recipes and of their components, in the shape of the JSON of the routes of
//! the TypeScript server they replaced (removed in CPT-07.27).

use serde::{Deserialize, Serialize};
use specta::Type;
use uuid::Uuid;

use super::articles::{ArticleType, Named, ShownWeight};
use super::quantity::{Quantity, Ratio, TypedQuantity, Unit};
use super::reading::{given, present};
use super::steps::StepOnItsPage;

/// The word of a component that is an ingredient.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum IngredientKind {
    Ingredient,
}

/// The word of a component that is a nested recipe, and of a recipe among the uses of another.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum RecipeKind {
    Recipe,
}

/// A recipe as it is listed, without its components: `yieldNoun` is `null` for a yield that is not
/// in pieces, `categoryId` when the recipe is in no category.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ListedRecipe {
    pub id: String,
    pub name: String,
    pub r#yield: Quantity,
    pub yield_noun: Option<String>,
    pub category_id: Option<String>,
    /// The key of its icon, `layers` or one of the catalogue of the icons.
    pub icon: String,
}

/// Every recipe, sorted by its name whatever the case of its letters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct Recipes {
    pub recipes: Vec<ListedRecipe>,
}

/// A recipe a component nests, without its components.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct NestedRecipe {
    pub id: String,
    pub name: String,
    pub r#yield: Quantity,
    pub yield_noun: Option<String>,
    /// The key of its icon, `layers` or one of the catalogue of the icons.
    pub icon: String,
}

/// The article an ingredient is: its identifier, its name as it is written, the unit it is dosed
/// in and the key of its icon in the catalogue of `packages/icons`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct Ingredient {
    pub id: String,
    pub name: String,
    pub unit: Unit,
    pub icon: String,
}

/// A component that is an ingredient: `note` is `null` when it has none, and so is `loss`, the
/// percentage of the ingredient lost in its preparation, and `offerId`, the offer of its article
/// it is pinned on, `null` for the preferred one, and `variantId`, the variant of its article it
/// asks for, `null` for any. `onDemand` is `true` when it is offered on demand, out of the cost.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct IngredientComponent {
    pub id: String,
    pub quantity: Quantity,
    pub note: Option<String>,
    pub kind: IngredientKind,
    pub ingredient: Ingredient,
    pub loss: Option<Ratio>,
    pub offer_id: Option<String>,
    pub variant_id: Option<String>,
    pub on_demand: bool,
}

/// A component that is a nested recipe, answered with its name and its yield, without its own
/// components. `onDemand` is `true` when it is offered on demand, out of the cost.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RecipeComponent {
    pub id: String,
    pub quantity: Quantity,
    pub note: Option<String>,
    pub kind: RecipeKind,
    pub recipe: NestedRecipe,
    pub on_demand: bool,
}

/// A component of a recipe: an ingredient or a nested recipe, told apart by `kind`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(untagged)]
pub enum Component {
    Ingredient(IngredientComponent),
    Recipe(RecipeComponent),
}

/// A step of the method of a recipe, its times in whole minutes: a time it does not have is
/// `null`, and so is an appliance. Its appliance is named as it is written now, and an appliance
/// of the venue has its identifier (`applianceId`), `null` for a name without an appliance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Step {
    pub id: String,
    pub text: String,
    pub working_time: Option<u32>,
    pub appliance: Option<String>,
    pub appliance_id: Option<String>,
    pub appliance_time: Option<u32>,
    pub resting_time: Option<u32>,
}

/// The time of one appliance over the steps of a recipe, in minutes, under its name as the first
/// step that uses it writes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ApplianceTime {
    pub appliance: String,
    pub time: u32,
}

/// The totals of the steps of a recipe, in whole minutes: 0 when no step has that time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct StepTotals {
    pub working_time: u32,
    pub appliance_times: Vec<ApplianceTime>,
    pub resting_time: u32,
}

/// A recipe with its components in their order, its steps in their order and their totals. For a
/// yield in pieces, `pieceWeightAfterBaking` is what one piece weighs after baking, `null` until it
/// is weighed; `withoutNutritionValues` marks a recipe without nutrition values.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Recipe {
    pub id: String,
    pub name: String,
    pub r#yield: Quantity,
    pub yield_noun: Option<String>,
    pub category_id: Option<String>,
    /// The key of its icon, `layers` or one of the catalogue of the icons.
    pub icon: String,
    pub piece_weight_after_baking: Option<Quantity>,
    pub without_nutrition_values: bool,
    pub components: Vec<Component>,
    pub steps: Vec<Step>,
    pub step_totals: StepTotals,
}

/// The quantity of a component as the line of its recipe shows it: its value written as its field
/// holds it (`600`, `0,3`), its unit, which a quantity typed is sent in, and the word of that unit
/// after the value, in the plural the value written takes (`g`, `pièce`, `pièces`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct QuantityOfALine {
    pub value: String,
    pub unit: Unit,
    pub unit_shown: String,
}

/// A component that is an ingredient as the page of its recipe shows it: the type of its article,
/// which its line says and draws its badge by, its quantity written, whether minus can take a
/// nudge from it (`false` when a nudge down would leave nothing), its note, `null` when it has
/// none, and its loss written as its field holds it (`60`), `null` without one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct IngredientOnItsPage {
    pub id: String,
    pub kind: IngredientKind,
    pub ingredient: Ingredient,
    #[serde(rename = "type")]
    pub article_type: ArticleType,
    pub quantity: QuantityOfALine,
    pub can_nudge_down: bool,
    pub note: Option<String>,
    pub loss_value: Option<String>,
    /// The offer of its article the ingredient is pinned on, `null` for the preferred one.
    pub offer_id: Option<String>,
    /// The variant of its article the ingredient asks for, by its name, `null` for any.
    pub variant: Option<Named>,
    /// What its line says of it when it is offered on demand (`sur demande, hors coût`), `null`
    /// when it counts in the cost.
    pub on_demand_shown: Option<String>,
}

/// A component that is a nested recipe as the page of its recipe shows it: the category of that
/// recipe, which its line says and draws its badge by, `null` when it is in none, its quantity
/// written, whether minus can take a nudge from it, and its note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct NestedRecipeOnItsPage {
    pub id: String,
    pub kind: RecipeKind,
    pub recipe: NestedRecipe,
    pub category_id: Option<String>,
    pub quantity: QuantityOfALine,
    pub can_nudge_down: bool,
    pub note: Option<String>,
    /// What its line says of it when it is offered on demand (`sur demande, hors coût`), `null`
    /// when it counts in the cost.
    pub on_demand_shown: Option<String>,
}

/// A component as the page of its recipe shows it: an ingredient or a nested recipe, told apart by
/// `kind`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(untagged)]
pub enum ComponentOnItsPage {
    Ingredient(IngredientOnItsPage),
    Recipe(NestedRecipeOnItsPage),
}

/// A recipe as its page shows it, every value written: its yield as its field holds it
/// (`yieldValue`, `12`, `1,2`) in its unit, with the noun of a piece in pieces, `null` otherwise,
/// its batch (`12 pièces`, `8 parts`, `1,2 kg`), with what a piece weighs after baking once it is
/// weighed (`12 pièces de 100 g`), that weight as its field holds it, `null` until it is weighed,
/// whether it is marked without nutrition values, its category, `null` when it is in none, how many
/// components it has, written as the heading of its components counts them (`5`), its
/// components in their order, its steps in their order, and the totals of their times written as
/// the heading of the steps says them (`40 min de travail, 25 min de Four, 2 h de repos`), `null`
/// when no step has a time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RecipeOnItsPage {
    pub id: String,
    pub name: String,
    pub yield_value: String,
    pub yield_unit: Unit,
    pub yield_noun: Option<String>,
    pub batch_shown: String,
    pub piece_weight_after_baking: Option<ShownWeight>,
    pub without_nutrition_values: bool,
    pub category_id: Option<String>,
    /// The key of its icon, `layers` or one of the catalogue of the icons.
    pub icon: String,
    pub components_shown: String,
    pub components: Vec<ComponentOnItsPage>,
    pub steps: Vec<StepOnItsPage>,
    pub step_totals: Option<String>,
}

/// Which way minus and plus move the quantity of a component, and how far: one nudge of the size
/// of its value down or up, or the finest nudge of its unit, minus and plus with the Option key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum QuantityNudge {
    Down,
    Up,
    FineDown,
    FineUp,
}

/// A recipe named by its identifier alone, which is among the recipes of an expanded read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct RecipeById {
    pub id: String,
}

/// A component of a recipe read expanded that is a nested recipe, named by its identifier, and
/// whether it is offered on demand, out of the cost.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ExpandedRecipeComponent {
    pub id: String,
    pub quantity: Quantity,
    pub note: Option<String>,
    pub kind: RecipeKind,
    pub recipe: RecipeById,
    pub on_demand: bool,
}

/// A component of a recipe read expanded: an ingredient, or a nested recipe by its identifier.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(untagged)]
pub enum ExpandedComponent {
    Ingredient(IngredientComponent),
    Recipe(ExpandedRecipeComponent),
}

/// One recipe of an expanded read, with its components in their order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RecipeAmongExpanded {
    pub id: String,
    pub name: String,
    pub r#yield: Quantity,
    pub yield_noun: Option<String>,
    pub components: Vec<ExpandedComponent>,
}

/// A recipe read expanded: the identifier of that recipe, then it and every recipe it contains,
/// each once, in the order they are first met going down level by level. Nothing is computed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ExpandedRecipe {
    pub recipe: String,
    pub recipes: Vec<RecipeAmongExpanded>,
}

/// A recipe that holds another as a component, by the name a person knows it by.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct RecipeUse {
    pub kind: RecipeKind,
    pub name: String,
}

/// The recipes that hold a recipe as a component, directly, each once, in the order of their
/// names whatever the case of their letters: what it is used by, what a refusal names, and their
/// names joined as French writes a list (`« A », « B » et « C »`, empty for none), which the page
/// of the recipe says when it keeps it from a deletion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RecipeUses {
    pub uses: Vec<RecipeUse>,
    pub uses_shown: String,
}

/// The recipes that hold a recipe whose yield would change its dimension, and their names joined
/// as French writes a list (`« A », « B » et « C »`), which the page says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct UsesAsAComponent {
    pub uses: Vec<RecipeUse>,
    pub uses_shown: String,
}

/// What creates a recipe, without a component, as a person typed it: its name, its yield, a
/// decimal text in a unit, `yieldNoun`, which names a piece of a yield in pieces, the category it
/// is created in, and the key of its icon, none for the one its name suggests, or else its
/// category's.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RecipeCreation {
    pub name: String,
    pub r#yield: TypedQuantity,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub yield_noun: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = Uuid, optional)]
    pub category_id: Option<Uuid>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub icon: Option<String>,
}

/// What changes a recipe, as a person typed it: only the fields given change. A yield is given
/// whole, a decimal text in a unit, `yieldNoun` with `yield`; `categoryId` given as `null` takes
/// the recipe out of its category; `icon` is the key of its icon; `pieceWeightAfterBaking`, a mass
/// for a yield in pieces, is removed by `null` or a blank value; `withoutNutritionValues` marks the
/// recipe without nutrition values or takes the mark away.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RecipeChange {
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = TypedQuantity, optional)]
    pub r#yield: Option<TypedQuantity>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<String>, optional)]
    pub yield_noun: Option<Option<String>>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<Uuid>, optional)]
    pub category_id: Option<Option<Uuid>>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub icon: Option<String>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<TypedQuantity>, optional)]
    pub piece_weight_after_baking: Option<Option<TypedQuantity>>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = bool, optional)]
    pub without_nutrition_values: Option<bool>,
}

/// What adds a component to a recipe, after those it has, as a person typed it: an ingredient by
/// `articleId` or a nested recipe by `recipeId`, exactly one of the two, its quantity a decimal
/// text in a unit, its note, and a loss, a decimal text in percent, for an ingredient only, none
/// when blank. `offerId` pins an ingredient on an offer of its article and `variantId` asks for a
/// variant of it, never both, never for a nested recipe; absent, the preferred offer counts.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ComponentAddition {
    #[serde(default, deserialize_with = "present")]
    #[specta(type = Uuid, optional)]
    pub article_id: Option<Uuid>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = Uuid, optional)]
    pub recipe_id: Option<Uuid>,
    pub quantity: TypedQuantity,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub note: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub loss: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = Uuid, optional)]
    pub offer_id: Option<Uuid>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = Uuid, optional)]
    pub variant_id: Option<Uuid>,
}

/// What changes a component, as a person typed it: only the fields given change, its quantity a
/// decimal text in a unit; a note or a loss given as `null`, or blank, is removed. `offerId` pins
/// an ingredient on an offer of its article, `null` on the preferred one. `onDemand` sets the
/// component on demand, out of the cost, or clears it, for an ingredient as for a nested recipe.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ComponentChange {
    #[serde(default, deserialize_with = "present")]
    #[specta(type = TypedQuantity, optional)]
    pub quantity: Option<TypedQuantity>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<String>, optional)]
    pub note: Option<Option<String>>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<String>, optional)]
    pub loss: Option<Option<String>>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<Uuid>, optional)]
    pub offer_id: Option<Option<Uuid>>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<Uuid>, optional)]
    pub variant_id: Option<Option<Uuid>>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = bool, optional)]
    pub on_demand: Option<bool>,
}

/// The recipe that has the name, as it is written; absent when it was deleted while the refusal
/// was written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct RecipeNameAlreadyUsed {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[specta(type = Named, optional)]
    pub recipe: Option<Named>,
}

/// The recipes from the recipe a nested recipe would be added to back to itself, in order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct RecipeWouldContainItself {
    pub path: Vec<Named>,
}

/// The steps of a recipe in their order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct Steps {
    pub steps: Vec<Step>,
}

/// What adds a step to a recipe, after those it has: each time a whole number of minutes, the
/// time of an appliance given with the appliance, an appliance left empty being none. The
/// appliance is given by its name (`appliance`), which uses the appliance of the venue it matches
/// or stays a name without an appliance, or by the identifier of an appliance of the venue
/// (`applianceId`), never both.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StepAddition {
    pub text: String,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = i32, optional)]
    pub working_time: Option<i32>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub appliance: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = Uuid, optional)]
    pub appliance_id: Option<Uuid>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = i32, optional)]
    pub appliance_time: Option<i32>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = i32, optional)]
    pub resting_time: Option<i32>,
}

/// What changes a step: only the fields given change, a time or an appliance given as `null` is
/// removed; an appliance is removed with its time, both given as `null`. An appliance is given by
/// its name (`appliance`) or by the identifier of an appliance of the venue (`applianceId`), never
/// both.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StepChange {
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub text: Option<String>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<i32>, optional)]
    pub working_time: Option<Option<i32>>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<String>, optional)]
    pub appliance: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = Uuid, optional)]
    pub appliance_id: Option<Uuid>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<i32>, optional)]
    pub appliance_time: Option<Option<i32>>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<i32>, optional)]
    pub resting_time: Option<Option<i32>>,
}

/// What moves a step of a recipe to a position: from 1, the first, to the number of its steps.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct StepMove {
    pub position: i32,
}
