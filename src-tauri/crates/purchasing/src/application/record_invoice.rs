//! The recording of an invoice reviewed (CPT-29.4): in one write unit of its actor, whose entries
//! carry the source `invoice`, the invoice recorded as the lead of the write, each price its lines
//! give that differs from the one its offer has that day as a dated price of that offer from the
//! invoice's date, a price typed by hand that day corrected, each article to create with its first
//! offer and its first price, an offer of the invoice's supplier on an article linked without one,
//! and the label of each line linked or left confirmed for that supplier. The preferred offer of an
//! article never moves, but that of an article created, which is its first (decisions.md, "The
//! choices of the tickets of M5", 3 to 7 and 9).

use comptoir_journal::{Actor, Entries, Outcome, Source, WriteFailure, WriteUnit};
use comptoir_kernel::{Amount, CalendarDay, IdGenerator, Quantity, Refusal, Sign, StationTime};

use super::add_offer::{self, AddOfferOutcome};
use super::add_purchase_price::{self, AddPurchasePriceOutcome};
use super::article_ports::{ArticleAddition, ArticleRepository};
use super::create_article::{self, CreateArticleOutcome};
use super::invoice_lines::InvoiceLineMatching;
use super::invoice_ports::{InvoiceRepository, VenueVat};
use super::invoice_writes::{JOURNALED_LABEL, LABEL_FIELDS, LabelField, invoice_changed};
use super::invoices::unknown_invoice_message;
use super::offer_ports::OfferRepository;
use super::offer_writes::offers_and_variants_for_change_of;
use super::purchase_price_ports::{PurchasePriceFault, PurchasePriceRepository};
use super::purchase_price_writes::{JOURNALED_PURCHASE_PRICE, price_for_change};
use super::read_invoices::{PriceOnTheDay, price_on_the_day};
use super::supplier_ports::SupplierRepository;
use super::variant_writes::write_variants_with_their_entries;
use crate::domain::article::{Article, ArticleDescription};
use crate::domain::invoice::{Invoice, InvoiceId, InvoiceLine, InvoiceLineId, InvoiceState};
use crate::domain::invoice_line_link::{
    ArticleToCreate, InvoiceLineLink, LabelConfirmed, LabelLink, LinkedBy, VariantOfALine,
    variant_named,
};
use crate::domain::invoice_line_price::{
    PriceInThePack, line_pack_for, line_pack_named, pack_of_a_unit, price_in_the_pack,
    price_in_the_pack_with,
};
use crate::domain::offer::{Offer, OfferDescription, OfferId, OfferVariant, VariantsOutcome};
use crate::domain::offer_details::{MAXIMUM_DETAIL_LENGTH, OfferDetails};
use crate::domain::offer_price::{PackDoesNotConvert, pack_in_the_unit_of};
use crate::domain::pack::Pack;
use crate::domain::purchase_price::{PurchasePrice, PurchasePriceDescription, current_price_among};
use crate::domain::supplier::SupplierId;
use crate::domain::variant::{Variant, VariantDescription, VariantId};

/// Why recording an invoice is refused: nothing is written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordInvoiceOutcome {
    /// `unknown_invoice`: no invoice has the identifier.
    UnknownInvoice,
    /// `invoice_to_read`: the invoice is not read yet.
    InvoiceToRead,
    /// `invoice_recorded`: the invoice is recorded already.
    InvoiceRecorded,
    /// `supplier_missing`: the invoice has no supplier, or one the station no longer has.
    SupplierMissing,
    /// `invalid_date`: the invoice has no date, or is dated after today at the venue.
    InvalidDate,
    /// `invoice_already_recorded`: the supplier's invoice of that number is recorded, on that day
    /// at the venue.
    InvoiceAlreadyRecorded { invoice: InvoiceId, on: CalendarDay },
    /// `lines_to_link`: these lines are still to link, or what they were linked to is gone.
    LinesToLink { lines: Vec<InvoiceLineId> },
    /// `line_price_missing`: the line linked has no unit price.
    LinePriceMissing { line: InvoiceLineId },
    /// `vat_rate_missing`: at a venue not subject to VAT, the line linked has no VAT rate.
    VatRateMissing { line: InvoiceLineId },
    /// `pack_does_not_convert`: the pack of the line does not convert to the pack of its offer.
    PackDoesNotConvert {
        line: InvoiceLineId,
        missing: PackDoesNotConvert,
    },
    /// `pack_does_not_convert`: the pack of the offer the line gains does not convert to the unit
    /// of its article, which changed its dose since the line was linked (CPT-6, 2026-12-23).
    PackNotInTheUnitOfItsArticle {
        line: InvoiceLineId,
        missing: PackDoesNotConvert,
    },
    /// `offer_given_twice`: these lines give one offer, or gain one article the same offer.
    OfferGivenTwice { lines: Vec<InvoiceLineId> },
    /// `date_priced_by_an_invoice`: the offer of the line has a price of the invoice's day that
    /// another invoice recorded gave, at another price.
    DatePricedByAnInvoice {
        line: InvoiceLineId,
        invoice: InvoiceId,
    },
    /// The article a line creates is refused: its name is used since it was marked.
    Article(CreateArticleOutcome),
    /// The offer a line gives an article is refused.
    Offer(AddOfferOutcome),
    /// The price a line gives is refused: a price below zero.
    Price(AddPurchasePriceOutcome),
}

