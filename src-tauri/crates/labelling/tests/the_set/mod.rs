//! The example data in the compositions and the facts of the articles in memory, shared by the
//! tests of the allergens and of the values. The example data types the allergens and the values
//! of its articles on 30 November 2026, the day its components are given as changed here. Every
//! recipe, article and figure is an example of a fictional pastry shop.

use std::convert::Infallible;

use comptoir_example_data::{
    ExampleAllergen, ExampleArticle, ExampleArticleType, ExampleCereal, ExampleComponent,
    ExampleData, ExampleNut, example_data,
};
use comptoir_kernel::{CalendarDay, Conversion, Quantity, Unit};
use comptoir_labelling::testing::{
    ComponentInMemory, HeldInMemory, InMemoryArticleFacts, InMemoryCompositions, RecipeInMemory,
    at_once,
};
use comptoir_labelling::{
    Allergen, ArticleAllergens, ArticleFacts, ArticleFactsToLabel, Cereal, LabelName, LabelPart,
    LabellingPorts, Nut, NutritionValues, TypedAllergens,
};
use uuid::Uuid;

pub fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).unwrap_or_else(|_| panic!("{text} is a day"))
}

/// The day the example data types its allergens and its values, and changes its components.
pub fn the_day_of_the_set() -> CalendarDay {
    day("2026-11-30")
}

fn allergen(example: ExampleAllergen) -> Allergen {
    Allergen::of_key(example.key()).unwrap_or_else(|| panic!("{} is an allergen", example.key()))
}

fn cereal(example: ExampleCereal) -> Cereal {
    Cereal::of_key(example.key()).unwrap_or_else(|| panic!("{} is a cereal", example.key()))
}

fn nut(example: ExampleNut) -> Nut {
    Nut::of_key(example.key()).unwrap_or_else(|| panic!("{} is a nut", example.key()))
}

/// The components of a recipe of the example data in memory, each named as the recipe holds it.
fn components_of(data: &ExampleData, recipe: Uuid) -> Vec<ComponentInMemory> {
    let name_of = |article: Uuid| {
        (data.articles.iter())
            .find(|known| known.id == article)
            .unwrap_or_else(|| panic!("an article of the set"))
            .name
            .to_string()
    };
    let recipe = (data.recipes.iter())
        .find(|known| known.id == recipe)
        .unwrap_or_else(|| panic!("a recipe of the set"));
    (recipe.components.iter())
        .map(|component| match component {
            ExampleComponent::Ingredient(ingredient) => ComponentInMemory {
                id: ingredient.id.into(),
                held: HeldInMemory::Article {
                    article: ingredient.article_id.into(),
                    name: name_of(ingredient.article_id),
                },
                note: ingredient.note.map(str::to_string),
                quantity: ingredient.quantity.clone(),
                on_demand: ingredient.on_demand,
            },
            ExampleComponent::Recipe(nested) => ComponentInMemory {
                id: nested.id.into(),
                held: HeldInMemory::Recipe(nested.nested_recipe_id.into()),
                note: None,
                quantity: nested.quantity.clone(),
                on_demand: false,
            },
        })
        .collect()
}

/// A recipe of the example data in memory, its components changed on that day.
pub fn recipe_in_memory(
    data: &ExampleData,
    recipe: Uuid,
    changed_on: CalendarDay,
) -> RecipeInMemory {
    let example = (data.recipes.iter())
        .find(|known| known.id == recipe)
        .unwrap_or_else(|| panic!("a recipe of the set"));
    RecipeInMemory {
        id: recipe.into(),
        name: example.name.to_string(),
        r#yield: example.r#yield.quantity.clone(),
        weight_after_baking: example.piece_weight_after_baking.clone(),
        without_nutrition_values: example.without_nutrition_values,
        components: components_of(data, recipe),
        changed_on: Some(changed_on),
    }
}

/// The recipes of the example data in memory.
fn compositions(data: &ExampleData) -> InMemoryCompositions {
    (data.recipes.iter()).fold(InMemoryCompositions::default(), |held, recipe| {
        held.holding(recipe_in_memory(data, recipe.id, the_day_of_the_set()))
    })
}

