//! The operations of the articles: list, read, create, change and delete one, and tell what uses
//! one, each answering the JSON of the route of the TypeScript server it replaced (removed in
//! CPT-06.20) and its refusals as the typed error, with the code of the route as its kind.

use std::collections::HashMap;
use std::fmt::Display;

use comptoir_journal::WriteFailure;
use comptoir_kernel::{
    CalendarDay, Dimension, Refusal, joined_in_french, listed_in_french,
    shown_amount_per_reference_unit, shown_count, shown_day, shown_day_beside, shown_number,
    shown_quantity, shown_quantity_value, shown_reference_unit, shown_unit_price_amount,
};
use comptoir_purchasing::{
    self as purchasing, AddOfferOutcome, ArticleId, ArticleSales, ArticleUses as UsesPort,
    ArticleUsesReading, ArticleWithItsUnitPrice, ArticlesKept, ChangeArticleOutcome,
    ChangeArticlePorts, ChangeArticleRequest, CreateArticleOutcome, CreateArticlePorts,
    CreateArticleRequest, CreateArticleWithAnOfferOutcome, CreateArticleWithAnOfferPorts,
    DeleteArticleOutcome, DeleteArticlePorts, DeleteArticleRequest, FirstOffer, InvoiceId,
    ListedInvoice, ListedOffer, NoUnitPriceReason, OfferDetails, OfferField, ReadArticleOutcome,
    ReadUnitPricePorts, WeightField, change_article, create_article, create_article_with_an_offer,
    delete_article, list_articles_with_their_unit_prices, list_the_articles_kept, read_article,
    read_article_uses,
};
use uuid::Uuid;

use super::article_facts::{
    KeysGiven, allergens_in_a_row, energy_in_a_row, facts_on_its_page, facts_refused,
    leaves_recipes_incomplete, typed_values,
};
use super::input::{
    LONGEST_NAME_READ, LONGEST_PACK_NAME_READ, name_refused, typed_amount, typed_bounded,
    typed_quantity,
};
use super::invoice_recorded::{invoices_of_the_prices, since_said};
use super::offers::{detail_refused, pack_name_refused, pack_size_refused};
use super::offers::{offers_and_variants_of_article, offers_of_article, shown_pack};
use super::purchase_prices::amount_refused;
use super::unit_prices::unit_price_of;
use super::variants::shown_variant;
use crate::contract::{
    Article, ArticleChange, ArticleCreation, ArticleFacts, ArticleFactsRead, ArticleFilter,
    ArticleNameAlreadyUsed, ArticleOnItsPage, ArticleType, ArticleUse, ArticleUseKind, ArticleUses,
    Articles, ChannelsNamed, Conversion, ErrorDto, ExactArticleFacts, ExactArticleValues,
    ListedArticle, Named, NoUnitPriceKind, NotPriced, PreferredOffer, Priced, Quantity,
    Ratio as ExactRatio, ShownArticle, ShownArticles, ShownPreferredOffer, ShownUnitPrice,
    ShownVariant, ShownWeight, TypedQuantity, TypedRefusal, UsesAsAnIngredient, UsesOfAnArticle,
    WithExact, sentence_of,
};
use crate::purchasing::{PurchasingPorts, PurchasingUnit};

/// Every article, sorted by its name whatever the case of its letters, each with the number of its
/// offers, its preferred offer and its unit price today at the venue.
pub async fn list_articles_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
) -> Result<Articles, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    let listed = list_articles_with_their_unit_prices(ReadUnitPricePorts {
        articles: ports.unit,
        offers: ports.unit,
        station_time: ports.station_time,
    })
    .await
    .map_err(ErrorDto::database)?;
    Ok(Articles {
        articles: listed.into_iter().map(listed_article).collect(),
    })
}

