//! The operations of the offers: list the offers of an article, add one, choose the preferred one,
//! change the pack of one and delete one, each answering the JSON of the route of the TypeScript
//! server it replaced (removed in CPT-06.20) and its refusals as the typed error, with the code of
//! the route as its kind.

use std::collections::HashMap;
use std::fmt::Display;

use comptoir_journal::WriteFailure;
use comptoir_kernel::{
    Amount, CalendarDay, Name, Ratio as Exact, Refusal, Sign, Unit, shown_amount,
    shown_by_reference_unit, shown_day, shown_percent, shown_quantity, shown_quantity_value,
    shown_unit_price_amount,
};
use comptoir_purchasing::{
    self as purchasing, AddOfferOutcome, AddOfferPorts, AddOfferRequest,
    AddOfferWithItsPriceOutcome, AddOfferWithItsPricePorts, ArticleUses as UsesPort,
    ChangeOfferOutcome, ChangeOfferPorts, ChangeOfferRequest, ChoosePreferredOfferOutcome,
    ChoosePreferredOfferPorts, ChoosePreferredOfferRequest, DeleteOfferOutcome, DeleteOfferPorts,
    DeleteOfferRequest, FirstPrice, InvoiceId, ListOffersOfArticlePorts, ListOffersOutcome,
    ListedInvoice, ListedOffer, MAXIMUM_DETAIL_LENGTH, MAXIMUM_LINK_LENGTH,
    MAXIMUM_OFFER_NOTE_LENGTH, MAXIMUM_PACK_NAME_LENGTH, OfferField, OffersAndVariants, add_offer,
    add_offer_with_its_price, change_offer, choose_preferred_offer, delete_offer,
    list_offers_and_variants_of_article,
};
use uuid::Uuid;

use super::articles::{shown_unit_price_of, uses_of_an_article};
use super::input::{
    LONGEST_PACK_NAME_READ, MARGIN_FOR_THE_SPACES_OF_A_NAME, line_refused, typed_amount,
    typed_bounded, typed_date, typed_quantity,
};
use super::invoice_recorded::invoices_of_the_prices;
use super::purchase_prices::price_refused;
use super::unit_prices::unit_price_of;
use super::variants::{shown_variant, variant_of};
use crate::contract::{
    CurrentPrice, DifferenceWay, ErrorDto, Named, Offer, OfferAddition, OfferChange, OfferDetails,
    OfferDifference, OfferWithItsUnitPrice, OffersAndVariantsOfArticle, OffersWithTheirUnitPrices,
    PreferredOfferChoice, Quantity, Ratio, ShownOffer, ShownOffers, ShownWeight, TypedRefusal,
    sentence_of,
};
use crate::purchasing::{PurchasingPorts, PurchasingUnit};

/// The offers of the article that has the identifier, the preferred one first, then by the name
/// of the supplier, then by the pack, each with its current price and the unit price the article
/// has from it today at the venue.
pub async fn list_offers_of_article_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    article_id: Uuid,
) -> Result<OffersWithTheirUnitPrices, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    let offers = offers_of_article(ports, article_id).await?;
    Ok(OffersWithTheirUnitPrices {
        offers: offers.iter().map(listed_offer).collect(),
    })
}

/// The offers of the article that has the identifier as `list_offers_of_article_inner` answers
/// them, and its variants, the variant for the article first, then by name, each with its own
/// weights and the unit price of the article at its preferred offer: what the assistant reads of an
/// article.
pub async fn list_offers_and_variants_of_article_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    article_id: Uuid,
) -> Result<OffersAndVariantsOfArticle, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    let OffersAndVariants {
        offers, variants, ..
    } = offers_and_variants_of_article(ports, article_id).await?;
    Ok(OffersAndVariantsOfArticle {
        offers: offers.iter().map(listed_offer).collect(),
        variants: variants.iter().map(variant_of).collect(),
    })
}

