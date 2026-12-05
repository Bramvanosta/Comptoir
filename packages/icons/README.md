# @comptoir/icons

The icons of Comptoir, as data and as a React component, usable by another project.

- `catalogue.json`: the catalogue a recipe or an article takes its icon from, 171 icons in nine
  groups, one entry per place with its key, its French name, its group, its hue, its keywords and
  its motion. Six icons also stand for an allergen, under the name and the hue of that group: an
  icon's hue is that of its first place.
- `Icon`: draws an icon by its key, of the catalogue or of the interface, on a grid of 24 points
  at a stroke of 1.75, in the colour of its text.
- `motions.css`: the motion an icon plays once when what holds it (`data-icon-holder`) is hovered,
  none when the system asks to reduce motion.

The data is written by `pnpm icons:write` from the reference of Prune A
(`docs/design/prune-a/build`), never by hand; `pnpm check` compares it. The paths of Lucide's
icons are Lucide's, under the ISC licence (`LICENSE-lucide`); Comptoir's own are its own.