/// The articles the list of the screen keeps with the filter, in the order it shows them, those
/// without a unit price first, then in the order of French, each with what its line shows
/// written; and how many articles there are and how many have no unit price, whatever it keeps.
pub async fn list_shown_articles_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    filter: ArticleFilter,
) -> Result<ShownArticles, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    let kept = ArticlesKept {
        search: filter.search,
        article_type: filter.article_type.map(Into::into),
    };
    let today = ports.station_time.today();
    let mut list = list_the_articles_kept(
        ReadUnitPricePorts {
            articles: ports.unit,
            offers: ports.unit,
            station_time: ports.station_time,
        },
        &kept,
    )
    .await
    .map_err(ErrorDto::database)?;
    // The article left out is not kept, nor counted among those kept; it stays among every one.
    if let Some(without) = filter.without {
        let without = ArticleId::from(without);
        list.kept.retain(|listed| listed.article.id() != without);
    }
    // The invoices the current prices came from, read once when one did.
    let invoices = invoices_of_the_prices(
        ports.unit,
        list.kept
            .iter()
            .filter_map(|listed| listed.unit_price.as_ref().ok())
            .map(|priced| &priced.price),
    )
    .await?;
    Ok(ShownArticles {
        articles: list
            .kept
            .iter()
            .map(|listed| shown_article(listed, &today, &invoices))
            .collect(),
        count: counted(list.count),
        count_shown: articles_shown(list.count),
        kept_shown: articles_shown(list.kept.len()),
        without_price_shown: (list.count_without_price > 0)
            .then(|| shown_number(counted(list.count_without_price).into())),
        to_complete_shown: (list.count_to_complete > 0)
            .then(|| shown_number(counted(list.count_to_complete).into())),
        days_old_of_every_price: list
            .priced_on
            .iter()
            .map(|day| day.days_before(&today))
            .collect(),
    })
}

/// A number of articles or of offers as the wire carries it.
fn counted(count: usize) -> u32 {
    u32::try_from(count).expect("articles and offers are created one by one: far fewer than 2^32")
}

/// A number of articles written: `1 article`, `9 articles`.
fn articles_shown(count: usize) -> String {
    shown_count(counted(count).into(), "article", "articles")
}

/// An article as its line in the list shows it, the invoices its current price may come from
/// given.
fn shown_article(
    listed: &ArticleWithItsUnitPrice,
    today: &CalendarDay,
    invoices: &HashMap<InvoiceId, ListedInvoice>,
) -> ShownArticle {
    ShownArticle {
        id: listed.article.id().to_string(),
        name: listed.article.name().value().to_string(),
        article_type: listed.article.article_type().into(),
        icon: listed.article.icon().as_str().to_string(),
        offer_count: counted(listed.offer_count),
        offers_shown: shown_count(counted(listed.offer_count).into(), "offre", "offres"),
        variant_count: counted(listed.variant_count),
        variants_shown: (listed.variant_count > 0).then(|| {
            shown_count(
                counted(listed.variant_count).into(),
                "variante",
                "variantes",
            )
        }),
        preferred_offer: listed
            .preferred_offer
            .as_ref()
            .map(|preferred| ShownPreferredOffer {
                supplier_name: preferred.supplier_name.value().to_string(),
                pack_name: preferred.offer.pack().name().map(str::to_string),
                pack_size: shown_quantity(preferred.offer.pack().size()),
                variant_name: preferred
                    .variant_name
                    .as_ref()
                    .map(|name| name.value().to_string()),
            }),
        unit_price: shown_unit_price_of(&listed.unit_price, today, invoices),
        allergens_shown: allergens_in_a_row(&listed.article),
        energy_shown: energy_in_a_row(&listed.article),
        to_complete: listed.article.is_to_complete(),
    }
}

/// The unit price of an article as its line shows it: for its reference quantity and from the day
/// of its price, written, with the invoice that price came from among those given, or the kind of
/// the reason it has none. A pack that does not convert lacks the weight of a piece when a mass
/// meets pieces, of a litre when a mass meets a volume, and no weight converts a volume and
/// pieces.
pub(super) fn shown_unit_price_of(
    unit_price: &purchasing::ArticleUnitPrice,
    today: &CalendarDay,
    invoices: &HashMap<InvoiceId, ListedInvoice>,
) -> ShownUnitPrice {
    let reason = match unit_price {
        Ok(priced) => {
            return ShownUnitPrice::Priced {
                outcome: Priced::Priced,
                shown: shown_amount_per_reference_unit(&priced.amount, priced.per.unit()),
                since: shown_day(priced.price.date()),
                amount_shown: shown_unit_price_amount(&priced.amount),
                reference_unit_shown: shown_reference_unit(priced.per.unit()).to_string(),
                since_beside: shown_day_beside(priced.price.date(), today),
                days_old: priced.price.date().days_before(today),
                since_shown: since_said(&priced.price, today, invoices),
            };
        }
        Err(NoUnitPriceReason::NoOffer) => NoUnitPriceKind::NoOffer,
        Err(NoUnitPriceReason::NoPrice) => NoUnitPriceKind::NoPrice,
        Err(NoUnitPriceReason::PackDoesNotConvert { from, to }) => {
            let dimensions = [*from, *to];
            if !dimensions.contains(&Dimension::Mass) {
                NoUnitPriceKind::PackDoesNotConvert
            } else if dimensions.contains(&Dimension::Piece) {
                NoUnitPriceKind::MissingPieceWeight
            } else {
                NoUnitPriceKind::MissingLitreWeight
            }
        }
    };
    ShownUnitPrice::NotPriced {
        outcome: NotPriced::NotPriced,
        reason,
    }
}

