//! The operations of an invoice recorded (CPT-29.17): what the price a line gives changes, composed
//! with Recipes and Profitability as the last change of a price is (CPT-15.9), with the offers of
//! the article that cost less (`M5-hausse`); the recording, its banner and its refusals, each on
//! its line where it is about one (`M5-prix-enregistres`). Every figure, day, count and sentence
//! is written here; the interface computes nothing.

use std::collections::HashMap;
use std::fmt::Display;

use comptoir_journal::{ActorKey, WriteId, WriteReading, WriteUnit};
use comptoir_kernel::Refusal;
use comptoir_kernel::{
    Amount, CalendarDay, Ratio, Sign, UnitPrice, said_day_beside, shown_amount,
    shown_amount_per_reference_unit, shown_day, shown_per_reference_unit, shown_percentage,
    shown_unit_price_amount,
};
use comptoir_profitability::{
    ApplianceReading, OfferAtAnotherPrice, PricesToChange, SideOfThePricesGiven,
};
use comptoir_purchasing::{
    self as purchasing, ArticleReading, CompareOffersPorts, CreateArticleOutcome, InvoiceId,
    InvoiceLineId, InvoiceLineLink, InvoiceListing, InvoiceRead, InvoiceState, LineMatched,
    LinePriced, ListedInvoice, OfferReading, PackDoesNotConvert, PriceCompared,
    PurchasePriceReading, PurchasePriceRepository, ReadInvoicePorts, RecordInvoiceOutcome,
    RecordInvoicePorts, RecordInvoiceRequest, SupplierReading, VenueVat, compare_offers_of_article,
    read_invoice, record_invoice,
};
use comptoir_recipes::{IngredientReading, RecipeReading};
use uuid::Uuid;

use super::invoice_reviewed::InvoiceStores;
use super::journal::actor_of;
use super::moves::dimension_key;
use super::offer_comparison::{
    changed, channels_of, detail_of, margins_said, per_unit_shown, recipes_counted,
};
use super::offers::shown_pack;
use super::supplier_report::number_shown;
use super::undo::when_said;
use crate::contract::{
    ArticleNameAlreadyUsed, CountedParts, ErrorDto, InvoiceRecordedAlready, JournalActor,
    LinePricedByAnInvoice, LinesRefused, Named, PackNotConverting, RecipeChanged, RefusedField,
    ShownCheaperOffer, ShownInvoiceLineChange, ShownInvoiceRecording, ShownPriceSource, Tone,
    Toned, sentence_of,
};
use crate::journal::JournalPorts;
use crate::profitability::{FullCostsPorts, VenueReadings};
use crate::purchasing::PurchasingPorts;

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
/// offer dated after the invoice's day leaves them. `null` for a line whose recording writes no
/// price (`LineRead::writes_a_price`, the rule of "Enregistrer N prix"): to link, left, without its
/// price, given twice, at a price the day has already or one another invoice gave that day, and
/// every line of an invoice recorded; and `null` for a first price, a line to create or to gain an
/// offer, or a price equal to the one before, which change no price. Refused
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
    // Only a line whose recording writes a price changes one, as "Enregistrer N prix" counts it:
    // not a line of an invoice recorded, nor a price the day has already, nor one refused.
    let recorded = matches!(
        read.invoice.state(),
        purchasing::InvoiceState::Recorded { .. }
    );
    if recorded || !read.lines[place].writes_a_price() {
        return Ok(None);
    }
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

/// The invoices some prices came from, by their identifier, read once when one did, none read
/// otherwise: the reads do not grow with the prices.
pub(super) async fn invoices_of_the_prices<'a, U, E>(
    unit: &U,
    prices: impl IntoIterator<Item = &'a purchasing::PurchasePrice>,
) -> Result<HashMap<InvoiceId, ListedInvoice>, ErrorDto>
where
    U: InvoiceListing<Error = E>,
    E: Display,
{
    let wanted: Vec<InvoiceId> = prices
        .into_iter()
        .filter_map(purchasing::PurchasePrice::invoice_id)
        .collect();
    if wanted.is_empty() {
        return Ok(HashMap::new());
    }
    let listed = unit.list_invoices().await.map_err(ErrorDto::database)?;
    Ok(listed
        .into_iter()
        .filter(|invoice| wanted.contains(&invoice.id))
        .map(|invoice| (invoice.id, invoice))
        .collect())
}

