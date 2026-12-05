use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{IdGenerator, Quantity, Refusal};

use super::article_ports::ArticleRepository;
use super::article_writes::unknown_article_message;
use super::offer_ports::OfferRepository;
use super::offer_writes::offers_and_variants_for_change_of;
use super::variant_writes::write_variants_with_their_entries;
use crate::domain::article::{ArticleId, WeightField};
use crate::domain::offer::VariantsOutcome;
use crate::domain::variant::{Variant, VariantDefinitionOutcome, VariantDescription};

/// Why adding a variant to an article is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AddVariantOutcome {
    /// `invalid_name`: the text is not a name.
    InvalidName,
    /// `invalid_weight`: a weight is not a mass above zero.
    InvalidWeight { field: WeightField },
    /// `variant_name_already_used`: another variant of the article has the name, whatever the
    /// case of its letters.
    NameAlreadyUsed,
    /// `article_without_variants`: the article has no variants yet, whose first ones are created
    /// with its offers (`create_variants`).
    ArticleWithoutVariants,
    /// `unknown_article`: no article has the identifier.
    UnknownArticle,
}

impl From<VariantDefinitionOutcome> for AddVariantOutcome {
    fn from(outcome: VariantDefinitionOutcome) -> Self {
        match outcome {
            VariantDefinitionOutcome::InvalidName => Self::InvalidName,
            VariantDefinitionOutcome::InvalidWeight { field } => Self::InvalidWeight { field },
        }
    }
}

/// What adding a variant goes through: the write unit, and what gives the identifier of the
/// variant.
pub struct AddVariantPorts<'a, U> {
    pub writes: &'a U,
    pub ids: &'a dyn IdGenerator,
}

/// The variant a person adds to an article that has variants: its name and its weights.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddVariantRequest {
    pub article_id: ArticleId,
    pub name: String,
    /// What a piece of the variant weighs, when it weighs otherwise than its article.
    pub piece_weight: Option<Quantity>,
    /// What a litre of the variant weighs, when it weighs otherwise than its article.
    pub litre_weight: Option<Quantity>,
    pub actor: Actor,
}

type Adding = Result<Variant, Refusal<AddVariantOutcome>>;

/// Adds a variant without offer to an article that has variants, and records its creation in the
/// change journal with the value of every field, both as one unit. The name and the weights are
/// judged before the unit starts, then the article and its variants once the article is read for
/// a change.
pub async fn add_variant<U>(
    ports: AddVariantPorts<'_, U>,
    request: AddVariantRequest,
) -> Result<Adding, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ArticleRepository<Error = U::Error> + OfferRepository<Error = U::Error>,
{
    let AddVariantRequest {
        article_id,
        name,
        piece_weight,
        litre_weight,
        actor,
    } = request;
    let defined = match Variant::define(VariantDescription {
        id: ports.ids.new_id().into(),
        article_id,
        name,
        piece_weight,
        litre_weight,
    }) {
        Ok(defined) => defined,
        Err(refusal) => {
            return Ok(Err(Refusal {
                outcome: refusal.outcome.into(),
                message: refusal.message,
            }));
        }
    };
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        add_with_its_entry(stores, entries, &defined).await
    };
    ports.writes.run(&actor, work).await
}

async fn add_with_its_entry<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    defined: &Variant,
) -> Result<Outcome<Adding>, E>
where
    S: ArticleRepository<Error = E> + OfferRepository<Error = E>,
{
    let article_id = defined.article_id();
    let Some(of_the_article) = offers_and_variants_for_change_of(stores, article_id).await? else {
        return Ok(undone(
            AddVariantOutcome::UnknownArticle,
            unknown_article_message(article_id),
        ));
    };
    let to_write = match of_the_article.add_variant(defined) {
        Ok(to_write) => to_write,
        Err(refusal) => {
            let outcome = match refusal.outcome {
                VariantsOutcome::ArticleWithoutVariants => {
                    AddVariantOutcome::ArticleWithoutVariants
                }
                _ => AddVariantOutcome::NameAlreadyUsed,
            };
            return Ok(undone(outcome, refusal.message));
        }
    };
    write_variants_with_their_entries(stores, entries, &to_write).await?;
    Ok(Outcome::Commit(Ok(defined.clone())))
}

fn undone(outcome: AddVariantOutcome, message: String) -> Outcome<Adding> {
    Outcome::Undo(Err(Refusal { outcome, message }))
}
