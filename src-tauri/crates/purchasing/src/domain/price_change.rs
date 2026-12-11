use comptoir_kernel::{CalendarDay, Ratio, Sign};

use super::purchase_price::{PurchasePrice, current_price_among, from_the_latest};

/// How many months before today's month the supplier report starts by default: on its first day,
/// 1 September 2026 on 30 November 2026.
const MONTHS_BEFORE_BY_DEFAULT: u32 = 2;

/// The change of the price of one offer since a day, up to today at the venue: from the price that
/// counted on that day, or its first price after it when it had none then, to its current price.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriceChange {
    /// The price that counted on the day, or the first price after it.
    pub before: PurchasePrice,
    /// The current price of the offer, a later one than `before`.
    pub current: PurchasePrice,
    /// The change of the amount over the amount before, exact, above zero for a rise: 0,15 for a
    /// pack from 2,80 € to 3,22 €. None when the price before was zero, which no ratio compares.
    pub relative: Option<Ratio>,
}

/// The price the change of one offer starts from, among its prices: the one that counted on the
/// day `since`, or its first price after it up to today; a price dated after today waits.
fn price_since<'prices>(
    prices: &'prices [PurchasePrice],
    since: &CalendarDay,
    today: &CalendarDay,
) -> Option<&'prices PurchasePrice> {
    let counted = current_price_among(prices, since)
        .filter(|price| price.date().compare(today) != Sign::Positive);
    counted.or_else(|| {
        prices_after(prices, *since, *today)
            .min_by(|one, other| one.date().compare(other.date()).into())
    })
}

/// The prices of one offer dated after the day `since`, up to today.
fn prices_after(
    prices: &[PurchasePrice],
    since: CalendarDay,
    today: CalendarDay,
) -> impl Iterator<Item = &PurchasePrice> {
    prices.iter().filter(move |price| {
        price.date().compare(&since) == Sign::Positive
            && price.date().compare(&today) != Sign::Positive
    })
}

/// The change of the price of one offer since a day, among its prices, read on today at the venue:
/// none for an offer whose price did not move, its price on the day and its current price being one
/// price or two of the same amount, nor for an offer without a price up to today. A price dated
/// after today waits.
pub fn price_change_since(
    prices: &[PurchasePrice],
    since: &CalendarDay,
    today: &CalendarDay,
) -> Option<PriceChange> {
    let before = price_since(prices, since, today)?;
    let current = current_price_among(prices, today)?;
    if current.amount().compare(before.amount()) == Sign::Zero {
        return None;
    }
    let difference = current.amount().minus(before.amount());
    let relative = difference.euros().divided_by(before.amount().euros()).ok();
    Some(PriceChange {
        before: before.clone(),
        current: current.clone(),
        relative,
    })
}

/// The prices of one offer since a day, as its curve draws them, from the earliest: the price that
/// counted on the day, then every price after it up to today; a price dated after today waits.
pub fn prices_since(
    prices: &[PurchasePrice],
    since: &CalendarDay,
    today: &CalendarDay,
) -> Vec<PurchasePrice> {
    let counted = current_price_among(prices, since)
        .filter(|price| price.date().compare(today) != Sign::Positive);
    let mut drawn: Vec<PurchasePrice> = counted
        .into_iter()
        .chain(prices_after(prices, *since, *today))
        .cloned()
        .collect();
    drawn.sort_by(|one, other| one.date().compare(other.date()).into());
    drawn
}

/// The last change of the price of one offer up to today at the venue: from the latest of its
/// earlier prices of another amount to its current price.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LastChange<'prices> {
    pub before: &'prices PurchasePrice,
    pub current: &'prices PurchasePrice,
}

/// The last change of the price of one offer, among its prices, read on today at the venue: none
/// for an offer without a price up to today, or whose earlier prices are all of the amount of its
/// current one, a price typed again at the same amount changing nothing. A price dated after today
/// waits.
pub fn last_change_among<'prices>(
    prices: &'prices [PurchasePrice],
    today: &CalendarDay,
) -> Option<LastChange<'prices>> {
    let current = current_price_among(prices, today)?;
    let before = from_the_latest(prices).into_iter().find(|price| {
        price.date().compare(current.date()) == Sign::Negative
            && price.amount().compare(current.amount()) != Sign::Zero
    })?;
    Some(LastChange { before, current })
}

/// The day the supplier report starts from when none is asked: the first day of the month two
/// months before today's, 1 September 2026 on 30 November 2026. In the first two months of the
/// year 1, which has none before, the first day of today's month.
pub fn report_day_by_default(today: &CalendarDay) -> CalendarDay {
    today
        .first_day_of_the_month_before(MONTHS_BEFORE_BY_DEFAULT)
        .or_else(|| today.first_day_of_the_month_before(0))
        .expect("the first day of the month of a calendar day is one")
}
