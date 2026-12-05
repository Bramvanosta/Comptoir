use comptoir_kernel::{Amount, Dimension, Ratio, Refusal, Sign, Unit};

use super::channel::ChannelId;
use super::{ArticleId, RecipeId};

identifier!(
    /// The identifier of the sale of a product on a channel, made by the core (UUID v7).
    SaleId
);

identifier!(
    /// The identifier of a packaging of a product on a channel, made by the core (UUID v7).
    PackagingId
);

/// The rates of a product are in percent and below this one, as those of a channel.
const WHOLE_PERCENT: i32 = 100;

/// What is sold: a recipe, or an article resold as it is (Q-313), by its identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Product {
    Recipe(RecipeId),
    Article(ArticleId),
}

impl Product {
    /// The word of the kind of product, as the change journal and the interface write it.
    pub fn kind_word(self) -> &'static str {
        match self {
            Self::Recipe(_) => "recipe",
            Self::Article(_) => "article",
        }
    }

    /// The identifier of the recipe or of the article, as it is written.
    pub fn said_id(self) -> String {
        match self {
            Self::Recipe(id) => id.to_string(),
            Self::Article(id) => id.to_string(),
        }
    }
}

/// The type of an article as Profitability reads it, in its own words: what it is bought for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArticleTypeToSell {
    Ingredient,
    Packaging,
    ResoldAsItIs,
}

/// What Profitability reads of a recipe to sell it, as Recipes gives it: its name and the unit of
/// its yield.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeToSell {
    pub id: RecipeId,
    pub name: String,
    pub yield_unit: Unit,
}

/// What Profitability reads of an article to sell it, as Purchasing gives it: its name, its type
/// and the unit it is dosed in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticleToSell {
    pub id: ArticleId,
    pub name: String,
    pub article_type: ArticleTypeToSell,
    pub unit: Unit,
}

/// A product as Profitability reads it from the context that keeps it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProductToSell {
    Recipe(RecipeToSell),
    Article(ArticleToSell),
}

impl ProductToSell {
    pub fn product(&self) -> Product {
        match self {
            Self::Recipe(recipe) => Product::Recipe(recipe.id),
            Self::Article(article) => Product::Article(article.id),
        }
    }

    /// The name a person knows the product by.
    pub fn name(&self) -> &str {
        match self {
            Self::Recipe(recipe) => &recipe.name,
            Self::Article(article) => &article.name,
        }
    }

    /// Whether the product may be sold on a channel in M2, or the refusal naming the rule it
    /// breaks (Q-1102): only what counts in pieces is sold, a recipe whose yield is a number of
    /// pieces or an article dosed in pieces, and packaging belongs to the costs of a channel, not
    /// to what it sells.
    pub fn may_be_sold(&self) -> Result<(), Refusal<SaleOutcome>> {
        match self {
            Self::Recipe(recipe) if recipe.yield_unit.dimension() != Dimension::Piece => refused(
                SaleOutcome::NotCountedInPieces,
                &format!(
                    "the recipe \"{}\" cannot be sold on a channel: {YIELD_IN_PIECES_MESSAGE}",
                    recipe.name
                ),
            ),
            Self::Article(article) if article.article_type == ArticleTypeToSell::Packaging => {
                refused(
                    SaleOutcome::ArticleIsPackaging,
                    &format!(
                        "the article \"{}\" cannot be sold on a channel: {PACKAGING_MESSAGE}",
                        article.name
                    ),
                )
            }
            Self::Article(article) if article.unit.dimension() != Dimension::Piece => refused(
                SaleOutcome::NotCountedInPieces,
                &format!(
                    "the article \"{}\" cannot be sold on a channel: {DOSED_IN_PIECES_MESSAGE}",
                    article.name
                ),
            ),
            Self::Recipe(_) | Self::Article(_) => Ok(()),
        }
    }
}

/// The fields of a sale, which a refusal and the change journal are about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SaleField {
    ChannelId,
    ProductKind,
    ProductId,
    Price,
    VatRate,
}

impl SaleField {
    /// Every field, in the order the change journal lists them.
    pub const ALL: [Self; 5] = [
        Self::ChannelId,
        Self::ProductKind,
        Self::ProductId,
        Self::Price,
        Self::VatRate,
    ];
}

