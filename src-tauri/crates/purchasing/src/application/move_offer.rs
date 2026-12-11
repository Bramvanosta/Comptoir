use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{Dimension, Refusal, said_used_by};

use super::article_ports::{ArticleRepository, ArticleUse, ArticleUses};
use super::article_writes::{said_uses, unknown_article_message};
use super::offer_ports::OfferRepository;
use super::offer_writes::{
    article_with_its_offers_for_change, offers_and_variants_for_change_of_the_article_of,
    unknown_offer_message, write_with_their_entries,
};
use crate::domain::article::ArticleId;
use crate::domain::offer::{Offer, OfferField, OfferId, OfferMoveOutcome};
use crate::domain::variant::VariantId;

/// Why moving an offer to another article is refused.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MoveOfferOutcome {
    /// `unknown_offer`: no offer has the identifier.
    UnknownOffer,
    /// `same_article`: the offer is on the article it is moved to already.
    SameArticle,
    /// `unknown_article`: no article has the identifier.
    UnknownArticle,
    /// `preferred_offer_with_others`: the offer is the preferred one of an article, or of a
    /// variant, that has other offers, which would be left without one.
    PreferredOfferWithOthers,
    /// `variant_required`: the article it is moved to has variants, and the move names none of
    /// them.
    VariantRequired,
    /// `unknown_variant`: the variant is not one of the variants of the article it is moved to,
    /// which may have none.
    UnknownVariant,
    /// `pack_does_not_convert`: the pack of the offer does not convert to the unit of the article
    /// it is moved to; it names the conversion that article lacks, from the dimension of the pack
    /// to the dimension the article is dosed in.
    PackDoesNotConvert { from: Dimension, to: Dimension },
    /// `offer_pinned`: these recipes are costed at the offer, one of their components pinned on
    /// it, which would then name an offer of another article.
    OfferPinned { uses: Vec<ArticleUse> },
}

impl MoveOfferOutcome {
    /// The field the refusal is about, when it is about one: the article it is moved to, or its
    /// variant.
    pub fn field(&self) -> Option<OfferField> {
        match self {
            Self::SameArticle | Self::UnknownArticle | Self::PackDoesNotConvert { .. } => {
                Some(OfferField::ArticleId)
            }
            Self::VariantRequired | Self::UnknownVariant => Some(OfferField::VariantId),
            Self::PreferredOfferWithOthers => Some(OfferField::IsPreferred),
            Self::UnknownOffer | Self::OfferPinned { .. } => None,
        }
    }
}

/// What moving an offer goes through: the write unit, and what tells the recipes costed at an
/// offer, one of their components pinned on it, asked through the stores of the unit.
pub struct MoveOfferPorts<'a, U, A> {
    pub writes: &'a U,
    pub pins: &'a A,
}

/// The offer a person moves, the article it goes to and the variant of that article when it has
/// variants, and who moves it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveOfferRequest {
    pub offer_id: OfferId,
    pub article_id: ArticleId,
    /// One of the variants of the article for an article that has some, none otherwise.
    pub variant_id: Option<VariantId>,
    pub actor: Actor,
}

type Moving = Result<Offer, Refusal<MoveOfferOutcome>>;

/// Moves an offer to another article, its identifier, its supplier, its pack, its details and its
/// purchase prices kept, which name the offer and so follow it, and records in the change journal
/// the change of its article, and of its preferences where they change, as one entry, all as one
/// unit. There it is the preferred offer when that article has none, and the preferred offer of
/// its variant when that variant has none; the article it leaves keeps its preferred offer, since
/// the preferred offer of an article, or of a variant, that has others is refused, and an article
/// left without offers has none. The article the offer is on is read for a change, then the one it
/// goes to, so that no other unit writes the offers of either meanwhile. When two refusals could
/// apply, the offer is judged first, then the article it goes to, whether it is the article it is
/// on, the preference, the variant and the pack, then the recipes pinned on it, which the refusal
/// names. Gives the offer as it is kept.
pub async fn move_offer<U, A>(
    ports: MoveOfferPorts<'_, U, A>,
    request: MoveOfferRequest,
) -> Result<Moving, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ArticleRepository<Error = U::Error> + OfferRepository<Error = U::Error>,
    A: ArticleUses<U::Stores, Error = U::Error>,
{
    let MoveOfferRequest {
        offer_id,
        article_id,
        variant_id,
        actor,
    } = request;
    let pins = ports.pins;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        move_with_its_entry(stores, entries, pins, (offer_id, article_id, variant_id)).await
    };
    ports.writes.run(&actor, work).await
}

/// The work of the unit: reads the offers of the article the offer is on, then the article it goes
/// to with its offers, each for a change, and writes the offer as the offers of both move it, with
/// its entry, unless they refuse it or a recipe is pinned on it.
async fn move_with_its_entry<S, E, A>(
    stores: &mut S,
    entries: &mut Entries,
    pins: &A,
    (offer_id, article_id, variant_id): (OfferId, ArticleId, Option<VariantId>),
) -> Result<Outcome<Moving>, E>
where
    S: ArticleRepository<Error = E> + OfferRepository<Error = E>,
    A: ArticleUses<S, Error = E>,
{
    let Some(here) = offers_and_variants_for_change_of_the_article_of(stores, offer_id).await?
    else {
        return Ok(undone(
            MoveOfferOutcome::UnknownOffer,
            unknown_offer_message(offer_id),
        ));
    };
    let Some((to, there)) = article_with_its_offers_for_change(stores, article_id).await? else {
        return Ok(undone(
            MoveOfferOutcome::UnknownArticle,
            unknown_article_message(article_id),
        ));
    };
    let moving = here.move_offer(offer_id, &to, &there, variant_id);
    let moving = match moving {
        Ok(moving) => moving,
        Err(refusal) => {
            let (outcome, message) = match refusal.outcome {
                OfferMoveOutcome::NotAnOfferOfTheArticle => (
                    MoveOfferOutcome::UnknownOffer,
                    unknown_offer_message(offer_id),
                ),
                outcome => (outcome.into(), refusal.message),
            };
            return Ok(undone(outcome, message));
        }
    };
    let pinned = pins.uses_of_offer(stores, offer_id).await?;
    if !pinned.is_empty() {
        let said = said_uses(&pinned);
        let said: Vec<&str> = said.iter().map(String::as_str).collect();
        return Ok(undone(
            MoveOfferOutcome::OfferPinned { uses: pinned },
            said_used_by("the offer cannot be moved", &said),
        ));
    }
    write_with_their_entries(stores, entries, &moving.to_write).await?;
    Ok(Outcome::Commit(Ok(moving.offer)))
}

impl From<OfferMoveOutcome> for MoveOfferOutcome {
    fn from(outcome: OfferMoveOutcome) -> Self {
        match outcome {
            OfferMoveOutcome::NotAnOfferOfTheArticle => Self::UnknownOffer,
            OfferMoveOutcome::SameArticle => Self::SameArticle,
            OfferMoveOutcome::PreferredOfferWithOthers => Self::PreferredOfferWithOthers,
            OfferMoveOutcome::VariantRequired => Self::VariantRequired,
            OfferMoveOutcome::UnknownVariant => Self::UnknownVariant,
            OfferMoveOutcome::PackDoesNotConvert { from, to } => {
                Self::PackDoesNotConvert { from, to }
            }
        }
    }
}

fn undone(outcome: MoveOfferOutcome, message: String) -> Outcome<Moving> {
    Outcome::Undo(Err(Refusal { outcome, message }))
}
