# Table

A table on `surface` with a sunken head in `label` style. Its rows are data, so that nothing but rows stands inside the table.

- `columns`: strings or `{ label, align: "end", width }` (figures align to the end).
- `rows`: `[{ selected, flagged, cells }]`; `flagged` marks a row under its target with a `bad` edge.
- A cell is a string, or one of: `{ name: { hue, icon, title, subtitle } }` (the name cell, as a `ListRow`), `{ offer, detail }`, `{ price, unit, since }`, `{ rate, tone }`, `{ figure, tone }` (a margin rate in display type), `{ text, tone, extra }` (`tone` `muted`, `good`, `warn`, `bad`).
- `add`, `addIcon`: the row under the table that adds to it.
