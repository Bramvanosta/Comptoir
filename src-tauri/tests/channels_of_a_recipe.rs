//! The channels on the page of a recipe (CPT-14.7 AC1 to AC5), on the example data set of M2 in
//! memory, composed as the application composes it (`FullCostsPorts`): every channel with the
//! margin of the tart where it is sold and its sale, what the toolbar and the section say of
//! them, and the margin a sale typed in the sheet "Vendre sur …" would have. Every figure is an
//! example.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod costs_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod full_costs_support;

use comptoir_example_data::example_data;
use comptoir_journal::testing::at_once;
use comptoir_lib::commands::{read_channels_of_recipe_inner, read_margin_of_a_sale_inner};
use comptoir_lib::contract::{
    CountedParts, ErrorDto, MarginStateShown, ProductKind, SaleCreation, ShownChannelOfARecipe,
    ShownChannelsOfARecipe, ShownMargin, SoldProduct, TypedPackaging,
};
use comptoir_profitability::testing::{InMemoryKwhPrices, InMemoryVenue, a_venue};
use costs_support::the_example_set_with_its_steps;
use full_costs_support::{StationOfM2, id_of_example, venue_of_the_set, written};
use uuid::Uuid;

const TART: &str = "Tartelette citron meringu\u{E9}e";
const BOX: &str = "Bo\u{EE}te \u{E0} tartelette";

fn station_with(venue: comptoir_profitability::testing::InMemoryVenueSettings) -> StationOfM2 {
    let today = example_data().today.to_string();
    StationOfM2::of(the_example_set_with_its_steps().on(&today), venue, &today)
}

fn the_example() -> StationOfM2 {
    station_with(venue_of_the_set())
}

fn channels_of_the_tart(
    station: &StationOfM2,
    stopping_on: Vec<Uuid>,
    counted_parts: CountedParts,
) -> ShownChannelsOfARecipe {
    at_once(read_channels_of_recipe_inner(
        &station.ports(),
        id_of_example(TART),
        stopping_on,
        counted_parts,
    ))
    .expect("the channels of the tart")
}

fn the_tart() -> SoldProduct {
    SoldProduct {
        kind: ProductKind::Recipe,
        id: id_of_example(TART),
    }
}

/// The tart typed at a price in the sheet of a channel, with the box or without packaging.
fn typed(price: &str, vat_rate: &str, boxed: bool) -> SaleCreation {
    let packaging = if boxed {
        vec![TypedPackaging {
            article_id: id_of_example(BOX),
            quantity_per_piece: "1".to_string(),
        }]
    } else {
        Vec::new()
    };
    SaleCreation {
        product: the_tart(),
        price: price.to_string(),
        vat_rate: vat_rate.to_string(),
        packaging,
    }
}

fn margin_typed(
    station: &StationOfM2,
    channel: &str,
    sale: SaleCreation,
) -> Result<ShownMargin, ErrorDto> {
    at_once(read_margin_of_a_sale_inner(
        &station.ports(),
        id_of_example(channel),
        sale,
        CountedParts::ALL,
    ))
}

fn on<'a>(channels: &'a ShownChannelsOfARecipe, name: &str) -> &'a ShownChannelOfARecipe {
    channels
        .channels
        .iter()
        .find(|channel| channel.name == name)
        .unwrap_or_else(|| panic!("no channel {name}"))
}

fn margin_on<'a>(channels: &'a ShownChannelsOfARecipe, name: &str) -> &'a ShownMargin {
    on(channels, name)
        .margin
        .as_ref()
        .unwrap_or_else(|| panic!("the tart is not sold on {name}"))
}

