//! The operations of the variants of an article (docs/decisions.md, "variants of an article (J)"):
//! create the first two, add one, change one, choose the variant for the article and delete one,
//! each answering the article as its page shows it, and its refusals as the typed error.

use std::fmt::Display;

use comptoir_kernel::{
    Refusal, shown_amount_per_reference_unit, shown_count, shown_quantity_value,
};
use comptoir_purchasing::{
    self as purchasing, AddVariantOutcome, AddVariantPorts, AddVariantRequest,
    ArticleUses as UsesPort, ChangeVariantOutcome, ChangeVariantPorts, ChangeVariantRequest,
    ChooseVariantForArticleOutcome, ChooseVariantForArticlePorts, ChooseVariantForArticleRequest,
    CreateVariantsOutcome, CreateVariantsPorts, CreateVariantsRequest, DeleteVariantOutcome,
    DeleteVariantPorts, DeleteVariantRequest, ListedVariant, add_variant, change_variant,
    choose_variant_for_article, create_variants, delete_variant,
};
use uuid::Uuid;

use super::articles::{
    Weights, changed_weight, failed, read_article_on_its_page_inner, uses_of_an_article, weight,
};
use super::input::{LONGEST_NAME_READ, name_refused, typed_bounded};
use super::offers::offers_and_variants_of_article;
use super::unit_prices::unit_price_of;
use crate::contract::{
    ArticleOnItsPage, ErrorDto, Quantity, ShownVariant, ShownWeight, Variant, VariantAddition,
    VariantChange, VariantsCreation, sentence_of,
};
use crate::purchasing::{PurchasingPorts, PurchasingUnit};

/// The fields of the name of a variant, as the wire names them.
const NAME: &str = "name";
const FIRST_NAME: &str = "firstName";

/// A variant as the page of its article shows it.
pub(super) fn shown_variant(listed: &ListedVariant) -> ShownVariant {
    let weight = |weight: &comptoir_kernel::Quantity| ShownWeight {
        value: shown_quantity_value(weight.value()),
        unit: weight.unit().into(),
    };
    let count = u32::try_from(listed.offer_count)
        .expect("offers are created one by one: far fewer than 2^32");
    ShownVariant {
        id: listed.variant.id().to_string(),
        name: listed.variant.name().value().to_string(),
        offer_count: count,
        offers_shown: if count == 0 {
            "aucune offre".to_string()
        } else {
            shown_count(count.into(), "offre", "offres")
        },
        is_for_the_article: listed.is_for_the_article,
        piece_weight: listed.variant.piece_weight().map(weight),
        litre_weight: listed.variant.litre_weight().map(weight),
        unit_price: listed
            .unit_price
            .as_ref()
            .and_then(|unit_price| unit_price.as_ref().ok())
            .map(|priced| shown_amount_per_reference_unit(&priced.amount, priced.per.unit())),
    }
}

/// A variant as the assistant reads it, its weights and its unit price exact.
pub(super) fn variant_of(listed: &ListedVariant) -> Variant {
    Variant {
        id: listed.variant.id().to_string(),
        name: listed.variant.name().value().to_string(),
        offer_count: u32::try_from(listed.offer_count)
            .expect("offers are created one by one: far fewer than 2^32"),
        is_for_the_article: listed.is_for_the_article,
        piece_weight: listed.variant.piece_weight().map(Quantity::of),
        litre_weight: listed.variant.litre_weight().map(Quantity::of),
        unit_price: listed.unit_price.as_ref().map(unit_price_of),
    }
}

/// The variants of the article that has the identifier as its page shows them, in their order.
pub(super) async fn shown_variants_of<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    article_id: Uuid,
) -> Result<Vec<ShownVariant>, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    let listed = offers_and_variants_of_article(ports, article_id).await?;
    Ok(listed.variants.iter().map(shown_variant).collect())
}

