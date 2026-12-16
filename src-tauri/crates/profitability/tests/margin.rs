//! The margin of a product on a channel, its rate, its state against the target of the channel and
//! its minimum price (CPT-14.2 AC1 to AC4), computed from the example data set and proven against
//! the reference cases of M2: the tart at the target on Salon de thé, under it on Commande with its
//! box, the entremets whose cost is incomplete, and the tart at a venue not subject to VAT.
//! Examples of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use comptoir_example_data::{channel_id, example_data, recipe_id};
use comptoir_kernel::{Amount, BigInt, CalendarDay, Ratio, Sign, shown_percent};
use comptoir_profitability::testing::{a_channel, a_sale, a_sale_id, a_venue};
use comptoir_profitability::{
    ArticleId, Channel, ChannelFullCost, ChannelId, CostBeforeTheChannel, CostFault, CountedParts,
    Margin, MarginState, MarginTotal, Product, RecipeId, Sale, VatRateOnAChannel, Venue,
    channel_full_costs_of, full_costs_of, margins_of,
};
use support::channel_cost_cases::{
    articles_of_the_set_to_sell, channels_of_the_set, sales_of_the_set,
};
use support::example_set::{example_set_to_cost, recipes_of_the_set_linked, settings_of_the_set};
use support::full_cost_cases::{case_of, shown};
use support::margin_cases::assert_margin_as_the_case_writes;
use uuid::Uuid;

fn today() -> CalendarDay {
    example_data().today
}

/// The venue of the set: subject to VAT.
fn subject_to_vat() -> Venue {
    a_venue().build()
}

/// The full cost on its channel of each sale given, on the set's today, among the channels given.
fn costed(sales: &[Sale], channels: &[Channel]) -> Vec<ChannelFullCost> {
    let prices = example_set_to_cost(None).articles;
    let full_costs = full_costs_of(
        &recipes_of_the_set_linked(),
        &prices,
        &settings_of_the_set(),
        &today(),
    )
    .unwrap_or_else(|fault| panic!("{fault}"));
    channel_full_costs_of(
        sales,
        channels,
        &full_costs,
        &articles_of_the_set_to_sell(),
        &prices,
        &today(),
    )
    .unwrap_or_else(|fault| panic!("{fault}"))
}

/// The margin of each sale given, on the channels given, at the venue given.
fn margins_at(sales: &[Sale], channels: &[Channel], venue: &Venue) -> Vec<Margin> {
    margins_of(costed(sales, channels), sales, channels, venue)
        .unwrap_or_else(|fault| panic!("{fault}"))
}

/// The margin of every sale of the set, at the set's venue.
fn every_margin() -> Vec<Margin> {
    margins_at(
        &sales_of_the_set(),
        &channels_of_the_set(),
        &subject_to_vat(),
    )
}

fn margin_of(product: Product, channel: Uuid, margins: &[Margin]) -> &Margin {
    let channel = ChannelId::from(channel);
    margins
        .iter()
        .find(|margin| margin.product() == product && margin.channel_id() == channel)
        .unwrap_or_else(|| panic!("the margin of {product:?} on {channel}"))
}

fn sale_of(product: Product, channel: Uuid) -> Sale {
    sales_of_the_set()
        .into_iter()
        .find(|sale| sale.product() == product && sale.channel_id() == ChannelId::from(channel))
        .unwrap_or_else(|| panic!("{product:?} sold on {channel}"))
}

fn the_tart() -> Product {
    Product::Recipe(RecipeId::from(recipe_id::TARTELETTE))
}

fn the_entremets() -> Product {
    Product::Recipe(RecipeId::from(recipe_id::ENTREMETS))
}

fn with_labour(margin: &Margin) -> MarginTotal {
    margin
        .total(CountedParts::ALL)
        .unwrap_or_else(|missing| panic!("{}", missing.message()))
}

