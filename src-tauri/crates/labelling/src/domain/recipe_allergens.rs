use std::collections::BTreeSet;

use comptoir_kernel::{CalendarDay, joined_in_french, said_day};

use super::allergen::{Allergen, Cereal, NamedAllergen, Nut, TypedAllergens};
use super::composition::{
    ArticleFacts, ArticleId, ComponentContent, ComponentId, ComponentToLabel, Composition,
    RecipeId, latest,
};

/// How a component on demand is said where it brings an allergen (AL, choice 9).
const ON_DEMAND: &str = "sur demande";

/// The word before the articles that carry an allergen, after the components that bring it.
const BY: &str = "par";

/// What a recipe's not containing an allergen is said under while it is incomplete (AL, choice 11).
const UNDER_RESERVE: &str = "sous réserve";

/// What the day of a recipe's allergens is said with (AL, choice 20).
const UP_TO_DATE: &str = "à jour du";

/// An article, by its name as the component that first holds it gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticleNamed {
    pub article: ArticleId,
    pub name: String,
}

/// What brings an allergen or a trace into a recipe: the components of the recipe that reach it,
/// in its order, the articles that carry it, in the order they are reached, and the line the detail
/// of the allergens writes (`AL-detail-allergenes`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BroughtBy {
    pub components: Vec<ComponentId>,
    pub articles: Vec<ArticleNamed>,
    /// When only the recipe's own ingredients bring it, each article by its name alone, "Farine
    /// T55" (decided by Bram on 2026-12-24, "The missing mockups of AL", call 1). Otherwise each
    /// component that brings it, named as the recipe holds it with its note, one on demand said
    /// "sur demande", then after "par" the articles that carry it: "Crème citron, pâte sucrée, par
    /// farine T55". Every name but the first has its first letter lowered, unless its second is a
    /// capital too, and the line starts with a capital (choice 23).
    pub written: String,
    /// The same line without the articles after "par", as the poster of the allergens prints what
    /// brings each (`AL-R-affiche`, CPT-26.10): "Crème citron, pâte sucrée"; the articles alone,
    /// "Farine T55", when only the recipe's own ingredients bring it.
    pub components_written: String,
}

/// An allergen the recipe contains, with its kinds, and what brings it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContainedAllergen {
    pub allergen: NamedAllergen,
    pub brought_by: BroughtBy,
}

/// A trace of the recipe, named by its group alone, and what brings it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeTrace {
    pub allergen: Allergen,
    pub brought_by: BroughtBy,
}

/// The allergens a component of the recipe gives: those of its article, or those its base draws
/// from its own components at any depth.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentAllergens {
    pub component: ComponentId,
    pub name: String,
    pub note: Option<String>,
    pub on_demand: bool,
    pub is_a_base: bool,
    /// In the order of Annex II, with the cereals and the nuts of its own articles.
    pub contained: Vec<NamedAllergen>,
    /// In the order of Annex II, less what it contains.
    pub traces: Vec<Allergen>,
    /// The articles it reaches whose allergens are not typed: itself, for an article not typed.
    pub to_complete: Vec<ArticleNamed>,
}

impl ComponentAllergens {
    /// Whether every article it reaches has its allergens typed.
    pub fn is_complete(&self) -> bool {
        self.to_complete.is_empty()
    }
}

/// A recipe's allergens, drawn from the ingredients of the recipe and of its bases at any depth
/// ("A recipe's allergens and nutrition values, in milestone AL"; CPT-26.5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeAllergens {
    pub recipe: RecipeId,
    /// In the order of Annex II, gluten with the cereals and fruits à coque with the nuts of the
    /// articles that bring them.
    pub contained: Vec<ContainedAllergen>,
    /// Those of the articles it reaches, less what it contains (AL, choice 10), in the order of
    /// Annex II.
    pub traces: Vec<RecipeTrace>,
    /// The rest of the fourteen, less its traces, in the order of Annex II: said on the screens
    /// alone (decided by Bram on 2026-12-24, "The reading of the Code de la consommation and of
    /// Annex V", 2).
    pub not_contained: Vec<Allergen>,
    /// In the order of the recipe.
    pub components: Vec<ComponentAllergens>,
    /// Each article it reaches whose allergens are not typed, at any depth, in the order they are
    /// reached.
    pub to_complete: Vec<ArticleNamed>,
    /// The latest day among the changes of its components, at any depth, and of the allergens of
    /// the articles it reaches (AL, choice 20); none when none is known.
    pub day: Option<CalendarDay>,
}

