//! The allergens of an article (CPT-26.1): the fourteen of Annex II of Regulation (EU) 1169/2011,
//! the cereals of its gluten, the nuts of its fruits à coque and its traces, typed by their keys and
//! refused as the decisions of 2026-12-23 and 2026-12-24 say. Every case is an example.

use comptoir_kernel::Refusal;
use comptoir_purchasing::{Allergen, Allergens, AllergensChange, AllergensOutcome, Cereal, Nut};

fn keys(keys: &[&str]) -> Option<Vec<String>> {
    Some(keys.iter().map(|key| (*key).to_string()).collect())
}

fn typed(change: AllergensChange) -> Result<Allergens, Refusal<AllergensOutcome>> {
    Allergens::NotTyped.changed_by(&change)
}

fn outcome(change: AllergensChange) -> AllergensOutcome {
    typed(change).expect_err("a refusal").outcome
}

/// CPT-26.17: each of the fourteen has its icon of the group "Allergènes" of the catalogue, as
/// `print.mjs` draws them.
#[test]
fn each_of_the_fourteen_has_its_icon_of_the_group_allergenes() {
    let icons: Vec<(&str, &str)> = Allergen::ALL
        .iter()
        .map(|allergen| (allergen.key(), allergen.icon().as_str()))
        .collect();

    assert_eq!(
        icons,
        [
            ("gluten", "wheat"),
            ("crustaceans", "shrimp"),
            ("eggs", "egg"),
            ("fish", "fish"),
            ("peanuts", "arachide"),
            ("soybeans", "bean"),
            ("milk", "milk"),
            ("nuts", "nut"),
            ("celery", "celeri"),
            ("mustard", "moutarde"),
            ("sesame", "sesame"),
            ("sulphites", "sulfites"),
            ("lupin", "lupin"),
            ("molluscs", "shell"),
        ]
    );
}

#[test]
fn the_fourteen_are_those_of_annex_ii_in_its_order_with_their_keys_and_its_words() {
    let said: Vec<(&str, &str)> = Allergen::ALL
        .iter()
        .map(|allergen| (allergen.key(), allergen.name()))
        .collect();

    assert_eq!(
        said,
        [
            ("gluten", "Gluten"),
            ("crustaceans", "Crustacés"),
            ("eggs", "Œufs"),
            ("fish", "Poissons"),
            ("peanuts", "Arachides"),
            ("soybeans", "Soja"),
            ("milk", "Lait"),
            ("nuts", "Fruits à coque"),
            ("celery", "Céleri"),
            ("mustard", "Moutarde"),
            ("sesame", "Sésame"),
            ("sulphites", "Sulfites"),
            ("lupin", "Lupin"),
            ("molluscs", "Mollusques"),
        ]
    );
}

#[test]
fn the_cereals_and_the_nuts_are_those_of_points_1_and_8_of_annex_ii_in_its_order() {
    let cereals: Vec<&str> = Cereal::ALL.iter().map(|cereal| cereal.name()).collect();
    let nuts: Vec<&str> = Nut::ALL.iter().map(|nut| nut.name()).collect();

    assert_eq!(
        cereals,
        ["blé", "seigle", "orge", "avoine", "épeautre", "kamut"]
    );
    assert_eq!(
        nuts,
        [
            "amandes",
            "noisettes",
            "noix",
            "noix de cajou",
            "noix de pécan",
            "noix du Brésil",
            "pistaches",
            "noix de macadamia",
        ]
    );
}

#[test]
fn none_given_is_typed_with_none_which_is_not_the_same_as_not_typed() {
    let none = typed(AllergensChange {
        allergens: keys(&[]),
        ..AllergensChange::default()
    })
    .expect("typed");

    assert_eq!(none, Allergens::none());
    assert_ne!(none, Allergens::NotTyped);
}

/// AC3: an allergen given both as contained and as a trace is refused `invalid_traces`, naming it.
#[test]
fn ac3_an_allergen_contained_and_a_trace_is_refused_invalid_traces_naming_it() {
    let refusal = typed(AllergensChange {
        allergens: keys(&["soybeans", "milk"]),
        traces: keys(&["nuts", "milk"]),
        ..AllergensChange::default()
    })
    .expect_err("a refusal");

    assert_eq!(
        refusal,
        Refusal {
            outcome: AllergensOutcome::InvalidTraces {
                allergens: vec![Allergen::Milk]
            },
            message: "an allergen the article contains is not also a trace: Lait".to_string(),
        }
    );
}

/// AC3: a key that is none of the fourteen is refused `invalid_allergen`, as a trace or contained.
#[test]
fn ac3_a_key_none_of_the_fourteen_is_refused_invalid_allergen() {
    let contained = typed(AllergensChange {
        allergens: keys(&["milk", "kiwi"]),
        ..AllergensChange::default()
    })
    .expect_err("a refusal");
    let trace = outcome(AllergensChange {
        traces: keys(&["Milk"]),
        ..AllergensChange::default()
    });

    assert_eq!(
        contained,
        Refusal {
            outcome: AllergensOutcome::InvalidAllergen {
                key: "kiwi".to_string()
            },
            message: "the allergen \"kiwi\" is none of the fourteen of Annex II".to_string(),
        }
    );
    assert_eq!(
        trace,
        AllergensOutcome::InvalidAllergen {
            key: "Milk".to_string()
        }
    );
}

