-- The venue of Profitability (CPT-12.5): the business Comptoir is used for, one per station, in
-- one row as the station is. The core makes it when it opens a database that has none, or after
-- an import of a file that has none, with the time zone of the system, subject to VAT and without
-- a name; its identifier is a UUID written in lower case with hyphens, checked by its shape as in
-- the other tables.
--
-- A venue without a name has none (null), never an empty one. Its time zone is the IANA name of a
-- zone the tz database knows (`Europe/Paris`, an example), which the application checks against
-- the database it is built with; the table refuses only an empty one. Whether it is subject to
-- VAT is a boolean, 0 or 1.
CREATE TABLE venue (
  only_row INTEGER PRIMARY KEY CHECK (only_row = 1),
  id TEXT NOT NULL,
  name TEXT,
  time_zone TEXT NOT NULL,
  subject_to_vat INTEGER NOT NULL,
  CONSTRAINT venue_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT venue_name_not_empty CHECK (name <> ''),
  CONSTRAINT venue_time_zone_not_empty CHECK (time_zone <> ''),
  CONSTRAINT venue_subject_to_vat_a_boolean CHECK (subject_to_vat IN (0, 1))
) STRICT;
