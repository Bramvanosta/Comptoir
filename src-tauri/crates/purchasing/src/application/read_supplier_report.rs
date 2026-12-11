use std::cmp::Ordering;
use std::collections::HashMap;

use comptoir_kernel::{CalendarDay, Name, StationTime, compare_texts, in_french_order};

use super::article_ports::ArticleReading;
use super::offer_ports::{OfferOfArticle, OfferReading};
use super::purchase_price_ports::EveryPurchasePrice;
use super::read_unit_prices::as_the_variant_of;
use super::supplier_ports::SupplierReading;
use crate::domain::article::{Article, ArticleId};
use crate::domain::offer::{Offer, OfferId};
use crate::domain::offer_price::{ArticleUnitPrice, unit_price_of};
use crate::domain::price_change::{PriceChange, price_change_since, report_day_by_default};
use crate::domain::purchase_price::PurchasePrice;
use crate::domain::variant::Variant;

/// What the supplier report reads, outside any unit: the suppliers, the articles, the offers, every
/// price, and the time at the station, which today is read from.
pub struct SupplierReportPorts<'a, S, A, O, P> {
    pub suppliers: &'a S,
    pub articles: &'a A,
    pub offers: &'a O,
    pub prices: &'a P,
    pub station_time: &'a dyn StationTime,
}

/// An offer whose price changed since the day of the report, with its article as the list of the
/// articles names it, the name of its supplier, the change, and the unit price of its article at
/// the price before and at its current price, as the offer converts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedPrice {
    pub offer: Offer,
    pub article: Article,
    pub supplier_name: Name,
    pub change: PriceChange,
    /// What the article costs per unit at the price before, from this offer.
    pub unit_price_before: ArticleUnitPrice,
    /// What the article costs per unit at the current price, from this offer.
    pub current_unit_price: ArticleUnitPrice,
}

/// The supplier report read since a day, on today at the venue: the offers whose price changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupplierReport {
    /// The day the report is read since.
    pub since: CalendarDay,
    /// Today at the venue, the day the current prices are read on.
    pub today: CalendarDay,
    /// The offers whose price changed since the day, the largest rise first (`by_largest_change`).
    pub changed_prices: Vec<ChangedPrice>,
}

/// What the report and the purchases of one supplier are read from: the articles, every offer with
/// the name of its supplier and its current price, every variant, and the prices of each offer.
struct Purchases {
    articles: HashMap<ArticleId, Article>,
    offers: Vec<OfferOfArticle>,
    variants: Vec<Variant>,
    prices: HashMap<OfferId, Vec<PurchasePrice>>,
}

impl Purchases {
    /// The articles, every offer, every variant and every price: four reads whatever their number.
    /// The reads are not one unit: an offer whose article was created since is left out, and shown
    /// at the next read.
    async fn read<A, O, P>(
        articles: &A,
        offers: &O,
        prices: &P,
        today: &CalendarDay,
    ) -> Result<Self, A::Error>
    where
        A: ArticleReading,
        O: OfferReading<Error = A::Error>,
        P: EveryPurchasePrice<Error = A::Error>,
    {
        let listed = articles.list_articles().await?;
        let every_offer = offers.every_offer(today).await?;
        let variants = offers.every_variant().await?;
        let every_price = prices.every_purchase_price().await?;
        let articles: HashMap<ArticleId, Article> = listed
            .into_iter()
            .map(|article| (article.id(), article))
            .collect();
        let mut prices: HashMap<OfferId, Vec<PurchasePrice>> = HashMap::new();
        for price in every_price {
            prices.entry(price.offer_id()).or_default().push(price);
        }
        Ok(Self {
            offers: every_offer
                .into_iter()
                .filter(|one| articles.contains_key(&one.offer.article_id()))
                .collect(),
            articles,
            variants,
            prices,
        })
    }

    /// The article of an offer read: every offer kept has its article among them.
    fn article_of(&self, offer: &Offer) -> &Article {
        self.articles
            .get(&offer.article_id())
            .expect("an offer read is kept with its article")
    }

    /// The prices of an offer, none for an offer without a price.
    fn prices_of(&self, offer: &Offer) -> &[PurchasePrice] {
        self.prices.get(&offer.id()).map_or(&[], Vec::as_slice)
    }

    /// What the article of an offer costs per unit from it at a price, as the offer converts.
    fn unit_price_at(&self, offer: &Offer, price: &PurchasePrice) -> ArticleUnitPrice {
        let article = as_the_variant_of(self.article_of(offer), offer, &self.variants);
        unit_price_of(&article, Some(offer), Some(price))
    }

    /// The change of the price of an offer since the day, up to today.
    fn change_of(
        &self,
        offer: &Offer,
        since: &CalendarDay,
        today: &CalendarDay,
    ) -> Option<PriceChange> {
        price_change_since(self.prices_of(offer), since, today)
    }

    /// Every offer whose price changed since the day, the largest rise first.
    fn changed_prices(&self, since: &CalendarDay, today: &CalendarDay) -> Vec<ChangedPrice> {
        let mut changed: Vec<ChangedPrice> = self
            .offers
            .iter()
            .filter_map(|one| {
                let change = self.change_of(&one.offer, since, today)?;
                Some(ChangedPrice {
                    unit_price_before: self.unit_price_at(&one.offer, &change.before),
                    current_unit_price: self.unit_price_at(&one.offer, &change.current),
                    offer: one.offer.clone(),
                    article: self.article_of(&one.offer).clone(),
                    supplier_name: one.supplier_name.clone(),
                    change,
                })
            })
            .collect();
        changed.sort_by(by_largest_change);
        changed
    }
}

/// The order of the prices changed: the largest change over the price before first, a rise from a
/// price of zero before any other, a fall after every rise; then the name of the article in the
/// order of French, then the identifier of the offer as it is written, so that two never swap.
fn by_largest_change(first: &ChangedPrice, second: &ChangedPrice) -> Ordering {
    let by_change = match (&first.change.relative, &second.change.relative) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Less,
        (Some(_), None) => Ordering::Greater,
        (Some(one), Some(other)) => other.compare(one).into(),
    };
    let by_article =
        || in_french_order(first.article.name().value(), second.article.name().value()).into();
    let by_id = || {
        compare_texts(
            &first.offer.id().to_string(),
            &second.offer.id().to_string(),
        )
        .into()
    };
    by_change.then_with(by_article).then_with(by_id)
}

/// The supplier report since a day, by default the first day of the month two months before
/// today's (`report_day_by_default`), on today at the venue: the change of each offer's price, from
/// the price that counted on that day, or its first price after it when it had none then, to its
/// current price, an offer whose price did not move having none; a price dated after today waits.
/// Five reads whatever the number of suppliers, articles, offers and prices.
pub async fn read_supplier_report<S, A, O, P>(
    ports: SupplierReportPorts<'_, S, A, O, P>,
    since: Option<CalendarDay>,
) -> Result<SupplierReport, S::Error>
where
    S: SupplierReading,
    A: ArticleReading<Error = S::Error>,
    O: OfferReading<Error = S::Error>,
    P: EveryPurchasePrice<Error = S::Error>,
{
    let today = ports.station_time.today();
    let since = since.unwrap_or_else(|| report_day_by_default(&today));
    let purchases = Purchases::read(ports.articles, ports.offers, ports.prices, &today).await?;
    Ok(SupplierReport {
        changed_prices: purchases.changed_prices(&since, &today),
        since,
        today,
    })
}
