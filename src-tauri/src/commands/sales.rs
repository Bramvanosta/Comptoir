//! The operations of the sales: sell a product on a channel with its price and, in the same unit,
//! its VAT rate of its own and its packaging; change its price or its rate; stop selling it; add,
//! change and remove a packaging. Each write answers the sale as it is after it, as it was for a
//! stop, its price, its rate and the quantities of its packaging written in French.

use std::fmt::Display;

use comptoir_journal::WriteFailure;
use comptoir_kernel::{Ratio, Refusal, Sign, shown_quantity_value};
use comptoir_profitability::{
    AddPackagingPorts, AddPackagingRequest, ChangePackagingQuantityRequest,
    ChangeSellingPriceRequest, ChoosePackagingRequest, PACKAGING_QUANTITY_MESSAGE, PackagingToAdd,
    Product, ProductsToSell, RemovePackagingRequest, RemoveProductVatRateRequest, Sale,
    SaleOutcome, SalePorts, SaleReading, SellProductPorts, SellProductWithItsPackagingRequest,
    SetProductVatRateRequest, StopSellingRequest, add_packaging, change_packaging_quantity,
    change_selling_price, choose_packaging, not_sold_message, remove_packaging,
    remove_product_vat_rate, sell_product_with_its_packaging, set_product_vat_rate, stop_selling,
};
use uuid::Uuid;

use super::channels::{PERCENT, rate_refused, shown_euros, shown_rate, split, unknown_channel};
use super::input::{typed_euros, typed_number, typed_number_in};
use crate::contract::{
    ErrorDto, PackagingChosen, PackagingQuantityChange, ProductKind, ProductVatRateChange,
    SaleCreation, SellingPriceChange, ShownPackaging, ShownSale, SoldProduct, TypedPackaging,
    TypedRefusal, sentence_of,
};
use crate::venue::{VenueSettingsPorts, VenueSettingsUnit};

/// The field of the quantity per piece of a packaging given alone.
pub(super) const QUANTITY_PER_PIECE: &str = "quantityPerPiece";

/// A product of the wire in the words of Profitability.
pub(super) fn product_of(sold: SoldProduct) -> Product {
    match sold.kind {
        ProductKind::Recipe => Product::Recipe(sold.id.into()),
        ProductKind::Article => Product::Article(sold.id.into()),
    }
}

fn sold_product(product: Product) -> SoldProduct {
    match product {
        Product::Recipe(id) => SoldProduct {
            kind: ProductKind::Recipe,
            id: id.into(),
        },
        Product::Article(id) => SoldProduct {
            kind: ProductKind::Article,
            id: id.into(),
        },
    }
}

pub(super) fn shown_sale(sale: &Sale) -> ShownSale {
    let (price, price_value) = shown_euros(sale.price());
    let (vat_rate, vat_rate_value) = split(sale.vat_rate().map(shown_rate));
    ShownSale {
        id: sale.id().to_string(),
        channel_id: sale.channel_id().to_string(),
        product: sold_product(sale.product()),
        price,
        price_value,
        vat_rate,
        vat_rate_value,
        packaging: sale
            .packaging()
            .iter()
            .map(|packaging| ShownPackaging {
                id: packaging.id.to_string(),
                article_id: packaging.article_id.to_string(),
                quantity_per_piece: shown_quantity_value(&packaging.quantity_per_piece),
            })
            .collect(),
    }
}

/// A rate of its own typed, none when it is blank: the default of the channel.
pub(super) fn typed_rate(text: &str) -> Result<Option<Ratio>, ErrorDto> {
    if text.trim().is_empty() {
        return Ok(None);
    }
    typed_number_in("vatRate", text, PERCENT).map(Some)
}

