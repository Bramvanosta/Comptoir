//! The price of a line of an invoice brought to the pack of its offer (CPT-29.3 AC2 and AC5): a
//! line counted in a unit, in the pack of its offer or in the pack of another offer of its
//! article, and a pack that does not convert. Every article, pack and price is an example of a
//! fictional pastry shop; each expected value is computed by hand in its description.

use comptoir_kernel::{Amount, Dimension, Quantity, Ratio, Unit};

use super::{PriceInThePack, line_pack_for, line_pack_named, pack_of_a_unit, price_in_the_pack};
use crate::domain::article::Article;
use crate::domain::offer::Offer;
use crate::domain::offer_price::PackDoesNotConvert;
use crate::testing::{an_article, an_offer};

fn grams(value: i64) -> Quantity {
    Quantity::of(value, Unit::Gram)
}

fn kilograms(value: i64) -> Quantity {
    Quantity::of(value, Unit::Kilogram)
}

fn litres(value: i64) -> Quantity {
    Quantity::of(value, Unit::Litre)
}

fn cents(value: i64) -> Amount {
    Amount::of_cents(value)
}

/// An example lemon dosed in grams, a piece weighing 125 g.
fn citron_jaune() -> Article {
    an_article()
        .named("Citron jaune")
        .dosed_in(Unit::Gram)
        .with_piece_weight(grams(125))
        .build()
}

/// An example butter dosed in grams, without the weight of a litre.
fn beurre() -> Article {
    an_article()
        .named("Beurre doux 82 %")
        .dosed_in(Unit::Gram)
        .build()
}

fn offer_in(name: &str, size: Quantity) -> Offer {
    an_offer().packed_by(size).in_a_pack_named(name).build()
}

fn priced(
    article: &Article,
    offer_pack: &Quantity,
    line_pack: Option<&Quantity>,
    price: Amount,
    quantity: i64,
) -> Result<PriceInThePack, PackDoesNotConvert> {
    price_in_the_pack(
        article,
        offer_pack,
        line_pack,
        &price,
        Some(&Ratio::from(quantity)),
    )
}

#[test]
fn a_pack_printed_as_a_unit_is_one_of_that_unit_whatever_its_case_and_its_accents() {
    for (printed, expected) in [
        ("kg", Some(kilograms(1))),
        ("KG", Some(kilograms(1))),
        ("g", Some(grams(1))),
        ("l", Some(litres(1))),
        ("cl", Some(Quantity::of(10, Unit::Millilitre))),
        ("ml", Some(Quantity::of(1, Unit::Millilitre))),
        ("pièce", Some(Quantity::of(1, Unit::Piece))),
        ("Pièces", Some(Quantity::of(1, Unit::Piece))),
        ("plaque", None),
        ("", None),
    ] {
        assert_eq!(pack_of_a_unit(printed), expected, "{printed:?}");
    }
}

#[test]
fn ac2_ten_kilograms_of_lemons_at_3_40_euros_are_two_cagettes_of_5_kg_at_17_00_euros() {
    // 3,40 € the kilogram times 5 kg is 17,00 € the cagette; 10 kg are 2 cagettes.
    let cagette = offer_in("cagette", kilograms(5));
    let line_pack = line_pack_for(Some("kg"), &cagette, std::slice::from_ref(&cagette));

    assert_eq!(line_pack, Some(kilograms(1)));
    let priced = priced(
        &citron_jaune(),
        cagette.pack().size(),
        line_pack.as_ref(),
        cents(340),
        10,
    );
    assert_eq!(
        priced,
        Ok(PriceInThePack {
            price: cents(1700),
            packs: Some(Ratio::from(2)),
        })
    );
}

#[test]
fn forty_lemons_by_the_piece_are_a_cagette_of_5_kg_through_the_weight_of_a_piece() {
    // 40 pieces of 125 g are 5 kg, so one cagette; 0,425 € a piece times 40 is 17,00 €.
    let cagette = offer_in("cagette", kilograms(5));
    let line_pack = pack_of_a_unit("pièce");

    let priced = price_in_the_pack(
        &citron_jaune(),
        cagette.pack().size(),
        line_pack.as_ref(),
        &Amount::of_euros(Ratio::of(425, 1000)),
        Some(&Ratio::from(40)),
    );

    assert_eq!(
        priced,
        Ok(PriceInThePack {
            price: cents(1700),
            packs: Some(Ratio::one()),
        })
    );
}

#[test]
fn ac2_a_carton_of_butter_printed_as_the_offer_prints_it_counts_in_cartons() {
    // The line prints the offer's own pack, whatever its case: 1 carton at 90,00 € is 90,00 €.
    let carton = offer_in("carton", kilograms(10));

    let line_pack = line_pack_for(Some("Carton"), &carton, std::slice::from_ref(&carton));
    let priced = priced(
        &beurre(),
        carton.pack().size(),
        line_pack.as_ref(),
        cents(9000),
        1,
    );

    assert_eq!(line_pack, None);
    assert_eq!(
        priced,
        Ok(PriceInThePack {
            price: cents(9000),
            packs: Some(Ratio::one()),
        })
    );
}

