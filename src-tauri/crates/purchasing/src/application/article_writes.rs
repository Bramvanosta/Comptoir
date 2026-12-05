use comptoir_journal::{Journaled, journaled_quantity};
use comptoir_kernel::{Name, Refusal};
use serde_json::{Value, json};

use super::article_ports::{ArticleReading, ArticleUse};
use crate::domain::article::{Article, ArticleDefinitionOutcome, ArticleField, ArticleId};

/// The kind of object an article is in the change journal.
pub const ARTICLE_OBJECT_KIND: &str = "article";

fn name_of(field: ArticleField) -> &'static str {
    match field {
        ArticleField::Name => "name",
        ArticleField::Type => "type",
        ArticleField::Unit => "unit",
        ArticleField::PieceWeight => "pieceWeight",
        ArticleField::LitreWeight => "litreWeight",
        ArticleField::Icon => "icon",
    }
}

/// The value of a field of an article as the change journal keeps it: the name as it is written,
/// the type and the unit by their word, a weight in the exact wire form of a quantity, or `null`
/// when the article has none, the icon by its key.
fn value_of(article: &Article, field: ArticleField) -> Value {
    match field {
        ArticleField::Name => json!(article.name().value()),
        ArticleField::Type => json!(article.article_type().word()),
        ArticleField::Unit => json!(article.unit().name()),
        ArticleField::PieceWeight => journaled_quantity(article.piece_weight()),
        ArticleField::LitreWeight => journaled_quantity(article.litre_weight()),
        ArticleField::Icon => json!(article.icon().as_str()),
    }
}

/// How the change journal tells the changes of an article.
pub const JOURNALED_ARTICLE: Journaled<Article, ArticleField> = Journaled {
    object_kind: ARTICLE_OBJECT_KIND,
    name_of,
    value_of,
};

/// The refusal of a definition, as the outcome of a use case that refuses it.
pub fn refused<O: From<ArticleDefinitionOutcome>>(
    refusal: Refusal<ArticleDefinitionOutcome>,
) -> Refusal<O> {
    Refusal {
        outcome: refusal.outcome.into(),
        message: refusal.message,
    }
}

pub fn unknown_article_message(id: ArticleId) -> String {
    format!("no article has the identifier {id}")
}

/// The uses as a message names them, each once, in their order.
pub fn said_uses(uses: &[ArticleUse]) -> Vec<String> {
    uses.iter().map(ArticleUse::said).collect()
}

/// The message of the refusal of a name an article has already, which names that article as it is
/// written, and that article. It is read once the unit that refused has ended; when it is gone by
/// then, the name asked for stands for it.
pub async fn name_already_used<R: ArticleReading>(
    articles: &R,
    name: &Name,
) -> Result<(String, Option<Box<Article>>), R::Error> {
    let existing = articles.find_article_by_name(name).await?;
    let said = existing.as_ref().map_or(name, Article::name).value();
    Ok((
        format!("the name is already used by the article \"{said}\""),
        existing.map(Box::new),
    ))
}