/// A quantity per piece typed in `field`, above zero, or its refusal on that field.
pub(super) fn typed_quantity_per_piece(field: &str, text: &str) -> Result<Ratio, ErrorDto> {
    let quantity = typed_number(field, text)?;
    if quantity.sign() != Sign::Positive {
        return Err(ErrorDto::refused_as_typed(
            field,
            TypedRefusal::NotAboveZero,
            PACKAGING_QUANTITY_MESSAGE,
        ));
    }
    Ok(quantity)
}

/// Sells a product on a channel at its price including tax, with its VAT rate of its own, none
/// when it is typed blank, and its packaging, in one unit: the sale and each packaging journaled
/// with the actor of the ports, or nothing kept. A quantity of a packaging is refused on its place
/// in the list (`packaging.0.quantityPerPiece`).
pub async fn sell_product_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    channel_id: Uuid,
    sale: SaleCreation,
) -> Result<ShownSale, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    L: ProductsToSell<U::Stores, Error = E>,
    E: Display,
{
    let price = typed_euros("price", &sale.price)?;
    let vat_rate = typed_rate(&sale.vat_rate)?;
    let packaging = sale
        .packaging
        .iter()
        .enumerate()
        .map(|(place, given)| {
            let field = format!("packaging.{place}.{QUANTITY_PER_PIECE}");
            Ok(PackagingToAdd {
                article_id: given.article_id.into(),
                quantity_per_piece: typed_quantity_per_piece(&field, &given.quantity_per_piece)?,
            })
        })
        .collect::<Result<Vec<_>, ErrorDto>>()?;
    let product = product_of(sale.product);
    let request = SellProductWithItsPackagingRequest {
        channel_id: channel_id.into(),
        product,
        price,
        vat_rate: vat_rate.clone(),
        packaging,
        actor: ports.actor.clone(),
    };
    let sell_ports = SellProductPorts {
        writes: ports.unit,
        products: ports.contexts,
        ids: ports.ids,
    };
    let sold = sell_product_with_its_packaging(sell_ports, request).await;
    written(sold, product, vat_rate.as_ref())
}

/// Changes the price including tax of a product on a channel, journaled with the actor of the
/// ports.
pub async fn change_selling_price_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    channel_id: Uuid,
    product: SoldProduct,
    change: SellingPriceChange,
) -> Result<ShownSale, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let product = product_of(product);
    let request = ChangeSellingPriceRequest {
        channel_id: channel_id.into(),
        product,
        price: typed_euros("price", &change.price)?,
        actor: ports.actor.clone(),
    };
    let changed = change_selling_price(SalePorts { writes: ports.unit }, request).await;
    written(changed, product, None)
}

/// Gives a product a VAT rate of its own on a channel, or removes it when it is typed blank so that
/// the product takes the default of the channel again, journaled with the actor of the ports.
pub async fn change_product_vat_rate_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    channel_id: Uuid,
    product: SoldProduct,
    change: ProductVatRateChange,
) -> Result<ShownSale, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let (channel_id, product) = (channel_id.into(), product_of(product));
    let actor = ports.actor.clone();
    let sale_ports = SalePorts { writes: ports.unit };
    let vat_rate = typed_rate(&change.vat_rate)?;
    let changed = match vat_rate.clone() {
        Some(vat_rate) => {
            let request = SetProductVatRateRequest {
                channel_id,
                product,
                vat_rate,
                actor,
            };
            set_product_vat_rate(sale_ports, request).await
        }
        None => {
            let request = RemoveProductVatRateRequest {
                channel_id,
                product,
                actor,
            };
            remove_product_vat_rate(sale_ports, request).await
        }
    };
    written(changed, product, vat_rate.as_ref())
}

/// Takes a product off a channel with its rate of its own and its packaging, journaled with the
/// actor of the ports; answers the sale as it was.
pub async fn stop_selling_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    channel_id: Uuid,
    product: SoldProduct,
) -> Result<ShownSale, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let product = product_of(product);
    let request = StopSellingRequest {
        channel_id: channel_id.into(),
        product,
        actor: ports.actor.clone(),
    };
    let stopped = stop_selling(SalePorts { writes: ports.unit }, request).await;
    written(stopped, product, None)
}

