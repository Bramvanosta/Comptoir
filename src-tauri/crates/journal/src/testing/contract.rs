//! The contract every adapter of the write unit passes, run against the real adapter and against
//! the one in memory. A context declares its stores; here an example store of notes stands for
//! them, which each adapter implements. An adapter gives a harness: the unit composed with the
//! clock, the identifiers and the station of the case, and what it kept, read back as the adapter
//! stores it.

use std::fmt;
use std::sync::Arc;

use chrono::{DateTime, Utc};
use comptoir_kernel::IdGenerator;
use serde_json::json;
use uuid::Uuid;

use super::InMemoryFailure;
use super::doubles::{AdvancingClock, FixedClock, IdsInOrder, SameIdEveryTime};
use crate::application::write_unit::{ChangeRecorder, Entries, Outcome, WriteFailure, WriteUnit};
use crate::domain::actor::Actor;
use crate::domain::change_entry::RecordedEntry;
use crate::domain::change_entry::{ChangeAction, EntryOutcome, FieldChange, ObjectChange, Source};
use crate::domain::station::StationId;
use crate::domain::write::WriteId;

/// An example object a unit writes: a note, by its identifier, with its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExampleNote {
    pub id: String,
    pub text: String,
}

/// An example note of this identifier, its text `Note exemple`.
pub fn example_note(id: &str) -> ExampleNote {
    ExampleNote {
        id: id.to_string(),
        text: "Note exemple".to_string(),
    }
}

/// The change of a note created, as a use case tells it to the journal.
pub fn note_created(note: &ExampleNote) -> ObjectChange {
    ObjectChange {
        object_kind: "example-note".to_string(),
        object_id: note.id.clone(),
        action: ChangeAction::Created,
        fields: vec![FieldChange::created("text", json!(note.text))],
    }
}

/// The example store a context would declare: the notes, read and written inside a unit. Writing
/// a note whose identifier is taken fails, as a primary key refuses it. Beside them, example
/// invoices, which the change journal does not tell (decisions.md, "The choices of the tickets of
/// M5", 2): their store tells the unit what it changed, as an invoice store does.
// Test support only, awaited where it is called: no bound on its futures is needed.
#[allow(async_fn_in_trait)]
pub trait ExampleNotes {
    type Error;
    async fn write(&mut self, note: &ExampleNote) -> Result<(), Self::Error>;
    /// The notes, in the order of their identifiers.
    async fn all(&mut self) -> Result<Vec<ExampleNote>, Self::Error>;
    /// Writes the example invoice of this identifier, a write kept outside the journal.
    async fn write_invoice(&mut self, id: &str) -> Result<(), Self::Error>;
}

/// The example store in memory.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InMemoryNotes {
    pub notes: Vec<ExampleNote>,
    pub invoices: Vec<String>,
}

impl InMemoryNotes {
    /// The store with its invoices masked: what the unit compares when its work keeps an invoice
    /// outside the journal (`InMemoryWriteUnit::keeping_invoices_outside_the_journal`).
    pub fn without_invoices(&self) -> Self {
        Self {
            notes: self.notes.clone(),
            invoices: Vec::new(),
        }
    }
}

impl ExampleNotes for InMemoryNotes {
    type Error = InMemoryFailure;

    async fn write(&mut self, note: &ExampleNote) -> Result<(), InMemoryFailure> {
        if self.notes.iter().any(|kept| kept.id == note.id) {
            return Err(InMemoryFailure(format!("the note {} exists", note.id)));
        }
        self.notes.push(note.clone());
        self.notes.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(())
    }

    async fn all(&mut self) -> Result<Vec<ExampleNote>, InMemoryFailure> {
        Ok(self.notes.clone())
    }

    async fn write_invoice(&mut self, id: &str) -> Result<(), InMemoryFailure> {
        self.invoices.push(id.to_string());
        self.invoices.sort();
        Ok(())
    }
}

/// What the contract needs of an adapter of the write unit.
// Test support only, awaited where it is called: no bound on its futures is needed.
#[allow(async_fn_in_trait)]
pub trait WriteUnitHarness: Sized {
    type Error: std::error::Error + Send + Sync + 'static;
    type Notes: ExampleNotes<Error = Self::Error>;
    type Unit: WriteUnit<Stores = Self::Notes, Error = Self::Error>;

