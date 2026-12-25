use std::future::Future;

use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{Dimension, Refusal, said_sold_and_packaging_on};

use super::article_ports::{
    ArticleRepository, ArticleUse, ArticleUses, in_the_order_of_their_names,
};
use super::article_writes::{JOURNALED_ARTICLE, unknown_article_message};
use super::component_ports::{ArticleComponents, QuantityNotConverting};
use super::offer_ports::OfferRepository;
use super::offer_writes::{article_for_change_with_its_offers, write_with_their_entries};
use super::sale_ports::ArticleSales;
use crate::domain::article::{Article, ArticleId};
use crate::domain::channel::{NamedChannel, channels_in_the_order_of_their_names, said_channels};
use crate::domain::offer::{
    ArticleMergeField, ArticleMergeOutcome, ArticleMerging, ArticleOffers, Offer, OfferId,
};
use crate::domain::variant::Variant;

/// Why merging two articles is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MergeArticlesOutcome {
    /// `same_article`: one article is given twice, kept and merged.
    SameArticle,
    /// `unknown_article`: no article has the identifier the field names.
    UnknownArticle { field: ArticleMergeField },
    /// `articles_of_different_types`: the two articles are not of one type.
    ArticlesOfDifferentTypes,
    /// `article_with_variants`: the article the field names has variants.
    ArticleWithVariants { field: ArticleMergeField },
    /// `unknown_offer`: the offer chosen as the preferred one is an offer of neither article.
    UnknownOffer,
    /// `pack_does_not_convert`: the pack of the offer, one of the article merged, does not convert
    /// to the unit of the article kept; it names the conversion the article kept lacks, from the
    /// dimension of the pack to the dimension the article kept is dosed in.
    PackDoesNotConvert {
        offer_id: OfferId,
        from: Dimension,
        to: Dimension,
    },
    /// `quantity_does_not_convert`: components of these recipes name the article merged in a
    /// quantity that does not convert to the unit of the article kept, which would leave their
    /// cost incomplete; the recipes are named each once, in the order of their names, with how
    /// many quantities do not convert, the dimensions of those quantities, each once in that
    /// order, and the dimension the article kept is dosed in.
    QuantityDoesNotConvert {
        recipes: Vec<ArticleUse>,
        quantities: usize,
        from: Vec<Dimension>,
        to: Dimension,
    },
    /// `article_on_a_channel`: the article merged, which would be deleted, is sold or packaging on
    /// these channels; they are named each once, in the order of their names in French.
    ArticleOnAChannel { channels: Vec<NamedChannel> },
}

impl MergeArticlesOutcome {
    /// The field the refusal is about: the article kept, the article merged or the offer chosen as
    /// the preferred one.
    pub fn field(&self) -> ArticleMergeField {
        match self {
            Self::UnknownArticle { field } | Self::ArticleWithVariants { field } => *field,
            Self::SameArticle
            | Self::ArticlesOfDifferentTypes
            | Self::PackDoesNotConvert { .. } => ArticleMergeField::KeptArticleId,
            Self::QuantityDoesNotConvert { .. } | Self::ArticleOnAChannel { .. } => {
                ArticleMergeField::MergedArticleId
            }
            Self::UnknownOffer => ArticleMergeField::PreferredOfferId,
        }
    }
}

impl From<ArticleMergeOutcome> for MergeArticlesOutcome {
    fn from(outcome: ArticleMergeOutcome) -> Self {
        match outcome {
            ArticleMergeOutcome::SameArticle => Self::SameArticle,
            ArticleMergeOutcome::ArticlesOfDifferentTypes => Self::ArticlesOfDifferentTypes,
            ArticleMergeOutcome::ArticleWithVariants { field } => {
                Self::ArticleWithVariants { field }
            }
            ArticleMergeOutcome::UnknownOffer => Self::UnknownOffer,
            ArticleMergeOutcome::PackDoesNotConvert { offer_id, from, to } => {
                Self::PackDoesNotConvert { offer_id, from, to }
            }
        }
    }
}

