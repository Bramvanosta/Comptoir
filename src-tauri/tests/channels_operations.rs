//! The operations of the channels (CPT-13.8 AC1 and AC2) on the venue in memory, composed as the
//! application composes them: a channel created by its name, its settings typed as a person types
//! them, read again and listed, their answers compared as JSON; and what the core cannot read or
//! refuses, refused on its field, nothing written. On SQLite: `channels_on_sqlite.rs`. Examples of
//! a fictional tea room in Paris. And the channels of the example data set read in their order with
//! their count as the toolbar of Canaux says it (CPT-13.11 AC1).

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod channels_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod costs_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod full_costs_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use channels_support::{
    as_json, the_answers_of_ac1, the_channel_refusals_of_ac2, the_channel_refusals_said,
    the_flow_of_ac1, the_traiteur,
};
use comptoir_journal::{Actor, ChangeAction};
use comptoir_lib::commands::{change_channel_inner, list_channels_inner, read_channel_inner};
use comptoir_lib::contract::{ChannelChange, ChannelCreation, ErrorDto};
use full_costs_support::venue_of_the_set;
use serde_json::{Value, json};
use support::{FIRST_OF_DECEMBER, VenueInMemory, arguments, unreadable, without_ids};

/// AC1: "Traiteur" created by its name, "10 %", "0,15 €" and "35 %" typed as its default rate,
/// its flat amount and its target, then read again, answers them as typed, and its two entries
/// name the person at the station.
#[tokio::test]
async fn ac1_a_channel_created_by_its_name_with_10_percent_0_15_euros_and_35_percent_reads_them_back()
 {
    let venue = VenueInMemory::at(FIRST_OF_DECEMBER);

    let (answers, _) = the_flow_of_ac1(&venue.ports()).await;

    let answers: Vec<Value> = answers.into_iter().map(without_ids).collect();
    assert_eq!(answers, the_answers_of_ac1());
    let written: Vec<(String, ChangeAction, Actor)> = venue
        .entries()
        .iter()
        .map(|kept| {
            (
                kept.entry.object_kind().to_string(),
                kept.entry.action(),
                kept.entry.actor().clone(),
            )
        })
        .collect();
    assert_eq!(
        written,
        [
            ("channel".to_string(), ChangeAction::Created, Actor::Person),
            ("channel".to_string(), ChangeAction::Changed, Actor::Person),
        ]
    );
}

/// AC2: a name empty or taken, a rate that is no number, of 100 % or below zero, a flat amount
/// below zero and a channel none has are each refused with their kind, their message and their
/// field, and nothing is written.
#[tokio::test]
async fn ac2_a_text_not_read_or_refused_is_refused_on_its_field_and_nothing_is_kept() {
    let venue = VenueInMemory::at(FIRST_OF_DECEMBER);
    let (_, id) = the_flow_of_ac1(&venue.ports()).await;
    let written = venue.entries().len();

    let refusals = the_channel_refusals_of_ac2(&venue.ports(), id).await;

    assert_eq!(refusals, the_channel_refusals_said());
    assert_eq!(venue.entries().len(), written);
    let listed = as_json(list_channels_inner(&venue.ports()).await).expect("the channels");
    assert_eq!(
        without_ids(listed["channels"].clone()),
        json!([the_traiteur(true)])
    );
    let taken = change_channel_inner(
        &venue.ports(),
        id,
        arguments(json!({ "defaultVatRate": "100 %" })),
    )
    .await;
    assert_eq!(
        taken,
        Err(ErrorDto::refused_as_typed(
            "defaultVatRate",
            comptoir_lib::contract::TypedRefusal::NotBelowAHundred,
            "the default VAT rate of a channel is 0 % or more and below 100 %, such as 5,5 %",
        ))
    );
    let message = as_json(
        comptoir_lib::commands::create_channel_inner(
            &venue.ports(),
            arguments(json!({ "name": "traiteur" })),
        )
        .await,
    )
    .expect_err("a name taken")["message"]
        .clone();
    assert_eq!(
        message,
        json!(
            "The name is already used by another channel, whatever its accents and the case of \
             its letters."
        )
    );
}

/// A setting typed blank is emptied, the others kept; a change or a creation that names a field
/// the bindings do not name, or a `null`, never reaches an operation.
#[tokio::test]
async fn a_setting_typed_blank_is_emptied_and_a_field_not_named_is_refused() {
    let venue = VenueInMemory::at(FIRST_OF_DECEMBER);
    let (_, id) = the_flow_of_ac1(&venue.ports()).await;

    let emptied = as_json(
        change_channel_inner(
            &venue.ports(),
            id,
            arguments(json!({ "flatAmountPerPiece": " ", "name": "Traiteur exemple" })),
        )
        .await,
    )
    .expect("the channel changed");

    let read = as_json(read_channel_inner(&venue.ports(), id).await).expect("the channel");
    assert_eq!(read, emptied);
    assert_eq!(
        (
            &emptied["name"],
            &emptied["flatAmountPerPiece"],
            &emptied["flatAmountPerPieceValue"],
            &emptied["defaultVatRate"],
        ),
        (
            &json!("Traiteur exemple"),
            &Value::Null,
            &Value::Null,
            &json!("10\u{A0}%")
        )
    );
    assert!(unreadable::<ChannelChange>(
        json!({ "defaultVatRate": null })
    ));
    assert!(unreadable::<ChannelChange>(json!({ "colour": "gold" })));
    assert!(unreadable::<ChannelCreation>(
        json!({ "name": "Marché", "defaultVatRate": "10" })
    ));
}

/// The names of the channels listed, in their order, and their count as the toolbar says it.
async fn listed(venue: &VenueInMemory) -> (Vec<String>, Value) {
    let listed = as_json(list_channels_inner(&venue.ports()).await).expect("the channels");
    let names = listed["channels"]
        .as_array()
        .expect("the channels")
        .iter()
        .map(|channel| channel["name"].as_str().expect("a name").to_string())
        .collect();
    (names, listed["countShown"].clone())
}

/// CPT-13.11 AC1: the four channels of the example data come in the order they were created with
/// "4 canaux de vente"; once "Traiteur" is created, it comes last with "5 canaux de vente"; a
/// single channel is "1 canal de vente".
#[tokio::test]
async fn cpt_13_11_ac1_the_channels_of_the_example_data_come_in_their_order_with_4_canaux_de_vente_then_5()
 {
    let venue = VenueInMemory::holding(venue_of_the_set(), FIRST_OF_DECEMBER);
    let alone = VenueInMemory::at(FIRST_OF_DECEMBER);
    let example = [
        "Salon de th\u{E9}",
        "Commande",
        "March\u{E9}",
        "\u{C9}v\u{E9}nement",
    ];

    let before = listed(&venue).await;
    comptoir_lib::commands::create_channel_inner(
        &venue.ports(),
        arguments(json!({ "name": "Traiteur" })),
    )
    .await
    .expect("the channel created");
    let after = listed(&venue).await;
    the_flow_of_ac1(&alone.ports()).await;

    assert_eq!(
        before,
        (
            example.map(String::from).to_vec(),
            json!("4 canaux de vente")
        )
    );
    let mut five: Vec<String> = example.map(String::from).to_vec();
    five.push("Traiteur".to_string());
    assert_eq!(after, (five, json!("5 canaux de vente")));
    assert_eq!(listed(&alone).await.1, json!("1 canal de vente"));
}
