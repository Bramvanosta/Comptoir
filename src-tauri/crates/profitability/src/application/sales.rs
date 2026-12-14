//! The use cases of the sales: sell a product on a channel by giving it a price there, change that
//! price, stop selling it there, and read the products of a channel and the channels of a product.
//! A product is a recipe whose yield is a number of pieces or an article dosed in pieces that is
//! not packaging (Q-313, Q-1102), and it is sold on a channel when it has a price there (Q-1105).
//! Each write is journaled as `sale` with its fields `channelId`, `productKind` (`recipe` or
//! `article`), `productId`, `price`, in euros including tax, and `vatRate`, in percent, the two
//! numbers in the exact wire form of a ratio, `null` when the product has no rate of its own; a
//! packaging taken off with its sale is journaled as `sale-packaging` with `saleId`, `articleId`
//! and `quantityPerPiece`, as its own use cases journal it (`packaging.rs`).

use std::cmp::Ordering;

use comptoir_journal::{
    Actor, Entries, Journaled, Outcome, UndoOutcome, UnitOfADeletion, ValuesBefore, WriteFailure,
    WriteUnit, journaled_ratio, undo_refused,
};
use comptoir_kernel::{Amount, IdGenerator, Ratio, Refusal, in_french_order};
use serde_json::{Value, json};

use super::channel_ports::{ChannelReading, ChannelRepository};
use super::sale_ports::{
    ProductToSellReading, ProductsToSell, SaleAddition, SaleReading, SaleRepository,
};
use crate::domain::ArticleId;
use crate::domain::channel::{Channel, ChannelId, unknown_channel_message};
use crate::domain::sale::{
    ALREADY_SOLD_MESSAGE, Packaging, Product, ProductToSell, Sale, SaleDescription, SaleField,
    SaleId, SaleOutcome, not_sold_message, unknown_product_message,
};

/// The kind of object a sale is in the change journal.
pub const SALE_OBJECT_KIND: &str = "sale";

/// The kind of object a packaging of a product on a channel is in the change journal.
pub const SALE_PACKAGING_OBJECT_KIND: &str = "sale-packaging";

fn field_name(field: SaleField) -> &'static str {
    match field {
        SaleField::ChannelId => "channelId",
        SaleField::ProductKind => "productKind",
        SaleField::ProductId => "productId",
        SaleField::Price => "price",
        SaleField::VatRate => "vatRate",
    }
}

/// The value of a field of a sale as the change journal keeps it: the identifiers as they are
/// written, the kind of product as its word, the price in euros and the rate in percent, each in
/// the exact wire form of a ratio, the rate `null` when the product has none of its own.
fn field_value(sale: &Sale, field: SaleField) -> Value {
    match field {
        SaleField::ChannelId => json!(sale.channel_id().to_string()),
        SaleField::ProductKind => json!(sale.product().kind_word()),
        SaleField::ProductId => json!(sale.product().said_id()),
        SaleField::Price => journaled_ratio(Some(sale.price().euros())),
        SaleField::VatRate => journaled_ratio(sale.vat_rate()),
    }
}

pub(super) const JOURNALED_SALE: Journaled<Sale, SaleField> = Journaled {
    object_kind: SALE_OBJECT_KIND,
    name_of: field_name,
    value_of: field_value,
};

/// The fields of a packaging of a product on a channel, as the change journal keeps them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum PackagingField {
    SaleId,
    ArticleId,
    QuantityPerPiece,
}

pub(super) const PACKAGING_FIELDS: [PackagingField; 3] = [
    PackagingField::SaleId,
    PackagingField::ArticleId,
    PackagingField::QuantityPerPiece,
];

fn packaging_field_name(field: PackagingField) -> &'static str {
    match field {
        PackagingField::SaleId => "saleId",
        PackagingField::ArticleId => "articleId",
        PackagingField::QuantityPerPiece => "quantityPerPiece",
    }
}

