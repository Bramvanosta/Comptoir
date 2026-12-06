//! The operations of the sales (CPT-13.8 AC2 and AC3) on the venue in memory, composed as the
//! application composes them, the products given as Recipes and Purchasing would give them: a
//! product sold on a channel with its price and, in the same unit, its rate and its packaging; its
//! price and its rate changed, its packaging added, changed and removed, the sale stopped, each
//! answer compared as JSON; and what the core cannot read or refuses, refused, nothing written. On
//! SQLite: `channels_on_sqlite.rs`. Examples of a fictional tea room in Paris.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod channels_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use channels_support::{
    TheProducts, as_json, commande, refused, the_answers_of_the_sales, the_flow_of_the_sales,
    the_lemonade_sold, the_sale, the_sale_refusals_of_ac2, the_sale_refusals_said,
};
use comptoir_journal::{Actor, ChangeAction};
use comptoir_lib::commands::sell_product_inner;
use comptoir_lib::contract::{SaleCreation, SoldProduct};
use serde_json::{Value, json};
use support::{
    FIRST_OF_DECEMBER, ProductsInMemory, VenueInMemory, arguments, id_of, unreadable, without_ids,
};

/// The kinds, the actions and the actors of the entries recorded after the `from` first.
fn entries_after(venue: &VenueInMemory, from: usize) -> Vec<(String, ChangeAction, Actor)> {
    venue.entries()[from..]
        .iter()
        .map(|kept| {
            (
                kept.entry.object_kind().to_string(),
                kept.entry.action(),
                kept.entry.actor().clone(),
            )
        })
        .collect()
}

/// AC3: the lemonade sold on Commande at "3,50 €" with the channel's rate and one cup a piece,
/// through its operation, answers its sale, and the sale and its packaging are journaled together,
/// each naming the person at the station.
#[tokio::test]
async fn ac3_the_lemonade_sold_on_commande_at_3_50_euros_is_kept_with_its_entries_by_the_person() {
    let venue = VenueInMemory::at(FIRST_OF_DECEMBER);
    let products = TheProducts::in_memory();
    let contexts = ProductsInMemory(products.for_sale());
    let ports = venue.ports_with(&contexts);
    let channel = commande(&ports).await;
    let before = venue.entries().len();

    let sold = the_lemonade_sold(&ports, channel, &products).await;

    let sold = sold.expect("the lemonade sold");
    assert_eq!(
        without_ids(sold),
        the_sale(channel, "3,50", None, &[(products.cup, "1")])
    );
    assert_eq!(
        entries_after(&venue, before),
        [
            ("sale".to_string(), ChangeAction::Created, Actor::Person),
            (
                "sale-packaging".to_string(),
                ChangeAction::Created,
                Actor::Person
            ),
        ]
    );
}

/// AC3: a sale whose packaging names an article none has, after a cup, keeps neither the sale nor
/// the cup nor an entry: sold again without it, the lemonade is not sold already.
#[tokio::test]
async fn ac3_a_sale_refused_on_its_second_packaging_keeps_nothing_of_its_unit() {
    let venue = VenueInMemory::at(FIRST_OF_DECEMBER);
    let products = TheProducts::in_memory();
    let contexts = ProductsInMemory(products.for_sale());
    let ports = venue.ports_with(&contexts);
    let channel = commande(&ports).await;
    let before = venue.entries().len();
    let none = id_of("00000000-0000-4000-8000-000000000f99");
    let sale = json!({
        "product": products.the_lemonade(),
        "price": "3,50",
        "vatRate": "10 %",
        "packaging": [
            { "articleId": products.cup, "quantityPerPiece": "1" },
            { "articleId": none, "quantityPerPiece": "1" },
        ],
    });

    let answer = as_json(sell_product_inner(&ports, channel, arguments(sale)).await);

    assert_eq!(refused(answer), (json!("unknown_article"), Value::Null));
    assert_eq!(venue.entries().len(), before);
    let sold = the_lemonade_sold(&ports, channel, &products).await;
    assert!(sold.is_ok(), "{sold:?}");
}

/// The flow of the sales: a rate of its own given and removed, the price changed, the packaging
/// changed, added and removed, and the sale stopped, each answering the sale as it is after it.
#[tokio::test]
async fn a_rate_a_price_and_packaging_changed_and_the_sale_stopped_each_answer_the_sale_after() {
    let venue = VenueInMemory::at(FIRST_OF_DECEMBER);
    let products = TheProducts::in_memory();
    let contexts = ProductsInMemory(products.for_sale());
    let ports = venue.ports_with(&contexts);
    let channel = commande(&ports).await;
    the_lemonade_sold(&ports, channel, &products)
        .await
        .expect("the lemonade sold");
    let before = venue.entries().len();

    let answers = the_flow_of_the_sales(&ports, channel, &products).await;

    let answers: Vec<Value> = answers.into_iter().map(without_ids).collect();
    assert_eq!(answers, the_answers_of_the_sales(channel, &products));
    let kinds: Vec<(String, ChangeAction)> = entries_after(&venue, before)
        .into_iter()
        .map(|(kind, action, _)| (kind, action))
        .collect();
    let entry = |kind: &str, action| (kind.to_string(), action);
    assert_eq!(
        kinds,
        [
            entry("sale", ChangeAction::Changed),
            entry("sale", ChangeAction::Changed),
            entry("sale-packaging", ChangeAction::Changed),
            entry("sale-packaging", ChangeAction::Created),
            entry("sale-packaging", ChangeAction::Deleted),
            entry("sale", ChangeAction::Changed),
            entry("sale-packaging", ChangeAction::Deleted),
            entry("sale", ChangeAction::Deleted),
        ]
    );
}

/// AC2: a price, a rate or a quantity the core cannot read or refuses, a product that is not
/// sold in pieces or is packaging, an article that cannot pack, and a channel, a recipe, a sale or
/// a packaging none has are each refused with their kind and their field, and nothing is written.
#[tokio::test]
async fn ac2_each_refusal_of_a_sale_crosses_with_its_kind_and_its_field_and_writes_nothing() {
    let venue = VenueInMemory::at(FIRST_OF_DECEMBER);
    let products = TheProducts::in_memory();
    let contexts = ProductsInMemory(products.for_sale());
    let ports = venue.ports_with(&contexts);
    let channel = commande(&ports).await;
    the_lemonade_sold(&ports, channel, &products)
        .await
        .expect("the lemonade sold");
    let before = venue.entries().len();

    let refusals = the_sale_refusals_of_ac2(&ports, channel, &products).await;

    assert_eq!(refusals, the_sale_refusals_said());
    assert_eq!(venue.entries().len(), before);
}

/// A sale or a product that names a field the bindings do not name, a kind of product they do not
/// have, or a `null`, never reaches an operation.
#[test]
fn a_sale_or_a_product_the_bindings_do_not_name_is_refused_before_any_operation() {
    let lemonade = json!({ "kind": "article", "id": "00000000-0000-4000-8000-0000000000a1" });
    assert!(unreadable::<SoldProduct>(
        json!({ "kind": "packaging", "id": "00000000-0000-4000-8000-0000000000a1" })
    ));
    assert!(unreadable::<SaleCreation>(
        json!({ "product": lemonade, "price": "3,50", "vatRate": null, "packaging": [] })
    ));
    assert!(unreadable::<SaleCreation>(json!({
        "product": lemonade, "price": "3,50", "vatRate": "", "packaging": [], "note": "",
    })));
}
