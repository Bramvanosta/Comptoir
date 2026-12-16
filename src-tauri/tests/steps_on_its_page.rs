//! The steps of a recipe as its page shows them (CPT-07.9): the operations the commands of the
//! window call, `add_step_on_its_page_inner`, `change_step_on_its_page_inner` and
//! `move_step_on_its_page_inner`, which take what was typed and answer the steps written, and the
//! steps and their totals `read_recipe_on_its_page_inner` answers. Examples, on the fictional tart
//! of the mockup (m1.html, view 3). Every write is by the person at the station. And what the
//! steps cost on the page (`read_step_costs_inner`, CPT-11.10), on the example data of M2.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod costs_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod full_costs_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod recipes_support;

use comptoir_journal::{ActorKind, ChangeAction};
use comptoir_lib::commands::read_step_costs_inner;
use comptoir_lib::commands::{
    add_step_on_its_page_inner, change_step_on_its_page_inner, move_step_on_its_page_inner,
    read_recipe_on_its_page_inner, remove_step_inner, remove_step_on_its_page_inner,
};
use comptoir_lib::contract::{CountedParts, TypedStepAddition, TypedStepChange};
use comptoir_profitability::testing::{
    InMemoryKwhPrices, InMemoryVenueSettings, InMemoryWorkSettings,
};
use costs_support::the_example_set_with_its_steps;
use full_costs_support::{
    StationOfM2, id_of_example, the_example_of_m2, venue_of_the_set, written,
};
use recipes_support::{InMemory, TheseIds, Write, a_tart, arguments, id_of, unreadable};
use serde_json::{Value, json};

const TART: &str = "00000000-0000-4000-8000-0000000000e1";
const FIRST: &str = "00000000-0000-4000-8000-0000000000ba";
const SECOND: &str = "00000000-0000-4000-8000-0000000000bb";
const THIRD: &str = "00000000-0000-4000-8000-0000000000bc";
const OVEN: &str = "Four exemple";

impl InMemory {
    async fn add_on_its_page(&self, text: &str) -> Result<Value, Value> {
        self.call(add_step_on_its_page_inner(
            &self.ports(),
            id_of(TART),
            arguments(json!({ "text": text })),
        ))
        .await
    }

    async fn change_on_its_page(&self, step: &str, body: Value) -> Result<Value, Value> {
        self.call(change_step_on_its_page_inner(
            &self.ports(),
            id_of(TART),
            id_of(step),
            arguments(body),
        ))
        .await
    }

    async fn move_on_its_page(&self, step: &str, position: i32) -> Result<Value, Value> {
        self.call(move_step_on_its_page_inner(
            &self.ports(),
            id_of(TART),
            id_of(step),
            arguments(json!({ "position": position })),
        ))
        .await
    }

    /// The tart as its page reads it.
    async fn page(&self) -> Value {
        self.call(read_recipe_on_its_page_inner(&self.ports(), id_of(TART)))
            .await
            .expect("the tart")
    }
}

/// The tart, with the steps of the texts given added from its page, in their order: ba, bb, bc.
async fn with_steps(texts: &[&str]) -> InMemory {
    let later: Vec<String> = (0xc0..0xd0)
        .map(|last| format!("00000000-0000-4000-8000-0000000000{last:x}"))
        .collect();
    let mut ids = vec![TART, FIRST, SECOND, THIRD];
    ids.extend(later.iter().map(String::as_str));
    let station = InMemory::with_ids(Box::new(TheseIds::of(&ids)));
    station.recipe(a_tart()).await;
    for text in texts {
        station.add_on_its_page(text).await.expect("the step");
    }
    station
}

fn time(value: &str, shown: &str) -> Value {
    json!({ "value": value, "shown": shown })
}

/// A step as its page shows it, without a time unless `times` gives some.
fn step(id: &str, number: &str, text: &str, times: Value) -> Value {
    let mut step = json!({
        "id": id,
        "number": number,
        "text": text,
        "workingTime": null,
        "appliance": null,
        "restingTime": null,
    });
    let fields = step.as_object_mut().expect("an object");
    fields.extend(times.as_object().expect("an object").clone());
    step
}