/// Makes the first two variants of the article that has the identifier: the one its current offers
/// go into, and a new one without offer, each creation journaled with the actor of the ports.
/// Answers the article as its page shows it.
pub async fn create_variants_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    article_id: Uuid,
    creation: VariantsCreation,
) -> Result<ArticleOnItsPage, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    typed_bounded(FIRST_NAME, &creation.first_name, LONGEST_NAME_READ)?;
    typed_bounded(NAME, &creation.name, LONGEST_NAME_READ)?;
    let piece_weight = weight("pieceWeight", creation.piece_weight.as_ref())?;
    let litre_weight = weight("litreWeight", creation.litre_weight.as_ref())?;
    let weights = Weights {
        piece: piece_weight.clone(),
        litre: litre_weight.clone(),
    };
    let typed_first_name = creation.first_name.clone();
    let typed_name = creation.name.clone();
    let request = CreateVariantsRequest {
        article_id: article_id.into(),
        first_name: creation.first_name,
        name: creation.name,
        piece_weight,
        litre_weight,
        actor: ports.actor.clone(),
    };
    let created = create_variants(
        CreateVariantsPorts {
            writes: ports.unit,
            ids: ports.ids,
        },
        request,
    )
    .await
    .map_err(failed)?;
    created.map_err(|refusal| {
        let message = sentence_of(&refusal.message);
        match refusal.outcome {
            CreateVariantsOutcome::InvalidFirstName => {
                name_refused(FIRST_NAME, &typed_first_name, &refusal.message)
            }
            CreateVariantsOutcome::InvalidName => name_refused(NAME, &typed_name, &refusal.message),
            CreateVariantsOutcome::InvalidWeight { field } => {
                weights.refused(field, &refusal.message)
            }
            CreateVariantsOutcome::NameAlreadyUsed => ErrorDto::VariantNameAlreadyUsed { message },
            CreateVariantsOutcome::ArticleHasVariants => ErrorDto::ArticleHasVariants { message },
            CreateVariantsOutcome::UnknownArticle => ErrorDto::UnknownArticle { message },
        }
    })?;
    read_article_on_its_page_inner(ports, article_id).await
}

/// Adds a variant without offer to the article that has the identifier, which has variants, its
/// creation journaled with the actor of the ports. Answers the article as its page shows it.
pub async fn add_variant_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    article_id: Uuid,
    addition: VariantAddition,
) -> Result<ArticleOnItsPage, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    typed_bounded(NAME, &addition.name, LONGEST_NAME_READ)?;
    let piece_weight = weight("pieceWeight", addition.piece_weight.as_ref())?;
    let litre_weight = weight("litreWeight", addition.litre_weight.as_ref())?;
    let weights = Weights {
        piece: piece_weight.clone(),
        litre: litre_weight.clone(),
    };
    let typed_name = addition.name.clone();
    let request = AddVariantRequest {
        article_id: article_id.into(),
        name: addition.name,
        piece_weight,
        litre_weight,
        actor: ports.actor.clone(),
    };
    let added = add_variant(
        AddVariantPorts {
            writes: ports.unit,
            ids: ports.ids,
        },
        request,
    )
    .await
    .map_err(failed)?;
    added.map_err(|refusal| {
        let message = sentence_of(&refusal.message);
        match refusal.outcome {
            AddVariantOutcome::InvalidName => name_refused(NAME, &typed_name, &refusal.message),
            AddVariantOutcome::InvalidWeight { field } => weights.refused(field, &refusal.message),
            AddVariantOutcome::NameAlreadyUsed => ErrorDto::VariantNameAlreadyUsed { message },
            AddVariantOutcome::ArticleWithoutVariants => {
                ErrorDto::ArticleWithoutVariants { message }
            }
            AddVariantOutcome::UnknownArticle => ErrorDto::UnknownArticle { message },
        }
    })?;
    read_article_on_its_page_inner(ports, article_id).await
}

/// Renames the variant that has the identifier or changes its weights, the fields the change
/// gives, each change journaled with the actor of the ports. Answers its article as its page shows
/// it.
pub async fn change_variant_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    id: Uuid,
    change: VariantChange,
) -> Result<ArticleOnItsPage, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    if let Some(name) = &change.name {
        typed_bounded(NAME, name, LONGEST_NAME_READ)?;
    }
    let piece_weight = changed_weight("pieceWeight", change.piece_weight)?;
    let litre_weight = changed_weight("litreWeight", change.litre_weight)?;
    let weights = Weights {
        piece: piece_weight.clone().flatten(),
        litre: litre_weight.clone().flatten(),
    };
    let typed_name = change.name.clone().unwrap_or_default();
    let request = ChangeVariantRequest {
        id: id.into(),
        change: purchasing::VariantChange {
            name: change.name,
            piece_weight,
            litre_weight,
        },
        actor: ports.actor.clone(),
    };
    let changed = change_variant(ChangeVariantPorts { writes: ports.unit }, request)
        .await
        .map_err(failed)?;
    let changed = changed.map_err(|refusal| {
        let message = sentence_of(&refusal.message);
        match refusal.outcome {
            ChangeVariantOutcome::InvalidName => name_refused(NAME, &typed_name, &refusal.message),
            ChangeVariantOutcome::InvalidWeight { field } => {
                weights.refused(field, &refusal.message)
            }
            ChangeVariantOutcome::NameAlreadyUsed => ErrorDto::VariantNameAlreadyUsed { message },
            ChangeVariantOutcome::UnknownVariant => ErrorDto::UnknownVariant { message },
        }
    })?;
    let article_id = changed.variant.article_id().into();
    read_article_on_its_page_inner(ports, article_id).await
}

