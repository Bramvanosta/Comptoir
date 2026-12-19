//! The operations of an invoice reviewed (CPT-29.14): the invoice read for its screen, every word
//! written here (`M5-lecture`, `M5-ligne-inconnue`): its lines with what each is linked to, its
//! price and how it compares, the price of the invoice's day and the offer given twice, its totals,
//! and when it was last read with what its readings cost; the picture of the first page of its file
//! and the file opened in Aperçu; and what a person changes before the recording: its supplier,
//! number, date and amount, a line's quantity, unit price and rate, a line linked, created or left,
//! and the invoice discarded. Each refusal is answered on its field with the sentence of the core.

use std::collections::HashMap;
use std::fmt::Display;
use std::future::Future;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use comptoir_assistant::{PhotoPreparation, ReadingLedger, prepare_photo};
use comptoir_journal::WriteUnit;
use comptoir_kernel::{
    Amount, BEFORE_A_COLON, Ratio, Sign, StationTime, joined_in_french, said_day_beside,
    shown_amount, shown_amount_per_reference_unit, shown_amount_value, shown_count, shown_day,
    shown_number, shown_quantity, shown_quantity_value, shown_with_its_noun,
};
use comptoir_purchasing::{
    self as purchasing, ArticleReading, ArticleRepository, ChangeInvoiceRequest,
    CorrectInvoiceLineRequest, CorrectInvoiceOutcome, CorrectInvoicePorts, CorrectedField,
    DiscardInvoiceOutcome, DiscardInvoicePorts, DiscardInvoiceRequest, Invoice, InvoiceChange,
    InvoiceField, InvoiceFileKind, InvoiceId, InvoiceLine, InvoiceLineCorrection, InvoiceLineField,
    InvoiceLineId, InvoiceLineMatching, InvoiceListing, InvoiceReadingFailure, InvoiceRepository,
    InvoiceState, LeaveInvoiceLineRequest, LeftBy, LineLinkedTo, LineMatched, LineNotPriced,
    LinePriceOutcome, LinePriced, LineRead, LineToLink, LinkInvoiceLineOutcome,
    LinkInvoiceLinePorts, LinkInvoiceLineRequest, MarkInvoiceLineToCreateRequest, OfferReading,
    OfferRepository, Pack, PackDefinitionOutcome, PackDoesNotConvert, PriceCompared,
    ReadInvoicePorts, SameDayPriceBy, SupplierReading, SupplierRepository, VenueVat,
    change_invoice, correct_invoice_line, discard_invoice, leave_invoice_line, link_invoice_line,
    mark_invoice_line_to_create, read_invoice, read_invoice_file,
};
use uuid::Uuid;

use super::assistant::cost_shown;
use super::input::{name_refused, typed_quantity};
use super::invoices::failure_said;
use super::moves::{conversion_lacking, dimension_key};
use super::offers::shown_pack;
use super::updates::checked_shown;
use crate::contract::{
    ArticleNameAlreadyUsed, ArticleOfAnInvoiceLine, ErrorDto, InvoiceChangeGiven,
    InvoiceLineCorrectionGiven, InvoiceLineLinkGiven, InvoicePreview, PackNotConverting,
    RefusedField, RefusedFile, ShownInvoiceFields, ShownInvoiceFile, ShownInvoiceLine,
    ShownInvoiceLinePrice, ShownInvoiceLineState, ShownInvoiceRead, ShownInvoiceState,
    ShownInvoiceTotal, Tone, Toned, sentence_of,
};
use crate::purchasing::PurchasingPorts;

/// Who read the file of an invoice, as "Lue" says it: always the person's asking, a file dropped
/// or chosen.
const READ_BY: &str = "par Anthropic, \u{E0} ta demande";

/// What left the Mac with each reading, as "Ce qui est parti" says it.
const SENT: &str = "la facture, les noms de tes articles et de tes fournisseurs";

// Reading an invoice.

/// A text as printed, between French quotes: `« MASCARPONE 500G »`.
fn quoted(text: &str) -> String {
    format!("\u{AB}\u{202F}{text}\u{202F}\u{BB}")
}

/// A label as a title writes a line left, in sentence case as the mockup writes the delivery:
/// `Participation livraison`.
fn in_sentence_case(label: &str) -> String {
    let lower = label.trim().to_lowercase();
    let mut letters = lower.chars();
    letters.next().map_or_else(String::new, |first| {
        format!("{}{}", first.to_uppercase(), letters.as_str())
    })
}

/// The plural of the name of a pack, as French writes most of them: `plaques`, `pots`; a name
/// ending in s, x or z stays as it is.
fn plural_of(name: &str) -> String {
    if name.ends_with(['s', 'x', 'z']) {
        name.to_string()
    } else {
        format!("{name}s")
    }
}

/// A count of packs: `10 plaques`, `1 pot`, or `4 × 500 g` for a pack without a name.
fn packs_shown(packs: &Ratio, pack: &Pack) -> String {
    match pack.name() {
        Some(name) => shown_with_its_noun(packs, &plural_of(name)),
        None => format!(
            "{} \u{D7} {}",
            shown_quantity_value(packs),
            shown_quantity(pack.size())
        ),
    }
}

/// The quantity of a line as printed: `4 × 3,40 €` with its unit price, `10 plaques` with its
/// pack alone, empty without a quantity.
fn printed_quantity(line: &InvoiceLine) -> String {
    match (line.quantity(), line.unit_price(), line.pack_name()) {
        (Some(quantity), Some(price), _) => format!(
            "{} \u{D7} {}",
            shown_quantity_value(quantity),
            shown_amount(price)
        ),
        (Some(quantity), None, Some(pack)) => shown_with_its_noun(quantity, &plural_of(pack)),
        (Some(quantity), None, None) => shown_quantity_value(quantity),
        (None, _, _) => String::new(),
    }
}

/// The amount of a line: as printed, else its quantity times its unit price to the cent.
fn amount_of(line: &InvoiceLine) -> Option<Amount> {
    line.amount().cloned().or_else(|| {
        let (quantity, price) = (line.quantity()?, line.unit_price()?);
        Some(Amount::of_cents(price.times(quantity).rounded_to_cents()))
    })
}