/// The refusal of what was typed in `field`, and why.
fn typed_refusal(field: &str, reason: &str, message: &str) -> Value {
    json!({
        "kind": "invalid_input",
        "message": message,
        "data": { "field": field, "reason": reason },
    })
}

#[tokio::test]
async fn cpt_07_9_ac1_adds_a_step_from_its_page_last_with_its_text_as_typed_answers_it_numbered_and_reads_it_there()
 {
    let station = with_steps(&["Foncer les cercles."]).await;

    let added = station
        .add_on_its_page("  Zester le citron vert\r\nau moment de servir.  ")
        .await;

    let zested = step(
        SECOND,
        "2",
        "Zester le citron vert\nau moment de servir.",
        json!({}),
    );
    assert_eq!(added, Ok(zested.clone()));
    let page = station.page().await;
    assert_eq!(
        page["steps"],
        json!([step(FIRST, "1", "Foncer les cercles.", json!({})), zested])
    );
    assert_eq!(page["stepTotals"], Value::Null, "no step has a time");
    let Write {
        actor,
        object_kind,
        action,
        ..
    } = station.writes().pop().expect("an entry");
    assert_eq!(
        (actor, object_kind.as_str(), action),
        (ActorKind::Person, "recipe-step", ChangeAction::Created)
    );
}

#[tokio::test]
async fn cpt_07_9_ac1_refuses_a_text_typed_that_shows_nothing_is_too_long_or_holds_a_tab_on_the_text_with_why_and_keeps_nothing()
 {
    let station = with_steps(&["Foncer les cercles."]).await;
    let entries = station.entry_count();
    for (typed, reason) in [
        ("   ", "empty"),
        ("\u{200D}", "empty"),
        (&"a".repeat(2001), "too_long"),
        (&"a".repeat(2081), "too_long"),
        ("Cuire\tà blanc.", "not_one_line"),
    ] {
        let added = station.add_on_its_page(typed).await;
        let refusal = added.expect_err("a refusal");
        assert_eq!(
            (&refusal["kind"], &refusal["data"]),
            (
                &json!("invalid_input"),
                &json!({ "field": "text", "reason": reason })
            ),
            "{typed:?}"
        );
        let changed = station
            .change_on_its_page(FIRST, json!({ "text": typed }))
            .await;
        assert_eq!(
            changed.expect_err("a refusal")["data"],
            json!({ "field": "text", "reason": reason }),
            "{typed:?}"
        );
    }
    assert_eq!(station.entry_count(), entries);
}

#[tokio::test]
async fn cpt_07_9_ac2_sets_each_time_as_typed_answers_it_written_for_its_pill_and_the_totals_follow_on_the_page()
 {
    let station = with_steps(&["Abaisser la pâte.", "Cuire à blanc.", "Laisser prendre."]).await;

    let worked = station
        .change_on_its_page(FIRST, json!({ "workingTime": " 15 " }))
        .await;
    let baked = station
        .change_on_its_page(
            SECOND,
            json!({ "workingTime": "10", "appliance": OVEN, "applianceTime": "25" }),
        )
        .await;
    let rested = station
        .change_on_its_page(THIRD, json!({ "restingTime": "120", "workingTime": "15" }))
        .await;

    assert_eq!(
        worked,
        Ok(step(
            FIRST,
            "1",
            "Abaisser la pâte.",
            json!({ "workingTime": time("15", "15 min") })
        ))
    );
    assert_eq!(
        baked,
        Ok(step(
            SECOND,
            "2",
            "Cuire à blanc.",
            json!({
                "workingTime": time("10", "10 min"),
                "appliance": { "name": OVEN, "time": time("25", "25 min") },
            })
        ))
    );
    assert_eq!(
        rested,
        Ok(step(
            THIRD,
            "3",
            "Laisser prendre.",
            json!({ "workingTime": time("15", "15 min"), "restingTime": time("120", "2 h") })
        ))
    );
    let page = station.page().await;
    assert_eq!(
        page["steps"],
        json!([
            worked.expect("the step"),
            baked.expect("the step"),
            rested.expect("the step")
        ])
    );
    // CPT-07.8 AC5: 15, 10 and 15 minutes of work, 25 of an oven and 2 hours of rest.
    assert_eq!(
        page["stepTotals"],
        json!("40 min de travail, 25 min de Four exemple, 2 h de repos")
    );

    let removed = station
        .change_on_its_page(
            SECOND,
            json!({ "workingTime": "", "appliance": " ", "applianceTime": "" }),
        )
        .await;
    assert_eq!(removed, Ok(step(SECOND, "2", "Cuire à blanc.", json!({}))));
    assert_eq!(
        station.page().await["stepTotals"],
        json!("30 min de travail, 2 h de repos"),
        "a time left blank is removed, an appliance with its time"
    );
}