/// What merging two articles goes through: the write unit, what uses an article, which reads the
/// recipes that hold it and points their components at another, and where the article merged is
/// sold or packaging, both asked through the stores of the unit.
pub struct MergeArticlesPorts<'a, U, A, C> {
    pub writes: &'a U,
    pub uses: &'a A,
    pub sales: &'a C,
}

/// The article a person keeps, the article merged into it, the offer of either chosen as the
/// preferred offer of the article kept, if one is, and who merges them, as the change journal
/// names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeArticlesRequest {
    pub kept_article_id: ArticleId,
    pub merged_article_id: ArticleId,
    /// An offer of either article; none keeps the preferred offer of the article kept, or takes
    /// the one of the article merged when the article kept has none.
    pub preferred_offer_id: Option<OfferId>,
    pub actor: Actor,
}

/// The merge a person previews: the article kept, the article merged into it and the offer of
/// either chosen as the preferred offer of the article kept, if one is, as `MergeArticlesRequest`
/// names them. A read, which names no actor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewArticleMergeRequest {
    pub kept_article_id: ArticleId,
    pub merged_article_id: ArticleId,
    pub preferred_offer_id: Option<OfferId>,
}

/// What a merge of two articles does: the article kept, the article merged as it was, the offers
/// moved onto the article kept, its preferred offer once merged, the recipes whose components
/// follow the article merged, and those of them that hold the article kept too, which then hold it
/// on two lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticleMerge {
    pub kept: Article,
    pub merged: Article,
    /// The offers of the article merged as they are kept on the article kept, in the order of
    /// their identifiers.
    pub offers_moved: Vec<Offer>,
    /// The preferred offer of the article kept once merged: none when neither article has offers.
    pub preferred_offer: Option<Offer>,
    /// The recipes one of whose components names the article merged, each once, in the order of
    /// their names.
    pub recipes_following: Vec<ArticleUse>,
    /// The recipes among them one of whose components names the article kept too, in the order of
    /// their names.
    pub recipes_holding_both: Vec<ArticleUse>,
}

/// An article as a merge reads it: the article, its offers and its variants, in no order that is
/// promised, and what uses it as an ingredient.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticleToMerge {
    pub article: Article,
    pub offers: Vec<Offer>,
    pub variants: Vec<Variant>,
    pub uses_as_an_ingredient: Vec<ArticleUse>,
}

/// What a merge of two articles is judged by, read at one time: each article, none when no article
/// has its identifier, the channels the article merged is sold or packaging on, and the recipes
/// that hold it in a quantity that does not convert to the unit of the article kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticlesToMerge {
    pub merged: Option<ArticleToMerge>,
    pub kept: Option<ArticleToMerge>,
    pub merged_sold_on: Vec<NamedChannel>,
    pub merged_packaging_on: Vec<NamedChannel>,
    /// None unless both articles are known.
    pub merged_quantities_not_converting: Vec<QuantityNotConverting>,
}

/// What a merge of two articles is judged by, read outside any write unit at one time, so that a
/// preview takes no lock of writing. The app crate composes it as it composes
/// `ArticleUsesReading`: `read_articles_to_merge` on the stores of one read transaction, with the
/// uses and the sales it gives a merge.
pub trait ArticleMergeReading {
    type Error;

    /// The two articles and where the article merged is sold or packaging, as
    /// `read_articles_to_merge` reads them.
    fn articles_to_merge(
        &self,
        merged_id: ArticleId,
        kept_id: ArticleId,
    ) -> impl Future<Output = Result<ArticlesToMerge, Self::Error>>;
}