/// The price a line gives first, a new offer or a new article: for the reference quantity of its
/// unit (`6,80 € / kg`), else of its pack.
fn first_price_shown(priced: &LinePriced) -> String {
    priced.unit_price.as_ref().map_or_else(
        || shown_amount(&priced.price),
        |unit_price| shown_amount_per_reference_unit(unit_price, priced.per.unit()),
    )
}

/// What the right of a line linked to an offer shows: its change over the last price before the
/// invoice's day, a rise in the bad tone, a fall in the good one; `inchangé` with its price; its
/// first price.
fn offer_price_shown(priced: &LinePriced) -> ShownInvoiceLinePrice {
    let change = |before: &purchasing::PurchasePrice, tone| ShownInvoiceLinePrice::Change {
        before: shown_amount(before.amount()),
        after: shown_amount(&priced.price),
        tone,
    };
    match &priced.compared {
        PriceCompared::Rise { before, .. } => change(before, Tone::Bad),
        PriceCompared::Fall { before, .. } => change(before, Tone::Good),
        PriceCompared::Unchanged { .. } => ShownInvoiceLinePrice::Rate {
            shown: format!("inchang\u{E9}, {}", shown_amount(&priced.price)),
            tone: Tone::Plain,
        },
        PriceCompared::First => ShownInvoiceLinePrice::Tagged {
            tag: "nouveau prix".to_string(),
            shown: first_price_shown(priced),
        },
    }
}

/// What the right of a line that gives no price shows, in the bad tone.
fn not_priced_shown(not_priced: &LineNotPriced) -> ShownInvoiceLinePrice {
    let shown = match not_priced {
        LineNotPriced::Price(LinePriceOutcome::LinePriceMissing) => "prix manquant",
        LineNotPriced::Price(LinePriceOutcome::VatRateMissing) => "taux de TVA manquant",
        LineNotPriced::PackDoesNotConvert(_) => "ne se convertit pas",
    };
    ShownInvoiceLinePrice::Rate {
        shown: shown.to_string(),
        tone: Tone::Bad,
    }
}

/// Why a pack does not convert, as a sentence says it.
fn not_converting_said(missing: PackDoesNotConvert) -> String {
    format!(
        "Le conditionnement ne se convertit pas{BEFORE_A_COLON} {}.",
        conversion_lacking(&[missing.from], missing.to)
    )
}

/// Why a line is still to link, as its subtitle says it.
fn to_link_said(why: &LineToLink) -> String {
    match why {
        LineToLink::SupplierToChoose => "Fournisseur \u{E0} choisir".to_string(),
        LineToLink::NoArticleProposed | LineToLink::ArticleProposedUnknown => {
            "Aucun article reconnu".to_string()
        }
        LineToLink::NoOfferOfTheSupplier => "Aucune offre de ce fournisseur".to_string(),
        LineToLink::PackDoesNotConvert(missing) => {
            let said = not_converting_said(*missing);
            said.strip_suffix('.').unwrap_or(&said).to_string()
        }
        LineToLink::LinkGone => "Article ou offre supprim\u{E9}s depuis".to_string(),
        LineToLink::NotMatched => {
            format!("Une offre convient{BEFORE_A_COLON} choisis \u{E0} nouveau le fournisseur")
        }
    }
}

/// What the invoice's day and the other invoices give a line to say.
struct OfTheDay<'a> {
    day: Option<&'a comptoir_kernel::CalendarDay>,
    numbers: &'a HashMap<InvoiceId, Option<String>>,
}

/// What is said of a line linked to an offer whose price of the invoice's day is set already:
/// another invoice gave it at another price, which the recording refuses; the person typed it at
/// another price, which the recording corrects. Whether it refuses.
fn same_day_said(priced: &LinePriced, of_the_day: &OfTheDay<'_>) -> Option<(String, bool)> {
    let same_day = priced.same_day.as_ref()?;
    if same_day.price.amount() == &priced.price {
        return None;
    }
    let day = of_the_day.day.map_or_else(String::new, shown_day);
    match same_day.set_by {
        SameDayPriceBy::AnotherInvoice(other) => {
            let number = of_the_day
                .numbers
                .get(&other)
                .cloned()
                .flatten()
                .unwrap_or_else(|| "sans num\u{E9}ro".to_string());
            Some((
                format!("Le prix du {day} vient d\u{E9}j\u{E0} de la facture {number}."),
                true,
            ))
        }
        SameDayPriceBy::Hand => Some((
            format!(
                "Corrige le prix du {day} saisi \u{E0} la main, {}.",
                shown_amount(same_day.price.amount())
            ),
            false,
        )),
        SameDayPriceBy::ThisInvoice => None,
    }
}

/// How many prices the recording of a line writes: none for a price its offer has on the day, one
/// otherwise, none for a line that gives no price or that the recording refuses.
fn prices_written(read: &LineRead) -> u64 {
    match &read.matched {
        LineMatched::Offer {
            priced: Ok(priced), ..
        } => match &priced.same_day {
            Some(same_day) => u64::from(
                same_day.price.amount() != &priced.price
                    && !matches!(same_day.set_by, SameDayPriceBy::AnotherInvoice(_)),
            ),
            None => u64::from(!matches!(priced.compared, PriceCompared::Unchanged { .. })),
        },
        LineMatched::ArticleToGainAnOffer { priced: Ok(_), .. }
        | LineMatched::ToCreate { priced: Ok(_), .. } => 1,
        _ => 0,
    }
}