#[tokio::test]
async fn cpt_07_9_ac2_writes_the_totals_of_the_appliances_under_their_names_d_before_a_vowel_in_hours_and_minutes()
 {
    let station = with_steps(&["Étuver.", "Cuire.", "Laisser lever."]).await;
    for (step, body) in [
        (
            FIRST,
            json!({ "appliance": "étuve", "applianceTime": "45" }),
        ),
        (
            SECOND,
            json!({ "appliance": OVEN, "applianceTime": "50", "restingTime": "65" }),
        ),
        (
            THIRD,
            json!({ "appliance": "Étuve", "applianceTime": "30" }),
        ),
    ] {
        station
            .change_on_its_page(step, body)
            .await
            .expect("the step");
    }

    assert_eq!(
        station.page().await["stepTotals"],
        json!("1 h 15 d'étuve, 50 min de Four exemple, 1 h 05 de repos")
    );
}

#[tokio::test]
async fn cpt_07_9_ac2_writes_de_before_an_appliance_whose_name_starts_with_a_y() {
    let station = with_steps(&["Étuver."]).await;
    station
        .change_on_its_page(
            FIRST,
            json!({ "appliance": "yaourtière exemple", "applianceTime": "480" }),
        )
        .await
        .expect("the step");

    assert_eq!(
        station.page().await["stepTotals"],
        json!("8 h de yaourtière exemple")
    );
}

#[tokio::test]
async fn cpt_07_9_ac2_refuses_a_time_typed_that_is_no_number_not_above_zero_or_no_whole_number_of_minutes_up_to_30_days_on_its_field_with_why_and_keeps_nothing()
 {
    let station = with_steps(&["Cuire à blanc."]).await;
    let entries = station.entry_count();
    for (field, typed, reason) in [
        ("workingTime", "abc", "not_a_number"),
        ("restingTime", "1.500", "ambiguous"),
        ("workingTime", "0", "not_above_zero"),
        ("restingTime", "-5", "not_above_zero"),
        ("workingTime", "1,5", "not_a_duration"),
        ("restingTime", "43201", "not_a_duration"),
        ("workingTime", "99999999999999999999999", "not_a_duration"),
    ] {
        let changed = station
            .change_on_its_page(FIRST, json!({ field: typed }))
            .await;
        assert_eq!(
            changed.expect_err("a refusal")["data"],
            json!({ "field": field, "reason": reason }),
            "{field} {typed}"
        );
    }
    let changed = station
        .change_on_its_page(FIRST, json!({ "appliance": OVEN, "applianceTime": "0" }))
        .await;
    assert_eq!(
        changed.expect_err("a refusal")["data"],
        json!({ "field": "applianceTime", "reason": "not_above_zero" })
    );
    // 43200 minutes, 30 days, is the longest time a step holds.
    assert_eq!(
        station
            .change_on_its_page(FIRST, json!({ "restingTime": "43200" }))
            .await
            .expect("the step")["restingTime"],
        time("43200", "720 h")
    );
    assert_eq!(station.entry_count(), entries + 1);
}