    /// Empty stores, and the unit that writes into them, which makes its entries with `recorder`.
    async fn new(recorder: ChangeRecorder) -> Self;
    fn unit(&self) -> &Self::Unit;
    /// The notes kept, in the order of their identifiers, read back from the store.
    async fn notes(&self) -> Vec<ExampleNote>;
    /// The identifiers of the example invoices kept, in their order, read back from the store.
    async fn invoices(&self) -> Vec<String>;
    /// The entries kept, in the order of their recording numbers, read back from the store.
    async fn recorded(&self) -> Vec<RecordedEntry>;
}

/// An example time.
pub fn time(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .unwrap_or_else(|e| panic!("{text}: {e}"))
        .to_utc()
}

/// The station of the examples.
pub fn example_station() -> StationId {
    StationId::new(Uuid::from_u128(0x0193_0000_0000_7000_8000_0000_0000_0001))
}

fn assistant() -> Actor {
    Actor::Assistant {
        name: "Assistant exemple".to_string(),
    }
}

/// Runs a unit that writes these notes and records their creation, then commits.
pub async fn write_notes<U, N>(
    unit: &U,
    actor: &Actor,
    notes: &[ExampleNote],
) -> Result<(), WriteFailure<U::Error>>
where
    U: WriteUnit<Stores = N>,
    N: ExampleNotes<Error = U::Error>,
{
    unit.run(actor, async |stores: &mut N, entries: &mut Entries| {
        for note in notes {
            stores.write(note).await?;
            entries.record(note_created(note));
        }
        Ok(Outcome::Commit(()))
    })
    .await
}

fn expect_written<E: fmt::Display>(result: Result<(), WriteFailure<E>>, unit: &str) {
    result.unwrap_or_else(|e| panic!("{unit}: {e}"));
}

/// AC1: the rows of the change and the entries are committed together, each entry with its
/// actor, the station, the time of the clock, read inside the unit, and a recording number above
/// every earlier one.
pub async fn ac1_the_change_and_its_entries_are_committed_together<H: WriteUnitHarness>() {
    let clock = Arc::new(FixedClock::at(time("2026-01-15T09:30:00.123456789Z")));
    let harness = H::new(ChangeRecorder::new(
        clock.clone(),
        Arc::new(IdsInOrder::default()),
        example_station(),
    ))
    .await;
    let first = example_note("note-1");
    expect_written(
        write_notes(harness.unit(), &Actor::Person, std::slice::from_ref(&first)).await,
        "the first unit",
    );

    let others = [example_note("note-2"), example_note("note-3")];
    let second = harness
        .unit()
        .run(
            &assistant(),
            async |stores: &mut H::Notes, entries: &mut Entries| {
                // The time of the unit is read inside it.
                clock.set(time("2026-01-15T09:31:00Z"));
                for note in &others {
                    stores.write(note).await?;
                    entries.record(note_created(note));
                }
                Ok(Outcome::Commit(()))
            },
        )
        .await;
    expect_written(second, "the second unit");

    assert_eq!(
        harness.notes().await,
        [first.clone(), others[0].clone(), others[1].clone()]
    );
    let recorded = harness.recorded().await;
    let told: Vec<_> = recorded
        .iter()
        .map(|r| {
            (
                r.entry.id(),
                r.entry.actor().clone(),
                r.entry.station(),
                r.entry.happened_at(),
                r.entry.object_change(),
            )
        })
        .collect();
    assert_eq!(
        told,
        [
            (
                Uuid::from_u128(1),
                Actor::Person,
                example_station(),
                time("2026-01-15T09:30:00.123456789Z"),
                note_created(&first),
            ),
            (
                Uuid::from_u128(2),
                assistant(),
                example_station(),
                time("2026-01-15T09:31:00Z"),
                note_created(&others[0]),
            ),
            (
                Uuid::from_u128(3),
                assistant(),
                example_station(),
                time("2026-01-15T09:31:00Z"),
                note_created(&others[1]),
            ),
        ]
    );
    let numbers: Vec<i64> = recorded.iter().map(|r| r.recording_number).collect();
    assert!(
        numbers.windows(2).all(|pair| pair[0] < pair[1]),
        "each recording number is above every earlier one: {numbers:?}"
    );
}

