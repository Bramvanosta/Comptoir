//! The operations of the purchase prices: list the prices of an offer, add one, correct one and
//! remove one, each answering the JSON of the route of the TypeScript server it replaced (removed
//! in CPT-06.20) and its refusals as the typed error, with the code of the route as its kind.

use std::fmt::Display;

use comptoir_journal::{WriteFailure, WriteReading};
use comptoir_kernel::{
    Amount, CalendarDay, Ratio as Exact, Refusal, Sign, shown_amount, shown_amount_value,
    shown_day, shown_day_beside, shown_day_of_the_year, shown_month, shown_month_of_the_year,
    shown_number, shown_percentage, shown_reference_unit, shown_unit_price_amount,
};
use comptoir_purchasing::{
    self as purchasing, AddPurchasePriceOutcome, AddPurchasePricePorts, AddPurchasePriceRequest,
    CorrectPurchasePriceOutcome, CorrectPurchasePricePorts, CorrectPurchasePriceRequest,
    ListPurchasePricesOfOfferPorts, ListPurchasePricesOutcome, RemovePurchasePriceOutcome,
    RemovePurchasePricePorts, RemovePurchasePriceRequest, add_purchase_price,
    correct_purchase_price, list_purchase_prices_of_offer, reference_quantity_of,
    remove_purchase_price, unit_price_of,
};
use uuid::Uuid;

use super::input::{typed_amount, typed_date};
use super::invoice_recorded::sources_of_the_prices;
use crate::contract::{
    DateAlreadyPriced, DifferenceWay, ErrorDto, MarkOfTheAxis, OfferPurchasePrices, PriceChange,
    PriceStanding, PurchasePrice, PurchasePriceAddition, PurchasePriceCorrection, Ratio,
    ShownPriceSource, ShownPurchasePrice, ShownPurchasePrices, TypedRefusal, sentence_of,
};
use crate::journal::JournalPorts;
use crate::purchasing::{PurchasingPorts, PurchasingUnit};

/// The purchase prices of the offer that has the identifier, from the latest to the earliest, the
/// one that is its current price today at the venue, and that day.
pub async fn list_purchase_prices_of_offer_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    offer_id: Uuid,
) -> Result<OfferPurchasePrices, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    let of_the_offer = prices_of_offer(ports, offer_id).await?;
    Ok(OfferPurchasePrices {
        prices: of_the_offer.prices.iter().map(price_of).collect(),
        current_price_id: of_the_offer
            .current_price
            .map(|price| price.id().to_string()),
        today: of_the_offer.today.to_string(),
    })
}

/// The purchase prices of the offer that has the identifier as the panel of the prices shows them,
/// from the earliest to the latest, each with where it stands today at the venue, its values
/// written and what its point is drawn with: the current price, the prices before it past, and
/// those after it waiting, every price waiting when none is current. Each is also said in the
/// unit of the figure of the section, the unit price it gives the article, and with its change
/// from the one before it (recette rc.5, entry 32); a pack that does not convert to the unit of
/// the article leaves them in the amounts of the pack. A price an invoice recorded wrote or
/// corrected says its source, the invoice and who recorded it, read from the journal (CPT-29.17):
/// the invoices and the writes are each read once, none without such a price.
pub async fn list_shown_purchase_prices_of_offer_inner<U, A, R, C, J, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    journal: &JournalPorts<'_, J>,
    offer_id: Uuid,
) -> Result<ShownPurchasePrices, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
    J: WriteReading,
    J::Error: Display,
{
    let of_the_offer = prices_of_offer(ports, offer_id).await?;
    let sources = sources_of_the_prices(ports.unit, journal, &of_the_offer.prices).await?;
    let current = of_the_offer.current_price.as_ref().and_then(|current| {
        of_the_offer
            .prices
            .iter()
            .position(|price| price.id() == current.id())
    });
    let in_the_unit = unit_of_the_figure(ports, offer_id, of_the_offer.prices.first()).await?;
    // Listed from the latest: those before the current price wait, those after it are past.
    let mut listed: Vec<(&purchasing::PurchasePrice, PriceStanding)> = of_the_offer
        .prices
        .iter()
        .enumerate()
        .map(|(place, price)| {
            let standing = match current {
                Some(current) if place == current => PriceStanding::Current,
                Some(current) if place > current => PriceStanding::Past,
                _ => PriceStanding::Waiting,
            };
            (price, standing)
        })
        .collect();
    listed.reverse();
    let to_show = listed
        .into_iter()
        .map(|(price, standing)| PriceToShow {
            figure: in_the_unit
                .as_ref()
                .map_or_else(|| price.amount().clone(), |unit| unit.of(price)),
            source: price
                .invoice_id()
                .and_then(|invoice| sources.get(&invoice))
                .cloned(),
            price,
            standing,
        })
        .collect();
    Ok(shown_purchase_prices(
        to_show,
        in_the_unit.map(|unit| unit.word),
        &of_the_offer.today,
    ))
}

