//! The material cost of a recipe: the cost of its components at the unit prices of their articles.
//! Pure: the recipes and the unit prices are given, as Recipes and Purchasing read them.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::Arc;

use comptoir_kernel::{Amount, CalendarDay, Conversion, Dimension, Quantity, UnitPrice};

use super::incomplete_cost::{
    MissingItem, MissingItemReason, NamedToCost, joined_items, missing_through,
};
use super::{ArticleId, ComponentId, OfferId, RecipeId};

/// Why an article has no unit price, as Purchasing says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoUnitPriceReason {
    /// The article has no offer, so no preferred one.
    NoOffer,
    /// The preferred offer of the article has no current price.
    NoPrice,
    /// The pack of the preferred offer, of the dimension `from`, does not convert to the dimension
    /// `to` of the article.
    PackDoesNotConvert { from: Dimension, to: Dimension },
}

/// The unit price of an article, for its reference quantity, or why it has none.
pub type ArticlePrice = Result<UnitPrice, NoUnitPriceReason>;

/// An offer of an article an ingredient may be pinned on, with the unit price of the article at
/// that offer, or why it has none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferToCost {
    pub id: OfferId,
    pub price: ArticlePrice,
    /// The day of the purchase price its unit price is of, none without one.
    pub priced_on: Option<CalendarDay>,
}

/// What the material cost needs of an article: its unit price, the unit price at each of its
/// offers, and what converts its units.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticleToCost {
    pub id: ArticleId,
    /// The name of the article, as what is missing names it.
    pub name: String,
    /// The unit price at the preferred offer.
    pub price: ArticlePrice,
    /// The day of the purchase price of the preferred offer its unit price is of, none without one.
    pub priced_on: Option<CalendarDay>,
    /// The unit price at each offer of the article, the preferred one included: what an ingredient
    /// pinned on one of them costs.
    pub offers: Vec<OfferToCost>,
    /// The conversions the article holds: the weight of a piece, the weight of a litre.
    pub conversions: Vec<Conversion>,
}

/// An ingredient of a recipe to cost, with its quantity bought, its loss applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IngredientToCost {
    /// The identifier of the component in its recipe.
    pub id: ComponentId,
    pub article_id: ArticleId,
    /// The quantity bought, as Recipes gives it: the quantity divided by one minus the loss.
    pub quantity_bought: Quantity,
    /// The offer of the article the ingredient is pinned on, costed at its price and never at
    /// another's; none for the preferred offer.
    pub offer_id: Option<OfferId>,
}

/// A nested recipe of a recipe to cost, with the quantity used, of the dimension of its yield.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NestedRecipeToCost {
    /// The identifier of the component in its recipe.
    pub id: ComponentId,
    pub recipe_id: RecipeId,
    pub quantity: Quantity,
}

/// A component of a recipe to cost: an ingredient or a nested recipe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComponentToCost {
    Ingredient(IngredientToCost),
    Recipe(NestedRecipeToCost),
}

/// A recipe to cost: its yield and its components, in their order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeToCost {
    pub id: RecipeId,
    /// The name of the recipe, as a path to what is missing names it.
    pub name: String,
    /// The quantity of the yield, above zero.
    pub r#yield: Quantity,
    pub components: Vec<ComponentToCost>,
}

/// What a line misses to have a cost.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MissingCost {
    /// The article of the ingredient has no unit price, for this reason.
    NoUnitPrice(NoUnitPriceReason),
    /// The quantity, of the dimension `from`, does not convert to the dimension `to` of the price.
    QuantityDoesNotConvert { from: Dimension, to: Dimension },
}

/// The cost of a line that has one, exact, never rounded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PricedCost {
    /// The quantity converted to the unit of the price, when the two differ in dimension.
    pub converted: Option<Quantity>,
    pub unit_price: UnitPrice,
    pub cost: Amount,
}

/// The cost of a line: what it costs, or what it misses to have one. A line without a cost counts
/// for nothing in the total.
pub type LineCost = Result<PricedCost, MissingCost>;

/// The line of an ingredient.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IngredientLine {
    pub component: IngredientToCost,
    /// The name of its article, as the share of the line names it.
    pub name: String,
    pub line_cost: LineCost,
    /// The day of the purchase price the line is costed at, none when it has no price.
    pub priced_on: Option<CalendarDay>,
}