impl RecordInvoiceOutcome {
    /// Its word on the wire.
    pub fn word(&self) -> &'static str {
        match self {
            Self::UnknownInvoice => "unknown_invoice",
            Self::InvoiceToRead => "invoice_to_read",
            Self::InvoiceRecorded => "invoice_recorded",
            Self::SupplierMissing => "supplier_missing",
            Self::InvalidDate => "invalid_date",
            Self::InvoiceAlreadyRecorded { .. } => "invoice_already_recorded",
            Self::LinesToLink { .. } => "lines_to_link",
            Self::LinePriceMissing { .. } => "line_price_missing",
            Self::VatRateMissing { .. } => "vat_rate_missing",
            Self::PackDoesNotConvert { .. } | Self::PackNotInTheUnitOfItsArticle { .. } => {
                "pack_does_not_convert"
            }
            Self::OfferGivenTwice { .. } => "offer_given_twice",
            Self::DatePricedByAnInvoice { .. } => "date_priced_by_an_invoice",
            Self::Article(CreateArticleOutcome::NameAlreadyUsed { .. }) => "name_already_used",
            Self::Article(_) => "invalid_article",
            Self::Offer(_) => "invalid_offer",
            Self::Price(_) => "invalid_amount",
        }
    }
}

/// What recording an invoice goes through: the write unit, whose entries the use case gives the
/// source `invoice` itself, whether the venue is subject to VAT, which the price of each line
/// follows, what gives the identifiers of what it creates, and the time at the station, whose
/// today is the latest day an invoice may be dated.
pub struct RecordInvoicePorts<'a, U, V> {
    pub writes: &'a U,
    pub venue: &'a V,
    pub ids: &'a dyn IdGenerator,
    pub station_time: &'a dyn StationTime,
}

/// The invoice a person records, and who records it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordInvoiceRequest {
    pub invoice_id: InvoiceId,
    pub actor: Actor,
}

type Recording = Result<Invoice, Refusal<RecordInvoiceOutcome>>;

fn refused(outcome: RecordInvoiceOutcome, message: String) -> Outcome<Recording> {
    Outcome::Undo(Err(Refusal { outcome, message }))
}

/// What a line linked gives, priced in the pack of its offer.
enum Given {
    /// A price of an offer of the supplier.
    Offer { offer_id: OfferId, price: Amount },
    /// An offer of the supplier an article gains in the line's pack, with its first price, in the
    /// variant of the line and with the details its reading gave.
    Gain {
        article: Article,
        pack: Pack,
        price: Amount,
        variant: Option<VariantOfALine>,
        details: Box<OfferDetails>,
    },
    /// An article to create, with its first offer and its first price.
    Create {
        to_create: ArticleToCreate,
        price: Amount,
    },
}

/// Why a line linked gives no price.
enum NotGiven {
    /// To link, or what it was linked to is gone.
    ToLink,
    Refused(RecordInvoiceOutcome),
}