/// The words of a line as its row shows it, at its place among the lines.
fn shown_line(
    line: &InvoiceLine,
    read: &LineRead,
    places: &HashMap<InvoiceLineId, usize>,
    of_the_day: &OfTheDay<'_>,
) -> ShownInvoiceLine {
    let label = quoted(line.label());
    let mut said = Vec::new();
    let mut refused = false;
    if line.amount_agrees() == Some(false)
        && let (Some(amount), Some(quantity), Some(price)) =
            (line.amount(), line.quantity(), line.unit_price())
    {
        said.push(format!(
            "Le montant imprim\u{E9}, {}, ne fait pas {} \u{D7} {}.",
            shown_amount(amount),
            shown_quantity_value(quantity),
            shown_amount(price)
        ));
    }
    if !read.offer_given_with.is_empty() {
        let others: Vec<String> = read
            .offer_given_with
            .iter()
            .filter_map(|other| places.get(other))
            .map(|place| shown_number(*place as u64))
            .collect();
        let lines = if others.len() == 1 {
            "la ligne"
        } else {
            "les lignes"
        };
        said.push(format!(
            "M\u{EA}me offre que {lines} {}.",
            joined_in_french(&others)
        ));
        refused = true;
    }
    let priced_pack = |priced: &Result<LinePriced, LineNotPriced>, pack: &Pack| match priced {
        Ok(LinePriced {
            packs: Some(packs), ..
        }) => packs_shown(packs, pack),
        Ok(_) => String::new(),
        Err(_) => printed_quantity(line),
    };
    let mut not_priced =
        |priced: &Result<LinePriced, LineNotPriced>| -> Option<ShownInvoiceLinePrice> {
            let Err(not_priced) = priced else {
                return None;
            };
            if let LineNotPriced::PackDoesNotConvert(missing) = not_priced {
                said.push(not_converting_said(*missing));
            }
            refused = true;
            Some(not_priced_shown(not_priced))
        };
    let (state, article_id, icon, title, subtitle, quantity_shown, price) = match &read.matched {
        LineMatched::Offer {
            offer,
            article,
            priced,
            ..
        } => {
            let price = not_priced(priced).unwrap_or_else(|| match priced {
                Ok(priced) => offer_price_shown(priced),
                Err(_) => unreachable!("a line not priced is shown so above"),
            });
            if let Ok(priced) = priced
                && let Some((day_said, refuses)) = same_day_said(priced, of_the_day)
            {
                said.push(day_said);
                refused |= refuses;
            }
            (
                ShownInvoiceLineState::Linked,
                Some(Uuid::from(article.id())),
                Some(article.icon().as_str().to_string()),
                article.name().value().to_string(),
                format!("{label}, {}", shown_pack(offer.pack())),
                priced_pack(priced, offer.pack()),
                price,
            )
        }
        LineMatched::ArticleToGainAnOffer {
            article,
            pack,
            priced,
        } => {
            let price = not_priced(priced).unwrap_or_else(|| match priced {
                Ok(priced) => ShownInvoiceLinePrice::Tagged {
                    tag: "nouvelle offre".to_string(),
                    shown: first_price_shown(priced),
                },
                Err(_) => unreachable!("a line not priced is shown so above"),
            });
            (
                ShownInvoiceLineState::ToGainAnOffer,
                Some(Uuid::from(article.id())),
                Some(article.icon().as_str().to_string()),
                article.name().value().to_string(),
                format!("{label}, {}", shown_pack(pack)),
                priced_pack(priced, pack),
                price,
            )
        }
        LineMatched::ToCreate {
            article: to_create,
            priced,
        } => {
            let price = not_priced(priced).unwrap_or_else(|| match priced {
                Ok(priced) => ShownInvoiceLinePrice::Tagged {
                    tag: "cr\u{E9}\u{E9}".to_string(),
                    shown: first_price_shown(priced),
                },
                Err(_) => unreachable!("a line not priced is shown so above"),
            });
            (
                ShownInvoiceLineState::ToCreate,
                None,
                None,
                to_create.name.value().to_string(),
                format!("{label}, {}", shown_pack(&to_create.pack)),
                priced_pack(priced, &to_create.pack),
                price,
            )
        }
        LineMatched::ToLink(why) => (
            ShownInvoiceLineState::ToLink,
            None,
            None,
            label,
            to_link_said(why),
            printed_quantity(line),
            ShownInvoiceLinePrice::ToLink,
        ),
        LineMatched::Left(by) => (
            ShownInvoiceLineState::Left,
            None,
            None,
            in_sentence_case(line.label()),
            match by {
                LeftBy::Discount => "Remise",
                LeftBy::Label | LeftBy::Person => "Pas un article",
            }
            .to_string(),
            amount_of(line)
                .as_ref()
                .map_or_else(String::new, shown_amount),
            ShownInvoiceLinePrice::Rate {
                shown: "laiss\u{E9}e".to_string(),
                tone: Tone::Plain,
            },
        ),
    };
    let flagged = state == ShownInvoiceLineState::ToLink || refused;
    ShownInvoiceLine {
        id: line.id().into(),
        state,
        article_id,
        icon,
        title,
        subtitle,
        flagged,
        quantity_shown,
        price,
        said: (!said.is_empty()).then(|| said.join(" ")),
        label: line.label().to_string(),
        quantity: line
            .quantity()
            .map_or_else(String::new, shown_quantity_value),
        unit_price: line
            .unit_price()
            .map_or_else(String::new, shown_amount_value),
        vat_rate: line
            .vat_rate()
            .map_or_else(String::new, shown_quantity_value),
    }
}

/// The meta of "Lignes": their count, and those whose price rises or falls (`4, dont 1 hausse`).
fn lines_meta(lines: &[LineRead]) -> String {
    let compared = |rise: bool| {
        lines
            .iter()
            .filter(|read| match &read.matched {
                LineMatched::Offer {
                    priced: Ok(priced), ..
                } => match priced.compared {
                    PriceCompared::Rise { .. } => rise,
                    PriceCompared::Fall { .. } => !rise,
                    _ => false,
                },
                _ => false,
            })
            .count() as u64
    };
    let mut parts = Vec::new();
    let (rises, falls) = (compared(true), compared(false));
    if rises > 0 {
        parts.push(shown_count(rises, "hausse", "hausses"));
    }
    if falls > 0 {
        parts.push(shown_count(falls, "baisse", "baisses"));
    }
    let count = shown_number(lines.len() as u64);
    if parts.is_empty() {
        count
    } else {
        format!("{count}, dont {}", parts.join(" et "))
    }
}