fn packaging_field_value(
    (sale_id, packaging): &(SaleId, Packaging),
    field: PackagingField,
) -> Value {
    match field {
        PackagingField::SaleId => json!(sale_id.to_string()),
        PackagingField::ArticleId => json!(packaging.article_id.to_string()),
        PackagingField::QuantityPerPiece => journaled_ratio(Some(&packaging.quantity_per_piece)),
    }
}

pub(super) const JOURNALED_PACKAGING: Journaled<(SaleId, Packaging), PackagingField> = Journaled {
    object_kind: SALE_PACKAGING_OBJECT_KIND,
    name_of: packaging_field_name,
    value_of: packaging_field_value,
};

pub(super) type Written<T> = Result<T, Refusal<SaleOutcome>>;

fn refusal(outcome: SaleOutcome, message: String) -> Refusal<SaleOutcome> {
    Refusal { outcome, message }
}

pub(super) fn not_sold(channel_id: ChannelId, product: Product) -> Refusal<SaleOutcome> {
    refusal(SaleOutcome::NotSold, not_sold_message(channel_id, product))
}

/// What selling a product goes through: the write unit, the products read through its stores,
/// and what gives the identifier of the sale.
pub struct SellProductPorts<'a, U, P> {
    pub writes: &'a U,
    pub products: &'a P,
    pub ids: &'a dyn IdGenerator,
}

/// What changing a price or stopping a sale goes through: the write unit.
pub struct SalePorts<'a, U> {
    pub writes: &'a U,
}

/// The product a person sells on a channel, its price including tax, and who sells it, as the
/// change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SellProductRequest {
    pub channel_id: ChannelId,
    pub product: Product,
    pub price: Amount,
    pub actor: Actor,
}

/// Sells a product on a channel at a price including tax, without a VAT rate of its own nor
/// packaging, and records the sale in the change journal with the value of every field, both as
/// one unit. A price of zero or below is refused on the price; then a channel none has, a product
/// none has, a recipe whose yield is a mass or a volume, an article dosed in a mass or a volume
/// and an article that is packaging are refused naming the rule (Q-1102); a product with a price
/// on the channel already is refused as sold there. The channel is read for a change and the
/// product kept from deletion and from any change until the unit ends, so that what Recipes or
/// Purchasing change meanwhile waits and then meets the sale. Nothing is written on a refusal.
/// Gives the sale.
pub async fn sell_product<U, P>(
    ports: SellProductPorts<'_, U, P>,
    request: SellProductRequest,
) -> Result<Written<Sale>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ChannelRepository<Error = U::Error> + SaleRepository<Error = U::Error>,
    P: ProductsToSell<U::Stores, Error = U::Error>,
{
    let SellProductRequest {
        channel_id,
        product,
        price,
        actor,
    } = request;
    let sale = match Sale::at_price(ports.ids.new_id().into(), channel_id, product, price) {
        Ok(sale) => sale,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let products = ports.products;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        Ok(match sell_in_a_unit(stores, products, &sale).await? {
            Ok(()) => {
                let id = sale.id().to_string();
                entries.record(JOURNALED_SALE.created(id, &SaleField::ALL, &sale));
                Outcome::Commit(Ok(sale.clone()))
            }
            Err(refusal) => Outcome::Undo(Err(refusal)),
        })
    };
    ports.writes.run(&actor, work).await
}

/// An article a person gives as packaging of a product as it is sold, with the quantity of it each
/// piece takes, in the unit the article is dosed in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackagingToAdd {
    pub article_id: ArticleId,
    pub quantity_per_piece: Ratio,
}

/// The product a person sells on a channel with all it takes there at once: its price including
/// tax, its VAT rate of its own, none to take the default of the channel, and its packaging, in
/// its order; and who sells it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SellProductWithItsPackagingRequest {
    pub channel_id: ChannelId,
    pub product: Product,
    pub price: Amount,
    pub vat_rate: Option<Ratio>,
    pub packaging: Vec<PackagingToAdd>,
    pub actor: Actor,
}

