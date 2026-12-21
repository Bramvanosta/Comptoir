use std::collections::HashMap;

use comptoir_kernel::{
    Amount, CalendarDay, Name, Quantity, Ratio, Refusal, Sign, StationTime, Unit,
};

use super::article_ports::ArticleReading;
use super::invoice_ports::{InvoiceListing, ListedInvoice, VenueVat, in_the_order_listed};
use super::invoices::unknown_invoice_message;
use super::offer_ports::{OfferOfArticle, OfferReading};
use super::supplier_ports::SupplierReading;
use crate::domain::article::Article;
use crate::domain::invoice::{Invoice, InvoiceId, InvoiceLine, InvoiceLineId, LinePriceOutcome};
use crate::domain::invoice_file::InvoiceFile;
use crate::domain::invoice_line_link::{
    ArticleToCreate, InvoiceLineLink, LeftBy, LinkedBy, offer_converting, offers_of_the_supplier,
};
use crate::domain::invoice_line_price::{
    PriceInThePack, line_pack_for, line_pack_named, line_packs_in_one, pack_of_a_unit,
    price_in_the_pack, price_in_the_pack_with,
};
use crate::domain::invoice_line_proposal::ProposedKind;
use crate::domain::named;
use crate::domain::offer::{Offer, OfferId};
use crate::domain::offer_price::{PackDoesNotConvert, pack_in_the_unit_of};
use crate::domain::pack::{Pack, PackDescription};
use crate::domain::purchase_price::PurchasePrice;
use crate::domain::supplier::{Supplier, SupplierId};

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

/// How the price a line gives compares with the last price its offer has before the invoice's day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PriceCompared {
    /// The offer has no price before that day, or is to gain or to create: the line gives its
    /// first.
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

/// Who set the price an offer already has on the invoice's day, read from its source: the
/// recording would correct it, refuse the line or write nothing (decisions.md, "The choices of the
/// tickets of M5", 3; CPT-29.4).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SameDayPriceBy {
    /// This invoice, recorded: the price its recording wrote or corrected.
    ThisInvoice,
    /// Another invoice recorded, whose recording wrote or corrected it
    /// (`date_priced_by_an_invoice` at the recording), with its number, none when it has none or
    /// is gone since.
    AnotherInvoice {
        invoice: InvoiceId,
        number: Option<String>,
    },
    /// The person, typed by hand, its source none: the recording corrects it.
    Hand,
}

/// The price an offer already has on the invoice's day, and who set it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SameDayPrice {
    pub price: PurchasePrice,
    pub set_by: SameDayPriceBy,
}

/// What recording the price a line gives for an offer writes on the invoice's day, as
/// `record_invoice` writes it (CPT-29.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PriceOnTheDay {
    /// The offer has that price on that day already: nothing is written.
    Nothing,
    /// A price of the offer from the invoice's day: a first price, an offer gained or created, or
    /// a price that differs from the one the offer has on that day, set before it.
    Add,
    /// The price of that day typed by hand, or one this invoice gave, corrected to the line's.
    Correct(PurchasePrice),
    /// The price of that day another invoice recorded gave, at another price: the line is refused
    /// (`date_priced_by_an_invoice`).
    Refused { invoice: InvoiceId },
}

