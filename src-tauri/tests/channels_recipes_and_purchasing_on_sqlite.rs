//! Profitability, Recipes and Purchasing composed by the app crate on one SQLite (CPT-13.9): where
//! a recipe or an article is sold, and where an article is packaging, read from the sales of
//! Profitability through the stores of the unit that deletes or changes it
//! (`SalesOfProfitability`), so that the operations of Recipes and Purchasing refuse with the
//! channels, each once in the order of their names, never with the failure of a foreign key. The
//! cases where two writes meet run two units on two connections, the first holding the lock of
//! writing until the second asks for it (`comptoir_sqlite::testing`). The duplication of a sold
//! recipe through its operation (CPT-13.6): the copy sold where the original is, at its prices,
//! with its rates of its own and its packaging, each sale journaled in the unit of the copy.
//! Examples of a fictional tea room.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::sync::Arc;

use comptoir_journal::testing::FixedClock;
use comptoir_journal::testing::contract::time;
use comptoir_journal::{Actor, WriteUnit};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Amount, Ratio};
use comptoir_lib::adapters::UuidV7Generator;
use comptoir_lib::commands::{
    change_article_dose_inner, change_article_inner, change_channel_inner,
    change_packaging_quantity_inner, change_recipe_inner, change_selling_price_inner,
    create_channel_inner, delete_article_inner, delete_recipe_inner, duplicate_recipe_inner,
    read_article_inner, read_recipe_inner, sell_product_inner, stop_selling_inner,
};
use comptoir_lib::contract::ErrorDto;
use comptoir_lib::purchasing::{Purchasing, WhatFollowsADoseInTheContexts, WhatUsesAnArticle};
use comptoir_lib::recipes::{Recipes, RecipesAndPurchasing};
use comptoir_lib::sales::SalesOfProfitability;
use comptoir_profitability::{
    AddPackagingPorts, AddPackagingRequest, ChannelId, Product, Sale, SaleOutcome, SaleReading,
    SellProductPorts, SellProductRequest, VatRateOnAChannel, VatRatePorts, add_packaging,
    read_product_vat_rate, sell_product,
};
use comptoir_purchasing::{
    ArticleChange, ArticleType, ChangeArticleOutcome, ChangeArticlePorts, ChangeArticleRequest,
    change_article,
};
use comptoir_recipes::{
    DeleteRecipeOutcome, DeleteRecipePorts, DeleteRecipeRequest, RecipeReading, delete_recipe,
};
use comptoir_sqlite::testing::one_after_the_other;
use comptoir_sqlite::{SqliteStores, SqliteWriteUnit};
use serde_json::{Value, json};
use support::{NOW, VenueOnSqlite, arguments, id_of, json_of};
use uuid::Uuid;

/// The three contexts on the SQLite of a temporary folder with its venue, composed as the
/// application composes them, every write by the person at the station.
struct Composed {
    on: VenueOnSqlite,
    recipes: Recipes,
    purchasing: Purchasing,
}

fn as_json<T: serde::Serialize>(answer: Result<T, ErrorDto>) -> Result<Value, Value> {
    answer.map(json_of).map_err(json_of)
}

/// The refusal of a recipe or an article sold or packaging on these channels, each with its
/// identifier, in the order given, and the message.
fn refused_on(kind: &str, message: &str, channels: &[(Uuid, &str)]) -> Value {
    let names: Vec<String> = channels
        .iter()
        .map(|(_, name)| format!("\u{AB}\u{202F}{name}\u{202F}\u{BB}"))
        .collect();
    let shown = match names.as_slice() {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} et {last}", first.join(", ")),
    };
    json!({
        "kind": kind,
        "message": message,
        "data": {
            "channels": channels
                .iter()
                .map(|(id, name)| json!({ "id": id.to_string(), "name": name }))
                .collect::<Vec<Value>>(),
            "channelsShown": shown,
        },
    })
}

