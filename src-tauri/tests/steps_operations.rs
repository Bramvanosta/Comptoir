//! The operations of the steps of a recipe in memory (`add_step_inner`, `change_step_inner`,
//! `move_step_inner`, `remove_step_inner`, and the steps and their totals `read_recipe_inner`
//! answers), each case of the route tests of the TypeScript (removed in CPT-07.27) that is not
//! about HTTP, on the ports the route tests kept in memory. A refusal is the typed error the
//! command answers; what the types of the bindings refuse is unreadable arguments, refused before
//! any operation runs. A step is named by its identifier in any letter case, as the route read it.
//! Every write is by the person at the station.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod recipes_support;

use comptoir_journal::{ActorKind, ChangeAction};
use comptoir_lib::commands::{
    add_step_inner, change_step_inner, move_step_inner, remove_step_inner,
};
use comptoir_lib::contract::{StepAddition, StepChange, StepMove};
use recipes_support::{
    InMemory, TheseIds, Write, a_tart, arguments, id_of, invalid, refused, unreadable,
};
use serde_json::{Value, json};

const TART: &str = "00000000-0000-4000-8000-0000000000e1";
// The identifiers hold a letter, so that one written in another case is read in lower case.
const FIRST: &str = "00000000-0000-4000-8000-0000000000ba";
const SECOND: &str = "00000000-0000-4000-8000-0000000000bb";
const THIRD: &str = "00000000-0000-4000-8000-0000000000bc";
/// The identifier a fourth step would get.
const NEXT: &str = "00000000-0000-4000-8000-0000000000bd";
const UNKNOWN: &str = "00000000-0000-4000-8000-0000000000bf";
const OVEN: &str = "Four exemple";
const RULE_OF_A_TIME: &str = "is a whole number of minutes from 1 to 43200 (30 days), such as 25.";

/// Every time of a step left out, as a step answers it.
fn no_time() -> Value {
    json!({
        "workingTime": null,
        "appliance": null,
        "applianceId": null,
        "applianceTime": null,
        "restingTime": null,
    })
}

fn step(id: &str, text: &str, times: Value) -> Value {
    let mut step = json!({ "id": id, "text": text });
    let fields = step.as_object_mut().expect("an object");
    fields.extend(no_time().as_object().expect("an object").clone());
    fields.extend(times.as_object().expect("an object").clone());
    step
}

/// The identifier of a step as the bindings send it.
fn step_id(text: &str) -> uuid::Uuid {
    id_of(text)
}

impl InMemory {
    async fn add(&self, recipe: &str, body: Value) -> Result<Value, Value> {
        self.call(add_step_inner(
            &self.ports(),
            id_of(recipe),
            arguments(body),
        ))
        .await
    }

    async fn change(&self, recipe: &str, step: &str, body: Value) -> Result<Value, Value> {
        self.call(change_step_inner(
            &self.ports(),
            id_of(recipe),
            step_id(step),
            arguments(body),
        ))
        .await
    }

    async fn move_to(&self, recipe: &str, step: &str, position: i32) -> Result<Value, Value> {
        self.call(move_step_inner(
            &self.ports(),
            id_of(recipe),
            step_id(step),
            arguments(json!({ "position": position })),
        ))
        .await
    }

    async fn remove(&self, recipe: &str, step: &str) -> Result<Value, Value> {
        self.call(remove_step_inner(
            &self.ports(),
            id_of(recipe),
            step_id(step),
        ))
        .await
    }

    /// The identifiers of the steps of the tart, read again, in their order.
    async fn steps_read(&self) -> Vec<String> {
        self.read(TART).await["steps"]
            .as_array()
            .expect("the steps")
            .iter()
            .map(|step| step["id"].as_str().expect("an identifier").to_string())
            .collect()
    }
}

/// The example tart, which yields 8 "parts", and three steps, the second with every time: the
/// tart gets the identifier e1, the steps ba, bb and bc, a fourth bd.
async fn with_three_steps() -> InMemory {
    // An addition is given an identifier before it is judged: those after the fourth are drawn by
    // the additions a test refuses.
    let later: Vec<String> = (0xc0..0xd0)
        .map(|last| format!("00000000-0000-4000-8000-0000000000{last:x}"))
        .collect();
    let mut ids = vec![TART, FIRST, SECOND, THIRD, NEXT];
    ids.extend(later.iter().map(String::as_str));
    let station = InMemory::with_ids(Box::new(TheseIds::of(&ids)));
    assert_eq!(station.recipe(a_tart()).await, TART);
    for body in [
        json!({ "text": "Foncer les cercles." }),
        json!({ "text": "Cuire à blanc.", "workingTime": 15, "appliance": OVEN, "applianceTime": 25, "restingTime": 120 }),
        json!({ "text": "Garnir.", "workingTime": 10 }),
    ] {
        station.add(TART, body).await.expect("the step");
    }
    station
}