/// Reads what a merge is judged by through the stores it is given: the article merged for a
/// change, then the article kept, each with its offers, its variants and what uses it as an
/// ingredient, then, when the article merged is known, where it is sold or packaging, and, when
/// both are, the recipes that hold the article merged in a quantity the article kept does not
/// convert to its unit. A merge reads it in its unit, and what answers `ArticleMergeReading` in a
/// read transaction, so that a preview reads what the merge reads.
pub async fn read_articles_to_merge<S, E, A, C>(
    stores: &mut S,
    (uses, sales): (&A, &C),
    merged_id: ArticleId,
    kept_id: ArticleId,
) -> Result<ArticlesToMerge, E>
where
    S: ArticleRepository<Error = E> + OfferRepository<Error = E>,
    A: ArticleUses<S, Error = E> + ArticleComponents<S, Error = E>,
    C: ArticleSales<S, Error = E>,
{
    let merged = article_to_merge(stores, uses, merged_id).await?;
    let kept = article_to_merge(stores, uses, kept_id).await?;
    let (mut merged_sold_on, mut merged_packaging_on) = (Vec::new(), Vec::new());
    if merged.is_some() {
        merged_sold_on = sales.channels_selling_article(stores, merged_id).await?;
        merged_packaging_on = sales
            .channels_using_article_as_packaging(stores, merged_id)
            .await?;
    }
    let mut merged_quantities_not_converting = Vec::new();
    if let (Some(_), Some(kept)) = (&merged, &kept) {
        let (unit, conversions) = (kept.article.unit(), kept.article.conversions());
        merged_quantities_not_converting = uses
            .quantities_not_converting(stores, merged_id, unit, &conversions)
            .await?;
    }
    Ok(ArticlesToMerge {
        merged,
        kept,
        merged_sold_on,
        merged_packaging_on,
        merged_quantities_not_converting,
    })
}

async fn article_to_merge<S, E, A>(
    stores: &mut S,
    uses: &A,
    id: ArticleId,
) -> Result<Option<ArticleToMerge>, E>
where
    S: ArticleRepository<Error = E> + OfferRepository<Error = E>,
    A: ArticleUses<S, Error = E>,
{
    let Some((article, offers, variants)) = article_for_change_with_its_offers(stores, id).await?
    else {
        return Ok(None);
    };
    let uses_as_an_ingredient = uses.uses_as_an_ingredient(stores, id).await?;
    Ok(Some(ArticleToMerge {
        article,
        offers,
        variants,
        uses_as_an_ingredient,
    }))
}

type Merging = Result<ArticleMerge, Refusal<MergeArticlesOutcome>>;

/// Merges an article into the one kept, all as one unit with an entry for each change: every offer
/// of the article merged moves onto the article kept, its prices following it, as a move journals
/// it (`move_offer`); the offer chosen becomes the preferred one of the article kept; every
/// component of a recipe that names the article merged names the article kept, every other field
/// of it kept, as Recipes journals it; then the article merged is deleted, with the value every
/// field had. What the merge is judged by is read in the unit (`read_articles_to_merge`), the
/// article merged for a change, then the article kept, so that no other unit writes either or
/// their offers meanwhile, and judged as `preview_article_merge` judges it. When two refusals
/// could apply, each article is judged known first, the article merged then the one kept, then
/// what their offers refuse (`ArticleOffers::merge_into`), one article given twice among it, then
/// the quantities of the article merged in recipes that do not convert to the unit of the article
/// kept, then where the article merged is sold or packaging; each refusal names what it is about.
/// Gives what the merge did.
pub async fn merge_articles<U, A, C>(
    ports: MergeArticlesPorts<'_, U, A, C>,
    request: MergeArticlesRequest,
) -> Result<Merging, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ArticleRepository<Error = U::Error> + OfferRepository<Error = U::Error>,
    A: ArticleUses<U::Stores, Error = U::Error> + ArticleComponents<U::Stores, Error = U::Error>,
    C: ArticleSales<U::Stores, Error = U::Error>,
{
    let MergeArticlesRequest {
        kept_article_id,
        merged_article_id,
        preferred_offer_id,
        actor,
    } = request;
    let ids = (merged_article_id, kept_article_id);
    let (uses, sales) = (ports.uses, ports.sales);
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let read = read_articles_to_merge(stores, (uses, sales), ids.0, ids.1).await?;
        let merging = match judged(read, ids, preferred_offer_id) {
            Ok(merging) => merging,
            Err(refusal) => return Ok(Outcome::Undo(Err(refusal))),
        };
        write_with_their_entries(stores, entries, &merging.offers.to_write).await?;
        uses.point_components_at(stores, entries, ids.0, ids.1)
            .await?;
        if !stores.remove_article(merged_article_id).await? {
            return Ok(Outcome::Undo(Err(unknown_article(
                ArticleMergeField::MergedArticleId,
                merged_article_id,
            ))));
        }
        let merged = &merging.answer.merged;
        let id = merged_article_id.to_string();
        let fields = &merged.journaled_fields();
        entries.record_lead(JOURNALED_ARTICLE.deleted(id, fields, merged));
        Ok(Outcome::Commit(Ok(merging.answer)))
    };
    ports.writes.run(&actor, work).await
}

