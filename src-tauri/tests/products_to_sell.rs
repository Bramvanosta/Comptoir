//! What the screen Canaux reads beside the channels (CPT-13.11 AC2 to AC4), on the example data set
//! of M2 in memory, composed as the application composes it (`FullCostsPorts`): the products a
//! channel may still sell, searched by the core, each with the full cost it would have there; the
//! choices of VAT of a product on a channel; and its choices of packaging. The lemonade is taken
//! off Commande first, as the mockup `Rentabilite-canal-article` draws Commande without it. On
//! SQLite: `channels_on_sqlite.rs`. Then the products a channel sells as the table of Canaux shows
//! them (CPT-13.5). Every figure is an example.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod costs_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod full_costs_support;

use comptoir_example_data::example_data;
use comptoir_journal::Actor;
use comptoir_journal::testing::{TheseIds, at_once};
use comptoir_kernel::Ratio;
use comptoir_lib::commands::{
    list_packaging_choices_inner, list_products_to_sell_inner, list_vat_rate_choices_inner,
    read_margins_of_product_inner, read_products_sold_on_channel_inner,
};
use comptoir_lib::contract::{
    CountedParts, ErrorDto, MarginStateShown, PackagingChoice, ProductKind, ProductProposals,
    ProductsSoldOnChannel, SoldProduct, VatRateChoice,
};
use comptoir_profitability::testing::{InMemoryVenue, a_venue};
use comptoir_profitability::{
    ChangeChannelRequest, ChannelChange, ChannelPorts, ChannelWithIdsPorts, CreateChannelRequest,
    Product, SalePorts, SetProductVatRateRequest, StopSellingRequest, change_channel,
    create_channel, set_product_vat_rate, stop_selling,
};
use costs_support::the_example_set_with_its_steps;
use full_costs_support::{StationOfM2, id_of_example, venue_of_the_set, written};
use serde_json::{Value, json};
use uuid::Uuid;

/// The example data set of M2 in memory on its today, the lemonade taken off Commande.
fn the_example_without_the_lemonade_on_commande() -> StationOfM2 {
    let station = the_example_of_m2_with(venue_of_the_set());
    let stopped = at_once(stop_selling(
        SalePorts {
            writes: &station.venue,
        },
        StopSellingRequest {
            channel_id: id_of_example("Commande").into(),
            product: Product::Article(id_of_example("Limonade 33 cl").into()),
            actor: Actor::Person,
        },
    ));
    stopped
        .expect("the unit")
        .expect("the lemonade taken off Commande");
    station
}

fn the_example_of_m2_with(
    venue: comptoir_profitability::testing::InMemoryVenueSettings,
) -> StationOfM2 {
    let today = example_data().today.to_string();
    StationOfM2::of(the_example_set_with_its_steps().on(&today), venue, &today)
}

fn a_recipe(name: &str) -> SoldProduct {
    SoldProduct {
        kind: ProductKind::Recipe,
        id: id_of_example(name),
    }
}

fn proposals(
    station: &StationOfM2,
    channel: &str,
    search: &str,
    counted_parts: CountedParts,
) -> Result<ProductProposals, ErrorDto> {
    at_once(list_products_to_sell_inner(
        &station.ports(),
        id_of_example(channel),
        search.to_string(),
        counted_parts,
    ))
}

/// The names of the products proposed, in their order.
fn names_of(proposals: &ProductProposals) -> Vec<&str> {
    proposals
        .proposals
        .iter()
        .map(|proposal| proposal.name.as_str())
        .collect()
}

/// An amount written by the core (`3,03 €`), in cents.
fn cents_of(shown: &str) -> i64 {
    let digits: String = shown.chars().filter(char::is_ascii_digit).collect();
    digits.parse().expect("an amount")
}

