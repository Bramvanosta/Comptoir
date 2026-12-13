use comptoir_kernel::{Name, Refusal, StationTime};

use super::article_ports::ArticleReading;
use super::article_writes::unknown_article_message;
use super::offer_ports::{OfferOfArticle, OfferReading, in_the_order_shown};
use super::read_unit_prices::as_the_variant_of;
use crate::domain::article::ArticleId;
use crate::domain::offer::Offer;
use crate::domain::offer_comparison::can_be_compared;
use crate::domain::offer_price::{ArticleUnitPrice, unit_price_of};
use crate::domain::purchase_price::PurchasePrice;
use crate::domain::variant::{Variant, in_the_order_shown as variants_in_the_order_shown};

/// Why listing the offers of an article is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ListOffersOutcome {
    /// `unknown_article`: no article has the identifier.
    UnknownArticle,
}

/// What the list of the offers of an article reads, outside any unit: the articles, the offers,
/// and the time at the station, which today is read from.
pub struct ListOffersOfArticlePorts<'a, R, O> {
    pub articles: &'a R,
    pub offers: &'a O,
    pub station_time: &'a dyn StationTime,
}

/// An offer of an article as its list gives it: with the name of its supplier, its current price
/// and its own unit price today at the venue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedOffer {
    pub offer: Offer,
    pub supplier_name: Name,
    /// The price of the offer with the latest date up to today at the venue; none without a price,
    /// or with prices dated after today alone.
    pub current_price: Option<PurchasePrice>,
    /// The unit price of the article from this offer, as `unit_price_of` gives it: the one of the
    /// preferred offer is the unit price of the article.
    pub unit_price: ArticleUnitPrice,
}

/// A variant of an article as the page of its article shows it: how many offers it has, whether it
/// is the variant for the article, and the unit price of its preferred offer, none without offer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedVariant {
    pub variant: Variant,
    pub offer_count: usize,
    /// Whether its preferred offer is the preferred offer of the article.
    pub is_for_the_article: bool,
    /// The unit price of the article at the preferred offer of the variant; none without offer.
    pub unit_price: Option<ArticleUnitPrice>,
}

/// The offers of an article and its variants, as the page of the article shows them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OffersAndVariants {
    /// The offers in the order they are shown (`in_the_order_shown`).
    pub offers: Vec<ListedOffer>,
    /// The variants in the order they are shown: the variant for the article first, then by
    /// name in the order of French; none for an article without variants.
    pub variants: Vec<ListedVariant>,
    /// Whether its offers can be compared: the comparison of its offers opens on two offers or
    /// more, of one variant or of an article without variants (`can_be_compared`).
    pub can_be_compared: bool,
}

/// The offers of an article, each with the name of its supplier, its current price today at the
/// venue and the unit price it gives the article, in the order they are shown
/// (`in_the_order_shown`): three reads whatever the number of offers, the article, its offers then
/// its variants.
pub async fn list_offers_of_article<R, O>(
    ports: ListOffersOfArticlePorts<'_, R, O>,
    article_id: ArticleId,
) -> Result<Result<Vec<ListedOffer>, Refusal<ListOffersOutcome>>, R::Error>
where
    R: ArticleReading,
    O: OfferReading<Error = R::Error>,
{
    let listed = list_offers_and_variants_of_article(ports, article_id).await?;
    Ok(listed.map(|listed| listed.offers))
}

/// The offers of an article as `list_offers_of_article` gives them, an offer of a variant
/// converting as its variant (`Article::as_its_variant`), and its variants, each with how many
/// offers it has, whether it is the variant for the article and the unit price of its preferred
/// offer.
pub async fn list_offers_and_variants_of_article<R, O>(
    ports: ListOffersOfArticlePorts<'_, R, O>,
    article_id: ArticleId,
) -> Result<Result<OffersAndVariants, Refusal<ListOffersOutcome>>, R::Error>
where
    R: ArticleReading,
    O: OfferReading<Error = R::Error>,
{
    let Some(article) = ports.articles.find_article(article_id).await? else {
        return Ok(Err(Refusal {
            outcome: ListOffersOutcome::UnknownArticle,
            message: unknown_article_message(article_id),
        }));
    };
    let today = ports.station_time.today();
    let offers = ports.offers.offers_of_article(article_id, &today).await?;
    let variants = ports.offers.variants_of_article(article_id).await?;
    let offers: Vec<ListedOffer> = in_the_order_shown(offers)
        .into_iter()
        .map(
            |OfferOfArticle {
                 offer,
                 supplier_name,
                 current_price,
             }| ListedOffer {
                unit_price: unit_price_of(
                    &as_the_variant_of(&article, &offer, &variants),
                    Some(&offer),
                    current_price.as_ref(),
                ),
                offer,
                supplier_name,
                current_price,
            },
        )
        .collect();
    let for_the_article = offers
        .iter()
        .find(|listed| listed.offer.is_preferred())
        .and_then(|listed| listed.offer.variant_id());
    let variants = variants_in_the_order_shown(variants, for_the_article)
        .into_iter()
        .map(|variant| {
            let of_the_variant = || {
                offers
                    .iter()
                    .filter(|listed| listed.offer.variant_id() == Some(variant.id()))
            };
            ListedVariant {
                offer_count: of_the_variant().count(),
                is_for_the_article: for_the_article == Some(variant.id()),
                unit_price: of_the_variant()
                    .find(|listed| listed.offer.is_preferred_in_variant())
                    .map(|listed| listed.unit_price.clone()),
                variant,
            }
        })
        .collect();
    let can_be_compared = can_be_compared(
        &offers
            .iter()
            .map(|listed| &listed.offer)
            .collect::<Vec<_>>(),
    );
    Ok(Ok(OffersAndVariants {
        offers,
        variants,
        can_be_compared,
    }))
}