/// What `merge_articles` would do, read outside any write unit (`ArticleMergeReading`) and judged
/// and refused by the judgment of the merge: it writes nothing and takes no lock of writing.
pub async fn preview_article_merge<R: ArticleMergeReading>(
    reading: &R,
    request: PreviewArticleMergeRequest,
) -> Result<Merging, R::Error> {
    let PreviewArticleMergeRequest {
        kept_article_id,
        merged_article_id,
        preferred_offer_id,
    } = request;
    let read = reading
        .articles_to_merge(merged_article_id, kept_article_id)
        .await?;
    let ids = (merged_article_id, kept_article_id);
    Ok(judged(read, ids, preferred_offer_id).map(|merging| merging.answer))
}

/// A merge judged, not written yet: what its offers write, and what it answers.
struct Judged {
    offers: ArticleMerging,
    answer: ArticleMerge,
}

/// The one judgment of a merge, the merge's and the preview's: each article known, the article
/// merged first, then what their offers refuse, then the quantities of the article merged that do
/// not convert to the unit of the article kept, then where the article merged is sold or
/// packaging; then what the merge does.
fn judged(
    read: ArticlesToMerge,
    (merged_id, kept_id): (ArticleId, ArticleId),
    preferred_offer_id: Option<OfferId>,
) -> Result<Judged, Refusal<MergeArticlesOutcome>> {
    let ArticlesToMerge {
        merged,
        kept,
        merged_sold_on,
        merged_packaging_on,
        merged_quantities_not_converting,
    } = read;
    let Some(merged) = merged else {
        return Err(unknown_article(
            ArticleMergeField::MergedArticleId,
            merged_id,
        ));
    };
    let Some(kept) = kept else {
        return Err(unknown_article(ArticleMergeField::KeptArticleId, kept_id));
    };
    let here = ArticleOffers::with_variants(merged.offers, merged.variants);
    let there = ArticleOffers::with_variants(kept.offers, kept.variants);
    let offers = here
        .merge_into(&merged.article, &kept.article, &there, preferred_offer_id)
        .map_err(|refusal| refused(refusal.outcome.into(), refusal.message))?;
    if !merged_quantities_not_converting.is_empty() {
        return Err(quantity_does_not_convert(
            &merged.article,
            &kept.article,
            &merged_quantities_not_converting,
        ));
    }
    if !merged_sold_on.is_empty() || !merged_packaging_on.is_empty() {
        return Err(article_on_a_channel(
            &merged.article,
            merged_sold_on,
            merged_packaging_on,
        ));
    }
    let following = recipes_of(merged.uses_as_an_ingredient);
    let holding_the_kept = recipes_of(kept.uses_as_an_ingredient);
    let holding_both = following
        .iter()
        .filter(|recipe| holding_the_kept.contains(recipe))
        .cloned()
        .collect();
    let answer = ArticleMerge {
        kept: kept.article,
        merged: merged.article,
        offers_moved: offers.offers_moved.clone(),
        preferred_offer: offers.preferred_offer.clone(),
        recipes_following: following,
        recipes_holding_both: holding_both,
    };
    Ok(Judged { offers, answer })
}

