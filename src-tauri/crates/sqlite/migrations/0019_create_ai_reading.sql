-- The readings by AI (docs/decisions.md, the cost of the readings by Anthropic, 2026-12-05): one
-- row for each message the provider answered, also one whose answer was a failure, since it bills
-- it; a reading that never reached the provider costs nothing and has none. A reading is kept
-- with its moment, the model that read, the tokens it took in and gave out, and its cost at that
-- model's price at the moment of the reading, in millionths of a dollar, a whole number, as the
-- provider bills in dollars: prices change, and the cost is never computed again. No entry of the
-- change journal goes with it: no person edits a reading. The identifier is a UUID written in lower
-- case with hyphens; `read_at` the time of the clock of the station, in UTC, written in RFC 3339
-- with nine digits of a second, as the journal writes its times, so that the texts sort as the
-- times.
CREATE TABLE ai_reading (
  id TEXT PRIMARY KEY NOT NULL,
  read_at TEXT NOT NULL,
  model TEXT NOT NULL,
  input_tokens INTEGER NOT NULL,
  output_tokens INTEGER NOT NULL,
  cost_in_millionths_of_a_dollar INTEGER NOT NULL,
  CONSTRAINT ai_reading_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT ai_reading_model_not_empty CHECK (model <> ''),
  CONSTRAINT ai_reading_tokens_not_below_zero CHECK (input_tokens >= 0 AND output_tokens >= 0),
  CONSTRAINT ai_reading_cost_not_below_zero CHECK (cost_in_millionths_of_a_dollar >= 0)
) STRICT;

-- What the readings of the last weeks are read by, for the month at the station.
CREATE INDEX ai_reading_read_at ON ai_reading (read_at);