/// Makes the variant that has the identifier the variant for its article: its preferred offer
/// becomes the article's, each change journaled with the actor of the ports. Answers its article
/// as its page shows it.
pub async fn choose_variant_for_article_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    id: Uuid,
) -> Result<ArticleOnItsPage, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    let request = ChooseVariantForArticleRequest {
        id: id.into(),
        actor: ports.actor.clone(),
    };
    let chosen =
        choose_variant_for_article(ChooseVariantForArticlePorts { writes: ports.unit }, request)
            .await
            .map_err(failed)?;
    let article_id = chosen.map_err(|refusal| {
        let message = sentence_of(&refusal.message);
        match refusal.outcome {
            ChooseVariantForArticleOutcome::VariantWithoutOffer => {
                ErrorDto::VariantWithoutOffer { message }
            }
            ChooseVariantForArticleOutcome::UnknownVariant => ErrorDto::UnknownVariant { message },
        }
    })?;
    read_article_on_its_page_inner(ports, article_id.into()).await
}

/// Deletes the variant that has the identifier when it holds no offer and no recipe asks for it,
/// its deletion journaled with the actor of the ports. Answers its article as its page shows it.
pub async fn delete_variant_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    id: Uuid,
) -> Result<ArticleOnItsPage, ErrorDto>
where
    U: PurchasingUnit<E>,
    A: UsesPort<U::Stores, Error = E>,
    E: Display,
{
    let request = DeleteVariantRequest {
        id: id.into(),
        actor: ports.actor.clone(),
    };
    let deleted = delete_variant(
        DeleteVariantPorts {
            writes: ports.unit,
            uses: ports.uses,
        },
        request,
    )
    .await
    .map_err(failed)?;
    let article_id = deleted.map_err(variant_not_deleted)?;
    read_article_on_its_page_inner(ports, article_id.into()).await
}

/// The refusal of the deletion of a variant as the typed error.
pub(super) fn variant_not_deleted(refusal: Refusal<DeleteVariantOutcome>) -> ErrorDto {
    let message = sentence_of(&refusal.message);
    match refusal.outcome {
        // Only recipes ask for a variant: no offer is named among the uses.
        DeleteVariantOutcome::VariantInUse { uses } => ErrorDto::VariantInUse {
            message,
            data: uses_of_an_article(&uses, &[]),
        },
        DeleteVariantOutcome::VariantHasOffers => ErrorDto::VariantHasOffers { message },
        DeleteVariantOutcome::UnknownVariant => ErrorDto::UnknownVariant { message },
    }
}

/// The Tauri commands of the variants, each its operation on the Purchasing of the application,
/// the actor of each write the one Purchasing is composed with.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{
        ArticleOnItsPage, ErrorDto, VariantAddition, VariantChange, VariantsCreation,
    };
    use crate::purchasing::Purchasing;

    /// Makes the first two variants of an article, and answers it as its page shows it.
    #[tauri::command]
    #[specta::specta]
    pub async fn create_variants(
        purchasing: State<'_, Purchasing>,
        article_id: Uuid,
        creation: VariantsCreation,
    ) -> Result<ArticleOnItsPage, ErrorDto> {
        super::create_variants_inner(&purchasing.ports().await, article_id, creation).await
    }

    /// Adds a variant to an article that has variants, and answers it as its page shows it.
    #[tauri::command]
    #[specta::specta]
    pub async fn add_variant(
        purchasing: State<'_, Purchasing>,
        article_id: Uuid,
        addition: VariantAddition,
    ) -> Result<ArticleOnItsPage, ErrorDto> {
        super::add_variant_inner(&purchasing.ports().await, article_id, addition).await
    }

    /// Changes the fields given of a variant, and answers its article as its page shows it.
    #[tauri::command]
    #[specta::specta]
    pub async fn change_variant(
        purchasing: State<'_, Purchasing>,
        id: Uuid,
        change: VariantChange,
    ) -> Result<ArticleOnItsPage, ErrorDto> {
        super::change_variant_inner(&purchasing.ports().await, id, change).await
    }

    /// Makes a variant the variant for its article, and answers its article as its page shows it.
    #[tauri::command]
    #[specta::specta]
    pub async fn choose_variant_for_article(
        purchasing: State<'_, Purchasing>,
        id: Uuid,
    ) -> Result<ArticleOnItsPage, ErrorDto> {
        super::choose_variant_for_article_inner(&purchasing.ports().await, id).await
    }

    /// Deletes a variant that holds no offer and that no recipe asks for, and answers its article
    /// as its page shows it.
    #[tauri::command]
    #[specta::specta]
    pub async fn delete_variant(
        purchasing: State<'_, Purchasing>,
        id: Uuid,
    ) -> Result<ArticleOnItsPage, ErrorDto> {
        super::delete_variant_inner(&purchasing.ports().await, id).await
    }
}