/// AC4: gluten contained without a cereal, or fruits à coque without a nut, is refused
/// `kinds_missing` naming the allergen.
#[test]
fn ac4_gluten_without_a_cereal_or_nuts_without_a_nut_are_refused_kinds_missing() {
    let gluten = typed(AllergensChange {
        allergens: keys(&["gluten"]),
        ..AllergensChange::default()
    })
    .expect_err("a refusal");
    let nuts = outcome(AllergensChange {
        allergens: keys(&["nuts", "milk"]),
        cereals: keys(&[]),
        ..AllergensChange::default()
    });
    let both = outcome(AllergensChange {
        allergens: keys(&["nuts", "gluten"]),
        ..AllergensChange::default()
    });

    assert_eq!(
        gluten,
        Refusal {
            outcome: AllergensOutcome::KindsMissing {
                allergens: vec![Allergen::Gluten]
            },
            message: "the article contains Gluten: say which, among blé, seigle, orge, avoine, épeautre, kamut".to_string(),
        }
    );
    assert_eq!(
        nuts,
        AllergensOutcome::KindsMissing {
            allergens: vec![Allergen::Nuts]
        }
    );
    assert_eq!(
        both,
        AllergensOutcome::KindsMissing {
            allergens: vec![Allergen::Gluten, Allergen::Nuts]
        }
    );
}

/// AC4: a cereal without gluten contained, or a nut without fruits à coque, is refused
/// `kinds_without_allergen`; a trace of either records no kind.
#[test]
fn ac4_a_cereal_without_gluten_or_a_nut_without_nuts_are_refused_kinds_without_allergen() {
    let cereal = typed(AllergensChange {
        allergens: keys(&["milk"]),
        cereals: keys(&["wheat"]),
        traces: keys(&["gluten"]),
        ..AllergensChange::default()
    })
    .expect_err("a refusal");
    let nut = outcome(AllergensChange {
        nut_kinds: keys(&["hazelnuts"]),
        traces: keys(&["nuts"]),
        ..AllergensChange::default()
    });
    let traces_alone = typed(AllergensChange {
        allergens: keys(&[]),
        traces: keys(&["nuts", "gluten"]),
        ..AllergensChange::default()
    });

    assert_eq!(
        cereal,
        Refusal {
            outcome: AllergensOutcome::KindsWithoutAllergen {
                allergens: vec![Allergen::Gluten]
            },
            message: "cereals are given for Gluten, which the article does not contain".to_string(),
        }
    );
    assert_eq!(
        nut,
        AllergensOutcome::KindsWithoutAllergen {
            allergens: vec![Allergen::Nuts]
        }
    );
    let traces = traces_alone.expect("typed").as_typed().map(|t| t.traces());
    assert_eq!(traces, Some(vec![Allergen::Gluten, Allergen::Nuts]));
}

/// AC4: a cereal or a nut that is none of its list is refused `invalid_allergen`, naming the key.
#[test]
fn ac4_a_kind_none_of_annex_ii_is_refused_invalid_allergen() {
    let cereal = typed(AllergensChange {
        allergens: keys(&["gluten"]),
        cereals: keys(&["maize"]),
        ..AllergensChange::default()
    })
    .expect_err("a refusal");
    let nut = outcome(AllergensChange {
        allergens: keys(&["nuts"]),
        nut_kinds: keys(&["coconut"]),
        ..AllergensChange::default()
    });

    assert_eq!(
        cereal.message,
        "the cereal \"maize\" is none of the six of Annex II"
    );
    assert_eq!(
        nut,
        AllergensOutcome::InvalidAllergen {
            key: "coconut".to_string()
        }
    );
}

/// AC4: épeautre and blé read back in the order of Annex II, as the allergens and the nuts do,
/// each once.
#[test]
fn ac4_the_allergens_and_their_kinds_read_back_in_the_order_of_annex_ii_each_once() {
    let allergens = typed(AllergensChange {
        allergens: keys(&["nuts", "milk", "gluten", "eggs", "milk"]),
        cereals: keys(&["spelt", "wheat"]),
        nut_kinds: keys(&["pistachios", "almonds"]),
        traces: keys(&["sesame", "soybeans"]),
    })
    .expect("typed");

    let typed = allergens.as_typed().expect("typed");
    assert_eq!(
        typed.contained(),
        [
            Allergen::Gluten,
            Allergen::Eggs,
            Allergen::Milk,
            Allergen::Nuts
        ]
    );
    assert_eq!(typed.cereals(), [Cereal::Wheat, Cereal::Spelt]);
    assert_eq!(typed.nuts(), [Nut::Almonds, Nut::Pistachios]);
    assert_eq!(typed.traces(), [Allergen::Soybeans, Allergen::Sesame]);
}

#[test]
fn a_part_not_given_keeps_what_was_typed_and_nothing_given_keeps_them_as_they_are() {
    let flour = typed(AllergensChange {
        allergens: keys(&["gluten"]),
        cereals: keys(&["wheat"]),
        ..AllergensChange::default()
    })
    .expect("typed");

    let with_a_trace = flour
        .changed_by(&AllergensChange {
            traces: keys(&["sesame"]),
            ..AllergensChange::default()
        })
        .expect("typed");

    let typed = with_a_trace.as_typed().expect("typed");
    assert_eq!(
        (typed.contained(), typed.cereals(), typed.traces()),
        (
            vec![Allergen::Gluten],
            vec![Cereal::Wheat],
            vec![Allergen::Sesame]
        )
    );
    assert_eq!(
        Allergens::NotTyped.changed_by(&AllergensChange::default()),
        Ok(Allergens::NotTyped)
    );
}
