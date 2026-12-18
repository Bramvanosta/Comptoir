//! The contract of the sales: their repository and their read, a sale with its VAT rate of its
//! own and its packaging, and their writes with their entries through the use cases (CPT-13.2 to
//! CPT-13.4, CPT-13.7). Examples of a fictional tea room.

use std::marker::PhantomData;

use comptoir_journal::testing::TheseIds;
use comptoir_journal::{
    Actor, ChangeAction, Entries, FieldChange, ObjectChange, Outcome, WriteFailure, WriteUnit,
};
use comptoir_kernel::{Amount, Ratio, RatioWireForm, Refusal, Unit};
use serde_json::{Value, json};
use uuid::Uuid;

use super::channels::of_forty_digits;
use super::{SalesHarness, recorder};
use crate::testing::{a_channel, a_channel_id, a_packaging_id, a_sale, a_sale_id};
use crate::{
    AddPackagingPorts, AddPackagingRequest, ArticleId, ArticleToSell, ArticleTypeToSell,
    CHANNEL_OBJECT_KIND, ChangePackagingQuantityRequest, ChangeSellingPriceRequest, Channel,
    ChannelAddition, ChannelId, ChannelReading, ChannelRemoval, ChannelRepository,
    DeleteChannelOutcome, DeleteChannelPorts, DeleteChannelRequest, Packaging, PackagingAddition,
    Product, ProductToSell, ProductsToSell, RecipeId, RecipeToSell, RemovePackagingRequest,
    SALE_OBJECT_KIND, SALE_PACKAGING_OBJECT_KIND, Sale, SaleAddition, SaleOutcome, SalePorts,
    SaleReading, SaleRepository, SellProductPorts, SellProductRequest, SetProductVatRateRequest,
    StopSellingRequest, add_packaging, change_packaging_quantity, change_selling_price,
    delete_channel, remove_packaging, sell_product, set_product_vat_rate, stop_selling,
};

type Written<T> = Result<T, Refusal<SaleOutcome>>;
type Entry = (String, String, ChangeAction);

fn id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

fn tea_room() -> ChannelId {
    a_channel_id(1)
}

fn market() -> ChannelId {
    a_channel_id(2)
}

fn tart_id() -> RecipeId {
    id(0x0e01).into()
}

fn lemonade_id() -> ArticleId {
    id(0x0a01).into()
}

/// The box, whose identifier is after the paper's, so that an order by identifier is not the
/// order the packaging was added in.
fn box_id() -> ArticleId {
    id(0x0a03).into()
}

fn paper_id() -> ArticleId {
    id(0x0a02).into()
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
        name: "Tartelette citron exemple".to_string(),
        yield_unit: Unit::Piece,
    })
}

fn lemonade() -> ProductToSell {
    ProductToSell::Article(ArticleToSell {
        id: lemonade_id(),
        name: "Limonade exemple".to_string(),
        article_type: ArticleTypeToSell::ResoldAsItIs,
        unit: Unit::Piece,
    })
}

fn the_box() -> ProductToSell {
    ProductToSell::Article(ArticleToSell {
        id: box_id(),
        name: "Boîte exemple".to_string(),
        article_type: ArticleTypeToSell::Packaging,
        unit: Unit::Piece,
    })
}

fn the_paper() -> ProductToSell {
    ProductToSell::Article(ArticleToSell {
        id: paper_id(),
        name: "Papier exemple".to_string(),
        article_type: ArticleTypeToSell::Packaging,
        unit: Unit::Gram,
    })
}

/// The products Recipes and Purchasing give the use cases, as they keep them, whatever the error
/// of the stores: they read nothing of the stores, where the app crate's read the recipes and the
/// articles.
struct TheProducts<E>(Vec<ProductToSell>, PhantomData<E>);

impl<S, E> ProductsToSell<S> for TheProducts<E> {
    type Error = E;

    async fn find_product_to_sell(
        &self,
        _: &mut S,
        product: Product,
    ) -> Result<Option<ProductToSell>, E> {
        Ok(self
            .0
            .iter()
            .find(|kept| kept.product() == product)
            .cloned())
    }
}

/// The person at the station, who sells the products.
fn the_person() -> Actor {
    Actor::Person
}

/// A store with the tea room and the market, the tart, the lemonade, the box and the paper kept by
/// Recipes and Purchasing.
async fn harness<H: SalesHarness>() -> H {
    let harness = H::new(recorder()).await;
    for product in [tart(), lemonade(), the_box(), the_paper()] {
        harness.keep_product(&product).await;
    }
    let channels = [
        a_channel()
            .with_id(tea_room())
            .named("Salon de thé")
            .build(),
        a_channel().with_id(market()).named("Marché").build(),
    ];
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        for channel in &channels {
            stores.add_channel(channel).await?;
        }
        Ok(())
    })
    .await;
    harness
}

fn products<H: SalesHarness>() -> TheProducts<H::Error> {
    TheProducts(
        vec![tart(), lemonade(), the_box(), the_paper()],
        PhantomData,
    )
}

/// What a unit of a case of the repository records, since a unit keeps no write without one.
fn an_example_write() -> ObjectChange {
    ObjectChange {
        object_kind: SALE_OBJECT_KIND.to_string(),
        object_id: a_sale_id(1).to_string(),
        action: ChangeAction::Changed,
        fields: vec![FieldChange::changed("example", json!(0), json!(1))],
    }
}

/// Runs a work of the store in a unit that commits it with the example entry.
async fn in_a_unit<H: SalesHarness, R>(
    harness: &H,
    work: impl AsyncFnOnce(&mut H::Stores) -> Result<R, H::Error>,
) -> R {
    let actor = the_person();
    let unit = harness.unit().run(
        &actor,
        async |stores: &mut H::Stores, entries: &mut Entries| {
            let value = work(stores).await?;
            entries.record(an_example_write());
            Ok(Outcome::Commit(value))
        },
    );
    unit.await.unwrap_or_else(|e| panic!("the unit: {e}"))
}

