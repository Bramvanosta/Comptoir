//! For tests only (feature `test-support`): the builders of a recipe and of its components, of a
//! step and of a category, and the example article, each valid as it is and changed by one call,
//! and the stores of the recipes, the articles of the ingredients and the appliances of the venue in
//! memory; the contract suites of the recipes and their components that every adapter of their
//! ports passes (`contract`).

pub mod contract;
mod in_memory;
mod sheet_reading;

pub use in_memory::{
    InMemoryAppliances, InMemoryIngredients, InMemoryRecipeSales, InMemoryRecipes,
};
pub use sheet_reading::ScriptedSheetReading;

use comptoir_kernel::{Quantity, Ratio, Refusal, Unit};
use uuid::Uuid;

use crate::{
    ApplianceId, Article, ArticleId, ArticleType, Category, CategoryColour, CategoryDescription,
    CategoryIcon, CategoryId, Component, ComponentContent, ComponentDescription, ComponentId,
    ComponentOutcome, OfferId, Recipe, RecipeDescription, RecipeId, Step, StepContent,
    StepDescription, StepId, VariantId, YieldDescription,
};

/// The identifier of the example article.
pub fn example_article_id() -> ArticleId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00c1).into()
}

/// The identifier of the example component.
pub fn example_component_id() -> ComponentId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0071).into()
}

/// The identifier of the example recipe.
pub fn example_recipe_id() -> RecipeId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00e1).into()
}

/// An example recipe, valid as it is: "Tarte exemple", which yields 8 "parts", without a
/// component and without a step. `a_recipe().named("Crème exemple").yielding(Quantity::of(1,
/// Unit::Kilogram), None).in_category(category_id).with([a_component()]).with_steps([a_step()])
/// .build()`.
pub fn a_recipe() -> RecipeBuilder {
    RecipeBuilder {
        id: example_recipe_id(),
        name: "Tarte exemple".to_string(),
        quantity: Quantity::of(8, Unit::Piece),
        noun: Some("parts".to_string()),
        category_id: None,
        icon: None,
        piece_weight_after_baking: None,
        without_nutrition_values: false,
        components: Vec::new(),
        steps: Vec::new(),
    }
}

/// An example component, valid as it is: 250 g of the example article, without a note and without
/// a loss, at the first position. `a_component().with_id(id).of(article_id).measuring(quantity)
/// .noted("pour les moules").losing(Ratio::from(20)).at(3)`, or, for a nested recipe,
/// `a_component().nesting(recipe_id).measuring(quantity)`.
pub fn a_component() -> ComponentBuilder {
    ComponentBuilder(ComponentDescription {
        id: example_component_id(),
        content: ComponentContent::Ingredient {
            article_id: example_article_id(),
        },
        quantity: Quantity::of(250, Unit::Gram),
        note: None,
        loss: None,
        position: 1,
        offer_id: None,
        variant_id: None,
        on_demand: false,
    })
}

/// The icon of an example ingredient, the wheat of its type.
pub fn wheat() -> comptoir_icons::IconKey {
    comptoir_icons::IconKey::of("wheat").expect("the wheat is in the catalogue")
}

/// An example article as the recipes read it from Purchasing: the example flour, an ingredient
/// dosed in grams. `Article { name: "Boîte exemple".to_string(), r#type: ArticleType::Packaging,
/// ..an_ingredient_article() }`.
pub fn an_ingredient_article() -> Article {
    Article {
        id: example_article_id(),
        name: "Farine exemple T55".to_string(),
        r#type: ArticleType::Ingredient,
        unit: Unit::Gram,
        icon: wheat(),
        variants: Vec::new(),
    }
}

#[derive(Debug, Clone)]
pub struct ComponentBuilder(ComponentDescription);

impl ComponentBuilder {
    pub fn with_id(mut self, id: ComponentId) -> Self {
        self.0.id = id;
        self
    }

    /// An ingredient: the article it is.
    pub fn of(mut self, article_id: ArticleId) -> Self {
        self.0.content = ComponentContent::Ingredient { article_id };
        self
    }