/// A store with one unit committed, `note-1` and its entry, before the unit under test.
async fn with_one_unit_committed<H: WriteUnitHarness>(
    ids: Arc<dyn IdGenerator>,
) -> (H, Vec<ExampleNote>, Vec<RecordedEntry>) {
    let clock = Arc::new(FixedClock::at(time("2026-01-15T09:30:00Z")));
    let harness = H::new(ChangeRecorder::new(clock, ids, example_station())).await;
    expect_written(
        write_notes(harness.unit(), &Actor::Person, &[example_note("note-1")]).await,
        "the unit before",
    );
    let notes = harness.notes().await;
    let recorded = harness.recorded().await;
    (harness, notes, recorded)
}

async fn assert_nothing_kept<H: WriteUnitHarness>(
    harness: &H,
    notes: &[ExampleNote],
    recorded: &[RecordedEntry],
) {
    assert_eq!(harness.notes().await, notes, "the notes are those before");
    assert!(harness.invoices().await.is_empty(), "no invoice is kept");
    assert_eq!(
        harness.recorded().await,
        recorded,
        "the entries are those before"
    );
}

/// AC2: a unit whose change fails, here a note written whose identifier is taken, keeps neither
/// the change nor any entry, and returns the failure.
pub async fn ac2_a_change_that_fails_keeps_neither_the_change_nor_any_entry<H: WriteUnitHarness>() {
    let (harness, notes, recorded) =
        with_one_unit_committed::<H>(Arc::new(IdsInOrder::default())).await;
    let failure = write_notes(
        harness.unit(),
        &Actor::Person,
        &[example_note("note-2"), example_note("note-1")],
    )
    .await;
    assert!(
        matches!(failure, Err(WriteFailure::Failed(_))),
        "the failure of the change is returned: {failure:?}"
    );
    assert_nothing_kept(&harness, &notes, &recorded).await;
}

/// AC2: a unit one of whose entries cannot be recorded, here since it has the identifier of
/// another, keeps neither the change nor any entry, and returns the failure.
pub async fn ac2_an_entry_that_fails_keeps_neither_the_change_nor_any_entry<H: WriteUnitHarness>() {
    let (harness, notes, recorded) =
        with_one_unit_committed::<H>(Arc::new(SameIdEveryTime(Uuid::from_u128(7)))).await;
    let failure = write_notes(harness.unit(), &Actor::Person, &[example_note("note-2")]).await;
    assert!(
        matches!(failure, Err(WriteFailure::Failed(_))),
        "the failure of the entry is returned: {failure:?}"
    );
    assert_nothing_kept(&harness, &notes, &recorded).await;
}

/// AC2: a unit one of whose entries cannot be made keeps neither the change nor any entry, and
/// returns the refusal.
pub async fn ac2_an_entry_refused_keeps_neither_the_change_nor_any_entry<H: WriteUnitHarness>() {
    let (harness, notes, recorded) =
        with_one_unit_committed::<H>(Arc::new(IdsInOrder::default())).await;
    let second = example_note("note-2");
    let failure = harness
        .unit()
        .run(
            &Actor::Person,
            async |stores: &mut H::Notes, entries: &mut Entries| {
                stores.write(&second).await?;
                entries.record(note_created(&second));
                let mut refused = note_created(&second);
                refused.action = ChangeAction::Changed;
                entries.record(refused);
                Ok(Outcome::Commit(()))
            },
        )
        .await;
    assert!(
        matches!(
            &failure,
            Err(WriteFailure::Refused(refusal))
                if refusal.outcome == EntryOutcome::ValuesAgainstAction
                    && refusal.message
                        == "the field text of the example-note note-2 does not hold what a \
                            changed object has: its value before and its value after"
        ),
        "the refusal of the entry is returned: {failure:?}"
    );
    assert_nothing_kept(&harness, &notes, &recorded).await;
}

/// A unit the work ends with a refusal of its own, given as a value, keeps nothing and gives the
/// refusal back, which is not a failure of the unit.
pub async fn a_refusal_given_as_a_value_undoes_the_unit_and_is_not_a_failure<
    H: WriteUnitHarness,
>() {
    let (harness, notes, recorded) =
        with_one_unit_committed::<H>(Arc::new(IdsInOrder::default())).await;
    let second = example_note("note-2");
    let given = harness
        .unit()
        .run(
            &Actor::Person,
            async |stores: &mut H::Notes, entries: &mut Entries| {
                stores.write(&second).await?;
                entries.record(note_created(&second));
                Ok(Outcome::Undo("an example refusal"))
            },
        )
        .await;
    assert!(
        matches!(given, Ok("an example refusal")),
        "the refusal is given back: {given:?}"
    );
    assert_nothing_kept(&harness, &notes, &recorded).await;
}