/// The sales of a channel, read outside any unit, in the order of their identifiers: the read
/// promises none.
async fn on<H: SalesHarness>(harness: &H, channel_id: ChannelId) -> Vec<Sale> {
    let read = harness.unit().sales_on_channel(channel_id).await;
    let mut sales = read.unwrap_or_else(|e| panic!("the sales of the channel: {e}"));
    sales.sort_by_key(|sale| Uuid::from(sale.id()));
    sales
}

/// The sales of a product, read outside any unit, in the order of their identifiers.
async fn of<H: SalesHarness>(harness: &H, product: Product) -> Vec<Sale> {
    let read = harness.unit().sales_of_product(product).await;
    let mut sales = read.unwrap_or_else(|e| panic!("the sales of the product: {e}"));
    sales.sort_by_key(|sale| Uuid::from(sale.id()));
    sales
}

/// The sale of the product on the channel, read in a unit as for a change.
async fn for_a_change<H: SalesHarness>(
    harness: &H,
    channel_id: ChannelId,
    product: Product,
) -> Option<Sale> {
    in_a_unit(harness, async |stores: &mut H::Stores| {
        stores.find_sale_for_change(channel_id, product).await
    })
    .await
}

/// Each entry kept after the first `from`: its kind, its object and its action, in the order of
/// their recording, each made by the person.
async fn journaled<H: SalesHarness>(harness: &H, from: usize) -> Vec<Entry> {
    let recorded = harness.recorded().await;
    recorded[from..]
        .iter()
        .map(|r| {
            assert_eq!(r.entry.actor(), &the_person());
            (
                r.entry.object_kind().to_string(),
                r.entry.object_id().to_string(),
                r.entry.action(),
            )
        })
        .collect()
}

fn whole(number: i64) -> Ratio {
    Ratio::of(number, 1)
}

/// The tart on the market at 6,90 € and 10 % of its own, packed in the paper, then the box, under
/// identifiers in the other order.
fn the_tart_on_the_market() -> Sale {
    a_sale()
        .with_id(a_sale_id(2))
        .of(the_tart())
        .on(market())
        .at(Amount::of_cents(690))
        .with_vat_rate(whole(10))
        .packed_in(a_packaging_id(2), paper_id(), Ratio::of(5, 1))
        .packed_in(a_packaging_id(1), box_id(), whole(1))
        .build()
}

fn the_lemonade_on_the_market() -> Sale {
    a_sale()
        .with_id(a_sale_id(3))
        .of(the_lemonade())
        .on(market())
        .at(Amount::of_cents(300))
        .build()
}

fn the_tart_in_the_tea_room() -> Sale {
    a_sale()
        .with_id(a_sale_id(1))
        .of(the_tart())
        .on(tea_room())
        .at(Amount::of_cents(650))
        .build()
}

async fn the_three_sales<H: SalesHarness>(harness: &H) {
    let sales = [
        the_tart_on_the_market(),
        the_lemonade_on_the_market(),
        the_tart_in_the_tea_room(),
    ];
    let additions = in_a_unit(harness, async |stores: &mut H::Stores| {
        let mut additions = Vec::new();
        for sale in &sales {
            additions.push(stores.add_sale(sale).await?);
        }
        Ok(additions)
    })
    .await;
    assert_eq!(additions, [SaleAddition::Added; 3]);
}

// The repository of the sales.

/// No sale is kept before one is added, read by its channel, by its product and as for a change.
pub async fn reads_no_sale_before_one_is_added<H: SalesHarness>() {
    let harness = harness::<H>().await;

    assert_eq!(on(&harness, market()).await, []);
    assert_eq!(of(&harness, the_tart()).await, []);
    assert_eq!(for_a_change(&harness, market(), the_tart()).await, None);
}

/// Keeps sales with their rate of their own or none and their packaging in the order it was
/// given, and reads each back by its channel, by its product and as for a change; a channel or a
/// product none sells reads none.
pub async fn keeps_a_sale_with_its_rate_and_its_packaging_in_their_order_and_reads_it_by_its_channel_and_its_product<
    H: SalesHarness,
>() {
    let harness = harness::<H>().await;

    the_three_sales(&harness).await;

    assert_eq!(
        on(&harness, market()).await,
        [the_tart_on_the_market(), the_lemonade_on_the_market()]
    );
    assert_eq!(on(&harness, tea_room()).await, [the_tart_in_the_tea_room()]);
    assert_eq!(
        of(&harness, the_tart()).await,
        [the_tart_in_the_tea_room(), the_tart_on_the_market()]
    );
    assert_eq!(
        of(&harness, the_lemonade()).await,
        [the_lemonade_on_the_market()]
    );
    assert_eq!(
        for_a_change(&harness, market(), the_tart()).await,
        Some(the_tart_on_the_market())
    );
    assert_eq!(on(&harness, a_channel_id(9)).await, []);
    assert_eq!(of(&harness, Product::Article(box_id())).await, []);
    assert_eq!(
        for_a_change(&harness, tea_room(), the_lemonade()).await,
        None
    );
}

/// The names of the channels read in a unit as for a change, in the order of their names: the read
/// promises none.
async fn named_for_a_change<H: SalesHarness>(
    harness: &H,
    read: impl AsyncFnOnce(&mut H::Stores) -> Result<Vec<Channel>, H::Error>,
) -> Vec<String> {
    let channels = in_a_unit(harness, read).await;
    let mut names: Vec<String> = channels
        .iter()
        .map(|channel| channel.name().value().to_string())
        .collect();
    names.sort();
    names
}

/// CPT-13.9: the channels a product has a price on, and those an article packs a product on, read
/// in a unit as for a change, each once however many products it packs there; none for a product
/// sold nowhere or an article that packs nothing.
pub async fn reads_the_channels_a_product_is_sold_on_and_an_article_packs_on_each_once_inside_a_unit<
    H: SalesHarness,
