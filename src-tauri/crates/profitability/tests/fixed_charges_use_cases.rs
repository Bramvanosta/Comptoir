//! The use cases of the fixed charges in memory (CPT-12.1 AC3 and AC4): each write read again
//! through the read of the charges, with their total per month today at the venue or on the day
//! asked, each journaled with its value before and after; and each refusal on its field, naming
//! the rule, writing nothing. Examples of a fictional tea room.

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit, TheseIds, at_once};
use comptoir_journal::{Actor, ChangeAction, ChangeRecorder, FieldChange};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Amount, CalendarDay, Refusal};
use comptoir_profitability::testing::{InMemoryFixedCharges, a_fixed_charge, an_amount_id};
use comptoir_profitability::{
    AddFixedChargeAmountRequest, ChargePeriod, CorrectFixedChargeAmountRequest,
    CreateFixedChargeRequest, DeleteFixedChargeRequest, FIXED_CHARGE_AMOUNT_OBJECT_KIND,
    FIXED_CHARGE_OBJECT_KIND, FixedCharge, FixedChargeField, FixedChargeId, FixedChargeOutcome,
    FixedChargePorts, FixedChargeWithIdsPorts, FixedChargesOnADay, NAME_ALREADY_USED_MESSAGE,
    NEGATIVE_AMOUNT_MESSAGE, ReadFixedChargesPorts, RemoveFixedChargeAmountRequest,
    RenameFixedChargeRequest, TypedFixedChargeAmount, WITHOUT_AMOUNT_MESSAGE,
    add_fixed_charge_amount, correct_fixed_charge_amount, create_fixed_charge,
    date_already_has_an_amount_message, delete_fixed_charge, read_fixed_charges,
    remove_fixed_charge_amount, rename_fixed_charge, unknown_fixed_charge_amount_message,
    unknown_fixed_charge_message,
};
use serde_json::json;
use uuid::Uuid;

type Unit = InMemoryWriteUnit<InMemoryFixedCharges>;
type Written<T> = Result<T, Refusal<FixedChargeOutcome>>;

fn charge_id(number: u16) -> FixedChargeId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0c00 + u128::from(number)).into()
}

fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).unwrap_or_else(|refusal| panic!("{text}: {}", refusal.message))
}

fn typed(date: &str, cents: i64, period: ChargePeriod) -> TypedFixedChargeAmount {
    TypedFixedChargeAmount {
        date: day(date),
        amount: Amount::of_cents(cents),
        period,
    }
}