/// Records an invoice reviewed, in one unit whose entries all carry the source `invoice`, which
/// the use case gives them itself, the invoice its lead: refused, nothing written, `unknown_invoice`,
/// `invoice_to_read`, `invoice_recorded`, `supplier_missing` without a supplier, `invalid_date`
/// without a date or dated after today at the venue, `invoice_already_recorded` when the
/// supplier's invoice of that number is recorded, naming the day it was, `lines_to_link` while a
/// line is to link, `line_price_missing` or `vat_rate_missing` for a line linked without its
/// price, `pack_does_not_convert`, `offer_given_twice` naming the lines of one offer, and
/// `date_priced_by_an_invoice` when the price of the offer that day came from another invoice at
/// another price. Each line linked to an offer writes its price when it differs from the one its
/// offer has that day, a price of that day typed by hand being corrected, its source the invoice;
/// a line to gain an offer adds it, not preferred unless the article had none; a line to create
/// creates its article, its first offer and its price; the label of every line linked or left is
/// confirmed for the supplier. Gives the invoice recorded, each line created or gaining an offer
/// now linked to that offer.
pub async fn record_invoice<U, V>(
    ports: RecordInvoicePorts<'_, U, V>,
    request: RecordInvoiceRequest,
) -> Result<Recording, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: InvoiceRepository<Error = U::Error>
        + InvoiceLineMatching<Error = U::Error>
        + ArticleRepository<Error = U::Error>
        + OfferRepository<Error = U::Error>
        + PurchasePriceRepository<Error = U::Error>
        + SupplierRepository<Error = U::Error>,
    V: VenueVat<Error = U::Error>,
{
    let RecordInvoiceRequest { invoice_id, actor } = request;
    let subject_to_vat = ports
        .venue
        .venue_is_subject_to_vat()
        .await
        .map_err(WriteFailure::Failed)?;
    let today = ports.station_time.today();
    let (ids, station_time) = (ports.ids, ports.station_time);
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        // A recording always starts from the invoice: the use case says it, not its caller.
        entries.from_source(Source::Invoice);
        let Some(invoice) = stores.find_invoice_for_change(invoice_id).await? else {
            let message = unknown_invoice_message(invoice_id);
            return Ok(refused(RecordInvoiceOutcome::UnknownInvoice, message));
        };
        let (supplier_id, day) = match reviewed(stores, &invoice, &today, station_time).await? {
            Ok(reviewed) => reviewed,
            Err(refusal) => return Ok(Outcome::Undo(Err(refusal))),
        };
        // Every line is read: a line to link refuses the recording before the first line refused,
        // wherever it is.
        let mut given = Vec::with_capacity(invoice.lines().len());
        let mut to_link = Vec::new();
        let mut first_refused = None;
        for line in invoice.lines() {
            match line_given(stores, supplier_id, line, subject_to_vat).await? {
                Ok(line_gives) => given.push((line, line_gives)),
                Err(NotGiven::ToLink) => to_link.push(line.id()),
                Err(NotGiven::Refused(outcome)) => {
                    if first_refused.is_none() {
                        let message = said_of_the_line(&outcome, line);
                        first_refused = Some((outcome, message));
                    }
                }
            }
        }
        if to_link.is_empty()
            && let Some((outcome, message)) = first_refused
        {
            return Ok(refused(outcome, message));
        }
        if !to_link.is_empty() {
            let message = format!(
                "{} line(s) of the invoice are still to link: link each, create its article or \
                 leave it before the recording",
                to_link.len()
            );
            return Ok(refused(
                RecordInvoiceOutcome::LinesToLink { lines: to_link },
                message,
            ));
        }
        if let Some(lines) = offer_given_twice(&given) {
            let message =
                "two lines of the invoice give one offer: correct or leave one of them".to_string();
            return Ok(refused(
                RecordInvoiceOutcome::OfferGivenTwice { lines },
                message,
            ));
        }
        let mut on_the_day = Vec::with_capacity(given.len());
        for (line, line_gives) in &given {
            let Some(Given::Offer { offer_id, price }) = line_gives else {
                on_the_day.push(PriceOnTheDay::Add);
                continue;
            };
            match priced_that_day(stores, &invoice, *offer_id, price, &day).await? {
                PriceOnTheDay::Refused { invoice: other } => {
                    let number = stores
                        .find_invoice_for_change(other)
                        .await?
                        .and_then(|other| other.number().map(str::to_string))
                        .unwrap_or_else(|| other.to_string());
                    let message = format!(
                        "the line \"{}\": its offer has a price of {day} that the invoice {number} \
                         gave, at another price",
                        line.label()
                    );
                    let outcome = RecordInvoiceOutcome::DatePricedByAnInvoice {
                        line: line.id(),
                        invoice: other,
                    };
                    return Ok(refused(outcome, message));
                }
                asked => on_the_day.push(asked),
            }
        }
        let mut recorded = invoice.clone();
        // The articles the lines created so far: a next line of one of their names gives it
        // another offer.
        let mut created = Vec::new();
        let written = given.into_iter().zip(on_the_day);
        for ((line, line_gives), asked) in written {
            let Some(line_gives) = line_gives else {
                continue;
            };
            // A line linked to an article that prices an offer the article has is linked to it.
            let priced_offer = match (&line_gives, line.link()) {
                (Given::Offer { offer_id, .. }, InvoiceLineLink::Article { .. }) => Some(*offer_id),
                _ => None,
            };
            let writing = Writing {
                invoice: &invoice,
                supplier_id,
                day: &day,
                ids,
            };
            match writing
                .write(stores, entries, line_gives, asked, &mut created)
                .await?
            {
                Ok(Some(offer_id)) => {
                    let link = InvoiceLineLink::Offer {
                        offer_id,
                        by: LinkedBy::Person,
                    };
                    recorded = recorded
                        .with_line_linked(line.id(), link)
                        .unwrap_or_else(|| panic!("The invoice lost a line it had."));
                }
                Ok(None) => {
                    if let Some(offer_id) = priced_offer {
                        let link = InvoiceLineLink::Offer {
                            offer_id,
                            by: LinkedBy::Person,
                        };
                        recorded = recorded
                            .with_line_linked(line.id(), link)
                            .unwrap_or_else(|| panic!("The invoice lost a line it had."));
                    }
                }
                Err(refusal) => return Ok(Outcome::Undo(Err(refusal))),
            }
        }
        confirm_the_labels(stores, entries, supplier_id, &recorded, ids).await?;
        let at = entries.time();
        let change = invoice_changed(
            &invoice,
            &recorded.in_the_state(InvoiceState::Recorded {
                write: comptoir_journal::WriteId::new(invoice_id.into()),
                at,
            }),
        );
        entries.record_lead(change);
        let write = entries
            .write()
            .unwrap_or_else(|| panic!("A write without its lead."));
        let recorded = recorded.in_the_state(InvoiceState::Recorded { write, at });
        if !stores.replace_invoice(&recorded).await? {
            let message = unknown_invoice_message(invoice_id);
            return Ok(refused(RecordInvoiceOutcome::UnknownInvoice, message));
        }
        Ok(Outcome::Commit(Ok(recorded)))
    };
    ports.writes.run(&actor, work).await
}

