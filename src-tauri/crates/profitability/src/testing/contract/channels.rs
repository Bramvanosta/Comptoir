//! The contract of the channels: their repository and their read, and their writes with their
//! entries through the use cases (CPT-13.1). Examples of a fictional tea room.

use comptoir_journal::testing::TheseIds;
use comptoir_journal::{
    Actor, ChangeAction, Entries, FieldChange, ObjectChange, Outcome, WriteFailure, WriteUnit,
};
use comptoir_kernel::{Amount, Ratio, RatioWireForm, Refusal};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{ChannelsHarness, recorder};
use crate::testing::{a_channel, a_channel_id};
use crate::{
    CHANNEL_NAME_ALREADY_USED_MESSAGE, CHANNEL_OBJECT_KIND, ChangeChannelRequest, Channel,
    ChannelAddition, ChannelChange, ChannelField, ChannelOutcome, ChannelPorts, ChannelReading,
    ChannelReplacement, ChannelRepository, ChannelWithIdsPorts, CreateChannelRequest,
    FLAT_AMOUNT_MESSAGE, TARGET_MARGIN_RATE_MESSAGE, VAT_RATE_MESSAGE, change_channel,
    create_channel, read_channels,
};

type Written<T> = Result<T, Refusal<ChannelOutcome>>;
type Entry = (String, String, ChangeAction, Vec<FieldChange>);

fn whole(number: i64) -> Ratio {
    Ratio::of(number, 1)
}

/// A number as the change journal keeps a ratio, its exact fraction written in full.
fn ratio(numerator: &str, denominator: &str) -> Value {
    json!({ "numerator": numerator, "denominator": denominator })
}

/// The person at the station, who types the channels.
fn the_person() -> Actor {
    Actor::Person
}

async fn harness<H: ChannelsHarness>() -> H {
    H::new(recorder()).await
}

/// Every channel kept, in the order the read promises: that of their creation.
async fn channels<H: ChannelsHarness>(harness: &H) -> Vec<Channel> {
    let listed = harness.unit().list_channels().await;
    listed.unwrap_or_else(|e| panic!("the channels: {e}"))
}

/// What a unit of a case of the repository records, since a unit keeps no write without one.
fn an_example_write() -> ObjectChange {
    ObjectChange {
        object_kind: CHANNEL_OBJECT_KIND.to_string(),
        object_id: a_channel_id(1).to_string(),
        action: ChangeAction::Changed,
        fields: vec![FieldChange::changed("example", json!(0), json!(1))],
    }
}

