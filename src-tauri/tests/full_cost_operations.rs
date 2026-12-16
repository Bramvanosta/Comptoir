//! The operations of the full costs and the margins on Purchasing, Recipes and the venue's stores
//! of Profitability in memory, composed as the application composes them (CPT-14.12): every full
//! cost, and the tiles of the recipes on a channel, are read in as many reads of the stores
//! whatever the number of recipes, articles and sales; and what the bar of a tile says where the
//! example data has no case of it (a channel without a target or without a VAT rate, a venue not
//! subject to VAT).

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod costs_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod full_costs_support;

use std::cell::Cell;

use comptoir_example_data::example_data;
use comptoir_journal::Actor;
use comptoir_journal::testing::InMemoryFailure;
use comptoir_journal::testing::at_once;
use comptoir_kernel::{Amount, Quantity, Ratio, Unit};
use comptoir_lib::commands::{
    list_full_costs_inner, list_recipe_tiles_on_channel_inner, read_full_cost_inner,
};
use comptoir_lib::contract::{
    CauseAction, CountedParts, ShownFullCost, ShownRecipeTile, TileOnAChannel,
};
use comptoir_lib::profitability::{CostsPorts, FullCostsPorts};
use comptoir_profitability::testing::{
    InMemoryAppliances, InMemoryChannels, InMemoryVenue, InMemoryVenueSettings, a_channel, a_sale,
    a_venue, an_appliance,
};
use comptoir_profitability::{
    Appliance, ChangeChannelRequest, ChannelChange, ChannelPorts, Product, change_channel,
};
use comptoir_purchasing::testing::{a_purchase_price, a_supplier, a_variant, an_article, an_offer};
use comptoir_recipes::testing::{a_component, a_recipe, a_step};
use costs_support::{Counted, Kept, the_example_set_with_its_steps};
use full_costs_support::{StationOfM2, id_of_example, venue_of_the_set, written};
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

    let every = at_once(list_full_costs_inner(&ports, CountedParts::ALL)).expect("every full cost");
    let every_read = reads();
    let tiles = at_once(list_recipe_tiles_on_channel_inner(
        &ports,
        channel_id(),
        CountedParts::ALL,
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
    // The tiles: the channels, for the name their bars say, the margins on the channel (the
    // channel, its sales, the recipes sold and their full costs) and every full cost beside them.
    assert_eq!(ten.map(|(reads, _)| reads), [[6, 2, 5], [12, 5, 14]]);
    assert_eq!(
        ten.map(|(reads, _)| reads),
        a_hundred.map(|(reads, _)| reads)
    );
    assert_eq!(ten.map(|(_, answered)| answered), [10, 10]);
    assert_eq!(a_hundred.map(|(_, answered)| answered), [100, 100]);
}

/// Examples of a fictional pastry shop: a lime whose preferred offer is priced and whose other
/// offer, without a price, the first recipe is pinned on; a dark chocolate whose variant "50 %"
/// has no offer, which the second recipe asks for; and a third recipe that holds both lines. Each
/// recipe yields 10 pieces, works ten minutes and bakes 25 minutes in the oven of the venue.
fn kept_with_an_offer_chosen_and_a_variant_asked() -> Kept {
    let (lime, chocolate) = (article_id(1), article_id(2));
    let (preferred, chosen, other_variant) = (
        example_id(0x3_0001),
        example_id(0x3_0002),
        example_id(0x3_0003),
    );
    let fifty = example_id(0xa_0001);
    let seventy = example_id(0xa_0002);
    let lime_line = || {
        a_component()
            .with_id(example_id(0x5_0001).into())
            .of(lime.into())
            .measuring(Quantity::of(1, Unit::Piece))
            .pinned_on(chosen.into())
            .at(1)
    };
    let chocolate_line = |at: i64| {
        a_component()
            .with_id(example_id(0x5_0002).into())
            .of(chocolate.into())
            .measuring(Quantity::of(120, Unit::Gram))
            .asking_for(fifty.into())
            .at(at)
    };
    let recipe = |number: u128, name: &str, lines: Vec<_>| {
        a_recipe()
            .with_id(recipe_id(number).into())
            .named(name)
            .yielding(Quantity::of(10, Unit::Piece), Some("pi\u{E8}ces"))
            .with(lines)
            .with_steps([
                a_step()
                    .with_id(example_id(0x7_0000 + number * 4 + 1).into())
                    .at(1)
                    .saying("Peser.")
                    .working(10),
                a_step()
                    .with_id(example_id(0x7_0000 + number * 4 + 2).into())
                    .at(2)
                    .saying("Cuire.")
                    .using_the_appliance(example_id(0x8_0000).into(), 25),
            ])
            .build()
    };
    Kept::default()
        .holding_supplier(
            a_supplier()
                .with_id(example_id(SUPPLIER).into())
                .named("Primeur exemple")
                .build(),
        )
        .holding_article(
            an_article()
                .with_id(lime.into())
                .named("Citron vert exemple")
                .dosed_in(Unit::Piece)
                .build(),
        )
        .holding_article(
            an_article()
                .with_id(chocolate.into())
                .named("Chocolat noir exemple")
                .build(),
        )
        .holding_offer(
            an_offer()
                .with_id(preferred.into())
                .of_article(lime.into())
                .from_supplier(example_id(SUPPLIER).into())
                .packed_by(Quantity::of(1, Unit::Piece))
                .preferred()
                .build(),
        )
        .holding_purchase_price(
            a_purchase_price()
                .with_id(example_id(0x4_0001).into())
                .of_offer(preferred.into())
                .dated("2026-11-02")
                .of(Amount::of_cents(40))
                .build(),
        )
        .holding_offer(
            an_offer()
                .with_id(chosen.into())
                .of_article(lime.into())
                .from_supplier(example_id(SUPPLIER).into())
                .packed_by(Quantity::of(1, Unit::Piece))
                .build(),
        )
        .holding_variant(
            a_variant()
                .with_id(fifty.into())
                .of_article(chocolate.into())
                .named("50 %")
                .build(),
        )
        .holding_variant(
            a_variant()
                .with_id(seventy.into())
                .of_article(chocolate.into())
                .named("70 %")
                .build(),
        )
        .holding_offer(
            an_offer()
                .with_id(other_variant.into())
                .of_article(chocolate.into())
                .from_supplier(example_id(SUPPLIER).into())
                .packed_by(Quantity::of(1, Unit::Kilogram))
                .of_variant(seventy.into(), true)
                .preferred()
                .build(),
        )
        .holding_purchase_price(
            a_purchase_price()
                .with_id(example_id(0x4_0003).into())
                .of_offer(other_variant.into())
                .dated("2026-11-02")
                .of(Amount::of_cents(1_400))
                .build(),
        )
        .holding_recipe(&recipe(1, "Tartelette exemple", vec![lime_line()]))
        .holding_recipe(&recipe(2, "Ganache exemple", vec![chocolate_line(1)]))
        .holding_recipe(&recipe(
            3,
            "Entremets exemple",
            vec![lime_line(), chocolate_line(2)],
        ))
}

/// G-rc5-2 and G-rc5-8, closed by CPT-14.3: an offer chosen without a price and a variant asked
/// without an offer are each a line of the panel, its sentence saying the cost never takes
/// another in its place; the material says the offers chosen and the variants asked on the recipe.
#[test]
fn cpt_14_3_an_offer_chosen_without_a_price_and_a_variant_asked_without_an_offer_are_said_on_the_panel()
 {
    let station = StationOfM2::of(
        kept_with_an_offer_chosen_and_a_variant_asked().on(TODAY),
        InMemoryVenueSettings {
            appliances: InMemoryAppliances::holding(&[the_oven()]),
            ..venue_of_the_set()
        },
        TODAY,
    );
    let read = |number| {
        at_once(read_full_cost_inner(
            &station.ports(),
            recipe_id(number),
            CountedParts::ALL,
        ))
        .expect("the full cost")
    };
    let said = |cost: &ShownFullCost| -> Vec<(String, String)> {
        cost.causes
            .iter()
            .map(|cause| (cause.label_shown.clone(), cause.detail_shown.clone()))
            .collect()
    };

    let (tart, ganache, entremets) = (read(1), read(2), read(3));

    assert_eq!(
        said(&tart),
        [(
            "Citron vert exemple".to_string(),
            "offre sans prix".to_string()
        )]
    );
    assert_eq!(
        tart.incomplete_said.as_deref(),
        Some(
            "L'offre choisie n'a pas de prix : le co\u{FB}t ne prend jamais une autre offre \u{E0} \
             sa place."
        )
    );
    assert_eq!(
        tart.parts[0].detail_shown,
        "sans citron vert exemple, 1 offre choisie sur la recette"
    );
    assert_eq!(
        said(&ganache),
        [(
            "Chocolat noir exemple 50 %".to_string(),
            "aucune offre".to_string()
        )]
    );
    assert_eq!(
        ganache.incomplete_said.as_deref(),
        Some(
            "La variante demand\u{E9}e n'a aucune offre : le co\u{FB}t ne prend jamais une autre \
             variante \u{E0} sa place."
        )
    );
    assert_eq!(said(&entremets).len(), 2);
    assert_eq!(
        entremets.incomplete_said.as_deref(),
        Some("Deux choses manquent pour un co\u{FB}t complet.")
    );
    assert_eq!(
        entremets.parts[0].detail_shown,
        "sans citron vert exemple et chocolat noir exemple 50 %, 1 offre choisie et 1 \
         variante demand\u{E9}e sur la recette"
    );
    assert!(matches!(
        &entremets.causes[0].action,
        CauseAction::GivePrice { article_id } if *article_id == article_id_of(1)
    ));
}

fn article_id_of(number: u128) -> String {
    article_id(number).to_string()
}

const TART: &str = "Tartelette citron meringu\u{E9}e";
const TEA_ROOM: &str = "Salon de th\u{E9}";

/// The tile of the tart on Salon de thé, labour included, on the station given.
fn the_tart_on_the_tea_room(station: &StationOfM2) -> ShownRecipeTile {
    let tiles = at_once(list_recipe_tiles_on_channel_inner(
        &station.ports(),
        id_of_example(TEA_ROOM),
        CountedParts::ALL,
    ))
    .expect("the tiles");
    let tart = id_of_example(TART).to_string();
    tiles
        .into_iter()
        .find(|tile| tile.recipe_id == tart)
        .expect("the tile of the tart")
}

/// Salon de thé changed as `change` says.
fn change_the_tea_room(station: &StationOfM2, change: ChannelChange) {
    let changed = at_once(change_channel(
        ChannelPorts {
            writes: &station.venue,
        },
        ChangeChannelRequest {
            id: id_of_example(TEA_ROOM).into(),
            change,
            actor: Actor::Person,
        },
    ));
    changed.expect("the unit").expect("the channel changed");
}

/// Recette M2 2: on a channel without a target, the bar of the tart says its price, its cost and
/// its margin, and that the channel has no target; without a VAT rate besides, it says no margin
/// and that the VAT is missing, the price still typed including tax.
#[test]
fn recette_m2_2_the_bar_of_a_tile_on_a_channel_without_a_target_then_without_a_vat_rate() {
    let today = example_data().today.to_string();
    let station = StationOfM2::of(
        the_example_set_with_its_steps().on(&today),
        venue_of_the_set(),
        &today,
    );

    change_the_tea_room(
        &station,
        ChannelChange {
            target_margin_rate: Some(None),
            ..ChannelChange::default()
        },
    );
    let without_a_target = the_tart_on_the_tea_room(&station);
    change_the_tea_room(
        &station,
        ChannelChange {
            default_vat_rate: Some(None),
            ..ChannelChange::default()
        },
    );
    let without_a_vat_rate = the_tart_on_the_tea_room(&station);

    assert_eq!(
        without_a_target.sold_at_shown.as_deref(),
        Some(written("Vendue 6,90 € TTC").as_str())
    );
    assert_eq!(
        without_a_target.margin_said.as_deref(),
        Some(
            written(
                "Vendue 6,90 € TTC sur Salon de th\u{E9}, co\u{FB}t complet 3,74 €, marge 2,53 €\n\
                 Taux de marque 40,3 %\u{202F}: pas d'objectif sur ce canal"
            )
            .as_str()
        )
    );
    assert_eq!(
        without_a_vat_rate.sold_at_shown.as_deref(),
        Some(written("Vendue 6,90 € TTC").as_str())
    );
    assert_eq!(
        without_a_vat_rate.margin_said.as_deref(),
        Some(
            written(
                "Vendue 6,90 € TTC sur Salon de th\u{E9}, co\u{FB}t complet 3,74 €\n\
                 Taux de marque inconnu\u{202F}: la TVA manque"
            )
            .as_str()
        )
    );
}

/// Recette M2 2: at a venue not subject to VAT, the tile of the tart says its price as typed,
/// without "TTC", and its margin on that price.
#[test]
fn recette_m2_2_the_price_on_a_tile_at_a_venue_not_subject_to_vat_is_said_without_ttc() {
    let today = example_data().today.to_string();
    let mut without_vat = venue_of_the_set();
    without_vat.venue = InMemoryVenue::holding(a_venue().without_vat().build());
    let station = StationOfM2::of(
        the_example_set_with_its_steps().on(&today),
        without_vat,
        &today,
    );

    let tart = the_tart_on_the_tea_room(&station);

    assert_eq!(
        tart.sold_at_shown.as_deref(),
        Some(written("Vendue 6,90 €").as_str())
    );
    assert_eq!(
        tart.margin_said.as_deref(),
        Some(
            written(
                "Vendue 6,90 € sur Salon de th\u{E9}, co\u{FB}t complet 3,74 €, marge 3,16 €\n\
                 Taux de marque 45,7 %, objectif 40 %\u{202F}: objectif atteint"
            )
            .as_str()
        )
    );
}
