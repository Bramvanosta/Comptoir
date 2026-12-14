-- The requests to validate (CPT-16.2, CPT-16.10): a write an assistant asks, which waits until a
-- person accepts or refuses it. One row per request, never removed by the application: the
-- assistant that asked it with the name it declared, its station, the time it was asked, the write
-- that journaled its asking (`asked_in`) and the recording number of the last entry the journal
-- held when it was checked (`asked_after`, 0 for an empty journal). The identifiers of the request,
-- the station and the writes are UUIDs written in lower case with hyphens, checked by their shape as
-- in the table `article`; the times are those of the clock of the station, in UTC, written in RFC
-- 3339 with nine digits of a second, as the journal writes its times, so that the texts sort as the
-- times.
--
-- What it asks is `asks`, a word of a closed list, and `asked`, a JSON object of what the domain
-- reads back for it: `objectKind` and `objectId` for a deletion; `supplierId`, `day` and `prices`,
-- each `offerId` with the two whole numbers of its amount, for the prices of a supplier; `recipe`,
-- the value its tool sent, for a recipe written whole; `mergedArticleId`, `keptArticleId` and
-- `preferredOfferId`, null when none was chosen, for a merge. What it is about is three JSON lists:
-- `objects`, each `{"kind", "id"}`, and `named` and `referenced`, identifiers alone. That their
-- members have the shape the domain reads is held by the application, which reads a row past it as
-- a corrupted one.
--
-- The requests waiting are read the latest asked first, then, for one time, the one kept last
-- first: `position` is a whole number above zero that belongs to one request, the next one after
-- every position kept given to a request kept. The rowid of SQLite is not that order, since
-- `VACUUM` may renumber the rowids of a table without an `INTEGER PRIMARY KEY`.
--
-- Its state is waiting, accepted at a time with the write its operation made (`decided_in`), or
-- refused at a time. A request is decided once: the triggers refuse that a request accepted or
-- refused is changed, so it never waits again, that what a waiting request asks is changed, and
-- that a request is replaced (`INSERT OR REPLACE`, which SQLite runs as a deletion the update's
-- trigger never sees). A deletion is left to the import, which replaces every row of the data.
CREATE TABLE request (
  id TEXT PRIMARY KEY NOT NULL,
  position INTEGER NOT NULL CONSTRAINT request_position_unique UNIQUE,
  asked_by TEXT NOT NULL,
  station_id TEXT NOT NULL,
  asked_at TEXT NOT NULL,
  asked_in TEXT NOT NULL,
  asked_after INTEGER NOT NULL,
  asks TEXT NOT NULL,
  asked TEXT NOT NULL,
  objects TEXT NOT NULL,
  named TEXT NOT NULL,
  referenced TEXT NOT NULL,
  state TEXT NOT NULL,
  decided_at TEXT,
  decided_in TEXT,
  CONSTRAINT request_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT request_station_id_a_uuid CHECK (
    length(station_id) = 36
    AND substr(station_id, 9, 1) = '-'
    AND substr(station_id, 14, 1) = '-'
    AND substr(station_id, 19, 1) = '-'
    AND substr(station_id, 24, 1) = '-'
    AND replace(station_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT request_asked_in_a_uuid CHECK (
    length(asked_in) = 36
    AND substr(asked_in, 9, 1) = '-'
    AND substr(asked_in, 14, 1) = '-'
    AND substr(asked_in, 19, 1) = '-'
    AND substr(asked_in, 24, 1) = '-'
    AND replace(asked_in, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT request_decided_in_a_uuid CHECK (
    decided_in IS NULL OR (
      length(decided_in) = 36
      AND substr(decided_in, 9, 1) = '-'
      AND substr(decided_in, 14, 1) = '-'
      AND substr(decided_in, 19, 1) = '-'
      AND substr(decided_in, 24, 1) = '-'
      AND replace(decided_in, '-', '') NOT GLOB '*[^0-9a-f]*'
    )
  ),
  CONSTRAINT request_position_above_zero CHECK (position > 0),
  CONSTRAINT request_asked_by_not_empty CHECK (asked_by <> ''),
  CONSTRAINT request_asked_after_not_below_zero CHECK (asked_after >= 0),
  CONSTRAINT request_asks_known CHECK (
    asks IN ('deletion', 'supplier-prices', 'whole-recipe', 'merge')
  ),
  CONSTRAINT request_asked_an_object CHECK (json_valid(asked) AND json_type(asked) = 'object'),
  CONSTRAINT request_about_lists CHECK (
    json_valid(objects) AND json_type(objects) = 'array'
    AND json_valid(named) AND json_type(named) = 'array'
    AND json_valid(referenced) AND json_type(referenced) = 'array'
  ),
  CONSTRAINT request_state_whole CHECK (
    (state = 'waiting' AND decided_at IS NULL AND decided_in IS NULL)
    OR (state = 'accepted' AND decided_at IS NOT NULL AND decided_in IS NOT NULL)
    OR (state = 'refused' AND decided_at IS NOT NULL AND decided_in IS NULL)
  )
) STRICT;

CREATE TRIGGER request_decided_never_changed
BEFORE UPDATE ON request
WHEN OLD.state <> 'waiting'
BEGIN
  SELECT RAISE(ABORT, 'A request accepted or refused is never changed.');
END;

CREATE TRIGGER request_asked_never_changed
BEFORE UPDATE OF id, position, asked_by, station_id, asked_at, asked_in, asked_after, asks, asked,
  objects, named, referenced ON request
BEGIN
  SELECT RAISE(ABORT, 'What a request asks is never changed.');
END;

CREATE TRIGGER request_never_replaced
BEFORE INSERT ON request
WHEN EXISTS (SELECT 1 FROM request WHERE id = NEW.id OR position = NEW.position)
BEGIN
  SELECT RAISE(ABORT, 'A request is never replaced.');
END;

-- The waiting requests, the latest asked first, then the one kept last first.
CREATE INDEX request_waiting ON request (asked_at DESC, position DESC) WHERE state = 'waiting';

-- What the acceptance of a request reads of the journal: the entries recorded after its check of
-- an object of an identifier, whatever its kind, and those of a kind recorded after it, among which
-- those that name one of its objects as their owner by a field. Each is a seek on the entries since
-- the check, never a scan of the journal.
CREATE INDEX change_entry_by_object_id ON change_entry (object_id, recording_number);

CREATE INDEX change_entry_by_kind ON change_entry (object_kind, recording_number);
