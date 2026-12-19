-- The source `invoice` of an entry (CPT-29.12): a write that started from an invoice, its recording
-- and every entry it records (CPT-29.4). SQLite changes no check of a table in place, so the
-- journal is made again, every entry as it was: the table under its old name is set aside, the
-- journal created with the same columns in the same order and the same checks, but the list of the
-- sources, its entries copied with their recording numbers and the number SQLite gives the next
-- entry, the table set aside dropped with its indexes and triggers, then the indexes of migrations
-- 0009, 0030, 0031 and 0033 and the triggers of migration 0001 created again as they were. Nothing
-- refers to the journal by a foreign key. sqlx runs a migration in one transaction: an entry the new
-- table refused would leave the journal as it was.
ALTER TABLE change_entry RENAME TO change_entry_before_0035;

CREATE TABLE change_entry (
  recording_number INTEGER PRIMARY KEY AUTOINCREMENT,
  id TEXT NOT NULL UNIQUE,
  happened_at TEXT NOT NULL,
  station_id TEXT NOT NULL,
  actor_kind TEXT NOT NULL,
  actor_name TEXT,
  object_kind TEXT NOT NULL,
  object_id TEXT NOT NULL,
  action TEXT NOT NULL,
  fields TEXT NOT NULL,
  source TEXT,
  write_id TEXT,
  undoes_write_id TEXT,
  CONSTRAINT change_entry_action_known CHECK (action IN ('created', 'changed', 'deleted')),
  CONSTRAINT change_entry_actor_whole CHECK (
    (actor_kind = 'person' AND actor_name IS NULL)
    OR (actor_kind IN ('assistant', 'system') AND actor_name IS NOT NULL)
  ),
  CONSTRAINT change_entry_fields_a_list CHECK (json_valid(fields) AND json_type(fields) = 'array'),
  CONSTRAINT change_entry_source_known CHECK (source IS NULL OR source IN ('photo', 'invoice')),
  CONSTRAINT change_entry_undoes_another_write CHECK (
    undoes_write_id IS NULL OR (write_id IS NOT NULL AND undoes_write_id <> write_id)
  )
) STRICT;

INSERT INTO change_entry (recording_number, id, happened_at, station_id, actor_kind, actor_name,
  object_kind, object_id, action, fields, source, write_id, undoes_write_id)
SELECT recording_number, id, happened_at, station_id, actor_kind, actor_name, object_kind,
  object_id, action, fields, source, write_id, undoes_write_id
FROM change_entry_before_0035
ORDER BY recording_number;

-- The next entry is numbered after every number given before, as it was.
UPDATE sqlite_sequence
SET seq = (SELECT seq FROM sqlite_sequence WHERE name = 'change_entry_before_0035')
WHERE name = 'change_entry'
  AND EXISTS (SELECT 1 FROM sqlite_sequence WHERE name = 'change_entry_before_0035');

DROP TRIGGER change_entry_never_changed;

DROP TRIGGER change_entry_never_removed;

DROP TRIGGER change_entry_never_replaced;

DROP TABLE change_entry_before_0035;

CREATE INDEX change_entry_by_object ON change_entry (object_kind, object_id, recording_number DESC);

CREATE INDEX change_entry_by_write ON change_entry (write_id, recording_number)
  WHERE write_id IS NOT NULL;

CREATE INDEX change_entry_by_undone_write ON change_entry (undoes_write_id)
  WHERE undoes_write_id IS NOT NULL;

CREATE INDEX change_entry_by_object_id ON change_entry (object_id, recording_number);

CREATE INDEX change_entry_by_kind ON change_entry (object_kind, recording_number);

CREATE TRIGGER change_entry_never_changed
BEFORE UPDATE ON change_entry
BEGIN
  SELECT RAISE(ABORT, 'An entry of the change journal is never changed or removed.');
END;

CREATE TRIGGER change_entry_never_removed
BEFORE DELETE ON change_entry
BEGIN
  SELECT RAISE(ABORT, 'An entry of the change journal is never changed or removed.');
END;

CREATE TRIGGER change_entry_never_replaced
BEFORE INSERT ON change_entry
WHEN EXISTS (
  SELECT 1 FROM change_entry
  WHERE id = NEW.id OR recording_number = NEW.recording_number
)
BEGIN
  SELECT RAISE(ABORT, 'An entry of the change journal is never changed or removed.');
END;
