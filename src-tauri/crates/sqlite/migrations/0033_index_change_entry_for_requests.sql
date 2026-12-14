-- What the acceptance of a request reads of the journal: the entries recorded after its check of
-- an object of an identifier, whatever its kind, and those of a kind recorded after it, among which
-- those that name one of its objects as their owner by a field. Each is a seek on the entries since
-- the check, never a scan of the journal (CPT-16.10).
CREATE INDEX change_entry_by_object_id ON change_entry (object_id, recording_number);

CREATE INDEX change_entry_by_kind ON change_entry (object_kind, recording_number);
