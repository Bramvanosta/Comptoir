//! The operations of the comparison of offers and of a price's last change on Purchasing, Recipes
//! and the venue's stores of Profitability in memory, composed as the application composes them
//! (CPT-15.9): the example data set read on its today, the channel shown the first created and
//! labour included, as a station that chose neither reads them. The words are those of the mockups
//! `Article-comparer-offres` and `Article-hausse`, the figures those of the reference cases of a
//! price that changes. Examples of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod costs_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod full_costs_support;

use comptoir_example_data::{article_id, channel_id, offer_id, supplier_id};
use comptoir_journal::testing::at_once;
use comptoir_kernel::{Amount, Quantity, Unit};
use comptoir_lib::commands::{
    ShownOn, compare_offers_of_article_inner, read_last_price_change_of_article_inner,
};
use comptoir_lib::contract::{
    CalloutTone, CountedParts, ErrorDto, FigureShown, ShownOfferComparison, ShownPriceChange, Tone,
    Toned,
};
use comptoir_purchasing::testing::{a_purchase_price, a_variant, an_article, an_offer};
use costs_support::{Kept, the_example_set_with_its_steps};
use full_costs_support::{StationOfM2, venue_of_the_set};
use uuid::Uuid;

/// The day the comparison is read on, the today of the example data set.
const TODAY: &str = "2026-11-30";

/// What a station that chose no channel and kept labour reads the comparison on.
const AS_THE_STATION_KEEPS: ShownOn = ShownOn {
    channel_id: None,
    counted_parts: CountedParts::ALL,
};

fn station_of(kept: Kept) -> StationOfM2 {
    StationOfM2::of(kept.on(TODAY), venue_of_the_set(), TODAY)
}

fn the_example_station() -> StationOfM2 {
    station_of(the_example_set_with_its_steps())
}

fn toned(shown: &str, tone: Tone) -> Toned {
    Toned {
        shown: shown.to_string(),
        tone,
    }
}

/// The butter's offers compared, Grossiste exemple's carton selected, on a channel.
fn the_carton_compared(station: &StationOfM2, shown_on: ShownOn) -> ShownOfferComparison {
    at_once(compare_offers_of_article_inner(
        &station.ports(),
        article_id::BEURRE,
        Some(offer_id::BEURRE_GROSSISTE),
        shown_on,
    ))
    .expect("the comparison")
}

fn the_butters_last_change(station: &StationOfM2) -> Option<ShownPriceChange> {
    at_once(read_last_price_change_of_article_inner(
        &station.ports(),
        article_id::BEURRE,
        CountedParts::ALL,
    ))
    .expect("the last change")
}

/// CPT-15.9 AC1: the butter's two offers, Laiterie exemple's plaque first and retained, the carton
/// 5,3 % less per kg, and what retaining it would change.
#[test]
fn cpt_15_9_ac1_the_butters_offers_compared_with_the_carton_selected() {
    let station = the_example_station();

    let comparison = the_carton_compared(&station, AS_THE_STATION_KEEPS);

    assert_eq!(comparison.name, "Beurre doux 82 %");
    assert_eq!(comparison.subtitle, "Comparer les offres, 2 offres");
    assert_eq!(comparison.offers_shown, "2");
    let [laiterie, grossiste] = comparison.offers.as_slice() else {
        panic!("two offers: {:?}", comparison.offers);
    };
    assert_eq!(
        (
            laiterie.supplier_name.as_str(),
            laiterie.supplier_said.as_str(),
            laiterie.pack.as_str(),
            laiterie.detail.as_str(),
        ),
        (
            "Laiterie exemple",
            "Offre retenue",
            "Plaque de 1 kg",
            "plaque de 1 kg \u{E0} 9,40\u{A0}\u{20AC}",
        )
    );
    assert_eq!(
        (
            laiterie.price.as_deref(),
            laiterie.per.as_deref(),
            laiterie.price_since.as_deref(),
            laiterie.difference.clone(),
            laiterie.is_preferred,
            laiterie.is_selected,
        ),
        (
            Some("9,40\u{A0}\u{20AC}"),
            Some("/ kg"),
            Some("depuis le 12 nov."),
            Some(toned("Retenue", Tone::Good)),
            true,
            false,
        )
    );
    assert_eq!(
        (
            grossiste.supplier_name.as_str(),
            grossiste.supplier_said.as_str(),
            grossiste.pack.as_str(),
            grossiste.detail.as_str(),
            grossiste.price.as_deref(),
            grossiste.per.as_deref(),
            grossiste.price_since.as_deref(),
            grossiste.difference.clone(),
            grossiste.is_selected,
        ),
        (
            "Grossiste exemple",
            "Livraison le mardi et le vendredi",
            "Carton de 10 kg",
            "carton de 10 kg \u{E0} 89,00\u{A0}\u{20AC}",
            Some("8,90\u{A0}\u{20AC}"),
            Some("/ kg"),
            Some("depuis le 20 oct."),
            Some(toned("-5,3\u{A0}%", Tone::Good)),
            true,
        )
    );
    assert_eq!(
        comparison.selected_said,
        "Carton de 10 kg, 8,90\u{A0}\u{20AC} / kg"
    );
    let if_chosen = comparison.if_chosen.expect("what retaining it changes");
    assert_eq!(
        if_chosen.figure,
        Some(FigureShown {
            value: "0,50\u{A0}\u{20AC}".to_string(),
            unit: "de moins par kg".to_string(),
        })
    );
    assert_eq!(
        if_chosen.said,
        "7 recettes moins ch\u{E8}res, aucune ne passe sous son objectif."
    );
}

