//! The operations of the settings of the work (CPT-12.8): read the target hourly rate and the
//! production hours with their histories and the hourly cost of the workshop, set a value from a
//! day, correct one and remove one, on the venue in memory, their answers compared as JSON. Today
//! is 1 December 2026 at an example venue in Paris, with the settings of the mockup of
//! Établissement.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use comptoir_lib::commands::{
    correct_production_hours_inner, correct_target_hourly_rate_inner, read_work_settings_inner,
    remove_production_hours_inner, remove_target_hourly_rate_inner, set_production_hours_inner,
    set_target_hourly_rate_inner,
};
use comptoir_lib::contract::{ErrorDto, HoursSetting, RateSetting};
use serde_json::{Value, json};
use support::{
    EURO, FIRST_OF_DECEMBER, VenueInMemory, arguments, id_of, json_of, the_settings_of_the_mockup,
    the_work_settings_of_the_mockup, unreadable, without_ids,
};

fn as_json<T: serde::Serialize>(answer: Result<T, ErrorDto>) -> Result<Value, Value> {
    answer.map(json_of).map_err(json_of)
}

async fn the_venue_of_the_mockup() -> VenueInMemory {
    let venue = VenueInMemory::at(FIRST_OF_DECEMBER);
    the_settings_of_the_mockup(&venue.ports()).await;
    venue
}

/// AC1: the settings of the mockup read on 1 December 2026 carry the values the mockup writes:
/// "20,00 €" "depuis le 1er nov. 2026", "du 1er sept. au 31 oct.", "115 h", "30 h par semaine, 46
/// semaines par an", and the hourly cost of the workshop "9,00 €".
#[tokio::test]
async fn ac1_the_settings_of_the_mockup_read_on_1_december_carry_the_values_the_mockup_writes() {
    let venue = the_venue_of_the_mockup().await;

    let read = as_json(read_work_settings_inner(&venue.ports()).await);

    assert_eq!(read.map(without_ids), Ok(the_work_settings_of_the_mockup()));
}

/// AC2: a rate set as typed from a day ahead answers the settings as the screen shows them next,
/// the new rate waiting for its day; a correction and a removal answer them too, each journaled.
#[tokio::test]
async fn ac2_a_rate_set_corrected_and_removed_as_typed_answers_what_the_screen_shows_next() {
    let venue = the_venue_of_the_mockup().await;
    let written = venue.entries().len();
    let setting: RateSetting =
        arguments(json!({ "date": "1er janv. 2027", "amount": "21,00 \u{20AC}" }));

    let set =
        as_json(set_target_hourly_rate_inner(&venue.ports(), setting).await).expect("the rate set");
    let waiting = set["targetHourlyRate"]["values"][0].clone();
    let corrected = correct_target_hourly_rate_inner(
        &venue.ports(),
        id_of(waiting["id"].as_str().expect("its identifier")),
        arguments(json!({ "amount": "22" })),
    )
    .await
    .map(json_of)
    .expect("the rate corrected");
    let removed = remove_target_hourly_rate_inner(
        &venue.ports(),
        id_of(waiting["id"].as_str().expect("its identifier")),
    )
    .await
    .map(json_of)
    .expect("the rate removed");

    assert_eq!(
        set["targetHourlyRate"]["amount"],
        json!(format!("20,00{EURO}"))
    );
    assert_eq!(
        without_ids(waiting),
        json!({
            "date": "2027-01-01",
            "amount": format!("21,00{EURO}"),
            "value": "21,00",
            "label": format!("21,00{EURO} de l'heure"),
            "held": "\u{E0} partir du 1er janv. 2027",
            "standing": "waiting",
        })
    );
    assert_eq!(
        set["targetHourlyRate"]["values"][1]["held"],
        json!("du 1er nov. au 31 d\u{E9}c.")
    );
    assert_eq!(
        corrected["targetHourlyRate"]["values"][0]["label"],
        json!(format!("22,00{EURO} de l'heure"))
    );
    assert_eq!(without_ids(removed), the_work_settings_of_the_mockup());
    assert_eq!(venue.entries().len(), written + 3);
}

/// AC2: production hours set from a day change the hours of a month and the hourly cost of the
/// workshop the answer carries; corrected, then removed, the settings are those of the mockup.
#[tokio::test]
async fn ac2_production_hours_set_corrected_and_removed_answer_the_cost_of_the_workshop_they_give()
{
    let venue = the_venue_of_the_mockup().await;
    let setting: HoursSetting = arguments(
        json!({ "date": "1er d\u{E9}c. 2026", "hoursPerWeek": "37,5", "weeksPerYear": "46" }),
    );

    let set =
        as_json(set_production_hours_inner(&venue.ports(), setting).await).expect("the hours set");
    let id = id_of(
        set["productionHours"]["values"][0]["id"]
            .as_str()
            .expect("their identifier"),
    );
    let corrected = as_json(
        correct_production_hours_inner(
            &venue.ports(),
            id,
            arguments(json!({ "hoursPerWeek": "30", "weeksPerYear": "23" })),
        )
        .await,
    )
    .expect("the hours corrected");
    let removed = as_json(remove_production_hours_inner(&venue.ports(), id).await)
        .expect("the hours removed");

    assert_eq!(set["productionHours"]["perMonth"], json!("143,75 h"));
    assert_eq!(
        set["productionHours"]["values"][0]["label"],
        json!("37,5 h par semaine, 46 semaines par an")
    );
    assert_eq!(
        set["workshopHourlyCost"]["perHour"],
        json!(format!("7,20{EURO}"))
    );
    assert_eq!(corrected["productionHours"]["perMonth"], json!("57,5 h"));
    assert_eq!(
        corrected["workshopHourlyCost"]["perHour"],
        json!(format!("18,00{EURO}"))
    );
    assert_eq!(without_ids(removed), the_work_settings_of_the_mockup());
}