/// The line of a nested recipe, with the material cost of that recipe, the one the costs of the
/// recipes given hold: what a nested recipe misses is found down it, its own line always priced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NestedRecipeLine {
    pub component: NestedRecipeToCost,
    /// The name of the nested recipe, as the share of the line names it.
    pub name: String,
    pub nested_cost: Arc<MaterialCost>,
    pub line_cost: PricedCost,
}

/// A line of the material cost: one per component of the recipe, in their order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CostLine {
    Ingredient(IngredientLine),
    NestedRecipe(NestedRecipeLine),
}

impl CostLine {
    /// What the line costs, or what it misses to have a cost.
    pub fn line_cost(&self) -> Result<&PricedCost, &MissingCost> {
        match self {
            Self::Ingredient(line) => line.line_cost.as_ref(),
            Self::NestedRecipe(line) => Ok(&line.line_cost),
        }
    }
}

/// The material cost of a recipe, exact: a screen rounds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaterialCost {
    pub recipe_id: RecipeId,
    pub lines: Vec<CostLine>,
    /// The cost of the batch: the sum of the lines that have a cost.
    pub total: Amount,
    /// The total for the reference quantity of the yield: per kilogram, per litre or per piece.
    pub per_unit: UnitPrice,
    /// What the cost misses, at any depth: empty when it is complete, otherwise it is incomplete.
    pub missing: Vec<MissingItem>,
}

/// A purchase price a material cost is costed at, with its day: on a line of the recipe, or down a
/// nested recipe of that line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatedPrice {
    /// The component of the recipe whose line holds it.
    pub line: ComponentId,
    pub article_id: ArticleId,
    /// The name of the article.
    pub name: String,
    /// The nested recipes from that line down to the one that holds the ingredient, empty for an
    /// ingredient of the recipe itself.
    pub through: Vec<String>,
    pub day: CalendarDay,
}

impl MaterialCost {
    /// The purchase prices the cost is costed at, with their days, in the order of the lines, those
    /// down a nested recipe in the order of its own lines.
    #[must_use]
    pub fn dated_prices(&self) -> Vec<DatedPrice> {
        let mut dated = Vec::new();
        for line in &self.lines {
            let id = match line {
                CostLine::Ingredient(ingredient) => ingredient.component.id,
                CostLine::NestedRecipe(nested) => nested.component.id,
            };
            dated_prices_of(line, id, &[], &mut dated);
        }
        dated
    }
}

fn dated_prices_of(
    line: &CostLine,
    held_by: ComponentId,
    through: &[String],
    dated: &mut Vec<DatedPrice>,
) {
    match line {
        CostLine::Ingredient(ingredient) => {
            if let Some(day) = &ingredient.priced_on {
                dated.push(DatedPrice {
                    line: held_by,
                    article_id: ingredient.component.article_id,
                    name: ingredient.name.clone(),
                    through: through.to_vec(),
                    day: *day,
                });
            }
        }
        CostLine::NestedRecipe(nested) => {
            let mut down = through.to_vec();
            down.push(nested.name.clone());
            for below in &nested.nested_cost.lines {
                dated_prices_of(below, held_by, &down, dated);
            }
        }
    }
}

/// A fault of the inputs, which Recipes and Purchasing never read: what a recipe holds was not
/// read with it. Its message names the recipe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CostFault {
    /// An article an ingredient is of was not given.
    ArticleNotGiven {
        recipe: RecipeId,
        article: ArticleId,
    },
    /// The offer an ingredient is pinned on was not given among the offers of its article.
    OfferNotGiven { recipe: RecipeId, offer: OfferId },
    /// A recipe a recipe nests was not given.
    RecipeNotGiven { recipe: RecipeId, nested: RecipeId },
    /// The recipe holds itself through the recipes it nests.
    Cycle { recipe: RecipeId },
    /// The quantity of a nested recipe is not of the dimension of the yield of that recipe.
    NestedQuantityOfAnotherDimension { recipe: RecipeId, nested: RecipeId },
    /// The yield of the recipe is not above zero.
    YieldNotAboveZero { recipe: RecipeId },
}

impl fmt::Display for CostFault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (recipe, without) = match self {
            Self::ArticleNotGiven { recipe, article } => (recipe, format!("the article {article}")),
            Self::OfferNotGiven { recipe, offer } => (recipe, format!("the offer {offer}")),
            Self::RecipeNotGiven { recipe, nested } => {
                (recipe, format!("the recipe {nested} it nests"))
            }
            Self::Cycle { recipe } => (
                recipe,
                "a cycle: it holds itself through the recipes it nests".to_string(),
            ),
            Self::NestedQuantityOfAnotherDimension { recipe, nested } => (
                recipe,
                format!("a quantity of the dimension of the yield of {nested}"),
            ),
            Self::YieldNotAboveZero { recipe } => (recipe, "a yield above zero".to_string()),
        };
        write!(
            formatter,
            "The recipe {recipe} is costed without {without}."
        )
    }
}

