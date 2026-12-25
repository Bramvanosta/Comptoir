//! For tests only (feature `test-support`): the compositions of the recipes and the facts of the
//! articles in memory, the doubles of the ports Recipes and Purchasing fulfil through the app
//! crate, and the value of a future that waits on nothing.

use std::convert::Infallible;
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use comptoir_kernel::{CalendarDay, Quantity};

use crate::{
    ArticleFacts, ArticleFactsToLabel, ArticleId, ComponentContent, ComponentId, ComponentToLabel,
    Composition, CompositionsToLabel, RecipeId,
};

/// The value of a future in memory, which waits on nothing: the doubles below never wait.
pub fn at_once<T>(future: impl Future<Output = T>) -> T {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("a future in memory waited"),
    }
}

/// What a component in memory holds: an article by its name, or a recipe held in memory too.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeldInMemory {
    Article { article: ArticleId, name: String },
    Recipe(RecipeId),
}

/// A component of a recipe in memory, a base named by its recipe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentInMemory {
    pub id: ComponentId,
    pub held: HeldInMemory,
    pub note: Option<String>,
    pub quantity: Quantity,
    pub on_demand: bool,
}

/// A recipe in memory, its bases named by their identifiers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeInMemory {
    pub id: RecipeId,
    pub name: String,
    pub r#yield: Quantity,
    pub weight_after_baking: Option<Quantity>,
    pub without_nutrition_values: bool,
    pub components: Vec<ComponentInMemory>,
    pub changed_on: Option<CalendarDay>,
}

/// The deepest a composition in memory goes: deeper is a cycle, which Recipes refuses.
const DEEPEST: usize = 64;

/// The recipes of the station in memory, each composition built at any depth when it is read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InMemoryCompositions {
    recipes: Vec<RecipeInMemory>,
}

impl InMemoryCompositions {
    /// This recipe too, in the place of the one that has its identifier.
    pub fn holding(mut self, recipe: RecipeInMemory) -> Self {
        self.recipes.retain(|known| known.id != recipe.id);
        self.recipes.push(recipe);
        self
    }

    fn built(&self, recipe: RecipeId, depth: usize) -> Option<Composition> {
        assert!(depth < DEEPEST, "a recipe in memory holds itself");
        let recipe = self.recipes.iter().find(|known| known.id == recipe)?;
        let components = (recipe.components.iter())
            .map(|component| {
                let (name, content) = match &component.held {
                    HeldInMemory::Article { article, name } => {
                        (name.clone(), ComponentContent::Article(*article))
                    }
                    HeldInMemory::Recipe(base) => {
                        let base = (self.built(*base, depth + 1))
                            .unwrap_or_else(|| panic!("a base in memory is a recipe in memory"));
                        (base.name.clone(), ComponentContent::Recipe(Box::new(base)))
                    }
                };
                ComponentToLabel {
                    id: component.id,
                    name,
                    note: component.note.clone(),
                    quantity: component.quantity.clone(),
                    on_demand: component.on_demand,
                    content,
                }
            })
            .collect();
        Some(Composition {
            recipe: recipe.id,
            name: recipe.name.clone(),
            r#yield: recipe.r#yield.clone(),
            weight_after_baking: recipe.weight_after_baking.clone(),
            without_nutrition_values: recipe.without_nutrition_values,
            components,
            changed_on: recipe.changed_on,
        })
    }
}

impl CompositionsToLabel for InMemoryCompositions {
    type Error = Infallible;

    async fn composition_of(&self, recipe: RecipeId) -> Result<Option<Composition>, Infallible> {
        Ok(self.built(recipe, 0))
    }
}

/// The facts of the articles of the station in memory.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InMemoryArticleFacts {
    articles: Vec<ArticleFacts>,
}

impl InMemoryArticleFacts {
    /// These facts too, in the place of those of the same article.
    pub fn holding(mut self, facts: ArticleFacts) -> Self {
        self.articles.retain(|known| known.article != facts.article);
        self.articles.push(facts);
        self
    }
}

impl ArticleFactsToLabel for InMemoryArticleFacts {
    type Error = Infallible;

    async fn facts_of_articles(
        &self,
        articles: &[ArticleId],
    ) -> Result<Vec<ArticleFacts>, Infallible> {
        Ok((self.articles.iter())
            .filter(|facts| articles.contains(&facts.article))
            .cloned()
            .collect())
    }
}