fn percent(numerator: i64, denominator: i64) -> Ratio {
    Ratio::of(numerator, denominator)
}

/// The case of the product on the channel named, as the file writes it.
#[track_caller]
fn assert_as_written(margin: &Margin, product: &str, channel: &str) {
    let case = case_of(product);
    let on = case
        .channels
        .iter()
        .find(|on| on.channel == channel)
        .unwrap_or_else(|| panic!("the case of {product} on {channel}"));
    assert_margin_as_the_case_writes(margin, &case, on);
}

#[test]
fn ac1_the_tart_at_6_90_at_10_percent_on_salon_de_the_with_a_target_of_40_percent_has_a_margin_of_2_53_a_rate_of_40_3_at_the_target_and_a_minimum_price_of_6_87()
 {
    let margins = every_margin();
    let tart = margin_of(the_tart(), channel_id::SALON_DE_THE, &margins);

    assert_eq!(tart.price_including_tax, Amount::of_cents(690));
    assert_eq!(
        tart.vat_rate,
        VatRateOnAChannel::FromTheChannel(Ratio::from(10))
    );
    assert_eq!(tart.target, Some(Ratio::from(40)));
    let total = with_labour(tart);
    let figures = tart.figures.as_ref().expect("a VAT rate");
    assert_eq!(
        total.margin,
        figures
            .price_excluding_tax
            .minus(&tart.full_cost.total(CountedParts::ALL).per_piece),
        "the price excluding tax minus the full cost on the channel, exact"
    );
    assert_eq!(shown(&total.margin), "2,53 €");
    assert_eq!(shown_percent(&total.rate), "40,3");
    assert_eq!(total.state, MarginState::Reached);
    assert_eq!(total.minimum_price, Some(Amount::of_cents(687)));
    assert_as_written(tart, "Tartelette citron meringuée", "Salon de thé");
}

#[test]
fn ac2_the_tart_at_5_50_at_5_5_percent_on_commande_with_its_box_and_a_target_of_35_percent_has_a_margin_of_1_19_a_rate_of_22_8_under_the_target_and_a_minimum_price_of_6_54()
 {
    let margins = every_margin();
    let tart = margin_of(the_tart(), channel_id::COMMANDE, &margins);

    assert_eq!(tart.price_including_tax, Amount::of_cents(550));
    assert_eq!(
        tart.vat_rate,
        VatRateOnAChannel::FromTheChannel(percent(55, 10))
    );
    assert_eq!(
        shown(&tart.full_cost.total(CountedParts::ALL).per_piece),
        "4,02 €"
    );
    let total = with_labour(tart);
    assert_eq!(shown(&total.margin), "1,19 €");
    assert_eq!(shown_percent(&total.rate), "22,8");
    assert_eq!(total.state, MarginState::Under);
    assert_eq!(total.minimum_price, Some(Amount::of_cents(654)));
    assert_as_written(tart, "Tartelette citron meringuée", "Commande");
}

#[test]
fn ac3_the_entremets_whose_cost_is_incomplete_has_a_margin_and_a_rate_at_most_its_state_incomplete_above_its_target_and_no_minimum_price()
 {
    let margins = every_margin();
    let entremets = margin_of(the_entremets(), channel_id::COMMANDE, &margins);

    let total = with_labour(entremets);
    assert!(!entremets.full_cost.total(CountedParts::ALL).is_complete());
    assert!(!total.is_complete(), "the margin and the rate are at most");
    assert_eq!(shown(&total.margin), "28,85 €");
    assert_eq!(shown_percent(&total.rate), "63,4");
    assert_eq!(
        total.state,
        MarginState::Incomplete,
        "above its target of 35 %"
    );
    assert_eq!(total.minimum_price, None);
    let without = entremets
        .total(CountedParts::ALL.without_labour())
        .expect("a VAT rate");
    assert_eq!(without.state, MarginState::Incomplete);
    assert_eq!(without.minimum_price, None);
    assert_as_written(entremets, "Entremets framboise pistache", "Commande");
}

