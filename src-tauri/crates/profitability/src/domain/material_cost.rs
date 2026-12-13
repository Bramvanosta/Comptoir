//! The material cost of a recipe: the cost of its components at the unit prices of their articles.
//! Pure: the recipes and the unit prices are given, as Recipes and Purchasing read them.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::Arc;

use comptoir_kernel::{Amount, CalendarDay, Conversion, Dimension, Quantity, UnitPrice};

use super::incomplete_cost::{
    MissingItem, MissingItemReason, NamedToCost, joined_items, missing_through,
};
use super::ingredients_weight::{
    IngredientsWeight, converted_to, weight_of_a_nested_recipe, weight_of_an_ingredient,
};
use super::labour_cost::StepToCost;
use super::sale::{Product, SaleId};
use super::{ArticleId, ComponentId, OfferId, RecipeId, VariantId};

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
    /// The variant of the article the offer belongs to, whose conversions it converts with; none
    /// for an article without variants.
    pub variant_id: Option<VariantId>,
    /// Whether it is the preferred offer of the article, whose unit price is the article's.
    pub is_preferred: bool,
    /// Whether it is the preferred offer of its variant, whose unit price is the variant's: never
    /// without one.
    pub is_preferred_in_variant: bool,
}

/// A variant of an article an ingredient may ask for, with the unit price of the article at the
/// preferred offer of the variant, or why it has none, and the conversions of the variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VariantToCost {
    pub id: VariantId,
    /// The name of the variant, which follows the name of the article where a line names it:
    /// "Chocolat noir 70 %".
    pub name: String,
    /// The unit price at the preferred offer of the variant; `NoOffer` for a variant without offer,
    /// never another variant's.
    pub price: ArticlePrice,
    /// The day of the purchase price of that offer its unit price is of, none without one.
    pub priced_on: Option<CalendarDay>,
    /// The conversions an offer of the variant converts with: its own weights, the article's where
    /// it has none.
    pub conversions: Vec<Conversion>,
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
    /// The conversions the preferred offer converts with: the weight of a piece, the weight of a
    /// litre, those of its variant when it has one.
    pub conversions: Vec<Conversion>,
    /// The variants of the article, none for an article without variants.
    pub variants: Vec<VariantToCost>,
}

/// An ingredient of a recipe to cost, with its quantity bought, its loss applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IngredientToCost {
    /// The identifier of the component in its recipe.
    pub id: ComponentId,
    pub article_id: ArticleId,
    /// The quantity in the recipe, its loss not applied: what is weighed into the bowl.
    pub quantity: Quantity,
    /// The quantity bought, as Recipes gives it: the quantity divided by one minus the loss.
    pub quantity_bought: Quantity,
    /// The offer of the article the ingredient is pinned on, costed at its price and never at
    /// another's; none for the preferred offer.
    pub offer_id: Option<OfferId>,
    /// The variant of the article the ingredient asks for, costed at the preferred offer of that
    /// variant and never at another variant's; none for any variant, or when it is pinned.
    pub variant_id: Option<VariantId>,
    /// Whether the ingredient is offered on demand: its line has its cost, which counts in no
    /// total, and what it misses counts in no cost.
    pub on_demand: bool,
}

/// A nested recipe of a recipe to cost, with the quantity used, of the dimension of its yield.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NestedRecipeToCost {
    /// The identifier of the component in its recipe.
    pub id: ComponentId,
    pub recipe_id: RecipeId,
    pub quantity: Quantity,
    /// Whether the nested recipe is offered on demand: its line has its cost, which counts in no
    /// total, and what it misses counts in no cost.
    pub on_demand: bool,
}

/// A component of a recipe to cost: an ingredient or a nested recipe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComponentToCost {
    Ingredient(IngredientToCost),
    Recipe(NestedRecipeToCost),
}

