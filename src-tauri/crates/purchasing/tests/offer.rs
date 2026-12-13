//! The cases of the TypeScript that judge the offers of an article (removed in CPT-06.20), each
//! kept.

use comptoir_kernel::{Dimension, Quantity, Refusal, Unit};
use comptoir_purchasing::testing::{OfferBuilder, a_variant, an_article, an_offer};
use comptoir_purchasing::{
    Article, ArticleId, ArticleOffers, ArticleOffersOutcome, Offer, OfferAdding, OfferChange,
    OfferChanging, OfferChoiceOutcome, OfferDefinitionOutcome, OfferDescription, OfferDetails,
    OfferField, OfferId, OfferMoveOutcome, OfferMoving, OfferReplacement, OffersToWrite, VariantId,
};
use uuid::Uuid;

/// An example offer of 1 kg, not the preferred one.
fn an_offer_description() -> OfferDescription {
    OfferDescription {
        id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00b2).into(),
        article_id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00c1).into(),
        supplier_id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00f1).into(),
        pack_size: Quantity::of(1, Unit::Kilogram),
        pack_name: None,
        is_preferred: false,
        details: OfferDetails::default(),
        variant: None,
    }
}

fn five_hundred_grams() -> Quantity {
    Quantity::of(500, Unit::Gram)
}