/// A unit whose work wrote but recorded no entry keeps nothing and fails: every write goes with
/// its entry.
pub async fn a_work_that_writes_without_recording_keeps_nothing_and_fails<H: WriteUnitHarness>() {
    let (harness, notes, recorded) =
        with_one_unit_committed::<H>(Arc::new(IdsInOrder::default())).await;
    let second = example_note("note-2");
    let given = harness
        .unit()
        .run(
            &Actor::Person,
            async |stores: &mut H::Notes, _: &mut Entries| {
                stores.write(&second).await?;
                Ok(Outcome::Commit("nothing recorded"))
            },
        )
        .await;
    assert!(
        matches!(given, Err(WriteFailure::Unrecorded)),
        "the unit fails: {given:?}"
    );
    assert_nothing_kept(&harness, &notes, &recorded).await;
}

/// A unit whose work wrote an invoice and keeps it outside the journal keeps it without an entry:
/// a write the change journal does not tell by decision, an invoice not recorded (CPT-29.1).
pub async fn an_invoice_kept_outside_the_journal_is_kept_without_an_entry<H: WriteUnitHarness>() {
    let (harness, notes, recorded) =
        with_one_unit_committed::<H>(Arc::new(IdsInOrder::default())).await;
    let given = harness
        .unit()
        .run(
            &Actor::Person,
            async |stores: &mut H::Notes, entries: &mut Entries| {
                stores.write_invoice("invoice-1").await?;
                entries.keep_invoice_outside_the_journal();
                Ok(Outcome::Commit("kept"))
            },
        )
        .await;
    assert!(matches!(given, Ok("kept")), "the value is given: {given:?}");
    assert_eq!(
        harness.invoices().await,
        ["invoice-1"],
        "the invoice is kept"
    );
    assert_eq!(harness.notes().await, notes, "the notes are those before");
    assert_eq!(
        harness.recorded().await,
        recorded,
        "the entries are those before"
    );
}

/// A unit whose work keeps an invoice outside the journal, and wrote a note without recording its
/// entry, keeps nothing and fails: only the invoice is kept outside the journal.
pub async fn a_write_beside_an_invoice_without_its_entry_keeps_nothing_and_fails<
    H: WriteUnitHarness,
>() {
    let (harness, notes, recorded) =
        with_one_unit_committed::<H>(Arc::new(IdsInOrder::default())).await;
    let second = example_note("note-2");
    let given = harness
        .unit()
        .run(
            &Actor::Person,
            async |stores: &mut H::Notes, entries: &mut Entries| {
                stores.write_invoice("invoice-1").await?;
                stores.write(&second).await?;
                entries.keep_invoice_outside_the_journal();
                Ok(Outcome::Commit("nothing recorded"))
            },
        )
        .await;
    assert!(
        matches!(given, Err(WriteFailure::Unrecorded)),
        "the unit fails: {given:?}"
    );
    assert_nothing_kept(&harness, &notes, &recorded).await;
}

/// A unit whose work wrote an invoice without keeping it outside the journal keeps nothing and
/// fails: the invoice is kept outside only when the work says so.
pub async fn an_invoice_written_without_the_mark_keeps_nothing_and_fails<H: WriteUnitHarness>() {
    let (harness, notes, recorded) =
        with_one_unit_committed::<H>(Arc::new(IdsInOrder::default())).await;
    let given = harness
        .unit()
        .run(
            &Actor::Person,
            async |stores: &mut H::Notes, _: &mut Entries| {
                stores.write_invoice("invoice-1").await?;
                Ok(Outcome::Commit("nothing recorded"))
            },
        )
        .await;
    assert!(
        matches!(given, Err(WriteFailure::Unrecorded)),
        "the unit fails: {given:?}"
    );
    assert_nothing_kept(&harness, &notes, &recorded).await;
}

/// A unit whose work keeps an invoice outside the journal and ends with `Outcome::Undo` keeps
/// nothing, the invoice neither.
pub async fn an_invoice_kept_outside_the_journal_is_undone_with_its_unit<H: WriteUnitHarness>() {
    let (harness, notes, recorded) =
        with_one_unit_committed::<H>(Arc::new(IdsInOrder::default())).await;
    let given = harness
        .unit()
        .run(
            &Actor::Person,
            async |stores: &mut H::Notes, entries: &mut Entries| {
                stores.write_invoice("invoice-1").await?;
                entries.keep_invoice_outside_the_journal();
                Ok(Outcome::Undo("an example refusal"))
            },
        )
        .await;
    assert!(
        matches!(given, Ok("an example refusal")),
        "the refusal is given back: {given:?}"
    );
    assert_nothing_kept(&harness, &notes, &recorded).await;
}

