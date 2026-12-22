//! The operations of the appliances and of the price of the kWh (CPT-11.8 AC2 to AC4): create an
//! appliance, change it, rename it and list the appliances; set, correct, remove and read the
//! price of the kWh with its history; and the energy of a step for an appliance to create
//! (CPT-11.10 AC3); on the venue in memory and on SQLite, composed as the
//! application composes them, their answers compared as JSON. Each value is sent as a person types
//! it. Examples of a fictional tea room in Paris.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use comptoir_example_data::appliance_id;
use comptoir_journal::Actor;
use comptoir_journal::testing::contract::time;
use comptoir_lib::commands::{
    DeletionOf, change_appliance_inner, check_appliance_energy_inner, correct_kwh_price_inner,
    create_appliance_inner, delete_appliance_inner, deletion_of, list_appliances_inner,
    read_kwh_price_inner, remove_kwh_price_inner, rename_appliance_inner, set_kwh_price_inner,
    undo_profitability_deletion_inner,
};
use comptoir_lib::contract::ErrorDto;
use comptoir_lib::contract::{DeletedKind, DeletionToUndo};
use comptoir_lib::venue::{StepsNamingAnAppliance, VenueSettingsPorts, VenueSettingsUnit};
use serde_json::{Value, json};
use support::{
    EURO, FIRST_OF_DECEMBER, VenueInMemory, VenueOnSqlite, arguments, id_of, json_of, unreadable,
    without_ids,
};

/// What separates a number from its unit, a space that never breaks.
const NBSP: &str = "\u{A0}";

fn as_json<T: serde::Serialize>(answer: Result<T, ErrorDto>) -> Result<Value, Value> {
    answer.map(json_of).map_err(json_of)
}

/// "Four ventilé" of "6 kW" used at "60 %" as the bindings answer it, its identifier left out, the
/// oven the icon its name suggests.
fn the_four_ventile(power: &str, utilisation: &str) -> Value {
    json!({
        "name": "Four ventil\u{E9}",
        "power": format!("{power}{NBSP}kW"),
        "powerValue": power,
        "utilisation": format!("{utilisation}{NBSP}%"),
        "utilisationValue": utilisation,
        "icon": "four",
    })
}

