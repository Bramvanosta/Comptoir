//! The operations of the venue (CPT-12.8): read it, change it, and list the time zones it chooses
//! among, on the venue in memory, their answers compared as JSON. Today is 1 December 2026 at an
//! example venue in Paris, without a name. Its logo and its colour (CPT-27.25 AC1 and AC2): read on
//! the example data, changed, and refused on their fields.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod forecast_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use comptoir_lib::commands::{change_venue_inner, list_time_zones_inner, read_venue_inner};
use comptoir_lib::contract::VenueChange;
use comptoir_lib::example_data::LoadOptions;
use serde_json::{Value, json};
use support::{FIRST_OF_DECEMBER, VenueInMemory, arguments, json_of, unreadable, without_ids};

/// The venue as JSON without the colours it chooses among, which one test reads.
fn without_colours(mut venue: Value) -> Value {
    if let Value::Object(fields) = &mut venue {
        fields.remove("colours");
    }
    venue
}

/// How a venue named `Pâtisserie exemple`, without a logo nor a colour, shows: `P` on the plum.
fn its_letter_on_the_plum() -> Value {
    json!({
        "icon": null,
        "letter": "P",
        "colour": "plum",
        "hex": "#5b2350",
        "said": "Logo\u{202F}: P, sur Prune",
    })
}

async fn changed(venue: &VenueInMemory, change: Value) -> Result<Value, Value> {
    let change: VenueChange = arguments(change);
    change_venue_inner(&venue.ports(), change)
        .await
        .map(json_of)
        .map_err(json_of)
}

/// AC1: the venue is read with its zone written, and `Europe/Paris` is among the zones as
/// "Europe/Paris, heure de Paris".
#[tokio::test]
async fn ac1_reads_the_venue_with_its_zone_written_and_lists_europe_paris_among_the_zones() {
    let venue = VenueInMemory::at(FIRST_OF_DECEMBER);

    let read = read_venue_inner(&venue.ports()).await.map(json_of);
    let zones = json_of(list_time_zones_inner());

    assert_eq!(
        read.map(without_ids).map(without_colours),
        Ok(json!({
            "name": null,
            "timeZone": "Europe/Paris",
            "timeZoneShown": "Europe/Paris, heure de Paris",
            "subjectToVat": true,
            "logo": null,
            "colour": null,
            "mark": {
                "icon": "store",
                "letter": null,
                "colour": "plum",
                "hex": "#5b2350",
                "said": "Logo\u{202F}: Boutique, sur Prune",
            },
        }))
    );
    let listed = zones.as_array().expect("the zones");
    assert!(listed.contains(&json!({
        "name": "Europe/Paris",
        "shown": "Europe/Paris, heure de Paris",
    })));
    assert!(listed.contains(&json!({
        "name": "America/New_York",
        "shown": "America/New_York, heure de New York",
    })));
    assert!(listed.contains(&json!({ "name": "UTC", "shown": "UTC, temps universel" })));
}

/// AC2: a change sent as typed is written, journaled, and its answer is the venue as the screen
/// shows it next; the fields left out keep their value.
#[tokio::test]
async fn ac2_a_change_sent_as_typed_answers_the_venue_as_the_screen_shows_it_next() {
    let venue = VenueInMemory::at(FIRST_OF_DECEMBER);

    let named = changed(&venue, json!({ "name": "  P\u{E2}tisserie exemple " })).await;
    let moved = changed(
        &venue,
        json!({ "timeZone": "america/montreal", "subjectToVat": false }),
    )
    .await;

    assert_eq!(
        named.map(without_ids).map(without_colours),
        Ok(json!({
            "name": "P\u{E2}tisserie exemple",
            "timeZone": "Europe/Paris",
            "timeZoneShown": "Europe/Paris, heure de Paris",
            "subjectToVat": true,
            "logo": null,
            "colour": null,
            "mark": its_letter_on_the_plum(),
        }))
    );
    assert_eq!(
        moved.map(without_ids).map(without_colours),
        Ok(json!({
            "name": "P\u{E2}tisserie exemple",
            "timeZone": "America/Montreal",
            "timeZoneShown": "America/Montreal, heure de Montreal",
            "subjectToVat": false,
            "logo": null,
            "colour": null,
            "mark": its_letter_on_the_plum(),
        }))
    );
    assert_eq!(venue.entries().len(), 2);
}

