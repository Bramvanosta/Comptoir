use std::cmp::Ordering;

use comptoir_kernel::{Quantity, Ratio, Sign, Unit};

use super::allergen::{Allergen, ArticleAllergens, TypedAllergens};
use super::composition::{
    ArticleFacts, ArticleId, ComponentContent, ComponentId, ComponentToLabel, Composition,
    LabelName,
};
use super::recipe_allergens::{ArticleNamed, lowered};
use super::recipe_values::weight_into_the_bowl;

/// Between two parts of a list, and between two allergens added in brackets.
const BETWEEN: &str = ", ";

/// A recipe's list of ingredients, as its product label prints it: its parts in decreasing weight,
/// each base followed by its own parts in brackets at any depth; the whole list as runs, which the
/// tab and the papers set as they are; the parts without a weight, and the articles to complete
/// because their name on the label does not name their allergens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IngredientsList {
    /// In decreasing weight into the bowl, equal weights in the order of the recipe, those whose
    /// weight is not known last; a component on demand left out (article 18(1) of Regulation (EU)
    /// 1169/2011; AL, choice 9).
    pub parts: Vec<IngredientPart>,
    /// The list written, its parts joined by commas, a base's own in brackets after its name; two
    /// runs side by side are never of the same emphasis.
    pub runs: Vec<Run>,
    /// The parts whose weight is not known, at any depth, in the order of the list: each comes
    /// last among the parts of its recipe.
    pub without_weight: Vec<PartWithoutWeight>,
    /// The articles that contain allergens and whose name on the label marks no word, each once,
    /// in the order of the list: their allergens follow them in brackets, and the recipe is to
    /// complete until their name names them (AL, choice 5).
    pub to_complete: Vec<ArticleNamed>,
}

/// A part of a list of ingredients: a component of the recipe or of one of its bases.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IngredientPart {
    pub component: ComponentId,
    /// Its name as its recipe holds it, the article's or the base's: `Chocolat noir 64 %`.
    pub held_as: String,
    /// The article it is; none for a base.
    pub article: Option<ArticleId>,
    /// Its name as the list writes it: an article by its name on the label, its name by default,
    /// its allergens added in brackets when that name marks no word; a base by its name. Its first
    /// letter lowered, unless its second is a capital too (AL, choice 23).
    pub name: Vec<Run>,
    /// Whether its allergens were added in brackets after its name, which leaves it to complete.
    pub allergens_added: bool,
    /// What it puts into the bowl of its recipe, in grams, its loss not applied; none when it is
    /// not known.
    pub weight: Option<Quantity>,
    /// A base's own parts, which follow its name in brackets, a base within a base taking
    /// brackets within brackets (Annex VII, part E; AL, choice 24); none for an article.
    pub parts: Vec<IngredientPart>,
}

/// A run of the text of a list: words as they are written, bold or not. Words are bold where the
/// name on the label marks them and where an allergen is added in brackets (article 21(1)).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    pub text: String,
    pub bold: bool,
}

/// A part whose weight is not known, by its name as its recipe holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartWithoutWeight {
    pub component: ComponentId,
    pub name: String,
}

impl IngredientsList {
    /// The list of the recipe, drawn from its components at any depth and the facts of the
    /// articles they reach.
    pub fn of(composition: &Composition, facts: &[ArticleFacts]) -> Self {
        let parts = parts_of(composition, facts);
        let mut runs = Vec::new();
        write_parts(&parts, &mut runs);
        let mut without_weight = Vec::new();
        let mut to_complete: Vec<ArticleNamed> = Vec::new();
        walk(&parts, &mut |part| {
            if part.weight.is_none() {
                without_weight.push(PartWithoutWeight {
                    component: part.component,
                    name: part.held_as.clone(),
                });
            }
            if let (true, Some(article)) = (part.allergens_added, part.article)
                && !to_complete.iter().any(|known| known.article == article)
            {
                to_complete.push(ArticleNamed {
                    article,
                    name: part.held_as.clone(),
                });
            }
        });
        Self {
            parts,
            runs,
            without_weight,
            to_complete,
        }
    }

