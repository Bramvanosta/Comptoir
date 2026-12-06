//! The operations of the fixed charges (CPT-12.8): list them with their total and the hourly cost
//! of the workshop, create, rename and delete a charge, add, correct and remove an amount, and
//! check an amount being typed, on the venue in memory, their answers compared as JSON. Today is 1
//! December 2026 at an example venue in Paris, with the settings of the mockup of Établissement.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use comptoir_lib::commands::{
    add_fixed_charge_amount_inner, check_fixed_charge_amount_inner,
    correct_fixed_charge_amount_inner, create_fixed_charge_inner, delete_fixed_charge_inner,
    list_fixed_charges_inner, remove_fixed_charge_amount_inner, rename_fixed_charge_inner,
};
use comptoir_lib::contract::{
    ErrorDto, FixedChargeCreation, ShownFixedCharge, ShownFixedCharges, TypedChargeAmount,
};
use serde_json::{Value, json};
use support::{
    EURO, FIRST_OF_DECEMBER, NARROW, VenueInMemory, arguments, charge_lines, id_of, json_of,
    the_charge_lines_of_the_mockup, the_settings_of_the_mockup,
    the_workshop_hourly_cost_of_the_mockup, unreadable,
};
use uuid::Uuid;

fn as_json<T: serde::Serialize>(answer: Result<T, ErrorDto>) -> Result<Value, Value> {
    answer.map(json_of).map_err(json_of)
}

async fn the_venue_of_the_mockup() -> VenueInMemory {
    let venue = VenueInMemory::at(FIRST_OF_DECEMBER);
    the_settings_of_the_mockup(&venue.ports()).await;
    venue
}

fn charge<'a>(charges: &'a ShownFixedCharges, name: &str) -> &'a ShownFixedCharge {
    charges
        .charges
        .iter()
        .find(|charge| charge.name == name)
        .unwrap_or_else(|| panic!("the charge {name}"))
}

fn id(charge: &ShownFixedCharge) -> Uuid {
    id_of(&charge.id)
}

/// The machines' maintenance as the mockup types it: 420,00 € a year from 1 December 2026.
fn the_maintenance() -> FixedChargeCreation {
    arguments(json!({
        "name": "Entretien des machines",
        "amount": "420,00 \u{20AC}",
        "period": "year",
        "date": "1er d\u{E9}c. 2026",
    }))
}

/// AC1: the seven charges of the mockup read on 1 December 2026 make 1 035 € a month, each line
/// saying what the mockup writes, and the hourly cost of the workshop "9,00 €".
#[tokio::test]
async fn ac1_the_seven_charges_of_the_mockup_read_on_1_december_make_1035_euros_a_month_each_line_as_the_mockup_writes_it()
 {
    let venue = the_venue_of_the_mockup().await;

    let read = list_fixed_charges_inner(&venue.ports())
        .await
        .expect("the charges");

    assert_eq!(read.day, "2026-12-01");
    assert_eq!(read.total_per_month, format!("1{NARROW}035{EURO}"));
    assert_eq!(read.total_said, format!("1{NARROW}035{EURO} par mois"));
    assert_eq!(charge_lines(&read), the_charge_lines_of_the_mockup());
    assert_eq!(
        json_of(&read.workshop_hourly_cost),
        the_workshop_hourly_cost_of_the_mockup()
    );
    let bank = json_of(&charge(&read, "Banque et terminal").amounts);
    assert_eq!(
        bank,
        json!([
            {
                "id": bank[0]["id"],
                "date": "2026-11-01",
                "day": "1er nov. 2026",
                "amount": format!("100,00{EURO}"),
                "value": "100,00",
                "period": "month",
                "label": format!("100,00{EURO} par mois"),
                "perMonth": format!("100,00{EURO}"),
                "held": "depuis le 1er nov. 2026",
                "standing": "current",
            },
            {
                "id": bank[1]["id"],
                "date": "2026-09-01",
                "day": "1er sept. 2026",
                "amount": format!("90,00{EURO}"),
                "value": "90,00",
                "period": "month",
                "label": format!("90,00{EURO} par mois"),
                "perMonth": format!("90,00{EURO}"),
                "held": "du 1er sept. au 31 oct.",
                "standing": "past",
            },
        ])
    );
}

