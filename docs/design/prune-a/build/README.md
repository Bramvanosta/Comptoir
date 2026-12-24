Prune A is the macOS face of Comptoir, the management tool of a small tea room and pâtisserie: recipe sheets, the full cost of each recipe, the margin on each sales channel. It reads as a Mac application first (a plum sidebar under the traffic lights, a unified toolbar, an inspector on the right, native menus and sheets) and as Comptoir second (warm paper, plum, Bricolage Grotesque for titles and figures). One interface runs from macOS High Sierra (WebKit of Safari 13.1) to today's Apple Silicon Macs.

## Content

- Write the interface in French, in the second person singular (*tu*), in sentence case, without exclamation marks or emoji. Quote the domain's words as the glossary has them: *recette*, *composant*, *étape*, *fournée*, *article*, *offre*, *canal*, *coût complet*, *taux de marque*.
- Say the figure, then what it is: "3,74 € par pièce", "40,3 %", "115 h par mois en moyenne". Euros with a comma and a space before the sign; percentages with a space before `%`; tabular figures (`pa-num`) wherever figures stack.
- A subtitle says what the screen holds in one line: "17 recettes, 2 à regarder", "Ce que coûtent une heure de travail et une heure d'atelier".
- When something is missing, say what and offer the action beside it: "Purée de framboise, aucune offre, donc aucun prix" with "Donner un prix".
- A sentence under a margin says what to do: "Il faudrait 6,54 € TTC pour atteindre 35 %."
- Examples are fictional and marked as such: "Pâtisserie exemple", "Laiterie exemple", "Assistant exemple".

## Visual foundations

### Colour

- Ground the window's content on `bg`; put what can be read or acted on on `surface` (lists, cards, tables, the inspector, sheets, controls). Use `surface-sunken` for a table head and a row that adds.
- The sidebar is `side`, its text `side-fg`, its other entries `side-muted`, the current one on `side-selected`. Nothing else is plum but the primary button (`accent`), a chosen chip and the number of a step.
- Text is `fg`; secondary text `muted`, never lighter. `faint` is for helper icons only.
- Margins speak in three tones: `good` at or above the target, `warn` within five points under it or incomplete, `bad` further under. Each tone has its `-soft` ground for a rate or a margin card. A tone always comes with a figure or a word, never alone.
- `raspberry` marks what matters on the page: the line of a price chart, a pressed toggle's icon, a request waiting to be validated. One use per view.
- Hues name kinds of things through badges: categories of recipes, types of articles, channels, actors (the Badge guidelines give the table). Use `hue-<name>-soft` and `hue-<name>-ink` together, and the raw `hue-<name>` only for a stripe, a dot or a square.
- The dark appearance is the second theme; every token has its value there, so a screen only sets `theme="dark"` on its Window.
- Keyboard focus is `focus`, 2px solid with a 2px gap, on every control.

### Type

- The interface is set in the system font (`font-ui`: San Francisco on every supported Mac) at `body`, 13 points, as native Mac applications. Row titles and buttons are `body-strong`; subtitles, hints and units `caption`; field labels and column heads `label`.
- Titles and figures are set in Bricolage Grotesque (`font-display`) at weight 800: `title-window` in the toolbar and sheets, `title-section` for sections, `figure-xl` for the one figure an inspector section answers, `figure-m` on a recipe card, `figure-l` for a channel's price.
- A technical sheet's steps are `reading` (14.5 points), read standing at the bench.

### Layout

The window is 1280 by 800 points by default: a 232-point sidebar (`size-sidebar`), a 60-point toolbar (`size-toolbar`), the content, and a 352-point inspector (`size-inspector`) when an object is open.

- One left line: the toolbar's title and the content start `space-24` from the column's edge. A page reached from a list puts back and forward before its title instead, and the content keeps its line.
- The content is padded `space-24` (`space-48` at its foot); its sections are `space-32` apart; a section's head sits `space-12` above its body.
- Lists, tables and cards are `radius-10` with a `line` border and no shadow. Rows are at least `size-row` (56 points) high, padded `space-12` by `space-16`, with `space-12` between a badge and its text.
- Every control is `size-control` (28 points) high, or `size-control-small` (22) inside a row or a card; buttons and fields are `radius-6`. Controls in a row are `space-8` apart; groups of toolbar actions are split by a `ToolbarSeparator`.
- A section's meta sits beside its title when it fits and goes whole under it when it does not; a long meta never squeezes into a column beside the title.
- A pop-up button and a segmented control are as wide as their content, inline, by default. A text field may stretch. A pop-up button takes `fill` where it sits in a row of fields beside text fields that fill theirs, or in a table column, so the row lines up; never in a toolbar, never alone in a column of fields.
- The inspector is padded `space-24`; its sections are `space-24` apart with a hairline between them.
- Recipe cards go four to a row and channel cards two to a row, `space-16` apart.
- Overlays are native: a sheet drops from under the toolbar, a context menu is translucent with the system's blue highlight, the command palette is centred on the content column.