/// The total of the lines and what its check says.
fn shown_total(totals: &purchasing::TotalsChecked) -> ShownInvoiceTotal {
    let toned = |shown: String, tone| Toned { shown, tone };
    let checked = match (&totals.lines, &totals.difference) {
        (_, Some(difference)) => match difference.sign() {
            Sign::Zero => toned("\u{E9}gal au montant de la facture".to_string(), Tone::Good),
            Sign::Negative => toned(
                format!(
                    "{} de moins que le montant de la facture",
                    shown_amount(&Amount::zero().minus(difference))
                ),
                Tone::Bad,
            ),
            Sign::Positive => toned(
                format!(
                    "{} de plus que le montant de la facture",
                    shown_amount(difference)
                ),
                Tone::Bad,
            ),
        },
        (Some(_), None) => toned(
            "montant de la facture \u{E0} saisir".to_string(),
            Tone::Muted,
        ),
        (None, _) => toned("une ligne sans montant".to_string(), Tone::Muted),
    };
    ShownInvoiceTotal {
        heading: "Total des lignes".to_string(),
        shown: totals.lines.as_ref().map(shown_amount),
        checked,
    }
}

/// The state of an invoice as its row and its screen tell it.
fn state_of(state: &InvoiceState) -> ShownInvoiceState {
    match state {
        InvoiceState::ToRead { failure: None } => ShownInvoiceState::ToRead,
        InvoiceState::ToRead {
            failure: Some(InvoiceReadingFailure::ProviderUnreachable),
        } => ShownInvoiceState::WaitingForTheNetwork,
        InvoiceState::ToRead { failure: Some(_) } => ShownInvoiceState::Failed,
        InvoiceState::ToReview => ShownInvoiceState::ToReview,
        InvoiceState::Recorded { .. } => ShownInvoiceState::Recorded,
    }
}

/// The title of an invoice: `Facture EX-2041`; before its reading, as its row titles it, the
/// name of a PDF or the day a photo came (`Photo du 2 déc.`).
fn title_of(invoice: &Invoice, station_time: &dyn StationTime) -> String {
    match (invoice.number(), invoice.state(), invoice.file_kind()) {
        (Some(number), _, _) => format!("Facture {number}"),
        (None, InvoiceState::ToRead { .. }, InvoiceFileKind::Pdf) => {
            invoice.file_name().to_string()
        }
        (None, InvoiceState::ToRead { .. }, _) => {
            let came = station_time.at_the_station(invoice.added_at()).day;
            format!("Photo du {}", said_day_beside(&came, &station_time.today()))
        }
        (None, _, _) => "Facture sans num\u{E9}ro".to_string(),
    }
}

/// The subtitle of an invoice: its supplier, its date and its lines to link (`Laiterie exemple,
/// 28 nov. 2026, 1 ligne à relier`), when it was recorded once it is; before its reading, what its
/// state says.
fn subtitle_of(
    invoice: &Invoice,
    supplier: Option<&str>,
    to_link: u64,
    station_time: &dyn StationTime,
) -> String {
    let mut parts = Vec::new();
    match invoice.state() {
        InvoiceState::ToRead { failure } => {
            return failure.map_or_else(
                || "Pas encore lue".to_string(),
                |failure| failure_said(failure).0.to_string(),
            );
        }
        InvoiceState::ToReview | InvoiceState::Recorded { .. } => {
            parts.push(
                supplier.map_or_else(|| "Fournisseur \u{E0} choisir".to_string(), str::to_string),
            );
            if let Some(date) = invoice.date() {
                parts.push(shown_day(date));
            }
        }
    }
    match invoice.state() {
        InvoiceState::Recorded { at, .. } => parts.push(format!(
            "enregistr\u{E9}e {}",
            checked_shown(station_time.at_the_station(*at), station_time.today())
        )),
        _ if to_link > 0 => parts.push(shown_count(
            to_link,
            "ligne \u{E0} relier",
            "lignes \u{E0} relier",
        )),
        _ => {}
    }
    parts.join(", ")
}

/// The invoice as its screen shows it, every word written here: its title, its subtitle, its
/// fields, its lines, its total checked, the button that records it with the prices it writes, and
/// its file with when it was last read and what its readings cost. A fixed number of reads, but
/// one per line for what it is linked to, and the number of another invoice that priced an offer
/// on the day: the invoice, the venue, its supplier, its last reading by AI.
pub async fn read_invoice_inner<U, V, L, E>(
    invoices: &U,
    venue: &V,
    ledger: &L,
    station_time: &dyn StationTime,
    invoice_id: Uuid,
) -> Result<ShownInvoiceRead, ErrorDto>
where
    U: InvoiceListing<Error = E>
        + ArticleReading<Error = E>
        + OfferReading<Error = E>
        + SupplierReading<Error = E>,
    V: VenueVat<Error = E>,
    L: ReadingLedger,
    E: Display,
{
    let ports = ReadInvoicePorts {
        invoices,
        venue,
        station_time,
    };
    let read = read_invoice(ports, invoice_id.into())
        .await
        .map_err(ErrorDto::database)?
        .map_err(|refusal| ErrorDto::UnknownInvoice {
            message: sentence_of(&refusal.message),
        })?;
    let invoice = &read.invoice;
    let subject_to_vat = venue
        .venue_is_subject_to_vat()
        .await
        .map_err(ErrorDto::database)?;
    let supplier = match invoice.supplier_id() {
        Some(supplier_id) => invoices
            .find_supplier(supplier_id)
            .await
            .map_err(ErrorDto::database)?,
        None => None,
    };
    let last_read = match invoice.readings().last() {
        Some(reading) => ledger
            .find_reading(reading.id)
            .await
            .map_err(ErrorDto::database)?
            .map(|reading| reading.at),
        None => None,
    };
    let mut numbers = HashMap::new();
    for line in &read.lines {
        if let LineMatched::Offer {
            priced: Ok(priced), ..
        } = &line.matched
            && let Some(same_day) = &priced.same_day
            && let SameDayPriceBy::AnotherInvoice(other) = same_day.set_by
            && !numbers.contains_key(&other)
        {
            let number = invoices
                .find_invoice(other)
                .await
                .map_err(ErrorDto::database)?
                .and_then(|found| found.number().map(str::to_string));
            numbers.insert(other, number);
        }
    }
    let places: HashMap<InvoiceLineId, usize> = invoice
        .lines()
        .iter()
        .enumerate()
        .map(|(place, line)| (line.id(), place + 1))
        .collect();
    let of_the_day = OfTheDay {
        day: invoice.date(),
        numbers: &numbers,
    };
    let lines: Vec<ShownInvoiceLine> = invoice
        .lines()
        .iter()
        .zip(&read.lines)
        .map(|(line, line_read)| shown_line(line, line_read, &places, &of_the_day))
        .collect();
    let to_link = read
        .lines
        .iter()
        .filter(|line| matches!(line.matched, LineMatched::ToLink(_)))
        .count() as u64;
    let prices: u64 = read.lines.iter().map(prices_written).sum();
    let to_review = invoice.state() == &InvoiceState::ToReview;
    let supplier_name = supplier.as_ref().map(|found| found.name().value());
    let amount = if subject_to_vat {
        invoice.amount_excluding_vat()
    } else {
        invoice.amount_including_vat()
    };
    let today = station_time.today();
    Ok(ShownInvoiceRead {
        id: invoice.id().into(),
        state: state_of(invoice.state()),
        title: title_of(invoice, station_time),
        subtitle: subtitle_of(invoice, supplier_name, to_link, station_time),
        fields: ShownInvoiceFields {
            supplier_id: invoice.supplier_id().map(Uuid::from),
            supplier_shown: supplier_name.map(str::to_string),
            supplier_written: invoice.supplier_written().map(str::to_string),
            number: invoice.number().unwrap_or_default().to_string(),
            date_shown: invoice.date().map_or_else(String::new, shown_day),
            amount_heading: if subject_to_vat {
                "Montant HT"
            } else {
                "Montant"
            }
            .to_string(),
            amount_shown: amount.map_or_else(String::new, shown_amount),
            can_change: to_review,
        },
        lines_meta: lines_meta(&read.lines),
        lines,
        total: shown_total(&read.totals),
        record_shown: if prices == 0 {
            "Enregistrer la facture".to_string()
        } else {
            format!("Enregistrer {} prix", shown_number(prices))
        },
        can_record: to_review && to_link == 0,
        record_help: (to_review && to_link > 0).then(|| {
            format!(
                "{} avant d'enregistrer.",
                shown_count(to_link, "ligne \u{E0} relier", "lignes \u{E0} relier")
            )
        }),
        file: ShownInvoiceFile {
            name: invoice.file_name().to_string(),
            is_a_photo: invoice.file_kind() != InvoiceFileKind::Pdf,
            read_shown: last_read.map(|at| checked_shown(station_time.at_the_station(at), today)),
            read_by_shown: READ_BY.to_string(),
            sent_shown: SENT.to_string(),
            cost_shown: (!invoice.readings().is_empty()).then(|| cost_shown(invoice.cost())),
        },
    })
}

