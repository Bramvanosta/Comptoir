use comptoir_kernel::{Amount, CalendarDay, Name, Quantity, Ratio, Refusal, Sign, StationTime};

use super::article_ports::ArticleReading;
use super::invoice_ports::{InvoiceListing, ListedInvoice, VenueVat, in_the_order_listed};
use super::invoices::unknown_invoice_message;
use super::offer_ports::{OfferOfArticle, OfferReading};
use crate::domain::article::Article;
use crate::domain::invoice::{Invoice, InvoiceId, InvoiceLine, InvoiceLineId, LinePriceOutcome};
use crate::domain::invoice_file::InvoiceFile;
use crate::domain::invoice_line_link::{
    ArticleToCreate, InvoiceLineLink, LeftBy, LinkedBy, offer_converting, offers_of_the_supplier,
};
use crate::domain::invoice_line_price::{line_pack_for, line_packs_in_one, price_in_the_pack};
use crate::domain::named;
use crate::domain::offer::{Offer, OfferId};
use crate::domain::offer_price::{PackDoesNotConvert, pack_in_the_unit_of};
use crate::domain::pack::Pack;
use crate::domain::purchase_price::PurchasePrice;
use crate::domain::supplier::SupplierId;

/// Why reading an invoice is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReadInvoiceOutcome {
    /// `unknown_invoice`: no invoice has the identifier.
    UnknownInvoice,
}

fn unknown_invoice(id: InvoiceId) -> Refusal<ReadInvoiceOutcome> {
    Refusal {
        outcome: ReadInvoiceOutcome::UnknownInvoice,
        message: unknown_invoice_message(id),
    }
}

/// Every invoice, in the order of the list (`in_the_order_listed`): those to read and to review
/// first, then by date, the latest first, then by the name of the supplier, then by number. One
/// read, which reads no file.
pub async fn list_invoices<L: InvoiceListing>(
    invoices: &L,
) -> Result<Vec<ListedInvoice>, L::Error> {
    Ok(in_the_order_listed(invoices.list_invoices().await?))
}

/// What reading an invoice goes through, outside any unit: the invoices with the articles and the
/// offers their lines are linked to, whether the venue is subject to VAT, which the price of each
/// line follows, and the time at the station, whose today an invoice without a date compares its
/// prices on.
pub struct ReadInvoicePorts<'a, L, V> {
    pub invoices: &'a L,
    pub venue: &'a V,
    pub station_time: &'a dyn StationTime,
}

/// Why a line is still to link.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LineToLink {
    /// The invoice has no supplier, to choose.
    SupplierToChoose,
    /// The reading proposed no article.
    NoArticleProposed,
    /// The station has no article of the name proposed.
    ArticleProposedUnknown,
    /// The article proposed has no offer of the invoice's supplier.
    NoOfferOfTheSupplier,
    /// The line's pack converts to the pack of no offer of the supplier of the article proposed:
    /// the conversion the article lacks (`pack_does_not_convert`).
    PackDoesNotConvert(PackDoesNotConvert),
    /// What it was linked to is gone since: an offer or an article deleted.
    LinkGone,
    /// An offer of the article proposed at the supplier converts now, which the matching did not
    /// find: it came after the matching, which choosing the supplier again runs.
    NotMatched,
}

/// How the price a line gives compares with the price its offer has on the invoice's day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PriceCompared {
    /// The offer has no price on that day, or is to gain or to create: the line gives its first.
    First,
    /// The same as the price before.
    Unchanged { before: PurchasePrice },
    /// Above the price before, by the change over that price, exact: 1/47 from 9,40 € to 9,60 €.
    /// None when the price before was zero, which no ratio compares.
    Rise {
        before: PurchasePrice,
        relative: Option<Ratio>,
    },
    /// Below the price before, the change below zero.
    Fall {
        before: PurchasePrice,
        relative: Option<Ratio>,
    },
}

/// The price of a line in the pack of its offer, as the recording would keep it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinePriced {
    /// The price of one pack of the offer, rounded to the cent.
    pub price: Amount,
    /// The quantity of the line counted in packs of the offer; none when the line has none.
    pub packs: Option<Ratio>,
    /// The price for the reference quantity of the article, exact: 6,80 € the kilogram for a pot
    /// of 500 g at 3,40 €; none when the pack does not convert to its unit.
    pub unit_price: Option<Amount>,
    /// The reference quantity of the article: one kilogram, one litre or one piece.
    pub per: Quantity,
    pub compared: PriceCompared,
}

