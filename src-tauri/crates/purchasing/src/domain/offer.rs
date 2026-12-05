use std::fmt;

use comptoir_kernel::{Quantity, Refusal};
use uuid::Uuid;

use super::article::ArticleId;
use super::offer_details::{OfferDetail, OfferDetails};
use super::pack::{Pack, PackDefinitionOutcome, PackDescription};
use super::supplier::SupplierId;

/// The identifier of an offer, made by the core (UUID v7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OfferId(Uuid);

impl From<Uuid> for OfferId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<OfferId> for Uuid {
    fn from(id: OfferId) -> Self {
        id.0
    }
}

impl fmt::Display for OfferId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// The fields of an offer, those the change journal names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OfferField {
    ArticleId,
    SupplierId,
    PackSize,
    PackName,
    IsPreferred,
    Brand,
    Range,
    Label,
    Link,
    Note,
}

impl OfferField {
    /// Every field, in the order the change journal lists them.
    pub const ALL: [Self; 10] = [
        Self::ArticleId,
        Self::SupplierId,
        Self::PackSize,
        Self::PackName,
        Self::IsPreferred,
        Self::Brand,
        Self::Range,
        Self::Label,
        Self::Link,
        Self::Note,
    ];

    /// The field of a detail of the offer.
    fn of_detail(detail: OfferDetail) -> Self {
        match detail {
            OfferDetail::Brand => Self::Brand,
            OfferDetail::Range => Self::Range,
            OfferDetail::Label => Self::Label,
            OfferDetail::Link => Self::Link,
            OfferDetail::Note => Self::Note,
        }
    }
}

/// Every detail of an offer, in the order of their fields.
const DETAILS: [OfferDetail; 5] = [
    OfferDetail::Brand,
    OfferDetail::Range,
    OfferDetail::Label,
    OfferDetail::Link,
    OfferDetail::Note,
];

/// Why an offer is refused: its pack is not one, or a detail of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OfferDefinitionOutcome {
    /// `invalid_pack_size`: the size is not above zero.
    InvalidPackSize,
    /// `invalid_pack_name`: the name is not one line of 60 characters at most.
    InvalidPackName,
    /// `invalid_brand`: the brand is not one line of 60 characters at most.
    InvalidBrand,
    /// `invalid_range`: the range is not one line of 60 characters at most.
    InvalidRange,
    /// `invalid_label`: the label is not one line of 60 characters at most.
    InvalidLabel,
    /// `invalid_link`: the link is not the address of a page on the web.
    InvalidLink,
    /// `invalid_note`: the note is not one line of 120 characters at most.
    InvalidNote,
}

impl OfferDefinitionOutcome {
    /// The field the refusal is about.
    pub fn field(self) -> OfferField {
        match self {
            Self::InvalidPackSize => OfferField::PackSize,
            Self::InvalidPackName => OfferField::PackName,
            Self::InvalidBrand => OfferField::Brand,
            Self::InvalidRange => OfferField::Range,
            Self::InvalidLabel => OfferField::Label,
            Self::InvalidLink => OfferField::Link,
            Self::InvalidNote => OfferField::Note,
        }
    }
}

impl From<OfferDetail> for OfferDefinitionOutcome {
    fn from(detail: OfferDetail) -> Self {
        match detail {
            OfferDetail::Brand => Self::InvalidBrand,
            OfferDetail::Range => Self::InvalidRange,
            OfferDetail::Label => Self::InvalidLabel,
            OfferDetail::Link => Self::InvalidLink,
            OfferDetail::Note => Self::InvalidNote,
        }
    }
}

impl From<PackDefinitionOutcome> for OfferDefinitionOutcome {
    fn from(outcome: PackDefinitionOutcome) -> Self {
        match outcome {
            PackDefinitionOutcome::InvalidPackSize => Self::InvalidPackSize,
            PackDefinitionOutcome::InvalidPackName => Self::InvalidPackName,
        }
    }
}

/// What an offer is defined with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferDescription {
    pub id: OfferId,
    /// The article the offer sells, and the supplier that sells it: neither changes afterwards.
    pub article_id: ArticleId,
    pub supplier_id: SupplierId,
    /// The quantity the offer is sold in, above zero, in any unit.
    pub pack_size: Quantity,
    /// What the pack is called. Empty once trimmed, it is no name.
    pub pack_name: Option<String>,
    /// Whether it is the preferred offer of its article.
    pub is_preferred: bool,
    /// Its brand, range, label, link and note, as given: each is checked.
    pub details: OfferDetails,
}

