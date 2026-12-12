//! The offers of an article compared (CPT-15.9), and the last change of the price of its preferred
//! offer: what Purchasing knows of them, read outside any unit. The app crate composes them with
//! Profitability, which costs what making an offer preferred would change and what the change did.

use comptoir_kernel::{Amount, Refusal, StationTime};

use super::article_ports::ArticleReading;
use super::article_writes::unknown_article_message;
use super::offer_ports::{OfferOfArticle, OfferReading, in_the_order_shown};
use super::offer_writes::unknown_offer_of_the_article_message;
use super::purchase_price_ports::PurchasePriceReading;
use super::read_unit_prices::as_the_variant_of;
use super::supplier_ports::SupplierReading;
use crate::domain::article::{Article, ArticleId};
use crate::domain::offer::{ArticleOffers, Offer, OfferId};
use crate::domain::offer_comparison::{
    OfferPricedPerUnit, compared_first, compared_with_the_preferred, difference_per_unit,
    is_cheaper_than_the_preferred, is_the_preferred_compared,
};
use crate::domain::offer_price::{ArticleUnitPrice, unit_price_of};
use crate::domain::price_change::last_change_among;
use crate::domain::purchase_price::PurchasePrice;
use crate::domain::supplier::Supplier;

/// The message of an article without an offer, compared without an offer selected.
const NO_OFFER_TO_COMPARE: &str = "the article has no offer";

/// What the comparison of the offers of an article reads, outside any unit: the articles, the
/// offers, the suppliers, and the time at the station, which today is read from.
pub struct CompareOffersPorts<'a, A, O, S> {
    pub articles: &'a A,
    pub offers: &'a O,
    pub suppliers: &'a S,
    pub station_time: &'a dyn StationTime,
}

/// Why comparing the offers of an article is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CompareOffersOutcome {
    /// `unknown_article`: no article has the identifier.
    UnknownArticle,
    /// `unknown_offer`: the offer selected is not one of the offers of the article.
    UnknownOffer,
}

/// An offer compared: its supplier, its current price, what the article costs per unit from it,
/// and what it costs per unit less the preferred offer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferCompared {
    pub offer: Offer,
    /// None for a supplier created after the offers were read, shown at the next read.
    pub supplier: Option<Supplier>,
    pub supplier_name: comptoir_kernel::Name,
    /// None for an offer without a price up to today.
    pub current_price: Option<PurchasePrice>,
    pub unit_price: ArticleUnitPrice,
    /// Whether it is the preferred offer the others are compared with: of its variant when it has
    /// one, of the article otherwise.
    pub is_preferred: bool,
    /// What it costs per unit less the preferred offer, exact, below zero when it costs less
    /// (`difference_per_unit`): none for the preferred offer itself, and when either has no unit
    /// price.
    pub difference: Option<Amount>,
    /// Whether it is a place to buy the article for less than at the preferred offer
    /// (`is_cheaper_than_the_preferred`): a free sample is not one.
    pub is_cheaper: bool,
}

/// The offers of an article compared with its preferred one: those of the variant of the offer
/// selected, every offer of an article without variants.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OffersCompared {
    pub article: Article,
    /// The preferred offer of the variant compared first, the preferred offer of the article for
    /// an article without variants, then the others in the order shown (`in_the_order_shown`).
    pub offers: Vec<OfferCompared>,
    pub selected: OfferId,
    /// Whether the offer selected, once made preferred, is the preferred offer of the article too,
    /// as `ArticleOffers` rules it: costed on the article, or on its variant alone.
    pub of_the_article: bool,
}

impl OffersCompared {
    /// The preferred offer the others are compared with.
    pub fn preferred(&self) -> Option<&OfferCompared> {
        self.offers.iter().find(|one| one.is_preferred)
    }

    /// The offer selected among them.
    pub fn selected(&self) -> &OfferCompared {
        self.offers
            .iter()
            .find(|one| one.offer.id() == self.selected)
            .expect("the offer selected is among the offers compared")
    }
}

