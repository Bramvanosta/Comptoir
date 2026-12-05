//! The contract of the price of the kWh of the venue: its repository and its read, and its writes
//! with their entries through the use cases (CPT-11.2). Examples of a fictional tea room.

use comptoir_journal::testing::TheseIds;
use comptoir_journal::{
    Actor, ChangeAction, Entries, FieldChange, ObjectChange, Outcome, WriteFailure, WriteUnit,
};
use comptoir_kernel::{Amount, CalendarDay, Ratio, Refusal};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{KwhPricesHarness, recorder};
use crate::testing::{a_kwh_price_id, kwh_price_from, kwh_price_of};
use crate::{
    CorrectKwhPriceRequest, Dated, DatedValueAddition, KWH_PRICE_NOT_ABOVE_ZERO_MESSAGE,
    KWH_PRICE_OBJECT_KIND, KwhPrice, KwhPriceReading, KwhPriceRepository, RemoveKwhPriceRequest,
    SetKwhPriceRequest, WorkSetting, WorkSettingField, WorkSettingOutcome, WorkSettingPorts,
    WorkSettingWithIdsPorts, correct_kwh_price, date_already_has_a_value_message, remove_kwh_price,
    set_kwh_price,
};

type Written<T> = Result<T, Refusal<WorkSettingOutcome>>;
type Entry = (String, String, ChangeAction, Vec<FieldChange>);

fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).unwrap_or_else(|refusal| panic!("{text}: {}", refusal.message))
}

/// A number as the change journal keeps a ratio, its exact fraction written in full.
fn ratio(numerator: &str, denominator: &str) -> Value {
    json!({ "numerator": numerator, "denominator": denominator })
}

/// The person at the station, who types the prices.
fn the_person() -> Actor {
    Actor::Person
}

async fn harness<H: KwhPricesHarness>() -> H {
    H::new(recorder()).await
}

/// The dated prices kept, from the latest, read outside a unit.
async fn prices<H: KwhPricesHarness>(harness: &H) -> Vec<Dated<KwhPrice>> {
    let history = harness.unit().kwh_price_history().await;
    history
        .unwrap_or_else(|e| panic!("the prices of the kWh: {e}"))
        .values()
        .to_vec()
}

/// What a unit of a case of the repository records, since a unit keeps no write without one.
fn an_example_write() -> ObjectChange {
    ObjectChange {
        object_kind: KWH_PRICE_OBJECT_KIND.to_string(),
        object_id: a_kwh_price_id(1).to_string(),
        action: ChangeAction::Changed,
        fields: vec![FieldChange::changed("example", json!(0), json!(1))],
    }
}

/// Runs a work of the store in a unit that commits it with the example entry.
async fn in_a_unit<H: KwhPricesHarness, R>(
    harness: &H,
    work: impl AsyncFnOnce(&mut H::Stores) -> Result<R, H::Error>,
) -> R {
    let actor = the_person();
    let unit = harness.unit().run(
        &actor,
        async |stores: &mut H::Stores, entries: &mut Entries| {
            let value = work(stores).await?;
            entries.record(an_example_write());
            Ok(Outcome::Commit(value))
        },
    );
    unit.await.unwrap_or_else(|e| panic!("the unit: {e}"))
}

/// Each entry kept: its kind, its object, its action and its fields, in the order of their
/// recording, each made by the person.
async fn journaled<H: KwhPricesHarness>(harness: &H) -> Vec<Entry> {
    let recorded = harness.recorded().await;
    recorded
        .into_iter()
        .map(|r| {
            assert_eq!(r.entry.actor(), &the_person());
            (
                r.entry.object_kind().to_string(),
                r.entry.object_id().to_string(),
                r.entry.action(),
                r.entry.fields().to_vec(),
            )
        })
        .collect()
}

fn price_entry(number: u16, action: ChangeAction, fields: Vec<FieldChange>) -> Entry {
    let id = a_kwh_price_id(number).to_string();
    (KWH_PRICE_OBJECT_KIND.to_string(), id, action, fields)
}

async fn price_set<H: KwhPricesHarness>(
    harness: &H,
    number: u16,
    date: &str,
    amount: Amount,
) -> Written<Dated<KwhPrice>> {
    let ids = TheseIds::new([Uuid::from(a_kwh_price_id(number))]);
    let ports = WorkSettingWithIdsPorts {
        writes: harness.unit(),
        ids: &ids,
    };
    let request = SetKwhPriceRequest {
        date: day(date),
        amount,
        actor: the_person(),
    };
    set_kwh_price(ports, request)
        .await
        .unwrap_or_else(|e| panic!("the price set: {e}"))
}

async fn price_corrected<H: KwhPricesHarness>(
    harness: &H,
    number: u16,
    amount: Amount,
) -> Written<Dated<KwhPrice>> {
    let ports = WorkSettingPorts {
        writes: harness.unit(),
    };
    let request = CorrectKwhPriceRequest {
        id: a_kwh_price_id(number),
        amount,
        actor: the_person(),
    };
    correct_kwh_price(ports, request)
        .await
        .unwrap_or_else(|e| panic!("the price corrected: {e}"))
}

