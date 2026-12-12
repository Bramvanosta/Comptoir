use std::future::Future;

use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{Dimension, Refusal, said_used_by};

use super::article_ports::{ArticleRepository, ArticleUse, ArticleUses};
use super::article_writes::{said_uses, unknown_article_message};
use super::offer_ports::OfferRepository;
use super::offer_writes::{unknown_offer_message, write_with_their_entries};
use crate::domain::article::{Article, ArticleId};
use crate::domain::offer::{
    ArticleOffers, Offer, OfferField, OfferId, OfferMoveOutcome, OfferMoving,
};
use crate::domain::variant::{Variant, VariantId};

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

/// The move a person previews: the offer, the article it would go to and the variant of that
/// article, as `MoveOfferRequest` names them. A read, which names no actor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewOfferMoveRequest {
    pub offer_id: OfferId,
    pub article_id: ArticleId,
    pub variant_id: Option<VariantId>,
}

/// An article as a move reads it: the article, its offers and its variants, in no order that is
/// promised.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticleOfAMove {
    pub article: Article,
    pub offers: Vec<Offer>,
    pub variants: Vec<Variant>,
}

/// What a move of an offer is judged by, read at one time: the article the offer is on, none when
/// no offer has its identifier, the article it goes to, none when no article has its identifier,
/// and the recipes costed at the offer, one of their components pinned on it, read once both are
/// known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferToMove {
    pub from: Option<ArticleOfAMove>,
    pub to: Option<ArticleOfAMove>,
    pub pinned: Vec<ArticleUse>,
}

/// What a move of an offer does: the offer as it is kept on the article it goes to, preferred
/// there or not; the article it leaves and the article it goes to, as they were; the preferred
/// offer the article it leaves keeps, none when it is left without offers; and the variants of
/// each article, which an offer of one of them converts as (`as_the_variant_of`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferMove {
    pub offer: Offer,
    pub from: Article,
    pub to: Article,
    pub preferred_kept: Option<Offer>,
    pub from_variants: Vec<Variant>,
    pub to_variants: Vec<Variant>,
}

/// What a move of an offer is judged by, read outside any write unit at one time, so that a
/// preview takes no lock of writing. The app crate composes it as it composes
/// `ArticleMergeReading`: `read_offer_to_move` on the stores of one read transaction, with the
/// pins it gives a move.
pub trait OfferMoveReading {
    type Error;

    /// The two articles and the recipes pinned on the offer, as `read_offer_to_move` reads them.
    fn offer_to_move(
        &self,
        offer_id: OfferId,
        article_id: ArticleId,
    ) -> impl Future<Output = Result<OfferToMove, Self::Error>>;
}

/// Reads what a move is judged by through the stores it is given: the offer, to learn its
/// article, then that article for a change, then the article it goes to for a change, each with
/// its offers and its variants, then, once both are known, the recipes pinned on the offer. A move
/// reads it in its unit, and what answers `OfferMoveReading` in a read transaction, so that a
/// preview reads what the move reads.
pub async fn read_offer_to_move<S, E, A>(
    stores: &mut S,
    pins: &A,
    offer_id: OfferId,
    article_id: ArticleId,
) -> Result<OfferToMove, E>
where
    S: ArticleRepository<Error = E> + OfferRepository<Error = E>,
    A: ArticleUses<S, Error = E>,
{
    let nothing = || OfferToMove {
        from: None,
        to: None,
        pinned: Vec::new(),
    };
    let Some(found) = stores.find_offer_for_change(offer_id).await? else {
        return Ok(nothing());
    };
    let Some(from) = article_of_a_move(stores, found.article_id()).await? else {
        return Ok(nothing());
    };
    let to = article_of_a_move(stores, article_id).await?;
    let pinned = if to.is_some() {
        pins.uses_of_offer(stores, offer_id).await?
    } else {
        Vec::new()
    };
    Ok(OfferToMove {
        from: Some(from),
        to,
        pinned,
    })
}

async fn article_of_a_move<S, E>(stores: &mut S, id: ArticleId) -> Result<Option<ArticleOfAMove>, E>
where
    S: ArticleRepository<Error = E> + OfferRepository<Error = E>,
{
    let Some(article) = stores.find_article_for_change(id).await? else {
        return Ok(None);
    };
    let offers = stores.list_offers_of_article(id).await?;
    let variants = stores.list_variants_of_article(id).await?;
    Ok(Some(ArticleOfAMove {
        article,
        offers,
        variants,
    }))
}