// The file of an invoice.

/// The first page of a PDF drawn as a picture: by `sips` on macOS, WebKit on High Sierra showing no
/// PDF in a page.
pub trait InvoiceFirstPage {
    /// The first page of the PDF as a PNG, none when it cannot be drawn.
    fn first_page_of(&self, pdf: &[u8]) -> impl Future<Output = Option<Vec<u8>>> + Send;
}

/// Opens the file of an invoice in Aperçu.
pub trait InvoiceFileOpening {
    /// Opens the file of this name and these bytes in Aperçu: why not, when it cannot.
    fn open_in_preview(
        &self,
        name: &str,
        bytes: &[u8],
    ) -> impl Future<Output = Result<(), String>> + Send;
}

/// The file of an invoice, refused `unknown_invoice`.
async fn file_of<U, E>(invoices: &U, invoice_id: Uuid) -> Result<purchasing::InvoiceFile, ErrorDto>
where
    U: InvoiceListing<Error = E>,
    E: Display,
{
    read_invoice_file(invoices, invoice_id.into())
        .await
        .map_err(ErrorDto::database)?
        .map_err(|refusal| ErrorDto::UnknownInvoice {
            message: sentence_of(&refusal.message),
        })
}

/// The refusal of a file whose first page is not drawn.
fn not_drawn(name: &str) -> ErrorDto {
    ErrorDto::FileUnreadable {
        message: sentence_of("the first page of the file cannot be drawn"),
        data: RefusedFile {
            name: name.to_string(),
        },
    }
}

/// The pages of a PDF, read off the thread of the window; none when it cannot be read.
async fn pages_of(pdf: &[u8]) -> Option<usize> {
    let pdf = pdf.to_vec();
    tokio::task::spawn_blocking(move || {
        claude_api::pdf_as_sent(&pdf, claude_api::MOST_PDF_PAGES)
            .ok()
            .map(|sent| sent.pages)
    })
    .await
    .ok()
    .flatten()
}

/// The picture of the first page of the file of an invoice: for a PDF, a PNG its first page is
/// drawn as, with its pages; for a photo, the photo as it was made ready to be read, a JPEG, one
/// page. Refused `unknown_invoice`, and `file_unreadable` when no picture is made of it.
pub async fn read_invoice_preview_inner<U, D, P, E>(
    invoices: &U,
    drawing: &D,
    photos: &P,
    invoice_id: Uuid,
) -> Result<InvoicePreview, ErrorDto>
where
    U: InvoiceListing<Error = E>,
    D: InvoiceFirstPage,
    P: PhotoPreparation,
    E: Display,
{
    let file = file_of(invoices, invoice_id).await?;
    let (media_type, bytes, pages) = match file.kind() {
        InvoiceFileKind::Pdf => {
            let png = drawing
                .first_page_of(file.bytes())
                .await
                .ok_or_else(|| not_drawn(file.name()))?;
            ("image/png", png, pages_of(file.bytes()).await)
        }
        _ => {
            let prepared = prepare_photo(photos, file.bytes())
                .await
                .map_err(|_| not_drawn(file.name()))?;
            ("image/jpeg", prepared.jpeg().to_vec(), Some(1))
        }
    };
    Ok(InvoicePreview {
        media_type: media_type.to_string(),
        base64: BASE64.encode(bytes),
        pages_shown: pages.map_or_else(String::new, |pages| shown_number(pages as u64)),
    })
}

/// Opens the file of an invoice in Aperçu, as it was given: refused `unknown_invoice`, and
/// `system_refused` when macOS does not open it.
pub async fn open_invoice_file_inner<U, O, E>(
    invoices: &U,
    opening: &O,
    invoice_id: Uuid,
) -> Result<(), ErrorDto>
where
    U: InvoiceListing<Error = E>,
    O: InvoiceFileOpening,
    E: Display,
{
    let file = file_of(invoices, invoice_id).await?;
    opening
        .open_in_preview(file.name(), file.bytes())
        .await
        .map_err(ErrorDto::system_refused)
}

