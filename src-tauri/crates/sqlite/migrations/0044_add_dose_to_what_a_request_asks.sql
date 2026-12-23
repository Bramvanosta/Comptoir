-- The change of the unit an article is dosed in, asked by an assistant as a request to validate
-- (CPT-6, decided by Bram on 2026-12-23): `asks` takes the word `dose`, whose `asked` holds
-- `articleId` and `dose`, the unit, the weights and the values as the tool sent them. SQLite changes
-- no check of a table in place, so the requests are made again, every row as it was: the table
-- under its old name is set aside, the requests created with the same columns in the same order and
-- the same checks, but the list of what a request asks, their rows copied, the table set aside
-- dropped with its index and triggers, then the index and the triggers of migration 0032 created
-- again as they were. Nothing refers to the requests by a foreign key. sqlx runs a migration in one
-- transaction: a row the new table refused would leave the requests as they were.
ALTER TABLE request RENAME TO request_before_0044;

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
    asks IN ('deletion', 'supplier-prices', 'whole-recipe', 'merge', 'dose')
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

INSERT INTO request (id, position, asked_by, station_id, asked_at, asked_in, asked_after, asks, asked, objects,
  named, referenced, state, decided_at, decided_in)
SELECT id, position, asked_by, station_id, asked_at, asked_in, asked_after, asks, asked, objects,
  named, referenced, state, decided_at, decided_in
FROM request_before_0044
ORDER BY position;

DROP TRIGGER request_decided_never_changed;

DROP TRIGGER request_asked_never_changed;

DROP TRIGGER request_never_removed;

DROP TRIGGER request_never_replaced;

DROP TABLE request_before_0044;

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

CREATE TRIGGER request_never_removed
BEFORE DELETE ON request
BEGIN
  SELECT RAISE(ABORT, 'A request is never removed.');
END;

CREATE TRIGGER request_never_replaced
BEFORE INSERT ON request
WHEN EXISTS (SELECT 1 FROM request WHERE id = NEW.id OR position = NEW.position)
BEGIN
  SELECT RAISE(ABORT, 'A request is never replaced.');
END;

-- The waiting requests, the latest asked first, then the one kept last first.
CREATE INDEX request_waiting ON request (asked_at DESC, position DESC) WHERE state = 'waiting';
