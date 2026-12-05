//! What a material cost misses, and where: an article without a unit price, or a quantity that does
//! not convert to the unit of its price, at any depth of the recipes it nests. A cost that misses
//! anything is incomplete: its total is what the rest costs, an "at least".

use std::collections::{HashMap, HashSet};
use std::mem::{Discriminant, discriminant};

use comptoir_kernel::Dimension;

use super::{ArticleId, RecipeId};

/// A recipe or an article as what is missing names it: its identifier and its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedToCost<Id> {
    pub id: Id,
    pub name: String,
}

/// A path through nested recipes: from the recipe costed to the one that holds a line, both
/// included.
pub type PathToCost = Vec<NamedToCost<RecipeId>>;

/// Why an article counts for nothing in a cost: a missing price, or a missing conversion between
/// two dimensions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MissingItemReason {
    /// `no_offer`: the article has no offer, so no preferred one.
    NoOffer,
    /// `no_price`: the preferred offer of the article has no current price.
    NoPrice,
    /// `pack_does_not_convert`: the pack of the preferred offer, of the dimension `from`, does not
    /// convert to the dimension `to` of the article.
    PackDoesNotConvert { from: Dimension, to: Dimension },
    /// `quantity_does_not_convert`: a quantity of the article in a recipe, of the dimension `from`,
    /// does not convert to the dimension `to` of the unit of its price.
    QuantityDoesNotConvert { from: Dimension, to: Dimension },
}

impl MissingItemReason {
    /// The dimension that does not convert: of the pack, or of the quantity of the line.
    fn from(self) -> Option<Dimension> {
        match self {
            Self::NoOffer | Self::NoPrice => None,
            Self::PackDoesNotConvert { from, .. } | Self::QuantityDoesNotConvert { from, .. } => {
                Some(from)
            }
        }
    }
}

/// One article a cost misses for one reason and, for a quantity that does not convert, from one
/// dimension: once however many lines and recipes hold it, with every path that leads to a recipe
/// holding such a line, each path once, in the order first met. A price reason appears at most once
/// per article, or per variant of an article a line asks for, named with the variant; an article
/// used in pieces and in litres that convert to neither is two items, one from each dimension.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingItem {
    pub article: NamedToCost<ArticleId>,
    pub reason: MissingItemReason,
    pub paths: Vec<PathToCost>,
}

/// What makes two items one: the article, the reason and the dimension that does not convert.
type KeyOfItem = (
    ArticleId,
    String,
    Discriminant<MissingItemReason>,
    Option<Dimension>,
);

fn key_of_item(item: &MissingItem) -> KeyOfItem {
    (
        item.article.id,
        item.article.name.clone(),
        discriminant(&item.reason),
        item.reason.from(),
    )
}

fn key_of_path(path: &PathToCost) -> Vec<RecipeId> {
    path.iter().map(|recipe| recipe.id).collect()
}

/// The items given, one per article and reason, in the order first met, their paths joined, each
/// path once.
pub(crate) fn joined_items(items: impl IntoIterator<Item = MissingItem>) -> Vec<MissingItem> {
    let mut joined: Vec<(MissingItem, HashSet<Vec<RecipeId>>)> = Vec::new();
    let mut places: HashMap<KeyOfItem, usize> = HashMap::new();
    for item in items {
        let place = *places.entry(key_of_item(&item)).or_insert_with(|| {
            let first = MissingItem {
                paths: Vec::new(),
                ..item.clone()
            };
            joined.push((first, HashSet::new()));
            joined.len() - 1
        });
        let (known, seen) = &mut joined[place];
        for path in item.paths {
            if seen.insert(key_of_path(&path)) {
                known.paths.push(path);
            }
        }
    }
    joined.into_iter().map(|(item, _)| item).collect()
}

/// What a nested recipe misses, as the recipe that holds it misses it: that recipe first on each
/// path.
pub(crate) fn missing_through<'a>(
    recipe: &'a NamedToCost<RecipeId>,
    nested: &'a [MissingItem],
) -> impl Iterator<Item = MissingItem> + 'a {
    nested.iter().map(move |item| MissingItem {
        paths: item
            .paths
            .iter()
            .map(|path| {
                std::iter::once(recipe.clone())
                    .chain(path.iter().cloned())
                    .collect()
            })
            .collect(),
        ..item.clone()
    })
}