/// The recipes among the uses of an article as an ingredient, each once, in the order of their
/// names.
fn recipes_of(uses: Vec<ArticleUse>) -> Vec<ArticleUse> {
    let recipes = uses
        .into_iter()
        .filter(|used| matches!(used, ArticleUse::Recipe { .. }));
    let mut recipes = in_the_order_of_their_names(recipes.collect());
    recipes.dedup();
    recipes
}

fn refused(
    outcome: MergeArticlesOutcome,
    message: impl Into<String>,
) -> Refusal<MergeArticlesOutcome> {
    Refusal {
        outcome,
        message: message.into(),
    }
}

fn unknown_article(field: ArticleMergeField, id: ArticleId) -> Refusal<MergeArticlesOutcome> {
    refused(
        MergeArticlesOutcome::UnknownArticle { field },
        unknown_article_message(id),
    )
}

/// The refusal of an article merged that is sold or packaging on channels, which names them all,
/// each once: its message says where it is sold, then where it is packaging.
fn article_on_a_channel(
    article: &Article,
    sold: Vec<NamedChannel>,
    packing: Vec<NamedChannel>,
) -> Refusal<MergeArticlesOutcome> {
    let refused_of_it = format!(
        "the article \"{}\" cannot be merged",
        article.name().value()
    );
    let sold = channels_in_the_order_of_their_names(sold);
    let packing = channels_in_the_order_of_their_names(packing);
    let (said_sold, said_packing) = (said_channels(&sold), said_channels(&packing));
    let message =
        said_sold_and_packaging_on(&refused_of_it, &as_str(&said_sold), &as_str(&said_packing));
    let channels = channels_in_the_order_of_their_names([sold, packing].concat());
    refused(
        MergeArticlesOutcome::ArticleOnAChannel { channels },
        message,
    )
}

/// The refusal of an article merged that recipes hold in a quantity the article kept does not
/// convert to its unit: it names those recipes, each once in the order of their names, and the
/// conversions the article kept lacks.
fn quantity_does_not_convert(
    merged: &Article,
    kept: &Article,
    not_converting: &[QuantityNotConverting],
) -> Refusal<MergeArticlesOutcome> {
    let recipes = recipes_of(
        not_converting
            .iter()
            .map(|quantity| quantity.recipe.clone())
            .collect(),
    );
    // The dimensions of the quantities, each once, in the order of the recipes that hold them.
    let mut from: Vec<Dimension> = Vec::new();
    for recipe in &recipes {
        let of_the_recipe = not_converting.iter().filter(|held| held.recipe == *recipe);
        for quantity in of_the_recipe {
            if !from.contains(&quantity.from) {
                from.push(quantity.from);
            }
        }
    }
    let to = kept.unit().dimension();
    let said: Vec<String> = recipes
        .iter()
        .map(|recipe| format!("\"{}\"", recipe.name()))
        .collect();
    let quantities = not_converting.len();
    let (its_quantity, does) = if quantities == 1 {
        ("its quantity", "does")
    } else {
        ("its quantities", "do")
    };
    let in_recipes = if said.len() == 1 {
        format!("the recipe {}", said.join(", "))
    } else {
        format!("the recipes {}", said.join(", "))
    };
    let conversions: Vec<String> = from
        .iter()
        .map(|dimension| format!("from {dimension} to {to}"))
        .collect();
    let missing = if conversions.len() == 1 {
        format!("the conversion {} is missing", conversions[0])
    } else {
        format!("the conversions {} are missing", conversions.join(" and "))
    };
    let message = format!(
        "the article \"{}\" cannot be merged: {its_quantity} in {in_recipes} {does} not convert to the unit of the article kept, {missing}",
        merged.name().value()
    );
    refused(
        MergeArticlesOutcome::QuantityDoesNotConvert {
            recipes,
            quantities,
            from,
            to,
        },
        message,
    )
}

fn as_str(said: &[String]) -> Vec<&str> {
    said.iter().map(String::as_str).collect()
}
