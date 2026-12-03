-- The change journal: one entry per change of one object, with who made it (the person at the
-- station, an assistant with the name it declared, or the system with the name of the command or
-- the task that acted), on which station, when, and the fields changed. Names are copied here as
-- text, and no column refers to another table: an entry says the same thing whatever becomes of
-- what it names, and the entries of another station can be kept beside these. `fields` is a JSON
-- list of {"name", "before"?, "after"?}. The identifiers are UUIDs written in lower case with
-- hyphens; `happened_at` is the time of the clock of the station, in UTC, written in RFC 3339 with
-- nine digits of a second, so that the texts sort as the times. `recording_number` is numbered by
-- SQLite when the entry is inserted, above every number given before: the time and the
-- identifier do not say which of two entries was recorded first.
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
  CONSTRAINT change_entry_action_known CHECK (action IN ('created', 'changed', 'deleted')),
  CONSTRAINT change_entry_actor_whole CHECK (
    (actor_kind = 'person' AND actor_name IS NULL)
    OR (actor_kind IN ('assistant', 'system') AND actor_name IS NOT NULL)
  ),
  CONSTRAINT change_entry_fields_a_list CHECK (json_valid(fields) AND json_type(fields) = 'array')
) STRICT;

-- The product only adds entries, and the table itself refuses that one is changed or removed, so
-- that neither a bug nor a careless hand rewrites what happened. A deletion of every row is one of
-- each row: SQLite empties a table at once, without a row's trigger, only when it has no trigger.
-- An insertion that would replace an entry (`INSERT OR REPLACE`) is refused too, since SQLite
-- removes the replaced row without firing the trigger of a deletion. Whoever holds the file can
-- still drop these triggers: the journal is not a proof against the owner of the database.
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
