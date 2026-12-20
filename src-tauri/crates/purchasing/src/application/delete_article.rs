use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{Refusal, said_in_use, said_packaging_on, said_sold_on};

use super::article_ports::{ArticleRepository, ArticleUse, ArticleUses};
use super::article_writes::{JOURNALED_ARTICLE, said_uses, unknown_article_message};
use super::offer_ports::OfferRepository;
use super::offer_writes::write_with_their_entries;
use super::purchase_price_ports::PurchasePriceRepository;
use super::purchase_price_writes::remove_prices_of_offer_with_their_entries;
use super::sale_ports::ArticleSales;
use super::variant_writes::write_variants_with_their_entries;
use crate::domain::article::{Article, ArticleField, ArticleId};
use crate::domain::channel::{NamedChannel, channels_in_the_order_of_their_names, said_channels};
use crate::domain::offer::{Offer, OffersToWrite, VariantsToWrite};

/// Why deleting an article is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeleteArticleOutcome {
    /// `article_in_use`: these use the article: the recipes it is a component of, and, for the
    /// undo of its creation alone, its offers.
    ArticleInUse { uses: Vec<ArticleUse> },
    /// `article_sold`: the article has a price on these channels; they are named each once, in
    /// the order of their names in French.
    ArticleSold { channels: Vec<NamedChannel> },
    /// `article_used_as_packaging`: the article packs a product on these channels; they are named
    /// each once, in the order of their names in French.
    ArticleUsedAsPackaging { channels: Vec<NamedChannel> },
    /// `unknown_article`: no article has the identifier.
    UnknownArticle,
}

/// What deleting an article goes through: the write unit, what tells what uses an article and
/// where it is sold, both asked through the stores of the unit.
pub struct DeleteArticlePorts<'a, U, A, C> {
    pub writes: &'a U,
    pub uses: &'a A,
    pub sales: &'a C,
}

/// The article a person deletes, and who deletes it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeleteArticleRequest {
    pub id: ArticleId,
    pub actor: Actor,
}

type Deletion = Result<(), Refusal<DeleteArticleOutcome>>;

/// What the deletion of an article does with its offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ItsOffers {
    /// They are deleted with it, each with its prices (CPT-10): what a person deletes.
    DeletedWithIt,
    /// They keep it, as uses: what the undo of its creation deletes, which leaves an offer added
    /// since to the refusal of the deletion.
    KeepIt,
}

/// Deletes an article that no recipe uses, with its offers, and records in the change journal the
/// deletion of each with the value every field had, all as one unit (decisions.md, "An article
/// deleted with its offers"). What uses the article is asked through the stores of the unit, the
/// article kept from any other change until it ends; an article a recipe uses is refused, and the
/// refusal names the recipes; then an article sold on a channel, and the refusal names the channels
/// (Q-804); then an article that packs a product on a channel, and the refusal names the channels.
/// Its offers are deleted first, each with its prices from the latest to the earliest, the
/// preferred offers last, so that the undo brings them back preferred as they were; then its
/// variants, each with its entry; then the article, the lead of the write.
pub async fn delete_article<U, A, C>(
    ports: DeleteArticlePorts<'_, U, A, C>,
    request: DeleteArticleRequest,
) -> Result<Deletion, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ArticleRepository<Error = U::Error>
        + OfferRepository<Error = U::Error>
        + PurchasePriceRepository<Error = U::Error>,
    A: ArticleUses<U::Stores, Error = U::Error>,
    C: ArticleSales<U::Stores, Error = U::Error>,
{
    let DeleteArticleRequest { id, actor } = request;
    let (uses, sales) = (ports.uses, ports.sales);
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        delete_with_its_entry(stores, entries, (uses, sales), id, ItsOffers::DeletedWithIt).await
    };
    ports.writes.run(&actor, work).await
}