/// A recipe to cost: its yield, its components and its steps, each in their order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeToCost {
    pub id: RecipeId,
    /// The name of the recipe, as a path to what is missing names it.
    pub name: String,
    /// The quantity of the yield, above zero: the reference batch its times are those of.
    pub r#yield: Quantity,
    pub components: Vec<ComponentToCost>,
    /// The times of its steps, in their order: what its working time and its energy are computed
    /// from.
    pub steps: Vec<StepToCost>,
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
    /// The name of its article, followed by the name of its variant when the line asks for one or
    /// is pinned on an offer of one, as the share of the line names it.
    pub name: String,
    pub line_cost: LineCost,
    /// The day of the purchase price the line is costed at, none when it has no price.
    pub priced_on: Option<CalendarDay>,
    /// What its quantity weighs, in grams, converted with the conversions its cost converts with;
    /// none when it does not convert to a mass.
    pub weight: Option<Quantity>,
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
    /// What its quantity weighs, in grams: the quantity when it is a mass, otherwise its share of
    /// the weight of the ingredients of the nested recipe; none when that weight is not known whole.
    pub weight: Option<Quantity>,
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

    /// Whether the component of the line is offered on demand, out of the cost: its cost is
    /// known and counts in no total, the part of its recipe included.
    pub fn is_on_demand(&self) -> bool {
        match self {
            Self::Ingredient(line) => line.component.on_demand,
            Self::NestedRecipe(line) => line.component.on_demand,
        }
    }

    /// What the component of the line weighs, in grams, or none when it is not known.
    pub fn weight(&self) -> Option<&Quantity> {
        match self {
            Self::Ingredient(line) => line.weight.as_ref(),
            Self::NestedRecipe(line) => line.weight.as_ref(),
        }
    }
}

/// The material cost of a recipe, exact: a screen rounds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaterialCost {
    pub recipe_id: RecipeId,
    pub lines: Vec<CostLine>,
    /// The cost of the batch: the sum of the lines that have a cost, but those on demand.
    pub total: Amount,
    /// The total for the reference quantity of the yield: per kilogram, per litre or per piece.
    pub per_unit: UnitPrice,
    /// What the cost misses, at any depth: empty when it is complete, otherwise it is incomplete.
    /// A line on demand misses nothing of it, as it counts in no cost.
    pub missing: Vec<MissingItem>,
    /// The total weight of its ingredients, their loss not applied, the lines on demand left out.
    pub ingredients_weight: IngredientsWeight,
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
/// read with it, its message naming the recipe; or the article of a packaging was not read with
/// its sale, its message naming the sale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CostFault {
    /// An article an ingredient is of was not given.
    ArticleNotGiven {
        recipe: RecipeId,
        article: ArticleId,
    },
    /// The offer an ingredient is pinned on was not given among the offers of its article.
    OfferNotGiven { recipe: RecipeId, offer: OfferId },
    /// The variant an ingredient asks for, or of the offer it is pinned on, was not given among
    /// the variants of its article.
    VariantNotGiven {
        recipe: RecipeId,
        variant: VariantId,
    },
    /// A recipe a recipe nests was not given.
    RecipeNotGiven { recipe: RecipeId, nested: RecipeId },
    /// The recipe holds itself through the recipes it nests.
    Cycle { recipe: RecipeId },
    /// The quantity of a nested recipe is not of the dimension of the yield of that recipe.
    NestedQuantityOfAnotherDimension { recipe: RecipeId, nested: RecipeId },
    /// The yield of the recipe is not above zero.
    YieldNotAboveZero { recipe: RecipeId },
    /// The article of a packaging of a sale was not given.
    PackagingArticleNotGiven { sale: SaleId, article: ArticleId },
    /// The product of a sale, its full cost for a recipe or its article to sell and to cost, was
    /// not given.
    SoldProductNotGiven { sale: SaleId },
    /// The channel of a sale was not given.
    SaleChannelNotGiven { sale: SaleId },
    /// The product of a sale does not count in pieces: a recipe whose yield is no number of pieces,
    /// or an article not dosed in pieces.
    SoldProductNotInPieces { sale: SaleId },
    /// The sale of a full cost on a channel was not given to compute its margin.
    MarginSaleNotGiven { sale: SaleId },
    /// A product to sell on a channel, its full cost for a recipe or its article to cost, was not
    /// given.
    ProductToSellNotGiven { product: Product },
    /// A product to sell on a channel does not count in pieces.
    ProductToSellNotInPieces { product: Product },
}

