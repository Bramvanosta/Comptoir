# Sidebar

The plum navigation column under the traffic lights: the application's name, the venue, the four areas and, under the current area, its sub-entries; a status card at its foot.

- `nav`: `[{ id, label, icon, pill?, items?: [{ id, label, count?, hue? }] }]`. Areas are Recettes (`book-open`), Achats (`shopping-basket`), Rentabilité (`trending-up`), Activité (`history`).
- `current`: the id of the open area; its items show. `currentItem`: the id of the open sub-entry; when given, the sub-entry carries the pill instead of the area.
- `venue`: the venue's name under "Comptoir". `status`, `statusDetail`: the connection card at the foot.
- A sub-entry with a `hue` shows the category's square; `count` sits at the right in `side-muted`.
- Do not put actions in the sidebar: it navigates only.
