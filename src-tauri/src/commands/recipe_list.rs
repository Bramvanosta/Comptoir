//! The operation of the list of recipes as the screen shows it: the recipes of Recipes under their
//! categories joined to their material costs of Profitability, ordered, kept by the filter the
//! screen sends and written by the kernel. Two contexts meet here, in the app crate.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::fmt::Display;
use std::sync::Arc;

use comptoir_kernel::{
    AT_LEAST, Ratio, Unit, folded_for_a_search, holds_the_search, in_french_order, shown_count,
    shown_number, shown_per_reference_unit, shown_unit_price_amount, shown_with_its_noun,
};
use comptoir_profitability::{
    ApplianceReading, MaterialCost, MissingItemReason, RecipeCostPorts, RecipeId,
    list_recipe_costs, read_channels,
};
use comptoir_purchasing::{ArticleReading, OfferReading};
use comptoir_recipes::{
    CategoryReading, IngredientReading, ListRecipesByCategoryPorts, ListedRecipe, RecipeReading,
    RecipesByCategory, list_recipes_by_category,
};
use uuid::Uuid;

use super::categories::category_of;
use super::full_costs::{costs_of_the_list, tiles_of_every_recipe};
use super::recipes::batch_shown;
use crate::contract::{
    Category, CategoryChip, CategoryColour, ChannelOfTheList, CountedParts, ErrorDto,
    LineOfRecipes, LineOfTiles, RecipeChips, RecipeFilter, RecipeTiles, RecipeTilesFilter,
    RecipesInTheSidebar, ShownCostPerUnit, ShownRecipe, ShownRecipeTile, ShownRecipes,
    TileOfARecipe,
};
use crate::profitability::{CostsPorts, FullCostsPorts, VenueReadings};

/// A recipe of the list with its material cost, none for a recipe created between the two reads.
struct RecipeOfTheList<'a> {
    recipe: &'a ListedRecipe,
    cost: Option<&'a MaterialCost>,
}

impl RecipeOfTheList<'_> {
    /// Whether its material cost leaves something out, and is then an at least.
    fn is_incomplete(&self) -> bool {
        self.cost.is_some_and(|cost| !cost.missing.is_empty())
    }
}

/// A line of every recipe: a category, none for the recipes in no category, and its recipes.
struct Line<'a> {
    category: Option<&'a comptoir_recipes::Category>,
    recipes: Vec<RecipeOfTheList<'a>>,
}

/// The lines of the list kept by the filter, in the order of the categories then the recipes in
/// none, each line's recipes in the order of French, a line kept only with a recipe; the number of
/// every recipe and of those to complete, and the chips, whatever the filter keeps.
pub async fn list_shown_recipes_inner<P, R, I, V, E>(
    ports: &CostsPorts<'_, P, R, I, V>,
    filter: RecipeFilter,
) -> Result<ShownRecipes, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E> + CategoryReading<Error = E>,
    I: IngredientReading<Error = E>,
    V: ApplianceReading<Error = E>,
    E: Display,
{
    let read = read_the_list(ports).await?;
    Ok(shown_recipes(&read.lines(), &filter))
}

/// Each category, in its order, with the number of its recipes written, none left out; and the
/// number of the recipes to look at on the channel given, or whose full cost is incomplete when
/// none is, written, `0` for none: what the sidebar counts (CPT-14.4). The channel is the one the
/// station keeps when the core lists it, else the first created.
pub async fn recipes_counted_inner<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    channel_id: Option<Uuid>,
    counted_parts: CountedParts,
) -> Result<RecipesInTheSidebar, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E> + CategoryReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let by_category = list_recipes_by_category(ListRecipesByCategoryPorts {
        recipes: ports.costs.recipes,
        categories: ports.costs.recipes,
    })
    .await
    .map_err(ErrorDto::database)?;
    let channels = channels_of_the_list(ports).await?;
    let shown = channel_shown(&channels, channel_id);
    let tiles =
        tiles_of_every_recipe(ports, shown.map(ChannelListed::asked), counted_parts).await?;
    let to_look_at = tiles.iter().filter(|tile| tile.is_to_look_at).count();
    let categories = by_category
        .categories
        .iter()
        .map(|listed| CategoryChip {
            category: category_of(&listed.category),
            count_shown: number_shown(listed.recipes.len()),
        })
        .collect();
    Ok(RecipesInTheSidebar {
        categories,
        to_look_at_shown: number_shown(to_look_at),
    })
}