impl Composed {
    async fn new() -> Self {
        let on = VenueOnSqlite::at(NOW).await;
        let station = on
            .database
            .kept_station()
            .await
            .expect("the station")
            .expect("a station made");
        let recipes = Recipes::of_the_person_at_the_station(
            &on.database,
            station,
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(UuidV7Generator),
        );
        let purchasing = Purchasing::of_the_person_at_the_station(
            &on.database,
            station,
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(UuidV7Generator),
            Arc::new(FixedStationTime::at(time(NOW), 1)),
        );
        Self {
            on,
            recipes,
            purchasing,
        }
    }

    /// The one write unit of the three contexts.
    fn unit(&self) -> &SqliteWriteUnit {
        self.recipes.ports().unit
    }

    async fn channel(&self, name: &str) -> Uuid {
        let created =
            create_channel_inner(&self.on.ports().await, arguments(json!({ "name": name }))).await;
        id_of(&created.unwrap_or_else(|e| panic!("the channel: {e:?}")).id)
    }

    /// "Tartelette citron exemple", which yields 8 "tartelettes".
    async fn tart(&self) -> Uuid {
        self.on
            .a_recipe(json!({
                "name": "Tartelette citron exemple",
                "yield": { "value": "8", "unit": "piece" },
                "yieldNoun": "tartelettes",
            }))
            .await
    }

    /// "Boîte exemple", packaging dosed in pieces.
    async fn a_box(&self) -> Uuid {
        self.on
            .an_article(
                json!({ "name": "Bo\u{EE}te exemple", "type": "packaging", "unit": "piece" }),
            )
            .await
    }

    /// "Limonade exemple", resold as it is, dosed in pieces.
    async fn lemonade(&self) -> Uuid {
        self.on
            .an_article(
                json!({ "name": "Limonade exemple", "type": "resold_as_it_is", "unit": "piece" }),
            )
            .await
    }

    /// Sells the product on the channel through the operation, packed in these articles, one a
    /// piece.
    async fn sell(&self, channel: Uuid, product: Value, packaging: &[Uuid]) {
        let sale = json!({
            "product": product,
            "price": "4,50",
            "vatRate": "",
            "packaging": packaging
                .iter()
                .map(|article| json!({ "articleId": article, "quantityPerPiece": "1" }))
                .collect::<Vec<Value>>(),
        });
        sell_product_inner(&self.on.ports().await, channel, arguments(sale))
            .await
            .unwrap_or_else(|e| panic!("the sale: {e:?}"));
    }

    /// Sells the product on the channel through the operation at a price, with a rate of its own,
    /// blank for none, packed in these articles at these quantities per piece.
    async fn sell_at(
        &self,
        channel: Uuid,
        product: Value,
        price: &str,
        vat_rate: &str,
        packaging: &[(Uuid, &str)],
    ) {
        let sale = json!({
            "product": product,
            "price": price,
            "vatRate": vat_rate,
            "packaging": packaging
                .iter()
                .map(|(article, quantity)| json!({ "articleId": article, "quantityPerPiece": quantity }))
                .collect::<Vec<Value>>(),
        });
        sell_product_inner(&self.on.ports().await, channel, arguments(sale))
            .await
            .unwrap_or_else(|e| panic!("the sale: {e:?}"));
    }

    /// Duplicates the recipe through its operation: the identifier of the copy.
    async fn duplicate(&self, recipe: Uuid) -> Uuid {
        let copy = duplicate_recipe_inner(&self.recipes.ports(), recipe).await;
        id_of(&copy.unwrap_or_else(|e| panic!("the copy: {e:?}")).id)
    }

    /// The sales of the recipe, read outside any unit, in the order of their channels' identifiers.
    async fn sales_of_recipe(&self, recipe: Uuid) -> Vec<Sale> {
        let product = Product::Recipe(recipe.into());
        let sales = SaleReading::sales_of_product(self.unit(), product).await;
        let mut sales = sales.expect("the sales");
        sales.sort_by_key(|sale| sale.channel_id().to_string());
        sales
    }

