//! The cases of the TypeScript that compute the unit price of an article (removed in CPT-06.20),
//! each kept. Example articles, packs and prices: every expected value is computed by hand, in the
//! description of its row, and written as cents or as the fraction of euros a reader can check.

use comptoir_kernel::{Amount, Dimension, Quantity, Ratio, Unit};
use comptoir_purchasing::testing::{ArticleBuilder, a_purchase_price, an_article, an_offer};
use comptoir_purchasing::{
    ArticlePriced, NoUnitPriceReason, Offer, PurchasePrice, reference_quantity_of, unit_price_of,
};

fn grams(value: i64) -> Quantity {
    Quantity::of(value, Unit::Gram)
}

fn kilograms(value: i64) -> Quantity {
    Quantity::of(value, Unit::Kilogram)
}

fn litres(value: i64) -> Quantity {
    Quantity::of(value, Unit::Litre)
}

fn pieces(value: i64) -> Quantity {
    Quantity::of(value, Unit::Piece)
}

fn cents(value: i64) -> Amount {
    Amount::of_cents(value)
}

fn euros_as(numerator: i64, denominator: i64) -> Amount {
    Amount::of_euros(Ratio::of(numerator, denominator))
}

fn one_kilogram() -> Quantity {
    kilograms(1)
}

fn one_litre() -> Quantity {
    litres(1)
}

fn one_piece() -> Quantity {
    pieces(1)
}

fn sixty_grams_a_piece() -> Quantity {
    grams(60)
}

fn a_litre_weighs_1030_grams() -> Quantity {
    grams(1030)
}

fn dosed_in(unit: Unit) -> ArticleBuilder {
    an_article().dosed_in(unit)
}

fn pack_of(size: Quantity) -> Offer {
    an_offer().packed_by(size).preferred().build()
}

fn at(amount: Amount) -> PurchasePrice {
    a_purchase_price().of(amount).build()
}

#[test]
fn the_reference_quantity_of_an_article_dosed_in_a_unit_is_one_of_the_unit_a_price_is_read_in() {
    for (what, unit, expected) in [
        ("grams", Unit::Gram, one_kilogram()),
        ("kilograms", Unit::Kilogram, one_kilogram()),
        ("millilitres", Unit::Millilitre, one_litre()),
        ("litres", Unit::Litre, one_litre()),
        ("pieces", Unit::Piece, one_piece()),
    ] {
        assert_eq!(
            reference_quantity_of(&dosed_in(unit).build()),
            expected,
            "{what}"
        );
    }
}

#[test]
fn the_unit_price_of_an_article_is_the_amount_of_its_pack_over_the_pack_brought_to_its_reference_quantity()
 {
    let rows = [
        (
            "CPT-06.4 AC2: a pack of 10 kg at 89,00 € for an article dosed in grams is 89,00 / 10 = 8,90 € per kg",
            dosed_in(Unit::Gram),
            kilograms(10),
            cents(8900),
            cents(890),
            one_kilogram(),
        ),
        (
            "a pack of 500 g at 4,70 € for an article dosed in kilograms is 4,70 / 0,5 = 9,40 € per kg",
            dosed_in(Unit::Kilogram),
            grams(500),
            cents(470),
            cents(940),
            one_kilogram(),
        ),
        (
            "a tray of 30 pieces at 6,60 € for an article dosed in pieces is 6,60 / 30 = 0,22 € per piece",
            dosed_in(Unit::Piece),
            pieces(30),
            cents(660),
            cents(22),
            one_piece(),
        ),
        (
            "a pack of 750 ml at 3,00 € for an article dosed in litres is 3,00 / 0,75 = 4,00 € per litre",
            dosed_in(Unit::Litre),
            Quantity::of(750, Unit::Millilitre),
            cents(300),
            cents(400),
            one_litre(),
        ),
        (
            "a pack of 30 pieces at 6,60 € for an article dosed in grams, 60 g a piece, is 6,60 € for 1,8 kg: 660/180 = 11/3 € per kg, never rounded",
            dosed_in(Unit::Gram).with_piece_weight(sixty_grams_a_piece()),
            pieces(30),
            cents(660),
            euros_as(11, 3),
            one_kilogram(),
        ),
        (
            "a pack of 3 kg at 9,00 € for an article dosed in pieces, 60 g a piece, is 9,00 € for 3000 / 60 = 50 pieces: 0,18 € per piece",
            dosed_in(Unit::Piece).with_piece_weight(sixty_grams_a_piece()),
            kilograms(3),
            cents(900),
            cents(18),
            one_piece(),
        ),
        (
            "a pack of 1 l at 2,06 € for an article dosed in grams, 1 030 g a litre, is 2,06 € for 1,03 kg: 2,00 € per kg",
            dosed_in(Unit::Gram).with_litre_weight(a_litre_weighs_1030_grams()),
            litres(1),
            cents(206),
            cents(200),
            one_kilogram(),
        ),
        (
            "a pack of 5 kg at 10,30 € for an article dosed in millilitres, 1 030 g a litre, is 10,30 € for 5000/1030 = 500/103 l: 10,30 x 103 / 500 = 10609/5000 € per litre (2,1218 €)",
            dosed_in(Unit::Millilitre).with_litre_weight(a_litre_weighs_1030_grams()),
            kilograms(5),
            cents(1030),
            euros_as(10609, 5000),
            one_litre(),
        ),
        (
            "a pack of 1 l at 2,06 € for an article dosed in grams that has both weights goes through the weight of a litre, 2,06 € for 1,03 kg: 2,00 € per kg",
            dosed_in(Unit::Gram)
                .with_piece_weight(sixty_grams_a_piece())
                .with_litre_weight(a_litre_weighs_1030_grams()),
            litres(1),
            cents(206),
            cents(200),
            one_kilogram(),
        ),
        (
            "a pack of 30 pieces at 6,60 € for an article dosed in grams that has both weights, 60 g a piece and 1 030 g a litre, goes through the weight of a piece, 6,60 € for 1,8 kg: 660/180 = 11/3 € per kg",
            dosed_in(Unit::Gram)
                .with_piece_weight(sixty_grams_a_piece())
                .with_litre_weight(a_litre_weighs_1030_grams()),
            pieces(30),
            cents(660),
            euros_as(11, 3),
            one_kilogram(),
        ),
        (
            "a pack of 3 kg at 9,00 € for an article dosed in pieces that has both weights, 60 g a piece and 1 030 g a litre, goes through the weight of a piece, 9,00 € for 3000 / 60 = 50 pieces: 0,18 € per piece",
            dosed_in(Unit::Piece)
                .with_piece_weight(sixty_grams_a_piece())
                .with_litre_weight(a_litre_weighs_1030_grams()),
            kilograms(3),
            cents(900),
            cents(18),
            one_piece(),
        ),
        (
            "a pack of 5 kg at 10,30 € for an article dosed in millilitres that has both weights goes through the weight of a litre, 10,30 € for 500/103 l: 10609/5000 € per litre",
            dosed_in(Unit::Millilitre)
                .with_piece_weight(sixty_grams_a_piece())
                .with_litre_weight(a_litre_weighs_1030_grams()),
            kilograms(5),
            cents(1030),
            euros_as(10609, 5000),
            one_litre(),
        ),
        (
            "a price of zero, a free sample, is a unit price of zero: 0 / 10 = 0,00 € per kg",
            dosed_in(Unit::Gram),
            kilograms(10),
            Amount::zero(),
            Amount::zero(),
            one_kilogram(),
        ),
    ];
    for (case, article, pack_size, amount, expected, per) in rows {
        let (offer, price) = (pack_of(pack_size), at(amount));

        assert_eq!(
            unit_price_of(&article.build(), Some(&offer), Some(&price)),
            Ok(ArticlePriced {
                amount: expected,
                per,
                offer: offer.clone(),
                price: price.clone(),
            }),
            "{case}"
        );
    }
}