#[test]
fn ac3_the_entremets_whose_cost_is_incomplete_is_incomplete_under_its_target_too() {
    let sold_cheap = a_sale()
        .with_id(a_sale_id(1))
        .of(the_entremets())
        .on(ChannelId::from(channel_id::COMMANDE))
        .at(Amount::of_cents(1500))
        .build();

    let margins = margins_at(&[sold_cheap], &channels_of_the_set(), &subject_to_vat());

    let total = with_labour(&margins[0]);
    assert_eq!(
        total.rate.compare(&Ratio::from(35)),
        Sign::Negative,
        "the rate is under the target"
    );
    assert_eq!(total.state, MarginState::Incomplete);
    assert_eq!(total.minimum_price, None);
    assert!(margins[0].is_to_look_at(CountedParts::ALL));
}

#[test]
fn ac4_at_a_venue_not_subject_to_vat_the_tart_at_5_00_on_marche_has_a_margin_of_0_83_and_a_rate_of_16_5_on_the_price_typed()
 {
    let venue = a_venue().without_vat().build();
    let sale = sale_of(the_tart(), channel_id::MARCHE);

    let margins = margins_at(&[sale], &channels_of_the_set(), &venue);

    let tart = &margins[0];
    assert_eq!(tart.vat_rate, VatRateOnAChannel::NotSubjectToVat);
    let figures = tart.figures.as_ref().expect("no VAT rate is missing");
    assert_eq!(figures.price_excluding_tax, Amount::of_cents(500));
    assert_eq!(
        shown(&tart.full_cost.total(CountedParts::ALL).per_piece),
        "4,17 €"
    );
    let total = with_labour(tart);
    assert_eq!(shown(&total.margin), "0,83 €");
    assert_eq!(shown_percent(&total.rate), "16,5");
    assert_eq!(total.state, MarginState::Under);
    assert_eq!(
        total.minimum_price,
        Some(Amount::of_cents(643)),
        "4,17 € over 65 %, without VAT"
    );
}

#[test]
fn every_channel_case_of_m2_has_the_margin_the_file_writes() {
    let margins = every_margin();

    let cases = [
        (
            "Tartelette citron meringuée",
            the_tart(),
            channel_id::SALON_DE_THE,
            "Salon de thé",
        ),
        (
            "Tartelette citron meringuée",
            the_tart(),
            channel_id::COMMANDE,
            "Commande",
        ),
        (
            "Tartelette citron meringuée",
            the_tart(),
            channel_id::MARCHE,
            "Marché",
        ),
        (
            "Entremets framboise pistache",
            the_entremets(),
            channel_id::COMMANDE,
            "Commande",
        ),
        (
            "Limonade 33 cl",
            Product::Article(ArticleId::from(comptoir_example_data::article_id::LIMONADE)),
            channel_id::COMMANDE,
            "Commande",
        ),
        (
            "Limonade 33 cl",
            Product::Article(ArticleId::from(comptoir_example_data::article_id::LIMONADE)),
            channel_id::MARCHE,
            "Marché",
        ),
    ];
    let written: usize = [
        "Tartelette citron meringuée",
        "Entremets framboise pistache",
        "Limonade 33 cl",
    ]
    .iter()
    .map(|product| case_of(product).channels.len())
    .sum();
    assert_eq!(written, cases.len(), "every channel case of the file");
    for (name, product, channel, channel_name) in cases {
        assert_as_written(margin_of(product, channel, &margins), name, channel_name);
    }
}

