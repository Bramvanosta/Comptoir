//! The wire types of the costs of the recipes, in the shape of the routes of the TypeScript server
//! they replaced (removed in CPT-08.6): every amount exact, never rounded, a ratio as two texts. A
//! missing price is a cost too, never an error.

use serde::Serialize;
use specta::Type;

use super::articles::{Named, NoUnitPriceReason, Priced};
use super::quantity::{Dimension, Quantity, Ratio};
use super::recipes::{IngredientKind, RecipeKind};

/// An exact amount in euros, excluding tax, never rounded, of the quantity `per`: one kilogram,
/// one litre or one piece. The unit price of a line, the cost per unit of a recipe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct CostUnitPrice {
    pub amount: Ratio,
    pub per: Quantity,
}

/// The word of a line without a cost.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum Missing {
    Missing,
}

/// The line of an ingredient that has a cost: its quantity bought, its loss applied, converted to
/// the unit of the price (`converted`, `null` when the two are of one dimension), times the unit
/// price of its article.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PricedIngredientLine {
    pub component_id: String,
    pub kind: IngredientKind,
    pub article_id: String,
    pub quantity_bought: Quantity,
    pub outcome: Priced,
    pub converted: Option<Quantity>,
    pub unit_price: CostUnitPrice,
    pub cost: Ratio,
}

/// The line of an ingredient without a cost, which counts for nothing in the total: `missing` says
/// why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MissingIngredientLine {
    pub component_id: String,
    pub kind: IngredientKind,
    pub article_id: String,
    pub quantity_bought: Quantity,
    pub outcome: Missing,
}

/// The line of a nested recipe: the quantity used times the cost per unit of that recipe, what it
/// misses being in `missing` with its path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct NestedRecipeLine {
    pub component_id: String,
    pub kind: RecipeKind,
    pub recipe_id: String,
    pub quantity: Quantity,
    pub outcome: Priced,
    pub unit_price: CostUnitPrice,
    pub cost: Ratio,
}

/// A line of a cost, one per component of the recipe, in their order: told apart by `kind`, then
/// by `outcome`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(untagged)]
pub enum CostLine {
    PricedIngredient(PricedIngredientLine),
    MissingIngredient(MissingIngredientLine),
    NestedRecipe(NestedRecipeLine),
}

/// An article without a unit price: `no_offer`, it has no offer; `no_price`, its preferred offer
/// has no purchase price dated today or before at the venue.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct MissingPrice {
    pub article: Named,
    pub paths: Vec<Vec<Named>>,
    pub reason: NoUnitPriceReason,
}

/// Why a conversion is missing: the pack of the preferred offer does not convert to the dimension
/// of the article, or a quantity of it in a recipe does not convert to the one of its unit price.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ConversionMissingReason {
    PackDoesNotConvert,
    QuantityDoesNotConvert,
}

/// An article whose conversion is missing, from the dimension `from` to the dimension `to`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ConversionMissing {
    pub article: Named,
    pub paths: Vec<Vec<Named>>,
    pub reason: ConversionMissingReason,
    pub from: Dimension,
    pub to: Dimension,
}

/// One article a cost misses for one reason, with every path that leads to a recipe holding a
/// line of it: the recipes from the one costed to the one that holds the line, both included.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(untagged)]
pub enum MissingItem {
    Price(MissingPrice),
    Conversion(ConversionMissing),
}

/// The material cost of a recipe, exact: `total` for the batch, the sum of the lines that have a
/// cost, and `perUnit` for the reference quantity of its yield. `missing` is empty when the cost
/// is complete; otherwise the cost is incomplete and its total is an at least.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RecipeCost {
    pub recipe_id: String,
    pub total: Ratio,
    pub per_unit: CostUnitPrice,
    pub lines: Vec<CostLine>,
    pub missing: Vec<MissingItem>,
}

/// What the line of an ingredient without a cost misses: the price of its article, or a
/// conversion of its quantity or of the pack of its offer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum MissingOfALine {
    Price,
    Conversion,
}

/// What a line weighs in the cost of its recipe: its share in whole percent written (`67 %`), and
/// where its part of the bar is drawn on a bar of 100, as numbers of SVG (`drawnStart`,
/// `drawnWidth`, `66.85`): each part starts where the one before ends, so that the parts meet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShareOfALine {
    pub shown: String,
    pub drawn_start: String,
    pub drawn_width: String,
}