/// The full cost on a channel the margins of a product answer, with labour or without it.
fn full_cost_on(
    station: &StationOfM2,
    product: SoldProduct,
    channel: &str,
    counted_parts: CountedParts,
) -> String {
    let channels = at_once(read_margins_of_product_inner(
        &station.ports(),
        product,
        counted_parts,
    ))
    .expect("the margins");
    let on = channels
        .iter()
        .find(|on| on.name == channel)
        .and_then(|on| on.margin.as_ref())
        .unwrap_or_else(|| panic!("the product is not sold on {channel}"));
    on.cost_before_the_channel_shown.clone()
}

/// AC2: Commande and "lim" propose the lemonade alone, resold as it is at 1,10 € a piece, its full
/// cost there its purchase price, 1,10 €, which counts no labour nor workshop.
#[test]
fn ac2_commande_and_lim_propose_the_lemonade_at_its_purchase_price_of_1_10_euro() {
    let station = the_example_without_the_lemonade_on_commande();

    let answered =
        proposals(&station, "Commande", "lim", CountedParts::ALL).expect("the proposals");

    assert_eq!(
        serde_json::to_value(&answered).expect("JSON"),
        json!({
            "proposals": [{
                "product": { "kind": "article", "id": id_of_example("Limonade 33 cl") },
                "name": "Limonade 33 cl",
                "icon": answered.proposals[0].icon,
                "categoryId": null,
                "subtitleShown": written("Revendu tel quel, 1,10 € la pièce"),
                "countedParts": { "labour": true, "energy": true, "workshop": true },
                "fullCostShown": written("1,10 €"),
                "fullCostDetailShown": "son prix d'achat, sans main d'oeuvre ni atelier",
                "isIncomplete": false,
                "missing": [],
            }],
            "proposalsShown": "1 proposition",
        })
    );
}

/// AC2: a product already sold on Commande (the lemonade before it is taken off, the tart, the
/// flan), a base whose yield is a mass (the creams), an article dosed in grams (the green tea, the
/// sugar) and a packaging (the box) are never proposed, whatever the search that holds their name.
#[test]
fn ac2_a_product_sold_a_base_an_article_dosed_in_grams_and_a_packaging_are_never_proposed() {
    let with_the_lemonade = the_example_of_m2_with(venue_of_the_set());
    let station = the_example_without_the_lemonade_on_commande();

    let sold = proposals(&with_the_lemonade, "Commande", "lim", CountedParts::ALL);
    let found = |search: &str| {
        let answered = proposals(&station, "Commande", search, CountedParts::ALL);
        names_of(&answered.expect("the proposals"))
            .into_iter()
            .map(str::to_string)
            .collect::<Vec<_>>()
    };

    assert!(sold.expect("the proposals").proposals.is_empty());
    assert!(found("tartelette").is_empty(), "the tart sold, the box");
    assert!(found("flan").is_empty(), "the flan sold");
    // The drinks, in cups not sold on Commande, are proposed (CPT-14.14); the creams by the
    // kilogram and the green tea by the gram are not.
    assert_eq!(found("cr\u{E8}me"), ["Caf\u{E9} cr\u{E8}me"]);
    assert_eq!(found("the"), ["Th\u{E9} vert sencha"]);
    assert!(
        found("sucre").is_empty(),
        "the sugar, an ingredient by the gram"
    );
    assert_eq!(
        found("noisette"),
        ["Cookie chocolat noisette", "Financier noisette"],
        "the recipes in pieces not sold on Commande, in the order of French"
    );
}

