//! The use cases of the price of the kWh in memory (CPT-11.2 AC5): a price set, corrected and
//! removed, the price of each day read again through its read, today at the venue or on the day
//! asked, each write journaled with its value before and after. Examples of a fictional tea room.

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{
    FixedClock, IdsInOrder, InMemoryFailure, InMemoryWriteUnit, TheseIds, at_once,
};
use comptoir_journal::{Actor, ChangeAction, ChangeRecorder, FieldChange, WriteFailure};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Amount, CalendarDay, Refusal};
use comptoir_profitability::testing::{InMemoryKwhPrices, a_kwh_price_id, kwh_price_from};
use comptoir_profitability::{
    CorrectKwhPriceRequest, KWH_PRICE_NOT_ABOVE_ZERO_MESSAGE, KWH_PRICE_OBJECT_KIND, KwhPrice,
    MissingWorkSetting, ReadWorkSettingPorts, RemoveKwhPriceRequest, SetKwhPriceRequest,
    WorkSetting, WorkSettingField, WorkSettingOnADay, WorkSettingOutcome, WorkSettingPorts,
    WorkSettingWithIdsPorts, correct_kwh_price, read_kwh_price, remove_kwh_price, set_kwh_price,
    unknown_dated_value_message,
};
use serde_json::{Value, json};
use uuid::Uuid;

type Unit = InMemoryWriteUnit<InMemoryKwhPrices>;
type Written<T> = Result<T, Refusal<WorkSettingOutcome>>;
type Entry = (String, String, ChangeAction, Vec<FieldChange>);

fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).unwrap_or_else(|refusal| panic!("{text}: {}", refusal.message))
}

