//! The sales of a recipe copied onto its copy, in memory (CPT-13.6 AC1 to AC4): the tart sold on
//! Salon de thé, Commande and Marché, given 10 % of its own on Marché and the box as packaging on
//! Commande and Marché, copied onto the copy in a unit the caller runs, as the duplication of
//! Recipes runs it; the copy sold on the three at the same prices, with the same rate and the same
//! packaging, each sale and each packaging journaled with the person at the station; the copy
//! then changed apart from the tart; and a tart sold nowhere, or a copy refused, keeping nothing.
//! Examples of a fictional tea room.

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit, TheseIds, at_once};
use comptoir_journal::{
    Actor, ChangeAction, ChangeRecorder, Entries, FieldChange, Outcome, WriteUnit,
};
use comptoir_kernel::{Amount, Ratio, Refusal, Unit};
use comptoir_profitability::testing::{
    InMemoryChannels, InMemoryProductsToSell, InMemoryVenue, a_channel, a_channel_id,
    a_packaging_id, a_sale, a_sale_id, a_venue,
};
use comptoir_profitability::{
    ArticleId, ArticleToSell, ArticleTypeToSell, ChangePackagingQuantityRequest,
    ChangeSellingPriceRequest, ChannelId, ChannelsOfProductPorts, Product, ProductToSell, RecipeId,
    RecipeToSell, SALE_OBJECT_KIND, SALE_PACKAGING_OBJECT_KIND, Sale, SaleOutcome, SalePorts,
    VatRateOnAChannel, VatRatePorts, change_packaging_quantity, change_selling_price,
    copy_sales_in_a_unit, read_channels_of_product, read_product_vat_rate, unknown_product_message,
};
use serde_json::{Value, json};
use uuid::Uuid;

type TheUnit = InMemoryWriteUnit<InMemoryChannels>;
type Copied = Result<Vec<Sale>, Refusal<SaleOutcome>>;
type Entry = (String, String, ChangeAction, Vec<FieldChange>);

fn id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

fn salon() -> ChannelId {
    a_channel_id(1)
}

fn order() -> ChannelId {
    a_channel_id(2)
}

fn market() -> ChannelId {
    a_channel_id(3)
}

fn tart_id() -> RecipeId {
    id(0xe1).into()
}

fn copy_id() -> RecipeId {
    id(0xf1).into()
}

fn box_id() -> ArticleId {
    id(0xc2).into()
}

fn the_tart() -> Product {
    Product::Recipe(tart_id())
}

fn the_copy() -> Product {
    Product::Recipe(copy_id())
}

fn euros(text: &str) -> Amount {
    Amount::parse(text).expect("an amount")
}

fn percent(text: &str) -> Ratio {
    Ratio::parse(text).expect("a rate")
}

fn a_recipe(id: RecipeId, name: &str) -> ProductToSell {
    ProductToSell::Recipe(RecipeToSell {
        id,
        name: name.to_string(),
        yield_unit: Unit::Piece,
    })
}

fn the_box(article_type: ArticleTypeToSell) -> ProductToSell {
    ProductToSell::Article(ArticleToSell {
        id: box_id(),
        name: "Boîte à tartelette".to_string(),
        article_type,
        unit: Unit::Piece,
    })
}

/// The products Recipes and Purchasing would give: the tart, its copy as the unit that duplicates
/// it keeps it, both counted in pieces, and the box, packaging.
fn products() -> InMemoryProductsToSell {
    InMemoryProductsToSell::default()
        .holding(a_recipe(tart_id(), "Tartelette citron meringuée"))
        .holding(a_recipe(copy_id(), "Tartelette citron meringuée (copie)"))
        .holding(the_box(ArticleTypeToSell::Packaging))
}

