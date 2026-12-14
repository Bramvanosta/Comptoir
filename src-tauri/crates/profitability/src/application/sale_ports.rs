use std::future::Future;

use comptoir_kernel::Ratio;

use crate::domain::ArticleId;
use crate::domain::channel::{Channel, ChannelId};
use crate::domain::sale::{Packaging, PackagingId, Product, ProductToSell, Sale, SaleId};

/// What adding a sale gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SaleAddition {
    Added,
    /// `already_sold`: the product has a sale on the channel already.
    AlreadySold,
}

/// What adding a packaging to a sale gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PackagingAddition {
    Added,
    /// `already_packing`: the article packs the sale already.
    AlreadyPacking,
    /// No sale has the identifier, so nothing is journaled for an addition that did not happen.
    UnknownSale,
}

/// The sales as a use case reads them outside any write unit. It offers no write, so that a write
/// made without its entry in the change journal does not compile:
///
/// ```compile_fail
/// # use comptoir_profitability::{Sale, SaleReading};
/// async fn adds(sales: &impl SaleReading, sale: &Sale) {
///     let _ = sales.add_sale(sale).await;
/// }
/// ```
///
/// ```compile_fail
/// # use comptoir_profitability::{SaleId, SaleReading};
/// async fn removes(sales: &impl SaleReading, id: SaleId) {
///     let _ = sales.remove_sale(id).await;
/// }
/// ```
pub trait SaleReading {
    type Error;

    /// The sales of the channel, each with its VAT rate of its own and its packaging, in no order
    /// that is promised; none for a channel no sale is on, or none has the identifier of.
    fn sales_on_channel(
        &self,
        channel_id: ChannelId,
    ) -> impl Future<Output = Result<Vec<Sale>, Self::Error>>;

    /// The sales of the product, one per channel it is sold on, in no order that is promised.
    fn sales_of_product(
        &self,
        product: Product,
    ) -> impl Future<Output = Result<Vec<Sale>, Self::Error>>;

    /// The VAT rates of their own the sales of the venue hold, each once, in no order that is
    /// promised: none when no sale has one (CPT-13.11).
    fn vat_rates_of_their_own(&self) -> impl Future<Output = Result<Vec<Ratio>, Self::Error>>;
}

/// The sales as a use case writes them, a port of the stores of a write unit, where a write is
/// kept with its entry in the change journal. Its methods name the sale, so that one type of
/// stores implements the ports of every object.
pub trait SaleRepository {
    type Error;

    /// The sale of the product on the channel as it is now, with its VAT rate of its own and its
    /// packaging, kept from any other change until the unit ends; none when the product has no
    /// price there. Every write of a sale reads the value before through it, so that it journals
    /// the true value before.
    fn find_sale_for_change(
        &mut self,
        channel_id: ChannelId,
        product: Product,
    ) -> impl Future<Output = Result<Option<Sale>, Self::Error>>;

    /// The sale that has the identifier, as `find_sale_for_change` reads it; none when no sale has
    /// it.
    fn find_sale_by_id_for_change(
        &mut self,
        id: SaleId,
    ) -> impl Future<Output = Result<Option<Sale>, Self::Error>>;

    /// The sale that has the packaging, kept from any other change until the unit ends; none when
    /// no packaging has the identifier.
    fn sale_of_packaging_for_change(
        &mut self,
        id: PackagingId,
    ) -> impl Future<Output = Result<Option<SaleId>, Self::Error>>;

    /// The channels the product has a price on, as they are now, kept from any other change until
    /// the unit ends, each once, in no order that is promised: none when it is sold nowhere.
    /// Recipes and Purchasing ask it, through the app crate, before they delete the product or
    /// change what it is (CPT-13.9), so that a sale made meanwhile is either met here or meets the
    /// product as that unit leaves it.
    fn channels_selling_for_change(
        &mut self,
        product: Product,
    ) -> impl Future<Output = Result<Vec<Channel>, Self::Error>>;

