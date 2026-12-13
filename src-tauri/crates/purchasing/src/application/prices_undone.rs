//! What undoing a write of purchase prices does to the prices of their offers (CPT-16.9): the
//! prices each offer has now, and those it would have once the write is undone, read from the
//! entries of the write as the undo reads them, a price added taken away, a price deleted back and
//! a price corrected back to its amount and its day before. It writes nothing: the app crate costs
//! the recipes at the unit price an offer would have, as it costs another price (CPT-15.7).

use comptoir_journal::{ChangeAction, ChangeEntry, ValuesBefore};
use comptoir_kernel::{Amount, CalendarDay};

use super::article_ports::ArticleReading;
use super::compare_offers::LastPriceChangePorts;
use super::offer_ports::OfferReading;
use super::purchase_price_ports::PurchasePriceReading;
use super::purchase_price_writes::PURCHASE_PRICE_OBJECT_KIND;
use super::read_unit_prices::as_the_variant_of;
use crate::domain::article::Article;
use crate::domain::offer::{Offer, OfferId};
use crate::domain::offer_price::{ArticleUnitPrice, unit_price_of};
use crate::domain::purchase_price::{
    PurchasePrice, PurchasePriceDescription, PurchasePriceId, current_price_among,
};

/// The prices of an offer now and once a write of its prices is undone, with its article, as its
/// variant when the offer is in one, which its unit price is read in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferPricesUndone {
    pub offer: Offer,
    /// The article of the offer, by the name it has now.
    pub article: Article,
    /// The article as the variant of the offer, which its unit price is read in.
    pub priced_as: Article,
    pub now: Vec<PurchasePrice>,
    pub after: Vec<PurchasePrice>,
}

impl OfferPricesUndone {
    /// The price of the offer on a day now: the latest dated on that day or before.
    pub fn now_on(&self, day: &CalendarDay) -> Option<&PurchasePrice> {
        current_price_among(&self.now, day)
    }

    /// The price of the offer on a day once the write is undone.
    pub fn after_on(&self, day: &CalendarDay) -> Option<&PurchasePrice> {
        current_price_among(&self.after, day)
    }

    /// What the article costs per unit from the offer on a day once the write is undone.
    pub fn unit_price_after_on(&self, day: &CalendarDay) -> ArticleUnitPrice {
        unit_price_of(&self.priced_as, Some(&self.offer), self.after_on(day))
    }
}

/// The price a deletion of the write removed, or the values a correction changed, read back.
fn price_before(entry: &ChangeEntry, kept: Option<&PurchasePrice>) -> Option<PurchasePrice> {
    let before = ValuesBefore::of_the_entry(entry);
    let id: PurchasePriceId = before.id().ok()?.into();
    let read_offer = || before.uuid("offerId").ok().map(OfferId::from);
    let offer_id = match kept {
        Some(price) => price.offer_id(),
        None => read_offer()?,
    };
    let date = if before.holds("date") {
        before.day("date").ok()?
    } else {
        *kept?.date()
    };
    let amount = if before.holds("amount") {
        Amount::of_euros(before.ratio("amount").ok()?)
    } else {
        kept?.amount().clone()
    };
    PurchasePrice::define(PurchasePriceDescription {
        id,
        offer_id,
        date,
        amount,
    })
    .ok()
}

/// The offer a price entry is about: its field `offerId` after, or before for a deletion.
fn offer_of_the_entry(entry: &ChangeEntry) -> Option<OfferId> {
    let field = entry
        .fields()
        .iter()
        .find(|field| field.name() == "offerId")?;
    let value = field.after().or(field.before())?.as_str()?;
    uuid::Uuid::parse_str(value).ok().map(OfferId::from)
}

/// The prices of each offer the entries of a write are about, now and once these entries are
/// undone, the offers in the order of their first entry; nothing when an entry is not about a
/// purchase price, does not hold what it needs, or names an offer gone since, whose prices an
/// undo would not bring back. The latest entry is undone first, as the undo does.
pub async fn read_prices_undone<A, O, P>(
    ports: LastPriceChangePorts<'_, A, O, P>,
    entries: &[ChangeEntry],
) -> Result<Option<Vec<OfferPricesUndone>>, A::Error>
where
    A: ArticleReading,
    O: OfferReading<Error = A::Error>,
    P: PurchasePriceReading<Error = A::Error>,
{
    let mut offers: Vec<OfferId> = Vec::new();
    // The offer of each entry: its field `offerId`, which a creation and a deletion journal, or,
    // for a correction, which journals its amount alone, the offer of the price as it is now.
    let mut of_each: Vec<OfferId> = Vec::with_capacity(entries.len());
    for entry in entries {
        if entry.object_kind() != PURCHASE_PRICE_OBJECT_KIND {
            return Ok(None);
        }
        let offer = match offer_of_the_entry(entry) {
            Some(offer) => offer,
            None => {
                let Ok(id) = uuid::Uuid::parse_str(entry.object_id()) else {
                    return Ok(None);
                };
                match ports.prices.find_purchase_price(id.into()).await? {
                    Some(price) => price.offer_id(),
                    None => return Ok(None),
                }
            }
        };
        of_each.push(offer);
        if !offers.contains(&offer) {
            offers.push(offer);
        }
    }
    let mut undone = Vec::new();
    for offer_id in offers {
        let Some(offer) = ports.offers.find_offer(offer_id).await? else {
            return Ok(None);
        };
        let Some(article) = ports.articles.find_article(offer.article_id()).await? else {
            return Ok(None);
        };
        let variants = match offer.variant_id() {
            Some(_) => ports.offers.variants_of_article(article.id()).await?,
            None => Vec::new(),
        };
        let priced_as = as_the_variant_of(&article, &offer, &variants);
        let now = ports.prices.purchase_prices_of_offer(offer_id).await?;
        let mut after = now.clone();
        for (entry, of_the_entry) in entries.iter().zip(&of_each).rev() {
            if *of_the_entry != offer_id {
                continue;
            }
            let id = entry.object_id();
            let at = after.iter().position(|price| price.id().to_string() == id);
            match entry.action() {
                ChangeAction::Created => {
                    if let Some(at) = at {
                        after.remove(at);
                    }
                }
                ChangeAction::Deleted => match price_before(entry, None) {
                    Some(price) if at.is_none() => after.push(price),
                    Some(_) => {}
                    None => return Ok(None),
                },
                ChangeAction::Changed => {
                    let Some(at) = at else {
                        return Ok(None);
                    };
                    let Some(price) = price_before(entry, Some(&after[at])) else {
                        return Ok(None);
                    };
                    after[at] = price;
                }
            }
        }
        undone.push(OfferPricesUndone {
            offer,
            article,
            priced_as,
            now,
            after,
        });
    }
    Ok(Some(undone))
}
