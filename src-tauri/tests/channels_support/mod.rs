//! What the tests of the operations of the channels and of the sales share, in memory and on
//! SQLite: the flows of CPT-13.8 run through the operations as the commands run them, each value
//! sent as a person types it, and the answers they give. The products of an example tea room: a
//! lemonade resold as it is, a cup and a straw of the type packaging, and a flour dosed in grams,
//! all articles, and a cream by the kilogram, a recipe.

use comptoir_kernel::Unit;
use comptoir_lib::commands::{
    add_packaging_inner, change_channel_inner, change_packaging_quantity_inner,
    change_product_vat_rate_inner, change_selling_price_inner, create_channel_inner,
    list_channels_inner, read_channel_inner, remove_packaging_inner, sell_product_inner,
    stop_selling_inner,
};
use comptoir_lib::contract::ErrorDto;
use comptoir_lib::venue::{VenueSettingsPorts, VenueSettingsUnit};
use comptoir_profitability::testing::InMemoryProductsToSell;
use comptoir_profitability::{
    ArticleToSell, ArticleTypeToSell, ProductToSell, ProductsToSell, RecipeToSell,
};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::support::{arguments, id_of, json_of};

/// What separates a number from its unit or its sign, a space that never breaks.
pub const NBSP: &str = "\u{A0}";

pub fn as_json<T: serde::Serialize>(answer: Result<T, ErrorDto>) -> Result<Value, Value> {
    answer.map(json_of).map_err(json_of)
}

/// The kind of a refusal and its data, `null` for a kind without data.
pub fn refused(answer: Result<Value, Value>) -> (Value, Value) {
    let error = answer.expect_err("a refusal");
    (error["kind"].clone(), error["data"].clone())
}

/// A text typed refused on `field`, and why.
pub fn typed(field: &str, reason: &str) -> (Value, Value) {
    (
        json!("invalid_input"),
        json!({ "field": field, "reason": reason }),
    )
}

/// A refusal of its own kind, without data.
pub fn of_kind(kind: &str) -> (Value, Value) {
    (json!(kind), Value::Null)
}

/// A refusal of its own kind on a field.
pub fn on_field(kind: &str, field: &str) -> (Value, Value) {
    (json!(kind), json!({ "field": field }))
}

// The channels.

/// The channel "Traiteur" as the bindings answer it, its identifier left out: without a setting
/// as it is created, then with "10 %" of VAT, "0,15 €" a piece and a target of "35 %".
pub fn the_traiteur(with_its_settings: bool) -> Value {
    if !with_its_settings {
        return json!({
            "name": "Traiteur",
            "defaultVatRate": null,
            "defaultVatRateValue": null,
            "flatAmountPerPiece": null,
            "flatAmountPerPieceValue": null,
            "targetMarginRate": null,
            "targetMarginRateValue": null,
        });
    }
    json!({
        "name": "Traiteur",
        "defaultVatRate": format!("10{NBSP}%"),
        "defaultVatRateValue": "10",
        "flatAmountPerPiece": format!("0,15{NBSP}\u{20AC}"),
        "flatAmountPerPieceValue": "0,15",
        "targetMarginRate": format!("35{NBSP}%"),
        "targetMarginRateValue": "35",
    })
}

