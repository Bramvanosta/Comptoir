use std::cmp::Ordering;
use std::future::Future;

use comptoir_kernel::{Name, compare_texts};

use crate::domain::article::{Article, ArticleId};
use crate::domain::offer::OfferId;
use crate::domain::recipe::RecipeId;
use crate::domain::variant::{Variant, VariantId};

/// What adding an article gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArticleAddition {
    Added,
    NameAlreadyUsed,
}

/// What replacing an article gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArticleReplacement {
    Replaced,
    NameAlreadyUsed,
    UnknownArticle,
}

/// The articles as a use case reads them outside any write unit. It offers no write, so that a
/// write made without its entry in the change journal does not compile:
///
/// ```compile_fail
/// # use comptoir_purchasing::{Article, ArticleReading};
/// async fn adds(articles: &impl ArticleReading, article: &Article) {
///     let _ = articles.add_article(article).await;
/// }
/// ```
///
/// ```compile_fail
/// # use comptoir_purchasing::{Article, ArticleReading};
/// async fn replaces(articles: &impl ArticleReading, article: &Article) {
///     let _ = articles.replace_article(article).await;
/// }
/// ```
///
/// ```compile_fail
/// # use comptoir_purchasing::{ArticleId, ArticleReading};
/// async fn removes(articles: &impl ArticleReading, id: ArticleId) {
///     let _ = articles.remove_article(id).await;
/// }
/// ```
///
/// ```compile_fail
/// # use comptoir_purchasing::{ArticleId, ArticleReading};
/// async fn reads_for_a_change(articles: &impl ArticleReading, id: ArticleId) {
///     let _ = articles.find_article_for_change(id).await;
/// }
/// ```
pub trait ArticleReading {
    type Error;

    fn find_article(
        &self,
        id: ArticleId,
    ) -> impl Future<Output = Result<Option<Article>, Self::Error>>;

    /// The article that has the name, whatever the case of its letters.
    fn find_article_by_name(
        &self,
        name: &Name,
    ) -> impl Future<Output = Result<Option<Article>, Self::Error>>;

    /// Every article, in no order that is promised.
    fn list_articles(&self) -> impl Future<Output = Result<Vec<Article>, Self::Error>>;
}

/// The articles as a use case writes them, a port of the stores of a write unit, where a write is
/// kept with its entry in the change journal. Its methods name the article, so that one type of
/// stores implements the ports of every object.
pub trait ArticleRepository {
    type Error;

    /// The article as it is now, kept from any other change until the unit ends. A change and a
    /// deletion read the value before through it, so that each journals the true value before.
    fn find_article_for_change(
        &mut self,
        id: ArticleId,
    ) -> impl Future<Output = Result<Option<Article>, Self::Error>>;

    /// Keeps the article, unless one has its name already, whatever the case of its letters. The
    /// repository itself holds that a name belongs to one article.
    fn add_article(
        &mut self,
        article: &Article,
    ) -> impl Future<Output = Result<ArticleAddition, Self::Error>>;

    /// Keeps the article in the place of the one that has its identifier, unless another has its
    /// name already, and says so when none has the identifier, so that nothing is journaled for a
    /// change that did not happen.
    fn replace_article(
        &mut self,
        article: &Article,
    ) -> impl Future<Output = Result<ArticleReplacement, Self::Error>>;

    /// Removes the article, and says whether it did: `false` when none has the identifier.
    fn remove_article(&mut self, id: ArticleId) -> impl Future<Output = Result<bool, Self::Error>>;
}

/// The articles as another context reads them by their identifiers, outside any write unit: a
/// recipe shows the articles of its components. Purchasing offers it; the app crate gives it to
/// the context that asks.
pub trait ArticlesByIdentifier {
    type Error;

    /// The articles the identifiers name, each once, in no order that is promised, all in one
    /// read, so that an adapter reads them as they are at one time; none for an identifier no
    /// article has.
    fn find_articles_by_ids(
        &self,
        ids: &[ArticleId],
    ) -> impl Future<Output = Result<Vec<Article>, Self::Error>>;

    /// The variants of the articles the identifiers name, in no order that is promised, all in one
    /// read; none for an article without variants or an identifier no article has.
    fn find_variants_of_articles(
        &self,
        ids: &[ArticleId],
    ) -> impl Future<Output = Result<Vec<Variant>, Self::Error>>;
}

/// The articles as another context reads them inside a write unit of its own, a port of the
/// stores of the unit: a recipe takes an article as a component. Purchasing offers it; the app
/// crate gives it to the context that asks.
pub trait ArticlesKeptFromDeletion {
    type Error;

    /// The article as it is now, kept from deletion until the unit ends, so that what the other
    /// context writes never lacks its article. None when no article has the identifier.
    fn find_article_kept_from_deletion(
        &mut self,
        id: ArticleId,
    ) -> impl Future<Output = Result<Option<Article>, Self::Error>>;

    /// The articles the identifiers name as they are now, each once, in no order that is
    /// promised, all in one read through the stores, so that a read transaction reads them at
    /// its one time; none for an identifier no article has.
    fn find_articles_kept_from_deletion(
        &mut self,
        ids: &[ArticleId],
    ) -> impl Future<Output = Result<Vec<Article>, Self::Error>>;

