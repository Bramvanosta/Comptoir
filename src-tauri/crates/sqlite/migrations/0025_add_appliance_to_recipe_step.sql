-- The appliance of a step (CPT-11.5): a step uses an appliance of the venue, held by its identifier
-- in `appliance_id`, whose name Recipes reads through the port of the appliances, or keeps a name
-- that matches none in `appliance`, a name without an appliance, never both. Either is given with
-- the time of the appliance, and neither without it. A step of M1 keeps the name it was typed with,
-- without an appliance: the application links the steps of a name to an appliance when a person
-- asks it to, never a migration.
--
-- `appliance_id` refers to the table `appliance` (0023), which deletes no row (Q-1105), so the
-- foreign key has no cascade and refuses an identifier no appliance has.
--
-- SQLite changes no constraint of a table, and the constraint that holds the appliance with its
-- time changes: the table is made anew under another name, its rows copied, the old one dropped
-- and the new one given its name, as 0014 does for `category`. No table refers to `recipe_step`, so
-- nothing is kept aside. Its constraints are those of 0011, named as before, and the new ones,
-- written in the alphabetical order of their names, the order SQLite tests them in.
CREATE TABLE recipe_step_with_its_appliance (
  id TEXT PRIMARY KEY NOT NULL,
  recipe_id TEXT NOT NULL CONSTRAINT recipe_step_recipe_known REFERENCES recipe (id),
  position INTEGER NOT NULL,
  text TEXT NOT NULL,
  working_time INTEGER,
  appliance TEXT,
  appliance_id TEXT CONSTRAINT recipe_step_appliance_known REFERENCES appliance (id),
  appliance_time INTEGER,
  resting_time INTEGER,
  CONSTRAINT recipe_step_position_unique UNIQUE (recipe_id, position),
  CONSTRAINT recipe_step_appliance_id_a_uuid CHECK (
    length(appliance_id) = 36
    AND substr(appliance_id, 9, 1) = '-'
    AND substr(appliance_id, 14, 1) = '-'
    AND substr(appliance_id, 19, 1) = '-'
    AND substr(appliance_id, 24, 1) = '-'
    AND replace(appliance_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT recipe_step_appliance_length CHECK (length(appliance) BETWEEN 1 AND 120),
  CONSTRAINT recipe_step_appliance_or_its_name CHECK (appliance IS NULL OR appliance_id IS NULL),
  CONSTRAINT recipe_step_appliance_time_in_bounds CHECK (appliance_time BETWEEN 1 AND 43200),
  CONSTRAINT recipe_step_appliance_with_its_time CHECK (
    (appliance IS NULL AND appliance_id IS NULL) = (appliance_time IS NULL)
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

INSERT INTO recipe_step_with_its_appliance (
  id, recipe_id, position, text, working_time, appliance, appliance_id, appliance_time,
  resting_time
)
  SELECT id, recipe_id, position, text, working_time, appliance, NULL, appliance_time, resting_time
  FROM recipe_step;

DROP TABLE recipe_step;

ALTER TABLE recipe_step_with_its_appliance RENAME TO recipe_step;