impl std::error::Error for CostFault {}

/// The cost of a quantity at a unit price, converted to its unit with the first of the conversions
/// given that links the two dimensions.
fn cost_at(quantity: &Quantity, unit_price: &UnitPrice, conversions: &[Conversion]) -> LineCost {
    let (from, to) = (quantity.dimension(), unit_price.unit().dimension());
    let converted = if from == to {
        quantity.in_unit(unit_price.unit(), None).ok()
    } else {
        conversions
            .iter()
            .find_map(|conversion| quantity.in_unit(unit_price.unit(), Some(conversion)).ok())
    };
    let Some(converted) = converted else {
        return Err(MissingCost::QuantityDoesNotConvert { from, to });
    };
    Ok(PricedCost {
        cost: unit_price.amount().times(converted.value()),
        converted: (from != to).then_some(converted),
        unit_price: unit_price.clone(),
    })
}

fn ingredient_line(
    component: &IngredientToCost,
    article: &ArticleToCost,
    price: &ArticlePrice,
    priced_on: Option<&CalendarDay>,
) -> IngredientLine {
    let line_cost = match price {
        Err(reason) => Err(MissingCost::NoUnitPrice(*reason)),
        Ok(unit_price) => cost_at(&component.quantity_bought, unit_price, &article.conversions),
    };
    IngredientLine {
        component: component.clone(),
        name: article.name.clone(),
        line_cost,
        priced_on: price.is_ok().then(|| priced_on.cloned()).flatten(),
    }
}

/// Why the line of an ingredient misses its cost, or nothing when it has one.
fn why_missing(line: &IngredientLine) -> Option<MissingItemReason> {
    let missing = line.line_cost.as_ref().err()?;
    Some(match *missing {
        MissingCost::QuantityDoesNotConvert { from, to } => {
            MissingItemReason::QuantityDoesNotConvert { from, to }
        }
        MissingCost::NoUnitPrice(NoUnitPriceReason::NoOffer) => MissingItemReason::NoOffer,
        MissingCost::NoUnitPrice(NoUnitPriceReason::NoPrice) => MissingItemReason::NoPrice,
        MissingCost::NoUnitPrice(NoUnitPriceReason::PackDoesNotConvert { from, to }) => {
            MissingItemReason::PackDoesNotConvert { from, to }
        }
    })
}

/// The cost of one of the reference quantity of a yield, for a total.
fn per_unit_of(recipe: &RecipeToCost, total: &Amount) -> Result<UnitPrice, CostFault> {
    let reference = recipe.r#yield.unit().reference_quantity();
    recipe
        .r#yield
        .in_unit(reference.unit(), None)
        .ok()
        .and_then(|in_reference| UnitPrice::of(total, &in_reference).ok())
        .ok_or(CostFault::YieldNotAboveZero { recipe: recipe.id })
}

/// The material costs of recipes given with every recipe they hold, each computed once.
struct MaterialCosts<'a> {
    recipes: HashMap<RecipeId, &'a RecipeToCost>,
    articles: HashMap<ArticleId, &'a ArticleToCost>,
    costs: HashMap<RecipeId, Arc<MaterialCost>>,
    /// The recipes whose cost was started: met again before their cost is known, they hold
    /// themselves.
    started: HashSet<RecipeId>,
}

impl<'a> MaterialCosts<'a> {
    fn new(recipes: &'a [RecipeToCost], articles: &'a [ArticleToCost]) -> Self {
        Self {
            recipes: recipes.iter().map(|recipe| (recipe.id, recipe)).collect(),
            articles: articles
                .iter()
                .map(|article| (article.id, article))
                .collect(),
            costs: HashMap::new(),
            started: HashSet::new(),
        }
    }