/// The line of a recipe if the carton is retained: its cost, today's and its rate.
fn line_of<'a>(comparison: &'a ShownOfferComparison, name: &str) -> (&'a str, &'a str, &'a Toned) {
    let if_chosen = comparison
        .if_chosen
        .as_ref()
        .expect("what retaining it changes");
    let recipe = if_chosen
        .recipes
        .iter()
        .find(|recipe| recipe.name == name)
        .unwrap_or_else(|| panic!("{name} among {:?}", if_chosen.recipes));
    (&recipe.cost_shown, &recipe.before_shown, &recipe.rate)
}

/// CPT-15.9 AC2: on Salon de thé, the seven recipes whose cost changes, the tart at its target, the
/// financier not sold there, the two bases said so.
#[test]
fn cpt_15_9_ac2_the_recipes_if_the_carton_is_retained_on_salon_de_the() {
    let station = the_example_station();

    let comparison = the_carton_compared(&station, AS_THE_STATION_KEEPS);

    let if_chosen = comparison
        .if_chosen
        .as_ref()
        .expect("what retaining it changes");
    assert_eq!(if_chosen.title, "Si tu retiens Grossiste exemple");
    assert_eq!(if_chosen.recipes_shown, "7 recettes");
    assert_eq!(if_chosen.channel_name.as_deref(), Some("Salon de th\u{E9}"));
    let names: Vec<&str> = if_chosen
        .recipes
        .iter()
        .map(|recipe| recipe.name.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "Tartelette citron meringu\u{E9}e",
            "Cookie chocolat noisette",
            "Financier noisette",
            "Paris-brest individuel",
            "Formule brunch",
            "P\u{E2}te sucr\u{E9}e",
            "Cr\u{E8}me citron",
        ],
        "the recipes sold by the piece, then the bases"
    );
    assert_eq!(
        line_of(&comparison, "Tartelette citron meringu\u{E9}e"),
        (
            "3,73\u{A0}\u{20AC} / pi\u{E8}ce",
            "3,74\u{A0}\u{20AC} avant",
            &toned("40,5\u{A0}%", Tone::Good)
        )
    );
    assert_eq!(
        line_of(&comparison, "Financier noisette"),
        (
            "0,70\u{A0}\u{20AC} / pi\u{E8}ce",
            "0,71\u{A0}\u{20AC} avant",
            &toned("Pas vendue ici", Tone::Muted)
        )
    );
    assert_eq!(
        line_of(&comparison, "P\u{E2}te sucr\u{E9}e").2,
        &toned("base", Tone::Muted)
    );
    assert_eq!(
        line_of(&comparison, "Cr\u{E8}me citron").2,
        &toned("base", Tone::Muted)
    );
    assert_eq!(
        line_of(&comparison, "Paris-brest individuel").2,
        &toned("31,7\u{A0}%", Tone::Bad)
    );
}

/// CPT-15.9 AC2: on Marché, which a station chose, the rates are those of Marché, the tart under
/// its target and the financier sold there.
#[test]
fn cpt_15_9_ac2_on_marche_the_rates_are_those_of_marche() {
    let station = the_example_station();

    let comparison = the_carton_compared(
        &station,
        ShownOn {
            channel_id: Some(channel_id::MARCHE),
            counted_parts: CountedParts::ALL,
        },
    );

    let if_chosen = comparison
        .if_chosen
        .as_ref()
        .expect("what retaining it changes");
    assert_eq!(if_chosen.channel_name.as_deref(), Some("March\u{E9}"));
    assert_eq!(
        line_of(&comparison, "Tartelette citron meringu\u{E9}e").2,
        &toned("12,2\u{A0}%", Tone::Bad)
    );
    assert_eq!(
        line_of(&comparison, "Financier noisette").2,
        &toned("44,1\u{A0}%", Tone::Good)
    );
    assert_eq!(
        line_of(&comparison, "Paris-brest individuel").2,
        &toned("Pas vendue ici", Tone::Muted)
    );
}

