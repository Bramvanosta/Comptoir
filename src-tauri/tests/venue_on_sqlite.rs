//! The operations of the venue and its settings on SQLite, composed at the root of the
//! application as it composes them (CPT-12.8, AC1 to AC3): the venue made at the opening, the
//! settings of the mockup of Établissement typed through the operations, read back with the values
//! the mockup writes; a charge sent as typed written and answered; the refusals of the rules
//! crossing with their kind, their field and their message, nothing written. Today is 1 December
//! 2026 in Paris.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use comptoir_lib::commands::{
    check_fixed_charge_amount_inner, create_fixed_charge_inner, list_fixed_charges_inner,
    list_time_zones_inner, read_venue_inner, read_work_settings_inner, set_production_hours_inner,
    set_target_hourly_rate_inner,
};
use serde_json::{Value, json};
use support::{
    EURO, FIRST_OF_DECEMBER, NARROW, VenueOnSqlite, arguments, charge_lines, json_of,
    the_charge_lines_of_the_mockup, the_settings_of_the_mockup, the_work_settings_of_the_mockup,
    the_workshop_hourly_cost_of_the_mockup, without_ids,
};

/// AC1: on SQLite, the venue made at the opening and the settings of the mockup read on 1
/// December 2026 carry the values the mockup writes, the hourly cost of the workshop "9,00 €", and
/// `Europe/Paris` among the zones as "Europe/Paris, heure de Paris".
#[tokio::test]
async fn ac1_the_venue_and_the_settings_of_the_mockup_read_back_on_sqlite_as_the_mockup_writes_them()
 {
    let station = VenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let ports = station.ports().await;
    the_settings_of_the_mockup(&ports).await;

    let venue = read_venue_inner(&ports).await.map(json_of);
    let work = read_work_settings_inner(&ports).await.map(json_of);
    let charges = list_fixed_charges_inner(&ports).await.expect("the charges");

    let venue = venue.map(without_ids);
    assert_eq!(
        venue.as_ref().map(|venue| {
            (
                &venue["name"],
                &venue["timeZone"],
                &venue["timeZoneShown"],
                &venue["subjectToVat"],
                &venue["logo"],
                &venue["colour"],
                &venue["mark"]["icon"],
            )
        }),
        Ok((
            &Value::Null,
            &json!("Europe/Paris"),
            &json!("Europe/Paris, heure de Paris"),
            &json!(true),
            &Value::Null,
            &Value::Null,
            &json!("store"),
        ))
    );
    assert!(
        json_of(list_time_zones_inner())
            .as_array()
            .expect("the zones")
            .contains(&json!({ "name": "Europe/Paris", "shown": "Europe/Paris, heure de Paris" }))
    );
    assert_eq!(work.map(without_ids), Ok(the_work_settings_of_the_mockup()));
    assert_eq!(charges.total_said, format!("1{NARROW}035{EURO} par mois"));
    assert_eq!(charge_lines(&charges), the_charge_lines_of_the_mockup());
    assert_eq!(
        json_of(&charges.workshop_hourly_cost),
        the_workshop_hourly_cost_of_the_mockup()
    );
}

/// AC2: on SQLite, the charge the mockup types is written and journaled by the person at the
/// station, its answer what the screen shows next; the check of its amount writes nothing.
#[tokio::test]
async fn ac2_a_charge_sent_as_typed_is_written_on_sqlite_and_its_check_writes_nothing() {
    let station = VenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let ports = station.ports().await;
    the_settings_of_the_mockup(&ports).await;
    let written = station.entries().await;

    let checked = check_fixed_charge_amount_inner(arguments(
        json!({ "amount": "420,00 \u{20AC}", "period": "year" }),
    ))
    .map(json_of);
    let after_the_check = station.entries().await;
    let created = create_fixed_charge_inner(
        &ports,
        arguments(json!({
            "name": "Entretien des machines",
            "amount": "420,00 \u{20AC}",
            "period": "year",
            "date": "1er d\u{E9}c. 2026",
        })),
    )
    .await
    .expect("the charge created");
    let read = list_fixed_charges_inner(&ports).await.expect("the charges");

    assert_eq!(
        checked.expect("checked")["said"],
        json!(format!("35,00{EURO} par mois"))
    );
    assert_eq!(after_the_check, written);
    assert_eq!(station.entries().await, written + 2);
    assert_eq!(json_of(&created), json_of(&read));
    assert_eq!(created.total_said, format!("1{NARROW}070{EURO} par mois"));
    let kept: (String, String) = sqlx::query_as(
        "SELECT actor_kind, object_kind FROM change_entry ORDER BY recording_number DESC LIMIT 1",
    )
    .fetch_one(station.database.pool())
    .await
    .expect("the last entry");
    assert_eq!(
        kept,
        ("person".to_string(), "fixed-charge-amount".to_string())
    );
}

/// The kind of a refusal, the field it is on, and whether it has a message.
fn refused<T>(answer: Result<T, Value>) -> (Value, Value) {
    let Err(refusal) = answer else {
        panic!("not refused");
    };
    assert!(
        refusal["message"]
            .as_str()
            .is_some_and(|message| !message.is_empty())
    );
    (refusal["kind"].clone(), refusal["data"]["field"].clone())
}

/// AC3: on SQLite, a rate of "0", "170" hours a week, a day "31 nov." and a name taken are refused
/// with their kind, their field and their message, and nothing is written.
#[tokio::test]
async fn ac3_the_refusals_of_the_rules_cross_with_their_kind_their_field_and_their_message_on_sqlite_and_write_nothing()
 {
    let station = VenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let ports = station.ports().await;
    the_settings_of_the_mockup(&ports).await;
    let written = station.entries().await;

    let zero = set_target_hourly_rate_inner(
        &ports,
        arguments(json!({ "date": "1er janv. 2027", "amount": "0" })),
    )
    .await
    .map_err(json_of);
    let too_many = set_production_hours_inner(
        &ports,
        arguments(json!({ "date": "1er janv. 2027", "hoursPerWeek": "170", "weeksPerYear": "46" })),
    )
    .await
    .map_err(json_of);
    let no_day = set_target_hourly_rate_inner(
        &ports,
        arguments(json!({ "date": "31 nov.", "amount": "21" })),
    )
    .await
    .map_err(json_of);
    let taken = create_fixed_charge_inner(
        &ports,
        arguments(json!({ "name": "\u{E9}lectricit\u{E9}", "amount": "1", "period": "month", "date": "1er d\u{E9}c." })),
    )
    .await
    .map_err(json_of);

    assert_eq!(refused(zero), (json!("invalid_input"), json!("amount")));
    assert_eq!(
        refused(too_many),
        (json!("invalid_input"), json!("hoursPerWeek"))
    );
    assert_eq!(refused(no_day), (json!("invalid_input"), json!("date")));
    assert_eq!(
        refused(taken),
        (json!("fixed_charge_name_already_used"), json!("name"))
    );
    assert_eq!(station.entries().await, written);
}
