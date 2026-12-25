use comptoir_kernel::{CalendarDay, Conversion, Quantity, Sign};

use super::allergen::ArticleAllergens;
use super::values::NutritionValues;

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

/// A recipe as Labelling reads it from Recipes: its yield, the weight of a piece after baking and
/// its mark without nutrition values, and its components in the order of the recipe, each base
/// with its own composition, at any depth. Recipes refuses a cycle (CPT-07.2), so none reaches it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Composition {
    pub recipe: RecipeId,
    pub name: String,
    /// The quantity of its reference batch, above zero: a mass, a volume or pieces.
    pub r#yield: Quantity,
    /// For a yield in pieces, what one piece weighs after baking, a mass; none until it is weighed
    /// (CPT-26.18).
    pub weight_after_baking: Option<Quantity>,
    /// Marked "sans valeurs nutritionnelles", an infusion: it gives its allergens alone (AL,
    /// choice 16).
    pub without_nutrition_values: bool,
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
/// of their latest change; its values per 100 g and the conversions its cost converts with; its
/// name on the label (CPT-26.8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticleFacts {
    pub article: ArticleId,
    pub allergens: ArticleAllergens,
    /// The day, at the venue, of the latest change of its allergens or its traces; none while
    /// they are not typed.
    pub allergens_changed_on: Option<CalendarDay>,
    /// What 100 g of it hold, its energy typed left out: a recipe calculates its own by Annex XIV
    /// (AL, choice 3). None while they are not typed, and for a packaging.
    pub values: Option<NutritionValues>,
    /// The conversions its cost converts a quantity with, those of the variant of its preferred
    /// offer first, then its own: the weight of a piece, of a litre. What a component in pieces
    /// or in litres weighs into the bowl ("The total weight of the ingredients of a recipe").
    pub conversions: Vec<Conversion>,
    /// Its name on the label, the words it marks to emphasise, a compound article's own list in it
    /// (AL, choice 5); none while none is typed, its name then standing for it, nothing marked.
    pub label_name: Option<LabelName>,
}

/// The name of an article on a label as Purchasing parses it (CPT-26.2), in parts marked to be
/// emphasised or not: "farine de *blé*" is "farine de " then "blé" marked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LabelName {
    /// In their order, none empty.
    pub parts: Vec<LabelPart>,
}

/// A part of a name on the label: words as they are written, marked to be emphasised or not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LabelPart {
    pub text: String,
    pub marked: bool,
}

impl LabelName {
    /// Whether it marks a word to emphasise.
    pub fn marks_a_word(&self) -> bool {
        self.parts.iter().any(|part| part.marked)
    }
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