/// A unit whose work keeps an invoice outside the journal and records an entry that cannot be
/// made keeps nothing, the invoice neither, and returns the refusal.
pub async fn an_invoice_kept_outside_the_journal_beside_an_entry_refused_keeps_nothing<
    H: WriteUnitHarness,
>() {
    let (harness, notes, recorded) =
        with_one_unit_committed::<H>(Arc::new(IdsInOrder::default())).await;
    let second = example_note("note-2");
    let given = harness
        .unit()
        .run(
            &Actor::Person,
            async |stores: &mut H::Notes, entries: &mut Entries| {
                stores.write_invoice("invoice-1").await?;
                entries.keep_invoice_outside_the_journal();
                stores.write(&second).await?;
                let mut refused = note_created(&second);
                refused.action = ChangeAction::Changed;
                entries.record(refused);
                Ok(Outcome::Commit(()))
            },
        )
        .await;
    assert!(
        matches!(&given, Err(WriteFailure::Refused(refusal))
            if refusal.outcome == EntryOutcome::ValuesAgainstAction),
        "the refusal of the entry is returned: {given:?}"
    );
    assert_nothing_kept(&harness, &notes, &recorded).await;
}

/// A unit whose work keeps an invoice outside the journal and records the entry of another write
/// keeps both, with that entry only.
pub async fn an_invoice_kept_outside_the_journal_beside_a_recorded_write_keeps_both<
    H: WriteUnitHarness,
>() {
    let (harness, _, recorded) =
        with_one_unit_committed::<H>(Arc::new(IdsInOrder::default())).await;
    let second = example_note("note-2");
    let given = harness
        .unit()
        .run(
            &Actor::Person,
            async |stores: &mut H::Notes, entries: &mut Entries| {
                stores.write_invoice("invoice-1").await?;
                entries.keep_invoice_outside_the_journal();
                stores.write(&second).await?;
                entries.record(note_created(&second));
                Ok(Outcome::Commit("kept"))
            },
        )
        .await;
    assert!(matches!(given, Ok("kept")), "the value is given: {given:?}");
    assert_eq!(
        harness.invoices().await,
        ["invoice-1"],
        "the invoice is kept"
    );
    assert_eq!(
        harness.notes().await,
        [example_note("note-1"), second.clone()],
        "the note is kept"
    );
    let changes: Vec<_> = harness
        .recorded()
        .await
        .iter()
        .skip(recorded.len())
        .map(|r| r.entry.object_change())
        .collect();
    assert_eq!(changes, [note_created(&second)], "the note's entry only");
}

/// A unit whose work neither wrote nor recorded anything gives its value: nothing changed.
pub async fn a_work_that_changes_nothing_gives_its_value<H: WriteUnitHarness>() {
    let (harness, notes, recorded) =
        with_one_unit_committed::<H>(Arc::new(IdsInOrder::default())).await;
    let given = harness
        .unit()
        .run(
            &Actor::Person,
            async |stores: &mut H::Notes, _: &mut Entries| {
                let read = stores.all().await?;
                Ok(Outcome::Commit(read.len()))
            },
        )
        .await;
    assert!(matches!(given, Ok(1)), "the value is given: {given:?}");
    assert_nothing_kept(&harness, &notes, &recorded).await;
}

/// A unit reads, inside it, what a unit before it committed, and records from what it read.
pub async fn a_unit_reads_what_a_unit_before_it_committed<H: WriteUnitHarness>() {
    let (harness, _, _) = with_one_unit_committed::<H>(Arc::new(IdsInOrder::default())).await;
    let read = harness
        .unit()
        .run(
            &Actor::Person,
            async |stores: &mut H::Notes, entries: &mut Entries| {
                let read = stores.all().await?;
                let next = example_note(&format!("note-{}", read.len() + 1));
                stores.write(&next).await?;
                entries.record(note_created(&next));
                Ok(Outcome::Commit(read))
            },
        )
        .await;
    assert_eq!(
        read.unwrap_or_else(|e| panic!("the unit: {e}")),
        [example_note("note-1")]
    );
    assert_eq!(
        harness.notes().await,
        [example_note("note-1"), example_note("note-2")]
    );
}