/// The flow of AC1 on the ports given: "Traiteur" created by its name, then "10 %", "0,15 €" and
/// "35 %" typed as its default rate, its flat amount and its target, then read again and listed.
/// Gives the creation, the change, the read and the list, and the channel's identifier.
pub async fn the_flow_of_ac1<U, L, E>(ports: &VenueSettingsPorts<'_, U, L>) -> (Vec<Value>, Uuid)
where
    U: VenueSettingsUnit<E>,
    E: std::fmt::Display,
{
    let created =
        as_json(create_channel_inner(ports, arguments(json!({ "name": "Traiteur" }))).await)
            .expect("the channel created");
    let id = id_of(created["id"].as_str().expect("its identifier"));
    let change = json!({
        "defaultVatRate": "10 %",
        "flatAmountPerPiece": "0,15 \u{20AC}",
        "targetMarginRate": "35 %",
    });
    let changed = as_json(change_channel_inner(ports, id, arguments(change)).await)
        .expect("the channel changed");
    let read = as_json(read_channel_inner(ports, id).await).expect("the channel read");
    let listed = as_json(list_channels_inner(ports).await).expect("the channels");
    (vec![created, changed, read, listed], id)
}

/// What the flow of AC1 answers, the identifiers left out.
pub fn the_answers_of_ac1() -> Vec<Value> {
    vec![
        the_traiteur(false),
        the_traiteur(true),
        the_traiteur(true),
        json!({ "channels": [the_traiteur(true)], "countShown": "1 canal de vente" }),
    ]
}

/// The refusals of AC2 on the channel `id`, "Traiteur": a name empty, a name taken whatever the
/// case of its letters, a rate that is no number, of 100 % and below zero, a flat amount below
/// zero, and a channel none has, changed and read.
pub async fn the_channel_refusals_of_ac2<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    id: Uuid,
) -> Vec<(Value, Value)>
where
    U: VenueSettingsUnit<E>,
    E: std::fmt::Display,
{
    let none = id_of("00000000-0000-4000-8000-000000000f99");
    let create = |name: &str| arguments(json!({ "name": name }));
    let change = |change: Value| arguments(change);
    vec![
        refused(as_json(create_channel_inner(ports, create("  ")).await)),
        refused(as_json(
            create_channel_inner(ports, create("TRAITEUR")).await,
        )),
        refused(as_json(
            change_channel_inner(ports, id, change(json!({ "defaultVatRate": "dix" }))).await,
        )),
        refused(as_json(
            change_channel_inner(ports, id, change(json!({ "defaultVatRate": "100 %" }))).await,
        )),
        refused(as_json(
            change_channel_inner(ports, id, change(json!({ "targetMarginRate": "-5 %" }))).await,
        )),
        refused(as_json(
            change_channel_inner(
                ports,
                id,
                change(json!({ "flatAmountPerPiece": "-0,15 \u{20AC}" })),
            )
            .await,
        )),
        refused(as_json(
            change_channel_inner(ports, none, change(json!({ "name": "Marché" }))).await,
        )),
        refused(as_json(read_channel_inner(ports, none).await)),
    ]
}

/// What the refusals of AC2 of the channels are, in their order.
pub fn the_channel_refusals_said() -> Vec<(Value, Value)> {
    vec![
        typed("name", "empty"),
        on_field("channel_name_already_used", "name"),
        typed("defaultVatRate", "not_a_number"),
        typed("defaultVatRate", "not_below_a_hundred"),
        typed("targetMarginRate", "below_zero"),
        typed("flatAmountPerPiece", "below_zero"),
        on_field("unknown_channel", "id"),
        on_field("unknown_channel", "id"),
    ]
}

// The sales.

/// The products of the example tea room, by their identifiers.
#[derive(Clone, Copy, Debug)]
pub struct TheProducts {
    pub lemonade: Uuid,
    pub cup: Uuid,
    pub straw: Uuid,
    pub flour: Uuid,
    pub cream: Uuid,
}

impl TheProducts {
    /// The products in memory, under identifiers of their own.
    pub fn in_memory() -> Self {
        Self {
            lemonade: id_of("00000000-0000-4000-8000-0000000000a1"),
            cup: id_of("00000000-0000-4000-8000-0000000000a2"),
            straw: id_of("00000000-0000-4000-8000-0000000000a3"),
            flour: id_of("00000000-0000-4000-8000-0000000000a4"),
            cream: id_of("00000000-0000-4000-8000-0000000000a5"),
        }
    }

    /// The products as Recipes and Purchasing would give them to sell.
    pub fn for_sale(&self) -> InMemoryProductsToSell {
        let article = |id: Uuid, name: &str, article_type, unit| {
            ProductToSell::Article(ArticleToSell {
                id: id.into(),
                name: name.to_string(),
                article_type,
                unit,
            })
        };
        InMemoryProductsToSell::default()
            .holding(article(
                self.lemonade,
                "Limonade exemple",
                ArticleTypeToSell::ResoldAsItIs,
                Unit::Piece,
            ))
            .holding(article(
                self.cup,
                "Gobelet exemple",
                ArticleTypeToSell::Packaging,
                Unit::Piece,
            ))
            .holding(article(
                self.straw,
                "Paille exemple",
                ArticleTypeToSell::Packaging,
                Unit::Piece,
            ))
            .holding(article(
                self.flour,
                "Farine exemple",
                ArticleTypeToSell::Ingredient,
                Unit::Gram,
            ))
            .holding(ProductToSell::Recipe(RecipeToSell {
                id: self.cream.into(),
                name: "Cr\u{E8}me exemple".to_string(),
                yield_unit: Unit::Kilogram,
            }))
    }

    pub fn the_lemonade(&self) -> Value {
        json!({ "kind": "article", "id": self.lemonade })
    }
}

