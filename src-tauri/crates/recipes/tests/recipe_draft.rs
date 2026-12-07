//! The draft of a recipe from a sheet as read (CPT-24.4): the draft keeps what the reading
//! proposes and what was written beside it; every number, unit, time and match is the core's, and
//! what it cannot read is a line to review with its reason. Examples on the fictional sheet of the
//! mockup, a lemon and poppy seed cake, and on a fictional brioche written short, the model of the
//! acceptance of 0.1.0-rc.5.

use comptoir_kernel::{Quantity, Ratio, Unit};
use comptoir_recipes::{
    Appliance, ApplianceAsRead, ApplianceId, Article, ArticleId, ArticleType, CategoryColour,
    CategoryId, CategoryNamed, DraftAppliance, DraftCategory, DraftContent, DraftStep, Known,
    LineAsRead, PhotoShows, ReadAndProposed, RecipeDraft, RecipeId, RecipeNamed, ReviewReason,
    SheetAsRead, StepAsRead, TimeAsRead, draft_of, look_of_a_new_category,
};
use uuid::Uuid;

fn article(number: u128, name: &str, unit: Unit) -> Article {
    Article {
        id: ArticleId::from(Uuid::from_u128(number)),
        name: name.to_string(),
        r#type: ArticleType::Ingredient,
        unit,
        icon: comptoir_recipes::testing::wheat(),
        variants: Vec::new(),
    }
}

fn flour() -> Article {
    article(1, "Farine T55", Unit::Gram)
}

fn eggs() -> Article {
    article(2, "Oeufs entiers", Unit::Gram)
}

fn butter() -> Article {
    article(3, "Beurre doux", Unit::Gram)
}

fn lemon_curd() -> RecipeNamed {
    RecipeNamed {
        id: RecipeId::from(Uuid::from_u128(9)),
        name: "Crème citron".to_string(),
    }
}

fn biscuits() -> CategoryNamed {
    CategoryNamed {
        id: CategoryId::from(Uuid::from_u128(20)),
        name: "Biscuits".to_string(),
    }
}

/// A line whose name is taken as written.
fn line(written: &str, quantity: &str, unit: &str, name: &str) -> LineAsRead {
    let given = |text: &str| (!text.is_empty()).then(|| text.to_string());
    LineAsRead {
        written: written.to_string(),
        quantity: given(quantity),
        unit: given(unit),
        name: ReadAndProposed {
            written: given(name),
            proposed: None,
        },
        note: None,
        is_legible: true,
    }
}

/// A line whose name the reading proposes in the place of the one written.
fn proposed_line(written: &str, quantity: &str, unit: &str, name: (&str, &str)) -> LineAsRead {
    LineAsRead {
        name: ReadAndProposed::proposing(name.0, name.1),
        ..line(written, quantity, unit, name.0)
    }
}

fn step(text: &str) -> StepAsRead {
    StepAsRead {
        text: ReadAndProposed::as_written(text),
        ..StepAsRead::default()
    }
}

fn time(written: &str, minutes: i64) -> Option<TimeAsRead> {
    Some(TimeAsRead {
        written: written.to_string(),
        minutes,
    })
}

fn sheet(lines: Vec<LineAsRead>, r#yield: &str, steps: Vec<StepAsRead>) -> SheetAsRead {
    SheetAsRead {
        shows: PhotoShows::ARecipe,
        name: ReadAndProposed::as_written("Cake citron pavot"),
        r#yield: Some(r#yield.to_string()),
        category: None,
        lines,
        steps,
    }
}

/// The draft of the sheet on the articles, the recipes and the categories given.
fn drafted(
    sheet: &SheetAsRead,
    articles: &[Article],
    recipes: &[RecipeNamed],
    categories: &[CategoryNamed],
) -> RecipeDraft {
    draft_of(
        sheet,
        &Known {
            articles,
            recipes,
            categories,
            appliances: &[],
        },
    )
}

