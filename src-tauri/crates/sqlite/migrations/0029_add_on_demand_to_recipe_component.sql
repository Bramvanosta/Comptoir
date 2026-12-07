-- Whether a component is offered on demand, the milk with a tea (CPT-14.13, docs/decisions.md,
-- "The drinks in milestone M2"): 1 when it is, 0 otherwise, which every component kept before this
-- column is. It stays on its recipe with its cost, and counts in no cost of the recipe nor of a
-- recipe that holds it, which the application computes. An ingredient and a nested recipe may be
-- on demand alike. SQLite adds a column with a default and a check, not a table constraint.
ALTER TABLE recipe_component ADD COLUMN on_demand INTEGER NOT NULL DEFAULT 0
  CONSTRAINT recipe_component_on_demand_a_flag CHECK (on_demand IN (0, 1));