    /// The list as a text without its emphasis: `farine de blé, sucre`.
    pub fn written(&self) -> String {
        written(&self.runs)
    }
}

impl IngredientPart {
    /// Its name as a text without its emphasis: `chocolat noir 64 % (soja, lait)`.
    pub fn written_name(&self) -> String {
        written(&self.name)
    }
}

impl Run {
    fn plain(text: &str) -> Self {
        Self {
            text: text.to_string(),
            bold: false,
        }
    }
}

/// The parts of a recipe in decreasing weight, equal weights in its order, those without a
/// weight last, a component on demand left out.
fn parts_of(composition: &Composition, facts: &[ArticleFacts]) -> Vec<IngredientPart> {
    let mut parts: Vec<(Option<Ratio>, IngredientPart)> = (composition.components.iter())
        .filter(|component| !component.on_demand)
        .map(|component| {
            let weight = weight_into_the_bowl(component, facts);
            (weight.clone(), part_of(component, weight, facts))
        })
        .collect();
    // A stable sort: equal weights keep the order of the recipe.
    parts.sort_by(|(first, _), (second, _)| match (first, second) {
        (Some(first), Some(second)) => match second.compare(first) {
            Sign::Negative => Ordering::Less,
            Sign::Zero => Ordering::Equal,
            Sign::Positive => Ordering::Greater,
        },
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    });
    parts.into_iter().map(|(_, part)| part).collect()
}

/// A component as a part of the list, a base with its own parts.
fn part_of(
    component: &ComponentToLabel,
    weight: Option<Ratio>,
    facts: &[ArticleFacts],
) -> IngredientPart {
    let (article, name, allergens_added, parts) = match &component.content {
        ComponentContent::Article(article) => {
            let facts = facts.iter().find(|known| known.article == *article);
            let (name, allergens_added) = article_named(&component.name, facts);
            (Some(*article), name, allergens_added, Vec::new())
        }
        ComponentContent::Recipe(base) => {
            let mut name = vec![Run::plain(&base.name)];
            lower_the_first_letter(&mut name);
            (None, name, false, parts_of(base, facts))
        }
    };
    IngredientPart {
        component: component.id,
        held_as: component.name.clone(),
        article,
        name,
        allergens_added,
        weight: weight.map(|grams| Quantity::of(grams, Unit::Gram)),
        parts,
    }
}

/// The name of an article as a label writes it (AL, choice 5): its name on the label, its name by
/// default, its first letter lowered (choice 23), the words it marks bold; followed by its
/// allergens in brackets, bold, when it contains some and that name marks no word. The line "Sur
/// l'étiquette" of the sheet "Modifier" shows it as it is typed (CPT-26.4), and a list writes each
/// article so (CPT-26.8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameOnTheLabel {
    /// The name written, two runs side by side never of the same emphasis.
    pub runs: Vec<Run>,
    /// Whether its allergens were added in brackets after it, which leaves the recipes that use it
    /// to complete until its name names them.
    pub allergens_added: bool,
}

impl NameOnTheLabel {
    /// The name of an article on its label, from its name, its name on the label, none while none
    /// is typed, and its allergens.
    pub fn of(name: &str, label_name: Option<&LabelName>, allergens: &ArticleAllergens) -> Self {
        let (runs, allergens_added) = named(name, label_name, allergens);
        let mut joined = Vec::new();
        for run in runs {
            push(&mut joined, run);
        }
        Self {
            runs: joined,
            allergens_added,
        }
    }

    /// The name as a text without its emphasis: `chocolat noir 64 % (soja, lait)`.
    pub fn written(&self) -> String {
        written(&self.runs)
    }
}

