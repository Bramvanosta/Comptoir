//! The use cases of the appliances in memory (CPT-11.2 AC1 to AC3): an appliance created, read
//! again at 100 % of utilisation; its utilisation, its power and its name changed, each journaled
//! with its value before and after; and a power, a utilisation or a name that breaks a rule,
//! refused on its field, naming the rule, writing nothing. Examples of a fictional tea room.

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{
    FixedClock, IdsInOrder, InMemoryFailure, InMemoryWriteUnit, TheseIds, at_once,
};
use comptoir_journal::{Actor, ChangeAction, ChangeRecorder, FieldChange, WriteFailure};
use comptoir_kernel::{Ratio, Refusal};
use comptoir_profitability::testing::{InMemoryAppliances, an_appliance_id};
use comptoir_profitability::{
    APPLIANCE_NAME_ALREADY_USED_MESSAGE, APPLIANCE_OBJECT_KIND, Appliance, ApplianceField,
    ApplianceFieldsGiven, ApplianceOutcome, AppliancePorts, ApplianceWithIdsPorts,
    ChangeApplianceRequest, CreateApplianceRequest, POWER_NOT_ABOVE_ZERO_MESSAGE,
    RenameApplianceRequest, UTILISATION_MESSAGE, change_appliance, create_appliance,
    read_appliances, rename_appliance, unknown_appliance_message,
};
use serde_json::{Value, json};
use uuid::Uuid;

type Unit = InMemoryWriteUnit<InMemoryAppliances>;
type Written<T> = Result<T, Refusal<ApplianceOutcome>>;
type Entry = (String, String, ChangeAction, Vec<FieldChange>);

fn whole(number: i64) -> Ratio {
    Ratio::of(number, 1)
}

