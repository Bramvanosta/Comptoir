use comptoir_kernel::{CalendarDay, StationTime, TimeAtTheStation, folded_for_a_search};

use super::journal_reading::{ActorWithItsWrites, ChangeJournalReading, WritesAsked};
use super::names_of_objects::{NamesOfTheJournal, names_at_their_entries};
use super::write_reading::WriteReading;
use crate::domain::actor_key::ActorKey;
use crate::domain::change_entry::{ChangeEntry, RecordedEntry};
use crate::domain::object_naming::{ObjectName, ObjectNamings};
use crate::domain::write::{JournalWrite, WriteId};

/// How many writes a page of the journal holds at most.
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
    /// Only the writes of this actor, when given.
    pub actor: Option<ActorKey>,
    /// The writes after this mark, which a page gave as its `next`; the first page without one.
    pub after: Option<i64>,
    /// Only the writes one of whose objects is named, at its entry, by a name that holds this
    /// text, whatever its accents, its ligatures and its case, when given; a text of spaces alone
    /// searches nothing.
    pub search: Option<String>,
}

/// An entry of a write, with the names its object had then.
#[derive(Clone, Debug, PartialEq)]
pub struct ListedEntry {
    pub recording_number: i64,
    pub entry: ChangeEntry,
    pub object_names: Vec<ObjectName>,
}

/// A write, told by one of its entries (`JournalWrite::subject`), with what a sentence says of it
/// beside what it holds.
#[derive(Clone, Debug, PartialEq)]
pub struct ListedChange {
    /// The identifier of the write.
    pub write: WriteId,
    /// The entry the write is told by: its lead, which names the write, otherwise its first entry.
    pub entry: ChangeEntry,
    /// Its actor, with the key that lists its writes alone.
    pub actor: ActorKey,
    /// The objects the told entry's object is named by, with their names at the time of the write.
    pub object_names: Vec<ObjectName>,
    /// The day and the time of the write at the station.
    pub at_the_station: TimeAtTheStation,
    /// The objects of the write other than the one it is told by, each once, counted by their
    /// kind, the kinds in the order of their first entry.
    pub others: Vec<(String, u64)>,
    /// Every entry of the write, the one it is told by included, in the order of their recording,
    /// each with the names its object had then: what an inspector reads one by one.
    pub entries: Vec<ListedEntry>,
}

/// A page of the journal.
#[derive(Clone, Debug, PartialEq)]
pub struct ChangesPage {
    pub changes: Vec<ListedChange>,
    /// The mark that asks for the writes after this page, nothing on the last page: the recording
    /// number of the first entry of its last write, so the next page follows it whatever is
    /// recorded meanwhile.
    pub next: Option<i64>,
    /// Today at the station, and the day before, which the changes are grouped under.
    pub today: CalendarDay,
    pub yesterday: CalendarDay,
    /// The day at the station of the write the page follows, the last of the page before, when the
    /// page is asked after a mark and that write is one the page could hold: a day the page starts
    /// on goes on from that page when it is this one.
    pub day_followed: Option<CalendarDay>,
}

/// A page of the change journal, one change per write, the latest first, fifty at most, of one
/// actor when one is given, each told by its entry (`JournalWrite::subject`) with its actor, the
/// names its objects had then, its day and time at the station, the other objects it holds counted
/// by kind and its entries. A bounded number of reads whatever the number of entries: one of the
/// page and one per level of names (see `names_at_their_entries`). After a mark, the read of the
/// page starts at the entry of the mark, which tells the day the page follows and is not listed.
///
/// With a search, only the writes one of whose entries names an object by a name, as the journal
/// held it at the entry, that holds the text searched: the names of every entry are read first,
/// in one read (`NamesOfTheJournal`), then the page of the writes that hold an entry found, named
/// from that read; two reads whatever the journal holds.
pub async fn list_changes<J: ChangeJournalReading>(
    ports: ListChangesPorts<'_, J>,
    request: ListChangesRequest,
) -> Result<ChangesPage, J::Error> {
    let search = request
        .search
        .as_deref()
        .filter(|search| !folded_for_a_search(search).is_empty());
    let names = match search {
        Some(search) => {
            let names = NamesOfTheJournal::read(ports.journal, ports.namings).await?;
            let mut found = names.entries_named_with(search);
            // The entry of the mark is read as the write the page follows, whatever it names.
            if let Some(mark) = request.after
                && let Err(at) = found.binary_search(&mark)
            {
                found.insert(at, mark);
            }
            Some((names, found))
        }
        None => None,
    };
    let today = ports.station_time.today();
    // The entry of the mark is read too, as a write of its own: the entries before the next
    // recording number, the mark being the first entry of its write.
    let from_the_mark = request.after.and_then(|mark| mark.checked_add(1));
    let mut read = ports
        .journal
        .latest_writes(WritesAsked {
            count: CHANGES_PER_PAGE + 1 + usize::from(from_the_mark.is_some()),
            before: from_the_mark.or(request.after),
            actor: request.actor.as_ref(),
            holding: names.as_ref().map(|(_, found)| found.as_slice()),
        })
        .await?;
    let followed = match read.first() {
        Some(first)
            if first.entries().last().map(|last| last.recording_number) == request.after =>
        {
            Some(read.remove(0))
        }
        _ => None,
    };
    let day_followed = followed.map(|followed| {
        ports
            .station_time
            .at_the_station(followed.subject().entry.happened_at())
            .day
    });
    let more = read.len() > CHANGES_PER_PAGE;
    read.truncate(CHANGES_PER_PAGE);
    let entries: Vec<RecordedEntry> = read
        .iter()
        .flat_map(|write| write.entries().iter().cloned())
        .collect();
    let mut names = match names {
        Some((names, _)) => names.names_at_their_entries(&entries),
        None => names_at_their_entries(ports.journal, ports.namings, &entries).await?,
    }
    .into_iter();
    let next = more
        .then(|| read.last().map(|last| last.entries()[0].recording_number))
        .flatten();
    let changes = read
        .into_iter()
        .map(|write| listed(&ports, write, &mut names))
        .collect();
    Ok(ChangesPage {
        changes,
        next,
        today,
        yesterday: today.previous(),
        day_followed,
    })
}

