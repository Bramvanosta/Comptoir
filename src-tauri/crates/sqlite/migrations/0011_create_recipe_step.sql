-- The steps of Recipes: the method of a recipe, one step after the other. The identifiers are UUIDs
-- written in lower case with hyphens, checked by their shape as in the table `recipe`. A step has a
-- text, which may hold several lines, of 1 to 2000 characters, and three times, each optional: the
-- working time, the time of an appliance with the name of that appliance, the one never without
-- the other, and the resting time. A time is a whole number of minutes from 1 to 43 200 (30 days).
-- The name of an appliance is free here, one line of 1 to 120 characters; Recipes matches it to an
-- appliance of the venue later.
--
-- The lengths are bounded here in code points (`length()` of a text), where the application counts
-- UTF-16 units, so the table is the looser of the two, as for the note of a component.
--
-- A step keeps its recipe: the foreign key has no cascade, so it refuses the deletion of a recipe
-- that has a step, whatever the application checked before.
--
-- The steps of a recipe are in one order, the one of their positions: a whole number above zero
-- that belongs to one step of its recipe, which the table holds itself. That the positions follow
-- each other from 1 without a hole is held by the application, which writes them only inside a
-- unit, under the lock of writing. SQLite checks a unique constraint at each row a statement
-- writes, never at its end, so a move or the closing of a gap never holds two steps at one
-- position on its way: it first lifts the steps it moves above every position of their recipe,
-- then sets each at its new position. The index of that constraint is what the steps of a recipe
-- are read by.
--
-- SQLite tests the CHECK constraints of a row in the order they are written, here the alphabetical
-- one of their names, as PostgreSQL tests them: a time of an appliance out of its bounds is refused
-- by its own constraint before the appliance and its time are judged together.
CREATE TABLE recipe_step (
  id TEXT PRIMARY KEY NOT NULL,
  recipe_id TEXT NOT NULL CONSTRAINT recipe_step_recipe_known REFERENCES recipe (id),
  position INTEGER NOT NULL,
  text TEXT NOT NULL,
  working_time INTEGER,
  appliance TEXT,
  appliance_time INTEGER,
  resting_time INTEGER,
  CONSTRAINT recipe_step_position_unique UNIQUE (recipe_id, position),
  CONSTRAINT recipe_step_appliance_length CHECK (length(appliance) BETWEEN 1 AND 120),
  CONSTRAINT recipe_step_appliance_time_in_bounds CHECK (appliance_time BETWEEN 1 AND 43200),
  CONSTRAINT recipe_step_appliance_with_its_time CHECK (
    (appliance IS NULL) = (appliance_time IS NULL)
  ),
  CONSTRAINT recipe_step_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT recipe_step_position_above_zero CHECK (position > 0),
  CONSTRAINT recipe_step_recipe_id_a_uuid CHECK (
    length(recipe_id) = 36
    AND substr(recipe_id, 9, 1) = '-'
    AND substr(recipe_id, 14, 1) = '-'
    AND substr(recipe_id, 19, 1) = '-'
    AND substr(recipe_id, 24, 1) = '-'
    AND replace(recipe_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT recipe_step_resting_time_in_bounds CHECK (resting_time BETWEEN 1 AND 43200),
  CONSTRAINT recipe_step_text_length CHECK (length(text) BETWEEN 1 AND 2000),
  CONSTRAINT recipe_step_working_time_in_bounds CHECK (working_time BETWEEN 1 AND 43200)
) STRICT;
