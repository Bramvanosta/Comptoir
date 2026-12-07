//! The use cases of the sales in memory (CPT-13.2 AC1 to AC4): the tart sold on Salon de thé,
//! listed among its products and Salon de thé among its channels, its price exact and the sale
//! journaled; the lemonade, an article resold as it is, listed on Marché beside the tart, each
//! told apart by its kind; the tart taken off Marché with its rate and its packaging, each
//! journaled with its value before in one unit; and a price of zero or below, packaging, an
//! article dosed in grams and a recipe whose yield is a mass refused naming the rule, nothing
//! written. Examples of a fictional tea room.

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{
    FixedClock, IdsInOrder, InMemoryFailure, InMemoryWriteUnit, TheseIds, at_once,
};
use comptoir_journal::{
    Actor, ChangeAction, ChangeRecorder, EntryOutcome, FieldChange, WriteFailure,
};
use comptoir_kernel::{Amount, Ratio, Refusal, Unit};
use comptoir_profitability::testing::{
    InMemoryChannels, InMemoryProductsToSell, a_channel, a_channel_id, a_packaging_id, a_sale,
    a_sale_id,
};
use comptoir_profitability::{
    ALREADY_SOLD_MESSAGE, ArticleId, ArticleToSell, ArticleTypeToSell, ChangeSellingPriceRequest,
    ChannelOfAProduct, ChannelsOfProductPorts, DOSED_IN_PIECES_MESSAGE, PACKAGING_MESSAGE,
    PRICE_MESSAGE, Product, ProductOnAChannel, ProductToSell, ProductsOfChannelPorts, RecipeId,
    RecipeToSell, SALE_OBJECT_KIND, SALE_PACKAGING_OBJECT_KIND, Sale, SaleOutcome, SalePorts,
    SellProductPorts, SellProductRequest, StopSellingRequest, YIELD_IN_PIECES_MESSAGE,
    change_selling_price, not_sold_message, read_channels_of_product, read_products_of_channel,
    sell_product, stop_selling, unknown_product_message,
};
use serde_json::{Value, json};
use uuid::Uuid;

type TheUnit = InMemoryWriteUnit<InMemoryChannels>;
type Written<T> = Result<T, Refusal<SaleOutcome>>;
type Entry = (String, String, ChangeAction, Vec<FieldChange>);

fn id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

fn salon() -> comptoir_profitability::ChannelId {
    a_channel_id(1)
}

fn order() -> comptoir_profitability::ChannelId {
    a_channel_id(2)
}

fn market() -> comptoir_profitability::ChannelId {
    a_channel_id(3)
}

fn tart_id() -> RecipeId {
    id(0xe1).into()
}

fn cream_id() -> RecipeId {
    id(0xe2).into()
}

fn lemonade_id() -> ArticleId {
    id(0xc1).into()
}

fn box_id() -> ArticleId {
    id(0xc2).into()
}

fn loose_tea_id() -> ArticleId {
    id(0xc3).into()
}

fn the_tart() -> Product {
    Product::Recipe(tart_id())
}

fn the_lemonade() -> Product {
    Product::Article(lemonade_id())
}

fn tart() -> ProductToSell {
    ProductToSell::Recipe(RecipeToSell {
        id: tart_id(),
        name: "Tartelette citron meringuée".to_string(),
        yield_unit: Unit::Piece,
    })
}

fn lemonade() -> ProductToSell {
    ProductToSell::Article(ArticleToSell {
        id: lemonade_id(),
        name: "Limonade artisanale".to_string(),
        article_type: ArticleTypeToSell::ResoldAsItIs,
        unit: Unit::Piece,
    })
}

/// The products Recipes and Purchasing would give: the tart and the lemonade, counted in pieces;
/// the crème citron, whose yield is a mass; the box, packaging; and a tea resold by the gram.
fn products() -> InMemoryProductsToSell {
    InMemoryProductsToSell::default()
        .holding(tart())
        .holding(lemonade())
        .holding(ProductToSell::Recipe(RecipeToSell {
            id: cream_id(),
            name: "Crème citron".to_string(),
            yield_unit: Unit::Gram,
        }))
        .holding(ProductToSell::Article(ArticleToSell {
            id: box_id(),
            name: "Boîte à tartelette".to_string(),
            article_type: ArticleTypeToSell::Packaging,
            unit: Unit::Piece,
        }))
        .holding(ProductToSell::Article(ArticleToSell {
            id: loose_tea_id(),
            name: "Thé vert en vrac".to_string(),
            article_type: ArticleTypeToSell::ResoldAsItIs,
            unit: Unit::Gram,
        }))
}