/// The supplier and the day of an invoice to record, or why it is refused before its lines are
/// read: not read, recorded, without a supplier, without a date or dated after today, or the
/// supplier's invoice of its number recorded.
async fn reviewed<S, E>(
    stores: &mut S,
    invoice: &Invoice,
    today: &CalendarDay,
    station_time: &dyn StationTime,
) -> Result<Result<(SupplierId, CalendarDay), Refusal<RecordInvoiceOutcome>>, E>
where
    S: InvoiceRepository<Error = E> + SupplierRepository<Error = E>,
{
    let refusal = |outcome, message: &str| {
        Ok(Err(Refusal {
            outcome,
            message: message.to_string(),
        }))
    };
    match invoice.state() {
        InvoiceState::ToRead { .. } => {
            return refusal(
                RecordInvoiceOutcome::InvoiceToRead,
                "the invoice is not read yet: it is recorded once read and reviewed",
            );
        }
        InvoiceState::Recorded { .. } => {
            return refusal(
                RecordInvoiceOutcome::InvoiceRecorded,
                "the invoice is recorded already",
            );
        }
        InvoiceState::ToReview => {}
    }
    let supplier = match invoice.supplier_id() {
        Some(supplier_id) => stores.find_supplier_for_change(supplier_id).await?,
        None => None,
    };
    let Some(supplier) = supplier else {
        return refusal(
            RecordInvoiceOutcome::SupplierMissing,
            "the invoice has no supplier: choose it before the recording",
        );
    };
    let Some(day) = invoice.date().copied() else {
        return refusal(
            RecordInvoiceOutcome::InvalidDate,
            "the invoice has no date: type the one it prints",
        );
    };
    if day.compare(today) == Sign::Positive {
        return Ok(Err(Refusal {
            outcome: RecordInvoiceOutcome::InvalidDate,
            message: format!("an invoice is dated today at the latest, {today}"),
        }));
    }
    if let Some(number) = invoice.number()
        && let Some(other) = stores.find_recorded_invoice(supplier.id(), number).await?
        && let InvoiceState::Recorded { at, .. } = other.state()
    {
        let on = station_time.at_the_station(*at).day;
        return Ok(Err(Refusal {
            outcome: RecordInvoiceOutcome::InvoiceAlreadyRecorded {
                invoice: other.id(),
                on,
            },
            message: format!(
                "the invoice {number} of {} is recorded already, on {on}",
                supplier.name().value()
            ),
        }));
    }
    Ok(Ok((supplier.id(), day)))
}

/// The message of a refusal of a line, naming it by its label.
fn said_of_the_line(outcome: &RecordInvoiceOutcome, line: &InvoiceLine) -> String {
    let label = line.label();
    match outcome {
        RecordInvoiceOutcome::LinePriceMissing { .. } => {
            format!("the line \"{label}\" has no unit price: type the one the invoice prints")
        }
        RecordInvoiceOutcome::VatRateMissing { .. } => format!(
            "the line \"{label}\" has no VAT rate, which its price includes at a venue not subject \
             to VAT: type the one the invoice prints"
        ),
        RecordInvoiceOutcome::PackDoesNotConvert {
            missing: PackDoesNotConvert { from, to },
            ..
        } => format!(
            "the pack of the line \"{label}\" does not convert to the pack of its offer: from \
             {from} to {to}"
        ),
        RecordInvoiceOutcome::PackNotInTheUnitOfItsArticle {
            missing: PackDoesNotConvert { from, to },
            ..
        } => format!(
            "the pack of the line \"{label}\" does not convert to the unit of its article: from \
             {from} to {to}"
        ),
        _ => format!("the line \"{label}\" is refused"),
    }
}

