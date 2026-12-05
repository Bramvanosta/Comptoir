-- The fixed charges of Profitability (CPT-12.1, CPT-12.7): a cost of the venue that does not
-- depend on what is made, such as the rent or the insurance, with its dated amounts in the table
-- `fixed_charge_amount`. The identifiers are UUIDs written in lower case with hyphens, checked by
-- their shape as in the table `article`.
--
-- A charge has a name, which belongs to one charge whatever its accents and the case of its
-- letters: `folded_name` is the name as the application folds it for a search (without its
-- accents, in lower case, its ligatures as two letters), never `lower()` of SQLite, and the table
-- refuses a second one itself.
--
-- An amount is that of a charge from a day on, excluding tax, zero or more, for a month or for a
-- year. Its date is a calendar day written `YYYY-MM-DD`, checked as in the table `purchase_price`,
-- without the bound of 2000: an amount has none but the calendar's. The amount is kept as the
-- table `article` keeps a ratio, a numerator and a denominator of base-ten digits. A charge has one
-- amount per day: the unique constraint refuses a second, and its index is also what the amounts
-- of a charge and the foreign key are read by. An amount keeps its charge: the foreign key has no
-- cascade, so the application removes the amounts of a charge, each with its entry in the change
-- journal, before the charge. That a charge keeps one amount at least is held by the application,
-- which reads a charge without an amount as a corrupted one.
CREATE TABLE fixed_charge (
  id TEXT PRIMARY KEY NOT NULL,
  name TEXT NOT NULL,
  folded_name TEXT NOT NULL CONSTRAINT fixed_charge_folded_name_unique UNIQUE,
  CONSTRAINT fixed_charge_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT fixed_charge_name_not_empty CHECK (name <> '' AND folded_name <> '')
) STRICT;

CREATE TABLE fixed_charge_amount (
  id TEXT PRIMARY KEY NOT NULL,
  charge_id TEXT NOT NULL CONSTRAINT fixed_charge_amount_charge_known REFERENCES fixed_charge (id),
  date TEXT NOT NULL,
  amount_numerator TEXT NOT NULL,
  amount_denominator TEXT NOT NULL,
  period TEXT NOT NULL,
  CONSTRAINT fixed_charge_amount_one_per_charge_and_date UNIQUE (charge_id, date),
  CONSTRAINT fixed_charge_amount_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT fixed_charge_amount_charge_id_a_uuid CHECK (
    length(charge_id) = 36
    AND substr(charge_id, 9, 1) = '-'
    AND substr(charge_id, 14, 1) = '-'
    AND substr(charge_id, 19, 1) = '-'
    AND substr(charge_id, 24, 1) = '-'
    AND replace(charge_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT fixed_charge_amount_date_a_calendar_day CHECK (date(date) IS date),
  CONSTRAINT fixed_charge_amount_amount_denominator_above_zero CHECK (
    length(amount_denominator) BETWEEN 1 AND 40
    AND amount_denominator NOT GLOB '*[^0-9]*'
    AND amount_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT fixed_charge_amount_amount_not_below_zero CHECK (
    length(amount_numerator) BETWEEN 1 AND 40
    AND amount_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT fixed_charge_amount_period_known CHECK (period IN ('month', 'year'))
) STRICT;
