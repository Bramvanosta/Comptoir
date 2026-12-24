//! The purchases of the pastry shop of the mockups (mockups/m1.html, Achats, and the Prune A
//! mockups of M2): six suppliers, seventeen articles, their offers and their dated prices, the
//! articles of the drinks included, and the facts of the label of each ingredient and product
//! resold but the citron vert (AL). Every figure is an example.

use comptoir_kernel::{Amount, Quantity, Ratio, Unit};
use uuid::Uuid;

use crate::day;
use crate::identifiers::{article_id, offer_id, purchase_price_id, supplier_id};
use crate::shapes::{
    ExampleAllergen, ExampleAllergens, ExampleArticle, ExampleArticleType, ExampleCereal,
    ExampleNutrition, ExampleOffer, ExamplePurchasePrice, ExampleSupplier, ExampleValuesSource,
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

/// The facts of an article for its label, typed on the day of the set from its supplier's label
/// (AL, CPT-26.15): its allergens, its traces, its name on the label and its values per 100 g.
/// Every figure is an example, round and plausible, taken from no product's label.
struct Facts {
    contained: &'static [ExampleAllergen],
    traces: &'static [ExampleAllergen],
    /// The cereals that bring its gluten, if it contains any. No article of the set contains
    /// nuts: the chocolate may only, a trace, whose kind its label does not say.
    cereals: &'static [ExampleCereal],
    /// None for its name.
    label_name: Option<&'static str>,
    /// Energy in kcal, then fat, saturates, carbohydrate, sugars, protein and salt in grams, each
    /// per 100 g, written as a person types them.
    per_100_g: [&'static str; 7],
    /// The preferred offer of the article on the day they were typed, none for an article without
    /// an offer.
    offer_id: Option<Uuid>,
}

/// The day the facts of every article typed were typed: the day of the set.
const TYPED_ON: &str = "2026-11-30";

fn value(text: &str) -> Ratio {
    Ratio::parse(text).expect("a value of the example data is a decimal number")
}

fn typed(article: ExampleArticle, facts: Facts) -> ExampleArticle {
    let [energy, fat, saturates, carbohydrate, sugars, protein, salt] = facts.per_100_g.map(value);
    ExampleArticle {
        allergens: Some(ExampleAllergens {
            contained: facts.contained.to_vec(),
            traces: facts.traces.to_vec(),
            cereals: if facts.contained.contains(&ExampleAllergen::Gluten) {
                facts.cereals.to_vec()
            } else {
                Vec::new()
            },
            nuts: Vec::new(),
        }),
        nutrition: Some(ExampleNutrition {
            energy,
            fat,
            saturates,
            carbohydrate,
            sugars,
            protein,
            salt,
            source: ExampleValuesSource::SupplierLabel,
            date: day(TYPED_ON),
            offer_id: facts.offer_id,
        }),
        label_name: facts.label_name,
        ..article
    }
}

/// An article, its facts for the label not typed.
fn article(id: Uuid, name: &'static str, r#type: ExampleArticleType, unit: Unit) -> ExampleArticle {
    ExampleArticle {
        id,
        name,
        r#type,
        unit,
        piece_weight: None,
        allergens: None,
        nutrition: None,
        label_name: None,
    }
}

fn ingredient(id: Uuid, name: &'static str, piece_weight: Option<u32>) -> ExampleArticle {
    ExampleArticle {
        piece_weight: piece_weight.map(|grams| Quantity::of(grams, Unit::Gram)),
        ..article(id, name, ExampleArticleType::Ingredient, Unit::Gram)
    }
}

const NONE: &[ExampleAllergen] = &[];

pub(crate) fn articles() -> Vec<ExampleArticle> {
    use ExampleAllergen::{Eggs, Gluten, Milk, Nuts, Soybeans};
    use ExampleArticleType::{Packaging, ResoldAsItIs};
    vec![
        // Neither allergens nor values typed, no name on the label: the tart that holds it is to
        // complete (AL).
        ingredient(article_id::CITRON_VERT, "Citron vert", Some(80)),
        typed(
            ingredient(article_id::BEURRE, "Beurre doux 82 %", None),
            Facts {
                contained: &[Milk],
                traces: NONE,
                cereals: &[],
                label_name: Some("*beurre*"),
                per_100_g: ["745", "82", "52", "0,7", "0,7", "0,7", "0,02"],
                offer_id: Some(offer_id::BEURRE_LAITERIE),
            },
        ),
        typed(
            ingredient(article_id::FARINE, "Farine T55", None),
            Facts {
                contained: &[Gluten],
                traces: NONE,
                cereals: &[ExampleCereal::Wheat],
                label_name: Some("farine de *blé*"),
                per_100_g: ["349", "1,2", "0,2", "72", "1,5", "10", "0"],
                offer_id: Some(offer_id::FARINE),
            },
        ),
        typed(
            ingredient(article_id::SUCRE, "Sucre semoule", None),
            Facts {
                contained: NONE,
                traces: NONE,
                cereals: &[],
                label_name: Some("sucre"),
                per_100_g: ["400", "0", "0", "100", "100", "0", "0"],
                offer_id: Some(offer_id::SUCRE),
            },
        ),
        typed(
            ingredient(article_id::OEUFS, "Oeufs entiers liquides", None),
            Facts {
                contained: &[Eggs],
                traces: NONE,
                cereals: &[],
                label_name: Some("*œufs*"),
                per_100_g: ["140", "9,8", "2,8", "0,8", "0,8", "12,5", "0,35"],
                offer_id: Some(offer_id::OEUFS),
            },
        ),
        typed(
            ingredient(article_id::CITRON_JAUNE, "Citron jaune", Some(125)),
            Facts {
                contained: NONE,
                traces: NONE,
                cereals: &[],
                label_name: Some("jus de citron"),
                per_100_g: ["29", "0,3", "0", "3", "2,5", "1,1", "0"],
                offer_id: Some(offer_id::CITRON_JAUNE),
            },
        ),
        typed(
            ingredient(article_id::CHOCOLAT, "Chocolat noir 64 %", None),
            Facts {
                contained: &[Soybeans, Milk],
                traces: &[Nuts],
                cereals: &[],
                label_name: Some(
                    "chocolat noir 64 % (pâte de cacao, sucre, beurre de cacao, émulsifiant : \
                     lécithine de *soja*, *lait* entier en poudre)",
                ),
                per_100_g: ["565", "41", "25", "38", "34", "8,1", "0,02"],
                offer_id: Some(offer_id::CHOCOLAT),
            },
        ),
        article(
            article_id::BOITE_A_TARTELETTE,
            "Boîte à tartelette",
            Packaging,
            Unit::Piece,
        ),
        typed(
            article(
                article_id::THE_VERT,
                "Thé vert en vrac",
                ResoldAsItIs,
                Unit::Gram,
            ),
            Facts {
                contained: NONE,
                traces: NONE,
                cereals: &[],
                label_name: None,
                per_100_g: ["290", "2", "0,3", "40", "0", "25", "0,01"],
                offer_id: Some(offer_id::THE_VERT),
            },
        ),
        // No offer, so no price: the entremets that uses it has an incomplete cost. Its values come
        // from its label all the same, which names no offer.
        typed(
            ingredient(article_id::PUREE_DE_FRAMBOISE, "Purée de framboise", None),
            Facts {
                contained: NONE,
                traces: NONE,
                cereals: &[],
                label_name: Some("framboise"),
                per_100_g: ["50", "0,3", "0", "10", "10", "1", "0"],
                offer_id: None,
            },
        ),
        article(
            article_id::SACHET_KRAFT,
            "Sachet kraft",
            Packaging,
            Unit::Piece,
        ),
        typed(
            article(
                article_id::LIMONADE,
                "Limonade 33 cl",
                ResoldAsItIs,
                Unit::Piece,
            ),
            Facts {
                contained: NONE,
                traces: NONE,
                cereals: &[],
                label_name: None,
                per_100_g: ["40", "0", "0", "10", "10", "0", "0"],
                offer_id: Some(offer_id::LIMONADE),
            },
        ),
        // The articles of the drinks (CPT-14.14). The set gives no weight of a litre of milk: its
        // lines in millilitres count in no value.
        typed(
            article(
                article_id::LAIT_ENTIER,
                "Lait entier",
                ExampleArticleType::Ingredient,
                Unit::Millilitre,
            ),
            Facts {
                contained: &[Milk],
                traces: NONE,
                cereals: &[],
                label_name: Some("*lait* entier"),
                per_100_g: ["65", "3,6", "2,3", "4,8", "4,8", "3,2", "0,1"],
                offer_id: Some(offer_id::LAIT_ENTIER),
            },
        ),
        article(
            article_id::GOBELET,
            "Gobelet à emporter",
            Packaging,
            Unit::Piece,
        ),
        typed(
            ingredient(article_id::CAFE, "Café en grains", None),
            Facts {
                contained: NONE,
                traces: NONE,
                cereals: &[],
                label_name: None,
                per_100_g: ["350", "15", "6", "30", "7", "13", "0,01"],
                offer_id: Some(offer_id::CAFE),
            },
        ),
        typed(
            ingredient(article_id::CHOCOLAT_EN_POUDRE, "Chocolat en poudre", None),
            Facts {
                contained: NONE,
                traces: &[Milk],
                cereals: &[],
                label_name: None,
                per_100_g: ["400", "6", "3,5", "75", "70", "6", "0,1"],
                offer_id: Some(offer_id::CHOCOLAT_EN_POUDRE),
            },
        ),
        typed(
            ingredient(article_id::MATCHA, "Thé matcha", None),
            Facts {
                contained: NONE,
                traces: NONE,
                cereals: &[],
                label_name: None,
                per_100_g: ["320", "5", "1", "40", "0", "30", "0,01"],
                offer_id: Some(offer_id::MATCHA),
            },
        ),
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
