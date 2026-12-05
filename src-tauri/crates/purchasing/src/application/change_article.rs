use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{Name, Refusal, said_used_by};

use super::article_ports::{
    ArticleReading, ArticleReplacement, ArticleRepository, ArticleUse, ArticleUses,
};
use super::article_writes::{
    JOURNALED_ARTICLE, name_already_used, refused, said_uses, unknown_article_message,
};
use crate::domain::article::{
    Article, ArticleChange, ArticleChanging, ArticleDefinitionOutcome, ArticleField, ArticleId,
    ArticleType, WeightField,
};

/// Why changing an article is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeArticleOutcome {
    /// `invalid_name`: the text is not a name.
    InvalidName,
    /// `invalid_weight`: the weight of a piece or of a litre is not a mass above zero.
    InvalidWeight { field: WeightField },
    /// `invalid_icon`: the key is none of the catalogue of the icons.
    InvalidIcon,
    /// `name_already_used`: another article has the name, whatever the case of its letters; it is
    /// given when it could be read once the unit had ended, boxed as it is far larger than the
    /// other refusals.
    NameAlreadyUsed { existing: Option<Box<Article>> },
    /// `article_used_as_an_ingredient`: the article would become packaging while these use it as
    /// an ingredient.
    ArticleUsedAsAnIngredient { uses: Vec<ArticleUse> },
    /// `unknown_article`: no article has the identifier.
    UnknownArticle,
}

impl ChangeArticleOutcome {
    /// The field the refusal is about, when it is about one.
    pub fn field(&self) -> Option<ArticleField> {
        match self {
            Self::InvalidName => Some(ArticleField::Name),
            Self::InvalidWeight { field } => Some((*field).into()),
            Self::InvalidIcon => Some(ArticleField::Icon),
            Self::NameAlreadyUsed { .. }
            | Self::ArticleUsedAsAnIngredient { .. }
            | Self::UnknownArticle => None,
        }
    }
}

impl From<ArticleDefinitionOutcome> for ChangeArticleOutcome {
    fn from(outcome: ArticleDefinitionOutcome) -> Self {
        match outcome {
            ArticleDefinitionOutcome::InvalidName => Self::InvalidName,
            ArticleDefinitionOutcome::InvalidWeight { field } => Self::InvalidWeight { field },
            ArticleDefinitionOutcome::InvalidIcon => Self::InvalidIcon,
        }
    }
}

/// What changing an article goes through: the articles read outside any unit, the write unit,
/// and what tells what uses an article, asked through the stores of the unit.
pub struct ChangeArticlePorts<'a, R, U, A> {
    pub articles: &'a R,
    pub writes: &'a U,
    pub uses: &'a A,
}

/// The article a person changes, what changes of it, and who changes it, as the change journal
/// names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeArticleRequest {
    pub id: ArticleId,
    /// Only the fields given change; a weight given as `Some(None)` is removed.
    pub change: ArticleChange,
    pub actor: Actor,
}

/// What the unit gives back: the article as it is now, a refusal, or the name another article has
/// already, to name that article once the unit has ended.
enum Changing {
    Changed(ArticleChanging),
    Refused(Refusal<ChangeArticleOutcome>),
    NameTaken(Name),
}

/// Changes the fields of an article that a change gives, and records in the change journal the
/// fields whose value differs, each with its value before and after, both as one unit. The value
/// before is read inside the unit, the article kept from any other change until it ends. A change
/// that gives every field the value it had keeps nothing and records nothing. An article does not
/// become packaging while something uses it as an ingredient: the refusal names what uses it. Its
/// offers do not prevent it.
pub async fn change_article<R, U, A>(
    ports: ChangeArticlePorts<'_, R, U, A>,
    request: ChangeArticleRequest,
) -> Result<Result<ArticleChanging, Refusal<ChangeArticleOutcome>>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ArticleRepository<Error = U::Error>,
    R: ArticleReading<Error = U::Error>,
    A: ArticleUses<U::Stores, Error = U::Error>,
{
    let ChangeArticleRequest { id, change, actor } = request;
    let uses = ports.uses;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        change_with_its_entry(stores, entries, uses, id, change).await
    };
    let changing = ports.writes.run(&actor, work).await?;
    match changing {
        Changing::Changed(changing) => Ok(Ok(changing)),
        Changing::Refused(refusal) => Ok(Err(refusal)),
        Changing::NameTaken(name) => {
            let refusal = name_taken(ports.articles, &name).await;
            Ok(Err(refusal.map_err(WriteFailure::Failed)?))
        }
    }
}

