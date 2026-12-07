//! The use cases of the packaging of a product on a channel in memory (CPT-13.4 AC1 and AC3): one
//! "Boîte à tartelette" per piece added to the tart on Marché, held when the tart is read again
//! and journaled, its quantity changed and its removal journaled too; and an article that is not
//! packaging, a quantity of zero or below, a product not sold on the channel and an article none
//! has refused naming the rule, nothing written. Then the packaging chosen in the pop-up of a row
//! (CPT-13.10): the article alone, or none. Examples of a fictional tea room.

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{
    FixedClock, IdsInOrder, InMemoryFailure, InMemoryWriteUnit, TheseIds, at_once,
};
use comptoir_journal::{Actor, ChangeAction, ChangeRecorder, FieldChange, WriteFailure};
use comptoir_kernel::{Amount, Ratio, Refusal, Unit};
use comptoir_profitability::testing::{
    InMemoryChannels, InMemoryProductsToSell, a_channel, a_channel_id, a_packaging_id, a_sale,
    a_sale_id,
};
use comptoir_profitability::{
    ALREADY_PACKING_MESSAGE, AddPackagingPorts, AddPackagingRequest, ArticleId, ArticleToSell,
    ArticleTypeToSell, ChangePackagingQuantityRequest, ChannelId, ChannelsOfProductPorts,
    ChoosePackagingRequest, NOT_PACKAGING_MESSAGE, PACKAGING_QUANTITY_MESSAGE, Packaging, Product,
    ProductToSell, RecipeId, RecipeToSell, RemovePackagingRequest, SALE_PACKAGING_OBJECT_KIND,
    Sale, SaleOutcome, SalePorts, add_packaging, change_packaging_quantity, choose_packaging,
    not_packing_message, not_sold_message, read_channels_of_product, remove_packaging,
    unknown_product_message,
};
use serde_json::{Value, json};
use uuid::Uuid;

type TheUnit = InMemoryWriteUnit<InMemoryChannels>;
type Written<T> = Result<T, Refusal<SaleOutcome>>;
type Entry = (String, String, ChangeAction, Vec<FieldChange>);

fn id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

fn salon() -> ChannelId {
    a_channel_id(1)
}

fn market() -> ChannelId {
    a_channel_id(3)
}

fn tart_id() -> RecipeId {
    id(0xe1).into()
}

fn box_id() -> ArticleId {
    id(0xc2).into()
}

fn bag_id() -> ArticleId {
    id(0xc4).into()
}

fn lemonade_id() -> ArticleId {
    id(0xc1).into()
}

fn flour_id() -> ArticleId {
    id(0xc5).into()
}

fn the_tart() -> Product {
    Product::Recipe(tart_id())
}

fn an_article(
    id: ArticleId,
    name: &str,
    article_type: ArticleTypeToSell,
    unit: Unit,
) -> ProductToSell {
    ProductToSell::Article(ArticleToSell {
        id,
        name: name.to_string(),
        article_type,
        unit,
    })
}

/// What Recipes and Purchasing would give: the tart; the box and the bag, packaging dosed in
/// pieces; the lemonade, resold as it is; and the flour, an ingredient dosed in grams.
fn articles() -> InMemoryProductsToSell {
    InMemoryProductsToSell::default()
        .holding(ProductToSell::Recipe(RecipeToSell {
            id: tart_id(),
            name: "Tartelette citron meringuée".to_string(),
            yield_unit: Unit::Piece,
        }))
        .holding(an_article(
            box_id(),
            "Boîte à tartelette",
            ArticleTypeToSell::Packaging,
            Unit::Piece,
        ))
        .holding(an_article(
            bag_id(),
            "Sachet kraft",
            ArticleTypeToSell::Packaging,
            Unit::Piece,
        ))
        .holding(an_article(
            lemonade_id(),
            "Limonade artisanale",
            ArticleTypeToSell::ResoldAsItIs,
            Unit::Piece,
        ))
        .holding(an_article(
            flour_id(),
            "Farine T55",
            ArticleTypeToSell::Ingredient,
            Unit::Gram,
        ))
}