fn grams(value: i64) -> Option<Quantity> {
    Some(Quantity::of(Ratio::of(value, 1), Unit::Gram))
}

#[test]
fn ac1_a_name_the_search_answers_alone_is_that_article_in_the_quantity_read() {
    let draft = drafted(
        &sheet(
            vec![line("250 g farine", "250", "g", "farine")],
            "2 cakes",
            vec![],
        ),
        &[flour(), butter()],
        &[lemon_curd()],
        &[],
    );

    let read = &draft.lines[0];
    assert_eq!(
        read.content,
        DraftContent::Article {
            id: flour().id,
            name: "Farine T55".to_string()
        }
    );
    assert_eq!(read.quantity, grams(250));
    assert_eq!(read.to_review, None);
    assert_eq!(read.written, "250 g farine");
}

#[test]
fn a_name_folded_as_a_recipe_is_that_recipe_nested() {
    let draft = drafted(
        &sheet(
            vec![line("300 g crème citron", "300", "g", "Creme citron")],
            "2 cakes",
            vec![],
        ),
        &[flour()],
        &[lemon_curd()],
        &[],
    );

    assert_eq!(
        draft.lines[0].content,
        DraftContent::Recipe {
            id: lemon_curd().id,
            name: "Crème citron".to_string()
        }
    );
    assert_eq!(draft.lines[0].to_review, None);
}

#[test]
fn ac2_a_name_of_nothing_known_is_a_new_ingredient_in_the_unit_read() {
    let draft = drafted(
        &sheet(
            vec![
                line("20 g graines de pavot", "20", "g", "graines de pavot"),
                line("10 cl lait", "10", "cl", "lait entier"),
                line("2 citrons jaunes", "2", "", "citrons jaunes"),
            ],
            "2 cakes",
            vec![],
        ),
        &[flour()],
        &[],
        &[],
    );

    let new = |name: &str, unit| DraftContent::NewIngredient {
        name: name.to_string(),
        unit,
    };
    assert_eq!(draft.lines[0].content, new("Graines de pavot", Unit::Gram));
    assert_eq!(draft.lines[1].content, new("Lait entier", Unit::Millilitre));
    assert_eq!(
        draft.lines[1].quantity,
        Some(Quantity::of(Ratio::of(100, 1), Unit::Millilitre))
    );
    assert_eq!(draft.lines[2].content, new("Citrons jaunes", Unit::Piece));
    assert!(draft.lines.iter().all(|line| line.to_review.is_none()));
}

#[test]
fn ac3_each_line_the_core_cannot_complete_is_to_review_with_its_reason() {
    let mut illegible = line("1 pinc… s…", "", "", "");
    illegible.is_legible = false;
    let draft = drafted(
        &sheet(
            vec![
                line("1 sachet levure", "1", "sachet", "levure"),
                line("4 oeufs", "4", "", "oeufs"),
                line("beurre pour les moules", "", "", "beurre"),
                illegible,
            ],
            "2 cakes",
            vec![],
        ),
        &[flour(), eggs(), butter()],
        &[],
        &[],
    );

    let reasons: Vec<Option<ReviewReason>> =
        draft.lines.iter().map(|line| line.to_review).collect();
    assert_eq!(
        reasons,
        vec![
            Some(ReviewReason::UnknownUnit),
            Some(ReviewReason::AnotherDimension),
            Some(ReviewReason::NoQuantity),
            Some(ReviewReason::Illegible),
        ]
    );
    assert_eq!(draft.lines[0].unit_written.as_deref(), Some("sachet"));
    assert_eq!(
        draft.lines[1].content,
        DraftContent::Article {
            id: eggs().id,
            name: "Oeufs entiers".to_string()
        }
    );
    assert_eq!(draft.lines_to_review(), 4);
}

