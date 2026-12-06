//! What the screen Canaux reads beside the channels (CPT-13.11 AC2 to AC4), on the example data set
//! of M2 in memory, composed as the application composes it (`FullCostsPorts`): the products a
//! channel may still sell, searched by the core, each with the full cost it would have there; the
//! choices of VAT of a product on a channel; and its choices of packaging. The lemonade is taken
//! off Commande first, as the mockup `Rentabilite-canal-article` draws Commande without it. On
//! SQLite: `channels_on_sqlite.rs`. Every figure is an example.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod costs_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod full_costs_support;

use comptoir_example_data::example_data;
use comptoir_journal::Actor;
use comptoir_journal::testing::at_once;
use comptoir_kernel::Ratio;
use comptoir_lib::commands::{
    list_packaging_choices_inner, list_products_to_sell_inner, list_vat_rate_choices_inner,
    read_margins_of_product_inner,
};
use comptoir_lib::contract::{
    ErrorDto, Labour, PackagingChoice, ProductKind, ProductProposals, SoldProduct, VatRateChoice,
};
use comptoir_profitability::testing::{InMemoryVenue, a_venue};
use comptoir_profitability::{
    Product, SalePorts, SetProductVatRateRequest, StopSellingRequest, set_product_vat_rate,
    stop_selling,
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
    labour: Labour,
) -> Result<ProductProposals, ErrorDto> {
    at_once(list_products_to_sell_inner(
        &station.ports(),
        id_of_example(channel),
        search.to_string(),
        labour,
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
    labour: Labour,
) -> String {
    let channels = at_once(read_margins_of_product_inner(
        &station.ports(),
        product,
        labour,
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

    let answered = proposals(&station, "Commande", "lim", Labour::Included).expect("the proposals");

    assert_eq!(
        serde_json::to_value(&answered).expect("JSON"),
        json!({
            "proposals": [{
                "product": { "kind": "article", "id": id_of_example("Limonade 33 cl") },
                "name": "Limonade 33 cl",
                "icon": answered.proposals[0].icon,
                "categoryId": null,
                "subtitleShown": written("Revendu tel quel, 1,10 € la pièce"),
                "labour": "included",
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

    let sold = proposals(&with_the_lemonade, "Commande", "lim", Labour::Included);
    let found = |search: &str| {
        let answered = proposals(&station, "Commande", search, Labour::Included);
        names_of(&answered.expect("the proposals"))
            .into_iter()
            .map(str::to_string)
            .collect::<Vec<_>>()
    };

    assert!(sold.expect("the proposals").proposals.is_empty());
    assert!(found("tartelette").is_empty(), "the tart sold, the box");
    assert!(found("flan").is_empty(), "the flan sold");
    assert!(found("cr\u{E8}me").is_empty(), "the creams by the kilogram");
    assert!(found("the").is_empty(), "the green tea by the gram");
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
/// asked, plus the flat amount of the channel when it has one, which its detail names; a search too
/// short or a channel none has is refused.
#[test]
fn ac2_a_recipe_proposed_costs_its_full_cost_per_piece_and_the_flat_amount_of_the_channel() {
    let station = the_example_without_the_lemonade_on_commande();
    let paris_brest = a_recipe("Paris-brest individuel");

    let on_marche =
        proposals(&station, "March\u{E9}", "paris", Labour::Included).expect("the proposals");
    let without_labour =
        proposals(&station, "March\u{E9}", "paris", Labour::LeftOut).expect("the proposals");

    let proposed = &on_marche.proposals[0];
    let before = full_cost_on(&station, paris_brest, "Salon de th\u{E9}", Labour::Included);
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
    let before = full_cost_on(&station, paris_brest, "Salon de th\u{E9}", Labour::LeftOut);
    assert_eq!(left_out.labour, Labour::LeftOut);
    assert_eq!(cents_of(&left_out.full_cost_shown), cents_of(&before) + 15);
    assert_eq!(
        left_out.full_cost_detail_shown,
        written(
            "son co\u{FB}t complet par pi\u{E8}ce et le forfait de 0,15 € du canal, sans main d'oeuvre"
        )
    );
    let refused = |answer: Result<ProductProposals, ErrorDto>| {
        serde_json::to_value(answer.expect_err("a refusal")).expect("JSON")["kind"].clone()
    };
    assert_eq!(
        refused(proposals(&station, "Commande", " l ", Labour::Included)),
        json!("invalid_input")
    );
    let none = at_once(list_products_to_sell_inner(
        &station.ports(),
        Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0f99),
        "lim".to_string(),
        Labour::Included,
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
            json!([the_bag, "Sachet kraft", written("0,05 € la pièce"), false]),
            json!([null, "aucun", null, !box_chosen]),
        ]
    };
    assert_eq!(said(&tart), choices(true));
    assert_eq!(said(&flan), choices(false));
    assert_eq!(said(&not_sold), choices(false));
    assert!(tart[2].icon.is_none() && tart[0].icon.is_some());
}