/// A channel the list can be shown on, as the list says it.
struct ChannelListed {
    id: Uuid,
    shown: ChannelOfTheList,
}

impl ChannelListed {
    /// The channel as the tiles are asked on it: its identifier and the name their bars say.
    fn asked(&self) -> (Uuid, &str) {
        (self.id, self.shown.name.as_str())
    }
}

/// Every channel, in the order they were created, by its name.
async fn channels_of_the_list<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
) -> Result<Vec<ChannelListed>, ErrorDto>
where
    V: VenueReadings<E>,
    E: Display,
{
    let channels = read_channels(ports.venue)
        .await
        .map_err(ErrorDto::database)?;
    Ok(channels
        .iter()
        .map(|channel| {
            let id = Uuid::from(channel.id());
            ChannelListed {
                id,
                shown: ChannelOfTheList {
                    id: id.to_string(),
                    name: channel.name().value().to_string(),
                },
            }
        })
        .collect())
}

/// The channel the list is shown on: the one asked when the core lists it, else the first created,
/// none at a station without a channel.
fn channel_shown(channels: &[ChannelListed], asked: Option<Uuid>) -> Option<&ChannelListed> {
    shown_among(channels, |channel| channel.id, asked)
}

/// The channel shown among channels in the order they were created, each known by its identifier:
/// the one asked when it is among them, else the first created, none without a channel. The
/// comparison of offers shows its rates on it (CPT-15.9).
pub(super) fn shown_among<T>(
    channels: &[T],
    id_of: impl Fn(&T) -> Uuid,
    asked: Option<Uuid>,
) -> Option<&T> {
    asked
        .and_then(|asked| channels.iter().find(|channel| id_of(channel) == asked))
        .or_else(|| channels.first())
}

/// The identifier of the channel the list of recipes is shown on: the one asked when the core
/// lists it, else the first created, none at a station without a channel. The supplier report
/// counts the recipes under their target on it (CPT-15.8).
pub(super) async fn channel_shown_id<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    asked: Option<Uuid>,
) -> Result<Option<Uuid>, ErrorDto>
where
    V: VenueReadings<E>,
    E: Display,
{
    let channels = channels_of_the_list(ports).await?;
    Ok(channel_shown(&channels, asked).map(|channel| channel.id))
}