/// The channels of the example data, Salon de thé, Commande and Marché, created in that order.
fn the_channels() -> InMemoryChannels {
    InMemoryChannels::holding(&[
        a_channel().with_id(salon()).named("Salon de thé").build(),
        a_channel().with_id(order()).named("Commande").build(),
        a_channel().with_id(market()).named("Marché").build(),
    ])
}

fn a_unit_with(stores: InMemoryChannels) -> TheUnit {
    let recorder = ChangeRecorder::new(
        Arc::new(FixedClock::at(time("2026-12-05T10:00:00Z"))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    );
    InMemoryWriteUnit::new(stores, recorder)
}

fn a_unit() -> TheUnit {
    a_unit_with(the_channels())
}

fn euros(text: &str) -> Amount {
    Amount::parse(text).expect("an amount")
}

fn sell_by(
    unit: &TheUnit,
    actor: Actor,
    number: u16,
    channel_id: comptoir_profitability::ChannelId,
    product: Product,
    price: Amount,
) -> Result<Written<Sale>, WriteFailure<InMemoryFailure>> {
    let ids = TheseIds::new([Uuid::from(a_sale_id(number))]);
    let products = products();
    let ports = SellProductPorts {
        writes: unit,
        products: &products,
        ids: &ids,
    };
    let request = SellProductRequest {
        channel_id,
        product,
        price,
        actor,
    };
    at_once(sell_product(ports, request))
}

fn sell(
    unit: &TheUnit,
    number: u16,
    channel_id: comptoir_profitability::ChannelId,
    product: Product,
    price: &str,
) -> Written<Sale> {
    sell_by(
        unit,
        Actor::Person,
        number,
        channel_id,
        product,
        euros(price),
    )
    .unwrap_or_else(|e| panic!("the unit: {e}"))
}

fn change_price(
    unit: &TheUnit,
    channel_id: comptoir_profitability::ChannelId,
    product: Product,
    price: &str,
) -> Written<Sale> {
    let request = ChangeSellingPriceRequest {
        channel_id,
        product,
        price: euros(price),
        actor: Actor::Person,
    };
    at_once(change_selling_price(SalePorts { writes: unit }, request))
        .unwrap_or_else(|e| panic!("the unit: {e}"))
}

fn stop_by(
    unit: &TheUnit,
    actor: Actor,
    channel_id: comptoir_profitability::ChannelId,
    product: Product,
) -> Result<Written<Sale>, WriteFailure<InMemoryFailure>> {
    let request = StopSellingRequest {
        channel_id,
        product,
        actor,
    };
    at_once(stop_selling(SalePorts { writes: unit }, request))
}

fn stop(
    unit: &TheUnit,
    channel_id: comptoir_profitability::ChannelId,
    product: Product,
) -> Written<Sale> {
    stop_by(unit, Actor::Person, channel_id, product).unwrap_or_else(|e| panic!("the unit: {e}"))
}

fn accepted<T>(written: Written<T>) -> T {
    written.unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

fn products_of(
    unit: &TheUnit,
    channel_id: comptoir_profitability::ChannelId,
) -> Vec<ProductOnAChannel> {
    let products = products();
    let ports = ProductsOfChannelPorts {
        sales: unit,
        products: &products,
    };
    at_once(read_products_of_channel(ports, channel_id)).unwrap_or_else(|e| panic!("the read: {e}"))
}

fn channels_of(unit: &TheUnit, product: Product) -> Vec<ChannelOfAProduct> {
    let ports = ChannelsOfProductPorts {
        channels: unit,
        sales: unit,
    };
    at_once(read_channels_of_product(ports, product)).unwrap_or_else(|e| panic!("the read: {e}"))
}

/// The names of the products of a channel, each with the word of its kind, in their order.
fn named_products(
    unit: &TheUnit,
    channel_id: comptoir_profitability::ChannelId,
) -> Vec<(String, &'static str)> {
    products_of(unit, channel_id)
        .iter()
        .map(|listed| {
            (
                listed.product.name().to_string(),
                listed.sale.product().kind_word(),
            )
        })
        .collect()
}

fn named_channels(unit: &TheUnit, product: Product) -> Vec<String> {
    channels_of(unit, product)
        .iter()
        .map(|listed| listed.channel.name().value().to_string())
        .collect()
}

/// Each entry kept: its kind, its object, its action and its fields.
fn entries(unit: &TheUnit) -> Vec<Entry> {
    unit.recorded()
        .into_iter()
        .map(|recorded| {
            (
                recorded.entry.object_kind().to_string(),
                recorded.entry.object_id().to_string(),
                recorded.entry.action(),
                recorded.entry.fields().to_vec(),
            )
        })
        .collect()
}

fn ratio(numerator: &str, denominator: &str) -> Value {
    json!({ "numerator": numerator, "denominator": denominator })
}

#[test]
fn ac1_the_tart_sold_on_salon_de_the_is_among_its_products_and_salon_de_the_among_its_channels_its_price_exact_and_journaled()
 {
    let unit = a_unit();

    let sold = accepted(sell(&unit, 1, salon(), the_tart(), "6,90"));

    let [listed] = products_of(&unit, salon()).try_into().expect("one product");
    assert_eq!(listed.product, tart());
    assert_eq!(listed.sale, sold);
    assert_eq!(listed.sale.price(), &Amount::of_euros(Ratio::of(69, 10)));
    assert_eq!(listed.sale.vat_rate(), None);
    assert!(listed.sale.packaging().is_empty());
    assert_eq!(named_channels(&unit, the_tart()), ["Salon de thé"]);
    assert_eq!(channels_of(&unit, the_tart())[0].sale, sold);
    assert!(products_of(&unit, market()).is_empty());
    assert_eq!(
        entries(&unit),
        vec![(
            SALE_OBJECT_KIND.to_string(),
            a_sale_id(1).to_string(),
            ChangeAction::Created,
            vec![
                FieldChange::created("channelId", json!(salon().to_string())),
                FieldChange::created("productKind", json!("recipe")),
                FieldChange::created("productId", json!(tart_id().to_string())),
                FieldChange::created("price", ratio("69", "10")),
                FieldChange::created("vatRate", Value::Null),
            ],
        )]
    );
}

#[test]
fn ac1_the_channels_of_a_product_are_in_the_order_they_were_created_and_its_price_changes_journaled()
 {
    let unit = a_unit();
    accepted(sell(&unit, 1, market(), the_tart(), "7,20"));
    accepted(sell(&unit, 2, salon(), the_tart(), "6,90"));
    accepted(sell(&unit, 3, order(), the_tart(), "6,50"));

    let changed = accepted(change_price(&unit, market(), the_tart(), "7,50"));
    let unchanged = accepted(change_price(&unit, salon(), the_tart(), "6,9"));

    assert_eq!(
        named_channels(&unit, the_tart()),
        ["Salon de thé", "Commande", "Marché"]
    );
    assert_eq!(changed.price(), &euros("7,50"));
    assert_eq!(unchanged.price(), &euros("6,90"));
    let prices: Vec<Amount> = channels_of(&unit, the_tart())
        .iter()
        .map(|listed| listed.sale.price().clone())
        .collect();
    assert_eq!(prices, [euros("6,90"), euros("6,50"), euros("7,50")]);
    let recorded = entries(&unit);
    assert_eq!(recorded.len(), 4, "three sales and one change of a price");
    assert_eq!(
        recorded[3],
        (
            SALE_OBJECT_KIND.to_string(),
            a_sale_id(1).to_string(),
            ChangeAction::Changed,
            vec![FieldChange::changed(
                "price",
                ratio("36", "5"),
                ratio("15", "2")
            )],
        )
    );
}

#[test]
fn ac2_the_lemonade_resold_as_it_is_is_listed_on_marche_beside_the_tart_each_told_apart_by_its_kind()
 {
    let unit = a_unit();
    accepted(sell(&unit, 1, market(), the_tart(), "7,20"));

    let sold = accepted(sell(&unit, 2, market(), the_lemonade(), "3,00"));

    assert_eq!(sold.price(), &Amount::of_cents(300));
    assert_eq!(
        named_products(&unit, market()),
        [
            ("Limonade artisanale".to_string(), "article"),
            ("Tartelette citron meringuée".to_string(), "recipe"),
        ]
    );
    let listed = products_of(&unit, market());
    assert_eq!(listed[0].product, lemonade());
    assert!(matches!(listed[0].product, ProductToSell::Article(_)));
    assert!(matches!(listed[1].product, ProductToSell::Recipe(_)));
    assert_eq!(named_channels(&unit, the_lemonade()), ["Marché"]);
    let (kind, _, action, fields) = &entries(&unit)[1];
    assert_eq!(
        (kind.as_str(), *action),
        (SALE_OBJECT_KIND, ChangeAction::Created)
    );
    assert_eq!(
        fields[1..3],
        [
            FieldChange::created("productKind", json!("article")),
            FieldChange::created("productId", json!(lemonade_id().to_string())),
        ]
    );
}

/// The tart on Marché at 7,20 € with a VAT rate of 10 % of its own and one box per piece, and on
/// Salon de thé at 6,90 €, as CPT-13.3 and CPT-13.4 will give them.
fn the_tart_on_the_market_with_its_rate_and_its_box() -> TheUnit {
    a_unit_with(
        the_channels().selling(&[
            a_sale()
                .with_id(a_sale_id(1))
                .of(the_tart())
                .on(market())
                .at(euros("7,20"))
                .with_vat_rate(Ratio::of(10, 1))
                .packed_in(a_packaging_id(1), box_id(), Ratio::of(1, 1))
                .build(),
            a_sale()
                .with_id(a_sale_id(2))
                .of(the_tart())
                .on(salon())
                .at(euros("6,90"))
                .build(),
        ]),
    )
}

#[test]
fn ac3_the_tart_taken_off_marche_leaves_neither_its_packaging_nor_its_rate_and_the_journal_holds_each_with_its_value_before()
 {
    let unit = the_tart_on_the_market_with_its_rate_and_its_box();

    let stopped = accepted(stop(&unit, market(), the_tart()));

    assert_eq!(stopped.vat_rate(), Some(&Ratio::of(10, 1)));
    assert!(products_of(&unit, market()).is_empty());
    assert_eq!(named_channels(&unit, the_tart()), ["Salon de thé"]);
    let sold_again = accepted(sell(&unit, 3, market(), the_tart(), "7,20"));
    assert_eq!(sold_again.vat_rate(), None, "no rate is left behind");
    assert!(
        sold_again.packaging().is_empty(),
        "no packaging is left behind"
    );
    let recorded = entries(&unit);
    assert_eq!(
        recorded[..2],
        [
            (
                SALE_PACKAGING_OBJECT_KIND.to_string(),
                a_packaging_id(1).to_string(),
                ChangeAction::Deleted,
                vec![
                    FieldChange::deleted("saleId", json!(a_sale_id(1).to_string())),
                    FieldChange::deleted("articleId", json!(box_id().to_string())),
                    FieldChange::deleted("quantityPerPiece", ratio("1", "1")),
                ],
            ),
            (
                SALE_OBJECT_KIND.to_string(),
                a_sale_id(1).to_string(),
                ChangeAction::Deleted,
                vec![
                    FieldChange::deleted("channelId", json!(market().to_string())),
                    FieldChange::deleted("productKind", json!("recipe")),
                    FieldChange::deleted("productId", json!(tart_id().to_string())),
                    FieldChange::deleted("price", ratio("36", "5")),
                    FieldChange::deleted("vatRate", ratio("10", "1")),
                ],
            ),
        ]
    );
}

#[test]
fn ac3_a_stop_whose_entries_are_refused_keeps_the_sale_with_its_rate_and_its_packaging() {
    let unit = the_tart_on_the_market_with_its_rate_and_its_box();
    let before = products_of(&unit, market());
    let nameless = Actor::Assistant {
        name: "  ".to_string(),
    };

    let stopping = stop_by(&unit, nameless, market(), the_tart());

    let Err(WriteFailure::Refused(refusal)) = stopping else {
        panic!("the stop was not refused its entries: {stopping:?}");
    };
    assert_eq!(refusal.outcome, EntryOutcome::EmptyText);
    assert_eq!(products_of(&unit, market()), before);
    assert_eq!(before[0].sale.packaging().len(), 1);
    assert!(unit.recorded().is_empty());
}

#[test]
fn ac4_a_price_of_zero_or_below_is_refused_on_the_price_and_nothing_is_written() {
    let unit = a_unit();
    accepted(sell(&unit, 1, market(), the_tart(), "7,20"));
    let recorded = unit.recorded().len();

    for price in ["0", "0,00", "-6,90"] {
        let refusal = sell(&unit, 2, salon(), the_tart(), price).expect_err("refused");
        assert_eq!(refusal.outcome, SaleOutcome::InvalidPrice);
        assert_eq!(refusal.message, PRICE_MESSAGE);
        let refusal = change_price(&unit, market(), the_tart(), price).expect_err("refused");
        assert_eq!(refusal.outcome, SaleOutcome::InvalidPrice);
    }

    assert_eq!(named_channels(&unit, the_tart()), ["Marché"]);
    assert_eq!(
        channels_of(&unit, the_tart())[0].sale.price(),
        &euros("7,20")
    );
    assert_eq!(unit.recorded().len(), recorded);
}

#[test]
fn ac4_packaging_an_article_dosed_in_grams_and_a_recipe_whose_yield_is_a_mass_are_refused_naming_the_rule()
 {
    let unit = a_unit();
    let cases = [
        (
            Product::Article(box_id()),
            SaleOutcome::ArticleIsPackaging,
            format!(
                "the article \"Boîte à tartelette\" cannot be sold on a channel: {PACKAGING_MESSAGE}"
            ),
        ),
        (
            Product::Article(loose_tea_id()),
            SaleOutcome::NotCountedInPieces,
            format!(
                "the article \"Thé vert en vrac\" cannot be sold on a channel: {DOSED_IN_PIECES_MESSAGE}"
            ),
        ),
        (
            Product::Recipe(cream_id()),
            SaleOutcome::NotCountedInPieces,
            format!(
                "the recipe \"Crème citron\" cannot be sold on a channel: {YIELD_IN_PIECES_MESSAGE}"
            ),
        ),
    ];

    for (product, outcome, message) in cases {
        let refusal = sell(&unit, 1, market(), product, "3,00").expect_err("refused");
        assert_eq!((refusal.outcome, refusal.message), (outcome, message));
        assert!(channels_of(&unit, product).is_empty());
    }
    assert!(products_of(&unit, market()).is_empty());
    assert!(unit.recorded().is_empty());
}

#[test]
fn a_product_sold_twice_on_a_channel_unknown_or_not_sold_there_is_refused_and_nothing_is_written() {
    let unit = a_unit();
    accepted(sell(&unit, 1, market(), the_tart(), "7,20"));
    let recorded = unit.recorded().len();
    let unknown_channel = a_channel_id(9);
    let unknown_recipe = Product::Recipe(id(0xe9).into());

    let twice = sell(&unit, 2, market(), the_tart(), "6,90").expect_err("sold there");
    let nowhere = sell(&unit, 2, unknown_channel, the_tart(), "6,90").expect_err("no channel");
    let nothing = sell(&unit, 2, market(), unknown_recipe, "6,90").expect_err("no recipe");
    let not_sold_change = change_price(&unit, salon(), the_tart(), "6,90").expect_err("not sold");
    let not_sold_stop = stop(&unit, salon(), the_tart()).expect_err("not sold");

    assert_eq!(
        (twice.outcome, twice.message.as_str()),
        (SaleOutcome::AlreadySold, ALREADY_SOLD_MESSAGE)
    );
    assert_eq!(nowhere.outcome, SaleOutcome::UnknownChannel);
    assert_eq!(nothing.outcome, SaleOutcome::UnknownProduct);
    assert_eq!(nothing.message, unknown_product_message(unknown_recipe));
    for refusal in [not_sold_change, not_sold_stop] {
        assert_eq!(refusal.outcome, SaleOutcome::NotSold);
        assert_eq!(refusal.message, not_sold_message(salon(), the_tart()));
    }
    assert_eq!(named_channels(&unit, the_tart()), ["Marché"]);
    assert_eq!(unit.recorded().len(), recorded);
}