/// The article that has the identifier.
pub async fn read_article_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    id: Uuid,
) -> Result<Article, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    Ok(article_of(&article_read(ports, id).await?))
}

/// The article that has the identifier as its page shows it, its conversions written, and its
/// facts for the label.
pub async fn read_article_on_its_page_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    id: Uuid,
) -> Result<ArticleOnItsPage, ErrorDto>
where
    U: PurchasingUnit<E>,
    R: ArticleUsesReading<Error: Display>,
    E: Display,
{
    let article = article_read(ports, id).await?;
    page_of(ports, &article).await
}

/// The facts of the article that has the identifier for its label, as its page shows them, with
/// the exact values of its values per 100 g beside them, as typed (CPT-26.14).
pub async fn read_article_facts_with_exact_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    id: Uuid,
) -> Result<WithExact<ArticleFactsRead, ExactArticleFacts>, ErrorDto>
where
    U: PurchasingUnit<E>,
    R: ArticleUsesReading<Error: Display>,
    E: Display,
{
    let article = article_read(ports, id).await?;
    let listed = offers_and_variants_of_article(ports, article.id().into()).await?;
    let facts = facts_read(ports, &article, &listed.offers).await?;
    let values = article.values().map(|sourced| {
        let values = sourced.values();
        ExactArticleValues {
            energy: ExactRatio::of(values.energy()),
            fat: ExactRatio::of(values.fat()),
            saturates: ExactRatio::of(values.saturates()),
            carbohydrate: ExactRatio::of(values.carbohydrate()),
            sugars: ExactRatio::of(values.sugars()),
            protein: ExactRatio::of(values.protein()),
            salt: ExactRatio::of(values.salt()),
        }
    });
    Ok(WithExact {
        shown: ArticleFactsRead { facts },
        exact: ExactArticleFacts { values },
    })
}

/// The article as its page shows it, its offers and its variants read once, and, while its
/// allergens are not typed, the recipes that hold it, read outside any unit.
async fn page_of<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    article: &purchasing::Article,
) -> Result<ArticleOnItsPage, ErrorDto>
where
    U: PurchasingUnit<E>,
    R: ArticleUsesReading<Error: Display>,
    E: Display,
{
    let listed = offers_and_variants_of_article(ports, article.id().into()).await?;
    let variants = listed.variants.iter().map(shown_variant).collect();
    Ok(ArticleOnItsPage {
        facts: facts_read(ports, article, &listed.offers).await?,
        ..article_on_its_page(article, variants)
    })
}

/// The facts of the article as its page shows them, its offers given, and, while its allergens
/// are not typed, the recipes that hold it, read outside any unit; none for a packaging.
async fn facts_read<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    article: &purchasing::Article,
    offers: &[ListedOffer],
) -> Result<Option<ArticleFacts>, ErrorDto>
where
    U: PurchasingUnit<E>,
    R: ArticleUsesReading<Error: Display>,
    E: Display,
{
    let uses = if leaves_recipes_incomplete(article) {
        read_article_uses(ports.uses_reading, article.id())
            .await
            .map_err(ErrorDto::database)?
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let recipes: Vec<&str> = uses
        .iter()
        .filter(|used| matches!(used, purchasing::ArticleUse::Recipe { .. }))
        .map(purchasing::ArticleUse::name)
        .collect();
    Ok(facts_on_its_page(article, offers, &recipes))
}

async fn article_read<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    id: Uuid,
) -> Result<purchasing::Article, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    let found = read_article(ports.unit, id.into())
        .await
        .map_err(ErrorDto::database)?;
    found.map_err(unknown)
}

/// What uses the article that has the identifier, as its deletion names it, read outside any
/// write unit, at one time with the article.
pub async fn read_article_uses_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    id: Uuid,
) -> Result<ArticleUses, ErrorDto>
where
    R: ArticleUsesReading<Error = E>,
    E: Display,
{
    let found = read_article_uses(ports.uses_reading, id.into())
        .await
        .map_err(ErrorDto::database)?
        .map_err(unknown)?;
    let recipes = found
        .iter()
        .filter(|used| matches!(used, purchasing::ArticleUse::Recipe { .. }))
        .count();
    let offers = found.len() - recipes;
    Ok(ArticleUses {
        uses: found.iter().map(article_use).collect(),
        recipes_shown: shown_count(counted(recipes).into(), "recette", "recettes"),
        offers_shown: shown_count(counted(offers).into(), "offre", "offres"),
    })
}

