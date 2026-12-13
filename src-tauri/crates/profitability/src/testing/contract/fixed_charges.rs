//! The contract of the fixed charges: their repository and their read, and their writes with
//! their entries through the use cases (CPT-12.1 AC3 and AC4). Examples of a fictional tea room.

use comptoir_journal::testing::TheseIds;
use comptoir_journal::{
    Actor, ChangeAction, Entries, FieldChange, ObjectChange, Outcome, WriteFailure, WriteUnit,
};
use comptoir_kernel::{Amount, CalendarDay, Refusal};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{FixedChargesHarness, recorder};
use crate::testing::{a_fixed_charge, an_amount_id};
use crate::{
    AddFixedChargeAmountRequest, ChargePeriod, CorrectFixedChargeAmountRequest,
    CreateFixedChargeRequest, DeleteFixedChargeRequest, FIXED_CHARGE_AMOUNT_OBJECT_KIND,
    FIXED_CHARGE_OBJECT_KIND, FixedCharge, FixedChargeAddition, FixedChargeAmount,
    FixedChargeAmountAddition, FixedChargeField, FixedChargeId, FixedChargeOutcome,
    FixedChargePorts, FixedChargeReading, FixedChargeRenaming, FixedChargeRepository,
    FixedChargeWithIdsPorts, NAME_ALREADY_USED_MESSAGE, NEGATIVE_AMOUNT_MESSAGE,
    RemoveFixedChargeAmountRequest, RenameFixedChargeRequest, TypedFixedChargeAmount,
    WITHOUT_AMOUNT_MESSAGE, add_fixed_charge_amount, correct_fixed_charge_amount,
    create_fixed_charge, date_already_has_an_amount_message, delete_fixed_charge,
    remove_fixed_charge_amount, rename_fixed_charge,
};

/// The identifier of an example charge: `0x…0c00` plus `number`.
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

/// An amount in euros as the change journal keeps it, its exact fraction written in full.
fn euros(numerator: &str, denominator: &str) -> Value {
    json!({ "numerator": numerator, "denominator": denominator })
}

/// The person at the station, who types the charges.
fn the_person() -> Actor {
    Actor::Person
}

async fn harness<H: FixedChargesHarness>() -> H {
    H::new(recorder()).await
}

/// Every charge kept, in the order of their identifiers: the read promises none.
async fn read<H: FixedChargesHarness>(harness: &H) -> Vec<FixedCharge> {
    let mut charges = harness
        .unit()
        .list_fixed_charges()
        .await
        .unwrap_or_else(|e| panic!("the fixed charges: {e}"));
    charges.sort_by_key(|charge| Uuid::from(charge.id()));
    charges
}

/// What a unit of a case of the repository records, since a unit keeps no write without one.
fn an_example_write() -> ObjectChange {
    ObjectChange {
        object_kind: FIXED_CHARGE_OBJECT_KIND.to_string(),
        object_id: charge_id(1).to_string(),
        action: ChangeAction::Changed,
        fields: vec![FieldChange::changed("example", json!(0), json!(1))],
    }
}