/// CPT-15.9: an offer at the unit price of the preferred one changes no recipe: Profitability
/// answers the seven recipes that reach the butter, none of whose cost changes, and none is counted.
#[test]
fn cpt_15_9_an_offer_at_the_same_unit_price_changes_no_recipe() {
    let seau = Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0b51);
    let station = station_of(
        the_example_set_with_its_steps()
            .holding_offer(
                an_offer()
                    .with_id(seau.into())
                    .of_article(article_id::BEURRE.into())
                    .from_supplier(supplier_id::GROSSISTE.into())
                    .in_a_pack_named("seau")
                    .packed_by(Quantity::of(5, Unit::Kilogram))
                    .build(),
            )
            .holding_purchase_price(
                a_purchase_price()
                    .with_id(Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0d51).into())
                    .of_offer(seau.into())
                    .dated("2026-11-02")
                    .of(Amount::parse("47").expect("an example amount"))
                    .build(),
            ),
    );

    let comparison = at_once(compare_offers_of_article_inner(
        &station.ports(),
        article_id::BEURRE,
        Some(seau),
        AS_THE_STATION_KEEPS,
    ))
    .expect("the comparison");

    let selected = comparison
        .offers
        .iter()
        .find(|offer| offer.is_selected)
        .expect("the seau");
    assert_eq!(
        selected.difference,
        Some(toned("m\u{EA}me prix", Tone::Muted))
    );
    let if_chosen = comparison.if_chosen.expect("what retaining it changes");
    assert_eq!(
        (
            if_chosen.recipes_shown.as_str(),
            if_chosen.recipes.len(),
            if_chosen.figure,
            if_chosen.said.as_str(),
        ),
        (
            "aucune recette",
            0,
            None,
            "Aucune recette ne change de co\u{FB}t."
        )
    );
}

/// The example block of butter of 2 kg.
const BLOC: Uuid = Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0b52);

/// A station with one more offer of the butter at Grossiste exemple, a block of 2 kg, and its
/// prices: each its identifier, its day and its amount.
fn with_a_block(prices: &[(u128, &str, &str)]) -> StationOfM2 {
    let mut kept = the_example_set_with_its_steps().holding_offer(
        an_offer()
            .with_id(BLOC.into())
            .of_article(article_id::BEURRE.into())
            .from_supplier(supplier_id::GROSSISTE.into())
            .in_a_pack_named("bloc")
            .packed_by(Quantity::of(2, Unit::Kilogram))
            .build(),
    );
    for (identifier, day, euros) in prices {
        kept = kept.holding_purchase_price(
            a_purchase_price()
                .with_id(Uuid::from_u128(*identifier).into())
                .of_offer(BLOC.into())
                .dated(day)
                .of(Amount::parse(euros).expect("an example amount"))
                .build(),
        );
    }
    station_of(kept)
}

/// The butter's offers compared, the block selected, on the channel and with the labour a station
/// keeps.
fn the_block_compared(station: &StationOfM2, shown_on: ShownOn) -> ShownOfferComparison {
    at_once(compare_offers_of_article_inner(
        &station.ports(),
        article_id::BEURRE,
        Some(BLOC),
        shown_on,
    ))
    .expect("the comparison")
}

/// The offer selected when the comparison of an article opens without one, on a station.
fn selected_without_a_choice(station: &StationOfM2, article: Uuid) -> Result<String, ErrorDto> {
    let comparison = at_once(compare_offers_of_article_inner(
        &station.ports(),
        article,
        None,
        AS_THE_STATION_KEEPS,
    ))?;
    Ok(comparison
        .offers
        .into_iter()
        .find(|offer| offer.is_selected)
        .expect("an offer selected")
        .offer_id)
}

/// CPT-15.1: opened from the inspector of an article, without an offer chosen, the comparison
/// selects the cheapest offer that is not the preferred one: the carton; a free sample is no place
/// to buy and is passed over; a block cheaper than the carton is the one; an article with one
/// offer selects it, and one without an offer is refused.
#[test]
fn cpt_15_1_without_an_offer_chosen_the_cheapest_other_offer_is_selected() {
    let free_sample =
        with_a_block(&[(0x0000_0000_0000_4000_8000_0000_0000_0d55, "2026-11-02", "0")]);
    let cheaper_block = with_a_block(&[(
        0x0000_0000_0000_4000_8000_0000_0000_0d56,
        "2026-11-02",
        "16",
    )]);
    let example = the_example_station();
    let without_an_offer = Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0a02);
    let with_an_article_without_an_offer = station_of(
        the_example_set_with_its_steps().holding_article(
            an_article()
                .with_id(without_an_offer.into())
                .named("Vanille exemple")
                .dosed_in(Unit::Gram)
                .build(),
        ),
    );

    assert_eq!(
        selected_without_a_choice(&example, article_id::BEURRE),
        Ok(offer_id::BEURRE_GROSSISTE.to_string())
    );
    assert_eq!(
        selected_without_a_choice(&free_sample, article_id::BEURRE),
        Ok(offer_id::BEURRE_GROSSISTE.to_string())
    );
    assert_eq!(
        selected_without_a_choice(&cheaper_block, article_id::BEURRE),
        Ok(BLOC.to_string())
    );
    assert_eq!(
        selected_without_a_choice(&example, article_id::FARINE),
        Ok(offer_id::FARINE.to_string())
    );
    assert_eq!(
        selected_without_a_choice(&with_an_article_without_an_offer, without_an_offer),
        Err(ErrorDto::UnknownOffer {
            message: "The article has no offer.".to_string(),
        })
    );
}

