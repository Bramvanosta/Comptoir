-- The hues and icons of a category (CPT-25.8): a colour is one of eight hues, `green`, `blue` and
-- `slate` joining the five of 0010, and an icon is a key of the catalogue of `packages/icons` or
-- `layers`, which the application checks against the catalogue it was built with, as it does the
-- icon of an article (0013). Every value kept before stays as it is: the five colours keep their
-- name and the eight icons their key, each in the catalogue but `layers`.
--
-- SQLite changes no constraint of a table: the table is made anew under another name, its rows
-- copied, the old one dropped and the new one given its name. `recipe.category_id` refers to the
-- table by its name, and the drop of a table a row refers to breaks a foreign key, which SQLite
-- counts even when the foreign keys are checked at the end of the transaction. So the category of
-- each recipe is kept aside and taken out before the drop, then given back once the table has its
-- name again, all in the transaction of the migration, the foreign keys checked throughout.
CREATE TABLE category_widened (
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
    colour IN ('amber', 'gold', 'copper', 'rose', 'lavender', 'green', 'blue', 'slate')
  ),
  CONSTRAINT category_position_above_zero CHECK (position > 0)
) STRICT;

INSERT INTO category_widened (id, name, folded_name, colour, icon, position)
  SELECT id, name, folded_name, colour, icon, position FROM category;

CREATE TEMP TABLE recipe_category_kept (
  recipe_id TEXT PRIMARY KEY NOT NULL,
  category_id TEXT NOT NULL
) STRICT;

INSERT INTO recipe_category_kept (recipe_id, category_id)
  SELECT id, category_id FROM recipe WHERE category_id IS NOT NULL;

UPDATE recipe SET category_id = NULL WHERE category_id IS NOT NULL;

DROP TABLE category;

ALTER TABLE category_widened RENAME TO category;

UPDATE recipe
  SET category_id = (
    SELECT kept.category_id FROM recipe_category_kept AS kept WHERE kept.recipe_id = recipe.id
  )
  WHERE id IN (SELECT recipe_id FROM recipe_category_kept);

DROP TABLE recipe_category_kept;