#[test]
fn refuses_before_any_operation_the_arguments_of_a_step_the_types_of_the_bindings_refuse() {
    let additions = [
        (
            "a property the route does not know",
            json!({ "text": "Cuire.", "position": 1 }),
        ),
        ("no text", json!({ "workingTime": 15 })),
        (
            "a working time that is not a whole number",
            json!({ "text": "Cuire.", "workingTime": 1.5 }),
        ),
        (
            "a resting time written as a text",
            json!({ "text": "Cuire.", "restingTime": "120" }),
        ),
        (
            "a time given as null, which only a change gives",
            json!({ "text": "Cuire.", "workingTime": null }),
        ),
    ];
    let moves = [
        (
            "a position that is not a whole number",
            json!({ "position": 1.5 }),
        ),
        ("a position missing", json!({})),
        (
            "a property the route does not know",
            json!({ "position": 1, "text": "Cuire." }),
        ),
    ];

    for (what, body) in additions {
        assert!(unreadable::<StepAddition>(body), "{what}");
    }
    assert!(
        unreadable::<StepChange>(json!({ "text": null })),
        "a text given as null"
    );
    for (what, body) in moves {
        assert!(unreadable::<StepMove>(body), "{what}");
    }
    for (what, text) in [
        ("an identifier that is none", "not-an-identifier"),
        ("an empty identifier", ""),
    ] {
        assert!(unreadable::<uuid::Uuid>(json!(text)), "{what}");
    }
}

#[tokio::test]
async fn refuses_the_addition_of_a_step_with_a_text_or_an_appliance_longer_than_the_route_read_with_the_field_that_is_wrong_and_keeps_nothing()
 {
    let station = with_three_steps().await;
    let entries = station.entry_count();
    let cases = [
        (
            json!({ "text": "a".repeat(2081) }),
            invalid(
                "text",
                "Too big: expected string to have <=2080 characters.",
            ),
        ),
        (
            json!({ "text": "Cuire.", "appliance": "a".repeat(201), "applianceTime": 25 }),
            invalid(
                "appliance",
                "Too big: expected string to have <=200 characters.",
            ),
        ),
    ];

    for (body, refusal) in cases {
        assert_eq!(station.add(TART, body).await, Err(refusal));
    }
    assert_eq!(
        station
            .add(TART, json!({ "text": "a".repeat(2080) }))
            .await
            .map(|_| ()),
        Err(invalid(
            "text",
            "The text of a step has more than 2000 characters."
        )),
        "the longest text read reaches the domain"
    );
    assert_eq!(station.steps_read().await, [FIRST, SECOND, THIRD]);
    assert_eq!(station.entry_count(), entries);
}

#[tokio::test]
async fn cpt_07_8_ac2_ac3_refuses_a_step_added_with_a_time_out_of_bounds_or_an_appliance_without_its_time_or_the_reverse_which_it_names()
 {
    let station = with_three_steps().await;
    let cases = [
        (
            json!({ "workingTime": 0 }),
            "workingTime",
            format!("The working time of a step {RULE_OF_A_TIME}"),
        ),
        (
            json!({ "restingTime": -5 }),
            "restingTime",
            format!("The resting time of a step {RULE_OF_A_TIME}"),
        ),
        (
            json!({ "appliance": OVEN, "applianceTime": 0 }),
            "applianceTime",
            format!("The time of the appliance of a step {RULE_OF_A_TIME}"),
        ),
        (
            json!({ "appliance": OVEN }),
            "applianceTime",
            "The time of the appliance of a step is missing: an appliance is given with its time, such as 25 minutes of an oven.".to_string(),
        ),
        (
            json!({ "applianceTime": 25 }),
            "appliance",
            "The appliance of a step is missing: a time of an appliance is given with the appliance, such as an oven.".to_string(),
        ),
    ];

    for (times, field, reason) in cases {
        let mut body = json!({ "text": "Cuire." });
        body.as_object_mut()
            .expect("an object")
            .extend(times.as_object().expect("an object").clone());

        assert_eq!(
            station.add(TART, body).await,
            Err(invalid(field, &reason)),
            "{field}"
        );
    }
    assert_eq!(station.steps_read().await, [FIRST, SECOND, THIRD]);
}