/// The offers of the article that has the identifier as its page shows them, in the order of their
/// list, each value written: its pack, its current price, its unit price and its difference to the
/// preferred offer.
pub async fn list_shown_offers_of_article_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    article_id: Uuid,
) -> Result<ShownOffers, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    let today = ports.station_time.today();
    let OffersAndVariants {
        offers,
        variants,
        can_be_compared,
    } = offers_and_variants_of_article(ports, article_id).await?;
    let preferred = offers
        .iter()
        .find(|listed| listed.offer.is_preferred())
        .and_then(|listed| listed.unit_price.as_ref().ok());
    // The invoices the current prices came from, read once when one did.
    let invoices = invoices_of_the_prices(
        ports.unit,
        offers
            .iter()
            .filter_map(|listed| listed.unit_price.as_ref().ok())
            .map(|priced| &priced.price),
    )
    .await?;
    Ok(ShownOffers {
        offers: offers
            .iter()
            .map(|listed| {
                shown_offer(
                    listed,
                    preferred.map(|priced| priced.amount.euros()),
                    &today,
                    &invoices,
                )
            })
            .collect(),
        variants: variants.iter().map(shown_variant).collect(),
        can_be_compared,
        today_shown: shown_day(&today),
    })
}

/// The offers of the article that has the identifier, in the order of their list, or its refusal.
pub(super) async fn offers_of_article<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    article_id: Uuid,
) -> Result<Vec<ListedOffer>, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    Ok(offers_and_variants_of_article(ports, article_id)
        .await?
        .offers)
}

/// The offers of the article that has the identifier, in the order of their list, and its
/// variants, in theirs, or its refusal.
pub(super) async fn offers_and_variants_of_article<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    article_id: Uuid,
) -> Result<OffersAndVariants, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    let listed = list_offers_and_variants_of_article(
        ListOffersOfArticlePorts {
            articles: ports.unit,
            offers: ports.unit,
            station_time: ports.station_time,
        },
        article_id.into(),
    )
    .await
    .map_err(ErrorDto::database)?;
    listed.map_err(|refusal| match refusal.outcome {
        ListOffersOutcome::UnknownArticle => ErrorDto::UnknownArticle {
            message: sentence_of(&refusal.message),
        },
    })
}

/// Adds an offer of a supplier to the article that has the identifier, its creation journaled with
/// the actor of the ports. The first offer of an article is its preferred one. With a price, its
/// day read against today at the venue, the offer and that price are added in one write, or
/// neither.
pub async fn add_offer_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    article_id: Uuid,
    addition: OfferAddition,
) -> Result<Offer, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    if let Some(pack_name) = &addition.pack_name {
        typed_bounded("packName", pack_name, LONGEST_PACK_NAME_READ)?;
    }
    let typed_pack_name = addition.pack_name.clone().unwrap_or_default();
    let typed = purchasing::OfferDetails {
        brand: addition.brand,
        range: addition.range,
        label: addition.label,
        link: addition.link,
        note: addition.note,
    };
    details_bounded(&typed)?;
    let request = AddOfferRequest {
        article_id: article_id.into(),
        supplier_id: addition.supplier_id.into(),
        pack_size: typed_quantity("packSize", &addition.pack_size)?,
        pack_name: addition.pack_name,
        details: typed.clone(),
        variant_id: addition.variant_id.map(Into::into),
        actor: ports.actor.clone(),
    };
    let the_offer_refused = |refusal| offer_refused(refusal, &typed_pack_name, &typed);
    let Some(price) = addition.price else {
        let ports = AddOfferPorts {
            writes: ports.unit,
            ids: ports.ids,
        };
        let added = add_offer(ports, request).await.map_err(failed)?;
        return added
            .map(|added| offer_of(&added.offer, &added.supplier_name, None))
            .map_err(the_offer_refused);
    };
    let price = FirstPrice {
        date: typed_date("date", &price.date, &ports.station_time.today())?,
        amount: typed_amount("amount", &price.amount)?,
    };
    let ports = AddOfferWithItsPricePorts {
        writes: ports.unit,
        ids: ports.ids,
        station_time: ports.station_time,
    };
    let added = add_offer_with_its_price(ports, request, price)
        .await
        .map_err(failed)?;
    added
        .map(|added| {
            offer_of(
                &added.offer,
                &added.supplier_name,
                added.current_price.as_ref(),
            )
        })
        .map_err(|Refusal { outcome, message }| match outcome {
            AddOfferWithItsPriceOutcome::Offer(outcome) => {
                the_offer_refused(Refusal { outcome, message })
            }
            AddOfferWithItsPriceOutcome::Price(outcome) => {
                price_refused(&Refusal { outcome, message })
            }
        })
}

