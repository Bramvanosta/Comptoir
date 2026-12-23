//! The contract of the venue: its repository and its read, and its writes with their entries,
//! made by the core and changed through the use cases (CPT-12.5 AC1 to AC3), its logo and its
//! colour (CPT-27.25 AC1 and AC2). Examples of a fictional tea room.

use comptoir_journal::{
    Actor, ChangeAction, Entries, FieldChange, ObjectChange, Outcome, WriteFailure, WriteUnit,
};
use comptoir_kernel::{Refusal, TimeZone};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{VenueHarness, recorder};
use crate::testing::a_venue;
use crate::{
    ChangeVenueOutcome, ChangeVenuePorts, ChangeVenueRequest, MakeVenuePorts, MakeVenueRequest,
    NO_VENUE_MESSAGE, SAID_OF_AN_UNKNOWN_COLOUR, SAID_OF_AN_UNKNOWN_TIME_ZONE, VENUE_OBJECT_KIND,
    Venue, VenueAddition, VenueChange, VenueChanging, VenueColour, VenueField, VenueId,
    VenueMaking, VenueReading, VenueRepository, change_the_venue, make_the_venue,
    said_of_an_unknown_icon,
};

fn venue_id() -> VenueId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0e11).into()
}

fn zone(name: &str) -> TimeZone {
    TimeZone::parse(name).unwrap_or_else(|refusal| panic!("{name}: {}", refusal.message))
}

/// The system that makes the venue, as the app crate names it at the opening of a database.
fn the_system() -> Actor {
    Actor::System {
        name: "opening".to_string(),
    }
}

/// The person at the station, who changes the venue.
fn the_person() -> Actor {
    Actor::Person
}

async fn harness<H: VenueHarness>() -> H {
    H::new(recorder()).await
}

async fn read<H: VenueHarness>(harness: &H) -> Option<Venue> {
    harness
        .unit()
        .find_venue()
        .await
        .unwrap_or_else(|e| panic!("the venue: {e}"))
}

async fn made_in<H: VenueHarness>(harness: &H, time_zone: &str) -> VenueMaking {
    let ports = MakeVenuePorts {
        writes: harness.unit(),
    };
    let request = MakeVenueRequest {
        id: venue_id(),
        time_zone: zone(time_zone),
        actor: the_system(),
    };
    make_the_venue(ports, request)
        .await
        .unwrap_or_else(|e| panic!("the venue made: {e}"))
}

async fn changed<H: VenueHarness>(
    harness: &H,
    change: VenueChange,
) -> Result<VenueChanging, Refusal<ChangeVenueOutcome>> {
    let ports = ChangeVenuePorts {
        writes: harness.unit(),
    };
    let request = ChangeVenueRequest {
        change,
        actor: the_person(),
    };
    change_the_venue(ports, request)
        .await
        .unwrap_or_else(|e| panic!("the venue changed: {e}"))
}

/// Each entry kept: its actor, its action and its fields, in the order of their recording.
async fn journaled<H: VenueHarness>(harness: &H) -> Vec<(Actor, ChangeAction, Vec<FieldChange>)> {
    let recorded = harness.recorded().await;
    recorded
        .into_iter()
        .map(|r| {
            assert_eq!(r.entry.object_kind(), VENUE_OBJECT_KIND);
            assert_eq!(r.entry.object_id(), venue_id().to_string());
            (
                r.entry.actor().clone(),
                r.entry.action(),
                r.entry.fields().to_vec(),
            )
        })
        .collect()
}

/// The fields of the entry of the venue made in Paris.
fn made_in_paris() -> Vec<FieldChange> {
    vec![
        FieldChange::created("name", Value::Null),
        FieldChange::created("timeZone", json!("Europe/Paris")),
        FieldChange::created("subjectToVat", json!(true)),
        FieldChange::created("logo", Value::Null),
        FieldChange::created("colour", Value::Null),
    ]
}

/// What a unit of a case of the repository records, since a unit keeps no write without one.
fn an_example_write() -> ObjectChange {
    ObjectChange {
        object_kind: VENUE_OBJECT_KIND.to_string(),
        object_id: venue_id().to_string(),
        action: ChangeAction::Changed,
        fields: vec![FieldChange::changed("example", json!(0), json!(1))],
    }
}

