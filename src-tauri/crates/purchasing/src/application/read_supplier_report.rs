use std::cmp::Ordering;
use std::collections::HashMap;

use comptoir_kernel::{
    Amount, CalendarDay, Name, Refusal, Sign, StationTime, compare_texts, in_french_order,
};

use super::article_ports::ArticleReading;
use super::offer_ports::{OfferOfArticle, OfferReading, in_the_order_shown};
use super::purchase_price_ports::EveryPurchasePrice;
use super::read_unit_prices::as_the_variant_of;
use super::supplier_ports::SupplierReading;
use super::supplier_writes::unknown_supplier_message;
use crate::domain::article::{Article, ArticleId};
use crate::domain::offer::{Offer, OfferId};
use crate::domain::offer_comparison::{OfferPricedPerUnit, is_cheaper_than_the_preferred};
use crate::domain::offer_price::{ArticlePriced, ArticleUnitPrice, unit_price_of};
use crate::domain::price_change::{
    PriceChange, price_change_since, prices_since, report_day_by_default,
};
use crate::domain::purchase_price::PurchasePrice;
use crate::domain::supplier::{Supplier, SupplierId};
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

/// What is bought from one supplier: how many of its offers are the preferred offer of their
/// article and how many are not, how many of them changed price since the day of the report, and
/// the day of its latest price up to today.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoughtFromSupplier {
    pub supplier: Supplier,
    pub preferred_offer_count: usize,
    pub other_offer_count: usize,
    /// How many of its offers changed price since the day, preferred or not.
    pub changed_price_count: usize,
    /// The latest day a current price of its offers counts from: none for a supplier without a
    /// price up to today.
    pub latest_price_on: Option<CalendarDay>,
}

/// An article another offer of which, of the same variant, costs less per unit today than its
/// preferred offer: the cheapest of them, and how much less it costs per unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheaperElsewhere {
    pub article: Article,
    /// The preferred offer of the article, with the name of its supplier and its current price.
    pub preferred: OfferOfArticle,
    /// The unit price of the article, at its preferred offer.
    pub preferred_unit_price: ArticlePriced,
    /// The offer that costs the least per unit, with the name of its supplier and its current
    /// price.
    pub cheapest: OfferOfArticle,
    /// What the article costs per unit from the cheapest offer.
    pub cheapest_unit_price: ArticlePriced,
    /// The unit price at the preferred offer less the one at the cheapest, exact, above zero.
    pub difference: Amount,
}

/// The supplier report read since a day, on today at the venue: the offers whose price changed,
/// what is bought from each supplier and the articles cheaper elsewhere.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupplierReport {
    /// The day the report is read since.
    pub since: CalendarDay,
    /// Today at the venue, the day the current prices are read on.
    pub today: CalendarDay,
    /// The offers whose price changed since the day, the largest rise first (`by_largest_change`).
    pub changed_prices: Vec<ChangedPrice>,
    /// What is bought from each supplier, every supplier, in the order of French of their names.
    pub suppliers: Vec<BoughtFromSupplier>,
    /// The articles cheaper elsewhere, in the order of French of their names.
    pub cheaper_elsewhere: Vec<CheaperElsewhere>,
}

/// A price of an offer since the day, with what the article costs per unit from the offer at it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriceSince {
    pub price: PurchasePrice,
    pub unit_price: ArticleUnitPrice,
}

/// An offer of one supplier as its purchases show it: its article, how many offers the article
/// has, its current price and what the article costs per unit from it, its change since the day,
/// and its prices since the day, as its curve draws them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferBought {
    pub offer: Offer,
    pub article: Article,
    /// How many offers the article has, from every supplier, this one included.
    pub article_offer_count: usize,
    /// The current price of the offer: none without a price up to today.
    pub current_price: Option<PurchasePrice>,
    /// What the article costs per unit from the offer at its current price.
    pub unit_price: ArticleUnitPrice,
    /// The change of its price since the day: none for a price that did not move.
    pub change: Option<PriceChange>,
    /// The price that counted on the day, then every price after it up to today, from the
    /// earliest (`prices_since`).
    pub prices_since: Vec<PriceSince>,
}

/// The purchases of one supplier since a day, on today at the venue: its offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurchasesOfSupplier {
    pub supplier: Supplier,
    /// The day the purchases are read since.
    pub since: CalendarDay,
    /// Today at the venue, the day the current prices are read on.
    pub today: CalendarDay,
    /// Its offers in the order of French of the names of their articles, then by their pack as it
    /// is said, then by their identifier as it is written.
    pub offers: Vec<OfferBought>,
}

/// Why reading the supplier report is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReadSupplierReportOutcome {
    /// `report_day_after_today`: the day asked is after today at the venue.
    ReportDayAfterToday,
}

/// Why reading the purchases of a supplier is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReadPurchasesOfSupplierOutcome {
    /// `unknown_supplier`: no supplier has the identifier.
    UnknownSupplier,
    /// `report_day_after_today`: the day asked is after today at the venue.
    ReportDayAfterToday,
}