/// The list of recipes on a channel (CPT-14.4): the lines of the list as `list_shown_recipes_inner`
/// keeps them by the search and the category, each recipe with its tile on the channel asked, or on
/// the first created when the core does not list it, or on none at a station without a channel,
/// of the parts counted; with `toLookAt`, only the recipes to look at there; what the toolbar
/// says, the counts of "À regarder", and the channels the list can be shown on.
pub async fn list_recipe_tiles_inner<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    filter: RecipeTilesFilter,
    channel_id: Option<Uuid>,
    counted_parts: CountedParts,
) -> Result<RecipeTiles, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E> + CategoryReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let RecipeTilesFilter {
        search,
        to_look_at,
        category_id,
    } = filter;
    let listed = list_shown_recipes_inner(
        &ports.costs,
        RecipeFilter {
            search,
            to_complete: false,
            category_id,
        },
    )
    .await?;
    let channels = channels_of_the_list(ports).await?;
    let shown = channel_shown(&channels, channel_id);
    let costs = costs_of_the_list(ports, shown.map(ChannelListed::asked), counted_parts).await?;
    let tiles = costs.tiles();
    let to_look_at_count = tiles.iter().filter(|tile| tile.is_to_look_at).count();
    let in_the_category = match category_id {
        Some(chosen) => recipes_of_the_category(ports, chosen).await?,
        None => None,
    };
    let to_look_at_here = match &in_the_category {
        Some(category) => tiles
            .iter()
            .filter(|tile| tile.is_to_look_at && category.holds(&tile.recipe_id))
            .count(),
        None => to_look_at_count,
    };
    let mut tile_of: HashMap<String, ShownRecipeTile> = tiles
        .into_iter()
        .map(|tile| (tile.recipe_id.clone(), tile))
        .collect();
    let lines: Vec<LineOfTiles> = listed
        .lines
        .into_iter()
        .filter_map(|line| {
            let recipes: Vec<TileOfARecipe> = line
                .recipes
                .into_iter()
                .map(|recipe| TileOfARecipe {
                    tile: tile_of.remove(&recipe.id),
                    id: recipe.id,
                    name: recipe.name,
                    icon: recipe.icon,
                    batch_shown: recipe.batch_shown,
                })
                .filter(|recipe| !to_look_at || is_to_look_at(recipe))
                .collect();
            let count_shown = if to_look_at {
                recipes_shown(recipes.len())
            } else {
                line.count_shown
            };
            (!recipes.is_empty()).then_some(LineOfTiles {
                category: line.category,
                count_shown,
                recipes,
            })
        })
        .collect();
    let every_kept = lines.iter().flat_map(|line| &line.recipes);
    let kept_count = every_kept.clone().count();
    let kept_to_look_at = every_kept.filter(|recipe| is_to_look_at(recipe)).count();
    let counted_shown = in_the_category.as_ref().map_or_else(
        || listed.count_shown.clone(),
        CategoryOfTheList::count_shown,
    );
    let summary_shown = match (to_look_at_here, shown) {
        (0, _) => counted_shown,
        (count, Some(channel)) => format!(
            "{counted_shown}, {} \u{E0} regarder sur {}",
            number_shown(count),
            channel.shown.name
        ),
        (count, None) => format!("{counted_shown}, {} \u{E0} regarder", number_shown(count)),
    };
    let cups = in_the_category
        .as_ref()
        .filter(|category| category.is_of_cups())
        .map(|_| {
            let kept: Vec<&TileOfARecipe> = lines.iter().flat_map(|line| &line.recipes).collect();
            costs.cups(&kept)
        })
        .filter(|cups| !cups.is_empty());
    Ok(RecipeTiles {
        lines,
        count: listed.count,
        count_shown: listed.count_shown,
        summary_shown,
        to_look_at_shown: (to_look_at_count > 0).then(|| number_shown(to_look_at_count)),
        to_look_at_kept_shown: (kept_to_look_at > 0).then(|| recipes_shown(kept_to_look_at)),
        kept_shown: (listed.kept_shown.is_some() || to_look_at).then(|| recipes_shown(kept_count)),
        channel: shown.map(|channel| channel.shown.clone()),
        channels: channels.into_iter().map(|channel| channel.shown).collect(),
        cups,
    })
}

/// The recipes of the category chosen, whatever the filter keeps: what the toolbar counts of it
/// and whether it is a category of cups.
struct CategoryOfTheList {
    recipes: Vec<ListedRecipe>,
}

impl CategoryOfTheList {
    fn holds(&self, recipe_id: &str) -> bool {
        self.recipes
            .iter()
            .any(|recipe| recipe.id.to_string() == recipe_id)
    }

    /// Whether it holds a recipe and each of its recipes yields one cup.
    fn is_of_cups(&self) -> bool {
        !self.recipes.is_empty() && self.recipes.iter().all(yields_one_cup)
    }

    /// The number of its recipes written, of cups when it is a category of cups: `4 recettes`,
    /// `4 recettes d'une tasse`.
    fn count_shown(&self) -> String {
        let count = counted(self.recipes.len()).into();
        if self.is_of_cups() {
            shown_count(count, "recette d'une tasse", "recettes d'une tasse")
        } else {
            shown_count(count, "recette", "recettes")
        }
    }
}

/// What a cup is called, the noun of a piece in the singular as a batch of one writes it.
const ONE_CUP: &str = "1 tasse";

/// Whether a recipe yields one cup (CPT-14.14): one piece, its noun `tasse` in the singular as the
/// batch of one writes it, whatever its case.
fn yields_one_cup(recipe: &ListedRecipe) -> bool {
    let quantity = recipe.r#yield.quantity();
    quantity.unit() == Unit::Piece
        && *quantity.value() == Ratio::one()
        && recipe.r#yield.noun().is_some_and(|noun| {
            shown_with_its_noun(quantity.value(), noun).to_lowercase() == ONE_CUP
        })
}