impl fmt::Display for CostFault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (recipe, without) = match self {
            Self::ArticleNotGiven { recipe, article } => (recipe, format!("the article {article}")),
            Self::OfferNotGiven { recipe, offer } => (recipe, format!("the offer {offer}")),
            Self::VariantNotGiven { recipe, variant } => (recipe, format!("the variant {variant}")),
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
            Self::PackagingArticleNotGiven { sale, article } => {
                return write!(
                    formatter,
                    "The costs of the channel of the sale {sale} are computed without the article {article}."
                );
            }
            Self::SoldProductNotGiven { sale } => {
                return write!(
                    formatter,
                    "The full cost of the sale {sale} is computed without its product."
                );
            }
            Self::SaleChannelNotGiven { sale } => {
                return write!(
                    formatter,
                    "The full cost of the sale {sale} is computed without its channel."
                );
            }
            Self::SoldProductNotInPieces { sale } => {
                return write!(
                    formatter,
                    "The full cost of the sale {sale} is computed for a product that does not count in pieces."
                );
            }
            Self::MarginSaleNotGiven { sale } => {
                return write!(
                    formatter,
                    "The margin of the sale {sale} is computed without its sale."
                );
            }
            Self::ProductToSellNotGiven { product } => {
                return write!(
                    formatter,
                    "The full cost of the {} {} to sell is computed without it.",
                    product.kind_word(),
                    product.said_id()
                );
            }
            Self::ProductToSellNotInPieces { product } => {
                return write!(
                    formatter,
                    "The full cost of the {} {} to sell is computed though it does not count in pieces.",
                    product.kind_word(),
                    product.said_id()
                );
            }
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
pub(crate) fn cost_at(
    quantity: &Quantity,
    unit_price: &UnitPrice,
    conversions: &[Conversion],
) -> LineCost {
    let (from, to) = (quantity.dimension(), unit_price.unit().dimension());
    let Some(converted) = converted_to(quantity, unit_price.unit(), conversions) else {
        return Err(MissingCost::QuantityDoesNotConvert { from, to });
    };
    Ok(PricedCost {
        cost: unit_price.amount().times(converted.value()),
        converted: (from != to).then_some(converted),
        unit_price: unit_price.clone(),
    })
}

/// What a line of an ingredient is costed at: a unit price or why it has none, the day of its
/// price, the conversions its quantity converts with, and the name the line is said by.
struct PricedAt<'a> {
    price: &'a ArticlePrice,
    priced_on: Option<&'a CalendarDay>,
    conversions: &'a [Conversion],
    name: String,
}

fn ingredient_line(component: &IngredientToCost, at: PricedAt<'_>) -> IngredientLine {
    let line_cost = match at.price {
        Err(reason) => Err(MissingCost::NoUnitPrice(*reason)),
        Ok(unit_price) => cost_at(&component.quantity_bought, unit_price, at.conversions),
    };
    let priced_on = at.priced_on;
    IngredientLine {
        component: component.clone(),
        name: at.name,
        priced_on: at.price.is_ok().then(|| priced_on.cloned()).flatten(),
        line_cost,
        weight: weight_of_an_ingredient(&component.quantity, at.conversions),
    }
}

/// Why the line of an ingredient misses its cost, or nothing when it has one.
fn why_missing(line: &IngredientLine) -> Option<MissingItemReason> {
    let missing = line.line_cost.as_ref().err()?;
    Some(reason_of(*missing))
}

