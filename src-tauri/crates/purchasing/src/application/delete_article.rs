use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{Refusal, said_in_use};

use super::article_ports::{ArticleRepository, ArticleUse, ArticleUses};
use super::article_writes::{JOURNALED_ARTICLE, said_uses, unknown_article_message};
use super::offer_ports::OfferRepository;
use super::variant_writes::write_variants_with_their_entries;
use crate::domain::article::{Article, ArticleField, ArticleId};
use crate::domain::offer::VariantsToWrite;

/// Why deleting an article is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeleteArticleOutcome {
    /// `article_in_use`: these use the article.
    ArticleInUse { uses: Vec<ArticleUse> },
    /// `unknown_article`: no article has the identifier.
    UnknownArticle,
}

/// What deleting an article goes through: the write unit, and what tells what uses an article,
/// asked through the stores of the unit.
pub struct DeleteArticlePorts<'a, U, A> {
    pub writes: &'a U,
    pub uses: &'a A,
}

/// The article a person deletes, and who deletes it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeleteArticleRequest {
    pub id: ArticleId,
    pub actor: Actor,
}

type Deletion = Result<(), Refusal<DeleteArticleOutcome>>;

/// Deletes an article that nothing uses, and records its deletion in the change journal with the
/// value every field had, both as one unit. What uses the article is asked through the stores of
/// the unit, the article kept from any other change until it ends; an article in use is refused,
/// and the refusal names what uses it. Its variants, which hold no offer once the article has none,
/// are deleted before it, each with its entry.
pub async fn delete_article<U, A>(
    ports: DeleteArticlePorts<'_, U, A>,
    request: DeleteArticleRequest,
) -> Result<Deletion, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ArticleRepository<Error = U::Error> + OfferRepository<Error = U::Error>,
    A: ArticleUses<U::Stores, Error = U::Error>,
{
    let DeleteArticleRequest { id, actor } = request;
    let uses = ports.uses;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        delete_with_its_entry(stores, entries, uses, id).await
    };
    ports.writes.run(&actor, work).await
}

/// The work of the unit: reads the article for a change, deletes it unless something uses it, and
/// records the value every field had.
async fn delete_with_its_entry<S, A>(
    stores: &mut S,
    entries: &mut Entries,
    uses: &A,
    id: ArticleId,
) -> Result<Outcome<Deletion>, <S as ArticleRepository>::Error>
where
    S: ArticleRepository + OfferRepository<Error = <S as ArticleRepository>::Error>,
    A: ArticleUses<S, Error = <S as ArticleRepository>::Error>,
{
    let Some(before) = stores.find_article_for_change(id).await? else {
        return Ok(Outcome::Undo(Err(unknown_article(id))));
    };
    let uses_of_the_article = uses.uses_of(stores, id).await?;
    if !uses_of_the_article.is_empty() {
        return Ok(Outcome::Undo(Err(article_in_use(
            &before,
            uses_of_the_article,
        ))));
    }
    let variants = stores.list_variants_of_article(id).await?;
    let to_write = VariantsToWrite {
        to_remove: variants,
        ..VariantsToWrite::default()
    };
    write_variants_with_their_entries(stores, entries, &to_write).await?;
    if !stores.remove_article(id).await? {
        return Ok(Outcome::Undo(Err(unknown_article(id))));
    }
    let fields = &ArticleField::ALL;
    entries.record(JOURNALED_ARTICLE.deleted(id.to_string(), fields, &before));
    Ok(Outcome::Commit(Ok(())))
}

fn unknown_article(id: ArticleId) -> Refusal<DeleteArticleOutcome> {
    Refusal {
        outcome: DeleteArticleOutcome::UnknownArticle,
        message: unknown_article_message(id),
    }
}

fn article_in_use(article: &Article, uses: Vec<ArticleUse>) -> Refusal<DeleteArticleOutcome> {
    let said = said_uses(&uses);
    let said: Vec<&str> = said.iter().map(String::as_str).collect();
    let object = format!("the article \"{}\"", article.name().value());
    Refusal {
        message: said_in_use(&object, &said),
        outcome: DeleteArticleOutcome::ArticleInUse { uses },
    }
}
