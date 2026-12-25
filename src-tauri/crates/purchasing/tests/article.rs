//! The cases of the TypeScript that judge an article (removed in CPT-06.20), each kept.

use comptoir_kernel::{CalendarDay, Dimension, Quantity, QuantityOutcome, Ratio, Refusal, Unit};
use comptoir_purchasing::testing::an_article;
use comptoir_purchasing::{
    Article, ArticleChange, ArticleChangeOutcome, ArticleChanging, ArticleDefinitionOutcome,
    ArticleDescription, ArticleField, ArticleId, ArticleType, ValuesStamp, WeightField,
};
use uuid::Uuid;

/// The day a change is made, which stamps the values it gives: these changes give none.
fn a_stamp() -> ValuesStamp {
    ValuesStamp {
        day: CalendarDay::parse("2026-03-02").expect("a day"),
        preferred_offer: None,
    }
}

fn sixty_grams() -> Quantity {
    Quantity::of(60, Unit::Gram)
}

fn a_kilogram_and_thirty_grams() -> Quantity {
    Quantity::of(Ratio::of(103, 100), Unit::Kilogram)
}

/// An example egg, dosed in pieces, without any weight.
fn an_egg() -> ArticleDescription {
    ArticleDescription {
        id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00c2).into(),
        name: "Oeuf exemple".to_string(),
        article_type: ArticleType::Ingredient,
        unit: Unit::Piece,
        piece_weight: None,
        litre_weight: None,
        icon: None,
    }
}

fn refused_weight(field: WeightField, message: &str) -> Refusal<ArticleDefinitionOutcome> {
    Refusal {
        outcome: ArticleDefinitionOutcome::InvalidWeight { field },
        message: message.to_string(),
    }
}

fn defined(article: Article, changed_fields: &[ArticleField]) -> ArticleChanging {
    ArticleChanging {
        article,
        changed_fields: changed_fields.to_vec(),
    }
}

#[test]
fn is_defined_with_a_name_a_type_and_a_unit_and_no_weight() {
    let article = Article::define(an_egg()).expect("an article");

    assert_eq!(article.id(), an_egg().id);
    assert_eq!(article.name().value(), "Oeuf exemple");
    assert_eq!(article.article_type(), ArticleType::Ingredient);
    assert_eq!(article.unit(), Unit::Piece);
    assert_eq!(article.piece_weight(), None);
    assert_eq!(article.litre_weight(), None);
}

#[test]
fn is_refused_with_a_name_that_is_not_one() {
    let refusal = Article::define(ArticleDescription {
        name: " ".to_string(),
        ..an_egg()
    });

    assert_eq!(
        refusal,
        Err(Refusal {
            outcome: ArticleDefinitionOutcome::InvalidName,
            message: "the name of an article is empty: expected 1 to 120 characters".to_string(),
        })
    );
    assert_eq!(
        refusal.map_err(|r| r.outcome.field()),
        Err(ArticleField::Name)
    );
}

#[test]
fn holds_the_weight_of_a_piece_and_of_a_litre_whatever_its_unit_such_as_the_millilitre() {
    let article = an_article()
        .dosed_in(Unit::Millilitre)
        .with_piece_weight(sixty_grams())
        .with_litre_weight(a_kilogram_and_thirty_grams())
        .build();

    assert_eq!(article.piece_weight(), Some(&sixty_grams()));
    assert_eq!(article.litre_weight(), Some(&a_kilogram_and_thirty_grams()));
}

#[test]
fn is_refused_a_weight_that_is_not_a_mass_and_one_that_is_not_above_zero() {
    let in_litres = Article::define(ArticleDescription {
        piece_weight: Some(Quantity::of(1, Unit::Litre)),
        ..an_egg()
    });
    let zero = Article::define(ArticleDescription {
        litre_weight: Some(Quantity::of(0, Unit::Gram)),
        ..an_egg()
    });
    let negative = Article::define(ArticleDescription {
        piece_weight: Some(Quantity::of(-60, Unit::Gram)),
        ..an_egg()
    });

    assert_eq!(
        in_litres,
        Err(refused_weight(
            WeightField::PieceWeight,
            "the weight of a piece is a mass, in grams or kilograms, such as 60 g: it was given in litre",
        ))
    );
    assert_eq!(
        zero,
        Err(refused_weight(
            WeightField::LitreWeight,
            "the weight of a litre is a mass above zero, such as 60 g",
        ))
    );
    assert_eq!(
        negative,
        Err(refused_weight(
            WeightField::PieceWeight,
            "the weight of a piece is a mass above zero, such as 60 g",
        ))
    );
}

