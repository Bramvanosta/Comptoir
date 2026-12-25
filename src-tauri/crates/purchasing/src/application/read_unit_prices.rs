use std::collections::HashMap;

use comptoir_kernel::{CalendarDay, Name, Refusal, StationTime, holds_the_search, in_french_order};

use super::article_ports::ArticleReading;
use super::article_writes::unknown_article_message;
use super::offer_ports::{OfferOfArticle, OfferReading, PreferredOfferOfArticle};
use super::read_articles::list_articles;
use crate::domain::article::{Article, ArticleId, ArticleType};
use crate::domain::offer::{Offer, OfferId, OfferVariant};
use crate::domain::offer_price::{ArticleUnitPrice, unit_price_of};
use crate::domain::variant::{Variant, VariantId};

/// Why reading the unit price of an article is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReadUnitPriceOutcome {
    /// `unknown_article`: no article has the identifier.
    UnknownArticle,
}

/// What the unit prices of the articles are read through, outside any unit: the articles, the
/// offers, and the time at the station, which today is read from.
pub struct ReadUnitPricePorts<'a, R, O> {
    pub articles: &'a R,
    pub offers: &'a O,
    pub station_time: &'a dyn StationTime,
}

/// The unit price of an article: the one of its preferred offer at the current price of that
/// offer today at the venue, whatever its other offers cost; a price dated after today waits. The
/// offers are read once, each with its current price.
pub async fn read_unit_price_of_article<R, O>(
    ports: ReadUnitPricePorts<'_, R, O>,
    article_id: ArticleId,
) -> Result<Result<ArticleUnitPrice, Refusal<ReadUnitPriceOutcome>>, R::Error>
where
    R: ArticleReading,
    O: OfferReading<Error = R::Error>,
{
    let Some(article) = ports.articles.find_article(article_id).await? else {
        return Ok(Err(Refusal {
            outcome: ReadUnitPriceOutcome::UnknownArticle,
            message: unknown_article_message(article_id),
        }));
    };
    let today = ports.station_time.today();
    let offers = ports.offers.offers_of_article(article_id, &today).await?;
    let preferred = offers.into_iter().find(|one| one.offer.is_preferred());
    let variants = match preferred.as_ref().and_then(|one| one.offer.variant_id()) {
        Some(_) => ports.offers.variants_of_article(article_id).await?,
        None => Vec::new(),
    };
    let article = preferred.as_ref().map_or_else(
        || article.clone(),
        |one| as_the_variant_of(&article, &one.offer, &variants),
    );
    Ok(Ok(unit_price_of(
        &article,
        preferred.as_ref().map(|one| &one.offer),
        preferred
            .as_ref()
            .and_then(|one| one.current_price.as_ref()),
    )))
}

/// The article as an offer converts: as the variant of the offer when it has one
/// (`Article::as_its_variant`), as itself otherwise.
pub fn as_the_variant_of(article: &Article, offer: &Offer, variants: &[Variant]) -> Article {
    let variant = offer
        .variant_id()
        .and_then(|id| variants.iter().find(|variant| variant.id() == id));
    variant.map_or_else(
        || article.clone(),
        |variant| article.as_its_variant(variant),
    )
}

/// The preferred offer of an article as the list of the articles shows it: with the name of its
/// supplier, and the name of its variant when it has one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreferredOffer {
    pub offer: Offer,
    pub supplier_name: Name,
    /// The name of the variant of the offer, the variant for the article; none without variants.
    pub variant_name: Option<Name>,
}

/// An article as the list of the articles shows it: how many offers it has, its preferred one and
/// its unit price.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticleWithItsUnitPrice {
    pub article: Article,
    /// How many offers the article has.
    pub offer_count: usize,
    /// How many variants the article has: none for an article without variants.
    pub variant_count: usize,
    /// The preferred offer of the article with the name of its supplier; none without an offer.
    pub preferred_offer: Option<PreferredOffer>,
    pub unit_price: ArticleUnitPrice,
}