/// What a line gives, priced in the pack of its offer as `read_invoice` prices it: none for a line
/// left; to link while it is, or once what it was linked to is gone or no longer of the supplier.
async fn line_given<S, E>(
    stores: &mut S,
    supplier_id: SupplierId,
    line: &InvoiceLine,
    subject_to_vat: bool,
) -> Result<Result<Option<Given>, NotGiven>, E>
where
    S: ArticleRepository<Error = E> + OfferRepository<Error = E>,
{
    let id = line.id();
    let price_given = || {
        line.price_given(subject_to_vat).map_err(|refused| {
            NotGiven::Refused(match refused.outcome {
                crate::domain::invoice::LinePriceOutcome::LinePriceMissing => {
                    RecordInvoiceOutcome::LinePriceMissing { line: id }
                }
                crate::domain::invoice::LinePriceOutcome::VatRateMissing => {
                    RecordInvoiceOutcome::VatRateMissing { line: id }
                }
            })
        })
    };
    let not_converting =
        |missing| NotGiven::Refused(RecordInvoiceOutcome::PackDoesNotConvert { line: id, missing });
    let in_its_pack = |priced: Result<PriceInThePack, PackDoesNotConvert>| {
        priced.map(|priced| priced.price).map_err(not_converting)
    };
    Ok(match line.link() {
        InvoiceLineLink::ToLink => Err(NotGiven::ToLink),
        InvoiceLineLink::Left { .. } => Ok(None),
        InvoiceLineLink::Offer { offer_id, .. } => {
            let offer = stores.find_offer_for_change(*offer_id).await?;
            let Some(offer) = offer.filter(|offer| offer.supplier_id() == supplier_id) else {
                return Ok(Err(NotGiven::ToLink));
            };
            let Some(article) = stores.find_article_for_change(offer.article_id()).await? else {
                return Ok(Err(NotGiven::ToLink));
            };
            let offers = stores.list_offers_of_article(article.id()).await?;
            let price = match price_given() {
                Ok(price) => price,
                Err(refused) => return Ok(Err(refused)),
            };
            let line_pack = line_pack_for(line.pack_name(), &offer, &offers);
            let priced = price_in_the_pack(
                &article,
                offer.pack().size(),
                line_pack.as_ref(),
                &price,
                line.quantity(),
            );
            in_its_pack(priced).map(|price| {
                Some(Given::Offer {
                    offer_id: offer.id(),
                    price,
                })
            })
        }
        InvoiceLineLink::Article {
            article_id,
            pack,
            variant,
        } => {
            let Some(article) = stores.find_article_for_change(*article_id).await? else {
                return Ok(Err(NotGiven::ToLink));
            };
            let offers = stores.list_offers_of_article(article.id()).await?;
            // The offers of the variant the line names, which it may have lost since: to link.
            let offers: Vec<Offer> = match variant {
                Some(VariantOfALine::Existing(id)) => {
                    let variants = stores.list_variants_of_article(article.id()).await?;
                    if !variants.iter().any(|kept| kept.id() == *id) {
                        return Ok(Err(NotGiven::ToLink));
                    }
                    offers
                        .into_iter()
                        .filter(|offer| offer.variant_id() == Some(*id))
                        .collect()
                }
                Some(_) => Vec::new(),
                None => offers,
            };
            let price = match price_given() {
                Ok(price) => price,
                Err(refused) => return Ok(Err(refused)),
            };
            // The article may have gained an offer of the supplier since the line was linked,
            // from another invoice recorded meanwhile: the line prices it, the preferred first,
            // rather than add a second; to link when none of them converts.
            let mut of_the_supplier: Vec<&Offer> = offers
                .iter()
                .filter(|offer| offer.supplier_id() == supplier_id)
                .collect();
            if !of_the_supplier.is_empty() {
                of_the_supplier.sort_by_key(|offer| !offer.is_preferred());
                for offer in of_the_supplier {
                    let line_pack = line_pack_for(line.pack_name(), offer, &offers);
                    let priced = price_in_the_pack(
                        &article,
                        offer.pack().size(),
                        line_pack.as_ref(),
                        &price,
                        line.quantity(),
                    );
                    if let Ok(priced) = priced {
                        return Ok(Ok(Some(Given::Offer {
                            offer_id: offer.id(),
                            price: priced.price,
                        })));
                    }
                }
                return Ok(Err(NotGiven::ToLink));
            }
            // The article may have changed its dose since the line was linked (CPT-6): the pack
            // the line gains is checked again in the unit it is dosed in now.
            if let Err(missing) = pack_in_the_unit_of(&article, pack.size()) {
                return Ok(Err(NotGiven::Refused(
                    RecordInvoiceOutcome::PackNotInTheUnitOfItsArticle { line: id, missing },
                )));
            }
            let unit = line.pack_name().and_then(pack_of_a_unit);
            let named = line_pack_named(line.pack_name(), &offers);
            let line_pack: Option<&Quantity> = unit
                .as_ref()
                .or(named.as_ref())
                .filter(|size| *size != pack.size());
            let priced =
                price_in_the_pack(&article, pack.size(), line_pack, &price, line.quantity());
            let details = details_of_the_line(line, variant.is_none());
            in_its_pack(priced).map(|price| {
                Some(Given::Gain {
                    article,
                    pack: pack.clone(),
                    price,
                    variant: variant.clone(),
                    details: Box::new(details),
                })
            })
        }
        InvoiceLineLink::ToCreate(to_create) => {
            let price = match price_given() {
                Ok(price) => price,
                Err(refused) => return Ok(Err(refused)),
            };
            let unit = line.pack_name().and_then(pack_of_a_unit);
            let priced = price_in_the_pack_with(
                &[],
                to_create.pack.size(),
                unit.as_ref(),
                &price,
                line.quantity(),
            );
            in_its_pack(priced).map(|price| {
                Some(Given::Create {
                    to_create: to_create.clone(),
                    price,
                })
            })
        }
    })
}

/// The lines that give the first offer given twice, in the order of the invoice: two lines linked
/// to one offer, or gaining one article an offer in one pack; none when every offer is given once.
fn offer_given_twice(given: &[(&InvoiceLine, Option<Given>)]) -> Option<Vec<InvoiceLineId>> {
    #[derive(PartialEq)]
    enum To<'a> {
        Offer(OfferId),
        Article(
            crate::domain::article::ArticleId,
            &'a Pack,
            Option<&'a VariantOfALine>,
        ),
    }
    fn to(line_gives: &Option<Given>) -> Option<To<'_>> {
        match line_gives {
            Some(Given::Offer { offer_id, .. }) => Some(To::Offer(*offer_id)),
            Some(Given::Gain {
                article,
                pack,
                variant,
                ..
            }) => Some(To::Article(article.id(), pack, variant.as_ref())),
            _ => None,
        }
    }
    for (at, (_, first)) in given.iter().enumerate() {
        let Some(first) = to(first) else {
            continue;
        };
        let lines: Vec<InvoiceLineId> = given[at..]
            .iter()
            .filter(|(_, other)| to(other).as_ref() == Some(&first))
            .map(|(line, _)| line.id())
            .collect();
        if lines.len() > 1 {
            return Some(lines);
        }
    }
    None
}