/// Runs a work of the store in a unit that commits it with the example entry.
async fn in_a_unit<H: FixedChargesHarness, R>(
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

/// An amount of a charge, as the domain gives it: that of an example charge with the identifier,
/// alone.
fn an_amount_of(
    charge: FixedChargeId,
    number: u16,
    date: &str,
    cents: i64,
    period: ChargePeriod,
) -> FixedChargeAmount {
    a_fixed_charge()
        .with_id(charge)
        .with_amount(number, date, cents, period)
        .build()
        .amounts()[0]
        .clone()
}

/// Each entry kept: its kind, its object, its action and its fields, in the order of their
/// recording, each made by the person.
async fn journaled<H: FixedChargesHarness>(
    harness: &H,
) -> Vec<(String, String, ChangeAction, Vec<FieldChange>)> {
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

fn charge_entry(
    id: FixedChargeId,
    action: ChangeAction,
    fields: Vec<FieldChange>,
) -> (String, String, ChangeAction, Vec<FieldChange>) {
    (
        FIXED_CHARGE_OBJECT_KIND.to_string(),
        id.to_string(),
        action,
        fields,
    )
}

fn amount_entry(
    number: u16,
    action: ChangeAction,
    fields: Vec<FieldChange>,
) -> (String, String, ChangeAction, Vec<FieldChange>) {
    (
        FIXED_CHARGE_AMOUNT_OBJECT_KIND.to_string(),
        an_amount_id(number).to_string(),
        action,
        fields,
    )
}

/// The fields of an amount, each with its one value, made as a creation or a deletion gives them.
fn amount_fields(
    make: fn(&str, Value) -> FieldChange,
    charge: FixedChargeId,
    date: &str,
    amount: Value,
    period: &str,
) -> Vec<FieldChange> {
    vec![
        make("chargeId", json!(charge.to_string())),
        make("date", json!(date)),
        make("amount", amount),
        make("period", json!(period)),
    ]
}

/// The use case that creates a charge, its identifier and that of its first amount given.
async fn created<H: FixedChargesHarness>(
    harness: &H,
    (id, amount_number): (FixedChargeId, u16),
    name: &str,
    first_amount: TypedFixedChargeAmount,
) -> Result<FixedCharge, Refusal<FixedChargeOutcome>> {
    let ids = TheseIds::new([Uuid::from(id), Uuid::from(an_amount_id(amount_number))]);
    let ports = FixedChargeWithIdsPorts {
        writes: harness.unit(),
        ids: &ids,
    };
    let request = CreateFixedChargeRequest {
        name: name.to_string(),
        first_amount,
        actor: the_person(),
    };
    create_fixed_charge(ports, request)
        .await
        .unwrap_or_else(|e| panic!("the charge created: {e}"))
}

async fn amount_added<H: FixedChargesHarness>(
    harness: &H,
    charge_id: FixedChargeId,
    number: u16,
    amount: TypedFixedChargeAmount,
) -> Result<FixedChargeAmount, Refusal<FixedChargeOutcome>> {
    let ids = TheseIds::new([Uuid::from(an_amount_id(number))]);
    let ports = FixedChargeWithIdsPorts {
        writes: harness.unit(),
        ids: &ids,
    };
    let request = AddFixedChargeAmountRequest {
        charge_id,
        amount,
        actor: the_person(),
    };
    add_fixed_charge_amount(ports, request)
        .await
        .unwrap_or_else(|e| panic!("the amount added: {e}"))
}

async fn amount_corrected<H: FixedChargesHarness>(
    harness: &H,
    charge_id: FixedChargeId,
    number: u16,
    (cents, period): (i64, ChargePeriod),
) -> Result<FixedChargeAmount, Refusal<FixedChargeOutcome>> {
    let ports = FixedChargePorts {
        writes: harness.unit(),
    };
    let request = CorrectFixedChargeAmountRequest {
        charge_id,
        amount_id: an_amount_id(number),
        amount: Amount::of_cents(cents),
        period,
        actor: the_person(),
    };
    correct_fixed_charge_amount(ports, request)
        .await
        .unwrap_or_else(|e| panic!("the amount corrected: {e}"))
}

async fn amount_removed<H: FixedChargesHarness>(
    harness: &H,
    charge_id: FixedChargeId,
    number: u16,
) -> Result<(), Refusal<FixedChargeOutcome>> {
    let ports = FixedChargePorts {
        writes: harness.unit(),
    };
    let request = RemoveFixedChargeAmountRequest {
        charge_id,
        amount_id: an_amount_id(number),
        actor: the_person(),
    };
    remove_fixed_charge_amount(ports, request)
        .await
        .unwrap_or_else(|e| panic!("the amount removed: {e}"))
}

async fn renamed<H: FixedChargesHarness>(
    harness: &H,
    id: FixedChargeId,
    name: &str,
) -> Result<FixedCharge, Refusal<FixedChargeOutcome>> {
    let ports = FixedChargePorts {
        writes: harness.unit(),
    };
    let request = RenameFixedChargeRequest {
        id,
        name: name.to_string(),
        actor: the_person(),
    };
    rename_fixed_charge(ports, request)
        .await
        .unwrap_or_else(|e| panic!("the charge renamed: {e}"))
}

async fn deleted<H: FixedChargesHarness>(
    harness: &H,
    id: FixedChargeId,
) -> Result<(), Refusal<FixedChargeOutcome>> {
    let ports = FixedChargePorts {
        writes: harness.unit(),
    };
    let request = DeleteFixedChargeRequest {
        id,
        actor: the_person(),
    };
    delete_fixed_charge(ports, request)
        .await
        .unwrap_or_else(|e| panic!("the charge deleted: {e}"))
}

fn accepted<T>(written: Result<T, Refusal<FixedChargeOutcome>>) -> T {
    written.unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

// The repository of the fixed charges.

/// No charge is kept before one is added, read outside a unit as for a change.
pub async fn reads_no_fixed_charge_before_one_is_added<H: FixedChargesHarness>() {
    let harness = harness::<H>().await;

    assert_eq!(read(&harness).await, []);
    let for_a_change = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.find_fixed_charge_for_change(charge_id(1)).await
    })
    .await;
    assert_eq!(for_a_change, None);
}

/// Keeps a charge with its amounts of either period, and reads it back as it was added, its
/// amounts from the latest, outside a unit as for a change.
pub async fn keeps_a_charge_with_its_amounts_from_the_latest_as_it_was_added<
    H: FixedChargesHarness,
>() {
    let harness = harness::<H>().await;
    let charge = a_fixed_charge()
        .with_id(charge_id(1))
        .named("Banque et terminal exemple")
        .with_amount(1, "2026-09-01", 9000, ChargePeriod::Month)
        .with_amount(2, "2026-11-01", 10000, ChargePeriod::Month)
        .with_amount(3, "2026-10-01", 123_456, ChargePeriod::Year)
        .build();

    let addition = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_fixed_charge(&charge).await
    })
    .await;

    assert_eq!(addition, FixedChargeAddition::Added);
    assert_eq!(read(&harness).await, std::slice::from_ref(&charge));
    let kept = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.find_fixed_charge_for_change(charge_id(1)).await
    })
    .await;
    assert_eq!(kept.as_ref(), Some(&charge));
    let amounts: Vec<(String, Amount, ChargePeriod)> = kept
        .iter()
        .flat_map(FixedCharge::amounts)
        .map(|amount| {
            (
                amount.date().to_string(),
                amount.amount().clone(),
                amount.period(),
            )
        })
        .collect();
    assert_eq!(
        amounts,
        [
            (
                "2026-11-01".to_string(),
                Amount::of_cents(10000),
                ChargePeriod::Month
            ),
            (
                "2026-10-01".to_string(),
                Amount::of_cents(123_456),
                ChargePeriod::Year
            ),
            (
                "2026-09-01".to_string(),
                Amount::of_cents(9000),
                ChargePeriod::Month
            ),
        ]
    );
}