/// What recording `price` for an offer writes on `day` for the invoice `invoice`, given the
/// price the offer has on that day (its latest on or before it, `current_price_among`): nothing
/// when it is that price; a price from that day when the offer has none or one set before; the
/// correction of one of that day typed by hand or given by this invoice; refused when another
/// invoice gave it. The one rule of `record_invoice` and of `read_invoice`.
pub fn price_on_the_day(
    invoice: InvoiceId,
    current: Option<&PurchasePrice>,
    price: &Amount,
    day: &CalendarDay,
) -> PriceOnTheDay {
    let Some(current) = current else {
        return PriceOnTheDay::Add;
    };
    if current.amount() == price {
        return PriceOnTheDay::Nothing;
    }
    if current.date() != day {
        return PriceOnTheDay::Add;
    }
    match current.invoice_id() {
        Some(other) if other != invoice => PriceOnTheDay::Refused { invoice: other },
        _ => PriceOnTheDay::Correct(current.clone()),
    }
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
    /// Compared with the last price of the offer before the invoice's day.
    pub compared: PriceCompared,
    /// The price the offer already has on the invoice's day, if it has one.
    pub same_day: Option<SameDayPrice>,
    /// What the recording writes for it on the invoice's day.
    pub on_the_day: PriceOnTheDay,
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
    /// For a line to link, what links it at once to the article its reading proposed; none for
    /// any other line.
    pub proposed: Option<LineProposed>,
}

/// What links a line to link to the article its reading proposed, at once (CPT-2 of the
/// acceptance of 0.3.0-rc.1): an article of the station of that name without an offer of the
/// invoice's supplier, which gains one in the pack proposed; else the article another line of the
/// invoice creates of that name, which this line gives a second offer in the pack proposed. Each
/// with what the line gives in that pack, none without a pack proposed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineProposed {
    /// The article of the station of the name the line proposes, the article proposed or else the
    /// name of its proposal, with the pack its offer would have.
    Existing {
        article: Article,
        pack: Option<Pack>,
        priced: Option<Result<LinePriced, LineNotPriced>>,
    },
    /// The article another line creates under the name the line's proposal gives, with the pack
    /// this line's offer would have.
    CreatedBy {
        line_id: InvoiceLineId,
        article: ArticleToCreate,
        pack: Option<Pack>,
        priced: Option<Result<LinePriced, LineNotPriced>>,
    },
}

impl LineRead {
    /// Whether recording the invoice writes a price for the line, as `record_invoice` writes it: a
    /// line linked to an offer whose price the invoice's day adds or corrects, an offer gained, an
    /// article created; not a price the day has already, nor one another invoice gave that day,
    /// nor a line left, to link, without its price or given twice.
    pub fn writes_a_price(&self) -> bool {
        if !self.offer_given_with.is_empty() {
            return false;
        }
        match &self.matched {
            LineMatched::Offer {
                priced: Ok(priced), ..
            }
            | LineMatched::ArticleToGainAnOffer {
                priced: Ok(priced), ..
            }
            | LineMatched::ToCreate {
                priced: Ok(priced), ..
            } => matches!(
                priced.on_the_day,
                PriceOnTheDay::Add | PriceOnTheDay::Correct(_)
            ),
            _ => false,
        }
    }
}

/// The total of the lines checked against the amount the venue's field holds: excluding VAT at a
/// venue subject to VAT, including it at one that is not, each line then with its VAT, as the
/// price of a line follows the venue (decisions.md, "The choices of the tickets of M5", 7). Said,
/// never corrected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TotalsChecked {
    /// The sum of the amounts of the lines, discounts below zero included, a line without an
    /// amount counted as its quantity times its unit price to the cent; at a venue not subject to
    /// VAT each with its VAT at its rate, rounded to the cent. None while a line has neither, or,
    /// at a venue not subject to VAT, no rate.
    pub lines: Option<Amount>,
    /// The total of the lines less the invoice's amount, excluding VAT or including it as the
    /// venue: zero when they agree, below zero when the lines are under it; none while either is
    /// missing.
    pub difference: Option<Amount>,
}

