-- The channels of Profitability (CPT-13.1, CPT-13.7): a way of selling, such as the tea room, the
-- orders or a market, with its settings. No channel is deleted in M2 (Q-1105). The identifiers are
-- UUIDs written in lower case with hyphens, checked by their shape as in the table `article`.
--
-- A channel has a name, which belongs to one channel whatever its accents and the case of its
-- letters: `folded_name` is the name as the application folds it for a search (without its
-- accents, in lower case, its ligatures as two letters), never `lower()` of SQLite, and the table
-- refuses a second one itself, as the table `appliance` does. That a name is one line of 120
-- characters at most is held by the application, which reads a row past it as a corrupted one.
--
-- The channels are read in the order they were created, never by their names nor by their
-- identifiers: `position` is a whole number above zero that belongs to one channel, the next one
-- after every position kept given to a channel created. A channel changed keeps its position.
-- The rowid of SQLite is not that order, since `VACUUM` may renumber the rowids of a table
-- without an `INTEGER PRIMARY KEY`.
--
-- Its three settings are each none until they are typed, both columns of a ratio null together,
-- kept as the table `article` keeps a ratio: the default VAT rate and the target margin rate in
-- percent, 0 or more and below 100, compared on their digits as the loss of a component is
-- (`recipe_component`), and the flat amount per piece in euros excluding tax, zero or more.
CREATE TABLE channel (
  id TEXT PRIMARY KEY NOT NULL,
  position INTEGER NOT NULL CONSTRAINT channel_position_unique UNIQUE,
  name TEXT NOT NULL,
  folded_name TEXT NOT NULL CONSTRAINT channel_folded_name_unique UNIQUE,
  default_vat_rate_numerator TEXT,
  default_vat_rate_denominator TEXT,
  flat_amount_per_piece_numerator TEXT,
  flat_amount_per_piece_denominator TEXT,
  target_margin_rate_numerator TEXT,
  target_margin_rate_denominator TEXT,
  CONSTRAINT channel_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT channel_name_not_empty CHECK (name <> '' AND folded_name <> ''),
  CONSTRAINT channel_position_above_zero CHECK (position > 0),
  CONSTRAINT channel_default_vat_rate_whole CHECK ((default_vat_rate_numerator IS NULL) = (default_vat_rate_denominator IS NULL)),
  CONSTRAINT channel_default_vat_rate_denominator_above_zero CHECK (
    length(default_vat_rate_denominator) BETWEEN 1 AND 40
    AND default_vat_rate_denominator NOT GLOB '*[^0-9]*'
    AND default_vat_rate_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT channel_default_vat_rate_in_bounds CHECK (
    length(default_vat_rate_numerator) BETWEEN 1 AND 40
    AND default_vat_rate_numerator NOT GLOB '*[^0-9]*'
    AND (
      length(ltrim(default_vat_rate_numerator, '0')) < length(ltrim(default_vat_rate_denominator, '0') || '00')
      OR (
        length(ltrim(default_vat_rate_numerator, '0')) = length(ltrim(default_vat_rate_denominator, '0') || '00')
        AND ltrim(default_vat_rate_numerator, '0') < ltrim(default_vat_rate_denominator, '0') || '00'
      )
    )
  ),
  CONSTRAINT channel_flat_amount_per_piece_whole CHECK ((flat_amount_per_piece_numerator IS NULL) = (flat_amount_per_piece_denominator IS NULL)),
  CONSTRAINT channel_flat_amount_per_piece_denominator_above_zero CHECK (
    length(flat_amount_per_piece_denominator) BETWEEN 1 AND 40
    AND flat_amount_per_piece_denominator NOT GLOB '*[^0-9]*'
    AND flat_amount_per_piece_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT channel_flat_amount_per_piece_not_below_zero CHECK (
    length(flat_amount_per_piece_numerator) BETWEEN 1 AND 40
    AND flat_amount_per_piece_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT channel_target_margin_rate_whole CHECK ((target_margin_rate_numerator IS NULL) = (target_margin_rate_denominator IS NULL)),
  CONSTRAINT channel_target_margin_rate_denominator_above_zero CHECK (
    length(target_margin_rate_denominator) BETWEEN 1 AND 40
    AND target_margin_rate_denominator NOT GLOB '*[^0-9]*'
    AND target_margin_rate_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT channel_target_margin_rate_in_bounds CHECK (
    length(target_margin_rate_numerator) BETWEEN 1 AND 40
    AND target_margin_rate_numerator NOT GLOB '*[^0-9]*'
    AND (
      length(ltrim(target_margin_rate_numerator, '0')) < length(ltrim(target_margin_rate_denominator, '0') || '00')
      OR (
        length(ltrim(target_margin_rate_numerator, '0')) = length(ltrim(target_margin_rate_denominator, '0') || '00')
        AND ltrim(target_margin_rate_numerator, '0') < ltrim(target_margin_rate_denominator, '0') || '00'
      )
    )
  )
) STRICT;