#[test]
fn the_tart_without_labour_has_its_margin_on_its_full_cost_without_labour() {
    let margins = every_margin();
    let tart = margin_of(the_tart(), channel_id::SALON_DE_THE, &margins);

    let figures = tart.figures.as_ref().expect("a VAT rate");
    let without = tart
        .total(CountedParts::ALL.without_labour())
        .expect("a VAT rate");
    assert_eq!(
        without.margin,
        figures.price_excluding_tax.minus(
            &tart
                .full_cost
                .total(CountedParts::ALL.without_labour())
                .per_piece
        )
    );
    // 6,27 € minus 1,74 € is 4,53 €, 72,2 % of the price excluding tax.
    assert_eq!(shown(&without.margin), "4,53 €");
    assert_eq!(shown_percent(&without.rate), "72,2");
    assert_eq!(without.state, MarginState::Reached);
    // 1,744… € over 60 %, times 1,10: 3,197… €, rounded up.
    assert_eq!(without.minimum_price, Some(Amount::of_cents(320)));
}

#[test]
fn the_minimum_price_reaches_the_target_and_a_cent_less_does_not() {
    for margin in every_margin() {
        let Ok(total) = margin.total(CountedParts::ALL) else {
            panic!("a VAT rate");
        };
        let Some(minimum) = &total.minimum_price else {
            continue;
        };
        let target = margin.target.as_ref().expect("a target");
        let at = |price: Amount| {
            let sold = sale_of(margin.product(), margin.channel_id().into());
            let sale = sold
                .priced_at(price)
                .unwrap_or_else(|refusal| panic!("{}", refusal.message))
                .unwrap_or(sold);
            let margins = margins_at(&[sale], &channels_of_the_set(), &subject_to_vat());
            with_labour(&margins[0]).clone()
        };
        let reached = at(minimum.clone());
        assert_eq!(reached.state, MarginState::Reached, "at {}", shown(minimum));
        assert_ne!(reached.rate.compare(target), Sign::Negative);
        let under = at(minimum.minus(&Amount::of_cents(1)));
        assert_eq!(
            under.state,
            MarginState::Under,
            "a cent under {}",
            shown(minimum)
        );
    }
}

#[test]
fn a_channel_without_a_target_gives_no_state_against_it_and_no_minimum_price() {
    let channel = a_channel().with_vat_rate(Ratio::from(10)).build();
    let sale = a_sale()
        .of(the_tart())
        .on(channel.id())
        .at(Amount::of_cents(690))
        .build();

    let margins = margins_at(&[sale], &[channel], &subject_to_vat());

    let total = with_labour(&margins[0]);
    assert_eq!(margins[0].target, None);
    assert_eq!(shown(&total.margin), "2,53 €");
    assert_eq!(total.state, MarginState::NoTarget);
    assert_eq!(total.minimum_price, None);
    assert!(!margins[0].is_to_look_at(CountedParts::ALL));
}

#[test]
fn a_product_without_a_vat_rate_on_a_channel_without_one_has_no_margin_and_names_the_channel() {
    let channel = a_channel()
        .named("Canal exemple")
        .aiming_at(Ratio::from(40))
        .build();
    let sale = a_sale()
        .of(the_tart())
        .on(channel.id())
        .at(Amount::of_cents(690))
        .build();

    let margins = margins_at(&[sale], std::slice::from_ref(&channel), &subject_to_vat());

    let missing = margins[0]
        .total(CountedParts::ALL)
        .expect_err("no VAT rate");
    assert_eq!(missing.channel_id, channel.id());
    assert_eq!(missing.channel_name, "Canal exemple");
    assert!(margins[0].is_to_look_at(CountedParts::ALL));
}

#[test]
fn a_rate_of_its_own_is_the_rate_the_margin_takes() {
    let sale = a_sale()
        .of(the_tart())
        .on(ChannelId::from(channel_id::SALON_DE_THE))
        .at(Amount::of_cents(690))
        .with_vat_rate(percent(55, 10))
        .build();

    let margins = margins_at(&[sale], &channels_of_the_set(), &subject_to_vat());

    assert_eq!(
        margins[0].vat_rate,
        VatRateOnAChannel::OfItsOwn(percent(55, 10))
    );
    let figures = margins[0].figures.as_ref().expect("a VAT rate");
    // 6,90 € over 1,055.
    assert_eq!(shown(&figures.price_excluding_tax), "6,54 €");
}