/// The recipes of the category chosen, none for a category none has.
async fn recipes_of_the_category<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    chosen: Uuid,
) -> Result<Option<CategoryOfTheList>, ErrorDto>
where
    R: RecipeReading<Error = E> + CategoryReading<Error = E>,
    E: Display,
{
    let by_category = list_recipes_by_category(ListRecipesByCategoryPorts {
        recipes: ports.costs.recipes,
        categories: ports.costs.recipes,
    })
    .await
    .map_err(ErrorDto::database)?;
    Ok(by_category
        .categories
        .into_iter()
        .find(|listed| Uuid::from(listed.category.id()) == chosen)
        .map(|listed| CategoryOfTheList {
            recipes: listed.recipes,
        }))
}

/// Whether the tile of a recipe of the list is among those to look at.
fn is_to_look_at(recipe: &TileOfARecipe) -> bool {
    recipe.tile.as_ref().is_some_and(|tile| tile.is_to_look_at)
}

/// The recipes under their categories and their material costs, read once.
struct ListRead {
    by_category: RecipesByCategory,
    cost_of: HashMap<RecipeId, Arc<MaterialCost>>,
}

impl ListRead {
    /// A line per category, in its order, empty or not, then the line of the recipes in none.
    fn lines(&self) -> Vec<Line<'_>> {
        self.by_category
            .categories
            .iter()
            .map(|listed| line_of(Some(&listed.category), &listed.recipes, &self.cost_of))
            .chain([line_of(
                None,
                &self.by_category.without_category,
                &self.cost_of,
            )])
            .collect()
    }
}

async fn read_the_list<P, R, I, V, E>(
    ports: &CostsPorts<'_, P, R, I, V>,
) -> Result<ListRead, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E> + CategoryReading<Error = E>,
    I: IngredientReading<Error = E>,
    V: ApplianceReading<Error = E>,
    E: Display,
{
    let by_category = list_recipes_by_category(ListRecipesByCategoryPorts {
        recipes: ports.recipes,
        categories: ports.recipes,
    })
    .await
    .map_err(ErrorDto::database)?;
    let (recipes, articles) = (ports.recipes_to_cost(), ports.articles_to_cost());
    let costs = list_recipe_costs(RecipeCostPorts {
        recipes: &recipes,
        articles: &articles,
    })
    .await
    .map_err(ErrorDto::database)?;
    let cost_of = costs
        .into_iter()
        .map(|cost| (cost.recipe_id, cost))
        .collect();
    Ok(ListRead {
        by_category,
        cost_of,
    })
}

/// A line of every recipe, its recipes with their costs in the order of French, sorted stably over
/// the order of Recipes.
fn line_of<'a>(
    category: Option<&'a comptoir_recipes::Category>,
    recipes: &'a [ListedRecipe],
    cost_of: &'a HashMap<RecipeId, Arc<MaterialCost>>,
) -> Line<'a> {
    let mut recipes: Vec<_> = recipes
        .iter()
        .map(|recipe| RecipeOfTheList {
            recipe,
            cost: cost_of
                .get(&Uuid::from(recipe.id).into())
                .map(AsRef::as_ref),
        })
        .collect();
    recipes.sort_by(|first, second| {
        Ordering::from(in_french_order(
            first.recipe.name.value(),
            second.recipe.name.value(),
        ))
    });
    Line { category, recipes }
}