// What a person changes.

/// The stores an invoice is changed through: the invoice, the labels confirmed and the names of
/// the matching, the suppliers, the offers and the articles.
pub trait InvoiceStores<E>:
    InvoiceRepository<Error = E>
    + InvoiceLineMatching<Error = E>
    + SupplierRepository<Error = E>
    + OfferRepository<Error = E>
    + ArticleRepository<Error = E>
{
}

impl<E, S> InvoiceStores<E> for S where
    S: InvoiceRepository<Error = E>
        + InvoiceLineMatching<Error = E>
        + SupplierRepository<Error = E>
        + OfferRepository<Error = E>
        + ArticleRepository<Error = E>
{
}

/// A text a person typed in a field that shows the euro after it, without the symbol.
fn without_the_euro(text: String) -> String {
    match text.trim().strip_suffix('\u{20AC}') {
        Some(amount) => amount.trim_end().to_string(),
        None => text,
    }
}

/// The field of the command a correction is refused on.
fn field_of(field: CorrectedField) -> &'static str {
    match field {
        CorrectedField::Invoice(InvoiceField::Supplier) => "supplierId",
        CorrectedField::Invoice(InvoiceField::Number) => "number",
        CorrectedField::Invoice(InvoiceField::Date) => "date",
        CorrectedField::Invoice(
            InvoiceField::AmountExcludingVat | InvoiceField::AmountIncludingVat,
        ) => "amount",
        CorrectedField::Invoice(InvoiceField::Vat) => "vat",
        CorrectedField::Line(InvoiceLineField::Quantity) => "quantity",
        CorrectedField::Line(InvoiceLineField::UnitPrice) => "unitPrice",
        CorrectedField::Line(InvoiceLineField::VatRate) => "vatRate",
    }
}

/// A correction refused, on its field when it is about one.
fn correction_refused(refusal: comptoir_kernel::Refusal<CorrectInvoiceOutcome>) -> ErrorDto {
    let message = sentence_of(&refusal.message);
    match refusal.outcome {
        CorrectInvoiceOutcome::UnknownInvoice => ErrorDto::UnknownInvoice { message },
        CorrectInvoiceOutcome::UnknownInvoiceLine => ErrorDto::UnknownInvoiceLine { message },
        CorrectInvoiceOutcome::InvoiceRecorded => ErrorDto::InvoiceRecorded { message },
        CorrectInvoiceOutcome::UnknownSupplier => ErrorDto::UnknownSupplier { message },
        CorrectInvoiceOutcome::Invalid(outcome) => {
            ErrorDto::invalid_input(field_of(outcome.field()), &refusal.message)
        }
    }
}

/// Changes the supplier, the number, the date and the amount of an invoice not recorded, each as
/// typed, the amount the one the field shows at the venue; another supplier matches its lines
/// again. Refused `unknown_invoice`, `invoice_recorded`, `unknown_supplier`, and on its field a
/// value the core does not read (`invalid_number`, `invalid_date`, `invalid_amount`).
pub async fn change_invoice_inner<U, V, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    venue: &V,
    invoice_id: Uuid,
    change: InvoiceChangeGiven,
) -> Result<(), ErrorDto>
where
    U: WriteUnit<Error = E, Stores: InvoiceStores<E>>,
    V: VenueVat<Error = E>,
    E: Display,
{
    let amount = change.amount.map(without_the_euro);
    let subject_to_vat = match amount {
        Some(_) => venue
            .venue_is_subject_to_vat()
            .await
            .map_err(ErrorDto::database)?,
        None => true,
    };
    let (amount_excluding_vat, amount_including_vat) = if subject_to_vat {
        (amount, None)
    } else {
        (None, amount)
    };
    let request = ChangeInvoiceRequest {
        id: invoice_id.into(),
        change: InvoiceChange {
            supplier_id: change.supplier_id.map(Into::into),
            number: change.number,
            date: change.date,
            amount_excluding_vat,
            vat: None,
            amount_including_vat,
        },
        actor: ports.actor.clone(),
    };
    let correction_ports = CorrectInvoicePorts {
        writes: ports.unit,
        station_time: ports.station_time,
    };
    change_invoice(correction_ports, request)
        .await
        .map_err(ErrorDto::database)?
        .map(|_| ())
        .map_err(correction_refused)
}

/// Corrects the quantity, the unit price and the rate of VAT of a line of an invoice not recorded,
/// each as typed. Refused `unknown_invoice`, `unknown_invoice_line`, `invoice_recorded`, and on its
/// field a value the core does not read (`invalid_quantity`, `invalid_amount`,
/// `invalid_vat_rate`).
pub async fn correct_invoice_line_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    invoice_id: Uuid,
    line_id: Uuid,
    correction: InvoiceLineCorrectionGiven,
) -> Result<(), ErrorDto>
where
    U: WriteUnit<Error = E, Stores: InvoiceStores<E>>,
    E: Display,
{
    let request = CorrectInvoiceLineRequest {
        invoice_id: invoice_id.into(),
        line_id: line_id.into(),
        correction: InvoiceLineCorrection {
            quantity: correction.quantity,
            unit_price: correction.unit_price.map(without_the_euro),
            vat_rate: correction
                .vat_rate
                .map(|rate| rate.trim().trim_end_matches('%').trim_end().to_string()),
        },
        actor: ports.actor.clone(),
    };
    let correction_ports = CorrectInvoicePorts {
        writes: ports.unit,
        station_time: ports.station_time,
    };
    correct_invoice_line(correction_ports, request)
        .await
        .map_err(ErrorDto::database)?
        .map(|_| ())
        .map_err(correction_refused)
}

/// The field a pack that does not convert is said on, by what the line was linked to.
#[derive(Clone, Copy)]
enum LinkedTo {
    Offer(Uuid),
    Article,
    Created,
}

