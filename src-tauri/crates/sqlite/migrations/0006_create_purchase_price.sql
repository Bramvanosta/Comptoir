-- The purchase prices of Purchasing: the dated prices of an offer, each the amount of its pack,
-- excluding tax, from a day on. The old ones are kept; the current price of an offer is the one
-- with the latest date up to today at the venue, which the application gives to its query, never
-- the date of the database. The identifiers are UUIDs written in lower case with hyphens, checked
-- by their shape as in the table `article`. A price keeps its offer: the foreign key has no
-- cascade, so the application removes the prices of an offer, each with its entry in the change
-- journal, before the offer.
--
-- The date is a calendar day, with no time and no time zone, written `YYYY-MM-DD`, the one form
-- the application writes: a day the calendar has, which SQLite's `date()` gives back as it was
-- written (it writes `YYYY-MM-DD` and nothing else, and has no day for 2026-02-30), 2000-01-01 or
-- later. Written so, two days compare as texts as they do as days. The
-- amount is a number of euros, zero or more, kept as the table `article` keeps a ratio: a
-- numerator and a denominator of base-ten digits.
--
-- An offer has one price per day: the unique constraint refuses a second. Its index is also what
-- the prices of an offer are read by, the latest first.
CREATE TABLE purchase_price (
  id TEXT PRIMARY KEY NOT NULL,
  offer_id TEXT NOT NULL CONSTRAINT purchase_price_offer_known REFERENCES offer (id),
  date TEXT NOT NULL,
  amount_numerator TEXT NOT NULL,
  amount_denominator TEXT NOT NULL,
  CONSTRAINT purchase_price_one_per_offer_and_date UNIQUE (offer_id, date),
  CONSTRAINT purchase_price_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT purchase_price_offer_id_a_uuid CHECK (
    length(offer_id) = 36
    AND substr(offer_id, 9, 1) = '-'
    AND substr(offer_id, 14, 1) = '-'
    AND substr(offer_id, 19, 1) = '-'
    AND substr(offer_id, 24, 1) = '-'
    AND replace(offer_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT purchase_price_date_a_calendar_day CHECK (date(date) IS date),
  CONSTRAINT purchase_price_date_not_before_2000 CHECK (date >= '2000-01-01'),
  CONSTRAINT purchase_price_amount_denominator_above_zero CHECK (
    length(amount_denominator) BETWEEN 1 AND 40
    AND amount_denominator NOT GLOB '*[^0-9]*'
    AND amount_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT purchase_price_amount_not_below_zero CHECK (
    length(amount_numerator) BETWEEN 1 AND 40
    AND amount_numerator NOT GLOB '*[^0-9]*'
  )
) STRICT;