/// Creates an article, its creation journaled with the actor of the ports.
pub async fn create_article_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    creation: ArticleCreation,
) -> Result<Article, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    typed_bounded("name", &creation.name, LONGEST_NAME_READ)?;
    let piece_weight = weight("pieceWeight", creation.piece_weight.as_ref())?;
    let litre_weight = weight("litreWeight", creation.litre_weight.as_ref())?;
    let weights = Weights {
        piece: piece_weight.clone(),
        litre: litre_weight.clone(),
    };
    let typed_name = creation.name.clone();
    let request = CreateArticleRequest {
        piece_weight,
        litre_weight,
        name: creation.name,
        article_type: creation.article_type.into(),
        unit: creation.unit.into(),
        icon: creation.icon,
        actor: ports.actor.clone(),
    };
    let article_refused = |refusal: Refusal<CreateArticleOutcome>| {
        let message = sentence_of(&refusal.message);
        match refusal.outcome {
            CreateArticleOutcome::InvalidName => {
                name_refused("name", &typed_name, &refusal.message)
            }
            CreateArticleOutcome::InvalidWeight { field } => {
                weights.refused(field, &refusal.message)
            }
            CreateArticleOutcome::InvalidIcon => ErrorDto::invalid_input("icon", &refusal.message),
            CreateArticleOutcome::NameAlreadyUsed { existing } => {
                name_already_used(message, existing)
            }
        }
    };
    let Some(first_offer) = creation.first_offer else {
        let ports = CreateArticlePorts {
            articles: ports.unit,
            writes: ports.unit,
            ids: ports.ids,
        };
        let created = create_article(ports, request).await.map_err(failed)?;
        return created
            .map(|article| article_of(&article))
            .map_err(article_refused);
    };
    if let Some(pack_name) = &first_offer.pack_name {
        typed_bounded("packName", pack_name, LONGEST_PACK_NAME_READ)?;
    }
    let typed_pack_name = first_offer.pack_name.clone().unwrap_or_default();
    let offer = FirstOffer {
        supplier_id: first_offer.supplier_id.into(),
        pack_size: typed_quantity("packSize", &first_offer.pack_size)?,
        pack_name: first_offer.pack_name,
        amount: first_offer
            .amount
            .as_deref()
            .map(|amount| typed_amount("amount", amount))
            .transpose()?,
    };
    let ports = CreateArticleWithAnOfferPorts {
        articles: ports.unit,
        writes: ports.unit,
        ids: ports.ids,
        station_time: ports.station_time,
    };
    let created = create_article_with_an_offer(ports, request, offer)
        .await
        .map_err(failed)?;
    created
        .map(|article| article_of(&article))
        .map_err(|refusal| match refusal.outcome {
            CreateArticleWithAnOfferOutcome::Article(outcome) => article_refused(Refusal {
                outcome,
                message: refusal.message,
            }),
            CreateArticleWithAnOfferOutcome::Offer(outcome) => match outcome {
                AddOfferOutcome::InvalidPackSize => pack_size_refused(&refusal.message),
                AddOfferOutcome::InvalidPackName => {
                    pack_name_refused(&typed_pack_name, &refusal.message)
                }
                AddOfferOutcome::UnknownSupplier => ErrorDto::UnknownSupplier {
                    message: sentence_of(&refusal.message),
                },
                // The first offer is created without details: never met, said as they are.
                AddOfferOutcome::InvalidBrand
                | AddOfferOutcome::InvalidRange
                | AddOfferOutcome::InvalidLabel
                | AddOfferOutcome::InvalidLink
                | AddOfferOutcome::InvalidNote => detail_refused(
                    outcome.field().unwrap_or(OfferField::Note),
                    &OfferDetails::default(),
                    &refusal.message,
                ),
                // The article is kept in the unit before its offer: never met, said as it is.
                AddOfferOutcome::UnknownArticle => ErrorDto::UnknownArticle {
                    message: sentence_of(&refusal.message),
                },
                // A new article has no variant, nor is its first offer given one: never met.
                AddOfferOutcome::VariantRequired | AddOfferOutcome::UnknownVariant => {
                    ErrorDto::invalid_input("variantId", &refusal.message)
                }
            },
            CreateArticleWithAnOfferOutcome::Price(_) => amount_refused(&refusal.message),
        })
}

