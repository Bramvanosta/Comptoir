//! What the reading proposes of a line to link, as the inspector and the list show it (CPT-2 of the
//! acceptance of 0.3.0-rc.1; CPT-20 of the acceptance of 0.3.0-rc.2, decisions.md, "The reading
//! fills the article, its variant and the offer"): the article of the station it is, the variant
//! its offer goes into, that offer and its details; the article another line creates; or what "Ou
//! le créer" is seeded with. Every word is written here.

use std::collections::HashMap;

use super::invoice_reviewed::{first_price_shown, typed_of};
use super::offers::shown_pack;
use crate::contract::{
    ProposalInterpreted, ProposedArticle, ProposedCreation, ProposedKind, ProposedOfferShown,
    ProposedVariantShown, ShownInvoiceLineProposal, VariantChoice,
};
use comptoir_kernel::{
    BEFORE_A_COLON, Sign, joined_in_french, shown_amount, shown_by_reference_unit, shown_count,
    shown_number,
};
use comptoir_purchasing::{
    self as purchasing, Invoice, InvoiceLine, InvoiceLineId, InvoiceLineLink, InvoiceLineProposal,
    LineMatched, LineNotPriced, LinePriced, LineProposed, LineRead, LineToLink, Pack,
    ProposedVariant, dosed_in_for,
};

/// What the line of an invoice is, around the proposal of one line: its lines, the place of each,
/// and the name of its supplier, none to choose.
pub(super) struct AroundTheLine<'a> {
    pub invoice: &'a Invoice,
    pub places: &'a HashMap<InvoiceLineId, usize>,
    pub supplier: Option<&'a str>,
}

/// A text with its first letter in lower case, as it follows a colon in a list of details.
fn lower_first(text: &str) -> String {
    let mut letters = text.chars();
    match letters.next() {
        Some(first) => first.to_lowercase().chain(letters).collect(),
        None => String::new(),
    }
}

/// A text with its first letter in upper case, as a sentence starts.
fn upper_first(text: &str) -> String {
    let mut letters = text.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => String::new(),
    }
}

/// The details of the offer the reading read, each a tag of the card: the brand, the range and
/// the label as read, the note after `Note : ` (`Note : blanche, réf. BX-2008`).
fn details_tags(proposal: Option<&InvoiceLineProposal>) -> Vec<String> {
    let Some(proposal) = proposal else {
        return Vec::new();
    };
    let mut tags: Vec<String> = [&proposal.brand, &proposal.range, &proposal.label]
        .into_iter()
        .flatten()
        .cloned()
        .collect();
    if let Some(note) = proposal.note() {
        tags.push(format!("Note{BEFORE_A_COLON} {}", lower_first(&note)));
    }
    tags
}

/// The details of the offer the reading read, as "Détails de l'offre" says them closed: `Gamme :
/// kraft ; note : 12 x 25 cm, réf. SC-1225`; none without any.
fn details_shown(proposal: &InvoiceLineProposal) -> Option<String> {
    let note = proposal.note().map(|note| lower_first(&note));
    let parts: Vec<String> = [
        ("marque", proposal.brand.clone()),
        ("gamme", proposal.range.clone()),
        ("label", proposal.label.clone()),
        ("note", note),
    ]
    .into_iter()
    .filter_map(|(what, value)| value.map(|value| format!("{what}{BEFORE_A_COLON} {value}")))
    .collect();
    (!parts.is_empty()).then(|| upper_first(&parts.join(" ; ")))
}

/// The numbers of lines as a sentence says them: `7`, `7 et 9`, `7 à 10` for a run of three or
/// more, each run so.
fn numbers_said(numbers: &[usize]) -> String {
    let mut runs: Vec<String> = Vec::new();
    let mut at = 0;
    while at < numbers.len() {
        let mut end = at;
        while end + 1 < numbers.len() && numbers[end + 1] == numbers[end] + 1 {
            end += 1;
        }
        if end - at >= 2 {
            runs.push(format!(
                "{} \u{E0} {}",
                shown_number(numbers[at] as u64),
                shown_number(numbers[end] as u64)
            ));
        } else {
            runs.extend(
                numbers[at..=end]
                    .iter()
                    .map(|number| shown_number(*number as u64)),
            );
        }
        at = end + 1;
    }
    joined_in_french(&runs)
}