/// AC2 beside it: a recipe proposed costs its full cost per piece, with labour or without it as
/// asked, plus the flat amount of the channel when it has one, which its detail names, never what
/// the parts counted leave out (rc.2 counted parts); a search too
/// short or a channel none has is refused.
#[test]
fn ac2_a_recipe_proposed_costs_its_full_cost_per_piece_and_the_flat_amount_of_the_channel() {
    let station = the_example_without_the_lemonade_on_commande();
    let paris_brest = a_recipe("Paris-brest individuel");

    let on_marche =
        proposals(&station, "March\u{E9}", "paris", CountedParts::ALL).expect("the proposals");
    let without_labour = proposals(
        &station,
        "March\u{E9}",
        "paris",
        CountedParts {
            labour: false,
            ..CountedParts::ALL
        },
    )
    .expect("the proposals");

    let proposed = &on_marche.proposals[0];
    let before = full_cost_on(
        &station,
        paris_brest,
        "Salon de th\u{E9}",
        CountedParts::ALL,
    );
    assert_eq!(names_of(&on_marche), ["Paris-brest individuel"]);
    assert_eq!(proposed.subtitle_shown, "Recette");
    assert_eq!(
        cents_of(&proposed.full_cost_shown),
        cents_of(&before) + 15,
        "{} and 0,15 € on Marché",
        before
    );
    assert_eq!(
        proposed.full_cost_detail_shown,
        written("son co\u{FB}t complet par pi\u{E8}ce et le forfait de 0,15 € du canal")
    );
    let left_out = &without_labour.proposals[0];
    let before = full_cost_on(
        &station,
        paris_brest,
        "Salon de th\u{E9}",
        CountedParts {
            labour: false,
            ..CountedParts::ALL
        },
    );
    assert_eq!(
        left_out.counted_parts,
        CountedParts {
            labour: false,
            ..CountedParts::ALL
        }
    );
    assert_eq!(cents_of(&left_out.full_cost_shown), cents_of(&before) + 15);
    assert_eq!(
        left_out.full_cost_detail_shown,
        written("son co\u{FB}t complet par pi\u{E8}ce et le forfait de 0,15 € du canal")
    );
    let refused = |answer: Result<ProductProposals, ErrorDto>| {
        serde_json::to_value(answer.expect_err("a refusal")).expect("JSON")["kind"].clone()
    };
    assert_eq!(
        refused(proposals(&station, "Commande", " l ", CountedParts::ALL)),
        json!("invalid_input")
    );
    let none = at_once(list_products_to_sell_inner(
        &station.ports(),
        Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0f99),
        "lim".to_string(),
        CountedParts::ALL,
    ));
    assert_eq!(refused(none), json!("unknown_channel"));
}

fn vat_choices(station: &StationOfM2, channel: &str, product: SoldProduct) -> Vec<VatRateChoice> {
    at_once(list_vat_rate_choices_inner(
        &station.ports(),
        id_of_example(channel),
        product,
    ))
    .expect("the choices of VAT")
}

fn a_choice(label: &str, vat_rate: &str, is_the_channels: bool, is_chosen: bool) -> VatRateChoice {
    VatRateChoice {
        label_shown: written(label),
        vat_rate: vat_rate.to_string(),
        is_the_channels,
        is_chosen,
    }
}

/// Gives the product a rate of its own on the channel, as the person at the station does.
fn given_a_rate(station: &StationOfM2, channel: &str, product: Product, rate: Ratio) {
    at_once(set_product_vat_rate(
        SalePorts {
            writes: &station.venue,
        },
        SetProductVatRateRequest {
            channel_id: id_of_example(channel).into(),
            product,
            vat_rate: rate,
            actor: Actor::Person,
        },
    ))
    .expect("the unit")
    .expect("the rate given");
}

/// AC3: the tart on Commande offers the rate of Commande first, "5,5 %, celle du canal", chosen,
/// then 10 %, typed on Salon de thé and Événement, once; a rate of its own given on a sale of
/// another channel joins them once whatever the sales that hold it, a rate equal to a channel's
/// adds none.
#[test]
fn ac3_the_tart_on_commande_offers_the_rate_of_the_channel_first_then_each_other_rate_typed_once() {
    let station = the_example_without_the_lemonade_on_commande();
    let tart = a_recipe("Tartelette citron meringu\u{E9}e");

    let before = vat_choices(&station, "Commande", tart);
    let twenty = Ratio::of(20, 1);
    given_a_rate(
        &station,
        "Salon de th\u{E9}",
        Product::Recipe(id_of_example("Paris-brest individuel").into()),
        twenty.clone(),
    );
    given_a_rate(
        &station,
        "March\u{E9}",
        Product::Recipe(id_of_example("Flan vanille").into()),
        twenty,
    );
    given_a_rate(
        &station,
        "March\u{E9}",
        Product::Recipe(id_of_example("Cookie chocolat noisette").into()),
        Ratio::of(10, 1),
    );
    let after = vat_choices(&station, "Commande", tart);

    assert_eq!(
        before,
        [
            a_choice("5,5 %, celle du canal", "", true, true),
            a_choice("10 %", "10", false, false),
        ]
    );
    assert_eq!(
        after,
        [
            a_choice("5,5 %, celle du canal", "", true, true),
            a_choice("10 %", "10", false, false),
            a_choice("20 %", "20", false, false),
        ]
    );
}

