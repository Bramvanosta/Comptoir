//! The operations of the channels: list them in the order they were created with their count as
//! the toolbar of Canaux says it (CPT-13.11), read one, create one
//! by its name, change its name or any of its settings, and delete one that sells nothing, refused
//! while it sells, naming its products (CPT-16.20). Each other write answers the channel as it is
//! after it, its rates and its flat amount written in French.

use std::fmt::Display;

use comptoir_journal::WriteFailure;
use comptoir_kernel::{
    Amount, Ratio, Refusal, Sign, shown_amount_of_a_bill, shown_amount_of_a_bill_value,
    shown_count, shown_quantity_value,
};
use comptoir_profitability::{
    ChangeChannelRequest, Channel, ChannelId, ChannelOutcome, ChannelPorts, ChannelReading,
    ChannelWithIdsPorts, CreateChannelRequest, DeleteChannelOutcome, DeleteChannelPorts,
    DeleteChannelRequest, Product, ProductsToSell, change_channel, create_channel, delete_channel,
    read_channels, unknown_channel_message,
};
use uuid::Uuid;

use super::input::{name_refused, typed_euros, typed_number_in};
use crate::contract::{
    ChannelChange, ChannelCreation, ErrorDto, ExactChannel, NamedProduct, ProductKind,
    ProductsSold, Ratio as ExactRatio, RefusedField, ShownChannel, ShownChannels, TypedRefusal,
    WithExact, sentence_of,
};
use crate::venue::{VenueSettingsPorts, VenueSettingsUnit};

/// The sign of a rate, after its number and a space that never breaks.
pub(super) const PERCENT: &str = "%";

/// A rate in percent as its field holds it (`5,5`) and as a screen writes it (`5,5 %`).
pub(super) fn shown_rate(rate: &Ratio) -> (String, String) {
    let number = shown_quantity_value(rate);
    (format!("{number}\u{A0}{PERCENT}"), number)
}

/// An amount in euros typed by a person, as its field holds it (`0,15`) and as a screen writes it
/// (`0,15 €`), to the cent at least and with the decimals it has beyond, so that it is never shown
/// rounded to another.
pub(super) fn shown_euros(amount: &Amount) -> (String, String) {
    (
        shown_amount_of_a_bill(amount),
        shown_amount_of_a_bill_value(amount),
    )
}

/// A setting written and as its field holds it, both `null` until it is typed.
pub(super) fn split(shown: Option<(String, String)>) -> (Option<String>, Option<String>) {
    shown.map_or((None, None), |(written, value)| {
        (Some(written), Some(value))
    })
}

fn shown_channel(channel: &Channel) -> ShownChannel {
    let (default_vat_rate, default_vat_rate_value) =
        split(channel.default_vat_rate().map(shown_rate));
    let (flat_amount_per_piece, flat_amount_per_piece_value) =
        split(channel.flat_amount_per_piece().map(shown_euros));
    let (target_margin_rate, target_margin_rate_value) =
        split(channel.target_margin_rate().map(shown_rate));
    ShownChannel {
        id: channel.id().to_string(),
        name: channel.name().value().to_string(),
        default_vat_rate,
        default_vat_rate_value,
        flat_amount_per_piece,
        flat_amount_per_piece_value,
        target_margin_rate,
        target_margin_rate_value,
    }
}

/// The number of channels as the toolbar of Canaux says it: `4 canaux de vente`.
fn channels_counted(count: usize) -> String {
    let count = u64::try_from(count).expect("channels are created one by one: far fewer than 2^64");
    shown_count(count, "canal de vente", "canaux de vente")
}

/// Every channel, in the order they were created, and their count written.
pub async fn list_channels_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
) -> Result<ShownChannels, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    Ok(list_channels_with_exact_inner(ports).await?.shown)
}

/// The channels as `list_channels_inner` reads them, with the exact values of their rates and
/// their flat amounts beside them, in the same order.
pub async fn list_channels_with_exact_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
) -> Result<WithExact<ShownChannels, Vec<ExactChannel>>, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let channels = read_channels(ports.unit)
        .await
        .map_err(ErrorDto::database)?;
    Ok(WithExact {
        shown: ShownChannels {
            count_shown: channels_counted(channels.len()),
            channels: channels.iter().map(shown_channel).collect(),
        },
        exact: channels.iter().map(exact_channel).collect(),
    })
}

fn exact_channel(channel: &Channel) -> ExactChannel {
    ExactChannel {
        id: channel.id().to_string(),
        default_vat_rate: channel.default_vat_rate().map(ExactRatio::of),
        flat_amount_per_piece: channel
            .flat_amount_per_piece()
            .map(|amount| ExactRatio::of(amount.euros())),
        target_margin_rate: channel.target_margin_rate().map(ExactRatio::of),
    }
}