/// Why a line linked gives no price in the pack of its offer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineNotPriced {
    /// Its unit price is empty, `line_price_missing`, or, at a venue not subject to VAT, its rate,
    /// `vat_rate_missing`.
    Price(LinePriceOutcome),
    /// Its pack does not convert to the pack of its offer (`pack_does_not_convert`).
    PackDoesNotConvert(PackDoesNotConvert),
}

/// What a line is linked to, read with the objects it names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineMatched {
    ToLink(LineToLink),
    /// An offer of the invoice's supplier, of its article.
    Offer {
        offer: Offer,
        article: Article,
        by: LinkedBy,
        priced: Result<LinePriced, LineNotPriced>,
    },
    /// An article without an offer of the invoice's supplier, to gain one in the line's pack.
    ArticleToGainAnOffer {
        article: Article,
        pack: Pack,
        priced: Result<LinePriced, LineNotPriced>,
    },
    /// An article to create with its first offer.
    ToCreate {
        article: ArticleToCreate,
        priced: Result<LinePriced, LineNotPriced>,
    },
    Left(LeftBy),
}

/// A line of an invoice as it is read: what it is linked to, whether its amount agrees with its
/// quantity and its unit price, and the other lines linked to its offer, which the recording
/// refuses (`offer_given_twice`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineRead {
    pub line_id: InvoiceLineId,
    pub matched: LineMatched,
    /// None while its quantity, its unit price or its amount is empty (`InvoiceLine::amount_agrees`).
    pub amount_agrees: Option<bool>,
    /// The other lines linked to the same offer, in the order of the invoice.
    pub offer_given_with: Vec<InvoiceLineId>,
}

/// The total of the lines checked against the invoice's amount excluding VAT: said, never
/// corrected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TotalsChecked {
    /// The sum of the amounts of the lines, discounts below zero included, a line without an
    /// amount counted as its quantity times its unit price to the cent; none while a line has
    /// neither.
    pub lines: Option<Amount>,
    /// The total of the lines less the invoice's amount excluding VAT: zero when they agree, below
    /// zero when the lines are under it; none while either is missing.
    pub difference: Option<Amount>,
}

/// An invoice as it is read, with the price of one pack each of its lines gives at the venue, in
/// the order of its lines, or why the line gives none; each line as it is matched, and its totals
/// checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvoiceRead {
    pub invoice: Invoice,
    pub prices_given: Vec<Result<Amount, Refusal<LinePriceOutcome>>>,
    /// In the order of its lines.
    pub lines: Vec<LineRead>,
    pub totals: TotalsChecked,
}

/// The invoice, without its file's bytes, and the price each line gives at the venue: excluding
/// VAT at a venue subject to VAT, including it at one that is not
/// (`InvoiceLine::price_given`); each line with what it is linked to, its price brought to the
/// pack of its offer and compared with the price that offer has on the invoice's day (today at the
/// venue for an invoice without a date), and its amount checked; and the total of its lines
/// checked against its amount (CPT-29.3).
pub async fn read_invoice<L, V>(
    ports: ReadInvoicePorts<'_, L, V>,
    id: InvoiceId,
) -> Result<Result<InvoiceRead, Refusal<ReadInvoiceOutcome>>, <L as InvoiceListing>::Error>
where
    L: InvoiceListing + ArticleReading<Error = <L as InvoiceListing>::Error>,
    L: OfferReading<Error = <L as InvoiceListing>::Error>,
    V: VenueVat<Error = <L as InvoiceListing>::Error>,
{
    let Some(invoice) = ports.invoices.find_invoice(id).await? else {
        return Ok(Err(unknown_invoice(id)));
    };
    let subject_to_vat = ports.venue.venue_is_subject_to_vat().await?;
    let prices_given: Vec<_> = invoice
        .lines()
        .iter()
        .map(|line| line.price_given(subject_to_vat))
        .collect();
    let day = invoice
        .date()
        .copied()
        .unwrap_or_else(|| ports.station_time.today());
    let mut matched = Vec::with_capacity(invoice.lines().len());
    for (line, price) in invoice.lines().iter().zip(&prices_given) {
        let price = price.as_ref().map_err(|refused| refused.outcome);
        let line_matched =
            line_matched(ports.invoices, invoice.supplier_id(), line, price, &day).await?;
        matched.push(line_matched);
    }
    let lines = lines_read(&invoice, matched);
    let totals = totals_checked(&invoice);
    Ok(Ok(InvoiceRead {
        invoice,
        prices_given,
        lines,
        totals,
    }))
}

