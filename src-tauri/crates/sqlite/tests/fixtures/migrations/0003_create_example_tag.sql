-- An example migration of the tests, on a fictional table.
CREATE TABLE example_tag (
    id INTEGER PRIMARY KEY,
    note_id INTEGER NOT NULL REFERENCES example_note (id),
    name TEXT NOT NULL
);
