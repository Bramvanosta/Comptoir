//! What a line of an invoice is linked to before its recording: an offer of the invoice's
//! supplier, an article of the station without an offer of that supplier, which gains one in the
//! line's pack at the recording, an article to create with its first offer, or nothing, the line
//! left or still to link (CPT-29.3; decisions.md, "The choices of the tickets of M5", 4 and 8). The
//! core proposes the link when the invoice is read and when its supplier is chosen, the person
//! changes it; nothing of the purchases is written before the recording.

use std::fmt;

use comptoir_kernel::{Name, Unit};
use uuid::Uuid;

use super::article::{Article, ArticleId, ArticleType};
use super::invoice::InvoiceLine;
use super::invoice_line_price::{line_pack_for, line_packs_in_one};
use super::offer::{Offer, OfferId};
use super::pack::Pack;
use super::supplier::SupplierId;
use super::variant::{Variant, VariantId};

/// How a line came to be linked to its offer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LinkedBy {
    /// By the label of a line of its supplier confirmed by an invoice recorded.
    Label,
    /// By the article the reading proposed, and its offer at the supplier whose pack the line's
    /// converts to.
    ArticleProposed,
    /// By the person.
    Person,
}

impl LinkedBy {
    /// Its word on the wire and in a store.
    pub fn word(self) -> &'static str {
        match self {
            Self::Label => "label",
            Self::ArticleProposed => "article_proposed",
            Self::Person => "person",
        }
    }
}

/// Why a line is left: counted in the invoice's totals, written nowhere else.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LeftBy {
    /// Its label was left on an invoice of its supplier recorded, such as a delivery charge.
    Label,
    /// Its amount is below zero, a discount (decisions.md, "The choices of the tickets of M5", 8).
    Discount,
    /// The person left it.
    Person,
}

impl LeftBy {
    /// Its word on the wire and in a store.
    pub fn word(self) -> &'static str {
        match self {
            Self::Label => "label",
            Self::Discount => "discount",
            Self::Person => "person",
        }
    }
}

/// An article to create at the recording of the invoice, with its first offer at the invoice's
/// supplier in the pack of the line: its name, which no article has, its type, its unit, that
/// pack, the container and the size the person gives, and the note of that offer. Two lines may
/// create one name, of one type and one unit, each in its own pack: the first in the order of the
/// invoice creates the article, the next ones give it another offer (decisions.md, "The article a
/// line proposes").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticleToCreate {
    pub name: Name,
    pub article_type: ArticleType,
    /// The unit it is dosed in.
    pub unit: Unit,
    /// The variant its offer belongs to, which the recording creates with the article, or adds to
    /// the article an earlier line created, none for an article without variants (CPT-20 of the
    /// acceptance of 0.3.0-rc.2).
    pub variant: Option<Name>,
    /// The pack of its offer.
    pub pack: Pack,
    /// The brand, the range and the label of its offer, each one line of 60 characters at most.
    pub brand: Option<String>,
    pub range: Option<String>,
    pub label: Option<String>,
    /// The note of its offer, one line of 120 characters at most: `Réf. 12345`.
    pub note: Option<String>,
}

/// The variant of an article of the station the offer a line gives it belongs to (CPT-20 of the
/// acceptance of 0.3.0-rc.2): one it has, or one the recording adds to it, of that name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VariantOfALine {
    /// A variant the article has.
    Existing(VariantId),
    /// A variant to add at the recording; one of that name the article has by then is taken. An
    /// article without variants nor offers gets it as its first variant.
    New(Name),
    /// The first variants of an article without variants that has offers: every offer it has goes
    /// into the first, the line's offer into the second, as "Des variantes pour la farine" makes
    /// them (`create_variants`).
    FirstVariants {
        of_its_offers: Name,
        of_the_line: Name,
    },
}

impl VariantOfALine {
    /// The name of the variant the line's offer goes into, none for one the article has.
    pub fn new_name(&self) -> Option<&Name> {
        match self {
            Self::Existing(_) => None,
            Self::New(name)
            | Self::FirstVariants {
                of_the_line: name, ..
            } => Some(name),
        }
    }
}

/// What a line of an invoice not recorded is linked to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InvoiceLineLink {
    /// Nothing yet: the person links it, creates its article or leaves it before the recording
    /// (`lines_to_link`, CPT-29.4).
    ToLink,
    /// An offer of the invoice's supplier.
    Offer { offer_id: OfferId, by: LinkedBy },
    /// An article of the station without an offer of the invoice's supplier, which gains one in
    /// the line's pack at the recording, not preferred unless the article had none
    /// (decisions.md, "The choices of the tickets of M5", 4), in the variant given, which an
    /// article with variants asks (CPT-20 of the acceptance of 0.3.0-rc.2).
    Article {
        article_id: ArticleId,
        pack: Pack,
        variant: Option<VariantOfALine>,
    },
    /// An article to create at the recording, with its first offer.
    ToCreate(ArticleToCreate),
    /// No article: counted in the invoice's totals alone.
    Left { by: LeftBy },
}

impl InvoiceLineLink {
    /// Its word on the wire and in a store.
    pub fn word(&self) -> &'static str {
        match self {
            Self::ToLink => "to_link",
            Self::Offer { .. } => "offer",
            Self::Article { .. } => "article",
            Self::ToCreate(_) => "to_create",
            Self::Left { .. } => "left",
        }
    }

    /// Whether the line is still to link.
    pub fn is_to_link(&self) -> bool {
        matches!(self, Self::ToLink)
    }

    /// The offer the line is linked to, if it is.
    pub fn offer_id(&self) -> Option<OfferId> {
        match self {
            Self::Offer { offer_id, .. } => Some(*offer_id),
            _ => None,
        }
    }
}