>() {
    let harness = harness::<H>().await;
    the_three_sales(&harness).await;
    let the_box_on_the_lemonade = Packaging {
        id: a_packaging_id(3),
        article_id: box_id(),
        quantity_per_piece: whole(1),
    };
    let added = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores
            .add_packaging(the_lemonade_on_the_market().id(), &the_box_on_the_lemonade)
            .await
    })
    .await;
    assert_eq!(added, PackagingAddition::Added);

    let selling = async |product: Product| {
        named_for_a_change(&harness, async |stores: &mut H::Stores| {
            stores.channels_selling_for_change(product).await
        })
        .await
    };
    let packing = async |article_id: ArticleId| {
        named_for_a_change(&harness, async |stores: &mut H::Stores| {
            stores.channels_packed_with_for_change(article_id).await
        })
        .await
    };
    assert_eq!(selling(the_tart()).await, ["Marché", "Salon de thé"]);
    assert_eq!(selling(the_lemonade()).await, ["Marché"]);
    assert!(selling(Product::Article(box_id())).await.is_empty());
    assert_eq!(packing(box_id()).await, ["Marché"]);
    assert_eq!(packing(paper_id()).await, ["Marché"]);
    assert!(packing(lemonade_id()).await.is_empty());
}

/// The VAT rates of their own the sales hold, read outside any unit, from the lowest: the read
/// promises no order.
async fn rates_of_their_own<H: SalesHarness>(harness: &H) -> Vec<Ratio> {
    let read = harness.unit().vat_rates_of_their_own().await;
    let mut rates = read.unwrap_or_else(|e| panic!("the rates of the sales: {e}"));
    rates.sort_by(|first, second| first.compare(second).into());
    rates
}

/// CPT-13.11: the VAT rates of their own the sales hold, each once however many sales hold it,
/// none before a sale has one; a sale without a rate of its own gives none.
pub async fn reads_the_vat_rates_of_their_own_of_the_sales_each_once<H: SalesHarness>() {
    let harness = harness::<H>().await;
    assert!(rates_of_their_own(&harness).await.is_empty());
    the_three_sales(&harness).await;
    assert_eq!(rates_of_their_own(&harness).await, [whole(10)]);

    let the_tart_at_ten = a_sale()
        .with_id(the_tart_in_the_tea_room().id())
        .of(the_tart())
        .on(tea_room())
        .at(Amount::of_cents(650))
        .with_vat_rate(whole(10))
        .build();
    let the_lemonade_at_five_and_a_half = a_sale()
        .with_id(the_lemonade_on_the_market().id())
        .of(the_lemonade())
        .on(market())
        .at(Amount::of_cents(300))
        .with_vat_rate(Ratio::of(11, 2))
        .build();
    let replaced = in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok(vec![
            stores.replace_sale(&the_tart_at_ten).await?,
            stores
                .replace_sale(&the_lemonade_at_five_and_a_half)
                .await?,
        ])
    })
    .await;
    assert_eq!(replaced, [true, true]);

    assert_eq!(
        rates_of_their_own(&harness).await,
        [Ratio::of(11, 2), whole(10)]
    );
}

/// AC2 of CPT-13.7: a price, a rate of its own and a quantity per piece of forty digits above and
/// below are kept and read back exactly, as they were written.
pub async fn keeps_a_price_a_rate_and_a_quantity_of_forty_digits_above_and_below_exactly<
    H: SalesHarness,
>() {
    let harness = harness::<H>().await;
    let price = of_forty_digits(&"9".repeat(40), &format!("5{}", "0".repeat(39)));
    let rate = of_forty_digits(
        &format!("1{}1", "0".repeat(38)),
        &format!("1{}2", "0".repeat(38)),
    );
    let quantity = of_forty_digits(
        &format!("3{}1", "0".repeat(38)),
        &format!("7{}", "0".repeat(39)),
    );
    let sale = a_sale()
        .of(the_tart())
        .on(market())
        .at(Amount::of_euros(price.clone()))
        .with_vat_rate(rate.clone())
        .packed_in(a_packaging_id(1), paper_id(), quantity.clone())
        .build();

    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_sale(&sale).await
    })
    .await;

    let read = on(&harness, market()).await;
    assert_eq!(read, [sale]);
    let wire = RatioWireForm::of;
    assert_eq!(wire(read[0].price().euros()), wire(&price));
    assert_eq!(read[0].vat_rate().map(wire), Some(wire(&rate)));
    assert_eq!(
        wire(&read[0].packaging()[0].quantity_per_piece),
        wire(&quantity)
    );
}

/// A product is sold once on a channel: a second sale of it there is refused as a value, the
/// first kept; the same product on another channel and another product on the channel are sold.
pub async fn refuses_a_second_sale_of_a_product_on_a_channel_and_keeps_the_first<
    H: SalesHarness,
>() {
    let harness = harness::<H>().await;
    let first = a_sale().of(the_tart()).on(market()).build();
    let again = a_sale()
        .with_id(a_sale_id(2))
        .of(the_tart())
        .on(market())
        .at(Amount::of_cents(990))
        .build();
    let elsewhere = a_sale()
        .with_id(a_sale_id(3))
        .of(the_tart())
        .on(tea_room())
        .build();
    let beside = a_sale()
        .with_id(a_sale_id(4))
        .of(the_lemonade())
        .on(market())
        .build();

    let additions = in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok([
            stores.add_sale(&first).await?,
            stores.add_sale(&again).await?,
            stores.add_sale(&elsewhere).await?,
            stores.add_sale(&beside).await?,
        ])
    })
    .await;

    assert_eq!(
        additions,
        [
            SaleAddition::Added,
            SaleAddition::AlreadySold,
            SaleAddition::Added,
            SaleAddition::Added
        ]
    );
    assert_eq!(on(&harness, market()).await, [first, beside]);
    assert_eq!(on(&harness, tea_room()).await, [elsewhere]);
}

