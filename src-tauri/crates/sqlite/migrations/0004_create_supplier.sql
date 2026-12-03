-- The suppliers of Purchasing: who sells articles, with a note when a person wrote one. The
-- identifier is a UUID written in lower case with hyphens, checked by its shape as in the table
-- `article`. `folded_name` is the name as the
-- application folds it, as the table `article` keeps it: the application writes it, never
-- `lower()` of SQLite. It belongs to one supplier: the table refuses a second one itself.
--
-- A supplier without a note has none (null), never an empty one: the application reads an empty
-- note as no note, and the table refuses it too.
CREATE TABLE supplier (
  id TEXT PRIMARY KEY NOT NULL,
  name TEXT NOT NULL,
  folded_name TEXT NOT NULL CONSTRAINT supplier_folded_name_unique UNIQUE,
  note TEXT,
  CONSTRAINT supplier_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT supplier_note_not_empty CHECK (note <> '')
) STRICT;
