use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{
    CalendarDay, Dimension, Name, Refusal, StationTime, said_packaging_on, said_sold_on,
    said_used_by,
};

use super::article_ports::{
    ArticleReading, ArticleReplacement, ArticleRepository, ArticleUse, ArticleUses,
};
use super::article_writes::{
    JOURNALED_ARTICLE, name_already_used, said_uses, unknown_article_message,
};
use super::offer_ports::OfferRepository;
use super::sale_ports::ArticleSales;
use crate::domain::allergen::{Allergen, AllergensOutcome};
use crate::domain::article::{
    Article, ArticleChange, ArticleChangeOutcome, ArticleChanging, ArticleDefinitionOutcome,
    ArticleField, ArticleId, ArticleType, WeightField,
};
use crate::domain::channel::{NamedChannel, channels_in_the_order_of_their_names, said_channels};
use crate::domain::label_name::LabelNameOutcome;
use crate::domain::nutrition::{ValuesField, ValuesOutcome, ValuesStamp};
use crate::domain::offer::Offer;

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
    /// `article_sold`: the article would become packaging, or be dosed in a mass or a volume,
    /// while it has a price on these channels, where only what counts in pieces and is not
    /// packaging is sold (Q-1102); they are named each once, in the order of their names in French.
    ArticleSold { channels: Vec<NamedChannel> },
    /// `article_used_as_packaging`: the article would stop being packaging while it packs a
    /// product on these channels; they are named each once, in the order of their names in
    /// French.
    ArticleUsedAsPackaging { channels: Vec<NamedChannel> },
    /// `unit_changes_through_its_dose`: the change gives the article another unit, which only a
    /// change of its dose gives, as it says and writes what follows in its offers, its recipes and
    /// its packaging (CPT-6).
    UnitChangesThroughItsDose,
    /// `invalid_allergen`: the key is none of the fourteen allergens, or of the cereals or the nuts
    /// of Annex II.
    InvalidAllergen { key: String },
    /// `invalid_traces`: these allergens are given both as contained and as traces.
    InvalidTraces { allergens: Vec<Allergen> },
    /// `kinds_missing`: gluten contained without a cereal, or fruits à coque without a nut, named.
    KindsMissing { allergens: Vec<Allergen> },
    /// `kinds_without_allergen`: a cereal given without gluten contained, or a nut without fruits
    /// à coque, the allergen named.
    KindsWithoutAllergen { allergens: Vec<Allergen> },
    /// `incomplete_values`: the values are typed together with their source, or not at all (AL,
    /// choice 2): these parts are missing.
    IncompleteValues { missing: Vec<ValuesField> },
    /// `invalid_values`: the value is below zero, the saturates above the fat, the sugars above
    /// the carbohydrate, or the source none of the four.
    InvalidValues { field: ValuesField },
    /// `invalid_label_name`: an asterisk of the name on the label is left open, two mark nothing,
    /// or it is not one line of 500 characters at most.
    InvalidLabelName,
    /// `not_a_food`: allergens, values or a name on the label given to a packaging, which holds
    /// none (AL, choice 1): the field of what was given, `allergens`, `nutrition` or `labelName`.
    NotAFood { field: ArticleField },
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
            | Self::ArticleSold { .. }
            | Self::ArticleUsedAsPackaging { .. }
            | Self::UnknownArticle => None,
            Self::UnitChangesThroughItsDose => Some(ArticleField::Unit),
            Self::InvalidTraces { .. } => Some(ArticleField::Traces),
            Self::InvalidAllergen { .. }
            | Self::KindsMissing { .. }
            | Self::KindsWithoutAllergen { .. } => Some(ArticleField::Allergens),
            Self::NotAFood { field } => Some(*field),
            Self::InvalidValues {
                field: ValuesField::Source,
            } => Some(ArticleField::ValuesSource),
            Self::IncompleteValues { .. } | Self::InvalidValues { .. } => {
                Some(ArticleField::Nutrition)
            }
            Self::InvalidLabelName => Some(ArticleField::LabelName),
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

impl From<AllergensOutcome> for ChangeArticleOutcome {
    fn from(outcome: AllergensOutcome) -> Self {
        match outcome {
            AllergensOutcome::InvalidAllergen { key } => Self::InvalidAllergen { key },
            AllergensOutcome::InvalidTraces { allergens } => Self::InvalidTraces { allergens },
            AllergensOutcome::KindsMissing { allergens } => Self::KindsMissing { allergens },
            AllergensOutcome::KindsWithoutAllergen { allergens } => {
                Self::KindsWithoutAllergen { allergens }
            }
            AllergensOutcome::NotAFood => Self::NotAFood {
                field: ArticleField::Allergens,
            },
        }
    }
}

