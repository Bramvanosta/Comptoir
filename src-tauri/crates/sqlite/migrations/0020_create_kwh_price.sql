-- The price of the kWh of the venue in Profitability (CPT-11.2, CPT-11.8), excluding tax, a history
-- of dated values as the settings of the work are (migration 0018): a value holds from its date
-- on, until the next; the old ones are kept. The price of a day is the latest dated that day or
-- before, which the application reads with the day given, never the date of the database. The
-- identifiers are UUIDs written in lower case with hyphens, checked by their shape as in the table
-- `article`.
--
-- The date is a calendar day written `YYYY-MM-DD`, checked as in the table `target_hourly_rate`.
-- The price has one value per day: the unique constraint refuses a second. The amount is above
-- zero, exact with as many decimals as a bill gives, kept as the table `article` keeps a ratio,
-- its numerator digits alone with one of them not zero.
CREATE TABLE kwh_price (
  id TEXT PRIMARY KEY NOT NULL,
  date TEXT NOT NULL CONSTRAINT kwh_price_one_per_date UNIQUE,
  amount_numerator TEXT NOT NULL,
  amount_denominator TEXT NOT NULL,
  CONSTRAINT kwh_price_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT kwh_price_date_a_calendar_day CHECK (date(date) IS date),
  CONSTRAINT kwh_price_amount_denominator_above_zero CHECK (
    length(amount_denominator) BETWEEN 1 AND 40
    AND amount_denominator NOT GLOB '*[^0-9]*'
    AND amount_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT kwh_price_amount_above_zero CHECK (
    length(amount_numerator) BETWEEN 1 AND 40
    AND amount_numerator NOT GLOB '*[^0-9]*'
    AND amount_numerator GLOB '*[1-9]*'
  )
) STRICT;