    /// The VAT rate of the recipe on the channel, read outside any unit.
    async fn rate_of(&self, recipe: Uuid, channel: Uuid) -> VatRateOnAChannel {
        let ports = VatRatePorts {
            venue: self.unit(),
            channels: self.unit(),
            sales: self.unit(),
        };
        let read = read_product_vat_rate(
            ports,
            ChannelId::from(channel),
            Product::Recipe(recipe.into()),
        );
        let read = read.await.expect("the read");
        read.unwrap_or_else(|refusal| panic!("{}", refusal.message))
            .rate
    }

    /// The entries of the sales of the recipe, each by its actor's kind and its station, in their
    /// order.
    async fn sale_entries_of(&self, recipe: Uuid) -> Vec<(String, String, String)> {
        let rows: Vec<(String, String, String, String)> = sqlx::query_as(
            "SELECT actor_kind, station_id, action, fields FROM change_entry \
             WHERE object_kind = 'sale' ORDER BY recording_number",
        )
        .fetch_all(self.on.database.pool())
        .await
        .expect("the entries");
        let names_the_recipe = |fields: &str| {
            let fields: Value = serde_json::from_str(fields).expect("the fields");
            let fields = fields.as_array().expect("a list").clone();
            fields.iter().any(|field| {
                field["name"] == json!("productId") && field["after"] == json!(recipe.to_string())
            })
        };
        rows.into_iter()
            .filter(|(_, _, _, fields)| names_the_recipe(fields))
            .map(|(actor, station, action, _)| (actor, station, action))
            .collect()
    }

    async fn stop(&self, channel: Uuid, product: Value) {
        stop_selling_inner(&self.on.ports().await, channel, arguments(product))
            .await
            .unwrap_or_else(|e| panic!("the stop: {e:?}"));
    }

    async fn recipe_read(&self, recipe: Uuid) -> Result<Value, Value> {
        as_json(read_recipe_inner(&self.recipes.ports(), recipe).await)
    }

    async fn article_read(&self, article: Uuid) -> Result<Value, Value> {
        as_json(read_article_inner(&self.purchasing.ports().await, article).await)
    }

    /// How many sales the product has, read outside any unit.
    async fn sales_of(&self, product: Product) -> usize {
        let sales = SaleReading::sales_of_product(self.unit(), product).await;
        sales.expect("the sales").len()
    }

    /// Sells the tart on the channel at 4,50 € through the unit `writes`, by the use case.
    async fn selling<U>(&self, writes: &U, channel: Uuid, tart: Uuid) -> Result<(), SaleOutcome>
    where
        U: WriteUnit<Stores = SqliteStores, Error = sqlx::Error>,
    {
        let ports = SellProductPorts {
            writes,
            products: &RecipesAndPurchasing,
            ids: &UuidV7Generator,
        };
        let request = SellProductRequest {
            channel_id: channel.into(),
            product: Product::Recipe(tart.into()),
            price: Amount::of_cents(450),
            actor: Actor::Person,
        };
        match sell_product(ports, request).await {
            Ok(sold) => sold.map(|_| ()).map_err(|refusal| refusal.outcome),
            Err(e) => panic!("the sale failed: {e}"),
        }
    }

    /// Deletes the tart through the unit `writes`, by the use case.
    async fn deleting<U>(&self, writes: &U, tart: Uuid) -> Result<(), DeleteRecipeOutcome>
    where
        U: WriteUnit<Stores = SqliteStores, Error = sqlx::Error>,
    {
        let ports = DeleteRecipePorts {
            writes,
            sales: &SalesOfProfitability,
        };
        let request = DeleteRecipeRequest {
            id: tart.into(),
            actor: Actor::Person,
        };
        match delete_recipe(ports, request).await {
            Ok(deleted) => deleted.map_err(|refusal| refusal.outcome),
            Err(e) => panic!("the deletion failed: {e}"),
        }
    }

