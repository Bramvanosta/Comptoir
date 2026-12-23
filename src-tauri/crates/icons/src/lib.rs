//! The catalogue of the icons a recipe or an article takes, as `packages/icons` holds it
//! (`catalogue.json`, written from the reference of Prune A, never by hand), and its lexicon.
//!
//! An icon of the catalogue has a key, a French name and keywords: the words of its name, in the
//! places it holds (six icons also stand for an allergen, under another name). A name suggests an
//! icon by its words and the keywords, compared without accents, ligatures, capitals or the mark of
//! the plural, the little words of French (`de`, `au`, `à`…) left out. The icon matched by the
//! earliest word of the name wins; among those, one whose keywords the name holds all, then the one
//! that matches the most of them, then the first of the catalogue: "Pain au chocolat" suggests the
//! pain au chocolat rather than the bread, "Crème fraîche" the cream. No word matched, no icon.

use std::sync::LazyLock;

use comptoir_kernel::folded_for_a_search;
use serde_json::Value;

/// The catalogue, as `packages/icons` writes it: one entry per place of an icon.
const CATALOGUE: &str = include_str!("../../../../packages/icons/src/catalogue.json");

/// The elements of each icon of the catalogue on its grid of 24 points, as `packages/icons` writes
/// them: an element of SVG and its attributes.
const DRAWINGS: &str = include_str!("../../../../packages/icons/src/drawings.json");

/// The stroke of every icon on its grid, as the interface draws it (`ICON_STROKE`).
const STROKE: &str = "1.75";

/// The drawings, read once.
static DRAWN: LazyLock<serde_json::Map<String, Value>> =
    LazyLock::new(|| match serde_json::from_str(DRAWINGS) {
        Ok(Value::Object(drawings)) => drawings,
        _ => panic!("drawings.json is written by `pnpm icons:write`, an object by key"),
    });

/// The words of French that tie a name together and tell nothing of what it is.
const LITTLE_WORDS: [&str; 16] = [
    "a", "au", "aux", "avec", "d", "de", "des", "du", "en", "et", "l", "la", "le", "les", "pour",
    "sans",
];

/// An icon of the catalogue: its key, its name in French, and its keywords as the lexicon compares
/// them.
struct Entry {
    key: String,
    name: String,
    hue: String,
    keywords: Vec<String>,
}

static ENTRIES: LazyLock<Vec<Entry>> = LazyLock::new(|| {
    let places: Value = serde_json::from_str(CATALOGUE).expect("the catalogue is JSON");
    let places = places.as_array().expect("the catalogue is a list");
    let mut entries: Vec<Entry> = Vec::new();
    for place in places {
        let text = |field: &str| {
            place[field]
                .as_str()
                .unwrap_or_else(|| panic!("an icon of the catalogue has its {field}"))
                .to_string()
        };
        let keywords = place["keywords"]
            .as_array()
            .expect("an icon of the catalogue has its keywords")
            .iter()
            .filter_map(Value::as_str)
            .flat_map(words_of)
            .collect::<Vec<_>>();
        let key = text("key");
        // An icon in two places is one icon: its name is that of its first place, its keywords
        // those of both.
        if let Some(entry) = entries.iter_mut().find(|entry| entry.key == key) {
            for keyword in keywords {
                if !entry.keywords.contains(&keyword) {
                    entry.keywords.push(keyword);
                }
            }
        } else {
            let mut kept: Vec<String> = Vec::new();
            for keyword in keywords {
                if !kept.contains(&keyword) {
                    kept.push(keyword);
                }
            }
            entries.push(Entry {
                key,
                name: text("name"),
                hue: text("hue"),
                keywords: kept,
            });
        }
    }
    entries
});

/// The key of an icon of the catalogue: `beurre`, `citron`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IconKey(&'static Entry);

impl PartialEq for Entry {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}

impl Eq for Entry {}

impl std::hash::Hash for Entry {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.key.hash(state);
    }
}

impl std::fmt::Debug for Entry {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.key)
    }
}

impl IconKey {
    /// The icon of the catalogue that has the key, written as the catalogue writes it, or none.
    pub fn of(key: &str) -> Option<Self> {
        ENTRIES.iter().find(|entry| entry.key == key).map(Self)
    }

    /// The key, as the catalogue writes it.
    pub fn as_str(self) -> &'static str {
        &self.0.key
    }

    /// The name of the icon in French, as the grid shows it: `Beurre`, `Chou, chouquette`.
    pub fn name(self) -> &'static str {
        &self.0.name
    }

    /// The hue the catalogue gives the icon, by the name of its token: `gold`, `amber`, `signal`.
    pub fn hue(self) -> &'static str {
        &self.0.hue
    }

    /// The icon as a document of SVG of 24 points, stroked in `colour` (`#5b2350`, `white`) as the
    /// interface draws it: without fill, the stroke of the interface, its ends and joins round.
    pub fn svg(self, colour: &str) -> String {
        let mut elements = String::new();
        let drawing = DRAWN.get(self.as_str()).and_then(Value::as_array);
        for element in drawing.into_iter().flatten() {
            let Some([Value::String(tag), Value::Object(attributes)]) =
                element.as_array().map(Vec::as_slice)
            else {
                continue;
            };
            elements.push('<');
            elements.push_str(tag);
            for (name, value) in attributes {
                let value = match value {
                    Value::String(text) => text.clone(),
                    other => other.to_string(),
                };
                elements.push_str(&format!(" {name}=\"{}\"", escaped(&value)));
            }
            elements.push_str("/>");
        }
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" \
             fill=\"none\" stroke=\"{}\" stroke-width=\"{STROKE}\" stroke-linecap=\"round\" \
             stroke-linejoin=\"round\">{elements}</svg>",
            escaped(colour)
        )
    }
}