/// What the price a line gives for an offer asks on the invoice's day, by the rule the reading
/// of the invoice shows (`price_on_the_day`).
async fn priced_that_day<S, E>(
    stores: &mut S,
    invoice: &Invoice,
    offer_id: OfferId,
    price: &Amount,
    day: &CalendarDay,
) -> Result<PriceOnTheDay, E>
where
    S: PurchasePriceRepository<Error = E>,
{
    let prices = stores.list_purchase_prices_of_offer(offer_id).await?;
    let current = current_price_among(&prices, day);
    Ok(price_on_the_day(invoice.id(), current, price, day))
}

/// What the writes of the lines of one invoice share.
struct Writing<'a> {
    invoice: &'a Invoice,
    supplier_id: SupplierId,
    day: &'a CalendarDay,
    ids: &'a dyn IdGenerator,
}

impl Writing<'_> {
    /// The price of the offer from the invoice's day, its source the invoice.
    fn price_of(
        &self,
        offer_id: OfferId,
        amount: &Amount,
    ) -> Result<PurchasePrice, Refusal<RecordInvoiceOutcome>> {
        PurchasePrice::define(PurchasePriceDescription {
            id: self.ids.new_id().into(),
            offer_id,
            date: *self.day,
            amount: amount.clone(),
            invoice_id: Some(self.invoice.id()),
        })
        .map_err(|refusal| Refusal {
            outcome: RecordInvoiceOutcome::Price(refusal.outcome.into()),
            message: refusal.message,
        })
    }

    /// The offer of the invoice's supplier an article gains, or an article created gets first, in
    /// the pack given: preferred only when the article has no offer (`ArticleOffers::add`).
    fn offer_of(
        &self,
        article: &Article,
        pack: &Pack,
        details: OfferDetails,
        variant: Option<VariantId>,
    ) -> Result<Offer, Refusal<RecordInvoiceOutcome>> {
        Offer::define(OfferDescription {
            id: self.ids.new_id().into(),
            article_id: article.id(),
            supplier_id: self.supplier_id,
            pack_size: pack.size().clone(),
            pack_name: pack.name().map(str::to_string),
            is_preferred: false,
            details,
            variant: variant.map(|id| OfferVariant {
                id,
                is_preferred: false,
            }),
        })
        .map_err(|refusal| {
            let refusal: Refusal<AddOfferOutcome> = super::offer_writes::refused(refusal);
            Refusal {
                outcome: RecordInvoiceOutcome::Offer(refusal.outcome),
                message: refusal.message,
            }
        })
    }

    /// Writes what a line gives with its entries, and gives the offer it added, which the line is
    /// linked to once recorded. An article to create of the name of one an earlier line created
    /// (`created`) gains its offer instead.
    async fn write<S, E>(
        &self,
        stores: &mut S,
        entries: &mut Entries,
        given: Given,
        asked: PriceOnTheDay,
        created: &mut Vec<Article>,
    ) -> Result<Result<Option<OfferId>, Refusal<RecordInvoiceOutcome>>, E>
    where
        S: ArticleRepository<Error = E>
            + OfferRepository<Error = E>
            + PurchasePriceRepository<Error = E>
            + SupplierRepository<Error = E>,
    {
        macro_rules! or_refused {
            ($done:expr) => {
                match $done {
                    Ok(done) => done,
                    Err(refusal) => return Ok(Err(refusal)),
                }
            };
        }
        match given {
            Given::Offer { offer_id, price } => {
                match asked {
                    PriceOnTheDay::Nothing => {}
                    PriceOnTheDay::Refused { .. } => {
                        panic!("A line refused for its price of the day is written.")
                    }
                    PriceOnTheDay::Add => {
                        let price = or_refused!(self.price_of(offer_id, &price));
                        or_refused!(add_price(stores, entries, &price).await?);
                    }
                    PriceOnTheDay::Correct(typed) => {
                        or_refused!(self.correct(stores, entries, &typed, price).await?);
                    }
                }
                Ok(Ok(None))
            }
            Given::Gain {
                article,
                pack,
                price,
                variant,
                details,
            } => {
                let variant = match variant {
                    None => None,
                    Some(VariantOfALine::Existing(id)) => Some(id),
                    Some(new) => Some(or_refused!(
                        self.variant_named(stores, entries, &article, &new).await?
                    )),
                };
                let offer = or_refused!(self.offer_of(&article, &pack, *details, variant));
                or_refused!(add_offer_of(stores, entries, &offer).await?);
                let price = or_refused!(self.price_of(offer.id(), &price));
                or_refused!(add_price(stores, entries, &price).await?);
                Ok(Ok(Some(offer.id())))
            }
            Given::Create { to_create, price } => {
                let earlier = created
                    .iter()
                    .find(|article| article.name().is_same_as(&to_create.name))
                    .cloned();
                let details = OfferDetails {
                    brand: to_create.brand.clone(),
                    range: to_create.range.clone(),
                    label: to_create.label.clone(),
                    link: None,
                    note: to_create.note.clone(),
                };
                let new = to_create.variant.clone().map(VariantOfALine::New);
                if let Some(article) = earlier {
                    let variant = match &new {
                        Some(new) => Some(or_refused!(
                            self.variant_named(stores, entries, &article, new).await?
                        )),
                        None => None,
                    };
                    let offer =
                        or_refused!(self.offer_of(&article, &to_create.pack, details, variant));
                    or_refused!(add_offer_of(stores, entries, &offer).await?);
                    let price = or_refused!(self.price_of(offer.id(), &price));
                    or_refused!(add_price(stores, entries, &price).await?);
                    return Ok(Ok(Some(offer.id())));
                }
                let article = or_refused!(
                    Article::define(ArticleDescription {
                        id: self.ids.new_id().into(),
                        name: to_create.name.value().to_string(),
                        article_type: to_create.article_type,
                        unit: to_create.unit,
                        piece_weight: None,
                        litre_weight: None,
                        icon: None,
                    })
                    .map_err(|refusal| Refusal {
                        outcome: RecordInvoiceOutcome::Article(refusal.outcome.into()),
                        message: refusal.message,
                    })
                );
                if create_article::add_with_its_entry(stores, entries, &article).await?
                    != Outcome::Commit(ArticleAddition::Added)
                {
                    return Ok(Err(Refusal {
                        outcome: RecordInvoiceOutcome::Article(
                            CreateArticleOutcome::NameAlreadyUsed { existing: None },
                        ),
                        message: format!(
                            "the name \"{}\" is used by an article since the line was marked to \
                             create it",
                            article.name().value()
                        ),
                    }));
                }
                let variant = match &new {
                    Some(new) => Some(or_refused!(
                        self.variant_named(stores, entries, &article, new).await?
                    )),
                    None => None,
                };
                let offer = or_refused!(self.offer_of(&article, &to_create.pack, details, variant));
                or_refused!(add_offer_of(stores, entries, &offer).await?);
                let price = or_refused!(self.price_of(offer.id(), &price));
                or_refused!(add_price(stores, entries, &price).await?);
                created.push(article);
                Ok(Ok(Some(offer.id())))
            }
        }
    }

    /// The variant of the article a line names by a new name (CPT-20 of the acceptance of
    /// 0.3.0-rc.2), written with its entries when the article lacks it: the one of that name the
    /// article has, maybe added by an earlier line of the invoice; else one added to its variants;
    /// else, for an article without variants, its first ones, its offers into the first
    /// (`create_variants`), or its first alone when it has no offer, as an article the recording
    /// created. Refused `variant_required` for an article that gained offers without variants
    /// since the line was linked to a single variant.
    async fn variant_named<S, E>(
        &self,
        stores: &mut S,
        entries: &mut Entries,
        article: &Article,
        new: &VariantOfALine,
    ) -> Result<Result<VariantId, Refusal<RecordInvoiceOutcome>>, E>
    where
        S: ArticleRepository<Error = E> + OfferRepository<Error = E>,
    {
        let Some(of_the_line) = new.new_name() else {
            let VariantOfALine::Existing(id) = new else {
                unreachable!("a variant without a new name is one the article has")
            };
            return Ok(Ok(*id));
        };
        let variants = stores.list_variants_of_article(article.id()).await?;
        if let Some(named) = variant_named(&variants, of_the_line) {
            return Ok(Ok(named.id()));
        }
        let variant_of = |name: &comptoir_kernel::Name| {
            Variant::define(VariantDescription {
                id: self.ids.new_id().into(),
                article_id: article.id(),
                name: name.value().to_string(),
                piece_weight: None,
                litre_weight: None,
            })
            .unwrap_or_else(|_| panic!("A name read as a variant's is refused."))
        };
        let Some(of_the_article) = offers_and_variants_for_change_of(stores, article.id()).await?
        else {
            return Ok(Err(Refusal {
                outcome: RecordInvoiceOutcome::Offer(AddOfferOutcome::UnknownArticle),
                message: format!("no article has the identifier {}", article.id()),
            }));
        };
        let added = variant_of(of_the_line);
        let has_offers = !stores
            .list_offers_of_article(article.id())
            .await?
            .is_empty();
        let to_write = if !variants.is_empty() {
            of_the_article.add_variant(&added)
        } else {
            match new {
                VariantOfALine::FirstVariants { of_its_offers, .. } if has_offers => {
                    let first = variant_of(of_its_offers);
                    of_the_article.create_variants(&first, &added)
                }
                _ if has_offers => Err(Refusal {
                    outcome: VariantsOutcome::ArticleWithoutVariants,
                    message: "the article has offers without variants since the line was linked: \
                              link it again"
                        .to_string(),
                }),
                _ => of_the_article.first_variant(&added),
            }
        };
        let to_write = match to_write {
            Ok(to_write) => to_write,
            Err(refusal) => {
                return Ok(Err(Refusal {
                    outcome: RecordInvoiceOutcome::Offer(AddOfferOutcome::VariantRequired),
                    message: refusal.message,
                }));
            }
        };
        write_variants_with_their_entries(stores, entries, &to_write).await?;
        Ok(Ok(added.id()))
    }

    /// Corrects a price of the invoice's day typed by hand to the price the line gives, its
    /// source the invoice, and records the fields that differ.
    async fn correct<S, E>(
        &self,
        stores: &mut S,
        entries: &mut Entries,
        typed: &PurchasePrice,
        amount: Amount,
    ) -> Result<Result<(), Refusal<RecordInvoiceOutcome>>, E>
    where
        S: ArticleRepository<Error = E>
            + OfferRepository<Error = E>
            + PurchasePriceRepository<Error = E>,
    {
        let Some(before) = price_for_change(stores, typed.id()).await? else {
            return Err(stores.purchase_price_fault(PurchasePriceFault::NotReplaced(typed.id())));
        };
        let correction = match before.corrected_by_the_invoice(amount, self.invoice.id()) {
            Ok(correction) => correction,
            Err(refusal) => {
                return Ok(Err(Refusal {
                    outcome: RecordInvoiceOutcome::Price(AddPurchasePriceOutcome::InvalidAmount),
                    message: refusal.message,
                }));
            }
        };
        if !stores.replace_purchase_price(&correction.price).await? {
            return Err(stores.purchase_price_fault(PurchasePriceFault::NotReplaced(typed.id())));
        }
        entries.record(JOURNALED_PURCHASE_PRICE.changed(
            typed.id().to_string(),
            &correction.changed_fields,
            &before,
            &correction.price,
        ));
        Ok(Ok(()))
    }
}

