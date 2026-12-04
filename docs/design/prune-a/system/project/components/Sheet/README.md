# Sheet

A sheet: a dialog that drops from under the toolbar, attached to the window, square on top and `radius-12` below. `title` (`title-window`), `text`, `hue` and `icon` for a badge (a deletion: `red`, `trash-2`), `x` (its left in the window, so it centres on the content column), `width` (460 for a confirmation, 640 for a form). Children: `SheetPart`s, then `Actions` with the cancel first and the action last.