/// A value written in an attribute of SVG.
fn escaped(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
}

impl std::fmt::Display for IconKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Every icon of the catalogue, in its order.
pub fn catalogue() -> impl Iterator<Item = IconKey> {
    ENTRIES.iter().map(IconKey)
}

/// A word as the lexicon compares it: folded, and without the `s` or the `x` of the plural.
fn singular(word: &str) -> String {
    let long = word.chars().count() > 3;
    match word.strip_suffix(['s', 'x']) {
        Some(stem) if long => stem.to_string(),
        _ => word.to_string(),
    }
}

/// The words of a text as the lexicon compares them, in their order: folded as a search folds a
/// name, cut at every character that is neither a letter nor a digit, each in the singular, the
/// little words of French left out.
fn words_of(text: &str) -> Vec<String> {
    folded_for_a_search(text)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty() && !LITTLE_WORDS.contains(word))
        .map(singular)
        .collect()
}

/// How an icon matches the words of a name: the place of the earliest word that matches one of
/// its keywords, whether the name holds every keyword, and how many it holds.
struct Match {
    first: usize,
    every_keyword: bool,
    keywords_held: usize,
}

fn match_of(entry: &Entry, words: &[String]) -> Option<Match> {
    let first = words
        .iter()
        .position(|word| entry.keywords.contains(word))?;
    let keywords_held = entry
        .keywords
        .iter()
        .filter(|keyword| words.contains(keyword))
        .count();
    Some(Match {
        first,
        every_keyword: keywords_held == entry.keywords.len(),
        keywords_held,
    })
}

/// The icon a name suggests, or none when no word of it is a keyword of an icon. "Beurre doux
/// 82 %" suggests `beurre`.
pub fn suggested_for(name: &str) -> Option<IconKey> {
    let words = words_of(name);
    let mut best: Option<(Match, &'static Entry)> = None;
    for entry in ENTRIES.iter() {
        let Some(found) = match_of(entry, &words) else {
            continue;
        };
        let better = best.as_ref().is_none_or(|(kept, _)| {
            (
                found.first,
                !found.every_keyword,
                std::cmp::Reverse(found.keywords_held),
            ) < (
                kept.first,
                !kept.every_keyword,
                std::cmp::Reverse(kept.keywords_held),
            )
        });
        if better {
            best = Some((found, entry));
        }
    }
    best.map(|(_, entry)| IconKey(entry))
}

/// The icons a search finds, in the order the grid shows them: first those whose name or a
/// keyword begins with the text searched, then those whose name or a keyword holds it, each in
/// the order of the catalogue; every icon when the search is empty. Compared folded, as a search
/// compares a name.
pub fn searched(text: &str) -> Vec<IconKey> {
    let searched = folded_for_a_search(text);
    if searched.is_empty() {
        return catalogue().collect();
    }
    let words = |entry: &Entry| {
        let mut words = vec![folded_for_a_search(&entry.name)];
        words.extend(
            folded_for_a_search(&entry.name)
                .split(|c: char| !c.is_alphanumeric())
                .map(str::to_string),
        );
        words.extend(entry.keywords.iter().cloned());
        words
    };
    let beginning: Vec<IconKey> = ENTRIES
        .iter()
        .filter(|entry| words(entry).iter().any(|word| word.starts_with(&searched)))
        .map(IconKey)
        .collect();
    let holding = ENTRIES
        .iter()
        .map(IconKey)
        .filter(|icon| !beginning.contains(icon))
        .filter(|icon| words(icon.0).iter().any(|word| word.contains(&searched)));
    beginning.iter().copied().chain(holding).collect()
}

/// The icons proposed for a text, in the order the grid shows them: the icon the text suggests as
/// a name, then those of whom a word of it is a keyword, in the order of its words, then those the
/// whole text finds as a search does, each once. "Flan vanille" proposes the flan, then the
/// vanilla; "tarte" the tart, then the tartlet and every icon a word of whose name begins with it;
/// an empty text, every icon of the catalogue.
pub fn proposed(text: &str) -> Vec<IconKey> {
    let mut found: Vec<IconKey> = suggested_for(text).into_iter().collect();
    let mut keep = |icon: IconKey| {
        if !found.contains(&icon) {
            found.push(icon);
        }
    };
    for word in words_of(text) {
        ENTRIES
            .iter()
            .filter(|entry| entry.keywords.contains(&word))
            .for_each(|entry| keep(IconKey(entry)));
    }
    searched(text).into_iter().for_each(keep);
    found
}