/// The day the report is read since, the one asked or by default the one of
/// `report_day_by_default`, or the message of the refusal of a day after today: no price after
/// today counts yet, so none could have changed since.
fn report_day(since: Option<CalendarDay>, today: &CalendarDay) -> Result<CalendarDay, String> {
    let Some(since) = since else {
        return Ok(report_day_by_default(today));
    };
    if since.compare(today) == Sign::Positive {
        return Err(format!(
            "the report is read since {today} at the latest, today at the venue: no price after it counts yet"
        ));
    }
    Ok(since)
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

    /// What the article of an offer costs per unit from it at its current price, as it converts.
    fn current_unit_price_of(&self, one: &OfferOfArticle) -> ArticleUnitPrice {
        let article = as_the_variant_of(self.article_of(&one.offer), &one.offer, &self.variants);
        unit_price_of(&article, Some(&one.offer), one.current_price.as_ref())
    }

    /// What is bought from each supplier, in the order of French of their names.
    fn bought_from_each(
        &self,
        suppliers: Vec<Supplier>,
        since: &CalendarDay,
        today: &CalendarDay,
    ) -> Vec<BoughtFromSupplier> {
        let mut bought: Vec<BoughtFromSupplier> = suppliers
            .into_iter()
            .map(|supplier| BoughtFromSupplier {
                supplier,
                preferred_offer_count: 0,
                other_offer_count: 0,
                changed_price_count: 0,
                latest_price_on: None,
            })
            .collect();
        let at: HashMap<SupplierId, usize> = bought
            .iter()
            .enumerate()
            .map(|(at, one)| (one.supplier.id(), at))
            .collect();
        for one in &self.offers {
            // An offer of a supplier created since the suppliers were read waits for the next read.
            let Some(&at) = at.get(&one.offer.supplier_id()) else {
                continue;
            };
            let from = &mut bought[at];
            if one.offer.is_preferred() {
                from.preferred_offer_count += 1;
            } else {
                from.other_offer_count += 1;
            }
            if self.change_of(&one.offer, since, today).is_some() {
                from.changed_price_count += 1;
            }
            let priced_on = one.current_price.as_ref().map(|price| *price.date());
            from.latest_price_on = [from.latest_price_on, priced_on]
                .into_iter()
                .flatten()
                .max_by(|first, second| first.compare(second).into());
        }
        bought.sort_by(|first, second| {
            in_french_order(
                first.supplier.name().value(),
                second.supplier.name().value(),
            )
            .into()
        });
        bought
    }

    /// The articles another offer of which, of the variant of their preferred offer and whose pack
    /// converts, costs less per unit today than the preferred offer, in the order of French of
    /// their names.
    fn cheaper_elsewhere(&self) -> Vec<CheaperElsewhere> {
        let mut of_article: HashMap<ArticleId, Vec<OfferOfArticle>> = HashMap::new();
        for one in &self.offers {
            of_article
                .entry(one.offer.article_id())
                .or_default()
                .push(one.clone());
        }
        let mut cheaper: Vec<CheaperElsewhere> = of_article
            .into_values()
            .filter_map(|offers| self.cheaper_than_the_preferred(offers))
            .collect();
        cheaper.sort_by(|first, second| {
            in_french_order(first.article.name().value(), second.article.name().value()).into()
        });
        cheaper
    }

    /// The cheapest offer of one article that costs less per unit than its preferred one, among
    /// the offers of that article, as the comparison of offers rules it
    /// (`is_cheaper_than_the_preferred`): of two that cost the same, the first in the order shown.
    fn cheaper_than_the_preferred(&self, offers: Vec<OfferOfArticle>) -> Option<CheaperElsewhere> {
        let offers = in_the_order_shown(offers);
        let (preferred, others) = offers.split_first()?;
        if !preferred.offer.is_preferred() {
            return None;
        }
        let preferred_unit_price = self.current_unit_price_of(preferred);
        let (cheapest, cheapest_unit_price) = others
            .iter()
            .map(|one| (one, self.current_unit_price_of(one)))
            .filter(|(one, unit_price)| {
                is_cheaper_than_the_preferred(
                    priced_per_unit(preferred, &preferred_unit_price),
                    priced_per_unit(one, unit_price),
                )
            })
            .filter_map(|(one, unit_price)| Some((one, unit_price.ok()?)))
            .min_by(|(_, one), (_, other)| one.amount.compare(&other.amount).into())?;
        let preferred_unit_price = preferred_unit_price.ok()?;
        Some(CheaperElsewhere {
            article: self.article_of(&preferred.offer).clone(),
            difference: preferred_unit_price
                .amount
                .minus(&cheapest_unit_price.amount),
            preferred: preferred.clone(),
            preferred_unit_price,
            cheapest: cheapest.clone(),
            cheapest_unit_price,
        })
    }

    /// The offers of one supplier as its purchases show them, in the order of French of the names
    /// of their articles, then by their pack as it is said, then by their identifier.
    fn bought_from_one(
        &self,
        supplier_id: SupplierId,
        since: &CalendarDay,
        today: &CalendarDay,
    ) -> Vec<OfferBought> {
        let mut offer_count: HashMap<ArticleId, usize> = HashMap::new();
        for one in &self.offers {
            *offer_count.entry(one.offer.article_id()).or_insert(0) += 1;
        }
        let mut bought: Vec<OfferBought> = self
            .offers
            .iter()
            .filter(|one| one.offer.supplier_id() == supplier_id)
            .map(|one| {
                let offer = &one.offer;
                let prices = prices_since(self.prices_of(offer), since, today);
                OfferBought {
                    article: self.article_of(offer).clone(),
                    article_offer_count: offer_count[&offer.article_id()],
                    unit_price: self.current_unit_price_of(one),
                    current_price: one.current_price.clone(),
                    change: self.change_of(offer, since, today),
                    prices_since: prices
                        .into_iter()
                        .map(|price| PriceSince {
                            unit_price: self.unit_price_at(offer, &price),
                            price,
                        })
                        .collect(),
                    offer: offer.clone(),
                }
            })
            .collect();
        bought.sort_by(|first, second| {
            let by_article =
                in_french_order(first.article.name().value(), second.article.name().value());
            let by_pack = || compare_texts(&first.offer.pack().said(), &second.offer.pack().said());
            let by_id = || {
                compare_texts(
                    &first.offer.id().to_string(),
                    &second.offer.id().to_string(),
                )
            };
            Ordering::from(by_article)
                .then_with(|| by_pack().into())
                .then_with(|| by_id().into())
        });
        bought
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

/// An offer read with what the article costs per unit from it, as the comparison of offers reads
/// it.
fn priced_per_unit<'a>(
    one: &'a OfferOfArticle,
    unit_price: &'a ArticleUnitPrice,
) -> OfferPricedPerUnit<'a> {
    OfferPricedPerUnit {
        offer: &one.offer,
        current_price: one.current_price.as_ref(),
        unit_price,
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
/// What is bought from each supplier, and the articles an offer of which, of the same variant and
/// whose pack converts, costs less per unit today than their preferred offer. Five reads whatever
/// the number of suppliers, articles, offers and prices; they are not one unit, and an offer of a
/// supplier created between them is shown at the next read. A day after today is refused
/// (`report_day_after_today`), before any read.
pub async fn read_supplier_report<S, A, O, P>(
    ports: SupplierReportPorts<'_, S, A, O, P>,
    since: Option<CalendarDay>,
) -> Result<Result<SupplierReport, Refusal<ReadSupplierReportOutcome>>, S::Error>
where
    S: SupplierReading,
    A: ArticleReading<Error = S::Error>,
    O: OfferReading<Error = S::Error>,
    P: EveryPurchasePrice<Error = S::Error>,
{
    let today = ports.station_time.today();
    let since = match report_day(since, &today) {
        Ok(since) => since,
        Err(message) => {
            return Ok(Err(Refusal {
                outcome: ReadSupplierReportOutcome::ReportDayAfterToday,
                message,
            }));
        }
    };
    let suppliers = ports.suppliers.list_suppliers().await?;
    let purchases = Purchases::read(ports.articles, ports.offers, ports.prices, &today).await?;
    Ok(Ok(SupplierReport {
        changed_prices: purchases.changed_prices(&since, &today),
        suppliers: purchases.bought_from_each(suppliers, &since, &today),
        cheaper_elsewhere: purchases.cheaper_elsewhere(),
        since,
        today,
    }))
}

/// The purchases of one supplier since a day, by default the one of the report
/// (`report_day_by_default`), on today at the venue: each of its offers with its current price, its
/// change since the day and its prices since the day, as `read_supplier_report` reads them. Five
/// reads whatever the number of offers and prices. A day after today is refused
/// (`report_day_after_today`) before any read, then an unknown supplier (`unknown_supplier`).
pub async fn read_purchases_of_supplier<S, A, O, P>(
    ports: SupplierReportPorts<'_, S, A, O, P>,
    supplier_id: SupplierId,
    since: Option<CalendarDay>,
) -> Result<Result<PurchasesOfSupplier, Refusal<ReadPurchasesOfSupplierOutcome>>, S::Error>
where
    S: SupplierReading,
    A: ArticleReading<Error = S::Error>,
    O: OfferReading<Error = S::Error>,
    P: EveryPurchasePrice<Error = S::Error>,
{
    let today = ports.station_time.today();
    let since = match report_day(since, &today) {
        Ok(since) => since,
        Err(message) => {
            return Ok(Err(Refusal {
                outcome: ReadPurchasesOfSupplierOutcome::ReportDayAfterToday,
                message,
            }));
        }
    };
    let Some(supplier) = ports.suppliers.find_supplier(supplier_id).await? else {
        return Ok(Err(Refusal {
            outcome: ReadPurchasesOfSupplierOutcome::UnknownSupplier,
            message: unknown_supplier_message(supplier_id),
        }));
    };
    let purchases = Purchases::read(ports.articles, ports.offers, ports.prices, &today).await?;
    Ok(Ok(PurchasesOfSupplier {
        offers: purchases.bought_from_one(supplier_id, &since, &today),
        supplier,
        since,
        today,
    }))
}