    /// A nested recipe, in the place of an ingredient.
    pub fn nesting(mut self, nested_recipe_id: RecipeId) -> Self {
        self.0.content = ComponentContent::Recipe { nested_recipe_id };
        self
    }

    pub fn measuring(mut self, quantity: Quantity) -> Self {
        self.0.quantity = quantity;
        self
    }

    pub fn noted(mut self, note: &str) -> Self {
        self.0.note = Some(note.to_string());
        self
    }

    /// The percentage of the loss of an ingredient, such as `Ratio::from(20)` for 20 %.
    pub fn losing(mut self, percentage: Ratio) -> Self {
        self.0.loss = Some(percentage);
        self
    }

    /// Asking for the variant of its article.
    pub fn asking_for(mut self, variant_id: VariantId) -> Self {
        self.0.variant_id = Some(variant_id);
        self
    }

    /// Pinned on the offer of its article.
    pub fn pinned_on(mut self, offer_id: OfferId) -> Self {
        self.0.offer_id = Some(offer_id);
        self
    }

    /// Offered on demand, out of the cost.
    pub fn on_demand(mut self) -> Self {
        self.0.on_demand = true;
        self
    }

    pub fn at(mut self, position: i64) -> Self {
        self.0.position = position;
        self
    }

    /// What the component is defined with.
    pub fn description(self) -> ComponentDescription {
        self.0
    }

    /// The component, or the refusal of the domain.
    pub fn definition(self) -> Result<Component, Refusal<ComponentOutcome>> {
        Component::define(&self.0)
    }

    /// The component, or a panic: a builder builds no component the domain refuses.
    pub fn build(self) -> Component {
        self.definition()
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }
}

#[derive(Debug, Clone)]
pub struct RecipeBuilder {
    id: RecipeId,
    name: String,
    quantity: Quantity,
    noun: Option<String>,
    category_id: Option<CategoryId>,
    icon: Option<String>,
    piece_weight_after_baking: Option<Quantity>,
    without_nutrition_values: bool,
    components: Vec<ComponentDescription>,
    steps: Vec<StepDescription>,
}

impl RecipeBuilder {
    pub fn with_id(mut self, id: RecipeId) -> Self {
        self.id = id;
        self
    }

    pub fn named(mut self, name: &str) -> Self {
        self.name = name.to_string();
        self
    }

    /// The yield: a quantity and, for pieces, the noun of a piece.
    pub fn yielding(mut self, quantity: Quantity, noun: Option<&str>) -> Self {
        self.quantity = quantity;
        self.noun = noun.map(str::to_string);
        self
    }

    /// In the category that has the identifier.
    pub fn in_category(mut self, category_id: CategoryId) -> Self {
        self.category_id = Some(category_id);
        self
    }

    /// With the icon that has the key, rather than the one its name suggests.
    pub fn with_icon(mut self, key: &str) -> Self {
        self.icon = Some(key.to_string());
        self
    }

    /// With what one piece weighs after baking, for a yield in pieces.
    pub fn weighing_after_baking(mut self, weight: Quantity) -> Self {
        self.piece_weight_after_baking = Some(weight);
        self
    }

    /// Marked without nutrition values.
    pub fn without_nutrition_values(mut self) -> Self {
        self.without_nutrition_values = true;
        self
    }

    /// These components beside those given before, in any order: their positions order them.
    pub fn with(mut self, components: impl IntoIterator<Item = ComponentBuilder>) -> Self {
        self.components
            .extend(components.into_iter().map(ComponentBuilder::description));
        self
    }

    /// These steps beside those given before, in any order: their positions order them.
    pub fn with_steps(mut self, steps: impl IntoIterator<Item = StepBuilder>) -> Self {
        self.steps
            .extend(steps.into_iter().map(StepBuilder::description));
        self
    }

    /// What the recipe is defined with, without its components and its steps.
    pub fn description(&self) -> RecipeDescription {
        RecipeDescription {
            id: self.id,
            name: self.name.clone(),
            r#yield: YieldDescription {
                quantity: self.quantity.clone(),
                noun: self.noun.clone(),
            },
            category_id: self.category_id,
            icon: self.icon.clone(),
            category_icon: None,
            piece_weight_after_baking: self.piece_weight_after_baking.clone(),
            without_nutrition_values: self.without_nutrition_values,
        }
    }

    /// The recipe, or a panic: a builder builds no recipe the domain refuses.
    pub fn build(self) -> Recipe {
        Recipe::of(&self.description(), &self.components, &self.steps)
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }
}

