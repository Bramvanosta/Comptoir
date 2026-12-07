//! The costs of a channel for one piece of a product (CPT-13.4 AC2 and AC4): the box at 0,28 € a
//! piece and the flat amount of Marché at 0,15 € make 0,43 € for one tart, two parts each named;
//! a packaging without a unit price is left out, the costs incomplete, naming the article and the
//! reason. Computed by the pure function and read through the use case on what is kept in memory.
//! Examples of a fictional tea room.

use std::sync::Arc;

use comptoir_journal::ChangeRecorder;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit, at_once};
use comptoir_kernel::{Amount, Conversion, Dimension, Quantity, Ratio, Refusal, Unit, UnitPrice};
use comptoir_profitability::testing::{
    InMemoryChannels, InMemoryProductsToSell, a_channel, a_channel_id, a_packaging_id, a_sale,
    a_sale_id,
};
use comptoir_profitability::{
    ArticleId, ArticlePrice, ArticleToCost, ArticleToSell, ArticleTypeToSell, Channel,
    ChannelCostPart, ChannelCosts, ChannelCostsPorts, ChannelId, CostFault, CostReadFailure,
    MissingItemReason, MissingPackaging, NamedToCost, NoUnitPriceReason, Product, ProductToSell,
    RecipeId, Sale, SaleOutcome, channel_costs_of, not_sold_message, read_channel_costs,
};
use uuid::Uuid;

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

fn paper_id() -> ArticleId {
    id(0xc4).into()
}

fn the_tart() -> Product {
    Product::Recipe(tart_id())
}

fn euros(text: &str) -> Amount {
    Amount::parse(text).expect("an amount")
}

fn named(id: ArticleId, name: &str) -> NamedToCost<ArticleId> {
    NamedToCost {
        id,
        name: name.to_string(),
    }
}

/// Marché, with its flat amount of 0,15 € per piece.
fn the_market() -> Channel {
    a_channel()
        .with_id(market())
        .named("Marché")
        .with_flat_amount(euros("0,15"))
        .build()
}

/// Salon de thé, without a flat amount.
fn the_salon() -> Channel {
    a_channel().with_id(salon()).named("Salon de thé").build()
}

/// The box, packaging dosed in pieces.
fn the_box() -> ArticleToSell {
    ArticleToSell {
        id: box_id(),
        name: "Boîte à tartelette".to_string(),
        article_type: ArticleTypeToSell::Packaging,
        unit: Unit::Piece,
    }
}

/// A greaseproof paper, packaging dosed in grams.
fn the_paper() -> ArticleToSell {
    ArticleToSell {
        id: paper_id(),
        name: "Papier ingraissable".to_string(),
        article_type: ArticleTypeToSell::Packaging,
        unit: Unit::Gram,
    }
}

fn priced(article: &ArticleToSell, price: ArticlePrice) -> ArticleToCost {
    ArticleToCost {
        id: article.id,
        name: article.name.clone(),
        price,
        priced_on: None,
        offers: Vec::new(),
        conversions: Vec::new(),
        variants: Vec::new(),
    }
}

fn a_price_of(amount: &str, quantity: Quantity) -> ArticlePrice {
    Ok(UnitPrice::of(&euros(amount), &quantity).expect("a unit price"))
}

/// The box at 0,28 € a piece.
fn the_box_at_28_cents() -> ArticleToCost {
    priced(&the_box(), a_price_of("0,28", Quantity::of(1, Unit::Piece)))
}

/// The tart sold on a channel at 7,20 €, with one box per piece or no packaging.
fn the_tart_on(channel_id: ChannelId, boxes_per_piece: Option<Ratio>) -> Sale {
    let sale = a_sale()
        .with_id(a_sale_id(1))
        .of(the_tart())
        .on(channel_id)
        .at(euros("7,20"));
    match boxes_per_piece {
        Some(quantity) => sale.packed_in(a_packaging_id(1), box_id(), quantity),
        None => sale,
    }
    .build()
}

fn costs_of(
    sale: &Sale,
    channel: &Channel,
    articles: &[ArticleToSell],
    prices: &[ArticleToCost],
) -> ChannelCosts {
    channel_costs_of(sale, channel, articles, prices).unwrap_or_else(|fault| panic!("{fault}"))
}

/// The packaging parts, each named by its article with its cost, and the flat amount.
fn parts_of(costs: &ChannelCosts) -> Vec<(String, Amount)> {
    costs
        .parts
        .iter()
        .map(|part| match part {
            ChannelCostPart::Packaging(packaging) => (
                packaging.article.name.clone(),
                packaging.priced.cost.clone(),
            ),
            ChannelCostPart::FlatAmount(amount) => ("flat amount".to_string(), amount.clone()),
        })
        .collect()
}