fn changed(offer: &Offer, change: OfferChange) -> OfferChanging {
    offer
        .changed_by(change)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

#[test]
fn ties_an_article_to_a_supplier_with_a_pack_of_1_kg_named_plaque() {
    let offer = Offer::define(OfferDescription {
        pack_name: Some("plaque".to_string()),
        is_preferred: true,
        ..an_offer_description()
    })
    .expect("an offer");

    let described = an_offer_description();
    assert_eq!(offer.id(), described.id);
    assert_eq!(offer.article_id(), described.article_id);
    assert_eq!(offer.supplier_id(), described.supplier_id);
    assert_eq!(offer.pack().size(), &described.pack_size);
    assert_eq!(offer.pack().name(), Some("plaque"));
    assert!(offer.is_preferred());
}

#[test]
fn is_refused_with_a_pack_that_is_not_one_with_the_field_it_is_about() {
    let of_no_size = Offer::define(OfferDescription {
        pack_size: Quantity::of(0, Unit::Gram),
        ..an_offer_description()
    });
    let named_too_long = Offer::define(OfferDescription {
        pack_name: Some("a".repeat(61)),
        ..an_offer_description()
    });

    assert_eq!(
        of_no_size,
        Err(Refusal {
            outcome: OfferDefinitionOutcome::InvalidPackSize,
            message: "the pack size of an offer is a quantity above zero, such as 1 kg".to_string(),
        })
    );
    assert_eq!(
        OfferDefinitionOutcome::InvalidPackSize.field(),
        OfferField::PackSize
    );
    assert_eq!(
        named_too_long,
        Err(Refusal {
            outcome: OfferDefinitionOutcome::InvalidPackName,
            message: "the name of a pack has more than 60 characters".to_string(),
        })
    );
    assert_eq!(
        OfferDefinitionOutcome::InvalidPackName.field(),
        OfferField::PackName
    );
}

#[test]
fn changed_takes_the_fields_given_keeps_its_article_its_supplier_and_its_preference_and_says_which_differ()
 {
    let offer = an_offer().in_a_pack_named("plaque").preferred().build();

    let changing = offer.changed_by(OfferChange {
        pack_size: Some(five_hundred_grams()),
        pack_name: Some(Some("plaque".to_string())),
        ..OfferChange::default()
    });

    assert_eq!(
        changing,
        Ok(OfferChanging {
            offer: an_offer()
                .packed_by(five_hundred_grams())
                .in_a_pack_named("plaque")
                .preferred()
                .build(),
            changed_fields: vec![OfferField::PackSize],
        })
    );
}

#[test]
fn changed_keeps_the_name_of_its_pack_when_only_its_size_is_given() {
    let changing = an_offer()
        .in_a_pack_named("sac")
        .build()
        .changed_by(OfferChange {
            pack_size: Some(Quantity::of(25, Unit::Kilogram)),
            pack_name: None,
            ..OfferChange::default()
        });

    assert_eq!(
        changing,
        Ok(OfferChanging {
            offer: an_offer()
                .packed_by(Quantity::of(25, Unit::Kilogram))
                .in_a_pack_named("sac")
                .build(),
            changed_fields: vec![OfferField::PackSize],
        })
    );
}

#[test]
fn changed_takes_a_size_of_the_same_quantity_written_in_another_unit_for_another_size() {
    let changing = changed(
        &an_offer().build(),
        OfferChange {
            pack_size: Some(Quantity::of(1000, Unit::Gram)),
            ..OfferChange::default()
        },
    );

    assert_eq!(changing.changed_fields, vec![OfferField::PackSize]);
}

#[test]
fn changed_takes_a_size_of_the_same_number_in_another_unit_1_kg_then_1_g_for_another_size() {
    let changing = changed(
        &an_offer().build(),
        OfferChange {
            pack_size: Some(Quantity::of(1, Unit::Gram)),
            ..OfferChange::default()
        },
    );

    assert_eq!(changing.offer.pack().size(), &Quantity::of(1, Unit::Gram));
    assert_eq!(changing.changed_fields, vec![OfferField::PackSize]);
}

#[test]
fn changed_has_no_name_of_its_pack_any_more_when_it_is_given_as_none_or_an_empty_text() {
    for pack_name in [None, Some("  ")] {
        let changing = an_offer()
            .in_a_pack_named("sac")
            .build()
            .changed_by(OfferChange {
                pack_name: Some(pack_name.map(str::to_string)),
                ..OfferChange::default()
            });

        assert_eq!(
            changing,
            Ok(OfferChanging {
                offer: an_offer().build(),
                changed_fields: vec![OfferField::PackName],
            }),
            "{pack_name:?}"
        );
    }
}

#[test]
fn changed_is_itself_no_field_changed_when_every_field_given_has_the_value_it_had() {
    let offer = an_offer().in_a_pack_named("sac").build();

    let changing = changed(
        &offer,
        OfferChange {
            pack_size: Some(Quantity::of(1, Unit::Kilogram)),
            pack_name: Some(Some(" sac".to_string())),
            ..OfferChange::default()
        },
    );

    assert_eq!(changing.changed_fields, Vec::new());
    assert_eq!(changing.offer, offer);
}

#[test]
fn changed_is_refused_with_a_pack_that_is_not_one() {
    let refusal = an_offer().build().changed_by(OfferChange {
        pack_size: Some(Quantity::of(0, Unit::Litre)),
        ..OfferChange::default()
    });

    assert_eq!(
        refusal.map_err(|refusal| (refusal.outcome, refusal.outcome.field())),
        Err((
            OfferDefinitionOutcome::InvalidPackSize,
            OfferField::PackSize
        ))
    );
}

fn id_of(last: u128) -> OfferId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last).into()
}

const FIRST: u128 = 0xb1;
const SECOND: u128 = 0xb2;
const THIRD: u128 = 0xb3;

fn first() -> OfferBuilder {
    an_offer().with_id(id_of(FIRST)).in_a_pack_named("plaque")
}

fn second() -> OfferBuilder {
    an_offer().with_id(id_of(SECOND)).in_a_pack_named("sac")
}

fn third() -> OfferBuilder {
    an_offer().with_id(id_of(THIRD))
}

const NOT_OF_THE_ARTICLE: &str = "the offer is not one of the offers of the article";

#[test]
fn adds_the_first_offer_of_an_article_as_its_preferred_offer_whatever_it_was_defined_as() {
    let adding = ArticleOffers::of(Vec::new()).add(&first().build());

    assert_eq!(
        adding,
        Ok(OfferAdding {
            offer: first().preferred().build(),
            to_write: OffersToWrite {
                to_add: vec![first().preferred().build()],
                ..OffersToWrite::default()
            },
        })
    );
}

