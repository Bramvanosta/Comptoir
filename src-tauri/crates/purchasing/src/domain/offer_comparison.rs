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

/// Whether an offer is a place to buy the article: a current price above zero (a free sample is
/// not one) and a pack that converts, so that it has a price per unit.
pub fn is_a_place_to_buy(offer: OfferPricedPerUnit<'_>) -> bool {
    offer
        .current_price
        .is_some_and(|price| !price.amount().is_zero())
        && offer.unit_price.is_ok()
}

/// Whether an offer is a place to buy the article for less than at the preferred offer: compared
/// with it, a place to buy (`is_a_place_to_buy`), and costing less per unit.
pub fn is_cheaper_than_the_preferred(
    preferred: OfferPricedPerUnit<'_>,
    other: OfferPricedPerUnit<'_>,
) -> bool {
    compared_with_the_preferred(preferred.offer, other.offer)
        && is_a_place_to_buy(other)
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

/// How many offers a comparison needs to compare them: the preferred one and another.
const OFFERS_TO_COMPARE: usize = 2;

/// The offers a comparison of the offers of an article opens on when none is chosen, among its
/// offers in the order shown: those compared with the preferred offer of the article (of its
/// variant, or every offer of an article without variants) when they are two or more; else those
/// of the first variant that has two offers or more; else those compared with the preferred offer
/// of the article, or with its first offer when none is preferred. None without an offer.
pub fn offers_compared_first<'o, T>(
    offers: &'o [T],
    offer_of: impl Fn(&T) -> &Offer,
) -> Vec<&'o T> {
    let compared_with = |anchor: &Offer| -> Vec<&'o T> {
        offers
            .iter()
            .filter(|one| compared_with_the_preferred(anchor, offer_of(one)))
            .collect()
    };
    let Some(anchor) = offers
        .iter()
        .find(|one| offer_of(one).is_preferred())
        .or_else(|| offers.first())
    else {
        return Vec::new();
    };
    let of_the_anchor = compared_with(offer_of(anchor));
    if of_the_anchor.len() >= OFFERS_TO_COMPARE {
        return of_the_anchor;
    }
    offers
        .iter()
        .map(|one| compared_with(offer_of(one)))
        .find(|group| group.len() >= OFFERS_TO_COMPARE)
        .unwrap_or(of_the_anchor)
}

/// Whether the offers of an article can be compared: the comparison opens on two offers or more
/// (`offers_compared_first`), of one variant or of an article without variants.
pub fn can_be_compared(offers: &[&Offer]) -> bool {
    offers_compared_first(offers, |one| one).len() >= OFFERS_TO_COMPARE
}

/// The offer a comparison of the offers of an article opens on when none is chosen, among the
/// offers it opens on (`offers_compared_first`): the cheapest per unit of those that are not the
/// preferred one of what they are compared with and that are a place to buy
/// (`is_a_place_to_buy`), the first in the order shown of two at the same price; else the first
/// that is not the preferred one; else the first. None without an offer.
pub fn compared_first<'a>(offers: &[OfferPricedPerUnit<'a>]) -> Option<&'a Offer> {
    let compared = offers_compared_first(offers, |one| one.offer);
    let others = || {
        compared
            .iter()
            .copied()
            .filter(|one| !is_the_preferred_compared(one.offer))
    };
    others()
        .filter(|one| is_a_place_to_buy(**one))
        .filter_map(|one| Some((one.offer, one.unit_price.as_ref().ok()?)))
        .min_by(|(_, one), (_, other)| one.amount.compare(&other.amount).into())
        .map(|(offer, _)| offer)
        .or_else(|| others().next().map(|one| one.offer))
        .or_else(|| compared.first().map(|one| one.offer))
}