/// The identifier of the sale of a product on a channel, read outside any unit, so that a tool of
/// the connector asks it off as a request (CPT-16.3); refused as `stop_selling_inner` refuses a
/// product that has no price there.
pub async fn sale_to_stop_inner<R>(
    sales: &R,
    channel_id: Uuid,
    product: SoldProduct,
) -> Result<Uuid, ErrorDto>
where
    R: SaleReading,
    R::Error: Display,
{
    let product = product_of(product);
    let sale = sale_read(sales, channel_id, product).await?;
    Ok(sale.id().into())
}

/// The identifier of the packaging of an article of a product on a channel, read outside any
/// unit, so that a tool of the connector asks its removal as a request (CPT-16.3); refused as
/// `remove_packaging_inner` refuses a product that has no price there or an article that does not
/// pack it.
pub async fn packaging_to_remove_inner<R>(
    sales: &R,
    channel_id: Uuid,
    product: SoldProduct,
    article_id: Uuid,
) -> Result<Uuid, ErrorDto>
where
    R: SaleReading,
    R::Error: Display,
{
    let product = product_of(product);
    let sale = sale_read(sales, channel_id, product).await?;
    match sale.without_packaging(article_id.into()) {
        Ok((_, removed)) => Ok(removed.id.into()),
        Err(refusal) => Err(refused(&refusal, product, None)),
    }
}

/// The sale of the product on the channel as it is now, or the refusal of a product that has no
/// price there.
async fn sale_read<R>(sales: &R, channel_id: Uuid, product: Product) -> Result<Sale, ErrorDto>
where
    R: SaleReading,
    R::Error: Display,
{
    let channel_id = channel_id.into();
    let on_the_channel = sales
        .sales_on_channel(channel_id)
        .await
        .map_err(ErrorDto::database)?;
    on_the_channel
        .into_iter()
        .find(|sale| sale.product() == product)
        .ok_or_else(|| {
            let refusal = Refusal {
                outcome: SaleOutcome::NotSold,
                message: not_sold_message(channel_id, product),
            };
            refused(&refusal, product, None)
        })
}

/// Adds an article as packaging of a product on a channel, after the packaging it has, journaled
/// with the actor of the ports.
pub async fn add_packaging_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    channel_id: Uuid,
    product: SoldProduct,
    packaging: TypedPackaging,
) -> Result<ShownSale, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    L: ProductsToSell<U::Stores, Error = E>,
    E: Display,
{
    let product = product_of(product);
    let request = AddPackagingRequest {
        channel_id: channel_id.into(),
        product,
        article_id: packaging.article_id.into(),
        quantity_per_piece: typed_number(QUANTITY_PER_PIECE, &packaging.quantity_per_piece)?,
        actor: ports.actor.clone(),
    };
    let add_ports = AddPackagingPorts {
        writes: ports.unit,
        articles: ports.contexts,
        ids: ports.ids,
    };
    let added = add_packaging(add_ports, request).await;
    written(added, product, None)
}

/// Changes the quantity per piece of the packaging of an article of a product on a channel,
/// journaled with the actor of the ports.
pub async fn change_packaging_quantity_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    channel_id: Uuid,
    product: SoldProduct,
    article_id: Uuid,
    change: PackagingQuantityChange,
) -> Result<ShownSale, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let product = product_of(product);
    let request = ChangePackagingQuantityRequest {
        channel_id: channel_id.into(),
        product,
        article_id: article_id.into(),
        quantity_per_piece: typed_number(QUANTITY_PER_PIECE, &change.quantity_per_piece)?,
        actor: ports.actor.clone(),
    };
    let changed = change_packaging_quantity(SalePorts { writes: ports.unit }, request).await;
    written(changed, product, None)
}

