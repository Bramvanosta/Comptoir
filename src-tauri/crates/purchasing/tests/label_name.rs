//! The name of an article on the label (CPT-26.2): the words between single asterisks marked, the
//! asterisks paired, the article's name when none is typed. Every name is an example.

use comptoir_kernel::Name;
use comptoir_purchasing::{LabelName, LabelNameOutcome, LabelPart, MAXIMUM_LABEL_NAME_LENGTH};

fn parsed(text: &str) -> LabelName {
    LabelName::parse(text)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
        .expect("a name on the label")
}

fn refusal(text: &str) -> (LabelNameOutcome, String) {
    let refusal = LabelName::parse(text).expect_err("a refusal");
    (refusal.outcome, refusal.message)
}

fn part(text: &str, marked: bool) -> LabelPart {
    LabelPart {
        text: text.to_string(),
        marked,
    }
}

#[test]
fn the_words_between_asterisks_are_marked_and_written_without_them() {
    let flour = parsed("farine de *blé*");
    let chocolate = parsed(
        "chocolat noir 64 % (pâte de cacao, émulsifiant : lécithine de *soja*, *lait* entier en poudre)",
    );

    assert_eq!(
        flour.parts(),
        [part("farine de ", false), part("blé", true)]
    );
    assert_eq!(
        (flour.typed(), flour.written().as_str()),
        ("farine de *blé*", "farine de blé")
    );
    assert_eq!(chocolate.marked(), ["soja", "lait"]);
    assert_eq!(
        chocolate.written(),
        "chocolat noir 64 % (pâte de cacao, émulsifiant : lécithine de soja, lait entier en poudre)"
    );
    assert_eq!(parsed("*beurre*").parts(), [part("beurre", true)]);
    assert!(parsed("jus de citron").marked().is_empty());
}

#[test]
fn an_empty_text_gives_no_name_on_the_label_and_a_text_is_one_line_trimmed() {
    assert_eq!(LabelName::parse(""), Ok(None));
    assert_eq!(LabelName::parse("  \n "), Ok(None));
    assert_eq!(parsed("  farine   de *blé* ").typed(), "farine de *blé*");
}

/// AC3: an asterisk left open is refused `invalid_label_name`, as are two asterisks around
/// nothing and a text longer than 500 characters.
#[test]
fn ac3_an_asterisk_left_open_is_refused_invalid_label_name() {
    let invalid = LabelNameOutcome::InvalidLabelName;

    assert_eq!(
        refusal("farine de *blé"),
        (
            invalid,
            "the name on the label leaves an asterisk open: put the words to emphasise between two, such as farine de *blé*"
                .to_string()
        )
    );
    assert_eq!(refusal("*lait* et *soja").0, invalid);
    assert_eq!(refusal("farine ** de blé").0, invalid);
    assert_eq!(refusal("farine * * de blé").0, invalid);
    let longest = "a".repeat(MAXIMUM_LABEL_NAME_LENGTH);
    assert!(LabelName::parse(&longest).is_ok());
    assert_eq!(
        refusal(&format!("{longest}a")),
        (
            invalid,
            "the name on the label has more than 500 characters".to_string()
        )
    );
}

#[test]
fn the_name_of_an_article_stands_for_it_with_nothing_marked() {
    let name = Name::parse("Sauce *maison* exemple", "the name of an article").expect("a name");

    let label = LabelName::of_the_name(&name);

    assert_eq!(label.parts(), [part("Sauce *maison* exemple", false)]);
    assert!(label.marked().is_empty());
    assert_eq!(label.written(), "Sauce *maison* exemple");
}
