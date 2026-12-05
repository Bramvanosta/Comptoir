//! The operations of the venue (CPT-12.8): read it, change it, and list the time zones it chooses
//! among, on the venue in memory, their answers compared as JSON. Today is 1 December 2026 at an
//! example venue in Paris, without a name.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use comptoir_lib::commands::{change_venue_inner, list_time_zones_inner, read_venue_inner};
use comptoir_lib::contract::VenueChange;
use serde_json::{Value, json};
use support::{FIRST_OF_DECEMBER, VenueInMemory, arguments, json_of, unreadable, without_ids};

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
        read.map(without_ids),
        Ok(json!({
            "name": null,
            "timeZone": "Europe/Paris",
            "timeZoneShown": "Europe/Paris, heure de Paris",
            "subjectToVat": true,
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
        named.map(without_ids),
        Ok(json!({
            "name": "P\u{E2}tisserie exemple",
            "timeZone": "Europe/Paris",
            "timeZoneShown": "Europe/Paris, heure de Paris",
            "subjectToVat": true,
        }))
    );
    assert_eq!(
        moved.map(without_ids),
        Ok(json!({
            "name": "P\u{E2}tisserie exemple",
            "timeZone": "America/Montreal",
            "timeZoneShown": "America/Montreal, heure de Montreal",
            "subjectToVat": false,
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
}
