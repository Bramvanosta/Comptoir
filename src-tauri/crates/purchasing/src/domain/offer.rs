use std::fmt;

use comptoir_kernel::{Dimension, Quantity, Refusal};
use uuid::Uuid;

use super::article::{Article, ArticleId};
use super::offer_details::{OfferDetail, OfferDetails};
use super::offer_price::{PackDoesNotConvert, pack_in_the_unit_of};
use super::pack::{Pack, PackDefinitionOutcome, PackDescription};
use super::supplier::SupplierId;
use super::variant::{Variant, VariantChanging, VariantField, VariantId};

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
    /// The variant of its article the offer belongs to.
    VariantId,
    /// Whether it is the preferred offer of its variant.
    IsPreferredInVariant,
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

    /// The fields of an offer of a variant beside every field, which an offer of an article
    /// without variants has none of: its entries name them only when it has a variant.
    pub const OF_A_VARIANT: [Self; 2] = [Self::VariantId, Self::IsPreferredInVariant];

    /// Every field of the offer, those of its variant when it has one.
    pub fn all_of(offer: &Offer) -> Vec<Self> {
        let mut fields = Self::ALL.to_vec();
        if offer.variant.is_some() {
            fields.extend(Self::OF_A_VARIANT);
        }
        fields
    }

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
    /// The article the offer sells, and the supplier that sells it: its supplier never changes
    /// afterwards, its article by a move or a merge alone.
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
    /// The variant of its article the offer belongs to, none for an article without variants.
    pub variant: Option<OfferVariant>,
}

/// The variant an offer belongs to, and whether it is the preferred offer of that variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OfferVariant {
    pub id: VariantId,
    pub is_preferred: bool,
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
    variant: Option<OfferVariant>,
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
            variant: description.variant,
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

    /// The variant of its article it belongs to, and whether it is the preferred offer of that
    /// variant; none for an article without variants.
    pub fn variant(&self) -> Option<OfferVariant> {
        self.variant
    }

    /// The identifier of the variant it belongs to, none for an article without variants.
    pub fn variant_id(&self) -> Option<VariantId> {
        self.variant.map(|variant| variant.id)
    }

    /// Whether it is the preferred offer of its variant: never without one.
    pub fn is_preferred_in_variant(&self) -> bool {
        self.variant.is_some_and(|variant| variant.is_preferred)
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
    /// `offer_is_preferred`: the offer is the preferred one of an article, or of a variant, that
    /// has others.
    OfferIsPreferred,
}

/// Why an offer is refused a move to another article.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OfferMoveOutcome {
    /// `not_an_offer_of_the_article`: the offer is not one of the offers of the article it leaves.
    NotAnOfferOfTheArticle,
    /// `same_article`: the offer is on the article it is moved to already.
    SameArticle,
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
}

/// Why an offer added to an article is refused the variant it names, or names none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OfferVariantOutcome {
    /// `variant_required`: the article has variants, and the offer names none of them.
    VariantRequired,
    /// `unknown_variant`: the variant is not one of the variants of the article, which may have
    /// none.
    UnknownVariant,
}

/// Why a change of the variants of an article is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VariantsOutcome {
    /// `variant_name_already_used`: another variant of the article has the name, whatever the
    /// case of its letters.
    NameAlreadyUsed,
    /// `article_has_variants`: the article has variants already, which a variant is added to.
    ArticleHasVariants,
    /// `article_without_variants`: the article has no variants yet, whose first ones are created
    /// with its offers.
    ArticleWithoutVariants,
    /// `unknown_variant`: the variant is not one of the variants of the article.
    UnknownVariant,
    /// `variant_without_offer`: the variant has no offer, so no preferred offer to give the
    /// article.
    VariantWithoutOffer,
    /// `variant_has_offers`: the variant holds offers, which are deleted first.
    VariantHasOffers,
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
    /// preferred, of its article or of its variant, comes before the one that becomes it, so that
    /// the article and each variant have one preferred offer at most after each write.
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

/// An offer moved to another article: the offer as it is kept there, and what is written of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferMoving {
    pub offer: Offer,
    pub to_write: OffersToWrite,
}

/// The fields of a merge of two articles, those a refusal of it names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArticleMergeField {
    /// The article kept, which the other is merged into.
    KeptArticleId,
    /// The article merged into the one kept, then deleted.
    MergedArticleId,
    /// The offer chosen as the preferred offer of the article kept.
    PreferredOfferId,
}

