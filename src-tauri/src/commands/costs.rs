//! The operations of the costs of the recipes: the cost of one recipe and the cost of every recipe,
//! each answering the JSON of the route of the TypeScript server it replaced (removed in CPT-08.6),
//! and the refusal of a recipe no recipe has as the typed error. They write nothing.

use std::fmt::Display;

use std::sync::Arc;

use comptoir_kernel::{
    self as kernel, AT_LEAST, Dimension, DrawnPart, UnitPrice, drawn_bar, joined_in_french,
    shown_amount, shown_by_reference_unit, shown_share, shown_unit_price_amount,
};
use comptoir_profitability::{
    self as profitability, ApplianceReading, CostReadFailure, MaterialCost, MissingCost,
    MissingItemReason, NamedToCost, NoUnitPriceReason as LineNoUnitPriceReason,
    ReadRecipeCostOutcome, RecipeCostPorts, list_recipe_costs, read_recipe_cost,
};
use comptoir_purchasing::{ArticleReading, OfferReading};
use comptoir_recipes::{IngredientReading, RecipeReading};
use uuid::Uuid;

use crate::contract::{
    ConversionMissing, ConversionMissingReason, CostLine, CostLineOnItsPage, CostUnitPrice,
    ErrorDto, IngredientKind, Missing, MissingIngredientLine, MissingItem, MissingLineOnItsPage,
    MissingOfALine, MissingOnItsPage, MissingPrice, Named, NestedRecipeLine, NoUnitPriceReason,
    Priced, PricedIngredientLine, PricedLineOnItsPage, Quantity, Ratio, RecipeCost,
    RecipeCostOnItsPage, RecipeCosts, RecipeKind, ShareOfALine, sentence_of,
};
use crate::profitability::CostsPorts;

/// The material cost of the recipe that has the identifier at the unit prices of today at the
/// venue: each line, the total of the batch, the cost per unit of its yield, and what it misses
/// with its path through the recipes it nests.
pub async fn read_recipe_cost_inner<P, R, I, V, E>(
    ports: &CostsPorts<'_, P, R, I, V>,
    id: Uuid,
) -> Result<RecipeCost, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    V: ApplianceReading<Error = E>,
    E: Display,
{
    Ok(recipe_cost_of(material_cost(ports, id).await?.as_ref()))
}

/// The material cost of the recipe that has the identifier as its page shows it, every value
/// written: the total, the cost per unit and its reference quantity, each line's cost and share
/// with where its part of the bar is drawn, and what it misses.
pub async fn read_recipe_cost_on_its_page_inner<P, R, I, V, E>(
    ports: &CostsPorts<'_, P, R, I, V>,
    id: Uuid,
) -> Result<RecipeCostOnItsPage, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    V: ApplianceReading<Error = E>,
    E: Display,
{
    Ok(cost_on_its_page(material_cost(ports, id).await?.as_ref()))
}

/// The material cost of the recipe that has the identifier, or the refusal of one no recipe has.
async fn material_cost<P, R, I, V, E>(
    ports: &CostsPorts<'_, P, R, I, V>,
    id: Uuid,
) -> Result<Arc<MaterialCost>, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    V: ApplianceReading<Error = E>,
    E: Display,
{
    let (recipes, articles) = (ports.recipes_to_cost(), ports.articles_to_cost());
    let read = read_recipe_cost(
        RecipeCostPorts {
            recipes: &recipes,
            articles: &articles,
        },
        id.into(),
    )
    .await
    .map_err(failure)?;
    read.map_err(|refusal| match refusal.outcome {
        ReadRecipeCostOutcome::UnknownRecipe => ErrorDto::UnknownRecipe {
            message: sentence_of(&refusal.message),
        },
    })
}

