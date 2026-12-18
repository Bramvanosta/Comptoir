//! The operations of the change journal: a page of its changes and its actors, each answering the
//! JSON of the route of the Node server it replaced (`journal.ts`, removed in CPT-05.9) with the
//! actor told apart by its kind, and what the route refused in its query as `invalid_input`, with
//! the field it is about; and a page as the Activité page shows it, every text written
//! (`journal_said`), which the window's command answers.

use std::fmt::Display;

use chrono::SecondsFormat;
use comptoir_journal::{
    ActorKey, ChangeAction, ChangeJournalReading, ChangesPage, FieldChange, ListChangesPorts,
    ListChangesRequest, ListedChange, ListedEntry, MAXIMUM_ACTOR_NAME_LENGTH, ObjectName, Source,
    StationId, UndoneWrites, list_actors, list_changes, read_undone_writes,
};
use comptoir_kernel::{CalendarDay, shown_count, shown_day, shown_number};

use super::input::{LONGEST_NAME_READ, bounded};
use super::journal_said::{detail_shown, names_shown, others_shown, said_of};
use super::requests::{RequestLine, RequestsOfAPage};
use crate::assistant_names::AssistantNames;
use crate::contract::{
    ActorHue, CountedActor, ErrorDto, JournalAction, JournalActor, JournalActors, JournalChange,
    JournalEntry, JournalField, JournalObject, JournalObjectName, JournalPage, JournalQuery,
    JournalSource, ShownJournalChange, ShownJournalDay, ShownJournalPage,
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
    if let Some(search) = &query.search {
        bounded("search", search, LONGEST_NAME_READ)?;
    }
    Ok(ListChangesRequest {
        actor,
        after,
        search: query.search,
    })
}

/// A page of the journal, one change per write, the latest first, fifty at most, of one actor when
/// the query gives its key, of the writes that name an object by a name holding its search when it
/// gives one, after the page whose mark it gives; each change told by its day and its
/// time at the station, with every entry of its write, and the page by today and yesterday there.
pub async fn list_changes_inner<J>(
    ports: &JournalPorts<'_, J>,
    query: JournalQuery,
) -> Result<JournalPage, ErrorDto>
where
    J: ChangeJournalReading,
    J::Error: Display,
{
    let page = page_of(ports, request_of(query)?).await?;
    let undone = undone_of(ports, &page).await?;
    Ok(JournalPage {
        today: page.today.to_string(),
        yesterday: page.yesterday.to_string(),
        changes: page
            .changes
            .into_iter()
            .map(|listed| change_of(listed, ports.station, &ports.assistant_names, &undone))
            .collect(),
        next: page.next.map(|next| next.to_string()),
    })
}