/// A name belongs to one charge whatever its accents and the case of its letters: a second charge
/// that has it is refused as a value, the first kept.
pub async fn refuses_a_charge_whose_name_another_has_whatever_its_accents_and_case<
    H: FixedChargesHarness,
>() {
    let harness = harness::<H>().await;
    let first = a_fixed_charge()
        .with_id(charge_id(1))
        .named("Électricité exemple")
        .with_amount(1, "2026-09-01", 5500, ChargePeriod::Month)
        .build();
    let second = a_fixed_charge()
        .with_id(charge_id(2))
        .named("ELECTRICITE EXEMPLE")
        .with_amount(2, "2026-09-01", 6000, ChargePeriod::Month)
        .build();

    let additions = in_a_unit(&harness, async |stores: &mut H::Stores| {
        let first = stores.add_fixed_charge(&first).await?;
        let second = stores.add_fixed_charge(&second).await?;
        Ok((first, second))
    })
    .await;

    assert_eq!(
        additions,
        (
            FixedChargeAddition::Added,
            FixedChargeAddition::NameAlreadyUsed
        )
    );
    assert_eq!(read(&harness).await, [first]);
}

/// A charge has one amount per day: a second one for a day that has one is refused as a value,
/// the first kept; one for another day is kept.
pub async fn refuses_a_second_amount_of_a_charge_on_a_day_that_has_one_and_keeps_the_first<
    H: FixedChargesHarness,