/// AC2: a charge sent as typed ("Entretien des machines", "420,00 €", "par an", "1er déc. 2026")
/// is written, and its answer holds what the screen shows next: the charge at 35,00 € a month,
/// the total and the hourly cost of the workshop raised; the check of that amount answers "35,00 €
/// par mois" and writes nothing.
#[tokio::test]
async fn ac2_a_charge_sent_as_typed_answers_what_the_screen_shows_next_and_its_check_writes_nothing()
 {
    let venue = the_venue_of_the_mockup().await;
    let written = venue.entries().len();
    let typed: TypedChargeAmount =
        arguments(json!({ "amount": "420,00 \u{20AC}", "period": "year" }));

    let checked = as_json(check_fixed_charge_amount_inner(typed));
    let after_the_check = venue.entries().len();
    let created = create_fixed_charge_inner(&venue.ports(), the_maintenance())
        .await
        .expect("the charge created");

    assert_eq!(
        checked,
        Ok(json!({
            "perMonth": format!("35,00{EURO}"),
            "said": format!("35,00{EURO} par mois"),
        }))
    );
    assert_eq!(after_the_check, written);
    let maintenance = charge(&created, "Entretien des machines");
    assert_eq!(maintenance.per_month, format!("35,00{EURO}"));
    assert_eq!(maintenance.said, format!("420,00{EURO} par an"));
    assert_eq!(maintenance.amounts[0].label, format!("420,00{EURO} par an"));
    assert_eq!(maintenance.amounts[0].held, "depuis le 1er d\u{E9}c. 2026");
    assert_eq!(created.total_said, format!("1{NARROW}070{EURO} par mois"));
    assert_eq!(
        created.workshop_hourly_cost.per_hour,
        Some(format!("9,30{EURO}"))
    );
    assert_eq!(
        created.workshop_hourly_cost.explanation,
        Some(format!(
            "1{NARROW}070{EURO} de charges fixes par mois \u{F7} 115 h de production"
        ))
    );
    // The charge and its first amount.
    assert_eq!(venue.entries().len(), written + 2);
}

/// AC2: a charge renamed, an amount added, corrected and removed, and a charge deleted each answer
/// the charges as the screen shows them next.
#[tokio::test]
async fn ac2_a_rename_an_amount_added_corrected_and_removed_and_a_deletion_each_answer_the_charges_shown_next()
 {
    let venue = the_venue_of_the_mockup().await;
    let created = create_fixed_charge_inner(&venue.ports(), the_maintenance())
        .await
        .expect("the charge created");
    let maintenance = id(charge(&created, "Entretien des machines"));

    let renamed = rename_fixed_charge_inner(
        &venue.ports(),
        maintenance,
        arguments(json!({ "name": "Entretien du four" })),
    )
    .await
    .expect("the charge renamed");
    let added = add_fixed_charge_amount_inner(
        &venue.ports(),
        maintenance,
        arguments(json!({ "amount": "40", "period": "month", "date": "1er janv. 2027" })),
    )
    .await
    .expect("the amount added");
    let waiting = id_of(&charge(&added, "Entretien du four").amounts[0].id);
    let corrected = correct_fixed_charge_amount_inner(
        &venue.ports(),
        maintenance,
        waiting,
        arguments(json!({ "amount": "480", "period": "year" })),
    )
    .await
    .expect("the amount corrected");
    let removed = remove_fixed_charge_amount_inner(&venue.ports(), maintenance, waiting)
        .await
        .expect("the amount removed");
    let deleted = delete_fixed_charge_inner(&venue.ports(), maintenance)
        .await
        .expect("the charge deleted");

    assert_eq!(
        charge(&renamed, "Entretien du four").said,
        format!("420,00{EURO} par an")
    );
    let oven = charge(&added, "Entretien du four");
    assert_eq!(oven.amounts[0].held, "\u{E0} partir du 1er janv. 2027");
    assert_eq!(oven.amounts[1].held, "du 1er d\u{E9}c. au 31 d\u{E9}c.");
    assert_eq!(oven.per_month, format!("35,00{EURO}"));
    let oven = charge(&corrected, "Entretien du four");
    assert_eq!(oven.amounts[0].per_month, format!("40,00{EURO}"));
    assert_eq!(oven.amounts[0].amount, format!("480,00{EURO}"));
    assert_eq!(charge(&removed, "Entretien du four").amounts.len(), 1);
    assert_eq!(charge_lines(&deleted), the_charge_lines_of_the_mockup());
}

