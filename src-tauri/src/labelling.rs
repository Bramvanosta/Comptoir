//! Labelling composed at the root of the application (CPT-26.19): the ports a recipe's allergens,
//! values and list of ingredients read through, fulfilled from Recipes and Purchasing, the one
//! place where the three contexts meet for a label.
//!
//! A recipe's composition is its expanded read of Recipes, every recipe below it in one read (the
//! recipes with their components, then their ingredients), and the day of the latest change of
//! each recipe's components from the change journal, a component removed since counted, in one
//! read. The facts of the articles are read from Purchasing by their identifiers, the articles and
//! their variants in one read each, the preferred offers today at the venue in one, and the day of
//! the latest change of their allergens or traces from the journal in one: as many statements
//! whatever the depth of the recipe and the number of its components. The reads of the two
//! contexts are not one transaction, as those of the costs: a change between them shows at the
//! next read. Nothing is kept between two reads, so that a change shows at the next.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use comptoir_journal::ChangeJournalReading;
use comptoir_kernel::{CalendarDay, Sign, StationTime};
use comptoir_labelling::{
    self as labelling, ArticleFacts, ArticleFactsToLabel, ComponentContent, ComponentToLabel,
    Composition, CompositionsToLabel, LabelName, LabelPart, NutritionValues, TypedAllergens,
};
use comptoir_purchasing::{
    ARTICLE_OBJECT_KIND, Allergens, ArticleType, ArticlesByIdentifier, OfferReading,
};
use comptoir_recipes::{
    COMPONENT_OBJECT_KIND, ExpandedComponent, IngredientReading, ReadRecipePorts,
    RecipeAmongExpanded, RecipeReading, read_expanded_recipe,
};
use comptoir_sqlite::{Database, SqliteReadUnit, SqliteWriteUnit};
use uuid::Uuid;

use crate::recipes::IngredientsReadFromPurchasing;

/// The field of an entry of a component that names the recipe it is a line of.
const RECIPE_OF_A_COMPONENT: &str = "recipeId";

/// The fields of an entry of an article that change its allergens: those it contains, with their
/// cereals and nuts, and its traces.
const ALLERGEN_FIELDS: [&str; 2] = ["allergens", "traces"];

/// The compositions of the recipes, read from Recipes through `R` and `I`, the day of the latest
/// change of their components from the journal through `J`, said at the station.
pub struct CompositionsOfRecipes<'a, R, I, J> {
    pub recipes: &'a R,
    pub ingredients: &'a I,
    pub journal: &'a J,
    pub station_time: &'a dyn StationTime,
}

impl<R, I, J> CompositionsToLabel for CompositionsOfRecipes<'_, R, I, J>
where
    R: RecipeReading,
    I: IngredientReading<Error = R::Error>,
    J: ChangeJournalReading<Error = R::Error>,
{
    type Error = R::Error;

    async fn composition_of(
        &self,
        recipe: labelling::RecipeId,
    ) -> Result<Option<Composition>, R::Error> {
        let read = read_expanded_recipe(
            ReadRecipePorts {
                recipes: self.recipes,
                ingredients: self.ingredients,
                // A label reads no step.
                appliances: &(),
            },
            Uuid::from(recipe).into(),
        )
        .await?;
        // A refusal of Recipes is a recipe it does not have.
        let Ok(expanded) = read else {
            return Ok(None);
        };
        let owners: Vec<String> = (expanded.recipes.iter())
            .map(|read| read.id.to_string())
            .collect();
        let owned = self
            .journal
            .latest_entries_of_what_is_owned(COMPONENT_OBJECT_KIND, RECIPE_OF_A_COMPONENT, &owners)
            .await?;
        let mut changed_on: HashMap<String, CalendarDay> = HashMap::new();
        for entry in owned {
            let day = self
                .station_time
                .at_the_station(entry.latest.entry.happened_at())
                .day;
            let latest = changed_on.entry(entry.owner).or_insert(day);
            if day.compare(latest) == Sign::Positive {
                *latest = day;
            }
        }
        let by_id: HashMap<Uuid, &RecipeAmongExpanded> = (expanded.recipes.iter())
            .map(|read| (Uuid::from(read.id), read))
            .collect();
        Ok(Some(composition_among(
            Uuid::from(expanded.recipe_id),
            &by_id,
            &changed_on,
        )))
    }
}

