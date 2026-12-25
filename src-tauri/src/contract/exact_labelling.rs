//! The exact values beside the facts for a label the tools of the local MCP server answer
//! (CPT-26.14): an article's values per 100 g as typed, and a recipe's values per 100 g and per
//! piece as the core draws them, each an exact ratio, which the server gives with its decimal text
//! rounded to the hundredth. The interface never reads them: they have no TypeScript.

use serde::Serialize;

use super::article_facts::ArticleFacts;
use super::quantity::Ratio;

/// The facts of an article for its label as its page shows them, `null` for a packaging.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ArticleFactsRead {
    pub facts: Option<ArticleFacts>,
}

/// The seven values per 100 g of an article as typed: the energy in kcal, the six others in grams.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExactArticleValues {
    pub energy: Ratio,
    pub fat: Ratio,
    pub saturates: Ratio,
    pub carbohydrate: Ratio,
    pub sugars: Ratio,
    pub protein: Ratio,
    pub salt: Ratio,
}

/// The exact facts of an article: its values per 100 g, `null` while they are not typed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExactArticleFacts {
    pub values: Option<ExactArticleValues>,
}

/// A recipe's values as the core draws them: the energy in kJ and in kcal by the factors of Annex
/// XIV of Regulation (EU) 1169/2011, the six others in grams.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactRecipeValues {
    pub energy_kj: Ratio,
    pub energy_kcal: Ratio,
    pub fat: Ratio,
    pub saturates: Ratio,
    pub carbohydrate: Ratio,
    pub sugars: Ratio,
    pub protein: Ratio,
    pub salt: Ratio,
}

/// The exact values of a recipe's label: per 100 g, `null` while they wait for the weight of a
/// piece after baking, for a yield in a volume or a recipe without values; per piece, `null` but
/// for a yield in pieces with values.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactRecipeLabel {
    pub per_hundred_grams: Option<ExactRecipeValues>,
    pub per_piece: Option<ExactRecipeValues>,
}