/// The offers of the article on the day, as kept.
fn offers_in(offers: &[OfferOfArticle]) -> Vec<Offer> {
    offers.iter().map(|offer| offer.offer.clone()).collect()
}

/// How the price compares with the price before.
fn compared(price: &Amount, before: Option<&PurchasePrice>) -> PriceCompared {
    let Some(before) = before else {
        return PriceCompared::First;
    };
    let before = before.clone();
    let difference = price.minus(before.amount());
    let relative = || difference.euros().divided_by(before.amount().euros()).ok();
    match difference.sign() {
        Sign::Zero => PriceCompared::Unchanged { before },
        Sign::Positive => PriceCompared::Rise {
            relative: relative(),
            before,
        },
        Sign::Negative => PriceCompared::Fall {
            relative: relative(),
            before,
        },
    }
}

/// The price of a pack for the reference quantity of a unit, exact; none when the pack does not
/// convert to it.
fn per_reference(price: &Amount, pack: Option<Quantity>) -> Option<Amount> {
    let pack = pack?;
    // Never a division by zero: a pack is above zero.
    price.divided_by(pack.value()).ok()
}

/// A line priced in a pack it gives itself, an offer to gain or to create: its price and its
/// quantity as printed, its first price.
fn priced_in_its_own_pack(
    price: Result<&Amount, LinePriceOutcome>,
    line: &InvoiceLine,
    pack_in_the_reference: Option<Quantity>,
    per: Quantity,
) -> Result<LinePriced, LineNotPriced> {
    let price = price.map_err(LineNotPriced::Price)?;
    Ok(LinePriced {
        price: price.clone(),
        packs: line.quantity().cloned(),
        unit_price: per_reference(price, pack_in_the_reference),
        per,
        compared: PriceCompared::First,
    })
}

/// What a line is linked to, read with the articles and the offers on the day.
async fn line_matched<L>(
    stored: &L,
    supplier_id: Option<SupplierId>,
    line: &InvoiceLine,
    price: Result<&Amount, LinePriceOutcome>,
    day: &CalendarDay,
) -> Result<LineMatched, <L as InvoiceListing>::Error>
where
    L: InvoiceListing + ArticleReading<Error = <L as InvoiceListing>::Error>,
    L: OfferReading<Error = <L as InvoiceListing>::Error>,
{
    Ok(match line.link() {
        InvoiceLineLink::ToLink => {
            LineMatched::ToLink(why_to_link(stored, supplier_id, line, day).await?)
        }
        InvoiceLineLink::Left { by } => LineMatched::Left(*by),
        InvoiceLineLink::Offer { offer_id, by } => {
            let Some(offer) = stored.find_offer(*offer_id).await? else {
                return Ok(LineMatched::ToLink(LineToLink::LinkGone));
            };
            let Some(article) = stored.find_article(offer.article_id()).await? else {
                return Ok(LineMatched::ToLink(LineToLink::LinkGone));
            };
            let offers = stored.offers_of_article(article.id(), day).await?;
            let before = offers
                .iter()
                .find(|kept| kept.offer.id() == *offer_id)
                .and_then(|kept| kept.current_price.as_ref());
            let all = offers_in(&offers);
            let line_pack = line_pack_for(line.pack_name(), &offer, &all);
            let priced = price.map_err(LineNotPriced::Price).and_then(|price| {
                let in_the_pack = price_in_the_pack(
                    &article,
                    offer.pack().size(),
                    line_pack.as_ref(),
                    price,
                    line.quantity(),
                )
                .map_err(LineNotPriced::PackDoesNotConvert)?;
                let pack = pack_in_the_unit_of(&article, offer.pack().size()).ok();
                Ok(LinePriced {
                    unit_price: per_reference(&in_the_pack.price, pack),
                    per: article.unit().reference_quantity(),
                    compared: compared(&in_the_pack.price, before),
                    price: in_the_pack.price,
                    packs: in_the_pack.packs,
                })
            });
            LineMatched::Offer {
                offer,
                article,
                by: *by,
                priced,
            }
        }
        InvoiceLineLink::Article { article_id, pack } => {
            let Some(article) = stored.find_article(*article_id).await? else {
                return Ok(LineMatched::ToLink(LineToLink::LinkGone));
            };
            let priced = priced_in_its_own_pack(
                price,
                line,
                pack_in_the_unit_of(&article, pack.size()).ok(),
                article.unit().reference_quantity(),
            );
            LineMatched::ArticleToGainAnOffer {
                article,
                pack: pack.clone(),
                priced,
            }
        }
        InvoiceLineLink::ToCreate(to_create) => {
            let per = to_create.unit.reference_quantity();
            let pack = to_create.pack.size().in_unit(per.unit(), None).ok();
            LineMatched::ToCreate {
                priced: priced_in_its_own_pack(price, line, pack, per),
                article: to_create.clone(),
            }
        }
    })
}

