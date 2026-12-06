//! The operations of the full costs and the margins on Purchasing, Recipes and the venue's stores
//! of Profitability in memory, composed as the application composes them (CPT-14.12): every full
//! cost, and the tiles of the recipes on a channel, are read in as many reads of the stores
//! whatever the number of recipes, articles and sales.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod costs_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod full_costs_support;

use std::cell::Cell;

use comptoir_journal::testing::InMemoryFailure;
use comptoir_journal::testing::at_once;
use comptoir_kernel::{Amount, Quantity, Ratio, Unit};
use comptoir_lib::commands::{list_full_costs_inner, list_recipe_tiles_on_channel_inner};
use comptoir_lib::contract::{Labour, TileOnAChannel};
use comptoir_lib::profitability::{CostsPorts, FullCostsPorts};
use comptoir_profitability::testing::{
    InMemoryAppliances, InMemoryChannels, InMemoryVenueSettings, a_channel, a_sale, an_appliance,
};
use comptoir_profitability::{Appliance, Product};
use comptoir_purchasing::testing::{a_purchase_price, a_supplier, an_article, an_offer};
use comptoir_recipes::testing::{a_component, a_recipe, a_step};
use costs_support::{Counted, Kept};
use full_costs_support::{StationOfM2, venue_of_the_set};
use uuid::Uuid;

/// The day the full costs are read on, at the example venue, the today of the example data set.
const TODAY: &str = "2026-11-30";
const SUPPLIER: u128 = 0x5;

fn example_id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

fn article_id(number: u128) -> Uuid {
    example_id(0x1_0000 + number)
}

fn recipe_id(number: u128) -> Uuid {
    example_id(0x2_0000 + number)
}

fn channel_id() -> Uuid {
    example_id(0x9_0000)
}

/// The oven of the venue, 6 kW at 60 %, which the second step of every recipe uses.
fn the_oven() -> Appliance {
    an_appliance()
        .with_id(example_id(0x8_0000).into())
        .named("Four ventil\u{E9} exemple")
        .of_power(Ratio::of(6, 1))
        .used_at(Ratio::of(60, 1))
        .build()
}

/// Examples of a fictional pastry shop: `count` articles, each with an offer of 1 kg at 2 € from
/// one supplier, and `count` recipes, each with 100 g of its own article, a working time of ten
/// minutes and the oven for 25 minutes. The even ones yield 10 pieces and are sold on the channel
/// at 3,50 €; the odd ones yield 1 kg, bases that no channel sells.
fn kept_with(count: u128) -> Kept {
    let mut kept = Kept::default().holding_supplier(
        a_supplier()
            .with_id(example_id(SUPPLIER).into())
            .named("Grossiste exemple")
            .build(),
    );
    for number in 0..count {
        let offer = example_id(0x3_0000 + number);
        kept = kept
            .holding_article(
                an_article()
                    .with_id(article_id(number).into())
                    .named(&format!("Farine exemple num\u{E9}ro {number}"))
                    .build(),
            )
            .holding_offer(
                an_offer()
                    .with_id(offer.into())
                    .of_article(article_id(number).into())
                    .from_supplier(example_id(SUPPLIER).into())
                    .packed_by(Quantity::of(1, Unit::Kilogram))
                    .preferred()
                    .build(),
            )
            .holding_purchase_price(
                a_purchase_price()
                    .with_id(example_id(0x4_0000 + number).into())
                    .of_offer(offer.into())
                    .dated("2026-11-02")
                    .of(Amount::of_cents(200))
                    .build(),
            );
        let step = |position: u128| {
            a_step()
                .with_id(example_id(0x7_0000 + number * 4 + position).into())
                .at(i64::try_from(position).expect("a position"))
        };
        let (yielded, noun) = if number % 2 == 0 {
            (Quantity::of(10, Unit::Piece), Some("pi\u{E8}ces"))
        } else {
            (Quantity::of(1, Unit::Kilogram), None)
        };
        let recipe = a_recipe()
            .with_id(recipe_id(number).into())
            .named(&format!("Recette exemple num\u{E9}ro {number}"))
            .yielding(yielded, noun)
            .with([a_component()
                .with_id(example_id(0x5_0000 + number).into())
                .of(article_id(number).into())
                .measuring(Quantity::of(100, Unit::Gram))
                .at(1)])
            .with_steps([
                step(2)
                    .saying("Cuire.")
                    .using_the_appliance(example_id(0x8_0000).into(), 25),
                step(1).saying("Peser.").working(10),
            ]);
        kept = kept.holding_recipe(&recipe.build());
    }
    kept
}