#[test]
fn ac4_the_yield_and_the_times_of_the_steps_are_read_by_the_core() {
    let draft = drafted(
        &sheet(
            vec![],
            "2 cakes",
            vec![
                StepAsRead {
                    working: time("10 min", 10),
                    ..step("Blanchir les oeufs et le sucre.")
                },
                StepAsRead {
                    appliance: Some(ApplianceAsRead {
                        name: "four ventilé".to_string(),
                        time: time("45 min", 45).expect("a time"),
                    }),
                    ..step("Cuire.")
                },
                StepAsRead {
                    resting: time("une nuit", 720),
                    ..step("Laisser reposer.")
                },
            ],
        ),
        &[],
        &[],
        &[],
    );

    assert_eq!(
        draft.r#yield.quantity,
        Some(Quantity::of(Ratio::of(2, 1), Unit::Piece))
    );
    assert_eq!(draft.r#yield.noun.as_deref(), Some("cakes"));
    let step = |text: &str, working, appliance: Option<(&str, i64)>| DraftStep {
        text: text.to_string(),
        text_written: None,
        working_time: working,
        resting_time: None,
        appliance: appliance.map(|(name, minutes)| DraftAppliance {
            name: name.to_string(),
            appliance_id: None,
            minutes,
        }),
    };
    assert_eq!(
        draft.steps,
        vec![
            step("Blanchir les oeufs et le sucre.", Some(10), None),
            step("Cuire.", None, Some(("Four ventilé", 45))),
            // "une nuit" writes no number: the 720 minutes proposed are not the sheet's.
            step("Laisser reposer.", None, None),
        ]
    );
}

#[test]
fn a_yield_in_a_mass_hours_and_fractions_are_read() {
    let draft = drafted(
        &sheet(
            vec![line("1/2 kg beurre", "1/2", "kg", "beurre doux")],
            "pour 1,2 kg",
            vec![StepAsRead {
                resting: time("1 h 30", 90),
                ..step("Reposer.")
            }],
        ),
        &[butter()],
        &[],
        &[],
    );

    assert_eq!(
        draft.r#yield.quantity,
        Some(Quantity::of(Ratio::of(6, 5), Unit::Kilogram))
    );
    assert_eq!(draft.r#yield.noun, None);
    assert_eq!(
        draft.lines[0].quantity,
        Some(Quantity::of(Ratio::of(1, 2), Unit::Kilogram))
    );
    assert_eq!(draft.steps[0].resting_time, Some(90));
}

#[test]
fn a_yield_the_core_cannot_read_is_left_empty() {
    let draft = drafted(&sheet(vec![], "un grand plat", vec![]), &[], &[], &[]);

    assert_eq!(draft.r#yield.quantity, None);
    assert_eq!(draft.r#yield.written.as_deref(), Some("un grand plat"));
}

// The acceptance of 0.1.0-rc.5: a fictional brioche written short, read and proposed.

fn brioche(name: ReadAndProposed, category: Option<&str>, steps: Vec<StepAsRead>) -> SheetAsRead {
    SheetAsRead {
        name,
        category: category.map(str::to_string),
        steps,
        ..sheet(vec![], "", vec![])
    }
}

#[test]
fn recette_rc5_entry_9_the_name_proposed_is_kept_and_the_name_written_beside_it() {
    let proposed = drafted(
        &brioche(
            ReadAndProposed::proposing("Recette brioche (2 pièces)", "Brioche"),
            None,
            vec![],
        ),
        &[],
        &[],
        &[],
    );
    let as_written = drafted(
        &brioche(
            ReadAndProposed::proposing("Brioche", "Brioche"),
            None,
            vec![],
        ),
        &[],
        &[],
        &[],
    );
    let without_its_capital = drafted(
        &brioche(
            ReadAndProposed::proposing("brioche", "brioche"),
            None,
            vec![],
        ),
        &[],
        &[],
        &[],
    );

    assert_eq!(proposed.name.as_deref(), Some("Brioche"));
    assert_eq!(
        proposed.name_written.as_deref(),
        Some("Recette brioche (2 pièces)")
    );
    assert_eq!(as_written.name.as_deref(), Some("Brioche"));
    assert_eq!(as_written.name_written, None);
    assert_eq!(without_its_capital.name.as_deref(), Some("Brioche"));
    assert_eq!(without_its_capital.name_written.as_deref(), Some("brioche"));
}

#[test]
fn recette_rc5_entry_10_a_new_article_takes_its_capital_a_known_one_keeps_its_name_and_what_follows_is_a_note()
 {
    let mut flour_set_aside = proposed_line(
        "500 g farine, → 25g (475g restants)",
        "500",
        "g",
        ("farine", "Farine T55"),
    );
    flour_set_aside.note = Some("dont 25 g mis de côté".to_string());
    let draft = drafted(
        &sheet(
            vec![
                flour_set_aside,
                proposed_line("250 g lait", "250", "g", ("lait", "Lait")),
                line("9 g sel", "9", "g", "sel"),
                line("100 g Beurre doux", "100", "g", "Beurre doux"),
            ],
            "",
            vec![],
        ),
        &[flour(), butter()],
        &[],
        &[],
    );

    assert_eq!(
        draft.lines[0].content,
        DraftContent::Article {
            id: flour().id,
            name: "Farine T55".to_string()
        }
    );
    assert_eq!(
        draft.lines[0].note.as_deref(),
        Some("dont 25 g mis de côté")
    );
    assert!(draft.lines[0].is_interpreted);
    assert_eq!(
        draft.lines[1].content,
        DraftContent::NewIngredient {
            name: "Lait".to_string(),
            unit: Unit::Gram
        }
    );
    assert!(draft.lines[1].is_interpreted);
    // A name taken as written is not marked, even given its capital by the core.
    assert_eq!(
        draft.lines[2].content,
        DraftContent::NewIngredient {
            name: "Sel".to_string(),
            unit: Unit::Gram
        }
    );
    assert!(!draft.lines[2].is_interpreted);
    assert!(!draft.lines[3].is_interpreted);
}

#[test]
fn recette_rc5_entry_10_a_name_proposed_unknown_but_written_as_a_known_one_is_that_one() {
    let draft = drafted(
        &sheet(
            vec![proposed_line(
                "150 g beurre doux",
                "150",
                "g",
                ("beurre doux", "Beurre AOP"),
            )],
            "",
            vec![],
        ),
        &[butter()],
        &[],
        &[],
    );

    assert_eq!(
        draft.lines[0].content,
        DraftContent::Article {
            id: butter().id,
            name: "Beurre doux".to_string()
        }
    );
}

/// The times of a step of the draft: working, resting, and the appliance with its time.
type StepTimes = (Option<i64>, Option<i64>, Option<(String, i64)>);

/// The name and the time of the appliance of a step of the draft.
fn name_and_time(appliance: Option<&DraftAppliance>) -> Option<(String, i64)> {
    appliance.map(|appliance| (appliance.name.clone(), appliance.minutes))
}

/// The steps of the fictional brioche as the reading sorts their times.
fn steps_of_the_brioche() -> Vec<StepAsRead> {
    vec![
        StepAsRead {
            text: ReadAndProposed::proposing(
                "petrir 5 min de pétrissage + sel",
                "Pétrir 5 min, puis ajouter le sel.",
            ),
            appliance: Some(ApplianceAsRead {
                name: "pétrin".to_string(),
                time: time("5 min de pétrissage", 5).expect("a time"),
            }),
            ..StepAsRead::default()
        },
        StepAsRead {
            text: ReadAndProposed::proposing(
                "petrir encore 8 a 12 min",
                "Pétrir encore 8 à 12 min.",
            ),
            appliance: Some(ApplianceAsRead {
                name: "Pétrin".to_string(),
                time: time("8 a 12 min", 12).expect("a time"),
            }),
            ..StepAsRead::default()
        },
        StepAsRead {
            text: ReadAndProposed::proposing(
                "laisser pousser 1h à 1h15 a température",
                "Laisser pousser 1 h à 1 h 15 à température ambiante.",
            ),
            resting: time("1h à 1h15", 75),
            ..StepAsRead::default()
        },
        StepAsRead {
            text: ReadAndProposed::proposing(
                "degazer rabattre, mettre au repos au frais 30 min",
                "Dégazer, rabattre, puis mettre au frais 30 min.",
            ),
            resting: time("au repos au frais 30 min", 30),
            ..StepAsRead::default()
        },
        StepAsRead {
            text: ReadAndProposed::proposing("Façonner.", "Façonner."),
            working: time("10 min", 10),
            ..StepAsRead::default()
        },
    ]
}

#[test]
fn recette_rc5_entries_11_12_and_19_the_times_sorted_by_the_reading_are_kept_a_range_at_its_upper_bound()
 {
    let draft = drafted(
        &brioche(
            ReadAndProposed::as_written("Brioche"),
            None,
            steps_of_the_brioche(),
        ),
        &[],
        &[],
        &[],
    );

    let times: Vec<StepTimes> = draft
        .steps
        .iter()
        .map(|step| {
            (
                step.working_time,
                step.resting_time,
                name_and_time(step.appliance.as_ref()),
            )
        })
        .collect();
    assert_eq!(
        times,
        vec![
            (None, None, Some(("Pétrin".to_string(), 5))),
            (None, None, Some(("Pétrin".to_string(), 12))),
            (None, Some(75), None),
            (None, Some(30), None),
            (Some(10), None, None),
        ]
    );
}

#[test]
fn recette_rc5_entry_11_a_time_the_words_of_the_sheet_do_not_hold_is_never_kept() {
    let draft = drafted(
        &brioche(
            ReadAndProposed::as_written("Brioche"),
            None,
            vec![
                StepAsRead {
                    working: time("5 min", 6),
                    resting: time("pousse", 60),
                    appliance: Some(ApplianceAsRead {
                        name: "Four".to_string(),
                        time: time("45 min", -45).expect("a time"),
                    }),
                    ..step("Cuire.")
                },
                StepAsRead {
                    appliance: Some(ApplianceAsRead {
                        name: " ".to_string(),
                        time: time("12 min", 12).expect("a time"),
                    }),
                    ..step("Pétrir.")
                },
            ],
        ),
        &[],
        &[],
        &[],
    );

    for step in &draft.steps {
        assert_eq!(
            (step.working_time, step.resting_time, &step.appliance),
            (None, None, &None),
            "{}",
            step.text
        );
    }
}

#[test]
fn recette_rc5_entry_13_the_text_proposed_is_kept_and_the_text_written_beside_it() {
    let draft = drafted(
        &brioche(
            ReadAndProposed::as_written("Brioche"),
            None,
            steps_of_the_brioche(),
        ),
        &[],
        &[],
        &[],
    );

    assert_eq!(draft.steps[0].text, "Pétrir 5 min, puis ajouter le sel.");
    assert_eq!(
        draft.steps[0].text_written.as_deref(),
        Some("petrir 5 min de pétrissage + sel")
    );
    assert_eq!(draft.steps[4].text, "Façonner.");
    assert_eq!(draft.steps[4].text_written, None);
}

#[test]
fn recette_rc5_entry_16_a_category_proposed_is_the_one_of_its_folded_name_or_a_new_one() {
    let category_of = |proposed: Option<&str>| {
        drafted(
            &brioche(ReadAndProposed::as_written("Brioche"), proposed, vec![]),
            &[],
            &[],
            &[biscuits()],
        )
        .category
    };

    let existing = Some(DraftCategory::Existing {
        id: biscuits().id,
        name: "Biscuits".to_string(),
    });
    assert_eq!(category_of(Some("biscuits")), existing);
    assert_eq!(category_of(Some("Bîscuits ")), existing);
    assert_eq!(
        category_of(Some("viennoiseries")),
        Some(DraftCategory::New {
            name: "Viennoiseries".to_string()
        })
    );
    assert_eq!(category_of(Some(" ")), None);
    assert_eq!(category_of(None), None);
}

#[test]
fn recette_rc5_entry_16_a_new_category_takes_the_icon_and_the_hue_the_lexicon_gives_its_name() {
    let (icon, colour) = look_of_a_new_category("Viennoiseries");
    assert_eq!((icon.name(), colour), ("croissant", CategoryColour::Amber));

    let (icon, colour) = look_of_a_new_category("Zzz exemple");
    assert_eq!((icon.name(), colour), ("tartelette", CategoryColour::Gold));
}

/// An appliance of the venue as a step reads it, an example.
fn appliance(number: u128, name: &str) -> Appliance {
    Appliance {
        id: ApplianceId::from(Uuid::from_u128(number)),
        name: comptoir_kernel::Name::parse(name, "an appliance").expect("a name"),
    }
}

/// The appliances of the venue of CPT-11.11: "Four ventilé" and "Batteur mélangeur".
fn appliances_of_the_venue() -> Vec<Appliance> {
    vec![
        appliance(40, "Four ventilé"),
        appliance(41, "Batteur mélangeur"),
    ]
}

/// A step of the brioche whose appliance is read under the name given, for the time given.
fn step_on(text: &str, name: &str, written: &str, minutes: i64) -> StepAsRead {
    StepAsRead {
        appliance: Some(ApplianceAsRead {
            name: name.to_string(),
            time: time(written, minutes).expect("a time"),
        }),
        ..step(text)
    }
}

/// The draft of the sheet on the appliances given, nothing else known.
fn drafted_on(sheet: &SheetAsRead, appliances: &[Appliance]) -> RecipeDraft {
    draft_of(
        sheet,
        &Known {
            articles: &[],
            recipes: &[],
            categories: &[],
            appliances,
        },
    )
}

#[test]
fn cpt_11_11_ac1_an_appliance_read_without_its_accents_nor_its_capitals_is_the_venues_by_its_current_name()
 {
    let venue = appliances_of_the_venue();
    let draft = drafted_on(
        &brioche(
            ReadAndProposed::as_written("Brioche"),
            None,
            vec![step_on(
                "Pétrir 5 min, puis ajouter le sel.",
                "batteur melangeur",
                "5 min",
                5,
            )],
        ),
        &venue,
    );

    assert_eq!(
        draft.steps[0].appliance,
        Some(DraftAppliance {
            name: "Batteur mélangeur".to_string(),
            appliance_id: Some(ApplianceId::from(Uuid::from_u128(41))),
            minutes: 5,
        })
    );
}

#[test]
fn cpt_11_11_ac2_a_name_the_venue_does_not_have_is_kept_alone_with_its_capital() {
    let venue = appliances_of_the_venue();
    let draft = drafted_on(
        &brioche(
            ReadAndProposed::as_written("Brioche"),
            None,
            vec![step_on(
                "Cuire 20 min à 180 °C.",
                "four à sole",
                "20 min",
                20,
            )],
        ),
        &venue,
    );

    assert_eq!(
        draft.steps[0].appliance,
        Some(DraftAppliance {
            name: "Four à sole".to_string(),
            appliance_id: None,
            minutes: 20,
        })
    );
}

#[test]
fn cpt_11_11_ac4_without_an_appliance_of_the_venue_every_name_read_is_kept_alone() {
    let draft = drafted_on(
        &brioche(
            ReadAndProposed::as_written("Brioche"),
            None,
            vec![
                step_on("Pétrir 5 min.", "Batteur mélangeur", "5 min", 5),
                step_on("Cuire 20 min.", "Four ventilé", "20 min", 20),
            ],
        ),
        &[],
    );

    let read: Vec<(String, Option<ApplianceId>)> = draft
        .steps
        .iter()
        .filter_map(|step| step.appliance.as_ref())
        .map(|appliance| (appliance.name.clone(), appliance.appliance_id))
        .collect();
    assert_eq!(
        read,
        vec![
            ("Batteur mélangeur".to_string(), None),
            ("Four ventilé".to_string(), None),
        ]
    );
}