/// The offers of an article compared with the preferred offer of the variant of the offer
/// selected, or of the article without variants, today at the venue, each with its supplier, its
/// current price, what the article costs per unit from it as it converts, and its difference with
/// the preferred one per unit; and whether the offer selected, made preferred, would be the
/// preferred offer of the article. Without an offer selected, the one the comparison opens on
/// (`compared_first`): the cheapest that is not the preferred one. Four reads whatever the number
/// of offers: the article, its offers, its variants and the suppliers. An unknown article is
/// refused (`unknown_article`), then an offer selected that is not one of its offers, or an article
/// without an offer when none is selected (`unknown_offer`).
pub async fn compare_offers_of_article<A, O, S>(
    ports: CompareOffersPorts<'_, A, O, S>,
    article_id: ArticleId,
    selected: Option<OfferId>,
) -> Result<Result<OffersCompared, Refusal<CompareOffersOutcome>>, A::Error>
where
    A: ArticleReading,
    O: OfferReading<Error = A::Error>,
    S: SupplierReading<Error = A::Error>,
{
    let Some(article) = ports.articles.find_article(article_id).await? else {
        return Ok(Err(Refusal {
            outcome: CompareOffersOutcome::UnknownArticle,
            message: unknown_article_message(article_id),
        }));
    };
    let today = ports.station_time.today();
    let offers = in_the_order_shown(ports.offers.offers_of_article(article_id, &today).await?);
    let variants = ports.offers.variants_of_article(article_id).await?;
    let unit_price_of_one = |one: &OfferOfArticle| {
        unit_price_of(
            &as_the_variant_of(&article, &one.offer, &variants),
            Some(&one.offer),
            one.current_price.as_ref(),
        )
    };
    let selected = match selected {
        Some(selected) => offers
            .iter()
            .any(|one| one.offer.id() == selected)
            .then_some(selected)
            .ok_or_else(|| unknown_offer_of_the_article_message(selected)),
        None => {
            let unit_prices: Vec<ArticleUnitPrice> = offers.iter().map(unit_price_of_one).collect();
            let priced: Vec<OfferPricedPerUnit<'_>> = offers
                .iter()
                .zip(&unit_prices)
                .map(|(one, unit_price)| OfferPricedPerUnit {
                    offer: &one.offer,
                    current_price: one.current_price.as_ref(),
                    unit_price,
                })
                .collect();
            compared_first(&priced)
                .map(Offer::id)
                .ok_or_else(|| NO_OFFER_TO_COMPARE.to_string())
        }
    };
    let selected = match selected {
        Ok(selected) => selected,
        Err(message) => {
            return Ok(Err(Refusal {
                outcome: CompareOffersOutcome::UnknownOffer,
                message,
            }));
        }
    };
    let chosen = offers
        .iter()
        .find(|one| one.offer.id() == selected)
        .map(|one| one.offer.clone())
        .expect("the offer selected is one of the offers of the article");
    let suppliers = ports.suppliers.list_suppliers().await?;
    let every_offer: Vec<Offer> = offers.iter().map(|one| one.offer.clone()).collect();
    // The offer selected is one of the offers of the article, refused above otherwise: choosing it
    // is not refused.
    let of_the_article = ArticleOffers::with_variants(every_offer, variants.clone())
        .is_of_the_article_once_chosen(selected)
        .unwrap_or(false);
    let compared: Vec<&OfferOfArticle> = offers
        .iter()
        .filter(|one| compared_with_the_preferred(&chosen, &one.offer))
        .collect();
    let (preferred, others): (Vec<&OfferOfArticle>, Vec<&OfferOfArticle>) = compared
        .into_iter()
        .partition(|one| is_the_preferred_compared(&one.offer));
    let preferred_unit_price = preferred.first().map(|one| (*one, unit_price_of_one(one)));
    let offers = preferred
        .iter()
        .chain(&others)
        .copied()
        .map(|one| {
            let unit_price = unit_price_of_one(one);
            let is_preferred = is_the_preferred_compared(&one.offer);
            let difference = preferred_unit_price
                .as_ref()
                .filter(|_| !is_preferred)
                .and_then(|(_, preferred)| difference_per_unit(preferred, &unit_price));
            let is_cheaper = preferred_unit_price
                .as_ref()
                .is_some_and(|(preferred, its)| {
                    !is_preferred
                        && is_cheaper_than_the_preferred(
                            OfferPricedPerUnit {
                                offer: &preferred.offer,
                                current_price: preferred.current_price.as_ref(),
                                unit_price: its,
                            },
                            OfferPricedPerUnit {
                                offer: &one.offer,
                                current_price: one.current_price.as_ref(),
                                unit_price: &unit_price,
                            },
                        )
                });
            OfferCompared {
                supplier: suppliers
                    .iter()
                    .find(|supplier| supplier.id() == one.offer.supplier_id())
                    .cloned(),
                offer: one.offer.clone(),
                supplier_name: one.supplier_name.clone(),
                current_price: one.current_price.clone(),
                unit_price,
                is_preferred,
                difference,
                is_cheaper,
            }
        })
        .collect();
    Ok(Ok(OffersCompared {
        article,
        offers,
        selected,
        of_the_article,
    }))
}

