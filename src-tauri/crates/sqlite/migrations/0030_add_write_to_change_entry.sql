-- The write of an entry and the write it undoes (CPT-16.6). `write_id` is the identifier of the
-- write the entry belongs to, the same on every entry one write unit recorded: the identifier of
-- its first entry. `undoes_write_id` is the identifier of the write an undo undoes, on each entry
-- of the undo, null for every other write. Both are UUIDs in lower case with hyphens, and both are
-- null on every entry written before this column: the write of such an entry is read as the
-- entries of its time, its station and its actor whose recording numbers follow each other, and a
-- restore made by the banner then reads as creations, never as an undo. Only an entry of a write
-- can undo one, never its own write. The triggers of migration 0001 still refuse that an entry,
-- these columns included, is changed or removed.
ALTER TABLE change_entry ADD COLUMN write_id TEXT;

ALTER TABLE change_entry ADD COLUMN undoes_write_id TEXT
  CONSTRAINT change_entry_undoes_another_write CHECK (
    undoes_write_id IS NULL OR (write_id IS NOT NULL AND undoes_write_id <> write_id)
  );

-- The entries of one write, in the order of their recording: what the undo of a write reads.
CREATE INDEX change_entry_by_write ON change_entry (write_id, recording_number)
  WHERE write_id IS NOT NULL;