/// Runs a work of the store in a unit that commits it with the example entry.
async fn in_a_unit<H: VenueHarness, R>(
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

// The repository of the venue.

/// The station has no venue before one is added, read outside a unit as for a change.
pub async fn reads_no_venue_before_one_is_added<H: VenueHarness>() {
    let harness = harness::<H>().await;

    assert_eq!(read(&harness).await, None);
    let for_a_change = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.find_venue_for_change().await
    })
    .await;
    assert_eq!(for_a_change, None);
}

/// Keeps a venue with its name, its time zone, without VAT, with its logo and its colour, and reads
/// it back as it was added.
pub async fn keeps_a_venue_with_its_name_its_time_zone_and_its_vat_as_it_was_added<
    H: VenueHarness,
>() {
    let harness = harness::<H>().await;
    let venue = a_venue()
        .with_id(venue_id())
        .named("Salon de thé exemple")
        .in_zone("America/Montreal")
        .without_vat()
        .with_logo("croissant", "teal")
        .build();

    let addition = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_venue(&venue).await
    })
    .await;

    assert_eq!(addition, VenueAddition::Added);
    let kept = read(&harness).await;
    assert_eq!(kept.as_ref(), Some(&venue));
    let fields = kept.map(|kept| {
        (
            kept.name().map(|name| name.value().to_string()),
            kept.time_zone().name().to_string(),
            kept.is_subject_to_vat(),
            kept.logo().map(|logo| logo.as_str()),
            kept.colour(),
        )
    });
    assert_eq!(
        fields,
        Some((
            Some("Salon de thé exemple".to_string()),
            "America/Montreal".to_string(),
            false,
            Some("croissant"),
            Some(VenueColour::Teal),
        ))
    );
}

/// There is one venue: a second one added is refused as a value, the first kept.
pub async fn refuses_a_second_venue_and_keeps_the_first<H: VenueHarness>() {
    let harness = harness::<H>().await;
    let first = a_venue().with_id(venue_id()).build();
    let second = a_venue()
        .with_id(Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0e12).into())
        .named("Autre salon exemple")
        .build();

    let additions = in_a_unit(&harness, async |stores: &mut H::Stores| {
        let first = stores.add_venue(&first).await?;
        let second = stores.add_venue(&second).await?;
        Ok((first, second))
    })
    .await;

    assert_eq!(
        additions,
        (VenueAddition::Added, VenueAddition::AlreadyMade)
    );
    assert_eq!(read(&harness).await, Some(first));
}

/// A replacement of a venue the station does not have says so and keeps nothing; one of the venue
/// kept replaces it.
pub async fn says_that_no_venue_was_replaced_when_none_has_its_identifier<H: VenueHarness>() {
    let harness = harness::<H>().await;
    let venue = a_venue().with_id(venue_id()).build();
    let renamed = a_venue()
        .with_id(venue_id())
        .named("Salon de thé exemple")
        .build();
    let other = a_venue()
        .with_id(Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0e12).into())
        .build();

    let before = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.replace_venue(&renamed).await
    })
    .await;
    let replaced = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_venue(&venue).await?;
        let other = stores.replace_venue(&other).await?;
        let renamed = stores.replace_venue(&renamed).await?;
        Ok((other, renamed))
    })
    .await;

    assert!(!before);
    assert_eq!(replaced, (false, true));
    assert_eq!(read(&harness).await, Some(renamed));
}

/// A unit that fails after it made the venue and recorded its entry keeps neither.
pub async fn keeps_neither_the_venue_nor_an_entry_when_the_work_fails_after_both<
    H: VenueHarness,
>() {
    let harness = harness::<H>().await;
    let venue = a_venue().with_id(venue_id()).build();

    let actor = the_system();
    let failed = harness
        .unit()
        .run(
            &actor,
            async |stores: &mut H::Stores, entries: &mut Entries| {
                stores.add_venue(&venue).await?;
                entries.record(an_example_write());
                Err::<Outcome<()>, _>(harness.a_failure())
            },
        )
        .await;

    assert!(matches!(failed, Err(WriteFailure::Failed(_))));
    assert_eq!(read(&harness).await, None);
    assert!(harness.recorded().await.is_empty());
}

// The venue made by the core.

/// AC1: the venue made for a station that has none is in the zone given, subject to VAT, without
/// a name, its entry naming the system that made it.
pub async fn makes_the_venue_in_the_zone_given_subject_to_vat_without_a_name_journaled_by_the_system<
    H: VenueHarness,