/// The values per 100 g of an article of the example data, its energy typed left out.
fn values_of(article: &ExampleArticle) -> Option<NutritionValues> {
    (article.nutrition.as_ref()).map(|typed| NutritionValues {
        fat: typed.fat.clone(),
        saturates: typed.saturates.clone(),
        carbohydrate: typed.carbohydrate.clone(),
        sugars: typed.sugars.clone(),
        protein: typed.protein.clone(),
        salt: typed.salt.clone(),
    })
}

/// The conversions of an article of the example data: the weight of a piece, the set giving no
/// weight of a litre and no variant.
fn conversions_of(article: &ExampleArticle) -> Vec<Conversion> {
    (article.piece_weight.iter())
        .map(|weight| {
            Conversion::between(Quantity::of(1, Unit::Piece), weight.clone())
                .unwrap_or_else(|_| panic!("the weight of a piece of {}", article.name))
        })
        .collect()
}

/// A name on the label as Purchasing parses it, the words between single asterisks marked
/// (CPT-26.2): `farine de *blé*`.
pub fn label_name(typed: &str) -> LabelName {
    LabelName {
        parts: (typed.split('*').enumerate())
            .filter(|(_, text)| !text.is_empty())
            .map(|(at, text)| LabelPart {
                text: text.to_string(),
                marked: at % 2 == 1,
            })
            .collect(),
    }
}

/// The facts of the articles of the example data in memory: a packaging holds none, an article
/// typed was typed on the day of the set.
fn article_facts(data: &ExampleData) -> InMemoryArticleFacts {
    data.articles
        .iter()
        .fold(InMemoryArticleFacts::default(), |held, article| {
            let allergens = match (&article.allergens, article.r#type) {
                (_, ExampleArticleType::Packaging) => ArticleAllergens::none(),
                (None, _) => ArticleAllergens::NotTyped,
                (Some(typed), _) => ArticleAllergens::Typed(TypedAllergens {
                    contained: typed.contained.iter().map(|&a| allergen(a)).collect(),
                    cereals: typed.cereals.iter().map(|&c| cereal(c)).collect(),
                    nuts: typed.nuts.iter().map(|&n| nut(n)).collect(),
                    traces: typed.traces.iter().map(|&a| allergen(a)).collect(),
                }),
            };
            let allergens_changed_on = allergens.as_typed().map(|_| the_day_of_the_set());
            held.holding(ArticleFacts {
                article: article.id.into(),
                allergens,
                allergens_changed_on,
                values: values_of(article),
                conversions: conversions_of(article),
                label_name: article.label_name.map(label_name),
            })
        })
}

/// The example data in memory.
pub struct TheSet {
    pub data: ExampleData,
    pub compositions: InMemoryCompositions,
    pub articles: InMemoryArticleFacts,
}

impl TheSet {
    pub fn new() -> Self {
        let data = example_data();
        Self {
            compositions: compositions(&data),
            articles: article_facts(&data),
            data,
        }
    }

    /// The set with these facts of an article in the place of its own.
    pub fn with(self, facts: ArticleFacts) -> Self {
        Self {
            articles: self.articles.holding(facts),
            ..self
        }
    }

    /// The set with this recipe in the place of its own.
    pub fn with_recipe(self, recipe: RecipeInMemory) -> Self {
        Self {
            compositions: self.compositions.holding(recipe),
            ..self
        }
    }

    /// The facts of an article of the set as the set holds them.
    pub fn facts_of(&self, article: Uuid) -> ArticleFacts {
        let read: Result<_, Infallible> =
            at_once(self.articles.facts_of_articles(&[article.into()]));
        let facts = read.unwrap_or_else(|never| match never {});
        (facts.into_iter().next()).unwrap_or_else(|| panic!("an article of the set"))
    }

    pub fn ports(&self) -> LabellingPorts<'_, InMemoryCompositions, InMemoryArticleFacts> {
        LabellingPorts {
            compositions: &self.compositions,
            articles: &self.articles,
        }
    }
}
