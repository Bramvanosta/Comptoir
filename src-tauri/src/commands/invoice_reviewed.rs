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
    Amount, BEFORE_A_COLON, CalendarDay, Ratio, Sign, StationTime, joined_in_french,
    said_day_beside, shown_amount, shown_amount_per_reference_unit, shown_amount_value,
    shown_count, shown_day, shown_number, shown_quantity, shown_quantity_value,
    shown_with_its_noun,
};
use comptoir_purchasing::{
    self as purchasing, ArticleReading, ArticleRepository, ChangeInvoiceRequest,
    CorrectInvoiceLineRequest, CorrectInvoiceOutcome, CorrectInvoicePorts, CorrectedField,
    DiscardInvoiceOutcome, DiscardInvoicePorts, DiscardInvoiceRequest, Invoice, InvoiceChange,
    InvoiceField, InvoiceFileKind, InvoiceLine, InvoiceLineCorrection, InvoiceLineField,
    InvoiceLineId, InvoiceLineMatching, InvoiceListing, InvoiceReadingFailure, InvoiceRepository,
    InvoiceState, LeaveInvoiceLineRequest, LeftBy, LineLinkedTo, LineMatched, LineNotPriced,
    LinePriceOutcome, LinePriced, LineProposed, LineRead, LineToLink, LinkInvoiceLineOutcome,
    LinkInvoiceLinePorts, LinkInvoiceLineRequest, MarkInvoiceLineToCreateRequest, OfferReading,
    OfferRepository, Pack, PackDefinitionOutcome, PackDoesNotConvert, PriceCompared,
    PriceOfAFirstOfferPorts, PriceOnTheDay, ReadInvoicePorts, SameDayPriceBy, SupplierReading,
    SupplierRepository, UnlinkInvoiceLineRequest, VenueVat, change_invoice, correct_invoice_line,
    discard_invoice, dosed_in_for, leave_invoice_line, link_invoice_line,
    mark_invoice_line_to_create, price_of_a_first_offer, read_invoice, read_invoice_file,
    unlink_invoice_line,
};
use uuid::Uuid;

use super::input::{name_refused, typed_quantity};
use super::invoices::{READING_UNDER_WAY, failure_said};
use super::moves::{conversion_lacking, dimension_key};
use super::offers::shown_pack;
use super::supplier_report::euros_of;
use super::updates::checked_shown;
use crate::contract::{
    ArticleNameAlreadyUsed, ArticleOfAnInvoiceLine, ErrorDto, ExactInvoice, ExactInvoiceLine,
    ExactLinePrice, ExactPurchasePriceOfALine, FirstOfferGiven, FirstOfferPriced,
    InvoiceChangeGiven, InvoiceLineCorrectionGiven, InvoiceLineLinkGiven, InvoicePreview,
    PackNotConverting, ProposalInterpreted, ProposedArticle, ProposedCreation, ProposedKind,
    Ratio as ExactRatio, RefusedField, RefusedFile, ShownInvoiceFields, ShownInvoiceFile,
    ShownInvoiceLine, ShownInvoiceLinePrice, ShownInvoiceLineProposal, ShownInvoiceLineState,
    ShownInvoiceRead, ShownInvoiceState, ShownInvoiceTotal, Tone, Toned, TypedQuantity, WithExact,
    sentence_of,
};
use crate::purchasing::PurchasingPorts;

