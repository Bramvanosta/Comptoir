//! The contract of the write unit, run on the write unit in memory (AC1 and AC2, and the unit's
//! other cases).

use comptoir_journal::testing::contract::{
    self, ExampleNote, ExampleNotes, InMemoryNotes, WriteUnitHarness,
};
use comptoir_journal::testing::{InMemoryFailure, InMemoryWriteUnit, at_once};
use comptoir_journal::{ChangeRecorder, RecordedEntry};

struct InMemory(InMemoryWriteUnit<InMemoryNotes>);

impl WriteUnitHarness for InMemory {
    type Error = InMemoryFailure;
    type Notes = InMemoryNotes;
    type Unit = InMemoryWriteUnit<InMemoryNotes>;

    async fn new(recorder: ChangeRecorder) -> Self {
        Self(
            InMemoryWriteUnit::new(InMemoryNotes::default(), recorder)
                .keeping_invoices_outside_the_journal(InMemoryNotes::without_invoices),
        )
    }

    fn unit(&self) -> &Self::Unit {
        &self.0
    }

    async fn notes(&self) -> Vec<ExampleNote> {
        self.0
            .stores()
            .all()
            .await
            .unwrap_or_else(|e| panic!("the notes: {e}"))
    }

    async fn invoices(&self) -> Vec<String> {
        self.0.stores().invoices
    }

    async fn recorded(&self) -> Vec<RecordedEntry> {
        self.0.recorded()
    }
}

macro_rules! contract_cases {
    ($($case:ident),* $(,)?) => {
        $(
            #[test]
            fn $case() {
                at_once(contract::$case::<InMemory>());
            }
        )*
    };
}

contract_cases!(
    ac1_the_change_and_its_entries_are_committed_together,
    ac2_a_change_that_fails_keeps_neither_the_change_nor_any_entry,
    ac2_an_entry_that_fails_keeps_neither_the_change_nor_any_entry,
    ac2_an_entry_refused_keeps_neither_the_change_nor_any_entry,
    a_refusal_given_as_a_value_undoes_the_unit_and_is_not_a_failure,
    a_work_that_writes_without_recording_keeps_nothing_and_fails,
    an_invoice_kept_outside_the_journal_is_kept_without_an_entry,
    a_write_beside_an_invoice_without_its_entry_keeps_nothing_and_fails,
    an_invoice_written_without_the_mark_keeps_nothing_and_fails,
    an_invoice_kept_outside_the_journal_is_undone_with_its_unit,
    an_invoice_kept_outside_the_journal_beside_an_entry_refused_keeps_nothing,
    an_invoice_kept_outside_the_journal_beside_a_recorded_write_keeps_both,
    a_work_that_changes_nothing_gives_its_value,
    a_unit_reads_what_a_unit_before_it_committed,
    the_entries_of_one_unit_share_one_time,
    every_actor_action_and_value_is_kept_as_recorded,
    a_unit_composed_with_a_source_records_it_on_each_entry,
    ac1_the_entries_of_one_unit_hold_one_write_and_the_next_unit_another,
    a_unit_that_undoes_a_write_names_it_on_each_entry,
    a_unit_is_named_by_the_lead_its_work_names,
);