type Moving = Result<Offer, Refusal<MoveOfferOutcome>>;

/// Moves an offer to another article, its identifier, its supplier, its pack, its details and its
/// purchase prices kept, which name the offer and so follow it, and records in the change journal
/// the change of its article, and of its preferences where they change, as one entry, all as one
/// unit. There it is the preferred offer when that article has none, and the preferred offer of
/// its variant when that variant has none; the article it leaves keeps its preferred offer, since
/// the preferred offer of an article, or of a variant, that has others is refused, and an article
/// left without offers has none. What the move is judged by is read in the unit
/// (`read_offer_to_move`): the article the offer is on is read for a change, then the one it goes
/// to, so that no other unit writes the offers of either meanwhile; it is judged as
/// `preview_offer_move` judges it. When two refusals could apply, the offer is judged first, then
/// the article it goes to, whether it is the article it is on, the preference, the variant and the
/// pack, then the recipes pinned on it, which the refusal names. Gives the offer as it is kept.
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
        let read = read_offer_to_move(stores, pins, offer_id, article_id).await?;
        let (moving, _) = match judged(read, (offer_id, article_id, variant_id)) {
            Ok(judged) => judged,
            Err(refusal) => return Ok(Outcome::Undo(Err(refusal))),
        };
        write_with_their_entries(stores, entries, &moving.to_write).await?;
        Ok(Outcome::Commit(Ok(moving.offer)))
    };
    ports.writes.run(&actor, work).await
}

/// What `move_offer` would do, read outside any write unit (`OfferMoveReading`) and judged and
/// refused by the judgment of the move: it writes nothing and takes no lock of writing.
pub async fn preview_offer_move<R: OfferMoveReading>(
    reading: &R,
    request: PreviewOfferMoveRequest,
) -> Result<Result<OfferMove, Refusal<MoveOfferOutcome>>, R::Error> {
    let PreviewOfferMoveRequest {
        offer_id,
        article_id,
        variant_id,
    } = request;
    let read = reading.offer_to_move(offer_id, article_id).await?;
    Ok(judged(read, (offer_id, article_id, variant_id)).map(|(_, answer)| answer))
}

/// The one judgment of a move, the move's and the preview's: the offer known, then the article it
/// goes to, then what the offers of both refuse, then the recipes pinned on it; then what the move
/// writes and what it answers.
fn judged(
    read: OfferToMove,
    (offer_id, article_id, variant_id): (OfferId, ArticleId, Option<VariantId>),
) -> Result<(OfferMoving, OfferMove), Refusal<MoveOfferOutcome>> {
    let OfferToMove { from, to, pinned } = read;
    let Some(from) = from else {
        return Err(refused(
            MoveOfferOutcome::UnknownOffer,
            unknown_offer_message(offer_id),
        ));
    };
    let Some(to) = to else {
        return Err(refused(
            MoveOfferOutcome::UnknownArticle,
            unknown_article_message(article_id),
        ));
    };
    let preferred_kept = from
        .offers
        .iter()
        .find(|offer| offer.id() != offer_id && offer.is_preferred())
        .cloned();
    let (from_variants, to_variants) = (from.variants.clone(), to.variants.clone());
    let here = ArticleOffers::with_variants(from.offers, from.variants);
    let there = ArticleOffers::with_variants(to.offers, to.variants);
    let moving = here
        .move_offer(offer_id, &to.article, &there, variant_id)
        .map_err(|refusal| match refusal.outcome {
            OfferMoveOutcome::NotAnOfferOfTheArticle => refused(
                MoveOfferOutcome::UnknownOffer,
                unknown_offer_message(offer_id),
            ),
            outcome => refused(outcome.into(), refusal.message),
        })?;
    if !pinned.is_empty() {
        let said = said_uses(&pinned);
        let said: Vec<&str> = said.iter().map(String::as_str).collect();
        return Err(refused(
            MoveOfferOutcome::OfferPinned { uses: pinned },
            said_used_by("the offer cannot be moved", &said),
        ));
    }
    let answer = OfferMove {
        offer: moving.offer.clone(),
        from: from.article,
        to: to.article,
        preferred_kept,
        from_variants,
        to_variants,
    };
    Ok((moving, answer))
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

fn refused(outcome: MoveOfferOutcome, message: String) -> Refusal<MoveOfferOutcome> {
    Refusal { outcome, message }
}
