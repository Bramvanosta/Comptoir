//! The cases of the TypeScript's steps and their totals (removed in CPT-07.27), each kept.

use comptoir_kernel::Refusal;
use comptoir_recipes::testing::{StepBuilder, a_step};
use comptoir_recipes::{
    ApplianceField, Step, StepChange, StepContent, StepDescription, StepField, StepOutcome,
    StepTotals, TimeField, step_totals_of,
};
use uuid::Uuid;

const OVEN: &str = "Four exemple";

/// The description of the example step at the first position, saying a text.
fn saying(text: &str) -> StepDescription {
    StepDescription {
        id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00b1).into(),
        content: StepContent {
            text: text.to_string(),
            working_time: None,
            appliance: None,
            appliance_id: None,
            appliance_time: None,
            resting_time: None,
        },
        position: 1,
    }
}

/// The description of a step that cooks in an appliance for a time.
fn cooking_in(appliance: &str, appliance_time: Option<i64>) -> StepDescription {
    let mut description = saying("Cuire.");
    description.content.appliance = Some(appliance.to_string());
    description.content.appliance_time = appliance_time;
    description
}

/// What a person wrote of a step defined from a description, or its refusal.
fn written_of(description: &StepDescription) -> Result<StepContent, Refusal<StepOutcome>> {
    Step::define(description).map(|step| step.content())
}

fn refused(outcome: StepOutcome, message: &str) -> Result<StepContent, Refusal<StepOutcome>> {
    Err(Refusal {
        outcome,
        message: message.to_string(),
    })
}

// A step.

#[test]
fn a_step_is_defined_with_a_text_alone_and_has_no_time() {
    assert_eq!(
        written_of(&saying("Abaisser la pâte.")),
        Ok(saying("Abaisser la pâte.").content)
    );
}

#[test]
fn a_step_keeps_a_text_of_several_lines_trimmed_each_line_break_written_as_one_line_feed() {
    let text = "  Abaisser la pâte.\r\nLa piquer.\rLa laisser reposer.\n ";

    assert_eq!(
        written_of(&saying(text)).map(|written| written.text),
        Ok("Abaisser la pâte.\nLa piquer.\nLa laisser reposer.".to_string())
    );
}

#[test]
fn a_step_has_a_text_of_1_to_2000_characters_counted_once_trimmed() {
    assert_eq!(
        written_of(&saying(&format!(" {} ", "a".repeat(2000)))).map(|written| written.text),
        Ok("a".repeat(2000))
    );
    assert_eq!(
        written_of(&saying(&"a".repeat(2001))),
        refused(
            StepOutcome::InvalidText,
            "the text of a step has more than 2000 characters"
        )
    );
    assert_eq!(
        written_of(&saying(" \n ")),
        refused(
            StepOutcome::InvalidText,
            "the text of a step is empty: expected 1 to 2000 characters"
        )
    );
}

#[test]
fn a_step_is_refused_with_a_text_of_zero_width_joiners_spaces_and_line_breaks_alone_which_shows_nothing()
 {
    assert_eq!(
        written_of(&saying("\u{200D} \n\u{200D}")),
        refused(
            StepOutcome::InvalidText,
            "the text of a step is empty: expected 1 to 2000 characters"
        )
    );
    assert_eq!(
        written_of(&saying("\u{200D}\u{A0}\u{200D}")),
        refused(
            StepOutcome::InvalidText,
            "the text of a step is empty: expected 1 to 2000 characters"
        ),
        "joiners around a no-break space"
    );
}

#[test]
fn a_step_is_refused_with_a_text_that_holds_a_tab_which_the_message_does_not_repeat() {
    assert_eq!(
        written_of(&saying("Abaisser\tla pâte.")),
        refused(
            StepOutcome::InvalidText,
            "the text of a step holds a control or format character other than a line break, such as a tab"
        )
    );
}

#[test]
fn a_step_keeps_the_name_of_its_appliance_on_one_line_and_takes_an_empty_one_for_none() {
    let written = written_of(&cooking_in("  Four   exemple ", Some(25))).expect("a step");
    assert_eq!(
        (written.appliance.as_deref(), written.appliance_time),
        (Some(OVEN), Some(25))
    );
    let written = written_of(&cooking_in(" ", None)).expect("a step");
    assert_eq!((written.appliance, written.appliance_time), (None, None));
}

