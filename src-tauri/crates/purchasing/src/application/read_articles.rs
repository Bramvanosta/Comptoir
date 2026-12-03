use comptoir_kernel::Refusal;

use super::article_ports::{ArticleReading, ArticleUse, ArticleUsesReading};
use super::article_writes::unknown_article_message;
use crate::domain::article::{Article, ArticleId};

/// Why reading an article is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReadArticleOutcome {
    /// `unknown_article`: no article has the identifier.
    UnknownArticle,
}

fn unknown_article(id: ArticleId) -> Refusal<ReadArticleOutcome> {
    Refusal {
        outcome: ReadArticleOutcome::UnknownArticle,
        message: unknown_article_message(id),
    }
}

/// Every article, sorted by its name whatever the case of its letters.
pub async fn list_articles<R: ArticleReading>(articles: &R) -> Result<Vec<Article>, R::Error> {
    let mut listed = articles.list_articles().await?;
    listed.sort_by(|first, second| first.name().compare(second.name()).into());
    Ok(listed)
}

/// The article that has an identifier.
pub async fn read_article<R: ArticleReading>(
    articles: &R,
    id: ArticleId,
) -> Result<Result<Article, Refusal<ReadArticleOutcome>>, R::Error> {
    let found = articles.find_article(id).await?;
    Ok(found.ok_or_else(|| unknown_article(id)))
}

/// Where the article that has an identifier is used, as its deletion names what uses it: its
/// offers, then the recipes it is a component of, each once. None when nothing uses it. The
/// article and what uses it are read at one time, outside any write unit.
pub async fn read_article_uses<R: ArticleUsesReading>(
    reading: &R,
    id: ArticleId,
) -> Result<Result<Vec<ArticleUse>, Refusal<ReadArticleOutcome>>, R::Error> {
    let found = reading.uses_of_article(id).await?;
    Ok(found.ok_or_else(|| unknown_article(id)))
}