>() {
    let harness = harness::<H>().await;

    let making = made_in(&harness, "Europe/Paris").await;

    let expected = Venue::made(venue_id(), zone("Europe/Paris"));
    assert_eq!(making, VenueMaking::Made(expected.clone()));
    let kept = read(&harness).await;
    assert_eq!(kept.as_ref(), Some(&expected));
    assert_eq!(kept.and_then(|kept| kept.name().cloned()), None);
    assert_eq!(
        journaled(&harness).await,
        [(the_system(), ChangeAction::Created, made_in_paris())]
    );
}

/// AC1: a station that has a venue keeps it, whatever the zone given the second time: nothing
/// written, nothing recorded.
pub async fn makes_no_second_venue_whatever_the_zone_and_records_nothing<H: VenueHarness>() {
    let harness = harness::<H>().await;
    made_in(&harness, "Europe/Paris").await;

    let again = made_in(&harness, "Europe/Paris").await;
    let moved = made_in(&harness, "America/Montreal").await;

    assert_eq!(
        (again, moved),
        (VenueMaking::AlreadyMade, VenueMaking::AlreadyMade)
    );
    assert_eq!(
        read(&harness).await,
        Some(Venue::made(venue_id(), zone("Europe/Paris")))
    );
    assert_eq!(journaled(&harness).await.len(), 1);
}

// The venue changed through its use case.

/// AC2: the name, the time zone and the VAT, each changed through the use case, are held when the
/// venue is read again, and each entry holds the value before and after.
pub async fn changes_the_name_the_time_zone_and_the_vat_each_journaled_before_and_after<
    H: VenueHarness,
>() {
    let harness = harness::<H>().await;
    made_in(&harness, "Europe/Paris").await;

    let named = changed(
        &harness,
        VenueChange {
            name: Some("  Salon de thé   exemple ".to_string()),
            ..VenueChange::default()
        },
    )
    .await;
    let moved = changed(
        &harness,
        VenueChange {
            time_zone: Some("America/Montreal".to_string()),
            ..VenueChange::default()
        },
    )
    .await;
    let without_vat = changed(
        &harness,
        VenueChange {
            subject_to_vat: Some(false),
            ..VenueChange::default()
        },
    )
    .await;

    let fields_of =
        |changing: Result<VenueChanging, _>| changing.map(|changing| changing.changed_fields).ok();
    assert_eq!(fields_of(named), Some(vec![VenueField::Name]));
    assert_eq!(fields_of(moved), Some(vec![VenueField::TimeZone]));
    assert_eq!(fields_of(without_vat), Some(vec![VenueField::SubjectToVat]));
    let expected = a_venue()
        .with_id(venue_id())
        .named("Salon de thé exemple")
        .in_zone("America/Montreal")
        .without_vat()
        .build();
    assert_eq!(read(&harness).await, Some(expected));
    assert_eq!(
        journaled(&harness).await,
        [
            (the_system(), ChangeAction::Created, made_in_paris()),
            (
                the_person(),
                ChangeAction::Changed,
                vec![FieldChange::changed(
                    "name",
                    Value::Null,
                    json!("Salon de thé exemple")
                )]
            ),
            (
                the_person(),
                ChangeAction::Changed,
                vec![FieldChange::changed(
                    "timeZone",
                    json!("Europe/Paris"),
                    json!("America/Montreal")
                )]
            ),
            (
                the_person(),
                ChangeAction::Changed,
                vec![FieldChange::changed(
                    "subjectToVat",
                    json!(true),
                    json!(false)
                )]
            ),
        ]
    );
}

/// AC2: a change of several fields records one entry with those that differ, and one that gives
/// every field its value writes and records nothing.
pub async fn records_only_the_fields_that_differ_and_nothing_for_a_change_that_changes_nothing<
    H: VenueHarness,
