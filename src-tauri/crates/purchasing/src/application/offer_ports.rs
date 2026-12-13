use std::cmp::Ordering;
use std::fmt;
use std::future::Future;

use comptoir_kernel::{CalendarDay, Name, compare_texts};

use super::article_ports::ArticleUse;
use super::supplier_ports::OfferCounts;
use crate::domain::article::ArticleId;
use crate::domain::offer::{Offer, OfferId};
use crate::domain::purchase_price::PurchasePrice;
use crate::domain::variant::{Variant, VariantId};

/// An offer of an article with the name of its supplier and its current price, as it is shown
/// beside the others.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferOfArticle {
    pub offer: Offer,
    pub supplier_name: Name,
    /// The price of the offer with the latest date up to the day it was read for; none for an
    /// offer without a price, or with prices dated after that day alone.
    pub current_price: Option<PurchasePrice>,
}

/// The preferred offer of an article, read with the name of its supplier and its current price,
/// and how many offers its article has, the preferred one included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreferredOfferOfArticle {
    pub preferred: OfferOfArticle,
    pub offer_count: usize,
}

/// The offers of one article in the order they are shown: the preferred one first, then by the
/// name of the supplier whatever the case of its letters, then by the pack as it is said, a text
/// (`10 g` comes before `2 g`), then by the identifier as it is written, so that two offers of one
/// supplier in the same pack never swap; texts compared by UTF-16 code unit (`compare_texts`), as
/// the TypeScript does.
pub fn in_the_order_shown(mut offers: Vec<OfferOfArticle>) -> Vec<OfferOfArticle> {
    offers.sort_by(|first, second| {
        let by_preference = second.offer.is_preferred().cmp(&first.offer.is_preferred());
        let by_supplier = || first.supplier_name.compare(&second.supplier_name);
        let by_pack = || compare_texts(&first.offer.pack().said(), &second.offer.pack().said());
        let by_id = || {
            compare_texts(
                &first.offer.id().to_string(),
                &second.offer.id().to_string(),
            )
        };
        by_preference
            .then_with(|| by_supplier().into())
            .then_with(|| by_pack().into())
            .then_with(|| Ordering::from(by_id()))
    });
    offers
}

/// The offers as a use case reads them outside any write unit: one by its identifier, those of an
/// article with the name of their supplier and their current price, read together, the preferred
/// offer of every article, read the same way in one read, and how many offers each supplier has.
/// It offers no write, so that a write made without
/// its entry in the change journal does not compile:
///
/// ```compile_fail
/// # use comptoir_purchasing::{Offer, OfferReading};
/// async fn adds(offers: &impl OfferReading, offer: &Offer) {
///     let _ = offers.add_offer(offer).await;
/// }
/// ```
///
/// ```compile_fail
/// # use comptoir_purchasing::{Offer, OfferReading};
/// async fn replaces(offers: &impl OfferReading, offer: &Offer) {
///     let _ = offers.replace_offer(offer).await;
/// }
/// ```
///
/// ```compile_fail
/// # use comptoir_purchasing::{OfferId, OfferReading};
/// async fn removes(offers: &impl OfferReading, id: OfferId) {
///     let _ = offers.remove_offer(id).await;
/// }
/// ```
pub trait OfferReading: OfferCounts {
    /// The offer that has the identifier.
    fn find_offer(&self, id: OfferId) -> impl Future<Output = Result<Option<Offer>, Self::Error>>;

    /// Every offer of the article with the name of its supplier and its current price on the day
    /// given, today at the venue, in no order that is promised.
    fn offers_of_article(
        &self,
        article_id: ArticleId,
        today: &CalendarDay,
    ) -> impl Future<Output = Result<Vec<OfferOfArticle>, Self::Error>>;

    /// The preferred offer of every article that has offers, in no order that is promised, each
    /// with the name of its supplier, its current price on the day given, today at the venue, and
    /// how many offers its article has: one read whatever the number of articles.
    fn preferred_offers(
        &self,
        today: &CalendarDay,
    ) -> impl Future<Output = Result<Vec<PreferredOfferOfArticle>, Self::Error>>;

    /// Every offer of every article, in no order that is promised, each with the name of its
    /// supplier and its current price on the day given, today at the venue: one read whatever the
    /// number of offers.
    fn every_offer(
        &self,
        today: &CalendarDay,
    ) -> impl Future<Output = Result<Vec<OfferOfArticle>, Self::Error>>;

    /// Every variant of the article, in no order that is promised: none for an article without
    /// variants. Read beside the offers, which belong to them.
    fn variants_of_article(
        &self,
        article_id: ArticleId,
    ) -> impl Future<Output = Result<Vec<Variant>, Self::Error>>;

    /// Every variant of every article, in no order that is promised: one read whatever the number
    /// of variants.
    fn every_variant(&self) -> impl Future<Output = Result<Vec<Variant>, Self::Error>>;
}

