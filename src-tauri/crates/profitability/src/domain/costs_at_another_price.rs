//! The full costs and the margins at another price: the full cost of M2 computed twice, once at
//! today's prices and once with some offers at another price, everything else as today. What
//! making another offer preferred would change (the comparison of offers), what a price's last
//! change did, and what a request of the assistant that changes prices would change are each
//! this computation. Pure: the recipes, the articles to cost, the settings, the sales, the
//! channels and the venue are given.

use std::collections::{HashMap, HashSet};

use comptoir_kernel::{CalendarDay, Conversion, Quantity, Refusal, Sign, UnitPrice};

use super::channel::Channel;
use super::channel_full_cost::channel_full_costs_of;
use super::counted_parts::CountedParts;
use super::full_cost::{FullCost, FullCostTotal, SettingsToCost, full_costs_of};
use super::margin::{Margin, MarginState, margins_of};
use super::material_cost::{
    ArticlePrice, ArticleToCost, ComponentToCost, CostFault, NoUnitPriceReason, OfferToCost,
    RecipeToCost,
};
use super::sale::{ArticleToSell, Product, Sale};
use super::venue::Venue;
use super::{ArticleId, ComponentId, OfferId, RecipeId, VariantId};

/// An offer at another unit price, for the reference quantity of its article.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferAtAnotherPrice {
    pub offer_id: OfferId,
    pub price: UnitPrice,
}

/// The prices to change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PricesToChange {
    /// Another offer made preferred, costed at its price today, after today's prices: the preferred offer of its
    /// variant when it has one, and of its article when `of_the_article`. Purchasing decides
    /// which (`ArticleOffers::choose`, the one place of the rules of its preferred offers), and
    /// the app crate, which composes the two contexts, says it here.
    OfferMadePreferred {
        offer_id: OfferId,
        of_the_article: bool,
    },
    /// One or several offers, of one article or of several, each at another unit price: the
    /// components costed at that offer, pinned on it or at the preferred offer of their article
    /// or of their variant, cost at that price; on the side of the change given.
    OffersAtAnotherPrice {
        offers: Vec<OfferAtAnotherPrice>,
        side: SideOfThePricesGiven,
    },
    /// An offer moved to another article, after today's prices: it leaves its article, which loses
    /// its price, or the price of its variant, where the offer was the preferred one; on the
    /// article it goes to it is the offer given, priced there as Purchasing prices it in that
    /// article's unit, and gives its price to that article, or to its variant, where it is the
    /// preferred one there. Purchasing decides which (`preview_offer_move`), and the app crate,
    /// which composes the two contexts, says it here.
    OfferMoved { offer: OfferToCost, to: ArticleId },
    /// An article merged into the one kept, after today's prices: the article kept takes the
    /// offers of the article merged beside its own, the offer given its preferred one, none for
    /// none, and is priced at it; every component of the article merged costs as one of the
    /// article kept, its pin on an offer kept. Purchasing decides which offer is preferred
    /// (`preview_article_merge`), and the app crate, which composes the two contexts, says it
    /// here.
    ArticlesMerged {
        merged: ArticleId,
        kept: ArticleId,
        preferred_offer: Option<OfferId>,
    },
    /// An article dosed in another unit, after today's prices (CPT-6): each of its offers at the
    /// unit price Purchasing gives it in the new unit, the article and each variant priced at their
    /// preferred offer, converting with the conversions given, and the lines of the recipes given
    /// their quantity in it, every other line as today. Purchasing decides what follows
    /// (`preview_article_dose`), and the app crate, which composes the two contexts, says it here.
    ArticleDosedAgain {
        article: ArticleId,
        offers: Vec<OfferAtAnotherUnitPrice>,
        /// The conversions the preferred offer converts with once dosed again.
        conversions: Vec<Conversion>,
        /// The conversions each variant converts with once dosed again.
        variants: Vec<(VariantId, Vec<Conversion>)>,
        quantities: Vec<ComponentAtAnotherQuantity>,
    },
}

/// An offer at the unit price of its article in another unit, or why it has none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferAtAnotherUnitPrice {
    pub offer_id: OfferId,
    pub price: ArticlePrice,
}