impl From<ValuesOutcome> for ChangeArticleOutcome {
    fn from(outcome: ValuesOutcome) -> Self {
        match outcome {
            ValuesOutcome::IncompleteValues { missing } => Self::IncompleteValues { missing },
            ValuesOutcome::InvalidValues { field } => Self::InvalidValues { field },
            ValuesOutcome::NotAFood => Self::NotAFood {
                field: ArticleField::Nutrition,
            },
        }
    }
}

impl From<LabelNameOutcome> for ChangeArticleOutcome {
    fn from(outcome: LabelNameOutcome) -> Self {
        match outcome {
            LabelNameOutcome::InvalidLabelName => Self::InvalidLabelName,
            LabelNameOutcome::NotAFood => Self::NotAFood {
                field: ArticleField::LabelName,
            },
        }
    }
}

impl From<ArticleChangeOutcome> for ChangeArticleOutcome {
    fn from(outcome: ArticleChangeOutcome) -> Self {
        match outcome {
            ArticleChangeOutcome::Definition(outcome) => outcome.into(),
            ArticleChangeOutcome::Allergens(outcome) => outcome.into(),
            ArticleChangeOutcome::Values(outcome) => outcome.into(),
            ArticleChangeOutcome::LabelName(outcome) => outcome.into(),
        }
    }
}

/// What changing an article goes through: the articles read outside any unit, the write unit,
/// what tells what uses an article and where it is sold, both asked through the stores of the
/// unit, and the time at the station, whose day at the venue stamps its values.
pub struct ChangeArticlePorts<'a, R, U, A, C> {
    pub articles: &'a R,
    pub writes: &'a U,
    pub uses: &'a A,
    pub sales: &'a C,
    pub station_time: &'a dyn StationTime,
}

/// The article a person changes, what changes of it, and who changes it, as the change journal
/// names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeArticleRequest {
    pub id: ArticleId,
    /// Only the fields given change; a weight given as `Some(None)` is removed. Its allergens, the
    /// cereals of its gluten, the nuts of its fruits à coque and its traces, journaled on the fields
    /// `allergens` and `traces`, type its allergens from then on. Its values and their source,
    /// journaled on the fields `nutrition` and `valuesSource`, are kept with the day at the venue
    /// and, for a supplier's label or sheet, the preferred offer of the article that day; its name
    /// on the label is journaled on `labelName`.
    pub change: ArticleChange,
    pub actor: Actor,
}

/// Whether a change may give an article another unit: never a change of an article, which a change
/// of its dose does (CPT-6); the undo of a write, which gives it back the unit it had, its offers,
/// its lines and its packaging given back by their own entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum UnitChange {
    Refused,
    Undone,
}

/// What a change asks of the article: the fields a person changes on a day at the venue, or every
/// field back as it was before a write, which the undo of that write asks, its allergens, its
/// values with their day and offer, and its name on the label included, typed or not.
pub(super) enum Asked {
    /// Both boxed: a change, which may give seven values, is far larger than an article.
    Change(Box<ArticleChange>, CalendarDay),
    Back(Box<Article>),
}

/// What the unit gives back: the article as it is now, a refusal, or the name another article has
/// already, to name that article once the unit has ended.
pub(super) enum Changing {
    Changed(ArticleChanging),
    Refused(Refusal<ChangeArticleOutcome>),
    NameTaken(Name),
}