#[test]
fn adds_a_later_offer_as_one_that_is_not_preferred_whatever_it_was_defined_as_and_leaves_the_others()
 {
    let offers = ArticleOffers::of(vec![first().preferred().build()]);

    let adding = offers.add(&second().preferred().build());

    assert_eq!(
        adding,
        Ok(OfferAdding {
            offer: second().build(),
            to_write: OffersToWrite {
                to_add: vec![second().build()],
                ..OffersToWrite::default()
            },
        })
    );
}

#[test]
fn chooses_an_offer_the_earlier_preferred_one_stops_being_it_first_then_the_chosen_one_is_and_the_others_are_left()
 {
    let offers = ArticleOffers::of(vec![
        third().build(),
        second().build(),
        first().preferred().build(),
    ]);

    let choosing = offers.choose(id_of(SECOND));

    assert_eq!(
        choosing,
        Ok(OffersToWrite {
            to_replace: vec![
                OfferReplacement {
                    before: first().preferred().build(),
                    after: first().build(),
                    changed_fields: vec![OfferField::IsPreferred],
                },
                OfferReplacement {
                    before: second().build(),
                    after: second().preferred().build(),
                    changed_fields: vec![OfferField::IsPreferred],
                },
            ],
            ..OffersToWrite::default()
        })
    );
}

#[test]
fn changes_nothing_when_the_offer_chosen_is_the_preferred_one_already() {
    let offers = ArticleOffers::of(vec![first().preferred().build(), second().build()]);

    assert_eq!(offers.choose(id_of(FIRST)), Ok(OffersToWrite::default()));
}

/// CPT-15.9: an offer made preferred is the preferred offer of the article when it has no
/// variant, or when its variant is the variant for the article; in another variant, of that
/// variant alone; the one preferred already stays as it is.
#[test]
fn an_offer_once_chosen_is_the_preferred_offer_of_the_article_or_of_its_variant_alone() {
    let (fifty, seventy) = (
        VariantId::from(Uuid::from_u128(0xe1)),
        VariantId::from(Uuid::from_u128(0xe2)),
    );
    let without_variants = ArticleOffers::of(vec![first().preferred().build(), second().build()]);
    let with_variants = ArticleOffers::with_variants(
        vec![
            first().preferred().of_variant(fifty, true).build(),
            second().of_variant(fifty, false).build(),
            third().of_variant(seventy, false).build(),
        ],
        vec![
            a_variant().with_id(fifty).named("50 %").build(),
            a_variant().with_id(seventy).named("70 %").build(),
        ],
    );

    let chosen = [
        without_variants.is_of_the_article_once_chosen(id_of(SECOND)),
        without_variants.is_of_the_article_once_chosen(id_of(FIRST)),
        with_variants.is_of_the_article_once_chosen(id_of(SECOND)),
        with_variants.is_of_the_article_once_chosen(id_of(THIRD)),
    ];

    assert_eq!(chosen, [Ok(true), Ok(true), Ok(true), Ok(false)]);
    assert_eq!(
        without_variants.is_of_the_article_once_chosen(id_of(THIRD)),
        Err(Refusal {
            outcome: OfferChoiceOutcome::NotAnOfferOfTheArticle,
            message: NOT_OF_THE_ARTICLE.to_string(),
        })
    );
}

/// CPT-15.9: an offer preferred already in a variant that is not the variant for the article
/// stays the preferred offer of its variant alone.
#[test]
fn an_offer_preferred_already_in_another_variant_is_not_the_preferred_offer_of_the_article() {
    let (fifty, seventy) = (
        VariantId::from(Uuid::from_u128(0xe1)),
        VariantId::from(Uuid::from_u128(0xe2)),
    );
    let offers = ArticleOffers::with_variants(
        vec![
            first().preferred().of_variant(fifty, true).build(),
            third().of_variant(seventy, true).build(),
        ],
        vec![
            a_variant().with_id(fifty).named("50 %").build(),
            a_variant().with_id(seventy).named("70 %").build(),
        ],
    );

    assert_eq!(
        offers.is_of_the_article_once_chosen(id_of(THIRD)),
        Ok(false)
    );
}