/// AC3: the rate of its own the tart has on Commande is the one chosen; a product not sold there
/// takes the channel's; a venue not subject to VAT offers none; a channel none has is refused.
#[test]
fn ac3_the_rate_the_product_has_is_chosen_and_a_venue_not_subject_to_vat_offers_none() {
    let station = the_example_without_the_lemonade_on_commande();
    let tart = a_recipe("Tartelette citron meringu\u{E9}e");
    given_a_rate(
        &station,
        "Commande",
        Product::Recipe(tart.id.into()),
        Ratio::of(10, 1),
    );
    let mut without_vat = venue_of_the_set();
    without_vat.venue = InMemoryVenue::holding(a_venue().without_vat().build());
    let not_subject = the_example_of_m2_with(without_vat);

    let own = vat_choices(&station, "Commande", tart);
    let not_sold = vat_choices(&station, "Commande", a_recipe("Cookie chocolat noisette"));
    let none = vat_choices(&not_subject, "Commande", tart);
    let unknown = at_once(list_vat_rate_choices_inner(
        &station.ports(),
        Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0f99),
        tart,
    ));

    assert_eq!(
        own,
        [
            a_choice("5,5 %, celle du canal", "", true, false),
            a_choice("10 %", "10", false, true),
        ]
    );
    assert_eq!(
        not_sold,
        [
            a_choice("5,5 %, celle du canal", "", true, true),
            a_choice("10 %", "10", false, false),
        ]
    );
    assert_eq!(none, []);
    let unknown = serde_json::to_value(unknown.expect_err("a refusal")).expect("JSON");
    assert_eq!(
        (&unknown["kind"], &unknown["data"]),
        (&json!("unknown_channel"), &json!({ "field": "channelId" }))
    );
}

fn packaging_choices(
    station: &StationOfM2,
    channel: &str,
    product: SoldProduct,
) -> Vec<PackagingChoice> {
    at_once(list_packaging_choices_inner(
        &station.ports(),
        id_of_example(channel),
        product,
    ))
    .expect("the choices of packaging")
}

/// Each choice of packaging by its name, its unit price and whether it is chosen.
fn said(choices: &[PackagingChoice]) -> Vec<Value> {
    choices
        .iter()
        .map(|choice| {
            json!([
                choice.article_id,
                choice.name,
                choice.unit_price_shown,
                choice.is_chosen
            ])
        })
        .collect()
}

/// AC4: the tart on Marché offers the packaging articles in the order of their names, "Boîte à
/// tartelette" at 0,28 € a piece, chosen as it packs the tart there, then "Sachet kraft", then
/// "aucun"; the flan on Marché, which has none, has "aucun" chosen, and so has a product not sold
/// there.
#[test]
fn ac4_the_tart_on_marche_offers_the_box_at_0_28_euro_a_piece_among_the_packaging_then_aucun() {
    let station = the_example_without_the_lemonade_on_commande();
    let (the_box, the_bag) = (
        id_of_example("Bo\u{EE}te \u{E0} tartelette").to_string(),
        id_of_example("Sachet kraft").to_string(),
    );

    let tart = packaging_choices(
        &station,
        "March\u{E9}",
        a_recipe("Tartelette citron meringu\u{E9}e"),
    );
    let flan = packaging_choices(&station, "March\u{E9}", a_recipe("Flan vanille"));
    let not_sold = packaging_choices(&station, "March\u{E9}", a_recipe("Paris-brest individuel"));

    let choices = |box_chosen: bool| {
        vec![
            json!([
                the_box,
                "Bo\u{EE}te \u{E0} tartelette",
                written("0,28 € la pièce"),
                box_chosen
            ]),
            json!([
                id_of_example("Gobelet \u{E0} emporter").to_string(),
                "Gobelet \u{E0} emporter",
                written("0,12 € la pièce"),
                false
            ]),
            json!([the_bag, "Sachet kraft", written("0,05 € la pièce"), false]),
            json!([null, "aucun", null, !box_chosen]),
        ]
    };
    assert_eq!(said(&tart), choices(true));
    assert_eq!(said(&flan), choices(false));
    assert_eq!(said(&not_sold), choices(false));
    assert!(tart[3].icon.is_none() && tart[0].icon.is_some());
}

