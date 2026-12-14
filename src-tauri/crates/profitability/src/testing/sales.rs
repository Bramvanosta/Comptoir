//! The builder of a sale, the sales kept in memory beside the channels, and the products to sell
//! as Recipes and Purchasing would give them, inside a unit and outside any.

use comptoir_journal::testing::{InMemoryFailure, InMemoryWriteUnit};
use comptoir_kernel::{Amount, Ratio};
use uuid::Uuid;

use super::a_channel_id;
use super::channels::InMemoryChannels;
use crate::{
    ArticleId, ArticleToCost, ArticlesToCost, Channel, ChannelId, Packaging, PackagingAddition,
    PackagingId, Product, ProductToSell, ProductToSellReading, ProductsToSell, Sale, SaleAddition,
    SaleDescription, SaleId, SaleReading, SaleRepository,
};

/// The identifier of an example sale: `0x…5a00` plus `number`.
pub fn a_sale_id(number: u16) -> SaleId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_5a00 + u128::from(number)).into()
}

/// The identifier of an example packaging of a product on a channel: `0x…ba00` plus `number`.
pub fn a_packaging_id(number: u16) -> PackagingId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_ba00 + u128::from(number)).into()
}

/// An example sale, valid as it is: the recipe `0x…0e01` on the channel `a_channel_id(1)` at
/// 1,00 €, without a VAT rate of its own nor packaging, under the identifier `a_sale_id(1)`.
/// `a_sale().of(product).on(channel).at(price).build()` gives it its own fields.
pub fn a_sale() -> SaleBuilder {
    SaleBuilder {
        description: SaleDescription {
            id: a_sale_id(1),
            channel_id: a_channel_id(1),
            product: Product::Recipe(
                Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0e01).into(),
            ),
            price: Amount::of_cents(100),
            vat_rate: None,
            packaging: Vec::new(),
        },
    }
}

pub struct SaleBuilder {
    description: SaleDescription,
}

impl SaleBuilder {
    pub fn with_id(mut self, id: SaleId) -> Self {
        self.description.id = id;
        self
    }

    pub fn of(mut self, product: Product) -> Self {
        self.description.product = product;
        self
    }

    pub fn on(mut self, channel_id: ChannelId) -> Self {
        self.description.channel_id = channel_id;
        self
    }

    /// The price including tax.
    pub fn at(mut self, price: Amount) -> Self {
        self.description.price = price;
        self
    }

    /// The VAT rate of its own, in percent.
    pub fn with_vat_rate(mut self, rate: Ratio) -> Self {
        self.description.vat_rate = Some(rate);
        self
    }

    /// A packaging of the article, at this quantity per piece, after those given before.
    pub fn packed_in(
        mut self,
        id: PackagingId,
        article_id: ArticleId,
        quantity_per_piece: Ratio,
    ) -> Self {
        self.description.packaging.push(Packaging {
            id,
            article_id,
            quantity_per_piece,
        });
        self
    }

    /// The sale, or a panic: a builder builds no sale the domain refuses.
    pub fn build(self) -> Sale {
        Sale::define(self.description).unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }
}

impl InMemoryChannels {
    fn sale_position(&self, id: SaleId) -> Option<usize> {
        self.sales.iter().position(|sale| sale.id() == id)
    }

    /// The channels a sale kept is on, each once, the last created first, so that no order is
    /// read as promised.
    fn channels_of_sales_where(&self, kept: impl Fn(&Sale) -> bool) -> Vec<Channel> {
        let mut channels = self.every_channel();
        channels.reverse();
        channels.retain(|channel| {
            self.sales
                .iter()
                .any(|sale| sale.channel_id() == channel.id() && kept(sale))
        });
        channels
    }

    pub(super) fn sales_where(&self, kept: impl Fn(&Sale) -> bool) -> Vec<Sale> {
        // The last made first, so that no order is read as promised.
        self.sales
            .iter()
            .rev()
            .filter(|sale| kept(sale))
            .cloned()
            .collect()
    }
}

impl SaleRepository for InMemoryChannels {
    type Error = InMemoryFailure;

    async fn find_sale_for_change(
        &mut self,
        channel_id: ChannelId,
        product: Product,
    ) -> Result<Option<Sale>, InMemoryFailure> {
        Ok(self
            .sales
            .iter()
            .find(|sale| sale.channel_id() == channel_id && sale.product() == product)
            .cloned())
    }