/// A sale replaced keeps its new price and its new rate, or none, never the packaging it is
/// given: its own stays, in its order; a sale none has says so.
pub async fn replaces_the_price_and_the_rate_of_a_sale_never_its_packaging_and_says_when_none_has_its_identifier<
    H: SalesHarness,
>() {
    let harness = harness::<H>().await;
    the_three_sales(&harness).await;
    let repriced = a_sale()
        .with_id(a_sale_id(2))
        .of(the_tart())
        .on(market())
        .at(Amount::of_cents(720))
        .build();
    let unknown = a_sale()
        .with_id(a_sale_id(9))
        .of(the_tart())
        .on(market())
        .build();

    let answers = in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok([
            stores.replace_sale(&repriced).await?,
            stores.replace_sale(&unknown).await?,
        ])
    })
    .await;

    assert_eq!(answers, [true, false]);
    let expected = a_sale()
        .with_id(a_sale_id(2))
        .of(the_tart())
        .on(market())
        .at(Amount::of_cents(720))
        .packed_in(a_packaging_id(2), paper_id(), Ratio::of(5, 1))
        .packed_in(a_packaging_id(1), box_id(), whole(1))
        .build();
    assert_eq!(
        on(&harness, market()).await,
        [expected, the_lemonade_on_the_market()]
    );
    assert_eq!(on(&harness, tea_room()).await, [the_tart_in_the_tea_room()]);
}

/// A sale removed goes with its packaging, the others staying as they were; a sale none has says
/// so; the product may be sold there again.
pub async fn removes_a_sale_with_its_packaging_and_says_when_none_has_its_identifier<
    H: SalesHarness,
>() {
    let harness = harness::<H>().await;
    the_three_sales(&harness).await;
    let sold_again = a_sale()
        .with_id(a_sale_id(5))
        .of(the_tart())
        .on(market())
        .build();

    let answers = in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok((
            stores.remove_sale(a_sale_id(2)).await?,
            stores.remove_sale(a_sale_id(2)).await?,
            stores.remove_sale(a_sale_id(9)).await?,
        ))
    })
    .await;

    assert_eq!(answers, (true, false, false));
    assert_eq!(on(&harness, market()).await, [the_lemonade_on_the_market()]);
    assert_eq!(of(&harness, the_tart()).await, [the_tart_in_the_tea_room()]);
    let again = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_sale(&sold_again).await
    })
    .await;
    assert_eq!(again, SaleAddition::Added);
    assert_eq!(
        for_a_change(&harness, market(), the_tart()).await,
        Some(sold_again)
    );
}

/// A sale is read inside a unit by its identifier with its packaging, and the sale of a packaging
/// by the packaging's identifier; none for an identifier none has (CPT-16.8).
pub async fn reads_a_sale_and_the_sale_of_a_packaging_by_their_identifiers_inside_a_unit<
    H: SalesHarness,
>() {
    let harness = harness::<H>().await;
    the_three_sales(&harness).await;

    let read = in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok((
            stores.find_sale_by_id_for_change(a_sale_id(2)).await?,
            stores.find_sale_by_id_for_change(a_sale_id(9)).await?,
            stores
                .sale_of_packaging_for_change(a_packaging_id(1))
                .await?,
            stores
                .sale_of_packaging_for_change(a_packaging_id(9))
                .await?,
        ))
    })
    .await;

    assert_eq!(
        read,
        (
            Some(the_tart_on_the_market()),
            None,
            Some(a_sale_id(2)),
            None
        )
    );
}

/// A channel is removed while no product is sold on it, the others kept in their order; one that
/// sells is kept and says so, and one none has says so (CPT-16.8).
pub async fn removes_a_channel_unless_a_product_is_sold_on_it_and_says_when_none_has_its_identifier<
    H: SalesHarness,
>() {
    let harness = harness::<H>().await;
    let event = a_channel()
        .with_id(a_channel_id(3))
        .named("Événement")
        .build();
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_channel(&event).await
    })
    .await;
    the_three_sales(&harness).await;

    let answers = in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok((
            stores.remove_channel(a_channel_id(3)).await?,
            stores.remove_channel(market()).await?,
            stores.remove_channel(a_channel_id(9)).await?,
        ))
    })
    .await;

    assert_eq!(
        answers,
        (
            ChannelRemoval::Removed { position: 3 },
            ChannelRemoval::SellsAProduct,
            ChannelRemoval::UnknownChannel
        )
    );
    let listed = harness.unit().list_channels().await;
    let listed = listed.unwrap_or_else(|e| panic!("the channels: {e}"));
    let kept: Vec<ChannelId> = listed.iter().map(Channel::id).collect();
    assert_eq!(kept, [tea_room(), market()]);
    assert_eq!(on(&harness, market()).await.len(), 2);
}