fn sold_on(
    station: &StationOfM2,
    channel: &str,
    counted_parts: CountedParts,
) -> ProductsSoldOnChannel {
    at_once(read_products_sold_on_channel_inner(
        &station.ports(),
        id_of_example(channel),
        counted_parts,
    ))
    .expect("the products sold")
}

/// A row of the table as the screen reads it: its name, its subtitle, its packaging, its price,
/// its VAT, its full cost, its margin, its rate, and whether it is marked.
fn rows_of(sold: &ProductsSoldOnChannel) -> Vec<[String; 9]> {
    sold.products
        .iter()
        .map(|product| {
            [
                product.name.clone(),
                product.subtitle_shown.clone(),
                product.packaging_named.clone().unwrap_or_default(),
                product.margin.price_shown.clone(),
                product.margin.vat_rate_shown.clone().unwrap_or_default(),
                product.margin.full_cost_shown.clone(),
                product.margin_cell_shown.clone().unwrap_or_default(),
                product.rate_cell_shown.clone(),
                product.is_to_look_at.to_string(),
            ]
        })
        .collect()
}

fn a_row(cells: [&str; 9]) -> [String; 9] {
    cells.map(written)
}

/// CPT-13.5 AC1: Marché sells nine products since the drinks (CPT-14.14), the tart first and to
/// look at, under the target of 35 % at 11,9 %, then the others in the order the products of a
/// channel are listed, each named, a recipe by its category (in memory the set has none: `Recette`; on SQLite,
/// `channels_on_sqlite.rs`) and an article resold as it is, with its packaging and the figures of
/// the reference cases of CPT-14.9.
#[test]
fn cpt_13_5_ac1_marche_sells_five_products_the_tart_first_under_its_target() {
    let station = the_example_of_m2_with(venue_of_the_set());

    let sold = sold_on(&station, "March\u{E9}", CountedParts::ALL);

    assert!(sold.subject_to_vat);
    assert_eq!(sold.products_shown, "9, dont 1 sous l'objectif");
    assert_eq!(
        rows_of(&sold),
        [
            a_row([
                "Tartelette citron meringu\u{E9}e",
                "Recette",
                "Bo\u{EE}te \u{E0} tartelette",
                "5,00 €",
                "5,5 %",
                "4,17 €",
                "0,57 €",
                "11,9 %",
                "true",
            ]),
            a_row([
                "Caf\u{E9} cr\u{E8}me",
                "Recette",
                "Gobelet \u{E0} emporter",
                "3,00 €",
                "10 %",
                "1,12 €",
                "1,61 €",
                "59,0 %",
                "false",
            ]),
            a_row([
                "Chocolat chaud",
                "Recette",
                "Gobelet \u{E0} emporter",
                "3,80 €",
                "10 %",
                "1,90 €",
                "1,55 €",
                "45,0 %",
                "false",
            ]),
            a_row([
                "Cookie chocolat noisette",
                "Recette",
                "Sachet kraft",
                "2,20 €",
                "5,5 %",
                "1,16 €",
                "0,92 €",
                "44,3 %",
                "false",
            ]),
            a_row([
                "Financier noisette",
                "Recette",
                "",
                "1,60 €",
                "5,5 %",
                "0,86 €",
                "0,66 €",
                "43,5 %",
                "false",
            ]),
            a_row([
                "Flan vanille",
                "Recette",
                "",
                "3,80 €",
                "5,5 %",
                "2,07 €",
                "1,53 €",
                "42,4 %",
                "false",
            ]),
            a_row([
                "Limonade 33 cl",
                "Revendu tel quel",
                "",
                "3,00 €",
                "5,5 %",
                "1,25 €",
                "1,59 €",
                "56,0 %",
                "false",
            ]),
            a_row([
                "Matcha latte",
                "Recette",
                "Gobelet \u{E0} emporter",
                "4,50 €",
                "10 %",
                "1,87 €",
                "2,22 €",
                "54,3 %",
                "false",
            ]),
            a_row([
                "Th\u{E9} vert sencha",
                "Recette",
                "Gobelet \u{E0} emporter",
                "3,50 €",
                "10 %",
                "0,93 €",
                "2,25 €",
                "70,8 %",
                "false",
            ]),
        ]
    );
    assert_eq!(sold.products[0].margin.packaging_shown, written("0,28 €"));
    assert_eq!(sold.products[0].margin.state, MarginStateShown::Under);
}

