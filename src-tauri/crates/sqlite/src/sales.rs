//! The sales of Profitability on SQLite, in the tables `sale` and `sale_packaging` (migrations 0027
//! and 0028): a sale names its recipe or its article by a foreign key, exactly one of the two, and
//! keeps its VAT rate of its own beside its price; its packaging is a row each, in the order of
//! their positions. A sale is read with its packaging in one statement, so at one time, and back
//! through the domain: a row the domain refuses is a corrupted one, whose read fails rather than
//! give a value half read. A unit holds the lock of writing from its first statement (`BEGIN
//! IMMEDIATE`), so a read for a change is a plain read.

use comptoir_kernel::{Amount, Ratio, RatioWireForm};
use comptoir_profitability::{
    ArticleId, Channel, ChannelId, Packaging, PackagingAddition, PackagingId, Product, Sale,
    SaleAddition, SaleDescription, SaleId, SaleReading, SaleRepository,
};
use sqlx::{Executor, Sqlite};

use crate::channels::{channels_packed_with, channels_selling, columns_of, setting_of};
use crate::rows::{column_id_of, corrupted, id_of};
use crate::{SqliteReadUnit, SqliteStores, SqliteWriteUnit};

/// The columns of a sale and of one of its packaging: the identifier of the sale, its channel,
/// its recipe and its article, one of them null, its price and its rate of its own in two columns
/// each, then the identifier of the packaging, its article and its quantity per piece, all null
/// for a sale without packaging.
type SaleRow = (
    String,
    String,
    Option<String>,
    Option<String>,
    String,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
);

/// The statement that reads sales, each with its packaging in its order, one row per packaging and
/// one for a sale without, its columns in the order of `SaleRow`, the condition given in between:
/// literals, so that sqlx takes it as a statement written in the code.
macro_rules! select_sales {
    ($condition:literal) => {
        concat!(
            "SELECT sale.id, sale.channel_id, sale.recipe_id, sale.article_id, ",
            "sale.price_numerator, sale.price_denominator, sale.vat_rate_numerator, ",
            "sale.vat_rate_denominator, sale_packaging.id, sale_packaging.article_id, ",
            "sale_packaging.quantity_per_piece_numerator, ",
            "sale_packaging.quantity_per_piece_denominator ",
            "FROM sale LEFT JOIN sale_packaging ON sale_packaging.sale_id = sale.id ",
            $condition,
            " ORDER BY sale.id, sale_packaging.position"
        )
    };
}

/// The sales the rows hold, each with its packaging in the order of the rows, through the domain.
fn sales_of(rows: Vec<SaleRow>) -> Result<Vec<Sale>, sqlx::Error> {
    let mut sales: Vec<(String, SaleDescription)> = Vec::new();
    for row in rows {
        let (id, channel, recipe, article, price_n, price_d, vat_n, vat_d, pack_id, pack_article) = (
            row.0, row.1, row.2, row.3, row.4, row.5, row.6, row.7, row.8, row.9,
        );
        let (pack_n, pack_d) = (row.10, row.11);
        if sales.last().is_none_or(|(kept, _)| *kept != id) {
            let price = [price_n, price_d];
            let description = description_of(&id, channel, recipe, article, price, [vat_n, vat_d])?;
            sales.push((id, description));
        }
        let Some((_, description)) = sales.last_mut() else {
            continue;
        };
        if let Some(packaging) =
            packaging_of(description.id, pack_id, pack_article, pack_n, pack_d)?
        {
            description.packaging.push(packaging);
        }
    }
    sales
        .into_iter()
        .map(|(_, description)| {
            let id = description.id;
            Sale::define(description)
                .map_err(|refusal| corrupted("sale", &id.to_string(), &refusal.message))
        })
        .collect()
}

/// The sale a row holds, without its packaging.
fn description_of(
    id: &str,
    channel: String,
    recipe: Option<String>,
    article: Option<String>,
    [price_numerator, price_denominator]: [String; 2],
    [vat_numerator, vat_denominator]: [Option<String>; 2],
) -> Result<SaleDescription, sqlx::Error> {
    // The identifier first: a failure that names the sale names an identifier the domain takes,
    // never the text of a row kept past the checks.
    let id: SaleId = id_of("sale", id)?.into();
    let said = |why: &str| corrupted("sale", &id.to_string(), why);
    let channel_id: ChannelId = column_id_of("sale", "channel_id", &channel)?.into();
    let product = match (recipe, article) {
        (Some(recipe), None) => Product::Recipe(column_id_of("sale", "recipe_id", &recipe)?.into()),
        (None, Some(article)) => {
            Product::Article(column_id_of("sale", "article_id", &article)?.into())
        }
        _ => return Err(said("it names a recipe and an article, or neither")),
    };
    let price = RatioWireForm {
        numerator: price_numerator,
        denominator: price_denominator,
    }
    .read()
    .map_err(|refusal| said(&format!("its price: {}", refusal.message)))?;
    let vat_rate = setting_of(vat_numerator, vat_denominator, |why| {
        said(&format!("its VAT rate: {why}"))
    })?;
    Ok(SaleDescription {
        id,
        channel_id,
        product,
        price: Amount::of_euros(price),
        vat_rate,
        packaging: Vec::new(),
    })
}