#[test]
fn gives_the_conversions_it_holds_a_piece_to_its_mass_a_volume_to_its_mass() {
    let article = an_article()
        .with_piece_weight(sixty_grams())
        .with_litre_weight(a_kilogram_and_thirty_grams())
        .build();

    let conversions = article.conversions();
    let [of_a_piece, of_a_litre] = conversions.as_slice() else {
        panic!("two conversions: {conversions:?}");
    };

    assert_eq!(
        Quantity::of(2, Unit::Piece).in_unit(Unit::Gram, Some(of_a_piece)),
        Ok(Quantity::of(120, Unit::Gram))
    );
    assert_eq!(
        Quantity::of(500, Unit::Millilitre).in_unit(Unit::Gram, Some(of_a_litre)),
        Ok(Quantity::of(515, Unit::Gram))
    );
    // The conversion of a piece links no volume to a mass.
    assert_eq!(
        Quantity::of(1, Unit::Litre)
            .in_unit(Unit::Gram, Some(of_a_piece))
            .map_err(|refusal| refusal.outcome),
        Err(QuantityOutcome::MissingConversion {
            from: Dimension::Volume,
            to: Dimension::Mass,
        })
    );
}

#[test]
fn gives_no_conversion_when_it_holds_no_weight() {
    assert_eq!(an_article().build().conversions(), []);
}

#[test]
fn changes_only_the_fields_a_change_gives_and_says_which_differ() {
    let article = an_article().with_piece_weight(sixty_grams()).build();

    let changing = article.changed_by(
        ArticleChange {
            name: Some("Farine exemple T65".to_string()),
            unit: Some(Unit::Kilogram),
            ..ArticleChange::default()
        },
        &a_stamp(),
    );

    assert_eq!(
        changing,
        Ok(defined(
            an_article()
                .named("Farine exemple T65")
                .dosed_in(Unit::Kilogram)
                .with_piece_weight(sixty_grams())
                .build(),
            &[ArticleField::Name, ArticleField::Unit],
        ))
    );
}

#[test]
fn changes_its_type() {
    let changing = an_article().build().changed_by(
        ArticleChange {
            article_type: Some(ArticleType::Packaging),
            ..ArticleChange::default()
        },
        &a_stamp(),
    );

    assert_eq!(
        changing,
        Ok(defined(
            an_article().of_type(ArticleType::Packaging).build(),
            &[ArticleField::Type],
        ))
    );
}

#[test]
fn gains_the_weight_of_a_litre_changes_it_and_loses_it_the_one_field_that_differs_each_time() {
    let unweighed = an_article().build();
    let weighed = an_article()
        .with_litre_weight(a_kilogram_and_thirty_grams())
        .build();
    let heavier = an_article()
        .with_litre_weight(Quantity::of(Ratio::of(13, 10), Unit::Kilogram))
        .build();
    let litre_weight = |weight: Option<&Quantity>| ArticleChange {
        litre_weight: Some(weight.cloned()),
        ..ArticleChange::default()
    };

    assert_eq!(
        unweighed.changed_by(litre_weight(weighed.litre_weight()), &a_stamp()),
        Ok(defined(weighed.clone(), &[ArticleField::LitreWeight]))
    );
    assert_eq!(
        weighed.changed_by(litre_weight(heavier.litre_weight()), &a_stamp()),
        Ok(defined(heavier.clone(), &[ArticleField::LitreWeight]))
    );
    assert_eq!(
        heavier.changed_by(litre_weight(None), &a_stamp()),
        Ok(defined(unweighed, &[ArticleField::LitreWeight]))
    );
}