/// Why a sale is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SaleOutcome {
    /// `invalid_price`: the price including tax is zero or below.
    InvalidPrice,
    /// `invalid_vat_rate`: the VAT rate of the product is below zero, or 100 % or more.
    InvalidVatRate,
    /// `invalid_packaging_quantity`: a packaging is used at zero or below per piece.
    InvalidPackagingQuantity,
    /// `not_counted_in_pieces`: a recipe whose yield is a mass or a volume, or an article dosed in
    /// a mass or a volume, is not sold in M2 (Q-1102).
    NotCountedInPieces,
    /// `article_is_packaging`: packaging is a cost of a channel, never what it sells.
    ArticleIsPackaging,
    /// `already_sold`: the product has a price on the channel already.
    AlreadySold,
    /// `not_sold`: the product has no price on the channel.
    NotSold,
    /// `unknown_channel`: no channel has the identifier.
    UnknownChannel,
    /// `unknown_product`: no recipe or no article has the identifier.
    UnknownProduct,
    /// `no_venue`: the station has no venue yet, so whether VAT applies is not known.
    NoVenue,
}

impl SaleOutcome {
    /// The field the refusal is about, when it is about one.
    pub fn field(self) -> Option<SaleField> {
        match self {
            Self::InvalidPrice => Some(SaleField::Price),
            Self::InvalidVatRate => Some(SaleField::VatRate),
            Self::InvalidPackagingQuantity
            | Self::NotCountedInPieces
            | Self::ArticleIsPackaging
            | Self::AlreadySold
            | Self::NotSold
            | Self::UnknownChannel
            | Self::UnknownProduct
            | Self::NoVenue => None,
        }
    }
}

/// The message of a price including tax of zero or below.
pub const PRICE_MESSAGE: &str =
    "the price of a product on a channel is above zero, including tax, such as 6,90 €";

/// The message of a VAT rate of a product below zero, or of 100 % or more.
pub const PRODUCT_VAT_RATE_MESSAGE: &str =
    "the VAT rate of a product on a channel is 0 % or more and below 100 %, such as 10 %";

/// The message of a packaging used at zero or below per piece.
pub const PACKAGING_QUANTITY_MESSAGE: &str =
    "a packaging is used at a quantity above zero per piece sold, such as 1";

/// The rule a recipe whose yield is a mass or a volume breaks (Q-1102).
pub const YIELD_IN_PIECES_MESSAGE: &str =
    "only a recipe whose yield is a number of pieces is sold, never a mass or a volume";

/// The rule an article dosed in a mass or a volume breaks (Q-1102).
pub const DOSED_IN_PIECES_MESSAGE: &str =
    "only an article dosed in pieces is sold, never one dosed in a mass or a volume";

/// The rule packaging breaks: it is a cost of a channel, never what it sells.
pub const PACKAGING_MESSAGE: &str = "packaging is a cost of a channel, never a product sold on it";

/// The message of a product sold on the channel already.
pub const ALREADY_SOLD_MESSAGE: &str =
    "the product has a price on the channel already: its price is changed, not given again";

pub fn not_sold_message(channel_id: ChannelId, product: Product) -> String {
    format!(
        "the {} {} has no price on the channel {channel_id}",
        product.kind_word(),
        product.said_id()
    )
}

pub fn unknown_product_message(product: Product) -> String {
    format!(
        "no {} has the identifier {}",
        product.kind_word(),
        product.said_id()
    )
}

fn refused<T>(outcome: SaleOutcome, message: &str) -> Result<T, Refusal<SaleOutcome>> {
    Err(Refusal {
        outcome,
        message: message.to_string(),
    })
}

/// A packaging of a product on a channel: an article of the type packaging and the quantity of it
/// each piece sold takes (Q-310). Its use cases are CPT-13.4's; a sale holds its packaging so that
/// a product taken off a channel leaves none behind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Packaging {
    pub id: PackagingId,
    pub article_id: ArticleId,
    pub quantity_per_piece: Ratio,
}

/// What a sale is defined with, as it is kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaleDescription {
    pub id: SaleId,
    pub channel_id: ChannelId,
    pub product: Product,
    /// The price of a piece including tax, above zero (Q-311).
    pub price: Amount,
    /// The VAT rate of the product of its own on the channel, in percent, 0 or more and below
    /// 100; none when it takes the default of the channel (Q-1005).
    pub vat_rate: Option<Ratio>,
    /// The packaging each piece sold takes on the channel, in the order it was added.
    pub packaging: Vec<Packaging>,
}