/// The venue's stores of the example data set, its settings of the work and its price of the kWh,
/// with the oven and one channel, aiming at 40 % at 10 % of VAT, selling every even recipe.
fn venue_with(count: u128) -> InMemoryVenueSettings {
    let channel = a_channel()
        .with_id(channel_id().into())
        .named("Canal exemple")
        .with_vat_rate(Ratio::of(10, 1))
        .aiming_at(Ratio::of(40, 1))
        .build();
    let sales: Vec<_> = (0..count)
        .filter(|number| number % 2 == 0)
        .map(|number| {
            a_sale()
                .with_id(example_id(0x6_0000 + number).into())
                .of(Product::Recipe(recipe_id(number).into()))
                .on(channel_id().into())
                .at(Amount::of_cents(350))
                .build()
        })
        .collect();
    InMemoryVenueSettings {
        appliances: InMemoryAppliances::holding(&[the_oven()]),
        channels: InMemoryChannels::holding(&[channel]).selling(&sales),
        ..venue_of_the_set()
    }
}

/// The reads asked of the stores of Purchasing, of Recipes and of the venue while every full cost
/// is read, then while the tiles of the channel are read, with how many each answered.
fn reads_with(count: u128) -> [([usize; 3], usize); 2] {
    let station = StationOfM2::of(kept_with(count).on(TODAY), venue_with(count), TODAY);
    let (purchasing_reads, recipes_reads, venue_reads) = (Cell::new(0), Cell::new(0), Cell::new(0));
    let purchasing = Counted {
        stores: &station.contexts.purchasing,
        reads: &purchasing_reads,
    };
    let recipes = Counted {
        stores: &station.contexts.recipes,
        reads: &recipes_reads,
    };
    let ingredients = Counted {
        stores: &station.contexts.ingredients,
        reads: &recipes_reads,
    };
    let venue = Counted {
        stores: &station.venue,
        reads: &venue_reads,
    };
    let ports = FullCostsPorts {
        costs: CostsPorts {
            purchasing: &purchasing,
            station_time: &station.contexts.station_time,
            recipes: &recipes,
            ingredient_reading: &ingredients,
            appliances: &venue,
        },
        venue: &venue,
        not_kept: InMemoryFailure,
    };
    let reads = || {
        [
            purchasing_reads.replace(0),
            recipes_reads.replace(0),
            venue_reads.replace(0),
        ]
    };

    let every = at_once(list_full_costs_inner(&ports, Labour::Included)).expect("every full cost");
    let every_read = reads();
    let tiles = at_once(list_recipe_tiles_on_channel_inner(
        &ports,
        channel_id(),
        Labour::Included,
    ))
    .expect("the tiles of the channel");
    let tiles_read = reads();

    assert!(every.iter().all(|cost| !cost.is_incomplete));
    assert_eq!(
        tiles
            .iter()
            .filter(|tile| tile.on_the_channel == TileOnAChannel::Sold)
            .count(),
        usize::try_from(count.div_ceil(2)).expect("a count")
    );
    [(every_read, every.len()), (tiles_read, tiles.len())]
}

#[test]
fn cpt_14_12_ac5_reads_every_full_cost_and_the_tiles_of_a_channel_in_as_many_reads_of_the_stores_with_ten_recipes_and_articles_as_with_a_hundred()
 {
    let ten = reads_with(10);
    let a_hundred = reads_with(100);

    // Reads of Purchasing, Recipes and the venue. Every full cost: the articles with their unit
    // prices, their offers and their variants, as the material cost of main reads them (six);
    // every recipe and their ingredients; the venue's settings, its appliances and its kWh price.
    // The tiles: the margins on the channel (the channel, its sales, the recipes sold and their
    // full costs) and every full cost beside them.
    assert_eq!(ten.map(|(reads, _)| reads), [[6, 2, 5], [12, 5, 13]]);
    assert_eq!(
        ten.map(|(reads, _)| reads),
        a_hundred.map(|(reads, _)| reads)
    );
    assert_eq!(ten.map(|(_, answered)| answered), [10, 10]);
    assert_eq!(a_hundred.map(|(_, answered)| answered), [100, 100]);
}