#[test]
fn refuses_to_choose_and_to_remove_an_offer_that_is_not_one_of_the_article() {
    let offers = ArticleOffers::of(vec![first().preferred().build()]);

    assert_eq!(
        offers.choose(id_of(SECOND)),
        Err(Refusal {
            outcome: OfferChoiceOutcome::NotAnOfferOfTheArticle,
            message: NOT_OF_THE_ARTICLE.to_string(),
        })
    );
    assert_eq!(
        offers.remove(id_of(SECOND)),
        Err(Refusal {
            outcome: ArticleOffersOutcome::NotAnOfferOfTheArticle,
            message: NOT_OF_THE_ARTICLE.to_string(),
        })
    );
}

#[test]
fn removes_an_offer_that_is_not_the_preferred_one_and_the_only_offer_of_the_article_though_it_is_preferred()
 {
    let with_two = ArticleOffers::of(vec![first().preferred().build(), second().build()]);
    let with_one = ArticleOffers::of(vec![first().preferred().build()]);

    assert_eq!(
        with_two.remove(id_of(SECOND)),
        Ok(OffersToWrite {
            to_remove: vec![second().build()],
            ..OffersToWrite::default()
        })
    );
    assert_eq!(
        with_one.remove(id_of(FIRST)),
        Ok(OffersToWrite {
            to_remove: vec![first().preferred().build()],
            ..OffersToWrite::default()
        })
    );
}

#[test]
fn refuses_to_remove_the_preferred_offer_of_an_article_that_has_other_offers_with_a_message_that_says_to_choose_another_first()
 {
    let offers = ArticleOffers::of(vec![first().preferred().build(), second().build()]);

    assert_eq!(
        offers.remove(id_of(FIRST)),
        Err(Refusal {
            outcome: ArticleOffersOutcome::OfferIsPreferred,
            message: "the offer is the preferred one of an article that has other offers: choose another offer of the article as the preferred one first".to_string(),
        })
    );
}

#[test]
fn finds_one_of_its_offers_by_its_identifier() {
    let offers = ArticleOffers::of(vec![first().preferred().build(), second().build()]);

    assert_eq!(
        [offers.find(id_of(SECOND)), offers.find(id_of(THIRD))],
        [Some(&second().build()), None]
    );
}

#[test]
fn changed_takes_the_details_given_keeps_the_others_and_removes_one_given_empty() {
    let offer = an_offer()
        .detailed(OfferDetails {
            brand: Some("Marque exemple".to_string()),
            note: Some("Épuisé en décembre".to_string()),
            ..OfferDetails::default()
        })
        .build();

    let changing = changed(
        &offer,
        OfferChange {
            range: Some(Some(" Inaya 65 %, pistoles ".to_string())),
            label: Some(Some("bio".to_string())),
            note: Some(Some(String::new())),
            ..OfferChange::default()
        },
    );

    assert_eq!(
        changing.changed_fields,
        vec![OfferField::Range, OfferField::Label, OfferField::Note]
    );
    assert_eq!(
        changing.offer.details(),
        &OfferDetails {
            brand: Some("Marque exemple".to_string()),
            range: Some("Inaya 65 %, pistoles".to_string()),
            label: Some("bio".to_string()),
            link: None,
            note: None,
        }
    );
}

#[test]
fn changed_is_refused_with_a_link_that_is_not_the_address_of_a_page() {
    let refusal = an_offer().build().changed_by(OfferChange {
        link: Some(Some("epicerie-exemple.fr/inaya".to_string())),
        ..OfferChange::default()
    });

    assert_eq!(
        refusal.map_err(|refusal| refusal.outcome.field()),
        Err(OfferField::Link)
    );
}