/// The lines after this one, still to link, that propose the article of its name in another
/// variant: their numbers and their variants, in the order of the invoice.
fn later_variants_of(line: &InvoiceLine, around: &AroundTheLine<'_>) -> Vec<(usize, String)> {
    let place = around.places.get(&line.id()).copied().unwrap_or(0);
    other_variants_of(line, around)
        .into_iter()
        .filter(|(number, _)| *number > place)
        .collect()
}

/// The other lines, before and after this one, still to link, that propose the article of its
/// name in another variant: their numbers and their variants, in the order of the invoice.
fn other_variants_of(line: &InvoiceLine, around: &AroundTheLine<'_>) -> Vec<(usize, String)> {
    let Some(proposal) = line.proposal() else {
        return Vec::new();
    };
    let (Some(name), Some(variant)) = (&proposal.name, &proposal.variant) else {
        return Vec::new();
    };
    around
        .invoice
        .lines()
        .iter()
        .filter(|other| other.id() != line.id())
        .filter(|other| other.link().is_to_link())
        .filter_map(|other| {
            let theirs = other.proposal()?;
            let their_variant = theirs.variant.as_ref()?;
            (theirs.name.as_ref()?.is_same_as(name) && !their_variant.is_same_as(variant)).then(
                || {
                    (
                        around.places.get(&other.id()).copied().unwrap_or(0),
                        their_variant.value().to_string(),
                    )
                },
            )
        })
        .collect()
}

/// `la ligne 7` or `les lignes 7 à 10`.
fn the_lines(numbers: &[usize]) -> String {
    if numbers.len() == 1 {
        format!("La ligne {}", numbers_said(numbers))
    } else {
        format!("Les lignes {}", numbers_said(numbers))
    }
}