/// The flow of AC2 on the ports given: "Four ventilé" created with "6 kW" and "60 %", its power
/// changed to "7,5 kW", renamed, and a price of the kWh of "0,25 €" set from "1er août 2026". Gives
/// each answer, in that order, and the list of the appliances read after them.
async fn the_flow_of_ac2<U, L, E>(ports: &VenueSettingsPorts<'_, U, L>) -> (Vec<Value>, Value)
where
    U: VenueSettingsUnit<E>,
    L: StepsNamingAnAppliance<U::Stores, Error = E>,
    E: std::fmt::Display,
{
    let created = as_json(
        create_appliance_inner(
            ports,
            arguments(
                json!({ "name": "Four ventil\u{E9}", "power": "6 kW", "utilisation": "60 %" }),
            ),
        )
        .await,
    )
    .expect("the appliance created");
    let id = id_of(created["id"].as_str().expect("its identifier"));
    let changed =
        as_json(change_appliance_inner(ports, id, arguments(json!({ "power": "7,5 kW" }))).await)
            .expect("the appliance changed");
    let renamed = as_json(
        rename_appliance_inner(ports, id, arguments(json!({ "name": "Four mixte" }))).await,
    )
    .expect("the appliance renamed");
    let price = as_json(
        set_kwh_price_inner(
            ports,
            arguments(
                json!({ "date": "1er ao\u{FB}t 2026", "amount": format!("0,25 {}", '\u{20AC}') }),
            ),
        )
        .await,
    )
    .expect("the price set");
    let listed = as_json(list_appliances_inner(ports).await).expect("the appliances");
    (vec![created, changed, renamed, price], listed)
}

fn the_price_of_ac2() -> Value {
    json!({
        "day": "2026-12-01",
        "amount": format!("0,25{EURO}"),
        "values": [{
            "date": "2026-08-01",
            "amount": format!("0,25{EURO}"),
            "value": "0,25",
            "held": "depuis le 1er ao\u{FB}t 2026",
            "standing": "current",
        }],
    })
}

/// The answers of the flow of AC2 without their identifiers, and the list read after it.
fn the_answers_of_ac2() -> (Vec<Value>, Value) {
    let mut renamed = the_four_ventile("7,5", "60");
    renamed["name"] = json!("Four mixte");
    let answers = vec![
        the_four_ventile("6", "60"),
        the_four_ventile("7,5", "60"),
        renamed.clone(),
        the_price_of_ac2(),
    ];
    (answers, json!([renamed]))
}

/// AC2: in memory, the appliance created, changed and renamed, and the price set, each answer the
/// shape the bindings pin, and each of the four entries names the person at the station.
#[tokio::test]
async fn ac2_an_appliance_created_changed_renamed_and_a_price_set_answer_the_shapes_the_bindings_pin()
 {
    let venue = VenueInMemory::at(FIRST_OF_DECEMBER);

    let (answers, listed) = the_flow_of_ac2(&venue.ports()).await;

    let answers: Vec<Value> = answers.into_iter().map(without_ids).collect();
    assert_eq!((answers, without_ids(listed)), the_answers_of_ac2());
    let written: Vec<(String, Actor)> = venue
        .entries()
        .iter()
        .map(|kept| {
            (
                kept.entry.object_kind().to_string(),
                kept.entry.actor().clone(),
            )
        })
        .collect();
    assert_eq!(
        written,
        ["appliance", "appliance", "appliance", "kwh-price"]
            .map(|kind| (kind.to_string(), Actor::Person))
    );
}

/// AC2: on SQLite, composed as the application composes them, the same flow answers the same, and
/// the journal holds its four entries by the person at the station.
#[tokio::test]
async fn ac2_on_sqlite_the_same_flow_answers_the_same_and_the_journal_names_the_person() {
    let station = VenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let written = station.entries().await;

    let (answers, listed) = the_flow_of_ac2(&station.ports().await).await;

    let answers: Vec<Value> = answers.into_iter().map(without_ids).collect();
    assert_eq!((answers, without_ids(listed)), the_answers_of_ac2());
    assert_eq!(station.entries().await, written + 4);
    let kept: Vec<(String, String)> = sqlx::query_as(
        "SELECT actor_kind, object_kind FROM change_entry WHERE object_kind IN \
         ('appliance', 'kwh-price') ORDER BY recording_number",
    )
    .fetch_all(station.database.pool())
    .await
    .expect("the entries");
    let person = |kind: &str| ("person".to_string(), kind.to_string());
    assert_eq!(
        kept,
        [
            person("appliance"),
            person("appliance"),
            person("appliance"),
            person("kwh-price"),
        ]
    );
}

/// The kind of a refusal and its data: the field it is on, and why.
fn refused(answer: Result<Value, Value>) -> (Value, Value) {
    let Err(refusal) = answer else {
        panic!("not refused: {answer:?}");
    };
    assert!(
        refusal["message"]
            .as_str()
            .is_some_and(|message| !message.is_empty()),
        "{refusal}"
    );
    (refusal["kind"].clone(), refusal["data"].clone())
}

fn typed(field: &str, reason: &str) -> (Value, Value) {
    (
        json!("invalid_input"),
        json!({ "field": field, "reason": reason }),
    )
}

/// The refusals of AC3 on the ports given, each sent once an appliance "Four ventilé" and a price
/// from 1 August 2026 exist: a power "six", a utilisation of "120 %" or "0 %", a power of "0 kW",
/// a name taken whatever its case, a day "31 février", a price "zéro" and one of zero.
async fn the_refusals_of_ac3<U, L, E>(ports: &VenueSettingsPorts<'_, U, L>) -> Vec<(Value, Value)>
where
    U: VenueSettingsUnit<E>,
    L: StepsNamingAnAppliance<U::Stores, Error = E>,
    E: std::fmt::Display,
{
    let creation = |name: &str, power: &str, utilisation: &str| {
        arguments(json!({ "name": name, "power": power, "utilisation": utilisation }))
    };
    let price = |date: &str, amount: &str| arguments(json!({ "date": date, "amount": amount }));
    let mut refusals = Vec::new();
    for (name, power, utilisation) in [
        ("Plaque exemple", "six", "60 %"),
        ("Plaque exemple", "3,5 kW", "120 %"),
        ("Plaque exemple", "3,5 kW", "0 %"),
        ("Plaque exemple", "0 kW", ""),
        ("four VENTILE", "6", "60"),
    ] {
        let answer = create_appliance_inner(ports, creation(name, power, utilisation)).await;
        refusals.push(refused(as_json(answer)));
    }
    let appliances = as_json(list_appliances_inner(ports).await).expect("the appliances");
    let id = id_of(appliances[0]["id"].as_str().expect("its identifier"));
    let change = arguments(json!({ "utilisation": "101 %" }));
    refusals.push(refused(as_json(
        change_appliance_inner(ports, id, change).await,
    )));
    for (date, amount) in [
        ("31 f\u{E9}vrier 2026", "0,25"),
        ("1er sept. 2026", "z\u{E9}ro"),
        ("1er sept. 2026", "0"),
        ("1er ao\u{FB}t 2026", "0,27"),
    ] {
        refusals.push(refused(as_json(
            set_kwh_price_inner(ports, price(date, amount)).await,
        )));
    }
    refusals
}

fn the_refusals_said() -> Vec<(Value, Value)> {
    vec![
        typed("power", "not_a_number"),
        typed("utilisation", "out_of_range"),
        typed("utilisation", "not_above_zero"),
        typed("power", "not_above_zero"),
        (
            json!("appliance_name_already_used"),
            json!({ "field": "name" }),
        ),
        typed("utilisation", "out_of_range"),
        typed("date", "not_a_day"),
        typed("amount", "not_a_number"),
        typed("amount", "not_above_zero"),
        (
            json!("date_already_has_a_value"),
            json!({ "field": "date", "date": "2026-08-01", "day": "1er ao\u{FB}t 2026" }),
        ),
    ]
}

async fn an_appliance_and_a_price<U, L, E>(ports: &VenueSettingsPorts<'_, U, L>)
where
    U: VenueSettingsUnit<E>,
    L: StepsNamingAnAppliance<U::Stores, Error = E>,
    E: std::fmt::Display,
{
    let creation =
        arguments(json!({ "name": "Four ventil\u{E9}", "power": "6", "utilisation": "60" }));
    create_appliance_inner(ports, creation)
        .await
        .expect("the appliance");
    let setting = arguments(json!({ "date": "2026-08-01", "amount": "0,25" }));
    set_kwh_price_inner(ports, setting)
        .await
        .expect("the price");
}

/// AC3: in memory, a power, a utilisation, a price or a day the core cannot read or refuses, and
/// a name taken, are each refused on their field, and nothing is written.
#[tokio::test]
async fn ac3_a_power_six_a_utilisation_of_120_percent_a_day_31_fevrier_and_a_price_of_zero_are_refused_on_their_field_and_write_nothing()
 {
    let venue = VenueInMemory::at(FIRST_OF_DECEMBER);
    an_appliance_and_a_price(&venue.ports()).await;
    let written = venue.entries().len();
    let before = (
        as_json(list_appliances_inner(&venue.ports()).await),
        as_json(read_kwh_price_inner(&venue.ports()).await),
    );

    let refusals = the_refusals_of_ac3(&venue.ports()).await;

    assert_eq!(refusals, the_refusals_said());
    assert_eq!(venue.entries().len(), written);
    let after = (
        as_json(list_appliances_inner(&venue.ports()).await),
        as_json(read_kwh_price_inner(&venue.ports()).await),
    );
    assert_eq!(after, before);
}

/// AC3: on SQLite, the same refusals cross with their kind, their field and their reason, and
/// nothing is written.
#[tokio::test]
async fn ac3_on_sqlite_the_same_refusals_cross_and_write_nothing() {
    let station = VenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let ports = station.ports().await;
    an_appliance_and_a_price(&ports).await;
    let written = station.entries().await;

    let refusals = the_refusals_of_ac3(&ports).await;

    assert_eq!(refusals, the_refusals_said());
    assert_eq!(station.entries().await, written);
}

/// An appliance or a price none has is said unknown; a change or a creation that names a field
/// the bindings do not name, or a `null`, never reaches an operation.
#[tokio::test]
async fn an_appliance_or_a_price_none_has_is_said_unknown_and_a_field_not_named_is_refused() {
    let venue = VenueInMemory::at(FIRST_OF_DECEMBER);
    let none = id_of("00000000-0000-4000-8000-000000000f99");

    let ports = venue.ports();

    let renamed = rename_appliance_inner(&ports, none, arguments(json!({ "name": "Four" }))).await;
    let changed = change_appliance_inner(&ports, none, arguments(json!({ "power": "6" }))).await;
    let corrected =
        correct_kwh_price_inner(&ports, none, arguments(json!({ "amount": "0,25" }))).await;
    let removed = remove_kwh_price_inner(&ports, none).await;

    let kind = |answer: Result<Value, Value>| refused(answer).0;
    assert_eq!(kind(as_json(renamed)), json!("unknown_appliance"));
    assert_eq!(kind(as_json(changed)), json!("unknown_appliance"));
    assert_eq!(kind(as_json(corrected)), json!("unknown_dated_value"));
    assert_eq!(kind(as_json(removed)), json!("unknown_dated_value"));
    assert!(unreadable::<comptoir_lib::contract::ApplianceChange>(
        json!({ "power": null })
    ));
    assert!(unreadable::<comptoir_lib::contract::ApplianceChange>(
        json!({ "name": "Four" })
    ));
    assert!(unreadable::<comptoir_lib::contract::ApplianceCreation>(
        json!({ "name": "Four", "power": "6" })
    ));
    assert_eq!(venue.entries(), []);
}

/// AC4: a price of the kWh dated tomorrow at the venue is waiting: read today, the price is the
/// one before; at midnight of the venue, one hour ahead of UTC in this example, it becomes
/// current, a minute before it is not yet. A correction and a removal answer the price read again.
#[tokio::test]
async fn ac4_a_price_dated_tomorrow_is_the_one_before_today_and_becomes_current_at_midnight_of_the_venue()
 {
    let venue = VenueInMemory::at("2026-07-31T21:30:00Z");
    let price = |date: &str, amount: &str| arguments(json!({ "date": date, "amount": amount }));
    set_kwh_price_inner(&venue.ports(), price("1er mars 2026", "0,22"))
        .await
        .expect("the first price");
    let set = as_json(
        set_kwh_price_inner(
            &venue.ports(),
            price("1er ao\u{FB}t 2026", "0,2516 \u{20AC}"),
        )
        .await,
    )
    .expect("the price of tomorrow");

    assert_eq!(
        without_ids(set.clone()),
        json!({
            "day": "2026-07-31",
            "amount": format!("0,22{EURO}"),
            "values": [
                {
                    "date": "2026-08-01",
                    "amount": format!("0,2516{EURO}"),
                    "value": "0,2516",
                    "held": "\u{E0} partir du 1er ao\u{FB}t 2026",
                    "standing": "waiting",
                },
                {
                    "date": "2026-03-01",
                    "amount": format!("0,22{EURO}"),
                    "value": "0,22",
                    "held": "du 1er mars au 31 juil.",
                    "standing": "current",
                },
            ],
        })
    );
    venue.station_time.set(time("2026-07-31T22:59:00Z"));
    let a_minute_before = as_json(read_kwh_price_inner(&venue.ports()).await).expect("the price");
    venue.station_time.set(time("2026-07-31T23:00:00Z"));
    let at_midnight = as_json(read_kwh_price_inner(&venue.ports()).await).expect("the price");

    assert_eq!(a_minute_before["amount"], json!(format!("0,22{EURO}")));
    assert_eq!(at_midnight["day"], json!("2026-08-01"));
    assert_eq!(at_midnight["amount"], json!(format!("0,2516{EURO}")));
    assert_eq!(at_midnight["values"][0]["standing"], json!("current"));
    assert_eq!(
        at_midnight["values"][0]["held"],
        json!("depuis le 1er ao\u{FB}t 2026")
    );
    assert_eq!(at_midnight["values"][1]["standing"], json!("past"));

    let id = id_of(set["values"][0]["id"].as_str().expect("its identifier"));
    let corrected = as_json(
        correct_kwh_price_inner(&venue.ports(), id, arguments(json!({ "amount": "0,27" }))).await,
    )
    .expect("the price corrected");
    let removed = as_json(remove_kwh_price_inner(&venue.ports(), id).await).expect("removed");
    assert_eq!(corrected["amount"], json!(format!("0,27{EURO}")));
    assert_eq!(removed["amount"], json!(format!("0,22{EURO}")));
    assert_eq!(removed["values"].as_array().map(Vec::len), Some(1));
}

/// The energy of a step for an appliance to create, as typed, on the ports given, after a price of
/// the kWh of "0,25 €" set from "1er août 2026" when `priced`.
async fn the_energy_checked<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    priced: bool,
    power: &str,
    utilisation: &str,
) -> Result<Value, Value>
where
    U: VenueSettingsUnit<E>,
    E: std::fmt::Display,
{
    if priced {
        set_kwh_price_inner(
            ports,
            arguments(json!({ "date": "1er ao\u{FB}t 2026", "amount": "0,25" })),
        )
        .await
        .expect("the price set");
    }
    as_json(
        check_appliance_energy_inner(
            ports,
            arguments(json!({ "power": power, "utilisation": utilisation, "time": "35 min" })),
        )
        .await,
    )
}

/// CPT-11.10 AC3: "9 kW", "100 %" and the 35 minutes of a step answer the energy of the step at
/// the price of the kWh, written whole, in memory and on SQLite, and nothing is written: no
/// appliance, and no entry beside the price set (and the venue made at the opening on SQLite).
#[tokio::test]
async fn cpt_11_10_ac3_the_energy_of_an_appliance_to_create_is_answered_as_typed_and_nothing_is_written()
 {
    let in_memory = VenueInMemory::at(FIRST_OF_DECEMBER);
    let on_sqlite = VenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let expected = json!({
        "said": format!(
            "\u{C9}nergie de l'\u{E9}tape : 9{NBSP}kW \u{D7} 35 min \u{D7} 100{NBSP}% \u{D7} \
             0,25{EURO} = 1,31{EURO}"
        ),
        "isMissing": false,
    });

    let checked = the_energy_checked(&in_memory.ports(), true, "9 kW", "100 %").await;
    let on_sqlite_checked = the_energy_checked(&on_sqlite.ports().await, true, "9", "100").await;

    assert_eq!(checked, Ok(expected.clone()));
    assert_eq!(on_sqlite_checked, Ok(expected));
    assert_eq!(
        as_json(list_appliances_inner(&in_memory.ports()).await),
        Ok(json!([]))
    );
    assert_eq!(in_memory.entries().len(), 1, "the price alone is journaled");
    assert_eq!(
        as_json(list_appliances_inner(&on_sqlite.ports().await).await),
        Ok(json!([]))
    );
    assert_eq!(
        on_sqlite.entries().await,
        2,
        "the venue made at the opening and the price alone are journaled"
    );
}

/// CPT-11.10 AC3: a power or a utilisation an appliance could not hold is refused on its field,
/// as the creation of the appliance refuses it; a utilisation left blank is 100 %; without a price
/// of the kWh, the computation says that it is missing.
#[tokio::test]
async fn cpt_11_10_ac3_a_power_or_a_utilisation_refused_on_its_field_and_a_price_missing_said() {
    let venue = VenueInMemory::at(FIRST_OF_DECEMBER);
    let ports = venue.ports();

    let missing = the_energy_checked(&ports, false, "9 kW", "").await;
    let no_power = the_energy_checked(&ports, true, "0 kW", "100 %").await;
    let too_much = the_energy_checked(&ports, false, "9 kW", "120 %").await;
    let no_number = the_energy_checked(&ports, false, "neuf", "100 %").await;
    let blank = the_energy_checked(&ports, false, "9 kW", "").await;

    assert_eq!(
        missing,
        Ok(json!({
            "said": format!(
                "\u{C9}nergie de l'\u{E9}tape : 9{NBSP}kW \u{D7} 35 min \u{D7} 100{NBSP}%, le \
                 prix du kWh manque"
            ),
            "isMissing": true,
        }))
    );
    let refusal = |answer: &Result<Value, Value>| {
        let refused = answer.clone().expect_err("a refusal");
        (
            refused["kind"].clone(),
            refused["data"]["field"].clone(),
            refused["data"]["reason"].clone(),
        )
    };
    assert_eq!(
        refusal(&no_power),
        (
            json!("invalid_input"),
            json!("power"),
            json!("not_above_zero")
        )
    );
    assert_eq!(
        refusal(&too_much),
        (
            json!("invalid_input"),
            json!("utilisation"),
            json!("out_of_range")
        )
    );
    assert_eq!(refusal(&no_number).1, json!("power"));
    assert_eq!(
        blank.expect("an energy")["said"],
        json!(format!(
            "\u{C9}nergie de l'\u{E9}tape : 9{NBSP}kW \u{D7} 35 min \u{D7} 100{NBSP}% \u{D7} \
             0,25{EURO} = 1,31{EURO}"
        ))
    );
    assert_eq!(as_json(list_appliances_inner(&ports).await), Ok(json!([])));
}

/// The names of the appliances listed, in their order.
async fn names_listed(on: &VenueOnSqlite) -> Vec<Value> {
    let listed = as_json(list_appliances_inner(&on.ports().await).await).expect("the appliances");
    listed
        .as_array()
        .expect("the appliances")
        .iter()
        .map(|appliance| appliance["name"].clone())
        .collect()
}

/// CPT-16.20 AC3: on the example data, Four ventilé, which steps of the tart and of four other
/// recipes use, is refused as `appliance_in_use`, the recipes read from Recipes in the unit and
/// named in the order of their names, nothing written; the cooling cell, which no step uses, is
/// deleted, journaled with every field, and the undo of its deletion, asked as the banner asks it,
/// brings it back under its identifier.
#[tokio::test]
async fn cpt_16_20_ac3_an_appliance_steps_use_is_refused_naming_the_recipes_and_one_no_step_uses_is_deleted()
 {
    let on = VenueOnSqlite::of_the_example_data(FIRST_OF_DECEMBER).await;
    let ports = on.ports().await;
    let names = names_listed(&on).await;
    let entries = on.entries().await;

    let refused = as_json(delete_appliance_inner(&ports, appliance_id::FOUR_VENTILE).await)
        .expect_err("steps use the oven");

    assert_eq!(refused["kind"], json!("appliance_in_use"));
    let recipes: Vec<Value> = refused["data"]["recipes"]
        .as_array()
        .expect("the recipes")
        .iter()
        .map(|recipe| recipe["name"].clone())
        .collect();
    assert_eq!(
        recipes,
        [
            json!("Cookie chocolat noisette"),
            json!("Financier noisette"),
            json!("Flan vanille"),
            json!("Paris-brest individuel"),
            json!("Tartelette citron meringu\u{E9}e"),
        ]
    );
    assert_eq!(
        refused["message"],
        json!(
            "The appliance \"Four ventil\u{E9}\" cannot be deleted: it is used by the recipe \
             \"Cookie chocolat noisette\", the recipe \"Financier noisette\", the recipe \"Flan \
             vanille\" and 2 more."
        )
    );
    assert_eq!(
        refused["data"]["recipesShown"],
        json!(
            "\u{AB}\u{202F}Cookie chocolat noisette\u{202F}\u{BB}, \u{AB}\u{202F}Financier \
             noisette\u{202F}\u{BB}, \u{AB}\u{202F}Flan vanille\u{202F}\u{BB}, \
             \u{AB}\u{202F}Paris-brest individuel\u{202F}\u{BB} et \u{AB}\u{202F}Tartelette \
             citron meringu\u{E9}e\u{202F}\u{BB}"
        )
    );
    // CPT-16.22: what the sheet of the refusal says of them.
    assert_eq!(
        refused["data"]["said"],
        json!(
            "Ces 5 recettes l'utilisent dans leurs \u{E9}tapes. Retire-le de leurs \u{E9}tapes d'abord."
        )
    );
    assert_eq!(on.entries().await, entries);
    assert_eq!(names_listed(&on).await, names);

    let deleted = delete_appliance_inner(&ports, appliance_id::CELLULE_DE_REFROIDISSEMENT).await;

    assert_eq!(deleted, Ok(()));
    assert!(
        !names_listed(&on)
            .await
            .contains(&json!("Cellule de refroidissement"))
    );
    let deletion = on.latest_entries(1).await.remove(0).entry;
    let fields: Vec<&str> = deletion.fields().iter().map(|field| field.name()).collect();
    assert_eq!(
        (deletion.object_kind(), deletion.action(), fields),
        (
            "appliance",
            comptoir_journal::ChangeAction::Deleted,
            vec!["name", "power", "utilisation", "icon"]
        )
    );
    let deletion = DeletionToUndo {
        kind: DeletedKind::Appliance,
        id: appliance_id::CELLULE_DE_REFROIDISSEMENT,
    };
    let DeletionOf::Profitability(object) = deletion_of(deletion) else {
        panic!("an appliance is Profitability's");
    };
    assert_eq!(
        undo_profitability_deletion_inner(&ports, object).await,
        Ok(())
    );
    assert_eq!(names_listed(&on).await, names);
    let unknown = as_json(delete_appliance_inner(&ports, uuid::Uuid::from_u128(9)).await)
        .expect_err("none has it");
    assert_eq!(
        (unknown["kind"].clone(), unknown["data"].clone()),
        (json!("unknown_appliance"), json!({ "field": "id" }))
    );
}
