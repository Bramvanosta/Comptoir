-- The icon of a recipe (CPT-25.9): `layers` or the key of an icon of the catalogue of
-- `packages/icons`, which the application checks against the catalogue it was built with, as it
-- does the icon of an article (0013) and of a category (0014). Null only for a recipe kept before
-- this column: the lexicon that suggests an icon from a name is the application's, not SQL's, so
-- the application gives each such recipe the icon its name suggests, or its category's, or the
-- chef's hat, as it opens the database after its migrations and as it imports an export
-- (`recipes::give_each_recipe_its_icon`).
ALTER TABLE recipe ADD COLUMN icon TEXT;
