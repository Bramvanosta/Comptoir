//! The search of "Aller à…": one text over the recipes, the categories, the articles and the
//! actions, answered grouped, ordered and written by the core. Recipes, Profitability, Purchasing
//! and the journal meet here.

use std::cmp::Ordering;
use std::fmt::Display;

use comptoir_journal::{ChangeJournalReading, EntriesAsked};
use comptoir_kernel::{AT_LEAST, folded_for_a_search, in_french_order};
use comptoir_profitability::ApplianceReading;
use comptoir_recipes::{CategoryReading, IngredientReading, RECIPE_OBJECT_KIND, RecipeReading};

use super::articles::list_shown_articles_inner;
use super::recipe_list::every_recipe_inner;
use crate::contract::{
    ArticleFilter, CategoryColour, ErrorDto, Found, GroupOfResults, PaletteAction, ResultGroup,
    SearchResult, SearchResults, ShownArticle, ShownCostPerUnit, ShownRecipe, ShownUnitPrice,
};
use crate::journal::JournalPorts;
use crate::menu::{NEW_ARTICLE_MENU_ITEM, NEW_RECIPE_MENU_ITEM, SETTINGS_MENU_ITEM, keys_of};
use crate::profitability::CostsPorts;
use crate::purchasing::{PurchasingPorts, PurchasingUnit};
use crate::recipes::{AppliancesOfProfitability, RecipesPorts};

/// The most results a group of recipes, of categories or of articles shows.
const MOST_IN_A_GROUP: usize = 6;
/// The most recent recipes an empty text answers.
const MOST_RECENT: usize = 5;
/// How far back in the journal the recent recipes are looked for.
const ENTRIES_LOOKED_AT: usize = 500;

/// An action with its name, the key of its icon and the item of the menu bar that does the same,
/// whose keys it shows, in the order it is listed.
struct ActionListed {
    action: PaletteAction,
    name: &'static str,
    icon: &'static str,
    menu_item: Option<&'static str>,
}

const ACTIONS: [ActionListed; 6] = [
    ActionListed {
        action: PaletteAction::NewRecipe,
        name: "Nouvelle recette",
        icon: "plus",
        menu_item: Some(NEW_RECIPE_MENU_ITEM),
    },
    ActionListed {
        action: PaletteAction::NewArticle,
        name: "Nouvel article",
        icon: "plus",
        menu_item: Some(NEW_ARTICLE_MENU_ITEM),
    },
    ActionListed {
        action: PaletteAction::NewSupplier,
        name: "Nouveau fournisseur",
        icon: "plus",
        menu_item: None,
    },
    ActionListed {
        action: PaletteAction::Export,
        name: "Exporter les données…",
        icon: "download",
        menu_item: None,
    },
    ActionListed {
        action: PaletteAction::Import,
        name: "Importer des données…",
        icon: "package-open",
        menu_item: None,
    },
    ActionListed {
        action: PaletteAction::Settings,
        name: "Réglages…",
        icon: "settings",
        menu_item: Some(SETTINGS_MENU_ITEM),
    },
];

/// For a text, the recipes, the categories, the articles and the actions whose names hold it,
/// whatever its accents and its capitals, grouped in that order: in each group the names that
/// start with it first, then in the order of French. An empty text answers the recipes changed
/// last, the latest first, and every action.
pub async fn search_everything_inner<'a, U, A, Q, B, R, J, I, S, L, D, K, E>(
    purchasing: &PurchasingPorts<'a, U, A, Q, B>,
    recipes: &'a RecipesPorts<'a, R, J, I, S, AppliancesOfProfitability<'a, L>, D>,
    journal: &JournalPorts<'_, K>,
    text: String,
) -> Result<SearchResults, ErrorDto>
where
    U: PurchasingUnit<E>,
    R: RecipeReading<Error = E> + CategoryReading<Error = E>,
    I: IngredientReading<Error = E>,
    L: ApplianceReading<Error = E>,
    K: ChangeJournalReading,
    K::Error: Display,
    E: Display,
{
    let every = every_recipe_inner(&CostsPorts::of(purchasing, recipes)).await?;
    let searched = folded_for_a_search(&text);
    if searched.is_empty() {
        let recent = recent_recipes(journal, &every.recipes).await?;
        return Ok(SearchResults {
            groups: kept_groups([
                (ResultGroup::Recipes, recent),
                (
                    ResultGroup::Actions,
                    ACTIONS.iter().map(action_result).collect(),
                ),
            ]),
        });
    }
    let recipes_found: Vec<SearchResult> = matching(
        &searched,
        every
            .recipes
            .iter()
            .map(|found| (found.0.name.as_str(), found)),
        MOST_IN_A_GROUP,
    )
    .into_iter()
    .map(recipe_result)
    .collect();
    let categories_found: Vec<SearchResult> = matching(
        &searched,
        every
            .categories
            .iter()
            .map(|counted| (counted.0.name.as_str(), counted)),
        MOST_IN_A_GROUP,
    )
    .into_iter()
    .map(|(category, counted)| SearchResult {
        found: Found::Category {
            id: category.id.clone(),
        },
        icon: category.icon.clone(),
        name: category.name.clone(),
        detail: Some(format!("catégorie, {counted}")),
        colour: Some(category.colour),
    })
    .collect();
    let every_article = ArticleFilter {
        search: String::new(),
        article_type: None,
        without: None,
    };
    let articles = list_shown_articles_inner(purchasing, every_article).await?;
    let articles_found = matching(
        &searched,
        articles
            .articles
            .iter()
            .map(|article| (article.name.as_str(), article)),
        MOST_IN_A_GROUP,
    )
    .into_iter()
    .map(article_result)
    .collect();
    let actions_found = matching(
        &searched,
        ACTIONS.iter().map(|listed| (listed.name, listed)),
        ACTIONS.len(),
    )
    .into_iter()
    .map(action_result)
    .collect();
    Ok(SearchResults {
        groups: kept_groups([
            (
                ResultGroup::Recipes,
                [recipes_found, categories_found].concat(),
            ),
            (ResultGroup::Articles, articles_found),
            (ResultGroup::Actions, actions_found),
        ]),
    })
}