/// What a refusal of an offer added says, the name of its pack and its details as typed.
fn offer_refused(
    refusal: Refusal<AddOfferOutcome>,
    typed_pack_name: &str,
    typed: &purchasing::OfferDetails,
) -> ErrorDto {
    let message = sentence_of(&refusal.message);
    match refusal.outcome {
        AddOfferOutcome::InvalidPackSize => pack_size_refused(&refusal.message),
        AddOfferOutcome::InvalidPackName => pack_name_refused(typed_pack_name, &refusal.message),
        AddOfferOutcome::InvalidBrand
        | AddOfferOutcome::InvalidRange
        | AddOfferOutcome::InvalidLabel
        | AddOfferOutcome::InvalidLink
        | AddOfferOutcome::InvalidNote => {
            let field = refusal.outcome.field().unwrap_or(OfferField::Note);
            detail_refused(field, typed, &refusal.message)
        }
        AddOfferOutcome::UnknownArticle => ErrorDto::UnknownArticle { message },
        AddOfferOutcome::UnknownSupplier => ErrorDto::UnknownSupplier { message },
        AddOfferOutcome::VariantRequired => ErrorDto::invalid_input("variantId", &refusal.message),
        AddOfferOutcome::UnknownVariant => ErrorDto::UnknownVariant { message },
    }
}

/// Chooses an offer of the article that has the identifier as its preferred offer, each change
/// journaled with the actor of the ports, then answers the offers of the article as they are now,
/// the one chosen first, as their list answers them.
pub async fn choose_preferred_offer_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    article_id: Uuid,
    choice: PreferredOfferChoice,
) -> Result<OffersWithTheirUnitPrices, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    let request = ChoosePreferredOfferRequest {
        article_id: article_id.into(),
        offer_id: choice.offer_id.into(),
        actor: ports.actor.clone(),
    };
    let chosen = choose_preferred_offer(ChoosePreferredOfferPorts { writes: ports.unit }, request)
        .await
        .map_err(failed)?;
    chosen.map_err(|refusal| {
        let message = sentence_of(&refusal.message);
        match refusal.outcome {
            ChoosePreferredOfferOutcome::UnknownArticle => ErrorDto::UnknownArticle { message },
            ChoosePreferredOfferOutcome::UnknownOffer => ErrorDto::UnknownOffer { message },
        }
    })?;
    list_offers_of_article_inner(ports, article_id).await
}

/// Changes the pack of the offer that has the identifier, the fields the change gives, each change
/// journaled with the actor of the ports.
pub async fn change_offer_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    id: Uuid,
    change: OfferChange,
) -> Result<Offer, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    if let Some(Some(pack_name)) = &change.pack_name {
        typed_bounded("packName", pack_name, LONGEST_PACK_NAME_READ)?;
    }
    let pack_size = change
        .pack_size
        .as_ref()
        .map(|size| typed_quantity("packSize", size))
        .transpose()?;
    let typed_pack_name = change.pack_name.clone().flatten().unwrap_or_default();
    let typed = purchasing::OfferDetails {
        brand: change.brand.clone().flatten(),
        range: change.range.clone().flatten(),
        label: change.label.clone().flatten(),
        link: change.link.clone().flatten(),
        note: change.note.clone().flatten(),
    };
    details_bounded(&typed)?;
    let request = ChangeOfferRequest {
        id: id.into(),
        change: purchasing::OfferChange {
            pack_size,
            pack_name: change.pack_name,
            brand: change.brand,
            range: change.range,
            label: change.label,
            link: change.link,
            note: change.note,
        },
        actor: ports.actor.clone(),
    };
    let ports = ChangeOfferPorts {
        writes: ports.unit,
        station_time: ports.station_time,
    };
    let changed = change_offer(ports, request).await.map_err(failed)?;
    changed
        .map(|changed| {
            offer_of(
                &changed.offer,
                &changed.supplier_name,
                changed.current_price.as_ref(),
            )
        })
        .map_err(|refusal| {
            let message = sentence_of(&refusal.message);
            match refusal.outcome {
                ChangeOfferOutcome::InvalidPackSize => pack_size_refused(&refusal.message),
                ChangeOfferOutcome::InvalidPackName => {
                    pack_name_refused(&typed_pack_name, &refusal.message)
                }
                ChangeOfferOutcome::InvalidBrand
                | ChangeOfferOutcome::InvalidRange
                | ChangeOfferOutcome::InvalidLabel
                | ChangeOfferOutcome::InvalidLink
                | ChangeOfferOutcome::InvalidNote => {
                    let field = refusal.outcome.field().unwrap_or(OfferField::Note);
                    detail_refused(field, &typed, &refusal.message)
                }
                ChangeOfferOutcome::UnknownOffer => ErrorDto::UnknownOffer { message },
            }
        })
}