/// AC3: a name empty or of several lines and a zone the tz database does not know are refused
/// with their kind, their field and their message, and nothing is written.
#[tokio::test]
async fn ac3_a_name_or_a_zone_refused_crosses_with_its_kind_its_field_and_its_message_and_writes_nothing()
 {
    let venue = VenueInMemory::at(FIRST_OF_DECEMBER);

    let empty = changed(&venue, json!({ "name": "   " })).await;
    let two_lines = changed(&venue, json!({ "name": "P\u{E2}tisserie\nexemple" })).await;
    let unknown = changed(
        &venue,
        json!({ "name": "Nom exemple", "timeZone": "Europe/Pariss" }),
    )
    .await;

    assert_eq!(
        empty.unwrap_err()["data"],
        json!({ "field": "name", "reason": "empty" })
    );
    assert_eq!(
        two_lines.unwrap_err()["data"],
        json!({ "field": "name", "reason": "not_one_line" })
    );
    assert_eq!(
        unknown,
        Err(json!({
            "kind": "invalid_input",
            "message": "The time zone of the venue is not the IANA name of a zone the tz database knows, such as Europe/Paris.",
            "data": { "field": "timeZone" },
        }))
    );
    assert!(venue.entries().is_empty());
    let read = read_venue_inner(&venue.ports()).await.map(json_of);
    assert_eq!(read.expect("the venue")["name"], Value::Null);
}

/// The types of the bindings refuse a field they do not name, and a `null` where none is taken.
#[test]
fn refuses_before_any_operation_a_field_the_change_does_not_name_or_a_null() {
    assert!(unreadable::<VenueChange>(json!({ "nom": "Nom exemple" })));
    assert!(unreadable::<VenueChange>(json!({ "name": null })));
    assert!(unreadable::<VenueChange>(json!({ "subjectToVat": "oui" })));
    assert!(unreadable::<VenueChange>(json!({ "logo": null })));
    assert!(unreadable::<VenueChange>(json!({ "colour": 1 })));
}

/// CPT-27.25 AC1: the venue of the example data is read with the cupcake on the plum, its mark the
/// icon, and the eight colours it chooses among, the plum first, each with its name and its value.
#[tokio::test]
async fn cpt_27_25_ac1_the_venue_of_the_example_data_has_the_cupcake_on_the_plum() {
    let station = forecast_support::ForecastStation::loaded(LoadOptions::default()).await;

    let read = read_venue_inner(&station.venue.ports().await)
        .await
        .map(json_of)
        .expect("the venue");

    assert_eq!(
        (&read["name"], &read["logo"], &read["colour"], &read["mark"]),
        (
            &json!("P\u{E2}tisserie exemple"),
            &json!("cupcake"),
            &json!("plum"),
            &json!({
                "icon": "cupcake",
                "letter": null,
                "colour": "plum",
                "hex": "#5b2350",
                "said": "Logo\u{202F}: Cupcake, sur Prune",
            })
        )
    );
    assert_eq!(
        read["colours"],
        json!([
            { "key": "plum", "name": "Prune", "hex": "#5b2350" },
            { "key": "raspberry", "name": "Framboise", "hex": "#a3294f" },
            { "key": "brick", "name": "Brique", "hex": "#a0361c" },
            { "key": "caramel", "name": "Caramel", "hex": "#8a5a12" },
            { "key": "olive", "name": "Olive", "hex": "#5e6118" },
            { "key": "forest", "name": "Sapin", "hex": "#2e6b45" },
            { "key": "teal", "name": "Canard", "hex": "#136a73" },
            { "key": "navy", "name": "Marine", "hex": "#2a4f8f" },
        ])
    );
}

/// CPT-27.25 AC2: the logo and the colour sent are written and answered, the mark following them;
/// an icon none of the catalogue is refused on the field of the logo, a colour none of the set on
/// the field of the colour, each with its message, and nothing is written.
#[tokio::test]
async fn cpt_27_25_ac2_a_logo_and_a_colour_are_changed_and_an_unknown_one_refused_on_its_field() {
    let venue = VenueInMemory::at(FIRST_OF_DECEMBER);
    changed(&venue, json!({ "name": "P\u{E2}tisserie exemple" }))
        .await
        .expect("the venue named");

    let unknown_icon = changed(&venue, json!({ "logo": "licorne", "colour": "plum" })).await;
    let unknown_colour = changed(&venue, json!({ "logo": "croissant", "colour": "violet" })).await;
    let chosen = changed(
        &venue,
        json!({ "logo": "croissant", "colour": "raspberry" }),
    )
    .await;

    assert_eq!(
        unknown_icon,
        Err(json!({
            "kind": "invalid_input",
            "message": "The logo \"licorne\" is none of the catalogue of the icons.",
            "data": { "field": "logo" },
        }))
    );
    assert_eq!(
        unknown_colour,
        Err(json!({
            "kind": "invalid_input",
            "message": "The colour of the venue is none of the set of eight: plum, raspberry, brick, caramel, olive, forest, teal or navy.",
            "data": { "field": "colour" },
        }))
    );
    let chosen = chosen.expect("the logo and the colour changed");
    assert_eq!(
        (&chosen["logo"], &chosen["colour"], &chosen["mark"]),
        (
            &json!("croissant"),
            &json!("raspberry"),
            &json!({
                "icon": "croissant",
                "letter": null,
                "colour": "raspberry",
                "hex": "#a3294f",
                "said": "Logo\u{202F}: Croissant, sur Framboise",
            })
        )
    );
    assert_eq!(
        venue.entries().len(),
        2,
        "the name, then the logo and the colour"
    );
}