fn a_unit() -> Unit {
    let recorder = ChangeRecorder::new(
        Arc::new(FixedClock::at(time("2026-12-05T10:00:00Z"))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    );
    InMemoryWriteUnit::new(InMemoryKwhPrices::default(), recorder)
}

/// The venue in Paris, one hour ahead of UTC in winter, on 5 December 2026.
fn in_paris_on_5_december() -> FixedStationTime {
    FixedStationTime::at(time("2026-12-05T10:00:00Z"), 1)
}

fn price_read(unit: &Unit, on: Option<&str>) -> WorkSettingOnADay<KwhPrice> {
    let station_time = in_paris_on_5_december();
    let ports = ReadWorkSettingPorts {
        settings: unit,
        station_time: &station_time,
    };
    at_once(read_kwh_price(ports, on.map(day)))
        .unwrap_or_else(|e| panic!("the price of the kWh: {e}"))
}

/// The amount of the price of the kWh of a day, or the price missing.
fn price_on(unit: &Unit, on: &str) -> Result<Amount, MissingWorkSetting> {
    price_read(unit, Some(on))
        .value
        .map(|price| price.value().amount().clone())
}

fn written<T>(result: Result<Written<T>, WriteFailure<InMemoryFailure>>) -> Written<T> {
    result.unwrap_or_else(|e| panic!("the unit: {e}"))
}

fn accepted<T>(written: Written<T>) -> T {
    written.unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

fn set_price(unit: &Unit, number: u16, date: &str, cents: i64) -> Written<()> {
    let ids = TheseIds::new([Uuid::from(a_kwh_price_id(number))]);
    let ports = WorkSettingWithIdsPorts {
        writes: unit,
        ids: &ids,
    };
    let request = SetKwhPriceRequest {
        date: day(date),
        amount: Amount::of_cents(cents),
        actor: Actor::Person,
    };
    written(at_once(set_kwh_price(ports, request))).map(|_| ())
}

fn correct_price(unit: &Unit, number: u16, cents: i64) -> Written<()> {
    let request = CorrectKwhPriceRequest {
        id: a_kwh_price_id(number),
        amount: Amount::of_cents(cents),
        actor: Actor::Person,
    };
    let ports = WorkSettingPorts { writes: unit };
    written(at_once(correct_kwh_price(ports, request))).map(|_| ())
}

fn remove_price(unit: &Unit, number: u16) -> Written<()> {
    let request = RemoveKwhPriceRequest {
        id: a_kwh_price_id(number),
        actor: Actor::Person,
    };
    written(at_once(remove_kwh_price(
        WorkSettingPorts { writes: unit },
        request,
    )))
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

fn price_entry(number: u16, action: ChangeAction, fields: Vec<FieldChange>) -> Entry {
    let id = a_kwh_price_id(number).to_string();
    (KWH_PRICE_OBJECT_KIND.to_string(), id, action, fields)
}

/// The amounts of the price on 31 July, 1 August and 5 December 2026.
fn the_days(unit: &Unit) -> [Result<Amount, MissingWorkSetting>; 3] {
    [
        price_on(unit, "2026-07-31"),
        price_on(unit, "2026-08-01"),
        price_on(unit, "2026-12-05"),
    ]
}

#[test]
fn ac5_a_price_corrected_is_the_price_of_each_day_it_holds_and_the_journal_holds_its_amount_before_and_after()
 {
    let unit = a_unit();
    accepted(set_price(&unit, 1, "2026-03-01", 22));
    accepted(set_price(&unit, 2, "2026-08-01", 25));
    let before = the_days(&unit);

    accepted(correct_price(&unit, 2, 27));
    let after = the_days(&unit);
    let entry = last_entry(&unit);
    let recorded = unit.recorded().len();
    accepted(correct_price(&unit, 2, 27));

    let cents = |cents| Ok(Amount::of_cents(cents));
    assert_eq!(before, [cents(22), cents(25), cents(25)]);
    assert_eq!(after, [cents(22), cents(27), cents(27)]);
    assert_eq!(
        price_read(&unit, None).value,
        Ok(kwh_price_from(2, "2026-08-01", 27))
    );
    assert_eq!(
        entry,
        price_entry(
            2,
            ChangeAction::Changed,
            vec![FieldChange::changed(
                "amount",
                ratio("1", "4"),
                ratio("27", "100")
            )]
        )
    );
    assert_eq!(unit.recorded().len(), recorded);
}

#[test]
fn ac5_a_price_removed_gives_its_days_the_price_before_it_or_none_and_the_journal_holds_the_value_it_had()
 {
    let unit = a_unit();
    accepted(set_price(&unit, 1, "2026-03-01", 22));
    let created = last_entry(&unit);
    accepted(set_price(&unit, 2, "2026-08-01", 25));

    accepted(remove_price(&unit, 2));
    let after_the_second = the_days(&unit);
    let removal = last_entry(&unit);
    accepted(remove_price(&unit, 1));
    let after_the_first = price_read(&unit, None);

    assert_eq!(
        created,
        price_entry(
            1,
            ChangeAction::Created,
            vec![
                FieldChange::created("date", json!("2026-03-01")),
                FieldChange::created("amount", ratio("11", "50")),
            ]
        )
    );
    let march = Ok(Amount::of_cents(22));
    assert_eq!(after_the_second, [march.clone(), march.clone(), march]);
    assert_eq!(
        removal,
        price_entry(
            2,
            ChangeAction::Deleted,
            vec![
                FieldChange::deleted("date", json!("2026-08-01")),
                FieldChange::deleted("amount", ratio("1", "4")),
            ]
        )
    );
    assert_eq!(after_the_first.day, day("2026-12-05"));
    assert_eq!(
        after_the_first.value,
        Err(MissingWorkSetting {
            setting: WorkSetting::KwhPrice,
            day: day("2026-12-05"),
        })
    );
    assert_eq!(after_the_first.history, []);
}

#[test]
fn refuses_a_price_not_above_zero_and_a_price_none_has_and_writes_nothing() {
    let unit = a_unit();
    accepted(set_price(&unit, 1, "2026-03-01", 22));
    let recorded = unit.recorded().len();

    let zero = set_price(&unit, 2, "2026-08-01", 0).expect_err("a refusal");
    let corrected_to_zero = correct_price(&unit, 1, 0).expect_err("a refusal");
    let unknown = remove_price(&unit, 9).expect_err("a refusal");

    assert_eq!(zero.outcome.field(), Some(WorkSettingField::Amount));
    assert_eq!(zero.message, KWH_PRICE_NOT_ABOVE_ZERO_MESSAGE);
    assert_eq!(corrected_to_zero.message, KWH_PRICE_NOT_ABOVE_ZERO_MESSAGE);
    assert_eq!(
        unknown.message,
        unknown_dated_value_message(WorkSetting::KwhPrice, a_kwh_price_id(9))
    );
    let march = Ok(Amount::of_cents(22));
    assert_eq!(the_days(&unit), [march.clone(), march.clone(), march]);
    assert_eq!(unit.recorded().len(), recorded);
}