/// The link to the page of the product of the offer that has the identifier, as the core keeps
/// it: an address of the web, `https://` or `http://`; the refusal of an offer unknown, or that has
/// no link.
pub async fn product_page_of_offer_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    id: Uuid,
) -> Result<String, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    let offer_id = id.into();
    let offer = ports
        .unit
        .find_offer(offer_id)
        .await
        .map_err(ErrorDto::database)?;
    let Some(offer) = offer else {
        return Err(ErrorDto::UnknownOffer {
            message: sentence_of(&format!("no offer has the identifier {id}")),
        });
    };
    offer
        .details()
        .link
        .clone()
        .ok_or_else(|| ErrorDto::invalid_input("link", "the offer has no link to a page"))
}

/// Deletes the offer that has the identifier with its prices, when it is not the preferred one of
/// an article that has others and no recipe is costed at it, each deletion journaled with the
/// actor of the ports.
pub async fn delete_offer_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    id: Uuid,
) -> Result<(), ErrorDto>
where
    U: PurchasingUnit<E>,
    A: UsesPort<U::Stores, Error = E>,
    E: Display,
{
    let request = DeleteOfferRequest {
        id: id.into(),
        actor: ports.actor.clone(),
    };
    let deletion_ports = DeleteOfferPorts {
        writes: ports.unit,
        uses: ports.uses,
    };
    let deleted = delete_offer(deletion_ports, request)
        .await
        .map_err(failed)?;
    deleted.map_err(offer_not_deleted)
}

/// The refusal of the deletion of an offer as the typed error.
pub(super) fn offer_not_deleted(refusal: Refusal<DeleteOfferOutcome>) -> ErrorDto {
    let message = sentence_of(&refusal.message);
    match refusal.outcome {
        DeleteOfferOutcome::OfferInUse { uses } => ErrorDto::OfferInUse {
            message,
            data: uses_of_an_article(&uses, &[]),
        },
        DeleteOfferOutcome::OfferIsPreferred => ErrorDto::OfferIsPreferred { message },
        DeleteOfferOutcome::UnknownOffer => ErrorDto::UnknownOffer { message },
    }
}

/// The refusal of a pack size the domain refused with its message: one that is not above zero.
pub(super) fn pack_size_refused(message: &str) -> ErrorDto {
    ErrorDto::refused_as_typed("packSize", TypedRefusal::NotAboveZero, message)
}

/// The refusal of the name of a pack the domain refused with its message, and why.
pub(super) fn pack_name_refused(typed: &str, message: &str) -> ErrorDto {
    line_refused("packName", typed, MAXIMUM_PACK_NAME_LENGTH, message)
}

/// The name of a detail of an offer in the arguments, the most characters it has, and what a
/// person typed of it.
fn detail_typed(
    field: OfferField,
    typed: &purchasing::OfferDetails,
) -> (&'static str, usize, &str) {
    let (name, most, text) = match field {
        OfferField::Brand => ("brand", MAXIMUM_DETAIL_LENGTH, &typed.brand),
        OfferField::Range => ("range", MAXIMUM_DETAIL_LENGTH, &typed.range),
        OfferField::Label => ("label", MAXIMUM_DETAIL_LENGTH, &typed.label),
        OfferField::Link => ("link", MAXIMUM_LINK_LENGTH, &typed.link),
        _ => ("note", MAXIMUM_OFFER_NOTE_LENGTH, &typed.note),
    };
    (name, most, text.as_deref().unwrap_or_default())
}

const DETAILS: [OfferField; 5] = [
    OfferField::Brand,
    OfferField::Range,
    OfferField::Label,
    OfferField::Link,
    OfferField::Note,
];

/// The refusal of a detail too long to be read at all, before the use case: as a name is read,
/// with a margin for its spaces.
fn details_bounded(typed: &purchasing::OfferDetails) -> Result<(), ErrorDto> {
    for field in DETAILS {
        let (name, most, text) = detail_typed(field, typed);
        typed_bounded(name, text, most + MARGIN_FOR_THE_SPACES_OF_A_NAME)?;
    }
    Ok(())
}