/// Why the offers of an article are refused a merge into another article.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArticleMergeOutcome {
    /// `same_article`: the article is merged into itself.
    SameArticle,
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
}

/// The offers of an article merged into another: the offers moved as they are kept there, the
/// preferred offer of the article kept once merged, and what is written of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticleMerging {
    /// The offers of the article merged as they are kept on the article kept, in the order of
    /// their identifiers.
    pub offers_moved: Vec<Offer>,
    /// The preferred offer of the article kept once merged: none when neither article has offers.
    pub preferred_offer: Option<Offer>,
    pub to_write: OffersToWrite,
}

/// A variant to keep in the place of the one it was, with the fields whose value differs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VariantReplacement {
    pub before: Variant,
    pub after: Variant,
    pub changed_fields: Vec<VariantField>,
}

/// What is written of the variants of an article and of its offers once a change of its variants
/// is decided: the variants added first, then the offers, then the variants removed, so that an
/// offer never names a variant that is not kept.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VariantsToWrite {
    pub to_add: Vec<Variant>,
    pub to_replace: Vec<VariantReplacement>,
    pub offers: OffersToWrite,
    pub to_remove: Vec<Variant>,
}

const NOT_AN_OFFER_OF_THE_ARTICLE: &str = "the offer is not one of the offers of the article";

fn preference_replaced(before: &Offer, is_preferred: bool) -> OfferReplacement {
    OfferReplacement {
        before: before.clone(),
        after: before.with_preference(is_preferred),
        changed_fields: vec![OfferField::IsPreferred],
    }
}

/// The offer as it is preferred in its article and in its variant, with the fields that differ.
fn preferences_replaced(
    before: &Offer,
    is_preferred: bool,
    is_preferred_in_variant: bool,
) -> OfferReplacement {
    let after = Offer {
        is_preferred,
        variant: before.variant.map(|variant| OfferVariant {
            is_preferred: is_preferred_in_variant,
            ..variant
        }),
        ..before.clone()
    };
    let changed_fields = [
        (before.is_preferred != after.is_preferred).then_some(OfferField::IsPreferred),
        (before.is_preferred_in_variant() != after.is_preferred_in_variant())
            .then_some(OfferField::IsPreferredInVariant),
    ]
    .into_iter()
    .flatten()
    .collect();
    OfferReplacement {
        before: before.clone(),
        after,
        changed_fields,
    }
}

fn refused<O>(outcome: O, message: impl Into<String>) -> Refusal<O> {
    Refusal {
        outcome,
        message: message.into(),
    }
}

fn unknown_variant(id: VariantId) -> Refusal<VariantsOutcome> {
    refused(
        VariantsOutcome::UnknownVariant,
        format!("the article has no variant with the identifier {id}"),
    )
}

fn name_already_used(name: &Variant) -> Refusal<VariantsOutcome> {
    refused(
        VariantsOutcome::NameAlreadyUsed,
        format!(
            "the name is already used by the variant \"{}\" of the article",
            name.name().value()
        ),
    )
}

/// The offers of one article and its variants, and the one place of the rules of its preferred
/// offers: an article with offers has exactly one, the first offer added is it, choosing another
/// makes that one the only preferred offer, and the preferred offer is not removed while the
/// article has others. An article with variants has every offer in one of them, each variant with
/// offers has exactly one preferred offer of its own under the same rules, and the preferred offer
/// of the article is the preferred offer of one variant, the variant for the article. Each change
/// answers its refusal, or what is to be written of it; it writes nothing itself and is never
/// changed: what reads the offers and the variants of the article, under the lock that keeps them
/// from another change, writes what is answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticleOffers {
    offers: Vec<Offer>,
    variants: Vec<Variant>,
}

impl ArticleOffers {
    /// The offers of one article: every offer it has, in any order, read without its variants,
    /// for a change that does not decide which offer is preferred.
    pub fn of(offers: Vec<Offer>) -> Self {
        Self {
            offers,
            variants: Vec::new(),
        }
    }

    /// The offers of one article and its variants, every one of each, in any order.
    pub fn with_variants(offers: Vec<Offer>, variants: Vec<Variant>) -> Self {
        Self { offers, variants }
    }

    /// The offer of the article that has the identifier.
    pub fn find(&self, offer_id: OfferId) -> Option<&Offer> {
        self.offers.iter().find(|offer| offer.id == offer_id)
    }

