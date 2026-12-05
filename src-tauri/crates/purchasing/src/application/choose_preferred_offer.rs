use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::Refusal;

use super::article_ports::ArticleRepository;
use super::article_writes::unknown_article_message;
use super::offer_ports::OfferRepository;
use super::offer_writes::{
    offers_and_variants_for_change_of, unknown_offer_of_the_article_message,
    write_with_their_entries,
};
use crate::domain::article::ArticleId;
use crate::domain::offer::{OfferChoiceOutcome, OfferId};

/// Why choosing the preferred offer of an article is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChoosePreferredOfferOutcome {
    /// `unknown_article`: no article has the identifier.
    UnknownArticle,
    /// `unknown_offer`: the offer is not one of the offers of the article.
    UnknownOffer,
}

/// What choosing the preferred offer of an article goes through: the write unit.
pub struct ChoosePreferredOfferPorts<'a, U> {
    pub writes: &'a U,
}

/// The article, the offer of it that becomes its preferred offer, and who chooses it, as the change
/// journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChoosePreferredOfferRequest {
    pub article_id: ArticleId,
    pub offer_id: OfferId,
    pub actor: Actor,
}

type Choice = Result<(), Refusal<ChoosePreferredOfferOutcome>>;

/// Chooses an offer of an article as its preferred offer, and records in the change journal that
/// the one that was stopped being it, then that the one chosen is; an offer of a variant becomes
/// the preferred offer of its variant, and of the article when its variant is the variant for the
/// article, each with an entry of its own,
/// all as one unit. What is written is decided by the offers of the article, read once the article
/// is read for a change. Choosing the offer that is preferred already keeps nothing and records
/// nothing. The article is judged before the offer. The offers of the article as they are now are
/// a read of their own, `list_offers_of_article`, once the choice is kept: a failure of that read
/// is not a failure of the choice, which is kept.
pub async fn choose_preferred_offer<U>(
    ports: ChoosePreferredOfferPorts<'_, U>,
    request: ChoosePreferredOfferRequest,
) -> Result<Choice, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ArticleRepository<Error = U::Error> + OfferRepository<Error = U::Error>,
{
    let ChoosePreferredOfferRequest {
        article_id,
        offer_id,
        actor,
    } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        choose_with_their_entries(stores, entries, article_id, offer_id).await
    };
    ports.writes.run(&actor, work).await
}

/// The work of the unit: reads the offers of the article for a change, and writes what the choice
/// answers, each offer with its entry.
async fn choose_with_their_entries<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    article_id: ArticleId,
    offer_id: OfferId,
) -> Result<Outcome<Choice>, E>
where
    S: ArticleRepository<Error = E> + OfferRepository<Error = E>,
{
    let Some(of_the_article) = offers_and_variants_for_change_of(stores, article_id).await? else {
        return Ok(undone(
            ChoosePreferredOfferOutcome::UnknownArticle,
            unknown_article_message(article_id),
        ));
    };
    let to_write = match of_the_article.choose(offer_id) {
        Ok(to_write) => to_write,
        Err(refusal) => match refusal.outcome {
            OfferChoiceOutcome::NotAnOfferOfTheArticle => {
                return Ok(undone(
                    ChoosePreferredOfferOutcome::UnknownOffer,
                    unknown_offer_of_the_article_message(offer_id),
                ));
            }
        },
    };
    write_with_their_entries(stores, entries, &to_write).await?;
    Ok(Outcome::Commit(Ok(())))
}

fn undone(outcome: ChoosePreferredOfferOutcome, message: String) -> Outcome<Choice> {
    Outcome::Undo(Err(Refusal { outcome, message }))
}
