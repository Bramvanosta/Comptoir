-- An example of an export whose table `station` is not the one its migrations create: the
-- constraint of its one row taken away.
PRAGMA foreign_keys = OFF;
CREATE TABLE example_station (only_row INTEGER PRIMARY KEY, id TEXT NOT NULL) STRICT;
INSERT INTO example_station (only_row, id) SELECT only_row, id FROM station;
DROP TABLE station;
ALTER TABLE example_station RENAME TO station;