#[test]
fn takes_as_a_change_a_weight_of_another_value_in_the_same_unit_60_g_to_70_g() {
    let article = an_article().with_piece_weight(sixty_grams()).build();

    let changing = article.changed_by(
        ArticleChange {
            piece_weight: Some(Some(Quantity::of(70, Unit::Gram))),
            ..ArticleChange::default()
        },
        &a_stamp(),
    );

    assert_eq!(
        changing,
        Ok(defined(
            an_article()
                .with_piece_weight(Quantity::of(70, Unit::Gram))
                .build(),
            &[ArticleField::PieceWeight],
        ))
    );
}

#[test]
fn takes_as_a_change_a_weight_of_the_same_value_in_another_unit_60_g_to_60_kg() {
    let article = an_article()
        .with_piece_weight(sixty_grams())
        .with_litre_weight(sixty_grams())
        .build();
    let sixty_kilograms = Quantity::of(60, Unit::Kilogram);

    let changing = article.changed_by(
        ArticleChange {
            piece_weight: Some(Some(sixty_kilograms.clone())),
            litre_weight: Some(Some(sixty_kilograms.clone())),
            ..ArticleChange::default()
        },
        &a_stamp(),
    );

    assert_eq!(
        changing,
        Ok(defined(
            an_article()
                .with_piece_weight(sixty_kilograms.clone())
                .with_litre_weight(sixty_kilograms)
                .build(),
            &[ArticleField::PieceWeight, ArticleField::LitreWeight],
        ))
    );
}

#[test]
fn is_the_same_article_when_every_field_given_has_the_value_it_had() {
    let article = an_article().with_piece_weight(sixty_grams()).build();

    let changing = article.changed_by(
        ArticleChange {
            name: Some("  Farine exemple T55 ".to_string()),
            article_type: Some(ArticleType::Ingredient),
            unit: None,
            piece_weight: Some(Some(Quantity::of(Ratio::of(120, 2), Unit::Gram))),
            litre_weight: Some(None),
            icon: Some("farine".to_string()),
            ..ArticleChange::default()
        },
        &a_stamp(),
    );

    assert_eq!(changing, Ok(defined(article, &[])));
}

#[test]
fn takes_as_a_change_a_name_written_in_another_case_and_a_weight_written_in_another_unit() {
    let article = an_article()
        .with_piece_weight(Quantity::of(1000, Unit::Gram))
        .build();

    let changing = article.changed_by(
        ArticleChange {
            name: Some("FARINE exemple T55".to_string()),
            piece_weight: Some(Some(Quantity::of(1, Unit::Kilogram))),
            ..ArticleChange::default()
        },
        &a_stamp(),
    );

    assert_eq!(
        changing.map(|changing| changing.changed_fields),
        Ok(vec![ArticleField::Name, ArticleField::PieceWeight])
    );
}

#[test]
fn loses_a_weight_that_a_change_gives_as_none() {
    let article = an_article().with_piece_weight(sixty_grams()).build();

    let changing = article.changed_by(
        ArticleChange {
            piece_weight: Some(None),
            ..ArticleChange::default()
        },
        &a_stamp(),
    );

    assert_eq!(
        changing,
        Ok(defined(an_article().build(), &[ArticleField::PieceWeight]))
    );
}

#[test]
fn refuses_a_change_as_it_refuses_a_definition_and_stays_as_it_was() {
    let article = an_article().build();

    assert_eq!(
        article.changed_by(ArticleChange {
            litre_weight: Some(Some(Quantity::of(1, Unit::Piece))),
            ..ArticleChange::default()
        }, &a_stamp()),
        Err(refused_weight(
            WeightField::LitreWeight,
            "the weight of a litre is a mass, in grams or kilograms, such as 60 g: it was given in piece",
        ))
        .map_err(|refusal| Refusal {
            outcome: ArticleChangeOutcome::Definition(refusal.outcome),
            message: refusal.message,
        })
    );
    assert_eq!(article, an_article().build());
}