impl RecipeAllergens {
    /// The allergens of the composition, from the facts of the articles it reaches; an article
    /// whose facts are not given is not typed.
    pub fn of(composition: &Composition, facts: &[ArticleFacts]) -> Self {
        let reached = composition.articles_reached();
        let drawn = Drawn::of(&reached, facts);
        let components = composition
            .components
            .iter()
            .map(|component| {
                let drawn = Drawn::of(&component.articles_reached(), facts);
                ComponentAllergens {
                    component: component.id,
                    name: component.name.clone(),
                    note: component.note.clone(),
                    on_demand: component.on_demand,
                    is_a_base: matches!(component.content, ComponentContent::Recipe(_)),
                    contained: drawn.contained,
                    traces: drawn.traces,
                    to_complete: drawn.to_complete,
                }
            })
            .collect();
        let contained = drawn
            .contained
            .into_iter()
            .map(|allergen| ContainedAllergen {
                brought_by: brought_by(composition, facts, |typed| {
                    typed.contained.contains(&allergen.allergen)
                }),
                allergen,
            })
            .collect();
        let traces: Vec<RecipeTrace> = drawn
            .traces
            .iter()
            .map(|&allergen| RecipeTrace {
                allergen,
                brought_by: brought_by(composition, facts, |typed| {
                    typed.traces.contains(&allergen)
                }),
            })
            .collect();
        let known: Vec<Allergen> = (drawn.contained_allergens.iter().copied())
            .chain(drawn.traces.iter().copied())
            .collect();
        let not_contained = (Allergen::ALL.into_iter())
            .filter(|allergen| !known.contains(allergen))
            .collect();
        let days_of_the_articles = reached.iter().filter_map(|(article, _)| {
            facts_of(facts, *article).and_then(|facts| facts.allergens_changed_on)
        });
        Self {
            recipe: composition.recipe,
            contained,
            traces,
            not_contained,
            components,
            to_complete: drawn.to_complete,
            day: latest(
                composition
                    .latest_change()
                    .into_iter()
                    .chain(days_of_the_articles),
            ),
        }
    }

    /// Whether every article it reaches has its allergens typed: until then, what it does not
    /// contain is said "sous réserve de" what is to complete (AL, choice 11).
    pub fn is_complete(&self) -> bool {
        self.to_complete.is_empty()
    }

    /// What its not containing the rest of the fourteen is said under while it is incomplete:
    /// `sous réserve de Citron vert`, the articles to complete joined as French joins a list;
    /// none once it is complete.
    pub fn reservation(&self) -> Option<String> {
        let names: Vec<&str> = (self.to_complete.iter())
            .map(|article| article.name.as_str())
            .collect();
        let first = names.first()?;
        let of = if starts_with_a_vowel(first) {
            "d'"
        } else {
            "de "
        };
        Some(format!("{UNDER_RESERVE} {of}{}", joined_in_french(&names)))
    }

    /// Its day as the detail of its allergens says it: `à jour du 2 déc. 2026`; none when no day
    /// is known.
    pub fn up_to_date(&self) -> Option<String> {
        self.day
            .map(|day| format!("{UP_TO_DATE} {}", said_day(&day)))
    }
}

/// What a set of articles reached draws: the allergens contained with their kinds, the traces less
/// what is contained, and the articles not typed.
struct Drawn {
    contained_allergens: BTreeSet<Allergen>,
    contained: Vec<NamedAllergen>,
    traces: Vec<Allergen>,
    to_complete: Vec<ArticleNamed>,
}

impl Drawn {
    fn of(reached: &[(ArticleId, &str)], facts: &[ArticleFacts]) -> Self {
        let mut contained: BTreeSet<Allergen> = BTreeSet::new();
        let mut cereals: BTreeSet<Cereal> = BTreeSet::new();
        let mut nuts: BTreeSet<Nut> = BTreeSet::new();
        let mut traces: BTreeSet<Allergen> = BTreeSet::new();
        let mut to_complete: Vec<ArticleNamed> = Vec::new();
        for &(article, name) in reached {
            match typed_of(facts, article) {
                Some(typed) => {
                    contained.extend(typed.contained.iter().copied());
                    cereals.extend(typed.cereals.iter().copied());
                    nuts.extend(typed.nuts.iter().copied());
                    traces.extend(typed.traces.iter().copied());
                }
                None => to_complete.push(ArticleNamed {
                    article,
                    name: name.to_string(),
                }),
            }
        }
        let named = contained
            .iter()
            .map(|&allergen| NamedAllergen {
                allergen,
                cereals: match allergen {
                    Allergen::Gluten => cereals.iter().copied().collect(),
                    _ => Vec::new(),
                },
                nuts: match allergen {
                    Allergen::Nuts => nuts.iter().copied().collect(),
                    _ => Vec::new(),
                },
            })
            .collect();
        Self {
            traces: traces.difference(&contained).copied().collect(),
            contained: named,
            contained_allergens: contained,
            to_complete,
        }
    }
}