/// A price of an offer to show: the price, where it stands today at the venue, and its amount in
/// the unit of the figure, the unit price it gives the article, or the amount of the pack when the
/// pack does not convert; and its source, the invoice it came from, none on the curves of the
/// supplier report.
pub(super) struct PriceToShow<'a> {
    pub price: &'a purchasing::PurchasePrice,
    pub standing: PriceStanding,
    pub figure: Amount,
    pub source: Option<ShownPriceSource>,
}

/// Prices of one offer as the price history of an article sends them, from the earliest to the
/// latest: each with its values written, its change from the one before it in the unit of the
/// figure and what its point is drawn with; how many they are, the word of the unit of the figure
/// (`kg`), `null` when the amounts are the pack's, today, and the days the axis may mark from the
/// first price to today. The curves of the supplier report are drawn with it (CPT-15.8).
pub(super) fn shown_purchase_prices(
    from_the_earliest: Vec<PriceToShow<'_>>,
    per: Option<&str>,
    today: &CalendarDay,
) -> ShownPurchasePrices {
    let marks = from_the_earliest
        .first()
        .map(|first| marks_between(first.price.date(), today))
        .unwrap_or_default();
    let mut before: Option<Amount> = None;
    let prices: Vec<ShownPurchasePrice> = from_the_earliest
        .into_iter()
        .map(|to_show| {
            let PriceToShow {
                price,
                standing,
                figure,
                source,
            } = to_show;
            let change = before
                .as_ref()
                .and_then(|before| change_from(before, &figure));
            let shown = ShownPurchasePrice {
                source,
                ..shown_price(price, standing, today, &figure, change)
            };
            before = Some(figure);
            shown
        })
        .collect();
    ShownPurchasePrices {
        count_shown: shown_number(u64::try_from(prices.len()).unwrap_or(u64::MAX)),
        prices,
        per: per.map(str::to_string),
        today: today.to_string(),
        today_shown: shown_day(today),
        drawn_today: today.days_since_1970(),
        marks,
    }
}

/// What brings the price of a pack to the unit of the figure of the section: the article and the
/// offer the unit price is read from, and the word of the reference unit of the article.
struct UnitOfTheFigure {
    article: purchasing::Article,
    offer: purchasing::Offer,
    word: &'static str,
}

impl UnitOfTheFigure {
    /// The unit price the price gives the article, for its reference quantity, exact.
    fn of(&self, price: &purchasing::PurchasePrice) -> Amount {
        unit_price_of(&self.article, Some(&self.offer), Some(price))
            .map_or_else(|_| price.amount().clone(), |priced| priced.amount)
    }
}