/// Channels removed come back at their positions, whatever the order of their undos: the second
/// then the first removed, the second restored then the first, read in their order again; a
/// channel that has the position since moves on; one whose position is not known comes after
/// every one; a name another has, whatever its accents and case, is refused as a value
/// (CPT-16.8).
pub async fn restores_channels_at_their_positions_unless_another_has_the_name<H: SalesHarness>() {
    let harness = harness::<H>().await;
    let event = a_channel()
        .with_id(a_channel_id(3))
        .named("Événement")
        .build();
    let tea_room_again = a_channel()
        .with_id(tea_room())
        .named("Salon de thé")
        .build();
    let market_again = a_channel().with_id(market()).named("Marché").build();
    let same_name = a_channel()
        .with_id(a_channel_id(4))
        .named("EVENEMENT")
        .build();
    let delivery = a_channel()
        .with_id(a_channel_id(5))
        .named("Livraison")
        .build();
    let event_again = a_channel()
        .with_id(a_channel_id(3))
        .named("Événement")
        .build();

    let answers = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_channel(&event).await?;
        let removed = (
            stores.remove_channel(market()).await?,
            stores.remove_channel(tea_room()).await?,
        );
        let restored = (
            stores.restore_channel(&market_again, Some(2)).await?,
            stores.restore_channel(&tea_room_again, Some(1)).await?,
            stores.restore_channel(&same_name, Some(1)).await?,
        );
        Ok((removed, restored))
    })
    .await;

    let removed = (
        ChannelRemoval::Removed { position: 2 },
        ChannelRemoval::Removed { position: 1 },
    );
    let added = ChannelAddition::Added;
    let restored = (added, added, ChannelAddition::NameAlreadyUsed);
    assert_eq!(answers, (removed, restored));
    let kept = async || {
        let listed = harness.unit().list_channels().await;
        let listed = listed.unwrap_or_else(|e| panic!("the channels: {e}"));
        listed.iter().map(Channel::id).collect::<Vec<ChannelId>>()
    };
    assert_eq!(kept().await, [tea_room(), market(), a_channel_id(3)]);

    // The event removed, a channel added takes its position; the event back moves it on.
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.remove_channel(a_channel_id(3)).await?;
        stores.add_channel(&delivery).await?;
        stores.restore_channel(&event_again, Some(3)).await
    })
    .await;
    assert_eq!(
        kept().await,
        [tea_room(), market(), a_channel_id(3), a_channel_id(5)]
    );
    let unknown = a_channel()
        .with_id(a_channel_id(6))
        .named("Traiteur")
        .build();
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.restore_channel(&unknown, None).await
    })
    .await;
    assert_eq!(
        kept().await,
        [
            tea_room(),
            market(),
            a_channel_id(3),
            a_channel_id(5),
            a_channel_id(6)
        ]
    );
}

/// The products a channel sells are read inside a unit, each once: the tart and the lemonade on
/// the market, none on a channel that sells nothing or that none has (CPT-16.20).
pub async fn reads_the_products_sold_on_a_channel_each_once_inside_a_unit<H: SalesHarness>() {
    let harness = harness::<H>().await;
    the_three_sales(&harness).await;

    let read = in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok((
            stores.products_sold_on_for_change(market()).await?,
            stores.products_sold_on_for_change(a_channel_id(9)).await?,
        ))
    })
    .await;

    let (mut on_the_market, on_none) = read;
    on_the_market.sort_by_key(|product| product.kind_word());
    assert_eq!(on_the_market, [the_lemonade(), the_tart()]);
    assert_eq!(on_none, []);
}

/// A channel that sells nothing is deleted with its entry, which holds every field and its
/// position; one that sells is refused as `channel_sells`, naming its products in the order of
/// their names, and one none has as unknown, nothing written for either (CPT-16.20).
pub async fn deletes_a_channel_that_sells_nothing_journaled_and_refuses_one_that_sells_naming_its_products<
    H: SalesHarness,
>() {
    let harness = harness::<H>().await;
    let event = a_channel()
        .with_id(a_channel_id(3))
        .named("Événement")
        .aiming_at(whole(40))
        .build();
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_channel(&event).await
    })
    .await;
    the_three_sales(&harness).await;
    let from = harness.recorded().await.len();
    let delete = async |id: ChannelId| {
        let ports = DeleteChannelPorts {
            writes: harness.unit(),
            products: &products::<H>(),
        };
        let request = DeleteChannelRequest {
            id,
            actor: the_person(),
        };
        let deleted = delete_channel(ports, request).await;
        deleted.unwrap_or_else(|e| panic!("the deletion: {e}"))
    };

    let refused = delete(market()).await.expect_err("the market sells");
    let unknown = delete(a_channel_id(9)).await.expect_err("none has it");

    assert_eq!(
        refused.outcome,
        DeleteChannelOutcome::ChannelSells {
            products: vec![lemonade(), tart()]
        }
    );
    assert_eq!(
        refused.message,
        "the channel \"Marché\" cannot be deleted: it sells the article \"Limonade exemple\", \
         the recipe \"Tartelette citron exemple\""
    );
    assert_eq!(unknown.outcome, DeleteChannelOutcome::UnknownChannel);
    assert_eq!(harness.recorded().await.len(), from);
    assert_eq!(on(&harness, market()).await.len(), 2);

    delete(a_channel_id(3))
        .await
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    let listed = harness.unit().list_channels().await;
    let listed = listed.unwrap_or_else(|e| panic!("the channels: {e}"));
    assert_eq!(
        listed.iter().map(Channel::id).collect::<Vec<_>>(),
        [tea_room(), market()]
    );
    assert_eq!(
        journaled(&harness, from).await,
        [(
            CHANNEL_OBJECT_KIND.to_string(),
            a_channel_id(3).to_string(),
            ChangeAction::Deleted
        )]
    );
    let recorded = harness.recorded().await;
    assert_eq!(
        recorded[from].entry.fields(),
        [
            FieldChange::deleted("name", json!("Événement")),
            FieldChange::deleted("defaultVatRate", Value::Null),
            FieldChange::deleted("flatAmountPerPiece", Value::Null),
            FieldChange::deleted(
                "targetMarginRate",
                json!({ "numerator": "40", "denominator": "1" })
            ),
            FieldChange::deleted("position", json!(3)),
        ]
    );
}

/// A recipe and an article of the same name sold on a channel are named by the refusal of its
/// deletion the recipe first, though the article was sold first and its identifier is before the
/// recipe's (CPT-16.22).
pub async fn refuses_to_delete_a_channel_naming_a_recipe_before_an_article_of_the_same_name<
    H: SalesHarness,