/// The work of the unit: reads the article for a change, deletes it with its offers or refuses it
/// for them, as `its_offers` says, unless something else uses it, and records the value every field
/// had.
pub(super) async fn delete_with_its_entry<S, A, C>(
    stores: &mut S,
    entries: &mut Entries,
    (uses, sales): (&A, &C),
    id: ArticleId,
    its_offers: ItsOffers,
) -> Result<Outcome<Deletion>, <S as ArticleRepository>::Error>
where
    S: ArticleRepository
        + OfferRepository<Error = <S as ArticleRepository>::Error>
        + PurchasePriceRepository<Error = <S as ArticleRepository>::Error>,
    A: ArticleUses<S, Error = <S as ArticleRepository>::Error>,
    C: ArticleSales<S, Error = <S as ArticleRepository>::Error>,
{
    let Some(before) = stores.find_article_for_change(id).await? else {
        return Ok(Outcome::Undo(Err(unknown_article(id))));
    };
    let mut uses_of_the_article = uses.uses_of(stores, id).await?;
    if its_offers == ItsOffers::DeletedWithIt {
        uses_of_the_article.retain(|used| !matches!(used, ArticleUse::Offer { .. }));
    }
    if !uses_of_the_article.is_empty() {
        return Ok(Outcome::Undo(Err(article_in_use(
            &before,
            uses_of_the_article,
        ))));
    }
    let channels = sales.channels_selling_article(stores, id).await?;
    if !channels.is_empty() {
        return Ok(Outcome::Undo(Err(article_sold(&before, channels))));
    }
    let channels = sales
        .channels_using_article_as_packaging(stores, id)
        .await?;
    if !channels.is_empty() {
        return Ok(Outcome::Undo(Err(article_used_as_packaging(
            &before, channels,
        ))));
    }
    let offers = in_the_order_of_their_deletion(stores.list_offers_of_article(id).await?);
    for offer in &offers {
        remove_prices_of_offer_with_their_entries(stores, entries, offer.id()).await?;
    }
    let offers = OffersToWrite {
        to_remove: offers,
        ..OffersToWrite::default()
    };
    write_with_their_entries(stores, entries, &offers).await?;
    let variants = stores.list_variants_of_article(id).await?;
    let to_write = VariantsToWrite {
        to_remove: variants,
        ..VariantsToWrite::default()
    };
    write_variants_with_their_entries(stores, entries, &to_write).await?;
    if !stores.remove_article(id).await? {
        return Ok(Outcome::Undo(Err(unknown_article(id))));
    }
    let fields = &ArticleField::ALL;
    entries.record_lead(JOURNALED_ARTICLE.deleted(id.to_string(), fields, &before));
    Ok(Outcome::Commit(Ok(())))
}

/// The offers of an article in the order they are deleted: the offers preferred nowhere first,
/// then those preferred in their variant alone, then the preferred offer of the article, so that the
/// undo, which brings them back from the last deleted, adds each preferred one before the others of
/// its article or of its variant.
fn in_the_order_of_their_deletion(mut offers: Vec<Offer>) -> Vec<Offer> {
    offers.sort_by_key(|offer| (offer.is_preferred(), offer.is_preferred_in_variant()));
    offers
}

fn unknown_article(id: ArticleId) -> Refusal<DeleteArticleOutcome> {
    Refusal {
        outcome: DeleteArticleOutcome::UnknownArticle,
        message: unknown_article_message(id),
    }
}

fn article_in_use(article: &Article, uses: Vec<ArticleUse>) -> Refusal<DeleteArticleOutcome> {
    let said = said_uses(&uses);
    let said: Vec<&str> = said.iter().map(String::as_str).collect();
    let object = format!("the article \"{}\"", article.name().value());
    Refusal {
        message: said_in_use(&object, &said),
        outcome: DeleteArticleOutcome::ArticleInUse { uses },
    }
}

fn article_sold(article: &Article, channels: Vec<NamedChannel>) -> Refusal<DeleteArticleOutcome> {
    let channels = channels_in_the_order_of_their_names(channels);
    let said = said_channels(&channels);
    let said: Vec<&str> = said.iter().map(String::as_str).collect();
    let refused = format!(
        "the article \"{}\" cannot be deleted",
        article.name().value()
    );
    Refusal {
        message: said_sold_on(&refused, &said),
        outcome: DeleteArticleOutcome::ArticleSold { channels },
    }
}

fn article_used_as_packaging(
    article: &Article,
    channels: Vec<NamedChannel>,
) -> Refusal<DeleteArticleOutcome> {
    let channels = channels_in_the_order_of_their_names(channels);
    let said = said_channels(&channels);
    let said: Vec<&str> = said.iter().map(String::as_str).collect();
    let refused = format!(
        "the article \"{}\" cannot be deleted",
        article.name().value()
    );
    Refusal {
        message: said_packaging_on(&refused, &said),
        outcome: DeleteArticleOutcome::ArticleUsedAsPackaging { channels },
    }
}