async fn price_removed<H: KwhPricesHarness>(harness: &H, number: u16) -> Written<()> {
    let ports = WorkSettingPorts {
        writes: harness.unit(),
    };
    let request = RemoveKwhPriceRequest {
        id: a_kwh_price_id(number),
        actor: the_person(),
    };
    remove_kwh_price(ports, request)
        .await
        .unwrap_or_else(|e| panic!("the price removed: {e}"))
}

fn cents(cents: i64) -> Amount {
    Amount::of_cents(cents)
}

/// An amount in ten thousandths of a euro, as a bill gives the price of a kWh: 2516 is 0,2516 €.
fn ten_thousandths(number: i64) -> Amount {
    Amount::of_euros(Ratio::of(number, 10000))
}

fn accepted<T>(written: Written<T>) -> T {
    written.unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

// The repository of the price of the kWh.

/// No price is kept before one is added, read outside a unit as for a change.
pub async fn reads_no_kwh_price_before_one_is_added<H: KwhPricesHarness>() {
    let harness = harness::<H>().await;

    assert_eq!(prices(&harness).await, []);
    let for_a_change = in_a_unit(&harness, async |stores: &mut H::Stores| {
        let history = stores.find_kwh_price_history_for_change().await?;
        Ok(history.values().len())
    })
    .await;
    assert_eq!(for_a_change, 0);
}

/// Keeps dated prices, one with more decimals than a cent exact, and reads them back as they were
/// added, from the latest, outside a unit as for a change.
pub async fn keeps_dated_prices_from_the_latest_as_they_were_added<H: KwhPricesHarness>() {
    let harness = harness::<H>().await;
    let march = kwh_price_from(1, "2026-03-01", 22);
    let august = kwh_price_of(2, "2026-08-01", ten_thousandths(2516));

    let additions = in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok((
            stores.add_kwh_price(&august).await?,
            stores.add_kwh_price(&march).await?,
        ))
    })
    .await;

    let added = DatedValueAddition::Added;
    assert_eq!(additions, (added, added));
    let expected = [august, march];
    assert_eq!(prices(&harness).await, expected);
    let for_a_change = in_a_unit(&harness, async |stores: &mut H::Stores| {
        let history = stores.find_kwh_price_history_for_change().await?;
        Ok(history.values().to_vec())
    })
    .await;
    assert_eq!(for_a_change, expected.to_vec());
}

/// The price has one value per day: a second one from a day that has one is refused as a value,
/// the first kept.
pub async fn refuses_a_second_price_on_a_day_that_has_one_and_keeps_the_first<
    H: KwhPricesHarness,
>() {
    let harness = harness::<H>().await;
    let march = kwh_price_from(1, "2026-03-01", 22);
    let same_day = kwh_price_from(2, "2026-03-01", 25);

    let additions = in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok((
            stores.add_kwh_price(&march).await?,
            stores.add_kwh_price(&same_day).await?,
        ))
    })
    .await;

    let refused = DatedValueAddition::DateAlreadyHasAValue;
    assert_eq!(additions, (DatedValueAddition::Added, refused));
    assert_eq!(prices(&harness).await, [march]);
}

/// A dated price replaced or removed says so; one with an identifier no price has says it was
/// not, and nothing changes.
pub async fn replaces_and_removes_a_dated_price_and_says_when_none_has_its_identifier<
    H: KwhPricesHarness,
>() {
    let harness = harness::<H>().await;
    let march = kwh_price_from(1, "2026-03-01", 22);
    let august = kwh_price_from(2, "2026-08-01", 25);
    let august_corrected = kwh_price_from(2, "2026-08-01", 24);
    let unknown = kwh_price_from(9, "2026-12-01", 30);

    let answers = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_kwh_price(&march).await?;
        stores.add_kwh_price(&august).await?;
        Ok([
            stores.replace_kwh_price(&unknown).await?,
            stores.replace_kwh_price(&august_corrected).await?,
            stores.remove_kwh_price(a_kwh_price_id(9)).await?,
            stores.remove_kwh_price(a_kwh_price_id(1)).await?,
        ])
    })
    .await;

    assert_eq!(answers, [false, true, false, true]);
    assert_eq!(prices(&harness).await, [august_corrected]);
}

/// A unit that fails after it kept a price and recorded its entry keeps neither.
pub async fn keeps_neither_a_price_nor_an_entry_when_the_work_fails_after_both<
    H: KwhPricesHarness,
>() {
    let harness = harness::<H>().await;
    let march = kwh_price_from(1, "2026-03-01", 22);

    let actor = the_person();
    let failed = harness
        .unit()
        .run(
            &actor,
            async |stores: &mut H::Stores, entries: &mut Entries| {
                stores.add_kwh_price(&march).await?;
                entries.record(an_example_write());
                Err::<Outcome<()>, _>(harness.a_failure())
            },
        )
        .await;

    assert!(matches!(failed, Err(WriteFailure::Failed(_))));
    assert_eq!(prices(&harness).await, []);
    assert!(harness.recorded().await.is_empty());
}

