//! The operation of the proposals of components, answering the JSON of the route of the TypeScript
//! server it replaced (removed in CPT-08.6): what a recipe may take as a component, from a few
//! letters of its name, where Recipes, Purchasing and the material cost meet. It writes nothing.

use std::collections::{HashMap, HashSet};
use std::fmt::Display;
use std::sync::Arc;

use comptoir_kernel::{
    self as kernel, AT_LEAST, folded_for_a_search, in_french_order,
    shown_amount_per_reference_unit, shown_count, shown_number,
};
use comptoir_profitability::{MaterialCost, material_costs_of};
use comptoir_purchasing::{
    self as purchasing, ArticleReading, ArticleWithItsUnitPrice, OfferReading, ReadUnitPricePorts,
    list_articles_with_their_unit_prices, list_offers_with_their_unit_prices,
    list_variants_with_their_unit_prices,
};
use comptoir_recipes::{
    ExpandedComponent, IngredientReading, ReadRecipePorts, RecipeAmongExpanded, RecipeReading,
    list_expanded_recipes, recipes_nestable_in, unknown_recipe_message,
};
use uuid::Uuid;

use super::costs::cost_unit_price_of;
use super::input::{LONGEST_NAME_READ, bounded};
use super::unit_prices::unit_price_of;
use crate::contract::{
    ComponentProposal, ComponentProposals, ErrorDto, IngredientKind, IngredientProposal, Quantity,
    RecipeKind, RecipeProposal, Unit, sentence_of,
};
use crate::profitability::{CostsPorts, articles_to_cost, recipe_to_cost_of_its_material};

/// The fewest characters a search is made with, once folded: one letter would match nearly every
/// name.
pub const SHORTEST_SEARCH: usize = 2;

/// The most proposals of each kind: past it, a person types one letter more.
pub const PROPOSALS_PER_KIND: usize = 20;

/// The components the recipe that has the identifier may be given whose name holds the search,
/// whatever its accents, its ligatures and its case: the articles that are not packaging, each with
/// its unit price today at the venue, then the recipes it may hold without containing itself, each
/// with its cost per unit and whether that cost is complete, each kind in the order of French and
/// bounded to `PROPOSALS_PER_KIND`, each marked when the recipe already has it among its
/// components. The search is judged first, as the route's schema judged it: no longer than a name
/// is read, and `SHORTEST_SEARCH` characters at least once folded. Four reads whatever the number
/// of articles and recipes: every recipe expanded (two), then, when the recipe is known, every
/// article with its unit price (two); the rest is computed. The reads are not one transaction.
pub async fn list_component_proposals_inner<P, R, I, V, E>(
    ports: &CostsPorts<'_, P, R, I, V>,
    recipe_id: Uuid,
    search: String,
) -> Result<ComponentProposals, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    E: Display,
{
    proposals_for(ports, Some(recipe_id), search).await
}

/// What the draft of a recipe read from a photo may take for a line, from a few letters of its
/// name (CPT-24.9): as `list_component_proposals_inner` proposes them, for a recipe that does not
/// exist yet, so that every recipe may be nested and none is held already.
pub async fn list_draft_proposals_inner<P, R, I, V, E>(
    ports: &CostsPorts<'_, P, R, I, V>,
    search: String,
) -> Result<ComponentProposals, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    E: Display,
{
    proposals_for(ports, None, search).await
}

