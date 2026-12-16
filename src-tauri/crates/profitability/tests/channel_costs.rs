//! The costs of a channel for one piece of a product (CPT-13.4 AC2 and AC4): the box at 0,28 € a
//! piece and the flat amount of Marché at 0,15 € make 0,43 € for one tart, two parts each named;
//! a packaging without a unit price is left out, the costs incomplete, naming the article and the
//! reason. Computed by the pure function and read through the use case on what is kept in memory.
//! Then the full cost of a product on a channel (CPT-14.6 AC1 to AC4) read through its use cases,
//! for one product on every channel and for every product of one channel, on the example data set
//! kept in memory. Examples of a fictional tea room.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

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

/// The full cost of a product on a channel (CPT-14.6) read through its use cases on the example
/// data set: its recipes and articles to cost, its venue's settings, channels and sales kept as
/// the units commit them, and its products to sell, read today at the venue.
mod full_cost_on_a_channel {
    use std::sync::Arc;

    use comptoir_example_data::{article_id, channel_id, recipe_id};
    use comptoir_journal::ChangeRecorder;
    use comptoir_journal::testing::contract::{example_station, time};
    use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit, at_once};
    use comptoir_kernel::testing::FixedStationTime;
    use comptoir_kernel::{Amount, Ratio, Refusal, Unit};
    use comptoir_profitability::testing::{
        InMemoryChannels, InMemoryCostsToRead, InMemoryFixedCharges, InMemoryKwhPrices,
        InMemoryProductsToSell, InMemoryVenueSettings, InMemoryWorkSettings, a_packaging_id,
        a_sale, a_sale_id,
    };
    use comptoir_profitability::{
        ArticleId, ArticleToCost, ArticleToSell, ArticleTypeToSell, ChannelFullCost,
        ChannelFullCostCause, ChannelId, CostReadFailure, CountedParts, FullCostCause,
        MissingItemReason, MissingPackaging, NamedToCost, NoUnitPriceReason, Product,
        ProductToSell, RecipeId, Sale, SaleOutcome, read_full_costs_of_product,
        read_full_costs_on_channel, unknown_channel_message,
    };

    use super::support::channel_cost_cases::{
        assert_channel_cost_as_the_case_writes, channels_of_the_set, products_of_the_set_to_sell,
        sales_of_the_set,
    };
    use super::support::example_set::{
        example_set_to_cost, recipes_of_the_set_linked, settings_of_the_set,
    };
    use super::support::full_cost_cases::{case_of, shown};
    use super::support::id;

    type TheVenue = InMemoryWriteUnit<InMemoryVenueSettings>;

    /// The venue in Paris on the set's today, 30 November 2026.
    fn on_the_sets_today() -> FixedStationTime {
        FixedStationTime::at(time("2026-11-30T10:00:00Z"), 1)
    }

    fn the_costs() -> InMemoryCostsToRead {
        InMemoryCostsToRead::holding(
            recipes_of_the_set_linked(),
            example_set_to_cost(None).articles,
        )
    }

    /// The venue of the set, its settings, its channels and the sales given.
    fn a_venue_selling(sales: &[Sale]) -> TheVenue {
        let settings = settings_of_the_set();
        let stores = InMemoryVenueSettings {
            charges: InMemoryFixedCharges::holding(&settings.fixed_charges),
            work: InMemoryWorkSettings::holding(
                settings.target_hourly_rate.values(),
                settings.production_hours.values(),
            ),
            kwh_prices: InMemoryKwhPrices::holding(settings.kwh_price.values()),
            channels: InMemoryChannels::holding(&channels_of_the_set()).selling(sales),
            ..InMemoryVenueSettings::default()
        };
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time("2026-11-30T10:00:00Z"))),
            Arc::new(IdsInOrder::default()),
            example_station(),
        );
        InMemoryWriteUnit::new(stores, recorder)
    }

    fn of_product(
        costs: &InMemoryCostsToRead,
        venue: &TheVenue,
        products: &InMemoryProductsToSell,
        product: Product,
    ) -> Vec<ChannelFullCost> {
        let today = on_the_sets_today();
        let ports = costs.channel_full_cost_ports(venue, products, &today);
        match at_once(read_full_costs_of_product(ports, product)) {
            Ok(read) => read,
            Err(CostReadFailure::Reading(error)) => panic!("the read: {error}"),
            Err(CostReadFailure::Fault(fault)) => panic!("{fault}"),
        }
    }

    fn on_channel(
        costs: &InMemoryCostsToRead,
        venue: &TheVenue,
        products: &InMemoryProductsToSell,
        channel: ChannelId,
    ) -> Result<Vec<ChannelFullCost>, Refusal<SaleOutcome>> {
        let today = on_the_sets_today();
        let ports = costs.channel_full_cost_ports(venue, products, &today);
        match at_once(read_full_costs_on_channel(ports, channel)) {
            Ok(read) => read,
            Err(CostReadFailure::Reading(error)) => panic!("the read: {error}"),
            Err(CostReadFailure::Fault(fault)) => panic!("{fault}"),
        }
    }

    fn the_tart() -> Product {
        Product::Recipe(RecipeId::from(recipe_id::TARTELETTE))
    }

    fn the_lemonade() -> Product {
        Product::Article(ArticleId::from(article_id::LIMONADE))
    }

    fn per_piece_shown(costs: &[ChannelFullCost], labour: CountedParts) -> Vec<String> {
        costs
            .iter()
            .map(|cost| shown(&cost.total(labour).per_piece))
            .collect()
    }

    #[test]
    fn ac1_and_ac3_the_tart_on_every_channel_costs_3_74_on_salon_de_the_4_02_on_commande_and_4_17_on_marche_1_74_without_labour_on_salon_de_the()
     {
        let venue = a_venue_selling(&sales_of_the_set());

        let costs = of_product(
            &the_costs(),
            &venue,
            &products_of_the_set_to_sell(),
            the_tart(),
        );

        let channels: Vec<ChannelId> = costs.iter().map(|cost| cost.channel_id).collect();
        assert_eq!(
            channels,
            [
                channel_id::SALON_DE_THE,
                channel_id::COMMANDE,
                channel_id::MARCHE
            ]
            .map(ChannelId::from),
            "in the order the channels were created, Événement selling nothing"
        );
        assert_eq!(
            per_piece_shown(&costs, CountedParts::ALL),
            ["3,74 €", "4,02 €", "4,17 €"]
        );
        assert_eq!(
            per_piece_shown(&costs, CountedParts::ALL.without_labour())[0],
            "1,74 €",
            "the tart on Salon de thé without labour"
        );
        let case = case_of("Tartelette citron meringuée");
        for (cost, on) in costs.iter().zip(&case.channels) {
            assert_channel_cost_as_the_case_writes(cost, &case, on);
        }
    }

    #[test]
    fn ac2_the_lemonade_on_every_channel_costs_1_10_on_commande_and_1_25_on_marche() {
        let venue = a_venue_selling(&sales_of_the_set());

        let costs = of_product(
            &the_costs(),
            &venue,
            &products_of_the_set_to_sell(),
            the_lemonade(),
        );

        assert_eq!(
            per_piece_shown(&costs, CountedParts::ALL),
            ["1,10 €", "1,25 €"]
        );
        assert_eq!(
            per_piece_shown(&costs, CountedParts::ALL.without_labour()),
            ["1,10 €", "1,25 €"]
        );
        let case = case_of("Limonade 33 cl");
        for (cost, on) in costs.iter().zip(&case.channels) {
            assert_channel_cost_as_the_case_writes(cost, &case, on);
        }
    }

    #[test]
    fn ac1_and_ac2_every_product_of_marche_in_the_order_of_their_names_the_tart_at_4_17_and_the_lemonade_at_1_25()
     {
        let venue = a_venue_selling(&sales_of_the_set());
        let products = products_of_the_set_to_sell();

        let costs = on_channel(
            &the_costs(),
            &venue,
            &products,
            ChannelId::from(channel_id::MARCHE),
        )
        .expect("Marché is a channel");

        let named: Vec<Product> = costs.iter().map(|cost| cost.product).collect();
        assert_eq!(
            named,
            [
                Product::Recipe(RecipeId::from(recipe_id::CAFE_CREME)),
                Product::Recipe(RecipeId::from(recipe_id::CHOCOLAT_CHAUD)),
                Product::Recipe(RecipeId::from(recipe_id::COOKIE)),
                Product::Recipe(RecipeId::from(recipe_id::FINANCIER)),
                Product::Recipe(RecipeId::from(recipe_id::FLAN)),
                the_lemonade(),
                Product::Recipe(RecipeId::from(recipe_id::MATCHA_LATTE)),
                the_tart(),
                Product::Recipe(RecipeId::from(recipe_id::THE_VERT_SENCHA)),
            ]
        );
        assert_eq!(
            shown(&costs[7].total(CountedParts::ALL).per_piece),
            "4,17 €"
        );
        assert_eq!(
            shown(&costs[5].total(CountedParts::ALL).per_piece),
            "1,25 €"
        );
        assert!(
            costs
                .iter()
                .all(|cost| cost.total(CountedParts::ALL).is_complete())
        );
    }

    fn the_entremets_box_id() -> ArticleId {
        ArticleId::from(id(0xb1))
    }

    #[test]
    fn ac4_the_entremets_whose_box_has_no_price_is_incomplete_on_commande_naming_the_box_beside_the_causes_of_the_recipe()
     {
        let entremets = Product::Recipe(RecipeId::from(recipe_id::ENTREMETS));
        let mut sales: Vec<Sale> = sales_of_the_set()
            .into_iter()
            .filter(|sale| sale.product() != entremets)
            .collect();
        sales.push(
            a_sale()
                .with_id(a_sale_id(99))
                .of(entremets)
                .on(ChannelId::from(channel_id::COMMANDE))
                .at(Amount::of_cents(4800))
                .packed_in(a_packaging_id(99), the_entremets_box_id(), Ratio::from(1))
                .build(),
        );
        let venue = a_venue_selling(&sales);
        let name = "Boîte à entremets exemple".to_string();
        let products =
            products_of_the_set_to_sell().holding(ProductToSell::Article(ArticleToSell {
                id: the_entremets_box_id(),
                name: name.clone(),
                article_type: ArticleTypeToSell::Packaging,
                unit: Unit::Piece,
            }));
        let mut costs = example_set_to_cost(None).articles;
        costs.push(ArticleToCost {
            id: the_entremets_box_id(),
            name: name.clone(),
            price: Err(NoUnitPriceReason::NoOffer),
            priced_on: None,
            offers: Vec::new(),
            conversions: Vec::new(),
            variants: Vec::new(),
        });
        let kept = InMemoryCostsToRead::holding(recipes_of_the_set_linked(), costs);

        let read = of_product(&kept, &venue, &products, entremets);

        let [on_commande] = read.as_slice() else {
            panic!("the entremets is sold on Commande alone: {read:?}");
        };
        let missing = &on_commande.total(CountedParts::ALL).missing;
        assert!(
            matches!(
                missing.as_slice(),
                [
                    ChannelFullCostCause::Recipe(FullCostCause::Article(_)),
                    ChannelFullCostCause::Recipe(FullCostCause::NameWithoutAnAppliance { .. }),
                    ChannelFullCostCause::Packaging(_),
                ]
            ),
            "{missing:?}"
        );
        assert_eq!(
            missing[2],
            ChannelFullCostCause::Packaging(MissingPackaging {
                article: NamedToCost {
                    id: the_entremets_box_id(),
                    name,
                },
                reason: MissingItemReason::NoOffer,
            })
        );
        assert_eq!(
            shown(&on_commande.total(CountedParts::ALL).per_piece),
            "16,65 €"
        );
    }

    #[test]
    fn a_product_sold_nowhere_has_no_full_cost_on_any_channel() {
        let venue = a_venue_selling(&[]);

        let costs = of_product(
            &the_costs(),
            &venue,
            &InMemoryProductsToSell::default(),
            the_tart(),
        );

        assert!(costs.is_empty());
    }

    #[test]
    fn a_channel_nothing_is_sold_on_has_no_full_cost() {
        let venue = a_venue_selling(&sales_of_the_set());

        let costs = on_channel(
            &the_costs(),
            &venue,
            &products_of_the_set_to_sell(),
            ChannelId::from(channel_id::EVENEMENT),
        )
        .expect("Événement is a channel");

        assert!(costs.is_empty());
    }

    #[test]
    fn refuses_a_channel_none_has() {
        let venue = a_venue_selling(&sales_of_the_set());
        let unknown = ChannelId::from(id(0xc9));

        let refusal = on_channel(
            &the_costs(),
            &venue,
            &products_of_the_set_to_sell(),
            unknown,
        )
        .expect_err("no such channel");

        assert_eq!(refusal.outcome, SaleOutcome::UnknownChannel);
        assert_eq!(refusal.message, unknown_channel_message(unknown));
    }
}