/// The work of the unit: reads the article for a change, changes it unless it is refused, and
/// records the fields that differ.
async fn change_with_its_entry<S, A>(
    stores: &mut S,
    entries: &mut Entries,
    uses: &A,
    id: ArticleId,
    change: ArticleChange,
) -> Result<Outcome<Changing>, S::Error>
where
    S: ArticleRepository,
    A: ArticleUses<S, Error = S::Error>,
{
    let Some(before) = stores.find_article_for_change(id).await? else {
        return Ok(undone(unknown_article(id)));
    };
    let changing = match before.changed_by(change) {
        Ok(changing) => changing,
        Err(refusal) => return Ok(undone(refused(refusal))),
    };
    let after = &changing.article;
    if let Some(refusal) = refusal_to_become_packaging(uses, stores, &before, after).await? {
        return Ok(undone(refusal));
    }
    if changing.changed_fields.is_empty() {
        return Ok(Outcome::Commit(Changing::Changed(changing)));
    }
    let replacement = stores.replace_article(after).await?;
    if let Some(not_replaced) = not_replaced(replacement, after) {
        return Ok(Outcome::Undo(not_replaced));
    }
    let fields = &changing.changed_fields;
    entries.record(JOURNALED_ARTICLE.changed(id.to_string(), fields, &before, after));
    Ok(Outcome::Commit(Changing::Changed(changing)))
}

/// The refusal of a name another article has, which names that article, read once the unit
/// has ended.
async fn name_taken<R: ArticleReading>(
    articles: &R,
    name: &Name,
) -> Result<Refusal<ChangeArticleOutcome>, R::Error> {
    let (message, existing) = name_already_used(articles, name).await?;
    let outcome = ChangeArticleOutcome::NameAlreadyUsed { existing };
    Ok(Refusal { outcome, message })
}

fn undone(refusal: Refusal<ChangeArticleOutcome>) -> Outcome<Changing> {
    Outcome::Undo(Changing::Refused(refusal))
}

fn unknown_article(id: ArticleId) -> Refusal<ChangeArticleOutcome> {
    Refusal {
        outcome: ChangeArticleOutcome::UnknownArticle,
        message: unknown_article_message(id),
    }
}

/// What the unit gives back when the article was not replaced, or nothing when it was.
fn not_replaced(replacement: ArticleReplacement, article: &Article) -> Option<Changing> {
    match replacement {
        ArticleReplacement::Replaced => None,
        ArticleReplacement::NameAlreadyUsed => Some(Changing::NameTaken(article.name().clone())),
        ArticleReplacement::UnknownArticle => {
            Some(Changing::Refused(unknown_article(article.id())))
        }
    }
}

/// The refusal of an article that would become packaging while something uses it as an
/// ingredient, or nothing: asked under the lock the unit holds on the article.
async fn refusal_to_become_packaging<S, A: ArticleUses<S>>(
    uses: &A,
    stores: &mut S,
    before: &Article,
    after: &Article,
) -> Result<Option<Refusal<ChangeArticleOutcome>>, A::Error> {
    let becomes_packaging = after.article_type() == ArticleType::Packaging
        && before.article_type() != ArticleType::Packaging;
    if !becomes_packaging {
        return Ok(None);
    }
    let as_an_ingredient = uses.uses_as_an_ingredient(stores, before.id()).await?;
    if as_an_ingredient.is_empty() {
        return Ok(None);
    }
    let refused = format!(
        "the article \"{}\" cannot become packaging",
        before.name().value()
    );
    let said = said_uses(&as_an_ingredient);
    Ok(Some(Refusal {
        message: said_used_by(
            &refused,
            &said.iter().map(String::as_str).collect::<Vec<_>>(),
        ),
        outcome: ChangeArticleOutcome::ArticleUsedAsAnIngredient {
            uses: as_an_ingredient,
        },
    }))
}
