use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{Refusal, said_in_use};

use super::article_ports::{ArticleRepository, ArticleUse, ArticleUses};
use super::article_writes::said_uses;
use super::offer_ports::OfferRepository;
use super::offer_writes::offers_and_variants_for_change_of;
use super::variant_writes::{unknown_variant_message, write_variants_with_their_entries};
use crate::domain::article::ArticleId;
use crate::domain::offer::VariantsOutcome;
use crate::domain::variant::VariantId;

/// Why deleting a variant is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeleteVariantOutcome {
    /// `variant_in_use`: these recipes ask for the variant, one of their ingredients asking for
    /// it.
    VariantInUse { uses: Vec<ArticleUse> },
    /// `variant_has_offers`: the variant holds offers, which are deleted first.
    VariantHasOffers,
    /// `unknown_variant`: no variant has the identifier.
    UnknownVariant,
}

/// What deleting a variant goes through: the write unit, and what tells what asks for a variant,
/// asked through the stores of the unit.
pub struct DeleteVariantPorts<'a, U, A> {
    pub writes: &'a U,
    pub uses: &'a A,
}

/// The variant a person deletes, and who deletes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeleteVariantRequest {
    pub id: VariantId,
    pub actor: Actor,
}

type Deletion = Result<ArticleId, Refusal<DeleteVariantOutcome>>;

/// Deletes a variant that holds no offer and that no recipe asks for, and records its deletion in
/// the change journal with the value every field had, both as one unit. The variant is read to
/// learn its article, then again among the variants of that article once the article is read for a
/// change. A variant that holds offers is refused, then one a recipe asks for, the refusal naming
/// the recipes. The last variants of an article stay variants. Answers the article of the variant.
pub async fn delete_variant<U, A>(
    ports: DeleteVariantPorts<'_, U, A>,
    request: DeleteVariantRequest,
) -> Result<Deletion, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ArticleRepository<Error = U::Error> + OfferRepository<Error = U::Error>,
    A: ArticleUses<U::Stores, Error = U::Error>,
{
    let DeleteVariantRequest { id, actor } = request;
    let uses = ports.uses;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        delete_with_its_entry(stores, entries, uses, id).await
    };
    ports.writes.run(&actor, work).await
}

pub(super) async fn delete_with_its_entry<S, E, A>(
    stores: &mut S,
    entries: &mut Entries,
    uses: &A,
    id: VariantId,
) -> Result<Outcome<Deletion>, E>
where
    S: ArticleRepository<Error = E> + OfferRepository<Error = E>,
    A: ArticleUses<S, Error = E>,
{
    let unknown = || {
        undone(
            DeleteVariantOutcome::UnknownVariant,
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
    let to_write = match of_the_article.remove_variant(id) {
        Ok(to_write) => to_write,
        Err(refusal) => {
            return Ok(match refusal.outcome {
                VariantsOutcome::VariantHasOffers => {
                    undone(DeleteVariantOutcome::VariantHasOffers, refusal.message)
                }
                _ => unknown(),
            });
        }
    };
    let uses_of_the_variant = uses.uses_of_variant(stores, id).await?;
    if !uses_of_the_variant.is_empty() {
        let said = said_uses(&uses_of_the_variant);
        let said: Vec<&str> = said.iter().map(String::as_str).collect();
        return Ok(undone(
            DeleteVariantOutcome::VariantInUse {
                uses: uses_of_the_variant,
            },
            said_in_use("the variant", &said),
        ));
    }
    write_variants_with_their_entries(stores, entries, &to_write).await?;
    Ok(Outcome::Commit(Ok(found.article_id())))
}

fn undone(outcome: DeleteVariantOutcome, message: String) -> Outcome<Deletion> {
    Outcome::Undo(Err(Refusal { outcome, message }))
}