/// What a person changes of an offer, its pack and its details: only the fields given change. A
/// name or a detail given as `Some(None)`, or empty, is removed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OfferChange {
    pub pack_size: Option<Quantity>,
    pub pack_name: Option<Option<String>>,
    pub brand: Option<Option<String>>,
    pub range: Option<Option<String>>,
    pub label: Option<Option<String>>,
    pub link: Option<Option<String>>,
    pub note: Option<Option<String>>,
}

/// The offer once changed, with the fields whose value differs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferChanging {
    pub offer: Offer,
    pub changed_fields: Vec<OfferField>,
}

fn pack_of(description: PackDescription) -> Result<Pack, Refusal<OfferDefinitionOutcome>> {
    Pack::define(description).map_err(|refusal| Refusal {
        outcome: refusal.outcome.into(),
        message: refusal.message,
    })
}

fn details_of(given: OfferDetails) -> Result<OfferDetails, Refusal<OfferDefinitionOutcome>> {
    OfferDetails::define(given).map_err(|refusal| Refusal {
        outcome: refusal.outcome.into(),
        message: refusal.message,
    })
}

/// A detail as a change gives it, or as it was when the change does not name it.
fn given_or(given: Option<Option<String>>, was: Option<&str>) -> Option<String> {
    given.unwrap_or_else(|| was.map(str::to_string))
}

/// What ties an article to a supplier that sells it: a pack, and whether it is the preferred offer
/// of its article, the one the computation uses. Never changed: a change gives another offer. That
/// an article with offers has exactly one preferred offer is held by `ArticleOffers`, which alone
/// decides which offer is preferred, and by the table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    id: OfferId,
    article_id: ArticleId,
    supplier_id: SupplierId,
    pack: Pack,
    is_preferred: bool,
    details: OfferDetails,
}

impl Offer {
    /// The offer a description defines, or the refusal of a pack that is not one.
    pub fn define(description: OfferDescription) -> Result<Self, Refusal<OfferDefinitionOutcome>> {
        let pack = pack_of(PackDescription {
            size: description.pack_size,
            name: description.pack_name,
        })?;
        let details = details_of(description.details)?;
        Ok(Self {
            id: description.id,
            article_id: description.article_id,
            supplier_id: description.supplier_id,
            pack,
            is_preferred: description.is_preferred,
            details,
        })
    }

    pub fn id(&self) -> OfferId {
        self.id
    }

    pub fn article_id(&self) -> ArticleId {
        self.article_id
    }

    pub fn supplier_id(&self) -> SupplierId {
        self.supplier_id
    }

    pub fn pack(&self) -> &Pack {
        &self.pack
    }

    /// Its brand, range, label, link and note.
    pub fn details(&self) -> &OfferDetails {
        &self.details
    }

    /// Whether it is the preferred offer of its article.
    pub fn is_preferred(&self) -> bool {
        self.is_preferred
    }

    /// This offer with the pack and the details a change gives, and which of its fields differ:
    /// none when every field given has the value it had, and the offer is then this one.
    pub fn changed_by(
        &self,
        change: OfferChange,
    ) -> Result<OfferChanging, Refusal<OfferDefinitionOutcome>> {
        let pack = pack_of(PackDescription {
            size: change.pack_size.unwrap_or_else(|| self.pack.size().clone()),
            name: change
                .pack_name
                .unwrap_or_else(|| self.pack.name().map(str::to_string)),
        })?;
        let was = &self.details;
        let details = details_of(OfferDetails {
            brand: given_or(change.brand, was.brand.as_deref()),
            range: given_or(change.range, was.range.as_deref()),
            label: given_or(change.label, was.label.as_deref()),
            link: given_or(change.link, was.link.as_deref()),
            note: given_or(change.note, was.note.as_deref()),
        })?;
        let changed_fields: Vec<OfferField> = [
            (!self.pack.has_same_size_as(&pack)).then_some(OfferField::PackSize),
            (self.pack.name() != pack.name()).then_some(OfferField::PackName),
        ]
        .into_iter()
        .flatten()
        .chain(
            DETAILS
                .into_iter()
                .filter(|&detail| was.of(detail) != details.of(detail))
                .map(OfferField::of_detail),
        )
        .collect();
        let offer = if changed_fields.is_empty() {
            self.clone()
        } else {
            Self {
                pack,
                details,
                ..self.clone()
            }
        };
        Ok(OfferChanging {
            offer,
            changed_fields,
        })
    }

    /// This offer as the preferred one of its article, or as one that is not. The offers of an
    /// article alone decide it, in `ArticleOffers`.
    fn with_preference(&self, is_preferred: bool) -> Self {
        Self {
            is_preferred,
            ..self.clone()
        }
    }
}

/// Why the choice of the preferred offer of an article is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OfferChoiceOutcome {
    /// `not_an_offer_of_the_article`: the offer is not one of the offers of the article.
    NotAnOfferOfTheArticle,
}