/// An offer of an article of the tests of the offer a comparison opens on: its last digits, its
/// supplier, its pack, its size in kilograms, whether it is the article's preferred offer, its
/// variant and whether it is the preferred offer of that variant, and its price, if any.
struct Offered {
    id: u128,
    supplier: Uuid,
    pack: &'static str,
    kilograms: u32,
    is_preferred: bool,
    variant: Option<(u128, bool)>,
    euros: Option<&'static str>,
}

/// An identifier of the tests of the offer a comparison opens on, by its last digits.
fn example_id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 + last)
}

/// The example set with one more article, "Praliné exemple", its variants, each its last digits
/// and its name, and its offers, each priced on 2 November 2026.
fn with_an_article(article: u128, variants: &[(u128, &str)], offers: &[Offered]) -> StationOfM2 {
    let article = example_id(article);
    let mut kept = the_example_set_with_its_steps().holding_article(
        an_article()
            .with_id(article.into())
            .named("Pralin\u{E9} exemple")
            .dosed_in(Unit::Gram)
            .build(),
    );
    for (variant, name) in variants {
        kept = kept.holding_variant(
            a_variant()
                .with_id(example_id(*variant).into())
                .of_article(article.into())
                .named(name)
                .build(),
        );
    }
    for offered in offers {
        let mut offer = an_offer()
            .with_id(example_id(offered.id).into())
            .of_article(article.into())
            .from_supplier(offered.supplier.into())
            .in_a_pack_named(offered.pack)
            .packed_by(Quantity::of(offered.kilograms, Unit::Kilogram));
        if offered.is_preferred {
            offer = offer.preferred();
        }
        if let Some((variant, is_preferred_in_variant)) = offered.variant {
            offer = offer.of_variant(example_id(variant).into(), is_preferred_in_variant);
        }
        kept = kept.holding_offer(offer.build());
        if let Some(euros) = offered.euros {
            kept = kept.holding_purchase_price(
                a_purchase_price()
                    .with_id(example_id(offered.id + 0x100).into())
                    .of_offer(example_id(offered.id).into())
                    .dated("2026-11-02")
                    .of(Amount::parse(euros).expect("an example amount"))
                    .build(),
            );
        }
    }
    station_of(kept)
}

/// An offer of the tests, outside any variant, without being preferred.
fn offered(
    id: u128,
    supplier: Uuid,
    pack: &'static str,
    kilograms: u32,
    euros: Option<&'static str>,
) -> Offered {
    Offered {
        id,
        supplier,
        pack,
        kilograms,
        is_preferred: false,
        variant: None,
        euros,
    }
}

/// An offer of the tests in a variant, priced: whether it is the preferred offer of its variant.
fn in_variant(
    id: u128,
    supplier: Uuid,
    kilograms: u32,
    euros: &'static str,
    variant: u128,
    is_preferred_in_variant: bool,
) -> Offered {
    Offered {
        variant: Some((variant, is_preferred_in_variant)),
        ..offered(id, supplier, "sac", kilograms, Some(euros))
    }
}

/// The offers of an article compared without an offer chosen, by their identifier, in the order
/// shown, and the one selected.
fn compared_without_a_choice(station: &StationOfM2, article: u128) -> (Vec<String>, String) {
    let comparison = at_once(compare_offers_of_article_inner(
        &station.ports(),
        example_id(article),
        None,
        AS_THE_STATION_KEEPS,
    ))
    .expect("the comparison");
    let selected = comparison
        .offers
        .iter()
        .find(|offer| offer.is_selected)
        .expect("an offer selected")
        .offer_id
        .clone();
    (
        comparison
            .offers
            .into_iter()
            .map(|offer| offer.offer_id)
            .collect(),
        selected,
    )
}

/// The identifiers of the tests, by their last digits, as the comparison writes them.
fn ids(lasts: &[u128]) -> Vec<String> {
    lasts
        .iter()
        .map(|last| example_id(*last).to_string())
        .collect()
}

/// CPT-15.1: the preferred offer is the cheapest, at 8,00 € the kg: the comparison opens on the
/// cheapest of the others, the sac of Grossiste exemple at 9,00 €, not on the preferred offer nor
/// on the first of the others, at 10,00 €.
#[test]
fn cpt_15_1_when_the_preferred_offer_is_the_cheapest_the_cheapest_other_is_selected() {
    let station = with_an_article(
        0xc01,
        &[],
        &[
            Offered {
                is_preferred: true,
                ..offered(0xc11, supplier_id::LAITERIE, "plaque", 1, Some("8"))
            },
            offered(0xc12, supplier_id::CHOCOLATIER, "sac", 5, Some("50")),
            offered(0xc13, supplier_id::GROSSISTE, "sac", 10, Some("90")),
        ],
    );

    let (offers, selected) = compared_without_a_choice(&station, 0xc01);

    assert_eq!(offers, ids(&[0xc11, 0xc12, 0xc13]));
    assert_eq!(selected, example_id(0xc13).to_string());
}