/// Sells a product on a channel at a price including tax with its VAT rate of its own and its
/// packaging, all in one unit, so that a sale never stands without the rate and the packaging it
/// was given: the sale journaled with the value of every field, its rate included, then each
/// packaging in its order, as `add_packaging` journals one. A price of zero or below, a rate out
/// of its bounds, a packaging at zero or below per piece and an article given twice are refused
/// first, as `Sale::define` refuses them; then what `sell_product` refuses, in its order; then, for
/// each packaging in its order, an article none has (`unknown_article`) and one that is not
/// packaging (`not_packaging`), as `add_packaging` refuses them. Every article is read through
/// the products to sell inside the unit, kept as the product is. Nothing is written on a refusal.
/// Gives the sale.
pub async fn sell_product_with_its_packaging<U, P>(
    ports: SellProductPorts<'_, U, P>,
    request: SellProductWithItsPackagingRequest,
) -> Result<Written<Sale>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ChannelRepository<Error = U::Error> + SaleRepository<Error = U::Error>,
    P: ProductsToSell<U::Stores, Error = U::Error>,
{
    let SellProductWithItsPackagingRequest {
        channel_id,
        product,
        price,
        vat_rate,
        packaging,
        actor,
    } = request;
    let id = ports.ids.new_id().into();
    let packaging = packaging
        .into_iter()
        .map(|given| Packaging {
            id: ports.ids.new_id().into(),
            article_id: given.article_id,
            quantity_per_piece: given.quantity_per_piece,
        })
        .collect();
    let description = SaleDescription {
        id,
        channel_id,
        product,
        price,
        vat_rate,
        packaging,
    };
    let sale = match Sale::define(description) {
        Ok(sale) => sale,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let products = ports.products;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        Ok(match sell_in_a_unit(stores, products, &sale).await? {
            Ok(()) => {
                let id = sale.id().to_string();
                entries.record(JOURNALED_SALE.created(id, &SaleField::ALL, &sale));
                for packaging in sale.packaging() {
                    let (id, added) = (packaging.id.to_string(), (sale.id(), packaging.clone()));
                    entries.record(JOURNALED_PACKAGING.created(id, &PACKAGING_FIELDS, &added));
                }
                Outcome::Commit(Ok(sale.clone()))
            }
            Err(refusal) => Outcome::Undo(Err(refusal)),
        })
    };
    ports.writes.run(&actor, work).await
}

/// Whether each article of the packaging of a sale may pack it, in its order, read through the
/// products to sell inside the unit: an article none has, then one that is not packaging, refused.
async fn may_be_packed<S, P>(
    stores: &mut S,
    products: &P,
    sale: &Sale,
) -> Result<Result<(), Refusal<SaleOutcome>>, P::Error>
where
    P: ProductsToSell<S>,
{
    for packaging in sale.packaging() {
        let article = Product::Article(packaging.article_id);
        let Some(ProductToSell::Article(to_pack)) =
            products.find_product_to_sell(stores, article).await?
        else {
            let message = unknown_product_message(article);
            return Ok(Err(refusal(SaleOutcome::UnknownArticle, message)));
        };
        if let Err(refused) = to_pack.may_pack() {
            return Ok(Err(refused));
        }
    }
    Ok(Ok(()))
}

/// The work of the unit that sells: the channel, then the product, then whether it may be sold,
/// then whether each article of its packaging may pack it, then the sale kept unless the product
/// is sold there already.
pub(super) async fn sell_in_a_unit<S, P>(
    stores: &mut S,
    products: &P,
    sale: &Sale,
) -> Result<Result<(), Refusal<SaleOutcome>>, <S as SaleRepository>::Error>
where
    S: ChannelRepository<Error = <S as SaleRepository>::Error> + SaleRepository,
    P: ProductsToSell<S, Error = <S as SaleRepository>::Error>,
{
    let (channel_id, product) = (sale.channel_id(), sale.product());
    if stores.find_channel_for_change(channel_id).await?.is_none() {
        let message = unknown_channel_message(channel_id);
        return Ok(Err(refusal(SaleOutcome::UnknownChannel, message)));
    }
    let Some(to_sell) = products.find_product_to_sell(stores, product).await? else {
        let message = unknown_product_message(product);
        return Ok(Err(refusal(SaleOutcome::UnknownProduct, message)));
    };
    if let Err(refused) = to_sell.may_be_sold() {
        return Ok(Err(refused));
    }
    if let Err(refused) = may_be_packed(stores, products, sale).await? {
        return Ok(Err(refused));
    }
    Ok(match stores.add_sale(sale).await? {
        SaleAddition::Added => Ok(()),
        SaleAddition::AlreadySold => Err(refusal(
            SaleOutcome::AlreadySold,
            ALREADY_SOLD_MESSAGE.to_string(),
        )),
    })
}