#[tokio::test]
async fn refuses_a_step_added_or_a_text_changed_made_of_a_zero_width_joiner_alone_naming_the_text()
{
    let station = with_three_steps().await;
    let empty = invalid(
        "text",
        "The text of a step is empty: expected 1 to 2000 characters.",
    );

    let added = station.add(TART, json!({ "text": "\u{200D}" })).await;
    let changed = station
        .change(TART, FIRST, json!({ "text": "\u{200D}" }))
        .await;

    assert_eq!([added, changed], [Err(empty.clone()), Err(empty)]);
    assert_eq!(station.steps_read().await, [FIRST, SECOND, THIRD]);
}

#[tokio::test]
async fn cpt_07_8_ac3_refuses_the_change_of_a_step_that_removes_its_appliance_alone_and_says_the_appliance_is_missing()
 {
    let station = with_three_steps().await;

    let changed = station
        .change(TART, SECOND, json!({ "appliance": null }))
        .await;

    assert_eq!(
        changed,
        Err(invalid(
            "appliance",
            "The appliance of a step is missing: a time of an appliance is given with the appliance, such as an oven."
        ))
    );
}

#[tokio::test]
async fn refuses_a_position_of_zero_as_the_route_did_before_the_step_is_judged_and_a_position_after_the_last_naming_the_number_of_steps()
 {
    let station = with_three_steps().await;
    let entries = station.entry_count();
    let too_small = invalid("position", "Too small: expected number to be >=1.");

    let of_zero = station.move_to(TART, THIRD, 0).await;
    let of_zero_for_no_step = station.move_to(TART, UNKNOWN, 0).await;
    let after_the_last = station.move_to(TART, THIRD, 4).await;

    assert_eq!(of_zero, Err(too_small.clone()));
    assert_eq!(of_zero_for_no_step, Err(too_small));
    assert_eq!(
        after_the_last,
        Err(invalid(
            "position",
            "The position of a step is a whole number from 1 to 3, the number of steps of the recipe."
        ))
    );
    assert_eq!(station.steps_read().await, [FIRST, SECOND, THIRD]);
    assert_eq!(station.entry_count(), entries);
}

#[tokio::test]
async fn cpt_07_8_ac1_adds_a_step_with_a_text_and_no_time_answers_it_reads_it_last_with_every_time_null_and_journals_it_by_the_person_at_the_station()
 {
    let station = InMemory::with_ids(Box::new(TheseIds::of(&[TART, FIRST])));
    station.recipe(a_tart()).await;

    let added = station
        .add(TART, json!({ "text": "Zester le citron." }))
        .await;

    let zested = step(FIRST, "Zester le citron.", json!({}));
    assert_eq!(added, Ok(zested.clone()));
    let read = station.read(TART).await;
    assert_eq!(read["steps"], json!([zested]));
    assert_eq!(
        read["stepTotals"],
        json!({ "workingTime": 0, "applianceTimes": [], "restingTime": 0 })
    );
    let Write {
        actor,
        object_kind,
        object_id,
        action,
        ..
    } = station.writes().pop().expect("an entry");
    assert_eq!(
        (actor, object_kind.as_str(), object_id.as_str(), action),
        (
            ActorKind::Person,
            "recipe-step",
            FIRST,
            ChangeAction::Created
        )
    );
}

#[tokio::test]
async fn cpt_07_8_ac5_reads_a_recipe_with_its_steps_in_their_order_and_their_totals_in_minutes() {
    let station = with_three_steps().await;

    let read = station.read(TART).await;

    assert_eq!(
        read["steps"],
        json!([
            step(FIRST, "Foncer les cercles.", json!({})),
            step(
                SECOND,
                "Cuire à blanc.",
                json!({ "workingTime": 15, "appliance": OVEN, "applianceTime": 25, "restingTime": 120 })
            ),
            step(THIRD, "Garnir.", json!({ "workingTime": 10 })),
        ])
    );
    assert_eq!(
        read["stepTotals"],
        json!({
            "workingTime": 25,
            "applianceTimes": [{ "appliance": OVEN, "time": 25 }],
            "restingTime": 120,
        })
    );
}

