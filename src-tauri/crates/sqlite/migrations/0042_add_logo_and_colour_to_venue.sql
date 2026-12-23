-- The logo and the colour of the venue (CPT-27.25): the logo is the key of an icon of the catalogue
-- of `packages/icons`, which the application checks against the catalogue it was built with, as it
-- does the icon of an article (0013), of a recipe (0015) and of an appliance (0041); the table
-- refuses only an empty one. The colour is the key of one of the set of eight, which the table
-- checks as it checks the colour of a category (0014). Each is null until one is chosen: a venue
-- kept before these columns has neither, and shows the first letter of its name on the plum.
ALTER TABLE venue ADD COLUMN logo TEXT CONSTRAINT venue_logo_not_empty CHECK (logo <> '');
ALTER TABLE venue ADD COLUMN colour TEXT CONSTRAINT venue_colour_known CHECK (
  colour IN ('plum', 'raspberry', 'brick', 'caramel', 'olive', 'forest', 'teal', 'navy')
);
