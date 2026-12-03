-- The components of Recipes: a component is a line of a recipe, an ingredient or another recipe,
-- the nested recipe, never both: exactly one of `article_id` and `nested_recipe_id` is given, which
-- the table holds itself. The identifiers are UUIDs written in lower case with hyphens, checked by
-- their shape as in the table `article`.
--
-- An ingredient is an article of Purchasing. A component keeps its recipe, its article and its
-- nested recipe: the three foreign keys have no cascade, so they refuse the deletion of a recipe
-- that has a component, of an article a recipe uses and of a recipe another recipe holds, whatever
-- the application checked before. That an article is not packaging is held by the application,
-- which reads the article when the component is added. The quantity of a nested recipe is of the
-- dimension of the yield of that recipe, which the application holds too.
--
-- A recipe never contains itself: the table refuses the component that nests its own recipe; a
-- longer way round is refused by the application, which reads what the nested recipe contains
-- inside its unit, under the lock of writing that makes two units follow each other.
--
-- The quantity is above zero and in any unit, kept as the table `article` keeps one, whether or
-- not it converts to the unit of the article. A note is one line of 1 to 120 characters when a
-- person wrote one (null otherwise, never an empty one), bounded in code points as the noun of a
-- piece of the table `recipe` is.
--
-- The components of a recipe are in one order, the one of their positions: a whole number above
-- zero that belongs to one component of its recipe, which the table holds itself. A position is a
-- key that stays: removing a component leaves its place empty, so the positions of a recipe need
-- not follow each other. The index of that constraint is what the components of a recipe are read
-- by.
--
-- The loss of an ingredient is the percentage of it lost in its preparation, a ratio kept as the
-- table `article` keeps one, both columns null when the component has no loss and both given
-- otherwise. A loss is at least 0 and below 100 (the application keeps a loss of 0 as none, and
-- reads a row of 0 the same way), and a nested recipe never has one: what a recipe loses is in its
-- yield. Below 100 is compared on the digits, the numerator below the denominator followed by two
-- zeros, their leading zeros left out: a ratio of 40 digits is beyond the integers of SQLite.
CREATE TABLE recipe_component (
  id TEXT PRIMARY KEY NOT NULL,
  recipe_id TEXT NOT NULL CONSTRAINT recipe_component_recipe_known REFERENCES recipe (id),
  article_id TEXT CONSTRAINT recipe_component_article_known REFERENCES article (id),
  nested_recipe_id TEXT CONSTRAINT recipe_component_nested_recipe_known REFERENCES recipe (id),
  position INTEGER NOT NULL,
  quantity_numerator TEXT NOT NULL,
  quantity_denominator TEXT NOT NULL,
  quantity_unit TEXT NOT NULL,
  note TEXT,
  loss_numerator TEXT,
  loss_denominator TEXT,
  CONSTRAINT recipe_component_position_unique UNIQUE (recipe_id, position),
  CONSTRAINT recipe_component_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT recipe_component_recipe_id_a_uuid CHECK (
    length(recipe_id) = 36
    AND substr(recipe_id, 9, 1) = '-'
    AND substr(recipe_id, 14, 1) = '-'
    AND substr(recipe_id, 19, 1) = '-'
    AND substr(recipe_id, 24, 1) = '-'
    AND replace(recipe_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT recipe_component_article_id_a_uuid CHECK (
    length(article_id) = 36
    AND substr(article_id, 9, 1) = '-'
    AND substr(article_id, 14, 1) = '-'
    AND substr(article_id, 19, 1) = '-'
    AND substr(article_id, 24, 1) = '-'
    AND replace(article_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT recipe_component_nested_recipe_id_a_uuid CHECK (
    length(nested_recipe_id) = 36
    AND substr(nested_recipe_id, 9, 1) = '-'
    AND substr(nested_recipe_id, 14, 1) = '-'
    AND substr(nested_recipe_id, 19, 1) = '-'
    AND substr(nested_recipe_id, 24, 1) = '-'
    AND replace(nested_recipe_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT recipe_component_ingredient_or_nested_recipe CHECK (
    (article_id IS NULL) <> (nested_recipe_id IS NULL)
  ),
  CONSTRAINT recipe_component_nests_another_recipe CHECK (nested_recipe_id <> recipe_id),
  CONSTRAINT recipe_component_position_above_zero CHECK (position > 0),
  CONSTRAINT recipe_component_quantity_denominator_above_zero CHECK (
    length(quantity_denominator) BETWEEN 1 AND 40
    AND quantity_denominator NOT GLOB '*[^0-9]*'
    AND quantity_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT recipe_component_quantity_above_zero CHECK (
    length(quantity_numerator) BETWEEN 1 AND 40
    AND quantity_numerator NOT GLOB '*[^0-9]*'
    AND quantity_numerator GLOB '*[1-9]*'
  ),
  CONSTRAINT recipe_component_quantity_unit_known CHECK (
    quantity_unit IN ('gram', 'kilogram', 'millilitre', 'litre', 'piece')
  ),
  CONSTRAINT recipe_component_note_length CHECK (length(note) BETWEEN 1 AND 120),
  CONSTRAINT recipe_component_loss_whole CHECK (
    (loss_numerator IS NULL) = (loss_denominator IS NULL)
  ),
  CONSTRAINT recipe_component_loss_denominator_above_zero CHECK (
    length(loss_denominator) BETWEEN 1 AND 40
    AND loss_denominator NOT GLOB '*[^0-9]*'
    AND loss_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT recipe_component_loss_in_bounds CHECK (
    length(loss_numerator) BETWEEN 1 AND 40
    AND loss_numerator NOT GLOB '*[^0-9]*'
    AND (
      length(ltrim(loss_numerator, '0')) < length(ltrim(loss_denominator, '0') || '00')
      OR (
        length(ltrim(loss_numerator, '0')) = length(ltrim(loss_denominator, '0') || '00')
        AND ltrim(loss_numerator, '0') < ltrim(loss_denominator, '0') || '00'
      )
    )
  ),
  CONSTRAINT recipe_component_loss_of_an_ingredient CHECK (
    nested_recipe_id IS NULL OR loss_numerator IS NULL
  )
) STRICT;

-- What the recipes that use an article are read by, and what the foreign key looks through when an
-- article is deleted.
CREATE INDEX recipe_component_article ON recipe_component (article_id);
-- What the recipes that hold a recipe are read by, and what the foreign key looks through when a
-- recipe is deleted.
CREATE INDEX recipe_component_nested_recipe ON recipe_component (nested_recipe_id);