/// Since when a current price applies, as the list of the articles says it, with the invoice it
/// came from: `depuis le 28 nov., facture EX-2041`; `depuis le 12 nov.` for a price typed by hand.
pub(super) fn since_said(
    price: &purchasing::PurchasePrice,
    today: &CalendarDay,
    invoices: &HashMap<InvoiceId, ListedInvoice>,
) -> String {
    let since = format!("depuis le {}", said_day_beside(price.date(), today));
    let invoice = price.invoice_id().and_then(|id| invoices.get(&id));
    match invoice {
        Some(invoice) => match &invoice.number {
            Some(number) => format!("{since}, facture {number}"),
            None => format!("{since}, facture sans num\u{E9}ro"),
        },
        None => since,
    }
}

/// The name of an actor as the screens show it: `Ce poste`, an assistant by its name.
fn name_shown(actor: &JournalActor) -> String {
    match actor {
        JournalActor::Person { name_shown, .. }
        | JournalActor::Assistant { name_shown, .. }
        | JournalActor::System { name_shown, .. } => name_shown.clone(),
    }
}

/// The source of each invoice some prices came from (`ShownPriceSource`): its title, its supplier
/// and its day, and who recorded it and when, read from the write of its recording. The invoices
/// and the writes are each read once, none when no price came from an invoice.
pub(super) async fn sources_of_the_prices<'a, U, J, E>(
    unit: &U,
    journal: &JournalPorts<'_, J>,
    prices: impl IntoIterator<Item = &'a purchasing::PurchasePrice>,
) -> Result<HashMap<InvoiceId, ShownPriceSource>, ErrorDto>
where
    U: InvoiceListing<Error = E>,
    E: Display,
    J: WriteReading,
    J::Error: Display,
{
    let invoices = invoices_of_the_prices(unit, prices).await?;
    let recordings: Vec<WriteId> = invoices
        .values()
        .filter_map(|invoice| match invoice.state {
            InvoiceState::Recorded { write, .. } => Some(write),
            _ => None,
        })
        .collect();
    let writes = if recordings.is_empty() {
        Vec::new()
    } else {
        journal
            .journal
            .writes_of_the_ids(&recordings)
            .await
            .map_err(ErrorDto::database)?
    };
    let station_time = journal.station_time;
    Ok(invoices
        .into_values()
        .map(|invoice| {
            let detail = [
                invoice.supplier_name().map(str::to_string),
                invoice.date.as_ref().map(shown_day),
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(", ");
            let recording = match invoice.state {
                InvoiceState::Recorded { write, at } => writes
                    .iter()
                    .find(|one| one.id() == write)
                    .map(|one| (one, at)),
                _ => None,
            };
            let (recorded_by, recorded_when) = match recording {
                Some((one, at)) => {
                    let actor = ActorKey::of_entry(&one.subject().entry);
                    let actor = actor_of(&actor, journal);
                    let when = when_said(station_time, &station_time.at_the_station(at));
                    (Some(name_shown(&actor)), Some(when))
                }
                None => (None, None),
            };
            let source = ShownPriceSource {
                invoice_id: invoice.id.to_string(),
                title: match &invoice.number {
                    Some(number) => format!("Facture {number}"),
                    None => "Facture sans num\u{E9}ro".to_string(),
                },
                detail,
                recorded_by,
                recorded_when,
            };
            (invoice.id, source)
        })
        .collect())
}

/// How a sentence names an invoice: by its number, `la facture EX-2041`, or `la facture sans
/// numéro`.
pub(crate) fn invoice_named(number: Option<&str>) -> String {
    number.map_or_else(
        || "la facture sans num\u{E9}ro".to_string(),
        |number| format!("la facture {number}"),
    )
}

/// The banner's sentence of a recording, by the prices it wrote: `2 prix enregistrés depuis la
/// facture EX-2041`, `1 prix enregistré…`, `Aucun prix enregistré…` for an invoice whose prices
/// the offers had already.
fn recording_said(prices: usize, number: Option<&str>) -> String {
    let named = invoice_named(number);
    match prices {
        0 => format!("Aucun prix enregistr\u{E9} depuis {named}"),
        1 => format!("1 prix enregistr\u{E9} depuis {named}"),
        _ => format!(
            "{} prix enregistr\u{E9}s depuis {named}",
            number_shown(prices)
        ),
    }
}

/// The lines a refusal is about, by their identifiers.
fn lines_refused(lines: impl IntoIterator<Item = InvoiceLineId>) -> LinesRefused {
    LinesRefused {
        line_ids: lines.into_iter().map(Uuid::from).collect(),
    }
}

/// The field of the form of a line whose pack does not convert, as `link_invoice_line` names it:
/// its offer, the article it gains an offer of, or the pack of the article it creates.
fn pack_field_of(read: &InvoiceRead, line: InvoiceLineId) -> (&'static str, Option<String>) {
    let link = read
        .invoice
        .lines()
        .iter()
        .find(|one| one.id() == line)
        .map(purchasing::InvoiceLine::link);
    match link {
        Some(InvoiceLineLink::Offer { offer_id, .. }) => ("offerId", Some(offer_id.to_string())),
        Some(InvoiceLineLink::Article { .. }) => ("articleId", None),
        _ => ("packSize", None),
    }
}

/// The line that creates the article whose name the refusal says is used: the core names it
/// between quotes in its message.
fn line_creating(read: &InvoiceRead, message: &str) -> Option<String> {
    read.invoice
        .lines()
        .iter()
        .find(|line| match line.link() {
            InvoiceLineLink::ToCreate(to_create) => {
                message.contains(&format!("\"{}\"", to_create.name.value()))
            }
            _ => false,
        })
        .map(|line| line.id().to_string())
}

/// A refusal of the recording in the typed error, each said on its line where it is about one:
/// a name used by the article it creates, an offer or a price refused, which the review has
/// already refused at the link, said as `invalid_input` on the field of the line.
fn recording_refused(refusal: Refusal<RecordInvoiceOutcome>, read: &InvoiceRead) -> ErrorDto {
    let message = sentence_of(&refusal.message);
    let on = |field: &str| RefusedField {
        field: field.to_string(),
    };
    match refusal.outcome {
        RecordInvoiceOutcome::UnknownInvoice => ErrorDto::UnknownInvoice { message },
        RecordInvoiceOutcome::InvoiceToRead => ErrorDto::InvoiceToRead { message },
        RecordInvoiceOutcome::InvoiceRecorded => ErrorDto::InvoiceRecorded { message },
        RecordInvoiceOutcome::SupplierMissing => ErrorDto::SupplierMissing {
            message,
            data: on("supplierId"),
        },
        RecordInvoiceOutcome::InvalidDate => ErrorDto::InvalidDate {
            message,
            data: on("date"),
        },
        RecordInvoiceOutcome::InvoiceAlreadyRecorded { invoice, on } => {
            ErrorDto::InvoiceAlreadyRecorded {
                message,
                data: InvoiceRecordedAlready {
                    invoice_id: invoice.into(),
                    day: on.to_string(),
                },
            }
        }
        RecordInvoiceOutcome::LinesToLink { lines } => ErrorDto::LinesToLink {
            message,
            data: lines_refused(lines),
        },
        RecordInvoiceOutcome::LinePriceMissing { line } => ErrorDto::LinePriceMissing {
            message,
            data: lines_refused([line]),
        },
        RecordInvoiceOutcome::VatRateMissing { line } => ErrorDto::VatRateMissing {
            message,
            data: lines_refused([line]),
        },
        RecordInvoiceOutcome::PackDoesNotConvert {
            line,
            missing: PackDoesNotConvert { from, to },
        }
        | RecordInvoiceOutcome::PackNotInTheUnitOfItsArticle {
            line,
            missing: PackDoesNotConvert { from, to },
        } => {
            let (field, offer_id) = pack_field_of(read, line);
            ErrorDto::PackDoesNotConvert {
                message,
                data: Box::new(PackNotConverting {
                    field: field.to_string(),
                    offer_id,
                    line_id: Some(line.to_string()),
                    from: dimension_key(from),
                    to: dimension_key(to),
                }),
            }
        }
        RecordInvoiceOutcome::OfferGivenTwice { lines } => ErrorDto::OfferGivenTwice {
            message,
            data: lines_refused(lines),
        },
        RecordInvoiceOutcome::DatePricedByAnInvoice { line, invoice } => {
            ErrorDto::DatePricedByAnInvoice {
                message,
                data: LinePricedByAnInvoice {
                    line_id: line.into(),
                    invoice_id: invoice.into(),
                },
            }
        }
        RecordInvoiceOutcome::Article(CreateArticleOutcome::NameAlreadyUsed { existing }) => {
            ErrorDto::ArticleNameAlreadyUsed {
                data: ArticleNameAlreadyUsed {
                    article: existing.map(|article| Named {
                        id: article.id().to_string(),
                        name: article.name().value().to_string(),
                    }),
                    line_id: line_creating(read, &refusal.message),
                },
                message,
            }
        }
        RecordInvoiceOutcome::Article(_) => ErrorDto::invalid_input("name", &refusal.message),
        RecordInvoiceOutcome::Offer(_) => ErrorDto::invalid_input("packSize", &refusal.message),
        RecordInvoiceOutcome::Price(_) => ErrorDto::invalid_input("unitPrice", &refusal.message),
    }
}

/// The article of the offer a line of the invoice recorded is linked to, read once recorded: the
/// article a line created, or the one that gained an offer.
async fn article_of_the_recorded_line<U, E>(
    unit: &U,
    recorded: &purchasing::Invoice,
    line_id: InvoiceLineId,
) -> Result<Option<String>, ErrorDto>
where
    U: OfferReading<Error = E>,
    E: Display,
{
    let offer_id = recorded
        .lines()
        .iter()
        .find(|one| one.id() == line_id)
        .and_then(|one| one.link().offer_id());
    let Some(offer_id) = offer_id else {
        return Ok(None);
    };
    let offer = unit
        .find_offer(offer_id)
        .await
        .map_err(ErrorDto::database)?;
    Ok(offer.map(|offer| offer.article_id().to_string()))
}

/// The first article, in the order of the lines, whose price the recording wrote: of the offer a
/// line is linked to or the article that gains one, as read before the recording, or of the offer
/// the article created got, read once recorded.
async fn first_article_priced<U, E>(
    unit: &U,
    read: &InvoiceRead,
    recorded: &purchasing::Invoice,
) -> Result<Option<String>, ErrorDto>
where
    U: OfferReading<Error = E>,
    E: Display,
{
    let Some(line) = read.lines.iter().find(|line| line.writes_a_price()) else {
        return Ok(None);
    };
    match &line.matched {
        LineMatched::Offer { article, .. } | LineMatched::ArticleToGainAnOffer { article, .. } => {
            Ok(Some(article.id().to_string()))
        }
        _ => article_of_the_recorded_line(unit, recorded, line.line_id).await,
    }
}

/// The articles the recording created, in the order of the lines, read once recorded: Articles
/// says each "nouveau" (CPT-29.8).
async fn articles_created<U, E>(
    unit: &U,
    read: &InvoiceRead,
    recorded: &purchasing::Invoice,
) -> Result<Vec<String>, ErrorDto>
where
    U: OfferReading<Error = E>,
    E: Display,
{
    let mut created = Vec::new();
    for line in &read.lines {
        if matches!(line.matched, LineMatched::ToCreate { .. })
            && let Some(article) =
                article_of_the_recorded_line(unit, recorded, line.line_id).await?
        {
            created.push(article);
        }
    }
    Ok(created)
}

/// Records an invoice reviewed, in one write whose entries carry the source `invoice`, the
/// invoice its lead (CPT-29.4): its write, which `undo_write` undoes, the banner's sentence, by
/// the prices it wrote as the review counted them (`2 prix enregistrés depuis la facture
/// EX-2041`), the first article whose price it wrote and the articles it created. Refused, nothing written, as the core
/// refuses, in the typed error: `unknown_invoice`, `invoice_to_read`, `invoice_recorded`,
/// `supplier_missing` and `invalid_date` on their field, `invoice_already_recorded` with that
/// invoice and its day, `lines_to_link`, `line_price_missing`, `vat_rate_missing`,
/// `offer_given_twice` with their lines, `pack_does_not_convert` and `article_name_already_used`
/// on their line, `date_priced_by_an_invoice` with the line and the invoice that priced the day.
pub async fn record_invoice_inner<U, V, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    venue: &V,
    invoice_id: Uuid,
) -> Result<ShownInvoiceRecording, ErrorDto>
where
    U: WriteUnit<Error = E, Stores: InvoiceStores<E> + PurchasePriceRepository<Error = E>>
        + InvoiceListing<Error = E>
        + ArticleReading<Error = E>
        + OfferReading<Error = E>
        + SupplierReading<Error = E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    let read = read_invoice(
        ReadInvoicePorts {
            invoices: ports.unit,
            venue,
            station_time: ports.station_time,
        },
        invoice_id.into(),
    )
    .await
    .map_err(ErrorDto::database)?
    .map_err(|refusal| ErrorDto::UnknownInvoice {
        message: sentence_of(&refusal.message),
    })?;
    let recorded = record_invoice(
        RecordInvoicePorts {
            writes: ports.unit,
            venue,
            ids: ports.ids,
            station_time: ports.station_time,
        },
        RecordInvoiceRequest {
            invoice_id: invoice_id.into(),
            actor: ports.actor.clone(),
        },
    )
    .await
    .map_err(ErrorDto::database)?
    .map_err(|refusal| recording_refused(refusal, &read))?;
    let InvoiceState::Recorded { write, .. } = recorded.state() else {
        panic!("An invoice recorded is in the state recorded.");
    };
    let prices = read
        .lines
        .iter()
        .filter(|line| line.writes_a_price())
        .count();
    Ok(ShownInvoiceRecording {
        write: write.to_string(),
        said: recording_said(prices, recorded.number()),
        article_id: first_article_priced(ports.unit, &read, &recorded).await?,
        created_article_ids: articles_created(ports.unit, &read, &recorded).await?,
    })
}

/// The Tauri commands of an invoice recorded, each its operation on the contexts of the
/// application.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use comptoir_sqlite::Database;
    use tauri::State;
    use uuid::Uuid;

    use crate::commands::sidebar::ShownOn;
    use crate::contract::{ErrorDto, ShownInvoiceLineChange, ShownInvoiceRecording};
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

    /// An invoice reviewed recorded by the person at the station: `record_invoice_inner`.
    #[tauri::command]
    #[specta::specta]
    pub async fn record_invoice(
        purchasing: State<'_, Purchasing>,
        invoice_id: Uuid,
    ) -> Result<ShownInvoiceRecording, ErrorDto> {
        let ports = purchasing.ports().await;
        super::record_invoice_inner(&ports, &VatOfTheVenue(ports.unit), invoice_id).await
    }
}