/// Runs a work of the store in a unit that commits it with the example entry.
async fn in_a_unit<H: ChannelsHarness, R>(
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
async fn journaled<H: ChannelsHarness>(harness: &H) -> Vec<Entry> {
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

fn channel_entry(number: u16, action: ChangeAction, fields: Vec<FieldChange>) -> Entry {
    let id = a_channel_id(number).to_string();
    (CHANNEL_OBJECT_KIND.to_string(), id, action, fields)
}

async fn created<H: ChannelsHarness>(harness: &H, number: u16, name: &str) -> Written<Channel> {
    let ids = TheseIds::new([Uuid::from(a_channel_id(number))]);
    let ports = ChannelWithIdsPorts {
        writes: harness.unit(),
        ids: &ids,
    };
    let request = CreateChannelRequest {
        name: name.to_string(),
        actor: the_person(),
    };
    create_channel(ports, request)
        .await
        .unwrap_or_else(|e| panic!("the channel created: {e}"))
}

async fn changed<H: ChannelsHarness>(
    harness: &H,
    number: u16,
    change: ChannelChange,
) -> Written<Channel> {
    let ports = ChannelPorts {
        writes: harness.unit(),
    };
    let request = ChangeChannelRequest {
        id: a_channel_id(number),
        change,
        actor: the_person(),
    };
    change_channel(ports, request)
        .await
        .unwrap_or_else(|e| panic!("the channel changed: {e}"))
}

fn accepted<T>(written: Written<T>) -> T {
    written.unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

// The repository of the channels.

/// No channel is kept before one is added, read outside a unit as for a change.
pub async fn reads_no_channel_before_one_is_added<H: ChannelsHarness>() {
    let harness = harness::<H>().await;

    assert_eq!(channels(&harness).await, []);
    let for_a_change = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.find_channel_for_change(a_channel_id(1)).await
    })
    .await;
    assert_eq!(for_a_change, None);
}

/// Keeps channels, their settings typed or not, a rate and an amount with a fraction exact, and
/// reads them back in the order they were added, whatever their names and their identifiers,
/// outside a unit as for a change.
pub async fn keeps_channels_in_the_order_they_were_added_whatever_their_names_and_identifiers<
    H: ChannelsHarness,
>() {
    let harness = harness::<H>().await;
    let tea_room = a_channel()
        .with_id(a_channel_id(9))
        .named("Salon de thé")
        .with_vat_rate(whole(10))
        .build();
    let market = a_channel()
        .with_id(a_channel_id(2))
        .named("Marché")
        .with_vat_rate(Ratio::of(11, 2))
        .with_flat_amount(Amount::of_euros(Ratio::of(3, 20)))
        .aiming_at(Ratio::of(355, 10))
        .build();
    let event = a_channel()
        .with_id(a_channel_id(5))
        .named("Événement")
        .build();

    let additions = in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok([
            stores.add_channel(&tea_room).await?,
            stores.add_channel(&market).await?,
            stores.add_channel(&event).await?,
        ])
    })
    .await;

    assert_eq!(additions, [ChannelAddition::Added; 3]);
    let every_one = [tea_room, market.clone(), event];
    assert_eq!(channels(&harness).await, every_one);
    let for_a_change = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.find_channel_for_change(a_channel_id(2)).await
    })
    .await;
    assert_eq!(for_a_change, Some(market));
}

/// A ratio of forty digits above and below, the most a table keeps, in lowest terms.
pub fn of_forty_digits(numerator: &str, denominator: &str) -> Ratio {
    let wire = RatioWireForm {
        numerator: numerator.to_string(),
        denominator: denominator.to_string(),
    };
    let ratio = wire
        .read()
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(RatioWireForm::of(&ratio), wire, "a ratio in lowest terms");
    ratio
}

/// AC2 of CPT-13.7: a default VAT rate, a flat amount and a target of forty digits above and
/// below are kept and read back exactly, as they were written.
pub async fn keeps_rates_and_an_amount_of_forty_digits_above_and_below_exactly<
    H: ChannelsHarness,
>() {
    let harness = harness::<H>().await;
    let vat_rate = of_forty_digits(
        &format!("1{}1", "0".repeat(38)),
        &format!("1{}2", "0".repeat(38)),
    );
    let flat_amount = of_forty_digits(&"9".repeat(40), &format!("5{}", "0".repeat(39)));
    let target = of_forty_digits(
        &format!("3{}1", "0".repeat(38)),
        &format!("7{}", "0".repeat(39)),
    );
    let market = a_channel()
        .named("Marché")
        .with_vat_rate(vat_rate.clone())
        .with_flat_amount(Amount::of_euros(flat_amount.clone()))
        .aiming_at(target.clone())
        .build();

    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_channel(&market).await
    })
    .await;

    let read = channels(&harness).await;
    assert_eq!(read, [market]);
    let wire = |ratio: Option<&Ratio>| ratio.map(RatioWireForm::of);
    assert_eq!(wire(read[0].default_vat_rate()), wire(Some(&vat_rate)));
    assert_eq!(
        wire(read[0].flat_amount_per_piece().map(Amount::euros)),
        wire(Some(&flat_amount))
    );
    assert_eq!(wire(read[0].target_margin_rate()), wire(Some(&target)));
}