/// CPT-15.1: two other offers at the same price per unit, 9,00 € the kg: the first in the order
/// shown is selected.
#[test]
fn cpt_15_1_of_two_other_offers_at_the_same_price_the_first_shown_is_selected() {
    let station = with_an_article(
        0xc02,
        &[],
        &[
            Offered {
                is_preferred: true,
                ..offered(0xc21, supplier_id::LAITERIE, "plaque", 1, Some("10"))
            },
            offered(0xc22, supplier_id::GROSSISTE, "sac", 2, Some("18")),
            offered(0xc23, supplier_id::GROSSISTE, "bloc", 2, Some("18")),
        ],
    );

    let (offers, selected) = compared_without_a_choice(&station, 0xc02);

    assert_eq!(offers, ids(&[0xc21, 0xc23, 0xc22]));
    assert_eq!(selected, example_id(0xc23).to_string());
}

/// CPT-15.1: no other offer is a place to buy, one without a price, the other a free sample: the
/// first other offer in the order shown is selected, never the preferred one.
#[test]
fn cpt_15_1_without_another_place_to_buy_the_first_other_offer_is_selected() {
    let station = with_an_article(
        0xc03,
        &[],
        &[
            Offered {
                is_preferred: true,
                ..offered(0xc31, supplier_id::LAITERIE, "plaque", 1, Some("10"))
            },
            offered(0xc32, supplier_id::GROSSISTE, "sac", 2, None),
            offered(0xc33, supplier_id::CHOCOLATIER, "sac", 2, Some("0")),
        ],
    );

    let (offers, selected) = compared_without_a_choice(&station, 0xc03);

    assert_eq!(offers, ids(&[0xc31, 0xc33, 0xc32]));
    assert_eq!(selected, example_id(0xc33).to_string());
}

/// CPT-15.1: an article with two variants. The comparison opens on the variant of the article's
/// preferred offer, "70 %", and selects its other offer at 28,00 € the kg, though an offer of
/// "50 %" costs 18,00 €. When "70 %" has its preferred offer alone, it opens on "50 %", the first
/// variant with two offers; when no variant has two, on the article's preferred offer alone.
#[test]
fn cpt_15_1_with_variants_the_comparison_opens_on_the_variant_of_the_preferred_offer() {
    let variants = [(0xc41, "70 %"), (0xc42, "50 %")];
    let of_the_article = || Offered {
        is_preferred: true,
        ..in_variant(0xc51, supplier_id::CHOCOLATIER, 1, "30", 0xc41, true)
    };
    let other_seventy = || in_variant(0xc52, supplier_id::GROSSISTE, 5, "140", 0xc41, false);
    let preferred_fifty = || in_variant(0xc53, supplier_id::CHOCOLATIER, 1, "20", 0xc42, true);
    let cheap_fifty = || in_variant(0xc54, supplier_id::GROSSISTE, 5, "90", 0xc42, false);

    let both = with_an_article(
        0xc04,
        &variants,
        &[
            of_the_article(),
            other_seventy(),
            preferred_fifty(),
            cheap_fifty(),
        ],
    );
    let fifty_alone = with_an_article(
        0xc04,
        &variants,
        &[of_the_article(), preferred_fifty(), cheap_fifty()],
    );
    let none = with_an_article(0xc04, &variants, &[of_the_article(), preferred_fifty()]);

    assert_eq!(
        compared_without_a_choice(&both, 0xc04),
        (ids(&[0xc51, 0xc52]), example_id(0xc52).to_string())
    );
    assert_eq!(
        compared_without_a_choice(&fifty_alone, 0xc04),
        (ids(&[0xc53, 0xc54]), example_id(0xc54).to_string())
    );
    assert_eq!(
        compared_without_a_choice(&none, 0xc04),
        (ids(&[0xc51]), example_id(0xc51).to_string())
    );
}

/// CPT-15.9: an offer without a price selected: the recipes' costs become incomplete, so whether
/// they get cheaper or dearer is not known and the sentence says only that they change.
#[test]
fn cpt_15_9_an_offer_without_a_price_selected_says_the_recipes_change_without_a_direction() {
    let station = with_a_block(&[]);

    let comparison = the_block_compared(&station, AS_THE_STATION_KEEPS);

    let if_chosen = comparison.if_chosen.expect("what retaining it changes");
    assert_eq!(
        (if_chosen.figure, if_chosen.said.as_str()),
        (
            None,
            "7 recettes changent de co\u{FB}t, aucune ne passe sous son objectif."
        )
    );
}