/// The entries of one unit share one time, read once from the clock.
pub async fn the_entries_of_one_unit_share_one_time<H: WriteUnitHarness>() {
    let clock = Arc::new(AdvancingClock::from(time("2026-01-15T09:30:00Z")));
    let harness = H::new(ChangeRecorder::new(
        clock,
        Arc::new(IdsInOrder::default()),
        example_station(),
    ))
    .await;
    let notes = [example_note("note-1"), example_note("note-2")];
    expect_written(
        write_notes(harness.unit(), &Actor::Person, &notes).await,
        "the unit",
    );
    let times: Vec<DateTime<Utc>> = harness
        .recorded()
        .await
        .iter()
        .map(|r| r.entry.happened_at())
        .collect();
    assert_eq!(
        times,
        [time("2026-01-15T09:30:00Z"), time("2026-01-15T09:30:00Z")]
    );
}

/// The changes an example unit records, as the journal keeps them: a creation with values of
/// every kind, a change with its values before and after, a deletion with its values before.
pub fn changes_of_every_kind() -> Vec<ObjectChange> {
    vec![
        ObjectChange {
            object_kind: "example-note".to_string(),
            object_id: "note-2".to_string(),
            action: ChangeAction::Created,
            fields: vec![
                FieldChange::created("text", json!("Note exemple")),
                FieldChange::created("pages", json!(3)),
                FieldChange::created("weight", json!(0.1)),
                FieldChange::created("pinned", json!(false)),
                FieldChange::created("comment", json!(null)),
                FieldChange::created("tags", json!(["exemple", {"level": 2}])),
            ],
        },
        ObjectChange {
            object_kind: "example-note".to_string(),
            object_id: "note-1".to_string(),
            action: ChangeAction::Changed,
            fields: vec![
                FieldChange::changed("text", json!("Note exemple"), json!("Autre note")),
                FieldChange::changed("comment", json!("Commentaire exemple"), json!(null)),
            ],
        },
        ObjectChange {
            object_kind: "example-tag".to_string(),
            object_id: "tag-1".to_string(),
            action: ChangeAction::Deleted,
            fields: vec![FieldChange::deleted("name", json!("Étiquette exemple"))],
        },
    ]
}

/// Every actor, every action and every kind of value is kept as it was recorded, the values
/// before too, and read back the same.
pub async fn every_actor_action_and_value_is_kept_as_recorded<H: WriteUnitHarness>() {
    let (harness, _, before) = with_one_unit_committed::<H>(Arc::new(IdsInOrder::default())).await;
    let system = Actor::System {
        name: "import".to_string(),
    };
    for actor in [system.clone(), assistant()] {
        let given = harness
            .unit()
            .run(&actor, async |_: &mut H::Notes, entries: &mut Entries| {
                for change in changes_of_every_kind() {
                    entries.record(change);
                }
                Ok(Outcome::Commit(()))
            })
            .await;
        expect_written(given, "the unit");
    }
    let recorded = harness.recorded().await;
    let told: Vec<(Actor, ObjectChange)> = recorded[before.len()..]
        .iter()
        .map(|r| (r.entry.actor().clone(), r.entry.object_change()))
        .collect();
    let expected: Vec<(Actor, ObjectChange)> = [system, assistant()]
        .into_iter()
        .flat_map(|actor| {
            changes_of_every_kind()
                .into_iter()
                .map(move |change| (actor.clone(), change))
        })
        .collect();
    assert_eq!(told, expected);
}

/// A unit composed with a source records it on each of its entries, the person still their actor;
/// a unit composed without one records none, as every entry written before sources were kept.
pub async fn a_unit_composed_with_a_source_records_it_on_each_entry<H: WriteUnitHarness>() {
    for source in [Some(Source::Photo), None] {
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time("2026-01-15T09:30:00Z"))),
            Arc::new(IdsInOrder::default()),
            example_station(),
        );
        let harness = H::new(match source {
            Some(source) => recorder.from_source(source),
            None => recorder,
        })
        .await;
        let notes = [example_note("note-1"), example_note("note-2")];
        expect_written(
            write_notes(harness.unit(), &Actor::Person, &notes).await,
            "the unit",
        );

        let told: Vec<(Actor, Option<Source>)> = harness
            .recorded()
            .await
            .iter()
            .map(|r| (r.entry.actor().clone(), r.entry.source()))
            .collect();
        assert_eq!(told, vec![(Actor::Person, source); 2], "from {source:?}");
    }
}