>() {
    let harness = harness::<H>().await;
    let charge = a_fixed_charge()
        .with_id(charge_id(1))
        .with_amount(1, "2026-09-01", 68000, ChargePeriod::Month)
        .build();
    let same_day = an_amount_of(charge_id(1), 2, "2026-09-01", 816_000, ChargePeriod::Year);
    let next_month = an_amount_of(charge_id(1), 3, "2026-10-01", 70000, ChargePeriod::Month);

    let additions = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_fixed_charge(&charge).await?;
        let same_day = stores.add_fixed_charge_amount(&same_day).await?;
        let next_month = stores.add_fixed_charge_amount(&next_month).await?;
        Ok((same_day, next_month))
    })
    .await;

    assert_eq!(
        additions,
        (
            FixedChargeAmountAddition::DateAlreadyHasAnAmount,
            FixedChargeAmountAddition::Added
        )
    );
    let expected = a_fixed_charge()
        .with_id(charge_id(1))
        .with_amount(1, "2026-09-01", 68000, ChargePeriod::Month)
        .with_amount(3, "2026-10-01", 70000, ChargePeriod::Month)
        .build();
    assert_eq!(read(&harness).await, [expected]);
}

/// An amount replaced or removed says so; one with an identifier no amount has says it was not,
/// and nothing changes.
pub async fn replaces_and_removes_an_amount_and_says_when_none_has_its_identifier<
    H: FixedChargesHarness,
>() {
    let harness = harness::<H>().await;
    let charge = a_fixed_charge()
        .with_id(charge_id(1))
        .with_amount(1, "2026-09-01", 9000, ChargePeriod::Month)
        .with_amount(2, "2026-11-01", 10000, ChargePeriod::Month)
        .build();
    let corrected = an_amount_of(charge_id(1), 2, "2026-11-01", 120_000, ChargePeriod::Year);
    let unknown = an_amount_of(charge_id(1), 9, "2026-12-01", 100, ChargePeriod::Month);

    let answers = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_fixed_charge(&charge).await?;
        Ok((
            stores.replace_fixed_charge_amount(&unknown).await?,
            stores.replace_fixed_charge_amount(&corrected).await?,
            stores.remove_fixed_charge_amount(an_amount_id(9)).await?,
            stores.remove_fixed_charge_amount(an_amount_id(1)).await?,
        ))
    })
    .await;

    assert_eq!(answers, (false, true, false, true));
    let expected = a_fixed_charge()
        .with_id(charge_id(1))
        .with_amount(2, "2026-11-01", 120_000, ChargePeriod::Year)
        .build();
    assert_eq!(read(&harness).await, [expected]);
}

/// The charge of an amount is read inside a unit by the amount's identifier, none for an amount
/// none has or removed (CPT-16.8).
pub async fn reads_the_charge_of_an_amount_inside_a_unit_none_once_it_is_removed<
    H: FixedChargesHarness,
>() {
    let harness = harness::<H>().await;
    let charge = a_fixed_charge()
        .with_id(charge_id(1))
        .with_amount(1, "2026-09-01", 9000, ChargePeriod::Month)
        .with_amount(2, "2026-11-01", 10000, ChargePeriod::Month)
        .build();

    let answers = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_fixed_charge(&charge).await?;
        let read = (
            stores.charge_of_amount_for_change(an_amount_id(2)).await?,
            stores.charge_of_amount_for_change(an_amount_id(9)).await?,
        );
        stores.remove_fixed_charge_amount(an_amount_id(2)).await?;
        Ok((
            read,
            stores.charge_of_amount_for_change(an_amount_id(2)).await?,
        ))
    })
    .await;

    assert_eq!(answers, ((Some(charge_id(1)), None), None));
}