/// The channel that has the identifier, or its refusal as unknown on `id`.
pub async fn read_channel_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    id: Uuid,
) -> Result<ShownChannel, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let channels = read_channels(ports.unit)
        .await
        .map_err(ErrorDto::database)?;
    let id = ChannelId::from(id);
    channels
        .iter()
        .find(|channel| channel.id() == id)
        .map(shown_channel)
        .ok_or_else(|| unknown_channel("id", &unknown_channel_message(id)))
}

/// Creates a channel by its name, after every channel there is, journaled with the actor of the
/// ports.
pub async fn create_channel_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    creation: ChannelCreation,
) -> Result<ShownChannel, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let request = CreateChannelRequest {
        name: creation.name.clone(),
        actor: ports.actor.clone(),
    };
    let channel_ports = ChannelWithIdsPorts {
        writes: ports.unit,
        ids: ports.ids,
    };
    let created = create_channel(channel_ports, request).await;
    written(created, &Typed::named(&creation.name))
}

/// A setting typed: none when it is blank, which empties it.
fn optional<T>(
    text: &str,
    read: impl FnOnce(&str) -> Result<T, ErrorDto>,
) -> Result<Option<T>, ErrorDto> {
    if text.trim().is_empty() {
        Ok(None)
    } else {
        read(text).map(Some)
    }
}

/// Changes the name or any setting of a channel, the fields not given keeping their values and a
/// setting typed blank emptied, journaled with the actor of the ports.
pub async fn change_channel_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    id: Uuid,
    change: ChannelChange,
) -> Result<ShownChannel, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let rate = |field: &'static str| move |text: &str| typed_number_in(field, text, PERCENT);
    let default_vat_rate = change
        .default_vat_rate
        .as_deref()
        .map(|text| optional(text, rate("defaultVatRate")))
        .transpose()?;
    let flat_amount_per_piece = change
        .flat_amount_per_piece
        .as_deref()
        .map(|text| optional(text, |text| typed_euros("flatAmountPerPiece", text)))
        .transpose()?;
    let target_margin_rate = change
        .target_margin_rate
        .as_deref()
        .map(|text| optional(text, rate("targetMarginRate")))
        .transpose()?;
    let typed = Typed {
        name: change.name.clone().unwrap_or_default(),
        default_vat_rate: default_vat_rate.clone().flatten(),
        target_margin_rate: target_margin_rate.clone().flatten(),
    };
    let request = ChangeChannelRequest {
        id: id.into(),
        change: comptoir_profitability::ChannelChange {
            name: change.name,
            default_vat_rate,
            flat_amount_per_piece,
            target_margin_rate,
        },
        actor: ports.actor.clone(),
    };
    let changed = change_channel(ChannelPorts { writes: ports.unit }, request).await;
    written(changed, &typed)
}

/// Deletes a channel that sells nothing, journaled with the actor of the ports; one that sells is
/// refused as `channel_sells`, naming its products, and one none has as unknown on `id`.
pub async fn delete_channel_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    id: Uuid,
) -> Result<(), ErrorDto>
where
    U: VenueSettingsUnit<E>,
    L: ProductsToSell<U::Stores, Error = E>,
    E: Display,
{
    let request = DeleteChannelRequest {
        id: id.into(),
        actor: ports.actor.clone(),
    };
    let deletion_ports = DeleteChannelPorts {
        writes: ports.unit,
        products: ports.contexts,
    };
    let deleted = delete_channel(deletion_ports, request)
        .await
        .map_err(ErrorDto::database)?;
    deleted.map_err(channel_not_deleted)
}

/// The refusal of the deletion of a channel as the typed error.
pub(super) fn channel_not_deleted(refusal: Refusal<DeleteChannelOutcome>) -> ErrorDto {
    match refusal.outcome {
        DeleteChannelOutcome::ChannelSells { products } => ErrorDto::ChannelSells {
            message: sentence_of(&refusal.message),
            data: ProductsSold::of(
                products
                    .iter()
                    .map(|product| {
                        let (kind, id) = match product.product() {
                            Product::Recipe(id) => (ProductKind::Recipe, id.to_string()),
                            Product::Article(id) => (ProductKind::Article, id.to_string()),
                        };
                        NamedProduct {
                            kind,
                            id,
                            name: product.name().to_string(),
                        }
                    })
                    .collect(),
            ),
        },
        DeleteChannelOutcome::UnknownChannel => unknown_channel("id", &refusal.message),
    }
}

/// What a person typed of a channel, which tells why a field is refused.
struct Typed {
    name: String,
    default_vat_rate: Option<Ratio>,
    target_margin_rate: Option<Ratio>,
}

impl Typed {
    fn named(name: &str) -> Self {
        Self {
            name: name.to_string(),
            default_vat_rate: None,
            target_margin_rate: None,
        }
    }
}