/// CPT-13.5 AC2: given a target of 45 % on Marché, the products under it come first, in the
/// order the products of the channel are listed (the tart after the chocolate, the cookie, the
/// financier and the flan), each to look at; the others, above it, after them.
#[test]
fn cpt_13_5_ac2_a_target_of_45_percent_brings_the_products_under_it_first() {
    let station = the_example_of_m2_with(venue_of_the_set());
    let changed = at_once(change_channel(
        ChannelPorts {
            writes: &station.venue,
        },
        ChangeChannelRequest {
            id: id_of_example("March\u{E9}").into(),
            change: ChannelChange {
                target_margin_rate: Some(Some(Ratio::of(45, 1))),
                ..ChannelChange::default()
            },
            actor: Actor::Person,
        },
    ));
    changed.expect("the unit").expect("the target changed");

    let sold = sold_on(&station, "March\u{E9}", CountedParts::ALL);

    let rows: Vec<(&str, &str, bool)> = sold
        .products
        .iter()
        .map(|product| {
            (
                product.name.as_str(),
                product.rate_cell_shown.as_str(),
                product.is_to_look_at,
            )
        })
        .collect();
    assert_eq!(sold.products_shown, "9, dont 5 sous l'objectif");
    assert_eq!(
        rows,
        [
            ("Chocolat chaud", written("45,0 %").as_str(), true),
            ("Cookie chocolat noisette", written("44,3 %").as_str(), true),
            ("Financier noisette", written("43,5 %").as_str(), true),
            ("Flan vanille", written("42,4 %").as_str(), true),
            (
                "Tartelette citron meringu\u{E9}e",
                written("11,9 %").as_str(),
                true
            ),
            ("Caf\u{E9} cr\u{E8}me", written("59,0 %").as_str(), false),
            ("Limonade 33 cl", written("56,0 %").as_str(), false),
            ("Matcha latte", written("54,3 %").as_str(), false),
            ("Th\u{E9} vert sencha", written("70,8 %").as_str(), false),
        ]
    );
}