/// A line of a recipe at another quantity, its loss as today.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentAtAnotherQuantity {
    pub component_id: ComponentId,
    pub quantity: Quantity,
}

/// Which side of the change the prices given are, today's prices being the other one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SideOfThePricesGiven {
    /// The prices given come before today's: what a change made did, the last change of a price.
    Before,
    /// The prices given come after today's: what a change would do, the comparison of offers or a
    /// request of the assistant.
    After,
}

/// Why costing at another price is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CostsAtAnotherPriceOutcome {
    /// `unknown_offer`: no offer of an article has the identifier.
    UnknownOffer,
    /// `unknown_article`: no article has the identifier an offer is moved to, or an article of a
    /// merge.
    UnknownArticle,
    /// `no_venue`: a recipe costed is sold, and the station has no venue yet, so whether VAT
    /// applies is not known.
    NoVenue,
}

/// The message of the refusal of an offer no article has.
pub fn unknown_offer_to_cost_message(id: OfferId) -> String {
    format!("no offer of an article has the identifier {id}")
}

/// The message of the refusal of an article no article to cost has.
pub fn unknown_article_to_cost_message(id: ArticleId) -> String {
    format!("no article has the identifier {id}")
}

/// The articles to cost at another price, the articles whose prices changed, each once, in the
/// order the prices to change name them, and which side of the change those prices are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticlesAtAnotherPrice {
    pub articles: Vec<ArticleToCost>,
    pub changed: Vec<ArticleId>,
    pub side: SideOfThePricesGiven,
    /// The lines at another quantity on the side of the prices given, none but for an article
    /// dosed again.
    pub quantities: Vec<ComponentAtAnotherQuantity>,
}

/// The articles given with the prices changed, everything else as given, or the refusal of an
/// offer no article has. An offer at another price takes it, and so do its article when it is the
/// preferred offer of the article and its variant when it is the preferred offer of its variant.
/// An offer made preferred gives its price to its variant, and to its article when Purchasing says
/// so. An offer given twice at another price is at the last price given.
pub fn articles_at_another_price(
    articles: &[ArticleToCost],
    prices: &PricesToChange,
) -> Result<ArticlesAtAnotherPrice, Refusal<CostsAtAnotherPriceOutcome>> {
    let mut at_another_price = articles.to_vec();
    let mut changed = Vec::new();
    let mut quantities = Vec::new();
    let side = match prices {
        PricesToChange::OfferMadePreferred { .. }
        | PricesToChange::OfferMoved { .. }
        | PricesToChange::ArticlesMerged { .. }
        | PricesToChange::ArticleDosedAgain { .. } => SideOfThePricesGiven::After,
        PricesToChange::OffersAtAnotherPrice { side, .. } => *side,
    };
    match prices {
        PricesToChange::OfferMadePreferred {
            offer_id,
            of_the_article,
        } => {
            let article = article_of(&mut at_another_price, *offer_id)?;
            made_preferred(article, *offer_id, *of_the_article);
            changed.push(article.id);
        }
        PricesToChange::OffersAtAnotherPrice { offers, .. } => {
            for offer in offers {
                let article = article_of(&mut at_another_price, offer.offer_id)?;
                at_another_unit_price(article, offer);
                if !changed.contains(&article.id) {
                    changed.push(article.id);
                }
            }
        }
        PricesToChange::OfferMoved { offer, to } => {
            let from = article_of(&mut at_another_price, offer.id)?;
            left_by(from, offer.id);
            changed.push(from.id);
            let to = at_another_price
                .iter_mut()
                .find(|article| article.id == *to)
                .ok_or_else(|| Refusal {
                    outcome: CostsAtAnotherPriceOutcome::UnknownArticle,
                    message: unknown_article_to_cost_message(*to),
                })?;
            joined_by(to, offer);
            if !changed.contains(&to.id) {
                changed.push(to.id);
            }
        }
        PricesToChange::ArticlesMerged {
            merged,
            kept,
            preferred_offer,
        } => {
            let merged_at = place_of(&at_another_price, *merged)?;
            let kept_at = place_of(&at_another_price, *kept)?;
            let offers_merged = at_another_price[merged_at].offers.clone();
            let as_kept = &mut at_another_price[kept_at];
            as_kept.offers.extend(offers_merged);
            preferred_among(as_kept, *preferred_offer);
            let as_kept = ArticleToCost {
                id: *merged,
                ..as_kept.clone()
            };
            at_another_price[merged_at] = as_kept;
            changed.extend([*merged, *kept]);
        }
        PricesToChange::ArticleDosedAgain {
            article,
            offers,
            conversions,
            variants,
            quantities: at_another_quantity,
        } => {
            let at = place_of(&at_another_price, *article)?;
            dosed_again(&mut at_another_price[at], offers, conversions, variants);
            changed.push(*article);
            quantities.clone_from(at_another_quantity);
        }
    }
    Ok(ArticlesAtAnotherPrice {
        articles: at_another_price,
        changed,
        side,
        quantities,
    })
}