// Beyond the cases of the TypeScript.

#[test]
fn is_refused_the_weight_of_a_piece_before_that_of_a_litre_when_both_are_not_one() {
    let refusal = Article::define(ArticleDescription {
        piece_weight: Some(Quantity::of(1, Unit::Litre)),
        litre_weight: Some(Quantity::of(0, Unit::Gram)),
        ..an_egg()
    });

    assert_eq!(
        refusal,
        Err(refused_weight(
            WeightField::PieceWeight,
            "the weight of a piece is a mass, in grams or kilograms, such as 60 g: it was given in litre",
        ))
    );
    assert_eq!(
        refusal.map_err(|r| r.outcome.field()),
        Err(ArticleField::PieceWeight)
    );
}

#[test]
fn is_not_the_same_article_as_one_of_another_id() {
    let other = ArticleId::from(Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00c9));

    assert_ne!(an_article().build(), an_article().with_id(other).build());
}

#[test]
fn has_an_id_that_is_the_uuid_it_is_made_from_and_written_as_it() {
    let uuid = Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00c9);
    let id = ArticleId::from(uuid);

    assert_eq!(Uuid::from(id), uuid);
    assert_eq!(id.to_string(), "00000000-0000-4000-8000-0000000000c9");
}

#[test]
fn cpt_25_7_ac2_an_article_defined_without_an_icon_has_the_one_its_name_suggests() {
    let egg = Article::define(an_egg()).map(|article| article.icon().as_str());
    let butter = Article::define(ArticleDescription {
        name: "Beurre doux 82 %".to_string(),
        ..an_egg()
    })
    .map(|article| article.icon().as_str());

    assert_eq!((egg, butter), (Ok("egg"), Ok("beurre")));
}

#[test]
fn cpt_25_7_ac2_an_article_whose_name_suggests_no_icon_has_the_icon_of_its_type() {
    let icons: Vec<_> = ArticleType::ALL
        .into_iter()
        .map(|article_type| {
            Article::define(ArticleDescription {
                name: "Exemple 42".to_string(),
                article_type,
                ..an_egg()
            })
            .map(|article| article.icon().as_str())
        })
        .collect();

    assert_eq!(icons, [Ok("wheat"), Ok("package"), Ok("the")]);
}

#[test]
fn cpt_25_7_ac3_an_article_defined_with_an_icon_has_it_and_a_key_outside_the_catalogue_is_refused_on_its_field()
 {
    let chosen = Article::define(ArticleDescription {
        icon: Some("citron".to_string()),
        ..an_egg()
    })
    .map(|article| article.icon().as_str());
    let refusal = Article::define(ArticleDescription {
        icon: Some("Citron".to_string()),
        ..an_egg()
    })
    .map(|_| ());

    assert_eq!(chosen, Ok("citron"));
    let refusal = refusal.expect_err("a key outside the catalogue");
    assert_eq!(refusal.outcome, ArticleDefinitionOutcome::InvalidIcon);
    assert_eq!(refusal.outcome.field(), ArticleField::Icon);
    assert_eq!(
        refusal.message,
        "the icon \"Citron\" is none of the catalogue"
    );
}

#[test]
fn cpt_25_7_ac3_a_change_of_the_icon_is_a_changed_field_and_a_new_name_keeps_the_icon() {
    let egg = Article::define(an_egg()).expect("the egg");

    let lemon = egg
        .changed_by(
            ArticleChange {
                icon: Some("citron".to_string()),
                ..ArticleChange::default()
            },
            &a_stamp(),
        )
        .expect("the change of the icon");
    let renamed = egg
        .changed_by(
            ArticleChange {
                name: Some("Beurre exemple".to_string()),
                ..ArticleChange::default()
            },
            &a_stamp(),
        )
        .expect("the change of the name");

    assert_eq!(lemon.changed_fields, [ArticleField::Icon]);
    assert_eq!(lemon.article.icon().as_str(), "citron");
    assert_eq!(renamed.changed_fields, [ArticleField::Name]);
    assert_eq!(renamed.article.icon().as_str(), "egg");
}