    /// Adds the box as packaging of the tart on the channel through the unit `writes`.
    async fn packing<U>(
        &self,
        writes: &U,
        channel: Uuid,
        tart: Uuid,
        article: Uuid,
    ) -> Result<(), SaleOutcome>
    where
        U: WriteUnit<Stores = SqliteStores, Error = sqlx::Error>,
    {
        let ports = AddPackagingPorts {
            writes,
            articles: &RecipesAndPurchasing,
            ids: &UuidV7Generator,
        };
        let request = AddPackagingRequest {
            channel_id: channel.into(),
            product: Product::Recipe(tart.into()),
            article_id: article.into(),
            quantity_per_piece: Ratio::of(1, 1),
            actor: Actor::Person,
        };
        match add_packaging(ports, request).await {
            Ok(added) => added.map(|_| ()).map_err(|refusal| refusal.outcome),
            Err(e) => panic!("the packaging failed: {e}"),
        }
    }

    /// Makes the article an ingredient through the unit `writes`.
    async fn making_an_ingredient<U>(
        &self,
        writes: &U,
        article: Uuid,
    ) -> Result<(), ChangeArticleOutcome>
    where
        U: WriteUnit<Stores = SqliteStores, Error = sqlx::Error>,
    {
        let ports = ChangeArticlePorts {
            articles: self.unit(),
            writes,
            uses: &WhatUsesAnArticle,
            sales: &SalesOfProfitability,
            station_time: &FixedStationTime::at(time(NOW), 1),
        };
        let request = ChangeArticleRequest {
            id: article.into(),
            change: ArticleChange {
                name: None,
                article_type: Some(ArticleType::Ingredient),
                unit: None,
                piece_weight: None,
                litre_weight: None,
                icon: None,
                ..ArticleChange::default()
            },
            actor: Actor::Person,
        };
        match change_article(ports, request).await {
            Ok(changed) => changed.map(|_| ()).map_err(|refusal| refusal.outcome),
            Err(e) => panic!("the change failed: {e}"),
        }
    }
}

fn a_recipe(id: Uuid) -> Value {
    json!({ "kind": "recipe", "id": id })
}

fn an_article(id: Uuid) -> Value {
    json!({ "kind": "article", "id": id })
}

/// AC1: the tart sold on Marché and Commande, created in that order, is refused its deletion
/// through its operation naming Commande then Marché, each once; taken off Commande, it names
/// Marché alone; sold nowhere, it is deleted, never meeting the foreign key of a sale.
#[tokio::test]
async fn ac1_the_tart_sold_on_two_channels_is_refused_its_deletion_naming_both_in_the_order_of_their_names_then_the_one_left()
 {
    let station = Composed::new().await;
    let marche = station.channel("March\u{E9}").await;
    let commande = station.channel("Commande").await;
    let tart = station.tart().await;
    station.sell(marche, a_recipe(tart), &[]).await;
    station.sell(commande, a_recipe(tart), &[]).await;
    let before = station.on.entries().await;

    let on_both = as_json(delete_recipe_inner(&station.recipes.ports(), tart).await);
    station.stop(commande, a_recipe(tart)).await;
    let on_one = as_json(delete_recipe_inner(&station.recipes.ports(), tart).await);

    assert_eq!(
        on_both,
        Err(refused_on(
            "recipe_sold",
            "The recipe \"Tartelette citron exemple\" cannot be deleted: it is sold on the channel \"Commande\", the channel \"March\u{E9}\".",
            &[(commande, "Commande"), (marche, "March\u{E9}")],
        ))
    );
    assert_eq!(
        on_one,
        Err(refused_on(
            "recipe_sold",
            "The recipe \"Tartelette citron exemple\" cannot be deleted: it is sold on the channel \"March\u{E9}\".",
            &[(marche, "March\u{E9}")],
        ))
    );
    // The refusals wrote nothing: one entry, the stop on Commande.
    assert_eq!(station.on.entries().await, before + 1);
    assert!(station.recipe_read(tart).await.is_ok());

    station.stop(marche, a_recipe(tart)).await;
    let deleted = as_json(delete_recipe_inner(&station.recipes.ports(), tart).await);

    assert_eq!(deleted, Ok(Value::Null));
    assert_eq!(
        station.recipe_read(tart).await.expect_err("deleted")["kind"],
        json!("unknown_recipe")
    );
}

