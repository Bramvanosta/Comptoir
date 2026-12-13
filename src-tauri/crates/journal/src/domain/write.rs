//! A write: the entries one write unit recorded, which all take one time and one identifier, and
//! the write an undo undoes (CPT-16.6).

use std::fmt;

use uuid::Uuid;

use super::change_entry::RecordedEntry;

/// The identifier of a write: the identifier of its first entry, which the write unit gives every
/// entry it records. An entry written before writes were kept holds none; its write is still
/// named by its first entry, as `JournalWrite` reads it, so that every write of the journal, an
/// older one included, has one identifier and an undo can name it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WriteId(Uuid);

impl WriteId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn uuid(self) -> Uuid {
        self.0
    }
}

impl fmt::Display for WriteId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.hyphenated().fmt(f)
    }
}

/// The entries of one write, in the order of their recording, with its identifier.
#[derive(Clone, Debug, PartialEq)]
pub struct JournalWrite {
    id: WriteId,
    entries: Vec<RecordedEntry>,
}

impl JournalWrite {
    /// The write of the entry recorded under `number`, read among `journal`, entries in the order
    /// of their recording that hold at least every entry of its write; none when `journal` does
    /// not hold it. An entry that holds the identifier of its write is with the entries that hold
    /// the same. One written before writes were kept holds none: its write is the entries that
    /// hold none either, of its time, its station and its actor, whose recording numbers follow
    /// each other around it, as a unit records its entries under the lock of writing with one
    /// time read once. Two older units a clock gave one time stay mixed: nothing kept tells them
    /// apart.
    pub fn of_the_entry(number: i64, journal: &[RecordedEntry]) -> Option<Self> {
        let at = journal.iter().position(|r| r.recording_number == number)?;
        let entry = &journal[at].entry;
        let entries: Vec<RecordedEntry> = match entry.write() {
            Some(write) => journal
                .iter()
                .filter(|r| r.entry.write() == Some(write))
                .cloned()
                .collect(),
            None => {
                let same: Vec<&RecordedEntry> = journal
                    .iter()
                    .filter(|r| {
                        r.entry.write().is_none()
                            && r.entry.happened_at() == entry.happened_at()
                            && r.entry.station() == entry.station()
                            && r.entry.actor() == entry.actor()
                    })
                    .collect();
                let at = same.iter().position(|r| r.recording_number == number)?;
                let first = (0..at)
                    .rev()
                    .take_while(|&i| same[i].recording_number == same[i + 1].recording_number - 1)
                    .last()
                    .unwrap_or(at);
                let last = (at + 1..same.len())
                    .take_while(|&i| same[i].recording_number == same[i - 1].recording_number + 1)
                    .last()
                    .unwrap_or(at);
                same[first..=last].iter().map(|r| (*r).clone()).collect()
            }
        };
        let first = entries.first()?;
        let id = first
            .entry
            .write()
            .unwrap_or_else(|| WriteId::new(first.entry.id()));
        Some(Self { id, entries })
    }

    pub fn id(&self) -> WriteId {
        self.id
    }

    pub fn entries(&self) -> &[RecordedEntry] {
        &self.entries
    }

    pub fn into_entries(self) -> Vec<RecordedEntry> {
        self.entries
    }
}