/// The article that has the offer, or the refusal of an offer no article has.
fn article_of(
    articles: &mut [ArticleToCost],
    offer_id: OfferId,
) -> Result<&mut ArticleToCost, Refusal<CostsAtAnotherPriceOutcome>> {
    articles
        .iter_mut()
        .find(|article| article.offers.iter().any(|offer| offer.id == offer_id))
        .ok_or_else(|| Refusal {
            outcome: CostsAtAnotherPriceOutcome::UnknownOffer,
            message: unknown_offer_to_cost_message(offer_id),
        })
}

/// Where the article is among those to cost, or the refusal of an article none of them is.
fn place_of(
    articles: &[ArticleToCost],
    id: ArticleId,
) -> Result<usize, Refusal<CostsAtAnotherPriceOutcome>> {
    articles
        .iter()
        .position(|article| article.id == id)
        .ok_or_else(|| Refusal {
            outcome: CostsAtAnotherPriceOutcome::UnknownArticle,
            message: unknown_article_to_cost_message(id),
        })
}

/// The article dosed again: each offer given at its unit price in the new unit, the article and
/// each variant at the price of their preferred offer, the conversions given theirs.
fn dosed_again(
    article: &mut ArticleToCost,
    offers: &[OfferAtAnotherUnitPrice],
    conversions: &[Conversion],
    variants: &[(VariantId, Vec<Conversion>)],
) {
    for offer in &mut article.offers {
        if let Some(given) = offers.iter().find(|given| given.offer_id == offer.id) {
            offer.price = given.price.clone();
        }
    }
    if let Some(preferred) = article.offers.iter().find(|offer| offer.is_preferred) {
        article.price = preferred.price.clone();
    }
    article.conversions = conversions.to_vec();
    for variant in &mut article.variants {
        if let Some(preferred) = article
            .offers
            .iter()
            .find(|offer| offer.variant_id == Some(variant.id) && offer.is_preferred_in_variant)
        {
            variant.price = preferred.price.clone();
        }
        if let Some((_, of_the_variant)) = variants.iter().find(|(id, _)| *id == variant.id) {
            variant.conversions.clone_from(of_the_variant);
        }
    }
}

/// The article with the offer given as its only preferred one, priced at it; without a price for
/// none.
fn preferred_among(article: &mut ArticleToCost, preferred: Option<OfferId>) {
    for offer in &mut article.offers {
        offer.is_preferred = Some(offer.id) == preferred;
    }
    match article.offers.iter().find(|offer| offer.is_preferred) {
        Some(offer) => {
            article.price = offer.price.clone();
            article.priced_on = offer.priced_on;
        }
        None => {
            article.price = Err(NoUnitPriceReason::NoOffer);
            article.priced_on = None;
        }
    }
}

/// The article an offer leaves, without it: without a price where it was the preferred offer of
/// the article, or of its variant.
fn left_by(article: &mut ArticleToCost, offer_id: OfferId) {
    let Some(place) = article.offers.iter().position(|offer| offer.id == offer_id) else {
        return;
    };
    let left = article.offers.remove(place);
    if left.is_preferred {
        article.price = Err(NoUnitPriceReason::NoOffer);
        article.priced_on = None;
    }
    if let Some(variant) = left
        .variant_id
        .filter(|_| left.is_preferred_in_variant)
        .and_then(|id| article.variants.iter_mut().find(|variant| variant.id == id))
    {
        variant.price = Err(NoUnitPriceReason::NoOffer);
        variant.priced_on = None;
    }
}