/// A link, a creation or a leave refused, on its field when it is about one; a name already used
/// is `article_name_already_used`, as on the creation of an article.
fn link_refused(
    refusal: comptoir_kernel::Refusal<LinkInvoiceLineOutcome>,
    linked_to: LinkedTo,
    typed_name: &str,
) -> ErrorDto {
    let message = sentence_of(&refusal.message);
    let on = |field: &str| RefusedField {
        field: field.to_string(),
    };
    match refusal.outcome {
        LinkInvoiceLineOutcome::UnknownInvoice => ErrorDto::UnknownInvoice { message },
        LinkInvoiceLineOutcome::UnknownInvoiceLine => ErrorDto::UnknownInvoiceLine { message },
        LinkInvoiceLineOutcome::InvoiceRecorded => ErrorDto::InvoiceRecorded { message },
        LinkInvoiceLineOutcome::SupplierMissing => ErrorDto::SupplierMissing {
            message,
            data: on("supplierId"),
        },
        LinkInvoiceLineOutcome::UnknownOffer => ErrorDto::UnknownOffer { message },
        LinkInvoiceLineOutcome::UnknownArticle => ErrorDto::UnknownArticle { message },
        LinkInvoiceLineOutcome::OfferOfAnotherSupplier => ErrorDto::OfferOfAnotherSupplier {
            message,
            data: on("offerId"),
        },
        LinkInvoiceLineOutcome::PackDoesNotConvert(PackDoesNotConvert { from, to }) => {
            let (field, offer_id) = match linked_to {
                LinkedTo::Offer(offer_id) => ("offerId", Some(offer_id.to_string())),
                LinkedTo::Article => ("articleId", None),
                LinkedTo::Created => ("packSize", None),
            };
            ErrorDto::PackDoesNotConvert {
                message,
                data: PackNotConverting {
                    field: field.to_string(),
                    offer_id,
                    from: dimension_key(from),
                    to: dimension_key(to),
                },
            }
        }
        LinkInvoiceLineOutcome::PackSizeMissing => ErrorDto::PackSizeMissing {
            message,
            data: on("packSize"),
        },
        LinkInvoiceLineOutcome::InvalidPack(PackDefinitionOutcome::InvalidPackSize) => {
            ErrorDto::invalid_input("packSize", &refusal.message)
        }
        LinkInvoiceLineOutcome::InvalidPack(PackDefinitionOutcome::InvalidPackName) => {
            ErrorDto::invalid_input("packName", &refusal.message)
        }
        LinkInvoiceLineOutcome::InvalidName => name_refused("name", typed_name, &refusal.message),
        LinkInvoiceLineOutcome::NameAlreadyUsed => ErrorDto::ArticleNameAlreadyUsed {
            message,
            data: ArticleNameAlreadyUsed { article: None },
        },
    }
}

/// What a link, a creation or a leave answers, refused or not.
type Linking<E> = Result<
    Result<Invoice, comptoir_kernel::Refusal<LinkInvoiceLineOutcome>>,
    comptoir_journal::WriteFailure<E>,
>;

/// The answer of a link, a creation or a leave.
fn linked<E: Display>(
    answer: Linking<E>,
    linked_to: LinkedTo,
    typed_name: &str,
) -> Result<(), ErrorDto> {
    answer
        .map_err(ErrorDto::database)?
        .map(|_| ())
        .map_err(|refusal| link_refused(refusal, linked_to, typed_name))
}

/// Links a line of an invoice not recorded to an offer of its supplier, or to an article of the
/// station with the size of the pack of the offer it gains. Refused `unknown_invoice`,
/// `unknown_invoice_line`, `invoice_recorded`, `supplier_missing`, `unknown_offer`,
/// `unknown_article`, `offer_of_another_supplier`, `pack_does_not_convert`, `pack_size_missing`,
/// and on `packSize` a size that is not one.
pub async fn link_invoice_line_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    invoice_id: Uuid,
    line_id: Uuid,
    link: InvoiceLineLinkGiven,
) -> Result<(), ErrorDto>
where
    U: WriteUnit<Error = E, Stores: InvoiceStores<E>>,
    E: Display,
{
    let (to, linked_to) = match link {
        InvoiceLineLinkGiven::Offer { offer_id } => (
            LineLinkedTo::Offer(offer_id.into()),
            LinkedTo::Offer(offer_id),
        ),
        InvoiceLineLinkGiven::Article {
            article_id,
            pack_size,
        } => {
            let pack_size = pack_size
                .as_ref()
                .map(|size| typed_quantity("packSize", size))
                .transpose()?;
            (
                LineLinkedTo::Article {
                    article_id: article_id.into(),
                    pack_size,
                },
                LinkedTo::Article,
            )
        }
    };
    let request = LinkInvoiceLineRequest {
        invoice_id: invoice_id.into(),
        line_id: line_id.into(),
        to,
        actor: ports.actor.clone(),
    };
    let answer = link_invoice_line(LinkInvoiceLinePorts { writes: ports.unit }, request).await;
    linked(answer, linked_to, "")
}

/// Marks a line of an invoice not recorded to create its article at the recording, with its first
/// offer at the invoice's supplier in the line's pack of the size given. Refused as a link is, and
/// `article_name_already_used` for a name an article has or another line of the invoice creates,
/// on `name` a name that is none.
pub async fn create_article_for_invoice_line_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    invoice_id: Uuid,
    line_id: Uuid,
    article: ArticleOfAnInvoiceLine,
) -> Result<(), ErrorDto>
where
    U: WriteUnit<Error = E, Stores: InvoiceStores<E>>,
    E: Display,
{
    let pack_size = typed_quantity("packSize", &article.pack_size)?;
    let typed_name = article.name.clone();
    let request = MarkInvoiceLineToCreateRequest {
        invoice_id: invoice_id.into(),
        line_id: line_id.into(),
        name: article.name,
        article_type: article.article_type.into(),
        unit: article.unit.into(),
        pack_size,
        actor: ports.actor.clone(),
    };
    let answer =
        mark_invoice_line_to_create(LinkInvoiceLinePorts { writes: ports.unit }, request).await;
    linked(answer, LinkedTo::Created, &typed_name)
}

/// Leaves a line of an invoice not recorded: no article, counted in its totals alone. Refused
/// `unknown_invoice`, `unknown_invoice_line` and `invoice_recorded`.
pub async fn leave_invoice_line_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    invoice_id: Uuid,
    line_id: Uuid,
) -> Result<(), ErrorDto>
where
    U: WriteUnit<Error = E, Stores: InvoiceStores<E>>,
    E: Display,
{
    let request = LeaveInvoiceLineRequest {
        invoice_id: invoice_id.into(),
        line_id: line_id.into(),
        actor: ports.actor.clone(),
    };
    let answer = leave_invoice_line(LinkInvoiceLinePorts { writes: ports.unit }, request).await;
    linked(answer, LinkedTo::Article, "")
}