>() {
    let harness = harness::<H>().await;
    made_in(&harness, "Europe/Paris").await;

    let both = changed(
        &harness,
        VenueChange {
            name: Some("Salon de thé exemple".to_string()),
            time_zone: Some("europe/paris".to_string()),
            subject_to_vat: Some(false),
            ..VenueChange::default()
        },
    )
    .await;
    let same = changed(
        &harness,
        VenueChange {
            name: Some("Salon de thé exemple".to_string()),
            time_zone: Some("Europe/Paris".to_string()),
            subject_to_vat: Some(false),
            ..VenueChange::default()
        },
    )
    .await;

    let fields_of =
        |changing: Result<VenueChanging, _>| changing.map(|changing| changing.changed_fields).ok();
    assert_eq!(
        fields_of(both),
        Some(vec![VenueField::Name, VenueField::SubjectToVat])
    );
    assert_eq!(fields_of(same), Some(vec![]));
    let entries = journaled(&harness).await;
    assert_eq!(entries.len(), 2);
    assert_eq!(
        entries.last().map(|(_, _, fields)| fields.clone()),
        Some(vec![
            FieldChange::changed("name", Value::Null, json!("Salon de thé exemple")),
            FieldChange::changed("subjectToVat", json!(true), json!(false)),
        ])
    );
}

/// AC3: a time zone the tz database does not know, a name empty or on several lines, is refused
/// on its field, naming the rule, and nothing is written.
pub async fn refuses_an_unknown_time_zone_and_a_name_empty_or_on_several_lines_and_writes_nothing<
    H: VenueHarness,
>() {
    let harness = harness::<H>().await;
    made_in(&harness, "Europe/Paris").await;
    changed(
        &harness,
        VenueChange {
            name: Some("Salon de thé exemple".to_string()),
            ..VenueChange::default()
        },
    )
    .await
    .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let kept = read(&harness).await;
    let zone_refused = |typed: &str| VenueChange {
        time_zone: Some(typed.to_string()),
        name: Some("Autre nom exemple".to_string()),
        ..VenueChange::default()
    };
    let name_refused = |typed: &str| VenueChange {
        name: Some(typed.to_string()),
        subject_to_vat: Some(false),
        ..VenueChange::default()
    };
    let cases = [
        (
            zone_refused("Europe/Pariss"),
            VenueField::TimeZone,
            SAID_OF_AN_UNKNOWN_TIME_ZONE,
        ),
        (
            zone_refused("CET+1"),
            VenueField::TimeZone,
            SAID_OF_AN_UNKNOWN_TIME_ZONE,
        ),
        (
            name_refused("   "),
            VenueField::Name,
            "the name of the venue is empty: expected 1 to 120 characters",
        ),
        (
            name_refused("Salon de thé\nexemple"),
            VenueField::Name,
            "the name of the venue holds a control or format character, such as a tab or a line break",
        ),
    ];

    for (change, field, said) in cases {
        let refusal = changed(&harness, change)
            .await
            .expect_err("a refused change");

        assert_eq!(refusal.outcome.field(), Some(field), "{said}");
        assert_eq!(refusal.message, said);
    }
    assert_eq!(read(&harness).await, kept);
    assert_eq!(journaled(&harness).await.len(), 2);
}

/// CPT-27.25 AC2: the logo and the colour, changed through the use case, are held when the venue is
/// read again, journaled by their keys before and after, the first ones from none; taken away, as
/// the undo of the first does, they are none again.
pub async fn changes_the_logo_and_the_colour_each_journaled_by_its_key_before_and_after<
    H: VenueHarness,
>() {
    let harness = harness::<H>().await;
    made_in(&harness, "Europe/Paris").await;
    let chosen = |logo: Option<&str>, colour: Option<&str>| VenueChange {
        logo: Some(logo.map(str::to_string)),
        colour: Some(colour.map(str::to_string)),
        ..VenueChange::default()
    };

    let first = changed(&harness, chosen(Some("cupcake"), Some("plum"))).await;
    let other = changed(&harness, chosen(Some("croissant"), Some("raspberry"))).await;
    let kept = read(&harness).await;
    let taken_away = changed(&harness, chosen(None, None)).await;

    let fields_of =
        |changing: Result<VenueChanging, _>| changing.map(|changing| changing.changed_fields).ok();
    let both = Some(vec![VenueField::Logo, VenueField::Colour]);
    assert_eq!(fields_of(first), both);
    assert_eq!(fields_of(other), both);
    assert_eq!(fields_of(taken_away), both);
    assert_eq!(
        kept.map(|kept| (kept.logo().map(|logo| logo.as_str()), kept.colour())),
        Some((Some("croissant"), Some(VenueColour::Raspberry)))
    );
    assert_eq!(
        read(&harness).await,
        Some(Venue::made(venue_id(), zone("Europe/Paris")))
    );
    let fields: Vec<Vec<FieldChange>> = journaled(&harness)
        .await
        .into_iter()
        .skip(1)
        .map(|(_, _, fields)| fields)
        .collect();
    assert_eq!(
        fields,
        [
            vec![
                FieldChange::changed("logo", Value::Null, json!("cupcake")),
                FieldChange::changed("colour", Value::Null, json!("plum")),
            ],
            vec![
                FieldChange::changed("logo", json!("cupcake"), json!("croissant")),
                FieldChange::changed("colour", json!("plum"), json!("raspberry")),
            ],
            vec![
                FieldChange::changed("logo", json!("croissant"), Value::Null),
                FieldChange::changed("colour", json!("raspberry"), Value::Null),
            ],
        ]
    );
}