/// The details of the offer a line gives an article of the station, as its reading gave them
/// (CPT-20 of the acceptance of 0.3.0-rc.2): its brand, its range, its label and its note; the
/// variant it read goes into its range when the offer takes none, the person keeping the article
/// without variants ("Garder sans variante"), when both fit.
fn details_of_the_line(line: &InvoiceLine, without_variant: bool) -> OfferDetails {
    let Some(proposal) = line.proposal() else {
        return OfferDetails::default();
    };
    let range = match (&proposal.range, &proposal.variant) {
        (range, Some(variant)) if without_variant => {
            let with = match range {
                Some(range) => format!("{range}, {}", variant.value()),
                None => variant.value().to_string(),
            };
            Some(with)
                .filter(|with| with.chars().count() <= MAXIMUM_DETAIL_LENGTH)
                .or_else(|| range.clone())
        }
        (range, _) => range.clone(),
    };
    OfferDetails {
        brand: proposal.brand.clone(),
        range,
        label: proposal.label.clone(),
        link: None,
        note: proposal.note(),
    }
}

/// Adds a price with its entry, or the refusal of its addition.
async fn add_price<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    price: &PurchasePrice,
) -> Result<Result<(), Refusal<RecordInvoiceOutcome>>, E>
where
    S: ArticleRepository<Error = E>
        + OfferRepository<Error = E>
        + PurchasePriceRepository<Error = E>,
{
    Ok(
        match add_purchase_price::add_with_its_entry(stores, entries, price).await? {
            Outcome::Commit(Ok(_)) => Ok(()),
            Outcome::Commit(Err(refusal)) | Outcome::Undo(Err(refusal)) => Err(Refusal {
                outcome: RecordInvoiceOutcome::Price(refusal.outcome),
                message: refusal.message,
            }),
            Outcome::Undo(Ok(_)) => Ok(()),
        },
    )
}