/// Removes the packaging of an article of a product on a channel, journaled with the actor of the
/// ports.
pub async fn remove_packaging_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    channel_id: Uuid,
    product: SoldProduct,
    article_id: Uuid,
) -> Result<ShownSale, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let product = product_of(product);
    let request = RemovePackagingRequest {
        channel_id: channel_id.into(),
        product,
        article_id: article_id.into(),
        actor: ports.actor.clone(),
    };
    let removed = remove_packaging(SalePorts { writes: ports.unit }, request).await;
    written(removed, product, None)
}

/// Packs a product on a channel in the article chosen alone, at one per piece unless it packs it
/// already, or in none, as the pop-up of its row chooses it (CPT-13.10), journaled with the actor
/// of the ports.
pub async fn choose_packaging_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    channel_id: Uuid,
    product: SoldProduct,
    chosen: PackagingChosen,
) -> Result<ShownSale, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    L: ProductsToSell<U::Stores, Error = E>,
    E: Display,
{
    let product = product_of(product);
    let request = ChoosePackagingRequest {
        channel_id: channel_id.into(),
        product,
        article_id: chosen.article_id.map(Into::into),
        actor: ports.actor.clone(),
    };
    let choose_ports = AddPackagingPorts {
        writes: ports.unit,
        articles: ports.contexts,
        ids: ports.ids,
    };
    let chosen = choose_packaging(choose_ports, request).await;
    written(chosen, product, None)
}

/// The sale a write gives, or its refusal as the typed error, the product asked and the rate typed
/// telling what is refused and why.
pub(super) fn written<E: Display>(
    done: Result<Result<Sale, Refusal<SaleOutcome>>, WriteFailure<E>>,
    product: Product,
    vat_rate: Option<&Ratio>,
) -> Result<ShownSale, ErrorDto> {
    let done = done.map_err(ErrorDto::database)?;
    done.map(|sale| shown_sale(&sale))
        .map_err(|refusal| refused(&refusal, product, vat_rate))
}

/// A refusal of a sale as the typed error: on its field when it is about one, else of its own
/// kind; a product none has as a recipe or an article none has, by the kind of the product asked.
pub(super) fn refused(
    refusal: &Refusal<SaleOutcome>,
    product: Product,
    vat_rate: Option<&Ratio>,
) -> ErrorDto {
    let message = sentence_of(&refusal.message);
    match refusal.outcome {
        SaleOutcome::InvalidPrice => {
            ErrorDto::refused_as_typed("price", TypedRefusal::NotAboveZero, &refusal.message)
        }
        SaleOutcome::InvalidVatRate => rate_refused("vatRate", vat_rate, &refusal.message),
        SaleOutcome::InvalidPackagingQuantity => ErrorDto::refused_as_typed(
            QUANTITY_PER_PIECE,
            TypedRefusal::NotAboveZero,
            &refusal.message,
        ),
        SaleOutcome::NotCountedInPieces => ErrorDto::ProductNotCountedInPieces { message },
        SaleOutcome::ArticleIsPackaging => ErrorDto::ArticleIsPackaging { message },
        SaleOutcome::AlreadySold => ErrorDto::ProductAlreadySold { message },
        SaleOutcome::NotSold => ErrorDto::ProductNotSold { message },
        SaleOutcome::UnknownChannel => unknown_channel("channelId", &refusal.message),
        SaleOutcome::UnknownProduct if matches!(product, Product::Recipe(_)) => {
            ErrorDto::UnknownRecipe { message }
        }
        SaleOutcome::UnknownProduct | SaleOutcome::UnknownArticle => {
            ErrorDto::UnknownArticle { message }
        }
        SaleOutcome::NoVenue => ErrorDto::NoVenue { message },
        SaleOutcome::NotPackaging => ErrorDto::ArticleNotPackaging { message },
        SaleOutcome::AlreadyPacking => ErrorDto::ArticleAlreadyPacking { message },
        SaleOutcome::NotPacking => ErrorDto::ArticleNotPacking { message },
    }
}