/// A charge renamed keeps its amounts; a name another charge has, whatever its accents and case,
/// is refused as a value; its own name in another case is not another's; a charge none has says
/// so.
pub async fn renames_a_charge_unless_another_has_the_name_and_says_when_none_has_its_identifier<
    H: FixedChargesHarness,
>() {
    let harness = harness::<H>().await;
    let rent = a_fixed_charge()
        .with_id(charge_id(1))
        .named("Loyer exemple")
        .with_amount(1, "2026-09-01", 68000, ChargePeriod::Month)
        .build();
    let water = a_fixed_charge()
        .with_id(charge_id(2))
        .named("Eau exemple")
        .with_amount(2, "2026-09-01", 2200, ChargePeriod::Month)
        .build();
    let renamed_to = |charge: &FixedCharge, name: &str| accepted(charge.renamed(name)).0;
    let taken = renamed_to(&rent, "ÉAU EXEMPLE");
    let laboratory = renamed_to(&rent, "Loyer du laboratoire exemple");
    let its_own_in_capitals = renamed_to(&laboratory, "LOYER DU LABORATOIRE EXEMPLE");
    let unknown = a_fixed_charge().with_id(charge_id(3)).build();

    let renamings = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_fixed_charge(&rent).await?;
        stores.add_fixed_charge(&water).await?;
        Ok((
            stores.rename_fixed_charge(&unknown).await?,
            stores.rename_fixed_charge(&taken).await?,
            stores.rename_fixed_charge(&laboratory).await?,
            stores.rename_fixed_charge(&its_own_in_capitals).await?,
        ))
    })
    .await;

    assert_eq!(
        renamings,
        (
            FixedChargeRenaming::UnknownFixedCharge,
            FixedChargeRenaming::NameAlreadyUsed,
            FixedChargeRenaming::Renamed,
            FixedChargeRenaming::Renamed,
        )
    );
    assert_eq!(read(&harness).await, [its_own_in_capitals, water]);
}

/// A charge removed goes with every amount it has, its identifiers free again; one none has says
/// so.
pub async fn removes_a_charge_with_its_amounts_and_says_when_none_has_its_identifier<
    H: FixedChargesHarness,
>() {
    let harness = harness::<H>().await;
    let rent = a_fixed_charge()
        .with_id(charge_id(1))
        .with_amount(1, "2026-09-01", 68000, ChargePeriod::Month)
        .with_amount(2, "2027-01-01", 70000, ChargePeriod::Month)
        .build();
    let water = a_fixed_charge()
        .with_id(charge_id(2))
        .named("Eau exemple")
        .with_amount(3, "2026-09-01", 2200, ChargePeriod::Month)
        .build();

    let removals = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_fixed_charge(&rent).await?;
        stores.add_fixed_charge(&water).await?;
        Ok((
            stores.remove_fixed_charge(charge_id(3)).await?,
            stores.remove_fixed_charge(charge_id(1)).await?,
        ))
    })
    .await;

    assert_eq!(removals, (false, true));
    assert_eq!(read(&harness).await, std::slice::from_ref(&water));
    let again = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_fixed_charge(&rent).await
    })
    .await;
    assert_eq!(again, FixedChargeAddition::Added);
    assert_eq!(read(&harness).await, [rent, water]);
}

/// A unit that fails after it kept a charge and recorded its entry keeps neither.
pub async fn keeps_neither_a_charge_nor_an_entry_when_the_work_fails_after_both<
    H: FixedChargesHarness,
>() {
    let harness = harness::<H>().await;
    let charge = a_fixed_charge().with_id(charge_id(1)).build();

    let actor = the_person();
    let failed = harness
        .unit()
        .run(
            &actor,
            async |stores: &mut H::Stores, entries: &mut Entries| {
                stores.add_fixed_charge(&charge).await?;
                entries.record(an_example_write());
                Err::<Outcome<()>, _>(harness.a_failure())
            },
        )
        .await;

    assert!(matches!(failed, Err(WriteFailure::Failed(_))));
    assert_eq!(read(&harness).await, []);
    assert!(harness.recorded().await.is_empty());
}

