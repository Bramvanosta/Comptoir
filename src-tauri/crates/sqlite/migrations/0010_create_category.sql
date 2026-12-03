-- The categories of Recipes: a group of recipes chosen by the pastry chef, used to sort the list
-- of recipes. The identifier is a UUID written in lower case with hyphens, checked by its shape as
-- in the table `recipe`. A category has a name, which belongs to one category whatever the case of
-- its letters: `folded_name` is the name as the application folds it, never `lower()` of SQLite,
-- and the table refuses a second one itself. Its colour and its icon are each one of a closed set,
-- the keys the application gives them, checked here too.
--
-- The categories are in one order, a total one: each has a place of its own, from 1, the places
-- following each other without a hole. The table holds that a place is above zero and belongs to
-- one category; that there is no hole is held by the application, which writes the places only
-- inside a unit, under the lock of writing. SQLite checks a unique constraint at each row a
-- statement writes, never at its end (no `DEFERRABLE` but on a foreign key), so a move never holds
-- two categories at one place on its way: it first lifts the categories it moves above every
-- place, then sets each at its new place.
CREATE TABLE category (
  id TEXT PRIMARY KEY NOT NULL,
  name TEXT NOT NULL,
  folded_name TEXT NOT NULL CONSTRAINT category_folded_name_unique UNIQUE,
  colour TEXT NOT NULL,
  icon TEXT NOT NULL,
  position INTEGER NOT NULL,
  CONSTRAINT category_position_unique UNIQUE (position),
  CONSTRAINT category_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT category_colour_known CHECK (
    colour IN ('amber', 'gold', 'copper', 'rose', 'lavender')
  ),
  CONSTRAINT category_icon_known CHECK (
    icon IN ('cake-slice', 'cookie', 'citrus', 'croissant', 'layers', 'candy', 'egg', 'milk')
  ),
  CONSTRAINT category_position_above_zero CHECK (position > 0)
) STRICT;

-- A recipe is in one category or in none. The column comes with the table it refers to, added to
-- the table `recipe` of 0007, its default null (which SQLite asks of a column added with a foreign
-- key). The foreign key has no cascade: it refuses the deletion of a category a recipe is in,
-- whatever the application checked before.
ALTER TABLE recipe ADD COLUMN category_id TEXT
  CONSTRAINT recipe_category_known REFERENCES category (id)
  CONSTRAINT recipe_category_id_a_uuid CHECK (
    length(category_id) = 36
    AND substr(category_id, 9, 1) = '-'
    AND substr(category_id, 14, 1) = '-'
    AND substr(category_id, 19, 1) = '-'
    AND substr(category_id, 24, 1) = '-'
    AND replace(category_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  );

-- What the recipes of a category are read by, and what the foreign key looks through when a
-- category is deleted.
CREATE INDEX recipe_category ON recipe (category_id);