/// CPT-15.9: what passes below its target is counted on the channel the station shows, as decided
/// on 2026-12-07: a block at 11,00 € the kg takes the tart below its target on Salon de thé, and
/// nothing on Marché, where the tart was under it already; at 30,00 € the kg, the cookie and the
/// financier pass below theirs on Marché.
#[test]
fn cpt_15_9_what_passes_below_its_target_is_counted_on_the_channel_shown() {
    let at_eleven = with_a_block(&[(
        0x0000_0000_0000_4000_8000_0000_0000_0d52,
        "2026-11-02",
        "22",
    )]);
    let at_thirty = with_a_block(&[(
        0x0000_0000_0000_4000_8000_0000_0000_0d53,
        "2026-11-02",
        "60",
    )]);
    let on_marche = ShownOn {
        channel_id: Some(channel_id::MARCHE),
        counted_parts: CountedParts::ALL,
    };
    let said = |station: &StationOfM2, shown_on: ShownOn| {
        the_block_compared(station, shown_on)
            .if_chosen
            .expect("what retaining it changes")
            .said
    };

    assert_eq!(
        [
            said(&at_eleven, AS_THE_STATION_KEEPS),
            said(&at_eleven, on_marche),
            said(&at_thirty, on_marche),
        ],
        [
            "7 recettes plus ch\u{E8}res, 1 passe sous son objectif.",
            "7 recettes plus ch\u{E8}res, aucune ne passe sous son objectif.",
            "7 recettes plus ch\u{E8}res, 2 passent sous leur objectif.",
        ]
    );
}

/// CPT-15.9: with labour left out, as a station may keep it, the costs and rates are without it
/// (the second part of the reference cases: the tart 1,74 € per piece without labour, so 72,2 %
/// on Salon de thé, 72,4 % at the carton), and the butter's last change takes no margin under its
/// target: none is said.
#[test]
fn cpt_15_9_with_labour_left_out_the_costs_and_the_margins_are_without_it() {
    let station = the_example_station();

    let comparison = the_carton_compared(
        &station,
        ShownOn {
            channel_id: None,
            counted_parts: CountedParts {
                labour: false,
                ..CountedParts::ALL
            },
        },
    );
    let change = at_once(read_last_price_change_of_article_inner(
        &station.ports(),
        article_id::BEURRE,
        CountedParts {
            labour: false,
            ..CountedParts::ALL
        },
    ))
    .expect("the last change")
    .expect("a change");

    assert_eq!(
        line_of(&comparison, "Tartelette citron meringu\u{E9}e"),
        (
            "1,73\u{A0}\u{20AC} / pi\u{E8}ce",
            "1,74\u{A0}\u{20AC} avant",
            &toned("72,4\u{A0}%", Tone::Good)
        )
    );
    assert!(
        lines_of(&change).contains(&(
            "Paris-brest individuel",
            "par pi\u{E8}ce",
            "1,60\u{A0}\u{20AC}",
            "1,61\u{A0}\u{20AC}"
        )),
        "{:?}",
        lines_of(&change)
    );
    assert_eq!(change.said, Vec::<String>::new());
}

/// CPT-15.9: a free sample is not a place to buy for less (`is_cheaper_than_the_preferred`): its
/// difference is not in the good tone, no figure says what it saves, and the recipes are said to
/// change, not to get cheaper.
#[test]
fn cpt_15_9_a_free_sample_selected_is_not_said_cheaper() {
    let station = with_a_block(&[(0x0000_0000_0000_4000_8000_0000_0000_0d54, "2026-11-02", "0")]);

    let comparison = the_block_compared(&station, AS_THE_STATION_KEEPS);

    let block = comparison
        .offers
        .iter()
        .find(|offer| offer.is_selected)
        .expect("the block");
    assert_eq!(block.difference, Some(toned("-100,0\u{A0}%", Tone::Plain)));
    let if_chosen = comparison.if_chosen.expect("what retaining it changes");
    assert_eq!(
        (if_chosen.figure, if_chosen.said.as_str()),
        (
            None,
            "7 recettes changent de co\u{FB}t, aucune ne passe sous son objectif."
        )
    );
}