#[test]
fn a_line_in_the_pack_of_another_offer_of_its_article_converts_through_that_pack() {
    // 10 plaques of 1 kg at 9,00 € are one carton of 10 kg at 90,00 €.
    let carton = offer_in("carton", kilograms(10));
    let plaque = offer_in("plaque", kilograms(1));
    let offers = [carton.clone(), plaque];

    let line_pack = line_pack_for(Some("plaque"), &carton, &offers);
    let priced = priced(
        &beurre(),
        carton.pack().size(),
        line_pack.as_ref(),
        cents(900),
        10,
    );

    assert_eq!(line_pack, Some(kilograms(1)));
    assert_eq!(
        priced,
        Ok(PriceInThePack {
            price: cents(9000),
            packs: Some(Ratio::one()),
        })
    );
}

#[test]
fn a_pack_no_offer_of_the_article_has_counts_in_packs_of_the_offer() {
    // The supplier prints its pack in its own words: "colis" is the offer's carton.
    let carton = offer_in("carton", kilograms(10));

    assert_eq!(
        line_pack_for(Some("colis"), &carton, std::slice::from_ref(&carton)),
        None
    );
    assert_eq!(
        line_pack_for(None, &carton, std::slice::from_ref(&carton)),
        None
    );
}

#[test]
fn a_pack_named_for_an_offer_to_gain_is_a_unit_or_the_pack_of_an_offer_of_the_article() {
    let brique = offer_in("brique", litres(1));
    let offers = std::slice::from_ref(&brique);

    assert_eq!(line_pack_named(Some("Brique"), offers), Some(litres(1)));
    assert_eq!(line_pack_named(Some("l"), offers), Some(litres(1)));
    assert_eq!(line_pack_named(Some("bouteille"), offers), None);
    assert_eq!(line_pack_named(None, offers), None);
}

#[test]
fn ac5_a_line_in_litres_to_an_offer_in_kilograms_without_the_weight_of_a_litre_does_not_convert() {
    // The butter has no weight of a litre: a volume does not convert to its mass.
    let plaque = offer_in("plaque", kilograms(1));
    let line_pack = line_pack_for(Some("l"), &plaque, std::slice::from_ref(&plaque));

    let priced = priced(
        &beurre(),
        plaque.pack().size(),
        line_pack.as_ref(),
        cents(960),
        2,
    );

    assert_eq!(
        priced,
        Err(PackDoesNotConvert {
            from: Dimension::Volume,
            to: Dimension::Mass,
        })
    );
}

#[test]
fn a_price_brought_to_a_pack_is_rounded_to_the_cent_half_away_from_zero() {
    // 0,333 € the kilogram times 5 kg is 1,665 €, rounded to 1,67 €; a discount below zero rounds
    // away from zero too: -0,333 € gives -1,67 €.
    let cagette = offer_in("cagette", kilograms(5));
    let kilogram = kilograms(1);
    for (price, expected) in [(333, 167), (-333, -167)] {
        let priced = price_in_the_pack(
            &citron_jaune(),
            cagette.pack().size(),
            Some(&kilogram),
            &Amount::of_euros(Ratio::of(price, 1000)),
            None,
        );
        assert_eq!(
            priced,
            Ok(PriceInThePack {
                price: cents(expected),
                packs: None,
            })
        );
    }
}

#[test]
fn a_line_in_grams_to_a_plaque_of_1_kg_is_a_thousand_grams_the_plaque() {
    // 0,0094 € the gram times 1 000 g is 9,40 € the plaque; 2 000 g are 2 plaques.
    let plaque = offer_in("plaque", kilograms(1));
    let line_pack = line_pack_for(Some("g"), &plaque, std::slice::from_ref(&plaque));

    let priced = price_in_the_pack(
        &beurre(),
        plaque.pack().size(),
        line_pack.as_ref(),
        &Amount::of_euros(Ratio::of(94, 10_000)),
        Some(&Ratio::from(2000)),
    );

    assert_eq!(line_pack, Some(grams(1)));
    assert_eq!(
        priced,
        Ok(PriceInThePack {
            price: cents(940),
            packs: Some(Ratio::from(2)),
        })
    );
}

#[test]
fn a_line_in_centilitres_to_a_brique_of_1_l_is_a_hundred_centilitres_the_brique() {
    // 0,01 € the centilitre times 100 cl is 1,00 € the brique; 600 cl are 6 briques.
    let milk = an_article()
        .named("Lait entier")
        .dosed_in(Unit::Millilitre)
        .build();
    let brique = offer_in("brique", litres(1));
    let line_pack = line_pack_for(Some("cl"), &brique, std::slice::from_ref(&brique));

    let priced = price_in_the_pack(
        &milk,
        brique.pack().size(),
        line_pack.as_ref(),
        &cents(1),
        Some(&Ratio::from(600)),
    );

    assert_eq!(line_pack, Some(Quantity::of(10, Unit::Millilitre)));
    assert_eq!(
        priced,
        Ok(PriceInThePack {
            price: cents(100),
            packs: Some(Ratio::from(6)),
        })
    );
}

#[test]
fn u_pc_and_unite_are_no_unit_and_count_in_packs_of_the_offer() {
    // "U" printed beside the butter's plaque is the plaque itself.
    let plaque = offer_in("plaque", kilograms(1));
    for printed in ["U", "u", "pc", "pcs", "unite", "unité"] {
        assert_eq!(pack_of_a_unit(printed), None, "{printed}");
        assert_eq!(
            line_pack_for(Some(printed), &plaque, std::slice::from_ref(&plaque)),
            None,
            "{printed}"
        );
    }
    let priced = priced(&beurre(), plaque.pack().size(), None, cents(960), 10);
    assert_eq!(
        priced,
        Ok(PriceInThePack {
            price: cents(960),
            packs: Some(Ratio::from(10)),
        })
    );
}
