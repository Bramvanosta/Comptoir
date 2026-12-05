//! The operations of the offers: list the offers of an article, add one, choose the preferred one,
//! change the pack of one and delete one, each answering the JSON of the route of the TypeScript
//! server it replaced (removed in CPT-06.20) and its refusals as the typed error, with the code of
//! the route as its kind.

use std::fmt::Display;

use comptoir_journal::WriteFailure;
use comptoir_kernel::{
    Amount, CalendarDay, Name, Ratio as Exact, Refusal, Sign, Unit, shown_amount,
    shown_by_reference_unit, shown_percent, shown_quantity, shown_unit_price_amount,
};
use comptoir_purchasing::{
    self as purchasing, AddOfferOutcome, AddOfferPorts, AddOfferRequest, ArticleUses as UsesPort,
    ChangeOfferOutcome, ChangeOfferPorts, ChangeOfferRequest, ChoosePreferredOfferOutcome,
    ChoosePreferredOfferPorts, ChoosePreferredOfferRequest, DeleteOfferOutcome, DeleteOfferPorts,
    DeleteOfferRequest, ListOffersOfArticlePorts, ListOffersOutcome, ListedOffer,
    MAXIMUM_PACK_NAME_LENGTH, PackChange, add_offer, change_offer, choose_preferred_offer,
    delete_offer, list_offers_of_article,
};
use uuid::Uuid;

use super::articles::{shown_unit_price_of, uses_of_an_article};
use super::input::{LONGEST_PACK_NAME_READ, line_refused, typed_bounded, typed_quantity};
use super::unit_prices::unit_price_of;
use crate::contract::{
    CurrentPrice, DifferenceWay, ErrorDto, Named, Offer, OfferAddition, OfferChange,
    OfferDifference, OfferWithItsUnitPrice, OffersWithTheirUnitPrices, PreferredOfferChoice,
    Quantity, Ratio, ShownOffer, ShownOffers, TypedRefusal, sentence_of,
};
use crate::purchasing::{PurchasingPorts, PurchasingUnit};

/// The offers of the article that has the identifier, the preferred one first, then by the name
/// of the supplier, then by the pack, each with its current price and the unit price the article
/// has from it today at the venue.
pub async fn list_offers_of_article_inner<U, A, R, E>(
    ports: &PurchasingPorts<'_, U, A, R>,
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

/// The offers of the article that has the identifier as its page shows them, in the order of their
/// list, each value written: its pack, its current price, its unit price and its difference to the
/// preferred offer.
pub async fn list_shown_offers_of_article_inner<U, A, R, E>(
    ports: &PurchasingPorts<'_, U, A, R>,
    article_id: Uuid,
) -> Result<ShownOffers, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    let today = ports.station_time.today();
    let offers = offers_of_article(ports, article_id).await?;
    let preferred = offers
        .iter()
        .find(|listed| listed.offer.is_preferred())
        .and_then(|listed| listed.unit_price.as_ref().ok());
    Ok(ShownOffers {
        offers: offers
            .iter()
            .map(|listed| {
                shown_offer(
                    listed,
                    preferred.map(|priced| priced.amount.euros()),
                    &today,
                )
            })
            .collect(),
    })
}