    async fn find_sale_by_id_for_change(
        &mut self,
        id: SaleId,
    ) -> Result<Option<Sale>, InMemoryFailure> {
        Ok(self.sales.iter().find(|sale| sale.id() == id).cloned())
    }

    async fn sale_of_packaging_for_change(
        &mut self,
        id: PackagingId,
    ) -> Result<Option<SaleId>, InMemoryFailure> {
        let holding = self
            .sales
            .iter()
            .find(|sale| sale.packaging().iter().any(|packaging| packaging.id == id));
        Ok(holding.map(Sale::id))
    }

    async fn channels_selling_for_change(
        &mut self,
        product: Product,
    ) -> Result<Vec<Channel>, InMemoryFailure> {
        Ok(self.channels_of_sales_where(|sale| sale.product() == product))
    }

    async fn products_sold_on_for_change(
        &mut self,
        channel_id: ChannelId,
    ) -> Result<Vec<Product>, InMemoryFailure> {
        let sales = self.sales_where(|sale| sale.channel_id() == channel_id);
        Ok(sales.iter().map(Sale::product).collect())
    }

    async fn channels_packed_with_for_change(
        &mut self,
        article_id: ArticleId,
    ) -> Result<Vec<Channel>, InMemoryFailure> {
        Ok(self.channels_of_sales_where(|sale| {
            sale.packaging()
                .iter()
                .any(|packaging| packaging.article_id == article_id)
        }))
    }

    async fn add_sale(&mut self, sale: &Sale) -> Result<SaleAddition, InMemoryFailure> {
        if self.sale_position(sale.id()).is_some() {
            return Err(InMemoryFailure(format!(
                "a sale has the identifier {} already",
                sale.id()
            )));
        }
        let sold_there = self
            .sales
            .iter()
            .any(|kept| kept.channel_id() == sale.channel_id() && kept.product() == sale.product());
        if sold_there {
            return Ok(SaleAddition::AlreadySold);
        }
        self.sales.push(sale.clone());
        Ok(SaleAddition::Added)
    }

    async fn replace_sale(&mut self, sale: &Sale) -> Result<bool, InMemoryFailure> {
        let Some(position) = self.sale_position(sale.id()) else {
            return Ok(false);
        };
        let kept = &self.sales[position];
        // Its price and its rate, never its packaging, which has writes of its own.
        let replaced = Sale::define(SaleDescription {
            id: kept.id(),
            channel_id: kept.channel_id(),
            product: kept.product(),
            price: sale.price().clone(),
            vat_rate: sale.vat_rate().cloned(),
            packaging: kept.packaging().to_vec(),
        });
        self.sales[position] = replaced.map_err(|refusal| InMemoryFailure(refusal.message))?;
        Ok(true)
    }

    async fn remove_sale(&mut self, id: SaleId) -> Result<bool, InMemoryFailure> {
        let Some(position) = self.sale_position(id) else {
            return Ok(false);
        };
        self.sales.remove(position);
        Ok(true)
    }

    async fn add_packaging(
        &mut self,
        sale_id: SaleId,
        packaging: &Packaging,
    ) -> Result<PackagingAddition, InMemoryFailure> {
        let packed_already = self
            .sales
            .iter()
            .flat_map(Sale::packaging)
            .any(|kept| kept.id == packaging.id);
        if packed_already {
            return Err(InMemoryFailure(format!(
                "a packaging has the identifier {} already",
                packaging.id
            )));
        }
        let Some(position) = self.sale_position(sale_id) else {
            return Ok(PackagingAddition::UnknownSale);
        };
        let sale = &self.sales[position];
        if sale.packaging_of(packaging.article_id).is_some() {
            return Ok(PackagingAddition::AlreadyPacking);
        }
        let packed = sale.packed_in(packaging.clone());
        self.sales[position] = packed.map_err(|refusal| InMemoryFailure(refusal.message))?;
        Ok(PackagingAddition::Added)
    }

    async fn replace_packaging(
        &mut self,
        sale_id: SaleId,
        packaging: &Packaging,
    ) -> Result<bool, InMemoryFailure> {
        let Some(position) = self.sale_position(sale_id) else {
            return Ok(false);
        };
        let sale = &self.sales[position];
        let Some(kept) = sale.packaging_of(packaging.article_id) else {
            return Ok(false);
        };
        if kept.id != packaging.id {
            return Ok(false);
        }
        let quantity = packaging.quantity_per_piece.clone();
        match sale.with_packaging_quantity(packaging.article_id, quantity) {
            Ok(Some((replaced, _, _))) => self.sales[position] = replaced,
            Ok(None) => {}
            Err(refusal) => return Err(InMemoryFailure(refusal.message)),
        }
        Ok(true)
    }