/// The article an offer goes to, with it: priced at it where it is the preferred offer there, of
/// the article or of its variant; converting as its variant does where the offer, of a variant,
/// becomes the preferred offer of the article.
fn joined_by(article: &mut ArticleToCost, offer: &OfferToCost) {
    article.offers.push(offer.clone());
    if offer.is_preferred {
        article.price = offer.price.clone();
        article.priced_on = offer.priced_on;
        if let Some(variant) = offer
            .variant_id
            .and_then(|id| article.variants.iter().find(|variant| variant.id == id))
        {
            article.conversions = variant.conversions.clone();
        }
    }
    if let Some(variant) = offer
        .variant_id
        .filter(|_| offer.is_preferred_in_variant)
        .and_then(|id| article.variants.iter_mut().find(|variant| variant.id == id))
    {
        variant.price = offer.price.clone();
        variant.priced_on = offer.priced_on;
    }
}

/// The article with the offer made preferred priced at it: its variant always when it has one, and
/// the article when Purchasing says the offer becomes the article's preferred one too.
fn made_preferred(article: &mut ArticleToCost, offer_id: OfferId, of_the_article: bool) {
    let Some(chosen) = article
        .offers
        .iter()
        .find(|offer| offer.id == offer_id)
        .cloned()
    else {
        return;
    };
    if let Some(variant) = chosen.variant_id.and_then(|variant_id| {
        article
            .variants
            .iter_mut()
            .find(|variant| variant.id == variant_id)
    }) {
        variant.price = chosen.price.clone();
        variant.priced_on = chosen.priced_on;
    }
    if of_the_article {
        article.price = chosen.price;
        article.priced_on = chosen.priced_on;
    }
}

/// The article with the offer at another unit price, and the article and its variant at that
/// price where the offer is their preferred one. The price given has no day of a purchase price.
fn at_another_unit_price(article: &mut ArticleToCost, at_a_price: &OfferAtAnotherPrice) {
    let Some(offer) = article
        .offers
        .iter_mut()
        .find(|offer| offer.id == at_a_price.offer_id)
    else {
        return;
    };
    offer.price = Ok(at_a_price.price.clone());
    offer.priced_on = None;
    let OfferToCost {
        is_preferred,
        is_preferred_in_variant,
        variant_id,
        ..
    } = offer.clone();
    if is_preferred {
        article.price = Ok(at_a_price.price.clone());
        article.priced_on = None;
    }
    if let Some(variant) = variant_id
        .filter(|_| is_preferred_in_variant)
        .and_then(|id| article.variants.iter_mut().find(|variant| variant.id == id))
    {
        variant.price = Ok(at_a_price.price.clone());
        variant.priced_on = None;
    }
}

/// The recipes that reach one of the articles given at any depth, an ingredient of theirs or of a
/// recipe they contain being of it, each once, in the order the recipes are given.
pub fn recipes_reaching(recipes: &[RecipeToCost], articles: &[ArticleId]) -> Vec<RecipeId> {
    let by_id: HashMap<RecipeId, &RecipeToCost> =
        recipes.iter().map(|recipe| (recipe.id, recipe)).collect();
    let articles: HashSet<ArticleId> = articles.iter().copied().collect();
    let mut known: HashMap<RecipeId, bool> = HashMap::new();
    recipes
        .iter()
        .filter(|recipe| reaches(recipe.id, &by_id, &articles, &mut known))
        .map(|recipe| recipe.id)
        .collect()
}

/// Whether the recipe reaches one of the articles, each recipe judged once; a recipe met again
/// while it is judged, a cycle the costs refuse, reaches nothing through that path.
fn reaches(
    id: RecipeId,
    recipes: &HashMap<RecipeId, &RecipeToCost>,
    articles: &HashSet<ArticleId>,
    known: &mut HashMap<RecipeId, bool>,
) -> bool {
    if let Some(&judged) = known.get(&id) {
        return judged;
    }
    known.insert(id, false);
    let Some(recipe) = recipes.get(&id) else {
        return false;
    };
    let reached = recipe.components.iter().any(|component| match component {
        ComponentToCost::Ingredient(ingredient) => articles.contains(&ingredient.article_id),
        ComponentToCost::Recipe(nested) => reaches(nested.recipe_id, recipes, articles, known),
    });
    known.insert(id, reached);
    reached
}