>() {
    let harness = harness::<H>().await;
    let recipe = ProductToSell::Recipe(RecipeToSell {
        id: id(0x0e09).into(),
        name: "Citronnade exemple".to_string(),
        yield_unit: Unit::Piece,
    });
    let article = ProductToSell::Article(ArticleToSell {
        id: id(0x0a09).into(),
        name: "Citronnade exemple".to_string(),
        article_type: ArticleTypeToSell::ResoldAsItIs,
        unit: Unit::Piece,
    });
    for product in [&recipe, &article] {
        harness.keep_product(product).await;
    }
    let sales = [
        a_sale()
            .with_id(a_sale_id(7))
            .of(article.product())
            .on(market())
            .build(),
        a_sale()
            .with_id(a_sale_id(8))
            .of(recipe.product())
            .on(market())
            .build(),
    ];
    let additions = in_a_unit(&harness, async |stores: &mut H::Stores| {
        let mut additions = Vec::new();
        for sale in &sales {
            additions.push(stores.add_sale(sale).await?);
        }
        Ok(additions)
    })
    .await;
    assert_eq!(additions, [SaleAddition::Added; 2]);
    let ports = DeleteChannelPorts {
        writes: harness.unit(),
        products: &TheProducts::<H::Error>(vec![article.clone(), recipe.clone()], PhantomData),
    };
    let request = DeleteChannelRequest {
        id: market(),
        actor: the_person(),
    };

    let deleted = delete_channel(ports, request).await;

    let deleted = deleted.unwrap_or_else(|e| panic!("the deletion: {e}"));
    let refused = deleted.expect_err("the market sells");
    assert_eq!(
        refused.outcome,
        DeleteChannelOutcome::ChannelSells {
            products: vec![recipe, article]
        }
    );
    assert_eq!(
        refused.message,
        "the channel \"Marché\" cannot be deleted: it sells the recipe \"Citronnade exemple\", \
         the article \"Citronnade exemple\""
    );
}

/// A packaging is kept after those of its sale, even after one was removed, unless its article
/// packs the sale already, answered as a value; a sale none has says so.
pub async fn adds_packaging_after_that_of_its_sale_unless_the_article_packs_it_already_and_says_when_no_sale_has_the_identifier<
    H: SalesHarness,
>() {
    let harness = harness::<H>().await;
    let sale = a_sale().of(the_tart()).on(market()).build();
    let packaging = |number, article_id, quantity| Packaging {
        id: a_packaging_id(number),
        article_id,
        quantity_per_piece: quantity,
    };
    let the_box = packaging(3, box_id(), whole(1));
    let the_paper = packaging(2, paper_id(), whole(5));
    let the_box_again = packaging(4, box_id(), whole(2));
    let the_box_after = packaging(1, box_id(), whole(1));
    let on_none = packaging(5, paper_id(), whole(5));

    let answers = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_sale(&sale).await?;
        let first = [
            stores.add_packaging(sale.id(), &the_box).await?,
            stores.add_packaging(sale.id(), &the_paper).await?,
            stores.add_packaging(sale.id(), &the_box_again).await?,
            stores.add_packaging(a_sale_id(9), &on_none).await?,
        ];
        stores.remove_packaging(sale.id(), the_box.id).await?;
        let after = stores.add_packaging(sale.id(), &the_box_after).await?;
        Ok((first, after))
    })
    .await;

    assert_eq!(
        answers,
        (
            [
                PackagingAddition::Added,
                PackagingAddition::Added,
                PackagingAddition::AlreadyPacking,
                PackagingAddition::UnknownSale,
            ],
            PackagingAddition::Added
        )
    );
    let read = for_a_change(&harness, market(), the_tart()).await;
    let packed = read.map(|sale| sale.packaging().to_vec());
    assert_eq!(packed, Some(vec![the_paper, the_box_after]));
}

/// The quantity of a packaging is replaced in its place, and a packaging removed leaves the others
/// in their order; a packaging or a sale none has, or a packaging of another article, says so.
pub async fn replaces_the_quantity_of_a_packaging_in_its_place_and_removes_one_keeping_the_others_in_their_order<
    H: SalesHarness,
>() {
    let harness = harness::<H>().await;
    the_three_sales(&harness).await;
    let tart_on_the_market = a_sale_id(2);
    let paper = |number, quantity| Packaging {
        id: a_packaging_id(number),
        article_id: paper_id(),
        quantity_per_piece: quantity,
    };
    let box_of_the_paper = Packaging {
        id: a_packaging_id(2),
        article_id: box_id(),
        quantity_per_piece: whole(3),
    };

    let replaced = in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok([
            stores
                .replace_packaging(tart_on_the_market, &paper(2, Ratio::of(15, 2)))
                .await?,
            stores
                .replace_packaging(tart_on_the_market, &paper(9, whole(1)))
                .await?,
            stores
                .replace_packaging(a_sale_id(9), &paper(2, whole(1)))
                .await?,
            stores
                .replace_packaging(tart_on_the_market, &box_of_the_paper)
                .await?,
        ])
    })
    .await;

    assert_eq!(replaced, [true, false, false, false]);
    let expected = |packaging: Vec<Packaging>| {
        let mut sale = a_sale()
            .with_id(tart_on_the_market)
            .of(the_tart())
            .on(market())
            .at(Amount::of_cents(690))
            .with_vat_rate(whole(10));
        for packed in packaging {
            sale = sale.packed_in(packed.id, packed.article_id, packed.quantity_per_piece);
        }
        Some(sale.build())
    };
    let the_box = Packaging {
        id: a_packaging_id(1),
        article_id: box_id(),
        quantity_per_piece: whole(1),
    };
    assert_eq!(
        for_a_change(&harness, market(), the_tart()).await,
        expected(vec![paper(2, Ratio::of(15, 2)), the_box.clone()])
    );

    let removed = in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok([
            stores
                .remove_packaging(tart_on_the_market, a_packaging_id(2))
                .await?,
            stores
                .remove_packaging(tart_on_the_market, a_packaging_id(2))
                .await?,
            stores
                .remove_packaging(a_sale_id(1), a_packaging_id(1))
                .await?,
        ])
    })
    .await;

    assert_eq!(removed, [true, false, false]);
    assert_eq!(
        for_a_change(&harness, market(), the_tart()).await,
        expected(vec![the_box])
    );
}

