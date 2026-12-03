//! How a person finds and orders names in French, the same in the core and in the interface: a
//! search that folds case, accents and ligatures, and the order of French.

use std::sync::LazyLock;

use icu_collator::options::CollatorOptions;
use icu_collator::{CollatorBorrowed, CollatorPreferences};
use icu_locale_core::locale;
use icu_normalizer::DecomposingNormalizerBorrowed;

use crate::one_line::{is_a_mark, trimmed};
use crate::ratio::Sign;

// The letters French ties that Unicode does not decompose, and the two they are written as.
const LIGATURES: [(&str, &str); 2] = [("œ", "oe"), ("æ", "ae")];

/// A text as a search compares it: without its accents, in lower case, the ligatures written as
/// their two letters (`Œufs` as `oeufs`), its spaces around dropped.
pub fn folded_for_a_search(text: &str) -> String {
    let without_marks: String = DecomposingNormalizerBorrowed::new_nfd()
        .normalize(text)
        .chars()
        .filter(|c| !is_a_mark(*c))
        .collect();
    let lower = without_marks.to_lowercase();
    LIGATURES.iter().fold(
        trimmed(&lower).to_string(),
        |folded, (ligature, letters)| folded.replace(ligature, letters),
    )
}

/// Whether a name holds the text searched, whatever its accents, its ligatures and its case.
pub fn holds_the_search(name: &str, search: &str) -> bool {
    folded_for_a_search(name).contains(&folded_for_a_search(search))
}

// The order of names in French, as a person reads a list: `Éclair` comes before `Farine`, which
// the order of code points puts after `Zeste`.
static NAMES_IN_FRENCH: LazyLock<CollatorBorrowed<'static>> = LazyLock::new(|| {
    CollatorBorrowed::try_new(
        CollatorPreferences::from(locale!("fr")),
        CollatorOptions::default(),
    )
    .expect("the compiled data holds the order of French")
});

/// How two names compare in the order of French: negative when the first comes first.
pub fn in_french_order(first: &str, second: &str) -> Sign {
    NAMES_IN_FRENCH.compare(first, second).into()
}