/// The items whose names hold the text searched, already folded: those whose names start with it
/// first, then those that hold it further on, each part in the order of French; at most `most`.
fn matching<'n, T>(
    searched: &str,
    named: impl Iterator<Item = (&'n str, T)>,
    most: usize,
) -> Vec<T> {
    let mut found: Vec<(bool, &str, T)> = named
        .filter_map(|(name, item)| {
            let folded = folded_for_a_search(name);
            folded
                .contains(searched)
                .then(|| (!folded.starts_with(searched), name, item))
        })
        .collect();
    found.sort_by(|first, second| {
        first
            .0
            .cmp(&second.0)
            .then_with(|| Ordering::from(in_french_order(first.1, second.1)))
    });
    found
        .into_iter()
        .take(most)
        .map(|(_, _, item)| item)
        .collect()
}

/// The recipes whose latest entries of the journal are the latest, the latest first, each once,
/// those deleted since left out.
async fn recent_recipes<K>(
    journal: &JournalPorts<'_, K>,
    recipes: &[(ShownRecipe, Option<CategoryColour>)],
) -> Result<Vec<SearchResult>, ErrorDto>
where
    K: ChangeJournalReading,
    K::Error: Display,
{
    let entries = journal
        .journal
        .latest_entries(EntriesAsked {
            count: ENTRIES_LOOKED_AT,
            before: None,
            actor: None,
        })
        .await
        .map_err(ErrorDto::database)?;
    let mut recent: Vec<&(ShownRecipe, Option<CategoryColour>)> = Vec::new();
    for recorded in &entries {
        if recent.len() == MOST_RECENT {
            break;
        }
        if recorded.entry.object_kind() != RECIPE_OBJECT_KIND {
            continue;
        }
        let id = recorded.entry.object_id();
        if recent.iter().any(|(recipe, _)| recipe.id == id) {
            continue;
        }
        if let Some(recipe) = recipes.iter().find(|(recipe, _)| recipe.id == id) {
            recent.push(recipe);
        }
    }
    Ok(recent.into_iter().map(recipe_result).collect())
}

/// The groups that hold a result, each with its title, in the order given.
fn kept_groups<const N: usize>(
    groups: [(ResultGroup, Vec<SearchResult>); N],
) -> Vec<GroupOfResults> {
    groups
        .into_iter()
        .filter(|(_, results)| !results.is_empty())
        .map(|(group, results)| GroupOfResults {
            group,
            title: title_of(group).to_string(),
            results,
        })
        .collect()
}

fn title_of(group: ResultGroup) -> &'static str {
    match group {
        ResultGroup::Recipes => "Recettes",
        ResultGroup::Articles => "Articles",
        ResultGroup::Actions => "Commandes",
    }
}

/// A recipe found, its detail its material cost per unit (`3,74 € / pièce`), an at least when it
/// misses something, with the colour of its category.
fn recipe_result((recipe, colour): &(ShownRecipe, Option<CategoryColour>)) -> SearchResult {
    SearchResult {
        found: Found::Recipe {
            id: recipe.id.clone(),
        },
        icon: recipe.icon.clone(),
        name: recipe.name.clone(),
        detail: recipe.cost.as_ref().map(cost_shown),
        colour: *colour,
    }
}

fn cost_shown(cost: &ShownCostPerUnit) -> String {
    let per_unit = format!("{} {}", cost.amount_shown, cost.per_shown);
    match cost.at_least_shown {
        Some(_) => format!("{AT_LEAST} {per_unit}"),
        None => per_unit,
    }
}

/// An article found, its detail its unit price (`0,28 € / pièce`), or `sans prix`.
fn article_result(article: &ShownArticle) -> SearchResult {
    SearchResult {
        found: Found::Article {
            id: article.id.clone(),
        },
        icon: article.icon.clone(),
        name: article.name.clone(),
        detail: Some(match &article.unit_price {
            ShownUnitPrice::Priced { shown, .. } => shown.clone(),
            ShownUnitPrice::NotPriced { .. } => "sans prix".to_string(),
        }),
        colour: None,
    }
}

fn action_result(listed: &ActionListed) -> SearchResult {
    SearchResult {
        found: Found::Action {
            action: listed.action,
            keys_shown: listed.menu_item.and_then(keys_of),
        },
        icon: listed.icon.to_string(),
        name: listed.name.to_string(),
        detail: None,
        colour: None,
    }
}

#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;

    use crate::contract::{ErrorDto, SearchResults};
    use crate::journal::Journal;
    use crate::purchasing::Purchasing;
    use crate::recipes::Recipes as RecipesOfTheStation;

    /// The results of "Aller à…" for a text, grouped and written.
    #[tauri::command]
    #[specta::specta]
    pub async fn search_everything(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, RecipesOfTheStation>,
        journal: State<'_, Journal>,
        text: String,
    ) -> Result<SearchResults, ErrorDto> {
        super::search_everything_inner(
            &purchasing.ports().await,
            &recipes.ports(),
            &journal.ports().await?,
            text,
        )
        .await
    }
}