/// CPT-15.9: an article with two variants, an offer selected in the variant that is not the
/// article's: the offers compared are those of its variant, the preferred offer of that variant
/// first; making it preferred would make it the preferred offer of its variant alone, which no
/// recipe takes, so no recipe changes.
#[test]
fn cpt_15_9_an_offer_in_another_variant_is_compared_within_its_variant() {
    let id = |n: u128| Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 + n);
    let (article, seventy, fifty) = (id(0xa01), id(0xe01), id(0xe02));
    let (of_the_article, other_seventy, preferred_fifty, selected) =
        (id(0xb01), id(0xb02), id(0xb03), id(0xb04));
    let offer = |offer: Uuid, supplier: Uuid, kilograms: u32| {
        an_offer()
            .with_id(offer.into())
            .of_article(article.into())
            .from_supplier(supplier.into())
            .in_a_pack_named("sac")
            .packed_by(Quantity::of(kilograms, Unit::Kilogram))
    };
    let mut kept = the_example_set_with_its_steps()
        .holding_article(
            an_article()
                .with_id(article.into())
                .named("Chocolat de couverture exemple")
                .dosed_in(Unit::Gram)
                .build(),
        )
        .holding_variant(
            a_variant()
                .with_id(seventy.into())
                .of_article(article.into())
                .named("70 %")
                .build(),
        )
        .holding_variant(
            a_variant()
                .with_id(fifty.into())
                .of_article(article.into())
                .named("50 %")
                .build(),
        )
        .holding_offer(
            offer(of_the_article, supplier_id::CHOCOLATIER, 1)
                .preferred()
                .of_variant(seventy.into(), true)
                .build(),
        )
        .holding_offer(
            offer(other_seventy, supplier_id::GROSSISTE, 5)
                .of_variant(seventy.into(), false)
                .build(),
        )
        .holding_offer(
            offer(preferred_fifty, supplier_id::CHOCOLATIER, 1)
                .of_variant(fifty.into(), true)
                .build(),
        )
        .holding_offer(
            offer(selected, supplier_id::GROSSISTE, 5)
                .of_variant(fifty.into(), false)
                .build(),
        );
    for (n, (offer, euros)) in [
        (of_the_article, "30"),
        (other_seventy, "140"),
        (preferred_fifty, "20"),
        (selected, "90"),
    ]
    .into_iter()
    .enumerate()
    {
        kept = kept.holding_purchase_price(
            a_purchase_price()
                .with_id(id(0xd01 + n as u128).into())
                .of_offer(offer.into())
                .dated("2026-11-02")
                .of(Amount::parse(euros).expect("an example amount"))
                .build(),
        );
    }
    let station = station_of(kept);

    let comparison = at_once(compare_offers_of_article_inner(
        &station.ports(),
        article,
        Some(selected),
        AS_THE_STATION_KEEPS,
    ))
    .expect("the comparison");

    let offers: Vec<(String, bool, bool, Option<Toned>)> = comparison
        .offers
        .iter()
        .map(|offer| {
            (
                offer.offer_id.clone(),
                offer.is_preferred,
                offer.is_selected,
                offer.difference.clone(),
            )
        })
        .collect();
    assert_eq!(
        offers,
        [
            (
                preferred_fifty.to_string(),
                true,
                false,
                Some(toned("Retenue", Tone::Good))
            ),
            (
                selected.to_string(),
                false,
                true,
                Some(toned("-10,0\u{A0}%", Tone::Good))
            ),
        ]
    );
    assert_eq!(comparison.variant_id, Some(fifty.to_string()));
    let if_chosen = comparison.if_chosen.expect("what retaining it changes");
    assert_eq!(
        (if_chosen.recipes.len(), if_chosen.said.as_str()),
        (0, "Aucune recette ne change de co\u{FB}t.")
    );
}

/// CPT-15.9: the preferred offer selected has nothing to change; an unknown article and an offer of
/// another article are refused with their messages.
#[test]
fn cpt_15_9_the_preferred_offer_selected_changes_nothing_and_the_unknowns_are_refused() {
    let station = the_example_station();
    let ports = station.ports();
    let compared = |article: Uuid, offer: Uuid| {
        at_once(compare_offers_of_article_inner(
            &ports,
            article,
            Some(offer),
            AS_THE_STATION_KEEPS,
        ))
    };
    let unknown = Uuid::from_u128(0xe8);

    let preferred = compared(article_id::BEURRE, offer_id::BEURRE_LAITERIE).expect("compared");
    let unknown_article = compared(unknown, offer_id::BEURRE_LAITERIE);
    let of_another_article = compared(article_id::BEURRE, offer_id::FARINE);
    let last_of_unknown = at_once(read_last_price_change_of_article_inner(
        &ports,
        unknown,
        CountedParts::ALL,
    ));

    assert_eq!(preferred.if_chosen, None);
    assert_eq!(preferred.variant_id, None);
    assert_eq!(
        preferred.selected_said,
        "Plaque de 1 kg, 9,40\u{A0}\u{20AC} / kg"
    );
    assert!(preferred.offers[0].is_selected);
    assert_eq!(
        unknown_article,
        Err(ErrorDto::UnknownArticle {
            message: "No article has the identifier 00000000-0000-0000-0000-0000000000e8."
                .to_string(),
        })
    );
    assert_eq!(
        of_another_article,
        Err(ErrorDto::UnknownOffer {
            message: format!(
                "The article has no offer with the identifier {}.",
                offer_id::FARINE
            ),
        })
    );
    assert_eq!(
        last_of_unknown,
        Err(ErrorDto::UnknownArticle {
            message: "No article has the identifier 00000000-0000-0000-0000-0000000000e8."
                .to_string(),
        })
    );
}

/// The lines of the recipes of a last change: each name with its detail, before and after.
fn lines_of(change: &ShownPriceChange) -> Vec<(&str, &str, &str, &str)> {
    change
        .recipes
        .iter()
        .map(|recipe| {
            (
                recipe.name.as_str(),
                recipe.detail.as_str(),
                recipe.before.as_str(),
                recipe.after.as_str(),
            )
        })
        .collect()
}