#[tokio::test]
async fn totals_the_times_of_each_appliance_under_the_name_the_first_step_that_uses_it_writes_whatever_the_case_of_its_letters_in_the_order_the_appliances_are_met()
 {
    let station = with_three_steps().await;
    let steps = [
        json!({ "text": "Refroidir.", "appliance": "Cellule exemple", "applianceTime": 30 }),
        json!({ "text": "Recuire.", "workingTime": 5, "appliance": "FOUR EXEMPLE", "applianceTime": 10, "restingTime": 15 }),
        json!({ "text": "Glacer.", "appliance": "cellule exemple", "applianceTime": 40 }),
    ];
    for body in steps {
        station.add(TART, body).await.expect("the step");
    }

    let read = station.read(TART).await;

    assert_eq!(
        read["stepTotals"],
        json!({
            "workingTime": 30,
            "applianceTimes": [
                { "appliance": OVEN, "time": 35 },
                { "appliance": "Cellule exemple", "time": 70 },
            ],
            "restingTime": 135,
        })
    );
}

#[tokio::test]
async fn changes_the_resting_time_alone_of_a_step_removes_its_appliance_with_its_time_and_answers_the_step()
 {
    let station = with_three_steps().await;

    let changed = station
        .change(
            TART,
            SECOND,
            json!({ "restingTime": 90, "appliance": null, "applianceTime": null }),
        )
        .await;

    let expected = step(
        SECOND,
        "Cuire à blanc.",
        json!({ "workingTime": 15, "restingTime": 90 }),
    );
    assert_eq!(changed, Ok(expected.clone()));
    assert_eq!(station.read(TART).await["steps"][1], expected);
}

#[tokio::test]
async fn cpt_07_8_ac4_moves_the_third_step_first_answers_every_step_in_the_new_order_reads_them_so_and_journals_the_order_before_and_after_by_the_person_at_the_station()
 {
    let station = with_three_steps().await;
    let entries = station.entry_count();

    let moved = station.move_to(TART, THIRD, 1).await;

    let read = station.read(TART).await;
    assert_eq!(moved, Ok(json!({ "steps": read["steps"] })));
    assert_eq!(station.steps_read().await, [THIRD, FIRST, SECOND]);
    assert_eq!(
        station.writes()[entries..],
        [Write {
            actor: ActorKind::Person,
            object_kind: "recipe".to_string(),
            object_id: TART.to_string(),
            action: ChangeAction::Changed,
            fields: vec![json!({
                "name": "stepOrder",
                "before": [FIRST, SECOND, THIRD],
                "after": [THIRD, FIRST, SECOND],
            })],
        }]
    );
}

#[tokio::test]
async fn removes_the_first_step_which_leaves_the_others_in_their_order() {
    let station = with_three_steps().await;

    let removed = station.remove(TART, FIRST).await;

    assert_eq!(removed, Ok(Value::Null));
    assert_eq!(station.steps_read().await, [SECOND, THIRD]);
}

#[tokio::test]
async fn answers_the_code_unknown_step_to_a_change_a_move_and_a_removal_of_a_step_the_recipe_does_not_have()
 {
    let station = with_three_steps().await;
    let entries = station.entry_count();
    let unknown = refused(
        "unknown_step",
        &format!("The recipe has no step with the identifier {UNKNOWN}."),
    );

    let answers = [
        station
            .change(TART, UNKNOWN, json!({ "text": "Cuire." }))
            .await,
        station.move_to(TART, UNKNOWN, 1).await,
        station.remove(TART, UNKNOWN).await,
    ];

    assert_eq!(
        answers,
        [Err(unknown.clone()), Err(unknown.clone()), Err(unknown)]
    );
    assert_eq!(station.entry_count(), entries);
}

#[tokio::test]
async fn answers_the_addition_of_a_step_to_a_recipe_no_one_has_with_the_code_unknown_recipe() {
    let station = with_three_steps().await;

    let added = station.add(UNKNOWN, json!({ "text": "Cuire." })).await;

    assert_eq!(
        added,
        Err(refused(
            "unknown_recipe",
            &format!("No recipe has the identifier {UNKNOWN}.")
        ))
    );
}

#[tokio::test]
async fn reads_in_lower_case_the_identifier_of_a_step_written_in_upper_case_as_the_route_read_it_and_changes_that_step()
 {
    let station = with_three_steps().await;

    let changed = station
        .change(TART, &SECOND.to_uppercase(), json!({ "restingTime": 90 }))
        .await;

    let expected = step(
        SECOND,
        "Cuire à blanc.",
        json!({ "workingTime": 15, "appliance": OVEN, "applianceTime": 25, "restingTime": 90 }),
    );
    assert_eq!(changed, Ok(expected.clone()));
    assert_eq!(station.read(TART).await["steps"][1], expected);
    assert_eq!(
        station.writes().pop().map(|write| write.object_id),
        Some(SECOND.to_string())
    );
}