/// The packaging a row holds beside its sale, none when the sale has none.
fn packaging_of(
    sale_id: SaleId,
    id: Option<String>,
    article: Option<String>,
    numerator: Option<String>,
    denominator: Option<String>,
) -> Result<Option<Packaging>, sqlx::Error> {
    let Some(id) = id else {
        return Ok(None);
    };
    let said = |why: &str| corrupted("sale", &sale_id.to_string(), why);
    let id: PackagingId = column_id_of("sale_packaging", "identifier", &id)?.into();
    let article = article.ok_or_else(|| said("a packaging of it has no article"))?;
    let article_id = column_id_of("sale_packaging", "article_id", &article)?.into();
    let quantity = setting_of(numerator, denominator, |why| {
        said(&format!("the quantity per piece of a packaging: {why}"))
    })?
    .ok_or_else(|| said("a packaging of it has no quantity per piece"))?;
    Ok(Some(Packaging {
        id,
        article_id,
        quantity_per_piece: quantity,
    }))
}

/// The column a product is kept in, and its identifier as written.
fn column_of(product: Product) -> (&'static str, String) {
    match product {
        Product::Recipe(id) => ("recipe", id.to_string()),
        Product::Article(id) => ("article", id.to_string()),
    }
}

async fn sales_on<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
    channel_id: ChannelId,
) -> Result<Vec<Sale>, sqlx::Error> {
    let rows: Vec<SaleRow> = sqlx::query_as(select_sales!("WHERE sale.channel_id = ?"))
        .bind(channel_id.to_string())
        .fetch_all(executor)
        .await?;
    sales_of(rows)
}

async fn sales_of_the_product<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
    product: Product,
) -> Result<Vec<Sale>, sqlx::Error> {
    let statement = match column_of(product).0 {
        "recipe" => select_sales!("WHERE sale.recipe_id = ?"),
        _ => select_sales!("WHERE sale.article_id = ?"),
    };
    let rows: Vec<SaleRow> = sqlx::query_as(statement)
        .bind(column_of(product).1)
        .fetch_all(executor)
        .await?;
    sales_of(rows)
}

/// The VAT rates of their own the sales hold, each once, read in one statement: a rate a row holds
/// half or that is no ratio is a corrupted row, which names its sale.
async fn vat_rates_of_the_sales<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
) -> Result<Vec<Ratio>, sqlx::Error> {
    let rows: Vec<(String, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT id, vat_rate_numerator, vat_rate_denominator FROM sale \
         WHERE vat_rate_numerator IS NOT NULL OR vat_rate_denominator IS NOT NULL ORDER BY id",
    )
    .fetch_all(executor)
    .await?;
    let mut rates: Vec<Ratio> = Vec::new();
    for (id, numerator, denominator) in rows {
        let id: SaleId = id_of("sale", &id)?.into();
        let said = |why: &str| corrupted("sale", &id.to_string(), &format!("its VAT rate: {why}"));
        if let Some(rate) = setting_of(numerator, denominator, said)?
            && !rates.contains(&rate)
        {
            rates.push(rate);
        }
    }
    Ok(rates)
}

impl SaleReading for SqliteWriteUnit {
    type Error = sqlx::Error;

    async fn sales_on_channel(&self, channel_id: ChannelId) -> Result<Vec<Sale>, sqlx::Error> {
        sales_on(self.pool(), channel_id).await
    }

    async fn sales_of_product(&self, product: Product) -> Result<Vec<Sale>, sqlx::Error> {
        sales_of_the_product(self.pool(), product).await
    }

    async fn vat_rates_of_their_own(&self) -> Result<Vec<Ratio>, sqlx::Error> {
        vat_rates_of_the_sales(self.pool()).await
    }
}

/// The sales read at each call, outside any unit.
impl SaleReading for SqliteReadUnit {
    type Error = sqlx::Error;

    async fn sales_on_channel(&self, channel_id: ChannelId) -> Result<Vec<Sale>, sqlx::Error> {
        sales_on(self.pool(), channel_id).await
    }