/// The Tauri commands of the sales, each its operation on the venue settings of the application,
/// the actor of each write the one they are composed with.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{
        ErrorDto, PackagingChosen, PackagingQuantityChange, ProductVatRateChange, SaleCreation,
        SellingPriceChange, ShownSale, SoldProduct, TypedPackaging,
    };
    use crate::venue::VenueSettings;

    /// Sells a product on a channel with its price, its rate of its own and its packaging.
    #[tauri::command]
    #[specta::specta]
    pub async fn sell_product(
        venue: State<'_, VenueSettings>,
        channel_id: Uuid,
        sale: SaleCreation,
    ) -> Result<ShownSale, ErrorDto> {
        super::sell_product_inner(&venue.ports().await, channel_id, sale).await
    }

    /// Changes the price of a product on a channel.
    #[tauri::command]
    #[specta::specta]
    pub async fn change_selling_price(
        venue: State<'_, VenueSettings>,
        channel_id: Uuid,
        product: SoldProduct,
        change: SellingPriceChange,
    ) -> Result<ShownSale, ErrorDto> {
        super::change_selling_price_inner(&venue.ports().await, channel_id, product, change).await
    }

    /// Gives a product a VAT rate of its own on a channel, or removes it.
    #[tauri::command]
    #[specta::specta]
    pub async fn change_product_vat_rate(
        venue: State<'_, VenueSettings>,
        channel_id: Uuid,
        product: SoldProduct,
        change: ProductVatRateChange,
    ) -> Result<ShownSale, ErrorDto> {
        let ports = venue.ports().await;
        super::change_product_vat_rate_inner(&ports, channel_id, product, change).await
    }

    /// Takes a product off a channel.
    #[tauri::command]
    #[specta::specta]
    pub async fn stop_selling(
        venue: State<'_, VenueSettings>,
        channel_id: Uuid,
        product: SoldProduct,
    ) -> Result<ShownSale, ErrorDto> {
        super::stop_selling_inner(&venue.ports().await, channel_id, product).await
    }

    /// Adds an article as packaging of a product on a channel.
    #[tauri::command]
    #[specta::specta]
    pub async fn add_packaging(
        venue: State<'_, VenueSettings>,
        channel_id: Uuid,
        product: SoldProduct,
        packaging: TypedPackaging,
    ) -> Result<ShownSale, ErrorDto> {
        super::add_packaging_inner(&venue.ports().await, channel_id, product, packaging).await
    }

    /// Packs a product on a channel in the article chosen alone, or in none.
    #[tauri::command]
    #[specta::specta]
    pub async fn choose_packaging(
        venue: State<'_, VenueSettings>,
        channel_id: Uuid,
        product: SoldProduct,
        chosen: PackagingChosen,
    ) -> Result<ShownSale, ErrorDto> {
        super::choose_packaging_inner(&venue.ports().await, channel_id, product, chosen).await
    }

    /// Changes the quantity per piece of a packaging of a product on a channel.
    #[tauri::command]
    #[specta::specta]
    pub async fn change_packaging_quantity(
        venue: State<'_, VenueSettings>,
        channel_id: Uuid,
        product: SoldProduct,
        article_id: Uuid,
        change: PackagingQuantityChange,
    ) -> Result<ShownSale, ErrorDto> {
        let ports = venue.ports().await;
        super::change_packaging_quantity_inner(&ports, channel_id, product, article_id, change)
            .await
    }

    /// Removes the packaging of an article of a product on a channel.
    #[tauri::command]
    #[specta::specta]
    pub async fn remove_packaging(
        venue: State<'_, VenueSettings>,
        channel_id: Uuid,
        product: SoldProduct,
        article_id: Uuid,
    ) -> Result<ShownSale, ErrorDto> {
        super::remove_packaging_inner(&venue.ports().await, channel_id, product, article_id).await
    }
}