#[tokio::test]
async fn cpt_07_9_ac2_refuses_an_appliance_typed_without_its_time_or_the_reverse_saying_the_one_missing_and_an_appliance_that_is_no_line()
 {
    let station = with_steps(&["Cuire à blanc."]).await;

    let without_time = station
        .change_on_its_page(FIRST, json!({ "appliance": OVEN, "applianceTime": " " }))
        .await;
    let without_appliance = station
        .change_on_its_page(FIRST, json!({ "appliance": "", "applianceTime": "25" }))
        .await;
    let not_a_line = station
        .change_on_its_page(
            FIRST,
            json!({ "appliance": "Four\u{0007}", "applianceTime": "25" }),
        )
        .await;

    assert_eq!(
        without_time,
        Err(typed_refusal(
            "applianceTime",
            "empty",
            "The time of the appliance of a step is missing: an appliance is given with its time, such as 25 minutes of an oven."
        ))
    );
    assert_eq!(
        without_appliance.expect_err("a refusal")["data"],
        json!({ "field": "appliance", "reason": "empty" })
    );
    assert_eq!(
        not_a_line.expect_err("a refusal")["data"],
        json!({ "field": "appliance", "reason": "not_one_line" })
    );
}

#[tokio::test]
async fn cpt_07_9_ac3_ac4_moves_the_third_step_first_and_answers_every_step_numbered_in_the_new_order()
 {
    let station = with_steps(&["Foncer.", "Cuire.", "Garnir."]).await;

    let moved = station.move_on_its_page(THIRD, 1).await;

    let order = json!({ "steps": [
        step(THIRD, "1", "Garnir.", json!({})),
        step(FIRST, "2", "Foncer.", json!({})),
        step(SECOND, "3", "Cuire.", json!({})),
    ] });
    assert_eq!(moved, Ok(order.clone()));
    assert_eq!(station.page().await["steps"], order["steps"]);
    assert_eq!(
        station
            .move_on_its_page(THIRD, 4)
            .await
            .expect_err("a refusal")["data"],
        json!({ "field": "position" })
    );
}

#[tokio::test]
async fn cpt_07_9_ac5_a_step_removed_leaves_the_page_and_the_totals_follow() {
    let station = with_steps(&["Abaisser.", "Laisser prendre."]).await;
    station
        .change_on_its_page(FIRST, json!({ "workingTime": "15" }))
        .await
        .expect("the step");
    station
        .change_on_its_page(SECOND, json!({ "restingTime": "120" }))
        .await
        .expect("the step");
    assert_eq!(
        station.page().await["stepTotals"],
        json!("15 min de travail, 2 h de repos")
    );

    let removed = station
        .call(remove_step_on_its_page_inner(
            &station.ports(),
            id_of(TART),
            id_of(FIRST),
        ))
        .await;

    // The step that was second is answered numbered 1, as the page then shows it.
    let kept = json!([step(
        SECOND,
        "1",
        "Laisser prendre.",
        json!({ "restingTime": time("120", "2 h") })
    )]);
    assert_eq!(removed, Ok(json!({ "steps": kept })));
    let page = station.page().await;
    assert_eq!(page["steps"], kept);
    assert_eq!(page["stepTotals"], json!("2 h de repos"));
}

#[tokio::test]
async fn cpt_07_9_ac5_the_local_mcp_server_still_removes_a_step_answering_nothing() {
    let station = with_steps(&["Abaisser.", "Laisser prendre."]).await;

    let removed = station
        .call(remove_step_inner(
            &station.ports(),
            id_of(TART),
            id_of(SECOND),
        ))
        .await;

    assert_eq!(removed, Ok(Value::Null));
    assert_eq!(
        station.page().await["steps"],
        json!([step(FIRST, "1", "Abaisser.", json!({}))])
    );
}