// The charges written through their use cases.

/// AC3: a charge created with its first amount is read again as it was typed, and the journal
/// holds the creation of the charge with its name, then that of its amount with every field.
pub async fn creates_a_charge_with_its_first_amount_each_journaled_with_every_field<
    H: FixedChargesHarness,
>() {
    let harness = harness::<H>().await;

    let charge = accepted(
        created(
            &harness,
            (charge_id(1), 1),
            "  Assurance   exemple ",
            typed("2026-09-01", 57600, ChargePeriod::Year),
        )
        .await,
    );

    let expected = a_fixed_charge()
        .with_id(charge_id(1))
        .named("Assurance exemple")
        .with_amount(1, "2026-09-01", 57600, ChargePeriod::Year)
        .build();
    assert_eq!(charge, expected);
    assert_eq!(read(&harness).await, [expected]);
    assert_eq!(
        journaled(&harness).await,
        [
            charge_entry(
                charge_id(1),
                ChangeAction::Created,
                vec![FieldChange::created("name", json!("Assurance exemple"))]
            ),
            amount_entry(
                1,
                ChangeAction::Created,
                amount_fields(
                    FieldChange::created,
                    charge_id(1),
                    "2026-09-01",
                    euros("576", "1"),
                    "year"
                )
            ),
        ]
    );
}

/// AC3: a charge renamed is read again under its new name with its amounts, the journal holding
/// the name before and after; the name it had, as it is written, keeps and records nothing.
pub async fn renames_a_charge_journaled_before_and_after_and_records_nothing_for_the_name_it_had<
    H: FixedChargesHarness,
>() {
    let harness = harness::<H>().await;
    accepted(
        created(
            &harness,
            (charge_id(1), 1),
            "Loyer exemple",
            typed("2026-09-01", 68000, ChargePeriod::Month),
        )
        .await,
    );

    let same = accepted(renamed(&harness, charge_id(1), " Loyer  exemple").await);
    let laboratory =
        accepted(renamed(&harness, charge_id(1), "Loyer du laboratoire exemple").await);

    assert_eq!(same.name().value(), "Loyer exemple");
    let expected = a_fixed_charge()
        .with_id(charge_id(1))
        .named("Loyer du laboratoire exemple")
        .with_amount(1, "2026-09-01", 68000, ChargePeriod::Month)
        .build();
    assert_eq!(laboratory, expected);
    assert_eq!(read(&harness).await, [expected]);
    let entries = journaled(&harness).await;
    assert_eq!(entries.len(), 3);
    assert_eq!(
        entries[2],
        charge_entry(
            charge_id(1),
            ChangeAction::Changed,
            vec![FieldChange::changed(
                "name",
                json!("Loyer exemple"),
                json!("Loyer du laboratoire exemple")
            )]
        )
    );
}

/// AC3: an amount added, corrected and removed through their use cases is read again with the
/// change, the journal holding each amount with its value before and after.
pub async fn adds_corrects_and_removes_an_amount_each_journaled_before_and_after<
    H: FixedChargesHarness,
