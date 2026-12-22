//! The venue and its use cases in memory (CPT-12.5 AC2 and AC3): what a change keeps of each
//! field, the rules of its name and of its time zone, each refused on its field, and a refused
//! change that writes nothing; its logo and its colour, and how it shows without them (CPT-27.25
//! AC1 and AC2). Examples of a fictional tea room.

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit, at_once};
use comptoir_journal::{Actor, ChangeRecorder};
use comptoir_kernel::{Refusal, TimeZone};
use comptoir_profitability::testing::{InMemoryVenue, a_venue};
use comptoir_profitability::{
    ChangeVenueOutcome, ChangeVenuePorts, ChangeVenueRequest, SAID_OF_AN_UNKNOWN_COLOUR,
    SAID_OF_AN_UNKNOWN_TIME_ZONE, Venue, VenueChange, VenueColour, VenueDefinitionOutcome,
    VenueDescription, VenueField, change_the_venue, read_the_venue, said_of_an_unknown_icon,
};
use uuid::Uuid;

fn a_unit_holding(venue: Venue) -> InMemoryWriteUnit<InMemoryVenue> {
    let recorder = ChangeRecorder::new(
        Arc::new(FixedClock::at(time("2026-12-02T00:00:00Z"))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    );
    InMemoryWriteUnit::new(InMemoryVenue::holding(venue), recorder)
}

fn change_of(
    unit: &InMemoryWriteUnit<InMemoryVenue>,
    change: VenueChange,
) -> Result<Vec<VenueField>, Refusal<ChangeVenueOutcome>> {
    let request = ChangeVenueRequest {
        change,
        actor: Actor::Person,
    };
    at_once(change_the_venue(ChangeVenuePorts { writes: unit }, request))
        .unwrap_or_else(|e| panic!("the unit: {e}"))
        .map(|changing| changing.changed_fields)
}

#[test]
fn the_venue_the_core_makes_has_no_name_is_subject_to_vat_and_is_in_the_zone_given() {
    let id = Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0e01).into();
    let montreal = TimeZone::parse("America/Montreal").expect("a zone");

    let made = Venue::made(id, montreal.clone());

    assert_eq!(made.name(), None);
    assert!(made.is_subject_to_vat());
    assert_eq!(made.time_zone(), &montreal);
}

/// AC2: a name is kept as one line, its spaces made one and trimmed; a name written with other
/// letter cases is a change, since the venue keeps it as it is written.
#[test]
fn keeps_a_name_as_one_line_and_tells_a_change_of_its_letter_case() {
    let unit = a_unit_holding(a_venue().named("Salon de thé exemple").build());

    let same = change_of(
        &unit,
        VenueChange {
            name: Some(" Salon  de thé exemple ".to_string()),
            ..VenueChange::default()
        },
    );
    let cased = change_of(
        &unit,
        VenueChange {
            name: Some("SALON de thé exemple".to_string()),
            ..VenueChange::default()
        },
    );

    assert_eq!(same, Ok(vec![]));
    assert_eq!(cased, Ok(vec![VenueField::Name]));
    let kept = at_once(read_the_venue(&unit)).expect("the venue");
    assert_eq!(
        kept.and_then(|venue| venue.name().map(|name| name.value().to_string())),
        Some("SALON de thé exemple".to_string())
    );
}

/// AC3: a name once given is never emptied; a name of more than 120 characters is refused; both on
/// the field of the name, the venue left as it was and nothing journaled.
#[test]
fn refuses_to_empty_a_name_once_given_and_a_name_too_long_on_the_field_of_the_name() {
    let venue = a_venue().named("Salon de thé exemple").build();
    let unit = a_unit_holding(venue.clone());

    for (typed, said) in [
        (
            String::new(),
            "the name of the venue is empty: expected 1 to 120 characters",
        ),
        (
            "é".repeat(121),
            "the name of the venue has more than 120 characters",
        ),
    ] {
        let refusal = change_of(
            &unit,
            VenueChange {
                name: Some(typed),
                ..VenueChange::default()
            },
        )
        .expect_err("a refused name");

        assert_eq!(refusal.outcome, ChangeVenueOutcome::InvalidName);
        assert_eq!(refusal.outcome.field(), Some(VenueField::Name));
        assert_eq!(refusal.message, said);
    }
    assert_eq!(at_once(read_the_venue(&unit)).ok().flatten(), Some(venue));
    assert!(unit.recorded().is_empty());
}

/// AC3: a time zone is refused on its field whatever the other fields of the change.
#[test]
fn refuses_a_time_zone_on_its_field_and_keeps_the_other_fields_of_the_change_from_being_written() {
    let venue = a_venue().build();
    let unit = a_unit_holding(venue.clone());

    let refusal = change_of(
        &unit,
        VenueChange {
            name: Some("Salon de thé exemple".to_string()),
            time_zone: Some("Europe/Pariss".to_string()),
            subject_to_vat: Some(false),
            ..VenueChange::default()
        },
    )
    .expect_err("a refused zone");

    assert_eq!(refusal.outcome, ChangeVenueOutcome::InvalidTimeZone);
    assert_eq!(refusal.outcome.field(), Some(VenueField::TimeZone));
    assert_eq!(refusal.message, SAID_OF_AN_UNKNOWN_TIME_ZONE);
    assert_eq!(at_once(read_the_venue(&unit)).ok().flatten(), Some(venue));
    assert!(unit.recorded().is_empty());
}