/// The channel "Commande" created on the ports, its default VAT rate "10 %": its identifier.
pub async fn commande<U, L, E>(ports: &VenueSettingsPorts<'_, U, L>) -> Uuid
where
    U: VenueSettingsUnit<E>,
    E: std::fmt::Display,
{
    let created = create_channel_inner(ports, arguments(json!({ "name": "Commande" })))
        .await
        .unwrap_or_else(|e| panic!("the channel: {e:?}"));
    let id = id_of(&created.id);
    change_channel_inner(ports, id, arguments(json!({ "defaultVatRate": "10 %" })))
        .await
        .unwrap_or_else(|e| panic!("its rate: {e:?}"));
    id
}

/// The lemonade sold on `channel` at "3,50 €" with the rate of the channel, one cup a piece: its
/// sale as the operation answers it.
pub async fn the_lemonade_sold<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    channel: Uuid,
    products: &TheProducts,
) -> Result<Value, Value>
where
    U: VenueSettingsUnit<E>,
    L: ProductsToSell<U::Stores, Error = E>,
    E: std::fmt::Display,
{
    let sale = json!({
        "product": products.the_lemonade(),
        "price": "3,50 \u{20AC}",
        "vatRate": "",
        "packaging": [{ "articleId": products.cup, "quantityPerPiece": "1" }],
    });
    as_json(sell_product_inner(ports, channel, arguments(sale)).await)
}

/// The sale of the lemonade on `channel` as the bindings answer it, its identifiers left out:
/// its price written and as its field holds it, its rate of its own, `null` when none, and its
/// packaging, each article with its quantity per piece.
pub fn the_sale(
    channel: Uuid,
    price: &str,
    vat_rate: Option<&str>,
    packaging: &[(Uuid, &str)],
) -> Value {
    json!({
        "channelId": channel.to_string(),
        "product": { "kind": "article" },
        "price": format!("{price}{NBSP}\u{20AC}"),
        "priceValue": price,
        "vatRate": vat_rate.map(|rate| format!("{rate}{NBSP}%")),
        "vatRateValue": vat_rate,
        "packaging": packaging
            .iter()
            .map(|(article, quantity)| json!({
                "articleId": article.to_string(),
                "quantityPerPiece": quantity,
            }))
            .collect::<Vec<Value>>(),
    })
}

/// The flow of the sales after AC3 on `channel`, where the lemonade is sold: its own rate
/// "5,5 %" given, its price changed to "3,80", the quantity of its cup changed to "2", a straw
/// added at "0,5" a piece, the cup removed, its rate removed, then the sale stopped. Gives each
/// answer, in that order.
pub async fn the_flow_of_the_sales<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    channel: Uuid,
    products: &TheProducts,
) -> Vec<Value>
where
    U: VenueSettingsUnit<E>,
    L: ProductsToSell<U::Stores, Error = E>,
    E: std::fmt::Display,
{
    let lemonade = || arguments(products.the_lemonade());
    let rate = |rate: &str| arguments(json!({ "vatRate": rate }));
    let quantity = |quantity: &str| arguments(json!({ "quantityPerPiece": quantity }));
    let straw = json!({ "articleId": products.straw, "quantityPerPiece": "0,5" });
    vec![
        as_json(change_product_vat_rate_inner(ports, channel, lemonade(), rate("5,5 %")).await),
        as_json(
            change_selling_price_inner(
                ports,
                channel,
                lemonade(),
                arguments(json!({ "price": "3,80" })),
            )
            .await,
        ),
        as_json(
            change_packaging_quantity_inner(
                ports,
                channel,
                lemonade(),
                products.cup,
                quantity("2"),
            )
            .await,
        ),
        as_json(add_packaging_inner(ports, channel, lemonade(), arguments(straw)).await),
        as_json(remove_packaging_inner(ports, channel, lemonade(), products.cup).await),
        as_json(change_product_vat_rate_inner(ports, channel, lemonade(), rate("")).await),
        as_json(stop_selling_inner(ports, channel, lemonade()).await),
    ]
    .into_iter()
    .map(|answer| answer.unwrap_or_else(|e| panic!("refused: {e}")))
    .collect()
}

/// What the flow of the sales answers, the identifiers left out.
pub fn the_answers_of_the_sales(channel: Uuid, products: &TheProducts) -> Vec<Value> {
    let (cup, straw) = (products.cup, products.straw);
    let sale = |price, rate, packaging: &[(Uuid, &str)]| the_sale(channel, price, rate, packaging);
    vec![
        sale("3,50", Some("5,5"), &[(cup, "1")]),
        sale("3,80", Some("5,5"), &[(cup, "1")]),
        sale("3,80", Some("5,5"), &[(cup, "2")]),
        sale("3,80", Some("5,5"), &[(cup, "2"), (straw, "0,5")]),
        sale("3,80", Some("5,5"), &[(straw, "0,5")]),
        sale("3,80", None, &[(straw, "0,5")]),
        sale("3,80", None, &[(straw, "0,5")]),
    ]
}