/// A name belongs to one channel whatever its accents and the case of its letters: a second
/// channel that has it is refused as a value, the first kept.
pub async fn refuses_a_channel_whose_name_another_has_whatever_its_accents_and_case<
    H: ChannelsHarness,
>() {
    let harness = harness::<H>().await;
    let market = a_channel().named("Marché").build();
    let same_name = a_channel().with_id(a_channel_id(2)).named("MARCHE").build();

    let additions = in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok((
            stores.add_channel(&market).await?,
            stores.add_channel(&same_name).await?,
        ))
    })
    .await;

    let refused = ChannelAddition::NameAlreadyUsed;
    assert_eq!(additions, (ChannelAddition::Added, refused));
    assert_eq!(channels(&harness).await, [market]);
}

/// A channel replaced keeps its place among the channels, with its name and its settings, a
/// setting emptied included; a name another channel has, whatever its accents and case, is
/// refused as a value; its own name in another case is not another's; a channel none has says so.
pub async fn replaces_a_channel_in_its_place_unless_another_has_the_name_and_says_when_none_has_its_identifier<
    H: ChannelsHarness,
>() {
    let harness = harness::<H>().await;
    let market = a_channel()
        .named("Marché")
        .with_vat_rate(Ratio::of(11, 2))
        .build();
    let order = a_channel()
        .with_id(a_channel_id(2))
        .named("Commande")
        .build();
    let as_the_order = a_channel().named("commande").build();
    let unknown = a_channel()
        .with_id(a_channel_id(9))
        .named("Traiteur")
        .build();
    let after = a_channel()
        .named("MARCHÉ")
        .with_flat_amount(Amount::of_cents(15))
        .aiming_at(whole(35))
        .build();

    let answers = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_channel(&market).await?;
        stores.add_channel(&order).await?;
        Ok([
            stores.replace_channel(&as_the_order).await?,
            stores.replace_channel(&unknown).await?,
            stores.replace_channel(&after).await?,
        ])
    })
    .await;

    assert_eq!(
        answers,
        [
            ChannelReplacement::NameAlreadyUsed,
            ChannelReplacement::UnknownChannel,
            ChannelReplacement::Replaced,
        ]
    );
    assert_eq!(channels(&harness).await, [after, order]);
}

/// A unit that fails after it kept a channel and recorded its entry keeps neither.
pub async fn keeps_neither_a_channel_nor_an_entry_when_the_work_fails_after_both<
    H: ChannelsHarness,
>() {
    let harness = harness::<H>().await;
    let market = a_channel().build();

    let actor = the_person();
    let failed = harness
        .unit()
        .run(
            &actor,
            async |stores: &mut H::Stores, entries: &mut Entries| {
                stores.add_channel(&market).await?;
                entries.record(an_example_write());
                Err::<Outcome<()>, _>(harness.a_failure())
            },
        )
        .await;

    assert!(matches!(failed, Err(WriteFailure::Failed(_))));
    assert_eq!(channels(&harness).await, []);
    assert!(harness.recorded().await.is_empty());
}

// The channels written through their use cases.

/// AC1: a channel created by its name, then given its settings, is read again with them, the
/// journal holding its creation with every field, those not typed as `null`, and its change with
/// each value before and after.
pub async fn creates_a_channel_by_its_name_and_changes_its_settings_journaled_before_and_after<
    H: ChannelsHarness,
