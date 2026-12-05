//! The operations of the change journal: a page of its changes and its actors, each answering the
//! JSON of the route of the Node server it replaced (`journal.ts`, removed in CPT-05.9) with the
//! actor told apart by its kind, and what the route refused in its query as `invalid_input`, with
//! the field it is about; and a page as the Activité page shows it, every text written
//! (`journal_said`), which the window's command answers.

use std::fmt::Display;

use chrono::SecondsFormat;
use comptoir_journal::{
    ActorKey, ChangeAction, ChangeJournalReading, ChangesPage, FieldChange, ListChangesPorts,
    ListChangesRequest, ListedChange, MAXIMUM_ACTOR_NAME_LENGTH, Source, StationId, list_actors,
    list_changes,
};
use comptoir_kernel::{CalendarDay, shown_count, shown_day, shown_number};

use super::input::bounded;
use super::journal_said::{detail_shown, names_shown, said_of};
use crate::contract::{
    ActorHue, CountedActor, ErrorDto, JournalAction, JournalActor, JournalActors, JournalChange,
    JournalField, JournalObject, JournalObjectName, JournalPage, JournalQuery, ShownJournalChange,
    ShownJournalDay, ShownJournalPage,
};
use crate::journal::JournalPorts;
use crate::journal_to_read::OBJECT_NAMINGS;

/// The longest key of an actor read, in UTF-16 code units, as the route read it: an assistant, its
/// station and the longest name of an actor.
const LONGEST_ACTOR_KEY: usize =
    "assistant:".len() + "00000000-0000-0000-0000-000000000000:".len() + MAXIMUM_ACTOR_NAME_LENGTH;

/// The most digits of the mark of a page, as the route read it: a recording number below 10^18,
/// within the integers of SQLite.
const MOST_DIGITS_OF_A_MARK: usize = 18;

/// The recording number a mark gives, written as a page gives it: a whole number above zero in
/// base ten, of at most 18 digits, without a sign or a leading zero. Past its first digit, `parse`
/// refuses any character that is not a digit.
fn mark_of(text: &str) -> Option<i64> {
    let first = text.chars().next()?;
    let written = ('1'..='9').contains(&first) && text.len() <= MOST_DIGITS_OF_A_MARK;
    written.then(|| text.parse().ok()).flatten()
}

/// What the query asks, or the route's refusal of the field that is wrong, the actor first.
fn request_of(query: JournalQuery) -> Result<ListChangesRequest, ErrorDto> {
    let actor = match &query.actor {
        Some(key) => {
            bounded("actor", key, LONGEST_ACTOR_KEY)?;
            let actor = ActorKey::parse(key)
                .map_err(|refusal| ErrorDto::invalid_input("actor", &refusal.message))?;
            Some(actor)
        }
        None => None,
    };
    let after = match &query.after {
        Some(mark) => Some(mark_of(mark).ok_or_else(|| {
            ErrorDto::invalid_input(
                "after",
                &format!(
                    "the mark of the next page is the one a page gave as its next: a whole \
                     number above zero of at most {MOST_DIGITS_OF_A_MARK} digits"
                ),
            )
        })?),
        None => None,
    };
    Ok(ListChangesRequest { actor, after })
}

/// A page of the journal, the latest change first, fifty at most, of one actor when the query
/// gives its key, after the page whose mark it gives; each change told by its day and its time at
/// the station, and the page by today and yesterday there.
pub async fn list_changes_inner<J>(
    ports: &JournalPorts<'_, J>,
    query: JournalQuery,
) -> Result<JournalPage, ErrorDto>
where
    J: ChangeJournalReading,
    J::Error: Display,
{
    let page = page_of(ports, request_of(query)?).await?;
    Ok(JournalPage {
        today: page.today.to_string(),
        yesterday: page.yesterday.to_string(),
        changes: page
            .changes
            .into_iter()
            .map(|listed| change_of(listed, ports.station))
            .collect(),
        next: page.next.map(|next| next.to_string()),
    })
}

async fn page_of<J>(
    ports: &JournalPorts<'_, J>,
    request: ListChangesRequest,
) -> Result<ChangesPage, ErrorDto>
where
    J: ChangeJournalReading,
    J::Error: Display,
{
    list_changes(
        ListChangesPorts {
            journal: ports.journal,
            namings: OBJECT_NAMINGS,
            station_time: ports.station_time,
        },
        request,
    )
    .await
    .map_err(ErrorDto::database)
}