>() {
    let harness = harness::<H>().await;
    accepted(
        created(
            &harness,
            (charge_id(1), 1),
            "Banque et terminal exemple",
            typed("2026-09-01", 9000, ChargePeriod::Month),
        )
        .await,
    );

    let added = accepted(
        amount_added(
            &harness,
            charge_id(1),
            2,
            typed("2026-11-01", 10000, ChargePeriod::Month),
        )
        .await,
    );
    let after_the_addition = read(&harness).await;
    let corrected =
        accepted(amount_corrected(&harness, charge_id(1), 2, (120_000, ChargePeriod::Year)).await);
    let after_the_correction = read(&harness).await;
    let unchanged =
        accepted(amount_corrected(&harness, charge_id(1), 2, (120_000, ChargePeriod::Year)).await);
    accepted(amount_removed(&harness, charge_id(1), 1).await);

    let banque = || {
        a_fixed_charge()
            .with_id(charge_id(1))
            .named("Banque et terminal exemple")
    };
    assert_eq!(
        after_the_addition,
        [banque()
            .with_amount(1, "2026-09-01", 9000, ChargePeriod::Month)
            .with_amount(2, "2026-11-01", 10000, ChargePeriod::Month)
            .build()]
    );
    assert_eq!(added.amount(), &Amount::of_cents(10000));
    assert_eq!(
        (corrected.amount(), corrected.period(), corrected.date()),
        (
            &Amount::of_cents(120_000),
            ChargePeriod::Year,
            &day("2026-11-01")
        )
    );
    assert_eq!(unchanged, corrected);
    assert_eq!(
        after_the_correction,
        [banque()
            .with_amount(1, "2026-09-01", 9000, ChargePeriod::Month)
            .with_amount(2, "2026-11-01", 120_000, ChargePeriod::Year)
            .build()]
    );
    assert_eq!(
        read(&harness).await,
        [banque()
            .with_amount(2, "2026-11-01", 120_000, ChargePeriod::Year)
            .build()]
    );
    let entries = journaled(&harness).await;
    assert_eq!(
        entries[2..],
        [
            amount_entry(
                2,
                ChangeAction::Created,
                amount_fields(
                    FieldChange::created,
                    charge_id(1),
                    "2026-11-01",
                    euros("100", "1"),
                    "month"
                )
            ),
            amount_entry(
                2,
                ChangeAction::Changed,
                vec![
                    FieldChange::changed("amount", euros("100", "1"), euros("1200", "1")),
                    FieldChange::changed("period", json!("month"), json!("year")),
                ]
            ),
            amount_entry(
                1,
                ChangeAction::Deleted,
                amount_fields(
                    FieldChange::deleted,
                    charge_id(1),
                    "2026-09-01",
                    euros("90", "1"),
                    "month"
                )
            ),
        ]
    );
}

/// AC3: a charge deleted goes with its amounts, the journal holding the deletion of each amount,
/// from the latest, then of the charge, each with the value it had.
pub async fn deletes_a_charge_with_its_amounts_each_journaled_with_the_value_it_had<
    H: FixedChargesHarness,
>() {
    let harness = harness::<H>().await;
    accepted(
        created(
            &harness,
            (charge_id(1), 1),
            "Abonnements exemple",
            typed("2026-09-01", 3500, ChargePeriod::Month),
        )
        .await,
    );
    accepted(
        amount_added(
            &harness,
            charge_id(1),
            2,
            typed("2026-12-01", 0, ChargePeriod::Month),
        )
        .await,
    );

    accepted(deleted(&harness, charge_id(1)).await);

    assert_eq!(read(&harness).await, []);
    let entries = journaled(&harness).await;
    assert_eq!(
        entries[3..],
        [
            amount_entry(
                2,
                ChangeAction::Deleted,
                amount_fields(
                    FieldChange::deleted,
                    charge_id(1),
                    "2026-12-01",
                    euros("0", "1"),
                    "month"
                )
            ),
            amount_entry(
                1,
                ChangeAction::Deleted,
                amount_fields(
                    FieldChange::deleted,
                    charge_id(1),
                    "2026-09-01",
                    euros("35", "1"),
                    "month"
                )
            ),
            charge_entry(
                charge_id(1),
                ChangeAction::Deleted,
                vec![FieldChange::deleted("name", json!("Abonnements exemple"))]
            ),
        ]
    );
}

/// AC4: a name another charge has whatever its accents and case, a second amount on a day that
/// has one, an amount below zero, and the removal of the only amount of a charge are each refused
/// on its field, naming the rule, and nothing is written.
pub async fn refuses_a_name_taken_a_day_that_has_an_amount_an_amount_below_zero_and_the_only_amount_on_their_fields<
    H: FixedChargesHarness,