/// The material cost of every recipe at the unit prices of today at the venue, each as the cost
/// of one recipe answers it.
pub async fn list_recipe_costs_inner<P, R, I, V, E>(
    ports: &CostsPorts<'_, P, R, I, V>,
) -> Result<RecipeCosts, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    V: ApplianceReading<Error = E>,
    E: Display,
{
    let (recipes, articles) = (ports.recipes_to_cost(), ports.articles_to_cost());
    let costs = list_recipe_costs(RecipeCostPorts {
        recipes: &recipes,
        articles: &articles,
    })
    .await
    .map_err(failure)?;
    Ok(RecipeCosts {
        costs: costs.iter().map(|cost| recipe_cost_of(cost)).collect(),
    })
}

/// A read that failed, or recipes and articles that cannot be costed, which only a store kept
/// corrupted gives: the database's failure, what it said written to the log.
fn failure<E: Display>(failure: CostReadFailure<E>) -> ErrorDto {
    ErrorDto::database(failure)
}

/// A cost per unit, or the unit price of a line, as the routes of the costs answered it.
pub(super) fn cost_unit_price_of(unit_price: &UnitPrice) -> CostUnitPrice {
    CostUnitPrice {
        amount: Ratio::of(unit_price.amount().euros()),
        per: Quantity::of(&kernel::Quantity::of(1, unit_price.unit())),
    }
}

fn line_of(line: &profitability::CostLine) -> CostLine {
    match line {
        profitability::CostLine::NestedRecipe(line) => CostLine::NestedRecipe(NestedRecipeLine {
            component_id: line.component.id.to_string(),
            kind: RecipeKind::Recipe,
            recipe_id: line.component.recipe_id.to_string(),
            quantity: Quantity::of(&line.component.quantity),
            outcome: Priced::Priced,
            unit_price: cost_unit_price_of(&line.line_cost.unit_price),
            cost: Ratio::of(line.line_cost.cost.euros()),
        }),
        profitability::CostLine::Ingredient(line) => {
            let component = &line.component;
            match &line.line_cost {
                Err(_) => CostLine::MissingIngredient(MissingIngredientLine {
                    component_id: component.id.to_string(),
                    kind: IngredientKind::Ingredient,
                    article_id: component.article_id.to_string(),
                    quantity_bought: Quantity::of(&component.quantity_bought),
                    outcome: Missing::Missing,
                }),
                Ok(priced) => CostLine::PricedIngredient(PricedIngredientLine {
                    component_id: component.id.to_string(),
                    kind: IngredientKind::Ingredient,
                    article_id: component.article_id.to_string(),
                    quantity_bought: Quantity::of(&component.quantity_bought),
                    outcome: Priced::Priced,
                    converted: priced.converted.as_ref().map(Quantity::of),
                    unit_price: cost_unit_price_of(&priced.unit_price),
                    cost: Ratio::of(priced.cost.euros()),
                }),
            }
        }
    }
}

fn named_of<Id: Display>(named: &NamedToCost<Id>) -> Named {
    Named {
        id: named.id.to_string(),
        name: named.name.clone(),
    }
}

fn missing_item_of(item: &profitability::MissingItem) -> MissingItem {
    let article = named_of(&item.article);
    let paths = item
        .paths
        .iter()
        .map(|path| path.iter().map(named_of).collect())
        .collect();
    let price = |reason| {
        MissingItem::Price(MissingPrice {
            article: article.clone(),
            paths: Vec::clone(&paths),
            reason,
        })
    };
    let conversion = |reason, from: kernel::Dimension, to: kernel::Dimension| {
        MissingItem::Conversion(ConversionMissing {
            article: article.clone(),
            paths: Vec::clone(&paths),
            reason,
            from: from.into(),
            to: to.into(),
        })
    };
    match item.reason {
        MissingItemReason::NoOffer => price(NoUnitPriceReason::NoOffer),
        MissingItemReason::NoPrice => price(NoUnitPriceReason::NoPrice),
        MissingItemReason::PackDoesNotConvert { from, to } => {
            conversion(ConversionMissingReason::PackDoesNotConvert, from, to)
        }
        MissingItemReason::QuantityDoesNotConvert { from, to } => {
            conversion(ConversionMissingReason::QuantityDoesNotConvert, from, to)
        }
    }
}

