//! The wire types of the channels and of the sales on them: a channel with its default VAT rate,
//! its flat amount per piece and its target margin rate, and the sale of a product on a channel
//! with its price, its rate of its own and its packaging. What a screen shows is written by the
//! core in French (`10 %`, `0,15 €`, `3,50 €`, `0,5`); what a person types is sent as typed
//! (`10 %`, `0,15 €`, `3,50`), and read by the operation. What the screen Canaux reads beside them,
//! the products to sell and the choices of a product, is in `products_to_sell` (CPT-13.11).

use rmcp::schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use specta::Type;
use uuid::Uuid;

use super::articles::Named;
use super::reading::present;

/// A channel as its settings show it: its name, and each setting written (`10 %`, `0,15 €`,
/// `35 %`) and as its field holds it (`10`, `0,15`, `35`), `null` until it is typed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownChannel {
    pub id: String,
    pub name: String,
    pub default_vat_rate: Option<String>,
    pub default_vat_rate_value: Option<String>,
    pub flat_amount_per_piece: Option<String>,
    pub flat_amount_per_piece_value: Option<String>,
    pub target_margin_rate: Option<String>,
    pub target_margin_rate_value: Option<String>,
}

/// Every channel, in the order they were created, and how many there are as the toolbar of Canaux
/// says it (`4 canaux de vente`, `1 canal de vente`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownChannels {
    pub channels: Vec<ShownChannel>,
    pub count_shown: String,
}

/// What creates a channel: its name as typed. Its settings are typed afterwards.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct ChannelCreation {
    pub name: String,
}

/// What changes a channel, as typed: only the fields given change. A name is changed, never
/// removed; a setting typed blank is emptied. The rates are in percent (`10`, `5,5 %`), the flat
/// amount in euros excluding tax (`0,15`, `0,15 €`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ChannelChange {
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub default_vat_rate: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub flat_amount_per_piece: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub target_margin_rate: Option<String>,
}

/// What a product is: a recipe, or an article resold as it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(crate = "rmcp::schemars")]
pub enum ProductKind {
    Recipe,
    Article,
}

/// A product a refusal names, by its kind, its identifier and its name as it is written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct NamedProduct {
    pub kind: ProductKind,
    pub id: String,
    pub name: String,
}

/// The products a channel sells, as the refusal to delete it names them (CPT-16.20): each once, in
/// the order of their names, by its kind, its identifier and its name, their names joined as
/// French writes a list (`« Flan vanille » et « Limonade 33 cl »`), and what the sheet of the
/// refusal says of them (CPT-16.22): `Ces 5 produits y sont vendus. Retire-les du canal d'abord.`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProductsSold {
    pub products: Vec<NamedProduct>,
    pub products_shown: String,
    pub said: String,
}

impl ProductsSold {
    /// The products as a refusal names them, given each once in the order of their names.
    pub fn of(products: Vec<NamedProduct>) -> Self {
        let names: Vec<&str> = products
            .iter()
            .map(|product| product.name.as_str())
            .collect();
        let said = if products.len() == 1 {
            "Ce produit y est vendu. Retire-le du canal d'abord.".to_string()
        } else {
            let counted = comptoir_kernel::shown_count(
                u64::try_from(products.len()).unwrap_or(u64::MAX),
                "produit",
                "produits",
            );
            format!("Ces {counted} y sont vendus. Retire-les du canal d'abord.")
        };
        Self {
            products_shown: comptoir_kernel::listed_in_french(&names),
            products,
            said,
        }
    }
}

/// A product sold on a channel, by its kind and the identifier of its recipe or its article.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct SoldProduct {
    pub kind: ProductKind,
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub id: Uuid,
}

/// An article given as packaging of a product on a channel, as it is sold or afterwards, and the
/// quantity of it each piece takes, as typed, in the unit the article is dosed in (`1`, `0,5`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TypedPackaging {
    pub article_id: Uuid,
    pub quantity_per_piece: String,
}

/// The packaging chosen for a product on a channel in the pop-up of its row: an article of the
/// type packaging, which then packs it alone, or none, `null`, which takes every packaging off.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct PackagingChosen {
    pub article_id: Option<Uuid>,
}

/// What sells a product on a channel, all kept at once: the product, its price including tax as
/// typed (`3,50`, `3,50 €`), its VAT rate of its own as typed (`10 %`), blank to take the default
/// of the channel, and its packaging, in its order.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SaleCreation {
    pub product: SoldProduct,
    pub price: String,
    pub vat_rate: String,
    pub packaging: Vec<TypedPackaging>,
}

/// What changes the price including tax of a product on a channel: the price as typed.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct SellingPriceChange {
    pub price: String,
}

/// What changes the VAT rate of its own of a product on a channel: the rate as typed, blank to
/// take the default of the channel again.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ProductVatRateChange {
    pub vat_rate: String,
}

/// What changes the quantity per piece of a packaging of a product on a channel, as typed.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct PackagingQuantityChange {
    pub quantity_per_piece: String,
}

/// A packaging of a product on a channel: its article and the quantity of it each piece takes, in
/// the unit the article is dosed in, written as its field holds it (`1`, `0,5`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownPackaging {
    pub id: String,
    pub article_id: String,
    pub quantity_per_piece: String,
}

/// The sale of a product on a channel, as a write answers it: its channel and its product, its
/// price including tax written (`3,50 €`) and as its field holds it (`3,50`), its VAT rate of its
/// own written (`10 %`) and as its field holds it (`10`), `null` when it takes the default of the
/// channel, and its packaging, in its order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownSale {
    pub id: String,
    pub channel_id: String,
    pub product: SoldProduct,
    pub price: String,
    pub price_value: String,
    pub vat_rate: Option<String>,
    pub vat_rate_value: Option<String>,
    pub packaging: Vec<ShownPackaging>,
}

/// The channels a recipe or an article is sold on, or an article packs a product on, as a refusal
/// to delete it or to change what it is names them: each once, in the order of their names, by
/// its identifier and its name as it is written, and their names joined as French writes a list
/// (`« Commande » et « Marché »`), which a page says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ChannelsNamed {
    pub channels: Vec<Named>,
    pub channels_shown: String,
}

impl ChannelsNamed {
    /// The channels as a refusal names them, given each once in the order of their names, by their
    /// identifiers and their names.
    pub fn of<'a>(channels: impl IntoIterator<Item = (String, &'a str)>) -> Self {
        let named: Vec<Named> = channels
            .into_iter()
            .map(|(id, name)| Named {
                id,
                name: name.to_string(),
            })
            .collect();
        let names: Vec<&str> = named.iter().map(|channel| channel.name.as_str()).collect();
        Self {
            channels_shown: comptoir_kernel::listed_in_french(&names),
            channels: named,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{NamedProduct, ProductKind, ProductsSold};

    fn product(name: &str) -> NamedProduct {
        NamedProduct {
            kind: ProductKind::Recipe,
            id: name.to_string(),
            name: name.to_string(),
        }
    }

    /// CPT-16.22: the sheet of a refusal says the product a channel sells in the singular, and
    /// counts them from two.
    #[test]
    fn said_of_one_product_and_of_two() {
        assert_eq!(
            ProductsSold::of(vec![product("Flan exemple")]).said,
            "Ce produit y est vendu. Retire-le du canal d'abord."
        );
        assert_eq!(
            ProductsSold::of(vec![product("Flan exemple"), product("Tarte exemple")]).said,
            "Ces 2 produits y sont vendus. Retire-les du canal d'abord."
        );
    }
}