/// Why the removal of an offer of an article is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArticleOffersOutcome {
    /// `not_an_offer_of_the_article`: the offer is not one of the offers of the article.
    NotAnOfferOfTheArticle,
    /// `offer_is_preferred`: the offer is the preferred one of an article that has others.
    OfferIsPreferred,
}

/// An offer to keep in the place of the one it was, with the fields whose value differs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferReplacement {
    pub before: Offer,
    pub after: Offer,
    pub changed_fields: Vec<OfferField>,
}

/// What is written of the offers of an article once a change of them is decided.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OffersToWrite {
    /// The offers to keep in the place of what they were, in this order: the one that stops being
    /// preferred comes before the one that becomes it, so that the article has one preferred offer
    /// at most after each write.
    pub to_replace: Vec<OfferReplacement>,
    pub to_add: Vec<Offer>,
    pub to_remove: Vec<Offer>,
}

/// An offer added to an article: the offer as it is added, and what is written of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferAdding {
    pub offer: Offer,
    pub to_write: OffersToWrite,
}

const NOT_AN_OFFER_OF_THE_ARTICLE: &str = "the offer is not one of the offers of the article";

fn preference_replaced(before: &Offer, is_preferred: bool) -> OfferReplacement {
    OfferReplacement {
        before: before.clone(),
        after: before.with_preference(is_preferred),
        changed_fields: vec![OfferField::IsPreferred],
    }
}

/// The offers of one article, and the one place of the rules of its preferred offer: an article
/// with offers has exactly one, the first offer added is it, choosing another makes that one the
/// only preferred offer, and the preferred offer is not removed while the article has others.
/// Each change answers its refusal, or what is to be written of it; it writes nothing itself and
/// is never changed: what reads the offers of the article, under the lock that keeps them from
/// another change, writes what is answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticleOffers {
    offers: Vec<Offer>,
}

impl ArticleOffers {
    /// The offers of one article: every offer it has, in any order.
    pub fn of(offers: Vec<Offer>) -> Self {
        Self { offers }
    }

    /// The offer of the article that has the identifier.
    pub fn find(&self, offer_id: OfferId) -> Option<&Offer> {
        self.offers.iter().find(|offer| offer.id == offer_id)
    }

    /// Adds an offer to the article: the first is its preferred offer, a later one is not,
    /// whatever the offer was defined as. Answers the offer as it is added, the one to write.
    pub fn add(&self, offer: &Offer) -> OfferAdding {
        let added = offer.with_preference(self.offers.is_empty());
        OfferAdding {
            to_write: OffersToWrite {
                to_add: vec![added.clone()],
                ..OffersToWrite::default()
            },
            offer: added,
        }
    }

    /// Chooses an offer of the article as its preferred offer: the one that was stops being it,
    /// then the chosen one is. Choosing the preferred offer changes nothing.
    pub fn choose(&self, offer_id: OfferId) -> Result<OffersToWrite, Refusal<OfferChoiceOutcome>> {
        let chosen = self.find(offer_id).ok_or_else(|| Refusal {
            outcome: OfferChoiceOutcome::NotAnOfferOfTheArticle,
            message: NOT_AN_OFFER_OF_THE_ARTICLE.to_string(),
        })?;
        if chosen.is_preferred {
            return Ok(OffersToWrite::default());
        }
        let to_replace = self
            .offers
            .iter()
            .filter(|offer| offer.is_preferred)
            .map(|earlier| preference_replaced(earlier, false))
            .chain([preference_replaced(chosen, true)])
            .collect();
        Ok(OffersToWrite {
            to_replace,
            ..OffersToWrite::default()
        })
    }

    /// Removes an offer of the article, unless it is the preferred one and the article has others:
    /// another is chosen first. The only offer of an article is removed.
    pub fn remove(
        &self,
        offer_id: OfferId,
    ) -> Result<OffersToWrite, Refusal<ArticleOffersOutcome>> {
        let removed = self.find(offer_id).ok_or_else(|| Refusal {
            outcome: ArticleOffersOutcome::NotAnOfferOfTheArticle,
            message: NOT_AN_OFFER_OF_THE_ARTICLE.to_string(),
        })?;
        if removed.is_preferred && self.offers.len() > 1 {
            return Err(Refusal {
                outcome: ArticleOffersOutcome::OfferIsPreferred,
                message: "the offer is the preferred one of an article that has other offers: choose another offer of the article as the preferred one first".to_string(),
            });
        }
        Ok(OffersToWrite {
            to_remove: vec![removed.clone()],
            ..OffersToWrite::default()
        })
    }
}
