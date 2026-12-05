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

/// Why creating the first variants of an article is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CreateVariantsOutcome {
    /// `invalid_name`, about the name of the first variant, the one of the current offers: the
    /// text is not a name.
    InvalidFirstName,
    /// `invalid_name`, about the name of the new variant: the text is not a name.
    InvalidName,
    /// `invalid_weight`: a weight of the new variant is not a mass above zero.
    InvalidWeight { field: WeightField },
    /// `variant_name_already_used`: the two variants have one name, whatever the case of its
    /// letters.
    NameAlreadyUsed,
    /// `article_has_variants`: the article has variants already, which a variant is added to.
    ArticleHasVariants,
    /// `unknown_article`: no article has the identifier.
    UnknownArticle,
}

/// What creating the first variants of an article goes through: the write unit, and what gives
/// the identifier of each variant.
pub struct CreateVariantsPorts<'a, U> {
    pub writes: &'a U,
    pub ids: &'a dyn IdGenerator,
}

/// The first variants a person makes of an article that has none: the name of the variant its
/// current offers go into, and the name and the weights of a new variant, without offer yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateVariantsRequest {
    pub article_id: ArticleId,
    /// The name of the variant every current offer of the article goes into.
    pub first_name: String,
    /// The name of the new variant.
    pub name: String,
    /// What a piece of the new variant weighs, when it weighs otherwise than its article.
    pub piece_weight: Option<Quantity>,
    /// What a litre of the new variant weighs, when it weighs otherwise than its article.
    pub litre_weight: Option<Quantity>,
    pub actor: Actor,
}

/// The two variants created: the one of the current offers, then the new one.
pub type CreatedVariants = (Variant, Variant);

type Creating = Result<CreatedVariants, Refusal<CreateVariantsOutcome>>;

fn of_the_definition(
    refusal: Refusal<VariantDefinitionOutcome>,
    first: bool,
) -> Refusal<CreateVariantsOutcome> {
    let outcome = match refusal.outcome {
        VariantDefinitionOutcome::InvalidName if first => CreateVariantsOutcome::InvalidFirstName,
        VariantDefinitionOutcome::InvalidName => CreateVariantsOutcome::InvalidName,
        VariantDefinitionOutcome::InvalidWeight { field } => {
            CreateVariantsOutcome::InvalidWeight { field }
        }
    };
    Refusal {
        outcome,
        message: refusal.message,
    }
}

/// Creates the first two variants of an article that has none, and records in the change journal
/// the creation of each, then the change of each offer of the article, which goes into the first
/// variant, all as one unit: the preferred offer of the article becomes the preferred offer of the
/// first variant, which becomes the variant for the article, so that every line of a recipe keeps
/// its price. The new variant has no offer yet. The names and the weights are judged before the
/// unit starts, the first name before the second, then the article and its variants once the
/// article is read for a change.
pub async fn create_variants<U>(
    ports: CreateVariantsPorts<'_, U>,
    request: CreateVariantsRequest,
) -> Result<Creating, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ArticleRepository<Error = U::Error> + OfferRepository<Error = U::Error>,
{
    let CreateVariantsRequest {
        article_id,
        first_name,
        name,
        piece_weight,
        litre_weight,
        actor,
    } = request;
    let first = match Variant::define(VariantDescription {
        id: ports.ids.new_id().into(),
        article_id,
        name: first_name,
        piece_weight: None,
        litre_weight: None,
    }) {
        Ok(first) => first,
        Err(refusal) => return Ok(Err(of_the_definition(refusal, true))),
    };
    let second = match Variant::define(VariantDescription {
        id: ports.ids.new_id().into(),
        article_id,
        name,
        piece_weight,
        litre_weight,
    }) {
        Ok(second) => second,
        Err(refusal) => return Ok(Err(of_the_definition(refusal, false))),
    };
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        create_with_their_entries(stores, entries, &first, &second).await
    };
    ports.writes.run(&actor, work).await
}

/// The work of the unit: reads the offers and the variants of the article for a change, and writes
/// what the creation answers, each with its entry.
async fn create_with_their_entries<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    first: &Variant,
    second: &Variant,
) -> Result<Outcome<Creating>, E>
where
    S: ArticleRepository<Error = E> + OfferRepository<Error = E>,
{
    let article_id = first.article_id();
    let Some(of_the_article) = offers_and_variants_for_change_of(stores, article_id).await? else {
        return Ok(undone(
            CreateVariantsOutcome::UnknownArticle,
            unknown_article_message(article_id),
        ));
    };
    let to_write = match of_the_article.create_variants(first, second) {
        Ok(to_write) => to_write,
        Err(refusal) => {
            let outcome = match refusal.outcome {
                VariantsOutcome::ArticleHasVariants => CreateVariantsOutcome::ArticleHasVariants,
                _ => CreateVariantsOutcome::NameAlreadyUsed,
            };
            return Ok(undone(outcome, refusal.message));
        }
    };
    write_variants_with_their_entries(stores, entries, &to_write).await?;
    Ok(Outcome::Commit(Ok((first.clone(), second.clone()))))
}

fn undone(outcome: CreateVariantsOutcome, message: String) -> Outcome<Creating> {
    Outcome::Undo(Err(Refusal { outcome, message }))
}