// The price of the kWh written through its use cases.

/// AC5: a price set, corrected and removed through its use cases is read again with the change,
/// the journal holding its creation with every field, then each change with its value before
/// and after; the amount it had keeps and records nothing.
pub async fn sets_corrects_and_removes_a_price_each_journaled_before_and_after<
    H: KwhPricesHarness,
>() {
    let harness = harness::<H>().await;

    let march = accepted(price_set(&harness, 1, "2026-03-01", cents(22)).await);
    accepted(price_set(&harness, 2, "2026-08-01", cents(25)).await);
    let corrected = accepted(price_corrected(&harness, 1, ten_thousandths(2150)).await);
    let same = accepted(price_corrected(&harness, 1, cents(2150).times(&Ratio::of(1, 100))).await);
    accepted(price_removed(&harness, 2).await);

    assert_eq!(march, kwh_price_from(1, "2026-03-01", 22));
    let expected = kwh_price_of(1, "2026-03-01", ten_thousandths(2150));
    assert_eq!((&corrected, &same), (&expected, &expected));
    assert_eq!(prices(&harness).await, [expected]);
    assert_eq!(
        journaled(&harness).await,
        [
            price_entry(
                1,
                ChangeAction::Created,
                vec![
                    FieldChange::created("date", json!("2026-03-01")),
                    FieldChange::created("amount", ratio("11", "50")),
                ]
            ),
            price_entry(
                2,
                ChangeAction::Created,
                vec![
                    FieldChange::created("date", json!("2026-08-01")),
                    FieldChange::created("amount", ratio("1", "4")),
                ]
            ),
            price_entry(
                1,
                ChangeAction::Changed,
                vec![FieldChange::changed(
                    "amount",
                    ratio("11", "50"),
                    ratio("43", "200")
                )]
            ),
            price_entry(
                2,
                ChangeAction::Deleted,
                vec![
                    FieldChange::deleted("date", json!("2026-08-01")),
                    FieldChange::deleted("amount", ratio("1", "4")),
                ]
            ),
        ]
    );
}

/// A price of zero or below, set or corrected, and a second price on a day that has one are each
/// refused on its field, naming the rule, and nothing is written.
pub async fn refuses_a_price_not_above_zero_and_a_second_price_on_a_day_on_their_fields<
    H: KwhPricesHarness,
>() {
    let harness = harness::<H>().await;
    accepted(price_set(&harness, 1, "2026-03-01", cents(22)).await);
    let kept = prices(&harness).await;
    let recorded = harness.recorded().await.len();

    let refusals: Vec<Written<Dated<KwhPrice>>> = vec![
        price_set(&harness, 2, "2026-08-01", cents(0)).await,
        price_set(&harness, 2, "2026-08-01", cents(-1)).await,
        price_corrected(&harness, 1, cents(0)).await,
        price_set(&harness, 2, "2026-03-01", cents(25)).await,
    ];

    let said: Vec<(Option<WorkSettingField>, String)> = refusals
        .into_iter()
        .map(|written| {
            let refusal = written.expect_err("a refused write");
            (refusal.outcome.field(), refusal.message)
        })
        .collect();
    let on = |field, message: &str| (Some(field), message.to_string());
    let price = on(WorkSettingField::Amount, KWH_PRICE_NOT_ABOVE_ZERO_MESSAGE);
    let march = day("2026-03-01");
    assert_eq!(
        said,
        [
            price.clone(),
            price.clone(),
            price,
            on(
                WorkSettingField::Date,
                &date_already_has_a_value_message(WorkSetting::KwhPrice, &march)
            ),
        ]
    );
    assert_eq!(prices(&harness).await, kept);
    assert_eq!(harness.recorded().await.len(), recorded);
}

/// The tests of every case of this suite for a harness: `kwh_prices_contract!(Harness, #[test]
/// with at_once)` or `kwh_prices_contract!(Harness, #[tokio::test] async)`.
#[macro_export]
macro_rules! kwh_prices_contract {
    ($($form:tt)*) => {
        $crate::__profitability_contract_tests!(kwh_prices; [$($form)*];
            reads_no_kwh_price_before_one_is_added,
            keeps_dated_prices_from_the_latest_as_they_were_added,
            refuses_a_second_price_on_a_day_that_has_one_and_keeps_the_first,
            replaces_and_removes_a_dated_price_and_says_when_none_has_its_identifier,
            keeps_neither_a_price_nor_an_entry_when_the_work_fails_after_both,
            sets_corrects_and_removes_a_price_each_journaled_before_and_after,
            refuses_a_price_not_above_zero_and_a_second_price_on_a_day_on_their_fields,
        );
    };
}