#[test]
fn a_product_sold_under_its_cost_has_a_margin_and_a_rate_below_zero() {
    let sale = a_sale()
        .of(the_tart())
        .on(ChannelId::from(channel_id::SALON_DE_THE))
        .at(Amount::of_cents(220))
        .build();

    let margins = margins_at(&[sale], &channels_of_the_set(), &subject_to_vat());

    let total = with_labour(&margins[0]);
    // 2,00 € excluding tax minus 3,744… €.
    assert_eq!(
        total.margin,
        Amount::of_cents(200).minus(&margins[0].full_cost.total(CountedParts::ALL).per_piece)
    );
    assert_eq!(total.margin.rounded_to_cents(), BigInt::from(-174));
    assert_eq!(shown_percent(&total.rate), "-87,2");
    assert_eq!(total.state, MarginState::Under);
    assert_eq!(total.minimum_price, Some(Amount::of_cents(687)));
}

#[test]
fn a_full_cost_whose_sale_is_not_given_is_a_fault_naming_the_sale() {
    let sale = sale_of(the_tart(), channel_id::SALON_DE_THE);
    let costs = costed(std::slice::from_ref(&sale), &channels_of_the_set());

    let fault = margins_of(costs, &[], &channels_of_the_set(), &subject_to_vat());

    assert_eq!(
        fault,
        Err(CostFault::MarginSaleNotGiven { sale: sale.id() })
    );
}

#[test]
fn rc_2_counted_parts_the_tart_on_commande_counts_its_material_alone_and_its_box_still() {
    let margins = every_margin();
    let tart = margin_of(the_tart(), channel_id::COMMANDE, &margins);
    let CostBeforeTheChannel::Recipe(full_cost) = &tart.full_cost.before_the_channel else {
        panic!("the tart is a recipe");
    };

    let alone = tart.full_cost.total(CountedParts::MATERIAL_ALONE);
    let total = tart
        .total(CountedParts::MATERIAL_ALONE)
        .expect("a VAT rate");

    assert_eq!(
        shown(&alone.per_piece),
        "1,08 €",
        "0,80 € of material and 0,28 € of box"
    );
    assert_eq!(
        alone.per_piece,
        full_cost
            .per_unit_of(&full_cost.material.total)
            .amount()
            .plus(&tart.full_cost.channel_costs.total)
    );
    let figures = tart.figures.as_ref().expect("a VAT rate");
    assert_eq!(
        total.margin,
        figures.price_excluding_tax.minus(&alone.per_piece)
    );
    assert_eq!(shown_percent(&total.rate), "79,3");
    assert_eq!(
        total.state,
        MarginState::Reached,
        "the target of 35 % unchanged"
    );
    assert_eq!(tart.target, Some(Ratio::from(35)));
}

#[test]
fn rc_2_counted_parts_each_part_left_out_lowers_the_cost_and_raises_the_rate_of_the_tart() {
    let margins = every_margin();
    let tart = margin_of(the_tart(), channel_id::SALON_DE_THE, &margins);
    let rate_of = |counted: CountedParts| {
        let total = tart.total(counted).expect("a VAT rate");
        shown_percent(&total.rate)
    };

    assert_eq!(rate_of(CountedParts::ALL), "40,3");
    assert_eq!(rate_of(CountedParts::ALL.without_labour()), "72,2");
    assert_eq!(rate_of(CountedParts::ALL.without_energy()), "41,0");
    assert_eq!(rate_of(CountedParts::ALL.without_workshop()), "54,7");
    assert_eq!(rate_of(CountedParts::MATERIAL_ALONE), "87,2");
    assert!(!tart.is_to_look_at(CountedParts::MATERIAL_ALONE));
}