/// Why a line is still to link, read again as the matching reads it.
async fn why_to_link<L>(
    stored: &L,
    supplier_id: Option<SupplierId>,
    line: &InvoiceLine,
    day: &CalendarDay,
) -> Result<LineToLink, <L as InvoiceListing>::Error>
where
    L: InvoiceListing + ArticleReading<Error = <L as InvoiceListing>::Error>,
    L: OfferReading<Error = <L as InvoiceListing>::Error>,
{
    let Some(supplier_id) = supplier_id else {
        return Ok(LineToLink::SupplierToChoose);
    };
    let Some(proposed) = line.article_proposed() else {
        return Ok(LineToLink::NoArticleProposed);
    };
    let Ok(name) = Name::parse(proposed, named::OF_AN_ARTICLE) else {
        return Ok(LineToLink::ArticleProposedUnknown);
    };
    let Some(article) = stored.find_article_by_name(&name).await? else {
        return Ok(LineToLink::ArticleProposedUnknown);
    };
    let offers = offers_in(&stored.offers_of_article(article.id(), day).await?);
    let Some(first) = offers_of_the_supplier(&offers, supplier_id)
        .first()
        .copied()
    else {
        return Ok(LineToLink::NoOfferOfTheSupplier);
    };
    if offer_converting(line, supplier_id, &article, &offers).is_some() {
        return Ok(LineToLink::NotMatched);
    }
    let line_pack = line_pack_for(line.pack_name(), first, &offers);
    Ok(
        match line_packs_in_one(&article, first.pack().size(), line_pack.as_ref()) {
            Err(missing) => LineToLink::PackDoesNotConvert(missing),
            Ok(_) => LineToLink::NotMatched,
        },
    )
}

/// Each line read, with the other lines linked to its offer.
fn lines_read(invoice: &Invoice, matched: Vec<LineMatched>) -> Vec<LineRead> {
    let offer_of = |matched: &LineMatched| -> Option<OfferId> {
        match matched {
            LineMatched::Offer { offer, .. } => Some(offer.id()),
            _ => None,
        }
    };
    let offers: Vec<Option<OfferId>> = matched.iter().map(offer_of).collect();
    invoice
        .lines()
        .iter()
        .zip(matched)
        .enumerate()
        .map(|(at, (line, matched))| {
            let offer_given_with = match offers[at] {
                None => Vec::new(),
                Some(offer_id) => invoice
                    .lines()
                    .iter()
                    .zip(&offers)
                    .enumerate()
                    .filter(|(other, (_, of))| *other != at && **of == Some(offer_id))
                    .map(|(_, (other, _))| other.id())
                    .collect(),
            };
            LineRead {
                line_id: line.id(),
                matched,
                amount_agrees: line.amount_agrees(),
                offer_given_with,
            }
        })
        .collect()
}

/// The total of the lines and its difference with the invoice's amount excluding VAT.
fn totals_checked(invoice: &Invoice) -> TotalsChecked {
    let amount_of = |line: &InvoiceLine| -> Option<Amount> {
        line.amount().cloned().or_else(|| {
            let (quantity, unit_price) = (line.quantity()?, line.unit_price()?);
            Some(Amount::of_cents(
                unit_price.times(quantity).rounded_to_cents(),
            ))
        })
    };
    let lines = invoice
        .lines()
        .iter()
        .map(amount_of)
        .try_fold(Amount::zero(), |sum, amount| Some(sum.plus(&amount?)));
    let difference = match (&lines, invoice.amount_excluding_vat()) {
        (Some(lines), Some(amount)) => Some(lines.minus(amount)),
        _ => None,
    };
    TotalsChecked { lines, difference }
}

/// The file of the invoice, byte for byte, with its name and its kind.
pub async fn read_invoice_file<L: InvoiceListing>(
    invoices: &L,
    id: InvoiceId,
) -> Result<Result<InvoiceFile, Refusal<ReadInvoiceOutcome>>, L::Error> {
    Ok(invoices
        .find_invoice_file(id)
        .await?
        .ok_or_else(|| unknown_invoice(id)))
}