// An offer moved to another article (CPT-15.4).

/// The example article the offers below are moved to, "Beurre doux", dosed in grams beside the
/// article of the example offers.
fn other_article_id() -> ArticleId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00c2).into()
}

fn the_other_article() -> Article {
    an_article()
        .with_id(other_article_id())
        .named("Beurre doux")
        .build()
}

fn moved(offers: &ArticleOffers, offer_id: OfferId, there: &ArticleOffers) -> OfferMoving {
    offers
        .move_offer(offer_id, &the_other_article(), there, None)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

#[test]
fn moves_an_offer_to_an_article_without_offers_as_its_preferred_offer_one_replacement_of_its_article_and_its_preference()
 {
    let offers = ArticleOffers::of(vec![first().preferred().build(), second().build()]);

    let moving = moved(&offers, id_of(SECOND), &ArticleOffers::of(Vec::new()));

    let after = second().of_article(other_article_id()).preferred().build();
    assert_eq!(
        moving,
        OfferMoving {
            offer: after.clone(),
            to_write: OffersToWrite {
                to_replace: vec![OfferReplacement {
                    before: second().build(),
                    after,
                    changed_fields: vec![OfferField::ArticleId, OfferField::IsPreferred],
                }],
                ..OffersToWrite::default()
            },
        }
    );
}

#[test]
fn moves_the_only_offer_of_an_article_though_it_is_preferred_and_it_is_not_preferred_where_the_article_has_offers()
 {
    let offers = ArticleOffers::of(vec![first().preferred().build()]);
    let there = ArticleOffers::of(vec![
        third().of_article(other_article_id()).preferred().build(),
    ]);

    let moving = moved(&offers, id_of(FIRST), &there);

    assert_eq!(
        moving.to_write.to_replace,
        [OfferReplacement {
            before: first().preferred().build(),
            after: first().of_article(other_article_id()).build(),
            changed_fields: vec![OfferField::ArticleId, OfferField::IsPreferred],
        }]
    );
}

#[test]
fn moves_an_offer_to_a_variant_of_the_other_article_as_the_preferred_offer_of_the_variant_when_it_has_none()
 {
    let variant_id: VariantId = Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00e2).into();
    let variant = a_variant()
        .with_id(variant_id)
        .of_article(other_article_id())
        .named("82 %")
        .build();
    let offers = ArticleOffers::of(vec![first().preferred().build(), second().build()]);
    let there = ArticleOffers::with_variants(
        vec![
            third()
                .of_article(other_article_id())
                .preferred()
                .of_variant(a_variant().build().id(), true)
                .build(),
        ],
        vec![a_variant().of_article(other_article_id()).build(), variant],
    );

    let moving = offers.move_offer(
        id_of(SECOND),
        &the_other_article(),
        &there,
        Some(variant_id),
    );

    assert_eq!(
        moving.map(|moving| moving.to_write.to_replace),
        Ok(vec![OfferReplacement {
            before: second().build(),
            after: second()
                .of_article(other_article_id())
                .of_variant(variant_id, true)
                .build(),
            changed_fields: vec![
                OfferField::ArticleId,
                OfferField::VariantId,
                OfferField::IsPreferredInVariant,
            ],
        }])
    );
}