#[tokio::test]
async fn cpt_07_9_answers_unknown_recipe_and_unknown_step_to_the_writes_of_the_page() {
    let station = with_steps(&["Foncer."]).await;
    let unknown = "00000000-0000-4000-8000-0000000000bf";

    let changed = station
        .change_on_its_page(unknown, json!({ "text": "Cuire." }))
        .await;
    let moved = station.move_on_its_page(unknown, 1).await;
    let removed = station
        .call(remove_step_on_its_page_inner(
            &station.ports(),
            id_of(TART),
            id_of(unknown),
        ))
        .await;
    let added = station
        .call(add_step_on_its_page_inner(
            &station.ports(),
            id_of(unknown),
            arguments(json!({ "text": "Cuire." })),
        ))
        .await;

    assert_eq!(
        changed.expect_err("a refusal")["kind"],
        json!("unknown_step")
    );
    assert_eq!(moved.expect_err("a refusal")["kind"], json!("unknown_step"));
    assert_eq!(
        removed.expect_err("a refusal")["kind"],
        json!("unknown_step")
    );
    assert_eq!(
        added.expect_err("a refusal")["kind"],
        json!("unknown_recipe")
    );
}

#[test]
fn cpt_07_9_refuses_before_any_operation_a_time_sent_as_a_number_a_property_it_does_not_know_and_an_addition_with_a_time()
 {
    assert!(unreadable::<TypedStepChange>(json!({ "workingTime": 15 })));
    assert!(unreadable::<TypedStepChange>(
        json!({ "workingTime": null })
    ));
    assert!(unreadable::<TypedStepChange>(json!({ "position": "1" })));
    assert!(unreadable::<TypedStepAddition>(
        json!({ "text": "Cuire.", "workingTime": "15" })
    ));
    assert!(unreadable::<TypedStepAddition>(json!({})));
}

/// The costs of the steps of a recipe of the example data of M2, by its name, read on its page on
/// the set's today, as the wire carries them.
async fn costs_of_the_steps_of(
    station: &StationOfM2,
    recipe: &str,
    counted_parts: CountedParts,
) -> Value {
    let read = read_step_costs_inner(&station.ports(), id_of_example(recipe), counted_parts)
        .await
        .unwrap_or_else(|refusal| panic!("the costs of the steps: {refusal:?}"));
    serde_json::to_value(read).expect("the costs as JSON")
}

/// A text as the core writes it: a space that never breaks before `€`, `%` and the `kW` of a
/// power.
fn as_written(text: &str) -> String {
    written(text).replace(" kW ", "\u{A0}kW ")
}

/// The example data of M2 without a target hourly rate nor a price of the kWh.
fn the_example_of_m2_without_its_settings() -> StationOfM2 {
    let today = comptoir_example_data::example_data().today.to_string();
    let venue = InMemoryVenueSettings {
        work: InMemoryWorkSettings::default(),
        kwh_prices: InMemoryKwhPrices::default(),
        ..venue_of_the_set()
    };
    StationOfM2::of(the_example_set_with_its_steps().on(&today), venue, &today)
}

/// CPT-11.10 AC1: the tart of the example data read on its page: step 1 its labour, step 2 its
/// energy with the line of its computation, and the heading of the steps with the cost of the work
/// and of the oven; a step without a time answers neither.
#[tokio::test]
async fn cpt_11_10_ac1_the_tart_answers_the_labour_and_the_energy_of_its_steps_and_their_heading() {
    let station = the_example_of_m2();

    let read = costs_of_the_steps_of(
        &station,
        "Tartelette citron meringu\u{E9}e",
        CountedParts::ALL,
    )
    .await;

    let steps = &read["steps"];
    assert_eq!(steps.as_array().map(Vec::len), Some(6));
    assert_eq!(
        (steps[0]["number"].clone(), steps[0]["labour"].clone()),
        (
            json!("1"),
            json!({ "shown": as_written("Main d'oeuvre 5,00 €"), "isMissing": false })
        )
    );
    assert_eq!(steps[0]["energy"], Value::Null);
    assert_eq!(
        (
            steps[1]["labour"].clone(),
            steps[1]["energy"].clone(),
            steps[1]["energyLine"].clone(),
            steps[1]["unknownAppliance"].clone(),
        ),
        (
            Value::Null,
            json!({ "shown": as_written("\u{C9}nergie 0,38 €"), "isMissing": false }),
            json!(as_written(
                "\u{C9}nergie 0,38 € : 6 kW \u{D7} 25 min \u{D7} 60 % \u{D7} 0,25 € le kWh"
            )),
            Value::Null,
        )
    );
    assert_eq!(steps[5]["labour"], Value::Null);
    assert_eq!(steps[5]["energy"], Value::Null);
    assert_eq!(
        read["heading"],
        json!(as_written(
            "6, avec 40 min de travail \u{E0} 13,33 €, 25 min de Four ventil\u{E9} \u{E0} 0,38 € \
             et 2 h de repos"
        ))
    );
}