/// Every article, sorted by its name whatever the case of its letters, each with the number of its
/// offers, its preferred offer and its unit price today at the venue, as
/// `read_unit_price_of_article` gives it: two reads whatever the number of articles, the articles
/// then the preferred offers. The two are not one unit: an offer added between them to an article
/// read without one is shown at the next read.
pub async fn list_articles_with_their_unit_prices<R, O>(
    ports: ReadUnitPricePorts<'_, R, O>,
) -> Result<Vec<ArticleWithItsUnitPrice>, R::Error>
where
    R: ArticleReading,
    O: OfferReading<Error = R::Error>,
{
    let articles = list_articles(ports.articles).await?;
    let today = ports.station_time.today();
    let preferred_offers = ports.offers.preferred_offers(&today).await?;
    let variants = ports.offers.every_variant().await?;
    let mut variant_count: HashMap<ArticleId, usize> = HashMap::new();
    for variant in &variants {
        *variant_count.entry(variant.article_id()).or_insert(0) += 1;
    }
    let mut preferred_of_article: HashMap<ArticleId, PreferredOfferOfArticle> = preferred_offers
        .into_iter()
        .map(|one| (one.preferred.offer.article_id(), one))
        .collect();
    let listed = articles.into_iter().map(|article| {
        let Some(PreferredOfferOfArticle {
            preferred:
                OfferOfArticle {
                    offer,
                    supplier_name,
                    current_price,
                },
            offer_count,
        }) = preferred_of_article.remove(&article.id())
        else {
            return ArticleWithItsUnitPrice {
                unit_price: unit_price_of(&article, None, None),
                variant_count: variant_count.get(&article.id()).copied().unwrap_or(0),
                article,
                offer_count: 0,
                preferred_offer: None,
            };
        };
        let as_its_variant = as_the_variant_of(&article, &offer, &variants);
        let variant_name = offer.variant_id().and_then(|id| {
            let variant = variants.iter().find(|variant| variant.id() == id);
            variant.map(|variant| variant.name().clone())
        });
        ArticleWithItsUnitPrice {
            unit_price: unit_price_of(&as_its_variant, Some(&offer), current_price.as_ref()),
            variant_count: variant_count.get(&article.id()).copied().unwrap_or(0),
            article,
            offer_count,
            preferred_offer: Some(PreferredOffer {
                offer,
                supplier_name,
                variant_name,
            }),
        }
    });
    Ok(listed.collect())
}

/// The unit price of an offer for its article, as an ingredient pinned on that offer is costed at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferWithItsUnitPrice {
    pub offer_id: OfferId,
    pub article_id: ArticleId,
    /// The variant of the offer, and whether it is the preferred offer of that variant; none for
    /// an article without variants.
    pub variant: Option<OfferVariant>,
    pub unit_price: ArticleUnitPrice,
}

/// A variant of an article with the unit price of its preferred offer, as an ingredient that asks
/// for the variant is costed at, and the conversions an offer of it converts with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VariantWithItsUnitPrice {
    pub variant: Variant,
    /// The unit price at the preferred offer of the variant; `no_offer` for a variant without
    /// offer.
    pub unit_price: ArticleUnitPrice,
    /// The article as an offer of the variant converts (`Article::as_its_variant`).
    pub as_its_variant: Article,
}

/// Every offer of the articles given, as `list_articles_with_their_unit_prices` read them, with
/// its unit price today at the venue, as `read_unit_price_of_article` gives it for a preferred
/// offer, whether the offer is preferred or not: one read whatever the number of offers. The reads
/// are not one unit: an offer of an article added since is left out, and shown at the next read.
pub async fn list_offers_with_their_unit_prices<R, O>(
    ports: ReadUnitPricePorts<'_, R, O>,
    articles: &[ArticleWithItsUnitPrice],
) -> Result<Vec<OfferWithItsUnitPrice>, R::Error>
where
    R: ArticleReading,
    O: OfferReading<Error = R::Error>,
{
    let articles: HashMap<ArticleId, &Article> = articles
        .iter()
        .map(|listed| (listed.article.id(), &listed.article))
        .collect();
    let today = ports.station_time.today();
    let offers = ports.offers.every_offer(&today).await?;
    let variants = ports.offers.every_variant().await?;
    Ok(offers
        .into_iter()
        .filter_map(|one| {
            let article = *articles.get(&one.offer.article_id())?;
            let as_its_variant = as_the_variant_of(article, &one.offer, &variants);
            Some(OfferWithItsUnitPrice {
                offer_id: one.offer.id(),
                article_id: article.id(),
                variant: one.offer.variant(),
                unit_price: unit_price_of(
                    &as_its_variant,
                    Some(&one.offer),
                    one.current_price.as_ref(),
                ),
            })
        })
        .collect())
}