/// Changes the fields the change gives of the article that has the identifier, each change
/// journaled with the actor of the ports.
pub async fn change_article_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    id: Uuid,
    change: ArticleChange,
) -> Result<Article, ErrorDto>
where
    U: PurchasingUnit<E>,
    A: UsesPort<U::Stores, Error = E>,
    C: ArticleSales<U::Stores, Error = E>,
    E: Display,
{
    Ok(article_of(&article_changed(ports, id, change).await?))
}

/// Changes the fields the change gives of the article that has the identifier, as
/// `change_article_inner` does, and answers the article as its page shows it.
pub async fn change_article_on_its_page_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    id: Uuid,
    change: ArticleChange,
) -> Result<ArticleOnItsPage, ErrorDto>
where
    U: PurchasingUnit<E>,
    A: UsesPort<U::Stores, Error = E>,
    R: ArticleUsesReading<Error: Display>,
    C: ArticleSales<U::Stores, Error = E>,
    E: Display,
{
    let article = article_changed(ports, id, change).await?;
    page_of(ports, &article).await
}

async fn article_changed<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    id: Uuid,
    change: ArticleChange,
) -> Result<purchasing::Article, ErrorDto>
where
    U: PurchasingUnit<E>,
    A: UsesPort<U::Stores, Error = E>,
    C: ArticleSales<U::Stores, Error = E>,
    E: Display,
{
    if let Some(name) = &change.name {
        typed_bounded("name", name, LONGEST_NAME_READ)?;
    }
    let piece_weight = changed_weight("pieceWeight", change.piece_weight)?;
    let litre_weight = changed_weight("litreWeight", change.litre_weight)?;
    let weights = Weights {
        piece: piece_weight.clone().flatten(),
        litre: litre_weight.clone().flatten(),
    };
    let typed_name = change.name.clone().unwrap_or_default();
    let nutrition = change.nutrition.as_ref().map(typed_values).transpose()?;
    let keys = KeysGiven {
        allergens: change.allergens.clone(),
        cereals: change.cereals.clone(),
        nut_kinds: change.nut_kinds.clone(),
        traces: change.traces.clone(),
    };
    let request = ChangeArticleRequest {
        id: id.into(),
        change: purchasing::ArticleChange {
            piece_weight,
            litre_weight,
            name: change.name,
            article_type: change.article_type.map(Into::into),
            unit: change.unit.map(Into::into),
            icon: change.icon,
            allergens: change.allergens,
            cereals: change.cereals,
            nut_kinds: change.nut_kinds,
            traces: change.traces,
            nutrition,
            values_source: change.values_source,
            label_name: change.label_name,
        },
        actor: ports.actor.clone(),
    };
    let ports = ChangeArticlePorts {
        articles: ports.unit,
        writes: ports.unit,
        uses: ports.uses,
        sales: ports.sales,
        station_time: ports.station_time,
    };
    let changed = change_article(ports, request).await.map_err(failed)?;
    changed.map(|changing| changing.article).map_err(|refusal| {
        if let Some(refused) = facts_refused(&refusal, &keys) {
            return refused;
        }
        let message = sentence_of(&refusal.message);
        match refusal.outcome {
            ChangeArticleOutcome::InvalidName => {
                name_refused("name", &typed_name, &refusal.message)
            }
            ChangeArticleOutcome::InvalidWeight { field } => {
                weights.refused(field, &refusal.message)
            }
            ChangeArticleOutcome::InvalidIcon => ErrorDto::invalid_input("icon", &refusal.message),
            ChangeArticleOutcome::NameAlreadyUsed { existing } => {
                name_already_used(message, existing)
            }
            ChangeArticleOutcome::ArticleUsedAsAnIngredient { uses } => {
                ErrorDto::ArticleUsedAsAnIngredient {
                    message,
                    data: uses_as_an_ingredient(&uses),
                }
            }
            ChangeArticleOutcome::ArticleSold { channels } => ErrorDto::ArticleSold {
                message,
                data: channels_named(&channels),
            },
            ChangeArticleOutcome::ArticleUsedAsPackaging { channels } => {
                ErrorDto::ArticleUsedAsPackaging {
                    message,
                    data: channels_named(&channels),
                }
            }
            ChangeArticleOutcome::UnknownArticle => ErrorDto::UnknownArticle { message },
            ChangeArticleOutcome::UnitChangesThroughItsDose => {
                ErrorDto::invalid_input("unit", &refusal.message)
            }
            // Said by `facts_refused` above, each by its own kind: never met here.
            ChangeArticleOutcome::InvalidAllergen { .. }
            | ChangeArticleOutcome::InvalidTraces { .. }
            | ChangeArticleOutcome::KindsMissing { .. }
            | ChangeArticleOutcome::KindsWithoutAllergen { .. }
            | ChangeArticleOutcome::IncompleteValues { .. }
            | ChangeArticleOutcome::InvalidValues { .. }
            | ChangeArticleOutcome::InvalidLabelName
            | ChangeArticleOutcome::NotAFood { .. } => {
                ErrorDto::invalid_input("allergens", &refusal.message)
            }
        }
    })
}