/// The proposals for the recipe that has the identifier, or for a recipe not created yet.
async fn proposals_for<P, R, I, V, E>(
    ports: &CostsPorts<'_, P, R, I, V>,
    recipe_id: Option<Uuid>,
    search: String,
) -> Result<ComponentProposals, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    E: Display,
{
    judged(&search)?;
    let recipes = list_expanded_recipes(ReadRecipePorts {
        recipes: ports.recipes,
        ingredients: ports.ingredient_reading,
        // The costs take a step's appliance by its identifier: they read no name of one.
        appliances: &(),
    })
    .await
    .map_err(ErrorDto::database)?;
    let (held, nestable) = match recipe_id {
        Some(recipe_id) => {
            let recipe = recipes
                .iter()
                .find(|recipe| Uuid::from(recipe.id) == recipe_id);
            let nestable = recipes_nestable_in(recipe_id.into(), &recipes);
            let (Some(recipe), Some(nestable)) = (recipe, nestable) else {
                return Err(ErrorDto::UnknownRecipe {
                    message: sentence_of(&unknown_recipe_message(recipe_id.into())),
                });
            };
            (held_by(recipe), nestable)
        }
        None => (HashSet::new(), recipes.clone()),
    };
    let unit_price_ports = || ReadUnitPricePorts {
        articles: ports.purchasing,
        offers: ports.purchasing,
        station_time: ports.station_time,
    };
    let articles = list_articles_with_their_unit_prices(unit_price_ports())
        .await
        .map_err(ErrorDto::database)?;
    let offers = list_offers_with_their_unit_prices(unit_price_ports(), &articles)
        .await
        .map_err(ErrorDto::database)?;
    let variants = list_variants_with_their_unit_prices(unit_price_ports(), &articles, &offers)
        .await
        .map_err(ErrorDto::database)?;
    let costs = material_costs_of(
        &recipes
            .iter()
            .map(recipe_to_cost_of_its_material)
            .collect::<Vec<_>>(),
        &articles_to_cost(&articles, &offers, &variants),
    )
    .map_err(ErrorDto::database)?;
    let searched = folded_for_a_search(&search);
    let ingredients = ingredient_proposals(&articles, &searched, &held);
    let recipes = recipe_proposals(nestable, &searched, &held, &costs);
    let (ingredients_counted, recipes_counted) = (counted(&ingredients), counted(&recipes));
    let every = ingredients_counted + recipes_counted;
    Ok(ComponentProposals {
        proposals: ingredients.into_iter().chain(recipes).collect(),
        every_shown: shown_number(every),
        recipes_shown: shown_number(recipes_counted),
        ingredients_shown: shown_number(ingredients_counted),
        proposals_shown: shown_count(every, "proposition", "propositions"),
    })
}

/// How many proposals there are, which `PROPOSALS_PER_KIND` bounds.
fn counted(proposals: &[ComponentProposal]) -> u64 {
    u64::try_from(proposals.len()).expect("a count of proposals fits a u64")
}

/// The search, or the route's refusal of it: longer than a name is read, or shorter than
/// `SHORTEST_SEARCH` characters once its spaces around are dropped.
pub(super) fn judged(search: &str) -> Result<(), ErrorDto> {
    bounded("search", search, LONGEST_NAME_READ)?;
    if folded_for_a_search(search).chars().count() >= SHORTEST_SEARCH {
        return Ok(());
    }
    Err(ErrorDto::invalid_input(
        "search",
        &format!(
            "a search holds {SHORTEST_SEARCH} characters at least once its spaces around are dropped"
        ),
    ))
}

/// Whether a name holds the search, already folded, whatever its accents, its ligatures and its
/// case, as `holds_the_search` judges it with the search folded once for every name.
pub(super) fn holds(name: &str, searched: &str) -> bool {
    folded_for_a_search(name).contains(searched)
}

/// What the recipe holds already: the articles and the recipes of its components.
fn held_by(recipe: &RecipeAmongExpanded) -> HashSet<Uuid> {
    recipe
        .components
        .iter()
        .map(|component| match component {
            ExpandedComponent::WithIngredient(read) => Uuid::from(read.ingredient.id),
            ExpandedComponent::WithNestedRecipeId(read) => Uuid::from(read.nested_recipe_id),
        })
        .collect()
}

fn ingredient_proposals(
    articles: &[ArticleWithItsUnitPrice],
    searched: &str,
    held: &HashSet<Uuid>,
) -> Vec<ComponentProposal> {
    let mut found: Vec<&ArticleWithItsUnitPrice> = articles
        .iter()
        .filter(|read| read.article.article_type() != purchasing::ArticleType::Packaging)
        .filter(|read| holds(read.article.name().value(), searched))
        .collect();
    found.sort_by(|first, second| {
        in_french_order(first.article.name().value(), second.article.name().value()).into()
    });
    found
        .into_iter()
        .take(PROPOSALS_PER_KIND)
        .map(|read| {
            let article = &read.article;
            let id = Uuid::from(article.id());
            ComponentProposal::Ingredient(IngredientProposal {
                kind: IngredientKind::Ingredient,
                id: id.to_string(),
                name: article.name().value().to_string(),
                article_type: article.article_type().into(),
                icon: article.icon().as_str().to_string(),
                unit: article.unit().into(),
                unit_price: unit_price_of(&read.unit_price),
                unit_price_shown: read.unit_price.as_ref().ok().map(|priced| {
                    shown_amount_per_reference_unit(&priced.amount, priced.per.unit())
                }),
                is_in_the_recipe: held.contains(&id),
                units: units_from(article.unit(), |_| true),
            })
        })
        .collect()
}