/// CPT-15.9 AC3: the butter's last change, from 9,10 € to 9,40 € the plaque: its seven recipes, and
/// the four margins it lowered under their target, none for the tart on Salon de thé.
#[test]
fn cpt_15_9_ac3_the_butters_last_change_says_its_seven_recipes_and_four_margins() {
    let station = the_example_station();

    let change = the_butters_last_change(&station).expect("a change");

    assert_eq!(change.title, "Ce que la hausse a chang\u{E9}");
    assert_eq!(change.recipes_shown, "7 recettes");
    let lines = lines_of(&change);
    assert!(
        lines.contains(&(
            "Tartelette citron meringu\u{E9}e",
            "par pi\u{E8}ce",
            "3,74\u{A0}\u{20AC}",
            "3,74\u{A0}\u{20AC}"
        )),
        "{lines:?}"
    );
    assert!(
        lines.contains(&(
            "Paris-brest individuel",
            "par pi\u{E8}ce",
            "2,86\u{A0}\u{20AC}",
            "2,88\u{A0}\u{20AC}"
        )),
        "{lines:?}"
    );
    assert_eq!(
        change.said,
        [
            "Tartelette citron meringu\u{E9}e passe de 23,0\u{A0}% \u{E0} 22,8\u{A0}% sur \
             Commande, sous l'objectif de 35\u{A0}%.",
            "Tartelette citron meringu\u{E9}e passe de 12,1\u{A0}% \u{E0} 11,9\u{A0}% sur \
             March\u{E9}, sous l'objectif de 35\u{A0}%.",
            "Paris-brest individuel passe de 31,5\u{A0}% \u{E0} 31,2\u{A0}% sur Salon de th\u{E9}, \
             sous l'objectif de 40\u{A0}%.",
            "Paris-brest individuel passe de 30,9\u{A0}% \u{E0} 30,6\u{A0}% sur Commande, sous \
             l'objectif de 35\u{A0}%.",
        ]
    );
}

/// CPT-15.9 AC4: 11,00 € the plaque from today, the tart on Salon de thé falls below its target
/// and comes with the four others; the flour, whose preferred offer has one price, has no change.
#[test]
fn cpt_15_9_ac4_the_plaque_at_eleven_euros_takes_the_tart_below_its_target_and_one_price_is_no_change()
 {
    let station = station_of(
        the_example_set_with_its_steps().holding_purchase_price(
            a_purchase_price()
                .with_id(Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0d11).into())
                .of_offer(offer_id::BEURRE_LAITERIE.into())
                .dated(TODAY)
                .of(Amount::parse("11").expect("an example amount"))
                .build(),
        ),
    );

    let change = the_butters_last_change(&station).expect("a change");
    let flour = at_once(read_last_price_change_of_article_inner(
        &station.ports(),
        article_id::FARINE,
        CountedParts::ALL,
    ))
    .expect("the flour");

    assert_eq!(change.said.len(), 5, "{:?}", change.said);
    assert!(
        change.said.contains(
            &"Tartelette citron meringu\u{E9}e passe de 40,3\u{A0}% \u{E0} 39,6\u{A0}% sur Salon \
              de th\u{E9}, sous l'objectif de 40\u{A0}%."
                .to_string()
        ),
        "{:?}",
        change.said
    );
    assert_eq!(flour, None);
}

/// A price of the plaque of Laiterie exemple, on a day, in euros.
fn the_plaque_at(identifier: u128, day: &str, euros: &str) -> comptoir_purchasing::PurchasePrice {
    a_purchase_price()
        .with_id(Uuid::from_u128(identifier).into())
        .of_offer(offer_id::BEURRE_LAITERIE.into())
        .dated(day)
        .of(Amount::parse(euros).expect("an example amount"))
        .build()
}

/// CPT-15.9: the plaque at 11,00 € from 20 November, back to 9,40 € today: the fall raises the
/// tart to its target on Salon de thé, which is said, in the callout that informs.
#[test]
fn cpt_15_9_after_a_fall_the_margins_raised_to_their_target_are_said() {
    let station = station_of(
        the_example_set_with_its_steps()
            .holding_purchase_price(the_plaque_at(
                0x0000_0000_0000_4000_8000_0000_0000_0d12,
                "2026-11-20",
                "11",
            ))
            .holding_purchase_price(the_plaque_at(
                0x0000_0000_0000_4000_8000_0000_0000_0d13,
                TODAY,
                "9,40",
            )),
    );

    let change = the_butters_last_change(&station).expect("a change");
    let rise = the_butters_last_change(&the_example_station()).expect("a change");

    assert_eq!(
        (change.title.as_str(), change.tone),
        ("Ce que la baisse a chang\u{E9}", CalloutTone::Info)
    );
    assert_eq!(rise.tone, CalloutTone::Warn);
    assert_eq!(
        change.said,
        [
            "Tartelette citron meringu\u{E9}e passe de 39,6\u{A0}% \u{E0} 40,3\u{A0}% sur Salon de \
          th\u{E9} et atteint l'objectif de 40\u{A0}%."
        ]
    );
}