/// Every variant of the articles given, as `list_articles_with_their_unit_prices` read them, with
/// the unit price of its preferred offer among the offers given, as
/// `list_offers_with_their_unit_prices` read them: one read whatever the number of variants. A
/// variant without offer has no unit price (`no_offer`), never another variant's.
pub async fn list_variants_with_their_unit_prices<R, O>(
    ports: ReadUnitPricePorts<'_, R, O>,
    articles: &[ArticleWithItsUnitPrice],
    offers: &[OfferWithItsUnitPrice],
) -> Result<Vec<VariantWithItsUnitPrice>, R::Error>
where
    R: ArticleReading,
    O: OfferReading<Error = R::Error>,
{
    let articles: HashMap<ArticleId, &Article> = articles
        .iter()
        .map(|listed| (listed.article.id(), &listed.article))
        .collect();
    let preferred: HashMap<VariantId, &OfferWithItsUnitPrice> = offers
        .iter()
        .filter_map(|offer| {
            let variant = offer.variant.filter(|variant| variant.is_preferred)?;
            Some((variant.id, offer))
        })
        .collect();
    let variants = ports.offers.every_variant().await?;
    Ok(variants
        .into_iter()
        .filter_map(|variant| {
            let article = *articles.get(&variant.article_id())?;
            Some(VariantWithItsUnitPrice {
                unit_price: preferred.get(&variant.id()).map_or(
                    Err(crate::domain::offer_price::NoUnitPriceReason::NoOffer),
                    |offer| offer.unit_price.clone(),
                ),
                as_its_variant: article.as_its_variant(&variant),
                variant,
            })
        })
        .collect())
}

/// What the list of the articles keeps: the articles whose name holds a text, whatever its
/// accents, its ligatures and the case of its letters, an empty text keeping every name; of one
/// type, or of every type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticlesKept {
    pub search: String,
    /// The type kept; none keeps every type.
    pub article_type: Option<ArticleType>,
}

impl ArticlesKept {
    /// Whether the list keeps the article.
    fn keeps(&self, article: &Article) -> bool {
        self.article_type
            .is_none_or(|article_type| article.article_type() == article_type)
            && holds_the_search(article.name().value(), &self.search)
    }
}

/// The list of the articles as a person reads it: the articles it keeps, in its order, and how
/// many articles there are, how many of them have no unit price and how many are to complete,
/// whatever it keeps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListOfArticles {
    pub kept: Vec<ArticleWithItsUnitPrice>,
    pub count: usize,
    pub count_without_price: usize,
    /// The articles whose allergens or values are not typed (AL, choice 8).
    pub count_to_complete: usize,
    /// The day of the price behind the unit price of every article that has one, kept or not, in
    /// no order that is promised.
    pub priced_on: Vec<CalendarDay>,
}

/// The articles the list keeps, each as `list_articles_with_their_unit_prices` gives it, in the
/// order the list shows them: those without a unit price first, then each group in the order of
/// French, two names that French orders alike in the order of `list_articles`. The counts are of
/// every article, kept or not.
pub async fn list_the_articles_kept<R, O>(
    ports: ReadUnitPricePorts<'_, R, O>,
    kept: &ArticlesKept,
) -> Result<ListOfArticles, R::Error>
where
    R: ArticleReading,
    O: OfferReading<Error = R::Error>,
{
    let listed = list_articles_with_their_unit_prices(ports).await?;
    let count = listed.len();
    let count_without_price = listed.iter().filter(|one| one.unit_price.is_err()).count();
    let count_to_complete = listed
        .iter()
        .filter(|one| one.article.is_to_complete())
        .count();
    let priced_on = listed
        .iter()
        .filter_map(|one| one.unit_price.as_ref().ok())
        .map(|priced| *priced.price.date())
        .collect();
    let mut shown: Vec<ArticleWithItsUnitPrice> = listed
        .into_iter()
        .filter(|one| kept.keeps(&one.article))
        .collect();
    shown.sort_by(|first, second| {
        first
            .unit_price
            .is_ok()
            .cmp(&second.unit_price.is_ok())
            .then_with(|| {
                in_french_order(first.article.name().value(), second.article.name().value()).into()
            })
    });
    Ok(ListOfArticles {
        kept: shown,
        count,
        count_without_price,
        count_to_complete,
        priced_on,
    })
}