/// The unit of the figure of the prices of the offer that has the identifier, one of its prices
/// given: the reference unit of its article, when its pack converts to it; none when it does not,
/// or without a price, the prices then said in the amounts of the pack.
async fn unit_of_the_figure<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    offer_id: Uuid,
    any_price: Option<&purchasing::PurchasePrice>,
) -> Result<Option<UnitOfTheFigure>, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    if any_price.is_none() {
        return Ok(None);
    }
    let Some(offer) = ports
        .unit
        .find_offer(offer_id.into())
        .await
        .map_err(ErrorDto::database)?
    else {
        return Ok(None);
    };
    let Some(article) = ports
        .unit
        .find_article(offer.article_id())
        .await
        .map_err(ErrorDto::database)?
    else {
        return Ok(None);
    };
    // Any price says whether the pack converts: the conversion does not depend on its amount.
    let converts =
        any_price.is_some_and(|price| unit_price_of(&article, Some(&offer), Some(price)).is_ok());
    let word = shown_reference_unit(reference_quantity_of(&article).unit());
    Ok(converts.then_some(UnitOfTheFigure {
        article,
        offer,
        word,
    }))
}

/// A difference in percent as it is written once rounded to nothing: the same price.
const NO_PERCENT: &str = "0,0\u{a0}%";

/// The change of a price from the one before it, both in the unit of the figure: its way, its
/// amount and its percentage written with their sign; the way is the same when the percentage
/// is written as nothing, and read from the amount when the price before cost nothing.
fn change_from(before: &Amount, after: &Amount) -> Option<PriceChange> {
    let gap = after.minus(before);
    let percent = gap
        .euros()
        .divided_by(before.euros())
        .ok()
        .map(|share| shown_percentage(&share.times(&Exact::from(100))));
    let way = match (&percent, gap.sign()) {
        (Some(percent), _) if percent == NO_PERCENT => DifferenceWay::Same,
        (_, Sign::Negative) => DifferenceWay::Less,
        (_, Sign::Zero) => DifferenceWay::Same,
        (_, Sign::Positive) => DifferenceWay::More,
    };
    let signed = |written: String| {
        if way == DifferenceWay::More {
            format!("+{written}")
        } else {
            written
        }
    };
    Some(PriceChange {
        way,
        amount: signed(shown_unit_price_amount(&gap)),
        percent: percent.map(signed),
    })
}

// The days of a month the axis of the curve may mark.
const FIRST_OF_A_MONTH: u32 = 1;
const MIDDLE_OF_A_MONTH: u32 = 15;
const MONTHS_IN_A_YEAR: u32 = 12;

/// The days the axis of the curve may mark after the first price and up to today: the first and
/// the fifteenth of each month.
fn marks_between(first: &CalendarDay, today: &CalendarDay) -> Vec<MarkOfTheAxis> {
    let mut marks = Vec::new();
    let (mut year, mut month) = (first.year(), first.month());
    while (year, month) <= (today.year(), today.month()) {
        for day in [FIRST_OF_A_MONTH, MIDDLE_OF_A_MONTH] {
            let Ok(marked) = CalendarDay::parse(&format!("{year:04}-{month:02}-{day:02}")) else {
                continue;
            };
            if marked.compare(first) == Sign::Positive && marked.compare(today) != Sign::Positive {
                marks.push(MarkOfTheAxis {
                    drawn_day: marked.days_since_1970(),
                    day: shown_day_of_the_year(&marked),
                    month: shown_month(&marked).to_string(),
                    month_of_the_year: shown_month_of_the_year(&marked),
                    is_first_of_a_month: day == FIRST_OF_A_MONTH,
                    drawn_year: year,
                });
            }
        }
        if month == MONTHS_IN_A_YEAR {
            (year, month) = (year + 1, 1);
        } else {
            month += 1;
        }
    }
    marks
}

/// The prices of the offer that has the identifier, or its refusal.
async fn prices_of_offer<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    offer_id: Uuid,
) -> Result<purchasing::PurchasePricesOfOffer, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    let listed = list_purchase_prices_of_offer(
        ListPurchasePricesOfOfferPorts {
            offers: ports.unit,
            prices: ports.unit,
            station_time: ports.station_time,
        },
        offer_id.into(),
    )
    .await
    .map_err(ErrorDto::database)?;
    listed.map_err(|refusal| match refusal.outcome {
        ListPurchasePricesOutcome::UnknownOffer => ErrorDto::UnknownOffer {
            message: sentence_of(&refusal.message),
        },
    })
}

