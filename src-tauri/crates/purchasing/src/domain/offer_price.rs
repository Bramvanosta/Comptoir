use comptoir_kernel::{Amount, Dimension, Quantity, QuantityOutcome, UnitPrice};

use super::article::Article;
use super::offer::Offer;
use super::purchase_price::PurchasePrice;

/// Why an article has no unit price.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoUnitPriceReason {
    /// `no_offer`: the article has no offer, so no preferred one.
    NoOffer,
    /// `no_price`: the preferred offer of the article has no current price: no purchase price, or
    /// only prices that wait.
    NoPrice,
    /// `pack_does_not_convert`: the pack of the preferred offer is in a unit that does not convert
    /// to the unit of the article. It names the conversion the article lacks, in the words of the
    /// kernel: from the dimension of the pack to the dimension the article is dosed in.
    PackDoesNotConvert { from: Dimension, to: Dimension },
}

/// The unit price of an article: an exact amount for its reference quantity, with the offer and
/// the purchase price it comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticlePriced {
    /// The exact amount of the reference quantity, excluding tax: never rounded.
    pub amount: Amount,
    /// The reference quantity of the article: one kilogram, one litre or one piece.
    pub per: Quantity,
    /// The preferred offer of the article, whose pack the amount was divided by.
    pub offer: Offer,
    /// The current price of that offer, whose amount was divided.
    pub price: PurchasePrice,
}

/// The unit price of an article with the offer and the purchase price it comes from, or that the
/// article has none and why: an answer a screen shows as it is, not a refusal.
pub type ArticleUnitPrice = Result<ArticlePriced, NoUnitPriceReason>;

/// A pack that does not convert to the unit of an article: the conversion the article lacks, in
/// the words of the kernel, from the dimension of the pack to the dimension the article is dosed
/// in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PackDoesNotConvert {
    pub from: Dimension,
    pub to: Dimension,
}

/// The size of a pack counted in the unit of the reference quantity of an article: by itself in
/// the dimension of the article, with the conversion the article holds between the two otherwise,
/// in either direction, or the conversion it lacks. An offer of a variant converts as the article
/// as its variant (`Article::as_its_variant`). What the unit price of an article divides by, and
/// what an offer moved to an article is judged by.
pub fn pack_in_the_unit_of(
    article: &Article,
    pack_size: &Quantity,
) -> Result<Quantity, PackDoesNotConvert> {
    let unit = reference_quantity_of(article).unit();
    // The conversion of the article that links the two dimensions, if it holds one: a quantity
    // converts with a conversion only when it links them.
    article
        .conversions()
        .iter()
        .find_map(|conversion| pack_size.in_unit(unit, Some(conversion)).ok())
        .map_or_else(|| pack_size.in_unit(unit, None), Ok)
        .map_err(|refusal| {
            let QuantityOutcome::MissingConversion { from, to } = refusal.outcome;
            PackDoesNotConvert { from, to }
        })
}

/// The reference quantity of an article, the one its unit price is an amount for: one kilogram
/// when it is dosed in grams or kilograms, one litre for millilitres or litres, one piece for
/// pieces.
pub fn reference_quantity_of(article: &Article) -> Quantity {
    article.unit().reference_quantity()
}

/// The unit price of an article from one of its offers, if it has one, and the current price of
/// that offer, if it has one; the one from its preferred offer is the unit price of the article,
/// and the one from another offer is what the article would cost per unit from it: the amount of
/// the pack divided by the pack size brought to the dimension of the article, for the reference
/// quantity of the article. Exact, never rounded: a pack of 10 kg at 89,00 € is 8,90 € per
/// kilogram, and a price of zero is a unit price of zero.
///
/// A pack of the dimension of the article converts by itself. A pack of another dimension
/// converts with the conversion the article itself holds between the two, in either direction:
/// the weight of a piece between a mass and pieces, the weight of a litre between a mass and a
/// volume. Without it, the article has no unit price and the answer names the conversion that is
/// missing. Between a volume and pieces an article holds no conversion: no chain through the mass
/// is attempted, even for an article that has both weights, until a real article needs it.
///
/// Answers the unit price, or that the article has none and why: not a refusal, an answer a
/// screen shows as it is.
pub fn unit_price_of(
    article: &Article,
    preferred_offer: Option<&Offer>,
    current_price: Option<&PurchasePrice>,
) -> ArticleUnitPrice {
    let Some(offer) = preferred_offer else {
        return Err(NoUnitPriceReason::NoOffer);
    };
    let Some(price) = current_price else {
        return Err(NoUnitPriceReason::NoPrice);
    };
    let per = reference_quantity_of(article);
    let pack = pack_in_the_unit_of(article, offer.pack().size()).map_err(
        |PackDoesNotConvert { from, to }| NoUnitPriceReason::PackDoesNotConvert { from, to },
    )?;
    // Never refused: a pack size is above zero, and so is each quantity of a conversion of an
    // article.
    let unit_price = UnitPrice::of(price.amount(), &pack)
        .unwrap_or_else(|_| panic!("The pack of the offer {} converts to nothing.", offer.id()));
    // The unit price of the kernel is the amount of one of its unit, which is the reference
    // quantity.
    Ok(ArticlePriced {
        amount: unit_price.amount().clone(),
        per,
        offer: offer.clone(),
        price: price.clone(),
    })
}