/// CPT-16.6 AC1: the entries of one unit hold one identifier of their write, that of the first,
/// and the entries of the next unit another; a unit that undoes none names none.
pub async fn ac1_the_entries_of_one_unit_hold_one_write_and_the_next_unit_another<
    H: WriteUnitHarness,
>() {
    let harness = H::new(ChangeRecorder::new(
        Arc::new(FixedClock::at(time("2026-01-15T09:30:00Z"))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    ))
    .await;
    let three = [
        example_note("note-1"),
        example_note("note-2"),
        example_note("note-3"),
    ];
    expect_written(
        write_notes(harness.unit(), &Actor::Person, &three).await,
        "the first unit",
    );
    expect_written(
        write_notes(harness.unit(), &Actor::Person, &[example_note("note-4")]).await,
        "the next unit",
    );

    let recorded = harness.recorded().await;
    let writes: Vec<Option<WriteId>> = recorded.iter().map(|r| r.entry.write()).collect();
    let first = Some(WriteId::new(recorded[0].entry.id()));
    let next = Some(WriteId::new(recorded[3].entry.id()));
    assert_eq!(writes, [first, first, first, next]);
    assert_ne!(first, next);
    assert!(recorded.iter().all(|r| r.entry.undoes().is_none()));
}

/// CPT-16.6 AC3: a unit that undoes a write names it on each of its entries, recorded before or
/// after it says so; the write it undoes is left as it was.
pub async fn a_unit_that_undoes_a_write_names_it_on_each_entry<H: WriteUnitHarness>() {
    let (harness, _, before) = with_one_unit_committed::<H>(Arc::new(IdsInOrder::default())).await;
    let undone = before[0]
        .entry
        .write()
        .expect("the write of the unit before");
    let notes = [example_note("note-2"), example_note("note-3")];
    let given = harness
        .unit()
        .run(
            &Actor::Person,
            async |stores: &mut H::Notes, entries: &mut Entries| {
                stores.write(&notes[0]).await?;
                entries.record(note_created(&notes[0]));
                entries.undoing(undone);
                stores.write(&notes[1]).await?;
                entries.record(note_created(&notes[1]));
                Ok(Outcome::Commit(()))
            },
        )
        .await;
    expect_written(given, "the undo");

    let recorded = harness.recorded().await;
    assert_eq!(recorded[0], before[0], "the write undone is as it was");
    let told: Vec<(Option<WriteId>, Option<WriteId>)> = recorded[1..]
        .iter()
        .map(|r| (r.entry.write(), r.entry.undoes()))
        .collect();
    let undo = Some(WriteId::new(recorded[1].entry.id()));
    assert_eq!(told, [(undo, Some(undone)), (undo, Some(undone))]);
}

/// CPT-16.16: a unit whose work names a lead, the change the write is about, is named by the lead
/// on each of its entries, recorded before or after it, in the order recorded; the last lead named
/// is the lead.
pub async fn a_unit_is_named_by_the_lead_its_work_names<H: WriteUnitHarness>() {
    let harness = H::new(ChangeRecorder::new(
        Arc::new(FixedClock::at(time("2026-01-15T09:30:00Z"))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    ))
    .await;
    let notes = [
        example_note("note-1"),
        example_note("note-2"),
        example_note("note-3"),
    ];
    let given = harness
        .unit()
        .run(
            &Actor::Person,
            async |stores: &mut H::Notes, entries: &mut Entries| {
                stores.write(&notes[0]).await?;
                entries.record(note_created(&notes[0]));
                stores.write(&notes[1]).await?;
                entries.record_lead(note_created(&notes[1]));
                stores.write(&notes[2]).await?;
                entries.record(note_created(&notes[2]));
                Ok(Outcome::Commit(()))
            },
        )
        .await;
    expect_written(given, "the unit");

    let recorded = harness.recorded().await;
    let objects: Vec<&str> = recorded.iter().map(|r| r.entry.object_id()).collect();
    let writes: Vec<Option<WriteId>> = recorded.iter().map(|r| r.entry.write()).collect();
    let lead = Some(WriteId::new(recorded[1].entry.id()));
    assert_eq!(objects, ["note-1", "note-2", "note-3"]);
    assert_eq!(writes, [lead, lead, lead]);
}
