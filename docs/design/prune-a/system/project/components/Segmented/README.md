# Segmented

A segmented control drawn as macOS draws it: a `track` and a raised `track-thumb` under the chosen segment. One look everywhere, toolbar or form. As wide as its segments, inline: never stretched to the width of its field or column.

- `items`: strings, or `{ label, icon }`. `selected`: the chosen index. `size`: `small` inside a section head. `label`: the group's accessible name.
- Two to four segments that switch a view or pick one value. More than four: a `PopUpButton`.