/// The composition of a recipe among those of its expanded read, each base with its own.
fn composition_among(
    id: Uuid,
    recipes: &HashMap<Uuid, &RecipeAmongExpanded>,
    changed_on: &HashMap<String, CalendarDay>,
) -> Composition {
    // Never missing: the expanded read holds every recipe below the one asked.
    let Some(recipe) = recipes.get(&id) else {
        panic!("Recipes reads no recipe {id} below the one asked.")
    };
    let components = (recipe.components.iter())
        .map(|read| match read {
            ExpandedComponent::WithIngredient(read) => ComponentToLabel {
                id: Uuid::from(read.component.id()).into(),
                name: read.ingredient.name.clone(),
                note: read.component.note().map(str::to_string),
                quantity: read.component.quantity().clone(),
                on_demand: read.component.is_on_demand(),
                content: ComponentContent::Article(Uuid::from(read.ingredient.id).into()),
            },
            ExpandedComponent::WithNestedRecipeId(read) => {
                let base =
                    composition_among(Uuid::from(read.nested_recipe_id), recipes, changed_on);
                ComponentToLabel {
                    id: Uuid::from(read.component.id()).into(),
                    name: base.name.clone(),
                    note: read.component.note().map(str::to_string),
                    quantity: read.component.quantity().clone(),
                    on_demand: read.component.is_on_demand(),
                    content: ComponentContent::Recipe(Box::new(base)),
                }
            }
        })
        .collect();
    Composition {
        recipe: id.into(),
        name: recipe.name.value().to_string(),
        r#yield: recipe.r#yield.quantity().clone(),
        weight_after_baking: recipe.piece_weight_after_baking.clone(),
        without_nutrition_values: recipe.without_nutrition_values,
        components,
        changed_on: changed_on.get(&recipe.id.to_string()).copied(),
    }
}

/// The facts of the articles, read from Purchasing through `P` by their identifiers, the day of
/// the latest change of their allergens from the journal through `J`, said at the station, which
/// today is read from.
pub struct FactsOfPurchasing<'a, P, J> {
    pub articles: &'a P,
    pub journal: &'a J,
    pub station_time: &'a dyn StationTime,
}

impl<P, J> ArticleFactsToLabel for FactsOfPurchasing<'_, P, J>
where
    P: ArticlesByIdentifier + OfferReading<Error = <P as ArticlesByIdentifier>::Error>,
    J: ChangeJournalReading<Error = <P as ArticlesByIdentifier>::Error>,
{
    type Error = <P as ArticlesByIdentifier>::Error;

    async fn facts_of_articles(
        &self,
        articles: &[labelling::ArticleId],
    ) -> Result<Vec<ArticleFacts>, Self::Error> {
        if articles.is_empty() {
            return Ok(Vec::new());
        }
        let asked: Vec<comptoir_purchasing::ArticleId> =
            (articles.iter()).map(|&id| Uuid::from(id).into()).collect();
        let found = self.articles.find_articles_by_ids(&asked).await?;
        let variants = self.articles.find_variants_of_articles(&asked).await?;
        let preferred = self
            .articles
            .preferred_offers(&self.station_time.today())
            .await?;
        let ids: Vec<String> = asked.iter().map(ToString::to_string).collect();
        let changes = self
            .journal
            .latest_entries_holding(ARTICLE_OBJECT_KIND, &ids, &ALLERGEN_FIELDS)
            .await?;
        let changed_on: HashMap<&str, CalendarDay> = (changes.iter())
            .map(|recorded| {
                let day = (self.station_time)
                    .at_the_station(recorded.entry.happened_at())
                    .day;
                (recorded.entry.object_id(), day)
            })
            .collect();
        Ok(found
            .iter()
            .map(|article| {
                // Its preferred offer converts as the variant it belongs to, as its cost does.
                let of_the_preferred = (preferred.iter())
                    .find(|offer| offer.preferred.offer.article_id() == article.id())
                    .and_then(|offer| offer.preferred.offer.variant_id())
                    .and_then(|id| variants.iter().find(|variant| variant.id() == id));
                let conversions = of_the_preferred.map_or_else(
                    || article.conversions(),
                    |variant| article.as_its_variant(variant).conversions(),
                );
                let allergens = allergens_of(article);
                let allergens_changed_on = allergens
                    .as_typed()
                    .and_then(|_| changed_on.get(article.id().to_string().as_str()).copied());
                ArticleFacts {
                    article: Uuid::from(article.id()).into(),
                    allergens,
                    allergens_changed_on,
                    values: article.values().map(|sourced| values_of(sourced.values())),
                    conversions,
                    label_name: article.label_name().map(label_name_of),
                }
            })
            .collect())
    }
}