/// The tart at 3,50 € on Salon de thé, 4,20 € on Commande with the box, and 4,00 € on Marché with
/// 10 % of its own and the box at two per piece.
fn the_tart_sold() -> Vec<Sale> {
    vec![
        a_sale()
            .with_id(a_sale_id(1))
            .of(the_tart())
            .on(salon())
            .at(euros("3,50"))
            .build(),
        a_sale()
            .with_id(a_sale_id(2))
            .of(the_tart())
            .on(order())
            .at(euros("4,20"))
            .packed_in(a_packaging_id(1), box_id(), Ratio::from(1))
            .build(),
        a_sale()
            .with_id(a_sale_id(3))
            .of(the_tart())
            .on(market())
            .at(euros("4,00"))
            .with_vat_rate(percent("10"))
            .packed_in(a_packaging_id(2), box_id(), Ratio::from(2))
            .build(),
    ]
}

fn recorder() -> ChangeRecorder {
    ChangeRecorder::new(
        Arc::new(FixedClock::at(time("2026-12-05T10:00:00Z"))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    )
}

/// The channels of the example data, created in the order Salon de thé, Commande, Marché, each at
/// 5,5 % by default, selling what is given.
fn a_unit_selling(sales: &[Sale]) -> TheUnit {
    let channels = [
        (salon(), "Salon de thé"),
        (order(), "Commande"),
        (market(), "Marché"),
    ]
    .map(|(id, name)| {
        a_channel()
            .with_id(id)
            .named(name)
            .with_vat_rate(percent("5,5"))
            .build()
    });
    InMemoryWriteUnit::new(
        InMemoryChannels::holding(&channels).selling(sales),
        recorder(),
    )
}

/// The identifiers of the copies: a sale, then each of its packaging, in the order of the names of
/// the channels, Commande, Marché, Salon de thé.
fn copy_ids() -> [Uuid; 5] {
    [0xa1, 0xa2, 0xa3, 0xa4, 0xa5].map(id)
}

/// The sales of the tart copied onto the copy in one unit, by the person at the station, the unit
/// undone on a refusal as the duplication undoes it.
fn copy_with(unit: &TheUnit, products: &InMemoryProductsToSell) -> Copied {
    let ids = TheseIds::new(copy_ids());
    let work = async |stores: &mut InMemoryChannels, entries: &mut Entries| {
        let copied =
            copy_sales_in_a_unit(stores, entries, products, &ids, the_tart(), the_copy()).await?;
        Ok(match copied {
            Ok(sales) => Outcome::Commit(Ok(sales)),
            Err(refusal) => Outcome::Undo(Err(refusal)),
        })
    };
    at_once(unit.run(&Actor::Person, work)).unwrap_or_else(|e| panic!("the unit: {e}"))
}

fn copy(unit: &TheUnit) -> Copied {
    copy_with(unit, &products())
}

fn accepted<T, O>(written: Result<T, Refusal<O>>) -> T {
    written.unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// The channels a product is sold on, in the order they were created, each with its price.
fn sold_at(unit: &TheUnit, product: Product) -> Vec<(String, Amount)> {
    let ports = ChannelsOfProductPorts {
        channels: unit,
        sales: unit,
    };
    let channels =
        at_once(read_channels_of_product(ports, product)).unwrap_or_else(|e| panic!("{e}"));
    channels
        .into_iter()
        .map(|listed| {
            let name = listed.channel.name().value().to_string();
            (name, listed.sale.price().clone())
        })
        .collect()
}

fn sale_of(unit: &TheUnit, product: Product, channel_id: ChannelId) -> Sale {
    let ports = ChannelsOfProductPorts {
        channels: unit,
        sales: unit,
    };
    let channels =
        at_once(read_channels_of_product(ports, product)).unwrap_or_else(|e| panic!("{e}"));
    channels
        .into_iter()
        .find(|listed| listed.channel.id() == channel_id)
        .map(|listed| listed.sale)
        .expect("a sale on the channel")
}

fn rate_of(unit: &TheUnit, product: Product, channel_id: ChannelId) -> VatRateOnAChannel {
    let venue = InMemoryWriteUnit::new(InMemoryVenue::holding(a_venue().build()), recorder());
    let ports = VatRatePorts {
        venue: &venue,
        channels: unit,
        sales: unit,
    };
    let read = at_once(read_product_vat_rate(ports, channel_id, product));
    accepted(read.unwrap_or_else(|e| panic!("the read: {e}"))).rate
}

/// The articles of the packaging of a product on a channel, each with its quantity per piece.
fn packaging_of(
    unit: &TheUnit,
    product: Product,
    channel_id: ChannelId,
) -> Vec<(ArticleId, Ratio)> {
    let sale = sale_of(unit, product, channel_id);
    sale.packaging()
        .iter()
        .map(|packed| (packed.article_id, packed.quantity_per_piece.clone()))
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

fn sale_created(sale: Uuid, channel_id: ChannelId, price: Value, rate: Value) -> Entry {
    (
        SALE_OBJECT_KIND.to_string(),
        sale.to_string(),
        ChangeAction::Created,
        vec![
            FieldChange::created("channelId", json!(channel_id.to_string())),
            FieldChange::created("productKind", json!("recipe")),
            FieldChange::created("productId", json!(copy_id().to_string())),
            FieldChange::created("price", price),
            FieldChange::created("vatRate", rate),
        ],
    )
}

fn packaging_created(packaging: Uuid, sale: Uuid, quantity: &str) -> Entry {
    (
        SALE_PACKAGING_OBJECT_KIND.to_string(),
        packaging.to_string(),
        ChangeAction::Created,
        vec![
            FieldChange::created("saleId", json!(sale.to_string())),
            FieldChange::created("articleId", json!(box_id().to_string())),
            FieldChange::created("quantityPerPiece", ratio(quantity, "1")),
        ],
    )
}

#[test]
fn ac1_the_copy_of_the_tart_is_sold_on_the_three_channels_at_the_same_prices_each_sale_journaled_by_the_person_at_the_station()
 {
    let unit = a_unit_selling(&the_tart_sold());

    let copied = accepted(copy(&unit));

    let expected = vec![
        ("Salon de thé".to_string(), euros("3,50")),
        ("Commande".to_string(), euros("4,20")),
        ("Marché".to_string(), euros("4,00")),
    ];
    assert_eq!(sold_at(&unit, the_copy()), expected);
    assert_eq!(sold_at(&unit, the_tart()), expected);
    assert_eq!(copied.len(), 3);
    assert!(
        copied
            .iter()
            .all(|sale| sale.product() == the_copy() && !the_tart_sold().contains(sale))
    );
    let [order_sale, order_box, market_sale, market_box, salon_sale] = copy_ids();
    assert_eq!(
        entries(&unit),
        vec![
            sale_created(order_sale, order(), ratio("21", "5"), Value::Null),
            packaging_created(order_box, order_sale, "1"),
            sale_created(market_sale, market(), ratio("4", "1"), ratio("10", "1")),
            packaging_created(market_box, market_sale, "2"),
            sale_created(salon_sale, salon(), ratio("7", "2"), Value::Null),
        ]
    );
    for recorded in unit.recorded() {
        assert_eq!(recorded.entry.actor(), &Actor::Person);
        assert_eq!(recorded.entry.station(), example_station());
    }
}

#[test]
fn ac2_the_copy_has_the_rate_of_its_own_on_marche_and_the_box_on_commande_and_marche_and_the_default_rate_elsewhere()
 {
    let unit = a_unit_selling(&the_tart_sold());

    accepted(copy(&unit));

    assert_eq!(
        rate_of(&unit, the_copy(), market()),
        VatRateOnAChannel::OfItsOwn(percent("10"))
    );
    for channel_id in [salon(), order()] {
        assert_eq!(
            rate_of(&unit, the_copy(), channel_id),
            VatRateOnAChannel::FromTheChannel(percent("5,5"))
        );
    }
    assert_eq!(
        packaging_of(&unit, the_copy(), order()),
        [(box_id(), Ratio::from(1))]
    );
    assert_eq!(
        packaging_of(&unit, the_copy(), market()),
        [(box_id(), Ratio::from(2))]
    );
    assert!(packaging_of(&unit, the_copy(), salon()).is_empty());
}

#[test]
fn ac3_a_change_of_the_price_or_of_the_packaging_of_the_copy_leaves_the_tart_as_it_was() {
    let unit = a_unit_selling(&the_tart_sold());
    accepted(copy(&unit));
    let before = the_tart_sold();

    let price = ChangeSellingPriceRequest {
        channel_id: market(),
        product: the_copy(),
        price: euros("4,50"),
        actor: Actor::Person,
    };
    accepted(
        at_once(change_selling_price(SalePorts { writes: &unit }, price))
            .unwrap_or_else(|e| panic!("the unit: {e}")),
    );
    let quantity = ChangePackagingQuantityRequest {
        channel_id: order(),
        product: the_copy(),
        article_id: box_id(),
        quantity_per_piece: Ratio::from(3),
        actor: Actor::Person,
    };
    accepted(
        at_once(change_packaging_quantity(
            SalePorts { writes: &unit },
            quantity,
        ))
        .unwrap_or_else(|e| panic!("the unit: {e}")),
    );

    assert_eq!(sale_of(&unit, the_copy(), market()).price(), &euros("4,50"));
    assert_eq!(
        packaging_of(&unit, the_copy(), order()),
        [(box_id(), Ratio::from(3))]
    );
    for (sale, channel_id) in before.iter().zip([salon(), order(), market()]) {
        assert_eq!(&sale_of(&unit, the_tart(), channel_id), sale);
    }
}

#[test]
fn ac4_a_tart_sold_on_no_channel_gives_a_copy_sold_on_none_and_journals_nothing() {
    let unit = a_unit_selling(&[]);

    let copied = accepted(copy(&unit));

    assert!(copied.is_empty());
    assert!(sold_at(&unit, the_copy()).is_empty());
    assert!(entries(&unit).is_empty());
}

#[test]
fn ac4_a_copy_unknown_to_recipes_is_refused_and_the_unit_keeps_no_sale_and_no_entry() {
    let unit = a_unit_selling(&the_tart_sold());
    let without_the_copy = InMemoryProductsToSell::default()
        .holding(a_recipe(tart_id(), "Tartelette citron meringuée"))
        .holding(the_box(ArticleTypeToSell::Packaging));

    let refused = copy_with(&unit, &without_the_copy);

    let refusal = refused.expect_err("a refusal");
    assert_eq!(refusal.outcome, SaleOutcome::UnknownProduct);
    assert_eq!(refusal.message, unknown_product_message(the_copy()));
    assert!(sold_at(&unit, the_copy()).is_empty());
    assert!(entries(&unit).is_empty());
}

#[test]
fn ac4_a_copy_refused_after_a_first_sale_kept_in_the_unit_keeps_neither_once_the_unit_is_undone() {
    // Commande, copied first, has no packaging here; Marché, copied next, is packed with the box,
    // which is no longer packaging: the sale of Commande is kept in the unit before the refusal,
    // and undone with it.
    let sales = [
        a_sale()
            .with_id(a_sale_id(2))
            .of(the_tart())
            .on(order())
            .at(euros("4,20"))
            .build(),
        a_sale()
            .with_id(a_sale_id(3))
            .of(the_tart())
            .on(market())
            .at(euros("4,00"))
            .packed_in(a_packaging_id(2), box_id(), Ratio::from(2))
            .build(),
    ];
    let unit = a_unit_selling(&sales);
    let products = products().holding(the_box(ArticleTypeToSell::Ingredient));

    let refused = copy_with(&unit, &products).map_err(|refusal| refusal.outcome);

    assert_eq!(refused, Err(SaleOutcome::NotPackaging));
    assert!(sold_at(&unit, the_copy()).is_empty());
    assert!(entries(&unit).is_empty());
}