    async fn remove_packaging(
        &mut self,
        sale_id: SaleId,
        id: PackagingId,
    ) -> Result<bool, InMemoryFailure> {
        let Some(position) = self.sale_position(sale_id) else {
            return Ok(false);
        };
        let sale = &self.sales[position];
        let Some(kept) = sale.packaging().iter().find(|kept| kept.id == id) else {
            return Ok(false);
        };
        let removed = sale.without_packaging(kept.article_id);
        self.sales[position] = removed
            .map(|(sale, _)| sale)
            .map_err(|refusal| InMemoryFailure(refusal.message))?;
        Ok(true)
    }
}

/// The sales as the units committed them, read outside any unit.
impl SaleReading for InMemoryWriteUnit<InMemoryChannels> {
    type Error = InMemoryFailure;

    async fn sales_on_channel(&self, channel_id: ChannelId) -> Result<Vec<Sale>, InMemoryFailure> {
        Ok(self
            .stores()
            .sales_where(|sale| sale.channel_id() == channel_id))
    }

    async fn sales_of_product(&self, product: Product) -> Result<Vec<Sale>, InMemoryFailure> {
        Ok(self.stores().sales_where(|sale| sale.product() == product))
    }

    async fn vat_rates_of_their_own(&self) -> Result<Vec<Ratio>, InMemoryFailure> {
        let mut rates: Vec<Ratio> = Vec::new();
        for sale in self.stores().sales_where(|_| true) {
            if let Some(rate) = sale.vat_rate()
                && !rates.contains(rate)
            {
                rates.push(rate.clone());
            }
        }
        Ok(rates)
    }
}

/// The products to sell as Recipes and Purchasing would give them, inside a unit and outside any,
/// and the articles to cost with their unit prices of one day, as a test tells them. It reads
/// nothing of the stores it is given, where the app crate's reads the recipes and the articles.
/// Keeping a product again under its identifier is how a test changes it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InMemoryProductsToSell {
    products: Vec<ProductToSell>,
    prices: Vec<ArticleToCost>,
}

impl InMemoryProductsToSell {
    /// These products, and this one too, in the place of the one that had its identifier.
    pub fn holding(mut self, product: ProductToSell) -> Self {
        self.products
            .retain(|kept| kept.product() != product.product());
        self.products.push(product);
        self
    }

    /// These products, and this article to cost too, in the place of the one that had its
    /// identifier.
    pub fn priced(mut self, article: ArticleToCost) -> Self {
        self.prices.retain(|kept| kept.id != article.id);
        self.prices.push(article);
        self
    }

    fn find(&self, product: Product) -> Option<&ProductToSell> {
        self.products.iter().find(|kept| kept.product() == product)
    }
}

/// In memory the units run one after the other: nothing changes a product meanwhile.
impl<S> ProductsToSell<S> for InMemoryProductsToSell {
    type Error = InMemoryFailure;

    async fn find_product_to_sell(
        &self,
        _: &mut S,
        product: Product,
    ) -> Result<Option<ProductToSell>, InMemoryFailure> {
        Ok(self.find(product).cloned())
    }
}

impl ProductToSellReading for InMemoryProductsToSell {
    type Error = InMemoryFailure;

    /// Fails on a product it does not hold, as the port promises.
    async fn products_to_sell(
        &self,
        products: &[Product],
    ) -> Result<Vec<ProductToSell>, InMemoryFailure> {
        let mut found: Vec<ProductToSell> = Vec::new();
        for &product in products {
            let Some(kept) = self.find(product) else {
                return Err(InMemoryFailure(format!(
                    "no product to sell has the identifier {}",
                    product.said_id()
                )));
            };
            if !found.contains(kept) {
                found.push(kept.clone());
            }
        }
        Ok(found)
    }
}

impl ArticlesToCost for InMemoryProductsToSell {
    type Error = InMemoryFailure;

    async fn every_article_to_cost(&self) -> Result<Vec<ArticleToCost>, InMemoryFailure> {
        Ok(self.prices.clone())
    }
}
