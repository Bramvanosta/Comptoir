//! The operations of an invoice recorded (CPT-29.17): what the price a line gives changes, composed
//! with Recipes and Profitability as the last change of a price is (CPT-15.9), with the offers of
//! the article that cost less (`M5-hausse`). Every figure, day, count and sentence is written here;
//! the interface computes nothing.

use std::fmt::Display;

use comptoir_kernel::{
    Amount, CalendarDay, Ratio, Sign, UnitPrice, shown_amount, shown_amount_per_reference_unit,
    shown_day, shown_per_reference_unit, shown_percentage, shown_unit_price_amount,
};
use comptoir_profitability::{
    ApplianceReading, OfferAtAnotherPrice, PricesToChange, SideOfThePricesGiven,
};
use comptoir_purchasing::{
    self as purchasing, ArticleReading, CompareOffersPorts, InvoiceLineId, InvoiceListing,
    LineMatched, LinePriced, OfferReading, PriceCompared, PurchasePriceReading, ReadInvoicePorts,
    SupplierReading, VenueVat, compare_offers_of_article, read_invoice,
};
use comptoir_recipes::{IngredientReading, RecipeReading};
use uuid::Uuid;

use super::offer_comparison::{
    changed, channels_of, detail_of, margins_said, per_unit_shown, recipes_counted,
};
use super::offers::shown_pack;
use crate::contract::{
    CountedParts, ErrorDto, RecipeChanged, ShownCheaperOffer, ShownInvoiceLineChange, Tone, Toned,
    sentence_of,
};
use crate::profitability::{FullCostsPorts, VenueReadings};

/// The price a line gives in the unit of the figure: the unit price for the reference quantity of
/// the article (`9,60 €`, `/ kg`), or the price of the pack without a unit when its pack does not
/// convert.
fn in_the_figure(priced: &LinePriced) -> (String, Option<String>) {
    match &priced.unit_price {
        Some(unit_price) => (
            shown_unit_price_amount(unit_price),
            Some(shown_per_reference_unit(priced.per.unit())),
        ),
        None => (shown_amount(&priced.price), None),
    }
}

/// The price before a line's, in the unit of the figure of the line: the unit price it gives the
/// article, or the price of its pack.
fn before_in_the_figure(
    priced: &LinePriced,
    before: &purchasing::PurchasePrice,
    article: &purchasing::Article,
    offer: &purchasing::Offer,
) -> String {
    match (
        &priced.unit_price,
        purchasing::unit_price_of(article, Some(offer), Some(before)),
    ) {
        (Some(_), Ok(unit_price)) => shown_unit_price_amount(&unit_price.amount),
        _ => shown_amount(before.amount()),
    }
}

/// The change of a price over the one before, in percent without its sign, its heading saying its
/// way (`Hausse`, `2,1 %` in the bad tone; `Baisse` in the good one); in euros from a price before
/// of zero, which no percentage compares with.
fn change_said(priced: &LinePriced, relative: Option<&Ratio>, rises: bool) -> (String, Toned) {
    let before = match &priced.compared {
        PriceCompared::Rise { before, .. } | PriceCompared::Fall { before, .. } => {
            before.amount().clone()
        }
        _ => priced.price.clone(),
    };
    let shown = relative.map_or_else(
        || {
            let difference = priced.price.minus(&before);
            let magnitude = if difference.sign() == Sign::Negative {
                Amount::zero().minus(&difference)
            } else {
                difference
            };
            shown_amount(&magnitude)
        },
        |relative| {
            let percent = relative.times(&Ratio::from(100));
            let magnitude = if percent.sign() == Sign::Negative {
                Ratio::zero().minus(&percent)
            } else {
                percent
            };
            shown_percentage(&magnitude)
        },
    );
    if rises {
        (
            "Hausse".to_string(),
            Toned {
                shown,
                tone: Tone::Bad,
            },
        )
    } else {
        (
            "Baisse".to_string(),
            Toned {
                shown,
                tone: Tone::Good,
            },
        )
    }
}

