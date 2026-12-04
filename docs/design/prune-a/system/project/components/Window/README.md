# Window

The application's window: traffic lights, the sidebar column and the content column, on `bg` with `radius-12`. Every screen is one Window of 1280 by 800 points.

- Children, in order: a `Sidebar`, then a `Main`.
- `theme`: `"dark"` draws the window in the dark appearance (the tokens' second theme); leave it out for light.
- `width`, `height`: the window's size in points; 1280 by 800 by default.
- Overlays (`Sheet`, `ContextMenu`, `CommandPalette`, `UndoBanner`) go inside the Window, after `Main`: they are placed in the window's coordinates.