/// A line that has a cost, an ingredient or a nested recipe, as the page of its recipe shows it:
/// its cost written (`6,15 €`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PricedLineOnItsPage {
    pub component_id: String,
    pub outcome: Priced,
    pub cost_shown: String,
}

/// A part of the bar of a cost and of its legend: a line that has a cost, by its component and its
/// name, or the other lines together, `componentId` `null` and named by their number
/// (`19 autres composants`); its cost written and its share.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CostPart {
    pub component_id: Option<String>,
    pub name: String,
    pub cost_shown: String,
    pub share: ShareOfALine,
}

/// The line of an ingredient without a cost, as the page of its recipe shows it: what it misses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MissingLineOnItsPage {
    pub component_id: String,
    pub outcome: Missing,
    pub misses: MissingOfALine,
}

/// A line of a cost as the page of its recipe shows it, one per component in their order, told
/// apart by `outcome`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(untagged)]
pub enum CostLineOnItsPage {
    Priced(PricedLineOnItsPage),
    Missing(MissingLineOnItsPage),
}

/// An article a cost misses, as the notice of the page of its recipe says it after its name: the
/// reason and, when the recipe itself does not hold it, the nested recipes that lead to the one
/// holding it, written (`aucun prix`, `poids d'un litre manquant (dans Crème citron)`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MissingOnItsPage {
    pub article: Named,
    pub said_shown: String,
}

/// A purchase price the cost of a recipe is costed at: the component whose line holds it, its
/// article, the names of the nested recipes from that line down to the one holding it, none for an
/// ingredient of the recipe itself, the day it applies from (`2026-11-12`), and how many days
/// before today at the venue that day is, none for today.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DatedPrice {
    pub component_id: String,
    pub article: Named,
    pub through: Vec<String>,
    pub date: String,
    pub days_old: u32,
}

/// A purchase price the cost of a recipe is costed at, as its page says it once grown old: the
/// component whose line holds it, its article, the nested recipes that lead to the one holding it
/// (`Pâte sucrée`, `Pâte › Crème`), `null` for an ingredient of the recipe itself, its day beside
/// today (`28 juil.`, `2 juin 2025`) and how many days before today it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DatedPriceOnItsPage {
    pub component_id: String,
    pub article: Named,
    pub through_shown: Option<String>,
    pub day_shown: String,
    pub days_old: u32,
}

/// The material cost of a recipe as its page shows it, every value written: the total of the
/// batch (`9,20 €`, `au moins 9,20 €` when incomplete), the cost for the reference quantity of its
/// yield (`0,77 €`, `0,0045 €` below a cent), what comes before it when the cost is incomplete
/// (`au moins`, `null` otherwise) and that quantity (`par pièce`, `par kg`), whether it is
/// incomplete, the shares of the bar said for assistive technology (`Crème citron 67 %, Pâte
/// sucrée 18 %`, empty without a share), the parts of the bar, the costliest first, five of them
/// and the others together when there are more than six, none when the total is nothing, each
/// line, and each article it misses, said.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RecipeCostOnItsPage {
    pub recipe_id: String,
    pub total_shown: String,
    pub per_unit_shown: String,
    pub at_least_shown: Option<String>,
    pub per_shown: String,
    pub is_incomplete: bool,
    pub shares_shown: String,
    pub parts: Vec<CostPart>,
    pub lines: Vec<CostLineOnItsPage>,
    pub missing: Vec<MissingOnItsPage>,
    /// Each purchase price the cost is costed at, with its day: the window says those grown old.
    pub dated_prices: Vec<DatedPriceOnItsPage>,
    /// The total weight of the ingredients of the recipe, their loss not applied and the
    /// components on demand left out, in grams under a kilogram and in kilograms from one, followed
    /// by how many components it is without when their weight is not known (`1,24 kg`, `850 g,
    /// sans 1 composant`); `null` when no component has a weight known, a recipe without
    /// components included.
    pub ingredients_weight_shown: Option<String>,
}

/// The cost of every recipe, each computed once, in no order that is promised.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct RecipeCosts {
    pub costs: Vec<RecipeCost>,
}