/// The list written: the lines the filter keeps, the counts and the chips.
fn shown_recipes(lines: &[Line], filter: &RecipeFilter) -> ShownRecipes {
    let lines: Vec<&Line> = lines
        .iter()
        .filter(|line| !line.recipes.is_empty())
        .collect();
    let every = lines.iter().flat_map(|line| &line.recipes);
    let count = every.clone().count();
    let to_complete = every.filter(|listed| listed.is_incomplete()).count();
    let kept: Vec<LineOfRecipes> = lines
        .iter()
        .filter(|line| {
            filter.category_id.is_none_or(|chosen| {
                line.category
                    .is_some_and(|category| Uuid::from(category.id()) == chosen)
            })
        })
        .filter_map(|line| {
            let recipes: Vec<ShownRecipe> = line
                .recipes
                .iter()
                .filter(|listed| {
                    (!filter.to_complete || listed.is_incomplete())
                        && holds_the_search(listed.recipe.name.value(), &filter.search)
                })
                .map(shown_recipe)
                .collect();
            (!recipes.is_empty()).then(|| LineOfRecipes {
                category: line.category.map(category_of),
                count_shown: recipes_shown(recipes.len()),
                recipes,
            })
        })
        .collect();
    // A search that folds to nothing, spaces alone, keeps every name.
    let is_filtering = !folded_for_a_search(&filter.search).is_empty()
        || filter.to_complete
        || filter.category_id.is_some();
    let kept_count = kept.iter().map(|line| line.recipes.len()).sum();
    ShownRecipes {
        count: counted(count),
        count_shown: recipes_shown(count),
        to_complete_shown: (to_complete > 0).then(|| number_shown(to_complete)),
        kept_shown: is_filtering.then(|| recipes_shown(kept_count)),
        chips: RecipeChips {
            every_shown: number_shown(count),
            to_complete_shown: number_shown(to_complete),
            categories: lines
                .iter()
                .filter_map(|line| {
                    line.category.map(|category| CategoryChip {
                        category: category_of(category),
                        count_shown: number_shown(line.recipes.len()),
                    })
                })
                .collect(),
        },
        lines: kept,
    }
}

/// A number of recipes or of what a cost misses as the wire carries it.
fn counted(count: usize) -> u32 {
    u32::try_from(count).expect("recipes are created one by one: far fewer than 2^32")
}

/// A number alone, written: `10`.
fn number_shown(count: usize) -> String {
    shown_number(counted(count).into())
}

/// A number of recipes written: `1 recette`, `10 recettes`.
fn recipes_shown(count: usize) -> String {
    shown_count(counted(count).into(), "recette", "recettes")
}