/// The offers of the article of the line, of the variant of its offer, that cost less per unit
/// than the price the line gives, each a place to buy (a current price above zero and a pack that
/// converts), the cheapest first: `Grossiste exemple`, `8,90 € / kg, carton de 10 kg`.
fn cheaper_than(
    compared: &purchasing::OffersCompared,
    offer: purchasing::OfferId,
    unit_price: &Amount,
) -> Vec<ShownCheaperOffer> {
    let mut cheaper: Vec<(&purchasing::OfferCompared, &purchasing::ArticlePriced)> = compared
        .offers
        .iter()
        .filter(|one| one.offer.id() != offer)
        .filter(|one| {
            one.current_price
                .as_ref()
                .is_some_and(|price| !price.amount().is_zero())
        })
        .filter_map(|one| Some((one, one.unit_price.as_ref().ok()?)))
        .filter(|(_, priced)| priced.amount.compare(unit_price) == Sign::Negative)
        .collect();
    cheaper.sort_by(
        |(_, first), (_, second)| match first.amount.compare(&second.amount) {
            Sign::Negative => std::cmp::Ordering::Less,
            Sign::Zero => std::cmp::Ordering::Equal,
            Sign::Positive => std::cmp::Ordering::Greater,
        },
    );
    cheaper
        .into_iter()
        .map(|(one, priced)| ShownCheaperOffer {
            offer_id: Uuid::from(one.offer.id()),
            supplier_name: one.supplier_name.value().to_string(),
            said: format!(
                "{}, {}",
                shown_amount_per_reference_unit(&priced.amount, priced.per.unit()),
                shown_pack(one.offer.pack())
            ),
        })
        .collect()
}

/// Whether the price of the invoice's day would be the current price of the offer once recorded:
/// no price of the offer is dated after that day up to today.
async fn becomes_current<P, E>(
    prices: &P,
    offer: purchasing::OfferId,
    day: &CalendarDay,
    today: &CalendarDay,
) -> Result<bool, ErrorDto>
where
    P: PurchasePriceReading<Error = E>,
    E: Display,
{
    let of_the_offer = prices
        .purchase_prices_of_offer(offer)
        .await
        .map_err(ErrorDto::database)?;
    Ok(!of_the_offer.iter().any(|price| {
        price.date().compare(day) == Sign::Positive && price.date().compare(today) != Sign::Positive
    }))
}

