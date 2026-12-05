use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{CalendarDay, Name, Refusal, StationTime};

use super::article_ports::ArticleRepository;
use super::offer_ports::{OfferFault, OfferRepository};
use super::offer_writes::{
    offers_for_change_of_the_article_of, refused, unknown_offer_message, write_with_their_entries,
};
use super::purchase_price_ports::PurchasePriceRepository;
use super::supplier_ports::SupplierRepository;
use crate::domain::offer::{
    Offer, OfferChange, OfferDefinitionOutcome, OfferField, OfferId, OfferReplacement,
    OffersToWrite,
};
use crate::domain::purchase_price::{PurchasePrice, current_price_among};

/// Why changing the pack or the details of an offer is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChangeOfferOutcome {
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
    /// `unknown_offer`: no offer has the identifier.
    UnknownOffer,
}

impl ChangeOfferOutcome {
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
            Self::UnknownOffer => None,
        }
    }
}

impl From<OfferDefinitionOutcome> for ChangeOfferOutcome {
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

/// What changing the pack of an offer goes through: the write unit, and the time at the station,
/// which today is read from.
pub struct ChangeOfferPorts<'a, U> {
    pub writes: &'a U,
    pub station_time: &'a dyn StationTime,
}

/// The offer a person changes, what changes of its pack, and who changes it, as the change journal
/// names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeOfferRequest {
    pub id: OfferId,
    /// Only the fields given change; a name of the pack given as `Some(None)` is removed.
    pub change: OfferChange,
    pub actor: Actor,
}

/// The offer as it is kept now, with the name of its supplier and its current price today at the
/// venue, and the fields whose value differs: none when the change gave every field the value it
/// had.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedOffer {
    pub offer: Offer,
    pub supplier_name: Name,
    /// The price of the offer with the latest date up to today at the venue, read in the unit;
    /// none without a price, or with prices dated after today alone.
    pub current_price: Option<PurchasePrice>,
    pub changed_fields: Vec<OfferField>,
}

type Changing = Result<ChangedOffer, Refusal<ChangeOfferOutcome>>;

/// Changes the pack of an offer, its size and its name, and records in the change journal the
/// fields whose value differs, each with its value before and after, both as one unit. It touches
/// that offer alone: which offer is the preferred one is chosen by `choose_preferred_offer`. The
/// unit reads the article of the offer for a change before the offer, so that each change journals
/// the true value before. A change that gives every field the value it had keeps nothing and
/// records nothing. The offer is answered with its current price today at the venue, today read
/// before the unit starts.
pub async fn change_offer<U>(
    ports: ChangeOfferPorts<'_, U>,
    request: ChangeOfferRequest,
) -> Result<Changing, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ArticleRepository<Error = U::Error>
        + SupplierRepository<Error = U::Error>
        + OfferRepository<Error = U::Error>
        + PurchasePriceRepository<Error = U::Error>,
{
    let ChangeOfferRequest { id, change, actor } = request;
    let today = ports.station_time.today();
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        change_with_its_entry(stores, entries, id, change, &today).await
    };
    ports.writes.run(&actor, work).await
}

/// The work of the unit: reads the offers of the article of the offer for a change, changes its
/// pack unless it is refused, records the fields that differ, and reads its current price.
async fn change_with_its_entry<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    id: OfferId,
    change: OfferChange,
    today: &CalendarDay,
) -> Result<Outcome<Changing>, E>
where
    S: ArticleRepository<Error = E>
        + SupplierRepository<Error = E>
        + OfferRepository<Error = E>
        + PurchasePriceRepository<Error = E>,
{
    let of_the_article = offers_for_change_of_the_article_of(stores, id).await?;
    let Some(before) = of_the_article.as_ref().and_then(|offers| offers.find(id)) else {
        return Ok(Outcome::Undo(Err(Refusal {
            outcome: ChangeOfferOutcome::UnknownOffer,
            message: unknown_offer_message(id),
        })));
    };
    let changing = match before.changed_by(change) {
        Ok(changing) => changing,
        Err(refusal) => return Ok(Outcome::Undo(Err(refused(refusal)))),
    };
    let offer = changing.offer;
    let supplier = stores.find_supplier_for_change(offer.supplier_id()).await?;
    let Some(supplier) = supplier else {
        return Err(stores.offer_fault(OfferFault::KeptWithoutItsSupplier(id)));
    };
    if !changing.changed_fields.is_empty() {
        let to_write = OffersToWrite {
            to_replace: vec![OfferReplacement {
                before: before.clone(),
                after: offer.clone(),
                changed_fields: changing.changed_fields.clone(),
            }],
            ..OffersToWrite::default()
        };
        write_with_their_entries(stores, entries, &to_write).await?;
    }
    let prices = stores.list_purchase_prices_of_offer(id).await?;
    Ok(Outcome::Commit(Ok(ChangedOffer {
        offer,
        supplier_name: supplier.name().clone(),
        current_price: current_price_among(&prices, today).cloned(),
        changed_fields: changing.changed_fields,
    })))
}
