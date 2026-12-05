-- The settings of the work of the venue in Profitability (CPT-12.2, CPT-12.7), each a history of
-- dated values: the target hourly rate, what an hour of the work is valued at, and the production
-- hours, the hours of work planned per week with the weeks worked per year. A value holds from its
-- date on, until the next; the old ones are kept. The value of a day is the latest dated that day
-- or before, which the application reads with the day given, never the date of the database. The
-- identifiers are UUIDs written in lower case with hyphens, checked by their shape as in the table
-- `article`.
--
-- The date is a calendar day written `YYYY-MM-DD`, checked as in the table `fixed_charge_amount`.
-- A setting has one value per day: the unique constraint refuses a second. The rate is an amount
-- above zero and the hours per week a number above zero, each kept as the table `article` keeps a
-- ratio, its numerator digits alone with one of them not zero; that the hours are 168 at most, the
-- hours a week has, is held by the application, which reads a row above it as a corrupted one. The
-- weeks worked per year are a whole number from 1 to 52.
CREATE TABLE target_hourly_rate (
  id TEXT PRIMARY KEY NOT NULL,
  date TEXT NOT NULL CONSTRAINT target_hourly_rate_one_per_date UNIQUE,
  amount_numerator TEXT NOT NULL,
  amount_denominator TEXT NOT NULL,
  CONSTRAINT target_hourly_rate_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT target_hourly_rate_date_a_calendar_day CHECK (date(date) IS date),
  CONSTRAINT target_hourly_rate_amount_denominator_above_zero CHECK (
    length(amount_denominator) BETWEEN 1 AND 40
    AND amount_denominator NOT GLOB '*[^0-9]*'
    AND amount_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT target_hourly_rate_amount_above_zero CHECK (
    length(amount_numerator) BETWEEN 1 AND 40
    AND amount_numerator NOT GLOB '*[^0-9]*'
    AND amount_numerator GLOB '*[1-9]*'
  )
) STRICT;

CREATE TABLE production_hours (
  id TEXT PRIMARY KEY NOT NULL,
  date TEXT NOT NULL CONSTRAINT production_hours_one_per_date UNIQUE,
  hours_per_week_numerator TEXT NOT NULL,
  hours_per_week_denominator TEXT NOT NULL,
  weeks_per_year INTEGER NOT NULL,
  CONSTRAINT production_hours_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT production_hours_date_a_calendar_day CHECK (date(date) IS date),
  CONSTRAINT production_hours_hours_per_week_denominator_above_zero CHECK (
    length(hours_per_week_denominator) BETWEEN 1 AND 40
    AND hours_per_week_denominator NOT GLOB '*[^0-9]*'
    AND hours_per_week_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT production_hours_hours_per_week_above_zero CHECK (
    length(hours_per_week_numerator) BETWEEN 1 AND 40
    AND hours_per_week_numerator NOT GLOB '*[^0-9]*'
    AND hours_per_week_numerator GLOB '*[1-9]*'
  ),
  CONSTRAINT production_hours_weeks_per_year_from_1_to_52 CHECK (weeks_per_year BETWEEN 1 AND 52)
) STRICT;