    /// The products that have a price on the channel, as they are now, kept from any other change
    /// until the unit ends, each once, in no order that is promised: none when it sells nothing,
    /// or none has the identifier. What the deletion of a channel that sells names (CPT-16.20).
    fn products_sold_on_for_change(
        &mut self,
        channel_id: ChannelId,
    ) -> impl Future<Output = Result<Vec<Product>, Self::Error>>;

    /// The channels the article packs a product on, as they are now, kept from any other change
    /// until the unit ends, each once, in no order that is promised: none when it packs nothing.
    /// Purchasing asks it, through the app crate, before it deletes the article or changes its
    /// type or its unit (CPT-13.9).
    fn channels_packed_with_for_change(
        &mut self,
        article_id: ArticleId,
    ) -> impl Future<Output = Result<Vec<Channel>, Self::Error>>;

    /// Keeps the sale with its VAT rate and its packaging, unless the product has a sale on the
    /// channel already: the stores hold that a product is sold once per channel, and answer it as
    /// a value. An identifier another sale has already is a fault, an error of the stores.
    fn add_sale(&mut self, sale: &Sale) -> impl Future<Output = Result<SaleAddition, Self::Error>>;

    /// Keeps the price and the VAT rate of the sale, never its packaging, in the place of those of
    /// the one that has its identifier, and says whether it did: `false` when none has it, so that nothing is journaled
    /// for a change that did not happen.
    fn replace_sale(&mut self, sale: &Sale) -> impl Future<Output = Result<bool, Self::Error>>;

    /// Removes the sale with its packaging, and says whether it did: `false` when none has the
    /// identifier.
    fn remove_sale(&mut self, id: SaleId) -> impl Future<Output = Result<bool, Self::Error>>;

    /// Keeps the packaging on the sale that has the identifier, after those it has, unless the
    /// article packs that sale already: the stores hold that an article packs a sale once, and
    /// answer it as a value. An identifier another packaging has already is a fault, an error of
    /// the stores.
    fn add_packaging(
        &mut self,
        sale_id: SaleId,
        packaging: &Packaging,
    ) -> impl Future<Output = Result<PackagingAddition, Self::Error>>;

    /// Keeps the quantity per piece of the packaging in the place of that of the one that has its
    /// identifier on the sale, and says whether it did: `false` when none has it.
    fn replace_packaging(
        &mut self,
        sale_id: SaleId,
        packaging: &Packaging,
    ) -> impl Future<Output = Result<bool, Self::Error>>;

    /// Removes the packaging that has the identifier from the sale, and says whether it did:
    /// `false` when none has it.
    fn remove_packaging(
        &mut self,
        sale_id: SaleId,
        id: PackagingId,
    ) -> impl Future<Output = Result<bool, Self::Error>>;
}

/// The products as a sale reads them inside a write unit, through the stores `S` of the unit: a
/// recipe from Recipes, an article from Purchasing, an article given as packaging too. A port beside the stores, not one of them:
/// Profitability names no other context, and the app crate composes it from Recipes and
/// Purchasing (CPT-13.9).
pub trait ProductsToSell<S> {
    type Error;

    /// The product as it is now, kept from deletion and from any change until the unit ends, so
    /// that a sale never lacks its product nor holds one that may no longer be sold; none when no
    /// recipe or no article has the identifier.
    fn find_product_to_sell(
        &self,
        stores: &mut S,
        product: Product,
    ) -> impl Future<Output = Result<Option<ProductToSell>, Self::Error>>;
}

/// The products as the sales are listed with them, and the articles of their packaging as their
/// costs read them, read outside any write unit. The app crate
/// composes it from Recipes and Purchasing (CPT-13.9).
pub trait ProductToSellReading {
    type Error;

    /// The products named, each once, in no order that is promised, all in one read so that an
    /// adapter reads them as they are at one time. It fails when a product named is not found: a
    /// product sold is never deleted, so only a store kept corrupted meets it.
    fn products_to_sell(
        &self,
        products: &[Product],
    ) -> impl Future<Output = Result<Vec<ProductToSell>, Self::Error>>;
}