/// The new price of a product on a channel, and who gives it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeSellingPriceRequest {
    pub channel_id: ChannelId,
    pub product: Product,
    pub price: Amount,
    pub actor: Actor,
}

/// Changes the price including tax of a product on a channel, and records in the change journal
/// the price before and after, both as one unit. A price of zero or below is refused on the price,
/// as emptying a price is stopping the sale (`stop_selling`); a product without a price on the
/// channel is refused as not sold there. The same price, however it is written, keeps nothing and
/// records nothing. Gives the sale after.
pub async fn change_selling_price<U>(
    ports: SalePorts<'_, U>,
    request: ChangeSellingPriceRequest,
) -> Result<Written<Sale>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: SaleRepository<Error = U::Error>,
{
    let ChangeSellingPriceRequest {
        channel_id,
        product,
        price,
        actor,
    } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        price_with_its_entry(stores, entries, channel_id, product, price.clone()).await
    };
    ports.writes.run(&actor, work).await
}

/// Changes the price of a product on a channel and records it before and after, as
/// `change_selling_price` does, through the stores of a unit.
pub(super) async fn price_with_its_entry<S>(
    stores: &mut S,
    entries: &mut Entries,
    channel_id: ChannelId,
    product: Product,
    price: Amount,
) -> Result<Outcome<Written<Sale>>, S::Error>
where
    S: SaleRepository,
{
    let Some(before) = stores.find_sale_for_change(channel_id, product).await? else {
        return Ok(Outcome::Undo(Err(not_sold(channel_id, product))));
    };
    let after = match before.priced_at(price) {
        Ok(Some(after)) => after,
        Ok(None) => return Ok(Outcome::Commit(Ok(before))),
        Err(refusal) => return Ok(Outcome::Undo(Err(refusal))),
    };
    if !stores.replace_sale(&after).await? {
        return Ok(Outcome::Undo(Err(not_sold(channel_id, product))));
    }
    let (id, fields) = (after.id().to_string(), [SaleField::Price]);
    entries.record(JOURNALED_SALE.changed(id, &fields, &before, &after));
    Ok(Outcome::Commit(Ok(after)))
}

/// The product a person stops selling on a channel, and who stops it, as the change journal names
/// it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StopSellingRequest {
    pub channel_id: ChannelId,
    pub product: Product,
    pub actor: Actor,
}

/// The sale of the product on the channel as it is now, read outside any unit, so that a request
/// names it before it is asked (CPT-16.3); a product without a price there refused as
/// `stop_selling` refuses it.
pub async fn read_sale_on_channel<R>(
    sales: &R,
    channel_id: ChannelId,
    product: Product,
) -> Result<Result<Sale, Refusal<SaleOutcome>>, R::Error>
where
    R: SaleReading,
{
    let on_the_channel = sales.sales_on_channel(channel_id).await?;
    let sale = on_the_channel
        .into_iter()
        .find(|sale| sale.product() == product);
    Ok(sale.ok_or_else(|| not_sold(channel_id, product)))
}