fn facts_of(facts: &[ArticleFacts], article: ArticleId) -> Option<&ArticleFacts> {
    facts.iter().find(|facts| facts.article == article)
}

fn typed_of(facts: &[ArticleFacts], article: ArticleId) -> Option<&TypedAllergens> {
    facts_of(facts, article).and_then(|facts| facts.allergens.as_typed())
}

/// What brings into the recipe what the articles carry, as `carries` tells it of each.
fn brought_by(
    composition: &Composition,
    facts: &[ArticleFacts],
    carries: impl Fn(&TypedAllergens) -> bool,
) -> BroughtBy {
    let carried = |article: ArticleId| typed_of(facts, article).is_some_and(&carries);
    let bringers: Vec<&ComponentToLabel> = (composition.components.iter())
        .filter(|component| {
            (component.articles_reached().iter()).any(|&(article, _)| carried(article))
        })
        .collect();
    let articles: Vec<ArticleNamed> = (composition.articles_reached().into_iter())
        .filter(|&(article, _)| carried(article))
        .map(|(article, name)| ArticleNamed {
            article,
            name: name.to_string(),
        })
        .collect();
    let own_alone = bringers.iter().all(|component| {
        matches!(component.content, ComponentContent::Article(_)) && !component.on_demand
    });
    let carriers = articles.iter().map(|article| article.name.clone());
    let (written, components_written) = if own_alone {
        let line = written_line(carriers.collect(), Vec::new());
        (line.clone(), line)
    } else {
        let components = bringers.iter().map(|component| {
            if component.on_demand {
                ON_DEMAND.to_string()
            } else {
                match &component.note {
                    Some(note) => format!("{} {note}", component.name),
                    None => component.name.clone(),
                }
            }
        });
        let components: Vec<String> = components.collect();
        (
            written_line(components.clone(), carriers.collect()),
            written_line(components, Vec::new()),
        )
    };
    BroughtBy {
        components: bringers.iter().map(|component| component.id).collect(),
        articles,
        written,
        components_written,
    }
}

/// The names before "par" and those after, joined by commas, every name but the first lowered,
/// the line with a capital: `Crème citron, pâte sucrée, par farine T55`.
fn written_line(before: Vec<String>, after: Vec<String>) -> String {
    let lowered_after: Vec<String> = after.iter().map(|name| lowered(name)).collect();
    let mut names = before.into_iter();
    let mut line = names
        .next()
        .map(|first| capitalised(&first))
        .unwrap_or_default();
    for name in names {
        line.push_str(", ");
        line.push_str(&lowered(&name));
    }
    if !lowered_after.is_empty() {
        line.push_str(&format!(", {BY} {}", lowered_after.join(", ")));
    }
    line
}

/// A name with its first letter lowered, unless its second is a capital too (choice 23): `farine
/// T55`, `UHT entier`.
pub(super) fn lowered(name: &str) -> String {
    let mut letters = name.chars();
    match (letters.next(), letters.next()) {
        (Some(_), Some(second)) if second.is_uppercase() => name.to_string(),
        (Some(first), _) => first.to_lowercase().chain(name.chars().skip(1)).collect(),
        (None, _) => String::new(),
    }
}

/// A line with its first letter a capital: `Sur demande, par lait entier`.
fn capitalised(line: &str) -> String {
    let mut letters = line.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => String::new(),
    }
}

/// Whether French elides "de" before the name: a name starting with a vowel.
fn starts_with_a_vowel(name: &str) -> bool {
    name.chars().next().is_some_and(|first| {
        first
            .to_lowercase()
            .all(|letter| "aàâäeéèêëiîïoôöœuùûüy".contains(letter))
    })
}
