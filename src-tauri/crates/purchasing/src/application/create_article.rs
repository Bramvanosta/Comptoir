use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{IdGenerator, Quantity, Refusal, Unit};

use super::article_ports::{ArticleAddition, ArticleReading, ArticleRepository};
use super::article_writes::{JOURNALED_ARTICLE, name_already_used, refused};
use crate::domain::article::{
    Article, ArticleDefinitionOutcome, ArticleDescription, ArticleField, ArticleType, WeightField,
};

/// Why creating an article is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CreateArticleOutcome {
    /// `invalid_name`: the text is not a name.
    InvalidName,
    /// `invalid_weight`: the weight of a piece or of a litre is not a mass above zero.
    InvalidWeight { field: WeightField },
    /// `invalid_icon`: the key is none of the catalogue of the icons.
    InvalidIcon,
    /// `name_already_used`: an article has the name, whatever the case of its letters; it is
    /// given when it could be read once the unit had ended, boxed as it is far larger than the
    /// other refusals.
    NameAlreadyUsed { existing: Option<Box<Article>> },
}

impl CreateArticleOutcome {
    /// The field the refusal is about, when it is about one.
    pub fn field(&self) -> Option<ArticleField> {
        match self {
            Self::InvalidName => Some(ArticleField::Name),
            Self::InvalidWeight { field } => Some((*field).into()),
            Self::InvalidIcon => Some(ArticleField::Icon),
            Self::NameAlreadyUsed { .. } => None,
        }
    }
}

impl From<ArticleDefinitionOutcome> for CreateArticleOutcome {
    fn from(outcome: ArticleDefinitionOutcome) -> Self {
        match outcome {
            ArticleDefinitionOutcome::InvalidName => Self::InvalidName,
            ArticleDefinitionOutcome::InvalidWeight { field } => Self::InvalidWeight { field },
            ArticleDefinitionOutcome::InvalidIcon => Self::InvalidIcon,
        }
    }
}

/// What creating an article goes through: the articles read outside any unit, the write unit,
/// and what gives the identifier of the article.
pub struct CreateArticlePorts<'a, R, U> {
    pub articles: &'a R,
    pub writes: &'a U,
    pub ids: &'a dyn IdGenerator,
}

/// What a person creates an article with, and who creates it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateArticleRequest {
    pub name: String,
    pub article_type: ArticleType,
    /// The unit the article is dosed in.
    pub unit: Unit,
    pub piece_weight: Option<Quantity>,
    pub litre_weight: Option<Quantity>,
    /// The key of its icon; none for the one its name suggests, or its type's.
    pub icon: Option<String>,
    pub actor: Actor,
}

/// Creates an article under a name no article has, whatever the case of its letters, and records
/// its creation in the change journal with the value of every field, both as one unit. Gives the
/// article created, or the refusal; fails when the unit does.
pub async fn create_article<R, U>(
    ports: CreateArticlePorts<'_, R, U>,
    request: CreateArticleRequest,
) -> Result<Result<Article, Refusal<CreateArticleOutcome>>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ArticleRepository<Error = U::Error>,
    R: ArticleReading<Error = U::Error>,
{
    let actor = request.actor.clone();
    let article = match defined(request, ports.ids) {
        Ok(article) => article,
        Err(refusal) => return Ok(Err(refused(refusal))),
    };
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        add_with_its_entry(stores, entries, &article).await
    };
    let addition = ports.writes.run(&actor, work).await?;
    if addition == ArticleAddition::Added {
        return Ok(Ok(article));
    }
    let (message, existing) = name_already_used(ports.articles, article.name())
        .await
        .map_err(WriteFailure::Failed)?;
    let outcome = CreateArticleOutcome::NameAlreadyUsed { existing };
    Ok(Err(Refusal { outcome, message }))
}

pub(super) fn defined(
    request: CreateArticleRequest,
    ids: &dyn IdGenerator,
) -> Result<Article, Refusal<ArticleDefinitionOutcome>> {
    Article::define(ArticleDescription {
        id: ids.new_id().into(),
        name: request.name,
        article_type: request.article_type,
        unit: request.unit,
        piece_weight: request.piece_weight,
        litre_weight: request.litre_weight,
        icon: request.icon,
    })
}

/// The work of the unit: keeps the article and records its creation, or keeps nothing when its
/// name is used.
pub(super) async fn add_with_its_entry<S: ArticleRepository>(
    stores: &mut S,
    entries: &mut Entries,
    article: &Article,
) -> Result<Outcome<ArticleAddition>, S::Error> {
    let addition = stores.add_article(article).await?;
    if addition != ArticleAddition::Added {
        return Ok(Outcome::Undo(addition));
    }
    let fields = &article.journaled_fields();
    entries.record(JOURNALED_ARTICLE.created(article.id().to_string(), fields, article));
    Ok(Outcome::Commit(addition))
}

/// Keeps an article defined already and records its creation, through the stores of a unit the
/// caller runs beside writes of its own, such as a recipe created from its draft (CPT-24.6). Gives
/// `NameAlreadyUsed` and keeps nothing when an article has its name, whatever the case of its
/// letters: the caller then undoes the unit.
pub async fn create_article_in_a_unit<S: ArticleRepository>(
    stores: &mut S,
    entries: &mut Entries,
    article: &Article,
) -> Result<ArticleAddition, S::Error> {
    Ok(match add_with_its_entry(stores, entries, article).await? {
        Outcome::Commit(addition) | Outcome::Undo(addition) => addition,
    })
}