/// AC2: the box used as packaging of the tart on Commande and Marché is refused its deletion and a
/// change of its type, naming both channels, and is kept as it was.
#[tokio::test]
async fn ac2_the_box_used_as_packaging_on_two_channels_is_refused_its_deletion_and_a_change_of_its_type_naming_both_and_kept()
 {
    let station = Composed::new().await;
    let marche = station.channel("March\u{E9}").await;
    let commande = station.channel("Commande").await;
    let tart = station.tart().await;
    let a_box = station.a_box().await;
    station.sell(marche, a_recipe(tart), &[a_box]).await;
    station.sell(commande, a_recipe(tart), &[a_box]).await;
    let kept = station.article_read(a_box).await;
    let before = station.on.entries().await;
    let ports = station.purchasing.ports().await;

    let deletion = as_json(delete_article_inner(&ports, a_box).await);
    let to_an_ingredient = arguments(json!({ "type": "ingredient" }));
    let made_an_ingredient = as_json(change_article_inner(&ports, a_box, to_an_ingredient).await);
    let to_be_resold = arguments(json!({ "type": "resold_as_it_is" }));
    let made_resold = as_json(change_article_inner(&ports, a_box, to_be_resold).await);

    let on_both = [(commande, "Commande"), (marche, "March\u{E9}")];
    assert_eq!(
        deletion,
        Err(refused_on(
            "article_used_as_packaging",
            "The article \"Bo\u{EE}te exemple\" cannot be deleted: it is packaging on the channel \"Commande\", the channel \"March\u{E9}\".",
            &on_both,
        ))
    );
    for refusal in [made_an_ingredient, made_resold] {
        let refusal = refusal.expect_err("a refusal");
        assert_eq!(refusal["kind"], json!("article_used_as_packaging"));
        assert_eq!(refusal["data"], refused_on("", "", &on_both)["data"]);
        let message = refusal["message"].as_str().expect("a message");
        assert!(
            message.ends_with(
                "it is packaging on the channel \"Commande\", the channel \"March\u{E9}\"."
            ),
            "{message}"
        );
    }
    assert_eq!(station.article_read(a_box).await, kept);
    assert_eq!(station.on.entries().await, before);
}

/// AC3: the lemonade and the tart sold on Marché: the lemonade made packaging or dosed in grams,
/// and the tart given a yield of a mass, are each refused naming Marché, and kept as they were.
#[tokio::test]
async fn ac3_the_lemonade_made_packaging_or_dosed_in_grams_and_the_tart_given_a_mass_are_refused_naming_marche_and_kept()
 {
    let station = Composed::new().await;
    let marche = station.channel("March\u{E9}").await;
    let lemonade = station.lemonade().await;
    let tart = station.tart().await;
    station.sell(marche, an_article(lemonade), &[]).await;
    station.sell(marche, a_recipe(tart), &[]).await;
    let (lemonade_kept, tart_kept) = (
        station.article_read(lemonade).await,
        station.recipe_read(tart).await,
    );
    let before = station.on.entries().await;
    let ports = station.purchasing.ports().await;

    let made_packaging = as_json(
        change_article_inner(&ports, lemonade, arguments(json!({ "type": "packaging" }))).await,
    );
    // The unit changes through the dose (CPT-6), which keeps an article sold in pieces.
    let dosed_in_grams = as_json(
        change_article_dose_inner(
            &ports,
            &WhatFollowsADoseInTheContexts,
            lemonade,
            arguments(json!({ "unit": "gram" })),
        )
        .await,
    );
    let a_mass = arguments(json!({ "yield": { "value": "1", "unit": "kilogram" } }));
    let given_a_mass = as_json(change_recipe_inner(&station.recipes.ports(), tart, a_mass).await);

    let on_marche = [(marche, "March\u{E9}")];
    let dosed_in_grams = dosed_in_grams.expect_err("a refusal");
    assert_eq!(dosed_in_grams["kind"], json!("article_sold"));
    assert_eq!(
        dosed_in_grams["data"],
        refused_on("", "", &on_marche)["data"]
    );
    for (refusal, kind) in [
        (made_packaging, "article_sold"),
        (given_a_mass, "recipe_sold"),
    ] {
        let refusal = refusal.expect_err("a refusal");
        assert_eq!(refusal["kind"], json!(kind));
        assert_eq!(refusal["data"], refused_on("", "", &on_marche)["data"]);
        let message = refusal["message"].as_str().expect("a message");
        assert!(
            message.ends_with("it is sold on the channel \"March\u{E9}\"."),
            "{message}"
        );
    }
    assert_eq!(station.article_read(lemonade).await, lemonade_kept);
    assert_eq!(station.recipe_read(tart).await, tart_kept);
    assert_eq!(station.on.entries().await, before);
}