#[test]
fn a_step_is_refused_with_the_name_of_an_appliance_of_121_characters_or_on_two_lines() {
    for (what, appliance, said) in [
        (
            "of 121 characters",
            "a".repeat(121),
            "has more than 120 characters",
        ),
        (
            "on two lines",
            "Four\nexemple".to_string(),
            "holds a control or format character, such as a tab or a line break",
        ),
    ] {
        let refusal = Step::define(&cooking_in(&appliance, Some(25))).expect_err("a refusal");
        assert_eq!(
            (refusal.outcome, refusal.outcome.field(), refusal.message),
            (
                StepOutcome::InvalidAppliance,
                StepField::Appliance,
                format!("the appliance of a step {said}")
            ),
            "{what}"
        );
    }
}

#[test]
fn a_step_names_the_first_field_that_is_wrong_the_text_the_working_time_the_appliance_its_time_then_the_resting_time()
 {
    let mut description = saying("");
    description.content = StepContent {
        text: String::new(),
        working_time: Some(0),
        appliance: Some("a".repeat(121)),
        appliance_id: None,
        appliance_time: Some(0),
        resting_time: Some(0),
    };
    let rights: [fn(&mut StepContent); 5] = [
        |content| content.text = "Cuire.".to_string(),
        |content| content.working_time = Some(10),
        |content| content.appliance = Some(OVEN.to_string()),
        |content| content.appliance_time = Some(25),
        |content| content.resting_time = Some(120),
    ];
    let mut fields_named = Vec::new();
    for right in rights {
        fields_named.push(
            Step::define(&description)
                .err()
                .map(|refusal| refusal.outcome.field()),
        );
        right(&mut description.content);
    }
    fields_named.push(
        Step::define(&description)
            .err()
            .map(|refusal| refusal.outcome.field()),
    );

    assert_eq!(
        fields_named,
        vec![
            Some(StepField::Text),
            Some(StepField::WorkingTime),
            Some(StepField::Appliance),
            Some(StepField::ApplianceTime),
            Some(StepField::RestingTime),
            None,
        ]
    );
}

// A step changed.

fn every_time() -> StepBuilder {
    a_step()
        .saying("Cuire.")
        .working(15)
        .using(OVEN, 25)
        .resting(120)
        .at(3)
}

#[test]
fn a_step_changed_takes_one_field_alone_keeps_every_other_field_and_its_position_and_says_which_differs()
 {
    let written = every_time().build().content();
    for (what, change, field, expected) in [
        (
            "its text",
            StepChange {
                text: Some("Cuire à blanc.".to_string()),
                ..StepChange::default()
            },
            StepField::Text,
            StepContent {
                text: "Cuire à blanc.".to_string(),
                ..written.clone()
            },
        ),
        (
            "its working time",
            StepChange {
                working_time: Some(Some(20)),
                ..StepChange::default()
            },
            StepField::WorkingTime,
            StepContent {
                working_time: Some(20),
                ..written.clone()
            },
        ),
        (
            "its appliance",
            StepChange {
                appliance: Some(Some("Four à sole".to_string())),
                ..StepChange::default()
            },
            StepField::Appliance,
            StepContent {
                appliance: Some("Four à sole".to_string()),
                ..written.clone()
            },
        ),
        (
            "the time of its appliance",
            StepChange {
                appliance_time: Some(Some(30)),
                ..StepChange::default()
            },
            StepField::ApplianceTime,
            StepContent {
                appliance_time: Some(30),
                ..written.clone()
            },
        ),
        (
            "its resting time",
            StepChange {
                resting_time: Some(Some(90)),
                ..StepChange::default()
            },
            StepField::RestingTime,
            StepContent {
                resting_time: Some(90),
                ..written.clone()
            },
        ),
        (
            "its working time removed",
            StepChange {
                working_time: Some(None),
                ..StepChange::default()
            },
            StepField::WorkingTime,
            StepContent {
                working_time: None,
                ..written.clone()
            },
        ),
    ] {
        let changing = every_time().build().changed_by(&change).expect("a change");

        assert_eq!(
            (
                changing.changed_fields,
                changing.step.content(),
                changing.step.position()
            ),
            (vec![field], expected, 3),
            "{what}"
        );
    }
}

#[test]
fn a_step_changed_removes_its_appliance_with_its_time_given_both_as_none() {
    let changing = every_time()
        .build()
        .changed_by(&StepChange {
            appliance: Some(None),
            appliance_id: None,
            appliance_time: Some(None),
            ..StepChange::default()
        })
        .expect("a change");

    assert_eq!(
        (changing.changed_fields, changing.step.appliance()),
        (vec![StepField::Appliance, StepField::ApplianceTime], None)
    );
}

