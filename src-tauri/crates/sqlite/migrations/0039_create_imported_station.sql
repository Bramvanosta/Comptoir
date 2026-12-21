-- The stations an import brought (CPT-33 of the acceptance of 0.3.0-rc.2): each station of the
-- change journal other than this one, with the day at the station of the import that brought it,
-- so that Activité names it by that day ("Import du 20 déc.", an example). An import records,
-- inside its unit, every station of the journal it brings that is neither this station nor one
-- recorded already, the file's own rows taken first: a file holding an earlier import keeps the
-- day its entries had. An export carries the table as it does every table.
--
-- `id` is the station's identifier, a UUID written in lower case with hyphens, checked by its shape
-- as in the other tables. `imported_on` is a day written `YYYY-MM-DD`, null for a station brought
-- before this migration, whose day is known nowhere ("Données importées"). The stations are named
-- in the order they were brought: `place` is a whole number above zero that belongs to one station,
-- the next one after every place kept given to a station recorded, the stations one import brings
-- in the order of their first entry. The rowid of SQLite is not that order, since `VACUUM` may
-- renumber the rowids of a table without an `INTEGER PRIMARY KEY`.
CREATE TABLE imported_station (
  id TEXT PRIMARY KEY NOT NULL,
  imported_on TEXT,
  place INTEGER NOT NULL CONSTRAINT imported_station_place_unique UNIQUE,
  CONSTRAINT imported_station_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT imported_station_imported_on_a_day CHECK (
    imported_on IS NULL OR date(imported_on) IS imported_on
  ),
  CONSTRAINT imported_station_place_above_zero CHECK (place > 0)
) STRICT;

-- The stations of the journal brought before this migration, their day unknown, in the order of
-- their first entry.
INSERT INTO imported_station (id, imported_on, place)
SELECT station_id, NULL, row_number() OVER (ORDER BY min(recording_number))
FROM change_entry
WHERE station_id NOT IN (SELECT id FROM station)
GROUP BY station_id;