/// The refusal of a detail of an offer the domain refused with its message, and why: a link that
/// is one line of the length a link has is not the address of a page.
pub(super) fn detail_refused(
    field: OfferField,
    typed: &purchasing::OfferDetails,
    message: &str,
) -> ErrorDto {
    let (name, most, text) = detail_typed(field, typed);
    let refused = line_refused(name, text, most, message);
    let is_a_line = matches!(
        &refused,
        ErrorDto::InvalidInput { data, .. } if data.reason == Some(TypedRefusal::NotOneLine)
    );
    if field == OfferField::Link && is_a_line && !text.contains(['\n', '\r']) {
        return ErrorDto::refused_as_typed(name, TypedRefusal::NotALink, message);
    }
    refused
}

/// The details of an offer as the wire writes them.
fn details_of(offer: &purchasing::Offer) -> OfferDetails {
    let details = offer.details();
    OfferDetails {
        brand: details.brand.clone(),
        range: details.range.clone(),
        label: details.label.clone(),
        link: details.link.clone(),
        note: details.note.clone(),
    }
}

/// The failure of a unit, which the database's message says.
fn failed<E: Display>(failure: WriteFailure<E>) -> ErrorDto {
    ErrorDto::database(failure)
}

/// An offer as the routes answered it, with the name of its supplier and its current price.
fn offer_of(
    offer: &purchasing::Offer,
    supplier_name: &Name,
    current_price: Option<&purchasing::PurchasePrice>,
) -> Offer {
    Offer {
        id: offer.id().to_string(),
        supplier: Named {
            id: offer.supplier_id().to_string(),
            name: supplier_name.value().to_string(),
        },
        pack_size: Quantity::of(offer.pack().size()),
        pack_name: offer.pack().name().map(str::to_string),
        is_preferred: offer.is_preferred(),
        current_price: current_price.map(|price| CurrentPrice {
            date: price.date().to_string(),
            amount: Ratio::of(price.amount().euros()),
        }),
        details: details_of(offer),
        variant_id: offer.variant_id().map(|id| id.to_string()),
        is_preferred_in_variant: offer.is_preferred_in_variant(),
    }
}

pub(super) fn listed_offer(listed: &ListedOffer) -> OfferWithItsUnitPrice {
    let Offer {
        id,
        supplier,
        pack_size,
        pack_name,
        is_preferred,
        current_price,
        details,
        variant_id,
        is_preferred_in_variant,
    } = offer_of(
        &listed.offer,
        &listed.supplier_name,
        listed.current_price.as_ref(),
    );
    OfferWithItsUnitPrice {
        id,
        supplier,
        pack_size,
        pack_name,
        is_preferred,
        current_price,
        unit_price: unit_price_of(&listed.unit_price),
        details,
        variant_id,
        is_preferred_in_variant,
    }
}

/// The pack of an offer as a person names it: its name, then `de` and its size, `plaque de 1 kg`,
/// or its size alone, `500 g`.
pub(super) fn shown_pack(pack: &purchasing::Pack) -> String {
    let size = shown_quantity(pack.size());
    match pack.name() {
        Some(name) => format!("{name} de {size}"),
        None => size,
    }
}

/// A text at the start of a sentence: its first letter in capitals, `Plaque de 1 kg`.
pub(super) fn starting_a_sentence(text: &str) -> String {
    let mut characters = text.chars();
    characters.next().map_or_else(String::new, |first| {
        format!("{}{}", first.to_uppercase(), characters.as_str())
    })
}

/// A difference in percent as it is written once rounded to nothing: the same price.
const NO_PERCENT: &str = "0,0";

/// The difference of a unit price to the one of the preferred offer, in percent of the latter
/// written to one decimal, its amount in euros for the reference quantity of `unit`, and its way;
/// none when the preferred offer costs nothing, which no percentage compares with. A difference
/// written as nothing is the same price.
fn difference_to(unit_price: &Exact, preferred: &Exact, unit: Unit) -> Option<OfferDifference> {
    let share = unit_price.divided_by(preferred).ok()?;
    let gap = unit_price.minus(preferred);
    let gap = if gap.sign() == Sign::Negative {
        gap.times(&Exact::from(-1))
    } else {
        gap
    };
    let change = share.minus(&Exact::one()).times(&Exact::from(100));
    let way = match change.sign() {
        Sign::Negative => DifferenceWay::Less,
        Sign::Zero => DifferenceWay::Same,
        Sign::Positive => DifferenceWay::More,
    };
    let magnitude = if way == DifferenceWay::Less {
        change.times(&Exact::from(-1))
    } else {
        change
    };
    let percent = shown_percent(&magnitude);
    let way = if percent == NO_PERCENT {
        DifferenceWay::Same
    } else {
        way
    };
    Some(OfferDifference {
        way,
        percent,
        amount: shown_unit_price_amount(&Amount::of_euros(gap)),
        per: shown_by_reference_unit(unit),
    })
}

