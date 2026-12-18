use std::cmp::Ordering;
use std::collections::HashMap;

use comptoir_kernel::{
    Amount, CalendarDay, Ratio, Refusal, StationTime, compare_texts, in_french_order,
};

use super::article_ports::ArticleReading;
use super::invoice_ports::{InvoiceListing, VenueVat};
use super::offer_ports::OfferReading;
use super::read_spending::{
    PeriodRead, ReadSpendingRequest, SupplierSpending, invoice_amount, is_between, line_amount,
    spending_of_each,
};
use super::supplier_ports::SupplierReading;
use super::supplier_writes::unknown_supplier_message;
use crate::domain::article::{Article, ArticleId};
use crate::domain::invoice::{Invoice, InvoiceLine};
use crate::domain::invoice_line_link::InvoiceLineLink;
use crate::domain::invoice_line_price::{line_pack_for, line_packs_in_one};
use crate::domain::offer::{Offer, OfferId};
use crate::domain::pack::Pack;
use crate::domain::spending::{Month, SpendingPeriod};
use crate::domain::supplier::SupplierId;

/// How many articles bought most are named before the rest.
const ARTICLES_NAMED: usize = 3;

/// What the spending of one supplier reads, outside any unit: the suppliers, the invoices, the
/// articles and the offers, whether the venue is subject to VAT, and the time at the station,
/// which the offers are read on.
pub struct ReadSpendingOfSupplierPorts<'a, S, I, A, O, V> {
    pub suppliers: &'a S,
    pub invoices: &'a I,
    pub articles: &'a A,
    pub offers: &'a O,
    pub venue: &'a V,
    pub station_time: &'a dyn StationTime,
}

/// The supplier and the period asked, as `read_spending` reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadSpendingOfSupplierRequest {
    pub supplier_id: SupplierId,
    pub month: Option<Month>,
    pub period: SpendingPeriod,
}

/// Why reading the spending of a supplier is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReadSpendingOfSupplierOutcome {
    /// `unknown_supplier`: no supplier has the identifier.
    UnknownSupplier,
}

/// What was bought from the supplier in one month.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthSpent {
    pub month: Month,
    pub amount: Amount,
}

/// The packs of one offer the lines of an article counted, exact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PacksBought {
    pub offer_id: OfferId,
    pub pack: Pack,
    pub count: Ratio,
}

/// An article bought from the supplier over the period: the packs its lines counted, by offer,
/// and their amount.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticleBought {
    pub article: Article,
    /// The packs of each of its offers its lines counted, the pack as it is said first, then the
    /// offer's identifier; a line whose pack no longer converts counts its amount alone.
    pub packs: Vec<PacksBought>,
    pub amount: Amount,
}

/// What is bought from the supplier beyond the articles named: the other articles, the lines left
/// and the lines whose offer or article is gone since, together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestBought {
    /// The amount of all of them.
    pub amount: Amount,
    /// How many other articles it holds.
    pub article_count: usize,
    /// The labels as printed of the lines left, by their label confirmed, by the person or as a
    /// discount (the delivery), each once, in the order of their invoices and of their lines.
    pub lines_left: Vec<String>,
    /// How many lines are linked to an offer or an article gone since, and their amount.
    pub lines_gone_count: usize,
    pub lines_gone_amount: Amount,
}

/// The real spending of one supplier over a period, as the inspector of the supplier reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpendingOfSupplier {
    /// The supplier, its count of invoices in the period, its amount and its share of the
    /// period's total, as `read_spending` reads them.
    pub spending: SupplierSpending,
    pub month: Month,
    pub period: SpendingPeriod,
    pub from: CalendarDay,
    pub to: CalendarDay,
    /// Whether the amounts exclude VAT: the venue is subject to VAT.
    pub excluding_vat: bool,
    /// The total of the period, every supplier.
    pub period_total: Amount,
    /// Its amount for each month of the period, the month and the two before it for a month, the
    /// latest first, a month without an invoice at zero.
    pub months: Vec<MonthSpent>,
    /// The sum of those months.
    pub months_total: Amount,
    /// The articles bought there most over the period, the three largest amounts first.
    pub bought_most: Vec<ArticleBought>,
    /// The other articles and the lines left, together: none when there is nothing else.
    pub rest: Option<RestBought>,
}

