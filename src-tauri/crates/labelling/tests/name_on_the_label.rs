//! The name of an article as a label writes it (CPT-26.4), which the line "Sur l'étiquette" of
//! the sheet "Modifier" shows as it is typed: its name on the label, its name by default, its first
//! letter lowered, the words it marks bold, its allergens added in brackets when it marks none.
//! Every article is an example of a fictional pastry shop.

use std::collections::BTreeSet;

use comptoir_labelling::{
    Allergen, ArticleAllergens, Cereal, LabelName, LabelPart, NameOnTheLabel, Run, TypedAllergens,
};

/// Runs as the cases write them, the bold between double asterisks.
fn with_asterisks(runs: &[Run]) -> String {
    (runs.iter())
        .map(|run| match run.bold {
            true => format!("**{}**", run.text),
            false => run.text.clone(),
        })
        .collect()
}

fn part(text: &str, marked: bool) -> LabelPart {
    LabelPart {
        text: text.to_string(),
        marked,
    }
}

fn containing(contained: &[Allergen], cereals: &[Cereal]) -> ArticleAllergens {
    ArticleAllergens::Typed(TypedAllergens {
        contained: contained.iter().copied().collect(),
        cereals: cereals.iter().copied().collect(),
        nuts: BTreeSet::new(),
        traces: BTreeSet::new(),
    })
}

#[test]
fn a_name_that_marks_its_allergens_is_written_with_them_bold_and_nothing_added() {
    let label_name = LabelName {
        parts: vec![part("farine de ", false), part("blé", true)],
    };
    let named = NameOnTheLabel::of(
        "Farine T55",
        Some(&label_name),
        &containing(&[Allergen::Gluten], &[Cereal::Wheat]),
    );
    assert_eq!(with_asterisks(&named.runs), "farine de **blé**");
    assert!(!named.allergens_added);
}

#[test]
fn a_name_that_marks_no_word_is_followed_by_its_allergens_in_brackets_bold() {
    let label_name = LabelName {
        parts: vec![part("chocolat noir 64 %", false)],
    };
    let named = NameOnTheLabel::of(
        "Chocolat noir 64 %",
        Some(&label_name),
        &containing(&[Allergen::Soybeans, Allergen::Milk], &[]),
    );
    assert_eq!(
        with_asterisks(&named.runs),
        "chocolat noir 64 % (**soja**, **lait**)"
    );
    assert_eq!(named.written(), "chocolat noir 64 % (soja, lait)");
    assert!(named.allergens_added);
}

#[test]
fn without_a_name_on_the_label_the_name_stands_for_it_lowered_its_gluten_by_its_cereal() {
    let flour = NameOnTheLabel::of(
        "Farine T55",
        None,
        &containing(&[Allergen::Gluten], &[Cereal::Wheat]),
    );
    assert_eq!(with_asterisks(&flour.runs), "farine T55 (**blé**)");
    let lime = NameOnTheLabel::of("Citron vert", None, &ArticleAllergens::NotTyped);
    assert_eq!(with_asterisks(&lime.runs), "citron vert");
    assert!(!lime.allergens_added);
}
