-- The undos of a write (CPT-16.9): the journal marks each change of a page with the write that
-- undid it, read by the write each undo undoes, and by the undos of those undos in turn. Only the
-- entries of an undo name a write they undo, so the index holds those alone.
CREATE INDEX change_entry_by_undone_write ON change_entry (undoes_write_id)
  WHERE undoes_write_id IS NOT NULL;