/// The tart read with its energy left out: its steps say no energy and no line of its
/// computation, the heading the time of the oven without its cost, and "Les temps" its energy
/// "hors du coût"; its labour stays.
#[tokio::test]
async fn rc_2_counted_parts_the_tart_with_its_energy_left_out_answers_its_steps_without_their_energy()
 {
    let station = the_example_of_m2();

    let read = costs_of_the_steps_of(
        &station,
        "Tartelette citron meringu\u{E9}e",
        CountedParts {
            labour: true,
            energy: false,
            workshop: true,
        },
    )
    .await;

    let steps = &read["steps"];
    assert_eq!(
        steps[0]["labour"],
        json!({ "shown": as_written("Main d'oeuvre 5,00 €"), "isMissing": false })
    );
    assert_eq!(
        (steps[1]["energy"].clone(), steps[1]["energyLine"].clone()),
        (Value::Null, Value::Null)
    );
    assert_eq!(
        read["heading"],
        json!(as_written(
            "6, avec 40 min de travail \u{E0} 13,33 €, 25 min de Four ventil\u{E9} et 2 h de repos"
        ))
    );
    let oven = read["times"]
        .as_array()
        .expect("the times")
        .iter()
        .find(|time| time["labelShown"] == "Four ventil\u{E9}")
        .expect("the oven");
    assert_eq!(oven["detailShown"], "hors du co\u{FB}t");
}

/// CPT-11.10 AC2: the entremets of the example data: step 3 answers its appliance unknown under
/// the name "Four à sole", and the heading the work at its cost and the time of an unknown
/// appliance.
#[tokio::test]
async fn cpt_11_10_ac2_the_entremets_answers_its_unknown_appliance_by_its_name() {
    let station = the_example_of_m2();

    let read =
        costs_of_the_steps_of(&station, "Entremets framboise pistache", CountedParts::ALL).await;

    let third = &read["steps"][2];
    assert_eq!(
        third["unknownAppliance"],
        json!({
            "name": "Four \u{E0} sole",
            "said": "\u{AB}\u{202F}Four \u{E0} sole\u{202F}\u{BB} n'est pas un appareil de \
                     l'\u{E9}tablissement : l'\u{E9}nergie de cette \u{E9}tape n'est pas \
                     compt\u{E9}e.",
            "createShown": "Cr\u{E9}er \u{AB}\u{202F}Four \u{E0} sole\u{202F}\u{BB}",
        })
    );
    assert_eq!(
        (third["energy"].clone(), third["energyLine"].clone()),
        (Value::Null, Value::Null)
    );
    assert_eq!(
        read["heading"],
        json!(as_written(
            "3, avec 30 min de travail \u{E0} 10,00 € et 35 min d'appareil inconnu"
        ))
    );
}

