use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::Refusal;

use super::article_ports::ArticleRepository;
use super::offer_ports::OfferRepository;
use super::offer_writes::{offers_and_variants_for_change_of, write_with_their_entries};
use super::variant_writes::unknown_variant_message;
use crate::domain::article::ArticleId;
use crate::domain::offer::VariantsOutcome;
use crate::domain::variant::VariantId;

/// Why making a variant the variant for its article is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChooseVariantForArticleOutcome {
    /// `variant_without_offer`: the variant has no offer, so no preferred offer to give the
    /// article.
    VariantWithoutOffer,
    /// `unknown_variant`: no variant has the identifier.
    UnknownVariant,
}

/// What choosing the variant for an article goes through: the write unit.
pub struct ChooseVariantForArticlePorts<'a, U> {
    pub writes: &'a U,
}

/// The variant a person makes the variant for its article, and who makes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChooseVariantForArticleRequest {
    pub id: VariantId,
    pub actor: Actor,
}

type Choice = Result<ArticleId, Refusal<ChooseVariantForArticleOutcome>>;

/// Makes a variant the variant for its article: its preferred offer becomes the preferred offer of
/// the article, the one that was stays the preferred offer of its own variant, and the change
/// journal records that the one that was stopped being it, then that the one chosen is, each with
/// an entry of its own, all as one unit. The variant is read to learn its article, then again among
/// the variants of that article once the article is read for a change. Choosing the variant for the
/// article keeps and records nothing. Answers the article of the variant.
pub async fn choose_variant_for_article<U>(
    ports: ChooseVariantForArticlePorts<'_, U>,
    request: ChooseVariantForArticleRequest,
) -> Result<Choice, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ArticleRepository<Error = U::Error> + OfferRepository<Error = U::Error>,
{
    let ChooseVariantForArticleRequest { id, actor } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        choose_with_their_entries(stores, entries, id).await
    };
    ports.writes.run(&actor, work).await
}

async fn choose_with_their_entries<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    id: VariantId,
) -> Result<Outcome<Choice>, E>
where
    S: ArticleRepository<Error = E> + OfferRepository<Error = E>,
{
    let unknown = || {
        undone(
            ChooseVariantForArticleOutcome::UnknownVariant,
            unknown_variant_message(id),
        )
    };
    let Some(found) = stores.find_variant_for_change(id).await? else {
        return Ok(unknown());
    };
    let Some(of_the_article) =
        offers_and_variants_for_change_of(stores, found.article_id()).await?
    else {
        return Ok(unknown());
    };
    let to_write = match of_the_article.choose_variant(id) {
        Ok(to_write) => to_write,
        Err(refusal) => {
            return Ok(match refusal.outcome {
                VariantsOutcome::VariantWithoutOffer => undone(
                    ChooseVariantForArticleOutcome::VariantWithoutOffer,
                    refusal.message,
                ),
                _ => unknown(),
            });
        }
    };
    write_with_their_entries(stores, entries, &to_write).await?;
    Ok(Outcome::Commit(Ok(found.article_id())))
}

fn undone(outcome: ChooseVariantForArticleOutcome, message: String) -> Outcome<Choice> {
    Outcome::Undo(Err(Refusal { outcome, message }))
}