/// Which writes of the page are undone, and by which write, read in one read after the page.
async fn undone_of<J>(
    ports: &JournalPorts<'_, J>,
    page: &ChangesPage,
) -> Result<UndoneWrites, ErrorDto>
where
    J: ChangeJournalReading,
    J::Error: Display,
{
    let writes: Vec<_> = page.changes.iter().map(|listed| listed.write).collect();
    read_undone_writes(ports.journal, &writes)
        .await
        .map_err(ErrorDto::database)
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
    let undone = undone_of(ports, &page).await?;
    let requests = RequestsOfAPage::of(ports, &page.changes).await?;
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
        let line = requests.line_of(&listed, ports.station_time);
        let change = shown_change_of(listed, ports.station, &ports.assistant_names, &undone, line);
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
/// changes alone, and the number of its writes and of every write.
pub async fn list_actors_inner<J>(ports: &JournalPorts<'_, J>) -> Result<JournalActors, ErrorDto>
where
    J: ChangeJournalReading,
    J::Error: Display,
{
    let actors = list_actors(ports.journal)
        .await
        .map_err(ErrorDto::database)?;
    Ok(JournalActors {
        count_shown: shown_number(actors.iter().map(|counted| counted.write_count).sum()),
        actors: actors
            .iter()
            .map(|counted| CountedActor {
                actor: actor_of(&counted.actor, ports.station, &ports.assistant_names),
                count_shown: shown_number(counted.write_count),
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

pub(super) fn actor_of(
    actor: &ActorKey,
    this_station: StationId,
    names: &AssistantNames,
) -> JournalActor {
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
            name_shown: names.shown(name),
        },
        ActorKey::System { name } => JournalActor::System {
            key,
            name: name.clone(),
            name_shown: crate::journal::system_shown(name),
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

pub(super) fn action_of(action: ChangeAction) -> JournalAction {
    match action {
        ChangeAction::Created => JournalAction::Created,
        ChangeAction::Changed => JournalAction::Changed,
        ChangeAction::Deleted => JournalAction::Deleted,
    }
}

fn shown_change_of(
    listed: ListedChange,
    this_station: StationId,
    given: &AssistantNames,
    undone: &UndoneWrites,
    request: Option<RequestLine>,
) -> ShownJournalChange {
    let ListedChange {
        write,
        entry,
        actor,
        object_names,
        at_the_station,
        mut others,
        entries: _,
    } = listed;
    let kind = entry.object_kind();
    let mut names = names_shown(kind, &object_names);
    let mut detail = detail_shown(kind, entry.action(), entry.fields(), &names, &object_names);
    let mut verb_shown = None;
    let mut refused = None;
    match request {
        Some(RequestLine::Said {
            request,
            verb,
            object,
            detail: said,
        }) => {
            verb_shown = Some(verb);
            refused = Some(request);
            names.name = object;
            detail = said;
        }
        // The request an acceptance decides is said by who asked it, not counted among the others.
        Some(RequestLine::Accepted { asked }) => {
            others.retain(|(other, _)| other != comptoir_requests::REQUEST_OBJECT_KIND);
            detail = Some(match detail {
                Some(detail) => format!("{asked} {detail}"),
                None => asked,
            });
        }
        None => {}
    }
    ShownJournalChange {
        id: entry.id().hyphenated().to_string(),
        write: write.to_string(),
        happened_at: entry
            .happened_at()
            .to_rfc3339_opts(SecondsFormat::Millis, true),
        time: at_the_station.time.format("%H:%M").to_string(),
        actor: actor_of(&actor, this_station, given),
        action: action_of(entry.action()),
        said: said_of(kind),
        detail_shown: with_its_declared_name(
            &actor,
            given,
            with_its_source(entry.source(), with_the_others(detail, &others)),
        ),
        names_shown: names,
        verb_shown,
        request: refused,
        undoes: entry.undoes().map(|undone| undone.to_string()),
        undone_by: undone.undone_by(write).map(|undo| undo.to_string()),
    }
}

fn change_of(
    listed: ListedChange,
    this_station: StationId,
    names: &AssistantNames,
    undone: &UndoneWrites,
) -> JournalChange {
    let ListedChange {
        write,
        entry,
        actor,
        object_names,
        at_the_station,
        others: _,
        entries,
    } = listed;
    JournalChange {
        id: entry.id().hyphenated().to_string(),
        write: write.to_string(),
        happened_at: entry
            .happened_at()
            .to_rfc3339_opts(SecondsFormat::Millis, true),
        day: at_the_station.day.to_string(),
        time: at_the_station.time.format("%H:%M").to_string(),
        actor: actor_of(&actor, this_station, names),
        action: action_of(entry.action()),
        object: object_of(entry.object_kind(), entry.object_id(), object_names),
        fields: entry.fields().iter().map(field_of).collect(),
        source: entry.source().and_then(JournalSource::of),
        entries: entries.into_iter().map(entry_of).collect(),
        undoes: entry.undoes().map(|undone| undone.to_string()),
        undone_by: undone.undone_by(write).map(|undo| undo.to_string()),
    }
}

fn object_of(kind: &str, id: &str, names: Vec<ObjectName>) -> JournalObject {
    JournalObject {
        kind: kind.to_string(),
        id: id.to_string(),
        names: names
            .into_iter()
            .map(|named| JournalObjectName {
                kind: named.kind,
                id: named.id,
                name: named.name,
            })
            .collect(),
    }
}

fn entry_of(listed: ListedEntry) -> JournalEntry {
    let ListedEntry {
        entry,
        object_names,
        ..
    } = listed;
    JournalEntry {
        id: entry.id().hyphenated().to_string(),
        action: action_of(entry.action()),
        object: object_of(entry.object_kind(), entry.object_id(), object_names),
        fields: entry.fields().iter().map(field_of).collect(),
    }
}

/// The detail of a change closed by the other objects of its write counted by kind: `8
/// composants, 5 étapes.`, alone when nothing else is said.
fn with_the_others(detail: Option<String>, others: &[(String, u64)]) -> Option<String> {
    match (detail, others_shown(others)) {
        (Some(detail), Some(others)) => Some(format!("{detail} {others}")),
        (detail, others) => detail.or(others),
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
        Source::Invoice => "Depuis une facture.",
    };
    Some(match detail {
        Some(detail) => format!("{said} {detail}"),
        None => said.to_string(),
    })
}

/// The detail of a change by an assistant the screens say by another name than the one it declared,
/// opened by that name: `Déclaré comme local-agent-mode-comptoir.`, so that the journal's own word
/// stays readable.
fn with_its_declared_name(
    actor: &ActorKey,
    given: &AssistantNames,
    detail: Option<String>,
) -> Option<String> {
    let ActorKey::Assistant { name, .. } = actor else {
        return detail;
    };
    if given.shown(name) == *name {
        return detail;
    }
    let said = format!("Déclaré comme {name}.");
    Some(match detail {
        Some(detail) => format!("{said} {detail}"),
        None => said,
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