/// An offer as the page of its article shows it, compared with the unit price of the preferred
/// offer, if it has one.
fn shown_offer(
    listed: &ListedOffer,
    preferred: Option<&Exact>,
    today: &CalendarDay,
    invoices: &HashMap<InvoiceId, ListedInvoice>,
) -> ShownOffer {
    let pack = shown_pack(listed.offer.pack());
    let difference = match (&listed.unit_price, preferred) {
        (Ok(priced), Some(preferred)) if !listed.offer.is_preferred() => {
            difference_to(priced.amount.euros(), preferred, priced.per.unit())
        }
        _ => None,
    };
    ShownOffer {
        id: listed.offer.id().to_string(),
        supplier: Named {
            id: listed.offer.supplier_id().to_string(),
            name: listed.supplier_name.value().to_string(),
        },
        is_preferred: listed.offer.is_preferred(),
        pack_size_held: ShownWeight {
            value: shown_quantity_value(listed.offer.pack().size().value()),
            unit: listed.offer.pack().size().unit().into(),
        },
        pack_name: listed.offer.pack().name().map(str::to_string),
        pack_starting_a_sentence: starting_a_sentence(&pack),
        pack,
        current_price: listed
            .current_price
            .as_ref()
            .map(|price| shown_amount(price.amount())),
        unit_price: shown_unit_price_of(&listed.unit_price, today, invoices),
        difference,
        details: details_of(&listed.offer),
        variant_id: listed.offer.variant_id().map(|id| id.to_string()),
        is_preferred_in_variant: listed.offer.is_preferred_in_variant(),
    }
}

/// The Tauri commands of the offers, each its operation on the Purchasing of the application, the
/// actor of each write the one Purchasing is composed with.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{
        ErrorDto, Offer, OfferAddition, OfferChange, OffersWithTheirUnitPrices,
        PreferredOfferChoice, ShownOffers,
    };
    use crate::purchasing::Purchasing;

    /// The offers of an article as its page shows them, each value written.
    #[tauri::command]
    #[specta::specta]
    pub async fn list_offers_of_article(
        purchasing: State<'_, Purchasing>,
        article_id: Uuid,
    ) -> Result<ShownOffers, ErrorDto> {
        super::list_shown_offers_of_article_inner(&purchasing.ports().await, article_id).await
    }

    /// Adds an offer to an article.
    #[tauri::command]
    #[specta::specta]
    pub async fn add_offer(
        purchasing: State<'_, Purchasing>,
        article_id: Uuid,
        addition: OfferAddition,
    ) -> Result<Offer, ErrorDto> {
        super::add_offer_inner(&purchasing.ports().await, article_id, addition).await
    }

    /// Chooses the preferred offer of an article, and answers its offers.
    #[tauri::command]
    #[specta::specta]
    pub async fn choose_preferred_offer(
        purchasing: State<'_, Purchasing>,
        article_id: Uuid,
        choice: PreferredOfferChoice,
    ) -> Result<OffersWithTheirUnitPrices, ErrorDto> {
        super::choose_preferred_offer_inner(&purchasing.ports().await, article_id, choice).await
    }

    /// Changes the pack of an offer.
    #[tauri::command]
    #[specta::specta]
    pub async fn change_offer(
        purchasing: State<'_, Purchasing>,
        id: Uuid,
        change: OfferChange,
    ) -> Result<Offer, ErrorDto> {
        super::change_offer_inner(&purchasing.ports().await, id, change).await
    }

    /// Opens the page of the product of an offer in the default browser of the Mac.
    #[tauri::command]
    #[specta::specta]
    pub async fn open_product_page(
        app: tauri::AppHandle,
        purchasing: State<'_, Purchasing>,
        id: Uuid,
    ) -> Result<(), ErrorDto> {
        use tauri_plugin_opener::OpenerExt;
        let link = super::product_page_of_offer_inner(&purchasing.ports().await, id).await?;
        app.opener()
            .open_url(link, None::<&str>)
            .map_err(|error| ErrorDto::invalid_input("link", &error.to_string()))
    }

    /// Deletes an offer with its prices.
    #[tauri::command]
    #[specta::specta]
    pub async fn delete_offer(purchasing: State<'_, Purchasing>, id: Uuid) -> Result<(), ErrorDto> {
        super::delete_offer_inner(&purchasing.ports().await, id).await
    }
}