/// AC4: a sale of the tart made while it is deleted from another connection, the sale holding the
/// lock first: the sale is kept, and the deletion refused naming the channel.
#[tokio::test]
async fn ac4_a_sale_that_holds_the_recipe_first_is_kept_and_its_deletion_refused_naming_the_channel()
 {
    let station = Composed::new().await;
    let marche = station.channel("March\u{E9}").await;
    let tart = station.tart().await;

    let (sale, deletion) = one_after_the_other(
        station.unit(),
        async |holding| station.selling(holding, marche, tart).await,
        async || station.deleting(station.unit(), tart).await,
    )
    .await;

    assert_eq!(sale, Ok(()));
    assert_eq!(
        deletion,
        Err(DeleteRecipeOutcome::RecipeSold {
            channels: vec![comptoir_recipes::NamedChannel {
                id: marche.into(),
                name: "March\u{E9}".to_string(),
            }],
        })
    );
    assert_eq!(station.sales_of(Product::Recipe(tart.into())).await, 1);
}

/// AC4: the deletion holding the recipe first, the sale made meanwhile from another connection is
/// refused naming its product as unknown, never as a failure of the foreign key.
#[tokio::test]
async fn ac4_a_deletion_that_holds_the_recipe_first_deletes_it_and_the_sale_is_refused_as_of_an_unknown_product()
 {
    let station = Composed::new().await;
    let marche = station.channel("March\u{E9}").await;
    let tart = station.tart().await;

    let (deletion, sale) = one_after_the_other(
        station.unit(),
        async |holding| station.deleting(holding, tart).await,
        async || station.selling(station.unit(), marche, tart).await,
    )
    .await;

    assert_eq!(deletion, Ok(()));
    assert_eq!(sale, Err(SaleOutcome::UnknownProduct));
    let found = RecipeReading::find_recipe(station.unit(), tart.into()).await;
    assert!(found.expect("the read").is_none());
    assert_eq!(station.sales_of(Product::Recipe(tart.into())).await, 0);
}

/// AC4: a packaging of the box added while the box is made an ingredient from another connection,
/// the packaging holding the box first: the packaging is kept, and the change refused naming the
/// channel.
#[tokio::test]
async fn ac4_a_packaging_that_holds_the_article_first_is_kept_and_the_change_of_its_type_refused_naming_the_channel()
 {
    let station = Composed::new().await;
    let marche = station.channel("March\u{E9}").await;
    let tart = station.tart().await;
    let a_box = station.a_box().await;
    station.sell(marche, a_recipe(tart), &[]).await;

    let (packaging, change) = one_after_the_other(
        station.unit(),
        async |holding| station.packing(holding, marche, tart, a_box).await,
        async || station.making_an_ingredient(station.unit(), a_box).await,
    )
    .await;

    assert_eq!(packaging, Ok(()));
    assert_eq!(
        change,
        Err(ChangeArticleOutcome::ArticleUsedAsPackaging {
            channels: vec![comptoir_purchasing::NamedChannel {
                id: marche.into(),
                name: "March\u{E9}".to_string(),
            }],
        })
    );
    let read = station.article_read(a_box).await.expect("the box");
    assert_eq!(read["type"], json!("packaging"));
}

