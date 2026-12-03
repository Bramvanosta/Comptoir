-- The entries of one object, the latest first: what the name of an object at the time of an entry
-- is read from, a few lookups per page of the journal, each the latest entry of an object recorded
-- up to a number. The page itself is read on `recording_number`, the rowid of the table.
CREATE INDEX change_entry_by_object ON change_entry (object_kind, object_id, recording_number DESC);
