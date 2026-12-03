use comptoir_kernel::{Name, Refusal, StationTime};

use super::article_ports::ArticleReading;
use super::article_writes::unknown_article_message;
use super::offer_ports::{OfferOfArticle, OfferReading, in_the_order_shown};
use crate::domain::article::ArticleId;
use crate::domain::offer::Offer;
use crate::domain::offer_price::{ArticleUnitPrice, unit_price_of};
use crate::domain::purchase_price::PurchasePrice;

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

/// The offers of an article, each with the name of its supplier, its current price today at the
/// venue and the unit price it gives the article, in the order they are shown
/// (`in_the_order_shown`): two reads whatever the number of offers, the article then its offers.
pub async fn list_offers_of_article<R, O>(
    ports: ListOffersOfArticlePorts<'_, R, O>,
    article_id: ArticleId,
) -> Result<Result<Vec<ListedOffer>, Refusal<ListOffersOutcome>>, R::Error>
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
    let listed = in_the_order_shown(offers).into_iter().map(
        |OfferOfArticle {
             offer,
             supplier_name,
             current_price,
         }| ListedOffer {
            unit_price: unit_price_of(&article, Some(&offer), current_price.as_ref()),
            offer,
            supplier_name,
            current_price,
        },
    );
    Ok(Ok(listed.collect()))
}