/// The appliance of the venue "Four ventilé" (CPT-11.9), as the port of the appliances answers it.
const FOUR_VENTILE: &str = "00000000-0000-4000-8000-000000000f01";

/// The example tart and its three steps, the appliances of the venue holding "Four ventilé".
async fn with_four_ventile() -> InMemory {
    let station = with_three_steps()
        .await
        .holding_appliance(comptoir_recipes::Appliance {
            id: id_of(FOUR_VENTILE).into(),
            name: comptoir_kernel::Name::parse("Four ventil\u{E9}", "an appliance")
                .expect("a name"),
        });
    assert_eq!(station.steps_read().await, [FIRST, SECOND, THIRD]);
    station
}

/// A step that uses "Four ventilé" for 25 minutes, as a step answers it.
fn using_four_ventile(id: &str, text: &str) -> Value {
    step(
        id,
        text,
        json!({
            "appliance": "Four ventil\u{E9}",
            "applianceId": FOUR_VENTILE,
            "applianceTime": 25,
        }),
    )
}

#[tokio::test]
async fn cpt_11_9_ac3_a_step_given_an_appliance_by_its_identifier_or_by_its_name_uses_it_and_the_answer_names_it()
 {
    let station = with_four_ventile().await;

    let by_its_identifier = station
        .add(
            TART,
            json!({ "text": "Cuire.", "applianceId": FOUR_VENTILE, "applianceTime": 25 }),
        )
        .await;
    let by_its_name = station
        .change(
            TART,
            FIRST,
            json!({ "appliance": "FOUR VENTILE", "applianceTime": 25 }),
        )
        .await;
    let by_its_identifier_changed = station
        .change(TART, SECOND, json!({ "applianceId": FOUR_VENTILE }))
        .await;
    let another_name = station
        .change(
            TART,
            THIRD,
            json!({ "appliance": "Four \u{E0} sole", "applianceTime": 35 }),
        )
        .await;

    assert_eq!(by_its_identifier, Ok(using_four_ventile(NEXT, "Cuire.")));
    assert_eq!(
        by_its_name,
        Ok(using_four_ventile(FIRST, "Foncer les cercles."))
    );
    let second = by_its_identifier_changed.expect("the second step changed");
    assert_eq!(
        (&second["appliance"], &second["applianceId"]),
        (&json!("Four ventil\u{E9}"), &json!(FOUR_VENTILE))
    );
    let third = another_name.expect("the third step changed");
    assert_eq!(
        (&third["appliance"], &third["applianceId"]),
        (&json!("Four \u{E0} sole"), &Value::Null),
        "a name that matches no appliance stays a name without an appliance"
    );
    let read = station.read(TART).await;
    assert_eq!(
        read["stepTotals"]["applianceTimes"],
        json!([
            { "appliance": "Four ventil\u{E9}", "time": 75 },
            { "appliance": "Four \u{E0} sole", "time": 35 },
        ])
    );
}

#[tokio::test]
async fn cpt_11_9_ac3_an_identifier_no_appliance_has_is_refused_as_unknown_appliance_on_its_field_and_writes_nothing()
 {
    let station = with_four_ventile().await;
    let entries = station.entry_count();
    let unknown = json!({
        "kind": "unknown_appliance",
        "message": format!("No appliance of the venue has the identifier {UNKNOWN}."),
        "data": { "field": "applianceId" },
    });

    let added = station
        .add(
            TART,
            json!({ "text": "Cuire.", "applianceId": UNKNOWN, "applianceTime": 25 }),
        )
        .await;
    let changed = station
        .change(TART, SECOND, json!({ "applianceId": UNKNOWN }))
        .await;
    let both = station
        .add(
            TART,
            json!({
                "text": "Cuire.",
                "appliance": "Four ventil\u{E9}",
                "applianceId": FOUR_VENTILE,
                "applianceTime": 25,
            }),
        )
        .await;

    assert_eq!([added, changed], [Err(unknown.clone()), Err(unknown)]);
    assert_eq!(
        both,
        Err(invalid(
            "appliance",
            "The appliance of a step is an appliance of the venue or a name, never both."
        ))
    );
    assert_eq!(station.steps_read().await, [FIRST, SECOND, THIRD]);
    assert_eq!(station.entry_count(), entries);
    assert_eq!(
        station.read(TART).await["steps"][1]["appliance"],
        json!(OVEN),
        "the step keeps its name"
    );
}