/// The allergens of an article in the words of Labelling: a packaging holds none (AL, choice 1).
fn allergens_of(article: &comptoir_purchasing::Article) -> labelling::ArticleAllergens {
    if article.article_type() == ArticleType::Packaging {
        return labelling::ArticleAllergens::none();
    }
    match article.allergens() {
        Allergens::NotTyped => labelling::ArticleAllergens::NotTyped,
        Allergens::Typed(typed) => labelling::ArticleAllergens::Typed(TypedAllergens {
            contained: typed.contained().into_iter().map(allergen_of).collect(),
            cereals: (typed.cereals().into_iter())
                .map(|cereal| {
                    labelling::Cereal::of_key(cereal.key())
                        .unwrap_or_else(|| panic!("Labelling knows no cereal {}", cereal.key()))
                })
                .collect(),
            nuts: (typed.nuts().into_iter())
                .map(|nut| {
                    labelling::Nut::of_key(nut.key())
                        .unwrap_or_else(|| panic!("Labelling knows no nut {}", nut.key()))
                })
                .collect(),
            traces: typed.traces().into_iter().map(allergen_of).collect(),
        }),
    }
}

/// An allergen of Purchasing in the words of Labelling, by its key: both list the fourteen of
/// Annex II.
fn allergen_of(allergen: comptoir_purchasing::Allergen) -> labelling::Allergen {
    labelling::Allergen::of_key(allergen.key())
        .unwrap_or_else(|| panic!("Labelling knows no allergen {}", allergen.key()))
}

/// The six values of an article per 100 g in the words of Labelling, its energy left out: a
/// recipe's is calculated by Annex XIV (AL, choice 3).
fn values_of(values: &comptoir_purchasing::NutritionValues) -> NutritionValues {
    NutritionValues {
        fat: values.fat().clone(),
        saturates: values.saturates().clone(),
        carbohydrate: values.carbohydrate().clone(),
        sugars: values.sugars().clone(),
        protein: values.protein().clone(),
        salt: values.salt().clone(),
    }
}

/// The name on the label of an article in the words of Labelling, its marked words apart.
fn label_name_of(name: &comptoir_purchasing::LabelName) -> LabelName {
    LabelName {
        parts: (name.parts().iter())
            .map(|part| LabelPart {
                text: part.text.clone(),
                marked: part.marked,
            })
            .collect(),
    }
}

/// The ports of a label read once: the first read of a composition and of the facts of articles
/// is kept for the rest of one operation, so that the allergens, the values and the list it gives
/// are drawn from the same reads, and its statements are those of one read. A new operation makes
/// a new one: nothing is kept between two.
pub struct ReadOnce<'a, C, A> {
    compositions: &'a C,
    articles: &'a A,
    read: Mutex<Read>,
}