#[test]
fn ac2_the_box_at_0_28_euros_and_the_flat_amount_of_marche_at_0_15_euros_cost_0_43_euros_for_one_tart_in_two_parts()
 {
    let sale = the_tart_on(market(), Some(Ratio::of(1, 1)));

    let costs = costs_of(&sale, &the_market(), &[the_box()], &[the_box_at_28_cents()]);

    assert_eq!(costs.total, euros("0,43"));
    assert_eq!(
        parts_of(&costs),
        [
            ("Boîte à tartelette".to_string(), euros("0,28")),
            ("flat amount".to_string(), euros("0,15")),
        ]
    );
    let ChannelCostPart::Packaging(the_box_part) = &costs.parts[0] else {
        panic!("the box first: {:?}", costs.parts);
    };
    assert_eq!(the_box_part.packaging, sale.packaging()[0]);
    assert_eq!(the_box_part.article, named(box_id(), "Boîte à tartelette"));
    assert_eq!(the_box_part.quantity, Quantity::of(1, Unit::Piece));
    assert!(costs.is_complete());
}

#[test]
fn ac2_the_costs_of_marche_for_one_tart_read_through_the_use_case_are_0_43_euros_in_two_parts() {
    let unit = a_unit_selling(the_tart_on(market(), Some(Ratio::of(1, 1))));
    let articles = InMemoryProductsToSell::default()
        .holding(ProductToSell::Article(the_box()))
        .priced(the_box_at_28_cents());

    let costs = read(&unit, &articles, market()).expect("the tart is sold on Marché");

    assert_eq!(costs.total, euros("0,43"));
    assert_eq!(
        parts_of(&costs),
        [
            ("Boîte à tartelette".to_string(), euros("0,28")),
            ("flat amount".to_string(), euros("0,15")),
        ]
    );
    assert!(costs.is_complete());
}

#[test]
fn ac4_a_packaging_without_a_unit_price_is_left_out_and_the_costs_are_incomplete_naming_the_article_and_the_reason()
 {
    let sale = the_tart_on(market(), Some(Ratio::of(1, 1)));
    let reasons = [
        (NoUnitPriceReason::NoOffer, MissingItemReason::NoOffer),
        (NoUnitPriceReason::NoPrice, MissingItemReason::NoPrice),
        (
            NoUnitPriceReason::PackDoesNotConvert {
                from: Dimension::Mass,
                to: Dimension::Piece,
            },
            MissingItemReason::PackDoesNotConvert {
                from: Dimension::Mass,
                to: Dimension::Piece,
            },
        ),
    ];

    for (why, reason) in reasons {
        let costs = costs_of(
            &sale,
            &the_market(),
            &[the_box()],
            &[priced(&the_box(), Err(why))],
        );

        assert_eq!(costs.total, euros("0,15"), "{why:?}");
        assert_eq!(
            parts_of(&costs),
            [("flat amount".to_string(), euros("0,15"))]
        );
        assert!(!costs.is_complete());
        assert_eq!(
            costs.missing,
            [MissingPackaging {
                article: named(box_id(), "Boîte à tartelette"),
                reason,
            }]
        );
    }
}

#[test]
fn ac4_the_costs_read_through_the_use_case_leave_out_a_packaging_without_a_unit_price_and_name_it()
{
    let unit = a_unit_selling(the_tart_on(market(), Some(Ratio::of(1, 1))));
    let articles = InMemoryProductsToSell::default()
        .holding(ProductToSell::Article(the_box()))
        .priced(priced(&the_box(), Err(NoUnitPriceReason::NoOffer)));

    let costs = read(&unit, &articles, market()).expect("the tart is sold on Marché");

    assert_eq!(costs.total, euros("0,15"));
    assert_eq!(
        costs.missing,
        [MissingPackaging {
            article: named(box_id(), "Boîte à tartelette"),
            reason: MissingItemReason::NoOffer,
        }]
    );
}