/// The spending of one supplier over the period read as `read_spending` reads it: its count of
/// invoices, its amount and its share of the period's total; its amount for each month of the
/// period, the month and the two before it for a month, and their total; and the articles bought
/// there most over the period, each with the packs its lines counted and their amount, the three
/// largest, then the rest, the other articles and the lines left together. An unknown supplier is
/// refused (`unknown_supplier`); none when the station has no invoice recorded. Six reads whatever
/// the number of suppliers, invoices, articles and offers.
pub async fn read_spending_of_supplier<S, I, A, O, V>(
    ports: ReadSpendingOfSupplierPorts<'_, S, I, A, O, V>,
    request: ReadSpendingOfSupplierRequest,
) -> Result<Result<Option<SpendingOfSupplier>, Refusal<ReadSpendingOfSupplierOutcome>>, S::Error>
where
    S: SupplierReading,
    I: InvoiceListing<Error = S::Error>,
    A: ArticleReading<Error = S::Error>,
    O: OfferReading<Error = S::Error>,
    V: VenueVat<Error = S::Error>,
{
    let suppliers = ports.suppliers.list_suppliers().await?;
    let supplier_id = request.supplier_id;
    if !suppliers.iter().any(|one| one.id() == supplier_id) {
        return Ok(Err(Refusal {
            outcome: ReadSpendingOfSupplierOutcome::UnknownSupplier,
            message: unknown_supplier_message(supplier_id),
        }));
    }
    let asked = ReadSpendingRequest {
        month: request.month,
        period: request.period,
    };
    let Some(period) = PeriodRead::read(ports.invoices, &suppliers, &asked).await? else {
        return Ok(Ok(None));
    };
    let (from, to) = (period.from(), period.to());
    // The month and the two before it for a month, so that its months read with one read.
    let months = match request.period {
        SpendingPeriod::Month => SpendingPeriod::ThreeMonths.months_ending_with(period.month),
        longer => longer.months_ending_with(period.month),
    };
    let earliest = months.last().map_or(from, Month::first_day);
    let mut invoices = ports
        .invoices
        .recorded_invoices_between(&earliest, &to)
        .await?;
    invoices.sort_by(in_the_order_of_their_days);
    let excluding_vat = ports.venue.venue_is_subject_to_vat().await?;
    let (of_each, _, period_total) =
        spending_of_each(suppliers, &invoices, (&from, &to), excluding_vat);
    let spending = of_each
        .into_iter()
        .find(|one| one.supplier.id() == supplier_id)
        .unwrap_or_else(|| panic!("the supplier read is among the suppliers"));
    let invoices: Vec<Invoice> = invoices
        .into_iter()
        .filter(|invoice| invoice.supplier_id() == Some(supplier_id))
        .collect();
    let months: Vec<MonthSpent> = months
        .into_iter()
        .map(|month| MonthSpent {
            amount: amount_of_the_month(&invoices, month, excluding_vat),
            month,
        })
        .collect();
    let months_total = months
        .iter()
        .fold(Amount::zero(), |sum, one| sum.plus(&one.amount));
    let today = ports.station_time.today();
    let bought = Bought::read(ports.articles, ports.offers, &today).await?;
    let in_the_period = invoices.iter().filter(|invoice| {
        invoice
            .date()
            .is_some_and(|date| is_between(date, &from, &to))
    });
    let (bought_most, rest) = bought.most_and_the_rest(in_the_period, excluding_vat);
    Ok(Ok(Some(SpendingOfSupplier {
        spending,
        month: period.month,
        period: request.period,
        from,
        to,
        excluding_vat,
        period_total,
        months,
        months_total,
        bought_most,
        rest,
    })))
}

/// The order of the invoices read: by their day, then their number, then their identifier as it
/// is written, so that the lines left come in the same order on every adapter.
fn in_the_order_of_their_days(first: &Invoice, second: &Invoice) -> Ordering {
    let by_day = match (first.date(), second.date()) {
        (Some(first), Some(second)) => first.compare(second).into(),
        (first, second) => first.is_some().cmp(&second.is_some()),
    };
    let by_number = || {
        compare_texts(
            first.number().unwrap_or_default(),
            second.number().unwrap_or_default(),
        )
        .into()
    };
    let by_id = || compare_texts(&first.id().to_string(), &second.id().to_string()).into();
    by_day.then_with(by_number).then_with(by_id)
}

/// What the supplier's invoices dated in a month amount to.
fn amount_of_the_month(invoices: &[Invoice], month: Month, excluding_vat: bool) -> Amount {
    let (from, to) = (month.first_day(), month.last_day());
    invoices
        .iter()
        .filter(|invoice| {
            invoice
                .date()
                .is_some_and(|date| is_between(date, &from, &to))
        })
        .fold(Amount::zero(), |sum, invoice| {
            sum.plus(&invoice_amount(invoice, excluding_vat))
        })
}

/// What the lines of the invoices are counted against: the articles and every offer, by their
/// identifiers, and the offers of each article.
struct Bought {
    articles: HashMap<ArticleId, Article>,
    offers: HashMap<OfferId, Offer>,
    offers_of_article: HashMap<ArticleId, Vec<Offer>>,
}

/// An article as its lines are summed up.
struct ArticleSummed {
    article: Article,
    packs: Vec<PacksBought>,
    amount: Amount,
}

impl Bought {
    /// The articles and every offer: two reads whatever their number.
    async fn read<A, O>(articles: &A, offers: &O, today: &CalendarDay) -> Result<Self, A::Error>
    where
        A: ArticleReading,
        O: OfferReading<Error = A::Error>,
    {
        let articles: HashMap<ArticleId, Article> = articles
            .list_articles()
            .await?
            .into_iter()
            .map(|article| (article.id(), article))
            .collect();
        let every_offer = offers.every_offer(today).await?;
        let mut offers_of_article: HashMap<ArticleId, Vec<Offer>> = HashMap::new();
        for one in &every_offer {
            offers_of_article
                .entry(one.offer.article_id())
                .or_default()
                .push(one.offer.clone());
        }
        Ok(Self {
            articles,
            offers: every_offer
                .into_iter()
                .map(|one| (one.offer.id(), one.offer))
                .collect(),
            offers_of_article,
        })
    }

