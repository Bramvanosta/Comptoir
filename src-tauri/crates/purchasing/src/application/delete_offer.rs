use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::Refusal;

use super::article_ports::ArticleRepository;
use super::offer_ports::OfferRepository;
use super::offer_writes::{
    offers_for_change_of_the_article_of, unknown_offer_message, write_with_their_entries,
};
use super::purchase_price_ports::PurchasePriceRepository;
use super::purchase_price_writes::remove_prices_of_offer_with_their_entries;
use crate::domain::offer::{ArticleOffersOutcome, OfferId};

/// Why deleting an offer is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DeleteOfferOutcome {
    /// `offer_is_preferred`: the offer is the preferred one of an article that has others.
    OfferIsPreferred,
    /// `unknown_offer`: no offer has the identifier.
    UnknownOffer,
}

/// What deleting an offer goes through: the write unit.
pub struct DeleteOfferPorts<'a, U> {
    pub writes: &'a U,
}

/// The offer a person deletes, and who deletes it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeleteOfferRequest {
    pub id: OfferId,
    pub actor: Actor,
}

type Deletion = Result<(), Refusal<DeleteOfferOutcome>>;

/// Deletes an offer with its purchase prices, and records in the change journal the deletion of
/// each price, from the latest to the earliest, then the one of the offer, each with the value
/// every field had, all as one unit. Whether it may go is decided by the offers of its article,
/// read once the article is read for a change: the preferred offer of an article that has other
/// offers is refused, so that an article with offers always has a preferred one. Once the article
/// is read for a change no price is added to the offer meanwhile, so none is left without it.
pub async fn delete_offer<U>(
    ports: DeleteOfferPorts<'_, U>,
    request: DeleteOfferRequest,
) -> Result<Deletion, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ArticleRepository<Error = U::Error>
        + OfferRepository<Error = U::Error>
        + PurchasePriceRepository<Error = U::Error>,
{
    let DeleteOfferRequest { id, actor } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        delete_with_its_entry(stores, entries, id).await
    };
    ports.writes.run(&actor, work).await
}

/// The work of the unit: reads the offers of the article of the offer for a change, and removes its
/// prices then the offer, each with its entry, unless the offers of the article refuse it.
async fn delete_with_its_entry<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    id: OfferId,
) -> Result<Outcome<Deletion>, E>
where
    S: ArticleRepository<Error = E>
        + OfferRepository<Error = E>
        + PurchasePriceRepository<Error = E>,
{
    let Some(of_the_article) = offers_for_change_of_the_article_of(stores, id).await? else {
        return Ok(undone(
            DeleteOfferOutcome::UnknownOffer,
            unknown_offer_message(id),
        ));
    };
    let to_write = match of_the_article.remove(id) {
        Ok(to_write) => to_write,
        Err(refusal) => {
            let outcome = match refusal.outcome {
                ArticleOffersOutcome::NotAnOfferOfTheArticle => DeleteOfferOutcome::UnknownOffer,
                ArticleOffersOutcome::OfferIsPreferred => DeleteOfferOutcome::OfferIsPreferred,
            };
            let message = match outcome {
                DeleteOfferOutcome::UnknownOffer => unknown_offer_message(id),
                DeleteOfferOutcome::OfferIsPreferred => refusal.message,
            };
            return Ok(undone(outcome, message));
        }
    };
    remove_prices_of_offer_with_their_entries(stores, entries, id).await?;
    write_with_their_entries(stores, entries, &to_write).await?;
    Ok(Outcome::Commit(Ok(())))
}

fn undone(outcome: DeleteOfferOutcome, message: String) -> Outcome<Deletion> {
    Outcome::Undo(Err(Refusal { outcome, message }))
}