/// CPT-13.5 AC3 and AC5: without labour, the figures are those the core counts without it; at a
/// venue not subject to VAT, no VAT is said and the margins are computed on the price typed.
#[test]
fn cpt_13_5_the_products_sold_without_labour_and_at_a_venue_not_subject_to_vat() {
    let station = the_example_of_m2_with(venue_of_the_set());
    let mut without_vat = venue_of_the_set();
    without_vat.venue = InMemoryVenue::holding(a_venue().without_vat().build());
    let not_subject = the_example_of_m2_with(without_vat);

    let without_labour = sold_on(
        &station,
        "March\u{E9}",
        CountedParts {
            labour: false,
            ..CountedParts::ALL
        },
    );
    let exempt = sold_on(&not_subject, "March\u{E9}", CountedParts::ALL);

    assert!(
        without_labour
            .products
            .iter()
            .all(|product| product.margin.counted_parts
                == CountedParts {
                    labour: false,
                    ..CountedParts::ALL
                })
    );
    let tart = a_recipe("Tartelette citron meringu\u{E9}e");
    assert_eq!(
        without_labour
            .products
            .iter()
            .find(|product| product.margin.product == tart)
            .map(|product| product.margin.full_cost_shown.clone()),
        Some(full_cost_on_channel(
            &station,
            tart,
            "March\u{E9}",
            CountedParts {
                labour: false,
                ..CountedParts::ALL
            }
        )),
    );
    assert!(!exempt.subject_to_vat);
    assert_eq!(exempt.products_shown, "9, dont 1 sous l'objectif");
    let rates: Vec<(&str, Option<&str>, &str, &str)> = exempt
        .products
        .iter()
        .map(|product| {
            (
                product.name.as_str(),
                product.margin.vat_rate_shown.as_deref(),
                product.margin_cell_shown.as_deref().unwrap_or_default(),
                product.rate_cell_shown.as_str(),
            )
        })
        .collect();
    assert_eq!(
        rates,
        [
            (
                "Tartelette citron meringu\u{E9}e",
                None,
                written("0,83 €").as_str(),
                written("16,5 %").as_str()
            ),
            (
                "Caf\u{E9} cr\u{E8}me",
                None,
                written("1,88 €").as_str(),
                written("62,8 %").as_str()
            ),
            (
                "Chocolat chaud",
                None,
                written("1,90 €").as_str(),
                written("50,0 %").as_str()
            ),
            (
                "Cookie chocolat noisette",
                None,
                written("1,04 €").as_str(),
                written("47,2 %").as_str()
            ),
            (
                "Financier noisette",
                None,
                written("0,74 €").as_str(),
                written("46,5 %").as_str()
            ),
            (
                "Flan vanille",
                None,
                written("1,73 €").as_str(),
                written("45,4 %").as_str()
            ),
            (
                "Limonade 33 cl",
                None,
                written("1,75 €").as_str(),
                written("58,3 %").as_str()
            ),
            (
                "Matcha latte",
                None,
                written("2,63 €").as_str(),
                written("58,4 %").as_str()
            ),
            (
                "Th\u{E9} vert sencha",
                None,
                written("2,57 €").as_str(),
                written("73,5 %").as_str()
            ),
        ]
    );
}

/// CPT-13.5 AC4: a channel that sells nothing says "aucun"; a channel none has is refused.
#[test]
fn cpt_13_5_ac4_a_channel_that_sells_nothing_says_aucun() {
    let station = the_example_without_the_lemonade_on_commande();
    let traiteur = Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0f98);
    let ids = TheseIds::new([traiteur]);
    let created = at_once(create_channel(
        ChannelWithIdsPorts {
            writes: &station.venue,
            ids: &ids,
        },
        CreateChannelRequest {
            name: "Traiteur".to_string(),
            actor: Actor::Person,
        },
    ));
    created.expect("the unit").expect("Traiteur created");

    let sold = at_once(read_products_sold_on_channel_inner(
        &station.ports(),
        traiteur,
        CountedParts::ALL,
    ))
    .expect("the products sold");
    let unknown = at_once(read_products_sold_on_channel_inner(
        &station.ports(),
        Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0f99),
        CountedParts::ALL,
    ));

    assert_eq!(sold.products_shown, "aucun");
    assert!(sold.products.is_empty());
    assert!(matches!(unknown, Err(ErrorDto::UnknownChannel { .. })));
}

/// The full cost on a channel the margins of a product answer, with labour or without it.
fn full_cost_on_channel(
    station: &StationOfM2,
    product: SoldProduct,
    channel: &str,
    counted_parts: CountedParts,
) -> String {
    let channels = at_once(read_margins_of_product_inner(
        &station.ports(),
        product,
        counted_parts,
    ))
    .expect("the margins");
    channels
        .iter()
        .find(|on| on.name == channel)
        .and_then(|on| on.margin.as_ref())
        .map(|margin| margin.full_cost_shown.clone())
        .unwrap_or_else(|| panic!("the product is not sold on {channel}"))
}
