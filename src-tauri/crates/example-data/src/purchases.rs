//! The purchases of the pastry shop of the mockups (mockups/m1.html, Achats, and the Prune A
//! mockups of M2): six suppliers, seventeen articles, their offers and their dated prices, the
//! articles of the drinks included. Every figure is an example.

use comptoir_kernel::{Amount, Quantity, Unit};
use uuid::Uuid;

use crate::day;
use crate::identifiers::{article_id, offer_id, purchase_price_id, supplier_id};
use crate::shapes::{
    ExampleArticle, ExampleArticleType, ExampleOffer, ExamplePurchasePrice, ExampleSupplier,
};

pub(crate) fn suppliers() -> Vec<ExampleSupplier> {
    let supplier = |id, name, note| ExampleSupplier { id, name, note };
    vec![
        supplier(
            supplier_id::GROSSISTE,
            "Grossiste exemple",
            Some("Livraison le mardi et le vendredi"),
        ),
        supplier(
            supplier_id::LAITERIE,
            "Laiterie exemple",
            Some("Minimum de commande : 60 €"),
        ),
        supplier(supplier_id::MINOTERIE, "Minoterie exemple", None),
        supplier(
            supplier_id::PRIMEUR,
            "Primeur exemple",
            Some("Au marché, le jeudi"),
        ),
        supplier(supplier_id::CHOCOLATIER, "Chocolatier exemple", None),
        supplier(supplier_id::EMBALLAGES, "Emballages exemple", None),
    ]
}

fn ingredient(id: Uuid, name: &'static str, piece_weight: Option<u32>) -> ExampleArticle {
    ExampleArticle {
        id,
        name,
        r#type: ExampleArticleType::Ingredient,
        unit: Unit::Gram,
        piece_weight: piece_weight.map(|grams| Quantity::of(grams, Unit::Gram)),
    }
}

pub(crate) fn articles() -> Vec<ExampleArticle> {
    vec![
        ingredient(article_id::CITRON_VERT, "Citron vert", Some(80)),
        ingredient(article_id::BEURRE, "Beurre doux 82 %", None),
        ingredient(article_id::FARINE, "Farine T55", None),
        ingredient(article_id::SUCRE, "Sucre semoule", None),
        ingredient(article_id::OEUFS, "Oeufs entiers liquides", None),
        ingredient(article_id::CITRON_JAUNE, "Citron jaune", Some(125)),
        ingredient(article_id::CHOCOLAT, "Chocolat noir 64 %", None),
        ExampleArticle {
            id: article_id::BOITE_A_TARTELETTE,
            name: "Boîte à tartelette",
            r#type: ExampleArticleType::Packaging,
            unit: Unit::Piece,
            piece_weight: None,
        },
        ExampleArticle {
            id: article_id::THE_VERT,
            name: "Thé vert en vrac",
            r#type: ExampleArticleType::ResoldAsItIs,
            unit: Unit::Gram,
            piece_weight: None,
        },
        // No offer, so no price: the entremets that uses it has an incomplete cost.
        ingredient(article_id::PUREE_DE_FRAMBOISE, "Purée de framboise", None),
        ExampleArticle {
            id: article_id::SACHET_KRAFT,
            name: "Sachet kraft",
            r#type: ExampleArticleType::Packaging,
            unit: Unit::Piece,
            piece_weight: None,
        },
        ExampleArticle {
            id: article_id::LIMONADE,
            name: "Limonade 33 cl",
            r#type: ExampleArticleType::ResoldAsItIs,
            unit: Unit::Piece,
            piece_weight: None,
        },
        // The articles of the drinks (CPT-14.14).
        ExampleArticle {
            id: article_id::LAIT_ENTIER,
            name: "Lait entier",
            r#type: ExampleArticleType::Ingredient,
            unit: Unit::Millilitre,
            piece_weight: None,
        },
        ExampleArticle {
            id: article_id::GOBELET,
            name: "Gobelet à emporter",
            r#type: ExampleArticleType::Packaging,
            unit: Unit::Piece,
            piece_weight: None,
        },
        ingredient(article_id::CAFE, "Café en grains", None),
        ingredient(article_id::CHOCOLAT_EN_POUDRE, "Chocolat en poudre", None),
        ingredient(article_id::MATCHA, "Thé matcha", None),
    ]
}