/// The offers of the article that has the identifier, in the order of their list, or its refusal.
pub(super) async fn offers_of_article<U, A, R, E>(
    ports: &PurchasingPorts<'_, U, A, R>,
    article_id: Uuid,
) -> Result<Vec<ListedOffer>, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    let listed = list_offers_of_article(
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
/// the actor of the ports. The first offer of an article is its preferred one.
pub async fn add_offer_inner<U, A, R, E>(
    ports: &PurchasingPorts<'_, U, A, R>,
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
    let request = AddOfferRequest {
        article_id: article_id.into(),
        supplier_id: addition.supplier_id.into(),
        pack_size: typed_quantity("packSize", &addition.pack_size)?,
        pack_name: addition.pack_name,
        actor: ports.actor.clone(),
    };
    let ports = AddOfferPorts {
        writes: ports.unit,
        ids: ports.ids,
    };
    let added = add_offer(ports, request).await.map_err(failed)?;
    added
        .map(|added| offer_of(&added.offer, &added.supplier_name, None))
        .map_err(|refusal| {
            let message = sentence_of(&refusal.message);
            match refusal.outcome {
                AddOfferOutcome::InvalidPackSize => pack_size_refused(&refusal.message),
                AddOfferOutcome::InvalidPackName => {
                    pack_name_refused(&typed_pack_name, &refusal.message)
                }
                AddOfferOutcome::UnknownArticle => ErrorDto::UnknownArticle { message },
                AddOfferOutcome::UnknownSupplier => ErrorDto::UnknownSupplier { message },
            }
        })
}

/// Chooses an offer of the article that has the identifier as its preferred offer, each change
/// journaled with the actor of the ports, then answers the offers of the article as they are now,
/// the one chosen first, as their list answers them.
pub async fn choose_preferred_offer_inner<U, A, R, E>(
    ports: &PurchasingPorts<'_, U, A, R>,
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
pub async fn change_offer_inner<U, A, R, E>(
    ports: &PurchasingPorts<'_, U, A, R>,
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
    let request = ChangeOfferRequest {
        id: id.into(),
        change: PackChange {
            pack_size,
            pack_name: change.pack_name,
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
                ChangeOfferOutcome::UnknownOffer => ErrorDto::UnknownOffer { message },
            }
        })
}

/// Deletes the offer that has the identifier with its prices, when it is not the preferred one of
/// an article that has others and no recipe is costed at it, each deletion journaled with the
/// actor of the ports.
pub async fn delete_offer_inner<U, A, R, E>(
    ports: &PurchasingPorts<'_, U, A, R>,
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
    deleted.map_err(|refusal: Refusal<DeleteOfferOutcome>| {
        let message = sentence_of(&refusal.message);
        match refusal.outcome {
            DeleteOfferOutcome::OfferInUse { uses } => ErrorDto::OfferInUse {
                message,
                data: uses_of_an_article(&uses, &[]),
            },
            DeleteOfferOutcome::OfferIsPreferred => ErrorDto::OfferIsPreferred { message },
            DeleteOfferOutcome::UnknownOffer => ErrorDto::UnknownOffer { message },
        }
    })
}

/// The refusal of a pack size the domain refused with its message: one that is not above zero.
pub(super) fn pack_size_refused(message: &str) -> ErrorDto {
    ErrorDto::refused_as_typed("packSize", TypedRefusal::NotAboveZero, message)
}

/// The refusal of the name of a pack the domain refused with its message, and why.
pub(super) fn pack_name_refused(typed: &str, message: &str) -> ErrorDto {
    line_refused("packName", typed, MAXIMUM_PACK_NAME_LENGTH, message)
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
    }
}

fn listed_offer(listed: &ListedOffer) -> OfferWithItsUnitPrice {
    let Offer {
        id,
        supplier,
        pack_size,
        pack_name,
        is_preferred,
        current_price,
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
fn starting_a_sentence(text: &str) -> String {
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
fn shown_offer(listed: &ListedOffer, preferred: Option<&Exact>, today: &CalendarDay) -> ShownOffer {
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
        pack_starting_a_sentence: starting_a_sentence(&pack),
        pack,
        current_price: listed
            .current_price
            .as_ref()
            .map(|price| shown_amount(price.amount())),
        unit_price: shown_unit_price_of(&listed.unit_price, today),
        difference,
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
        super::list_shown_offers_of_article_inner(&purchasing.ports(), article_id).await
    }

    /// Adds an offer to an article.
    #[tauri::command]
    #[specta::specta]
    pub async fn add_offer(
        purchasing: State<'_, Purchasing>,
        article_id: Uuid,
        addition: OfferAddition,
    ) -> Result<Offer, ErrorDto> {
        super::add_offer_inner(&purchasing.ports(), article_id, addition).await
    }

    /// Chooses the preferred offer of an article, and answers its offers.
    #[tauri::command]
    #[specta::specta]
    pub async fn choose_preferred_offer(
        purchasing: State<'_, Purchasing>,
        article_id: Uuid,
        choice: PreferredOfferChoice,
    ) -> Result<OffersWithTheirUnitPrices, ErrorDto> {
        super::choose_preferred_offer_inner(&purchasing.ports(), article_id, choice).await
    }

    /// Changes the pack of an offer.
    #[tauri::command]
    #[specta::specta]
    pub async fn change_offer(
        purchasing: State<'_, Purchasing>,
        id: Uuid,
        change: OfferChange,
    ) -> Result<Offer, ErrorDto> {
        super::change_offer_inner(&purchasing.ports(), id, change).await
    }

    /// Deletes an offer with its prices.
    #[tauri::command]
    #[specta::specta]
    pub async fn delete_offer(purchasing: State<'_, Purchasing>, id: Uuid) -> Result<(), ErrorDto> {
        super::delete_offer_inner(&purchasing.ports(), id).await
    }
}