#[test]
fn a_packaging_counts_its_quantity_per_piece_in_the_unit_of_its_article_at_the_unit_price_exactly()
{
    let sale = a_sale()
        .with_id(a_sale_id(1))
        .of(the_tart())
        .on(salon())
        .at(euros("6,90"))
        .packed_in(a_packaging_id(1), box_id(), Ratio::of(2, 1))
        .packed_in(a_packaging_id(2), paper_id(), Ratio::of(5, 1))
        .build();
    let paper_at_12_euros_a_kilogram = priced(
        &the_paper(),
        a_price_of("12,00", Quantity::of(1, Unit::Kilogram)),
    );

    let costs = costs_of(
        &sale,
        &the_salon(),
        &[the_paper(), the_box()],
        &[paper_at_12_euros_a_kilogram, the_box_at_28_cents()],
    );

    assert_eq!(
        parts_of(&costs),
        [
            ("Boîte à tartelette".to_string(), euros("0,56")),
            ("Papier ingraissable".to_string(), euros("0,06")),
        ],
        "no flat amount on Salon de thé"
    );
    assert_eq!(costs.total, euros("0,62"));
    assert!(costs.is_complete());
}

#[test]
fn a_packaging_whose_quantity_does_not_convert_to_the_unit_of_its_price_is_left_out_naming_the_dimensions()
 {
    let sale = a_sale()
        .with_id(a_sale_id(1))
        .of(the_tart())
        .on(market())
        .at(euros("7,20"))
        .packed_in(a_packaging_id(2), paper_id(), Ratio::of(5, 1))
        .build();
    let paper_per_piece = priced(
        &the_paper(),
        a_price_of("0,05", Quantity::of(1, Unit::Piece)),
    );
    let paper_with_its_weight = ArticleToCost {
        conversions: vec![
            Conversion::between(Quantity::of(5, Unit::Gram), Quantity::of(1, Unit::Piece))
                .expect("the weight of a sheet"),
        ],
        ..paper_per_piece.clone()
    };

    let without = costs_of(&sale, &the_market(), &[the_paper()], &[paper_per_piece]);
    let with = costs_of(
        &sale,
        &the_market(),
        &[the_paper()],
        &[paper_with_its_weight],
    );

    assert_eq!(
        without.missing,
        [MissingPackaging {
            article: named(paper_id(), "Papier ingraissable"),
            reason: MissingItemReason::QuantityDoesNotConvert {
                from: Dimension::Mass,
                to: Dimension::Piece,
            },
        }]
    );
    assert_eq!(without.total, euros("0,15"));
    assert!(with.is_complete());
    assert_eq!(with.total, euros("0,20"));
}

#[test]
fn a_product_without_packaging_on_a_channel_without_a_flat_amount_costs_nothing_there_and_is_complete()
 {
    let costs = costs_of(&the_tart_on(salon(), None), &the_salon(), &[], &[]);

    assert!(costs.parts.is_empty());
    assert_eq!(costs.total, Amount::zero());
    assert!(costs.is_complete());
}

#[test]
fn the_article_of_a_packaging_not_given_is_a_fault_naming_the_sale() {
    let sale = the_tart_on(market(), Some(Ratio::of(1, 1)));

    let fault = channel_costs_of(&sale, &the_market(), &[the_box()], &[]);

    assert_eq!(
        fault,
        Err(CostFault::PackagingArticleNotGiven {
            sale: a_sale_id(1),
            article: box_id(),
        })
    );
}

#[test]
fn a_product_not_sold_on_the_channel_is_refused_its_costs_there() {
    let unit = a_unit_selling(the_tart_on(market(), None));

    let refusal = read(&unit, &InMemoryProductsToSell::default(), salon())
        .expect_err("not sold on Salon de thé");

    assert_eq!(refusal.outcome, SaleOutcome::NotSold);
    assert_eq!(refusal.message, not_sold_message(salon(), the_tart()));
}

type TheUnit = InMemoryWriteUnit<InMemoryChannels>;

fn a_unit_selling(sale: Sale) -> TheUnit {
    let stores = InMemoryChannels::holding(&[the_salon(), the_market()]).selling(&[sale]);
    let recorder = ChangeRecorder::new(
        Arc::new(FixedClock::at(time("2026-12-05T10:00:00Z"))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    );
    InMemoryWriteUnit::new(stores, recorder)
}

fn read(
    unit: &TheUnit,
    articles: &InMemoryProductsToSell,
    channel_id: ChannelId,
) -> Result<ChannelCosts, Refusal<SaleOutcome>> {
    let ports = ChannelCostsPorts {
        channels: unit,
        sales: unit,
        articles,
        prices: articles,
    };
    match at_once(read_channel_costs(ports, channel_id, the_tart())) {
        Ok(read) => read,
        Err(CostReadFailure::Reading(error)) => panic!("the read: {error}"),
        Err(CostReadFailure::Fault(fault)) => panic!("{fault}"),
    }
}