/// An article of a list by its name on the label, as `NameOnTheLabel` writes it; the second value
/// says whether its allergens were added.
fn article_named(held_as: &str, facts: Option<&ArticleFacts>) -> (Vec<Run>, bool) {
    let not_typed = ArticleAllergens::NotTyped;
    named(
        held_as,
        facts.and_then(|facts| facts.label_name.as_ref()),
        facts.map_or(&not_typed, |facts| &facts.allergens),
    )
}

fn named(
    held_as: &str,
    label_name: Option<&LabelName>,
    allergens: &ArticleAllergens,
) -> (Vec<Run>, bool) {
    let mut name: Vec<Run> = match label_name {
        Some(label_name) => (label_name.parts.iter())
            .map(|part| Run {
                text: part.text.clone(),
                bold: part.marked,
            })
            .collect(),
        None => vec![Run::plain(held_as)],
    };
    lower_the_first_letter(&mut name);
    let marks_a_word = label_name.is_some_and(|label_name| label_name.marks_a_word());
    let contained = allergens
        .as_typed()
        .filter(|typed| !typed.contained.is_empty());
    let Some(typed) = contained.filter(|_| !marks_a_word) else {
        return (name, false);
    };
    name.push(Run::plain(" ("));
    for (at, word) in allergen_words(typed).into_iter().enumerate() {
        if at > 0 {
            name.push(Run::plain(BETWEEN));
        }
        name.push(Run {
            text: word,
            bold: true,
        });
    }
    name.push(Run::plain(")"));
    (name, true)
}

/// The words of the allergens an article contains, as a list names them, in the order of Annex
/// II: gluten by its cereals and fruits à coque by their nuts, as the specific cereal and nut are
/// named in a list ("The reading of the Code de la consommation and of Annex V", 1), every other
/// by its name lowered: `soja`, `lait`, `blé`.
fn allergen_words(typed: &TypedAllergens) -> Vec<String> {
    let mut words = Vec::new();
    for allergen in &typed.contained {
        let kinds: Vec<&str> = match allergen {
            Allergen::Gluten => typed.cereals.iter().map(|cereal| cereal.name()).collect(),
            Allergen::Nuts => typed.nuts.iter().map(|nut| nut.name()).collect(),
            _ => Vec::new(),
        };
        if kinds.is_empty() {
            words.push(allergen.name().to_lowercase());
        } else {
            words.extend(kinds.into_iter().map(str::to_string));
        }
    }
    words
}

/// The first letter of a name lowered, unless its second is a capital too (AL, choice 23), the
/// name read across its runs.
fn lower_the_first_letter(name: &mut [Run]) {
    let text = written(name);
    if lowered(&text) == text {
        return;
    }
    if let Some(first) = name.iter_mut().find(|run| !run.text.is_empty()) {
        let mut letters = first.text.chars();
        if let Some(letter) = letters.next() {
            first.text = letter.to_lowercase().chain(letters).collect();
        }
    }
}

/// The parts written one after the other, a base's own in brackets after its name.
fn write_parts(parts: &[IngredientPart], runs: &mut Vec<Run>) {
    for (at, part) in parts.iter().enumerate() {
        if at > 0 {
            push(runs, Run::plain(BETWEEN));
        }
        for run in &part.name {
            push(runs, run.clone());
        }
        if !part.parts.is_empty() {
            push(runs, Run::plain(" ("));
            write_parts(&part.parts, runs);
            push(runs, Run::plain(")"));
        }
    }
}

/// A run after the others, joined to the last when they have the same emphasis.
fn push(runs: &mut Vec<Run>, run: Run) {
    match runs.last_mut() {
        Some(last) if last.bold == run.bold => last.text.push_str(&run.text),
        _ => runs.push(run),
    }
}

/// Each part in the order of the list, a base before its own parts.
fn walk(parts: &[IngredientPart], visit: &mut impl FnMut(&IngredientPart)) {
    for part in parts {
        visit(part);
        walk(&part.parts, visit);
    }
}

fn written(runs: &[Run]) -> String {
    runs.iter().map(|run| run.text.as_str()).collect()
}