/// A page of the journal as the Activité page shows it, the same changes as `list_changes_inner`
/// answers: grouped by their day at the station, each day written, `Aujourd'hui` and `Hier` by
/// their words, the first marked `continued` when it goes on from the day of the page before; each
/// change with the sentences that say it, its names and its detail written; and, on a page asked
/// after a mark, how many changes it adds, written.
pub async fn list_shown_changes_inner<J>(
    ports: &JournalPorts<'_, J>,
    query: JournalQuery,
) -> Result<ShownJournalPage, ErrorDto>
where
    J: ChangeJournalReading,
    J::Error: Display,
{
    let request = request_of(query)?;
    let is_a_next_page = request.after.is_some();
    let page = page_of(ports, request).await?;
    let count = page.changes.len();
    let added_shown = (is_a_next_page && count > 0).then(|| {
        let count = u64::try_from(count).expect("a page holds fifty changes at most");
        format!(
            "{} de plus.",
            shown_count(count, "modification", "modifications")
        )
    });
    let mut days: Vec<(CalendarDay, ShownJournalDay)> = Vec::new();
    for listed in page.changes {
        let day = listed.at_the_station.day;
        let change = shown_change_of(listed, ports.station);
        match days.last_mut() {
            Some((last, shown)) if *last == day => shown.changes.push(change),
            last => {
                let continued = last.is_none() && page.day_followed == Some(day);
                days.push((
                    day,
                    ShownJournalDay {
                        heading_shown: heading_of(day, page.today, page.yesterday),
                        continued,
                        changes: vec![change],
                    },
                ));
            }
        }
    }
    Ok(ShownJournalPage {
        days: days.into_iter().map(|(_, shown)| shown).collect(),
        next: page.next.map(|next| next.to_string()),
        added_shown,
    })
}

/// The heading of a day at the station: `Aujourd'hui`, `Hier`, or the day written, `28 nov. 2026`.
fn heading_of(day: CalendarDay, today: CalendarDay, yesterday: CalendarDay) -> String {
    if day == today {
        TODAY.to_string()
    } else if day == yesterday {
        YESTERDAY.to_string()
    } else {
        shown_day(&day)
    }
}

/// Today and the day before, as the heading of their changes says them.
const TODAY: &str = "Aujourd'hui";
const YESTERDAY: &str = "Hier";

