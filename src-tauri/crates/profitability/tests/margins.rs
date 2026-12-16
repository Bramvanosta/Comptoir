//! The margins of the products on the channels (CPT-14.2 AC5, and AC1 to AC4 through the use
//! cases) read today at the venue, for one product on every channel and for every product of one
//! channel, those under the target or incomplete first, on the example data set kept in memory.
//! Examples of a fictional tea room.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::sync::Arc;

use comptoir_example_data::{article_id, channel_id, recipe_id};
use comptoir_journal::ChangeRecorder;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit, at_once};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Amount, Ratio, Refusal, shown_percent};
use comptoir_profitability::testing::{
    InMemoryChannels, InMemoryCostsToRead, InMemoryFixedCharges, InMemoryKwhPrices, InMemoryVenue,
    InMemoryVenueSettings, InMemoryWorkSettings, a_channel, a_channel_id, a_sale, a_sale_id,
    a_venue,
};
use comptoir_profitability::{
    ArticleId, Channel, ChannelId, CostReadFailure, CountedParts, Margin, MarginState,
    NO_VENUE_MESSAGE, Product, RecipeId, Sale, SaleOutcome, Venue, read_margins_of_product,
    read_margins_on_channel, unknown_channel_message,
};

use support::channel_cost_cases::{
    channels_of_the_set, products_of_the_set_to_sell, sales_of_the_set,
};
use support::example_set::{example_set_to_cost, recipes_of_the_set_linked, settings_of_the_set};
use support::full_cost_cases::{case_of, shown};
use support::id;
use support::margin_cases::assert_margin_as_the_case_writes;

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

/// The venue given, or none, with the settings, the channels of the set and the sales given.
fn a_station_selling(venue: Option<Venue>, sales: &[Sale]) -> TheVenue {
    a_station_with(venue, &channels_of_the_set(), sales)
}