/// Deletes the article that has the identifier, with its offers, when no recipe uses it, its
/// deletion journaled with the actor of the ports.
pub async fn delete_article_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    id: Uuid,
) -> Result<(), ErrorDto>
where
    U: PurchasingUnit<E>,
    A: UsesPort<U::Stores, Error = E>,
    C: ArticleSales<U::Stores, Error = E>,
    E: Display,
{
    let request = DeleteArticleRequest {
        id: id.into(),
        actor: ports.actor.clone(),
    };
    let deletion_ports = DeleteArticlePorts {
        writes: ports.unit,
        uses: ports.uses,
        sales: ports.sales,
    };
    let Err(refusal) = delete_article(deletion_ports, request)
        .await
        .map_err(failed)?
    else {
        return Ok(());
    };
    Err(article_not_deleted(ports, id, refusal).await)
}

/// The refusal of the deletion of an article as the typed error, the offers of the article read
/// again outside any unit to write each as its line writes it; a failure to read them is answered
/// as such. A request to delete it answers the same (CPT-16.11).
pub(super) async fn article_not_deleted<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    id: Uuid,
    refusal: Refusal<DeleteArticleOutcome>,
) -> ErrorDto
where
    U: PurchasingUnit<E>,
    E: Display,
{
    let message = sentence_of(&refusal.message);
    match refusal.outcome {
        DeleteArticleOutcome::ArticleInUse { uses } => {
            // Each offer is written as its line writes it; an offer added since, by the name the
            // uses give it.
            match offers_of_article(ports, id).await {
                Ok(offers) => ErrorDto::ArticleInUse {
                    message,
                    data: uses_of_an_article(&uses, &offers),
                },
                Err(error) => error,
            }
        }
        DeleteArticleOutcome::ArticleSold { channels } => ErrorDto::ArticleSold {
            message,
            data: channels_named(&channels),
        },
        DeleteArticleOutcome::ArticleUsedAsPackaging { channels } => {
            ErrorDto::ArticleUsedAsPackaging {
                message,
                data: channels_named(&channels),
            }
        }
        DeleteArticleOutcome::UnknownArticle => ErrorDto::UnknownArticle { message },
    }
}

/// The channels a refusal of an article sold or used as packaging names, in the order the refusal
/// gives them: each once, in the order of their names.
fn channels_named(channels: &[purchasing::NamedChannel]) -> ChannelsNamed {
    ChannelsNamed::of(
        channels
            .iter()
            .map(|channel| (channel.id.to_string(), channel.name.as_str())),
    )
}

/// The failure of a unit, which the database's message says.
pub(super) fn failed<E: Display>(failure: WriteFailure<E>) -> ErrorDto {
    ErrorDto::database(failure)
}

fn unknown(refusal: Refusal<ReadArticleOutcome>) -> ErrorDto {
    match refusal.outcome {
        ReadArticleOutcome::UnknownArticle => ErrorDto::UnknownArticle {
            message: sentence_of(&refusal.message),
        },
    }
}

/// The weights a creation or a change gives, read, which a refusal of one says why of.
pub(super) struct Weights {
    pub(super) piece: Option<comptoir_kernel::Quantity>,
    pub(super) litre: Option<comptoir_kernel::Quantity>,
}

impl Weights {
    /// The refusal of the weight of `field` the domain refused with its message: a quantity that is
    /// not a mass, or one that is not above zero.
    pub(super) fn refused(&self, field: WeightField, message: &str) -> ErrorDto {
        let (field, weight) = match field {
            WeightField::PieceWeight => ("pieceWeight", self.piece.as_ref()),
            WeightField::LitreWeight => ("litreWeight", self.litre.as_ref()),
        };
        let reason = match weight {
            Some(weight) if weight.dimension() != Dimension::Mass => TypedRefusal::NotAMass,
            _ => TypedRefusal::NotAboveZero,
        };
        ErrorDto::refused_as_typed(field, reason, message)
    }
}