#[derive(Default)]
struct Read {
    compositions: HashMap<labelling::RecipeId, Option<Composition>>,
    facts: Option<(Vec<labelling::ArticleId>, Vec<ArticleFacts>)>,
}

impl<'a, C, A> ReadOnce<'a, C, A> {
    pub fn over(compositions: &'a C, articles: &'a A) -> Self {
        Self {
            compositions,
            articles,
            read: Mutex::new(Read::default()),
        }
    }

    fn kept<T>(&self, read: impl FnOnce(&Read) -> Option<T>) -> Option<T> {
        read(&self.read.lock().unwrap_or_else(PoisonError::into_inner))
    }

    fn keep(&self, write: impl FnOnce(&mut Read)) {
        write(&mut self.read.lock().unwrap_or_else(PoisonError::into_inner));
    }
}

impl<C, A> CompositionsToLabel for ReadOnce<'_, C, A>
where
    C: CompositionsToLabel,
{
    type Error = C::Error;

    async fn composition_of(
        &self,
        recipe: labelling::RecipeId,
    ) -> Result<Option<Composition>, C::Error> {
        if let Some(kept) = self.kept(|read| read.compositions.get(&recipe).cloned()) {
            return Ok(kept);
        }
        let read = self.compositions.composition_of(recipe).await?;
        self.keep(|kept| {
            kept.compositions.insert(recipe, read.clone());
        });
        Ok(read)
    }
}

impl<C, A> ArticleFactsToLabel for ReadOnce<'_, C, A>
where
    A: ArticleFactsToLabel,
{
    type Error = A::Error;

    async fn facts_of_articles(
        &self,
        articles: &[labelling::ArticleId],
    ) -> Result<Vec<ArticleFacts>, A::Error> {
        let kept = self.kept(|read| {
            read.facts
                .as_ref()
                .filter(|(asked, _)| asked.as_slice() == articles)
                .map(|(_, facts)| facts.clone())
        });
        if let Some(kept) = kept {
            return Ok(kept);
        }
        let read = self.articles.facts_of_articles(articles).await?;
        self.keep(|kept| kept.facts = Some((articles.to_vec(), read.clone())));
        Ok(read)
    }
}

/// The labelling on the database of the station: the recipes and the articles read through a unit
/// of it outside any write, the journal through a read unit, said at the station. The window, the
/// journeys' shell and the tests on SQLite compose it per operation.
pub struct LabellingOnSqlite<'a> {
    unit: &'a SqliteWriteUnit,
    ingredients: IngredientsReadFromPurchasing<'a, SqliteWriteUnit>,
    journal: SqliteReadUnit,
    station_time: &'a dyn StationTime,
}

impl<'a> LabellingOnSqlite<'a> {
    /// The labelling read through `unit`, which reads the recipes and the articles outside any
    /// write, and the journal of `database`.
    pub fn on(
        unit: &'a SqliteWriteUnit,
        database: &Database,
        station_time: &'a dyn StationTime,
    ) -> Self {
        Self {
            unit,
            ingredients: IngredientsReadFromPurchasing::new(unit),
            journal: SqliteReadUnit::new(database.pool().clone()),
            station_time,
        }
    }

    /// The compositions of the recipes, from Recipes.
    pub fn compositions(
        &self,
    ) -> CompositionsOfRecipes<
        '_,
        SqliteWriteUnit,
        IngredientsReadFromPurchasing<'a, SqliteWriteUnit>,
        SqliteReadUnit,
    > {
        CompositionsOfRecipes {
            recipes: self.unit,
            ingredients: &self.ingredients,
            journal: &self.journal,
            station_time: self.station_time,
        }
    }

    /// The facts of the articles, from Purchasing.
    pub fn facts(&self) -> FactsOfPurchasing<'_, SqliteWriteUnit, SqliteReadUnit> {
        FactsOfPurchasing {
            articles: self.unit,
            journal: &self.journal,
            station_time: self.station_time,
        }
    }
}
