use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{Dimension, Refusal, said_packaging_on, said_sold_on};

use super::article_ports::{
    ArticleRepository, ArticleUse, ArticleUses, in_the_order_of_their_names,
};
use super::article_writes::{JOURNALED_ARTICLE, unknown_article_message};
use super::component_ports::ArticleComponents;
use super::offer_ports::OfferRepository;
use super::offer_writes::{article_with_its_offers_for_change, write_with_their_entries};
use super::sale_ports::ArticleSales;
use crate::domain::article::{Article, ArticleField, ArticleId};
use crate::domain::channel::{NamedChannel, channels_in_the_order_of_their_names, said_channels};
use crate::domain::offer::{
    ArticleMergeField, ArticleMergeOutcome, ArticleMerging, Offer, OfferId,
};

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
            Self::ArticleOnAChannel { .. } => ArticleMergeField::MergedArticleId,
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

/// What merging two articles, or previewing their merge, goes through: the write unit, what uses
/// an article, which reads the recipes that hold it and points their components at another, and
/// where the article merged is sold or packaging, both asked through the stores of the unit.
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
    /// The recipes one of whose components names the article merged, in the order of their names.
    pub recipes_following: Vec<ArticleUse>,
    /// The recipes among them one of whose components names the article kept too, in the order of
    /// their names.
    pub recipes_holding_both: Vec<ArticleUse>,
}

type Merging = Result<ArticleMerge, Refusal<MergeArticlesOutcome>>;

/// Merges an article into the one kept, all as one unit with an entry for each change: every offer
/// of the article merged moves onto the article kept, its prices following it, as a move journals
/// it (`move_offer`); the offer chosen becomes the preferred one of the article kept; every
/// component of a recipe that names the article merged names the article kept, its quantity, its
/// note and its pin kept, as Recipes journals it; then the article merged is deleted, with the
/// value every field had. The article merged is read for a change, then the article kept, so that
/// no other unit writes either or their offers meanwhile. When two refusals could apply, each
/// article is judged known first, the article merged then the one kept, then what their offers
/// refuse (`ArticleOffers::merge_into`), one article given twice among it, then where the article
/// merged is sold or packaging, which the refusal names. Gives what the merge did.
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
    run(ports, request, Write::Keep).await
}

/// What `merge_articles` would do with the same request, judged and refused as it, without writing
/// anything: the unit it runs in keeps nothing and records no entry.
pub async fn preview_article_merge<U, A, C>(
    ports: MergeArticlesPorts<'_, U, A, C>,
    request: MergeArticlesRequest,
) -> Result<Merging, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ArticleRepository<Error = U::Error> + OfferRepository<Error = U::Error>,
    A: ArticleUses<U::Stores, Error = U::Error> + ArticleComponents<U::Stores, Error = U::Error>,
    C: ArticleSales<U::Stores, Error = U::Error>,
{
    run(ports, request, Write::Nothing).await
}

/// Whether the unit keeps the merge or only answers what it would do.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Write {
    Keep,
    Nothing,
}

async fn run<U, A, C>(
    ports: MergeArticlesPorts<'_, U, A, C>,
    request: MergeArticlesRequest,
    write: Write,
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
    let (uses, sales) = (ports.uses, ports.sales);
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let ids = (merged_article_id, kept_article_id, preferred_offer_id);
        let merging = match judged(stores, (uses, sales), ids).await? {
            Ok(merging) => merging,
            Err(refusal) => return Ok(Outcome::Undo(Err(refusal))),
        };
        if write == Write::Nothing {
            return Ok(Outcome::Undo(Ok(merging.answer)));
        }
        write_with_their_entries(stores, entries, &merging.offers.to_write).await?;
        let (from, to) = (merged_article_id, kept_article_id);
        uses.point_components_at(stores, entries, from, to).await?;
        if !stores.remove_article(merged_article_id).await? {
            return Ok(undone(
                MergeArticlesOutcome::UnknownArticle {
                    field: ArticleMergeField::MergedArticleId,
                },
                unknown_article_message(merged_article_id),
            ));
        }
        let merged = &merging.answer.merged;
        let id = merged_article_id.to_string();
        entries.record(JOURNALED_ARTICLE.deleted(id, &ArticleField::ALL, merged));
        Ok(Outcome::Commit(Ok(merging.answer)))
    };
    ports.writes.run(&actor, work).await
}