/// Adds an offer with its entry, or the refusal of its addition.
async fn add_offer_of<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    offer: &Offer,
) -> Result<Result<(), Refusal<RecordInvoiceOutcome>>, E>
where
    S: ArticleRepository<Error = E> + SupplierRepository<Error = E> + OfferRepository<Error = E>,
{
    Ok(
        match add_offer::add_with_its_entry(stores, entries, offer).await? {
            Outcome::Commit(Ok(_)) => Ok(()),
            Outcome::Commit(Err(refusal)) | Outcome::Undo(Err(refusal)) => Err(Refusal {
                outcome: RecordInvoiceOutcome::Offer(refusal.outcome),
                message: refusal.message,
            }),
            Outcome::Undo(Ok(_)) => Ok(()),
        },
    )
}

/// Confirms for the supplier the label of each line of the invoice recorded linked to an offer or
/// left, in the place of the label confirmed before, under its identifier: what it links changed,
/// or a label first confirmed; a label that links what it linked already writes nothing. A line
/// without a label confirms none: no later line is matched by the absence of a label.
async fn confirm_the_labels<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    supplier_id: SupplierId,
    recorded: &Invoice,
    ids: &dyn IdGenerator,
) -> Result<(), E>
where
    S: InvoiceLineMatching<Error = E>,
{
    let mut labels = stores.labels_confirmed_for(supplier_id).await?;
    for line in recorded
        .lines()
        .iter()
        .filter(|line| !line.label().is_empty())
    {
        let link = match line.link() {
            InvoiceLineLink::Offer { offer_id, .. } => LabelLink::Offer(*offer_id),
            InvoiceLineLink::Left { .. } => LabelLink::Left,
            _ => continue,
        };
        let before = labels.iter().position(|kept| kept.label == line.label());
        match before {
            Some(at) if labels[at].link == link => {}
            Some(at) => {
                let changed = LabelConfirmed {
                    link,
                    ..labels[at].clone()
                };
                stores.keep_label_confirmed(&changed).await?;
                entries.record(JOURNALED_LABEL.changed(
                    changed.id.to_string(),
                    &[LabelField::Offer],
                    &labels[at],
                    &changed,
                ));
                labels[at] = changed;
            }
            None => {
                let confirmed = LabelConfirmed {
                    id: ids.new_id().into(),
                    supplier_id,
                    label: line.label().to_string(),
                    link,
                };
                stores.keep_label_confirmed(&confirmed).await?;
                entries.record(JOURNALED_LABEL.created(
                    confirmed.id.to_string(),
                    &LABEL_FIELDS,
                    &confirmed,
                ));
                labels.push(confirmed);
            }
        }
    }
    Ok(())
}