/// Adds a dated purchase price to the offer that has the identifier, its creation journaled with
/// the actor of the ports.
pub async fn add_purchase_price_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    offer_id: Uuid,
    addition: PurchasePriceAddition,
) -> Result<PurchasePrice, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    // The day is sent as typed, in French (`30 nov. 2026`, `30/11`) or as the wire writes it, and
    // read against today at the venue; a day left empty, or one no day is read from, is said so.
    let date = typed_date("date", &addition.date, &ports.station_time.today())?;
    let request = AddPurchasePriceRequest {
        offer_id: offer_id.into(),
        date,
        amount: typed_amount("amount", &addition.amount)?,
        actor: ports.actor.clone(),
    };
    let ports = AddPurchasePricePorts {
        writes: ports.unit,
        ids: ports.ids,
        station_time: ports.station_time,
    };
    let added = add_purchase_price(ports, request).await.map_err(failed)?;
    added
        .map(|price| price_of(&price))
        .map_err(|refusal| price_refused(&refusal))
}

/// What a refusal of a price added says: on its day or its amount, or of its offer.
pub(super) fn price_refused(refusal: &Refusal<AddPurchasePriceOutcome>) -> ErrorDto {
    let message = sentence_of(&refusal.message);
    match refusal.outcome {
        AddPurchasePriceOutcome::InvalidDate => ErrorDto::invalid_input("date", &refusal.message),
        AddPurchasePriceOutcome::InvalidAmount => amount_refused(&refusal.message),
        AddPurchasePriceOutcome::UnknownOffer => ErrorDto::UnknownOffer { message },
        AddPurchasePriceOutcome::DateAlreadyPriced { date } => ErrorDto::DateAlreadyPriced {
            message,
            data: DateAlreadyPriced {
                date: date.to_string(),
                day: shown_day(&date),
            },
        },
    }
}

/// Corrects the amount of the purchase price that has the identifier, the correction journaled
/// with the actor of the ports.
pub async fn correct_purchase_price_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    id: Uuid,
    correction: PurchasePriceCorrection,
) -> Result<PurchasePrice, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    let request = CorrectPurchasePriceRequest {
        id: id.into(),
        amount: typed_amount("amount", &correction.amount)?,
        actor: ports.actor.clone(),
    };
    let ports = CorrectPurchasePricePorts { writes: ports.unit };
    let corrected = correct_purchase_price(ports, request)
        .await
        .map_err(failed)?;
    corrected
        .map(|correction| price_of(&correction.price))
        .map_err(|refusal| match refusal.outcome {
            CorrectPurchasePriceOutcome::InvalidAmount => amount_refused(&refusal.message),
            CorrectPurchasePriceOutcome::UnknownPurchasePrice => ErrorDto::UnknownPurchasePrice {
                message: sentence_of(&refusal.message),
            },
        })
}

/// The refusal of an amount the domain refused with its message: one below zero.
pub(super) fn amount_refused(message: &str) -> ErrorDto {
    ErrorDto::refused_as_typed("amount", TypedRefusal::BelowZero, message)
}

/// Removes the purchase price that has the identifier, its deletion journaled with the actor of
/// the ports.
pub async fn remove_purchase_price_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    id: Uuid,
) -> Result<(), ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    let request = RemovePurchasePriceRequest {
        id: id.into(),
        actor: ports.actor.clone(),
    };
    let removed = remove_purchase_price(RemovePurchasePricePorts { writes: ports.unit }, request)
        .await
        .map_err(failed)?;
    removed.map_err(price_not_removed)
}

/// The refusal of the removal of a purchase price as the typed error.
pub(super) fn price_not_removed(
    refusal: comptoir_kernel::Refusal<RemovePurchasePriceOutcome>,
) -> ErrorDto {
    match refusal.outcome {
        RemovePurchasePriceOutcome::UnknownPurchasePrice => ErrorDto::UnknownPurchasePrice {
            message: sentence_of(&refusal.message),
        },
    }
}

/// The failure of a unit, which the database's message says.
fn failed<E: Display>(failure: WriteFailure<E>) -> ErrorDto {
    ErrorDto::database(failure)
}