/// A merge judged, not written yet: what its offers write, and what it answers.
struct Judged {
    offers: ArticleMerging,
    answer: ArticleMerge,
}

/// Reads both articles for a change with their offers and their variants, judges the merge, then
/// asks where the article merged is sold or packaging and which recipes name either article.
async fn judged<S, E, A, C>(
    stores: &mut S,
    (uses, sales): (&A, &C),
    (merged_id, kept_id, preferred_offer_id): (ArticleId, ArticleId, Option<OfferId>),
) -> Result<Result<Judged, Refusal<MergeArticlesOutcome>>, E>
where
    S: ArticleRepository<Error = E> + OfferRepository<Error = E>,
    A: ArticleUses<S, Error = E>,
    C: ArticleSales<S, Error = E>,
{
    let Some((merged, here)) = article_with_its_offers_for_change(stores, merged_id).await? else {
        return Ok(Err(unknown_article(
            ArticleMergeField::MergedArticleId,
            merged_id,
        )));
    };
    let Some((kept, there)) = article_with_its_offers_for_change(stores, kept_id).await? else {
        return Ok(Err(unknown_article(
            ArticleMergeField::KeptArticleId,
            kept_id,
        )));
    };
    let offers = match here.merge_into(&merged, &kept, &there, preferred_offer_id) {
        Ok(offers) => offers,
        Err(refusal) => return Ok(Err(refused(refusal.outcome.into(), refusal.message))),
    };
    let sold = sales.channels_selling_article(stores, merged_id).await?;
    let packing = sales
        .channels_using_article_as_packaging(stores, merged_id)
        .await?;
    if !sold.is_empty() || !packing.is_empty() {
        return Ok(Err(article_on_a_channel(&merged, sold, packing)));
    }
    let following = recipes_of(uses.uses_as_an_ingredient(stores, merged_id).await?);
    let holding_the_kept = recipes_of(uses.uses_as_an_ingredient(stores, kept_id).await?);
    let holding_both = following
        .iter()
        .filter(|recipe| holding_the_kept.contains(recipe))
        .cloned()
        .collect();
    let answer = ArticleMerge {
        kept,
        merged,
        offers_moved: offers.offers_moved.clone(),
        preferred_offer: offers.preferred_offer.clone(),
        recipes_following: following,
        recipes_holding_both: holding_both,
    };
    Ok(Ok(Judged { offers, answer }))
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

fn undone(outcome: MergeArticlesOutcome, message: String) -> Outcome<Merging> {
    Outcome::Undo(Err(refused(outcome, message)))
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
    let message = match (sold.is_empty(), packing.is_empty()) {
        (false, true) => said_sold_on(&refused_of_it, &as_str(&said_sold)),
        (true, false) => said_packaging_on(&refused_of_it, &as_str(&said_packing)),
        _ => {
            // Both: the reason of the packaging follows the one of the sales, after what is
            // refused, which it does not say twice.
            let packing = said_packaging_on(&refused_of_it, &as_str(&said_packing));
            let why_packing = &packing[refused_of_it.len() + ": ".len()..];
            format!(
                "{}; {why_packing}",
                said_sold_on(&refused_of_it, &as_str(&said_sold))
            )
        }
    };
    let channels = channels_in_the_order_of_their_names([sold, packing].concat());
    refused(
        MergeArticlesOutcome::ArticleOnAChannel { channels },
        message,
    )
}

fn as_str(said: &[String]) -> Vec<&str> {
    said.iter().map(String::as_str).collect()
}