/// The venue given, or none, with the settings of the set, the channels and the sales given.
fn a_station_with(venue: Option<Venue>, channels: &[Channel], sales: &[Sale]) -> TheVenue {
    let settings = settings_of_the_set();
    let stores = InMemoryVenueSettings {
        venue: venue.map(InMemoryVenue::holding).unwrap_or_default(),
        charges: InMemoryFixedCharges::holding(&settings.fixed_charges),
        work: InMemoryWorkSettings::holding(
            settings.target_hourly_rate.values(),
            settings.production_hours.values(),
        ),
        kwh_prices: InMemoryKwhPrices::holding(settings.kwh_price.values()),
        channels: InMemoryChannels::holding(channels).selling(sales),
        ..InMemoryVenueSettings::default()
    };
    let recorder = ChangeRecorder::new(
        Arc::new(FixedClock::at(time("2026-11-30T10:00:00Z"))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    );
    InMemoryWriteUnit::new(stores, recorder)
}

/// The venue of the set, subject to VAT, selling what is given.
fn a_venue_selling(sales: &[Sale]) -> TheVenue {
    a_station_selling(Some(a_venue().build()), sales)
}

fn of_product(venue: &TheVenue, product: Product) -> Result<Vec<Margin>, Refusal<SaleOutcome>> {
    let today = on_the_sets_today();
    let (costs, products) = (the_costs(), products_of_the_set_to_sell());
    let ports = costs.margin_ports(venue, &products, &today);
    match at_once(read_margins_of_product(ports, product)) {
        Ok(read) => read,
        Err(CostReadFailure::Reading(error)) => panic!("the read: {error}"),
        Err(CostReadFailure::Fault(fault)) => panic!("{fault}"),
    }
}

fn on_channel(
    venue: &TheVenue,
    channel: ChannelId,
    labour: CountedParts,
) -> Result<Vec<Margin>, Refusal<SaleOutcome>> {
    let today = on_the_sets_today();
    let (costs, products) = (the_costs(), products_of_the_set_to_sell());
    let ports = costs.margin_ports(venue, &products, &today);
    match at_once(read_margins_on_channel(ports, channel, labour)) {
        Ok(read) => read,
        Err(CostReadFailure::Reading(error)) => panic!("the read: {error}"),
        Err(CostReadFailure::Fault(fault)) => panic!("{fault}"),
    }
}

fn the_tart() -> Product {
    Product::Recipe(RecipeId::from(recipe_id::TARTELETTE))
}

fn the_entremets() -> Product {
    Product::Recipe(RecipeId::from(recipe_id::ENTREMETS))
}

fn the_lemonade() -> Product {
    Product::Article(ArticleId::from(article_id::LIMONADE))
}

fn recipe(id: uuid::Uuid) -> Product {
    Product::Recipe(RecipeId::from(id))
}

/// The state of each margin with labour or without it, in their order.
fn states(margins: &[Margin], labour: CountedParts) -> Vec<(Product, MarginState)> {
    margins
        .iter()
        .map(|margin| {
            let total = margin.total(labour).expect("a VAT rate");
            (margin.product(), total.state)
        })
        .collect()
}

#[test]
fn ac1_and_ac2_the_tart_on_every_channel_reaches_its_target_on_salon_de_the_and_is_under_it_on_commande_and_marche()
 {
    let venue = a_venue_selling(&sales_of_the_set());

    let margins = of_product(&venue, the_tart()).expect("a venue");

    let channels: Vec<ChannelId> = margins.iter().map(Margin::channel_id).collect();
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
    let shown_with_labour: Vec<(String, String, MarginState, Option<Amount>)> = margins
        .iter()
        .map(|margin| {
            let total = margin.total(CountedParts::ALL).expect("a VAT rate");
            (
                shown(&total.margin),
                shown_percent(&total.rate),
                total.state,
                total.minimum_price.clone(),
            )
        })
        .collect();
    assert_eq!(
        shown_with_labour,
        [
            (
                "2,53 €".to_string(),
                "40,3".to_string(),
                MarginState::Reached,
                Some(Amount::of_cents(687))
            ),
            (
                "1,19 €".to_string(),
                "22,8".to_string(),
                MarginState::Under,
                Some(Amount::of_cents(654))
            ),
            (
                "0,57 €".to_string(),
                "11,9".to_string(),
                MarginState::Under,
                Some(Amount::of_cents(678))
            ),
        ]
    );
    let case = case_of("Tartelette citron meringuée");
    for (margin, on) in margins.iter().zip(&case.channels) {
        assert_margin_as_the_case_writes(margin, &case, on);
    }
}

#[test]
fn ac3_the_entremets_read_through_the_use_case_is_incomplete_on_commande_with_a_margin_at_most() {
    let venue = a_venue_selling(&sales_of_the_set());

    let margins = of_product(&venue, the_entremets()).expect("a venue");

    let [on_commande] = margins.as_slice() else {
        panic!("the entremets is sold on Commande alone: {margins:?}");
    };
    let total = on_commande.total(CountedParts::ALL).expect("a VAT rate");
    assert_eq!(total.state, MarginState::Incomplete);
    assert_eq!(total.minimum_price, None);
    let case = case_of("Entremets framboise pistache");
    assert_margin_as_the_case_writes(on_commande, &case, &case.channels[0]);
}

#[test]
fn ac4_at_a_venue_not_subject_to_vat_the_tart_on_marche_has_a_margin_of_0_83_and_a_rate_of_16_5() {
    let venue = a_station_selling(Some(a_venue().without_vat().build()), &sales_of_the_set());

    let margins = of_product(&venue, the_tart()).expect("a venue");

    let on_the_market = margins
        .iter()
        .find(|margin| margin.channel_id() == ChannelId::from(channel_id::MARCHE))
        .expect("the tart on Marché");
    let total = on_the_market.total(CountedParts::ALL).expect("no VAT rate");
    assert_eq!(on_the_market.price_including_tax, Amount::of_cents(500));
    assert_eq!(shown(&total.margin), "0,83 €");
    assert_eq!(shown_percent(&total.rate), "16,5");
}

#[test]
fn ac5_the_products_of_commande_under_the_target_or_incomplete_come_first_each_group_in_the_order_of_their_names()
 {
    let venue = a_venue_selling(&sales_of_the_set());

    let margins = on_channel(
        &venue,
        ChannelId::from(channel_id::COMMANDE),
        CountedParts::ALL,
    )
    .expect("Commande is a channel");

    assert_eq!(
        states(&margins, CountedParts::ALL),
        [
            (the_entremets(), MarginState::Incomplete),
            (recipe(recipe_id::PARIS_BREST), MarginState::Under),
            (the_tart(), MarginState::Under),
            (recipe(recipe_id::FLAN), MarginState::Reached),
            (the_lemonade(), MarginState::Reached),
        ]
    );
}

#[test]
fn ac5_on_marche_the_tart_under_the_target_comes_first_with_labour_and_takes_its_place_by_its_name_without_it()
 {
    let venue = a_venue_selling(&sales_of_the_set());
    let marche = ChannelId::from(channel_id::MARCHE);

    let with_labour = on_channel(&venue, marche, CountedParts::ALL).expect("Marché is a channel");
    let without_labour = on_channel(&venue, marche, CountedParts::ALL.without_labour())
        .expect("Marché is a channel");

    assert_eq!(
        states(&with_labour, CountedParts::ALL),
        [
            (the_tart(), MarginState::Under),
            (recipe(recipe_id::CAFE_CREME), MarginState::Reached),
            (recipe(recipe_id::CHOCOLAT_CHAUD), MarginState::Reached),
            (recipe(recipe_id::COOKIE), MarginState::Reached),
            (recipe(recipe_id::FINANCIER), MarginState::Reached),
            (recipe(recipe_id::FLAN), MarginState::Reached),
            (the_lemonade(), MarginState::Reached),
            (recipe(recipe_id::MATCHA_LATTE), MarginState::Reached),
            (recipe(recipe_id::THE_VERT_SENCHA), MarginState::Reached),
        ]
    );
    assert_eq!(
        states(&without_labour, CountedParts::ALL.without_labour()),
        [
            (recipe(recipe_id::CAFE_CREME), MarginState::Reached),
            (recipe(recipe_id::CHOCOLAT_CHAUD), MarginState::Reached),
            (recipe(recipe_id::COOKIE), MarginState::Reached),
            (recipe(recipe_id::FINANCIER), MarginState::Reached),
            (recipe(recipe_id::FLAN), MarginState::Reached),
            (the_lemonade(), MarginState::Reached),
            (recipe(recipe_id::MATCHA_LATTE), MarginState::Reached),
            (the_tart(), MarginState::Reached),
            (recipe(recipe_id::THE_VERT_SENCHA), MarginState::Reached),
        ]
    );
}

#[test]
fn ac5_a_product_whose_vat_rate_is_missing_has_no_margin_and_comes_first_as_one_to_look_at() {
    let channel = a_channel()
        .with_id(a_channel_id(9))
        .named("Canal exemple")
        .aiming_at(Ratio::from(35))
        .build();
    let mut channels = channels_of_the_set();
    channels.push(channel.clone());
    let sales = [
        a_sale()
            .with_id(a_sale_id(98))
            .of(the_lemonade())
            .on(channel.id())
            .at(Amount::of_cents(350))
            .with_vat_rate(Ratio::of(55, 10))
            .build(),
        a_sale()
            .with_id(a_sale_id(99))
            .of(the_tart())
            .on(channel.id())
            .at(Amount::of_cents(690))
            .build(),
    ];
    let venue = a_station_with(Some(a_venue().build()), &channels, &sales);

    let margins = on_channel(&venue, channel.id(), CountedParts::ALL).expect("a channel");

    let products: Vec<Product> = margins.iter().map(Margin::product).collect();
    assert_eq!(products, [the_tart(), the_lemonade()]);
    let missing = margins[0]
        .total(CountedParts::ALL)
        .expect_err("no VAT rate");
    assert_eq!(missing.channel_name, "Canal exemple");
    assert!(margins[0].is_to_look_at(CountedParts::ALL));
    let lemonade = margins[1]
        .total(CountedParts::ALL)
        .expect("a rate of its own");
    assert_eq!(lemonade.state, MarginState::Reached);
}

#[test]
fn a_product_sold_nowhere_has_no_margin_and_needs_no_venue() {
    let venue = a_station_selling(None, &[]);

    let margins = of_product(&venue, the_tart()).expect("nothing to compute");

    assert!(margins.is_empty());
}

#[test]
fn a_channel_nothing_is_sold_on_has_no_margin() {
    let venue = a_venue_selling(&sales_of_the_set());

    let margins = on_channel(
        &venue,
        ChannelId::from(channel_id::EVENEMENT),
        CountedParts::ALL,
    )
    .expect("Événement is a channel");

    assert!(margins.is_empty());
}

#[test]
fn refuses_a_station_without_a_venue_since_whether_vat_applies_is_not_known() {
    let venue = a_station_selling(None, &sales_of_the_set());

    let of_the_tart = of_product(&venue, the_tart()).expect_err("no venue");
    let on_commande = on_channel(
        &venue,
        ChannelId::from(channel_id::COMMANDE),
        CountedParts::ALL,
    )
    .expect_err("no venue");

    for refusal in [of_the_tart, on_commande] {
        assert_eq!(refusal.outcome, SaleOutcome::NoVenue);
        assert_eq!(refusal.message, NO_VENUE_MESSAGE);
    }
}

#[test]
fn refuses_a_channel_none_has() {
    let venue = a_venue_selling(&sales_of_the_set());
    let unknown = ChannelId::from(id(0xc9));

    let refusal = on_channel(&venue, unknown, CountedParts::ALL).expect_err("no such channel");

    assert_eq!(refusal.outcome, SaleOutcome::UnknownChannel);
    assert_eq!(refusal.message, unknown_channel_message(unknown));
}