/// CPT-15.4 AC3, in the domain.
#[test]
fn refuses_the_article_it_is_on_the_preferred_offer_of_an_article_that_has_others_and_a_pack_that_does_not_convert()
 {
    let offers = ArticleOffers::of(vec![
        first().preferred().build(),
        second().build(),
        third().packed_by(Quantity::of(6, Unit::Piece)).build(),
    ]);
    let none = ArticleOffers::of(Vec::new());
    let its_own = an_article().build();

    assert_eq!(
        offers.move_offer(id_of(SECOND), &its_own, &none, None),
        Err(Refusal {
            outcome: OfferMoveOutcome::SameArticle,
            message: "the offer is on that article already: choose another article".to_string(),
        })
    );
    assert_eq!(
        offers.move_offer(id_of(FIRST), &the_other_article(), &none, None),
        Err(Refusal {
            outcome: OfferMoveOutcome::PreferredOfferWithOthers,
            message: "the offer is the preferred one of an article that has other offers: choose another offer of the article as the preferred one first".to_string(),
        })
    );
    assert_eq!(
        offers.move_offer(id_of(THIRD), &the_other_article(), &none, None),
        Err(Refusal {
            outcome: OfferMoveOutcome::PackDoesNotConvert {
                from: Dimension::Piece,
                to: Dimension::Mass,
            },
            message: "the pack of the offer does not convert to the unit of the article: the conversion from piece to mass is missing".to_string(),
        })
    );
}

#[test]
fn moves_a_pack_in_pieces_to_an_article_that_holds_the_weight_of_a_piece_or_whose_variant_does() {
    let in_pieces = || third().packed_by(Quantity::of(6, Unit::Piece));
    let offers = ArticleOffers::of(vec![first().preferred().build(), in_pieces().build()]);
    let weighing = an_article()
        .with_id(other_article_id())
        .with_piece_weight(Quantity::of(60, Unit::Gram))
        .build();
    let variant = a_variant()
        .of_article(other_article_id())
        .weighing_a_piece(Quantity::of(60, Unit::Gram))
        .build();
    let with_a_variant = ArticleOffers::with_variants(Vec::new(), vec![variant.clone()]);

    let to_the_article = offers.move_offer(
        id_of(THIRD),
        &weighing,
        &ArticleOffers::of(Vec::new()),
        None,
    );
    let to_the_variant = offers.move_offer(
        id_of(THIRD),
        &the_other_article(),
        &with_a_variant,
        Some(variant.id()),
    );

    assert!(to_the_article.is_ok(), "{to_the_article:?}");
    assert!(to_the_variant.is_ok(), "{to_the_variant:?}");
}

#[test]
fn refuses_the_preferred_offer_of_a_variant_that_has_others_no_variant_named_for_an_article_that_has_some_and_a_variant_of_another()
 {
    let variant_id = |last: u128| -> VariantId {
        Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last).into()
    };
    let (seventy, sixty_four, of_the_other) =
        (variant_id(0xe1), variant_id(0xe3), variant_id(0xe2));
    let offers = ArticleOffers::with_variants(
        vec![
            first().preferred().of_variant(seventy, true).build(),
            second().of_variant(sixty_four, true).build(),
            third().of_variant(sixty_four, false).build(),
        ],
        vec![
            a_variant().with_id(seventy).build(),
            a_variant().with_id(sixty_four).named("64 %").build(),
        ],
    );
    let there = ArticleOffers::with_variants(
        Vec::new(),
        vec![
            a_variant()
                .with_id(of_the_other)
                .of_article(other_article_id())
                .build(),
        ],
    );
    let none = ArticleOffers::of(Vec::new());
    let to = the_other_article();
    let outcome = |offer: u128, there: &ArticleOffers, variant: Option<VariantId>| {
        offers
            .move_offer(id_of(offer), &to, there, variant)
            .map(|_| ())
    };

    assert_eq!(
        outcome(SECOND, &none, None),
        Err(Refusal {
            outcome: OfferMoveOutcome::PreferredOfferWithOthers,
            message: "the offer is the preferred one of a variant that has other offers: choose another offer of the variant as its preferred one first".to_string(),
        })
    );
    let outcome_of = |there: &ArticleOffers, variant: Option<VariantId>| {
        outcome(THIRD, there, variant).map_err(|refusal| refusal.outcome)
    };
    assert_eq!(
        outcome_of(&there, None),
        Err(OfferMoveOutcome::VariantRequired)
    );
    assert_eq!(
        outcome_of(&there, Some(sixty_four)),
        Err(OfferMoveOutcome::UnknownVariant)
    );
    assert_eq!(
        outcome_of(&none, Some(of_the_other)),
        Err(OfferMoveOutcome::UnknownVariant)
    );
    let replaced = |there: &ArticleOffers, variant: Option<VariantId>| {
        offers
            .move_offer(id_of(THIRD), &to, there, variant)
            .map(|moving| moving.to_write.to_replace)
    };
    assert_eq!(
        replaced(&none, None),
        Ok(vec![OfferReplacement {
            before: third().of_variant(sixty_four, false).build(),
            after: third().of_article(other_article_id()).preferred().build(),
            changed_fields: vec![
                OfferField::ArticleId,
                OfferField::IsPreferred,
                OfferField::VariantId,
            ],
        }])
    );
    assert_eq!(
        replaced(&there, Some(of_the_other)),
        Ok(vec![OfferReplacement {
            before: third().of_variant(sixty_four, false).build(),
            after: third()
                .of_article(other_article_id())
                .preferred()
                .of_variant(of_the_other, true)
                .build(),
            changed_fields: vec![
                OfferField::ArticleId,
                OfferField::IsPreferred,
                OfferField::VariantId,
                OfferField::IsPreferredInVariant,
            ],
        }])
    );
}