/// The sale of a product on a channel: the product is sold there because it has a price there
/// (Q-1105), a price of a piece including tax (Q-311), with its own VAT rate when it has one and
/// the packaging each piece takes there. A product has one sale per channel at most. Never
/// changed: a change gives another sale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sale {
    id: SaleId,
    channel_id: ChannelId,
    product: Product,
    price: Amount,
    vat_rate: Option<Ratio>,
    packaging: Vec<Packaging>,
}

impl Sale {
    /// The sale a description defines, or the refusal of a price of zero or below, then of a VAT
    /// rate out of its bounds, then of a packaging used at zero or below. What the product is,
    /// and whether it may be sold, is the product's to say (`ProductToSell::may_be_sold`).
    pub fn define(description: SaleDescription) -> Result<Self, Refusal<SaleOutcome>> {
        let SaleDescription {
            id,
            channel_id,
            product,
            price,
            vat_rate,
            packaging,
        } = description;
        let price = price_of(price)?;
        if let Some(rate) = &vat_rate
            && !is_a_rate(rate)
        {
            return refused(SaleOutcome::InvalidVatRate, PRODUCT_VAT_RATE_MESSAGE);
        }
        if packaging
            .iter()
            .any(|used| used.quantity_per_piece.sign() != Sign::Positive)
        {
            return refused(
                SaleOutcome::InvalidPackagingQuantity,
                PACKAGING_QUANTITY_MESSAGE,
            );
        }
        Ok(Self {
            id,
            channel_id,
            product,
            price,
            vat_rate,
            packaging,
        })
    }

    /// The sale a person makes by giving a product a price on a channel: without a VAT rate of its
    /// own nor packaging, which are given afterwards.
    pub fn at_price(
        id: SaleId,
        channel_id: ChannelId,
        product: Product,
        price: Amount,
    ) -> Result<Self, Refusal<SaleOutcome>> {
        Self::define(SaleDescription {
            id,
            channel_id,
            product,
            price,
            vat_rate: None,
            packaging: Vec::new(),
        })
    }

    pub fn id(&self) -> SaleId {
        self.id
    }

    pub fn channel_id(&self) -> ChannelId {
        self.channel_id
    }

    pub fn product(&self) -> Product {
        self.product
    }

    /// The price of a piece including tax, as it was typed.
    pub fn price(&self) -> &Amount {
        &self.price
    }

    /// The VAT rate of the product of its own on the channel, in percent, as it was typed.
    pub fn vat_rate(&self) -> Option<&Ratio> {
        self.vat_rate.as_ref()
    }

    /// The packaging each piece takes on the channel, in the order it was added.
    pub fn packaging(&self) -> &[Packaging] {
        &self.packaging
    }

    /// This sale at another price, or the refusal of a price of zero or below; none when the
    /// price is the one it has, however it is written.
    pub fn priced_at(&self, price: Amount) -> Result<Option<Self>, Refusal<SaleOutcome>> {
        let price = price_of(price)?;
        if price == self.price {
            return Ok(None);
        }
        Ok(Some(Self {
            price,
            ..self.clone()
        }))
    }

    /// This sale with a VAT rate of its own, or with none to take the default of the channel
    /// again (Q-1005), or the refusal of a rate out of its bounds; none when the rate is the one it
    /// has, however it is written.
    pub fn with_vat_rate(
        &self,
        vat_rate: Option<Ratio>,
    ) -> Result<Option<Self>, Refusal<SaleOutcome>> {
        if let Some(rate) = &vat_rate
            && !is_a_rate(rate)
        {
            return refused(SaleOutcome::InvalidVatRate, PRODUCT_VAT_RATE_MESSAGE);
        }
        if vat_rate == self.vat_rate {
            return Ok(None);
        }
        Ok(Some(Self {
            vat_rate,
            ..self.clone()
        }))
    }
}

fn price_of(price: Amount) -> Result<Amount, Refusal<SaleOutcome>> {
    if price.sign() == Sign::Positive {
        Ok(price)
    } else {
        refused(SaleOutcome::InvalidPrice, PRICE_MESSAGE)
    }
}

/// Whether a rate in percent is 0 or more and below 100.
fn is_a_rate(rate: &Ratio) -> bool {
    rate.sign() != Sign::Negative && rate.compare(&Ratio::of(WHOLE_PERCENT, 1)) == Sign::Negative
}
