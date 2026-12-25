use comptoir_kernel::{CalendarDay, Quantity, Sign};

use super::allergen::ArticleAllergens;

identifier!(
    /// The identifier of a recipe of Recipes, as Labelling names it.
    RecipeId
);

identifier!(
    /// The identifier of a component of a recipe of Recipes, as Labelling names it.
    ComponentId
);

identifier!(
    /// The identifier of an article of Purchasing, as Labelling names it.
    ArticleId
);

/// A recipe as Labelling reads it from Recipes: its components in the order of the recipe, each
/// base with its own composition, at any depth. Recipes refuses a cycle (CPT-07.2), so none
/// reaches it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Composition {
    pub recipe: RecipeId,
    pub name: String,
    /// In the order of the recipe.
    pub components: Vec<ComponentToLabel>,
    /// The day of the latest change of its components, at the venue; none when the journal holds
    /// none.
    pub changed_on: Option<CalendarDay>,
}

/// A component of a recipe as Labelling reads it: its name as the recipe holds it, the article's
/// or the base's, its note, its quantity, whether it is on demand, and what it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentToLabel {
    pub id: ComponentId,
    pub name: String,
    pub note: Option<String>,
    pub quantity: Quantity,
    /// Offered on demand, the milk of a tea (AL, choice 9): it brings its allergens, said "sur
    /// demande".
    pub on_demand: bool,
    pub content: ComponentContent,
}

/// What a component is: an article, or a base with its own composition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComponentContent {
    Article(ArticleId),
    Recipe(Box<Composition>),
}

/// What Labelling reads of an article from Purchasing: its allergens and its traces, and the day
/// of their latest change. CPT-26.6 and CPT-26.8 add its values and its name on the label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticleFacts {
    pub article: ArticleId,
    pub allergens: ArticleAllergens,
    /// The day, at the venue, of the latest change of its allergens or its traces; none while
    /// they are not typed.
    pub allergens_changed_on: Option<CalendarDay>,
}

impl Composition {
    /// The articles it reaches through its bases at any depth, each once, in the order they are
    /// reached, with the name of the component that first holds each.
    pub fn articles_reached(&self) -> Vec<(ArticleId, &str)> {
        let mut reached: Vec<(ArticleId, &str)> = Vec::new();
        for component in &self.components {
            for (article, name) in component.articles_reached() {
                if !reached.iter().any(|(known, _)| *known == article) {
                    reached.push((article, name));
                }
            }
        }
        reached
    }

    /// The latest day among the changes of its components and of those of its bases, at any
    /// depth.
    pub fn latest_change(&self) -> Option<CalendarDay> {
        let bases = self
            .components
            .iter()
            .filter_map(|component| match &component.content {
                ComponentContent::Article(_) => None,
                ComponentContent::Recipe(base) => base.latest_change(),
            });
        latest(self.changed_on.into_iter().chain(bases))
    }
}

impl ComponentToLabel {
    /// The articles it reaches: itself for an article, those of its base otherwise.
    pub fn articles_reached(&self) -> Vec<(ArticleId, &str)> {
        match &self.content {
            ComponentContent::Article(article) => vec![(*article, self.name.as_str())],
            ComponentContent::Recipe(base) => base.articles_reached(),
        }
    }
}

/// The latest of days, none for none.
pub fn latest(days: impl IntoIterator<Item = CalendarDay>) -> Option<CalendarDay> {
    days.into_iter().fold(None, |latest, day| match latest {
        Some(known) if day.compare(&known) != Sign::Positive => Some(known),
        _ => Some(day),
    })
}