/// Discards an invoice not recorded with its file. Refused `unknown_invoice` and
/// `invoice_recorded`, a recorded invoice being undone from the journal instead.
pub async fn discard_invoice_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    invoice_id: Uuid,
) -> Result<(), ErrorDto>
where
    U: WriteUnit<Error = E, Stores: InvoiceStores<E>>,
    E: Display,
{
    let request = DiscardInvoiceRequest {
        id: invoice_id.into(),
        actor: ports.actor.clone(),
    };
    discard_invoice(DiscardInvoicePorts { writes: ports.unit }, request)
        .await
        .map_err(ErrorDto::database)?
        .map_err(|refusal| {
            let message = sentence_of(&refusal.message);
            match refusal.outcome {
                DiscardInvoiceOutcome::UnknownInvoice => ErrorDto::UnknownInvoice { message },
                DiscardInvoiceOutcome::InvoiceRecorded => ErrorDto::InvoiceRecorded { message },
            }
        })
}

#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use comptoir_sqlite::SqliteReadingLedger;
    use tauri::State;
    use uuid::Uuid;

    use crate::assistant::{PreviewOpening, SipsFirstPage, SipsPreparation};
    use crate::commands::ReadingsOfTheStation;
    use crate::contract::{
        ArticleOfAnInvoiceLine, ErrorDto, InvoiceChangeGiven, InvoiceLineCorrectionGiven,
        InvoiceLineLinkGiven, InvoicePreview, ShownInvoiceRead,
    };
    use crate::purchasing::Purchasing;
    use crate::venue::VatOfTheVenue;

    /// An invoice as its screen shows it: `read_invoice_inner`, its readings in the ledger of the
    /// database.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_invoice(
        purchasing: State<'_, Purchasing>,
        readings: State<'_, ReadingsOfTheStation<SqliteReadingLedger>>,
        invoice_id: Uuid,
    ) -> Result<ShownInvoiceRead, ErrorDto> {
        let ports = purchasing.ports().await;
        super::read_invoice_inner(
            ports.unit,
            &VatOfTheVenue(ports.unit),
            &readings.ledger,
            ports.station_time,
            invoice_id,
        )
        .await
    }

    /// The picture of the first page of the file of an invoice, by `sips`:
    /// `read_invoice_preview_inner`.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_invoice_preview(
        purchasing: State<'_, Purchasing>,
        invoice_id: Uuid,
    ) -> Result<InvoicePreview, ErrorDto> {
        let ports = purchasing.ports().await;
        super::read_invoice_preview_inner(ports.unit, &SipsFirstPage, &SipsPreparation, invoice_id)
            .await
    }

    /// The file of an invoice opened in Aperçu: `open_invoice_file_inner`.
    #[tauri::command]
    #[specta::specta]
    pub async fn open_invoice_file(
        purchasing: State<'_, Purchasing>,
        invoice_id: Uuid,
    ) -> Result<(), ErrorDto> {
        let ports = purchasing.ports().await;
        super::open_invoice_file_inner(ports.unit, &PreviewOpening, invoice_id).await
    }

    /// The supplier, number, date and amount of an invoice changed: `change_invoice_inner`.
    #[tauri::command]
    #[specta::specta]
    pub async fn change_invoice(
        purchasing: State<'_, Purchasing>,
        invoice_id: Uuid,
        change: InvoiceChangeGiven,
    ) -> Result<(), ErrorDto> {
        let ports = purchasing.ports().await;
        super::change_invoice_inner(&ports, &VatOfTheVenue(ports.unit), invoice_id, change).await
    }

    /// A line of an invoice corrected: `correct_invoice_line_inner`.
    #[tauri::command]
    #[specta::specta]
    pub async fn correct_invoice_line(
        purchasing: State<'_, Purchasing>,
        invoice_id: Uuid,
        line_id: Uuid,
        correction: InvoiceLineCorrectionGiven,
    ) -> Result<(), ErrorDto> {
        let ports = purchasing.ports().await;
        super::correct_invoice_line_inner(&ports, invoice_id, line_id, correction).await
    }

    /// A line of an invoice linked to an offer or an article: `link_invoice_line_inner`.
    #[tauri::command]
    #[specta::specta]
    pub async fn link_invoice_line(
        purchasing: State<'_, Purchasing>,
        invoice_id: Uuid,
        line_id: Uuid,
        link: InvoiceLineLinkGiven,
    ) -> Result<(), ErrorDto> {
        let ports = purchasing.ports().await;
        super::link_invoice_line_inner(&ports, invoice_id, line_id, link).await
    }

    /// A line of an invoice marked to create its article: `create_article_for_invoice_line_inner`.
    #[tauri::command]
    #[specta::specta]
    pub async fn create_article_for_invoice_line(
        purchasing: State<'_, Purchasing>,
        invoice_id: Uuid,
        line_id: Uuid,
        article: ArticleOfAnInvoiceLine,
    ) -> Result<(), ErrorDto> {
        let ports = purchasing.ports().await;
        super::create_article_for_invoice_line_inner(&ports, invoice_id, line_id, article).await
    }

    /// A line of an invoice left: `leave_invoice_line_inner`.
    #[tauri::command]
    #[specta::specta]
    pub async fn leave_invoice_line(
        purchasing: State<'_, Purchasing>,
        invoice_id: Uuid,
        line_id: Uuid,
    ) -> Result<(), ErrorDto> {
        let ports = purchasing.ports().await;
        super::leave_invoice_line_inner(&ports, invoice_id, line_id).await
    }

    /// An invoice not recorded discarded with its file: `discard_invoice_inner`.
    #[tauri::command]
    #[specta::specta]
    pub async fn discard_invoice(
        purchasing: State<'_, Purchasing>,
        invoice_id: Uuid,
    ) -> Result<(), ErrorDto> {
        let ports = purchasing.ports().await;
        super::discard_invoice_inner(&ports, invoice_id).await
    }
}