/// An invoice as it is read, with the price of one pack each of its lines gives at the venue, in
/// the order of its lines, or why the line gives none; each line as it is matched, and its totals
/// checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvoiceRead {
    pub invoice: Invoice,
    /// The invoice's supplier, none when it has none or the station no longer has it, its lines to
    /// link then with their supplier to choose.
    pub supplier: Option<Supplier>,
    /// Whether the venue is subject to VAT, which its prices and its totals follow.
    pub subject_to_vat: bool,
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
    L: SupplierReading<Error = <L as InvoiceListing>::Error>,
    V: VenueVat<Error = <L as InvoiceListing>::Error>,
{
    let Some(invoice) = ports.invoices.find_invoice(id).await? else {
        return Ok(Err(unknown_invoice(id)));
    };
    let subject_to_vat = ports.venue.venue_is_subject_to_vat().await?;
    let supplier = match invoice.supplier_id() {
        Some(supplier_id) => ports.invoices.find_supplier(supplier_id).await?,
        None => None,
    };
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
    let mut the_day = OfTheDay {
        day,
        supplier_id: supplier.as_ref().map(Supplier::id),
        numbers: HashMap::new(),
    };
    for (line, price) in invoice.lines().iter().zip(&prices_given) {
        let price = price.as_ref().map_err(|refused| refused.outcome);
        let line_matched =
            line_matched(ports.invoices, &invoice, line, price, &mut the_day).await?;
        matched.push(line_matched);
    }
    let mut lines = lines_read(&invoice, matched);
    // The article a line proposes is matched whether or not the invoice has a supplier: the
    // supplier decides only whether it has an offer of it already (CPT-27 of the acceptance of
    // 0.3.0-rc.2).
    for (at, line) in invoice.lines().iter().enumerate() {
        if !matches!(lines[at].matched, LineMatched::ToLink(_)) {
            continue;
        }
        let price = prices_given[at].as_ref().map_err(|refused| refused.outcome);
        lines[at].proposed = line_proposed(
            ports.invoices,
            &invoice,
            line,
            price,
            the_day.supplier_id,
            &the_day.day,
        )
        .await?;
    }
    let totals = totals_checked(&invoice, subject_to_vat);
    Ok(Ok(InvoiceRead {
        invoice,
        supplier,
        subject_to_vat,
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

/// A line priced in the pack of an offer it gives, to gain or to create: its price and its
/// quantity brought from the pack it prints to that pack, as for an offer, its first price. A
/// line printed in a unit, 10 kg at 3,40 €, gives a pack of 5 kg at 17,00 €, 2 packs.
fn priced_in_its_own_pack(
    price: Result<&Amount, LinePriceOutcome>,
    line: &InvoiceLine,
    in_the_pack: impl FnOnce(Option<&Quantity>, &Amount) -> Result<PriceInThePack, PackDoesNotConvert>,
    pack_in_the_reference: Option<Quantity>,
    per: Quantity,
) -> Result<LinePriced, LineNotPriced> {
    let price = price.map_err(LineNotPriced::Price)?;
    let line_pack = line.pack_name().and_then(pack_of_a_unit);
    let in_the_pack =
        in_the_pack(line_pack.as_ref(), price).map_err(LineNotPriced::PackDoesNotConvert)?;
    Ok(LinePriced {
        unit_price: per_reference(&in_the_pack.price, pack_in_the_reference),
        per,
        compared: PriceCompared::First,
        same_day: None,
        on_the_day: PriceOnTheDay::Add,
        price: in_the_pack.price,
        packs: in_the_pack.packs,
    })
}

/// What the lines of one invoice are read on: its day, its supplier, none when the station no
/// longer has it, and the number of each other invoice that priced an offer on that day, read once.
struct OfTheDay {
    day: CalendarDay,
    supplier_id: Option<SupplierId>,
    numbers: HashMap<InvoiceId, Option<String>>,
}

/// Who set a price of the invoice's day, by its source: this invoice or another whose recording
/// wrote or corrected it, with its number, read once for every line, else the person, by hand
/// (glossary, "Purchase price").
async fn same_day_price<L: InvoiceListing>(
    stored: &L,
    invoice: &Invoice,
    price: PurchasePrice,
    numbers: &mut HashMap<InvoiceId, Option<String>>,
) -> Result<SameDayPrice, L::Error> {
    let set_by = match price.invoice_id() {
        None => SameDayPriceBy::Hand,
        Some(source) if source == invoice.id() => SameDayPriceBy::ThisInvoice,
        Some(source) => {
            let number = match numbers.get(&source) {
                Some(number) => number.clone(),
                None => {
                    let number = stored
                        .find_invoice(source)
                        .await?
                        .and_then(|other| other.number().map(str::to_string));
                    numbers.insert(source, number.clone());
                    number
                }
            };
            SameDayPriceBy::AnotherInvoice {
                invoice: source,
                number,
            }
        }
    };
    Ok(SameDayPrice { price, set_by })
}

/// What a line is linked to, read with the articles and the offers on the day.
async fn line_matched<L>(
    stored: &L,
    invoice: &Invoice,
    line: &InvoiceLine,
    price: Result<&Amount, LinePriceOutcome>,
    the_day: &mut OfTheDay,
) -> Result<LineMatched, <L as InvoiceListing>::Error>
where
    L: InvoiceListing + ArticleReading<Error = <L as InvoiceListing>::Error>,
    L: OfferReading<Error = <L as InvoiceListing>::Error>,
{
    let day = &the_day.day;
    Ok(match line.link() {
        InvoiceLineLink::ToLink => {
            LineMatched::ToLink(why_to_link(stored, the_day.supplier_id, line, day).await?)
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
            let price_of = |offers: &[OfferOfArticle]| {
                offers
                    .iter()
                    .find(|kept| kept.offer.id() == *offer_id)
                    .and_then(|kept| kept.current_price.clone())
            };
            // Compared with the last price before the day; one of the day is said apart.
            let before = price_of(
                &stored
                    .offers_of_article(article.id(), &day.previous())
                    .await?,
            );
            let current = price_of(&offers);
            let same_day = match current.clone().filter(|price| price.date() == day) {
                Some(price) => {
                    Some(same_day_price(stored, invoice, price, &mut the_day.numbers).await?)
                }
                None => None,
            };
            let day = &the_day.day;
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
                    compared: compared(&in_the_pack.price, before.as_ref()),
                    on_the_day: price_on_the_day(
                        invoice.id(),
                        current.as_ref(),
                        &in_the_pack.price,
                        day,
                    ),
                    same_day,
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
            let all = offers_in(&stored.offers_of_article(article.id(), day).await?);
            let named = line_pack_named(line.pack_name(), &all);
            let priced = priced_in_its_own_pack(
                price,
                line,
                |unit, price| {
                    let line_pack = unit.or(named.as_ref()).filter(|size| *size != pack.size());
                    price_in_the_pack(&article, pack.size(), line_pack, price, line.quantity())
                },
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
            let in_the_pack = |unit: Option<&Quantity>, price: &Amount| {
                price_in_the_pack_with(&[], to_create.pack.size(), unit, price, line.quantity())
            };
            LineMatched::ToCreate {
                priced: priced_in_its_own_pack(price, line, in_the_pack, pack, per),
                article: to_create.clone(),
            }
        }
    })
}

/// The pack of the offer a line proposes, of the size proposed, in the container proposed, else
/// in the line's pack unless it is a unit; none without a size proposed.
fn pack_proposed(line: &InvoiceLine) -> Option<Pack> {
    let proposal = line.proposal()?;
    let size = proposal.pack_size.clone()?;
    let name = proposal.pack_name.clone().or_else(|| {
        line.pack_name()
            .filter(|name| pack_of_a_unit(name).is_none())
            .map(str::to_string)
    });
    Pack::define(PackDescription { size, name }).ok()
}

/// What links a line to link at once to the article its reading proposed (`LineProposed`): none
/// for a charge or a discount, and none when no article of the station has its name, or one has
/// it with an offer of the supplier, and no other line creates it. An invoice without a supplier
/// proposes the article of the station of that name all the same, its offer to add once the
/// supplier is chosen.
async fn line_proposed<L>(
    stored: &L,
    invoice: &Invoice,
    line: &InvoiceLine,
    price: Result<&Amount, LinePriceOutcome>,
    supplier_id: Option<SupplierId>,
    day: &CalendarDay,
) -> Result<Option<LineProposed>, <L as InvoiceListing>::Error>
where
    L: InvoiceListing + ArticleReading<Error = <L as InvoiceListing>::Error>,
    L: OfferReading<Error = <L as InvoiceListing>::Error>,
{
    let proposal = line.proposal();
    if proposal.is_some_and(|proposal| proposal.kind != ProposedKind::Article) {
        return Ok(None);
    }
    let pack = pack_proposed(line);
    let names = [
        line.article_proposed()
            .and_then(|name| Name::parse(name, named::OF_AN_ARTICLE).ok()),
        proposal.and_then(|proposal| proposal.name.clone()),
    ];
    for name in names.iter().flatten() {
        let Some(article) = stored.find_article_by_name(name).await? else {
            continue;
        };
        let all = offers_in(&stored.offers_of_article(article.id(), day).await?);
        if supplier_id
            .is_some_and(|supplier_id| !offers_of_the_supplier(&all, supplier_id).is_empty())
        {
            return Ok(None);
        }
        let priced = pack.as_ref().map(|pack| {
            let named = line_pack_named(line.pack_name(), &all);
            priced_in_its_own_pack(
                price,
                line,
                |unit, price| {
                    let line_pack = unit.or(named.as_ref()).filter(|size| *size != pack.size());
                    price_in_the_pack(&article, pack.size(), line_pack, price, line.quantity())
                },
                pack_in_the_unit_of(&article, pack.size()).ok(),
                article.unit().reference_quantity(),
            )
        });
        return Ok(Some(LineProposed::Existing {
            article,
            pack,
            priced,
        }));
    }
    let Some(name) = proposal.and_then(|proposal| proposal.name.as_ref()) else {
        return Ok(None);
    };
    let created = invoice.lines().iter().find_map(|other| match other.link() {
        InvoiceLineLink::ToCreate(to_create)
            if other.id() != line.id() && to_create.name.is_same_as(name) =>
        {
            Some((other.id(), to_create))
        }
        _ => None,
    });
    let Some((line_id, to_create)) = created else {
        return Ok(None);
    };
    let priced = pack.as_ref().map(|pack| {
        let per = to_create.unit.reference_quantity();
        let in_the_reference = pack.size().in_unit(per.unit(), None).ok();
        let in_the_pack = |unit: Option<&Quantity>, price: &Amount| {
            price_in_the_pack_with(&[], pack.size(), unit, price, line.quantity())
        };
        priced_in_its_own_pack(price, line, in_the_pack, in_the_reference, per)
    });
    Ok(Some(LineProposed::CreatedBy {
        line_id,
        article: to_create.clone(),
        pack,
        priced,
    }))
}

/// What reading the price of a first offer goes through, outside any unit: the invoices, and
/// whether the venue is subject to VAT, which the price of the line follows.
pub struct PriceOfAFirstOfferPorts<'a, L, V> {
    pub invoices: &'a L,
    pub venue: &'a V,
}

/// The price the line of an invoice gives a first offer in a pack of the size given, of an article
/// dosed in the unit given, as the form that creates its article shows it before it is sent: none
/// while the line has no price, or the pack converts to neither the line's nor that unit.
pub async fn price_of_a_first_offer<L, V>(
    ports: PriceOfAFirstOfferPorts<'_, L, V>,
    invoice_id: InvoiceId,
    line_id: InvoiceLineId,
    unit: Unit,
    pack_size: Quantity,
) -> Result<Result<Option<LinePriced>, Refusal<ReadInvoiceOutcome>>, L::Error>
where
    L: InvoiceListing,
    V: VenueVat<Error = L::Error>,
{
    let Some(invoice) = ports.invoices.find_invoice(invoice_id).await? else {
        return Ok(Err(unknown_invoice(invoice_id)));
    };
    let Some(line) = invoice.line(line_id) else {
        return Ok(Ok(None));
    };
    if pack_size.value().sign() != Sign::Positive {
        return Ok(Ok(None));
    }
    let subject_to_vat = ports.venue.venue_is_subject_to_vat().await?;
    let price = line.price_given(subject_to_vat);
    let price = price.as_ref().map_err(|refused| refused.outcome);
    let per = unit.reference_quantity();
    let in_the_reference = pack_size.in_unit(per.unit(), None).ok();
    let in_the_pack = |printed: Option<&Quantity>, price: &Amount| {
        price_in_the_pack_with(&[], &pack_size, printed, price, line.quantity())
    };
    Ok(Ok(priced_in_its_own_pack(
        price,
        line,
        in_the_pack,
        in_the_reference,
        per,
    )
    .ok()))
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

/// The offer a line gives a price to: one kept, or one an article gains in a pack.
#[derive(PartialEq)]
enum GivenTo {
    Offer(OfferId),
    Article(crate::domain::article::ArticleId, Pack),
}

/// Each line read, with the other lines linked to its offer, or gaining the same offer: one
/// article in one pack.
fn lines_read(invoice: &Invoice, matched: Vec<LineMatched>) -> Vec<LineRead> {
    let offer_of = |matched: &LineMatched| -> Option<GivenTo> {
        match matched {
            LineMatched::Offer { offer, .. } => Some(GivenTo::Offer(offer.id())),
            LineMatched::ArticleToGainAnOffer { article, pack, .. } => {
                Some(GivenTo::Article(article.id(), pack.clone()))
            }
            _ => None,
        }
    };
    let offers: Vec<Option<GivenTo>> = matched.iter().map(offer_of).collect();
    invoice
        .lines()
        .iter()
        .zip(matched)
        .enumerate()
        .map(|(at, (line, matched))| {
            let offer_given_with = match &offers[at] {
                None => Vec::new(),
                Some(given) => invoice
                    .lines()
                    .iter()
                    .zip(&offers)
                    .enumerate()
                    .filter(|(other, (_, of))| *other != at && of.as_ref() == Some(given))
                    .map(|(_, (other, _))| other.id())
                    .collect(),
            };
            LineRead {
                line_id: line.id(),
                matched,
                amount_agrees: line.amount_agrees(),
                offer_given_with,
                proposed: None,
            }
        })
        .collect()
}

/// The total of the lines and its difference with the amount the venue's field holds: excluding
/// VAT at a venue subject to VAT; including it at one that is not, each line then with its VAT.
fn totals_checked(invoice: &Invoice, subject_to_vat: bool) -> TotalsChecked {
    let amount_of = |line: &InvoiceLine| -> Option<Amount> {
        let amount = line.amount().cloned().or_else(|| {
            let (quantity, unit_price) = (line.quantity()?, line.unit_price()?);
            Some(Amount::of_cents(
                unit_price.times(quantity).rounded_to_cents(),
            ))
        })?;
        if subject_to_vat {
            return Some(amount);
        }
        let rate = line.vat_rate()?;
        let with_its_vat = amount.times(&Ratio::one().plus(&rate.times(&Ratio::of(1, 100))));
        Some(Amount::of_cents(with_its_vat.rounded_to_cents()))
    };
    let lines = invoice
        .lines()
        .iter()
        .map(amount_of)
        .try_fold(Amount::zero(), |sum, amount| Some(sum.plus(&amount?)));
    let amount = if subject_to_vat {
        invoice.amount_excluding_vat()
    } else {
        invoice.amount_including_vat()
    };
    let difference = match (&lines, amount) {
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