fn recipe_cost_of(cost: &MaterialCost) -> RecipeCost {
    RecipeCost {
        recipe_id: cost.recipe_id.to_string(),
        total: Ratio::of(cost.total.euros()),
        per_unit: cost_unit_price_of(&cost.per_unit),
        lines: cost.lines.iter().map(line_of).collect(),
        missing: cost.missing.iter().map(missing_item_of).collect(),
    }
}

/// The cost of a line that has one, none for the line of an ingredient without a cost.
fn cost_of_a_line(line: &profitability::CostLine) -> Option<&kernel::Amount> {
    match line {
        profitability::CostLine::NestedRecipe(line) => Some(&line.line_cost.cost),
        profitability::CostLine::Ingredient(line) => {
            line.line_cost.as_ref().ok().map(|priced| &priced.cost)
        }
    }
}

/// What the line of an ingredient without a cost misses: the price of its article, or a
/// conversion of its quantity or of the pack of its offer.
fn misses_of(missing: &MissingCost) -> MissingOfALine {
    match missing {
        MissingCost::NoUnitPrice(
            LineNoUnitPriceReason::NoOffer | LineNoUnitPriceReason::NoPrice,
        ) => MissingOfALine::Price,
        MissingCost::NoUnitPrice(LineNoUnitPriceReason::PackDoesNotConvert { .. })
        | MissingCost::QuantityDoesNotConvert { .. } => MissingOfALine::Conversion,
    }
}

/// A line that has a cost as the page of its recipe shows it, with its part of the bar when the
/// total has shares.
fn priced_line(
    component_id: String,
    line_cost: &kernel::Amount,
    total: &kernel::Amount,
    drawn: Option<DrawnPart>,
) -> CostLineOnItsPage {
    let share = shown_share(line_cost.euros(), total.euros())
        .zip(drawn)
        .map(|(shown, drawn)| ShareOfALine {
            shown,
            drawn_start: drawn.start,
            drawn_width: drawn.width,
        });
    CostLineOnItsPage::Priced(PricedLineOnItsPage {
        component_id,
        outcome: Priced::Priced,
        cost_shown: shown_amount(line_cost),
        share,
    })
}

/// Why an article is missing, as the notice says it: its price, its offer, or the weight that
/// converts between the two dimensions.
fn reason_said(reason: &MissingItemReason) -> &'static str {
    match reason {
        MissingItemReason::NoOffer => "aucune offre",
        MissingItemReason::NoPrice => "aucun prix",
        MissingItemReason::PackDoesNotConvert { from, to }
        | MissingItemReason::QuantityDoesNotConvert { from, to } => {
            let between = [*from, *to];
            if between.contains(&Dimension::Mass) && between.contains(&Dimension::Piece) {
                "poids d'une pi\u{E8}ce manquant"
            } else if between.contains(&Dimension::Mass) && between.contains(&Dimension::Volume) {
                "poids d'un litre manquant"
            } else {
                "pas de conversion entre volume et pi\u{E8}ces"
            }
        }
    }
}

/// An article a cost misses as the notice says it after its name: the reason, then, when the
/// recipe itself does not hold it, the nested recipes down to the one that holds it, each path
/// joined by `›` and the paths joined as French joins them: `aucun prix (dans Pâte › Crème et
/// Meringue)`.
fn missing_on_its_page(item: &profitability::MissingItem) -> MissingOnItsPage {
    let nested: Vec<String> = item
        .paths
        .iter()
        .filter(|path| path.len() > 1)
        .map(|path| {
            path[1..]
                .iter()
                .map(|recipe| recipe.name.as_str())
                .collect::<Vec<_>>()
                .join(" \u{203A} ")
        })
        .collect();
    let reason = reason_said(&item.reason);
    MissingOnItsPage {
        article: named_of(&item.article),
        said_shown: if nested.is_empty() {
            reason.to_string()
        } else {
            format!("{reason} (dans {})", joined_in_french(&nested))
        },
    }
}