/// Takes a product off a channel, as emptying its price does (Q-1105), with its VAT rate of its
/// own and its packaging there, and records in the change journal the removal of each packaging,
/// in its order, then of the sale, each with the value every field had, its rate included, all as
/// one unit. A product without a price on the channel is refused as not sold there, and nothing is
/// written. Gives the sale as it was.
pub async fn stop_selling<U>(
    ports: SalePorts<'_, U>,
    request: StopSellingRequest,
) -> Result<Written<Sale>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: SaleRepository<Error = U::Error>,
{
    let StopSellingRequest {
        channel_id,
        product,
        actor,
    } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        stop_with_its_entries(stores, entries, channel_id, product).await
    };
    ports.writes.run(&actor, work).await
}

/// Takes a product off a channel with its packaging there and records each removal, the sale as
/// the lead, as `stop_selling` does, through the stores of a unit.
pub(super) async fn stop_with_its_entries<S>(
    stores: &mut S,
    entries: &mut Entries,
    channel_id: ChannelId,
    product: Product,
) -> Result<Outcome<Written<Sale>>, S::Error>
where
    S: SaleRepository,
{
    let Some(sale) = stores.find_sale_for_change(channel_id, product).await? else {
        return Ok(Outcome::Undo(Err(not_sold(channel_id, product))));
    };
    if !stores.remove_sale(sale.id()).await? {
        return Ok(Outcome::Undo(Err(not_sold(channel_id, product))));
    }
    for packaging in sale.packaging() {
        let (id, removed) = (packaging.id.to_string(), (sale.id(), packaging.clone()));
        entries.record(JOURNALED_PACKAGING.deleted(id, &PACKAGING_FIELDS, &removed));
    }
    let id = sale.id().to_string();
    entries.record_lead(JOURNALED_SALE.deleted(id, &SaleField::ALL, &sale));
    Ok(Outcome::Commit(Ok(sale)))
}

/// A product sold on a channel, as the channel lists it: the product as its context gives it,
/// which tells a recipe from an article, and its sale there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductOnAChannel {
    pub product: ProductToSell,
    pub sale: Sale,
}

/// A channel a product is sold on, as the product lists it: the channel and the sale there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelOfAProduct {
    pub channel: Channel,
    pub sale: Sale,
}

/// What the products of a channel are read through: its sales, and the products they sell.
pub struct ProductsOfChannelPorts<'a, R, P> {
    pub sales: &'a R,
    pub products: &'a P,
}

/// The products sold on a channel, recipes and articles together, each with its sale, in the
/// order of their names in French, a recipe before an article of the same name; none for a
/// channel nothing is sold on, or none has the identifier of.
pub async fn read_products_of_channel<R, P>(
    ports: ProductsOfChannelPorts<'_, R, P>,
    channel_id: ChannelId,
) -> Result<Vec<ProductOnAChannel>, R::Error>
where
    R: SaleReading,
    P: ProductToSellReading<Error = R::Error>,
{
    let sales = ports.sales.sales_on_channel(channel_id).await?;
    let sold: Vec<Product> = sales.iter().map(Sale::product).collect();
    let products = ports.products.products_to_sell(&sold).await?;
    let mut listed: Vec<ProductOnAChannel> = sales
        .into_iter()
        .filter_map(|sale| {
            let product = products
                .iter()
                .find(|product| product.product() == sale.product())?;
            Some(ProductOnAChannel {
                product: product.clone(),
                sale,
            })
        })
        .collect();
    listed.sort_by(|first, second| in_the_order_of_products(&first.product, &second.product));
    Ok(listed)
}

/// The order the products of a channel are listed in: their names in French, a recipe before an
/// article of the same name, then their identifiers.
pub(super) fn in_the_order_of_products(first: &ProductToSell, second: &ProductToSell) -> Ordering {
    let by_name = in_french_order(first.name(), second.name());
    let (first, second) = (first.product(), second.product());
    Ordering::from(by_name)
        .then_with(|| kind_order(first).cmp(&kind_order(second)))
        .then_with(|| first.said_id().cmp(&second.said_id()))
}

fn kind_order(product: Product) -> u8 {
    match product {
        Product::Recipe(_) => 0,
        Product::Article(_) => 1,
    }
}

/// What the channels of a product are read through: the channels, and the sales of the product.
pub struct ChannelsOfProductPorts<'a, C, R> {
    pub channels: &'a C,
    pub sales: &'a R,
}