/// What the note of the file says of its last reading, before when it was.
const READ_BY_AI: &str = "Analys\u{E9}e par l'IA";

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
pub(super) fn packs_shown(packs: &Ratio, pack: &Pack) -> String {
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

/// What is said of a line linked to an offer whose price of the invoice's day is set already, as
/// the recording writes it (`PriceOnTheDay`): another invoice gave it at another price, which the
/// recording refuses; the person typed it at another price, which the recording corrects. Whether
/// it refuses.
fn same_day_said(priced: &LinePriced, day: Option<&CalendarDay>) -> Option<(String, bool)> {
    let day = day.map_or_else(String::new, shown_day);
    match &priced.on_the_day {
        PriceOnTheDay::Refused { .. } => {
            let number = match priced.same_day.as_ref().map(|same_day| &same_day.set_by) {
                Some(SameDayPriceBy::AnotherInvoice {
                    number: Some(number),
                    ..
                }) => number.clone(),
                _ => "sans num\u{E9}ro".to_string(),
            };
            Some((
                format!("Le prix du {day} vient d\u{E9}j\u{E0} de la facture {number}."),
                true,
            ))
        }
        PriceOnTheDay::Correct(typed) if typed.invoice_id().is_none() => Some((
            format!(
                "Corrige le prix du {day} saisi \u{E0} la main, {}.",
                shown_amount(typed.amount())
            ),
            false,
        )),
        _ => None,
    }
}

/// A quantity as a person types it in a field: its number without the spaces between its groups
/// of digits, and its unit.
fn typed_of(quantity: &comptoir_kernel::Quantity) -> TypedQuantity {
    TypedQuantity {
        value: shown_quantity_value(quantity.value())
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect(),
        unit: quantity.unit().into(),
    }
}

/// What the line gives in the pack of an offer, as said under it: `plaque de 1 kg, 9,20 € /
/// kg`, the pack alone while it gives no price.
fn offer_said(pack: &Pack, priced: Option<&Result<LinePriced, LineNotPriced>>) -> String {
    match priced {
        Some(Ok(priced)) => format!("{}, {}", shown_pack(pack), first_price_shown(priced)),
        _ => shown_pack(pack),
    }
}

/// What "Ou le créer" is seeded with for a line to link (`ShownInvoiceLineProposal`): what its
/// reading proposed, else, for a line read before the proposals, a unit printed as its pack and its
/// pack as printed when it is no unit; and on top of "Relier à un article", the article of its
/// name or the one another line creates.
fn shown_proposal(
    line: &InvoiceLine,
    read: &LineRead,
    places: &HashMap<InvoiceLineId, usize>,
) -> ShownInvoiceLineProposal {
    let printed = line.pack_name();
    let unit_printed = printed.and_then(purchasing::pack_of_a_unit);
    let (existing_article, created_by_line) = match &read.proposed {
        Some(LineProposed::Existing {
            article,
            pack,
            priced,
        }) => {
            // Without a supplier, the offer is added once it is chosen (CPT-27 of the acceptance
            // of 0.3.0-rc.2).
            let supplier_to_choose = matches!(
                read.matched,
                LineMatched::ToLink(LineToLink::SupplierToChoose)
            );
            let said = match (pack, supplier_to_choose) {
                (None, false) => "Une offre de plus chez ce fournisseur.".to_string(),
                (None, true) => "Une offre de plus, une fois le fournisseur choisi.".to_string(),
                (Some(pack), false) => format!(
                    "Une offre de plus{BEFORE_A_COLON} {}.",
                    offer_said(pack, priced.as_ref())
                ),
                (Some(pack), true) => format!(
                    "Une offre de plus, une fois le fournisseur choisi{BEFORE_A_COLON} {}.",
                    offer_said(pack, priced.as_ref())
                ),
            };
            let found = ProposedArticle {
                article_id: article.id().into(),
                name: article.name().value().to_string(),
                icon: article.icon().as_str().to_string(),
                pack_size: pack.as_ref().map(|pack| typed_of(pack.size())),
                said,
            };
            (Some(found), None)
        }
        Some(LineProposed::CreatedBy {
            line_id,
            article,
            pack: Some(pack),
            priced,
        }) => {
            let creation = ProposedCreation {
                line_number: places.get(line_id).map_or(0, |place| *place as u32),
                name: article.name.value().to_string(),
                article_type: article.article_type.into(),
                unit: article.unit.into(),
                pack_size: typed_of(pack.size()),
                pack_name: pack.name().map(str::to_string),
                note: line.proposal().and_then(|proposal| proposal.note()),
                said: format!(
                    "Sa deuxi\u{E8}me offre{BEFORE_A_COLON} {}.",
                    offer_said(pack, priced.as_ref())
                ),
            };
            (None, Some(creation))
        }
        _ => (None, None),
    };
    let Some(proposal) = line.proposal() else {
        // A line read before the proposals: a unit printed is its pack, a pack printed its
        // container, neither interpreted.
        let pack_name = printed
            .filter(|_| unit_printed.is_none())
            .map(str::to_string);
        return ShownInvoiceLineProposal {
            kind: None,
            name: None,
            article_type: None,
            unit: unit_printed.as_ref().map(|pack| dosed_in_for(pack).into()),
            pack_size: unit_printed.as_ref().map(typed_of),
            pack_name,
            note: None,
            interpreted: ProposalInterpreted {
                name: false,
                article_type: false,
                unit: false,
                pack_size: false,
                pack_name: false,
                note: false,
            },
            existing_article,
            created_by_line,
        };
    };
    let kind = match proposal.kind {
        purchasing::ProposedKind::Article => ProposedKind::Article,
        purchasing::ProposedKind::Charge => ProposedKind::Charge,
        purchasing::ProposedKind::Discount => ProposedKind::Discount,
    };
    // The name of an article of the station, or of one another line creates, is not proposed
    // again: the form would make a duplicate.
    let name = proposal
        .name
        .as_ref()
        .filter(|_| existing_article.is_none() && created_by_line.is_none())
        .map(|name| name.value().to_string());
    let note = proposal.note();
    ShownInvoiceLineProposal {
        kind: Some(kind),
        interpreted: ProposalInterpreted {
            name: name.is_some(),
            article_type: proposal.article_type.is_some(),
            unit: proposal.unit.is_some(),
            pack_size: proposal.pack_size.is_some(),
            pack_name: proposal.pack_name.is_some(),
            note: note.is_some(),
        },
        name,
        article_type: proposal.article_type.map(Into::into),
        unit: proposal.unit.map(Into::into),
        pack_size: proposal.pack_size.as_ref().map(typed_of),
        pack_name: proposal.pack_name.clone(),
        note,
        existing_article,
        created_by_line,
    }
}

/// The words of a line as its row shows it, at its place among the lines.
fn shown_line(
    line: &InvoiceLine,
    read: &LineRead,
    places: &HashMap<InvoiceLineId, usize>,
    day: Option<&CalendarDay>,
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
                && let Some((day_said, refuses)) = same_day_said(priced, day)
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
            // A line its reading takes for a charge says so, to be left, once the supplier is
            // chosen.
            if *why != LineToLink::SupplierToChoose
                && line
                    .proposal()
                    .is_some_and(|proposal| proposal.kind == purchasing::ProposedKind::Charge)
            {
                "Ressemble \u{E0} des frais".to_string()
            } else {
                to_link_said(why)
            },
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
    let proposal =
        (state == ShownInvoiceLineState::ToLink).then(|| shown_proposal(line, read, places));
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
        proposal,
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
                || READING_UNDER_WAY.to_string(),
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
/// its file with when it was last read and what its readings cost. The reads of `read_invoice`
/// (the invoice, the venue, its supplier, what each line is linked to and the number of each
/// other invoice that priced an offer on its day), then its last reading by AI.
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
    Ok(
        read_invoice_with_exact_inner(invoices, venue, ledger, station_time, invoice_id)
            .await?
            .shown,
    )
}

/// A purchase price of the offer of a line, exact.
fn exact_purchase_price(price: &purchasing::PurchasePrice) -> ExactPurchasePriceOfALine {
    ExactPurchasePriceOfALine {
        purchase_price_id: price.id().to_string(),
        day: price.date().to_string(),
        amount: euros_of(price.amount()),
    }
}

/// The price a line gives its offer, exact: the price the recording of this invoice wrote, its
/// source this invoice; or the price of that day or before it that the line matched, for which
/// nothing is written; or whether recording the invoice writes it.
fn exact_line_price(read: &LineRead, recorded: bool) -> Option<ExactLinePrice> {
    let priced = match &read.matched {
        LineMatched::Offer {
            priced: Ok(priced), ..
        }
        | LineMatched::ArticleToGainAnOffer {
            priced: Ok(priced), ..
        }
        | LineMatched::ToCreate {
            priced: Ok(priced), ..
        } => priced,
        _ => return None,
    };
    let before = match &priced.compared {
        PriceCompared::First => None,
        PriceCompared::Unchanged { before }
        | PriceCompared::Rise { before, .. }
        | PriceCompared::Fall { before, .. } => Some(before),
    };
    let set_by_this_invoice = priced
        .same_day
        .as_ref()
        .filter(|same_day| same_day.set_by == SameDayPriceBy::ThisInvoice);
    let wrote = set_by_this_invoice
        .filter(|_| recorded)
        .map(|same_day| exact_purchase_price(&same_day.price));
    let matched = match (&priced.on_the_day, &wrote) {
        (PriceOnTheDay::Nothing, None) => priced
            .same_day
            .as_ref()
            .map(|same_day| &same_day.price)
            .or(before)
            .map(exact_purchase_price),
        _ => None,
    };
    Some(ExactLinePrice {
        amount: euros_of(&priced.price),
        unit_price: priced.unit_price.as_ref().map(euros_of),
        before: before.map(|price| euros_of(price.amount())),
        wrote,
        matched,
        to_write: !recorded && read.writes_a_price(),
    })
}

/// A line of an invoice, exact.
fn exact_line(line: &InvoiceLine, read: &LineRead, recorded: bool) -> ExactInvoiceLine {
    ExactInvoiceLine {
        line_id: line.id().to_string(),
        quantity: line.quantity().map(ExactRatio::of),
        unit_price: line.unit_price().map(euros_of),
        amount: amount_of(line).as_ref().map(euros_of),
        price: exact_line_price(read, recorded),
    }
}

/// The invoice as `read_invoice_inner` reads it, with its amount, the total of its lines and each
/// line exact beside it, the price each line wrote or matched among them (CPT-29.10).
pub async fn read_invoice_with_exact_inner<U, V, L, E>(
    invoices: &U,
    venue: &V,
    ledger: &L,
    station_time: &dyn StationTime,
    invoice_id: Uuid,
) -> Result<WithExact<ShownInvoiceRead, ExactInvoice>, ErrorDto>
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
    let subject_to_vat = read.subject_to_vat;
    let supplier = read.supplier.as_ref();
    let last_read = match invoice.readings().last() {
        Some(reading) => ledger
            .find_reading(reading.id)
            .await
            .map_err(ErrorDto::database)?
            .map(|reading| reading.at),
        None => None,
    };
    let places: HashMap<InvoiceLineId, usize> = invoice
        .lines()
        .iter()
        .enumerate()
        .map(|(place, line)| (line.id(), place + 1))
        .collect();
    let lines: Vec<ShownInvoiceLine> = invoice
        .lines()
        .iter()
        .zip(&read.lines)
        .map(|(line, line_read)| shown_line(line, line_read, &places, invoice.date()))
        .collect();
    let to_link = read
        .lines
        .iter()
        .filter(|line| matches!(line.matched, LineMatched::ToLink(_)))
        .count() as u64;
    let prices = read
        .lines
        .iter()
        .filter(|line| line.writes_a_price())
        .count() as u64;
    let to_review = invoice.state() == &InvoiceState::ToReview;
    let supplier_name = supplier.map(|found| found.name().value());
    let amount = if subject_to_vat {
        invoice.amount_excluding_vat()
    } else {
        invoice.amount_including_vat()
    };
    let today = station_time.today();
    let recorded = matches!(invoice.state(), InvoiceState::Recorded { .. });
    let exact = ExactInvoice {
        amount: amount.map(euros_of),
        lines_total: read.totals.lines.as_ref().map(euros_of),
        lines: invoice
            .lines()
            .iter()
            .zip(&read.lines)
            .map(|(line, line_read)| exact_line(line, line_read, recorded))
            .collect(),
    };
    let shown = ShownInvoiceRead {
        id: invoice.id().into(),
        state: state_of(invoice.state()),
        title: title_of(invoice, station_time),
        subtitle: subtitle_of(invoice, supplier_name, to_link, station_time),
        fields: ShownInvoiceFields {
            supplier_id: supplier.map(|found| Uuid::from(found.id())),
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
            read_shown: last_read.map(|at| {
                let when = checked_shown(station_time.at_the_station(at), today);
                format!("{READ_BY_AI} {when}")
            }),
        },
    };
    Ok(WithExact { shown, exact })
}