/// AC3: a name another charge has, whatever its case, an amount below zero, a day "31 nov.", a
/// second amount on a day and the removal of the only amount are refused with their kind, their
/// field and their message, and nothing is written.
#[tokio::test]
async fn ac3_a_name_taken_an_amount_below_zero_a_day_31_nov_a_day_taken_and_the_only_amount_are_refused_and_write_nothing()
 {
    let venue = the_venue_of_the_mockup().await;
    let read = list_fixed_charges_inner(&venue.ports())
        .await
        .expect("the charges");
    let insurance = charge(&read, "Assurance");
    let written = venue.entries().len();
    let creation = |name: &str, amount: &str, date: &str| -> FixedChargeCreation {
        arguments(json!({ "name": name, "amount": amount, "period": "month", "date": date }))
    };

    let taken = as_json(
        create_fixed_charge_inner(&venue.ports(), creation("ASSURANCE", "10", "1er d\u{E9}c."))
            .await,
    );
    let below_zero = as_json(
        create_fixed_charge_inner(&venue.ports(), creation("Divers", "-5", "1er d\u{E9}c.")).await,
    );
    let no_day = as_json(
        create_fixed_charge_inner(&venue.ports(), creation("Divers", "5", "31 nov.")).await,
    );
    let day_taken = as_json(
        add_fixed_charge_amount_inner(
            &venue.ports(),
            id(insurance),
            arguments(json!({ "amount": "600", "period": "year", "date": "2026-09-01" })),
        )
        .await,
    );
    let only_amount = as_json(
        remove_fixed_charge_amount_inner(
            &venue.ports(),
            id(insurance),
            id_of(&insurance.amounts[0].id),
        )
        .await,
    );
    let checked_below_zero = as_json(check_fixed_charge_amount_inner(arguments(
        json!({ "amount": "-1", "period": "month" }),
    )));

    assert_eq!(
        taken,
        Err(json!({
            "kind": "fixed_charge_name_already_used",
            "message": "The name is already used by another fixed charge, whatever its accents and the case of its letters.",
            "data": { "field": "name" },
        }))
    );
    let below_zero = below_zero.expect_err("refused");
    assert_eq!(
        below_zero["data"],
        json!({ "field": "amount", "reason": "below_zero" })
    );
    assert_eq!(
        checked_below_zero.expect_err("refused")["data"],
        below_zero["data"]
    );
    assert_eq!(
        no_day.expect_err("refused")["data"],
        json!({ "field": "date", "reason": "not_a_day" })
    );
    assert_eq!(
        day_taken,
        Err(json!({
            "kind": "date_already_has_an_amount",
            "message": "The fixed charge already has an amount dated 2026-09-01: correct that amount, or remove it first.",
            "data": { "field": "date", "date": "2026-09-01", "day": "1er sept. 2026" },
        }))
    );
    assert_eq!(
        only_amount.expect_err("refused")["data"],
        json!({ "field": "amount" })
    );
    assert_eq!(venue.entries().len(), written);
    let read = list_fixed_charges_inner(&venue.ports())
        .await
        .expect("the charges");
    assert_eq!(charge_lines(&read), the_charge_lines_of_the_mockup());
}

/// A charge or an amount no charge has is said unknown.
#[tokio::test]
async fn a_charge_or_an_amount_none_has_is_said_unknown() {
    let venue = the_venue_of_the_mockup().await;
    let unknown = id_of("00000000-0000-4000-8000-0000000000b9");

    let renamed = as_json(
        rename_fixed_charge_inner(&venue.ports(), unknown, arguments(json!({ "name": "Nom" })))
            .await,
    );
    let read = list_fixed_charges_inner(&venue.ports())
        .await
        .expect("the charges");
    let removed = as_json(
        remove_fixed_charge_amount_inner(&venue.ports(), id(charge(&read, "Eau")), unknown).await,
    );

    assert_eq!(
        renamed.expect_err("refused")["kind"],
        json!("unknown_fixed_charge")
    );
    assert_eq!(
        removed.expect_err("refused")["kind"],
        json!("unknown_fixed_charge_amount")
    );
}

/// The types of the bindings refuse a period they do not name and a field they do not name.
#[test]
fn refuses_before_any_operation_a_period_or_a_field_the_bindings_do_not_name() {
    assert!(unreadable::<TypedChargeAmount>(
        json!({ "amount": "5", "period": "week" })
    ));
    assert!(unreadable::<FixedChargeCreation>(
        json!({ "name": "Divers", "amount": "5", "period": "month", "date": "2026-12-01", "note": "" })
    ));
}
