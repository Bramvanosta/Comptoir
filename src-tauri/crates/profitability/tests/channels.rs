//! The use cases of the channels in memory (CPT-13.1 AC1 to AC4): a channel created by its name,
//! then given its settings, read again with them and journaled before and after; a setting, an
//! empty name or a name taken refused on its field, writing nothing; the channels read in the
//! order they were created; and a change that changes nothing, or a write whose entry is refused,
//! keeping and recording nothing. Examples of a fictional tea room.

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{
    FixedClock, IdsInOrder, InMemoryFailure, InMemoryWriteUnit, TheseIds, at_once,
};
use comptoir_journal::{
    Actor, ChangeAction, ChangeRecorder, EntryOutcome, FieldChange, WriteFailure,
};
use comptoir_kernel::{Amount, Ratio, Refusal};
use comptoir_profitability::testing::{InMemoryChannels, a_channel, a_channel_id};
use comptoir_profitability::{
    CHANNEL_NAME_ALREADY_USED_MESSAGE, CHANNEL_OBJECT_KIND, ChangeChannelRequest, Channel,
    ChannelChange, ChannelField, ChannelOutcome, ChannelPorts, ChannelWithIdsPorts,
    CreateChannelRequest, FLAT_AMOUNT_MESSAGE, TARGET_MARGIN_RATE_MESSAGE, VAT_RATE_MESSAGE,
    change_channel, create_channel, read_channels, unknown_channel_message,
};
use serde_json::{Value, json};
use uuid::Uuid;

type Unit = InMemoryWriteUnit<InMemoryChannels>;
type Written<T> = Result<T, Refusal<ChannelOutcome>>;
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
    InMemoryWriteUnit::new(InMemoryChannels::default(), recorder)
}