/// The sales whose margins are told, with what their full costs on the channels need: the
/// channels, the articles of their packaging as Purchasing gives them to sell, and the venue.
#[derive(Debug, Clone, Copy)]
pub struct SalesToCost<'a> {
    pub sales: &'a [Sale],
    pub channels: &'a [Channel],
    pub packaging: &'a [ArticleToSell],
    pub venue: &'a Venue,
}

/// What the costs at another price are computed from: every recipe, the articles at today's
/// prices and at the other prices, the settings of the venue, the day, and the sales, none when no
/// recipe reaching an article changed is sold.
#[derive(Debug, Clone, Copy)]
pub struct CostsToCompare<'a> {
    pub recipes: &'a [RecipeToCost],
    pub today: &'a [ArticleToCost],
    pub at_another_price: &'a ArticlesAtAnotherPrice,
    pub settings: &'a SettingsToCost,
    pub day: &'a CalendarDay,
    pub sales: Option<SalesToCost<'a>>,
}

/// A recipe that reaches an article whose price changed, with its full cost before and after the
/// change, of the parts counted as asked, exact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeAtAnotherPrice {
    pub recipe_id: RecipeId,
    pub name: String,
    pub r#yield: Quantity,
    pub before: FullCostTotal,
    pub after: FullCostTotal,
}

/// What a change did to a margin against its target, on the parts counted, told for
/// a margin under its target after the change that it lowered, and for one it raised to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MarginChange {
    /// The margin reached its target before and is under it after.
    FellBelowItsTarget,
    /// The margin was under its target already and is lower after.
    LoweredUnderItsTarget,
    /// The margin was under its target and reaches it after.
    RaisedToItsTarget,
}

/// The margin of a product of a recipe reaching an article changed, on a channel it is sold on,
/// before and after the change, and what the change did to it against its target, if anything is
/// told.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarginAtAnotherPrice {
    pub before: Margin,
    pub after: Margin,
    pub change: Option<MarginChange>,
}

/// The full costs and the margins before and after the change, on the parts counted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CostsAtAnotherPrice {
    pub counted: CountedParts,
    /// In the order the recipes are given.
    pub recipes: Vec<RecipeAtAnotherPrice>,
    /// In the order of their recipes, then in the order the channels are given.
    pub margins: Vec<MarginAtAnotherPrice>,
}

impl CostsAtAnotherPrice {
    /// Nothing reaches the articles changed.
    pub fn none(counted: CountedParts) -> Self {
        Self {
            counted,
            recipes: Vec::new(),
            margins: Vec::new(),
        }
    }
}

/// What the change did to a margin, on the total of the parts counted: told only when both sides
/// have a rate against a target, their costs complete and their VAT rate known.
fn change_of(before: &Margin, after: &Margin, counted: CountedParts) -> Option<MarginChange> {
    let (Ok(before), Ok(after)) = (before.total(counted), after.total(counted)) else {
        return None;
    };
    match (before.state, after.state) {
        (MarginState::Reached, MarginState::Under) => Some(MarginChange::FellBelowItsTarget),
        (MarginState::Under, MarginState::Under)
            if after.rate.compare(&before.rate) == Sign::Negative =>
        {
            Some(MarginChange::LoweredUnderItsTarget)
        }
        (MarginState::Under, MarginState::Reached) => Some(MarginChange::RaisedToItsTarget),
        _ => None,
    }
}