/// An offer: its pack as its name, its size and its unit.
fn offer(
    (id, article_id, supplier_id): (Uuid, Uuid, Uuid),
    (pack_name, size, unit): (&'static str, u32, Unit),
    is_preferred: bool,
) -> ExampleOffer {
    ExampleOffer {
        id,
        article_id,
        supplier_id,
        pack_size: Quantity::of(size, unit),
        pack_name,
        is_preferred,
    }
}

const PREFERRED: bool = true;

pub(crate) fn offers() -> Vec<ExampleOffer> {
    use article_id as article;
    use supplier_id as supplier;
    vec![
        offer(
            (
                offer_id::BEURRE_LAITERIE,
                article::BEURRE,
                supplier::LAITERIE,
            ),
            ("plaque", 1, Unit::Kilogram),
            PREFERRED,
        ),
        offer(
            (
                offer_id::BEURRE_GROSSISTE,
                article::BEURRE,
                supplier::GROSSISTE,
            ),
            ("carton", 10, Unit::Kilogram),
            !PREFERRED,
        ),
        offer(
            (offer_id::FARINE, article::FARINE, supplier::MINOTERIE),
            ("sac", 25, Unit::Kilogram),
            PREFERRED,
        ),
        offer(
            (offer_id::SUCRE, article::SUCRE, supplier::GROSSISTE),
            ("sac", 10, Unit::Kilogram),
            PREFERRED,
        ),
        offer(
            (offer_id::OEUFS, article::OEUFS, supplier::GROSSISTE),
            ("bidon", 2, Unit::Kilogram),
            PREFERRED,
        ),
        offer(
            (
                offer_id::CITRON_JAUNE,
                article::CITRON_JAUNE,
                supplier::PRIMEUR,
            ),
            ("cagette", 5, Unit::Kilogram),
            PREFERRED,
        ),
        offer(
            (offer_id::CHOCOLAT, article::CHOCOLAT, supplier::CHOCOLATIER),
            ("sac", 5, Unit::Kilogram),
            PREFERRED,
        ),
        offer(
            (
                offer_id::BOITE_A_TARTELETTE,
                article::BOITE_A_TARTELETTE,
                supplier::EMBALLAGES,
            ),
            ("lot", 100, Unit::Piece),
            PREFERRED,
        ),
        offer(
            (offer_id::THE_VERT, article::THE_VERT, supplier::GROSSISTE),
            ("sachet", 1, Unit::Kilogram),
            PREFERRED,
        ),
        offer(
            (
                offer_id::CITRON_VERT,
                article::CITRON_VERT,
                supplier::PRIMEUR,
            ),
            ("filet", 1, Unit::Kilogram),
            PREFERRED,
        ),
        offer(
            (
                offer_id::SACHET_KRAFT,
                article::SACHET_KRAFT,
                supplier::EMBALLAGES,
            ),
            ("lot", 500, Unit::Piece),
            PREFERRED,
        ),
        offer(
            (offer_id::LIMONADE, article::LIMONADE, supplier::GROSSISTE),
            ("pack", 24, Unit::Piece),
            PREFERRED,
        ),
        offer(
            (
                offer_id::LAIT_ENTIER,
                article::LAIT_ENTIER,
                supplier::LAITERIE,
            ),
            ("brique", 1, Unit::Litre),
            PREFERRED,
        ),
        offer(
            (offer_id::GOBELET, article::GOBELET, supplier::EMBALLAGES),
            ("lot", 100, Unit::Piece),
            PREFERRED,
        ),
        offer(
            (offer_id::CAFE, article::CAFE, supplier::GROSSISTE),
            ("sachet", 1, Unit::Kilogram),
            PREFERRED,
        ),
        offer(
            (
                offer_id::CHOCOLAT_EN_POUDRE,
                article::CHOCOLAT_EN_POUDRE,
                supplier::CHOCOLATIER,
            ),
            ("sac", 1, Unit::Kilogram),
            PREFERRED,
        ),
        offer(
            (offer_id::MATCHA, article::MATCHA, supplier::GROSSISTE),
            ("boîte", 100, Unit::Gram),
            PREFERRED,
        ),
    ]
}

/// The prices: the offer, the day it counts from and the amount of the pack in cents. A price added
/// later comes after the others, so that every identifier before it keeps its own.
const PRICES: [(Uuid, &str, u32); 23] = [
    (offer_id::BEURRE_LAITERIE, "2026-09-04", 895),
    (offer_id::BEURRE_LAITERIE, "2026-10-02", 910),
    (offer_id::BEURRE_LAITERIE, "2026-11-12", 940),
    (offer_id::BEURRE_GROSSISTE, "2026-10-20", 8900),
    // Dated the day after the set's today, which is the clock of its load and of its reading: it
    // waits, on an offer that is not preferred, so the cost of no recipe uses it.
    (offer_id::BEURRE_GROSSISTE, "2026-12-01", 9100),
    (offer_id::FARINE, "2026-11-03", 2300),
    (offer_id::SUCRE, "2026-11-03", 1350),
    (offer_id::OEUFS, "2026-10-20", 920),
    (offer_id::CITRON_JAUNE, "2026-11-17", 1600),
    (offer_id::CHOCOLAT, "2026-10-02", 7400),
    (offer_id::BOITE_A_TARTELETTE, "2026-09-08", 2800),
    (offer_id::THE_VERT, "2026-09-08", 3800),
    // 2,00 € / kg, which makes the tart complete.
    (offer_id::CITRON_VERT, "2026-11-17", 200),
    // 0,05 € a bag.
    (offer_id::SACHET_KRAFT, "2026-09-08", 2500),
    // 1,10 € a bottle.
    (offer_id::LIMONADE, "2026-11-03", 2640),
    // The drinks (CPT-14.14): 1,00 € the litre of milk, 0,12 € a cup, 25,00 € the kilogram of
    // coffee, 16,24 € that of chocolate powder, 13,00 € the tin of 100 g of matcha.
    (offer_id::LAIT_ENTIER, "2026-11-17", 100),
    (offer_id::GOBELET, "2026-11-03", 1200),
    (offer_id::CAFE, "2026-11-03", 2500),
    (offer_id::CHOCOLAT_EN_POUDRE, "2026-11-03", 1624),
    (offer_id::MATCHA, "2026-11-03", 1300),
    // The earlier prices the supplier report draws (CPT-15.5), each before the current price of its
    // offer, which stays: 2,80 € the kg of citron jaune, 13,90 € that of chocolat noir 64 % and
    // 1,29 € that of sucre semoule.
    (offer_id::CITRON_JAUNE, "2026-09-04", 1400),
    (offer_id::CHOCOLAT, "2026-09-04", 6950),
    (offer_id::SUCRE, "2026-09-08", 1290),
];

pub(crate) fn purchase_prices() -> Vec<ExamplePurchasePrice> {
    (1..)
        .zip(PRICES)
        .map(|(count, (offer_id, date, cents))| ExamplePurchasePrice {
            id: purchase_price_id(count),
            offer_id,
            date: day(date),
            amount: Amount::of_cents(cents),
        })
        .collect()
}