/// AC1: the tart is sold on three channels of four, in the order they were created: Salon de thé
/// at 40,3 %, its target reached from 6,87 €, Commande at 22,8 % and Marché at 11,9 %, under 35 %,
/// each with the price it would need; Événement sells it not. The toolbar says "vendue sur 3
/// canaux", the section its prices typed with tax, and each sale as it is kept.
#[test]
fn cpt_14_7_ac1_the_tart_is_sold_on_three_channels_with_their_margins_and_their_notes() {
    let station = the_example();

    let channels = channels_of_the_tart(&station, Vec::new(), CountedParts::ALL);

    let names: Vec<&str> = channels.channels.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "Salon de th\u{E9}",
            "Commande",
            "March\u{E9}",
            "\u{C9}v\u{E9}nement"
        ]
    );
    assert!(channels.subject_to_vat);
    assert_eq!(
        channels.subtitle_shown.as_deref(),
        Some("vendue sur 3 canaux")
    );
    assert_eq!(
        channels.meta_shown,
        "prix saisis TTC, marge et taux de marque hors taxes"
    );
    let tea_room = margin_on(&channels, "Salon de th\u{E9}");
    assert_eq!(tea_room.price_shown, written("6,90 €"));
    assert_eq!(
        tea_room.vat_rate_shown.as_deref(),
        Some(written("10 %").as_str())
    );
    assert_eq!(
        tea_room.price_excluding_tax_shown.as_deref(),
        Some(written("6,27 €").as_str())
    );
    assert_eq!(tea_room.full_cost_shown, written("3,74 €"));
    assert_eq!(
        tea_room.margin_shown.as_deref(),
        Some(written("2,53 €").as_str())
    );
    assert_eq!(
        tea_room.rate_shown.as_deref(),
        Some(written("40,3 %").as_str())
    );
    assert_eq!(tea_room.state, MarginStateShown::Reached);
    assert_eq!(
        tea_room.note_shown.as_deref(),
        Some(written("À l'objectif de 40 % dès 6,87 € TTC.").as_str())
    );
    let order = margin_on(&channels, "Commande");
    assert_eq!(
        order.rate_shown.as_deref(),
        Some(written("22,8 %").as_str())
    );
    assert_eq!(order.state, MarginStateShown::Under);
    assert_eq!(
        order.note_shown.as_deref(),
        Some(written("Il faudrait 6,54 € TTC pour atteindre 35 %.").as_str())
    );
    let market = margin_on(&channels, "March\u{E9}");
    assert_eq!(
        market.rate_shown.as_deref(),
        Some(written("11,9 %").as_str())
    );
    assert_eq!(
        market.note_shown.as_deref(),
        Some(written("Il faudrait 6,78 € TTC pour atteindre 35 %.").as_str())
    );
    let event = on(&channels, "\u{C9}v\u{E9}nement");
    assert_eq!(event.margin, None);
    assert_eq!(event.sale, None);
    assert_eq!(
        event.target_shown.as_deref(),
        Some(written("Objectif 40 %").as_str())
    );
    assert_eq!(
        event.target_said.as_deref(),
        Some(written("objectif 40 %").as_str())
    );
    let kept = on(&channels, "Commande").sale.as_ref().expect("its sale");
    assert_eq!(kept.price_value, "5,50");
    assert_eq!(kept.vat_rate, None);
    assert_eq!(kept.packaging.len(), 1);
    assert_eq!(kept.packaging[0].article_id, id_of_example(BOX).to_string());
    assert_eq!(kept.packaging[0].quantity_per_piece, "1");
}

/// AC2: 7,50 € typed on Événement with the box gives 6,82 € excluding tax at the channel's 10 %,
/// 4,02 € of full cost, 2,79 € of margin, the core's on figures not rounded where the mockup
/// writes 2,80 €, and 41,0 %, the target of 40 % reached. Nothing is kept.
#[test]
fn cpt_14_7_ac2_the_margin_typed_on_evenement_at_7_50_with_the_box_is_41_percent() {
    let station = the_example();

    let typed = margin_typed(&station, "\u{C9}v\u{E9}nement", typed("7,50 €", "", true))
        .expect("the margin typed");

    assert_eq!(
        typed.price_excluding_tax_shown.as_deref(),
        Some(written("6,82 €").as_str())
    );
    assert_eq!(typed.cost_before_the_channel_shown, written("3,74 €"));
    assert_eq!(typed.packaging_shown, written("0,28 €"));
    assert_eq!(typed.flat_amount_shown, "aucun");
    assert_eq!(typed.full_cost_shown, written("4,02 €"));
    assert_eq!(
        typed.margin_shown.as_deref(),
        Some(written("2,79 €").as_str())
    );
    assert_eq!(
        typed.rate_shown.as_deref(),
        Some(written("41,0 %").as_str())
    );
    assert_eq!(typed.state, MarginStateShown::Reached);
    let channels = channels_of_the_tart(&station, Vec::new(), CountedParts::ALL);
    assert_eq!(on(&channels, "\u{C9}v\u{E9}nement").margin, None);
}

/// AC3: Commande typed at 6,60 € reaches its target at 35,7 %; at a venue not subject to VAT, no
/// card has a VAT rate nor a price excluding tax, and the section says its prices typed alone.
#[test]
fn cpt_14_7_ac3_commande_at_6_60_reaches_35_7_percent_and_without_vat_no_card_says_vat() {
    let station = the_example();
    let mut without_vat = venue_of_the_set();
    without_vat.venue = InMemoryVenue::holding(a_venue().without_vat().build());
    let exempt = station_with(without_vat);

    let at_6_60 = margin_typed(&station, "Commande", typed("6,60", "", true)).expect("the margin");
    let channels = channels_of_the_tart(&exempt, Vec::new(), CountedParts::ALL);

    assert_eq!(
        at_6_60.rate_shown.as_deref(),
        Some(written("35,7 %").as_str())
    );
    assert_eq!(at_6_60.state, MarginStateShown::Reached);
    assert!(!channels.subject_to_vat);
    assert_eq!(channels.meta_shown, "prix saisis, marge et taux de marque");
    for channel in &channels.channels {
        if let Some(margin) = &channel.margin {
            assert_eq!(margin.vat_rate_shown, None, "{}", channel.name);
        }
    }
}