/// The full costs and the margins of the recipes reaching the articles changed, before and after
/// the change, each recipe once and each product on each channel it is sold on, on the parts
/// counted: every recipe costed once at today's prices and once at the other prices, then the
/// margins of the sales of the recipes reaching, each in the order of its recipe then of the
/// channels. The faults are those of the full costs and of the margins.
pub fn costs_at_another_price(
    inputs: &CostsToCompare<'_>,
    reaching: &[RecipeId],
    counted: CountedParts,
) -> Result<CostsAtAnotherPrice, CostFault> {
    let (before, after) = match inputs.at_another_price.side {
        SideOfThePricesGiven::After => (inputs.today, inputs.at_another_price.articles.as_slice()),
        SideOfThePricesGiven::Before => (inputs.at_another_price.articles.as_slice(), inputs.today),
    };
    let at_another_quantity =
        at_other_quantities(inputs.recipes, &inputs.at_another_price.quantities);
    let (recipes_before, recipes_after) = match inputs.at_another_price.side {
        SideOfThePricesGiven::After => (inputs.recipes, at_another_quantity.as_slice()),
        SideOfThePricesGiven::Before => (at_another_quantity.as_slice(), inputs.recipes),
    };
    let costs_before = full_costs_of(recipes_before, before, inputs.settings, inputs.day)?;
    let costs_after = full_costs_of(recipes_after, after, inputs.settings, inputs.day)?;
    // `full_costs_of` gives one cost per recipe given, in their order.
    let recipes = inputs
        .recipes
        .iter()
        .zip(costs_before.iter().zip(&costs_after))
        .filter(|(recipe, _)| reaching.contains(&recipe.id))
        .map(|(recipe, (before, after))| RecipeAtAnotherPrice {
            recipe_id: recipe.id,
            name: recipe.name.clone(),
            r#yield: recipe.r#yield.clone(),
            before: before.total(counted),
            after: after.total(counted),
        })
        .collect();
    let margins = match &inputs.sales {
        None => Vec::new(),
        Some(sales) => {
            let sold = sales_of(sales, reaching);
            let margins_at = |costs: &[FullCost], prices: &[ArticleToCost]| {
                let costs = channel_full_costs_of(
                    &sold,
                    sales.channels,
                    costs,
                    sales.packaging,
                    prices,
                    inputs.day,
                )?;
                margins_of(costs, &sold, sales.channels, sales.venue)
            };
            let margins_before = margins_at(&costs_before, before)?;
            let margins_after = margins_at(&costs_after, after)?;
            margins_before
                .into_iter()
                .zip(margins_after)
                .map(|(before, after)| MarginAtAnotherPrice {
                    change: change_of(&before, &after, counted),
                    before,
                    after,
                })
                .collect()
        }
    };
    Ok(CostsAtAnotherPrice {
        counted,
        recipes,
        margins,
    })
}

/// The recipes with the lines given at their other quantity, the quantity bought following it as
/// the loss of the line has it today; the recipes as they are when no line is given.
fn at_other_quantities(
    recipes: &[RecipeToCost],
    quantities: &[ComponentAtAnotherQuantity],
) -> Vec<RecipeToCost> {
    if quantities.is_empty() {
        return recipes.to_vec();
    }
    let mut recipes = recipes.to_vec();
    for component in recipes.iter_mut().flat_map(|recipe| &mut recipe.components) {
        let ComponentToCost::Ingredient(ingredient) = component else {
            continue;
        };
        let Some(given) = quantities
            .iter()
            .find(|given| given.component_id == ingredient.id)
        else {
            continue;
        };
        // What the loss adds: the quantity bought over the quantity, of one unit, above zero.
        let bought_per_used = ingredient
            .quantity_bought
            .in_unit(ingredient.quantity.unit(), None)
            .ok()
            .and_then(|bought| bought.value().divided_by(ingredient.quantity.value()).ok());
        ingredient.quantity = given.quantity.clone();
        ingredient.quantity_bought = match bought_per_used {
            Some(factor) => given.quantity.times(&factor),
            None => given.quantity.clone(),
        };
    }
    recipes
}

/// The sales of the recipes reaching, in the order of their recipe then of the channels.
fn sales_of(sales: &SalesToCost<'_>, reaching: &[RecipeId]) -> Vec<Sale> {
    let position_of_recipe = |sale: &Sale| match sale.product() {
        Product::Recipe(id) => reaching.iter().position(|reached| *reached == id),
        Product::Article(_) => None,
    };
    let mut sold: Vec<(usize, Option<usize>, Sale)> = sales
        .sales
        .iter()
        .filter_map(|sale| {
            let recipe = position_of_recipe(sale)?;
            let channel = sales
                .channels
                .iter()
                .position(|channel| channel.id() == sale.channel_id());
            Some((recipe, channel, sale.clone()))
        })
        .collect();
    sold.sort_by_key(|(recipe, channel, _)| (*recipe, *channel));
    sold.into_iter().map(|(_, _, sale)| sale).collect()
}