#[test]
fn moves_the_preferred_offer_of_a_variant_alone_in_it_to_an_article_without_variants_and_an_offer_to_a_variant_without_offers_of_an_article_that_has_some()
 {
    let variant_id = |last: u128| -> VariantId {
        Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last).into()
    };
    let (seventy, fifty, of_the_other, other_of_the_other) = (
        variant_id(0xe1),
        variant_id(0xe3),
        variant_id(0xe2),
        variant_id(0xe4),
    );
    let alone = || an_offer().with_id(id_of(0xb4));
    let offers = ArticleOffers::with_variants(
        vec![
            first().preferred().of_variant(seventy, true).build(),
            alone().of_variant(fifty, true).build(),
            third().of_variant(seventy, false).build(),
        ],
        vec![
            a_variant().with_id(seventy).build(),
            a_variant().with_id(fifty).named("50 %").build(),
        ],
    );
    let there = ArticleOffers::with_variants(
        vec![
            an_offer()
                .with_id(id_of(0xb5))
                .of_article(other_article_id())
                .preferred()
                .of_variant(of_the_other, true)
                .build(),
        ],
        vec![
            a_variant()
                .with_id(of_the_other)
                .of_article(other_article_id())
                .build(),
            a_variant()
                .with_id(other_of_the_other)
                .of_article(other_article_id())
                .named("64 %")
                .build(),
        ],
    );
    let to = the_other_article();
    let replaced = |offer: u128, there: &ArticleOffers, variant: Option<VariantId>| {
        offers
            .move_offer(id_of(offer), &to, there, variant)
            .map(|moving| moving.to_write.to_replace)
    };

    assert_eq!(
        replaced(0xb4, &ArticleOffers::of(Vec::new()), None),
        Ok(vec![OfferReplacement {
            before: alone().of_variant(fifty, true).build(),
            after: alone().of_article(other_article_id()).preferred().build(),
            changed_fields: vec![
                OfferField::ArticleId,
                OfferField::IsPreferred,
                OfferField::VariantId,
                OfferField::IsPreferredInVariant,
            ],
        }])
    );
    assert_eq!(
        replaced(THIRD, &there, Some(other_of_the_other)),
        Ok(vec![OfferReplacement {
            before: third().of_variant(seventy, false).build(),
            after: third()
                .of_article(other_article_id())
                .of_variant(other_of_the_other, true)
                .build(),
            changed_fields: vec![
                OfferField::ArticleId,
                OfferField::VariantId,
                OfferField::IsPreferredInVariant,
            ],
        }])
    );
}

// The offers of a move or a merge taken back, the write undone (CPT-16.18).