#[test]
fn an_article_without_an_offer_has_none_and_the_reason_is_that_it_has_no_offer() {
    assert_eq!(
        unit_price_of(&dosed_in(Unit::Gram).build(), None, None),
        Err(NoUnitPriceReason::NoOffer)
    );
}

#[test]
fn an_article_whose_preferred_offer_has_no_price_has_none_and_the_reason_is_that_it_has_no_price() {
    assert_eq!(
        unit_price_of(
            &dosed_in(Unit::Gram).build(),
            Some(&pack_of(kilograms(10))),
            None
        ),
        Err(NoUnitPriceReason::NoPrice)
    );
}

// One row per conversion an article may lack. The last four have a weight, which is not the one
// their pack needs: between a volume and pieces no article holds a conversion, and none is
// chained through the mass.
#[test]
fn an_article_whose_pack_does_not_convert_has_none_and_the_reason_names_the_conversion_that_is_missing()
 {
    let rows = [
        (
            "in pieces for an article dosed in grams without the weight of a piece",
            dosed_in(Unit::Gram),
            pieces(30),
            (Dimension::Piece, Dimension::Mass),
        ),
        (
            "in kilograms for an article dosed in pieces without the weight of a piece",
            dosed_in(Unit::Piece),
            kilograms(3),
            (Dimension::Mass, Dimension::Piece),
        ),
        (
            "in litres for an article dosed in grams without the weight of a litre",
            dosed_in(Unit::Gram),
            litres(1),
            (Dimension::Volume, Dimension::Mass),
        ),
        (
            "in kilograms for an article dosed in millilitres without the weight of a litre",
            dosed_in(Unit::Millilitre),
            kilograms(5),
            (Dimension::Mass, Dimension::Volume),
        ),
        (
            "in pieces for an article dosed in grams that has the weight of a litre alone",
            dosed_in(Unit::Gram).with_litre_weight(a_litre_weighs_1030_grams()),
            pieces(30),
            (Dimension::Piece, Dimension::Mass),
        ),
        (
            "in litres for an article dosed in grams that has the weight of a piece alone",
            dosed_in(Unit::Gram).with_piece_weight(sixty_grams_a_piece()),
            litres(1),
            (Dimension::Volume, Dimension::Mass),
        ),
        (
            "in litres for an article dosed in pieces, even with both weights",
            dosed_in(Unit::Piece)
                .with_piece_weight(sixty_grams_a_piece())
                .with_litre_weight(a_litre_weighs_1030_grams()),
            litres(1),
            (Dimension::Volume, Dimension::Piece),
        ),
        (
            "in pieces for an article dosed in litres, even with both weights",
            dosed_in(Unit::Litre)
                .with_piece_weight(sixty_grams_a_piece())
                .with_litre_weight(a_litre_weighs_1030_grams()),
            pieces(30),
            (Dimension::Piece, Dimension::Volume),
        ),
    ];
    for (what, article, pack_size, (from, to)) in rows {
        assert_eq!(
            unit_price_of(
                &article.build(),
                Some(&pack_of(pack_size)),
                Some(&at(cents(660)))
            ),
            Err(NoUnitPriceReason::PackDoesNotConvert { from, to }),
            "{what}"
        );
    }
}
