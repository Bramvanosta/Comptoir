use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{IdGenerator, Quantity, Refusal};

use super::article_ports::ArticleRepository;
use super::article_writes::unknown_article_message;
use super::offer_ports::{OfferOfArticle, OfferRepository};
use super::offer_writes::{offers_for_change_of, refused, write_with_their_entries};
use super::supplier_ports::SupplierRepository;
use super::supplier_writes::unknown_supplier_message;
use crate::domain::article::ArticleId;
use crate::domain::offer::{Offer, OfferDefinitionOutcome, OfferDescription, OfferField};
use crate::domain::offer_details::OfferDetails;
use crate::domain::supplier::SupplierId;

/// Why adding an offer is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AddOfferOutcome {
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
    /// `unknown_article`: no article has the identifier.
    UnknownArticle,
    /// `unknown_supplier`: no supplier has the identifier.
    UnknownSupplier,
}

impl AddOfferOutcome {
    /// The field the refusal is about, when it is about one.
    pub fn field(self) -> Option<OfferField> {
        match self {
            Self::InvalidPackSize => Some(OfferField::PackSize),
            Self::InvalidPackName => Some(OfferField::PackName),
            Self::InvalidBrand => Some(OfferField::Brand),
            Self::InvalidRange => Some(OfferField::Range),
            Self::InvalidLabel => Some(OfferField::Label),
            Self::InvalidLink => Some(OfferField::Link),
            Self::InvalidNote => Some(OfferField::Note),
            Self::UnknownArticle | Self::UnknownSupplier => None,
        }
    }
}

impl From<OfferDefinitionOutcome> for AddOfferOutcome {
    fn from(outcome: OfferDefinitionOutcome) -> Self {
        match outcome {
            OfferDefinitionOutcome::InvalidPackSize => Self::InvalidPackSize,
            OfferDefinitionOutcome::InvalidPackName => Self::InvalidPackName,
            OfferDefinitionOutcome::InvalidBrand => Self::InvalidBrand,
            OfferDefinitionOutcome::InvalidRange => Self::InvalidRange,
            OfferDefinitionOutcome::InvalidLabel => Self::InvalidLabel,
            OfferDefinitionOutcome::InvalidLink => Self::InvalidLink,
            OfferDefinitionOutcome::InvalidNote => Self::InvalidNote,
        }
    }
}

/// What adding an offer goes through: the write unit, and what gives the identifier of the offer.
pub struct AddOfferPorts<'a, U> {
    pub writes: &'a U,
    pub ids: &'a dyn IdGenerator,
}

/// The offer a person adds to an article, and who adds it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddOfferRequest {
    pub article_id: ArticleId,
    pub supplier_id: SupplierId,
    /// The quantity the offer is sold in, above zero, in any unit.
    pub pack_size: Quantity,
    /// What the pack is called. Empty once trimmed, it is no name.
    pub pack_name: Option<String>,
    /// Its brand, range, label, link and note, each optional.
    pub details: OfferDetails,
    pub actor: Actor,
}

type Adding = Result<OfferOfArticle, Refusal<AddOfferOutcome>>;

/// Adds an offer of a supplier to an article, and records its creation in the change journal with
/// the value of every field, both as one unit. Whether it is the preferred offer is decided by the
/// offers of the article, read once the article is read for a change, so that of two offers added
/// to one article one alone is the first. When two refusals could apply, the pack is judged first,
/// before the unit starts, then the article, then the supplier. Gives the offer added with the name
/// of its supplier, and no current price: it has no price yet.
pub async fn add_offer<U>(
    ports: AddOfferPorts<'_, U>,
    request: AddOfferRequest,
) -> Result<Adding, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ArticleRepository<Error = U::Error>
        + SupplierRepository<Error = U::Error>
        + OfferRepository<Error = U::Error>,
{
    let AddOfferRequest {
        article_id,
        supplier_id,
        pack_size,
        pack_name,
        details,
        actor,
    } = request;
    let description = OfferDescription {
        id: ports.ids.new_id().into(),
        article_id,
        supplier_id,
        pack_size,
        pack_name,
        is_preferred: false,
        details,
    };
    let defined = match Offer::define(description) {
        Ok(defined) => defined,
        Err(refusal) => return Ok(Err(refused(refusal))),
    };
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        add_with_its_entry(stores, entries, &defined).await
    };
    ports.writes.run(&actor, work).await
}

/// The work of the unit: reads the offers of the article for a change, then the supplier, and
/// keeps the offer as the offers of the article add it, with its entry.
pub(super) async fn add_with_its_entry<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    defined: &Offer,
) -> Result<Outcome<Adding>, E>
where
    S: ArticleRepository<Error = E> + SupplierRepository<Error = E> + OfferRepository<Error = E>,
{
    let article_id = defined.article_id();
    let Some(of_the_article) = offers_for_change_of(stores, article_id).await? else {
        return Ok(undone(
            AddOfferOutcome::UnknownArticle,
            unknown_article_message(article_id),
        ));
    };
    let supplier_id = defined.supplier_id();
    let Some(supplier) = stores.find_supplier_for_change(supplier_id).await? else {
        return Ok(undone(
            AddOfferOutcome::UnknownSupplier,
            unknown_supplier_message(supplier_id),
        ));
    };
    let adding = of_the_article.add(defined);
    write_with_their_entries(stores, entries, &adding.to_write).await?;
    Ok(Outcome::Commit(Ok(OfferOfArticle {
        offer: adding.offer,
        supplier_name: supplier.name().clone(),
        current_price: None,
    })))
}

fn undone(outcome: AddOfferOutcome, message: String) -> Outcome<Adding> {
    Outcome::Undo(Err(Refusal { outcome, message }))
}