/// The offers and the variants they belong to as a use case writes them, a port of the stores of a
/// write unit, where a write is kept with its entry in the change journal. Every use case that
/// writes an offer or a variant first reads its article for a change, so that the writes of the
/// offers and the variants of one article follow each other: no method here keeps anything from a
/// change of its own. The variants are written through the port of the offers, whose rules they
/// share (`ArticleOffers`), so that a unit that reads one reads the other.
pub trait OfferRepository {
    type Error;

    /// The offer as it is now, read to learn its article, whose offers are then read again once
    /// the article is read for a change.
    fn find_offer_for_change(
        &mut self,
        id: OfferId,
    ) -> impl Future<Output = Result<Option<Offer>, Self::Error>>;

    /// Every offer of the article, in no order that is promised.
    fn list_offers_of_article(
        &mut self,
        article_id: ArticleId,
    ) -> impl Future<Output = Result<Vec<Offer>, Self::Error>>;

    /// Keeps the offer. Its article and its supplier are read by the unit before.
    fn add_offer(&mut self, offer: &Offer) -> impl Future<Output = Result<(), Self::Error>>;

    /// Keeps the offer in the place of the one that has its identifier, and says whether it did:
    /// `false` when none has it, which a unit that read the offer takes for a fault
    /// (`OfferFault::NotReplaced`, made an error by `offer_fault`). Every field but its supplier
    /// is written, its article and its variant included, which a move to another article changes.
    /// Of two offers of one article, the one that stops being preferred is replaced first.
    fn replace_offer(&mut self, offer: &Offer) -> impl Future<Output = Result<bool, Self::Error>>;

    /// Removes the offer, and says whether it did: `false` when none has the identifier.
    fn remove_offer(&mut self, id: OfferId) -> impl Future<Output = Result<bool, Self::Error>>;

    /// The error of these stores that tells a fault of the code met by a write of an offer, so
    /// that the unit fails and keeps nothing. Each adapter makes its own error of it: a use case
    /// cannot, being generic over the stores.
    fn offer_fault(&self, fault: OfferFault) -> Self::Error;

    /// The offers of the article as uses of it, each named after its supplier and its pack, in the
    /// order of their names (`in_the_order_of_their_names`): what the app crate composes among the
    /// uses of an article. None when it has no offer.
    fn offer_uses_of_article(
        &mut self,
        article_id: ArticleId,
    ) -> impl Future<Output = Result<Vec<ArticleUse>, Self::Error>>;

    /// The variant as it is now, read to learn its article, whose variants are then read again
    /// once the article is read for a change.
    fn find_variant_for_change(
        &mut self,
        id: VariantId,
    ) -> impl Future<Output = Result<Option<Variant>, Self::Error>>;

    /// Every variant of the article, in no order that is promised.
    fn list_variants_of_article(
        &mut self,
        article_id: ArticleId,
    ) -> impl Future<Output = Result<Vec<Variant>, Self::Error>>;

    /// Keeps the variant. Its article is read by the unit before, and its name is another than
    /// those of the other variants of the article, which the repository holds too.
    fn add_variant(&mut self, variant: &Variant) -> impl Future<Output = Result<(), Self::Error>>;

    /// Keeps the variant in the place of the one that has its identifier, and says whether it did:
    /// `false` when none has it, which a unit that read the variant takes for a fault.
    fn replace_variant(
        &mut self,
        variant: &Variant,
    ) -> impl Future<Output = Result<bool, Self::Error>>;

    /// Removes the variant, and says whether it did: `false` when none has the identifier.
    fn remove_variant(&mut self, id: VariantId) -> impl Future<Output = Result<bool, Self::Error>>;
}

/// A fault of the code met by a write of an offer, which no person can cause: no refusal, but an
/// error of the stores, so that the unit keeps nothing of what it wrote before, never half a
/// choice. The stores make their error of it (`OfferRepository::offer_fault`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OfferFault {
    /// The store answered that it replaced nothing, although the offer was just read in the unit.
    NotReplaced(OfferId),
    /// The store answered that it removed nothing, although the offer was just read in the unit.
    NotRemoved(OfferId),
    /// The offer is kept without its supplier, which the store holds should never be.
    KeptWithoutItsSupplier(OfferId),
    /// The store answered that it replaced nothing, although the variant was just read in the
    /// unit.
    VariantNotReplaced(VariantId),
    /// The store answered that it removed nothing, although the variant was just read in the unit.
    VariantNotRemoved(VariantId),
}

impl fmt::Display for OfferFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotReplaced(id) => {
                write!(f, "the offer {id}, read in the same unit, was not replaced")
            }
            Self::NotRemoved(id) => {
                write!(f, "the offer {id}, read in the same unit, was not removed")
            }
            Self::KeptWithoutItsSupplier(id) => {
                write!(f, "the offer {id} is kept without its supplier")
            }
            Self::VariantNotReplaced(id) => {
                write!(
                    f,
                    "the variant {id}, read in the same unit, was not replaced"
                )
            }
            Self::VariantNotRemoved(id) => {
                write!(
                    f,
                    "the variant {id}, read in the same unit, was not removed"
                )
            }
        }
    }
}

impl std::error::Error for OfferFault {}
