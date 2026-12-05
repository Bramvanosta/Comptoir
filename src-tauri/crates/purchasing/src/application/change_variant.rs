use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::Refusal;

use super::article_ports::ArticleRepository;
use super::offer_ports::OfferRepository;
use super::offer_writes::offers_and_variants_for_change_of;
use super::variant_writes::{unknown_variant_message, write_variants_with_their_entries};
use crate::domain::article::WeightField;
use crate::domain::variant::{
    Variant, VariantChange, VariantDefinitionOutcome, VariantField, VariantId,
};

/// Why changing a variant is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChangeVariantOutcome {
    /// `invalid_name`: the text is not a name.
    InvalidName,
    /// `invalid_weight`: a weight is not a mass above zero.
    InvalidWeight { field: WeightField },
    /// `variant_name_already_used`: another variant of the article has the name, whatever the
    /// case of its letters.
    NameAlreadyUsed,
    /// `unknown_variant`: no variant has the identifier.
    UnknownVariant,
}

impl From<VariantDefinitionOutcome> for ChangeVariantOutcome {
    fn from(outcome: VariantDefinitionOutcome) -> Self {
        match outcome {
            VariantDefinitionOutcome::InvalidName => Self::InvalidName,
            VariantDefinitionOutcome::InvalidWeight { field } => Self::InvalidWeight { field },
        }
    }
}

/// What changing a variant goes through: the write unit.
pub struct ChangeVariantPorts<'a, U> {
    pub writes: &'a U,
}

/// The variant a person changes, what changes of it, and who changes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeVariantRequest {
    pub id: VariantId,
    pub change: VariantChange,
    pub actor: Actor,
}

/// The variant once changed, with the fields that changed: none when nothing did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedVariant {
    pub variant: Variant,
    pub changed_fields: Vec<VariantField>,
}

type Changing = Result<ChangedVariant, Refusal<ChangeVariantOutcome>>;

/// Renames a variant or changes its weights, a weight removed letting the article's count, and
/// records in the change journal the fields whose value differs, each with its value before and
/// after, both as one unit. The variant is read to learn its article, then again among the
/// variants of that article once the article is read for a change. A change that changes nothing
/// keeps and records nothing.
pub async fn change_variant<U>(
    ports: ChangeVariantPorts<'_, U>,
    request: ChangeVariantRequest,
) -> Result<Changing, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ArticleRepository<Error = U::Error> + OfferRepository<Error = U::Error>,
{
    let ChangeVariantRequest { id, change, actor } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        change_with_its_entry(stores, entries, id, change.clone()).await
    };
    ports.writes.run(&actor, work).await
}

async fn change_with_its_entry<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    id: VariantId,
    change: VariantChange,
) -> Result<Outcome<Changing>, E>
where
    S: ArticleRepository<Error = E> + OfferRepository<Error = E>,
{
    let unknown = || {
        Outcome::Undo(Err(Refusal {
            outcome: ChangeVariantOutcome::UnknownVariant,
            message: unknown_variant_message(id),
        }))
    };
    let Some(found) = stores.find_variant_for_change(id).await? else {
        return Ok(unknown());
    };
    let Some(of_the_article) =
        offers_and_variants_for_change_of(stores, found.article_id()).await?
    else {
        return Ok(unknown());
    };
    let Some(before) = of_the_article.find_variant(id).cloned() else {
        return Ok(unknown());
    };
    let changing = match before.changed_by(change) {
        Ok(changing) => changing,
        Err(refusal) => {
            return Ok(Outcome::Undo(Err(Refusal {
                outcome: refusal.outcome.into(),
                message: refusal.message,
            })));
        }
    };
    let changed = ChangedVariant {
        variant: changing.variant.clone(),
        changed_fields: changing.changed_fields.clone(),
    };
    let to_write = match of_the_article.change_variant(&before, changing) {
        Ok(to_write) => to_write,
        Err(refusal) => {
            return Ok(Outcome::Undo(Err(Refusal {
                outcome: ChangeVariantOutcome::NameAlreadyUsed,
                message: refusal.message,
            })));
        }
    };
    write_variants_with_their_entries(stores, entries, &to_write).await?;
    Ok(Outcome::Commit(Ok(changed)))
}