/// Changes the fields of an article that a change gives, and records in the change journal the
/// fields whose value differs, each with its value before and after, both as one unit. The value
/// before is read inside the unit, the article kept from any other change until it ends. A change
/// that gives every field the value it had keeps nothing and records nothing. An article does not
/// become packaging while something uses it as an ingredient: the refusal names what uses it. Its
/// offers do not prevent it. An article sold on a channel becomes neither packaging nor dosed in a
/// mass or a volume: the refusal names the channels (Q-1102). An article that packs a product on a
/// channel does not stop being packaging: the refusal names the channels. Its unit changes through
/// a change of its dose alone (`change_article_dose`): a unit given that differs is refused. Its
/// values given, or their source, take the day at the venue, read before the unit starts, and the
/// preferred offer of the article read inside the unit; values and a source as they were keep
/// theirs.
pub async fn change_article<R, U, A, C>(
    ports: ChangeArticlePorts<'_, R, U, A, C>,
    request: ChangeArticleRequest,
) -> Result<Result<ArticleChanging, Refusal<ChangeArticleOutcome>>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ArticleRepository<Error = U::Error> + OfferRepository<Error = U::Error>,
    R: ArticleReading<Error = U::Error>,
    A: ArticleUses<U::Stores, Error = U::Error>,
    C: ArticleSales<U::Stores, Error = U::Error>,
{
    let ChangeArticleRequest { id, change, actor } = request;
    let (uses, sales) = (ports.uses, ports.sales);
    let today = ports.station_time.today();
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let units = UnitChange::Refused;
        let asked = Asked::Change(Box::new(change), today);
        change_with_its_entry(stores, entries, (uses, sales), (id, units), asked).await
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
pub(super) async fn change_with_its_entry<S, A, C>(
    stores: &mut S,
    entries: &mut Entries,
    (uses, sales): (&A, &C),
    (id, units): (ArticleId, UnitChange),
    asked: Asked,
) -> Result<Outcome<Changing>, <S as ArticleRepository>::Error>
where
    S: ArticleRepository + OfferRepository<Error = <S as ArticleRepository>::Error>,
    A: ArticleUses<S, Error = <S as ArticleRepository>::Error>,
    C: ArticleSales<S, Error = <S as ArticleRepository>::Error>,
{
    let Some(before) = stores.find_article_for_change(id).await? else {
        return Ok(undone(unknown_article(id)));
    };
    let changing = match asked {
        Asked::Change(change, day) => {
            let preferred_offer = if change.gives_values() {
                let offers = stores.list_offers_of_article(id).await?;
                offers.iter().find(|o| o.is_preferred()).map(Offer::id)
            } else {
                None
            };
            let stamp = ValuesStamp {
                day,
                preferred_offer,
            };
            match before.changed_by(*change, &stamp) {
                Ok(changing) => changing,
                Err(refusal) => {
                    return Ok(undone(Refusal {
                        outcome: refusal.outcome.into(),
                        message: refusal.message,
                    }));
                }
            }
        }
        Asked::Back(was) => before.changed_to(*was),
    };
    let after = &changing.article;
    if units == UnitChange::Refused && after.unit() != before.unit() {
        return Ok(undone(Refusal {
            outcome: ChangeArticleOutcome::UnitChangesThroughItsDose,
            message: format!(
                "the unit of the article \"{}\" changes through a change of its dose, which says what follows in its offers, its recipes and its packaging",
                before.name().value()
            ),
        }));
    }
    if let Some(refusal) = refusal_to_become_packaging(uses, stores, &before, after).await? {
        return Ok(undone(refusal));
    }
    if let Some(refusal) = refusal_of_what_is_not_sold(sales, stores, &before, after).await? {
        return Ok(undone(refusal));
    }
    if let Some(refusal) = refusal_of_what_packs(sales, stores, &before, after).await? {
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

/// The refusal of an article sold on a channel that would become packaging or be dosed in a mass
/// or a volume, or nothing: only what counts in pieces and is not packaging is sold in M2
/// (Q-1102). Asked under the lock the unit holds on the article, which a sale of the article
/// waits for, then meets the article as it is kept.
async fn refusal_of_what_is_not_sold<S, C: ArticleSales<S>>(
    sales: &C,
    stores: &mut S,
    before: &Article,
    after: &Article,
) -> Result<Option<Refusal<ChangeArticleOutcome>>, C::Error> {
    let becomes_packaging = after.article_type() == ArticleType::Packaging
        && before.article_type() != ArticleType::Packaging;
    let leaves_pieces = after.unit().dimension() != Dimension::Piece
        && before.unit().dimension() == Dimension::Piece;
    if !becomes_packaging && !leaves_pieces {
        return Ok(None);
    }
    let channels = sales.channels_selling_article(stores, before.id()).await?;
    if channels.is_empty() {
        return Ok(None);
    }
    let channels = channels_in_the_order_of_their_names(channels);
    let becomes = if becomes_packaging {
        "become packaging".to_string()
    } else {
        format!("be dosed in {}s", after.unit().name())
    };
    let refused = format!("the article \"{}\" cannot {becomes}", before.name().value());
    let said = said_channels(&channels);
    let said: Vec<&str> = said.iter().map(String::as_str).collect();
    Ok(Some(Refusal {
        message: said_sold_on(&refused, &said),
        outcome: ChangeArticleOutcome::ArticleSold { channels },
    }))
}

/// The refusal of an article that packs a product on a channel and would stop being packaging; or
/// nothing. Its unit changes with the quantities per piece of its packaging, through a change of
/// its dose or its undo. Asked under the lock the unit holds on the article, which a packaging of
/// the article waits for, then meets the article as it is kept.
async fn refusal_of_what_packs<S, C: ArticleSales<S>>(
    sales: &C,
    stores: &mut S,
    before: &Article,
    after: &Article,
) -> Result<Option<Refusal<ChangeArticleOutcome>>, C::Error> {
    let stops_being_packaging = before.article_type() == ArticleType::Packaging
        && after.article_type() != ArticleType::Packaging;
    if !stops_being_packaging {
        return Ok(None);
    }
    let channels = sales
        .channels_using_article_as_packaging(stores, before.id())
        .await?;
    if channels.is_empty() {
        return Ok(None);
    }
    let channels = channels_in_the_order_of_their_names(channels);
    let refused = format!(
        "the article \"{}\" cannot stop being packaging",
        before.name().value()
    );
    let said = said_channels(&channels);
    let said: Vec<&str> = said.iter().map(String::as_str).collect();
    Ok(Some(Refusal {
        message: said_packaging_on(&refused, &said),
        outcome: ChangeArticleOutcome::ArticleUsedAsPackaging { channels },
    }))
}