/// Every actor of the journal once, the latest to act first, each with the key that lists its
/// changes alone, and the number of every entry.
pub async fn list_actors_inner<J>(ports: &JournalPorts<'_, J>) -> Result<JournalActors, ErrorDto>
where
    J: ChangeJournalReading,
    J::Error: Display,
{
    let actors = list_actors(ports.journal)
        .await
        .map_err(ErrorDto::database)?;
    Ok(JournalActors {
        count_shown: shown_number(actors.iter().map(|counted| counted.entry_count).sum()),
        actors: actors
            .iter()
            .map(|counted| CountedActor {
                actor: actor_of(&counted.actor, ports.station),
                count_shown: shown_number(counted.entry_count),
                hue: hue_of(&counted.actor),
            })
            .collect(),
    })
}

/// The hue of the badge of an actor: one for every station (P-20), one for an assistant, one for
/// the system.
fn hue_of(actor: &ActorKey) -> ActorHue {
    match actor {
        ActorKey::Person { .. } => ActorHue::Slate,
        ActorKey::Assistant { .. } => ActorHue::Blue,
        ActorKey::System { .. } => ActorHue::Grey,
    }
}

/// The person at this station, as a change and its chip say it.
const THIS_STATION: &str = "Ce poste";

/// The person of another station, said before the end of that station's identifier.
const ANOTHER_STATION: &str = "Autre poste";

/// How many characters of the end of its identifier tell another station apart.
const END_OF_A_STATION: usize = 4;

/// The person of a station as the screen says it: `Ce poste` on the station of the application,
/// `Autre poste 0002` on another, the last four characters of its identifier telling two stations
/// apart.
fn person_shown(station: StationId, this_station: StationId) -> String {
    if station == this_station {
        return THIS_STATION.to_string();
    }
    let identifier = station.uuid().hyphenated().to_string();
    let end = identifier.len() - END_OF_A_STATION;
    format!("{ANOTHER_STATION} {}", &identifier[end..])
}

/// The name the screen says of a client of Claude, whatever the client declared.
const CLAUDE: &str = "Claude";

/// How the names a client of Claude declares begin (`claude-ai`, `claude-code`, `Claude Desktop`,
/// `local-agent-mode-comptoir`), compared without case.
const CLIENTS_OF_CLAUDE: [&str; 2] = ["claude", "local-agent-mode"];

/// The name the screen says of an assistant: `Claude` for a client of Claude, the name it declared
/// otherwise, which the journal keeps in either case.
fn assistant_shown(declared: &str) -> String {
    let declared_lowercase = declared.to_lowercase();
    if CLIENTS_OF_CLAUDE
        .iter()
        .any(|start| declared_lowercase.starts_with(start))
    {
        CLAUDE.to_string()
    } else {
        declared.to_string()
    }
}

fn actor_of(actor: &ActorKey, this_station: StationId) -> JournalActor {
    let key = actor.to_string();
    match actor {
        ActorKey::Person { station } => JournalActor::Person {
            key,
            station: station.uuid().hyphenated().to_string(),
            name_shown: person_shown(*station, this_station),
        },
        ActorKey::Assistant { station, name } => JournalActor::Assistant {
            key,
            name: name.clone(),
            station: station.uuid().hyphenated().to_string(),
            name_shown: assistant_shown(name),
        },
        ActorKey::System { name } => JournalActor::System {
            key,
            name: name.clone(),
        },
    }
}

fn field_of(field: &FieldChange) -> JournalField {
    JournalField {
        name: field.name().to_string(),
        before: field.before().cloned(),
        after: field.after().cloned(),
    }
}

fn action_of(action: ChangeAction) -> JournalAction {
    match action {
        ChangeAction::Created => JournalAction::Created,
        ChangeAction::Changed => JournalAction::Changed,
        ChangeAction::Deleted => JournalAction::Deleted,
    }
}

fn shown_change_of(listed: ListedChange, this_station: StationId) -> ShownJournalChange {
    let ListedChange {
        entry,
        actor,
        object_names,
        at_the_station,
    } = listed;
    let kind = entry.object_kind();
    let names = names_shown(kind, &object_names);
    ShownJournalChange {
        id: entry.id().hyphenated().to_string(),
        happened_at: entry
            .happened_at()
            .to_rfc3339_opts(SecondsFormat::Millis, true),
        time: at_the_station.time.format("%H:%M").to_string(),
        actor: actor_of(&actor, this_station),
        action: action_of(entry.action()),
        said: said_of(kind),
        detail_shown: with_its_source(
            entry.source(),
            detail_shown(kind, entry.action(), entry.fields(), &names),
        ),
        names_shown: names,
    }
}

fn change_of(listed: ListedChange, this_station: StationId) -> JournalChange {
    let ListedChange {
        entry,
        actor,
        object_names,
        at_the_station,
    } = listed;
    JournalChange {
        id: entry.id().hyphenated().to_string(),
        happened_at: entry
            .happened_at()
            .to_rfc3339_opts(SecondsFormat::Millis, true),
        day: at_the_station.day.to_string(),
        time: at_the_station.time.format("%H:%M").to_string(),
        actor: actor_of(&actor, this_station),
        action: action_of(entry.action()),
        object: JournalObject {
            kind: entry.object_kind().to_string(),
            id: entry.object_id().to_string(),
            names: object_names
                .into_iter()
                .map(|named| JournalObjectName {
                    kind: named.kind,
                    id: named.id,
                    name: named.name,
                })
                .collect(),
        },
        fields: entry.fields().iter().map(field_of).collect(),
        source: entry.source().map(Into::into),
    }
}

/// The detail of a change opened by where its write started: `Depuis une photo.` before what
/// changed, alone when nothing else is said.
fn with_its_source(source: Option<Source>, detail: Option<String>) -> Option<String> {
    let Some(source) = source else {
        return detail;
    };
    let said = match source {
        Source::Photo => "Depuis une photo.",
    };
    Some(match detail {
        Some(detail) => format!("{said} {detail}"),
        None => said.to_string(),
    })
}

/// The Tauri commands of the journal, each its operation on the journal of the application.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;

    use crate::contract::{ErrorDto, JournalActors, JournalQuery, ShownJournalPage};
    use crate::journal::Journal;

    /// A page of the change journal as the Activité page shows it, the latest change first.
    #[tauri::command]
    #[specta::specta]
    pub async fn list_changes(
        journal: State<'_, Journal>,
        query: JournalQuery,
    ) -> Result<ShownJournalPage, ErrorDto> {
        super::list_shown_changes_inner(&journal.ports().await?, query).await
    }

    /// Every actor of the change journal once, the latest to act first.
    #[tauri::command]
    #[specta::specta]
    pub async fn list_actors(journal: State<'_, Journal>) -> Result<JournalActors, ErrorDto> {
        super::list_actors_inner(&journal.ports().await?).await
    }
}

#[cfg(test)]
mod tests {
    use super::assistant_shown;

    #[test]
    fn a_client_of_claude_is_said_claude_whatever_it_declared() {
        for declared in [
            "local-agent-mode-comptoir",
            "claude-ai",
            "claude-code",
            "Claude Desktop",
        ] {
            assert_eq!(assistant_shown(declared), "Claude", "{declared}");
        }
    }

    #[test]
    fn another_assistant_is_said_by_the_name_it_declared() {
        assert_eq!(assistant_shown("Assistant exemple"), "Assistant exemple");
    }
}