/// The channel a write gives, or its refusal as the typed error.
fn written<E: Display>(
    done: Result<Result<Channel, Refusal<ChannelOutcome>>, WriteFailure<E>>,
    typed: &Typed,
) -> Result<ShownChannel, ErrorDto> {
    let done = done.map_err(ErrorDto::database)?;
    done.map(|channel| shown_channel(&channel))
        .map_err(|refusal| refused(&refusal, typed))
}

/// A rate refused as out of its bounds: below zero, or not below a hundred, told apart by the rate
/// typed, the domain saying one message for both.
pub(super) fn rate_refused(field: &str, typed: Option<&Ratio>, message: &str) -> ErrorDto {
    let reason = if typed.is_some_and(|rate| rate.sign() == Sign::Negative) {
        TypedRefusal::BelowZero
    } else {
        TypedRefusal::NotBelowAHundred
    };
    ErrorDto::refused_as_typed(field, reason, message)
}

/// A channel a call asks a reading by (`channelId`), refused on that field when none has it
/// (CPT-16.5): where the station falls back on the first channel, a call that names one is told it
/// is unknown. Nothing is read when none is asked.
pub async fn channel_asked_inner<C>(channels: &C, channel_id: Option<Uuid>) -> Result<(), ErrorDto>
where
    C: ChannelReading,
    C::Error: Display,
{
    let Some(channel_id) = channel_id else {
        return Ok(());
    };
    let channels = read_channels(channels).await.map_err(ErrorDto::database)?;
    let id = ChannelId::from(channel_id);
    if channels.iter().any(|channel| channel.id() == id) {
        Ok(())
    } else {
        Err(unknown_channel("channelId", &unknown_channel_message(id)))
    }
}

/// The refusal of a channel none has, on the field it was given by.
pub(super) fn unknown_channel(field: &str, message: &str) -> ErrorDto {
    ErrorDto::UnknownChannel {
        message: sentence_of(message),
        data: RefusedField {
            field: field.to_string(),
        },
    }
}

/// A refusal of a channel as the typed error, on its field.
fn refused(refusal: &Refusal<ChannelOutcome>, typed: &Typed) -> ErrorDto {
    let message = &refusal.message;
    match refusal.outcome {
        ChannelOutcome::InvalidName => name_refused("name", &typed.name, message),
        ChannelOutcome::NameAlreadyUsed => ErrorDto::ChannelNameAlreadyUsed {
            message: sentence_of(message),
            data: RefusedField {
                field: "name".to_string(),
            },
        },
        ChannelOutcome::InvalidVatRate => {
            rate_refused("defaultVatRate", typed.default_vat_rate.as_ref(), message)
        }
        ChannelOutcome::InvalidFlatAmount => {
            ErrorDto::refused_as_typed("flatAmountPerPiece", TypedRefusal::BelowZero, message)
        }
        ChannelOutcome::InvalidTargetMarginRate => rate_refused(
            "targetMarginRate",
            typed.target_margin_rate.as_ref(),
            message,
        ),
        ChannelOutcome::UnknownChannel => unknown_channel("id", message),
    }
}

/// The Tauri commands of the channels, each its operation on the venue settings of the
/// application, the actor of each write the one they are composed with.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{ChannelChange, ChannelCreation, ErrorDto, ShownChannel, ShownChannels};
    use crate::venue::VenueSettings;

    /// Every channel, in the order they were created, and their count written.
    #[tauri::command]
    #[specta::specta]
    pub async fn list_channels(venue: State<'_, VenueSettings>) -> Result<ShownChannels, ErrorDto> {
        super::list_channels_inner(&venue.ports().await).await
    }

    /// The channel that has the identifier.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_channel(
        venue: State<'_, VenueSettings>,
        id: Uuid,
    ) -> Result<ShownChannel, ErrorDto> {
        super::read_channel_inner(&venue.ports().await, id).await
    }

    /// Creates a channel by its name.
    #[tauri::command]
    #[specta::specta]
    pub async fn create_channel(
        venue: State<'_, VenueSettings>,
        creation: ChannelCreation,
    ) -> Result<ShownChannel, ErrorDto> {
        super::create_channel_inner(&venue.ports().await, creation).await
    }

    /// Changes the name or a setting of a channel.
    #[tauri::command]
    #[specta::specta]
    pub async fn change_channel(
        venue: State<'_, VenueSettings>,
        id: Uuid,
        change: ChannelChange,
    ) -> Result<ShownChannel, ErrorDto> {
        super::change_channel_inner(&venue.ports().await, id, change).await
    }

    /// Deletes a channel that sells nothing.
    #[tauri::command]
    #[specta::specta]
    pub async fn delete_channel(venue: State<'_, VenueSettings>, id: Uuid) -> Result<(), ErrorDto> {
        super::delete_channel_inner(&venue.ports().await, id).await
    }
}