/// CPT-27.25 AC2: a logo none of the catalogue is refused `unknown_icon`, a colour none of the set
/// `unknown_colour`, each on its field, whatever the other fields of the change, and nothing is
/// written.
pub async fn refuses_a_logo_none_of_the_catalogue_and_a_colour_none_of_the_set_and_writes_nothing<
    H: VenueHarness,
>() {
    let harness = harness::<H>().await;
    made_in(&harness, "Europe/Paris").await;
    let kept = read(&harness).await;

    let icon = changed(
        &harness,
        VenueChange {
            name: Some("Salon de thé exemple".to_string()),
            logo: Some(Some("licorne".to_string())),
            colour: Some(Some("plum".to_string())),
            ..VenueChange::default()
        },
    )
    .await
    .expect_err("an icon refused");
    let colour = changed(
        &harness,
        VenueChange {
            logo: Some(Some("cupcake".to_string())),
            colour: Some(Some("#5b2350".to_string())),
            ..VenueChange::default()
        },
    )
    .await
    .expect_err("a colour refused");

    assert_eq!(
        (icon.outcome, icon.outcome.field(), icon.message),
        (
            ChangeVenueOutcome::UnknownIcon,
            Some(VenueField::Logo),
            said_of_an_unknown_icon("licorne")
        )
    );
    assert_eq!(
        (
            colour.outcome,
            colour.outcome.field(),
            colour.message.as_str()
        ),
        (
            ChangeVenueOutcome::UnknownColour,
            Some(VenueField::Colour),
            SAID_OF_AN_UNKNOWN_COLOUR
        )
    );
    assert_eq!(read(&harness).await, kept);
    assert_eq!(journaled(&harness).await.len(), 1);
}

/// A change of a venue the station does not have yet is refused, and nothing is written.
pub async fn refuses_a_change_before_the_venue_is_made<H: VenueHarness>() {
    let harness = harness::<H>().await;

    let refusal = changed(
        &harness,
        VenueChange {
            subject_to_vat: Some(false),
            ..VenueChange::default()
        },
    )
    .await
    .expect_err("no venue");

    assert_eq!(
        (refusal.outcome, refusal.message.as_str()),
        (ChangeVenueOutcome::NoVenue, NO_VENUE_MESSAGE)
    );
    assert_eq!(read(&harness).await, None);
    assert!(harness.recorded().await.is_empty());
}

/// The tests of every case of this suite for a harness: `venue_contract!(Harness, #[test] with
/// at_once)` or `venue_contract!(Harness, #[tokio::test] async)`.
#[macro_export]
macro_rules! venue_contract {
    ($($form:tt)*) => {
        $crate::__profitability_contract_tests!(venue; [$($form)*];
            reads_no_venue_before_one_is_added,
            keeps_a_venue_with_its_name_its_time_zone_and_its_vat_as_it_was_added,
            refuses_a_second_venue_and_keeps_the_first,
            says_that_no_venue_was_replaced_when_none_has_its_identifier,
            keeps_neither_the_venue_nor_an_entry_when_the_work_fails_after_both,
            makes_the_venue_in_the_zone_given_subject_to_vat_without_a_name_journaled_by_the_system,
            makes_no_second_venue_whatever_the_zone_and_records_nothing,
            changes_the_name_the_time_zone_and_the_vat_each_journaled_before_and_after,
            records_only_the_fields_that_differ_and_nothing_for_a_change_that_changes_nothing,
            refuses_an_unknown_time_zone_and_a_name_empty_or_on_several_lines_and_writes_nothing,
            refuses_a_change_before_the_venue_is_made,
            changes_the_logo_and_the_colour_each_journaled_by_its_key_before_and_after,
            refuses_a_logo_none_of_the_catalogue_and_a_colour_none_of_the_set_and_writes_nothing,
        );
    };
}