/// A unit that fails after it kept a sale with its packaging and recorded its entry keeps none of
/// them.
pub async fn keeps_neither_a_sale_nor_its_packaging_nor_an_entry_when_the_work_fails_after_them<
    H: SalesHarness,
>() {
    let harness = harness::<H>().await;
    let entries = harness.recorded().await.len();
    let sale = the_tart_on_the_market();
    let another = Packaging {
        id: a_packaging_id(7),
        article_id: lemonade_id(),
        quantity_per_piece: whole(1),
    };

    let actor = the_person();
    let failed = harness
        .unit()
        .run(
            &actor,
            async |stores: &mut H::Stores, entries: &mut Entries| {
                stores.add_sale(&sale).await?;
                stores.add_packaging(sale.id(), &another).await?;
                entries.record(an_example_write());
                Err::<Outcome<()>, _>(harness.a_failure())
            },
        )
        .await;

    assert!(matches!(failed, Err(WriteFailure::Failed(_))));
    assert_eq!(on(&harness, market()).await, []);
    assert_eq!(harness.recorded().await.len(), entries);
}

// The sales written through their use cases.

async fn sold<H: SalesHarness>(
    harness: &H,
    actor: Actor,
    number: u16,
    channel_id: ChannelId,
    product: Product,
    cents: i64,
) -> Result<Written<Sale>, WriteFailure<H::Error>> {
    let ids = TheseIds::new([Uuid::from(a_sale_id(number))]);
    let products = products::<H>();
    let ports = SellProductPorts {
        writes: harness.unit(),
        products: &products,
        ids: &ids,
    };
    let request = SellProductRequest {
        channel_id,
        product,
        price: Amount::of_cents(cents),
        actor,
    };
    sell_product(ports, request).await
}

async fn packed<H: SalesHarness>(
    harness: &H,
    number: u16,
    article_id: ArticleId,
    quantity: Ratio,
) -> Written<Sale> {
    let ids = TheseIds::new([Uuid::from(a_packaging_id(number))]);
    let articles = products::<H>();
    let ports = AddPackagingPorts {
        writes: harness.unit(),
        articles: &articles,
        ids: &ids,
    };
    let request = AddPackagingRequest {
        channel_id: market(),
        product: the_tart(),
        article_id,
        quantity_per_piece: quantity,
        actor: the_person(),
    };
    let added = add_packaging(ports, request).await;
    added.unwrap_or_else(|e| panic!("the packaging: {e}"))
}

async fn stopped<H: SalesHarness>(
    harness: &H,
    actor: Actor,
) -> Result<Written<Sale>, WriteFailure<H::Error>> {
    let request = StopSellingRequest {
        channel_id: market(),
        product: the_tart(),
        actor,
    };
    stop_selling(
        SalePorts {
            writes: harness.unit(),
        },
        request,
    )
    .await
}