/// What the price a line of an invoice gives changes, today at the venue, on the parts the station
/// counts (`M5-hausse`): for a line linked to an offer whose price it raises or lowers over the
/// last price before the invoice's day, the new price and the one before, each with its day, the
/// change, the recipes whose cost per unit it changes, those sold by the piece first, each before
/// and after, one sentence for each margin it lowers under its target or raises to it, on every
/// channel, as the last change of a price says them, and the offers of the article that cost less
/// per unit. The recipes change only when that price would be the current price: a price of the
/// offer dated after the invoice's day leaves them. `null` for a line that changes no price: to
/// link, left, to create or to gain an offer, without its price, or at the price before. Refused
/// `unknown_invoice`, `unknown_invoice_line`, then `no_venue` when a recipe costed is sold. The
/// reads do not grow with the invoices, the offers and the recipes.
pub async fn read_invoice_line_change_inner<P, R, I, A, V, W, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    venue_vat: &W,
    invoice_id: Uuid,
    line_id: Uuid,
    counted_parts: CountedParts,
) -> Result<Option<ShownInvoiceLineChange>, ErrorDto>
where
    P: InvoiceListing<Error = E>
        + ArticleReading<Error = E>
        + OfferReading<Error = E>
        + SupplierReading<Error = E>
        + PurchasePriceReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    W: VenueVat<Error = E>,
    E: Display,
{
    let costs = &ports.costs;
    let read = read_invoice(
        ReadInvoicePorts {
            invoices: costs.purchasing,
            venue: venue_vat,
            station_time: costs.station_time,
        },
        invoice_id.into(),
    )
    .await
    .map_err(ErrorDto::database)?
    .map_err(|refusal| ErrorDto::UnknownInvoice {
        message: sentence_of(&refusal.message),
    })?;
    let line_id = InvoiceLineId::from(line_id);
    let Some(place) = read
        .invoice
        .lines()
        .iter()
        .position(|line| line.id() == line_id)
    else {
        return Err(ErrorDto::UnknownInvoiceLine {
            message: sentence_of(&format!(
                "the invoice has no line of the identifier {line_id}"
            )),
        });
    };
    let LineMatched::Offer {
        offer,
        article,
        priced: Ok(priced),
        ..
    } = &read.lines[place].matched
    else {
        return Ok(None);
    };
    let (before, relative, rises) = match &priced.compared {
        PriceCompared::Rise { before, relative } => (before, relative.as_ref(), true),
        PriceCompared::Fall { before, relative } => (before, relative.as_ref(), false),
        PriceCompared::First | PriceCompared::Unchanged { .. } => return Ok(None),
    };
    let today = costs.station_time.today();
    let day = read.invoice.date().copied().unwrap_or(today);
    let new_unit_price = priced
        .unit_price
        .as_ref()
        .and_then(|amount| UnitPrice::of(amount, &priced.per).ok());
    let changes_recipes = match &new_unit_price {
        Some(_) => becomes_current(costs.purchasing, offer.id(), &day, &today).await?,
        None => false,
    };
    let (recipes, said) = match new_unit_price.filter(|_| changes_recipes) {
        Some(price) => {
            let at_another_price = super::full_costs::costs_at_another_price(
                ports,
                PricesToChange::OffersAtAnotherPrice {
                    offers: vec![OfferAtAnotherPrice {
                        offer_id: Uuid::from(offer.id()).into(),
                        price,
                    }],
                    side: SideOfThePricesGiven::After,
                },
                counted_parts,
            )
            .await?;
            let recipes: Vec<RecipeChanged> = changed(&at_another_price)
                .iter()
                .map(|recipe| RecipeChanged {
                    recipe_id: recipe.recipe_id.to_string(),
                    name: recipe.name.clone(),
                    detail: detail_of(recipe),
                    before: per_unit_shown(&recipe.before),
                    after: per_unit_shown(&recipe.after),
                })
                .collect();
            let said = if at_another_price.margins.is_empty() {
                Vec::new()
            } else {
                margins_said(&at_another_price, &channels_of(ports).await?, counted_parts)
            };
            (recipes, said)
        }
        None => (Vec::new(), Vec::new()),
    };
    let cheaper = match &priced.unit_price {
        Some(unit_price) => {
            let compared = compare_offers_of_article(
                CompareOffersPorts {
                    articles: costs.purchasing,
                    offers: costs.purchasing,
                    suppliers: costs.purchasing,
                    station_time: costs.station_time,
                },
                article.id(),
                Some(offer.id()),
            )
            .await
            .map_err(ErrorDto::database)?;
            compared.map_or_else(
                |_| Vec::new(),
                |compared| cheaper_than(&compared, offer.id(), unit_price),
            )
        }
        None => Vec::new(),
    };
    let (price_shown, per) = in_the_figure(priced);
    let (change_heading, change) = change_said(priced, relative, rises);
    Ok(Some(ShownInvoiceLineChange {
        line_id: line_id.into(),
        article_id: Uuid::from(article.id()),
        price_shown,
        per,
        from_shown: format!("\u{E0} partir du {}", shown_day(&day)),
        before_shown: before_in_the_figure(priced, before, article, offer),
        before_since: format!("depuis le {}", shown_day(before.date())),
        change_heading,
        change,
        recipes_shown: recipes_counted(recipes.len()),
        recipes,
        margins_said: said,
        cheaper,
    }))
}

/// The Tauri commands of an invoice recorded, each its operation on the contexts of the
/// application.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use comptoir_sqlite::Database;
    use tauri::State;
    use uuid::Uuid;

    use crate::commands::sidebar::ShownOn;
    use crate::contract::{ErrorDto, ShownInvoiceLineChange};
    use crate::export::folder_of_the_data;
    use crate::profitability::{CostsPorts, FullCostsPorts};
    use crate::purchasing::Purchasing;
    use crate::recipes::Recipes;
    use crate::venue::{VatOfTheVenue, VenueSettings};

    /// What the price a line of an invoice gives changes, with the labour the station keeps:
    /// `read_invoice_line_change_inner`; `null` for a line that changes no price.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_invoice_line_change(
        database: State<'_, Database>,
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        invoice_id: Uuid,
        line_id: Uuid,
    ) -> Result<Option<ShownInvoiceLineChange>, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let vat = VatOfTheVenue(purchasing.unit);
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let counted_parts = ShownOn::kept_in(folder_of_the_data(database.inner())).counted_parts;
        super::read_invoice_line_change_inner(&ports, &vat, invoice_id, line_id, counted_parts)
            .await
    }
}
