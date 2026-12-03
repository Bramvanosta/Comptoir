-- An example of an export holding a table the migrations did not create, with a row.
CREATE TABLE example_note (text TEXT NOT NULL) STRICT;
INSERT INTO example_note (text) VALUES ('Une note exemple.');