    /// The variants of the articles the identifiers name as they are now, in no order that is
    /// promised, all in one read through the stores, as `find_articles_kept_from_deletion` reads
    /// the articles; none for an article without variants or an identifier no article has.
    fn find_variants_of_articles_kept_from_deletion(
        &mut self,
        ids: &[ArticleId],
    ) -> impl Future<Output = Result<Vec<Variant>, Self::Error>>;

    /// Whether the offer is one of the article, the offer kept from deletion until the unit ends,
    /// so that what the other context pins on it never lacks it.
    fn is_offer_of_article_kept_from_deletion(
        &mut self,
        article_id: ArticleId,
        offer_id: OfferId,
    ) -> impl Future<Output = Result<bool, Self::Error>>;

    /// Whether the variant is one of the article, the variant kept from deletion until the unit
    /// ends, so that what the other context asks for of it never lacks it.
    fn is_variant_of_article_kept_from_deletion(
        &mut self,
        article_id: ArticleId,
        variant_id: VariantId,
    ) -> impl Future<Output = Result<bool, Self::Error>>;
}

/// One thing that uses an article, by its identifier, so that a screen names it its own way, and
/// by the name a person knows it by, which a message says.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ArticleUse {
    /// An offer of the article, named after its supplier and its pack.
    Offer { id: OfferId, name: String },
    /// A recipe the article is a component of.
    Recipe { id: RecipeId, name: String },
}

impl ArticleUse {
    /// The name a person knows the use by.
    pub fn name(&self) -> &str {
        match self {
            Self::Offer { name, .. } | Self::Recipe { name, .. } => name,
        }
    }

    /// The use as a message names it: `the recipe "Scone exemple"`.
    pub(crate) fn said(&self) -> String {
        let kind = match self {
            Self::Offer { .. } => "offer",
            Self::Recipe { .. } => "recipe",
        };
        format!("the {kind} \"{}\"", self.name())
    }
}

impl ArticleUse {
    /// The identifier of what uses the article, as it is written.
    fn said_id(&self) -> String {
        match self {
            Self::Offer { id, .. } => id.to_string(),
            Self::Recipe { id, .. } => id.to_string(),
        }
    }
}

/// Uses in the order of their names, then of their identifiers as they are written, so that two
/// offers said alike never swap; texts compared by UTF-16 code unit (`compare_texts`), as the
/// TypeScript does.
pub fn in_the_order_of_their_names(mut uses: Vec<ArticleUse>) -> Vec<ArticleUse> {
    uses.sort_by(|first, second| {
        let by_id = || compare_texts(&first.said_id(), &second.said_id());
        Ordering::from(compare_texts(first.name(), second.name())).then_with(|| by_id().into())
    });
    uses
}

/// What tells what uses an article, asked before the article is deleted and before it becomes
/// packaging. It reads through the stores `S` of the write unit, under the lock the unit holds on
/// the article. A port beside the stores, not one of them: the app crate implements it on a type of
/// its own for the stores of the database, composing the offers of Purchasing and, once Recipes is
/// ported, its recipes. Where an article is used is shown through `ArticleUsesReading`.
pub trait ArticleUses<S> {
    type Error;

    /// Everything that uses the article: none when nothing does.
    fn uses_of(
        &self,
        stores: &mut S,
        article_id: ArticleId,
    ) -> impl Future<Output = Result<Vec<ArticleUse>, Self::Error>>;

    /// What uses the article as an ingredient, where packaging has no place: none when nothing
    /// does. An offer never does: packaging is bought too.
    fn uses_as_an_ingredient(
        &self,
        stores: &mut S,
        article_id: ArticleId,
    ) -> impl Future<Output = Result<Vec<ArticleUse>, Self::Error>>;

    /// What is costed at the offer, asked before the offer is deleted: the recipes one of whose
    /// ingredients is pinned on it, none when nothing is.
    fn uses_of_offer(
        &self,
        stores: &mut S,
        offer_id: OfferId,
    ) -> impl Future<Output = Result<Vec<ArticleUse>, Self::Error>>;

    /// What asks for the variant, asked before the variant is deleted: the recipes one of whose
    /// ingredients asks for it, none when nothing does.
    fn uses_of_variant(
        &self,
        stores: &mut S,
        variant_id: VariantId,
    ) -> impl Future<Output = Result<Vec<ArticleUse>, Self::Error>>;
}

/// Where an article is used, as its deletion names it, read outside any write unit: the article
/// and what uses it read at one time, so that an article deleted in between is answered as unknown,
/// never as used by nothing. The counterpart of `ArticleUses` outside a unit, which the app crate
/// composes as it composes that port.
pub trait ArticleUsesReading {
    type Error;

    /// Everything that uses the article that has the identifier, as `ArticleUses::uses_of` tells
    /// it: none when nothing does. None when no article has the identifier.
    fn uses_of_article(
        &self,
        id: ArticleId,
    ) -> impl Future<Output = Result<Option<Vec<ArticleUse>>, Self::Error>>;
}
