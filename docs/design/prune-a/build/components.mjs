// The components of Prune A: their group, their guidelines and their live preview. A preview is one
// JavaScript expression evaluated with P = window.Prune and h = React.createElement.
const box = (inner, cls = "pa-preview-row") => `h("div", { className: "pa pa-preview" }, h("div", { className: "${cls}" }, ${inner}))`;

export const COMPONENTS = [
  // ---------------- Frame ----------------
  { name: "Window", group: "Frame", height: 420, width: 1280, readme: `
The application's window: traffic lights, the sidebar column and the content column, on \`bg\` with \`radius-12\`. Every screen is one Window of 1280 by 800 points.

- Children, in order: a \`Sidebar\`, then a \`Main\`.
- \`theme\`: \`"dark"\` draws the window in the dark appearance (the tokens' second theme); leave it out for light.
- \`width\`, \`height\`: the window's size in points; 1280 by 800 by default.
- Overlays (\`Sheet\`, \`ContextMenu\`, \`CommandPalette\`, \`UndoBanner\`) go inside the Window, after \`Main\`: they are placed in the window's coordinates.
`, preview: `h(P.Window, { height: 420 }, h(P.Sidebar, { venue: "Pâtisserie exemple", current: "rec", nav: [{ id: "rec", label: "Recettes", icon: "book-open" }, { id: "ach", label: "Achats", icon: "shopping-basket" }, { id: "ren", label: "Rentabilité", icon: "trending-up" }, { id: "act", label: "Activité", icon: "history" }], status: "Assistant exemple connecté", statusDetail: "par le serveur MCP local" }), h(P.Main, null, h(P.Toolbar, { title: "Recettes", subtitle: "17 recettes, 2 à regarder" }, h(P.Button, { variant: "primary", icon: "plus" }, "Nouvelle recette")), h(P.Content, null, h("p", { className: "pa-muted", style: { margin: 0 } }, "Le contenu de l'écran."))))` },
  { name: "Sidebar", group: "Frame", height: 520, width: 240, readme: `
The plum navigation column under the traffic lights: the application's name, the venue, the four areas and, under the current area, its sub-entries; a status card at its foot.

- \`nav\`: \`[{ id, label, icon, pill?, items?: [{ id, label, count?, hue? }] }]\`. Areas are Recettes (\`book-open\`), Achats (\`shopping-basket\`), Rentabilité (\`trending-up\`), Activité (\`history\`).
- \`current\`: the id of the open area; its items show. \`currentItem\`: the id of the open sub-entry; when given, the sub-entry carries the pill instead of the area.
- \`venue\`: the venue's name under "Comptoir". \`status\`, \`statusDetail\`: the connection card at the foot.
- A sub-entry with a \`hue\` shows the category's square; \`count\` sits at the right in \`side-muted\`.
- Do not put actions in the sidebar: it navigates only.
`, preview: `h("div", { className: "pa", style: { height: 520, display: "flex" } }, h(P.Sidebar, { venue: "Pâtisserie exemple", current: "rec", currentItem: "tar", nav: [{ id: "rec", label: "Recettes", icon: "book-open", items: [{ id: "watch", label: "À regarder", count: 2, hue: "signal" }, { id: "tar", label: "Tartes et flans", count: 4, hue: "gold" }, { id: "bis", label: "Biscuits", count: 4, hue: "amber" }, { id: "cho", label: "Choux", count: 3, hue: "copper" }] }, { id: "ach", label: "Achats", icon: "shopping-basket" }, { id: "ren", label: "Rentabilité", icon: "trending-up" }, { id: "act", label: "Activité", icon: "history", pill: 1 }], status: "Assistant exemple connecté", statusDetail: "par le serveur MCP local" }))` },
  { name: "Main", group: "Frame", height: 120, readme: `
The content column of the Window: a \`Toolbar\` first, then a \`Split\` (content and inspector) or a \`Content\` alone.
`, preview: box(`h("div", { style: { width: "100%", height: 88, border: "1px dashed var(--line-strong)", borderRadius: 10 } }, h(P.Main, null, h(P.Toolbar, { title: "Fournisseurs", subtitle: "6 fournisseurs" })))`) },
  { name: "Toolbar", group: "Frame", height: 200, width: 1048, readme: `
The unified toolbar: 52 points high, its title on the content's left line (\`space-24\`), the actions at the right, a hairline under it.

- \`title\`, \`subtitle\`: the screen or object, in \`title-window\` and \`caption\`.
- \`history\`: shows back and forward, as the Finder, for a page reached from a list (a recipe, an article). \`forward\`: forward is enabled.
- \`hue\`: the category's colour, as a small square before the subtitle. \`icon\` with it: the object's own icon in a 32-point badge before the title (a recipe's tartelette, an article's lemon), in place of the square.
- Children: the actions, from the least to the most important, left to right. Group them with \`ToolbarSeparator\`. One primary button at most, last.
`, preview: `h("div", { className: "pa pa-preview pa-preview-col" }, h("div", { className: "pa-main", style: { border: "1px solid var(--line)", borderRadius: 10 } }, h(P.Toolbar, { title: "Recettes", subtitle: "17 recettes, 2 à regarder" }, h(P.PopUpButton, { label: "Marge sur", value: "Salon de thé" }), h(P.SearchField, { placeholder: "Chercher une recette", shortcut: "⌘F" }), h(P.Button, { variant: "primary", icon: "plus" }, "Nouvelle recette"))), h("div", { className: "pa-main", style: { border: "1px solid var(--line)", borderRadius: 10 } }, h(P.Toolbar, { history: true, title: "Tartelette citron meringuée", subtitle: "Tartes et flans, 12 pièces par fournée, vendue sur 3 canaux", hue: "gold" }, h(P.Segmented, { items: ["Fiche technique", "Édition"], selected: 1 }), h(P.ToolbarSeparator), h(P.Button, { pressed: true, icon: "hand" }, "Main d'oeuvre"), h(P.IconButton, { icon: "ellipsis", label: "Plus", variant: "default" }))))` },
  { name: "Split", group: "Frame", height: 120, readme: `
Lays a \`Content\` and an \`Inspector\` side by side under the toolbar. Children: a \`Content\`, then an \`Inspector\`.
`, preview: box(`h("div", { style: { width: "100%", height: 88, display: "flex", border: "1px solid var(--line)", borderRadius: 10, overflow: "hidden" } }, h(P.Split, null, h(P.Content, { padding: "16px 24px" }, "Contenu"), h("aside", { className: "pa-inspector", style: { width: 200, padding: "16px 24px" } }, "Inspecteur")))`) },
  { name: "Content", group: "Frame", height: 120, readme: `
The scrolling content of a screen, padded \`space-24\` on every side but the foot (\`space-48\`), its sections \`space-32\` apart. Children: \`Section\`s, or one \`EmptyState\`.
`, preview: box(`h("div", { style: { width: "100%", border: "1px dashed var(--line-strong)", borderRadius: 10 } }, h(P.Content, { padding: "16px 24px" }, h(P.SectionHeader, { title: "Composants", meta: "5" })))`) },
  { name: "Inspector", group: "Frame", height: 360, width: 400, readme: `
The right column of a screen that has an object in view: 352 points on \`surface\`, a hairline on its left, padded \`space-24\`. Children: an optional \`InspectorHeader\`, then \`InspectorSection\`s, \`space-24\` apart with a hairline between them.
`, preview: `h("div", { className: "pa", style: { display: "flex", height: 360 } }, h(P.Inspector, null, h(P.InspectorHeader, { hue: "green", icon: "leaf", title: "Beurre doux 82 %", tags: ["Ingrédient", "En grammes", "6 recettes"] }), h(P.InspectorSection, { title: "Prix de l'offre retenue" }, h(P.Figure, { value: "9,40 €", unit: "/ kg" }))))` },
  { name: "InspectorSection", group: "Frame", height: 220, width: 400, readme: `
One part of the inspector: a title (\`title-section\`) with its meta, then its content. \`title\`, \`meta\`; children are the content. A section without a title holds an \`InspectorHeader\` or a lone figure.
`, preview: `h("div", { className: "pa", style: { display: "flex", height: 220 } }, h(P.Inspector, null, h(P.InspectorSection, { title: "Coût horaire de l'atelier", meta: "au 1er déc. 2026" }, h(P.Figure, { value: "9,00 €", unit: "de l'heure" }), h("p", { className: "pa-isec-text" }, "1 035 € de charges fixes par mois ÷ 115 h de production."))))` },
  { name: "InspectorHeader", group: "Frame", height: 110, width: 400, readme: `
The object an inspector shows: its badge at 48 points, its name in \`title-inspector\`, a subtitle or a few tags. \`hue\`, \`icon\`, \`title\`, \`subtitle\`, \`tags\` (strings), \`badgeSize\`.
`, preview: `h("div", { className: "pa", style: { display: "flex" } }, h(P.Inspector, null, h(P.InspectorHeader, { hue: "slate", icon: "truck", title: "Grossiste exemple", subtitle: "6 offres" })))` },
  { name: "Actions", group: "Frame", height: 80, readme: `
A row of buttons that ends a form or a sheet, aligned to the right (\`align="start"\` to the left), \`space-12\` under what it closes. The primary button is last.
`, preview: box(`h("div", { style: { width: 360 } }, h(P.Actions, null, h(P.Button, null, "Annuler"), h(P.Button, { variant: "primary" }, "Enregistrer")))`) },

  // ---------------- Actions ----------------
  { name: "Button", group: "Actions", height: 110, readme: `
A push button, 28 points high (22 in \`size="small"\`), \`radius-6\`, its label in \`body-strong\`.

- \`variant\`: \`default\` (white with a \`line-strong\` border), \`primary\` (\`accent\`, one per view, last in its row), \`danger\` (\`bad\`, in a confirmation only), \`plain\` (no border, for a quiet action in a row).
- \`pressed\`: a toggle that is on (\`selected\` ground, its icon in \`raspberry\`), as "Main d'oeuvre" in a recipe's toolbar.
- \`icon\`: a Lucide name, before the label. Labels are verbs or what the button makes: "Nouvelle recette", "Enregistrer".
`, preview: `h("div", { className: "pa pa-preview pa-preview-col" }, h("div", { className: "pa-preview-row" }, h(P.Button, null, "Annuler"), h(P.Button, { variant: "primary", icon: "plus" }, "Nouvelle recette"), h(P.Button, { icon: "printer" }, "Imprimer"), h(P.Button, { pressed: true, icon: "hand" }, "Main d'oeuvre"), h(P.Button, { variant: "danger" }, "Supprimer"), h(P.Button, { variant: "plain" }, "Plus tard")), h("div", { className: "pa-preview-row" }, h(P.Button, { size: "small" }, "Donner un prix"), h(P.Button, { size: "small", icon: "plus" }, "Ajouter une offre"), h(P.Button, { size: "small", variant: "primary" }, "Valider")))` },
  { name: "IconButton", group: "Actions", height: 80, readme: `
A button that is an icon alone, square (28 or 22 points). \`icon\`, \`label\` (required: the accessible name and the tooltip), \`variant\` (\`plain\` by default, \`default\` with a border), \`size\`, \`dim\` (an unavailable direction, as forward with no history).
`, preview: box(`h(P.IconButton, { icon: "chevron-left", label: "Précédent" }), h(P.IconButton, { icon: "chevron-right", label: "Suivant", dim: true }), h(P.IconButton, { icon: "ellipsis", label: "Plus", variant: "default" }), h(P.IconButton, { icon: "trash-2", label: "Retirer" }), h(P.IconButton, { icon: "trash-2", label: "Retirer", size: "small" })`) },
  { name: "Segmented", group: "Actions", height: 110, readme: `
A segmented control drawn as macOS draws it: a \`track\` and a raised \`track-thumb\` under the chosen segment. One look everywhere, toolbar or form. As wide as its segments, inline: never stretched to the width of its field or column.

- \`items\`: strings, or \`{ label, icon }\`. \`selected\`: the chosen index. \`size\`: \`small\` inside a section head. \`label\`: the group's accessible name.
- Two to four segments that switch a view or pick one value. More than four: a \`PopUpButton\`.
`, preview: `h("div", { className: "pa pa-preview pa-preview-col" }, h("div", { className: "pa-preview-row" }, h(P.Segmented, { items: ["Fiche technique", "Édition"], selected: 1 }), h(P.Segmented, { items: ["Tout", "Ce poste", "Assistant exemple", "Système"] })), h("div", { className: "pa-preview-row" }, h(P.Segmented, { size: "small", items: [{ label: "Avec main d'oeuvre", icon: "hand" }, "Sans"] })))` },
  { name: "ToolbarSeparator", group: "Actions", height: 70, readme: `
A short vertical hairline between two groups of toolbar actions (a view switch, then the actions on the object).
`, preview: box(`h(P.Segmented, { items: ["Fiche technique", "Édition"] }), h(P.ToolbarSeparator), h(P.Button, { icon: "printer" }, "Imprimer")`) },

  // ---------------- Inputs ----------------
  { name: "SearchField", group: "Inputs", height: 70, readme: `
The toolbar's search: a magnifier, the placeholder in \`muted\`, the shortcut at its end. \`placeholder\`, \`value\`, \`shortcut\` ("⌘F"), \`width\` (220 by default).
`, preview: box(`h(P.SearchField, { placeholder: "Chercher une recette", shortcut: "⌘F" }), h(P.SearchField, { placeholder: "Chercher", width: 160 })`) },
  { name: "PopUpButton", group: "Inputs", height: 70, readme: `
A native pop-up button: a label in \`muted\`, the chosen value, the up-down chevrons. \`label\`, \`value\`, \`icon\`, \`width\`, \`fill\`. As wide as its value, inline, by default. \`fill\` stretches it to its field, where it sits in a row of fields beside text fields that fill theirs, or in a table column, so the row lines up; never in a toolbar, never alone in a column of fields, never beside a text field in one field. For a choice among more than four, or a long list (suppliers, time zones).
`, preview: box(`h(P.PopUpButton, { label: "Marge sur", value: "Salon de thé" }), h(P.PopUpButton, { value: "Tous les types" }), h(P.PopUpButton, { icon: "flame", value: "Four ventilé", width: 200 }), h("div", { style: { width: 220 } }, h(P.PopUpButton, { value: "Laiterie exemple", fill: true }))`) },
  { name: "TextField", group: "Inputs", height: 70, readme: `
A text field, 28 points, \`line-strong\` border. \`value\` (none shows \`placeholder\` in \`muted\`), \`align="end"\` for amounts and durations, \`numeric\` (tabular figures), \`focused\` (the \`accent\` border and its \`selected\` ring), \`width\`. Wrap it in a \`Field\` for its label.
`, preview: box(`h(P.TextField, { value: "Pâtisserie exemple", width: 200 }), h(P.TextField, { placeholder: "min", align: "end", width: 90 }), h(P.TextField, { value: "4,80 €", align: "end", numeric: true, width: 90 }), h(P.TextField, { value: "Crème fraîche épaisse", focused: true, width: 200 })`) },
  { name: "Field", group: "Inputs", height: 100, readme: `
A label in \`label\` style above its control, \`space-6\` apart, and an optional hint under it. \`label\`, \`hint\`, \`span\` (columns of a \`FieldGrid\`); the child is the control.
`, preview: box(`h("div", { style: { width: 280 } }, h(P.Field, { label: "Fuseau horaire", hint: "Il dit quel jour on est." }, h(P.PopUpButton, { icon: "globe", value: "Europe/Paris, heure de Paris" })))`) },
  { name: "FieldGrid", group: "Inputs", height: 100, readme: `
Lays \`Field\`s on a grid, \`space-12\` apart. \`columns\`: a CSS track list ("1fr 1fr", "1.3fr 1fr 1fr 1fr"); one column by default. \`align\`: "end" to line up a button with the fields.
`, preview: box(`h("div", { style: { width: 420 } }, h(P.FieldGrid, { columns: "1fr 1fr" }, h(P.Field, { label: "À partir du" }, h(P.TextField, { value: "30 nov. 2026", numeric: true })), h(P.Field, { label: "Nouveau prix HT" }, h(P.TextField, { placeholder: "0,00 €", align: "end" }))))`) },
  { name: "Stepper", group: "Inputs", height: 70, readme: `
A quantity with minus and plus, in a pill, for a component of a recipe. \`value\`: the quantity with its unit ("600 g").
`, preview: box(`h(P.Stepper, { value: "600 g" }), h(P.Stepper, { value: "1 pièce" })`) },
  { name: "Chip", group: "Inputs", height: 70, readme: `
A filter chip: a pill with an optional badge, round so its curve follows the pill's, and a count. \`selected\` fills it with \`accent\`. \`hue\`, \`icon\`, \`count\`; the child is the label. In Prune A the sidebar filters, so chips are rare; keep them for a filter the sidebar does not hold.
`, preview: box(`h(P.Chip, { selected: true, count: 17 }, "Toutes"), h(P.Chip, { hue: "signal", icon: "triangle-alert", count: 2 }, "À regarder"), h(P.Chip, { hue: "gold", icon: "tarte", count: 4 }, "Tartes et flans")`) },

  // ---------------- Marks ----------------
  { name: "Icon", group: "Marks", height: 110, readme: `
An icon of \`icons.json\`, the data of the application's icon package (packages/icons): Lucide's or Comptoir's own, stroke 1.75, \`currentColor\`. \`name\` (one of \`Prune.iconNames\`), \`size\` (16 by default), \`label\` (only when the icon alone carries meaning). Areas: \`book-open\`, \`shopping-basket\`, \`trending-up\`, \`history\`. Categories: \`citrus\`, \`cookie\`, \`egg\`, \`cake-slice\`, \`layers\`. Types: \`leaf\`, \`package\`, \`coffee\`.
`, preview: `h("div", { className: "pa pa-preview pa-preview-row", style: { color: "var(--fg)" } }, window.Prune.iconNames.map(function (n) { return h("span", { key: n, title: n }, h(P.Icon, { name: n, size: 20 })); }))` },
  { name: "Badge", group: "Marks", height: 90, readme: `
A coloured square with an icon: what a thing is (a category, a type of article, a channel, an actor). \`hue\` (a hue of the palette), \`icon\`, \`size\` (32 in a row, 24 in a head, 44 to 48 for the object of an inspector or a sheet), \`label\` when it stands alone, \`round\` inside a pill (a Chip draws it so).

| What | hue | icon |
| --- | --- | --- |
| Tartes et flans | gold | tarte |
| Biscuits | amber | cookie |
| Choux | copper | chou |
| Entremets | rose | entremets |
| Bases | lavender | layers |
| Ingrédient | green | leaf |
| Emballage | blue | package |
| Revendu tel quel | copper | coffee |
| Fournisseur | slate | truck |
| À regarder | signal | triangle-alert |
| Assistant | blue | bot |
| Ce poste | slate | user |
| Système | grey | cpu |
`, preview: box(`["gold:citrus", "amber:cookie", "copper:egg", "rose:cake-slice", "lavender:layers", "green:leaf", "blue:package", "slate:truck", "signal:triangle-alert", "grey:cpu", "red:trash-2"].map(function (x, i) { var a = x.split(":"); return h(P.Badge, { key: i, hue: a[0], icon: a[1], size: 32 + (i % 3) * 8 }); })`) },
  { name: "Tag", group: "Marks", height: 70, readme: `
A small pill that qualifies (a step's time, an article's unit). \`icon\`, \`tone\`: \`neutral\` (\`selected\` ground), \`warn\` (something is missing), \`outline\` (an invitation, "Ajouter un temps").
`, preview: box(`h(P.Tag, { icon: "hand" }, "Travail 15 min"), h(P.Tag, { icon: "flame" }, "Four ventilé 25 min"), h(P.Tag, null, "Main d'oeuvre 5,00 €"), h(P.Tag, { icon: "triangle-alert", tone: "warn" }, "Four à sole 35 min, non relié"), h(P.Tag, { tone: "outline" }, "Ajouter un temps")`) },
  { name: "Rate", group: "Marks", height: 70, readme: `
A margin rate or a short state, bold, in a pill of its tone's soft colour. \`tone\`: \`good\` (at or above target), \`warn\` (within five points under, or incomplete), \`bad\` (further under), none for a count ("6 offres").
`, preview: box(`h(P.Rate, { tone: "good" }, "52,1 %"), h(P.Rate, { tone: "warn" }, "incomplet"), h(P.Rate, { tone: "bad" }, "31,2 %"), h(P.Rate, null, "6 offres"), h(P.Rate, { tone: "good" }, "Retenue")`) },
  { name: "MarginBar", group: "Marks", height: 90, readme: `
A margin against its target: a bar filled to the value in its tone, a tick at the target. \`value\`, \`target\`, \`max\` (70 by default), \`tone\` (\`good\`, \`warn\`, \`bad\`, \`signal\` for a share of use), \`label\`.
`, preview: `h("div", { className: "pa pa-preview pa-preview-col", style: { width: 320 } }, h(P.MarginBar, { value: 52.1, target: 40, tone: "good" }), h(P.MarginBar, { value: 37, target: 40, tone: "warn" }), h(P.MarginBar, { value: 31.2, target: 40, tone: "bad" }))` },
  { name: "CostStack", group: "Marks", height: 60, readme: `
The parts of a full cost side by side: \`parts\` = \`[{ share, colour }]\`, \`colour\` a token name (\`seg-1\` material, \`seg-2\` labour, \`seg-3\` energy, \`seg-4\` the workshop). Always followed by \`Lines\` with the same swatches, which say the figures.
`, preview: `h("div", { className: "pa pa-preview", style: { width: 320 } }, h(P.CostStack, { parts: [{ share: 21.4, colour: "seg-1" }, { share: 53.5, colour: "seg-2" }, { share: 1.2, colour: "seg-3" }, { share: 24, colour: "seg-4" }] }))` },
  { name: "Figure", group: "Marks", height: 90, readme: `
The one figure that answers the section: in \`figure-xl\` (\`size="medium"\`: \`figure-l\`) with its unit in \`muted\`. \`value\`, \`unit\`.
`, preview: box(`h(P.Figure, { value: "3,74 €", unit: "par pièce" }), h(P.Figure, { value: "115 h", unit: "par mois en moyenne", size: "medium" })`) },
  { name: "Kbd", group: "Marks", height: 60, readme: `
A key cap for a shortcut: \`micro\` size, a hairline border. The child is the shortcut, written with the Mac's symbols (⌘ ⇧ ⌥ ⏎ ⌫).
`, preview: box(`h(P.Kbd, null, "⌘F"), h(P.Kbd, null, "⇧⌘A"), h(P.Kbd, null, "⌘Z"), h(P.Kbd, null, "Échap")`) },

  // ---------------- Content ----------------
  { name: "Section", group: "Content", height: 160, readme: `
A block of the content: a \`SectionHeader\`, then its body (a \`List\`, a \`Table\`, a card grid, a \`Callout\`). Sections follow each other \`space-32\` apart inside \`Content\`.
`, preview: `h("div", { className: "pa pa-preview", style: { width: 560 } }, h(P.Section, null, h(P.SectionHeader, { title: "Composants", meta: "5" }), h(P.List, null, h(P.ListRow, { hue: "lavender", icon: "layers", title: "Crème citron", subtitle: "Recette, base", value: "6,15 €" }))))` },
  { name: "SectionHeader", group: "Content", height: 110, readme: `
A section's title in \`title-section\`, its meta in \`caption\`, and actions at the right (children). \`title\`, \`meta\`, \`hue\` and \`icon\` for a group of the recipe list.
`, preview: `h("div", { className: "pa pa-preview pa-preview-col", style: { width: 560 } }, h(P.SectionHeader, { title: "Étapes", meta: "6, avec 40 min de travail, 25 min de four et 2 h de repos" }), h(P.SectionHeader, { hue: "gold", icon: "citrus", title: "Tartes et flans", meta: "4 recettes" }), h(P.SectionHeader, { title: "Le travail" }, h(P.Button, { size: "small" }, "Changer à partir d'une date")))` },
  { name: "List", group: "Content", height: 200, readme: `
A list of rows on \`surface\`, \`radius-10\`, a hairline around and between rows. Children: \`ListRow\`, \`StepRow\`, \`EventRow\`, \`ListAddRow\` last. \`accent\`: a \`raspberry\` border, for what waits on the person (a request to validate).
`, preview: `h("div", { className: "pa pa-preview", style: { width: 560 } }, h(P.List, null, h(P.ListRow, { hue: "slate", icon: "truck", title: "Grossiste exemple", subtitle: "Livraison le mardi et le vendredi", selected: true }, h(P.Rate, null, "6 offres")), h(P.ListRow, { hue: "slate", icon: "truck", title: "Laiterie exemple", subtitle: "Minimum de commande : 60 €" }, h(P.Rate, null, "3 offres")), h(P.ListAddRow, null, "Ajouter un fournisseur")))` },
  { name: "ListRow", group: "Content", height: 260, readme: `
A row: a badge (\`hue\`, \`icon\`, \`badgeSize\`) or a step's \`number\`, a title in \`body-strong\` and a subtitle in \`caption\`, then trailing controls (children) and a \`value\` at the right in tabular figures.

- \`selected\`: the object open in the inspector (\`selected\` ground). \`flagged\`: a \`bad\` mark on the left edge, under its target.
- \`subtitleTone\`, \`valueTone\`: \`warn\` for what is missing. \`figure\`: the value in \`figure-m\`, a quantity to weigh on a technical sheet. \`top\`: align to the top, for rows that wrap. \`sunken\`: a row that adds, on \`surface-sunken\`.
- Rows are at least 56 points high, padded \`space-12\` by \`space-16\`, \`space-12\` between their parts.
`, preview: `h("div", { className: "pa pa-preview", style: { width: 640 } }, h(P.List, null, h(P.ListRow, { hue: "lavender", icon: "layers", title: "Crème citron", subtitle: "Recette, base", value: "6,15 €" }, h(P.Stepper, { value: "600 g" }), h(P.IconButton, { icon: "trash-2", label: "Retirer" })), h(P.ListRow, { hue: "green", icon: "leaf", title: "Purée de framboise", subtitle: "Ingrédient, aucune offre", subtitleTone: "warn", value: "manque", valueTone: "warn" }, h(P.Stepper, { value: "400 g" }), h(P.IconButton, { icon: "trash-2", label: "Retirer" })), h(P.ListAddRow, { icon: "search", shortcut: "⇧⌘A" }, "Ajouter un article ou une recette")))` },
  { name: "ListAddRow", group: "Content", height: 90, readme: `
The last row of a list, which adds to it: an icon (\`plus\` or \`search\` when it searches what to add), the invitation in \`muted\`, its shortcut. \`icon\`, \`shortcut\`; the child is the invitation.
`, preview: `h("div", { className: "pa pa-preview", style: { width: 560 } }, h(P.List, null, h(P.ListAddRow, { shortcut: "⇧⌘E" }, "Ajouter une étape")))` },
  { name: "ListFormRow", group: "Content", height: 110, readme: `
The last row of a list that adds with a small form inline, on \`surface-sunken\`: children are a \`FieldGrid\` whose last cell is the primary button.
`, preview: `h("div", { className: "pa pa-preview", style: { width: 640 } }, h(P.List, null, h(P.ListFormRow, null, h("div", { style: { flex: 1 } }, h(P.FieldGrid, { columns: "2fr 1fr 1fr auto", align: "end" }, h(P.Field, { label: "Nouvel appareil" }, h(P.TextField, { placeholder: "Nom" })), h(P.Field, { label: "Puissance" }, h(P.TextField, { placeholder: "kW", align: "end" })), h(P.Field, { label: "Utilisation" }, h(P.TextField, { value: "100 %", align: "end" })), h(P.Button, { variant: "primary" }, "Ajouter"))))))` },
  { name: "RequestRow", group: "Content", height: 150, readme: `
A request that waits on the person (an assistant's proposal): the actor's badge, "who verb what", the whole detail on as many lines as it needs, and its two answers. Put it alone in a \`List\` with \`accent\`. \`hue\`, \`icon\`, \`actor\`, \`verb\`, \`object\`, \`detail\`; children are the buttons, the refusal first.
`, preview: `h("div", { className: "pa pa-preview", style: { width: 640 } }, h(P.List, { accent: true }, h(P.RequestRow, { hue: "blue", icon: "bot", actor: "Assistant exemple", verb: "propose de changer le prix de", object: "Farine T55", detail: "Minoterie exemple, sac de 25 kg : 0,92 € devient 0,98 € le kg, à partir du 1er déc." }, h(P.Button, { size: "small" }, "Refuser"), h(P.Button, { size: "small", variant: "primary" }, "Valider"))))` },
  { name: "Change", group: "Content", height: 70, readme: `
A value that changed: the old one struck through in \`muted\`, an arrow, the new one in bold, in its tone when it is a margin. \`before\`, \`after\`, \`tone\`.
`, preview: box(`h(P.Change, { before: "550 g", after: "600 g" }), h(P.Change, { before: "43,9 %", after: "40,3 %", tone: "good" }), h(P.Change, { before: "16,5 %", after: "11,9 %", tone: "bad" })`) },
  { name: "Panel", group: "Content", height: 140, readme: `
A block of settings or figures on \`surface\`, padded \`space-20\`, as a list without rows. Children: \`FieldGrid\`, \`Figure\`, \`Lines\`, \`Text\`.
`, preview: `h("div", { className: "pa pa-preview", style: { width: 480 } }, h(P.Panel, null, h(P.FieldGrid, { columns: "1fr 1fr" }, h(P.Field, { label: "Nom" }, h(P.TextField, { value: "Marché" })), h(P.Field, { label: "TVA par défaut" }, h(P.TextField, { value: "5,5 %", numeric: true })))))` },
  { name: "Text", group: "Content", height: 90, readme: `
A paragraph of the interface, at \`body\` with a 20-point line, or \`size="small"\` (\`caption\` size, 19-point line). \`tone="muted"\` for an explanation under a figure or a form.
`, preview: `h("div", { className: "pa pa-preview pa-preview-col", style: { width: 420 } }, h(P.Text, null, "Puissance × durée de l'étape × utilisation × prix du kWh."), h(P.Text, { tone: "muted", size: "small" }, "Seuls les appareils principaux sont ici ; le reste de l'électricité est dans les charges fixes."))` },
  { name: "EventRow", group: "Content", height: 140, readme: `
A line of the activity: the actor's badge, "who verb what" with the actor and the object in \`body-strong\`, the detail in \`caption\`, the time at the right. \`hue\`, \`icon\`, \`actor\`, \`verb\`, \`object\`, \`detail\`, \`time\`, \`selected\`.
`, preview: `h("div", { className: "pa pa-preview", style: { width: 640 } }, h(P.List, null, h(P.EventRow, { hue: "blue", icon: "bot", actor: "Assistant exemple", verb: "a ajouté un prix à", object: "Beurre doux 82 %", detail: "Laiterie exemple, plaque de 1 kg : 9,10 € devient 9,40 €.", time: "14:12" }), h(P.EventRow, { hue: "slate", icon: "user", actor: "Ce poste", verb: "a modifié", object: "Tartelette citron meringuée", detail: "Crème citron : 550 g devient 600 g.", time: "11:32", selected: true })))` },
  { name: "RecipeCard", group: "Content", height: 200, readme: `
A recipe in the list: a 3-point stripe of its category's hue, its name on two lines at most, its batch and its rate, its cost per unit in \`figure-m\`, and its margin bar against the target of the chosen channel. A base shows where it is used; an incomplete recipe says what is missing.

\`hue\`, \`icon\` (the recipe's own, from the catalogue: a tartelette, a madeleine), \`name\`, \`batch\`, \`cost\`, \`unit\`, \`rate\`, \`tone\`, \`margin\`, \`target\`; or \`foot\` and \`footTone\` in place of the bar. Laid four to a row in a \`CardGrid\`. Hovering the card moves its icon.
`, preview: `h("div", { className: "pa pa-preview", style: { width: 780 } }, h(P.CardGrid, { columns: 3 }, h(P.RecipeCard, { hue: "gold", icon: "tartelette", name: "Tartelette citron meringuée", batch: "12 pièces", cost: "3,74 €", unit: "pièce", rate: "40,3 %", tone: "good", margin: 40.3, target: 40 }), h(P.RecipeCard, { hue: "rose", name: "Entremets framboise pistache", batch: "2 entremets", cost: "21,40 €", unit: "entremets", rate: "incomplet", tone: "warn", foot: "Au moins : la purée de framboise n'a pas de prix", footTone: "warn" }), h(P.RecipeCard, { hue: "lavender", name: "Pâte sucrée", batch: "1,2 kg", cost: "4,61 €", unit: "kg", foot: "Sert dans 3 recettes" })))` },
  { name: "IconTile", group: "Marks", height: 170, readme: `
One icon of the catalogue in its badge, with its French name and its key: \`icon\`, \`hue\`, \`label\`, \`size\` (48). Laid in an \`IconGrid\` (eight to a row, \`columns\` to change it). Hovering a tile plays the icon's motion.

The catalogue (\`project/README.md\`, Iconography) gives every icon a hue and a motion: **hop** for what is baked, **sway** for what grows, **tilt** for what is weighed, **shake** for what is handled, **pop** for what is served or wrapped. An icon plays its motion when its badge, or the row, card or tile holding it, is hovered; never on its own, never in a loop, and not at all when the system asks for reduced motion.
`, preview: `h("div", { className: "pa pa-preview", style: { width: 640 } }, h(P.IconGrid, { columns: 5 }, h(P.IconTile, { icon: "tartelette", hue: "gold", label: "Tartelette" }), h(P.IconTile, { icon: "citron", hue: "gold", label: "Citron" }), h(P.IconTile, { icon: "beurre", hue: "gold", label: "Beurre" }), h(P.IconTile, { icon: "fouet", hue: "slate", label: "Fouet" }), h(P.IconTile, { icon: "theiere", hue: "green", label: "Théière" })))` },
  { name: "IconGrid", group: "Marks", height: 170, readme: `
Lays \`IconTile\`s eight to a row, \`space-8\` apart; \`columns\` to change it.
`, preview: `h("div", { className: "pa pa-preview", style: { width: 640 } }, h(P.IconGrid, { columns: 5 }, h(P.IconTile, { icon: "madeleine", hue: "amber", label: "Madeleine" }), h(P.IconTile, { icon: "framboise", hue: "rose", label: "Framboise" }), h(P.IconTile, { icon: "chocolat", hue: "copper", label: "Chocolat" }), h(P.IconTile, { icon: "poche", hue: "slate", label: "Poche à douille" }), h(P.IconTile, { icon: "boite", hue: "blue", label: "Boîte à pâtisserie" })))` },
  { name: "CardGrid", group: "Content", height: 120, readme: `
Lays cards four to a row (\`columns\` to change it), \`space-16\` apart.
`, preview: `h("div", { className: "pa pa-preview", style: { width: 520 } }, h(P.CardGrid, { columns: 2 }, h(P.RecipeCard, { hue: "amber", name: "Sablé breton", batch: "40 pièces", cost: "0,38 €", unit: "pièce", rate: "64,8 %", tone: "good", margin: 64.8, target: 40 }), h(P.RecipeCard, { hue: "copper", name: "Paris-brest individuel", batch: "10 pièces", cost: "2,88 €", unit: "pièce", rate: "31,2 %", tone: "bad", margin: 31.2, target: 40 })))` },
  { name: "ChannelCard", group: "Content", height: 420, readme: `
A recipe on one channel: the channel's badge and target, the selling price with tax, the lines down to the full cost, and the margin card in its tone with the bar and one sentence that says what to do.

\`hue\`, \`icon\`, \`name\`, \`target\`, \`price\`, \`lines\` (\`[[label, value]]\`), \`total\`, \`margin\`, \`rate\`, \`rateValue\`, \`targetValue\`, \`tone\`, \`note\`. A channel the recipe is not sold on: \`empty\` (the sentence) and \`action\`. Laid two to a row in a \`ChannelGrid\`.
`, preview: `h("div", { className: "pa pa-preview", style: { width: 680 } }, h(P.ChannelGrid, null, h(P.ChannelCard, { hue: "copper", icon: "coffee", name: "Salon de thé", target: "Objectif 40 %", price: "6,90 €", lines: [["TVA", "10 %"], ["Prix hors taxes", "6,27 €"], ["Coût de la recette", "3,74 €"], ["Emballage", "aucun"], ["Forfait du canal", "aucun"]], total: "3,74 €", margin: "2,53 €", rate: "40,3 %", rateValue: 40.3, targetValue: 40, tone: "good", note: "À l'objectif de 40 % dès 6,87 € TTC." }), h(P.ChannelCard, { hue: "lavender", icon: "calendar", name: "Événement", target: "Objectif 40 %", empty: "Pas vendue sur ce canal.", action: "Lui donner un prix" })))` },
  { name: "ChannelGrid", group: "Content", height: 80, readme: `
Lays \`ChannelCard\`s two to a row, \`space-16\` apart.
`, preview: box(`h("span", { className: "pa-muted" }, "Voir ChannelCard.")`) },
  { name: "Lines", group: "Content", height: 200, readme: `
Figures one under the other, a label at the left and the value at the right, a total under a hairline. Children: \`Line\`s.
`, preview: `h("div", { className: "pa pa-preview", style: { width: 320 } }, h(P.Lines, null, h(P.Line, { swatch: "seg-1", label: "Matière", detail: "9,60 € la fournée", value: "0,80 €" }), h(P.Line, { swatch: "seg-2", label: "Main d'oeuvre", detail: "1 h 12 de travail à 20,00 € de l'heure", value: "2,00 €" }), h(P.Line, { label: "Par pièce", value: "3,74 €", total: true })))` },
  { name: "Line", group: "Content", height: 160, readme: `
One figure of \`Lines\`. \`label\`, \`detail\` (a caption under the label; \`detailTone\`), \`value\` (\`valueTone\`), \`swatch\` (a \`seg-\` token, as the \`CostStack\` above), \`total\` (bold, under a hairline), \`tight\` (inside a card), \`before\` (the old value struck through, an arrow, the new one in bold). Children go before the value (a small button).
`, preview: `h("div", { className: "pa pa-preview", style: { width: 360 } }, h(P.Lines, null, h(P.Line, { label: "Coût par pièce", before: "3,52 €", value: "3,74 €" }), h(P.Line, { label: "Marché", before: "16,5 %", value: "11,9 %", valueTone: "bad" }), h(P.Line, { label: "Purée de framboise", detail: "aucune offre, donc aucun prix", swatch: "warn" }, h(P.Button, { size: "small" }, "Donner un prix"))))` },
  { name: "Callout", group: "Content", height: 180, readme: `
A message inside the content. \`tone\`: \`warn\` (something blocks a figure: a title with its icon, then what to do) or \`info\` (a quiet explanation on \`selected\`). \`title\`, \`icon\`, \`compact\`; children are paragraphs or a row of actions.
`, preview: `h("div", { className: "pa pa-preview pa-preview-col", style: { width: 360 } }, h(P.Callout, { title: "Au moins 21,40 € par entremets" }, h("p", null, "Deux choses manquent pour un coût complet. Les marges par canal attendent qu'elles soient réglées.")), h(P.Callout, { tone: "info", compact: true }, h("p", null, "30 h par semaine × 46 semaines travaillées ÷ 12 mois.")))` },
  { name: "Table", group: "Content", height: 220, readme: `
A table on \`surface\` with a sunken head in \`label\` style. Its rows are data, so that nothing but rows stands inside the table.

- \`columns\`: strings or \`{ label, align: "end", width }\` (figures align to the end).
- \`rows\`: \`[{ selected, flagged, cells }]\`; \`flagged\` marks a row under its target with a \`bad\` edge.
- A cell is a string, or one of: \`{ name: { hue, icon, title, subtitle } }\` (the name cell, as a \`ListRow\`), \`{ offer, detail }\`, \`{ price, unit, since }\`, \`{ rate, tone }\`, \`{ figure, tone }\` (a margin rate in display type), \`{ text, tone, extra }\` (\`tone\` \`muted\`, \`good\`, \`warn\`, \`bad\`).
- \`add\`, \`addIcon\`: the row under the table that adds to it.
`, preview: `h("div", { className: "pa pa-preview", style: { width: 640 } }, h(P.Table, { columns: ["Article", "Offre retenue", { label: "Prix", align: "end" }], rows: [{ selected: true, cells: [{ name: { hue: "green", icon: "leaf", title: "Beurre doux 82 %", subtitle: "Ingrédient, 2 offres" } }, { offer: "Laiterie exemple", detail: "plaque de 1 kg" }, { price: "9,40 €", unit: "kg", since: "depuis le 12 nov." }] }, { cells: [{ name: { hue: "green", icon: "leaf", title: "Citron vert", subtitle: "Ingrédient" } }, { rate: "Aucune offre", tone: "warn" }, ""] }] }))` },
  { name: "StepRow", group: "Content", height: 300, readme: `
A step of a recipe: its grip, its number, its text, and its times as tags; a trash button at the right. \`number\`, \`text\`, \`tags\` (\`[{ icon, label, tone }]\`, none shows "Ajouter un temps"), \`selected\` (the step being edited: its editor is the children, a \`FieldGrid\`). \`reading\`: the technical sheet's step, larger, without grip or trash.
`, preview: `h("div", { className: "pa pa-preview", style: { width: 640 } }, h(P.List, null, h(P.StepRow, { number: 1, text: "Abaisser la pâte sucrée à 2,5 mm entre deux feuilles.", tags: [{ icon: "hand", label: "Travail 15 min" }, { label: "Main d'oeuvre 5,00 €" }] }), h(P.StepRow, { number: 2, selected: true, text: "Cuire à blanc à 160 °C, four ventilé." }, h(P.FieldGrid, { columns: "1fr 1.6fr 1fr" }, h(P.Field, { label: "Travail" }, h(P.TextField, { placeholder: "min", align: "end" })), h(P.Field, { label: "Appareil et durée" }, h("div", { style: { display: "flex", gap: 6 } }, h(P.PopUpButton, { icon: "flame", value: "Four ventilé" }), h(P.TextField, { value: "25 min", align: "end", width: 76 }))), h(P.Field, { label: "Repos" }, h(P.TextField, { placeholder: "min", align: "end" })))), h(P.StepRow, { number: 3, text: "Au moment de servir, zester le citron vert." })))` },
  { name: "PriceChart", group: "Content", height: 170, readme: `
The history of a price as steps, in \`raspberry\`, its values above and its dates under. \`points\` (\`[{ day, value, text, date }]\`), \`min\`, \`max\`, \`days\`, \`width\`, \`height\`, \`label\`.
`, preview: `h("div", { className: "pa pa-preview" }, h(P.PriceChart, { width: 300, height: 132, min: 8.85, max: 9.5, days: 87, label: "Le prix du beurre", points: [{ day: 0, value: 8.95, text: "8,95 €", date: "4 sept." }, { day: 28, value: 9.1, text: "9,10 €", date: "2 oct." }, { day: 69, value: 9.4, text: "9,40 €", date: "12 nov." }] }))` },
  { name: "EmptyState", group: "Content", height: 420, width: 800, readme: `
The first launch of an area: the badges of what it will hold, a title in \`title-empty\`, one sentence on where to begin, then actions and the steps to follow (children: \`Actions\`, a \`List\`). \`marks\` (\`[{ hue, icon }]\`), \`title\`, \`text\`.
`, preview: `h("div", { className: "pa pa-preview" }, h(P.EmptyState, { marks: [{ hue: "gold", icon: "citrus" }, { hue: "amber", icon: "cookie" }, { hue: "copper", icon: "egg" }, { hue: "rose", icon: "cake-slice" }, { hue: "lavender", icon: "layers" }], title: "Pas encore de recette", text: "Une recette prend son coût dans les prix des articles que tu achètes." }, h(P.Actions, null, h(P.Button, { variant: "primary", icon: "plus" }, "Nouvelle recette"), h(P.Button, { icon: "download" }, "Importer des données…"))))` },

  // ---------------- Overlays ----------------
  { name: "Sheet", group: "Overlays", height: 300, width: 700, readme: `
A sheet: a dialog that drops from under the toolbar, attached to the window, square on top and \`radius-12\` below. \`title\` (\`title-window\`), \`text\`, \`hue\` and \`icon\` for a badge (a deletion: \`red\`, \`trash-2\`), \`x\` (its left in the window, so it centres on the content column), \`width\` (460 for a confirmation, 640 for a form). Children: \`SheetPart\`s, then \`Actions\` with the cancel first and the action last.
`, preview: `h("div", { className: "pa", style: { position: "relative", height: 300, background: "var(--bg)" } }, h(P.Sheet, { x: 120, width: 460, hue: "red", icon: "trash-2", title: "Supprimer Tartelette citron meringuée ?", text: "Ses 6 étapes et ses prix sur 3 canaux partent avec elle. Édition, Annuler la remet telle quelle." }, h(P.Actions, null, h(P.Button, null, "Annuler"), h(P.Button, { variant: "danger" }, "Supprimer"))))` },
  { name: "SheetPart", group: "Overlays", height: 80, readme: `
A part of a sheet's form, \`space-20\` under what precedes it. \`divided\`: a hairline above it, for an optional part. \`label\`: its heading in \`label\` style.
`, preview: box(`h("span", { className: "pa-muted" }, "Voir Sheet et l'écran Nouvel article.")`) },
  { name: "ContextMenu", group: "Overlays", height: 260, readme: `
A native context menu: translucent, the system's blue on the highlighted item, shortcuts in \`menu-muted\`. \`items\`: \`[{ label, shortcut, highlighted }]\` or \`"-"\` for a separator; \`x\`, \`y\`: its corner in the window. Destructive items last, after a separator, with an ellipsis when they ask.
`, preview: `h("div", { className: "pa", style: { position: "relative", height: 260, background: "var(--bg)" } }, h(P.ContextMenu, { x: 16, y: 16, items: [{ label: "Ouvrir", shortcut: "⏎" }, { label: "Ouvrir dans une nouvelle fenêtre", shortcut: "⌘⏎" }, { label: "Fiche technique", shortcut: "⌘E" }, "-", { label: "Dupliquer", shortcut: "⌘D", highlighted: true }, { label: "Imprimer la fiche…", shortcut: "⌘P" }, "-", { label: "Supprimer…", shortcut: "⌘⌫" }] }))` },
  { name: "CommandPalette", group: "Overlays", height: 460, width: 900, readme: `
"Aller à" (⌘K): one field that finds a recipe, an article or a command, grouped, the first result highlighted. \`query\`, \`groups\` (\`[{ title, items: [{ hue, icon, label, detail, shortcut, highlighted }] }]\`), \`hints\` (the keys at its foot). Centred on the content column.
`, preview: `h("div", { className: "pa", style: { position: "relative", height: 460, background: "var(--bg)", "--size-sidebar": "0px" } }, h(P.CommandPalette, { query: "tar", groups: [{ title: "Recettes", items: [{ hue: "gold", icon: "citrus", label: "Tartelette citron meringuée", detail: "Ouvrir", shortcut: "⏎", highlighted: true }, { hue: "gold", icon: "citrus", label: "Tartes et flans", detail: "catégorie, 4 recettes" }] }, { title: "Commandes", items: [{ icon: "plus", label: "Nouvelle recette", shortcut: "⌘N" }] }], hints: ["↑ ↓ pour choisir", "⏎ pour ouvrir"] }))` },
  { name: "UndoBanner", group: "Overlays", height: 120, width: 700, readme: `
What was just done, and how to undo it: a plum banner at the foot of the content, its action and ⌘Z. \`icon\`, \`action\` ("Annuler"), \`shortcut\`; the child is the sentence. It keeps no time: it stays until the action is undone or the banner is closed (docs/decisions.md, "The redesign on Prune A, lot 12", P-17).
`, preview: `h("div", { className: "pa", style: { position: "relative", height: 120, background: "var(--bg)", "--size-sidebar": "0px" } }, h(P.UndoBanner, null, "Beurre doux 82 % retiré de la recette"))` },
];