    /// The variant of the article that has the identifier.
    pub fn find_variant(&self, variant_id: VariantId) -> Option<&Variant> {
        self.variants
            .iter()
            .find(|variant| variant.id() == variant_id)
    }

    /// The refusal of offers that no longer follow the variants of their article, as an offer
    /// added would be refused (`add`): one of an article with variants that belongs to none of
    /// them, or one that belongs to a variant the article does not have. What a write undone
    /// leaves is read so (CPT-16.1).
    pub fn refusal_of_their_variants(&self) -> Option<Refusal<OfferVariantOutcome>> {
        self.offers.iter().find_map(|offer| {
            match (offer.variant_id(), self.variants.is_empty()) {
                (None, false) => Some(refused(
                    OfferVariantOutcome::VariantRequired,
                    format!(
                        "the article has variants: the offer {} would belong to none of them",
                        offer.id
                    ),
                )),
                (Some(id), _) if self.find_variant(id).is_none() => Some(refused(
                    OfferVariantOutcome::UnknownVariant,
                    format!(
                        "the offer {} would belong to the variant {id}, which the article does not have",
                        offer.id
                    ),
                )),
                _ => None,
            }
        })
    }

    /// The variant for the article: the one its preferred offer belongs to, none without variants
    /// or without offers.
    pub fn variant_for_article(&self) -> Option<VariantId> {
        let preferred = self.offers.iter().find(|offer| offer.is_preferred);
        preferred.and_then(Offer::variant_id)
    }

    fn offers_of_variant(&self, variant_id: VariantId) -> impl Iterator<Item = &Offer> {
        self.offers
            .iter()
            .filter(move |offer| offer.variant_id() == Some(variant_id))
    }

    /// Adds an offer to the article: the first is its preferred offer, a later one is not, and the
    /// first of a variant is the preferred offer of that variant, whatever the offer was defined
    /// as. An article with variants takes an offer of one of them alone, one without variants an
    /// offer of none. Answers the offer as it is added, the one to write.
    pub fn add(&self, offer: &Offer) -> Result<OfferAdding, Refusal<OfferVariantOutcome>> {
        let variant = match (offer.variant_id(), self.variants.is_empty()) {
            (None, true) => None,
            (None, false) => {
                return Err(refused(
                    OfferVariantOutcome::VariantRequired,
                    "the article has variants: an offer of it belongs to one of them",
                ));
            }
            (Some(id), _) if self.find_variant(id).is_none() => {
                return Err(refused(
                    OfferVariantOutcome::UnknownVariant,
                    format!("the article has no variant with the identifier {id}"),
                ));
            }
            (Some(id), _) => Some(OfferVariant {
                id,
                is_preferred: self.offers_of_variant(id).next().is_none(),
            }),
        };
        let added = Offer {
            is_preferred: self.offers.is_empty(),
            variant,
            ..offer.clone()
        };
        Ok(OfferAdding {
            to_write: OffersToWrite {
                to_add: vec![added.clone()],
                ..OffersToWrite::default()
            },
            offer: added,
        })
    }

    /// Chooses an offer of the article as its preferred offer: the one that was stops being it,
    /// then the chosen one is. An offer of a variant becomes the preferred offer of its variant,
    /// and of the article only when its variant is the variant for the article. Choosing the
    /// preferred offer changes nothing.
    pub fn choose(&self, offer_id: OfferId) -> Result<OffersToWrite, Refusal<OfferChoiceOutcome>> {
        let chosen = self.find(offer_id).ok_or_else(|| {
            refused(
                OfferChoiceOutcome::NotAnOfferOfTheArticle,
                NOT_AN_OFFER_OF_THE_ARTICLE,
            )
        })?;
        let Some(variant_id) = chosen.variant_id() else {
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
            return Ok(OffersToWrite {
                to_replace,
                ..OffersToWrite::default()
            });
        };
        if chosen.is_preferred_in_variant() {
            return Ok(OffersToWrite::default());
        }
        let for_the_article = self.variant_for_article() == Some(variant_id);
        let to_replace = self
            .offers_of_variant(variant_id)
            .filter(|offer| offer.is_preferred_in_variant())
            .map(|earlier| preferences_replaced(earlier, false, false))
            .chain([preferences_replaced(chosen, for_the_article, true)])
            .collect();
        Ok(OffersToWrite {
            to_replace,
            ..OffersToWrite::default()
        })
    }