fn name_already_used(message: String, existing: Option<Box<purchasing::Article>>) -> ErrorDto {
    ErrorDto::ArticleNameAlreadyUsed {
        message,
        data: ArticleNameAlreadyUsed {
            article: existing.map(|article| Named {
                id: article.id().to_string(),
                name: article.name().value().to_string(),
            }),
            line_id: None,
        },
    }
}

pub(super) fn weight(
    field: &str,
    weight: Option<&TypedQuantity>,
) -> Result<Option<comptoir_kernel::Quantity>, ErrorDto> {
    weight
        .map(|weight| typed_quantity(field, weight))
        .transpose()
}

pub(super) fn changed_weight(
    field: &str,
    weight: Option<Option<TypedQuantity>>,
) -> Result<Option<Option<comptoir_kernel::Quantity>>, ErrorDto> {
    // A weight whose value is blank once trimmed is removed, as `null` removes it.
    let typed = weight.map(|given| given.filter(|typed| !typed.value.trim().is_empty()));
    typed
        .map(|given| self::weight(field, given.as_ref()))
        .transpose()
}

/// The uses of an article a deletion is refused for, and all of them in a sentence: each offer as
/// the line of the offer writes it, by its supplier and its pack, among the offers of the article,
/// by the name its use gives it otherwise, and each recipe by its name.
pub(super) fn uses_of_an_article(
    uses: &[purchasing::ArticleUse],
    offers: &[ListedOffer],
) -> UsesOfAnArticle {
    let said: Vec<String> = uses
        .iter()
        .map(|used| match used {
            purchasing::ArticleUse::Offer { id, name } => {
                let line = offers
                    .iter()
                    .find(|listed| listed.offer.id() == *id)
                    .map_or_else(
                        || name.clone(),
                        |listed| {
                            format!(
                                "{}, {}",
                                listed.supplier_name.value(),
                                shown_pack(listed.offer.pack())
                            )
                        },
                    );
                format!("l'offre {}", listed_in_french(&[line]))
            }
            purchasing::ArticleUse::Recipe { name, .. } => {
                format!("la recette {}", listed_in_french(&[name]))
            }
        })
        .collect();
    UsesOfAnArticle {
        uses: uses.iter().map(article_use).collect(),
        uses_shown: joined_in_french(&said),
    }
}

/// The recipes that use an article as an ingredient, and what French says of them: their names
/// joined as it writes a list, the noun and the verb in the plural from two recipes.
fn uses_as_an_ingredient(uses: &[purchasing::ArticleUse]) -> UsesAsAnIngredient {
    let names: Vec<&str> = uses.iter().map(purchasing::ArticleUse::name).collect();
    let (recipes, use_it) = if names.len() >= 2 {
        ("les recettes", "l'utilisent")
    } else {
        ("la recette", "l'utilise")
    };
    UsesAsAnIngredient {
        uses: uses.iter().map(article_use).collect(),
        recipes_using_it: format!("{recipes} {} {use_it}", listed_in_french(&names)),
    }
}

fn article_use(used: &purchasing::ArticleUse) -> ArticleUse {
    let (kind, id) = match used {
        purchasing::ArticleUse::Offer { id, .. } => (ArticleUseKind::Offer, id.to_string()),
        purchasing::ArticleUse::Recipe { id, .. } => (ArticleUseKind::Recipe, id.to_string()),
    };
    ArticleUse {
        kind,
        id,
        name: used.name().to_string(),
    }
}

impl From<purchasing::ArticleType> for ArticleType {
    fn from(article_type: purchasing::ArticleType) -> Self {
        match article_type {
            purchasing::ArticleType::Ingredient => Self::Ingredient,
            purchasing::ArticleType::Packaging => Self::Packaging,
            purchasing::ArticleType::ResoldAsItIs => Self::ResoldAsItIs,
        }
    }
}

impl From<ArticleType> for purchasing::ArticleType {
    fn from(article_type: ArticleType) -> Self {
        match article_type {
            ArticleType::Ingredient => Self::Ingredient,
            ArticleType::Packaging => Self::Packaging,
            ArticleType::ResoldAsItIs => Self::ResoldAsItIs,
        }
    }
}

/// An article as the routes answered it.
pub fn article_of(article: &purchasing::Article) -> Article {
    Article {
        id: article.id().to_string(),
        name: article.name().value().to_string(),
        article_type: article.article_type().into(),
        unit: article.unit().into(),
        piece_weight: article.piece_weight().map(Quantity::of),
        litre_weight: article.litre_weight().map(Quantity::of),
        icon: article.icon().as_str().to_string(),
    }
}