/// AC4: the change holding the box first, it becomes an ingredient, and the packaging added
/// meanwhile from another connection is refused as no packaging.
#[tokio::test]
async fn ac4_a_change_that_holds_the_article_first_makes_it_an_ingredient_and_the_packaging_is_refused_as_not_packaging()
 {
    let station = Composed::new().await;
    let marche = station.channel("March\u{E9}").await;
    let tart = station.tart().await;
    let a_box = station.a_box().await;
    station.sell(marche, a_recipe(tart), &[]).await;

    let (change, packaging) = one_after_the_other(
        station.unit(),
        async |holding| station.making_an_ingredient(holding, a_box).await,
        async || station.packing(station.unit(), marche, tart, a_box).await,
    )
    .await;

    assert_eq!(change, Ok(()));
    assert_eq!(packaging, Err(SaleOutcome::NotPackaging));
    let read = station.article_read(a_box).await.expect("the box");
    assert_eq!(read["type"], json!("ingredient"));
}

/// The channels Salon de thé, Commande and Marché, created in that order, each at 5,5 % by default.
async fn the_three_channels(station: &Composed) -> [Uuid; 3] {
    let mut channels = [Uuid::nil(); 3];
    for (at, name) in ["Salon de th\u{E9}", "Commande", "March\u{E9}"]
        .iter()
        .enumerate()
    {
        let channel = station.channel(name).await;
        let default_rate = arguments(json!({ "defaultVatRate": "5,5" }));
        change_channel_inner(&station.on.ports().await, channel, default_rate)
            .await
            .unwrap_or_else(|e| panic!("the rate: {e:?}"));
        channels[at] = channel;
    }
    channels
}

/// A sale by its channel, its price, its rate of its own and its packaging, each as written.
type WhatIsSold = (String, String, Option<String>, Vec<(String, String)>);

/// What a sale is, without its identifiers: its channel, its price, its rate of its own, and the
/// articles of its packaging with their quantities per piece.
fn what_is_sold(sales: &[Sale]) -> Vec<WhatIsSold> {
    sales
        .iter()
        .map(|sale| {
            (
                sale.channel_id().to_string(),
                format!("{:?}", sale.price()),
                sale.vat_rate().map(|rate| format!("{rate:?}")),
                sale.packaging()
                    .iter()
                    .map(|packed| {
                        let quantity = format!("{:?}", packed.quantity_per_piece);
                        (packed.article_id.to_string(), quantity)
                    })
                    .collect(),
            )
        })
        .collect()
}

/// CPT-13.6 AC1: the tart sold on Salon de thé, Commande and Marché, duplicated through its
/// operation: the copy is sold on the three at the same prices, under sales of its own, and the
/// journal holds each sale of the copy, created by the person at the station.
#[tokio::test]
async fn cpt_13_6_ac1_the_copy_of_the_tart_sold_on_three_channels_is_sold_on_the_three_at_the_same_prices_each_sale_journaled_by_the_person_at_the_station()
 {
    let station = Composed::new().await;
    let [salon, commande, marche] = the_three_channels(&station).await;
    let tart = station.tart().await;
    station
        .sell_at(salon, a_recipe(tart), "3,50", "", &[])
        .await;
    station
        .sell_at(commande, a_recipe(tart), "4,20", "", &[])
        .await;
    station
        .sell_at(marche, a_recipe(tart), "4,00", "", &[])
        .await;

    let copy = station.duplicate(tart).await;

    let (sold, copied) = (
        station.sales_of_recipe(tart).await,
        station.sales_of_recipe(copy).await,
    );
    assert_eq!(what_is_sold(&copied), what_is_sold(&sold));
    assert_eq!(copied.len(), 3);
    assert!(
        copied
            .iter()
            .all(|sale| !sold.iter().any(|kept| kept.id() == sale.id()))
    );
    let the_station = station
        .on
        .database
        .kept_station()
        .await
        .expect("the station")
        .expect("a station made")
        .uuid()
        .to_string();
    let created = ("person".to_string(), the_station, "created".to_string());
    assert_eq!(station.sale_entries_of(copy).await, vec![created; 3]);
    assert!(station.recipe_read(copy).await.is_ok());
}