/// A venue kept is read back through the domain: a zone the tz database does not know, or a name
/// that is not one, is refused on its field, as a row an adapter reads.
#[test]
fn a_kept_venue_whose_zone_or_name_the_domain_refuses_is_refused_on_its_field() {
    let id = Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0e01).into();
    let described = |name: Option<&str>, time_zone: &str| VenueDescription {
        id,
        name: name.map(str::to_string),
        time_zone: time_zone.to_string(),
        subject_to_vat: true,
        logo: None,
        colour: None,
    };

    let zone = Venue::define(described(None, "CET+1")).expect_err("a zone refused");
    let name = Venue::define(described(Some(""), "Europe/Paris")).expect_err("a name refused");

    assert_eq!(zone.outcome, VenueDefinitionOutcome::InvalidTimeZone);
    assert_eq!(zone.outcome.field(), VenueField::TimeZone);
    assert_eq!(name.outcome, VenueDefinitionOutcome::InvalidName);
    assert_eq!(name.outcome.field(), VenueField::Name);
}

/// The mark of a venue, by its icon's key, its letter and its colour's key.
fn mark_of(venue: &Venue) -> (Option<&'static str>, Option<String>, &'static str) {
    let mark = venue.mark();
    (
        mark.icon.map(|icon| icon.as_str()),
        mark.letter,
        mark.colour.key(),
    )
}

/// CPT-27.25 AC1: a venue with neither a logo nor a colour, as one kept before them, shows the
/// first letter of its name, a capital, on the plum; with its logo and its colour, the icon on its
/// colour; with a colour alone, the letter on it; without a name either, the shop on the plum.
#[test]
fn shows_its_logo_on_its_colour_or_the_first_letter_of_its_name_on_the_plum() {
    let neither = a_venue().named("Pâtisserie exemple").build();
    let lower = a_venue().named("éclair exemple").build();
    let both = a_venue()
        .named("Pâtisserie exemple")
        .with_logo("cupcake", "plum")
        .build();
    let colour_alone = Venue::define(VenueDescription {
        id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0e01).into(),
        name: Some("Salon de thé exemple".to_string()),
        time_zone: "Europe/Paris".to_string(),
        subject_to_vat: true,
        logo: None,
        colour: Some("navy".to_string()),
    })
    .expect("a venue");
    let nameless = a_venue().build();

    assert_eq!((neither.logo(), neither.colour()), (None, None));
    assert_eq!(mark_of(&neither), (None, Some("P".to_string()), "plum"));
    assert_eq!(mark_of(&lower), (None, Some("É".to_string()), "plum"));
    assert_eq!(mark_of(&both), (Some("cupcake"), None, "plum"));
    assert_eq!(
        mark_of(&colour_alone),
        (None, Some("S".to_string()), "navy")
    );
    assert_eq!(mark_of(&nameless), (Some("store"), None, "plum"));
    assert_eq!(VenueColour::OF_A_VENUE_WITHOUT_ONE, VenueColour::Plum);
}

/// CPT-27.25 AC2: the croissant and the second colour of the set take the place of the cupcake on
/// plum, both fields journaled; the same choice again changes nothing; an icon none of the
/// catalogue is refused `unknown_icon` and a colour none of the set `unknown_colour`, on their
/// fields, the venue left as it was and nothing journaled.
#[test]
fn changes_its_logo_and_its_colour_and_refuses_an_unknown_icon_or_colour() {
    let venue = a_venue()
        .named("Pâtisserie exemple")
        .with_logo("cupcake", "plum")
        .build();
    let unit = a_unit_holding(venue);
    let chosen = |logo: &str, colour: &str| VenueChange {
        logo: Some(Some(logo.to_string())),
        colour: Some(Some(colour.to_string())),
        ..VenueChange::default()
    };
    let second = VenueColour::ALL[1].key();

    let changed = change_of(&unit, chosen("croissant", second));
    let again = change_of(&unit, chosen("croissant", second));
    let kept = at_once(read_the_venue(&unit)).ok().flatten();
    let icon = change_of(&unit, chosen("licorne", second)).expect_err("an icon refused");
    let colour = change_of(&unit, chosen("croissant", "violet")).expect_err("a colour refused");

    assert_eq!(changed, Ok(vec![VenueField::Logo, VenueField::Colour]));
    assert_eq!(again, Ok(vec![]));
    assert_eq!(
        kept.as_ref()
            .map(|kept| (kept.logo().map(|logo| logo.as_str()), kept.colour())),
        Some((Some("croissant"), Some(VenueColour::Raspberry)))
    );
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
    assert_eq!(at_once(read_the_venue(&unit)).ok().flatten(), kept);
    assert_eq!(unit.recorded().len(), 1);
}

/// A kept logo none of the catalogue, or a colour none of the set, is refused on its field, as a
/// row an adapter reads.
#[test]
fn a_kept_venue_whose_logo_or_colour_the_domain_refuses_is_refused_on_its_field() {
    let described = |logo: Option<&str>, colour: Option<&str>| VenueDescription {
        id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0e01).into(),
        name: None,
        time_zone: "Europe/Paris".to_string(),
        subject_to_vat: true,
        logo: logo.map(str::to_string),
        colour: colour.map(str::to_string),
    };

    let logo = Venue::define(described(Some("licorne"), None)).expect_err("a logo refused");
    let colour = Venue::define(described(None, Some("violet"))).expect_err("a colour refused");

    assert_eq!(logo.outcome, VenueDefinitionOutcome::UnknownIcon);
    assert_eq!(logo.outcome.field(), VenueField::Logo);
    assert_eq!(colour.outcome, VenueDefinitionOutcome::UnknownColour);
    assert_eq!(colour.outcome.field(), VenueField::Colour);
}
