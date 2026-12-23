//! The operations of the venue: read it, change its name, its time zone, its VAT, its logo and its
//! colour, and list the time zones it chooses among, each written as Établissement shows it.

use std::fmt::Display;

use comptoir_kernel::TimeZone;
use comptoir_profitability::{
    self as profitability, ChangeVenueOutcome, ChangeVenuePorts, ChangeVenueRequest, VenueColour,
    VenueReading, change_the_venue, read_the_venue,
};

use super::input::name_refused;
use crate::contract::{
    ErrorDto, ShownTimeZone, ShownVenue, ShownVenueColour, ShownVenueMark, VenueChange, sentence_of,
};
use crate::venue::{VenueSettingsPorts, VenueSettingsUnit};

/// The message of a venue the station does not have yet, which the core makes at its opening.
const NO_VENUE: &str = "the station has no venue yet: it is made at the opening of the application";

/// The zone of no place, said as such.
const UTC: &str = "UTC";

/// A time zone as a person chooses it: its IANA name, then the hour of its place, the last part of
/// its name its spaces given back (`Europe/Paris, heure de Paris`, `America/New_York, heure de
/// New York`); UTC as the universal time.
pub fn time_zone_shown(zone: &TimeZone) -> String {
    let name = zone.name();
    if name == UTC {
        return "UTC, temps universel".to_string();
    }
    let place = name.rsplit('/').next().unwrap_or(name).replace('_', " ");
    format!("{name}, heure de {place}")
}

/// The name of a colour of the venue, as the popover and Activité say it: `Prune`.
pub fn colour_said(colour: VenueColour) -> &'static str {
    match colour {
        VenueColour::Plum => "Prune",
        VenueColour::Raspberry => "Framboise",
        VenueColour::Brick => "Brique",
        VenueColour::Caramel => "Caramel",
        VenueColour::Olive => "Olive",
        VenueColour::Forest => "Sapin",
        VenueColour::Teal => "Canard",
        VenueColour::Navy => "Marine",
    }
}

/// How the venue shows where its logo goes, and what is said of it: `Logo : Cupcake, sur Prune`,
/// `Logo : P, sur Prune`.
fn shown_mark(venue: &profitability::Venue) -> ShownVenueMark {
    let mark = venue.mark();
    let drawn = match (&mark.icon, &mark.letter) {
        (Some(icon), _) => icon.name().to_string(),
        (None, Some(letter)) => letter.clone(),
        (None, None) => String::new(),
    };
    ShownVenueMark {
        icon: mark.icon.map(|icon| icon.as_str().to_string()),
        said: format!("Logo\u{202F}: {drawn}, sur {}", colour_said(mark.colour)),
        letter: mark.letter,
        colour: mark.colour.key().to_string(),
        hex: mark.colour.hex(),
    }
}

/// The colours of the set, in the order they are offered.
fn shown_colours() -> Vec<ShownVenueColour> {
    VenueColour::ALL
        .into_iter()
        .map(|colour| ShownVenueColour {
            key: colour.key().to_string(),
            name: colour_said(colour).to_string(),
            hex: colour.hex(),
        })
        .collect()
}

fn shown_venue(venue: &profitability::Venue) -> ShownVenue {
    ShownVenue {
        id: venue.id().to_string(),
        name: venue.name().map(|name| name.value().to_string()),
        time_zone: venue.time_zone().name().to_string(),
        time_zone_shown: time_zone_shown(venue.time_zone()),
        subject_to_vat: venue.is_subject_to_vat(),
        logo: venue.logo().map(|logo| logo.as_str().to_string()),
        colour: venue.colour().map(|colour| colour.key().to_string()),
        mark: shown_mark(venue),
        colours: shown_colours(),
    }
}

/// The venue of the station, as Établissement shows it.
pub async fn read_venue_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
) -> Result<ShownVenue, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let venue = read_the_venue(ports.unit)
        .await
        .map_err(ErrorDto::database)?;
    venue.as_ref().map(shown_venue).ok_or_else(no_venue)
}

/// The name of the venue, which the sidebar and the foot of a printed sheet give: none while the
/// venue has none, or before the core made it.
pub(super) async fn venue_name_of<V, E>(venue: &V) -> Result<Option<String>, ErrorDto>
where
    V: VenueReading<Error = E>,
    E: Display,
{
    let venue = read_the_venue(venue).await.map_err(ErrorDto::database)?;
    Ok(venue.and_then(|venue| venue.name().map(|name| name.value().to_string())))
}

/// Changes the fields of the venue a change gives, the fields that differ journaled with the actor
/// of the ports, and answers the venue as it is then.
pub async fn change_venue_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    change: VenueChange,
) -> Result<ShownVenue, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let typed_name = change.name.clone();
    let request = ChangeVenueRequest {
        change: profitability::VenueChange {
            name: change.name,
            time_zone: change.time_zone,
            subject_to_vat: change.subject_to_vat,
            logo: change.logo.map(Some),
            colour: change.colour.map(Some),
        },
        actor: ports.actor.clone(),
    };
    let changed = change_the_venue(ChangeVenuePorts { writes: ports.unit }, request)
        .await
        .map_err(ErrorDto::database)?;
    changed
        .map(|changing| shown_venue(&changing.venue))
        .map_err(|refusal| match refusal.outcome {
            ChangeVenueOutcome::InvalidName => name_refused(
                "name",
                typed_name.as_deref().unwrap_or_default(),
                &refusal.message,
            ),
            ChangeVenueOutcome::InvalidTimeZone => {
                ErrorDto::invalid_input("timeZone", &refusal.message)
            }
            ChangeVenueOutcome::UnknownIcon => ErrorDto::invalid_input("logo", &refusal.message),
            ChangeVenueOutcome::UnknownColour => {
                ErrorDto::invalid_input("colour", &refusal.message)
            }
            ChangeVenueOutcome::NoVenue => no_venue(),
        })
}

/// The time zones a venue chooses among, in the order of their names, each written.
pub fn list_time_zones_inner() -> Vec<ShownTimeZone> {
    TimeZone::of_every_place()
        .iter()
        .map(|zone| ShownTimeZone {
            name: zone.name().to_string(),
            shown: time_zone_shown(zone),
        })
        .collect()
}

fn no_venue() -> ErrorDto {
    ErrorDto::NoVenue {
        message: sentence_of(NO_VENUE),
    }
}

/// The Tauri commands of the venue, each its operation on the venue settings of the application,
/// the actor of each write the one they are composed with.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;

    use crate::contract::{ErrorDto, ShownTimeZone, ShownVenue, VenueChange};
    use crate::venue::VenueSettings;

    /// The venue of the station.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_venue(venue: State<'_, VenueSettings>) -> Result<ShownVenue, ErrorDto> {
        super::read_venue_inner(&venue.ports().await).await
    }

    /// Changes the name, the time zone, the VAT, the logo or the colour of the venue.
    #[tauri::command]
    #[specta::specta]
    pub async fn change_venue(
        venue: State<'_, VenueSettings>,
        change: VenueChange,
    ) -> Result<ShownVenue, ErrorDto> {
        super::change_venue_inner(&venue.ports().await, change).await
    }

    /// The time zones the venue chooses among.
    #[tauri::command]
    #[specta::specta]
    pub async fn list_time_zones() -> Result<Vec<ShownTimeZone>, ErrorDto> {
        Ok(super::list_time_zones_inner())
    }
}