/// The offer a line gives, as the card shows it.
fn offer_shown(
    supplier: Option<&str>,
    pack: Option<&Pack>,
    priced: Option<&Result<LinePriced, LineNotPriced>>,
) -> ProposedOfferShown {
    ProposedOfferShown {
        supplier: supplier.map(str::to_string),
        pack: pack.map(shown_pack),
        price: match priced {
            Some(Ok(priced)) => Some(first_price_shown(priced)),
            _ => None,
        },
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

/// How the price a line gives its offer compares with the preferred offer, which stays it: `, 0,06
/// € de moins par kg que Minoterie exemple, qui reste retenue`; empty without a price to compare.
fn compared_with_the_preferred(
    priced: Option<&Result<LinePriced, LineNotPriced>>,
    preferred: Option<&purchasing::PreferredKept>,
) -> String {
    let (Some(Ok(priced)), Some(preferred)) = (priced, preferred) else {
        return String::new();
    };
    let (Some(ours), Some(theirs)) = (&priced.unit_price, &preferred.unit_price) else {
        return String::new();
    };
    let per = shown_by_reference_unit(priced.per.unit());
    let supplier = preferred.supplier.value();
    let difference = ours.minus(theirs);
    let (amount, how) = match difference.sign() {
        Sign::Negative => (theirs.minus(ours), "de moins"),
        Sign::Positive => (difference, "de plus"),
        Sign::Zero => {
            return format!(", au m\u{EA}me prix {per} que {supplier}, qui reste retenue");
        }
    };
    format!(
        ", {} {how} {per} que {supplier}, qui reste retenue",
        shown_amount(&amount)
    )
}

/// The article of the station on top of "Relier à un article" (`LineProposed::Existing`).
fn proposed_article(
    line: &InvoiceLine,
    read: &LineRead,
    around: &AroundTheLine<'_>,
) -> Option<ProposedArticle> {
    let Some(LineProposed::Existing {
        article,
        is_sure,
        variants,
        variant,
        offers,
        preferred,
        details_of_its_offers,
        pack,
        priced,
    }) = &read.proposed
    else {
        return None;
    };
    let (is_sure, offers, preferred) = (*is_sure, *offers, preferred.as_ref());
    let (pack, priced) = (pack.as_ref(), priced.as_ref());
    let names: Vec<&str> = variants
        .iter()
        .map(|variant| variant.name().value())
        .collect();
    let counted = shown_count(variants.len() as u64, "variante", "variantes");
    let subtitle = match variant {
        _ if variants.is_empty() && matches!(variant, ProposedVariant::FirstVariants { .. }) => {
            format!(
                "Dans tes articles, sans variante, {}",
                shown_count(offers as u64, "offre", "offres")
            )
        }
        _ if variants.is_empty() => "Dans tes articles, sans variante".to_string(),
        ProposedVariant::New(Some(_)) => {
            format!(
                "Dans tes articles, {counted}{BEFORE_A_COLON} {}",
                names.join(", ")
            )
        }
        _ => format!("Dans tes articles, {counted}"),
    };
    // Without a supplier, the offer is added once it is chosen (CPT-27 of the acceptance of
    // 0.3.0-rc.2).
    let supplier_to_choose = matches!(
        read.matched,
        LineMatched::ToLink(LineToLink::SupplierToChoose)
    );
    let said = match (pack, supplier_to_choose, variant) {
        (None, true, _) => "Une offre de plus, une fois le fournisseur choisi.".to_string(),
        (Some(pack), true, _) => format!(
            "Une offre de plus, une fois le fournisseur choisi{BEFORE_A_COLON} {}.",
            offer_said(pack, priced)
        ),
        (_, false, ProposedVariant::New(Some(name))) => {
            let others: Vec<&str> = names.clone();
            let menu = if others.is_empty() {
                String::new()
            } else {
                format!(" Le menu propose aussi {}.", joined_in_french(&others))
            };
            format!(
                "Relier cr\u{E9}e la variante {} avec cette offre, sa retenue.{menu}",
                name.value()
            )
        }
        (_, false, ProposedVariant::New(None)) => {
            "Choisis la variante de cette offre dans le menu.".to_string()
        }
        (_, false, ProposedVariant::FirstVariants { .. }) => String::new(),
        (None, false, _) => "Une offre de plus chez ce fournisseur.".to_string(),
        (Some(pack), false, existing) => {
            let compared = compared_with_the_preferred(priced, preferred);
            let of_the_variant = match existing {
                ProposedVariant::Existing(kept) => format!(" pour {}", kept.name().value()),
                _ => String::new(),
            };
            if compared.is_empty() {
                format!(
                    "Une offre de plus{of_the_variant}{BEFORE_A_COLON} {}.",
                    offer_said(pack, priced)
                )
            } else {
                format!("Une offre de plus{of_the_variant}{compared}.")
            }
        }
    };
    let variant_shown = match variant {
        ProposedVariant::None => ProposedVariantShown::None,
        ProposedVariant::Existing(kept) => ProposedVariantShown::Existing {
            variant_id: kept.id().into(),
            name: kept.name().value().to_string(),
        },
        ProposedVariant::New(name) => ProposedVariantShown::New {
            name: name.as_ref().map(|name| name.value().to_string()),
        },
        ProposedVariant::FirstVariants {
            of_the_line,
            of_its_offers,
        } => {
            let new = of_the_line.value();
            let offers_said = if offers == 1 {
                format!("Cette offre va dans {new}. Ton offre va dans{BEFORE_A_COLON}")
            } else {
                format!(
                    "Cette offre va dans {new}. Tes {} vont dans{BEFORE_A_COLON}",
                    shown_count(offers as u64, "offre", "offres")
                )
            };
            let read_said = if of_its_offers.is_some() && !details_of_its_offers.is_empty() {
                format!(
                    "Lu dans leurs d\u{E9}tails{BEFORE_A_COLON} {}. Les recettes gardent leur prix.",
                    details_of_its_offers.join(", ")
                )
            } else {
                "Les recettes gardent leur prix.".to_string()
            };
            ProposedVariantShown::FirstVariants {
                of_the_line: new.to_string(),
                of_its_offers: of_its_offers
                    .as_ref()
                    .map(|name| name.value().to_string())
                    .unwrap_or_default(),
                line_said: format!("La ligne dit {new}, qui change l'usage."),
                offers_said,
                read_said,
                kept_said: format!("Une offre de plus ; {new} va dans sa gamme."),
            }
        }
    };
    let option_said = match pack {
        Some(pack) => format!(
            "{subtitle}. Le m\u{EA}me produit{BEFORE_A_COLON} une offre de plus, {}.",
            offer_said(pack, priced)
        ),
        None => format!("{subtitle}. Le m\u{EA}me produit{BEFORE_A_COLON} une offre de plus."),
    };
    let new_said = new_said(line.proposal());
    Some(ProposedArticle {
        article_id: article.id().into(),
        name: article.name().value().to_string(),
        icon: article.icon().as_str().to_string(),
        pack_size: pack.map(|pack| typed_of(pack.size())),
        said,
        subtitle,
        is_sure,
        variants: variants
            .iter()
            .map(|variant| VariantChoice {
                variant_id: variant.id().into(),
                name: variant.name().value().to_string(),
            })
            .collect(),
        variant: variant_shown,
        offer: offer_shown(around.supplier, pack, priced),
        details: details_tags(line.proposal()),
        option_said,
        new_said,
    })
}

/// What the option of a new article says when the reading hesitates: the name it proposes,
/// seeded in the form, and the brand, the range and the label read into its details
/// (`Cerneaux de pécan, prérempli ci-dessous depuis la ligne, gamme « extra » dans les
/// détails.`).
fn new_said(proposal: Option<&InvoiceLineProposal>) -> String {
    let Some(proposal) = proposal else {
        return "Pr\u{E9}rempli ci-dessous depuis la ligne.".to_string();
    };
    let read: Vec<String> = [
        ("marque", &proposal.brand),
        ("gamme", &proposal.range),
        ("label", &proposal.label),
    ]
    .into_iter()
    .filter_map(|(what, value)| {
        value
            .as_ref()
            .map(|value| format!("{what} \u{AB}\u{202F}{value}\u{202F}\u{BB}"))
    })
    .collect();
    let seeded = match &proposal.name {
        Some(name) => format!(
            "{}, pr\u{E9}rempli ci-dessous depuis la ligne",
            name.value()
        ),
        None => "Pr\u{E9}rempli ci-dessous depuis la ligne".to_string(),
    };
    if read.is_empty() {
        format!("{seeded}.")
    } else {
        format!(
            "{seeded}, {} dans les d\u{E9}tails.",
            joined_in_french(&read)
        )
    }
}

/// The article another line creates, on top of "Relier à un article" (`LineProposed::CreatedBy`).
fn proposed_creation(
    line: &InvoiceLine,
    around: &AroundTheLine<'_>,
    line_id: InvoiceLineId,
    article: &purchasing::ArticleToCreate,
    pack: &Pack,
    priced: Option<&Result<LinePriced, LineNotPriced>>,
) -> ProposedCreation {
    let number = around.places.get(&line_id).map_or(0, |place| *place);
    let proposal = line.proposal();
    let variant = proposal.and_then(|proposal| proposal.variant.as_ref());
    let subtitle = match &article.variant {
        Some(theirs) => format!(
            "Cr\u{E9}\u{E9} par la ligne {}, avec {}",
            shown_number(number as u64),
            theirs.value()
        ),
        None => format!(
            "Cr\u{E9}\u{E9} par la ligne {}",
            shown_number(number as u64)
        ),
    };
    let later = later_variants_of(line, around);
    let said = match variant {
        Some(_) if !later.is_empty() => {
            let numbers: Vec<usize> = later.iter().map(|(number, _)| *number).collect();
            let names: Vec<&str> = later.iter().map(|(_, name)| name.as_str()).collect();
            let verb = if numbers.len() == 1 {
                "ajoute"
            } else {
                "ajoutent"
            };
            format!(
                "{} {verb} de m\u{EA}me {}.",
                the_lines(&numbers),
                joined_in_french(&names)
            )
        }
        Some(variant) => format!(
            "Relier cr\u{E9}e la variante {} avec cette offre.",
            variant.value()
        ),
        None => format!(
            "Sa deuxi\u{E8}me offre{BEFORE_A_COLON} {}.",
            offer_said(pack, priced)
        ),
    };
    ProposedCreation {
        line_number: number as u32,
        name: article.name.value().to_string(),
        article_type: article.article_type.into(),
        unit: article.unit.into(),
        pack_size: typed_of(pack.size()),
        pack_name: pack.name().map(str::to_string),
        note: proposal.and_then(InvoiceLineProposal::note),
        said,
        variant: variant.map(|variant| variant.value().to_string()),
        brand: proposal.and_then(|proposal| proposal.brand.clone()),
        range: proposal.and_then(|proposal| proposal.range.clone()),
        label: proposal.and_then(|proposal| proposal.label.clone()),
        subtitle,
        offer: offer_shown(around.supplier, Some(pack), priced),
        details: details_tags(proposal),
    }
}

/// What "Ou le créer" is seeded with for a line to link (`ShownInvoiceLineProposal`): what its
/// reading proposed, else, for a line read before the proposals, a unit printed as its pack and its
/// pack as printed when it is no unit; and on top of "Relier à un article", the article of its
/// name or the one another line creates.
pub(super) fn shown_proposal(
    line: &InvoiceLine,
    read: &LineRead,
    around: &AroundTheLine<'_>,
) -> ShownInvoiceLineProposal {
    let printed = line.pack_name();
    let unit_printed = printed.and_then(purchasing::pack_of_a_unit);
    let (existing_article, created_by_line) = match &read.proposed {
        Some(LineProposed::Existing { .. }) => (proposed_article(line, read, around), None),
        Some(LineProposed::CreatedBy {
            line_id,
            article,
            pack: Some(pack),
            priced,
        }) => (
            None,
            Some(proposed_creation(
                line,
                around,
                *line_id,
                article,
                pack,
                priced.as_ref(),
            )),
        ),
        _ => (None, None),
    };
    let supplier = around.supplier.map(str::to_string);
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
            variant: None,
            brand: None,
            range: None,
            label: None,
            details_shown: None,
            variant_said: None,
            supplier,
            interpreted: ProposalInterpreted {
                name: false,
                article_type: false,
                unit: false,
                pack_size: false,
                pack_name: false,
                note: false,
                variant: false,
                brand: false,
                range: false,
                label: false,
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
    // again: the form would make a duplicate. One the reading is not sure of is: the person
    // chooses between it and a new article.
    let found_for_sure =
        existing_article.as_ref().is_some_and(|found| found.is_sure) || created_by_line.is_some();
    let name = proposal
        .name
        .as_ref()
        .filter(|_| !found_for_sure)
        .map(|name| name.value().to_string());
    let note = proposal.note();
    let variant = proposal
        .variant
        .as_ref()
        .map(|variant| variant.value().to_string());
    // Every other line of the group, before and after this one (acceptance of rc.3, CPT-41).
    let others = other_variants_of(line, around);
    let variant_said = (!others.is_empty()).then(|| {
        let numbers: Vec<usize> = others.iter().map(|(number, _)| *number).collect();
        let lines = the_lines(&numbers);
        if numbers.len() == 1 {
            format!("{lines} ajoute l'autre variante.")
        } else {
            format!("{lines} ajoutent les autres variantes.")
        }
    });
    ShownInvoiceLineProposal {
        kind: Some(kind),
        interpreted: ProposalInterpreted {
            name: name.is_some(),
            article_type: proposal.article_type.is_some(),
            unit: proposal.unit.is_some(),
            pack_size: proposal.pack_size.is_some(),
            pack_name: proposal.pack_name.is_some(),
            note: note.is_some(),
            variant: variant.is_some(),
            brand: proposal.brand.is_some(),
            range: proposal.range.is_some(),
            label: proposal.label.is_some(),
        },
        name,
        article_type: proposal.article_type.map(Into::into),
        unit: proposal.unit.map(Into::into),
        pack_size: proposal.pack_size.as_ref().map(typed_of),
        pack_name: proposal.pack_name.clone(),
        note,
        variant,
        brand: proposal.brand.clone(),
        range: proposal.range.clone(),
        label: proposal.label.clone(),
        details_shown: details_shown(proposal),
        variant_said,
        supplier,
        existing_article,
        created_by_line,
    }
}

/// What the subtitle of a line to link says of what its reading proposes, before it is linked
/// (`Farine exemple, T55 : une offre de plus`, `Nouvel article : Mascarpone`), and whether it
/// warns, the reading hesitating (`Ressemble à Noix de pécan exemple`); none when it proposes no
/// article.
pub(super) fn proposal_said(
    line: &InvoiceLine,
    read: &LineRead,
    places: &HashMap<InvoiceLineId, usize>,
) -> Option<(String, bool)> {
    let proposal = line.proposal()?;
    if proposal.kind != purchasing::ProposedKind::Article {
        return None;
    }
    match &read.proposed {
        Some(LineProposed::Existing {
            article,
            is_sure: false,
            ..
        }) => Some((format!("Ressemble \u{E0} {}", article.name().value()), true)),
        Some(LineProposed::Existing {
            article, variant, ..
        }) => {
            let name = article.name().value();
            Some((
                match variant {
                    ProposedVariant::None => format!("{name}{BEFORE_A_COLON} une offre de plus"),
                    ProposedVariant::Existing(kept) => format!(
                        "{name}, {}{BEFORE_A_COLON} une offre de plus",
                        kept.name().value()
                    ),
                    ProposedVariant::New(Some(new)) => {
                        format!("{name}{BEFORE_A_COLON} nouvelle variante {}", new.value())
                    }
                    ProposedVariant::New(None) => {
                        format!("{name}{BEFORE_A_COLON} variante \u{E0} choisir")
                    }
                    ProposedVariant::FirstVariants { .. } => {
                        format!("{name}{BEFORE_A_COLON} des variantes \u{E0} cr\u{E9}er")
                    }
                },
                false,
            ))
        }
        Some(LineProposed::CreatedBy {
            line_id, article, ..
        }) => {
            let number = shown_number(places.get(line_id).map_or(0, |place| *place) as u64);
            let name = article.name.value();
            Some((
                match &proposal.variant {
                    Some(variant) => format!(
                        "{name} (ligne {number}){BEFORE_A_COLON} nouvelle variante {}",
                        variant.value()
                    ),
                    None => format!("{name} (ligne {number}){BEFORE_A_COLON} une offre de plus"),
                },
                false,
            ))
        }
        None => {
            let name = proposal.name.as_ref()?.value();
            Some((
                match &proposal.variant {
                    Some(variant) => {
                        format!("Nouvel article{BEFORE_A_COLON} {name}, {}", variant.value())
                    }
                    None => format!("Nouvel article{BEFORE_A_COLON} {name}"),
                },
                false,
            ))
        }
    }
}

/// Whether a line to create gives an article an earlier line creates a variant of its own, a new
/// one for that article: the tag of its row says `variante créée` rather than `offre ajoutée`.
pub(super) fn adds_a_variant(
    invoice: &Invoice,
    line: &InvoiceLine,
    created_by: InvoiceLineId,
) -> bool {
    let InvoiceLineLink::ToCreate(this) = line.link() else {
        return false;
    };
    let Some(variant) = &this.variant else {
        return false;
    };
    !invoice
        .lines()
        .iter()
        .take_while(|other| other.id() != line.id())
        .skip_while(|other| other.id() != created_by)
        .any(|other| match other.link() {
            InvoiceLineLink::ToCreate(earlier) => {
                earlier.name.is_same_as(&this.name)
                    && earlier
                        .variant
                        .as_ref()
                        .is_some_and(|theirs| theirs.is_same_as(variant))
            }
            _ => false,
        })
}