    /// Whether the offer, once chosen (`choose`), is the preferred offer of the article: what
    /// making it preferred would change is costed on its article too, or on its variant alone.
    pub fn is_of_the_article_once_chosen(
        &self,
        offer_id: OfferId,
    ) -> Result<bool, Refusal<OfferChoiceOutcome>> {
        let to_write = self.choose(offer_id)?;
        let chosen = to_write
            .to_replace
            .iter()
            .map(|replaced| &replaced.after)
            .chain(self.find(offer_id))
            .find(|offer| offer.id == offer_id);
        Ok(chosen.is_some_and(|offer| offer.is_preferred))
    }

    /// Makes a variant the variant for the article: the preferred offer of the variant becomes the
    /// preferred offer of the article, the one that was stays the preferred offer of its own
    /// variant. Refused for a variant without offer. Choosing the variant for the article changes
    /// nothing.
    pub fn choose_variant(
        &self,
        variant_id: VariantId,
    ) -> Result<OffersToWrite, Refusal<VariantsOutcome>> {
        self.find_variant(variant_id)
            .ok_or_else(|| unknown_variant(variant_id))?;
        let Some(chosen) = self
            .offers_of_variant(variant_id)
            .find(|offer| offer.is_preferred_in_variant())
        else {
            return Err(refused(
                VariantsOutcome::VariantWithoutOffer,
                "the variant has no offer: an offer is added to it first",
            ));
        };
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

    /// Removes an offer of the article, unless it is the preferred one and the article has others,
    /// or the preferred one of its variant and the variant has others: another is chosen first.
    /// The only offer of an article, or of a variant, is removed.
    pub fn remove(
        &self,
        offer_id: OfferId,
    ) -> Result<OffersToWrite, Refusal<ArticleOffersOutcome>> {
        let removed = self.find(offer_id).ok_or_else(|| {
            refused(
                ArticleOffersOutcome::NotAnOfferOfTheArticle,
                NOT_AN_OFFER_OF_THE_ARTICLE,
            )
        })?;
        if removed.is_preferred && self.offers.len() > 1 {
            return Err(refused(
                ArticleOffersOutcome::OfferIsPreferred,
                "the offer is the preferred one of an article that has other offers: choose another offer of the article as the preferred one first",
            ));
        }
        if let Some(variant_id) = removed.variant_id()
            && removed.is_preferred_in_variant()
            && self.offers_of_variant(variant_id).count() > 1
        {
            return Err(refused(
                ArticleOffersOutcome::OfferIsPreferred,
                "the offer is the preferred one of a variant that has other offers: choose another offer of the variant as its preferred one first",
            ));
        }
        Ok(OffersToWrite {
            to_remove: vec![removed.clone()],
            ..OffersToWrite::default()
        })
    }

    /// Moves an offer of the article, its identifier kept, to another article whose offers and
    /// variants are given: there it is the preferred offer when that article has none, and the
    /// preferred offer of its variant when that variant has none, as an offer added is. Refused
    /// for the article it is on, for the preferred offer of an article or of a variant that has
    /// other offers, which would be left without one, for a variant that is not one of the other
    /// article or none named when it has variants, and for a pack that does not convert to the
    /// unit of the other article, as its variant converts when it has one; in that order. Answers
    /// the offer as it is kept there, one replacement whose fields are its article and those of
    /// its preferences that change.
    pub fn move_offer(
        &self,
        offer_id: OfferId,
        to: &Article,
        there: &ArticleOffers,
        variant_id: Option<VariantId>,
    ) -> Result<OfferMoving, Refusal<OfferMoveOutcome>> {
        let moved = self.find(offer_id).ok_or_else(|| {
            refused(
                OfferMoveOutcome::NotAnOfferOfTheArticle,
                NOT_AN_OFFER_OF_THE_ARTICLE,
            )
        })?;
        if moved.article_id == to.id() {
            return Err(refused(
                OfferMoveOutcome::SameArticle,
                "the offer is on that article already: choose another article",
            ));
        }
        self.remove(offer_id).map_err(|refusal| Refusal {
            outcome: OfferMoveOutcome::PreferredOfferWithOthers,
            message: refusal.message,
        })?;
        let sent = Offer {
            article_id: to.id(),
            variant: variant_id.map(|id| OfferVariant {
                id,
                is_preferred: false,
            }),
            ..moved.clone()
        };
        let after = there
            .add(&sent)
            .map_err(|refusal| Refusal {
                outcome: match refusal.outcome {
                    OfferVariantOutcome::VariantRequired => OfferMoveOutcome::VariantRequired,
                    OfferVariantOutcome::UnknownVariant => OfferMoveOutcome::UnknownVariant,
                },
                message: refusal.message,
            })?
            .offer;
        let converting = match after.variant_id().and_then(|id| there.find_variant(id)) {
            Some(variant) => to.as_its_variant(variant),
            None => to.clone(),
        };
        if let Err(PackDoesNotConvert { from, to }) =
            pack_in_the_unit_of(&converting, after.pack.size())
        {
            return Err(refused(
                OfferMoveOutcome::PackDoesNotConvert { from, to },
                format!(
                    "the pack of the offer does not convert to the unit of the article: the conversion from {from} to {to} is missing"
                ),
            ));
        }
        let changed_fields = [
            Some(OfferField::ArticleId),
            (moved.is_preferred != after.is_preferred).then_some(OfferField::IsPreferred),
            (moved.variant_id() != after.variant_id()).then_some(OfferField::VariantId),
            (moved.is_preferred_in_variant() != after.is_preferred_in_variant())
                .then_some(OfferField::IsPreferredInVariant),
        ]
        .into_iter()
        .flatten()
        .collect();
        Ok(OfferMoving {
            to_write: OffersToWrite {
                to_replace: vec![OfferReplacement {
                    before: moved.clone(),
                    after: after.clone(),
                    changed_fields,
                }],
                ..OffersToWrite::default()
            },
            offer: after,
        })
    }

    /// Merges the article whose offers these are into another article, whose offers and variants
    /// are given: each offer moves there, its identifier kept, as an offer moved is
    /// (`move_offer`), and the offer chosen among the offers of both becomes the preferred offer of
    /// the article kept; none chosen, that article keeps its preferred offer, or takes the one of
    /// the article merged when it has none. Refused for one article given twice, for two articles
    /// of different types, for an article with variants, either of them, for an offer chosen that
    /// is an offer of neither, and for an offer whose pack does not convert to the unit of the
    /// article kept; in that order. What is written is the offer of the article kept that stops
    /// being its preferred one first, then the one of it that becomes it, then each offer moved,
    /// the one that becomes preferred last, so that the article kept has one preferred offer at
    /// most after each write; each a replacement whose fields are its article, for an offer moved,
    /// and its preference when it changes.
    pub fn merge_into(
        &self,
        merged: &Article,
        kept: &Article,
        there: &ArticleOffers,
        preferred_offer_id: Option<OfferId>,
    ) -> Result<ArticleMerging, Refusal<ArticleMergeOutcome>> {
        if merged.id() == kept.id() {
            return Err(refused(
                ArticleMergeOutcome::SameArticle,
                "an article is not merged into itself: choose another article to keep",
            ));
        }
        if merged.article_type() != kept.article_type() {
            return Err(refused(
                ArticleMergeOutcome::ArticlesOfDifferentTypes,
                "the two articles are not of one type: an article is merged into an article of its type",
            ));
        }
        let of_each = [
            (self, merged, ArticleMergeField::MergedArticleId),
            (there, kept, ArticleMergeField::KeptArticleId),
        ];
        if let Some((_, article, field)) = of_each
            .iter()
            .find(|(offers, _, _)| !offers.variants.is_empty())
        {
            return Err(refused(
                ArticleMergeOutcome::ArticleWithVariants { field: *field },
                format!(
                    "the article \"{}\" has variants: an article that has variants is not merged",
                    article.name().value()
                ),
            ));
        }
        let chosen = match preferred_offer_id {
            Some(id) if self.find(id).or_else(|| there.find(id)).is_none() => {
                return Err(refused(
                    ArticleMergeOutcome::UnknownOffer,
                    format!("neither article has an offer with the identifier {id}"),
                ));
            }
            Some(id) => Some(id),
            None => there
                .preferred()
                .or_else(|| self.preferred())
                .map(Offer::id),
        };
        let is_chosen = |offer: &Offer| Some(offer.id) == chosen;
        let mut moving: Vec<&Offer> = self.offers.iter().collect();
        moving.sort_by_key(|offer| Uuid::from(offer.id));
        for offer in &moving {
            if let Err(PackDoesNotConvert { from, to }) =
                pack_in_the_unit_of(kept, offer.pack.size())
            {
                return Err(refused(
                    ArticleMergeOutcome::PackDoesNotConvert {
                        offer_id: offer.id,
                        from,
                        to,
                    },
                    format!(
                        "the pack of the offer {} does not convert to the unit of the article kept: the conversion from {from} to {to} is missing",
                        offer.id
                    ),
                ));
            }
        }
        let offers_moved: Vec<Offer> = moving
            .iter()
            .map(|offer| Offer {
                article_id: kept.id(),
                is_preferred: is_chosen(offer),
                ..(*offer).clone()
            })
            .collect();
        let demoted = there
            .offers
            .iter()
            .filter(|offer| offer.is_preferred && !is_chosen(offer))
            .map(|offer| preference_replaced(offer, false));
        let promoted = there
            .offers
            .iter()
            .filter(|offer| !offer.is_preferred && is_chosen(offer))
            .map(|offer| preference_replaced(offer, true));
        let mut moved: Vec<OfferReplacement> = moving
            .iter()
            .zip(&offers_moved)
            .map(|(before, after)| OfferReplacement {
                before: (*before).clone(),
                after: after.clone(),
                changed_fields: [
                    Some(OfferField::ArticleId),
                    (before.is_preferred != after.is_preferred).then_some(OfferField::IsPreferred),
                ]
                .into_iter()
                .flatten()
                .collect(),
            })
            .collect();
        moved.sort_by_key(|replacement| replacement.after.is_preferred);
        let preferred_offer = offers_moved
            .iter()
            .chain(&there.offers)
            .find(|offer| is_chosen(offer))
            .map(|offer| offer.with_preference(true));
        Ok(ArticleMerging {
            to_write: OffersToWrite {
                to_replace: demoted.chain(promoted).chain(moved).collect(),
                ..OffersToWrite::default()
            },
            offers_moved,
            preferred_offer,
        })
    }

    /// The offers of the articles a move or a merge wrote, taken back as they were before it, the
    /// write undone (CPT-16.18): `articles` holds each article an offer of `back` leaves or goes
    /// back to, with its offers and its variants as they are now, and `back` each offer as it was
    /// before the write, its article, its preferences and its variant. Every other offer of those
    /// articles stays as it is. Refused, in that order: for an offer of `back` that none of the
    /// articles has now, or that goes back to an article not given (`not_an_offer_of_the_article`);
    /// for an article, or a variant, that would hold offers without exactly one preferred offer of
    /// its own (`preferred_offer_with_others`), which a move never leaves; for offers that would
    /// not follow the variants of their article (`variant_required`, `unknown_variant`); for an
    /// offer whose pack would not convert to the unit of the article it goes back to
    /// (`pack_does_not_convert`). What is written is the offers that stop being preferred on their
    /// article first, then those that change article, then those that become preferred, so that
    /// each article and each variant has one preferred offer at most after each write; each a
    /// replacement whose fields are those that differ.
    pub fn taken_back(
        articles: &[(Article, ArticleOffers)],
        back: &[Offer],
    ) -> Result<OffersToWrite, Refusal<OfferMoveOutcome>> {
        let mut replacements: Vec<OfferReplacement> = Vec::new();
        for was in back {
            let now = articles.iter().find_map(|(_, offers)| offers.find(was.id));
            let goes_to_one = articles
                .iter()
                .any(|(article, _)| article.id() == was.article_id);
            let (Some(now), true) = (now, goes_to_one) else {
                return Err(refused(
                    OfferMoveOutcome::NotAnOfferOfTheArticle,
                    format!(
                        "the offer {} is not one of the offers of the articles it was moved between",
                        was.id
                    ),
                ));
            };
            let changed_fields: Vec<OfferField> = [
                (now.article_id != was.article_id).then_some(OfferField::ArticleId),
                (now.is_preferred != was.is_preferred).then_some(OfferField::IsPreferred),
                (now.variant_id() != was.variant_id()).then_some(OfferField::VariantId),
                (now.is_preferred_in_variant() != was.is_preferred_in_variant())
                    .then_some(OfferField::IsPreferredInVariant),
            ]
            .into_iter()
            .flatten()
            .collect();
            if !changed_fields.is_empty() {
                replacements.push(OfferReplacement {
                    before: now.clone(),
                    after: was.clone(),
                    changed_fields,
                });
            }
        }
        for (article, offers) in articles {
            let staying = offers
                .offers
                .iter()
                .filter(|offer| !back.iter().any(|was| was.id == offer.id));
            let coming = back.iter().filter(|was| was.article_id == article.id());
            let once_taken = ArticleOffers::with_variants(
                staying.chain(coming.clone()).cloned().collect(),
                offers.variants.clone(),
            );
            once_taken.refusal_of_their_preferences()?;
            if let Some(refusal) = once_taken.refusal_of_their_variants() {
                let outcome = match refusal.outcome {
                    OfferVariantOutcome::VariantRequired => OfferMoveOutcome::VariantRequired,
                    OfferVariantOutcome::UnknownVariant => OfferMoveOutcome::UnknownVariant,
                };
                return Err(refused(outcome, refusal.message));
            }
            for was in coming {
                let variant = was.variant_id().and_then(|id| once_taken.find_variant(id));
                let converting = match variant {
                    Some(variant) => article.as_its_variant(variant),
                    None => article.clone(),
                };
                if let Err(PackDoesNotConvert { from, to }) =
                    pack_in_the_unit_of(&converting, was.pack.size())
                {
                    return Err(refused(
                        OfferMoveOutcome::PackDoesNotConvert { from, to },
                        format!(
                            "the pack of the offer {} does not convert to the unit of the article it goes back to: the conversion from {from} to {to} is missing",
                            was.id
                        ),
                    ));
                }
            }
        }
        let stops_being_preferred = |replaced: &OfferReplacement| {
            let (before, after) = (&replaced.before, &replaced.after);
            before.article_id == after.article_id
                && ((before.is_preferred && !after.is_preferred)
                    || (before.is_preferred_in_variant() && !after.is_preferred_in_variant()))
        };
        let (stopping, others): (Vec<_>, Vec<_>) =
            replacements.into_iter().partition(stops_being_preferred);
        let (mut moving, becoming): (Vec<_>, Vec<_>) = others
            .into_iter()
            .partition(|replaced| replaced.before.article_id != replaced.after.article_id);
        moving.sort_by_key(|replaced| replaced.after.is_preferred);
        Ok(OffersToWrite {
            to_replace: stopping.into_iter().chain(moving).chain(becoming).collect(),
            ..OffersToWrite::default()
        })
    }

    /// The refusal of offers whose preferences do not hold: an article with offers has exactly one
    /// preferred offer, each variant with offers exactly one of its own, and the preferred offer of
    /// the article is the preferred offer of its variant.
    fn refusal_of_their_preferences(&self) -> Result<(), Refusal<OfferMoveOutcome>> {
        let preferences = |of: &str, preferred: usize| {
            let message = if preferred == 0 {
                format!(
                    "the {of} would hold offers and no preferred one: its offers changed since, choose its preferred offer first"
                )
            } else {
                format!(
                    "the {of} would hold {preferred} preferred offers: its offers changed since, choose its preferred offer first"
                )
            };
            refused(OfferMoveOutcome::PreferredOfferWithOthers, message)
        };
        let preferred = self
            .offers
            .iter()
            .filter(|offer| offer.is_preferred)
            .count();
        if !self.offers.is_empty() && preferred != 1 {
            return Err(preferences("article", preferred));
        }
        for variant in &self.variants {
            let of_the_variant: Vec<&Offer> = self.offers_of_variant(variant.id()).collect();
            let preferred = of_the_variant
                .iter()
                .filter(|offer| offer.is_preferred_in_variant())
                .count();
            if !of_the_variant.is_empty() && preferred != 1 {
                return Err(preferences("variant", preferred));
            }
        }
        let of_the_article = self.offers.iter().find(|offer| offer.is_preferred);
        if of_the_article
            .is_some_and(|offer| offer.variant_id().is_some() && !offer.is_preferred_in_variant())
        {
            return Err(refused(
                OfferMoveOutcome::PreferredOfferWithOthers,
                "the preferred offer of the article would not be the preferred offer of its variant: its offers changed since, choose its preferred offer first",
            ));
        }
        Ok(())
    }

    /// The preferred offer of the article, none without offers.
    fn preferred(&self) -> Option<&Offer> {
        self.offers.iter().find(|offer| offer.is_preferred)
    }

    /// The first variants of an article that has none: the first takes every offer of the article,
    /// its preferred offer the preferred offer of the variant, which becomes the variant for the
    /// article, and the second has no offer yet. Refused for an article that has variants, and
    /// for two variants of one name.
    pub fn create_variants(
        &self,
        first: &Variant,
        second: &Variant,
    ) -> Result<VariantsToWrite, Refusal<VariantsOutcome>> {
        if !self.variants.is_empty() {
            return Err(refused(
                VariantsOutcome::ArticleHasVariants,
                "the article has variants already: a variant is added to them",
            ));
        }
        if first.name().is_same_as(second.name()) {
            return Err(name_already_used(first));
        }
        Ok(self.offers_into_the_first(first, &[first, second]))
    }

    /// The first variant of an article that has none, alone: every offer it has goes into it, its
    /// preferred offer the preferred offer of the variant, which becomes the variant for the
    /// article; the first variant of an article created by the recording of an invoice, before its
    /// first offer (CPT-20 of the acceptance of 0.3.0-rc.2). Refused for an article that has
    /// variants.
    pub fn first_variant(
        &self,
        first: &Variant,
    ) -> Result<VariantsToWrite, Refusal<VariantsOutcome>> {
        if !self.variants.is_empty() {
            return Err(refused(
                VariantsOutcome::ArticleHasVariants,
                "the article has variants already: a variant is added to them",
            ));
        }
        Ok(self.offers_into_the_first(first, &[first]))
    }

    /// The variants added to an article without variants, every offer it has going into the first.
    fn offers_into_the_first(&self, first: &Variant, added: &[&Variant]) -> VariantsToWrite {
        let to_replace = self
            .offers
            .iter()
            .map(|offer| {
                let after = Offer {
                    variant: Some(OfferVariant {
                        id: first.id(),
                        is_preferred: offer.is_preferred,
                    }),
                    ..offer.clone()
                };
                let changed_fields = if offer.is_preferred {
                    OfferField::OF_A_VARIANT.to_vec()
                } else {
                    vec![OfferField::VariantId]
                };
                OfferReplacement {
                    before: offer.clone(),
                    after,
                    changed_fields,
                }
            })
            .collect();
        VariantsToWrite {
            to_add: added.iter().map(|variant| (*variant).clone()).collect(),
            offers: OffersToWrite {
                to_replace,
                ..OffersToWrite::default()
            },
            ..VariantsToWrite::default()
        }
    }

    /// Adds a variant to an article that has variants, without offer yet. Refused for an article
    /// without variants, whose first ones take its offers, and for a name another variant has.
    pub fn add_variant(
        &self,
        added: &Variant,
    ) -> Result<VariantsToWrite, Refusal<VariantsOutcome>> {
        if self.variants.is_empty() {
            return Err(refused(
                VariantsOutcome::ArticleWithoutVariants,
                "the article has no variants yet: its first ones are created with its offers",
            ));
        }
        if let Some(named) = self.named_alike(added) {
            return Err(name_already_used(named));
        }
        Ok(VariantsToWrite {
            to_add: vec![added.clone()],
            ..VariantsToWrite::default()
        })
    }

    /// Keeps a variant as a change made it, unless another variant of the article has its name.
    /// A change that changes nothing writes nothing.
    pub fn change_variant(
        &self,
        before: &Variant,
        changing: VariantChanging,
    ) -> Result<VariantsToWrite, Refusal<VariantsOutcome>> {
        if changing.changed_fields.is_empty() {
            return Ok(VariantsToWrite::default());
        }
        if let Some(named) = self.named_alike(&changing.variant) {
            return Err(name_already_used(named));
        }
        Ok(VariantsToWrite {
            to_replace: vec![VariantReplacement {
                before: before.clone(),
                after: changing.variant,
                changed_fields: changing.changed_fields,
            }],
            ..VariantsToWrite::default()
        })
    }

    /// Removes a variant without offer. The last variants of an article stay variants.
    pub fn remove_variant(
        &self,
        variant_id: VariantId,
    ) -> Result<VariantsToWrite, Refusal<VariantsOutcome>> {
        let removed = self
            .find_variant(variant_id)
            .ok_or_else(|| unknown_variant(variant_id))?;
        if self.offers_of_variant(variant_id).next().is_some() {
            return Err(refused(
                VariantsOutcome::VariantHasOffers,
                "the variant has offers: they are deleted first",
            ));
        }
        Ok(VariantsToWrite {
            to_remove: vec![removed.clone()],
            ..VariantsToWrite::default()
        })
    }

    /// Another variant of the article named as this one, whatever the case of its letters.
    fn named_alike(&self, variant: &Variant) -> Option<&Variant> {
        self.variants
            .iter()
            .find(|other| other.id() != variant.id() && other.name().is_same_as(variant.name()))
    }
}