#[test]
fn a_step_changed_is_itself_no_field_changed_when_every_field_given_has_the_value_it_had() {
    let step = every_time().build();

    let changing = step
        .changed_by(&StepChange {
            text: Some(" Cuire.\n".to_string()),
            working_time: Some(Some(15)),
            appliance: Some(Some(OVEN.to_string())),
            ..StepChange::default()
        })
        .expect("a change");

    assert_eq!((changing.changed_fields, changing.step), (vec![], step));
}

#[test]
fn a_step_changed_says_that_its_appliance_differs_when_only_the_letter_case_of_its_name_does() {
    let changing = every_time()
        .build()
        .changed_by(&StepChange {
            appliance: Some(Some("four EXEMPLE".to_string())),
            ..StepChange::default()
        })
        .expect("a change");

    assert_eq!(
        (changing.changed_fields, changing.step.content().appliance),
        (vec![StepField::Appliance], Some("four EXEMPLE".to_string()))
    );
    assert_ne!(
        changing.step,
        every_time().build(),
        "a step whose appliance is named in other letters is another"
    );
}

// The totals of the steps of a recipe.

/// The totals as a person reads them: each time in minutes, each appliance by its name.
fn minutes_of(totals: &StepTotals) -> (u64, Vec<(String, u64)>, u64) {
    (
        totals.working_time.minutes(),
        totals
            .appliance_times
            .iter()
            .map(|total| (total.appliance.value().to_string(), total.time.minutes()))
            .collect(),
        totals.resting_time.minutes(),
    )
}

fn step(position: u8) -> StepBuilder {
    a_step()
        .with_id(
            Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00b0 + u128::from(position))
                .into(),
        )
        .at(i64::from(position))
}

#[test]
fn cpt_07_8_ac5_the_totals_are_40_minutes_of_work_25_minutes_of_the_oven_and_2_hours_of_rest_for_steps_of_15_10_and_15_minutes_of_work_25_minutes_of_an_oven_and_2_hours_of_rest()
 {
    let steps: Vec<Step> = [
        step(1).working(15),
        step(2).using(OVEN, 25),
        step(3).working(10),
        step(4).resting(120),
        step(5).working(15),
    ]
    .into_iter()
    .map(StepBuilder::build)
    .collect();

    assert_eq!(
        minutes_of(&step_totals_of(&steps, &[])),
        (40, vec![(OVEN.to_string(), 25)], 120)
    );
}

#[test]
fn the_totals_group_the_times_of_one_appliance_whatever_the_case_of_its_letters_under_its_name_as_the_first_step_writes_it_each_appliance_in_the_order_it_is_first_met()
 {
    let steps: Vec<Step> = [
        step(1).using("Batteur exemple", 5),
        step(2).using("four EXEMPLE", 25),
        step(3).using("Batteur Exemple", 3),
        step(4).working(5).using(OVEN, 10).resting(30),
    ]
    .into_iter()
    .map(StepBuilder::build)
    .collect();

    assert_eq!(
        minutes_of(&step_totals_of(&steps, &[])),
        (
            5,
            vec![
                ("Batteur exemple".to_string(), 8),
                ("four EXEMPLE".to_string(), 35)
            ],
            30
        )
    );
}

#[test]
fn the_totals_are_zero_without_an_appliance_for_a_recipe_without_a_step_and_for_steps_without_a_time()
 {
    let zero = (0, vec![], 0);

    assert_eq!(minutes_of(&step_totals_of(&[], &[])), zero);
    assert_eq!(
        minutes_of(&step_totals_of(&[step(1).build(), step(2).build()], &[])),
        zero
    );
}

// The refusals that cover several fields carry the field they name: a time, and the half of an
// appliance that is missing.

#[test]
fn a_step_names_the_time_it_refuses_and_the_half_of_an_appliance_that_is_missing() {
    assert_eq!(
        Step::define(&cooking_in(OVEN, None)).map_err(|refusal| refusal.outcome),
        Err(StepOutcome::IncompleteAppliance {
            field: ApplianceField::ApplianceTime
        })
    );
    let mut timed = saying("Cuire.");
    timed.content.appliance_time = Some(25);
    timed.content.resting_time = Some(0);
    assert_eq!(
        Step::define(&timed).map_err(|refusal| refusal.outcome),
        Err(StepOutcome::IncompleteAppliance {
            field: ApplianceField::Appliance
        })
    );
    timed.content.appliance = Some(OVEN.to_string());
    let refusal = Step::define(&timed).expect_err("a refusal");
    assert_eq!(
        (refusal.outcome, refusal.message),
        (
            StepOutcome::InvalidTime {
                field: TimeField::RestingTime
            },
            "the resting time of a step is a whole number of minutes from 1 to 43200 (30 days), such as 25"
                .to_string()
        )
    );
}