/// An article as its page shows it: each weight it holds, its value as a field holds it, the unit of
/// its reference quantity, the conversions its form shows, and its variants.
fn article_on_its_page(
    article: &purchasing::Article,
    variants: Vec<ShownVariant>,
) -> ArticleOnItsPage {
    let weight = |weight: &comptoir_kernel::Quantity| ShownWeight {
        value: shown_quantity_value(weight.value()),
        unit: weight.unit().into(),
    };
    let dimension = article.unit().dimension();
    let conversions = [
        (dimension != Dimension::Volume || article.piece_weight().is_some())
            .then_some(Conversion::PieceWeight),
        (dimension != Dimension::Piece || article.litre_weight().is_some())
            .then_some(Conversion::LitreWeight),
    ];
    ArticleOnItsPage {
        id: article.id().to_string(),
        name: article.name().value().to_string(),
        article_type: article.article_type().into(),
        icon: article.icon().as_str().to_string(),
        unit: article.unit().into(),
        reference_unit: article.unit().reference_quantity().unit().into(),
        piece_weight: article.piece_weight().map(weight),
        litre_weight: article.litre_weight().map(weight),
        conversions: conversions.into_iter().flatten().collect(),
        variants,
        facts: None,
    }
}

fn listed_article(listed: ArticleWithItsUnitPrice) -> ListedArticle {
    let Article {
        id,
        name,
        article_type,
        unit,
        piece_weight,
        litre_weight,
        icon,
    } = article_of(&listed.article);
    ListedArticle {
        id,
        name,
        article_type,
        unit,
        piece_weight,
        litre_weight,
        icon,
        offer_count: counted(listed.offer_count),
        preferred_offer: listed.preferred_offer.map(|preferred| PreferredOffer {
            id: preferred.offer.id().to_string(),
            supplier: Named {
                id: preferred.offer.supplier_id().to_string(),
                name: preferred.supplier_name.value().to_string(),
            },
            pack_size: Quantity::of(preferred.offer.pack().size()),
            pack_name: preferred.offer.pack().name().map(str::to_string),
        }),
        unit_price: unit_price_of(&listed.unit_price),
    }
}

/// The Tauri commands of the articles, each its operation on the Purchasing of the application,
/// the actor of each write the one Purchasing is composed with.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{
        Article, ArticleChange, ArticleCreation, ArticleFilter, ArticleOnItsPage, ArticleUses,
        ErrorDto, ShownArticles,
    };
    use crate::purchasing::Purchasing;

    /// The articles the filter keeps, in the order of the list, each as its line shows it.
    #[tauri::command]
    #[specta::specta]
    pub async fn list_articles(
        purchasing: State<'_, Purchasing>,
        filter: ArticleFilter,
    ) -> Result<ShownArticles, ErrorDto> {
        super::list_shown_articles_inner(&purchasing.ports().await, filter).await
    }

    /// One article, as its page shows it.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_article(
        purchasing: State<'_, Purchasing>,
        id: Uuid,
    ) -> Result<ArticleOnItsPage, ErrorDto> {
        super::read_article_on_its_page_inner(&purchasing.ports().await, id).await
    }

    /// What uses an article, as its deletion names it.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_article_uses(
        purchasing: State<'_, Purchasing>,
        id: Uuid,
    ) -> Result<ArticleUses, ErrorDto> {
        super::read_article_uses_inner(&purchasing.ports().await, id).await
    }

    /// Creates an article.
    #[tauri::command]
    #[specta::specta]
    pub async fn create_article(
        purchasing: State<'_, Purchasing>,
        creation: ArticleCreation,
    ) -> Result<Article, ErrorDto> {
        super::create_article_inner(&purchasing.ports().await, creation).await
    }

    /// Changes the fields given of an article, and answers it as its page shows it.
    #[tauri::command]
    #[specta::specta]
    pub async fn change_article(
        purchasing: State<'_, Purchasing>,
        id: Uuid,
        change: ArticleChange,
    ) -> Result<ArticleOnItsPage, ErrorDto> {
        super::change_article_on_its_page_inner(&purchasing.ports().await, id, change).await
    }

    /// Deletes an article that nothing uses.
    #[tauri::command]
    #[specta::specta]
    pub async fn delete_article(
        purchasing: State<'_, Purchasing>,
        id: Uuid,
    ) -> Result<(), ErrorDto> {
        super::delete_article_inner(&purchasing.ports().await, id).await
    }
}
