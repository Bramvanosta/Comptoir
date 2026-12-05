use comptoir_kernel::{CalendarDay, StationTime, TimeAtTheStation};

use super::journal_reading::{ActorWithItsEntries, ChangeJournalReading, EntriesAsked};
use super::names_of_objects::names_at_their_entries;
use crate::domain::actor_key::ActorKey;
use crate::domain::change_entry::ChangeEntry;
use crate::domain::object_naming::{ObjectName, ObjectNamings};

/// How many entries a page of the journal holds at most.
pub const CHANGES_PER_PAGE: usize = 50;

/// What the journal is listed through: its reading, how each kind of object is named (composed
/// where the contexts that own them meet), and the time at the station its changes are told at.
pub struct ListChangesPorts<'a, J> {
    pub journal: &'a J,
    pub namings: ObjectNamings,
    pub station_time: &'a dyn StationTime,
}

/// Which page of the journal is asked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListChangesRequest {
    /// Only the entries of this actor, when given.
    pub actor: Option<ActorKey>,
    /// The entries after this mark, which a page gave as its `next`; the first page without one.
    pub after: Option<i64>,
}

/// An entry, with what a sentence says of it beside what it holds.
#[derive(Clone, Debug, PartialEq)]
pub struct ListedChange {
    pub entry: ChangeEntry,
    /// Its actor, with the key that lists its entries alone.
    pub actor: ActorKey,
    /// The objects the entry's object is named by, with their names at the time of the entry.
    pub object_names: Vec<ObjectName>,
    /// The day and the time of the change at the station.
    pub at_the_station: TimeAtTheStation,
}

/// A page of the journal.
#[derive(Clone, Debug, PartialEq)]
pub struct ChangesPage {
    pub changes: Vec<ListedChange>,
    /// The mark that asks for the entries after this page, nothing on the last page: the
    /// recording number of its last entry, so the next page follows it whatever is recorded
    /// meanwhile.
    pub next: Option<i64>,
    /// Today at the station, and the day before, which the changes are grouped under.
    pub today: CalendarDay,
    pub yesterday: CalendarDay,
    /// The day at the station of the entry the page follows, the last of the page before, when the
    /// page is asked after a mark and that entry is one the page could hold: a day the page starts
    /// on goes on from that page when it is this one.
    pub day_followed: Option<CalendarDay>,
}

/// A page of the change journal, the latest entry first, fifty at most, of one actor when one is
/// given, each with its actor, the names its object had then and its day and time at the station.
/// A bounded number of reads whatever the number of entries: one of the page and one per level of
/// names (see `names_at_their_entries`). After a mark, the read of the page starts at the entry of
/// the mark, which tells the day the page follows and is not listed.
pub async fn list_changes<J: ChangeJournalReading>(
    ports: ListChangesPorts<'_, J>,
    request: ListChangesRequest,
) -> Result<ChangesPage, J::Error> {
    let today = ports.station_time.today();
    // The entry of the mark is read too: the entries before the next recording number.
    let from_the_mark = request.after.and_then(|mark| mark.checked_add(1));
    let mut read = ports
        .journal
        .latest_entries(EntriesAsked {
            count: CHANGES_PER_PAGE + 1 + usize::from(from_the_mark.is_some()),
            before: from_the_mark.or(request.after),
            actor: request.actor.as_ref(),
        })
        .await?;
    let followed = match read.first() {
        Some(first) if Some(first.recording_number) == request.after => Some(read.remove(0)),
        _ => None,
    };
    let day_followed = followed.map(|followed| {
        ports
            .station_time
            .at_the_station(followed.entry.happened_at())
            .day
    });
    let more = read.len() > CHANGES_PER_PAGE;
    read.truncate(CHANGES_PER_PAGE);
    let names = names_at_their_entries(ports.journal, ports.namings, &read).await?;
    let next = more
        .then(|| read.last().map(|last| last.recording_number))
        .flatten();
    let changes = read
        .into_iter()
        .zip(names)
        .map(|(recorded, object_names)| ListedChange {
            actor: ActorKey::of_entry(&recorded.entry),
            at_the_station: ports
                .station_time
                .at_the_station(recorded.entry.happened_at()),
            entry: recorded.entry,
            object_names,
        })
        .collect();
    Ok(ChangesPage {
        changes,
        next,
        today,
        yesterday: today.previous(),
        day_followed,
    })
}

/// Every actor of the journal once, the one whose latest entry was recorded last first, each with
/// its key and the number of its entries: what the journal can be filtered by. One read whatever
/// the number of entries.
pub async fn list_actors<J: ChangeJournalReading>(
    journal: &J,
) -> Result<Vec<ActorWithItsEntries>, J::Error> {
    journal.entry_actors().await
}