/// A purchase price as the routes answered it.
fn price_of(price: &purchasing::PurchasePrice) -> PurchasePrice {
    PurchasePrice {
        id: price.id().to_string(),
        offer_id: price.offer_id().to_string(),
        date: price.date().to_string(),
        amount: Ratio::of(price.amount().euros()),
    }
}

/// A purchase price as the panel of the prices shows it, where it stands given, with its amount
/// in the unit of the figure and its change from the price before it.
fn shown_price(
    price: &purchasing::PurchasePrice,
    standing: PriceStanding,
    today: &CalendarDay,
    figure: &Amount,
    change: Option<PriceChange>,
) -> ShownPurchasePrice {
    ShownPurchasePrice {
        id: price.id().to_string(),
        standing,
        amount: shown_amount(price.amount()),
        value: shown_amount_value(price.amount()),
        day: shown_day(price.date()),
        day_of_the_year: shown_day_of_the_year(price.date()),
        day_beside: shown_day_beside(price.date(), today),
        shown: shown_unit_price_amount(figure),
        change,
        drawn_day: price.date().days_since_1970(),
        drawn_shown: drawn_hundredths_of_a_cent(figure),
        source: None,
    }
}

/// The hundredths of a cent in one cent, so that a unit price below a cent is drawn apart from
/// zero.
const HUNDREDTHS_IN_A_CENT: i64 = 100;

/// An amount as a curve is drawn with: its whole number of hundredths of a cent, rounded half away
/// from zero, held at the bounds of an `i32` past them, which no price reaches.
fn drawn_hundredths_of_a_cent(amount: &Amount) -> i32 {
    let hundredths = amount
        .times(&Exact::from(HUNDREDTHS_IN_A_CENT))
        .rounded_to_cents();
    i32::try_from(&hundredths).unwrap_or(if amount.sign() == Sign::Negative {
        i32::MIN
    } else {
        i32::MAX
    })
}

/// The Tauri commands of the purchase prices, each its operation on the Purchasing of the
/// application, the actor of each write the one Purchasing is composed with.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{
        ErrorDto, PurchasePrice, PurchasePriceAddition, PurchasePriceCorrection,
        ShownPurchasePrices,
    };
    use crate::journal::Journal;
    use crate::purchasing::Purchasing;

    /// The purchase prices of an offer as the panel of the prices shows them, from the earliest,
    /// each with its source read from the journal.
    #[tauri::command]
    #[specta::specta]
    pub async fn list_purchase_prices_of_offer(
        purchasing: State<'_, Purchasing>,
        journal: State<'_, Journal>,
        offer_id: Uuid,
    ) -> Result<ShownPurchasePrices, ErrorDto> {
        let journal = journal.ports().await?;
        super::list_shown_purchase_prices_of_offer_inner(
            &purchasing.ports().await,
            &journal,
            offer_id,
        )
        .await
    }

    /// Adds a dated purchase price to an offer.
    #[tauri::command]
    #[specta::specta]
    pub async fn add_purchase_price(
        purchasing: State<'_, Purchasing>,
        offer_id: Uuid,
        addition: PurchasePriceAddition,
    ) -> Result<PurchasePrice, ErrorDto> {
        super::add_purchase_price_inner(&purchasing.ports().await, offer_id, addition).await
    }

    /// Corrects the amount of a purchase price.
    #[tauri::command]
    #[specta::specta]
    pub async fn correct_purchase_price(
        purchasing: State<'_, Purchasing>,
        id: Uuid,
        correction: PurchasePriceCorrection,
    ) -> Result<PurchasePrice, ErrorDto> {
        super::correct_purchase_price_inner(&purchasing.ports().await, id, correction).await
    }

    /// Removes a purchase price.
    #[tauri::command]
    #[specta::specta]
    pub async fn remove_purchase_price(
        purchasing: State<'_, Purchasing>,
        id: Uuid,
    ) -> Result<(), ErrorDto> {
        super::remove_purchase_price_inner(&purchasing.ports().await, id).await
    }
}