    async fn sales_of_product(&self, product: Product) -> Result<Vec<Sale>, sqlx::Error> {
        sales_of_the_product(self.pool(), product).await
    }

    async fn vat_rates_of_their_own(&self) -> Result<Vec<Ratio>, sqlx::Error> {
        vat_rates_of_the_sales(self.pool()).await
    }
}

/// The write lock of the unit keeps the sales from any other change.
impl SaleRepository for SqliteStores {
    type Error = sqlx::Error;

    async fn find_sale_for_change(
        &mut self,
        channel_id: ChannelId,
        product: Product,
    ) -> Result<Option<Sale>, sqlx::Error> {
        let statement = match column_of(product).0 {
            "recipe" => select_sales!("WHERE sale.channel_id = ? AND sale.recipe_id = ?"),
            _ => select_sales!("WHERE sale.channel_id = ? AND sale.article_id = ?"),
        };
        let rows: Vec<SaleRow> = sqlx::query_as(statement)
            .bind(channel_id.to_string())
            .bind(column_of(product).1)
            .fetch_all(self.connection())
            .await?;
        Ok(sales_of(rows)?.pop())
    }

    async fn find_sale_by_id_for_change(
        &mut self,
        id: SaleId,
    ) -> Result<Option<Sale>, sqlx::Error> {
        let rows: Vec<SaleRow> = sqlx::query_as(select_sales!("WHERE sale.id = ?"))
            .bind(id.to_string())
            .fetch_all(self.connection())
            .await?;
        Ok(sales_of(rows)?.pop())
    }

    async fn sale_of_packaging_for_change(
        &mut self,
        id: PackagingId,
    ) -> Result<Option<SaleId>, sqlx::Error> {
        let row: Option<(String,)> =
            sqlx::query_as("SELECT sale_id FROM sale_packaging WHERE id = ?")
                .bind(id.to_string())
                .fetch_optional(self.connection())
                .await?;
        row.map(|(sale,)| column_id_of("sale_packaging", "sale_id", &sale).map(SaleId::from))
            .transpose()
    }

    async fn channels_selling_for_change(
        &mut self,
        product: Product,
    ) -> Result<Vec<Channel>, sqlx::Error> {
        channels_selling(self.connection(), product).await
    }

    /// Read under the write lock of the unit, with the sales of the channel.
    async fn products_sold_on_for_change(
        &mut self,
        channel_id: ChannelId,
    ) -> Result<Vec<Product>, sqlx::Error> {
        let sales = sales_on(self.connection(), channel_id).await?;
        Ok(sales.iter().map(Sale::product).collect())
    }

    async fn channels_packed_with_for_change(
        &mut self,
        article_id: ArticleId,
    ) -> Result<Vec<Channel>, sqlx::Error> {
        channels_packed_with(self.connection(), article_id).await
    }