/// The reason an article counts for nothing, as what is missing names it, of what a cost misses.
pub(crate) fn reason_of(missing: MissingCost) -> MissingItemReason {
    match missing {
        MissingCost::QuantityDoesNotConvert { from, to } => {
            MissingItemReason::QuantityDoesNotConvert { from, to }
        }
        MissingCost::NoUnitPrice(NoUnitPriceReason::NoOffer) => MissingItemReason::NoOffer,
        MissingCost::NoUnitPrice(NoUnitPriceReason::NoPrice) => MissingItemReason::NoPrice,
        MissingCost::NoUnitPrice(NoUnitPriceReason::PackDoesNotConvert { from, to }) => {
            MissingItemReason::PackDoesNotConvert { from, to }
        }
    }
}

/// The cost of one of the reference quantity of a yield, for a total.
pub(crate) fn per_unit_of(recipe: &RecipeToCost, total: &Amount) -> Result<UnitPrice, CostFault> {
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
            .filter(|line| !line.is_on_demand())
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
                .filter(|line| !line.is_on_demand())
                .flat_map(|line| self.missing_of(&named, line))
                .collect::<Vec<_>>(),
        );
        let ingredients_weight = IngredientsWeight::of(
            lines
                .iter()
                .filter(|line| !line.is_on_demand())
                .map(CostLine::weight),
        );
        let cost = Arc::new(MaterialCost {
            recipe_id: recipe.id,
            lines,
            total,
            per_unit,
            missing,
            ingredients_weight,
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
                let weight = weight_of_a_nested_recipe(
                    &component.quantity,
                    &nested.r#yield,
                    &nested_cost.ingredients_weight,
                );
                Ok(CostLine::NestedRecipe(NestedRecipeLine {
                    component: component.clone(),
                    name: nested.name.clone(),
                    nested_cost,
                    line_cost,
                    weight,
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
                let variant_of = |variant_id: VariantId| {
                    article
                        .variants
                        .iter()
                        .find(|variant| variant.id == variant_id)
                        .ok_or(CostFault::VariantNotGiven {
                            recipe: recipe.id,
                            variant: variant_id,
                        })
                };
                let named = |variant: &VariantToCost| format!("{} {}", article.name, variant.name);
                let at = match (component.offer_id, component.variant_id) {
                    (Some(offer_id), _) => {
                        let pinned = article
                            .offers
                            .iter()
                            .find(|offer| offer.id == offer_id)
                            .ok_or(CostFault::OfferNotGiven {
                                recipe: recipe.id,
                                offer: offer_id,
                            })?;
                        let variant = pinned.variant_id.map(variant_of).transpose()?;
                        PricedAt {
                            price: &pinned.price,
                            priced_on: pinned.priced_on.as_ref(),
                            conversions: variant
                                .map_or(&article.conversions, |variant| &variant.conversions),
                            name: variant.map_or_else(|| article.name.clone(), named),
                        }
                    }
                    (None, Some(variant_id)) => {
                        let variant = variant_of(variant_id)?;
                        PricedAt {
                            price: &variant.price,
                            priced_on: variant.priced_on.as_ref(),
                            conversions: &variant.conversions,
                            name: named(variant),
                        }
                    }
                    (None, None) => PricedAt {
                        price: &article.price,
                        priced_on: article.priced_on.as_ref(),
                        conversions: &article.conversions,
                        name: article.name.clone(),
                    },
                };
                Ok(CostLine::Ingredient(ingredient_line(component, at)))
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
                        name: line.name.clone(),
                    },
                    reason,
                    paths: vec![vec![named.clone()]],
                }]
            }
        }
    }
}

/// The material cost of each recipe given, in their order: a line per component, the total of the
/// batch and the cost per unit of the yield, exact. A line on demand has its cost, as any line, and
/// counts neither in the total nor in what the cost misses: a recipe that holds a recipe with one
/// counts it out too, through the cost per unit of that recipe. An ingredient costs its quantity bought,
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