/// CPT-13.6 AC2: the tart given 10 % of its own on Marché, and the box as packaging on Commande
/// and Marché: the copy has the same rate and the same packaging, and takes the 5,5 % of the
/// channel on the others.
#[tokio::test]
async fn cpt_13_6_ac2_the_copy_has_the_rate_of_its_own_on_marche_the_box_on_commande_and_marche_and_the_default_rate_elsewhere()
 {
    let station = Composed::new().await;
    let [salon, commande, marche] = the_three_channels(&station).await;
    let tart = station.tart().await;
    let a_box = station.a_box().await;
    station
        .sell_at(salon, a_recipe(tart), "3,50", "", &[])
        .await;
    station
        .sell_at(commande, a_recipe(tart), "4,20", "", &[(a_box, "1")])
        .await;
    station
        .sell_at(marche, a_recipe(tart), "4,00", "10", &[(a_box, "2")])
        .await;

    let copy = station.duplicate(tart).await;

    let tens = Ratio::of(10, 1);
    let default = Ratio::of(11, 2);
    assert_eq!(
        station.rate_of(copy, marche).await,
        VatRateOnAChannel::OfItsOwn(tens)
    );
    for channel in [salon, commande] {
        assert_eq!(
            station.rate_of(copy, channel).await,
            VatRateOnAChannel::FromTheChannel(default.clone())
        );
    }
    let copied = station.sales_of_recipe(copy).await;
    assert_eq!(
        what_is_sold(&copied),
        what_is_sold(&station.sales_of_recipe(tart).await)
    );
    let boxes_on = |channel: Uuid| {
        let sale = copied
            .iter()
            .find(|sale| sale.channel_id() == ChannelId::from(channel));
        let sale = sale.expect("a sale of the copy");
        let articles = sale
            .packaging()
            .iter()
            .map(|packed| Uuid::from(packed.article_id));
        articles.collect::<Vec<Uuid>>()
    };
    assert!(boxes_on(salon).is_empty());
    assert_eq!(boxes_on(commande), [a_box]);
    assert_eq!(boxes_on(marche), [a_box]);
}

/// CPT-13.6 AC3: the copy given another price on Marché and another quantity of the box on
/// Commande, through their operations: the tart's stay as they were.
#[tokio::test]
async fn cpt_13_6_ac3_a_change_of_the_price_or_of_the_packaging_of_the_copy_leaves_the_tart_as_it_was()
 {
    let station = Composed::new().await;
    let [_, commande, marche] = the_three_channels(&station).await;
    let tart = station.tart().await;
    let a_box = station.a_box().await;
    station
        .sell_at(commande, a_recipe(tart), "4,20", "", &[(a_box, "1")])
        .await;
    station
        .sell_at(marche, a_recipe(tart), "4,00", "10", &[(a_box, "2")])
        .await;
    let copy = station.duplicate(tart).await;
    let before = station.sales_of_recipe(tart).await;
    let ports = station.on.ports().await;

    let price = arguments(json!({ "price": "4,50" }));
    change_selling_price_inner(&ports, marche, arguments(a_recipe(copy)), price)
        .await
        .unwrap_or_else(|e| panic!("the price: {e:?}"));
    let quantity = arguments(json!({ "quantityPerPiece": "3" }));
    change_packaging_quantity_inner(&ports, commande, arguments(a_recipe(copy)), a_box, quantity)
        .await
        .unwrap_or_else(|e| panic!("the quantity: {e:?}"));

    assert_eq!(station.sales_of_recipe(tart).await, before);
    let copied = station.sales_of_recipe(copy).await;
    let on = |channel: Uuid| {
        copied
            .iter()
            .find(|sale| sale.channel_id() == ChannelId::from(channel))
            .expect("a sale of the copy")
    };
    assert_eq!(on(marche).price(), &Amount::of_cents(450));
    assert_eq!(
        on(commande).packaging()[0].quantity_per_piece,
        Ratio::of(3, 1)
    );
}