    /// A product sold on the channel already is answered as a value, read under the write lock of
    /// the unit, which holds it so until the unit ends; the unique constraints stay the last word,
    /// as an error. The packaging of the sale takes the positions from 1, in its order. An
    /// identifier another sale or packaging has is a failure.
    async fn add_sale(&mut self, sale: &Sale) -> Result<SaleAddition, sqlx::Error> {
        let (recipe, article) = match sale.product() {
            Product::Recipe(id) => (Some(id.to_string()), None),
            Product::Article(id) => (None, Some(id.to_string())),
        };
        let channel = sale.channel_id().to_string();
        let (sold_there,): (bool,) = sqlx::query_as(
            "SELECT EXISTS (SELECT 1 FROM sale WHERE channel_id = ? AND recipe_id IS ? \
             AND article_id IS ?)",
        )
        .bind(&channel)
        .bind(&recipe)
        .bind(&article)
        .fetch_one(self.connection())
        .await?;
        if sold_there {
            return Ok(SaleAddition::AlreadySold);
        }
        let price = RatioWireForm::of(sale.price().euros());
        let (vat_n, vat_d) = columns_of(sale.vat_rate());
        sqlx::query(
            "INSERT INTO sale (id, channel_id, recipe_id, article_id, price_numerator, \
             price_denominator, vat_rate_numerator, vat_rate_denominator) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(sale.id().to_string())
        .bind(&channel)
        .bind(recipe)
        .bind(article)
        .bind(price.numerator)
        .bind(price.denominator)
        .bind(vat_n)
        .bind(vat_d)
        .execute(self.connection())
        .await?;
        for (position, packaging) in (1_i64..).zip(sale.packaging()) {
            let quantity = RatioWireForm::of(&packaging.quantity_per_piece);
            sqlx::query(
                "INSERT INTO sale_packaging (id, sale_id, article_id, position, \
                 quantity_per_piece_numerator, quantity_per_piece_denominator) \
                 VALUES (?, ?, ?, ?, ?, ?)",
            )
            .bind(packaging.id.to_string())
            .bind(sale.id().to_string())
            .bind(packaging.article_id.to_string())
            .bind(position)
            .bind(quantity.numerator)
            .bind(quantity.denominator)
            .execute(self.connection())
            .await?;
        }
        Ok(SaleAddition::Added)
    }

    /// The price and the rate alone: the packaging has its own writes.
    async fn replace_sale(&mut self, sale: &Sale) -> Result<bool, sqlx::Error> {
        let price = RatioWireForm::of(sale.price().euros());
        let (vat_n, vat_d) = columns_of(sale.vat_rate());
        let done = sqlx::query(
            "UPDATE sale SET price_numerator = ?, price_denominator = ?, vat_rate_numerator = ?, \
             vat_rate_denominator = ? WHERE id = ?",
        )
        .bind(price.numerator)
        .bind(price.denominator)
        .bind(vat_n)
        .bind(vat_d)
        .bind(sale.id().to_string())
        .execute(self.connection())
        .await?;
        Ok(done.rows_affected() == 1)
    }

    /// Its packaging first, which the foreign key on the sale asks, then the sale.
    async fn remove_sale(&mut self, id: SaleId) -> Result<bool, sqlx::Error> {
        let id = id.to_string();
        sqlx::query("DELETE FROM sale_packaging WHERE sale_id = ?")
            .bind(&id)
            .execute(self.connection())
            .await?;
        let done = sqlx::query("DELETE FROM sale WHERE id = ?")
            .bind(&id)
            .execute(self.connection())
            .await?;
        Ok(done.rows_affected() == 1)
    }

    /// The packaging takes the position after every one of its sale, which the write lock of the
    /// unit holds free until it ends. An article that packs the sale already is answered by the
    /// unique constraint as a value, the statement doing nothing (`ON CONFLICT (sale_id,
    /// article_id) DO NOTHING`), so the unit goes on. An identifier another packaging has is a
    /// failure.
    async fn add_packaging(
        &mut self,
        sale_id: SaleId,
        packaging: &Packaging,
    ) -> Result<PackagingAddition, sqlx::Error> {
        let sale = sale_id.to_string();
        let (exists,): (bool,) = sqlx::query_as("SELECT EXISTS (SELECT 1 FROM sale WHERE id = ?)")
            .bind(&sale)
            .fetch_one(self.connection())
            .await?;
        if !exists {
            return Ok(PackagingAddition::UnknownSale);
        }
        let quantity = RatioWireForm::of(&packaging.quantity_per_piece);
        let done = sqlx::query(
            "INSERT INTO sale_packaging (id, sale_id, article_id, position, \
             quantity_per_piece_numerator, quantity_per_piece_denominator) \
             VALUES (?, ?, ?, (SELECT coalesce(max(position), 0) + 1 FROM sale_packaging \
             WHERE sale_id = ?), ?, ?) ON CONFLICT (sale_id, article_id) DO NOTHING",
        )
        .bind(packaging.id.to_string())
        .bind(&sale)
        .bind(packaging.article_id.to_string())
        .bind(&sale)
        .bind(quantity.numerator)
        .bind(quantity.denominator)
        .execute(self.connection())
        .await?;
        Ok(if done.rows_affected() == 1 {
            PackagingAddition::Added
        } else {
            PackagingAddition::AlreadyPacking
        })
    }

    /// The quantity alone, of the packaging that has the identifier, the sale and the article.
    async fn replace_packaging(
        &mut self,
        sale_id: SaleId,
        packaging: &Packaging,
    ) -> Result<bool, sqlx::Error> {
        let quantity = RatioWireForm::of(&packaging.quantity_per_piece);
        let done = sqlx::query(
            "UPDATE sale_packaging SET quantity_per_piece_numerator = ?, \
             quantity_per_piece_denominator = ? WHERE id = ? AND sale_id = ? AND article_id = ?",
        )
        .bind(quantity.numerator)
        .bind(quantity.denominator)
        .bind(packaging.id.to_string())
        .bind(sale_id.to_string())
        .bind(packaging.article_id.to_string())
        .execute(self.connection())
        .await?;
        Ok(done.rows_affected() == 1)
    }

    async fn remove_packaging(
        &mut self,
        sale_id: SaleId,
        id: PackagingId,
    ) -> Result<bool, sqlx::Error> {
        let done = sqlx::query("DELETE FROM sale_packaging WHERE id = ? AND sale_id = ?")
            .bind(id.to_string())
            .bind(sale_id.to_string())
            .execute(self.connection())
            .await?;
        Ok(done.rows_affected() == 1)
    }
}
