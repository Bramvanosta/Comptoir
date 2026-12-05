//! The draft of a recipe from a sheet as read (CPT-24.4): every number, unit, time and match is
//! the core's, and what it cannot read is a line to review with its reason. Examples on the
//! fictional sheet of the mockup, a lemon and poppy seed cake.

use comptoir_kernel::{Quantity, Ratio, Unit};
use comptoir_recipes::{
    Article, ArticleId, ArticleType, DraftContent, DraftStep, LineAsRead, PhotoShows, RecipeId,
    RecipeNamed, ReviewReason, SheetAsRead, StepAsRead, draft_of,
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

fn line(written: &str, quantity: &str, unit: &str, name: &str) -> LineAsRead {
    let given = |text: &str| (!text.is_empty()).then(|| text.to_string());
    LineAsRead {
        written: written.to_string(),
        quantity: given(quantity),
        unit: given(unit),
        name: given(name),
        note: None,
        is_legible: true,
    }
}

fn sheet(lines: Vec<LineAsRead>, r#yield: &str, steps: Vec<StepAsRead>) -> SheetAsRead {
    SheetAsRead {
        shows: PhotoShows::ARecipe,
        name: Some("Cake citron pavot".to_string()),
        r#yield: Some(r#yield.to_string()),
        lines,
        steps,
    }
}

fn grams(value: i64) -> Option<Quantity> {
    Some(Quantity::of(Ratio::of(value, 1), Unit::Gram))
}

#[test]
fn ac1_a_name_the_search_answers_alone_is_that_article_in_the_quantity_read() {
    let draft = draft_of(
        &sheet(
            vec![line("250 g farine", "250", "g", "farine")],
            "2 cakes",
            vec![],
        ),
        &[flour(), butter()],
        &[lemon_curd()],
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
    let draft = draft_of(
        &sheet(
            vec![line("300 g crème citron", "300", "g", "Creme citron")],
            "2 cakes",
            vec![],
        ),
        &[flour()],
        &[lemon_curd()],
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
    let draft = draft_of(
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
    );

    let new = |name: &str, unit| DraftContent::NewIngredient {
        name: name.to_string(),
        unit,
    };
    assert_eq!(draft.lines[0].content, new("graines de pavot", Unit::Gram));
    assert_eq!(draft.lines[1].content, new("lait entier", Unit::Millilitre));
    assert_eq!(
        draft.lines[1].quantity,
        Some(Quantity::of(Ratio::of(100, 1), Unit::Millilitre))
    );
    assert_eq!(draft.lines[2].content, new("citrons jaunes", Unit::Piece));
    assert!(draft.lines.iter().all(|line| line.to_review.is_none()));
}

#[test]
fn ac3_each_line_the_core_cannot_complete_is_to_review_with_its_reason() {
    let mut illegible = line("1 pinc… s…", "", "", "");
    illegible.is_legible = false;
    let draft = draft_of(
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
    let draft = draft_of(
        &sheet(
            vec![],
            "2 cakes",
            vec![
                StepAsRead {
                    text: "Blanchir les oeufs et le sucre.".to_string(),
                    times: vec!["10 min".to_string()],
                },
                StepAsRead {
                    text: "Cuire.".to_string(),
                    times: vec!["45 min four ventilé".to_string()],
                },
                StepAsRead {
                    text: "Laisser reposer.".to_string(),
                    times: vec!["une nuit".to_string()],
                },
            ],
        ),
        &[],
        &[],
    );

    assert_eq!(
        draft.r#yield.quantity,
        Some(Quantity::of(Ratio::of(2, 1), Unit::Piece))
    );
    assert_eq!(draft.r#yield.noun.as_deref(), Some("cakes"));
    assert_eq!(
        draft.steps,
        vec![
            DraftStep {
                text: "Blanchir les oeufs et le sucre.".to_string(),
                working_time: Some(10),
                appliance: None,
            },
            DraftStep {
                text: "Cuire.".to_string(),
                working_time: None,
                appliance: Some(("Four ventilé".to_string(), 45)),
            },
            DraftStep {
                text: "Laisser reposer.".to_string(),
                working_time: None,
                appliance: None,
            },
        ]
    );
}

#[test]
fn a_yield_in_a_mass_hours_and_fractions_are_read() {
    let draft = draft_of(
        &sheet(
            vec![line("1/2 kg beurre", "1/2", "kg", "beurre doux")],
            "pour 1,2 kg",
            vec![StepAsRead {
                text: "Reposer.".to_string(),
                times: vec!["1 h 30".to_string()],
            }],
        ),
        &[butter()],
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
    assert_eq!(draft.steps[0].working_time, Some(90));
}

#[test]
fn a_yield_the_core_cannot_read_is_left_empty() {
    let draft = draft_of(&sheet(vec![], "un grand plat", vec![]), &[], &[]);

    assert_eq!(draft.r#yield.quantity, None);
    assert_eq!(draft.r#yield.written.as_deref(), Some("un grand plat"));
}
