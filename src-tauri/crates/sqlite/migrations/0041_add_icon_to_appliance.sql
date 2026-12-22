-- The icon of an appliance (acceptance of 0.3.0-rc.3, CPT-39): the key of an icon of the
-- catalogue of `packages/icons`, which the application checks against the catalogue it was built
-- with, as it does the icon of an article (0013) and of a recipe (0015). Null only for an
-- appliance kept before this column: the lexicon that suggests an icon from a name is the
-- application's, not SQL's, so the application gives each such appliance the icon its name
-- suggests, or the flame, as it opens the database after its migrations and as it imports an
-- export (`appliances::give_each_appliance_its_icon`).
ALTER TABLE appliance ADD COLUMN icon TEXT;