/// One write of the journal as a page lists it, by its identifier, with the names its objects had
/// then (CPT-16.9): what the inspector of a write reads before it is undone, and what names the
/// object a later write changed. Nothing when the journal holds no write of that identifier. The
/// write, then one read per level of names.
pub async fn read_listed_write<J>(
    ports: ListChangesPorts<'_, J>,
    write: WriteId,
) -> Result<Option<ListedChange>, <J as ChangeJournalReading>::Error>
where
    J: ChangeJournalReading + WriteReading<Error = <J as ChangeJournalReading>::Error>,
{
    let Some(read) = ports.journal.write_of_the_entry(write.uuid()).await? else {
        return Ok(None);
    };
    if read.id() != write {
        return Ok(None);
    }
    let entries: Vec<RecordedEntry> = read.entries().to_vec();
    let names = names_at_their_entries(ports.journal, ports.namings, &entries).await?;
    let mut names = names.into_iter();
    Ok(Some(listed(&ports, read, &mut names)))
}

/// The writes of these identifiers as a page lists them, with the names their objects had then:
/// what lists the requests by the writes of their askings. The writes in one read, then one read
/// per level of names for all of them, whatever their number; in the order of their first entry.
pub async fn read_listed_writes<J>(
    ports: ListChangesPorts<'_, J>,
    writes: &[WriteId],
) -> Result<Vec<ListedChange>, <J as ChangeJournalReading>::Error>
where
    J: ChangeJournalReading + WriteReading<Error = <J as ChangeJournalReading>::Error>,
{
    let read = ports.journal.writes_of_the_ids(writes).await?;
    let entries: Vec<RecordedEntry> = read
        .iter()
        .flat_map(|write| write.entries().iter().cloned())
        .collect();
    let names = names_at_their_entries(ports.journal, ports.namings, &entries).await?;
    let mut names = names.into_iter();
    Ok(read
        .into_iter()
        .map(|write| listed(&ports, write, &mut names))
        .collect())
}

/// A write as it is listed, the names of its entries taken in their order from `names`.
fn listed<J>(
    ports: &ListChangesPorts<'_, J>,
    write: JournalWrite,
    names: &mut impl Iterator<Item = Vec<ObjectName>>,
) -> ListedChange {
    let subject = write.subject().recording_number;
    let others = write.others_by_kind();
    let id = write.id();
    let entries: Vec<ListedEntry> = write
        .into_entries()
        .into_iter()
        .map(|recorded| ListedEntry {
            recording_number: recorded.recording_number,
            entry: recorded.entry,
            object_names: names.next().unwrap_or_default(),
        })
        .collect();
    let told = entries
        .iter()
        .find(|listed| listed.recording_number == subject)
        .unwrap_or(&entries[0]);
    ListedChange {
        write: id,
        entry: told.entry.clone(),
        actor: ActorKey::of_entry(&told.entry),
        object_names: told.object_names.clone(),
        at_the_station: ports.station_time.at_the_station(told.entry.happened_at()),
        others,
        entries,
    }
}

/// Every actor of the journal once, the one whose latest entry was recorded last first, each with
/// its key and the number of its writes: what the journal can be filtered by. One read whatever
/// the number of entries.
pub async fn list_actors<J: ChangeJournalReading>(
    journal: &J,
) -> Result<Vec<ActorWithItsWrites>, J::Error> {
    journal.entry_actors().await
}