    fn cost_of(&mut self, recipe: &RecipeToCost) -> Result<Arc<MaterialCost>, CostFault> {
        if let Some(known) = self.costs.get(&recipe.id) {
            return Ok(Arc::clone(known));
        }
        if !self.started.insert(recipe.id) {
            return Err(CostFault::Cycle { recipe: recipe.id });
        }
        let lines = recipe
            .components
            .iter()
            .map(|component| self.line_of(recipe, component))
            .collect::<Result<Vec<_>, _>>()?;
        let total = lines
            .iter()
            .filter_map(|line| line.line_cost().ok())
            .fold(Amount::zero(), |sum, priced| sum.plus(&priced.cost));
        let per_unit = per_unit_of(recipe, &total)?;
        let named = NamedToCost {
            id: recipe.id,
            name: recipe.name.clone(),
        };
        let missing = joined_items(
            lines
                .iter()
                .flat_map(|line| self.missing_of(&named, line))
                .collect::<Vec<_>>(),
        );
        let cost = Arc::new(MaterialCost {
            recipe_id: recipe.id,
            lines,
            total,
            per_unit,
            missing,
        });
        self.costs.insert(recipe.id, Arc::clone(&cost));
        Ok(cost)
    }

    fn line_of(
        &mut self,
        recipe: &RecipeToCost,
        component: &ComponentToCost,
    ) -> Result<CostLine, CostFault> {
        match component {
            ComponentToCost::Recipe(component) => {
                let nested =
                    *self
                        .recipes
                        .get(&component.recipe_id)
                        .ok_or(CostFault::RecipeNotGiven {
                            recipe: recipe.id,
                            nested: component.recipe_id,
                        })?;
                let nested_cost = self.cost_of(nested)?;
                let line_cost =
                    cost_at(&component.quantity, &nested_cost.per_unit, &[]).map_err(|_| {
                        CostFault::NestedQuantityOfAnotherDimension {
                            recipe: recipe.id,
                            nested: nested.id,
                        }
                    })?;
                Ok(CostLine::NestedRecipe(NestedRecipeLine {
                    component: component.clone(),
                    name: nested.name.clone(),
                    nested_cost,
                    line_cost,
                }))
            }
            ComponentToCost::Ingredient(component) => {
                let article =
                    self.articles
                        .get(&component.article_id)
                        .ok_or(CostFault::ArticleNotGiven {
                            recipe: recipe.id,
                            article: component.article_id,
                        })?;
                let (price, priced_on) = match component.offer_id {
                    None => (&article.price, article.priced_on.as_ref()),
                    Some(offer_id) => {
                        let pinned = article
                            .offers
                            .iter()
                            .find(|offer| offer.id == offer_id)
                            .ok_or(CostFault::OfferNotGiven {
                                recipe: recipe.id,
                                offer: offer_id,
                            })?;
                        (&pinned.price, pinned.priced_on.as_ref())
                    }
                };
                Ok(CostLine::Ingredient(ingredient_line(
                    component, article, price, priced_on,
                )))
            }
        }
    }

    /// What a line misses, as the recipe that holds it misses it.
    fn missing_of(&self, named: &NamedToCost<RecipeId>, line: &CostLine) -> Vec<MissingItem> {
        match line {
            CostLine::NestedRecipe(line) => {
                missing_through(named, &line.nested_cost.missing).collect()
            }
            CostLine::Ingredient(line) => {
                let (Some(reason), Some(article)) = (
                    why_missing(line),
                    self.articles.get(&line.component.article_id),
                ) else {
                    return Vec::new();
                };
                vec![MissingItem {
                    article: NamedToCost {
                        id: article.id,
                        name: article.name.clone(),
                    },
                    reason,
                    paths: vec![vec![named.clone()]],
                }]
            }
        }
    }
}

/// The material cost of each recipe given, in their order: a line per component, the total of the
/// batch and the cost per unit of the yield, exact. An ingredient costs its quantity bought,
/// converted to the unit of the price with the conversion its article holds, times the unit price
/// of the article, at the offer it is pinned on when it is, whose price alone counts: without one,
/// the line misses its price. A nested recipe costs the quantity used, in the unit of its own cost per unit,
/// times that cost. A line without a unit price or whose quantity does not convert has no cost and
/// counts for nothing in the total, and the cost says what it misses and where (`missing`), at any
/// depth. Every recipe a recipe nests is given among the recipes, as the expanded read of Recipes
/// gives them, and is computed once however many recipes hold it: each nested line holds the one
/// cost of its recipe. A fault when an article or a recipe a recipe holds is not given, when the
/// recipes hold one another, when the quantity of a nested recipe is not of the dimension of its
/// yield, or when a yield is not above zero, which Recipes never reads.
pub fn material_costs_of(
    recipes: &[RecipeToCost],
    articles: &[ArticleToCost],
) -> Result<Vec<Arc<MaterialCost>>, CostFault> {
    let mut costs = MaterialCosts::new(recipes, articles);
    recipes.iter().map(|recipe| costs.cost_of(recipe)).collect()
}