fn a_unit_holding(charges: &[FixedCharge]) -> Unit {
    let recorder = ChangeRecorder::new(
        Arc::new(FixedClock::at(time("2026-12-05T10:00:00Z"))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    );
    InMemoryWriteUnit::new(InMemoryFixedCharges::holding(charges), recorder)
}

/// The venue in Paris, one hour ahead of UTC in winter, on 5 December 2026.
fn in_paris_on_5_december() -> FixedStationTime {
    FixedStationTime::at(time("2026-12-05T10:00:00Z"), 1)
}

fn read_on(unit: &Unit, day: Option<CalendarDay>) -> FixedChargesOnADay {
    let station_time = in_paris_on_5_december();
    let ports = ReadFixedChargesPorts {
        charges: unit,
        station_time: &station_time,
    };
    at_once(read_fixed_charges(ports, day)).unwrap_or_else(|e| panic!("the charges: {e}"))
}

fn written<T>(
    result: Result<
        Written<T>,
        comptoir_journal::WriteFailure<comptoir_journal::testing::InMemoryFailure>,
    >,
) -> Written<T> {
    result.unwrap_or_else(|e| panic!("the unit: {e}"))
}

fn accepted<T>(written: Written<T>) -> T {
    written.unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

fn create(
    unit: &Unit,
    ids: (FixedChargeId, u16),
    name: &str,
    first: TypedFixedChargeAmount,
) -> Written<FixedCharge> {
    let ids = TheseIds::new([Uuid::from(ids.0), Uuid::from(an_amount_id(ids.1))]);
    let ports = FixedChargeWithIdsPorts {
        writes: unit,
        ids: &ids,
    };
    let request = CreateFixedChargeRequest {
        name: name.to_string(),
        first_amount: first,
        actor: Actor::Person,
    };
    written(at_once(create_fixed_charge(ports, request)))
}

fn add(
    unit: &Unit,
    charge_id: FixedChargeId,
    number: u16,
    amount: TypedFixedChargeAmount,
) -> Written<()> {
    let ids = TheseIds::new([Uuid::from(an_amount_id(number))]);
    let ports = FixedChargeWithIdsPorts {
        writes: unit,
        ids: &ids,
    };
    let request = AddFixedChargeAmountRequest {
        charge_id,
        amount,
        actor: Actor::Person,
    };
    written(at_once(add_fixed_charge_amount(ports, request))).map(|_| ())
}

fn correct(
    unit: &Unit,
    charge_id: FixedChargeId,
    number: u16,
    cents: i64,
    period: ChargePeriod,
) -> Written<()> {
    let request = CorrectFixedChargeAmountRequest {
        charge_id,
        amount_id: an_amount_id(number),
        amount: Amount::of_cents(cents),
        period,
        actor: Actor::Person,
    };
    written(at_once(correct_fixed_charge_amount(
        FixedChargePorts { writes: unit },
        request,
    )))
    .map(|_| ())
}

fn remove(unit: &Unit, charge_id: FixedChargeId, number: u16) -> Written<()> {
    let request = RemoveFixedChargeAmountRequest {
        charge_id,
        amount_id: an_amount_id(number),
        actor: Actor::Person,
    };
    written(at_once(remove_fixed_charge_amount(
        FixedChargePorts { writes: unit },
        request,
    )))
}

fn rename(unit: &Unit, id: FixedChargeId, name: &str) -> Written<()> {
    let request = RenameFixedChargeRequest {
        id,
        name: name.to_string(),
        actor: Actor::Person,
    };
    written(at_once(rename_fixed_charge(
        FixedChargePorts { writes: unit },
        request,
    )))
    .map(|_| ())
}

fn delete(unit: &Unit, id: FixedChargeId) -> Written<()> {
    let request = DeleteFixedChargeRequest {
        id,
        actor: Actor::Person,
    };
    written(at_once(delete_fixed_charge(
        FixedChargePorts { writes: unit },
        request,
    )))
}

/// The last entry kept: its kind, its action and its fields.
fn last_entry(unit: &Unit) -> (String, ChangeAction, Vec<FieldChange>) {
    let recorded = unit.recorded();
    let last = recorded.last().expect("an entry");
    (
        last.entry.object_kind().to_string(),
        last.entry.action(),
        last.entry.fields().to_vec(),
    )
}

/// Each charge read, by its name, with what it counts for in a month on the day read.
fn per_month(read: &FixedChargesOnADay) -> Vec<(String, Option<Amount>)> {
    read.charges
        .iter()
        .map(|charge| {
            (
                charge.name().value().to_string(),
                charge.per_month_on(&read.day),
            )
        })
        .collect()
}

fn euros(numerator: &str) -> serde_json::Value {
    json!({ "numerator": numerator, "denominator": "1" })
}

#[test]
fn ac3_each_write_through_its_use_case_is_read_again_and_journaled_with_its_value_before_and_after()
{
    let unit = a_unit_holding(&[]);
    accepted(create(
        &unit,
        (charge_id(1), 1),
        "Loyer exemple",
        typed("2026-09-01", 68000, ChargePeriod::Month),
    ));
    accepted(create(
        &unit,
        (charge_id(2), 2),
        "Assurance exemple",
        typed("2026-09-01", 57600, ChargePeriod::Year),
    ));
    let created = read_on(&unit, None);

    accepted(add(
        &unit,
        charge_id(1),
        3,
        typed("2026-12-01", 70000, ChargePeriod::Month),
    ));
    let added = (read_on(&unit, None), last_entry(&unit));
    accepted(correct(&unit, charge_id(1), 3, 840_000, ChargePeriod::Year));
    let corrected = (read_on(&unit, None), last_entry(&unit));
    accepted(remove(&unit, charge_id(1), 3));
    let removed = (read_on(&unit, None), last_entry(&unit));
    accepted(rename(&unit, charge_id(1), "Loyer du laboratoire exemple"));
    let renamed = (read_on(&unit, None), last_entry(&unit));
    accepted(delete(&unit, charge_id(2)));
    let deleted = (read_on(&unit, None), last_entry(&unit));

    assert_eq!(created.day, day("2026-12-05"));
    assert_eq!(
        per_month(&created),
        [
            (
                "Assurance exemple".to_string(),
                Some(Amount::of_cents(4800))
            ),
            ("Loyer exemple".to_string(), Some(Amount::of_cents(68000))),
        ]
    );
    assert_eq!(created.total_per_month, Amount::of_cents(72800));
    assert_eq!(added.0.total_per_month, Amount::of_cents(74800));
    assert_eq!(
        added.1,
        (
            FIXED_CHARGE_AMOUNT_OBJECT_KIND.to_string(),
            ChangeAction::Created,
            vec![
                FieldChange::created("chargeId", json!(charge_id(1).to_string())),
                FieldChange::created("date", json!("2026-12-01")),
                FieldChange::created("amount", euros("700")),
                FieldChange::created("period", json!("month")),
            ]
        )
    );
    assert_eq!(corrected.0.total_per_month, Amount::of_cents(74800));
    assert_eq!(
        corrected.1,
        (
            FIXED_CHARGE_AMOUNT_OBJECT_KIND.to_string(),
            ChangeAction::Changed,
            vec![
                FieldChange::changed("amount", euros("700"), euros("8400")),
                FieldChange::changed("period", json!("month"), json!("year")),
            ]
        )
    );
    assert_eq!(removed.0.total_per_month, Amount::of_cents(72800));
    assert_eq!(removed.0.charges[1].amounts().len(), 1);
    assert_eq!(
        removed.1,
        (
            FIXED_CHARGE_AMOUNT_OBJECT_KIND.to_string(),
            ChangeAction::Deleted,
            vec![
                FieldChange::deleted("chargeId", json!(charge_id(1).to_string())),
                FieldChange::deleted("date", json!("2026-12-01")),
                FieldChange::deleted("amount", euros("8400")),
                FieldChange::deleted("period", json!("year")),
            ]
        )
    );
    assert_eq!(per_month(&renamed.0)[1].0, "Loyer du laboratoire exemple");
    assert_eq!(
        renamed.1,
        (
            FIXED_CHARGE_OBJECT_KIND.to_string(),
            ChangeAction::Changed,
            vec![FieldChange::changed(
                "name",
                json!("Loyer exemple"),
                json!("Loyer du laboratoire exemple")
            )]
        )
    );
    assert_eq!(
        per_month(&deleted.0),
        [(
            "Loyer du laboratoire exemple".to_string(),
            Some(Amount::of_cents(68000))
        )]
    );
    assert_eq!(
        deleted.1,
        (
            FIXED_CHARGE_OBJECT_KIND.to_string(),
            ChangeAction::Deleted,
            vec![FieldChange::deleted("name", json!("Assurance exemple"))]
        )
    );
}

#[test]
fn ac4_a_second_amount_on_a_day_an_amount_below_zero_a_name_taken_and_the_only_amount_are_refused_on_their_fields_and_write_nothing()
 {
    let electricity = a_fixed_charge()
        .with_id(charge_id(1))
        .named("Électricité exemple")
        .with_amount(1, "2026-09-01", 5500, ChargePeriod::Month)
        .build();
    let water = a_fixed_charge()
        .with_id(charge_id(2))
        .named("Eau exemple")
        .with_amount(2, "2026-09-01", 2200, ChargePeriod::Month)
        .build();
    let unit = a_unit_holding(&[electricity, water]);
    let before = read_on(&unit, None);

    let refusals = [
        add(
            &unit,
            charge_id(1),
            3,
            typed("2026-09-01", 6000, ChargePeriod::Month),
        ),
        add(
            &unit,
            charge_id(1),
            4,
            typed("2026-12-01", -1, ChargePeriod::Month),
        ),
        correct(&unit, charge_id(1), 1, -100, ChargePeriod::Year),
        create(
            &unit,
            (charge_id(3), 5),
            "Gaz exemple",
            typed("2026-09-01", -1, ChargePeriod::Year),
        )
        .map(|_| ()),
        create(
            &unit,
            (charge_id(3), 5),
            "ELECTRICITE exemple",
            typed("2026-09-01", 100, ChargePeriod::Month),
        )
        .map(|_| ()),
        rename(&unit, charge_id(2), "électricité EXEMPLE"),
        remove(&unit, charge_id(2), 2),
    ];

    let said: Vec<(FixedChargeOutcome, Option<FixedChargeField>, String)> = refusals
        .into_iter()
        .map(|written| {
            let refusal = written.expect_err("a refused write");
            (refusal.outcome, refusal.outcome.field(), refusal.message)
        })
        .collect();
    let september = day("2026-09-01");
    assert_eq!(
        said,
        [
            (
                FixedChargeOutcome::DateAlreadyHasAnAmount { date: september },
                Some(FixedChargeField::Date),
                date_already_has_an_amount_message(&september)
            ),
            (
                FixedChargeOutcome::InvalidAmount,
                Some(FixedChargeField::Amount),
                NEGATIVE_AMOUNT_MESSAGE.to_string()
            ),
            (
                FixedChargeOutcome::InvalidAmount,
                Some(FixedChargeField::Amount),
                NEGATIVE_AMOUNT_MESSAGE.to_string()
            ),
            (
                FixedChargeOutcome::InvalidAmount,
                Some(FixedChargeField::Amount),
                NEGATIVE_AMOUNT_MESSAGE.to_string()
            ),
            (
                FixedChargeOutcome::NameAlreadyUsed,
                Some(FixedChargeField::Name),
                NAME_ALREADY_USED_MESSAGE.to_string()
            ),
            (
                FixedChargeOutcome::NameAlreadyUsed,
                Some(FixedChargeField::Name),
                NAME_ALREADY_USED_MESSAGE.to_string()
            ),
            (
                FixedChargeOutcome::WithoutAmount,
                Some(FixedChargeField::Amount),
                WITHOUT_AMOUNT_MESSAGE.to_string()
            ),
        ]
    );
    assert_eq!(read_on(&unit, None), before);
    assert!(unit.recorded().is_empty());
}

#[test]
fn refuses_a_write_of_a_charge_or_an_amount_none_has_and_writes_nothing() {
    let unit = a_unit_holding(&[a_fixed_charge().with_id(charge_id(1)).build()]);
    let before = read_on(&unit, None);

    let refusals = [
        rename(&unit, charge_id(9), "Loyer exemple"),
        delete(&unit, charge_id(9)),
        add(
            &unit,
            charge_id(9),
            2,
            typed("2026-12-01", 100, ChargePeriod::Month),
        ),
        correct(&unit, charge_id(1), 9, 100, ChargePeriod::Month),
        remove(&unit, charge_id(1), 9),
    ];

    let said: Vec<(Option<FixedChargeField>, String)> = refusals
        .into_iter()
        .map(|written| {
            let refusal = written.expect_err("a refused write");
            (refusal.outcome.field(), refusal.message)
        })
        .collect();
    let unknown_charge = (None, unknown_fixed_charge_message(charge_id(9)));
    let unknown_amount = (None, unknown_fixed_charge_amount_message(an_amount_id(9)));
    assert_eq!(
        said,
        [
            unknown_charge.clone(),
            unknown_charge.clone(),
            unknown_charge,
            unknown_amount.clone(),
            unknown_amount,
        ]
    );
    assert_eq!(read_on(&unit, None), before);
    assert!(unit.recorded().is_empty());
}

#[test]
fn a_rename_to_the_same_name_records_nothing_and_one_in_other_capitals_is_a_change() {
    let unit = a_unit_holding(&[a_fixed_charge()
        .with_id(charge_id(1))
        .named("Loyer exemple")
        .build()]);

    accepted(rename(&unit, charge_id(1), "  Loyer   exemple"));
    let after_the_same = unit.recorded().len();
    accepted(rename(&unit, charge_id(1), "LOYER exemple"));

    assert_eq!(after_the_same, 0);
    assert_eq!(
        read_on(&unit, None).charges[0].name().value(),
        "LOYER exemple"
    );
    assert_eq!(unit.recorded().len(), 1);
}

#[test]
fn reads_the_charges_in_the_order_of_their_names_with_their_total_today_at_the_venue_or_on_the_day_asked()
 {
    let unit = a_unit_holding(&[
        a_fixed_charge()
            .with_id(charge_id(1))
            .named("Loyer exemple")
            .with_amount(1, "2026-09-01", 68000, ChargePeriod::Month)
            .build(),
        a_fixed_charge()
            .with_id(charge_id(2))
            .named("Électricité exemple")
            .with_amount(2, "2026-09-01", 5500, ChargePeriod::Month)
            .build(),
        a_fixed_charge()
            .with_id(charge_id(3))
            .named("Banque et terminal exemple")
            .with_amount(3, "2026-09-01", 9000, ChargePeriod::Month)
            .with_amount(4, "2026-11-01", 10000, ChargePeriod::Month)
            .build(),
        a_fixed_charge()
            .with_id(charge_id(4))
            .named("Entretien des machines exemple")
            .with_amount(5, "2027-01-01", 42000, ChargePeriod::Year)
            .build(),
    ]);

    let today = read_on(&unit, None);
    let in_october = read_on(&unit, Some(day("2026-10-15")));
    let in_january = read_on(&unit, Some(day("2027-01-15")));

    let names: Vec<&str> = today
        .charges
        .iter()
        .map(|charge| charge.name().value())
        .collect();
    assert_eq!(
        names,
        [
            "Banque et terminal exemple",
            "Électricité exemple",
            "Entretien des machines exemple",
            "Loyer exemple",
        ]
    );
    assert_eq!(
        (today.day, today.total_per_month),
        (day("2026-12-05"), Amount::of_cents(83500))
    );
    assert_eq!(
        (in_october.day, in_october.total_per_month),
        (day("2026-10-15"), Amount::of_cents(82500))
    );
    assert_eq!(in_january.total_per_month, Amount::of_cents(87000));
}