/// AC4: Commande, whose sale waits for its banner to be stopped, is read as not sold: its card
/// empty, the toolbar saying one channel less.
#[test]
fn cpt_14_7_ac4_a_sale_waiting_to_be_stopped_is_read_as_not_sold() {
    let station = the_example();

    let channels =
        channels_of_the_tart(&station, vec![id_of_example("Commande")], CountedParts::ALL);

    assert_eq!(
        channels.subtitle_shown.as_deref(),
        Some("vendue sur 2 canaux")
    );
    assert_eq!(on(&channels, "Commande").margin, None);
    assert_eq!(on(&channels, "Commande").sale, None);
    assert!(on(&channels, "Salon de th\u{E9}").margin.is_some());
}

/// AC5: at a venue without a price of the kWh, the toolbar says the cost incomplete, the section
/// the margins at most, and each card its cost at least, its margin and rate in amber with "Marge
/// au plus : le coût est incomplet.".
#[test]
fn cpt_14_7_ac5_without_a_price_of_the_kwh_each_card_is_at_least_and_its_margin_at_most() {
    let mut without_kwh = venue_of_the_set();
    without_kwh.kwh_prices = InMemoryKwhPrices::holding(&[]);
    let station = station_with(without_kwh);

    let channels = channels_of_the_tart(&station, Vec::new(), CountedParts::ALL);

    assert_eq!(
        channels.subtitle_shown.as_deref(),
        Some("co\u{FB}t incomplet")
    );
    assert_eq!(
        channels.meta_shown,
        "marges au plus, le co\u{FB}t est incomplet"
    );
    let tea_room = margin_on(&channels, "Salon de th\u{E9}");
    assert_eq!(
        tea_room.cost_before_the_channel_shown,
        written("au moins 3,70 €")
    );
    assert_eq!(tea_room.full_cost_shown, written("au moins 3,70 €"));
    assert_eq!(
        tea_room.rate_shown.as_deref(),
        Some(written("41,0 %").as_str())
    );
    assert_eq!(tea_room.state, MarginStateShown::Incomplete);
    assert_eq!(
        tea_room.note_shown.as_deref(),
        Some("Marge au plus : le co\u{FB}t est incomplet.")
    );
    assert_eq!(
        margin_on(&channels, "Commande").full_cost_shown,
        written("au moins 3,98 €")
    );
}

/// Labour left out: the section says the prices typed alone, what is left out being on the lines
/// of the breakdown and in Réglages.
#[test]
fn rc_2_counted_parts_without_labour_the_section_says_the_prices_typed_alone() {
    let station = the_example();

    let channels = channels_of_the_tart(
        &station,
        Vec::new(),
        CountedParts {
            labour: false,
            ..CountedParts::ALL
        },
    );

    assert_eq!(
        channels.meta_shown,
        "prix saisis TTC, marge et taux de marque hors taxes"
    );
    assert_eq!(
        margin_on(&channels, "Salon de th\u{E9}")
            .rate_shown
            .as_deref(),
        Some(written("72,2 %").as_str())
    );
}

/// A price typed at zero or that is no price is refused on its field, as selling would refuse
/// it, and a quantity of a packaging at zero on its place in the list.
#[test]
fn cpt_14_7_a_sale_typed_wrong_is_refused_on_its_field() {
    let station = the_example();
    let field_of = |error: &ErrorDto| {
        serde_json::to_value(error).expect("JSON")["data"]["field"]
            .as_str()
            .map(str::to_string)
    };

    let zero = margin_typed(&station, "\u{C9}v\u{E9}nement", typed("0", "", false))
        .expect_err("a price of zero");
    let text = margin_typed(&station, "\u{C9}v\u{E9}nement", typed("cher", "", false))
        .expect_err("no price");
    let mut none_per_piece = typed("7,50", "", true);
    none_per_piece.packaging[0].quantity_per_piece = "0".to_string();
    let quantity = margin_typed(&station, "\u{C9}v\u{E9}nement", none_per_piece)
        .expect_err("no box per piece");

    assert_eq!(field_of(&zero).as_deref(), Some("price"));
    assert_eq!(field_of(&text).as_deref(), Some("price"));
    assert_eq!(
        field_of(&quantity).as_deref(),
        Some("packaging.0.quantityPerPiece")
    );
}
