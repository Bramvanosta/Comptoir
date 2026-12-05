//! The cases of the TypeScript that judge the offers of an article (removed in CPT-06.20), each
//! kept.

use comptoir_kernel::{Quantity, Refusal, Unit};
use comptoir_purchasing::testing::{OfferBuilder, an_offer};
use comptoir_purchasing::{
    ArticleOffers, ArticleOffersOutcome, Offer, OfferAdding, OfferChange, OfferChanging,
    OfferChoiceOutcome, OfferDefinitionOutcome, OfferDescription, OfferDetails, OfferField,
    OfferId, OfferReplacement, OffersToWrite,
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