/// A merge of "Beurre doux" into the article of the example offers undone, the second offer
/// chosen as the preferred one: it goes back to "Beurre doux" first, its preferred offer again,
/// then the first offer is the preferred offer of the article kept again, so that each article has
/// one preferred offer at most after each write.
#[test]
fn takes_a_merge_back_the_offer_moved_first_then_the_preferred_offer_of_the_article_kept() {
    let kept_now = ArticleOffers::of(vec![first().build(), second().preferred().build()]);
    let merged_now = ArticleOffers::of(Vec::new());
    let back = [
        second().of_article(other_article_id()).preferred().build(),
        first().preferred().build(),
    ];

    let taken = ArticleOffers::taken_back(
        &[
            (an_article().build(), kept_now),
            (the_other_article(), merged_now),
        ],
        &back,
    );

    assert_eq!(
        taken.map(|to_write| to_write.to_replace),
        Ok(vec![
            OfferReplacement {
                before: second().preferred().build(),
                after: second().of_article(other_article_id()).preferred().build(),
                changed_fields: vec![OfferField::ArticleId],
            },
            OfferReplacement {
                before: first().build(),
                after: first().preferred().build(),
                changed_fields: vec![OfferField::IsPreferred],
            },
        ])
    );
}

/// An offer added since to the article an offer was moved to leaves it, once the offer goes back,
/// with an offer and no preferred one: refused, as a move refuses the preferred offer of an
/// article that has others; an offer whose pack no longer converts is refused as a move is; an
/// offer none of the articles has is not one of theirs.
#[test]
fn refuses_to_take_back_an_offer_that_leaves_an_article_without_a_preferred_offer_or_does_not_convert()
 {
    let there_now = || {
        ArticleOffers::of(vec![
            second().of_article(other_article_id()).preferred().build(),
            third().of_article(other_article_id()).build(),
        ])
    };
    let here_now = || ArticleOffers::of(vec![first().preferred().build()]);
    let articles = || {
        [
            (an_article().build(), here_now()),
            (the_other_article(), there_now()),
        ]
    };
    let outcome = |back: &[Offer]| {
        ArticleOffers::taken_back(&articles(), back).map_err(|refusal| refusal.outcome)
    };

    assert_eq!(
        ArticleOffers::taken_back(&articles(), &[second().build()]),
        Err(Refusal {
            outcome: OfferMoveOutcome::PreferredOfferWithOthers,
            message: "the article would hold offers and no preferred one: its offers changed since, choose its preferred offer first".to_string(),
        })
    );
    let two_preferred = [
        (an_article().build(), here_now()),
        (
            the_other_article(),
            ArticleOffers::of(vec![
                second().of_article(other_article_id()).build(),
                third().of_article(other_article_id()).preferred().build(),
            ]),
        ),
    ];
    assert_eq!(
        ArticleOffers::taken_back(&two_preferred, &[second().preferred().build()])
            .map_err(|refusal| refusal.message),
        Err("the article would hold 2 preferred offers: its offers changed since, choose its preferred offer first".to_string())
    );
    let in_pieces = third().packed_by(Quantity::of(6, Unit::Piece)).build();
    let only_third = [
        (an_article().build(), here_now()),
        (
            the_other_article(),
            ArticleOffers::of(vec![
                third()
                    .packed_by(Quantity::of(6, Unit::Piece))
                    .of_article(other_article_id())
                    .preferred()
                    .build(),
            ]),
        ),
    ];
    assert_eq!(
        ArticleOffers::taken_back(&only_third, &[in_pieces]).map_err(|refusal| refusal.outcome),
        Err(OfferMoveOutcome::PackDoesNotConvert {
            from: Dimension::Piece,
            to: Dimension::Mass,
        })
    );
    let unknown = an_offer().with_id(id_of(0xb9)).build();
    assert_eq!(
        outcome(&[unknown]),
        Err(OfferMoveOutcome::NotAnOfferOfTheArticle)
    );
}