/// An example step, valid as it is: "Abaisser la pâte exemple.", without a time, at the first
/// position. `a_step().with_id(id).saying("Cuire.").working(15).using("Four exemple", 25)
/// .resting(120).at(2)`.
pub fn a_step() -> StepBuilder {
    StepBuilder(StepDescription {
        id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00b1).into(),
        content: StepContent {
            text: "Abaisser la pâte exemple.".to_string(),
            working_time: None,
            appliance: None,
            appliance_id: None,
            appliance_time: None,
            resting_time: None,
        },
        position: 1,
    })
}

#[derive(Debug, Clone)]
pub struct StepBuilder(StepDescription);

impl StepBuilder {
    pub fn with_id(mut self, id: StepId) -> Self {
        self.0.id = id;
        self
    }

    pub fn saying(mut self, text: &str) -> Self {
        self.0.content.text = text.to_string();
        self
    }

    /// The working time, in minutes.
    pub fn working(mut self, minutes: i64) -> Self {
        self.0.content.working_time = Some(minutes);
        self
    }

    /// The appliance, by its name, with its time in minutes.
    pub fn using(mut self, appliance: &str, minutes: i64) -> Self {
        self.0.content.appliance = Some(appliance.to_string());
        self.0.content.appliance_id = None;
        self.0.content.appliance_time = Some(minutes);
        self
    }

    /// The appliance of the venue, by its identifier, with its time in minutes.
    pub fn using_the_appliance(mut self, id: ApplianceId, minutes: i64) -> Self {
        self.0.content.appliance = None;
        self.0.content.appliance_id = Some(id);
        self.0.content.appliance_time = Some(minutes);
        self
    }

    /// The resting time, in minutes.
    pub fn resting(mut self, minutes: i64) -> Self {
        self.0.content.resting_time = Some(minutes);
        self
    }

    pub fn at(mut self, position: i64) -> Self {
        self.0.position = position;
        self
    }

    /// What the step is defined with.
    pub fn description(self) -> StepDescription {
        self.0
    }

    /// The step, or a panic: a builder builds no step the domain refuses.
    pub fn build(self) -> Step {
        Step::define(&self.0).unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }
}

/// An example category, valid as it is: "Tartes exemple", gold, with the citrus, first of the
/// order. `a_category().with_id(id).named("Bases exemple").coloured(CategoryColour::Lavender)
/// .showing(CategoryIcon::LAYERS).at(2).build()`.
pub fn a_category() -> CategoryBuilder {
    CategoryBuilder {
        id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00a1).into(),
        name: "Tartes exemple".to_string(),
        colour: CategoryColour::Gold,
        icon: CategoryIcon::CITRUS,
        position: 1,
    }
}

#[derive(Debug, Clone)]
pub struct CategoryBuilder {
    id: CategoryId,
    name: String,
    colour: CategoryColour,
    icon: CategoryIcon,
    position: i64,
}

impl CategoryBuilder {
    pub fn with_id(mut self, id: CategoryId) -> Self {
        self.id = id;
        self
    }

    pub fn named(mut self, name: &str) -> Self {
        self.name = name.to_string();
        self
    }

    pub fn coloured(mut self, colour: CategoryColour) -> Self {
        self.colour = colour;
        self
    }

    pub fn showing(mut self, icon: CategoryIcon) -> Self {
        self.icon = icon;
        self
    }

    /// Its place in the order, from 1.
    pub fn at(mut self, position: i64) -> Self {
        self.position = position;
        self
    }

    /// What the category is defined with.
    pub fn description(&self) -> CategoryDescription {
        CategoryDescription {
            id: self.id,
            name: self.name.clone(),
            colour: self.colour.name().to_string(),
            icon: self.icon.name().to_string(),
            position: self.position,
        }
    }

    /// The category, or a panic: a builder builds no category the domain refuses.
    pub fn build(self) -> Category {
        Category::define(&self.description())
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }
}