/// Salon de thé and Marché, the tart sold on Marché at 7,20 € alone.
fn a_unit() -> TheUnit {
    let stores = InMemoryChannels::holding(&[
        a_channel().with_id(salon()).named("Salon de thé").build(),
        a_channel().with_id(market()).named("Marché").build(),
    ])
    .selling(&[a_sale()
        .with_id(a_sale_id(1))
        .of(the_tart())
        .on(market())
        .at(Amount::of_cents(720))
        .build()]);
    let recorder = ChangeRecorder::new(
        Arc::new(FixedClock::at(time("2026-12-05T10:00:00Z"))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    );
    InMemoryWriteUnit::new(stores, recorder)
}

fn add_by(
    unit: &TheUnit,
    actor: Actor,
    number: u16,
    channel_id: ChannelId,
    article_id: ArticleId,
    quantity_per_piece: Ratio,
) -> Result<Written<Sale>, WriteFailure<InMemoryFailure>> {
    let ids = TheseIds::new([Uuid::from(a_packaging_id(number))]);
    let articles = articles();
    let ports = AddPackagingPorts {
        writes: unit,
        articles: &articles,
        ids: &ids,
    };
    let request = AddPackagingRequest {
        channel_id,
        product: the_tart(),
        article_id,
        quantity_per_piece,
        actor,
    };
    at_once(add_packaging(ports, request))
}

fn add(
    unit: &TheUnit,
    number: u16,
    channel_id: ChannelId,
    article_id: ArticleId,
    quantity_per_piece: Ratio,
) -> Written<Sale> {
    add_by(
        unit,
        Actor::Person,
        number,
        channel_id,
        article_id,
        quantity_per_piece,
    )
    .unwrap_or_else(|e| panic!("the unit: {e}"))
}

fn change(
    unit: &TheUnit,
    channel_id: ChannelId,
    article_id: ArticleId,
    quantity_per_piece: Ratio,
) -> Written<Sale> {
    let request = ChangePackagingQuantityRequest {
        channel_id,
        product: the_tart(),
        article_id,
        quantity_per_piece,
        actor: Actor::Person,
    };
    at_once(change_packaging_quantity(
        SalePorts { writes: unit },
        request,
    ))
    .unwrap_or_else(|e| panic!("the unit: {e}"))
}

fn remove(unit: &TheUnit, channel_id: ChannelId, article_id: ArticleId) -> Written<Sale> {
    let request = RemovePackagingRequest {
        channel_id,
        product: the_tart(),
        article_id,
        actor: Actor::Person,
    };
    at_once(remove_packaging(SalePorts { writes: unit }, request))
        .unwrap_or_else(|e| panic!("the unit: {e}"))
}

fn accepted<T>(written: Written<T>) -> T {
    written.unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// The packaging of the tart on Marché, as the tart is read again with its channels.
fn packaging_on_the_market(unit: &TheUnit) -> Vec<Packaging> {
    let ports = ChannelsOfProductPorts {
        channels: unit,
        sales: unit,
    };
    let channels = at_once(read_channels_of_product(ports, the_tart()))
        .unwrap_or_else(|e| panic!("the read: {e}"));
    channels
        .into_iter()
        .find(|listed| listed.channel.id() == market())
        .map(|listed| listed.sale.packaging().to_vec())
        .expect("the tart sold on Marché")
}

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

fn one() -> Ratio {
    Ratio::of(1, 1)
}

#[test]
fn ac1_one_box_per_piece_added_to_the_tart_on_marche_is_held_when_the_tart_is_read_again_and_journaled()
 {
    let unit = a_unit();

    let packed = accepted(add(&unit, 1, market(), box_id(), one()));

    let box_of_the_tart = Packaging {
        id: a_packaging_id(1),
        article_id: box_id(),
        quantity_per_piece: one(),
    };
    assert_eq!(packed.packaging(), std::slice::from_ref(&box_of_the_tart));
    assert_eq!(packaging_on_the_market(&unit), [box_of_the_tart]);
    assert_eq!(
        entries(&unit),
        [(
            SALE_PACKAGING_OBJECT_KIND.to_string(),
            a_packaging_id(1).to_string(),
            ChangeAction::Created,
            vec![
                FieldChange::created("saleId", json!(a_sale_id(1).to_string())),
                FieldChange::created("articleId", json!(box_id().to_string())),
                FieldChange::created("quantityPerPiece", ratio("1", "1")),
            ],
        )]
    );
}

#[test]
fn ac1_a_change_of_its_quantity_and_its_removal_are_journaled_with_the_values_before() {
    let unit = a_unit();
    accepted(add(&unit, 1, market(), box_id(), one()));
    accepted(add(&unit, 2, market(), bag_id(), one()));

    let changed = accepted(change(&unit, market(), box_id(), Ratio::of(2, 1)));
    let unchanged = accepted(change(&unit, market(), box_id(), Ratio::of(4, 2)));
    let removed = accepted(remove(&unit, market(), box_id()));

    assert_eq!(changed.packaging()[0].quantity_per_piece, Ratio::of(2, 1));
    assert_eq!(unchanged, changed, "the same quantity written otherwise");
    assert_eq!(
        removed.packaging(),
        [Packaging {
            id: a_packaging_id(2),
            article_id: bag_id(),
            quantity_per_piece: one(),
        }]
    );
    assert_eq!(packaging_on_the_market(&unit), removed.packaging());
    let recorded = entries(&unit);
    assert_eq!(
        recorded.len(),
        4,
        "two additions, one change and one removal"
    );
    assert_eq!(
        recorded[2..],
        [
            (
                SALE_PACKAGING_OBJECT_KIND.to_string(),
                a_packaging_id(1).to_string(),
                ChangeAction::Changed,
                vec![FieldChange::changed(
                    "quantityPerPiece",
                    ratio("1", "1"),
                    ratio("2", "1")
                )],
            ),
            (
                SALE_PACKAGING_OBJECT_KIND.to_string(),
                a_packaging_id(1).to_string(),
                ChangeAction::Deleted,
                vec![
                    FieldChange::deleted("saleId", json!(a_sale_id(1).to_string())),
                    FieldChange::deleted("articleId", json!(box_id().to_string())),
                    FieldChange::deleted("quantityPerPiece", ratio("2", "1")),
                ],
            ),
        ]
    );
}

#[test]
fn ac3_an_article_that_is_not_packaging_is_refused_naming_the_rule_and_nothing_is_written() {
    let unit = a_unit();
    let cases = [
        (lemonade_id(), "Limonade artisanale"),
        (flour_id(), "Farine T55"),
    ];

    for (article_id, name) in cases {
        let refusal = add(&unit, 1, market(), article_id, one()).expect_err("refused");
        assert_eq!(
            (refusal.outcome, refusal.message),
            (
                SaleOutcome::NotPackaging,
                format!(
                    "the article \"{name}\" cannot pack a product on a channel: {NOT_PACKAGING_MESSAGE}"
                )
            )
        );
    }
    assert!(packaging_on_the_market(&unit).is_empty());
    assert!(unit.recorded().is_empty());
}

#[test]
fn ac3_a_quantity_of_zero_or_below_is_refused_on_adding_and_on_changing_and_nothing_is_written() {
    let unit = a_unit();
    accepted(add(&unit, 1, market(), box_id(), one()));
    let recorded = unit.recorded().len();

    for quantity in [Ratio::of(0, 1), Ratio::of(-1, 100), Ratio::of(-1, 1)] {
        let refusal = add(&unit, 2, market(), bag_id(), quantity.clone()).expect_err("refused");
        assert_eq!(
            (refusal.outcome, refusal.message.as_str()),
            (
                SaleOutcome::InvalidPackagingQuantity,
                PACKAGING_QUANTITY_MESSAGE
            )
        );
        let refusal = change(&unit, market(), box_id(), quantity).expect_err("refused");
        assert_eq!(refusal.outcome, SaleOutcome::InvalidPackagingQuantity);
    }
    assert_eq!(packaging_on_the_market(&unit).len(), 1);
    assert_eq!(packaging_on_the_market(&unit)[0].quantity_per_piece, one());
    assert_eq!(unit.recorded().len(), recorded);
}

#[test]
fn ac3_a_product_not_sold_on_the_channel_is_refused_its_packaging_added_changed_or_removed() {
    let unit = a_unit();

    let added = add(&unit, 1, salon(), box_id(), one()).expect_err("not sold");
    let changed = change(&unit, salon(), box_id(), one()).expect_err("not sold");
    let removed = remove(&unit, salon(), box_id()).expect_err("not sold");

    for refusal in [added, changed, removed] {
        assert_eq!(
            (refusal.outcome, refusal.message),
            (SaleOutcome::NotSold, not_sold_message(salon(), the_tart()))
        );
    }
    assert!(unit.recorded().is_empty());
}

#[test]
fn an_article_none_has_twice_or_that_does_not_pack_the_product_is_refused_and_nothing_is_written() {
    let unit = a_unit();
    accepted(add(&unit, 1, market(), box_id(), one()));
    let recorded = unit.recorded().len();
    let unknown = id(0xc9).into();

    let nothing = add(&unit, 2, market(), unknown, one()).expect_err("no article");
    let twice = add(&unit, 2, market(), box_id(), Ratio::of(2, 1)).expect_err("packs it");
    let not_changed = change(&unit, market(), bag_id(), one()).expect_err("not packing");
    let not_removed = remove(&unit, market(), bag_id()).expect_err("not packing");

    assert_eq!(
        (nothing.outcome, nothing.message),
        (
            SaleOutcome::UnknownArticle,
            unknown_product_message(Product::Article(unknown))
        )
    );
    assert_eq!(
        (twice.outcome, twice.message.as_str()),
        (SaleOutcome::AlreadyPacking, ALREADY_PACKING_MESSAGE)
    );
    for refusal in [not_changed, not_removed] {
        assert_eq!(
            (refusal.outcome, refusal.message),
            (SaleOutcome::NotPacking, not_packing_message(bag_id()))
        );
    }
    assert_eq!(packaging_on_the_market(&unit).len(), 1);
    assert_eq!(unit.recorded().len(), recorded);
}

#[test]
fn a_packaging_whose_entry_is_refused_is_not_kept() {
    let unit = a_unit();
    let nameless = Actor::Assistant {
        name: "  ".to_string(),
    };

    let adding = add_by(&unit, nameless, 1, market(), box_id(), one());

    assert!(
        matches!(adding, Err(WriteFailure::Refused(_))),
        "{adding:?}"
    );
    assert!(packaging_on_the_market(&unit).is_empty());
    assert!(unit.recorded().is_empty());
}

fn choose(unit: &TheUnit, number: u16, article_id: Option<ArticleId>) -> Written<Sale> {
    let ids = TheseIds::new([Uuid::from(a_packaging_id(number))]);
    let articles = articles();
    let ports = AddPackagingPorts {
        writes: unit,
        articles: &articles,
        ids: &ids,
    };
    let request = ChoosePackagingRequest {
        channel_id: market(),
        product: the_tart(),
        article_id,
        actor: Actor::Person,
    };
    at_once(choose_packaging(ports, request)).unwrap_or_else(|e| panic!("the unit: {e}"))
}

/// What the entries say: the kind, the object and the action of each.
fn actions(unit: &TheUnit) -> Vec<(String, ChangeAction)> {
    entries(unit)
        .into_iter()
        .map(|(_, id, action, _)| (id, action))
        .collect()
}

/// CPT-13.10 AC2: the bag chosen for the tart packed in a box at two a piece and a bag takes the
/// box off and keeps the bag at its quantity; the box chosen then packs it alone at one a piece;
/// chosen again it records nothing; none takes it off; the flour, which is not packaging, is
/// refused naming the rule and nothing is written.
#[test]
fn cpt_13_10_the_packaging_chosen_packs_the_tart_alone_and_none_takes_every_packaging_off() {
    let unit = a_unit();
    accepted(add(&unit, 1, market(), box_id(), Ratio::of(2, 1)));
    accepted(add(&unit, 2, market(), bag_id(), Ratio::of(3, 1)));

    let bag_alone = accepted(choose(&unit, 3, Some(bag_id())));
    let box_alone = accepted(choose(&unit, 4, Some(box_id())));
    let recorded = entries(&unit).len();
    let again = accepted(choose(&unit, 5, Some(box_id())));
    let recorded_again = entries(&unit).len() - recorded;
    let none = accepted(choose(&unit, 6, None));
    let written = entries(&unit).len();
    let flour = choose(&unit, 7, Some(flour_id()));

    let packed = |number, article_id, quantity_per_piece| Packaging {
        id: a_packaging_id(number),
        article_id,
        quantity_per_piece,
    };
    assert_eq!(
        bag_alone.packaging(),
        [packed(2, bag_id(), Ratio::of(3, 1))]
    );
    assert_eq!(box_alone.packaging(), [packed(4, box_id(), one())]);
    assert_eq!(again, box_alone);
    assert_eq!(recorded_again, 0);
    assert_eq!(none.packaging(), []);
    assert_eq!(packaging_on_the_market(&unit), []);
    assert_eq!(
        flour.map_err(|refusal| (refusal.outcome, refusal.message)),
        Err((
            SaleOutcome::NotPackaging,
            format!(
                "the article \"Farine T55\" cannot pack a product on a channel: {NOT_PACKAGING_MESSAGE}"
            )
        ))
    );
    assert_eq!(entries(&unit).len(), written);
    let packaging = |number, action| (a_packaging_id(number).to_string(), action);
    assert_eq!(
        actions(&unit),
        [
            packaging(1, ChangeAction::Created),
            packaging(2, ChangeAction::Created),
            packaging(1, ChangeAction::Deleted),
            packaging(2, ChangeAction::Deleted),
            packaging(4, ChangeAction::Created),
            packaging(4, ChangeAction::Deleted),
        ]
    );
}
