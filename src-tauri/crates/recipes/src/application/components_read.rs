use comptoir_kernel::{Name, Quantity};

use super::ingredient_ports::Ingredient;
use crate::domain::appliance::Appliance;
use crate::domain::category::{CategoryIcon, CategoryId};
use crate::domain::component::Component;
use crate::domain::recipe::{NestedRecipe, RecipeId};
use crate::domain::recipe_yield::Yield;
use crate::domain::step::Step;

/// A component with its ingredient as Purchasing names it, read together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentWithIngredient {
    pub component: Component,
    pub ingredient: Ingredient,
}

/// A component with the recipe it nests, as that recipe is now, read together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentWithNestedRecipe {
    pub component: Component,
    pub nested_recipe: NestedRecipe,
}

/// A component read with what it is a quantity of: its ingredient, or the recipe it nests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComponentRead {
    WithIngredient(ComponentWithIngredient),
    WithNestedRecipe(ComponentWithNestedRecipe),
}

impl ComponentRead {
    /// The component, whatever it is a quantity of.
    pub fn component(&self) -> &Component {
        match self {
            Self::WithIngredient(read) => &read.component,
            Self::WithNestedRecipe(read) => &read.component,
        }
    }
}

/// A recipe as it is read alone: its name, its yield, its category, its components in their
/// order, each with its ingredient or with the recipe it nests, which is not read further, and its
/// steps in their order, with the appliances of the venue they use. Equal to another when every
/// field is, its name compared as written, its appliances in any order.
#[derive(Debug, Clone)]
pub struct RecipeWithComponents {
    pub id: RecipeId,
    pub name: Name,
    pub r#yield: Yield,
    /// The category the recipe is in, by its identifier; none when it is in none.
    pub category_id: Option<CategoryId>,
    /// Its icon: `layers` or a key of the catalogue of the icons.
    pub icon: CategoryIcon,
    /// For a yield in pieces, what one piece weighs after baking; none until it is weighed.
    pub piece_weight_after_baking: Option<Quantity>,
    /// Whether it is marked without nutrition values.
    pub without_nutrition_values: bool,
    pub components: Vec<ComponentRead>,
    pub steps: Vec<Step>,
    /// The appliances of the venue its steps use, each once with its name now, in no order that
    /// is promised: what names them (`ApplianceOfAStep::name_among`, `step_totals_of`).
    pub appliances: Vec<Appliance>,
}

impl PartialEq for RecipeWithComponents {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
            && self.name.value() == other.name.value()
            && self.r#yield == other.r#yield
            && self.category_id == other.category_id
            && self.icon == other.icon
            && self.piece_weight_after_baking == other.piece_weight_after_baking
            && self.without_nutrition_values == other.without_nutrition_values
            && self.components == other.components
            && self.steps == other.steps
            && self.appliances.len() == other.appliances.len()
            && self
                .appliances
                .iter()
                .all(|appliance| other.appliances.contains(appliance))
    }
}

impl Eq for RecipeWithComponents {}

/// A component of a recipe read expanded with the identifier of the recipe it nests, which is read
/// once among the recipes of the expanded read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentWithNestedRecipeId {
    pub component: Component,
    pub nested_recipe_id: RecipeId,
}

/// A component of a recipe read expanded: with its ingredient, or with the identifier of the
/// recipe it nests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExpandedComponent {
    WithIngredient(ComponentWithIngredient),
    WithNestedRecipeId(ComponentWithNestedRecipeId),
}

impl ExpandedComponent {
    /// The component, whatever it is a quantity of.
    pub fn component(&self) -> &Component {
        match self {
            Self::WithIngredient(read) => &read.component,
            Self::WithNestedRecipeId(read) => &read.component,
        }
    }
}

/// One recipe of an expanded read, with its category, its components and its steps in their order.
/// Equal to another when every field is, its name compared as written.
#[derive(Debug, Clone)]
pub struct RecipeAmongExpanded {
    pub id: RecipeId,
    pub name: Name,
    pub r#yield: Yield,
    /// The category the recipe is in, by its identifier; none when it is in none.
    pub category_id: Option<CategoryId>,
    /// Its icon: `layers` or a key of the catalogue of the icons.
    pub icon: CategoryIcon,
    /// For a yield in pieces, what one piece weighs after baking; none until it is weighed: what a
    /// recipe's nutrition values per 100 g are drawn with (CPT-26.19).
    pub piece_weight_after_baking: Option<Quantity>,
    /// Whether it is marked without nutrition values.
    pub without_nutrition_values: bool,
    pub components: Vec<ExpandedComponent>,
    /// Its steps in their order, with their times: what the working time and the energy of the
    /// recipe are computed from (CPT-11.3).
    pub steps: Vec<Step>,
}

impl PartialEq for RecipeAmongExpanded {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
            && self.name.value() == other.name.value()
            && self.r#yield == other.r#yield
            && self.category_id == other.category_id
            && self.icon == other.icon
            && self.piece_weight_after_baking == other.piece_weight_after_baking
            && self.without_nutrition_values == other.without_nutrition_values
            && self.components == other.components
            && self.steps == other.steps
    }
}

impl Eq for RecipeAmongExpanded {}

/// A recipe read expanded: the identifier of that recipe, and the recipes, each once however many
/// paths lead to it: that recipe first, then every recipe it contains, at any depth, in the order
/// they are first met going down level by level, the components of each recipe in the order of
/// their positions. Its size is bounded by the number of recipes below the first, never by the
/// number of paths.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpandedRecipe {
    pub recipe_id: RecipeId,
    pub recipes: Vec<RecipeAmongExpanded>,
}