/// A recipe as its tile shows it.
fn shown_recipe(listed: &RecipeOfTheList) -> ShownRecipe {
    let recipe = listed.recipe;
    ShownRecipe {
        id: recipe.id.to_string(),
        name: recipe.name.value().to_string(),
        icon: recipe.icon.name().to_string(),
        batch_shown: batch_shown(&recipe.r#yield),
        cost: listed.cost.map(cost_per_unit_shown),
    }
}

/// The material cost per unit as a tile shows it, with what it misses.
fn cost_per_unit_shown(cost: &MaterialCost) -> ShownCostPerUnit {
    ShownCostPerUnit {
        amount_shown: shown_unit_price_amount(cost.per_unit.amount()),
        per_shown: shown_per_reference_unit(cost.per_unit.unit()),
        missing_shown: missing_shown(cost),
        at_least_shown: cost.missing.first().map(|_| AT_LEAST.to_string()),
    }
}

/// What an incomplete cost misses: the articles without a price, then the conversions missing,
/// each counted apart (`1 ingrédient sans prix, 1 conversion manquante`); none when it misses
/// nothing.
fn missing_shown(cost: &MaterialCost) -> Option<String> {
    let prices = cost
        .missing
        .iter()
        .filter(|item| match item.reason {
            MissingItemReason::NoOffer | MissingItemReason::NoPrice => true,
            MissingItemReason::PackDoesNotConvert { .. }
            | MissingItemReason::QuantityDoesNotConvert { .. } => false,
        })
        .count();
    let conversions = cost.missing.len() - prices;
    let said: Vec<String> = [
        (
            prices,
            "ingr\u{E9}dient sans prix",
            "ingr\u{E9}dients sans prix",
        ),
        (
            conversions,
            "conversion manquante",
            "conversions manquantes",
        ),
    ]
    .into_iter()
    .filter(|(count, _, _)| *count > 0)
    .map(|(count, singular, plural)| shown_count(counted(count).into(), singular, plural))
    .collect();
    (!said.is_empty()).then(|| said.join(", "))
}

/// Every category, in its order, with the number of its recipes written (`4 recettes`), and every
/// recipe as its tile shows it with the colour of its category, none for a recipe in no category,
/// in the order of the list: what the search of "Aller à…" looks in.
pub struct EveryRecipe {
    pub categories: Vec<(Category, String)>,
    pub recipes: Vec<(ShownRecipe, Option<CategoryColour>)>,
}

/// Every category with its recipes counted and every recipe, read as the list reads them.
pub async fn every_recipe_inner<P, R, I, V, E>(
    ports: &CostsPorts<'_, P, R, I, V>,
) -> Result<EveryRecipe, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E> + CategoryReading<Error = E>,
    I: IngredientReading<Error = E>,
    V: ApplianceReading<Error = E>,
    E: Display,
{
    let read = read_the_list(ports).await?;
    let lines = read.lines();
    Ok(EveryRecipe {
        categories: lines
            .iter()
            .filter_map(|line| {
                line.category
                    .map(|category| (category_of(category), recipes_shown(line.recipes.len())))
            })
            .collect(),
        recipes: lines
            .iter()
            .flat_map(|line| {
                let colour = line.category.map(|category| category_of(category).colour);
                line.recipes
                    .iter()
                    .map(move |listed| (shown_recipe(listed), colour))
            })
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use comptoir_kernel::{Amount, Name, Quantity, Unit, UnitPrice};
    use comptoir_profitability::MaterialCost;
    use comptoir_recipes::{ListedRecipe, Yield};

    use super::*;

    // Examples, on fictional recipes: a tart with its cost, a flan created between the two reads
    // and so without one, and the cost of a recipe deleted between them, which no line holds.
    const TART: u128 = 0xa1;
    const FLAN: u128 = 0xa2;
    const DELETED: u128 = 0xa3;

    fn listed(id: u128, name: &str) -> ListedRecipe {
        ListedRecipe {
            id: Uuid::from_u128(id).into(),
            name: Name::parse(name, "the name").expect("an example name"),
            r#yield: Yield::define(Quantity::of(12, Unit::Piece), Some("pi\u{E8}ces"))
                .expect("an example yield"),
            category_id: None,
            icon: comptoir_recipes::CategoryIcon::of("tartelette").expect("an icon"),
        }
    }

    /// A complete cost of 9,24 € the batch of 12 pieces, 0,77 € a piece.
    fn cost_of(id: u128) -> MaterialCost {
        let total = Amount::of_cents(924);
        MaterialCost {
            recipe_id: Uuid::from_u128(id).into(),
            lines: Vec::new(),
            per_unit: UnitPrice::of(&total, &Quantity::of(12, Unit::Piece))
                .expect("a quantity above zero"),
            total,
            missing: Vec::new(),
            ingredients_weight: comptoir_profitability::IngredientsWeight {
                known: None,
                lines_without_a_weight: 0,
            },
        }
    }

    const NO_FILTER: RecipeFilter = RecipeFilter {
        search: String::new(),
        to_complete: false,
        category_id: None,
    };

    #[test]
    fn cpt_23_7_ac3_shows_a_recipe_without_a_cost_without_one_and_not_to_complete_and_ignores_a_cost_no_recipe_has()
     {
        let recipes = [listed(FLAN, "Flan exemple"), listed(TART, "Tarte exemple")];
        let (tart, deleted) = (cost_of(TART), cost_of(DELETED));
        let costs: HashMap<RecipeId, Arc<MaterialCost>> = [tart, deleted]
            .into_iter()
            .map(|cost| (cost.recipe_id, Arc::new(cost)))
            .collect();
        let lines = [line_of(None, &recipes, &costs)];

        let every = shown_recipes(&lines, &NO_FILTER);
        let tiles: Vec<_> = every.lines.iter().flat_map(|line| &line.recipes).collect();
        assert_eq!(
            tiles
                .iter()
                .map(|tile| (tile.name.as_str(), tile.cost.clone()))
                .collect::<Vec<_>>(),
            [
                ("Flan exemple", None),
                (
                    "Tarte exemple",
                    Some(ShownCostPerUnit {
                        amount_shown: "0,77\u{A0}\u{20AC}".to_string(),
                        per_shown: "/ pi\u{E8}ce".to_string(),
                        missing_shown: None,
                        at_least_shown: None,
                    })
                ),
            ]
        );
        assert_eq!((every.count, every.count_shown.as_str()), (2, "2 recettes"));
        assert_eq!(every.to_complete_shown, None);
        assert_eq!(every.chips.to_complete_shown, "0");

        let to_complete = shown_recipes(
            &lines,
            &RecipeFilter {
                to_complete: true,
                ..NO_FILTER
            },
        );
        assert!(to_complete.lines.is_empty());
        assert_eq!(to_complete.kept_shown.as_deref(), Some("0 recette"));
    }
}
