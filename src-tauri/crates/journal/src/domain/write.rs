//! A write: the entries one write unit recorded, which all take one time and one identifier, and
//! the write an undo undoes (CPT-16.6).

use std::fmt;

use uuid::Uuid;

use super::change_entry::RecordedEntry;

/// The identifier of a write: the identifier of its lead entry, the change the write is about,
/// which the use case names (CPT-16.16), otherwise of its first entry; the write unit gives it to
/// every entry it records. An entry written before writes were kept holds none; its write is still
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

    /// The writes of entries that each hold the identifier of their write, read in the order of
    /// their recording: one per identifier, in the order of its first entry.
    pub fn of_the_ids(journal: &[RecordedEntry]) -> Vec<Self> {
        let mut writes: Vec<Self> = Vec::new();
        for recorded in journal {
            let Some(id) = recorded.entry.write() else {
                continue;
            };
            match writes.iter_mut().find(|write| write.id == id) {
                Some(write) => write.entries.push(recorded.clone()),
                None => writes.push(Self {
                    id,
                    entries: vec![recorded.clone()],
                }),
            }
        }
        writes
    }

    /// The writes of entries read latest first, as the journal is listed, the latest write first,
    /// each with its entries back in the order of their recording. An entry is of the write of the
    /// entry read just before it, the one recorded after it, when both hold one identifier of a
    /// write, or when both hold none and share a time, a station and an actor with recording
    /// numbers that follow each other, as `of_the_entry` reads a write: a write unit records its
    /// entries one after the other.
    pub fn of_the_latest(latest_first: impl IntoIterator<Item = RecordedEntry>) -> Vec<Self> {
        let mut writes: Vec<Vec<RecordedEntry>> = Vec::new();
        for recorded in latest_first {
            match writes.last_mut() {
                Some(write)
                    if write
                        .last()
                        .is_some_and(|newer| continues(&recorded, newer)) =>
                {
                    write.push(recorded);
                }
                _ => writes.push(vec![recorded]),
            }
        }
        writes
            .into_iter()
            .map(|mut entries| {
                entries.reverse();
                let first = &entries[0].entry;
                let id = first.write().unwrap_or_else(|| WriteId::new(first.id()));
                Self { id, entries }
            })
            .collect()
    }

    /// The entry the write is told by: its lead, the entry whose identifier names the write, which
    /// the use case named (a recipe created from a draft after the articles it creates, an
    /// article deleted after the offers and the components a merge moved), otherwise its first
    /// entry, as for a write recorded before writes were kept.
    pub fn subject(&self) -> &RecordedEntry {
        self.entries
            .iter()
            .find(|recorded| WriteId::new(recorded.entry.id()) == self.id)
            .unwrap_or(&self.entries[0])
    }

    /// The objects of the write other than the one it is told by, each once, counted by their
    /// kind, the kinds in the order of their first entry: a recipe created with its components and
    /// its steps holds `recipe-component` 4 times and `recipe-step` twice.
    pub fn others_by_kind(&self) -> Vec<(String, u64)> {
        let subject = &self.subject().entry;
        let mut objects: Vec<(&str, &str)> = Vec::new();
        for recorded in &self.entries {
            let object = (recorded.entry.object_kind(), recorded.entry.object_id());
            let is_the_subject = object == (subject.object_kind(), subject.object_id());
            if !is_the_subject && !objects.contains(&object) {
                objects.push(object);
            }
        }
        let mut counted: Vec<(String, u64)> = Vec::new();
        for (kind, _) in objects {
            match counted.iter_mut().find(|(told, _)| told == kind) {
                Some((_, count)) => *count += 1,
                None => counted.push((kind.to_string(), 1)),
            }
        }
        counted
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

/// Whether `older` is of the write of `newer`, the entry recorded just after it among those read.
fn continues(older: &RecordedEntry, newer: &RecordedEntry) -> bool {
    let (before, after) = (&older.entry, &newer.entry);
    match (before.write(), after.write()) {
        (Some(write), Some(next)) => write == next,
        (None, None) => {
            before.happened_at() == after.happened_at()
                && before.station() == after.station()
                && before.actor() == after.actor()
                && older.recording_number.checked_add(1) == Some(newer.recording_number)
        }
        _ => false,
    }
}