/// What the last change of the price of an article reads, outside any unit: the articles, the
/// offers, the prices, and the time at the station, which today is read from.
pub struct LastPriceChangePorts<'a, A, O, P> {
    pub articles: &'a A,
    pub offers: &'a O,
    pub prices: &'a P,
    pub station_time: &'a dyn StationTime,
}

/// Why reading the last change of the price of an article is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReadLastPriceChangeOutcome {
    /// `unknown_article`: no article has the identifier.
    UnknownArticle,
}

/// The last change of the price of the preferred offer of an article: the price before and the
/// current one, and what the article costs per unit at each, as the offer converts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LastPriceChange {
    pub article: Article,
    pub offer: Offer,
    pub supplier_name: comptoir_kernel::Name,
    pub before: PurchasePrice,
    pub current: PurchasePrice,
    pub unit_price_before: ArticleUnitPrice,
    pub current_unit_price: ArticleUnitPrice,
}

/// The last change of the price of the preferred offer of an article up to today at the venue
/// (`last_change_among`): none for an article without an offer, or whose preferred offer has no
/// earlier price of another amount than its current one. At most four reads: the article, its
/// offers, its variants when the preferred offer has one, and the prices of that offer. An unknown
/// article is refused (`unknown_article`).
pub async fn read_last_price_change_of_article<A, O, P>(
    ports: LastPriceChangePorts<'_, A, O, P>,
    article_id: ArticleId,
) -> Result<Result<Option<LastPriceChange>, Refusal<ReadLastPriceChangeOutcome>>, A::Error>
where
    A: ArticleReading,
    O: OfferReading<Error = A::Error>,
    P: PurchasePriceReading<Error = A::Error>,
{
    let Some(article) = ports.articles.find_article(article_id).await? else {
        return Ok(Err(Refusal {
            outcome: ReadLastPriceChangeOutcome::UnknownArticle,
            message: unknown_article_message(article_id),
        }));
    };
    let today = ports.station_time.today();
    let offers = ports.offers.offers_of_article(article_id, &today).await?;
    let Some(preferred) = offers.into_iter().find(|one| one.offer.is_preferred()) else {
        return Ok(Ok(None));
    };
    let prices = ports
        .prices
        .purchase_prices_of_offer(preferred.offer.id())
        .await?;
    let Some(change) = last_change_among(&prices, &today) else {
        return Ok(Ok(None));
    };
    let variants = match preferred.offer.variant_id() {
        Some(_) => ports.offers.variants_of_article(article_id).await?,
        None => Vec::new(),
    };
    let as_its_variant = as_the_variant_of(&article, &preferred.offer, &variants);
    let unit_price_at =
        |price: &PurchasePrice| unit_price_of(&as_its_variant, Some(&preferred.offer), Some(price));
    Ok(Ok(Some(LastPriceChange {
        unit_price_before: unit_price_at(change.before),
        current_unit_price: unit_price_at(change.current),
        before: change.before.clone(),
        current: change.current.clone(),
        article,
        offer: preferred.offer,
        supplier_name: preferred.supplier_name,
    })))
}