/// CPT-11.10 AC2: without a target hourly rate nor a price of the kWh, the labour and the energy
/// are answered missing and the heading writes the times alone; with labour left out, no labour is
/// answered, the energy still is.
#[tokio::test]
async fn cpt_11_10_ac2_a_setting_missing_answers_its_cost_missing_and_labour_left_out_answers_none()
{
    let without = the_example_of_m2_without_its_settings();
    let station = the_example_of_m2();
    let tart = "Tartelette citron meringu\u{E9}e";

    let missing = costs_of_the_steps_of(&without, tart, CountedParts::ALL).await;
    let left_out = costs_of_the_steps_of(
        &station,
        tart,
        CountedParts {
            labour: false,
            ..CountedParts::ALL
        },
    )
    .await;

    assert_eq!(
        missing["steps"][0]["labour"],
        json!({ "shown": "Main d'oeuvre : le taux horaire cible manque", "isMissing": true })
    );
    assert_eq!(
        (
            missing["steps"][1]["energy"].clone(),
            missing["steps"][1]["energyLine"].clone()
        ),
        (
            json!({ "shown": "\u{C9}nergie : le prix du kWh manque", "isMissing": true }),
            Value::Null
        )
    );
    assert_eq!(
        missing["heading"],
        json!("6, avec 40 min de travail, 25 min de Four ventil\u{E9} et 2 h de repos")
    );
    let labours: Vec<&Value> = left_out["steps"]
        .as_array()
        .expect("the steps")
        .iter()
        .map(|step| &step["labour"])
        .collect();
    assert!(labours.iter().all(|labour| labour.is_null()), "{labours:?}");
    assert_eq!(
        left_out["steps"][1]["energy"],
        json!({ "shown": as_written("\u{C9}nergie 0,38 €"), "isMissing": false })
    );
    assert_eq!(
        left_out["heading"],
        json!(as_written(
            "6, avec 40 min de travail, 25 min de Four ventil\u{E9} \u{E0} 0,38 € et 2 h de repos"
        ))
    );
}

/// A total of "Les temps" as the wire carries it.
fn time_of(label: &str, detail: &str, value: &str) -> Value {
    json!({ "labelShown": label, "detailShown": as_written(detail), "valueShown": value })
}

/// CPT-14.3 AC1, AC2: "Les temps" of the tart, the work at its cost for the batch, the oven at its
/// energy and the rest not counted; with labour left out, the work outside the cost; without the
/// settings, each says the one it misses; the entremets says its time of an unknown appliance.
#[tokio::test]
async fn cpt_14_3_ac1_ac2_the_times_of_the_tart_say_the_work_at_its_cost_the_oven_at_its_energy_and_the_rest_not_counted()
 {
    let station = the_example_of_m2();
    let without = the_example_of_m2_without_its_settings();
    let tart = "Tartelette citron meringu\u{E9}e";

    let included = costs_of_the_steps_of(&station, tart, CountedParts::ALL).await;
    let left_out = costs_of_the_steps_of(
        &station,
        tart,
        CountedParts {
            labour: false,
            ..CountedParts::ALL
        },
    )
    .await;
    let missing = costs_of_the_steps_of(&without, tart, CountedParts::ALL).await;
    let entremets =
        costs_of_the_steps_of(&station, "Entremets framboise pistache", CountedParts::ALL).await;

    assert_eq!(
        included["times"],
        json!([
            time_of("Travail", "13,33 € la fourn\u{E9}e", "40 min"),
            time_of("Four ventil\u{E9}", "0,38 € d'\u{E9}nergie", "25 min"),
            time_of("Repos", "non compt\u{E9}", "2 h"),
        ])
    );
    assert_eq!(
        left_out["times"][0],
        time_of("Travail", "hors du co\u{FB}t", "40 min")
    );
    assert_eq!(
        (missing["times"][0].clone(), missing["times"][1].clone()),
        (
            time_of("Travail", "le taux horaire cible manque", "40 min"),
            time_of("Four ventil\u{E9}", "le prix du kWh manque", "25 min"),
        )
    );
    assert_eq!(
        entremets["times"],
        json!([
            time_of("Travail", "10,00 € la fourn\u{E9}e", "30 min"),
            time_of("Appareil inconnu", "non compt\u{E9}", "35 min"),
        ])
    );
}