/// The units a quantity may be typed in, `first` first, then those `offered` keeps of the others,
/// in the order a message lists them.
fn units_from(first: kernel::Unit, offered: impl Fn(kernel::Unit) -> bool) -> Vec<Unit> {
    std::iter::once(first)
        .chain(
            kernel::Unit::ALL
                .into_iter()
                .filter(|unit| *unit != first && offered(*unit)),
        )
        .map(Unit::from)
        .collect()
}

fn recipe_proposals(
    mut nestable: Vec<RecipeAmongExpanded>,
    searched: &str,
    held: &HashSet<Uuid>,
    costs: &[Arc<MaterialCost>],
) -> Vec<ComponentProposal> {
    let cost_of: HashMap<Uuid, &MaterialCost> = costs
        .iter()
        .map(|cost| (Uuid::from(cost.recipe_id), cost.as_ref()))
        .collect();
    nestable.retain(|recipe| holds(recipe.name.value(), searched));
    nestable
        .sort_by(|first, second| in_french_order(first.name.value(), second.name.value()).into());
    nestable
        .into_iter()
        .take(PROPOSALS_PER_KIND)
        .map(|recipe| {
            let id = Uuid::from(recipe.id);
            // Never none: a cost is computed for every recipe read.
            let cost = cost_of
                .get(&id)
                .unwrap_or_else(|| panic!("No cost was computed for the recipe {id}."));
            ComponentProposal::Recipe(RecipeProposal {
                kind: RecipeKind::Recipe,
                id: id.to_string(),
                name: recipe.name.value().to_string(),
                r#yield: Quantity::of(recipe.r#yield.quantity()),
                yield_noun: recipe.r#yield.noun().map(str::to_string),
                category_id: recipe.category_id.map(|category| category.to_string()),
                icon: recipe.icon.name().to_string(),
                cost_per_unit: cost_unit_price_of(&cost.per_unit),
                cost_is_complete: cost.missing.is_empty(),
                cost_per_unit_shown: cost_per_unit_shown(cost),
                is_in_the_recipe: held.contains(&id),
                units: units_from(recipe.r#yield.quantity().unit(), |unit| {
                    unit.dimension() == recipe.r#yield.quantity().unit().dimension()
                }),
            })
        })
        .collect()
}

/// The cost per unit of a recipe as a proposal says it, for the reference quantity of its yield, an
/// at least when it misses something.
fn cost_per_unit_shown(cost: &MaterialCost) -> String {
    let shown = shown_amount_per_reference_unit(cost.per_unit.amount(), cost.per_unit.unit());
    if cost.missing.is_empty() {
        shown
    } else {
        format!("{AT_LEAST} {shown}")
    }
}

/// The Tauri command of the proposals of components, its operation on the Purchasing and the
/// Recipes of the application.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{ComponentProposals, ErrorDto};
    use crate::profitability::CostsPorts;
    use crate::purchasing::Purchasing;
    use crate::recipes::Recipes;

    /// What a recipe may take as a component, from a few letters of its name.
    #[tauri::command]
    #[specta::specta]
    pub async fn list_component_proposals(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        recipe_id: Uuid,
        search: String,
    ) -> Result<ComponentProposals, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        super::list_component_proposals_inner(
            &CostsPorts::of(&purchasing, &recipes),
            recipe_id,
            search,
        )
        .await
    }

    /// What the draft of a recipe read from a photo may take for a line.
    #[tauri::command]
    #[specta::specta]
    pub async fn list_draft_proposals(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        search: String,
    ) -> Result<ComponentProposals, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        super::list_draft_proposals_inner(&CostsPorts::of(&purchasing, &recipes), search).await
    }
}