>() {
    let harness = harness::<H>().await;
    accepted(created(&harness, 1, "Marché").await);

    let settings = ChannelChange {
        default_vat_rate: Some(Some(Ratio::of(11, 2))),
        flat_amount_per_piece: Some(Some(Amount::of_cents(15))),
        target_margin_rate: Some(Some(whole(35))),
        ..ChannelChange::default()
    };
    let after = accepted(changed(&harness, 1, settings).await);

    let expected = a_channel()
        .named("Marché")
        .with_vat_rate(Ratio::of(11, 2))
        .with_flat_amount(Amount::of_cents(15))
        .aiming_at(whole(35))
        .build();
    assert_eq!(after, expected);
    let read = read_channels(harness.unit()).await;
    assert_eq!(
        read.unwrap_or_else(|e| panic!("the channels: {e}")),
        [expected]
    );
    assert_eq!(
        journaled(&harness).await,
        [
            channel_entry(
                1,
                ChangeAction::Created,
                vec![
                    FieldChange::created("name", json!("Marché")),
                    FieldChange::created("defaultVatRate", Value::Null),
                    FieldChange::created("flatAmountPerPiece", Value::Null),
                    FieldChange::created("targetMarginRate", Value::Null),
                ]
            ),
            channel_entry(
                1,
                ChangeAction::Changed,
                vec![
                    FieldChange::changed("defaultVatRate", Value::Null, ratio("11", "2")),
                    FieldChange::changed("flatAmountPerPiece", Value::Null, ratio("3", "20")),
                    FieldChange::changed("targetMarginRate", Value::Null, ratio("35", "1")),
                ]
            ),
        ]
    );
}

/// AC2: a rate below 0 % or of 100 % or more, a flat amount below zero, an empty name and a name
/// another channel has whatever its accents and case are each refused on its field, naming the
/// rule, created or changed, and nothing is written.
pub async fn refuses_a_rate_or_an_amount_out_of_bounds_and_a_name_empty_or_taken_on_their_fields<
    H: ChannelsHarness,
>() {
    let harness = harness::<H>().await;
    accepted(created(&harness, 1, "Marché").await);
    accepted(created(&harness, 2, "Commande").await);
    let kept = channels(&harness).await;
    let recorded = harness.recorded().await.len();
    let vat = |rate| ChannelChange {
        default_vat_rate: Some(Some(rate)),
        ..ChannelChange::default()
    };
    let target = |rate| ChannelChange {
        target_margin_rate: Some(Some(rate)),
        ..ChannelChange::default()
    };
    let flat = ChannelChange {
        flat_amount_per_piece: Some(Some(Amount::of_cents(-1))),
        ..ChannelChange::default()
    };
    let renamed = |name: &str| ChannelChange {
        name: Some(name.to_string()),
        ..ChannelChange::default()
    };

    let refusals: Vec<Written<Channel>> = vec![
        changed(&harness, 1, vat(Ratio::of(-1, 10))).await,
        changed(&harness, 1, vat(whole(100))).await,
        changed(&harness, 1, target(whole(-1))).await,
        changed(&harness, 1, target(Ratio::of(1001, 10))).await,
        changed(&harness, 1, flat).await,
        created(&harness, 3, " ").await,
        changed(&harness, 1, renamed("")).await,
        created(&harness, 3, "marche").await,
        changed(&harness, 2, renamed("MARCHE")).await,
    ];

    let said: Vec<(Option<ChannelField>, String)> = refusals
        .into_iter()
        .map(|written| {
            let refusal = written.expect_err("a refused write");
            (refusal.outcome.field(), refusal.message)
        })
        .collect();
    let on = |field, message: &str| (Some(field), message.to_string());
    let vat_rate = on(ChannelField::DefaultVatRate, VAT_RATE_MESSAGE);
    let margin = on(ChannelField::TargetMarginRate, TARGET_MARGIN_RATE_MESSAGE);
    let name_taken = on(ChannelField::Name, CHANNEL_NAME_ALREADY_USED_MESSAGE);
    let field_of = |(field, _): &(Option<ChannelField>, String)| *field;
    assert_eq!(said[..2], [vat_rate.clone(), vat_rate]);
    assert_eq!(said[2..4], [margin.clone(), margin]);
    assert_eq!(
        said[4],
        on(ChannelField::FlatAmountPerPiece, FLAT_AMOUNT_MESSAGE)
    );
    assert_eq!(
        said[5..7].iter().map(field_of).collect::<Vec<_>>(),
        [Some(ChannelField::Name); 2]
    );
    assert_eq!(said[7..], [name_taken.clone(), name_taken]);
    assert_eq!(channels(&harness).await, kept);
    assert_eq!(harness.recorded().await.len(), recorded);
}