fn a_unit() -> Unit {
    let recorder = ChangeRecorder::new(
        Arc::new(FixedClock::at(time("2026-12-05T10:00:00Z"))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    );
    InMemoryWriteUnit::new(InMemoryAppliances::default(), recorder)
}

fn written<T>(result: Result<Written<T>, WriteFailure<InMemoryFailure>>) -> Written<T> {
    result.unwrap_or_else(|e| panic!("the unit: {e}"))
}

fn accepted<T>(written: Written<T>) -> T {
    written.unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

fn create(
    unit: &Unit,
    number: u16,
    name: &str,
    (power, utilisation): (Ratio, Option<Ratio>),
) -> Written<Appliance> {
    let ids = TheseIds::new([Uuid::from(an_appliance_id(number))]);
    let ports = ApplianceWithIdsPorts {
        writes: unit,
        ids: &ids,
    };
    let request = CreateApplianceRequest {
        name: name.to_string(),
        power,
        utilisation,
        actor: Actor::Person,
    };
    written(at_once(create_appliance(ports, request)))
}

fn rename(unit: &Unit, number: u16, name: &str) -> Written<Appliance> {
    let request = RenameApplianceRequest {
        id: an_appliance_id(number),
        name: name.to_string(),
        actor: Actor::Person,
    };
    written(at_once(rename_appliance(
        AppliancePorts { writes: unit },
        request,
    )))
}

fn change(
    unit: &Unit,
    number: u16,
    (power, utilisation): (Option<Ratio>, Option<Ratio>),
) -> Written<Appliance> {
    let request = ChangeApplianceRequest {
        id: an_appliance_id(number),
        given: ApplianceFieldsGiven {
            power,
            utilisation,
            icon: None,
        },
        actor: Actor::Person,
    };
    written(at_once(change_appliance(
        AppliancePorts { writes: unit },
        request,
    )))
}

/// Every appliance read again through its read, in the order of their names.
fn read(unit: &Unit) -> Vec<Appliance> {
    at_once(read_appliances(unit)).unwrap_or_else(|e| panic!("the appliances: {e}"))
}

/// The one appliance read again: its name, its power and its utilisation.
fn the_appliance(unit: &Unit) -> (String, Ratio, Ratio) {
    let appliances = read(unit);
    let [appliance] = appliances.as_slice() else {
        panic!("one appliance, not {}", appliances.len());
    };
    (
        appliance.name().value().to_string(),
        appliance.power().clone(),
        appliance.utilisation().clone(),
    )
}

/// The last entry kept: its kind, its object, its action and its fields.
fn last_entry(unit: &Unit) -> Entry {
    let recorded = unit.recorded();
    let last = recorded.last().expect("an entry");
    (
        last.entry.object_kind().to_string(),
        last.entry.object_id().to_string(),
        last.entry.action(),
        last.entry.fields().to_vec(),
    )
}

fn ratio(numerator: &str, denominator: &str) -> Value {
    json!({ "numerator": numerator, "denominator": denominator })
}

fn changed(field: &str, before: Value, after: Value) -> Entry {
    (
        APPLIANCE_OBJECT_KIND.to_string(),
        an_appliance_id(1).to_string(),
        ChangeAction::Changed,
        vec![FieldChange::changed(field, before, after)],
    )
}

#[test]
fn ac1_an_appliance_created_as_four_ventile_of_6_kw_is_read_at_100_percent_and_the_journal_holds_its_creation()
 {
    let unit = a_unit();

    let created = accepted(create(&unit, 1, "Four ventilé", (whole(6), None)));

    assert_eq!(created.utilisation(), &whole(100));
    assert_eq!(created.share_of_its_power(), Ratio::one());
    assert_eq!(
        the_appliance(&unit),
        ("Four ventilé".to_string(), whole(6), whole(100))
    );
    assert_eq!(
        last_entry(&unit),
        (
            APPLIANCE_OBJECT_KIND.to_string(),
            an_appliance_id(1).to_string(),
            ChangeAction::Created,
            vec![
                FieldChange::created("name", json!("Four ventilé")),
                FieldChange::created("power", ratio("6", "1")),
                FieldChange::created("utilisation", ratio("100", "1")),
                FieldChange::created("icon", json!("four")),
            ]
        )
    );
}

#[test]
fn ac2_its_utilisation_changed_to_60_percent_its_power_and_its_name_changed_are_held_and_journaled_before_and_after()
 {
    let unit = a_unit();
    accepted(create(&unit, 1, "Four ventilé", (whole(6), None)));

    accepted(change(&unit, 1, (None, Some(whole(60)))));
    let at_60 = the_appliance(&unit);
    let utilisation_entry = last_entry(&unit);
    accepted(change(&unit, 1, (Some(Ratio::of(15, 2)), None)));
    let at_7_5_kw = the_appliance(&unit);
    let power_entry = last_entry(&unit);
    accepted(rename(&unit, 1, "Four mixte"));
    let renamed = the_appliance(&unit);
    let name_entry = last_entry(&unit);

    assert_eq!(at_60, ("Four ventilé".to_string(), whole(6), whole(60)));
    assert_eq!(
        utilisation_entry,
        changed("utilisation", ratio("100", "1"), ratio("60", "1"))
    );
    assert_eq!(
        at_7_5_kw,
        ("Four ventilé".to_string(), Ratio::of(15, 2), whole(60))
    );
    assert_eq!(
        power_entry,
        changed("power", ratio("6", "1"), ratio("15", "2"))
    );
    assert_eq!(
        renamed,
        ("Four mixte".to_string(), Ratio::of(15, 2), whole(60))
    );
    assert_eq!(
        name_entry,
        changed("name", json!("Four ventilé"), json!("Four mixte"))
    );
    assert_eq!(read(&unit)[0].share_of_its_power(), Ratio::of(3, 5));
}

#[test]
fn a_change_to_what_the_appliance_has_records_nothing_and_a_name_in_other_capitals_is_a_change() {
    let unit = a_unit();
    accepted(create(
        &unit,
        1,
        "Four ventilé",
        (whole(6), Some(whole(60))),
    ));
    let recorded = unit.recorded().len();

    accepted(change(
        &unit,
        1,
        (Some(Ratio::of(12, 2)), Some(Ratio::of(120, 2))),
    ));
    accepted(change(&unit, 1, (None, None)));
    accepted(rename(&unit, 1, "  Four   ventilé "));
    let unchanged = unit.recorded().len();
    accepted(rename(&unit, 1, "FOUR VENTILÉ"));

    assert_eq!(unchanged, recorded);
    assert_eq!(
        last_entry(&unit),
        changed("name", json!("Four ventilé"), json!("FOUR VENTILÉ"))
    );
}

#[test]
fn ac3_a_power_not_above_zero_a_utilisation_of_zero_or_above_100_percent_and_a_name_taken_whatever_its_accents_and_case_are_refused_on_their_fields()
 {
    let unit = a_unit();
    accepted(create(&unit, 1, "Four ventilé", (whole(6), None)));
    accepted(create(&unit, 2, "Plaque exemple", (whole(3), None)));
    let kept = read(&unit);
    let recorded = unit.recorded().len();

    let refusals: Vec<Written<Appliance>> = vec![
        create(&unit, 3, "Batteur exemple", (whole(0), None)),
        create(&unit, 3, "Batteur exemple", (Ratio::of(-1, 2), None)),
        change(&unit, 1, (Some(whole(0)), None)),
        create(&unit, 3, "Batteur exemple", (whole(1), Some(whole(0)))),
        change(&unit, 1, (None, Some(whole(-5)))),
        create(
            &unit,
            3,
            "Batteur exemple",
            (whole(1), Some(Ratio::of(1001, 10))),
        ),
        change(&unit, 1, (None, Some(whole(101)))),
        create(&unit, 3, "four VENTILE", (whole(6), None)),
        rename(&unit, 2, "four VENTILE"),
        rename(&unit, 2, "   "),
    ];

    let said: Vec<(Option<ApplianceField>, String)> = refusals
        .into_iter()
        .map(|written| {
            let refusal = written.expect_err("a refused write");
            (refusal.outcome.field(), refusal.message)
        })
        .collect();
    let on = |field, message: &str| (Some(field), message.to_string());
    let power = on(ApplianceField::Power, POWER_NOT_ABOVE_ZERO_MESSAGE);
    let utilisation = on(ApplianceField::Utilisation, UTILISATION_MESSAGE);
    let name_taken = on(ApplianceField::Name, APPLIANCE_NAME_ALREADY_USED_MESSAGE);
    assert_eq!(
        said[..9],
        [
            power.clone(),
            power.clone(),
            power,
            utilisation.clone(),
            utilisation.clone(),
            utilisation.clone(),
            utilisation,
            name_taken.clone(),
            name_taken,
        ]
    );
    assert_eq!(said[9].0, Some(ApplianceField::Name));
    assert!(said[9].1.starts_with("the name of an appliance"));
    assert_eq!(
        UTILISATION_MESSAGE,
        "the utilisation of an appliance is above 0 % and 100 % at most, such as 60 %"
    );
    assert_eq!(read(&unit), kept);
    assert_eq!(unit.recorded().len(), recorded);
}

#[test]
fn reads_the_appliances_in_the_order_of_their_names_and_refuses_a_write_of_an_appliance_none_has() {
    let unit = a_unit();
    accepted(create(&unit, 1, "Plaque exemple", (whole(3), None)));
    accepted(create(&unit, 2, "Étuve exemple", (whole(2), None)));
    accepted(create(&unit, 3, "Batteur exemple", (Ratio::of(1, 2), None)));
    let recorded = unit.recorded().len();

    let renamed = rename(&unit, 9, "Four exemple").expect_err("a refusal");
    let changed = change(&unit, 9, (Some(whole(1)), None)).expect_err("a refusal");

    let names: Vec<String> = read(&unit)
        .iter()
        .map(|appliance| appliance.name().value().to_string())
        .collect();
    assert_eq!(
        names,
        ["Batteur exemple", "Étuve exemple", "Plaque exemple"]
    );
    let unknown = (None, unknown_appliance_message(an_appliance_id(9)));
    assert_eq!((renamed.outcome.field(), renamed.message), unknown);
    assert_eq!((changed.outcome.field(), changed.message), unknown);
    assert_eq!(unit.recorded().len(), recorded);
}
