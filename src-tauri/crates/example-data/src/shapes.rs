//! The shapes of the example data: plain data, valid by the rules of the domain, which the loading
//! command gives to the use cases of the contexts. A closed list of a context is written here as
//! the keys the context gives it, for this crate lists the kernel and no context.

use comptoir_kernel::{Amount, CalendarDay, Quantity, Ratio, Unit};
use uuid::Uuid;

/// What an article is bought for: the keys of the article types of Purchasing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExampleArticleType {
    Ingredient,
    Packaging,
    ResoldAsItIs,
}

impl ExampleArticleType {
    /// The key Purchasing gives the type: `ingredient`, `packaging`, `resold_as_it_is`.
    pub fn key(self) -> &'static str {
        match self {
            Self::Ingredient => "ingredient",
            Self::Packaging => "packaging",
            Self::ResoldAsItIs => "resold_as_it_is",
        }
    }
}

/// The colour of a category: the keys of the category colours of Recipes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExampleCategoryColour {
    Amber,
    Gold,
    Copper,
    Rose,
    Lavender,
}

impl ExampleCategoryColour {
    pub fn key(self) -> &'static str {
        match self {
            Self::Amber => "amber",
            Self::Gold => "gold",
            Self::Copper => "copper",
            Self::Rose => "rose",
            Self::Lavender => "lavender",
        }
    }
}

/// The icon of a category: the keys of the category icons of Recipes, names in Lucide.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExampleCategoryIcon {
    CakeSlice,
    Cookie,
    Citrus,
    Croissant,
    Layers,
}

impl ExampleCategoryIcon {
    pub fn key(self) -> &'static str {
        match self {
            Self::CakeSlice => "cake-slice",
            Self::Cookie => "cookie",
            Self::Citrus => "citrus",
            Self::Croissant => "croissant",
            Self::Layers => "layers",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleVenue {
    pub name: &'static str,
    /// Its time zone, an IANA name, which says what day it is at the venue.
    pub time_zone: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleSupplier {
    pub id: Uuid,
    pub name: &'static str,
    pub note: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleArticle {
    pub id: Uuid,
    pub name: &'static str,
    pub r#type: ExampleArticleType,
    /// The unit the article is dosed in.
    pub unit: Unit,
    /// What a piece of it weighs, which converts a quantity in pieces into grams.
    pub piece_weight: Option<Quantity>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleOffer {
    pub id: Uuid,
    pub article_id: Uuid,
    pub supplier_id: Uuid,
    pub pack_size: Quantity,
    pub pack_name: &'static str,
    pub is_preferred: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExamplePurchasePrice {
    pub id: Uuid,
    pub offer_id: Uuid,
    /// The day the price counts from.
    pub date: CalendarDay,
    /// The amount of the pack, excluding tax.
    pub amount: Amount,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleCategory {
    pub id: Uuid,
    pub name: &'static str,
    pub colour: ExampleCategoryColour,
    pub icon: ExampleCategoryIcon,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleIngredient {
    pub id: Uuid,
    pub article_id: Uuid,
    pub quantity: Quantity,
    pub note: Option<&'static str>,
    /// The loss, a percentage of what is bought: 60 for 60 %.
    pub loss: Option<Ratio>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleNestedRecipe {
    pub id: Uuid,
    pub nested_recipe_id: Uuid,
    pub quantity: Quantity,
}

/// A component: an ingredient, or a nested recipe. Its kind is the key of the component kinds of
/// Recipes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExampleComponent {
    Ingredient(ExampleIngredient),
    Recipe(ExampleNestedRecipe),
}

impl ExampleComponent {
    /// The key Recipes gives the kind of the component: `ingredient` or `recipe`.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Ingredient(_) => "ingredient",
            Self::Recipe(_) => "recipe",
        }
    }

    pub fn id(&self) -> Uuid {
        match self {
            Self::Ingredient(ingredient) => ingredient.id,
            Self::Recipe(nested) => nested.id,
        }
    }

    pub fn quantity(&self) -> &Quantity {
        match self {
            Self::Ingredient(ingredient) => &ingredient.quantity,
            Self::Recipe(nested) => &nested.quantity,
        }
    }
}

/// A step, its times in whole minutes, as a person types them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleStep {
    pub id: Uuid,
    pub text: &'static str,
    pub working_time: Option<i64>,
    pub appliance: Option<&'static str>,
    pub appliance_time: Option<i64>,
    pub resting_time: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleYield {
    pub quantity: Quantity,
    /// What a piece is called, for a yield in pieces.
    pub noun: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleRecipe {
    pub id: Uuid,
    pub name: &'static str,
    pub category_id: Uuid,
    pub r#yield: ExampleYield,
    /// In the order of the recipe.
    pub components: Vec<ExampleComponent>,
    /// In the order of the recipe.
    pub steps: Vec<ExampleStep>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleData {
    pub venue: ExampleVenue,
    /// The day the figures of the set are those of the mockups: a price dated later waits.
    pub today: CalendarDay,
    pub suppliers: Vec<ExampleSupplier>,
    pub articles: Vec<ExampleArticle>,
    pub offers: Vec<ExampleOffer>,
    pub purchase_prices: Vec<ExamplePurchasePrice>,
    /// In their order on the list of recipes.
    pub categories: Vec<ExampleCategory>,
    /// A recipe comes after every recipe it holds.
    pub recipes: Vec<ExampleRecipe>,
}