    /// The offer and the article a line is counted for: none for a line left, and for one whose
    /// offer or article is gone since (or, never on an invoice recorded, not linked to an offer).
    fn offer_and_article_of(&self, line: &InvoiceLine) -> Option<(&Offer, &Article)> {
        let InvoiceLineLink::Offer { offer_id, .. } = line.link() else {
            return None;
        };
        let offer = self.offers.get(offer_id)?;
        Some((offer, self.articles.get(&offer.article_id())?))
    }

    /// The packs of its offer a line counts: its quantity over the packs of the line one pack of
    /// the offer holds; none without a quantity or when its pack no longer converts.
    fn packs_of(&self, line: &InvoiceLine, offer: &Offer, article: &Article) -> Option<Ratio> {
        let quantity = line.quantity()?;
        let offers = self
            .offers_of_article
            .get(&article.id())
            .map_or(&[][..], Vec::as_slice);
        let line_pack = line_pack_for(line.pack_name(), offer, offers);
        let in_one = line_packs_in_one(article, offer.pack().size(), line_pack.as_ref()).ok()?;
        quantity.divided_by(&in_one).ok()
    }

    /// The articles bought most over the invoices, the three largest amounts first, then the
    /// rest: the other articles and the lines not counted for an article, together.
    fn most_and_the_rest<'a>(
        &self,
        invoices: impl Iterator<Item = &'a Invoice>,
        excluding_vat: bool,
    ) -> (Vec<ArticleBought>, Option<RestBought>) {
        let mut summed: Vec<ArticleSummed> = Vec::new();
        let mut at: HashMap<ArticleId, usize> = HashMap::new();
        let mut rest_amount = Amount::zero();
        let mut lines_left: Vec<String> = Vec::new();
        let (mut lines_gone_count, mut lines_gone_amount) = (0, Amount::zero());
        for line in invoices.flat_map(Invoice::lines) {
            let amount = line_amount(line, excluding_vat);
            let Some((offer, article)) = self.offer_and_article_of(line) else {
                rest_amount = rest_amount.plus(&amount);
                if matches!(line.link(), InvoiceLineLink::Left { .. }) {
                    if !lines_left.iter().any(|label| label == line.label()) {
                        lines_left.push(line.label().to_string());
                    }
                } else {
                    lines_gone_count += 1;
                    lines_gone_amount = lines_gone_amount.plus(&amount);
                }
                continue;
            };
            let index = *at.entry(article.id()).or_insert_with(|| {
                summed.push(ArticleSummed {
                    article: article.clone(),
                    packs: Vec::new(),
                    amount: Amount::zero(),
                });
                summed.len() - 1
            });
            let one = &mut summed[index];
            one.amount = one.amount.plus(&amount);
            if let Some(count) = self.packs_of(line, offer, article) {
                match one
                    .packs
                    .iter_mut()
                    .find(|packs| packs.offer_id == offer.id())
                {
                    Some(packs) => packs.count = packs.count.plus(&count),
                    None => one.packs.push(PacksBought {
                        offer_id: offer.id(),
                        pack: offer.pack().clone(),
                        count,
                    }),
                }
            }
        }
        summed.sort_by(by_largest_amount);
        let others = summed.split_off(summed.len().min(ARTICLES_NAMED));
        let has_a_rest = !others.is_empty() || !lines_left.is_empty() || lines_gone_count > 0;
        let rest = has_a_rest.then(|| RestBought {
            amount: others
                .iter()
                .fold(rest_amount, |sum, one| sum.plus(&one.amount)),
            article_count: others.len(),
            lines_left,
            lines_gone_count,
            lines_gone_amount,
        });
        let most = summed
            .into_iter()
            .map(|mut one| {
                one.packs.sort_by(|first, second| {
                    Ordering::from(compare_texts(&first.pack.said(), &second.pack.said()))
                        .then_with(|| {
                            compare_texts(&first.offer_id.to_string(), &second.offer_id.to_string())
                                .into()
                        })
                });
                ArticleBought {
                    article: one.article,
                    packs: one.packs,
                    amount: one.amount,
                }
            })
            .collect();
        (most, rest)
    }
}

/// The order of the articles bought: the largest amount first, then the name in the order of
/// French, then the identifier as it is written, so that two never swap.
fn by_largest_amount(first: &ArticleSummed, second: &ArticleSummed) -> Ordering {
    let by_amount = Ordering::from(second.amount.compare(&first.amount));
    let by_name =
        || in_french_order(first.article.name().value(), second.article.name().value()).into();
    let by_id = || {
        compare_texts(
            &first.article.id().to_string(),
            &second.article.id().to_string(),
        )
        .into()
    };
    by_amount.then_with(by_name).then_with(by_id)
}