fn accepted<T, E: std::error::Error>(written: Result<Written<T>, WriteFailure<E>>) -> T {
    written
        .unwrap_or_else(|e| panic!("the unit: {e}"))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// The tart sold on the market at 6,90 €, its price changed to 7,20 €, given 10 % of its own, then
/// one box per piece and 5 g of paper, the box at two per piece: the sale read back holds each, and
/// the journal holds each write, the sale and each packaging by its identifier.
async fn the_tart_sold_given_a_rate_and_packed<H: SalesHarness>(harness: &H) -> Sale {
    accepted(sold(harness, the_person(), 2, market(), the_tart(), 690).await);
    let price = ChangeSellingPriceRequest {
        channel_id: market(),
        product: the_tart(),
        price: Amount::of_cents(720),
        actor: the_person(),
    };
    let ports = || SalePorts {
        writes: harness.unit(),
    };
    accepted(change_selling_price(ports(), price).await);
    let rate = SetProductVatRateRequest {
        channel_id: market(),
        product: the_tart(),
        vat_rate: whole(10),
        actor: the_person(),
    };
    accepted(set_product_vat_rate(ports(), rate).await);
    let boxed = packed(harness, 3, box_id(), whole(1)).await;
    boxed.unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let papered = packed(harness, 1, paper_id(), whole(5)).await;
    papered.unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let quantity = ChangePackagingQuantityRequest {
        channel_id: market(),
        product: the_tart(),
        article_id: box_id(),
        quantity_per_piece: whole(2),
        actor: the_person(),
    };
    accepted(change_packaging_quantity(ports(), quantity).await)
}

/// AC1 of CPT-13.7: a product sold, its price changed, given a rate of its own and packaging, the
/// quantity of a packaging changed and another removed, then taken off its channel, is read back
/// after each write as the use case gave it, and the journal holds each write, the stop holding
/// each packaging before the sale; the lemonade sold beside it stays.
pub async fn sells_a_product_gives_it_a_rate_and_packaging_and_takes_it_off_its_channel_each_journaled<
    H: SalesHarness,
>() {
    let harness = harness::<H>().await;
    let before = harness.recorded().await.len();
    accepted(sold(&harness, the_person(), 4, market(), the_lemonade(), 300).await);

    let packed_twice = the_tart_sold_given_a_rate_and_packed(&harness).await;

    let expected = a_sale()
        .with_id(a_sale_id(2))
        .of(the_tart())
        .on(market())
        .at(Amount::of_cents(720))
        .with_vat_rate(whole(10))
        .packed_in(a_packaging_id(3), box_id(), whole(2))
        .packed_in(a_packaging_id(1), paper_id(), whole(5))
        .build();
    assert_eq!(packed_twice, expected);
    assert_eq!(of(&harness, the_tart()).await, [expected]);
    let removal = RemovePackagingRequest {
        channel_id: market(),
        product: the_tart(),
        article_id: box_id(),
        actor: the_person(),
    };
    let ports = SalePorts {
        writes: harness.unit(),
    };
    let unboxed = accepted(remove_packaging(ports, removal).await);
    let papered = a_sale()
        .with_id(a_sale_id(2))
        .of(the_tart())
        .on(market())
        .at(Amount::of_cents(720))
        .with_vat_rate(whole(10))
        .packed_in(a_packaging_id(1), paper_id(), whole(5))
        .build();
    assert_eq!(unboxed, papered);
    assert_eq!(on(&harness, market()).await.len(), 2);

    let taken_off = accepted(stopped(&harness, the_person()).await);

    assert_eq!(taken_off, papered);
    let lemonade = a_sale()
        .with_id(a_sale_id(4))
        .of(the_lemonade())
        .on(market())
        .at(Amount::of_cents(300))
        .build();
    assert_eq!(on(&harness, market()).await, [lemonade]);
    assert_eq!(of(&harness, the_tart()).await, []);
    let sale = |action| {
        let id = a_sale_id(2).to_string();
        (SALE_OBJECT_KIND.to_string(), id, action)
    };
    let packaging = |number, action| {
        let id = a_packaging_id(number).to_string();
        (SALE_PACKAGING_OBJECT_KIND.to_string(), id, action)
    };
    let lemonade_sold = (
        SALE_OBJECT_KIND.to_string(),
        a_sale_id(4).to_string(),
        ChangeAction::Created,
    );
    assert_eq!(
        journaled(&harness, before).await,
        [
            lemonade_sold,
            sale(ChangeAction::Created),
            sale(ChangeAction::Changed),
            sale(ChangeAction::Changed),
            packaging(3, ChangeAction::Created),
            packaging(1, ChangeAction::Created),
            packaging(3, ChangeAction::Changed),
            packaging(3, ChangeAction::Deleted),
            packaging(1, ChangeAction::Deleted),
            sale(ChangeAction::Deleted),
        ]
    );
    let recorded = harness.recorded().await;
    let fields_of = |at: usize| recorded[before + at].entry.fields().to_vec();
    let ratio = |numerator: &str, denominator: &str| json!({ "numerator": numerator, "denominator": denominator });
    assert_eq!(
        fields_of(1),
        [
            FieldChange::created("channelId", json!(market().to_string())),
            FieldChange::created("productKind", json!("recipe")),
            FieldChange::created("productId", json!(tart_id().to_string())),
            FieldChange::created("price", ratio("69", "10")),
            FieldChange::created("vatRate", Value::Null),
        ]
    );
    assert_eq!(
        fields_of(3),
        [FieldChange::changed(
            "vatRate",
            Value::Null,
            ratio("10", "1")
        )]
    );
    assert_eq!(
        fields_of(6),
        [FieldChange::changed(
            "quantityPerPiece",
            ratio("1", "1"),
            ratio("2", "1")
        )]
    );
}

/// AC1 of CPT-13.7: a sale and its packaging whose entries the journal refuses are not kept, nor a
/// stop whose entries it refuses: the sale stays with its rate and its packaging.
pub async fn keeps_nothing_of_a_write_whose_entries_are_refused_and_a_stop_refused_keeps_the_sale_whole<
    H: SalesHarness,
>() {
    let harness = harness::<H>().await;
    let nameless = Actor::Assistant {
        name: " ".to_string(),
    };
    let refused = sold(&harness, nameless.clone(), 5, market(), the_lemonade(), 300).await;
    assert!(matches!(refused, Err(WriteFailure::Refused(_))));
    let whole_sale = the_tart_sold_given_a_rate_and_packed(&harness).await;
    let entries = harness.recorded().await.len();

    let refused = stopped(&harness, nameless).await;

    assert!(matches!(refused, Err(WriteFailure::Refused(_))));
    assert_eq!(on(&harness, market()).await, [whole_sale]);
    assert_eq!(harness.recorded().await.len(), entries);
}

/// The tests of every case of this suite for a harness: `sales_contract!(Harness, #[test] with
/// at_once)` or `sales_contract!(Harness, #[tokio::test] async)`.
#[macro_export]
macro_rules! sales_contract {
    ($($form:tt)*) => {
        $crate::__profitability_contract_tests!(sales; [$($form)*];
            reads_no_sale_before_one_is_added,
            keeps_a_sale_with_its_rate_and_its_packaging_in_their_order_and_reads_it_by_its_channel_and_its_product,
            keeps_a_price_a_rate_and_a_quantity_of_forty_digits_above_and_below_exactly,
            reads_the_channels_a_product_is_sold_on_and_an_article_packs_on_each_once_inside_a_unit,
            reads_the_vat_rates_of_their_own_of_the_sales_each_once,
            refuses_a_second_sale_of_a_product_on_a_channel_and_keeps_the_first,
            replaces_the_price_and_the_rate_of_a_sale_never_its_packaging_and_says_when_none_has_its_identifier,
            removes_a_sale_with_its_packaging_and_says_when_none_has_its_identifier,
            reads_a_sale_and_the_sale_of_a_packaging_by_their_identifiers_inside_a_unit,
            removes_a_channel_unless_a_product_is_sold_on_it_and_says_when_none_has_its_identifier,
            restores_channels_at_their_positions_unless_another_has_the_name,
            reads_the_products_sold_on_a_channel_each_once_inside_a_unit,
            deletes_a_channel_that_sells_nothing_journaled_and_refuses_one_that_sells_naming_its_products,
            refuses_to_delete_a_channel_naming_a_recipe_before_an_article_of_the_same_name,
            adds_packaging_after_that_of_its_sale_unless_the_article_packs_it_already_and_says_when_no_sale_has_the_identifier,
            replaces_the_quantity_of_a_packaging_in_its_place_and_removes_one_keeping_the_others_in_their_order,
            keeps_neither_a_sale_nor_its_packaging_nor_an_entry_when_the_work_fails_after_them,
            sells_a_product_gives_it_a_rate_and_packaging_and_takes_it_off_its_channel_each_journaled,
            keeps_nothing_of_a_write_whose_entries_are_refused_and_a_stop_refused_keeps_the_sale_whole,
        );
    };
}