// The file of an invoice.

/// A page of a PDF drawn as a PNG, the page it is, counted from 1, and the pages of the PDF, none
/// when they cannot be counted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrawnPage {
    pub png: Vec<u8>,
    pub page: usize,
    pub pages: Option<usize>,
}

/// A page of a PDF drawn as a picture, with its pages counted: by `sips` on macOS, WebKit on High
/// Sierra showing no PDF in a page.
pub trait InvoicePages {
    /// The page asked of the PDF, counted from 1, the last when it has fewer, the first when they
    /// cannot be counted, and its pages; none when it cannot be drawn.
    fn page_of(&self, pdf: &[u8], page: usize) -> impl Future<Output = Option<DrawnPage>> + Send;
}

/// Opens the file of an invoice in Aperçu, from a copy of its own.
pub trait InvoiceFileOpening {
    /// Opens the file of this name and these bytes of the invoice in Aperçu, its copy written
    /// again: why not, when it cannot.
    fn open_in_preview(
        &self,
        invoice_id: Uuid,
        name: &str,
        bytes: &[u8],
    ) -> impl Future<Output = Result<(), String>> + Send;

    /// Removes the copy of the file of the invoice, if one was opened.
    fn forget(&self, invoice_id: Uuid) -> impl Future<Output = ()> + Send;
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

/// The refusal of a file whose page is not drawn.
fn not_drawn(name: &str) -> ErrorDto {
    ErrorDto::FileUnreadable {
        message: sentence_of("the page of the file cannot be drawn"),
        data: RefusedFile {
            name: name.to_string(),
        },
    }
}

/// The picture of a page of the file of an invoice, counted from 1 (the preview's pages, an
/// addition of the acceptance of 0.3.0-rc.2): for a PDF, a PNG that page is drawn as, the last
/// when it has fewer, with its pages; for a photo, the photo as it was made ready to be read, a
/// JPEG, its one page whatever the page asked. Refused `unknown_invoice`, and `file_unreadable`
/// when no picture is made of it.
pub async fn read_invoice_preview_inner<U, D, P, E>(
    invoices: &U,
    drawing: &D,
    photos: &P,
    invoice_id: Uuid,
    page: u32,
) -> Result<InvoicePreview, ErrorDto>
where
    U: InvoiceListing<Error = E>,
    D: InvoicePages,
    P: PhotoPreparation,
    E: Display,
{
    let file = file_of(invoices, invoice_id).await?;
    let (media_type, drawn) = match file.kind() {
        InvoiceFileKind::Pdf => {
            let asked = usize::try_from(page.max(1)).unwrap_or(usize::MAX);
            let drawn = drawing
                .page_of(file.bytes(), asked)
                .await
                .ok_or_else(|| not_drawn(file.name()))?;
            ("image/png", drawn)
        }
        _ => {
            let prepared = prepare_photo(photos, file.bytes())
                .await
                .map_err(|_| not_drawn(file.name()))?;
            let drawn = DrawnPage {
                png: prepared.jpeg().to_vec(),
                page: 1,
                pages: Some(1),
            };
            ("image/jpeg", drawn)
        }
    };
    let counted = |count: usize| u32::try_from(count).unwrap_or(u32::MAX);
    Ok(InvoicePreview {
        media_type: media_type.to_string(),
        base64: BASE64.encode(drawn.png),
        page: counted(drawn.page),
        pages: counted(drawn.pages.unwrap_or(1)),
        pages_shown: drawn.pages.map_or_else(String::new, |pages| {
            shown_count(pages as u64, "page", "pages")
        }),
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
        .open_in_preview(invoice_id, file.name(), file.bytes())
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
                data: Box::new(PackNotConverting {
                    field: field.to_string(),
                    offer_id,
                    line_id: None,
                    from: dimension_key(from),
                    to: dimension_key(to),
                }),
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
        LinkInvoiceLineOutcome::InvalidNote => ErrorDto::invalid_input("note", &refusal.message),
        LinkInvoiceLineOutcome::NameAlreadyUsed => ErrorDto::ArticleNameAlreadyUsed {
            message,
            data: ArticleNameAlreadyUsed {
                article: None,
                line_id: None,
            },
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
        pack_name: article.pack_name,
        note: article.note,
        actor: ports.actor.clone(),
    };
    let answer =
        mark_invoice_line_to_create(LinkInvoiceLinePorts { writes: ports.unit }, request).await;
    linked(answer, LinkedTo::Created, &typed_name)
}

/// The first offer of the article "Ou le créer" would create, as the form shows it before it is
/// sent (`FirstOfferPriced`): its pack, and the price the line gives it per kilogram, litre or
/// piece of the unit given (`0,25 € / pièce`), else of its pack; `null` while the size typed is
/// none, the price while the line has none or the pack converts to neither the line's nor that
/// unit. Refused `unknown_invoice`.
pub async fn read_invoice_line_first_offer_inner<U, V, E>(
    invoices: &U,
    venue: &V,
    invoice_id: Uuid,
    line_id: Uuid,
    offer: FirstOfferGiven,
) -> Result<FirstOfferPriced, ErrorDto>
where
    U: InvoiceListing<Error = E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    let nothing = FirstOfferPriced {
        pack_shown: None,
        price_shown: None,
    };
    let Ok(pack_size) = typed_quantity("packSize", &offer.pack_size) else {
        return Ok(nothing);
    };
    let Ok(pack) = Pack::define(purchasing::PackDescription {
        size: pack_size.clone(),
        name: offer.pack_name,
    }) else {
        return Ok(nothing);
    };
    let priced = price_of_a_first_offer(
        PriceOfAFirstOfferPorts { invoices, venue },
        invoice_id.into(),
        line_id.into(),
        offer.unit.into(),
        pack_size,
    )
    .await
    .map_err(ErrorDto::database)?
    .map_err(|refusal| ErrorDto::UnknownInvoice {
        message: sentence_of(&refusal.message),
    })?;
    Ok(FirstOfferPriced {
        pack_shown: Some(shown_pack(&pack)),
        price_shown: priced.as_ref().map(first_price_shown),
    })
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

/// Puts a line marked to create its article back to link (CPT-22 of the acceptance of
/// 0.3.0-rc.2): "Annuler" of the banner shown after "Créer et relier", the line being outside the
/// journal until the recording. Refused `unknown_invoice`, `unknown_invoice_line` and
/// `invoice_recorded`.
pub async fn unlink_invoice_line_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    invoice_id: Uuid,
    line_id: Uuid,
) -> Result<(), ErrorDto>
where
    U: WriteUnit<Error = E, Stores: InvoiceStores<E>>,
    E: Display,
{
    let request = UnlinkInvoiceLineRequest {
        invoice_id: invoice_id.into(),
        line_id: line_id.into(),
        actor: ports.actor.clone(),
    };
    let answer = unlink_invoice_line(LinkInvoiceLinePorts { writes: ports.unit }, request).await;
    linked(answer, LinkedTo::Article, "")
}

/// Discards an invoice not recorded with its file. Refused `unknown_invoice` and
/// `invoice_recorded`, a recorded invoice being undone from the journal instead.
pub async fn discard_invoice_inner<U, A, R, C, O, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    opening: &O,
    invoice_id: Uuid,
) -> Result<(), ErrorDto>
where
    U: WriteUnit<Error = E, Stores: InvoiceStores<E>>,
    O: InvoiceFileOpening,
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
        })?;
    opening.forget(invoice_id).await;
    Ok(())
}

