//! How an offer of an article compares with the preferred one, the one place of its rules: the
//! offers compared are those of the variant of the preferred offer, their difference is per unit
//! of the article where both packs convert and both have a price, and an offer is a place to buy
//! for less when it costs less per unit at a price above zero. What the supplier report finds
//! cheaper elsewhere (CPT-15.6) and what the comparison of the offers of an article says (CPT-15.9)
//! are both these rules.

use comptoir_kernel::{Amount, Sign};

use super::offer::Offer;
use super::offer_price::ArticleUnitPrice;
use super::purchase_price::PurchasePrice;

/// An offer of an article with its current price and what the article costs per unit from it at
/// that price, as the offer converts.
#[derive(Debug, Clone, Copy)]
pub struct OfferPricedPerUnit<'a> {
    pub offer: &'a Offer,
    /// None for an offer without a price up to today.
    pub current_price: Option<&'a PurchasePrice>,
    pub unit_price: &'a ArticleUnitPrice,
}

/// Whether an offer is compared with a preferred one: of the same variant, or both of none.
pub fn compared_with_the_preferred(preferred: &Offer, other: &Offer) -> bool {
    other.variant_id() == preferred.variant_id()
}

/// What an offer costs per unit less what the preferred one costs, exact, below zero when it costs
/// less: none when either has no unit price, its pack not converting or its price missing.
pub fn difference_per_unit(
    preferred: &ArticleUnitPrice,
    other: &ArticleUnitPrice,
) -> Option<Amount> {
    let (Ok(preferred), Ok(other)) = (preferred, other) else {
        return None;
    };
    Some(other.amount.minus(&preferred.amount))
}

/// Whether an offer is a place to buy the article for less than at the preferred offer: compared
/// with it, at a current price above zero (a free sample is not one), its pack converting, and
/// costing less per unit.
pub fn is_cheaper_than_the_preferred(
    preferred: OfferPricedPerUnit<'_>,
    other: OfferPricedPerUnit<'_>,
) -> bool {
    compared_with_the_preferred(preferred.offer, other.offer)
        && other
            .current_price
            .is_some_and(|price| !price.amount().is_zero())
        && difference_per_unit(preferred.unit_price, other.unit_price)
            .is_some_and(|difference| difference.sign() == Sign::Negative)
}

/// Whether an offer is the preferred one of the offers it is compared with: of its variant when it
/// has one, of the article otherwise.
pub fn is_the_preferred_compared(offer: &Offer) -> bool {
    if offer.variant_id().is_some() {
        offer.is_preferred_in_variant()
    } else {
        offer.is_preferred()
    }
}

/// The offer a comparison of the offers of an article opens on when none is chosen, among its
/// offers in the order shown: the cheapest per unit of those that are not the preferred one of
/// what they are compared with and that are a place to buy (a current price above zero, which a
/// free sample is not, and a pack that converts), the first of two at the same price; else the
/// first offer that is not the preferred one; else the first offer. None without an offer.
pub fn compared_first<'a>(offers: &[OfferPricedPerUnit<'a>]) -> Option<&'a Offer> {
    let others = || {
        offers
            .iter()
            .filter(|one| !is_the_preferred_compared(one.offer))
    };
    let cheapest = others()
        .filter(|one| {
            one.current_price
                .is_some_and(|price| !price.amount().is_zero())
        })
        .filter_map(|one| Some((one.offer, one.unit_price.as_ref().ok()?)))
        .reduce(|cheapest, one| {
            if one.1.amount.compare(&cheapest.1.amount) == Sign::Negative {
                one
            } else {
                cheapest
            }
        })
        .map(|(offer, _)| offer);
    cheapest
        .or_else(|| others().next().map(|one| one.offer))
        .or_else(|| offers.first().map(|one| one.offer))
}
