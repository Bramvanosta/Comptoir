use comptoir_journal::{Entries, Journaled, journaled_ratio};
use comptoir_kernel::CalendarDay;
use serde_json::{Value, json};

use super::article_ports::ArticleRepository;
use super::offer_ports::OfferRepository;
use super::offer_writes::offers_for_change_of_the_article_of;
use super::purchase_price_ports::{PurchasePriceFault, PurchasePriceRepository};
use crate::domain::offer::{Offer, OfferId};
use crate::domain::purchase_price::{
    PurchasePrice, PurchasePriceField, PurchasePriceId, from_the_latest,
};

/// The kind of object a purchase price is in the change journal.
pub const PURCHASE_PRICE_OBJECT_KIND: &str = "purchase-price";

/// The fields of every purchase price, in the order the change journal lists them.
pub const PURCHASE_PRICE_FIELDS: [PurchasePriceField; 3] = [
    PurchasePriceField::OfferId,
    PurchasePriceField::Date,
    PurchasePriceField::Amount,
];

/// Every field a purchase price may have, its invoice last: what its value before is read of.
pub const EVERY_PURCHASE_PRICE_FIELD: [PurchasePriceField; 4] = [
    PurchasePriceField::OfferId,
    PurchasePriceField::Date,
    PurchasePriceField::Amount,
    PurchasePriceField::Invoice,
];

/// The fields of the price the change journal tells: its invoice only when it has one, so that a
/// price typed by hand is journaled as it always was.
pub fn fields_of(price: &PurchasePrice) -> &'static [PurchasePriceField] {
    match price.invoice_id() {
        Some(_) => &EVERY_PURCHASE_PRICE_FIELD,
        None => &PURCHASE_PRICE_FIELDS,
    }
}

fn name_of(field: PurchasePriceField) -> &'static str {
    match field {
        PurchasePriceField::OfferId => "offerId",
        PurchasePriceField::Date => "date",
        PurchasePriceField::Amount => "amount",
        PurchasePriceField::Invoice => "invoiceId",
    }
}

/// The value of a field of a purchase price as the change journal keeps it: its offer by its
/// identifier, its date as the text of the day, `2026-11-12`, and its amount, a number of euros,
/// in the exact wire form of a ratio, and its invoice by its identifier, `null` for none.
fn value_of(price: &PurchasePrice, field: PurchasePriceField) -> Value {
    match field {
        PurchasePriceField::OfferId => json!(price.offer_id().to_string()),
        PurchasePriceField::Date => json!(price.date().to_string()),
        PurchasePriceField::Amount => journaled_ratio(Some(price.amount().euros())),
        PurchasePriceField::Invoice => price
            .invoice_id()
            .map_or(Value::Null, |id| json!(id.to_string())),
    }
}

/// How the change journal tells the changes of a purchase price.
pub const JOURNALED_PURCHASE_PRICE: Journaled<PurchasePrice, PurchasePriceField> = Journaled {
    object_kind: PURCHASE_PRICE_OBJECT_KIND,
    name_of,
    value_of,
};

pub fn unknown_purchase_price_message(id: PurchasePriceId) -> String {
    format!("no purchase price has the identifier {id}")
}

/// The message of a second price of an offer for a date that has one, naming the date.
pub fn date_already_priced_message(date: &CalendarDay) -> String {
    format!(
        "the offer already has a purchase price dated {date}: correct that price, or remove it first"
    )
}

/// The offer a price is written for, its article read for a change first, through the one place
/// where a write of an offer reads the offers: until the unit ends, no other unit deletes the
/// offer, nor writes another of its prices. Nothing when no offer has the identifier.
pub async fn offer_for_change_of_its_prices<S, E>(
    stores: &mut S,
    offer_id: OfferId,
) -> Result<Option<Offer>, E>
where
    S: ArticleRepository<Error = E> + OfferRepository<Error = E>,
{
    let of_the_article = offers_for_change_of_the_article_of(stores, offer_id).await?;
    Ok(of_the_article.and_then(|offers| offers.find(offer_id).cloned()))
}

/// A price as it is now, kept from any other change until the unit ends: it is read to learn its
/// offer, then again once the article of that offer is read for a change. Nothing when no price
/// has the identifier, or when it went with its offer meanwhile.
pub async fn price_for_change<S, E>(
    stores: &mut S,
    price_id: PurchasePriceId,
) -> Result<Option<PurchasePrice>, E>
where
    S: ArticleRepository<Error = E>
        + OfferRepository<Error = E>
        + PurchasePriceRepository<Error = E>,
{
    let Some(found) = stores.find_purchase_price_for_change(price_id).await? else {
        return Ok(None);
    };
    if offer_for_change_of_its_prices(stores, found.offer_id())
        .await?
        .is_none()
    {
        return Ok(None);
    }
    stores.find_purchase_price_for_change(price_id).await
}

/// Removes a price and records its deletion in the change journal with the value every field had.
/// Fails with the error the stores make of a `PurchasePriceFault` when the store answers that it
/// removed nothing: the price was read in the unit, so the unit keeps nothing.
pub async fn remove_price_with_its_entry<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    removed: &PurchasePrice,
) -> Result<(), E>
where
    S: PurchasePriceRepository<Error = E>,
{
    if !stores.remove_purchase_price(removed.id()).await? {
        return Err(stores.purchase_price_fault(PurchasePriceFault::NotRemoved(removed.id())));
    }
    let id = removed.id().to_string();
    entries.record(JOURNALED_PURCHASE_PRICE.deleted(id, fields_of(removed), removed));
    Ok(())
}

/// Removes every price of an offer that is being deleted, from the latest to the earliest, each
/// with its entry in the change journal. The unit read the article of the offer for a change.
pub async fn remove_prices_of_offer_with_their_entries<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    offer_id: OfferId,
) -> Result<(), E>
where
    S: PurchasePriceRepository<Error = E>,
{
    let prices = stores.list_purchase_prices_of_offer(offer_id).await?;
    for price in from_the_latest(&prices) {
        remove_price_with_its_entry(stores, entries, price).await?;
    }
    Ok(())
}
