-- The station: this installation of Comptoir, in one row, its identifier (a UUID v7 written in
-- lower case with hyphens) made at the first opening of the database and kept, which each entry
-- of the change journal names.
CREATE TABLE station (
  only_row INTEGER PRIMARY KEY CHECK (only_row = 1),
  id TEXT NOT NULL
) STRICT;