/// The name and the cost of a line that has one, none for the line of an ingredient without one.
fn named_cost_of_a_line(line: &profitability::CostLine) -> Option<(&str, &kernel::Amount)> {
    match line {
        profitability::CostLine::NestedRecipe(line) => Some((&line.name, &line.line_cost.cost)),
        profitability::CostLine::Ingredient(line) => line
            .line_cost
            .as_ref()
            .ok()
            .map(|priced| (line.name.as_str(), &priced.cost)),
    }
}

/// A material cost as the page of its recipe shows it. The parts of the bar are those of the lines
/// that have a cost, in their order, drawn from the running sum of their exact shares; a total of
/// nothing has no share and no bar. An incomplete cost is an at least, said before its amounts.
fn cost_on_its_page(cost: &MaterialCost) -> RecipeCostOnItsPage {
    let priced: Vec<kernel::Ratio> = cost
        .lines
        .iter()
        .filter_map(cost_of_a_line)
        .map(|line_cost| line_cost.euros().clone())
        .collect();
    let mut parts = drawn_bar(&priced, cost.total.euros()).map(Vec::into_iter);
    let mut next_part = move || parts.as_mut().and_then(Iterator::next);
    let lines = cost
        .lines
        .iter()
        .map(|line| match line {
            profitability::CostLine::NestedRecipe(line) => priced_line(
                line.component.id.to_string(),
                &line.line_cost.cost,
                &cost.total,
                next_part(),
            ),
            profitability::CostLine::Ingredient(line) => match &line.line_cost {
                Ok(priced) => priced_line(
                    line.component.id.to_string(),
                    &priced.cost,
                    &cost.total,
                    next_part(),
                ),
                Err(missing) => CostLineOnItsPage::Missing(MissingLineOnItsPage {
                    component_id: line.component.id.to_string(),
                    outcome: Missing::Missing,
                    misses: misses_of(missing),
                }),
            },
        })
        .collect();
    let shares: Vec<String> = cost
        .lines
        .iter()
        .filter_map(named_cost_of_a_line)
        .filter_map(|(name, line_cost)| {
            shown_share(line_cost.euros(), cost.total.euros())
                .map(|share| format!("{name} {share}"))
        })
        .collect();
    let is_incomplete = !cost.missing.is_empty();
    let total = shown_amount(&cost.total);
    RecipeCostOnItsPage {
        recipe_id: cost.recipe_id.to_string(),
        total_shown: if is_incomplete {
            format!("{AT_LEAST} {total}")
        } else {
            total
        },
        per_unit_shown: shown_unit_price_amount(cost.per_unit.amount()),
        at_least_shown: is_incomplete.then(|| AT_LEAST.to_string()),
        per_shown: shown_by_reference_unit(cost.per_unit.unit()),
        is_incomplete,
        shares_shown: shares.join(", "),
        lines,
        missing: cost.missing.iter().map(missing_on_its_page).collect(),
    }
}

/// The Tauri commands of the costs, each its operation on the Purchasing and the Recipes of the
/// application.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{ErrorDto, RecipeCostOnItsPage};
    use crate::profitability::CostsPorts;
    use crate::purchasing::Purchasing;
    use crate::recipes::Recipes;

    /// The material cost of one recipe as its page shows it, every value written, with what it
    /// misses.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_recipe_cost(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        id: Uuid,
    ) -> Result<RecipeCostOnItsPage, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        super::read_recipe_cost_on_its_page_inner(&CostsPorts::of(&purchasing, &recipes), id).await
    }
}