fn accepted<T>(written: Written<T>) -> T {
    written.unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

fn create_by(
    unit: &Unit,
    actor: Actor,
    number: u16,
    name: &str,
) -> Result<Written<Channel>, WriteFailure<InMemoryFailure>> {
    let ids = TheseIds::new([Uuid::from(a_channel_id(number))]);
    let ports = ChannelWithIdsPorts {
        writes: unit,
        ids: &ids,
    };
    let request = CreateChannelRequest {
        name: name.to_string(),
        actor,
    };
    at_once(create_channel(ports, request))
}

fn change_by(
    unit: &Unit,
    actor: Actor,
    number: u16,
    change: ChannelChange,
) -> Result<Written<Channel>, WriteFailure<InMemoryFailure>> {
    let request = ChangeChannelRequest {
        id: a_channel_id(number),
        change,
        actor,
    };
    at_once(change_channel(ChannelPorts { writes: unit }, request))
}

fn create(unit: &Unit, number: u16, name: &str) -> Written<Channel> {
    create_by(unit, Actor::Person, number, name).unwrap_or_else(|e| panic!("the unit: {e}"))
}

fn change(unit: &Unit, number: u16, change: ChannelChange) -> Written<Channel> {
    change_by(unit, Actor::Person, number, change).unwrap_or_else(|e| panic!("the unit: {e}"))
}

/// Every channel read again through its read, in the order they were created.
fn read(unit: &Unit) -> Vec<Channel> {
    at_once(read_channels(unit)).unwrap_or_else(|e| panic!("the channels: {e}"))
}

/// Each entry kept: its kind, its object, its action and its fields.
fn entries(unit: &Unit) -> Vec<Entry> {
    unit.recorded()
        .into_iter()
        .map(|recorded| {
            (
                recorded.entry.object_kind().to_string(),
                recorded.entry.object_id().to_string(),
                recorded.entry.action(),
                recorded.entry.fields().to_vec(),
            )
        })
        .collect()
}

fn ratio(numerator: &str, denominator: &str) -> Value {
    json!({ "numerator": numerator, "denominator": denominator })
}

/// The settings of "Marché" in the mockup: 5,5 % of VAT, 0,15 € per piece and a target of 35 %.
fn the_settings_of_the_market() -> ChannelChange {
    ChannelChange {
        default_vat_rate: Some(Some(Ratio::of(55, 10))),
        flat_amount_per_piece: Some(Some(Amount::parse("0,15").expect("an amount"))),
        target_margin_rate: Some(Some(whole(35))),
        ..ChannelChange::default()
    }
}

fn renamed(name: &str) -> ChannelChange {
    ChannelChange {
        name: Some(name.to_string()),
        ..ChannelChange::default()
    }
}

#[test]
fn ac1_marche_created_by_its_name_then_given_its_settings_holds_them_exactly_and_the_journal_holds_each_value_before_and_after()
 {
    let unit = a_unit();

    let created = accepted(create(&unit, 1, "Marché"));
    let changed = accepted(change(&unit, 1, the_settings_of_the_market()));

    assert_eq!(created, a_channel().named("Marché").build());
    let [market] = read(&unit).try_into().expect("one channel");
    assert_eq!(market, changed);
    assert_eq!(market.name().value(), "Marché");
    assert_eq!(market.default_vat_rate(), Some(&Ratio::of(11, 2)));
    assert_eq!(
        market.flat_amount_per_piece(),
        Some(&Amount::of_euros(Ratio::of(3, 20)))
    );
    assert_eq!(market.target_margin_rate(), Some(&whole(35)));
    let id = a_channel_id(1).to_string();
    let kind = CHANNEL_OBJECT_KIND.to_string();
    assert_eq!(
        entries(&unit),
        [
            (
                kind.clone(),
                id.clone(),
                ChangeAction::Created,
                vec![
                    FieldChange::created("name", json!("Marché")),
                    FieldChange::created("defaultVatRate", Value::Null),
                    FieldChange::created("flatAmountPerPiece", Value::Null),
                    FieldChange::created("targetMarginRate", Value::Null),
                ]
            ),
            (
                kind,
                id,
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

#[test]
fn ac1_a_setting_emptied_or_changed_and_a_name_changed_are_journaled_with_the_value_before_and_after()
 {
    let unit = a_unit();
    accepted(create(&unit, 1, "Marché"));
    accepted(change(&unit, 1, the_settings_of_the_market()));
    let recorded = unit.recorded().len();

    let emptied = ChannelChange {
        flat_amount_per_piece: Some(None),
        target_margin_rate: Some(Some(whole(40))),
        ..renamed("Marché du samedi")
    };
    let after = accepted(change(&unit, 1, emptied));

    assert_eq!(
        after,
        a_channel()
            .named("Marché du samedi")
            .with_vat_rate(Ratio::of(11, 2))
            .aiming_at(whole(40))
            .build()
    );
    assert_eq!(
        entries(&unit)[recorded..],
        [(
            CHANNEL_OBJECT_KIND.to_string(),
            a_channel_id(1).to_string(),
            ChangeAction::Changed,
            vec![
                FieldChange::changed("name", json!("Marché"), json!("Marché du samedi")),
                FieldChange::changed("flatAmountPerPiece", ratio("3", "20"), Value::Null),
                FieldChange::changed("targetMarginRate", ratio("35", "1"), ratio("40", "1")),
            ]
        )]
    );
}

#[test]
fn ac2_a_rate_or_an_amount_out_of_bounds_an_empty_name_or_a_name_folded_like_another_is_refused_on_its_field_and_nothing_is_kept()
 {
    let unit = a_unit();
    accepted(create(&unit, 1, "Marché"));
    accepted(create(&unit, 2, "Commande"));
    let kept = read(&unit);
    let recorded = unit.recorded().len();
    let vat = |rate| ChannelChange {
        default_vat_rate: Some(Some(rate)),
        ..ChannelChange::default()
    };
    let target = |rate| ChannelChange {
        target_margin_rate: Some(Some(rate)),
        ..ChannelChange::default()
    };
    let flat = |cents: i64| ChannelChange {
        flat_amount_per_piece: Some(Some(Amount::of_cents(cents))),
        ..ChannelChange::default()
    };

    let refusals: Vec<(Written<Channel>, ChannelField, &str)> = vec![
        (
            change(&unit, 1, vat(Ratio::of(-1, 2))),
            ChannelField::DefaultVatRate,
            VAT_RATE_MESSAGE,
        ),
        (
            change(&unit, 1, vat(whole(100))),
            ChannelField::DefaultVatRate,
            VAT_RATE_MESSAGE,
        ),
        (
            change(&unit, 1, target(whole(-5))),
            ChannelField::TargetMarginRate,
            TARGET_MARGIN_RATE_MESSAGE,
        ),
        (
            change(&unit, 1, target(Ratio::of(201, 2))),
            ChannelField::TargetMarginRate,
            TARGET_MARGIN_RATE_MESSAGE,
        ),
        (
            change(&unit, 1, flat(-15)),
            ChannelField::FlatAmountPerPiece,
            FLAT_AMOUNT_MESSAGE,
        ),
        (
            create(&unit, 3, "marche"),
            ChannelField::Name,
            CHANNEL_NAME_ALREADY_USED_MESSAGE,
        ),
        (
            change(&unit, 2, renamed("MARCHE")),
            ChannelField::Name,
            CHANNEL_NAME_ALREADY_USED_MESSAGE,
        ),
    ];

    for (written, field, message) in refusals {
        let refusal = written.expect_err("a refused write");
        assert_eq!(refusal.outcome.field(), Some(field));
        assert_eq!(refusal.message, message);
    }
    for empty in [create(&unit, 3, ""), change(&unit, 1, renamed("  "))] {
        let refusal = empty.expect_err("a refused name");
        assert_eq!(refusal.outcome, ChannelOutcome::InvalidName);
        assert_eq!(refusal.outcome.field(), Some(ChannelField::Name));
        assert_eq!(
            refusal.message,
            "the name of a channel is empty: expected 1 to 120 characters"
        );
    }
    let unknown = change(&unit, 9, the_settings_of_the_market()).expect_err("an unknown channel");
    assert_eq!(unknown.outcome, ChannelOutcome::UnknownChannel);
    assert_eq!(unknown.message, unknown_channel_message(a_channel_id(9)));
    assert_eq!(read(&unit), kept);
    assert_eq!(unit.recorded().len(), recorded);
}

#[test]
fn ac3_the_four_channels_of_the_example_data_created_in_their_order_are_listed_in_that_order_whatever_their_names()
 {
    let unit = a_unit();

    for (number, name) in [
        (7, "Salon de thé"),
        (3, "Commande"),
        (5, "Marché"),
        (1, "Événement"),
    ] {
        accepted(create(&unit, number, name));
    }
    accepted(change(&unit, 7, renamed("Salon de thé et jardin")));

    let names: Vec<String> = read(&unit)
        .iter()
        .map(|channel| channel.name().value().to_string())
        .collect();
    assert_eq!(
        names,
        ["Salon de thé et jardin", "Commande", "Marché", "Événement"]
    );
}

#[test]
fn ac4_a_change_that_changes_nothing_however_it_is_written_records_no_entry() {
    let unit = a_unit();
    accepted(create(&unit, 1, "Marché"));
    accepted(change(&unit, 1, the_settings_of_the_market()));
    let recorded = unit.recorded().len();
    let kept = read(&unit);

    let same = ChannelChange {
        default_vat_rate: Some(Some(Ratio::of(11, 2))),
        flat_amount_per_piece: Some(Some(Amount::of_euros(Ratio::of(15, 100)))),
        target_margin_rate: Some(Some(Ratio::of(70, 2))),
        ..renamed("Marché")
    };
    let unchanged = accepted(change(&unit, 1, same));
    let nothing = accepted(change(&unit, 1, ChannelChange::default()));

    assert_eq!([unchanged, nothing], [kept[0].clone(), kept[0].clone()]);
    assert_eq!(read(&unit), kept);
    assert_eq!(unit.recorded().len(), recorded);
}

#[test]
fn ac4_a_write_whose_entry_is_refused_keeps_neither_the_channel_nor_its_entry() {
    let unit = a_unit();
    accepted(create(&unit, 1, "Marché"));
    let kept = read(&unit);
    let recorded = unit.recorded().len();
    let nameless = || Actor::Assistant {
        name: "  ".to_string(),
    };

    let creating = create_by(&unit, nameless(), 2, "Commande");
    let changing = change_by(&unit, nameless(), 1, the_settings_of_the_market());

    for written in [creating, changing] {
        let Err(WriteFailure::Refused(refusal)) = written else {
            panic!("the write was not refused its entry: {written:?}");
        };
        assert_eq!(refusal.outcome, EntryOutcome::EmptyText);
    }
    assert_eq!(read(&unit), kept);
    assert_eq!(unit.recorded().len(), recorded);
}

#[test]
fn a_channel_is_created_and_changed_by_the_actor_of_the_caller() {
    let unit = a_unit();
    let assistant = Actor::Assistant {
        name: "Assistant exemple".to_string(),
    };

    create_by(&unit, Actor::Person, 1, "Marché")
        .expect("the unit")
        .expect("a channel");
    change_by(&unit, assistant.clone(), 1, the_settings_of_the_market())
        .expect("the unit")
        .expect("a channel");

    let actors: Vec<Actor> = unit
        .recorded()
        .iter()
        .map(|recorded| recorded.entry.actor().clone())
        .collect();
    assert_eq!(actors, [Actor::Person, assistant]);
}