>() {
    let harness = harness::<H>().await;
    accepted(
        created(
            &harness,
            (charge_id(1), 1),
            "Électricité exemple",
            typed("2026-09-01", 5500, ChargePeriod::Month),
        )
        .await,
    );
    accepted(
        created(
            &harness,
            (charge_id(2), 2),
            "Eau exemple",
            typed("2026-09-01", 2200, ChargePeriod::Month),
        )
        .await,
    );
    let kept = read(&harness).await;
    let recorded = harness.recorded().await.len();
    let below_zero = || typed("2026-10-01", -1, ChargePeriod::Month);

    let refusals = [
        created(
            &harness,
            (charge_id(3), 3),
            "electricite EXEMPLE",
            typed("2026-09-01", 100, ChargePeriod::Month),
        )
        .await
        .map(|_| ()),
        renamed(&harness, charge_id(2), "ÉLECTRICITÉ exemple")
            .await
            .map(|_| ()),
        amount_added(
            &harness,
            charge_id(1),
            4,
            typed("2026-09-01", 6000, ChargePeriod::Year),
        )
        .await
        .map(|_| ()),
        amount_added(&harness, charge_id(1), 5, below_zero())
            .await
            .map(|_| ()),
        created(&harness, (charge_id(6), 6), "Gaz exemple", below_zero())
            .await
            .map(|_| ()),
        amount_corrected(&harness, charge_id(1), 1, (-1, ChargePeriod::Month))
            .await
            .map(|_| ()),
        amount_removed(&harness, charge_id(1), 1).await,
    ];

    let said: Vec<(Option<FixedChargeField>, String)> = refusals
        .into_iter()
        .map(|written| {
            let refusal = written.expect_err("a refused write");
            (refusal.outcome.field(), refusal.message)
        })
        .collect();
    let on = |field, message: &str| (Some(field), message.to_string());
    assert_eq!(
        said,
        [
            on(FixedChargeField::Name, NAME_ALREADY_USED_MESSAGE),
            on(FixedChargeField::Name, NAME_ALREADY_USED_MESSAGE),
            on(
                FixedChargeField::Date,
                &date_already_has_an_amount_message(&day("2026-09-01"))
            ),
            on(FixedChargeField::Amount, NEGATIVE_AMOUNT_MESSAGE),
            on(FixedChargeField::Amount, NEGATIVE_AMOUNT_MESSAGE),
            on(FixedChargeField::Amount, NEGATIVE_AMOUNT_MESSAGE),
            on(FixedChargeField::Amount, WITHOUT_AMOUNT_MESSAGE),
        ]
    );
    assert_eq!(read(&harness).await, kept);
    assert_eq!(harness.recorded().await.len(), recorded);
}

/// The tests of every case of this suite for a harness: `fixed_charges_contract!(Harness, #[test]
/// with at_once)` or `fixed_charges_contract!(Harness, #[tokio::test] async)`.
#[macro_export]
macro_rules! fixed_charges_contract {
    ($($form:tt)*) => {
        $crate::__profitability_contract_tests!(fixed_charges; [$($form)*];
            reads_no_fixed_charge_before_one_is_added,
            keeps_a_charge_with_its_amounts_from_the_latest_as_it_was_added,
            refuses_a_charge_whose_name_another_has_whatever_its_accents_and_case,
            refuses_a_second_amount_of_a_charge_on_a_day_that_has_one_and_keeps_the_first,
            replaces_and_removes_an_amount_and_says_when_none_has_its_identifier,
            reads_the_charge_of_an_amount_inside_a_unit_none_once_it_is_removed,
            renames_a_charge_unless_another_has_the_name_and_says_when_none_has_its_identifier,
            removes_a_charge_with_its_amounts_and_says_when_none_has_its_identifier,
            keeps_neither_a_charge_nor_an_entry_when_the_work_fails_after_both,
            creates_a_charge_with_its_first_amount_each_journaled_with_every_field,
            renames_a_charge_journaled_before_and_after_and_records_nothing_for_the_name_it_had,
            adds_corrects_and_removes_an_amount_each_journaled_before_and_after,
            deletes_a_charge_with_its_amounts_each_journaled_with_the_value_it_had,
            refuses_a_name_taken_a_day_that_has_an_amount_an_amount_below_zero_and_the_only_amount_on_their_fields,
        );
    };
}