#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use comptoir_sqlite::SqliteReadingLedger;
    use tauri::State;
    use uuid::Uuid;

    use crate::assistant::{PreviewOpening, SipsPages, SipsPreparation};
    use crate::commands::ReadingsOfTheStation;
    use crate::contract::{
        ArticleOfAnInvoiceLine, ErrorDto, FirstOfferGiven, FirstOfferPriced, InvoiceChangeGiven,
        InvoiceLineCorrectionGiven, InvoiceLineLinkGiven, InvoicePreview, ShownInvoiceRead,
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

    /// The picture of a page of the file of an invoice, by `sips`: `read_invoice_preview_inner`.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_invoice_preview(
        purchasing: State<'_, Purchasing>,
        invoice_id: Uuid,
        page: u32,
    ) -> Result<InvoicePreview, ErrorDto> {
        let ports = purchasing.ports().await;
        let drawing = SipsPages::default();
        super::read_invoice_preview_inner(ports.unit, &drawing, &SipsPreparation, invoice_id, page)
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
        super::open_invoice_file_inner(ports.unit, &PreviewOpening::default(), invoice_id).await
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

    /// The price of the first offer of an article a line would create:
    /// `read_invoice_line_first_offer_inner`.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_invoice_line_first_offer(
        purchasing: State<'_, Purchasing>,
        invoice_id: Uuid,
        line_id: Uuid,
        offer: FirstOfferGiven,
    ) -> Result<FirstOfferPriced, ErrorDto> {
        let ports = purchasing.ports().await;
        super::read_invoice_line_first_offer_inner(
            ports.unit,
            &VatOfTheVenue(ports.unit),
            invoice_id,
            line_id,
            offer,
        )
        .await
    }

    /// A line marked to create its article put back to link: `unlink_invoice_line_inner`.
    #[tauri::command]
    #[specta::specta]
    pub async fn unlink_invoice_line(
        purchasing: State<'_, Purchasing>,
        invoice_id: Uuid,
        line_id: Uuid,
    ) -> Result<(), ErrorDto> {
        let ports = purchasing.ports().await;
        super::unlink_invoice_line_inner(&ports, invoice_id, line_id).await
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
        super::discard_invoice_inner(&ports, &PreviewOpening::default(), invoice_id).await
    }
}