/// What a label confirmed links the same line of its supplier's next invoice to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LabelLink {
    /// The offer its line was linked to.
    Offer(OfferId),
    /// Nothing: its line was left.
    Left,
}

/// The identifier of a label confirmed, made by the core (UUID v7) when a recording first confirms
/// it, and kept when a later recording confirms it again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LabelConfirmedId(Uuid);

impl From<Uuid> for LabelConfirmedId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<LabelConfirmedId> for Uuid {
    fn from(id: LabelConfirmedId) -> Self {
        id.0
    }
}

impl fmt::Display for LabelConfirmedId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// The label of a line of a supplier, as printed, confirmed by an invoice recorded, and what it
/// links (glossary, "Label as printed"). A supplier has one per label: the latest recording
/// replaces what it links, under the same identifier (CPT-29.4).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LabelConfirmed {
    pub id: LabelConfirmedId,
    pub supplier_id: SupplierId,
    /// As printed: `BEURRE DX 82% PLQ 1KG`.
    pub label: String,
    pub link: LabelLink,
}

/// The article the reading proposed for a line, found among the station's by its name, with every
/// offer it has, of any supplier, and its variants.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ArticleFound {
    pub article: Article,
    pub offers: Vec<Offer>,
    pub variants: Vec<Variant>,
}

/// The variant of the article of a name, whatever the case of its letters.
pub(crate) fn variant_named<'variants>(
    variants: &'variants [Variant],
    name: &Name,
) -> Option<&'variants Variant> {
    variants
        .iter()
        .find(|variant| variant.name().is_same_as(name))
}

/// The offers of the article a line may be linked to by the variant its reading proposed (CPT-20
/// of the acceptance of 0.3.0-rc.2): every offer without a variant proposed; those of the variant
/// of that name when the article has it; none when it has no variant of that name, the line then
/// creating it, nor when it has no variants at all, the person then choosing whether it takes some.
pub(crate) fn offers_of_the_variant_proposed(
    found: &ArticleFound,
    variant: Option<&Name>,
) -> Vec<Offer> {
    let Some(name) = variant else {
        return found.offers.clone();
    };
    let Some(variant) = variant_named(&found.variants, name) else {
        return Vec::new();
    };
    found
        .offers
        .iter()
        .filter(|offer| offer.variant_id() == Some(variant.id()))
        .cloned()
        .collect()
}

/// What the core links a line of an invoice of a supplier to (CPT-29.3): the link of its label
/// confirmed for that supplier, given only while its offer is still of that supplier and the
/// line's pack converts to that offer's; else, a line below zero left, a discount; else the offer
/// at that supplier of the article proposed, in the variant its reading proposed, its preferred one
/// first, whose pack the line's converts to; else nothing, to link.
pub(crate) fn link_proposed(
    line: &InvoiceLine,
    supplier_id: SupplierId,
    label: Option<LabelLink>,
    proposed: Option<&ArticleFound>,
) -> InvoiceLineLink {
    match label {
        Some(LabelLink::Left) => return InvoiceLineLink::Left { by: LeftBy::Label },
        Some(LabelLink::Offer(offer_id)) => {
            return InvoiceLineLink::Offer {
                offer_id,
                by: LinkedBy::Label,
            };
        }
        None => {}
    }
    if line.is_a_discount() {
        return InvoiceLineLink::Left {
            by: LeftBy::Discount,
        };
    }
    let Some(found) = proposed else {
        return InvoiceLineLink::ToLink;
    };
    let variant = line
        .proposal()
        .and_then(|proposal| proposal.variant.as_ref());
    let offers = offers_of_the_variant_proposed(found, variant);
    match offer_converting(line, supplier_id, &found.article, &offers) {
        Some(offer) => InvoiceLineLink::Offer {
            offer_id: offer.id(),
            by: LinkedBy::ArticleProposed,
        },
        None => InvoiceLineLink::ToLink,
    }
}

/// Whether a line converts to the pack of the offer of the article: its pack is the offer's, or
/// converts to it with the conversion the article holds.
pub(crate) fn line_converts_to(line: &InvoiceLine, offer: &Offer, found: &ArticleFound) -> bool {
    let line_pack = line_pack_for(line.pack_name(), offer, &found.offers);
    line_packs_in_one(&found.article, offer.pack().size(), line_pack.as_ref()).is_ok()
}

/// The offers of the article at the supplier, its preferred one first.
pub(crate) fn offers_of_the_supplier(offers: &[Offer], supplier_id: SupplierId) -> Vec<&Offer> {
    let mut of_the_supplier: Vec<&Offer> = offers
        .iter()
        .filter(|offer| offer.supplier_id() == supplier_id)
        .collect();
    of_the_supplier.sort_by_key(|offer| !offer.is_preferred());
    of_the_supplier
}

/// The first offer of the article at the supplier, its preferred one first, whose pack the line's
/// converts to.
pub(crate) fn offer_converting<'offers>(
    line: &InvoiceLine,
    supplier_id: SupplierId,
    article: &Article,
    offers: &'offers [Offer],
) -> Option<&'offers Offer> {
    offers_of_the_supplier(offers, supplier_id)
        .into_iter()
        .find(|offer| {
            let line_pack = line_pack_for(line.pack_name(), offer, offers);
            line_packs_in_one(article, offer.pack().size(), line_pack.as_ref()).is_ok()
        })
}