/// The refusals of AC2 of the sales on `channel`, where the lemonade is sold with its cup: a price
/// that is no number and of zero, a rate of 100 %, a quantity of zero in the list, an article that
/// is not packaging and one none has given as packaging, a flour dosed in grams and a cream by the
/// kilogram sold, a cup sold, a channel and a recipe none has, the lemonade sold again, its cup
/// added again, a flour removed that does not pack it, and a price changed where it is not sold.
pub async fn the_sale_refusals_of_ac2<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    channel: Uuid,
    products: &TheProducts,
) -> Vec<(Value, Value)>
where
    U: VenueSettingsUnit<E>,
    L: ProductsToSell<U::Stores, Error = E>,
    E: std::fmt::Display,
{
    let none = id_of("00000000-0000-4000-8000-000000000f99");
    let sell = async |channel: Uuid, product: Value, price: &str, rate: &str, packaging: Value| {
        let sale = json!({
            "product": product, "price": price, "vatRate": rate, "packaging": packaging,
        });
        refused(as_json(
            sell_product_inner(ports, channel, arguments(sale)).await,
        ))
    };
    let article = |id: Uuid| json!({ "kind": "article", "id": id });
    let packed =
        |id: Uuid, quantity: &str| json!([{ "articleId": id, "quantityPerPiece": quantity }]);
    let lemonade = products.the_lemonade();
    let other = article(products.straw);
    vec![
        sell(channel, lemonade.clone(), "trois", "", json!([])).await,
        sell(channel, lemonade.clone(), "0", "", json!([])).await,
        sell(channel, lemonade.clone(), "3,50", "100 %", json!([])).await,
        sell(
            channel,
            lemonade.clone(),
            "3,50",
            "",
            packed(products.cup, "0"),
        )
        .await,
        sell(channel, article(products.flour), "3,50", "", json!([])).await,
        sell(
            channel,
            json!({ "kind": "recipe", "id": products.cream }),
            "3,50",
            "",
            json!([]),
        )
        .await,
        sell(channel, other.clone(), "3,50", "", json!([])).await,
        sell(none, lemonade.clone(), "3,50", "", json!([])).await,
        sell(
            channel,
            json!({ "kind": "recipe", "id": none }),
            "3,50",
            "",
            json!([]),
        )
        .await,
        sell(channel, lemonade.clone(), "3,50", "", json!([])).await,
        refused(as_json(
            add_packaging_inner(
                ports,
                channel,
                arguments(lemonade.clone()),
                arguments(json!({ "articleId": products.flour, "quantityPerPiece": "1" })),
            )
            .await,
        )),
        refused(as_json(
            add_packaging_inner(
                ports,
                channel,
                arguments(lemonade.clone()),
                arguments(json!({ "articleId": none, "quantityPerPiece": "1" })),
            )
            .await,
        )),
        refused(as_json(
            add_packaging_inner(
                ports,
                channel,
                arguments(lemonade.clone()),
                arguments(json!({ "articleId": products.cup, "quantityPerPiece": "1" })),
            )
            .await,
        )),
        refused(as_json(
            remove_packaging_inner(ports, channel, arguments(lemonade.clone()), products.flour)
                .await,
        )),
        refused(as_json(
            change_selling_price_inner(
                ports,
                channel,
                arguments(article(products.straw)),
                arguments(json!({ "price": "1,00" })),
            )
            .await,
        )),
    ]
}

/// What the refusals of AC2 of the sales are, in their order.
pub fn the_sale_refusals_said() -> Vec<(Value, Value)> {
    vec![
        typed("price", "not_a_number"),
        typed("price", "not_above_zero"),
        typed("vatRate", "not_below_a_hundred"),
        typed("packaging.0.quantityPerPiece", "not_above_zero"),
        of_kind("product_not_counted_in_pieces"),
        of_kind("product_not_counted_in_pieces"),
        of_kind("article_is_packaging"),
        on_field("unknown_channel", "channelId"),
        of_kind("unknown_recipe"),
        of_kind("product_already_sold"),
        of_kind("article_not_packaging"),
        of_kind("unknown_article"),
        of_kind("article_already_packing"),
        of_kind("article_not_packing"),
        of_kind("product_not_sold"),
    ]
}
