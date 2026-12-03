-- The recipes of Recipes, each with its components (table `recipe_component`). The identifier is a
-- UUID written in lower case with hyphens, checked by its shape as in the table `article`. A recipe
-- has a name, which belongs to one recipe whatever the case of its letters: `folded_name` is the
-- name as the application folds it, never `lower()` of SQLite, and the table refuses a second one
-- itself.
--
-- The yield is what the recipe really produces: a quantity above zero, kept as the table `article`
-- keeps one (a numerator and a denominator of base-ten digits, and a unit of the product, here any
-- of them). A yield in pieces has the noun of a piece, one line of 1 to 40 characters, and no other
-- yield has one.
--
-- The length of the noun of a piece is bounded here in code points (`length()` of a text), where
-- the application counts UTF-16 units: a character outside the basic plane, an emoji for one,
-- counts once here and twice there, so the table is the looser of the two. A row written past the
-- application between the two bounds is kept, and its read then fails.
--
-- The category of a recipe is added with the table of the categories (CPT-07.20), its foreign key
-- with it.
CREATE TABLE recipe (
  id TEXT PRIMARY KEY NOT NULL,
  name TEXT NOT NULL,
  folded_name TEXT NOT NULL CONSTRAINT recipe_folded_name_unique UNIQUE,
  yield_numerator TEXT NOT NULL,
  yield_denominator TEXT NOT NULL,
  yield_unit TEXT NOT NULL,
  yield_noun TEXT,
  CONSTRAINT recipe_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT recipe_yield_denominator_above_zero CHECK (
    length(yield_denominator) BETWEEN 1 AND 40
    AND yield_denominator NOT GLOB '*[^0-9]*'
    AND yield_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT recipe_yield_above_zero CHECK (
    length(yield_numerator) BETWEEN 1 AND 40
    AND yield_numerator NOT GLOB '*[^0-9]*'
    AND yield_numerator GLOB '*[1-9]*'
  ),
  CONSTRAINT recipe_yield_unit_known CHECK (
    yield_unit IN ('gram', 'kilogram', 'millilitre', 'litre', 'piece')
  ),
  CONSTRAINT recipe_yield_noun_for_pieces_alone CHECK (
    (yield_unit = 'piece') = (yield_noun IS NOT NULL)
  ),
  CONSTRAINT recipe_yield_noun_length CHECK (length(yield_noun) BETWEEN 1 AND 40)
) STRICT;
