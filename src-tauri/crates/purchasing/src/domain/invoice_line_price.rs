//! The price of a line of an invoice brought to the pack of the offer it is linked to (CPT-29.3):
//! the line counts in packs of the offer, in a unit of mass, volume or pieces ("10 kg" of lemons),
//! or in the pack of another offer of the same article ("plaque" for a carton of butter); its
//! price converts as the unit price of an article converts a pack (`pack_in_the_unit_of`), and a
//! pack that does not convert is said as Purchasing says it (`PackDoesNotConvert`).

use comptoir_kernel::{
    Amount, Conversion, Quantity, QuantityOutcome, Ratio, Unit, folded_for_a_search,
};

use super::article::Article;
use super::offer::Offer;
use super::offer_price::PackDoesNotConvert;

/// The price of a line in the pack of its offer, and its quantity counted in those packs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PriceInThePack {
    /// The price of one pack of the offer, rounded to the cent, half a cent away from zero.
    pub price: Amount,
    /// The quantity of the line counted in packs of the offer, exact; none when the line has
    /// none.
    pub packs: Option<Ratio>,
}

/// One pack of a line printed as a unit, `kg`, `g`, `l`, `cl`, `ml` or `pièce`, whatever its case
/// and its accents; none for a pack that is no unit. "u", "pc" or "unité" are none: printed beside
/// a plaque or a pot, they say the pack of the offer, not a piece.
pub(crate) fn pack_of_a_unit(pack_name: &str) -> Option<Quantity> {
    let folded = folded_for_a_search(pack_name);
    let (number, unit) = match folded.trim_end_matches('.') {
        "g" | "gr" | "gramme" | "grammes" => (1, Unit::Gram),
        "kg" | "kilo" | "kilos" | "kilogramme" | "kilogrammes" => (1, Unit::Kilogram),
        "ml" | "millilitre" | "millilitres" => (1, Unit::Millilitre),
        "cl" | "centilitre" | "centilitres" => (10, Unit::Millilitre),
        "l" | "litre" | "litres" => (1, Unit::Litre),
        "piece" | "pieces" => (1, Unit::Piece),
        _ => return None,
    };
    Some(Quantity::of(number, unit))
}

/// Whether the offer's pack has that name, whatever its case and its accents.
fn is_named(offer: &Offer, folded: &str) -> bool {
    offer
        .pack()
        .name()
        .is_some_and(|name| folded_for_a_search(name) == folded)
}

/// The size of one pack of a line by its pack printed, without the offer it would be linked to:
/// a unit, or the pack of an offer of the article of that name, whatever its case and its
/// accents; none when the line prints no pack or one that is neither.
pub(crate) fn line_pack_named(
    pack_name: Option<&str>,
    offers_of_the_article: &[Offer],
) -> Option<Quantity> {
    let pack_name = pack_name?;
    if let Some(unit) = pack_of_a_unit(pack_name) {
        return Some(unit);
    }
    let folded = folded_for_a_search(pack_name);
    offers_of_the_article
        .iter()
        .find(|offer| is_named(offer, &folded))
        .map(|offer| offer.pack().size().clone())
}

/// The size of one pack of a line linked to an offer, when it is not a pack of that offer: a unit,
/// or the pack of another offer of the article of another name. None when the line counts in
/// packs of the offer: it prints no pack, the offer's own, or one no offer of the article has, a
/// supplier printing its pack in its own words.
pub(crate) fn line_pack_for(
    pack_name: Option<&str>,
    offer: &Offer,
    offers_of_the_article: &[Offer],
) -> Option<Quantity> {
    let folded = folded_for_a_search(pack_name?);
    if is_named(offer, &folded) {
        return None;
    }
    line_pack_named(pack_name, offers_of_the_article)
}

/// A quantity counted in a unit with the conversion the article holds between the two dimensions,
/// in either direction, or the conversion it lacks; as `pack_in_the_unit_of` brings a pack to the
/// unit of the article.
fn in_the_unit(
    conversions: &[Conversion],
    quantity: &Quantity,
    unit: Unit,
) -> Result<Quantity, PackDoesNotConvert> {
    conversions
        .iter()
        .find_map(|conversion| quantity.in_unit(unit, Some(conversion)).ok())
        .map_or_else(|| quantity.in_unit(unit, None), Ok)
        .map_err(|refusal| {
            let QuantityOutcome::MissingConversion { from, to } = refusal.outcome;
            PackDoesNotConvert { from, to }
        })
}

/// How many packs of a line one pack of the offer holds, `line_pack` none when the line counts in
/// packs of the offer; or the conversion the article lacks between the two.
pub(crate) fn line_packs_in_one(
    article: &Article,
    offer_pack: &Quantity,
    line_pack: Option<&Quantity>,
) -> Result<Ratio, PackDoesNotConvert> {
    line_packs_in_one_with(&article.conversions(), offer_pack, line_pack)
}

/// As `line_packs_in_one`, with the conversions given: none for an article to create, which has no
/// weight yet.
pub(crate) fn line_packs_in_one_with(
    conversions: &[Conversion],
    offer_pack: &Quantity,
    line_pack: Option<&Quantity>,
) -> Result<Ratio, PackDoesNotConvert> {
    let Some(line_pack) = line_pack else {
        return Ok(Ratio::one());
    };
    let line_pack = in_the_unit(conversions, line_pack, offer_pack.unit())?;
    // Never a division by zero: a pack and a unit printed are above zero.
    Ok(offer_pack
        .value()
        .divided_by(line_pack.value())
        .unwrap_or_else(|_| panic!("A pack of a line is of no size.")))
}

/// The price a line gives for one of its packs brought to the pack of the offer, and its quantity
/// counted in those packs: `line_pack` none when the line counts in packs of the offer. The two
/// sizes convert with the conversion the article holds between their dimensions; without it, the
/// conversion the article lacks.
pub(crate) fn price_in_the_pack(
    article: &Article,
    offer_pack: &Quantity,
    line_pack: Option<&Quantity>,
    price_given: &Amount,
    quantity: Option<&Ratio>,
) -> Result<PriceInThePack, PackDoesNotConvert> {
    price_in_the_pack_with(
        &article.conversions(),
        offer_pack,
        line_pack,
        price_given,
        quantity,
    )
}

/// As `price_in_the_pack`, with the conversions given: none for an article to create.
pub(crate) fn price_in_the_pack_with(
    conversions: &[Conversion],
    offer_pack: &Quantity,
    line_pack: Option<&Quantity>,
    price_given: &Amount,
    quantity: Option<&Ratio>,
) -> Result<PriceInThePack, PackDoesNotConvert> {
    let line_packs_in_one = line_packs_in_one_with(conversions, offer_pack, line_pack)?;
    let price = price_given.times(&line_packs_in_one);
    let packs = quantity.map(|quantity| {
        quantity
            .divided_by(&line_packs_in_one)
            .unwrap_or_else(|_| panic!("A pack of an offer holds no pack of its line."))
    });
    Ok(PriceInThePack {
        price: Amount::of_cents(price.rounded_to_cents()),
        packs,
    })
}

#[cfg(test)]
#[path = "invoice_line_price_tests.rs"]
mod tests;