/// The channels a product is sold on, each with its sale there, in the order the channels were
/// created; none for a product sold nowhere.
pub async fn read_channels_of_product<C, R>(
    ports: ChannelsOfProductPorts<'_, C, R>,
    product: Product,
) -> Result<Vec<ChannelOfAProduct>, C::Error>
where
    C: ChannelReading,
    R: SaleReading<Error = C::Error>,
{
    let mut sales = ports.sales.sales_of_product(product).await?;
    let channels = ports.channels.list_channels().await?;
    Ok(channels
        .into_iter()
        .filter_map(|channel| {
            let at = sales
                .iter()
                .position(|sale| sale.channel_id() == channel.id())?;
            let sale = sales.swap_remove(at);
            Some(ChannelOfAProduct { channel, sale })
        })
        .collect())
}

/// A sale a deletion removed, back on its channel at its price, with its VAT rate of its own and
/// the packaging its deletion removed, each with the entry of its creation, as
/// `sell_product_with_its_packaging` records them. A channel, a product or an article of its
/// packaging gone since, or a product that may no longer be sold or packed so, refuses it
/// (`gone`); a product sold on the channel again since refuses it (`place_taken`).
pub(super) async fn restore_sale<S, P>(
    stores: &mut S,
    entries: &mut Entries,
    products: &P,
    unit: &UnitOfADeletion,
    before: ValuesBefore<'_>,
) -> Result<Result<(), Refusal<UndoOutcome>>, <S as SaleRepository>::Error>
where
    S: ChannelRepository<Error = <S as SaleRepository>::Error> + SaleRepository,
    P: ProductsToSell<S, Error = <S as SaleRepository>::Error>,
{
    let sale = match sale_of(unit, &before) {
        Ok(sale) => sale,
        Err(refusal) => return Ok(Err(refusal)),
    };
    if let Err(refused) = sell_in_a_unit(stores, products, &sale).await? {
        let outcome = match refused.outcome {
            SaleOutcome::AlreadySold => UndoOutcome::PlaceTaken,
            _ => UndoOutcome::Gone,
        };
        return Ok(Err(undo_refused(outcome, refused.message)));
    }
    let id = sale.id().to_string();
    entries.record_lead(JOURNALED_SALE.created(id, &SaleField::ALL, &sale));
    for packaging in sale.packaging() {
        let (id, added) = (packaging.id.to_string(), (sale.id(), packaging.clone()));
        entries.record(JOURNALED_PACKAGING.created(id, &PACKAGING_FIELDS, &added));
    }
    Ok(Ok(()))
}

/// The sale its deletion journaled, with the packaging its unit removed, in its order.
fn sale_of(
    unit: &UnitOfADeletion,
    before: &ValuesBefore<'_>,
) -> Result<Sale, Refusal<UndoOutcome>> {
    let id = before.id()?;
    let product_id = before.uuid("productId")?;
    let product = match before.text("productKind")? {
        "recipe" => Product::Recipe(product_id.into()),
        "article" => Product::Article(product_id.into()),
        _ => {
            return Err(undo_refused(
                UndoOutcome::Unreadable,
                "the kind of the product of a sale is none",
            ));
        }
    };
    let mut packaging = Vec::new();
    for packed in unit.deletions_of(SALE_PACKAGING_OBJECT_KIND) {
        if packed.uuid("saleId")? != id {
            continue;
        }
        packaging.push(Packaging {
            id: packed.id()?.into(),
            article_id: packed.uuid("articleId")?.into(),
            quantity_per_piece: packed.ratio("quantityPerPiece")?,
        });
    }
    Sale::define(SaleDescription {
        id: id.into(),
        channel_id: before.uuid("channelId")?.into(),
        product,
        price: Amount::of_euros(before.ratio("price")?),
        vat_rate: before.optional_ratio("vatRate")?,
        packaging,
    })
    .map_err(|refusal| undo_refused(UndoOutcome::Unreadable, refusal.message))
}