### Borders, shadows, radii

- Borders do the work; shadows are for what floats (`shadow-menu`, `shadow-sheet`, `shadow-float`) and the faint lift of a native control (`shadow-control`, `shadow-thumb`).
- Field, button and chip borders are `line-strong`, 3:1 against their ground, as the application decided (Q-905).

### Motion

- Sheets and menus use the system's own timings. The one motion of the interface is an icon's, on hover (Iconography): under a second, once, and off under reduced motion. An icon's drawing may leave its 24-point box while it moves (`overflow: visible` on the svg), so nothing is cut; a move stays within the margin of the badge that holds it, 2.5 points at most.

## Iconography

- Icons are drawn by `Prune.Icon` at stroke 1.75 in `currentColor` from `icons.json`, the data the application's icon package (`packages/icons`) is written from: Lucide's paths for the interface and for the Lucide icons of the catalogue, Comptoir's own for the rest. `Prune.iconNames` lists the ones carried. Sizes: 16 in rows and buttons, 18 in the sidebar, 12 to 14 in tags and small buttons, 20 in the command palette.
- An icon is decoration unless it stands alone; then it has a label (`IconButton` requires one).
- Kinds of things carry their icon inside a `Badge`, never bare and never as emoji.
- A recipe and an article carry their own icon, from the catalogue below: a tartelette, a madeleine, a lemon, a block of butter. A recipe's badge takes its category's hue; an article's takes the hue the catalogue gives it, and its type is said in words. Kinds that have no object of their own (categories, channels, actors) keep the table of the Badge guidelines.
- The catalogue: 177 icons in nine groups (pâtisseries et viennoiseries; salé; fruits et fruits secs; épicerie et crèmerie; thé et boissons; ustensiles et appareils; boutique et emballages; fêtes et saisons; allergènes, the fourteen of the regulation). 97 are Comptoir's own, drawn on Lucide's grid (24 points, a 2-point margin, round caps and joins, no fill) for what Lucide lacks; the others are Lucide's. A new one is drawn the same way, as a few strokes that read at 16 points.
- A recipe or an article keeps its icon. When it is created, the icon is suggested from its name by a lexicon of French keywords per icon (accents, plurals and capitals ignored; the first word of the name wins; the category's icon when nothing matches), then changed by hand from the grid of the catalogue (docs/decisions.md, "How a recipe or an article gets its icon").
- Motion: each icon of the catalogue has one. **hop** for what is baked, **sway** for what grows, **tilt** for what is weighed, **shake** for what is handled, **pop** for what is served or wrapped. It plays once when the badge, or the row, card or tile holding it, is hovered; never on its own, never in a loop, never on more than one icon at a time, and not at all under reduced motion. Every icon of the catalogue also has a motion drawn for it (**own**, `OWN` and `MOVES` in `pastry.mjs`), which replaces its group's: its parts move on their own, the beaters of the hand mixer spin, the steam of a cup rises, the sand glass turns, the scale sinks under a weight. A new one moves one or two parts, in under a second, and comes back to where it started.

## On paper

The technical sheet prints from `print.mjs` (`node print.mjs <out dir>` writes each document in colour and
in black and white; the PDFs of the examples are in `../print/`). No cost ever reaches paper, and the type
never shrinks to fit: readability first (decisions.md, 2026-12-03).

- The fiche, for a binder: the mise en place in the narrow column (bases, what to weigh, equipment,
  allergens), the method in the wide one. A long method continues full width on a second page.
- The dossier: a cover (category, name, yield, the times, a timeline of the method, what to prepare
  first, the allergens), then one page per group: the mise en place, the method on as many pages as it
  needs, the allergens it contains.
- The allergens alone: a poster for the counter, or eight labels to an A4 sheet (99.1 by 67.7 mm) with
  lines to date by hand.
- On every paper, as on every screen, gluten and nuts are named with their kinds ("Gluten (blé)"), and no paper
  says what a recipe does not contain (decisions.md, 2026-12-24).
- Pages are A4 boxes. A script moves the steps that do not fit onto a page of its own; a step never breaks
  across pages. The notes take what is left, ruled every 28 px so every line prints the same.
- Quantities sit in the narrow column, the method in the wide one. Every row has a box to tick by pen.
- Black and white reads the same: no colour without a word or an icon beside it, light grounds only; on
  the timeline work, oven and rest are solid, hatched and dotted; an allergen present is a filled mark
  that says "Contient".

## The viewer

`viewer.mjs` renders every screen of the reference (`REFERENCE` in `reference.mjs`: M1 in `screens.mjs`, each
later milestone ahead of its tickets in `screens-<milestone>.mjs`, a title saying "proposé" where no doc
specifies it yet) with the components, once, into one standalone page, milestone by milestone:
each screen in a 1280 by 800 window on a Mac desk under the menu bar of CPT-18.10, in light or dark,
with hover motion and scrolling panes. It is published as a private artifact, "Comptoir, les écrans", and
republished whenever a screen changes, so it always shows the whole reference. `node shot.mjs <dir> [dark]
<key>...` takes a screen's picture, to check it.

The ideas of `docs/product/catalog.md` that no milestone carries yet are drawn apart, to judge them: `ideas.mjs`
gathers `ideas-vente.mjs`, `ideas-labo.mjs` and `ideas-pilotage.mjs`, each title ending in "idée". They make the
viewer's second page (`idees.html`) and the canvas page "Idées futures", never the reference.

Screens being redrawn with Bram are drawn apart too, in `in-progress.mjs`: the canvas page "En cours" shows them, each with its note,
until he confirms them and they replace a milestone's screens (the forecast of M4 was the last, confirmed on 2026-12-04).

## What the build writes

The scripts run with Node from the root of the repository. Three of them feed the application: its tokens, its icons and the catalogue the core reads.

- `system.mjs` writes the design system under `../system/project/`: `tokens.json` and a first `tokens.css` from `tokens.mjs`, `components/bundle.js` from `bundle.src.js` with `icons.json` and the motions of `pastry.mjs`, `components/bundle.css`, the guidelines and preview of each component from `components.mjs`, this README and `design-system.json`.
- `pnpm tokens:write` writes `packages/ui/src/tokens.css` from `../system/project/tokens.json`: the light values on the root, the dark ones for a screen in the dark appearance, the application's own tokens at the end. `pnpm check:tokens` fails when the file differs. A token changes in `tokens.mjs`, then `system.mjs` runs, then `pnpm tokens:write`.
- `icons.mjs` writes `icons.json`, the path data of every icon: the Lucide icons it names (the interface's, then `LUCIDE_FOOD`), read out of the `lucide-react` package whose folder it is given, and the drawn ones of `pastry.mjs` (`DRAWN`), each part that moves on its own carrying the class of its move (`OWN`). The workspace has not depended on `lucide-react` since CPT-25.2: an icon is added from that package unpacked outside the repository, at the version the others were read from (1.74.0).
- `pnpm icons:write` runs `icons-package.mjs`, which writes the icon package, `packages/icons/src`: `catalogue.json` (each entry of the catalogue with its keywords and its motion, which the crate `comptoir-icons` of the core reads for its lexicon), `icons.ts` (the path data of `icons.json` and the typed catalogue) and `motions.css` (from `bundle.css` and `MOVES`). `pnpm check:icons` fails with the file that differs.
- `viewer.mjs`, `shot.mjs`, `canvas.mjs` and `print.mjs` write the pages described above into the folder they are given.

## Using this system

- The components are `window.Prune`, React 18 components in `project/components/bundle.js`, styled by `project/components/bundle.css` on the custom properties of `project/tokens.css`.
- On a Design canvas, load in this order after the canvas's support script: `ds/prune/tokens.css`, `ds/prune/components/bundle.css`, then `ds/prune/components/bundle.js`; and Bricolage Grotesque from Google Fonts in the artboard's helmet: `https://fonts.googleapis.com/css2?family=Bricolage+Grotesque:opsz,wght@12..96,600..800&display=swap`.
- Build a screen as one `Prune.Window` holding a `Prune.Sidebar` and a `Prune.Main` (a `Prune.Toolbar`, then a `Prune.Split` of `Prune.Content` and `Prune.Inspector`), and put overlays after `Prune.Main`. Mount real components for every control, row, card and figure; keep only layout and copy as markup, and use the tokens' custom properties for any colour or space that markup needs.
- Wrap content that is not inside a Window in an element with the class `pa`, which sets the system font and text colour.