/// AC3: a rate of "0", "170" hours a week and a day "31 nov." are refused with their kind, their
/// field and their message, and nothing is written.
#[tokio::test]
async fn ac3_a_rate_of_zero_170_hours_a_week_and_a_day_31_nov_are_refused_on_their_field_and_write_nothing()
 {
    let venue = the_venue_of_the_mockup().await;
    let written = venue.entries().len();

    let zero = as_json(
        set_target_hourly_rate_inner(
            &venue.ports(),
            arguments(json!({ "date": "1er janv. 2027", "amount": "0" })),
        )
        .await,
    );
    let too_many = as_json(
        set_production_hours_inner(
            &venue.ports(),
            arguments(
                json!({ "date": "1er janv. 2027", "hoursPerWeek": "170", "weeksPerYear": "46" }),
            ),
        )
        .await,
    );
    let no_day = as_json(
        set_target_hourly_rate_inner(
            &venue.ports(),
            arguments(json!({ "date": "31 nov.", "amount": "21" })),
        )
        .await,
    );
    let half_a_week = as_json(
        set_production_hours_inner(
            &venue.ports(),
            arguments(
                json!({ "date": "1er janv. 2027", "hoursPerWeek": "30", "weeksPerYear": "45,5" }),
            ),
        )
        .await,
    );
    let taken = as_json(
        set_target_hourly_rate_inner(
            &venue.ports(),
            arguments(json!({ "date": "2026-11-01", "amount": "21" })),
        )
        .await,
    );

    assert_eq!(
        zero,
        Err(json!({
            "kind": "invalid_input",
            "message": "The target hourly rate is above zero, such as 20,00 \u{20AC} an hour.",
            "data": { "field": "amount", "reason": "not_above_zero" },
        }))
    );
    assert_eq!(
        too_many,
        Err(json!({
            "kind": "invalid_input",
            "message": "The production hours are above zero and 168 at most per week, the hours a week has, such as 30 h.",
            "data": { "field": "hoursPerWeek", "reason": "out_of_range" },
        }))
    );
    let no_day = no_day.expect_err("refused");
    assert_eq!(no_day["kind"], json!("invalid_input"));
    assert_eq!(
        no_day["data"],
        json!({ "field": "date", "reason": "not_a_day" })
    );
    assert_eq!(
        half_a_week.expect_err("refused")["data"],
        json!({ "field": "weeksPerYear", "reason": "not_a_whole_number" })
    );
    assert_eq!(
        taken,
        Err(json!({
            "kind": "date_already_has_a_value",
            "message": "The venue already has a target hourly rate from 2026-11-01: correct that value, or remove it first.",
            "data": { "field": "date", "date": "2026-11-01", "day": "1er nov. 2026" },
        }))
    );
    assert_eq!(venue.entries().len(), written);
    let read = as_json(read_work_settings_inner(&venue.ports()).await);
    assert_eq!(read.map(without_ids), Ok(the_work_settings_of_the_mockup()));
}

/// Without production hours, the hourly cost of the workshop says what is missing; without a rate
/// and production hours, each says it too, the sentence Établissement shows in their place
/// (CPT-12.4).
#[tokio::test]
async fn without_production_hours_the_cost_of_the_workshop_says_what_is_missing() {
    let venue = VenueInMemory::at(FIRST_OF_DECEMBER);

    let read = as_json(read_work_settings_inner(&venue.ports()).await).expect("the settings");

    assert_eq!(
        read["targetHourlyRate"],
        json!({
            "amount": null,
            "missing": "Saisis un taux horaire cible pour compter le travail dans le co\u{FB}t complet des recettes.",
            "values": [],
        })
    );
    assert_eq!(
        read["productionHours"],
        json!({
            "perMonth": null,
            "explanation": null,
            "missing": "Saisis les heures de production pour calculer le co\u{FB}t horaire de l'atelier.",
            "values": [],
        })
    );
    assert_eq!(
        read["workshopHourlyCost"],
        json!({
            "day": "2026-12-01",
            "dayShown": "1er d\u{E9}c. 2026",
            "perHour": null,
            "fixedChargesPerMonth": format!("0{EURO}"),
            "productionHoursPerMonth": null,
            "explanation": null,
            "missing": "Saisis les heures de production pour calculer le co\u{FB}t horaire de l'atelier.",
        })
    );
}

/// The types of the bindings refuse a field they do not name.
#[test]
fn refuses_before_any_operation_a_field_the_setting_does_not_name() {
    assert!(unreadable::<RateSetting>(
        json!({ "date": "2026-11-01", "amount": "20", "hours": "1" })
    ));
    assert!(unreadable::<HoursSetting>(
        json!({ "date": "2026-11-01", "hoursPerWeek": "30" })
    ));
}