/// AC4: a change to the values a channel has, however they are written, keeps and records
/// nothing, while a name in other capitals is a change; a write whose entry the journal refuses
/// keeps neither the channel nor its entry.
pub async fn records_nothing_for_what_a_channel_has_and_keeps_nothing_when_the_entry_is_refused<
    H: ChannelsHarness,
>() {
    let harness = harness::<H>().await;
    accepted(created(&harness, 1, "Marché").await);
    let settings = |rate| ChannelChange {
        name: Some("Marché".to_string()),
        target_margin_rate: Some(Some(rate)),
        ..ChannelChange::default()
    };
    accepted(changed(&harness, 1, settings(whole(35))).await);
    let entries = harness.recorded().await.len();

    accepted(changed(&harness, 1, settings(Ratio::of(70, 2))).await);
    accepted(changed(&harness, 1, ChannelChange::default()).await);

    assert_eq!(harness.recorded().await.len(), entries);
    let nameless = Actor::Assistant {
        name: "  ".to_string(),
    };
    let ids = TheseIds::new([Uuid::from(a_channel_id(2))]);
    let creating = create_channel(
        ChannelWithIdsPorts {
            writes: harness.unit(),
            ids: &ids,
        },
        CreateChannelRequest {
            name: "Commande".to_string(),
            actor: nameless.clone(),
        },
    )
    .await;
    let changing = change_channel(
        ChannelPorts {
            writes: harness.unit(),
        },
        ChangeChannelRequest {
            id: a_channel_id(1),
            change: ChannelChange {
                name: Some("MARCHÉ".to_string()),
                ..ChannelChange::default()
            },
            actor: nameless,
        },
    )
    .await;
    assert!(matches!(creating, Err(WriteFailure::Refused(_))));
    assert!(matches!(changing, Err(WriteFailure::Refused(_))));
    let in_capitals = ChannelChange {
        name: Some("MARCHÉ".to_string()),
        ..ChannelChange::default()
    };
    let in_capitals = accepted(changed(&harness, 1, in_capitals).await);

    let expected = a_channel().named("MARCHÉ").aiming_at(whole(35)).build();
    assert_eq!(in_capitals, expected);
    assert_eq!(channels(&harness).await, [expected]);
    assert_eq!(
        journaled(&harness).await[entries..],
        [channel_entry(
            1,
            ChangeAction::Changed,
            vec![FieldChange::changed(
                "name",
                json!("Marché"),
                json!("MARCHÉ")
            )]
        )]
    );
}

/// The tests of every case of this suite for a harness: `channels_contract!(Harness, #[test]
/// with at_once)` or `channels_contract!(Harness, #[tokio::test] async)`.
#[macro_export]
macro_rules! channels_contract {
    ($($form:tt)*) => {
        $crate::__profitability_contract_tests!(channels; [$($form)*];
            reads_no_channel_before_one_is_added,
            keeps_channels_in_the_order_they_were_added_whatever_their_names_and_identifiers,
            keeps_rates_and_an_amount_of_forty_digits_above_and_below_exactly,
            refuses_a_channel_whose_name_another_has_whatever_its_accents_and_case,
            replaces_a_channel_in_its_place_unless_another_has_the_name_and_says_when_none_has_its_identifier,
            keeps_neither_a_channel_nor_an_entry_when_the_work_fails_after_both,
            creates_a_channel_by_its_name_and_changes_its_settings_journaled_before_and_after,
            refuses_a_rate_or_an_amount_out_of_bounds_and_a_name_empty_or_taken_on_their_fields,
            records_nothing_for_what_a_channel_has_and_keeps_nothing_when_the_entry_is_refused,
        );
    };
}
