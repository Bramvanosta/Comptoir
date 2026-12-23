// The screens of milestone IA that no mockup drew (docs/tickets/28-ai-in-the-application/questions-for-bram.md,
// "Missing mockups"), drawn after Bram's answers of 2026-12-23 (decisions.md, "Bram's answers on the tickets of IA")
// with the components and the words of their neighbours: the AI_SCREENS of screens.mjs, the forecast of
// screens-m4.mjs, AL's screens of screens-al.mjs, the reading of a photo as IA1 built it (recipe-photo-sheet.tsx)
// and Réglages, Assistant as CPT-38 built it. A block of the canvas page "En cours" (in-progress.mjs) until Bram
// validates it. Rows: [key, title, build, note]. Example data only: the station of the example data set, the
// forecast of EXAMPLE.
import { X, T, B, NAV, sec, isec, field, tf, screen, scrRec, scrPage, recipeActions, COMP, STEPS, compList, channels, stepList, costPanel, ev, glyph, srow, sgroup, toggle, label } from "./screens.mjs";
import { labelPhoto, askToolbar } from "./screens.mjs";
import { A, ALG, posterMini } from "./ideas-labo.mjs";
import { onLabelTab, printSheet } from "./screens-al.mjs";
import { settingsWindow, spart, LEAVES } from "./proposals-rc3-2.mjs";
import { forecast, EXAMPLE } from "./screens-m4.mjs";

const SHEET_X = 232 + 34, SHEET_W = 980;
const hint = (text, style = {}) => T("span", { className: "pa-hint", style }, text);
const CAP = "Le plafond du mois est atteint (10,00 $). Change-le dans les Réglages.";

// ---------- the states every use shares ----------
// a reading under way, as the reading of a photo says it (IA1): the spinner, what is read, how long
const reading = (title, text, height = 240) => T("div", { style: { minHeight: height, display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center", gap: 8, textAlign: "center" } },
  T("span", { style: { display: "flex", color: "var(--muted)" } }, X("Icon", { name: "loader-circle", size: 28 })),
  T("b", { className: "pa-display", style: { fontSize: 17, lineHeight: "22px" } }, title),
  hint(text, { maxWidth: 400 }));
// a failure in the core's words: what happened, then what to do, and the gestures that follow
const failed = (title, text, buttons, height = 240) => T("div", { style: { minHeight: height, display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center", gap: 8, textAlign: "center" } },
  T("span", { style: { display: "flex", color: "var(--warn)" } }, X("Icon", { name: "triangle-alert", size: 28 })),
  T("b", { className: "pa-display", style: { fontSize: 17, lineHeight: "22px" } }, title),
  hint(text, { maxWidth: 400 }),
  T("div", { style: { display: "flex", gap: 8, marginTop: 8 } }, buttons));
// a field of several lines, for a text pasted or typed
const area = (text, placeholder, { focused, height = 200, dim } = {}) => T("div", { style: { minHeight: height, boxSizing: "border-box", padding: "10px 12px", border: `1px solid ${focused ? "var(--accent)" : "var(--line-strong)"}`, borderRadius: 8, background: "var(--surface)", fontSize: 13, lineHeight: 1.55, whiteSpace: "pre-wrap", color: text ? "var(--fg)" : "var(--muted)", ...(focused ? { boxShadow: "0 0 0 3px var(--selected)" } : {}), ...(dim ? { opacity: 0.5 } : {}) } }, text || placeholder);
// a menu of the window whose items can be greyed, with a line that says why under them
const menu = (x, y, items, width) => T("div", { className: "pa-menu", role: "menu", style: { left: x, top: y, ...(width ? { width } : {}) } },
  items.map((it) => it === "-" ? T("hr", {})
    : it.why ? T("div", { style: { padding: "2px 10px 6px", fontSize: 12, lineHeight: "16px", color: "var(--menu-muted)" } }, it.why)
    : T("div", { role: "menuitem", className: "pa-menu-item" + (it.on ? " is-on" : ""), ...(it.off ? { "aria-disabled": "true", style: { opacity: 0.38 } } : {}) }, it.label, it.shortcut ? T("span", {}, it.shortcut) : null)));
const box = (on) => T("span", { style: { width: 16, height: 16, flex: "none", borderRadius: 4, display: "inline-flex", alignItems: "center", justifyContent: "center", ...(on ? { background: "var(--accent)", color: "var(--on-accent)" } : { border: "1px solid var(--line-strong)", background: "var(--surface)" }) } }, on ? X("Icon", { name: "check", size: 12, strokeWidth: 3 }) : null);

// ---------- 1. the steps: where they open, the text before its reading, the reading, a failure (CPT-28.14) ----------
const TYPED = "abaisser la pâte sucrée 2,5 mm, 10 min au froid. foncer les cercles de 8. cuire à blanc 25 min four ventilé 160. garnir de crème citron à ras. 2 h au froid. pocher la meringue et chalumeau";
// the menu "…" of a recipe: the uses of a recipe after its other items, "Relire" first (Q8)
const moreMenu = (off) => menu(1000, 46, [
  { label: "Dupliquer", shortcut: "⌘D" }, "-",
  { label: "Relire", off }, { label: "Mettre en étapes", on: !off, off }, { label: "Réécrire les étapes", off },
  ...(off ? [{ why: CAP }] : []), "-",
  { label: "Supprimer la recette", shortcut: "⌘⌫" }]);
const stepsLeaves = "Le texte et les noms de tes appareils partent chez Anthropic pour la lecture. Rien n'est écrit avant ta relecture.";
const stepsField = X("Sheet", { x: SHEET_X, width: SHEET_W, hue: "lavender", icon: "list-ordered", title: "Mettre en étapes", text: "Tape ou colle la méthode, comme elle vient : Comptoir en propose les étapes." },
  X("SheetPart", {}, field("Ta méthode", area(TYPED, "", { focused: true, height: 180 })), T("div", { style: { marginTop: 8 } }, hint(stepsLeaves))),
  X("Actions", {}, B("Annuler"), B("Lire", { variant: "primary" })));
// while it reads, and once failed: the text on the left as the photo is, the state on the right
const stepsSheet = (right, dim) => X("Sheet", { x: SHEET_X, width: SHEET_W, hue: "lavender", icon: "list-ordered", title: "Mettre en étapes", text: "Relis avant d'ajouter." },
  X("SheetPart", {}, T("div", { style: { display: "grid", gridTemplateColumns: "280px minmax(0, 1fr)", gap: 28, alignItems: "start" } },
    T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } }, label("Ce que tu as tapé"), T("div", { style: dim ? { opacity: 0.5 } : {} }, X("Panel", {}, X("Text", {}, TYPED)))),
    right)),
  X("Actions", {}, B("Annuler")));
const stepsReading = stepsSheet(reading("Lecture du texte", "Quelques secondes. Tu peux continuer ailleurs, les étapes t'attendent ici."), true);
const stepsFailed = stepsSheet(failed("Pas de réseau.", "Le texte n'est pas parti. Rien n'a été lu ni ajouté.", [B("Réessayer", { variant: "primary" }), B("Changer le texte")]));

// ---------- 2. a recipe from a text: the field before its reading, the reading (CPT-28.16) ----------
const PASTED = "Sablés citron, pour 30 pièces. 200 g de farine, 120 g de beurre froid, 80 g de sucre, le zeste d'un citron, une pincée de fleur de sel. Sabler farine et beurre, ajouter sucre et zeste, former un boudin. 1 h au frigo. Détailler, cuire 14 min à 160 °C chaleur tournante.";
const textLeaves = "Le texte et les noms de tes articles, de tes recettes, de tes catégories et de tes appareils partent chez Anthropic pour la lecture. Rien n'est créé avant ta relecture.";
const textField = X("Sheet", { x: SHEET_X, width: SHEET_W, hue: "lavender", icon: "clipboard-paste", title: "Nouvelle recette depuis un texte", text: "Colle une recette entière : son nom, ce qu'elle donne, ses quantités et sa méthode." },
  X("SheetPart", {}, field("Le texte", area("", "Colle ici le texte d'une recette, depuis un mail, une note ou un site. ⌘V", { focused: true, height: 220 })), T("div", { style: { marginTop: 8 } }, hint(textLeaves))),
  X("Actions", {}, B("Annuler"), B("Lire", { variant: "primary", disabled: true })));
const textReading = X("Sheet", { x: SHEET_X, width: SHEET_W, hue: "lavender", icon: "clipboard-paste", title: "Nouvelle recette depuis un texte", text: "Relis avant de créer." },
  X("SheetPart", {}, T("div", { style: { display: "grid", gridTemplateColumns: "280px minmax(0, 1fr)", gap: 28, alignItems: "start" } },
    T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } }, label("Texte collé"), T("div", { style: { opacity: 0.5 } }, X("Panel", {}, X("Text", {}, PASTED)))),
    reading("Lecture de la recette", "Quelques secondes. Tu peux continuer ailleurs, le brouillon t'attend ici.", 300))),
  X("Actions", {}, B("Annuler")));

// ---------- 3. the review: a review with no point, a failure (CPT-28.15) ----------
const reviewSheet = (text, body, actions) => X("Sheet", { x: SHEET_X, width: SHEET_W, hue: "lavender", icon: "shield-check", title: "Relecture", text },
  X("SheetPart", {}, body),
  X("SheetPart", { divided: true }, X("Text", { tone: "muted", size: "small" }, "Part chez Anthropic : le texte de la recette, ses composants, ses quantités et ses étapes. Jamais un prix ni un coût.")),
  X("Actions", {}, actions));
const reviewNone = reviewSheet("Rien à relever.", T("div", { style: { minHeight: 160, display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center", gap: 8, textAlign: "center" } },
  T("span", { style: { display: "flex", color: "var(--good)" } }, X("Icon", { name: "circle-check", size: 28 })),
  T("b", { className: "pa-display", style: { fontSize: 17 } }, "Rien à relever."),
  hint("Chaque étape a ses temps, chaque perte semble donnée et aucune faute n'est relevée.", { maxWidth: 400 })),
  [B("Fermer", { variant: "primary" })]);
const reviewFailed = reviewSheet("Tartelette citron meringuée", failed("Clé refusée par Anthropic.", "Vérifie-la dans les Réglages, onglet Assistant. Rien n'a été lu.", [B("Ouvrir les Réglages"), B("Réessayer", { variant: "primary" })], 200),
  [B("Fermer")]);

// ---------- 4 and 5. the palette: before it understands, while it reads, not understood, failed (CPT-28.17) ----------
const SENTENCE = "le beurre passe à 9,60 chez laiterie exemple";
const found = [
  { title: "Articles", items: [{ hue: "gold", icon: "beurre", label: "Beurre doux 82 %", detail: "Ouvrir" }] },
  { title: "Fournisseurs", items: [{ hue: "slate", icon: "truck", label: "Laiterie exemple", detail: "Ouvrir" }] }];
const pal = (query, first, hints) => X("CommandPalette", { query, hints, groups: [first, ...found] });
const palUnderstand = pal(SENTENCE, { title: "Avec l'IA", items: [{ icon: "sparkles", label: `Comprendre « ${SENTENCE} »`, detail: "Part chez Anthropic", shortcut: "⏎", highlighted: true }] }, ["⏎ pour comprendre la phrase", "↑ ↓ pour choisir"]);
const palReading = pal(SENTENCE, { title: "Avec l'IA", items: [{ icon: "loader-circle", label: "Lecture de la phrase", detail: "Quelques secondes", highlighted: true }] }, ["↑ ↓ pour choisir", "Échap pour fermer"]);
const palNot = pal("commande 3 kg de beurre chez laiterie exemple", { title: "Ce que j'ai compris", items: [{ icon: "triangle-alert", label: "Je ne sais pas encore faire ça depuis la palette.", detail: "" }] }, ["↑ ↓ pour choisir", "⏎ pour ouvrir"]);
const palFailed = pal(SENTENCE, { title: "Ce que j'ai compris", items: [{ icon: "triangle-alert", label: "Pas de réseau. La phrase n'est pas partie.", detail: "Réessayer", shortcut: "⏎", highlighted: true }] }, ["⏎ pour réessayer", "↑ ↓ pour choisir"]);

// ---------- 4 and 6. "Demander": before a question on the technical sheet, while it reads, failed (CPT-28.18) ----------
const askLeaves = "Part chez Anthropic avec ta question : cette recette, son coût détaillé et les offres des autres fournisseurs de ses articles. Une question à la fois : la réponse remplace la précédente.";
const askSec = (q, ...body) => isec("Demander", "", tf(q, q ? { focused: true, width: "100%" } : { placeholder: "Pose une question sur cette recette", focused: true, width: "100%" }), ...body);
const sheetToolbar = X("Toolbar", { history: true, title: "Tartelette citron meringuée", subtitle: "Tartes et flans, 12 pièces par fournée", hue: "gold", icon: "tartelette" },
  B("Demander", { icon: "sparkles", pressed: true }), ...recipeActions(0));
const qrow = (c, base) => X("ListRow", { hue: c[2], icon: c[3], title: c[0].replace(", pour les moules", ""), subtitle: base ? "Voir sa fiche" : c[1], value: c[4], figure: true });
const sheetContent = T("div", { style: { display: "grid", gridTemplateColumns: "250px minmax(0, 1fr)", gap: 24, alignItems: "start" } },
  T("div", { style: { display: "flex", flexDirection: "column", gap: 32 } },
    sec("Bases à préparer", "3 recettes", X("List", {}, COMP.slice(0, 3).map((c) => qrow(c, true)))),
    sec("À peser", "2 ingrédients", X("List", {}, COMP.slice(3).map((c) => qrow(c))))),
  sec("Déroulé", "40 min de travail, 25 min de four, 2 h de repos", X("List", {}, STEPS.map((s, i) => X("StepRow", { number: i + 1, text: s[0], reading: true, tags: s[1].slice(0, 1) })))));
const askEmpty = () => screen({ nav: "rec", item: "tar", toolbar: sheetToolbar, content: sheetContent,
  inspector: [askSec("", T("p", { className: "pa-isec-text", style: { marginTop: 12 } }, "Le coût, un ingrédient à remplacer, une fournée plus grande : Comptoir répond avec ses chiffres."), T("div", { style: { marginTop: 12 } }, hint(askLeaves)))] });
const pageContent = [sec("Composants", "5", compList(COMP)), channels, sec("Étapes", "6", stepList(STEPS, -1))];
const askReading = () => screen({ nav: "rec", item: "tar", toolbar: askToolbar, content: pageContent,
  inspector: [askSec("Comment baisser le coût de cette recette ?", reading("Lecture de la question", "Quelques secondes. Les chiffres de la réponse seront ceux de Comptoir.", 200))] });
const askFailed = () => screen({ nav: "rec", item: "tar", toolbar: askToolbar, content: pageContent,
  inspector: [askSec("Comment baisser le coût de cette recette ?", failed("La réponse citait un chiffre que Comptoir n'a pas.", "Repose la question. Rien n'a été changé.", [B("Réessayer", { variant: "primary" })], 220))] });

// ---------- 7 and 8. the articles: where the allergens proposed open, the mark, the printing (CPT-28.19, CPT-28.8) ----------
// the table of the articles is AL's M11 (CPT-26.3, AL choice 7, drawn on branch mockups-al): its seventeen articles, its
// offer and price columns kept, "Allergènes" and "Pour 100 g" after them, its narrow cells beside an inspector. Copied
// here rather than imported, so that this block does not depend on that branch.
// [name, hue, icon, type, supplier, pack, price, unit, allergens (null: not typed, undefined: packaging), traces, kcal]
const ARTS = [
  ["Beurre doux 82 %", "gold", "beurre", "Ingrédient, 2 offres", "Laiterie exemple", "plaque de 1 kg", "9,40 €", "kg", ["lait"], [], "745"],
  ["Boîte à tartelette", "blue", "boite", "Emballage", "Emballages exemple", "lot de 100", "0,28 €", "pièce", undefined],
  ["Café en grains", "copper", "coffee", "Ingrédient", "Grossiste exemple", "sachet de 1 kg", "25,00 €", "kg", [], [], "350"],
  ["Chocolat en poudre", "copper", "chocolat", "Ingrédient", "Chocolatier exemple", "sac de 1 kg", "16,24 €", "kg", [], ["lait"], "400"],
  ["Chocolat noir 64 %", "copper", "chocolat", "Ingrédient", "Chocolatier exemple", "sac de 5 kg", "14,80 €", "kg", ["soja", "lait"], ["fruits-a-coque"], "565"],
  ["Citron jaune", "gold", "citron", "Ingrédient", "Primeur exemple", "cagette de 5 kg", "3,20 €", "kg", [], [], "29"],
  ["Citron vert", "green", "citron", "Ingrédient", "Primeur exemple", "filet de 1 kg", "2,00 €", "kg", null],
  ["Farine T55", "slate", "farine", "Ingrédient", "Minoterie exemple", "sac de 25 kg", "0,92 €", "kg", ["gluten"], [], "349"],
  ["Gobelet à emporter", "blue", "gobelet", "Emballage", "Emballages exemple", "lot de 100", "0,12 €", "pièce", undefined],
  ["Lait entier", "blue", "milk", "Ingrédient", "Laiterie exemple", "brique de 1 l", "1,00 €", "l", ["lait"], [], "65"],
  ["Limonade 33 cl", "copper", "limonade", "Revendu tel quel", "Grossiste exemple", "pack de 24", "1,10 €", "pièce", [], [], "40"],
  ["Oeufs entiers liquides", "amber", "egg", "Ingrédient", "Grossiste exemple", "bidon de 2 kg", "4,60 €", "kg", ["oeufs"], [], "140"],
  ["Purée de framboise", "rose", "framboise", "Ingrédient", null, null, null, null, [], [], "50"],
  ["Sachet kraft", "blue", "package", "Emballage", "Emballages exemple", "lot de 500", "0,05 €", "pièce", undefined],
  ["Sucre semoule", "slate", "sucre", "Ingrédient", "Grossiste exemple", "sac de 10 kg", "1,35 €", "kg", [], [], "400"],
  ["Thé matcha", "green", "matcha", "Ingrédient", "Grossiste exemple", "boîte de 100 g", "130,00 €", "kg", [], [], "320"],
  ["Thé vert en vrac", "green", "the", "Revendu tel quel", "Grossiste exemple", "sachet de 1 kg", "38,00 €", "kg", [], [], "290"],
];
// the allergens as AL names them (CPT-26.1), "Œufs" where the mockups of IA write "Oeufs"
const NAME = (k) => (k === "oeufs" ? "Œufs" : A[k].name);
const mark = () => X("Rate", { tone: "warn" }, "Proposé par l'IA");
const check = () => X("Tag", { tone: "warn" }, "à vérifier");
// beside the inspector the five columns close up, as in AL's M3: tighter cells, the names wrap, the prices never do
const NARROW_CSS = ".ia-narrow .pa-table{table-layout:fixed}.ia-narrow .pa-table th,.ia-narrow .pa-table td{padding-left:8px;padding-right:8px}.ia-narrow .pa-table th:first-child,.ia-narrow .pa-table td:first-child{padding-left:14px}.ia-narrow .pa-table td:nth-child(3){white-space:nowrap}.ia-narrow .pa-row-text>b,.ia-narrow .pa-row-text>small{white-space:normal}";
const COLS = [["Article"], ["Offre retenue", "146px"], ["Prix", "100px", true], ["Allergènes", "118px"], ["Pour 100 g", "84px", true]];
const rowText = (b, small, weight) => T("span", { className: "pa-row-text" }, T("b", weight ? { style: { fontWeight: weight } } : {}, b), small ? T("small", {}, small) : null);
// the cell of AL's M11; a proposal (CPT-28.8) adds the mark, and "à vérifier" when the proposal said so
const algCell = (a, p) => {
  const kept = p ? p[0] : a[8];
  if (kept === undefined) return null;
  if (kept === null) return X("Rate", { tone: "warn" }, "Pas saisis");
  const traces = !p && a[9].length ? a[9].map((k) => NAME(k).toLowerCase()) : [];
  const said = kept.length ? [kept.map((k, i) => (i ? NAME(k).toLowerCase() : NAME(k))).join(", "), ...(traces.length ? ["traces de " + traces.join(", ")] : [])].join(", ")
    : traces.length ? "Traces de " + traces.join(", ") : "aucun";
  const text = T("span", { className: kept.length || traces.length ? undefined : "pa-muted" }, said);
  return p ? T("span", { style: { display: "flex", alignItems: "flex-start", flexDirection: "column", gap: 4 } }, text, mark(), p[1] ? check() : null) : text;
};
// proposed: name -> [allergens kept, to check]; typed: the citron vert typed "aucun", nothing left to propose
const artRows = ({ proposed = {}, sel, typed } = {}) => T("div", { className: "ia-narrow" }, T("style", {}, NARROW_CSS), T("div", { className: "pa-list" }, T("table", { className: "pa-table" },
  T("thead", {}, T("tr", {}, COLS.map(([l, w, end]) => T("th", { className: end ? "is-end" : undefined, style: w ? { width: w } : undefined }, l)))),
  T("tbody", {}, ARTS.map((a) => {
    const p = proposed[a[0]], b = typed && a[8] === null ? [...a.slice(0, 8), [], [], ""] : a;
    return T("tr", { className: [a[0] === sel ? "is-selected" : "", !p && b[8] === null ? "is-flagged" : ""].join(" ").trim() || undefined },
      T("td", {}, T("span", { className: "pa-cell-name" }, X("Badge", { hue: a[1], icon: a[2] }), rowText(a[0], a[3]))),
      T("td", {}, a[4] ? rowText(a[4], a[5], 500) : X("Rate", { tone: "warn" }, "Aucune offre")),
      T("td", { className: "is-end" }, a[6] ? [T("b", { className: "pa-num" }, a[6]), " ", T("span", { className: "pa-muted" }, "/ " + a[7])] : null),
      T("td", {}, algCell(b, p)),
      T("td", { className: "is-end" }, b[10] ? T("span", { className: "pa-num" }, b[10] + " kcal") : null));
  })))));
const artBar = (pressed, subtitle = "17 articles, 1 sans prix, 1 à compléter") => X("Toolbar", { title: "Articles", subtitle }, X("PopUpButton", { value: "Tous les types" }), X("SearchField", { placeholder: "Chercher un article", shortcut: "⌘F", width: 206 }),
  X("IconButton", { icon: "ellipsis", label: "Autres actions", variant: "default", ...(pressed ? { pressed: true } : {}) }), B("Nouvel article", { variant: "primary", icon: "plus" }));
const sideArt = X("Sidebar", { venue: "Pâtisserie exemple", current: "ach", currentItem: "art", nav: NAV(true).map((g) => (g.id === "ach" ? { ...g, items: g.items.map((it) => (it.id === "art" ? { ...it, count: 17 } : it)) } : g)), status: "Assistant exemple connecté", statusDetail: "par le serveur MCP local" });
const chocoInspector = () => [
  X("InspectorHeader", { hue: "copper", icon: "chocolat", title: "Chocolat noir 64 %", tags: ["Ingrédient", "En grammes", "2 recettes"] }),
  isec("Allergènes", "2 sur 14", T("div", { style: { display: "flex", gap: 6, flexWrap: "wrap" } }, X("Tag", { icon: A.soja.icon }, "Soja"), X("Tag", { icon: A.lait.icon }, "Lait"), X("Tag", { tone: "outline", icon: A["fruits-a-coque"].icon }, "traces de fruits à coque"))),
  isec("Valeurs pour 100 g", "", X("Lines", {}, X("Line", { label: "Énergie", value: "565 kcal" }), X("Line", { label: "Matières grasses", detail: "dont saturées 25 g", value: "41 g" }), X("Line", { label: "Glucides", detail: "dont sucres 34 g", value: "38 g" }), X("Line", { label: "Protéines", value: "8,1 g" }), X("Line", { label: "Sel", value: "0,02 g" }))),
  isec("D'après", "", X("Lines", {}, X("Line", { label: "Étiquette du fournisseur", detail: "Chocolatier exemple, sac de 5 kg", value: "30 nov. 2026" })), X("Actions", {}, B("Modifier"))),
];
// AL's M3 inspector of the citron vert not typed; once proposed, "aucun" with the mark and how to remove it
const limeInspector = (proposed) => [
  X("InspectorHeader", { hue: "green", icon: "citron", title: "Citron vert", tags: ["Ingrédient", "En grammes", "1 recette"] }),
  proposed
    ? isec("Allergènes", "aucun sur 14", T("p", { className: "pa-isec-text" }, "Ne contient aucun des 14, ni trace."),
      T("div", { style: { display: "flex", gap: 6, marginTop: 10 } }, mark()),
      T("p", { className: "pa-isec-text" }, "Proposés d'après son nom, pas lus sur une étiquette. Vérifie-les, puis enregistre-les depuis Modifier : la marque s'en va."))
    : isec("Allergènes", "", X("Rate", { tone: "warn" }, "Pas saisis"), T("p", { className: "pa-isec-text", style: { marginTop: 8 } }, "Pas encore dit, ce qui n'est pas « aucun ». La tartelette citron meringuée reste incomplète tant qu'il ne l'est pas.")),
  isec("Valeurs pour 100 g", "", X("Rate", { tone: "warn" }, "Pas saisis")),
  isec("", "", X("Actions", { align: "start" }, B("Modifier", { variant: "primary" }))),
];
const articles = ({ over, proposed, pressed, typed, sel = "Chocolat noir 64 %" } = {}) => screen({ side: sideArt,
  toolbar: artBar(pressed), content: artRows({ proposed, sel, typed }),
  inspector: sel === "Citron vert" ? limeInspector(!!proposed) : chocoInspector(), over });
const artMenu = (off) => menu(966, 46, [
  { label: "Proposer les allergènes", on: !off, off }, ...(off ? [{ why: "Chaque ingrédient et chaque produit revendu a ses allergènes saisis : rien à proposer." }] : [])], 280);
const PROPOSED = { "Citron vert": [[]] };
const allergensSheet = (body, actions) => X("Sheet", { x: SHEET_X, width: SHEET_W, hue: "lavender", icon: "shield-check", title: "Allergènes proposés", text: "Vérifie sur les étiquettes." },
  X("SheetPart", {}, body),
  X("SheetPart", { divided: true }, X("Text", { tone: "muted", size: "small" }, "Part chez Anthropic : les noms des ingrédients et des produits revendus dont les allergènes ne sont pas saisis. Rien d'autre.")),
  X("Actions", {}, actions));
const allergensReading = allergensSheet(reading("Lecture d'un article", "Quelques secondes. Les allergènes proposés viennent de leurs noms : l'étiquette du fournisseur fait foi.", 200), [B("Annuler")]);
const allergensFailed = allergensSheet(failed("Le compte Anthropic n'a plus de crédit.", "Ajoute du crédit sur ton compte, puis réessaie. Rien n'a été proposé ni écrit.", [B("Réessayer", { variant: "primary" })], 200), [B("Annuler")]);
// printing a recipe one of whose articles holds the mark: AL's sheet, a warning that names them, printing left open
const printWarned = printSheet(0, posterMini, [
  X("Callout", { compact: true, title: "Allergènes proposés par l'IA" }, T("div", { style: { display: "flex", alignItems: "center", gap: 12 } },
    T("p", { style: { flex: 1 } }, "Ceux du Citron vert n'ont pas été vérifiés sur son étiquette. L'affiche les imprime comme les autres."), B("Voir l'article", { size: "small" }))),
  field("Imprimante", X("PopUpButton", { icon: "printer", value: "Imprimante du bureau" })),
  field("Copies", T("div", { style: { width: 120 } }, X("Stepper", { value: "1" }))),
  field("Couleur", X("Segmented", { items: ["Couleur", "Noir et blanc"], selected: 1, label: "Couleur" }))], "Imprimer");

// ---------- 9. a label: where it opens, the photo chosen, the reading, AL's fields, a failure (CPT-28.20) ----------
const artMore = [X("IconButton", { icon: "ellipsis", label: "Autres actions", variant: "default" })].map((b) => T("div", { style: { position: "absolute", zIndex: 25, left: 1228, top: 90 } }, b))[0];
const articleMenu = menu(964, 124, [{ label: "Lire l'étiquette", on: true }, "-", { label: "Fusionner avec un autre article" }, { label: "Supprimer l'article" }]);
const labelSheet = (body, actions, text = "Chocolat noir 64 %.") => X("Sheet", { x: SHEET_X, width: SHEET_W, hue: "copper", icon: "chocolat", title: "Lire l'étiquette", text }, X("SheetPart", {}, body), X("Actions", {}, actions));
const labelDrop = labelSheet(T("div", { style: { display: "flex", flexDirection: "column", gap: 12 } },
  T("div", { style: { minHeight: 260, borderRadius: 12, border: "2px dashed var(--line-strong)", display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center", gap: 10, textAlign: "center" } },
    X("Badge", { hue: "copper", icon: "camera", size: 44 }),
    T("b", { className: "pa-display", style: { fontSize: 20 } }, "Dépose la photo de l'étiquette"),
    hint("Ou colle-la avec ⌘V. Une étiquette par photo, en JPEG, PNG, HEIC ou WebP."),
    B("Choisir une photo", { variant: "primary", icon: "image" }),
    hint("Prise avec l'iPhone : envoie-la au Mac par AirDrop, puis dépose-la ici.")),
  hint("La photo part chez Anthropic pour la lecture. Comptoir ne la garde pas : l'offre dit d'où vient le produit.")), [B("Annuler")]);
const labelLeft = (dim) => T("div", { style: dim ? { opacity: 0.5 } : {} }, labelPhoto);
const labelReading = labelSheet(T("div", { style: { display: "grid", gridTemplateColumns: "300px minmax(0, 1fr)", gap: 28, alignItems: "start" } }, labelLeft(true),
  reading("Lecture de l'étiquette", "Une demi-minute environ. Tu peux continuer ailleurs, l'étiquette t'attend ici.", 320)), [B("Annuler")]);
const labelFailed = labelSheet(T("div", { style: { display: "grid", gridTemplateColumns: "300px minmax(0, 1fr)", gap: 28, alignItems: "start" } }, labelLeft(false),
  failed("Aucune étiquette sur cette photo.", "Essaie une photo plus nette, l'étiquette à plat et bien éclairée. Rien n'a été lu ni écrit.", [B("Choisir une autre photo", { variant: "primary" })], 320)), [B("Annuler")]);
// AL's fields, in the order of its sheet "Modifier" (CPT-26.4): the name on the label, the fourteen, the traces, the values
const chips = (on) => T("div", { style: { display: "flex", flexWrap: "wrap", gap: 6 } }, ALG.map(([k, ic]) => X("Chip", { hue: on.includes(k) ? "amber" : "grey", icon: ic, selected: on.includes(k) }, NAME(k))));
const VAL = [["Énergie", "565 kcal"], ["Matières grasses", "41 g"], ["dont saturées", "25 g"], ["Glucides", "38 g"], ["dont sucres", "34 g"], ["Protéines", "8,1 g"], ["Sel", "0,02 g"]];
const labelFields = labelSheet(T("div", { style: { display: "grid", gridTemplateColumns: "300px minmax(0, 1fr)", gap: 28, alignItems: "start" } }, labelLeft(false),
  T("div", { style: { display: "flex", flexDirection: "column", gap: 16 } },
    field("Nom sur l'étiquette", T("div", { className: "pa-field", style: { height: "auto", minHeight: 28, padding: "6px 10px", whiteSpace: "normal", lineHeight: 1.45 } },
      T("span", {}, "Fèves de cacao, sucre, beurre de cacao, matière grasse de ", T("b", {}, "lait"), ", émulsifiant : lécithine de ", T("b", {}, "soja"), ", extrait naturel de vanille.")),
      "En gras, les mots à souligner, lus sur l'étiquette."),
    T("div", { style: { display: "grid", gridTemplateColumns: "minmax(0, 1fr) 200px", gap: 24, alignItems: "start" } },
      T("div", { style: { display: "flex", flexDirection: "column", gap: 16 } },
        field("Allergènes", chips(["soja", "lait"])),
        field("Traces possibles", T("div", { style: { display: "flex", gap: 6, alignItems: "center" } }, X("Chip", { hue: "amber", icon: "nut", selected: true }, "Fruits à coque"), B("Ajouter", { size: "small", icon: "plus" })))),
      T("div", { style: { display: "flex", flexDirection: "column", gap: 6 } }, label("Valeurs pour 100 g"),
        ...VAL.map(([l, v]) => T("div", { style: { display: "grid", gridTemplateColumns: "minmax(0, 1fr) 84px", alignItems: "center", gap: 8 } },
          T("span", { style: { fontSize: 13, ...(l.startsWith("dont") ? { paddingLeft: 12, color: "var(--muted)" } : {}) } }, l), tf(v, { numeric: true, align: "end" }))))))),
  [B("Annuler"), B("Enregistrer sur l'article", { variant: "primary" })], "Chocolat noir 64 %. Relis avant d'enregistrer.");

// ---------- 10. the month's cap: in Réglages, and on the controls (CPT-28.13) ----------
const capPane = [
  sgroup(srow("Assistant exemple", "Dernière modification : aujourd'hui, 14:12")),
  spart("Brancher un assistant", B("Installer dans Claude", { size: "small" }), hint("Claude affiche alors son écran d'installation : clique sur Installer.")),
  spart("IA dans Comptoir", null,
    sgroup(srow("Lecture par IA", null, toggle(true)),
      srow("Clé API Anthropic", "Dans le trousseau de ce Mac, se termine par 7Qa2", B("Remplacer", { size: "small" }), B("Retirer", { size: "small" })),
      srow("Dépenses de lecture par IA", "Décembre : environ 10,04 $, 96 lectures, la dernière aujourd'hui à 11:38", X("IconButton", { icon: "chevron-right", label: "Afficher les 12 derniers mois", size: "small" })),
      [T("div", { style: { flex: 1, minWidth: 0 } }, T("div", {}, "Plafond du mois"),
        T("div", { className: "pa-hint", style: { marginTop: 2, color: "var(--warn)" } }, "Atteint ce mois-ci : l'IA ne lit plus rien jusqu'au 1er janvier, sauf si tu relèves le plafond ou le vides.")),
        tf("10,00 $", { width: 88, align: "end", numeric: true })]),
    hint(LEAVES + " Vide, le plafond ne limite rien.")),
];
const capSettings = () => scrRec(settingsWindow("Assistant", capPane));
const capToolbar = X("Toolbar", { history: true, title: "Tartelette citron meringuée", subtitle: "Tartes et flans, 12 pièces par fournée, vendue sur 3 canaux", hue: "gold", icon: "tartelette" },
  B("Demander", { icon: "sparkles", disabled: true }), ...recipeActions(1));
const capControls = () => screen({ nav: "rec", item: "tar", toolbar: capToolbar, content: [sec("Composants", "5", compList(COMP)), channels, sec("Étapes", "6, avec 40 min de travail, 25 min de four et 2 h de repos", stepList(STEPS, -1))], inspector: costPanel, over: moreMenu(true) });

// ---------- 11. Activité: the sources of the other uses (CPT-28.10) ----------
const me = (verb, object, detail, time, sel) => ev("slate", "user", "Ce poste", verb, object, detail, time, sel);
const activity = () => screen({ nav: "act",
  toolbar: X("Toolbar", { title: "Activité", subtitle: "Ce qui a changé, du plus récent au plus ancien" }, X("Segmented", { items: ["Tout", "Ce poste", "Assistant exemple", "Système"], label: "Qui" }), X("SearchField", { placeholder: "Chercher", shortcut: "⌘F", width: 160 })),
  content: [sec("Aujourd'hui", "", X("List", {},
    me("a créé le prévisionnel", "2027", "Depuis le classeur previsionnel-exemple.xlsx. 4 ventes, 9 charges, 3 investissements.", "16:05", true),
    me("a modifié le prévisionnel", "2027", "Proposé par l'IA. La présentation du dossier.", "15:48"),
    me("a modifié", "Tartelette citron meringuée", "Depuis la relecture. Étape 4 : repos de 2 h.", "15:30"),
    me("a modifié", "Tartelette citron meringuée", "Réécrit par l'IA. Le texte de 6 étapes.", "15:12"),
    me("a ajouté 5 étapes à", "Flan vanille", "Depuis un texte.", "14:58"),
    me("a créé la recette", "Sablé citron", "Depuis un texte. 5 composants, 4 étapes.", "14:40"),
    me("a créé la recette", "Cake citron pavot", "Depuis un PDF. 6 composants, 3 étapes.", "14:22"),
    me("a ajouté un prix à", "Beurre doux 82 %", "Depuis une phrase de la palette. Laiterie exemple, 9,40 € devient 9,60 € le kg.", "14:05"),
    me("a modifié", "Tartelette citron meringuée", "Depuis Demander. Citron vert devient Citron jaune.", "13:50"),
    me("a modifié", "Citron vert", "Depuis les allergènes proposés.", "11:20"),
    me("a modifié", "Chocolat noir 64 %", "Depuis une étiquette. Allergènes, traces et valeurs pour 100 g.", "11:02")))],
  inspector: [
    X("InspectorHeader", { hue: "slate", icon: "coins", title: "Prévisionnel 2027", subtitle: "Créé par ce poste aujourd'hui à 16:05" }),
    isec("D'où il vient", "", X("Lines", {},
      X("Line", { label: "Source", detail: "un classeur", value: "previsionnel-exemple.xlsx" }),
      X("Line", { label: "Feuilles lues", value: "3 sur 4" }),
      X("Line", { label: "Points décidés avant de créer", value: "4" }))),
    isec("", "", T("p", { className: "pa-isec-text" }, "Le fichier n'est pas gardé : le journal garde son nom à côté de la source. Chaque valeur lue garde sa cellule, « Classeur, Hypothèses B2 » par exemple.")),
  ] });

// ---------- 12 and 13. the forecast: the presentation, the review, the workbook, the source "Classeur" ----------
const F = forecast(EXAMPLE).parts;
// the presentation proposed (CPT-28.22): its part of the export sheet while it reads, and failed
const presLeaves = X("Text", { tone: "muted", size: "small" }, "Part chez Anthropic : le nom de l'établissement, son activité, son lieu, son ouverture et son statut, les ventes avec leurs sources et leurs notes, les totaux de la première année. Pas tes recettes.");
const presBox = (...kids) => T("div", { style: { padding: "10px 12px", borderRadius: 8, background: "var(--hue-lavender-soft, var(--surface-sunken))", border: "1px solid var(--line)", display: "flex", flexDirection: "column", gap: 8 } },
  T("div", { style: { display: "flex", alignItems: "center", gap: 6, fontSize: 12, fontWeight: 600 } }, X("Icon", { name: "sparkles", size: 14 }), "Proposition, à relire"), ...kids);
const presReading = X("SheetPart", { divided: true, label: "Ta présentation" }, presBox(reading("Écriture d'une proposition", "Quelques secondes. Ses chiffres seront ceux de Comptoir.", 120)), presLeaves);
const presFailed = X("SheetPart", { divided: true, label: "Ta présentation" }, presBox(failed("La proposition citait un chiffre que Comptoir n'a pas.", "Rien n'a changé dans ta présentation.", [B("Réessayer", { size: "small", variant: "primary" }), B("Garder le mien", { size: "small" })], 140)), presLeaves);
// the review of the forecast (CPT-28.24): no remark, and a failure
const AIX = 232 + 34, AIW = 980;
const fcReview = (text, body, actions) => X("Sheet", { x: AIX, width: AIW, hue: "lavender", icon: "shield-check", title: "Relire le prévisionnel", text },
  X("SheetPart", {}, body),
  X("SheetPart", { divided: true }, X("Text", { tone: "muted", size: "small" }, "Part chez Anthropic : les hypothèses, leurs sources et leurs notes, et les totaux calculés par Comptoir. Pas tes recettes ni tes fournisseurs.")),
  X("Actions", {}, actions));
const fcNone = fcReview("Rien à relever.", T("div", { style: { minHeight: 160, display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center", gap: 8, textAlign: "center" } },
  T("span", { style: { display: "flex", color: "var(--good)" } }, X("Icon", { name: "circle-check", size: 28 })),
  T("b", { className: "pa-display", style: { fontSize: 17 } }, "Rien à relever."),
  hint("Aucune note ne contredit son chiffre, aucune charge n'attend d'être estimée et aucune grosse vente ne repose sur une estimation.", { maxWidth: 440 })),
  [B("Fermer", { variant: "primary" }), B("Relire à nouveau")]);
const fcFailed = fcReview("Le prévisionnel 2027", failed("Anthropic est occupé pour l'instant.", "Rien n'a été lu. Réessaie dans un moment.", [B("Réessayer", { variant: "primary" })], 180), [B("Fermer")]);
// the workbook (CPT-28.28): dropped on the empty forecast, its sheets chosen, its reading, a file refused
const FILE = "previsionnel-exemple.xlsx";
const xlsGlyph = T("div", { style: { width: 44, height: 56, borderRadius: 6, background: "var(--surface)", boxShadow: "var(--shadow-float)", display: "flex", alignItems: "center", justifyContent: "center", transform: "rotate(-5deg)", color: "var(--muted)" } }, glyph("doc", 26));
const wbDrop = [
  T("div", { style: { position: "absolute", zIndex: 20, left: 248, top: 68, right: 16, bottom: 16, borderRadius: 12, border: "2px dashed var(--accent)", background: "var(--selected)", opacity: 0.96, display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center", gap: 12 } },
    X("Badge", { hue: "lavender", icon: "file-text", size: 44 }),
    T("b", { className: "pa-display", style: { fontSize: 20 } }, "Dépose pour lire le classeur"),
    hint("Excel (.xlsx), OpenDocument (.ods) ou CSV."),
    hint("Avant la lecture, tu choisis les feuilles qui partent chez Anthropic.", { maxWidth: 420, textAlign: "center" })),
  T("div", { style: { position: "absolute", zIndex: 21, left: 800, top: 520 } }, xlsGlyph),
];
const SHEETS = [["Hypothèses", "64 cellules", true], ["Trésorerie", "180 cellules", true], ["Résultat", "96 cellules", true], ["Paie", "42 cellules", false]];
const wbSheet = (text, body, actions) => X("Sheet", { x: AIX, width: AIW, hue: "lavender", icon: "file-text", title: "Nouveau prévisionnel depuis un classeur", text }, X("SheetPart", {}, body), X("Actions", {}, actions));
const wbChoose = wbSheet(`${FILE}, 4 feuilles. Choisis celles qui partent chez Anthropic.`,
  T("div", { style: { display: "grid", gridTemplateColumns: "minmax(0, 1fr) 300px", gap: 28, alignItems: "start" } },
    T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } }, label("Les feuilles du classeur"),
      X("List", {}, SHEETS.map(([n, c, on]) => T("div", { className: "pa-row", style: { minHeight: 48 } }, box(on), T("div", { className: "pa-row-text" }, T("b", {}, n), T("small", {}, c)))))),
    T("div", { style: { display: "flex", flexDirection: "column", gap: 10, paddingTop: 24 } },
      X("Text", { size: "small" }, "Seules les feuilles cochées partent, en texte avec leurs formules, avec les noms de tes produits et de tes canaux."),
      X("Text", { tone: "muted", size: "small" }, "Toutes sont cochées à l'ouverture. Décoche celles qui ne sont pas le prévisionnel : la paie de chaque personne, un relevé de banque."))),
  [B("Annuler"), B("Choisir un autre fichier"), B("Lire 3 feuilles", { variant: "primary" })]);
const wbReading = wbSheet("Relis avant de créer.",
  T("div", { style: { display: "grid", gridTemplateColumns: "300px minmax(0, 1fr)", gap: 28, alignItems: "start" } },
    T("div", { style: { display: "flex", flexDirection: "column", gap: 8, opacity: 0.5 } }, label(FILE), X("List", {}, SHEETS.filter((s) => s[2]).map(([n, c]) => X("ListRow", { icon: "file-text", title: n, subtitle: c })))),
    reading("Lecture du classeur", "Une minute environ. Tu peux continuer ailleurs, le brouillon t'attend ici.", 280)),
  [B("Annuler")]);
const wbRefused = wbSheet("previsionnel-exemple.numbers",
  failed("Un fichier Numbers ne se lit pas.", "Exporte-le d'abord en Excel depuis Numbers (Fichier, Exporter vers, Excel).", [B("Choisir un autre fichier", { variant: "primary" })], 220),
  [B("Annuler")]);
// the source "Classeur" (CPT-28.29): said in the inspector of a value read from a workbook, its menu not offering it
const SALON = EXAMPLE.sales.find((s) => s.key === "salon");
const fromWorkbook = forecast({ ...EXAMPLE, sales: EXAMPLE.sales.map((s) => (s === SALON ? { ...s, source: "Classeur, Hypothèses B2", note: `Repris du classeur ${FILE} : 12 clients par jour l'hiver, 18 l'été.` } : s)) }).parts;
// the field of the source takes the inspector's width, so that its sheet and its cell are read whole
const widen = (n) => { if (!n || typeof n !== "object") return n; if (n.name === "FieldGrid" && JSON.stringify(n.children).includes("Classeur, ")) n.props = { ...n.props, columns: "minmax(0, 1fr)" }; n.children.forEach(widen); return n; };
const sourceMenu = menu(953, 452, [{ label: "Mesuré" }, { label: "Contrat" }, { label: "Devis" }, { label: "Sondage", on: true }, { label: "Estimé" }, { label: "À estimer" }], 200);

const RECIPE = "CPT-28.14, CPT-28.15";
export const IA_MISSING = {
  id: "ia-manquants",
  title: "IA. Les maquettes manquantes du jalon",
  intro: "Les états que les maquettes de l'IA validées le 2026-12-04 ne dessinaient pas (questions-for-bram.md de l'épopée 28, « Missing mockups »), dessinés le 2026-12-23 d'après tes réponses du même jour, « Oui, tes recos ». Chaque usage est caché tant que l'IA est coupée, grisé avec la phrase du cœur quand il ne peut pas servir (le plafond), et dit sur sa feuille ce qui part du Mac, sans coût. Une lecture en cours et un échec prennent la place du résultat, comme pour la photo d'IA1 : la toupie, ce qui est lu et combien de temps ; ou ce qui s'est passé, ce que tu peux faire et le geste qui suit. Aucun libellé ne finit par des points de suspension. À valider avant de construire les écrans des tickets.",
  rows: [
    ["IA-recette-menu-plus", "Le menu « … » d'une recette : Relire, Mettre en étapes, Réécrire les étapes", () => scrPage(moreMenu(false)), `${RECIPE}. En Édition, le menu « … » de la recette prend les trois usages après ses autres actions, « Relire » d'abord (Q8) ; le menu Recette de la barre des menus les prend dans le même ordre. « Relire » est aussi sur la Fiche technique ; « Réécrire les étapes » est indisponible sur une recette sans étape. L'IA coupée, aucun ne se montre.`],
    ["IA-etapes-texte", "Mettre en étapes : le texte avant sa lecture", () => scrPage(stepsField), "CPT-28.14. La feuille s'ouvre sur un champ de plusieurs lignes, « Ta méthode », où la méthode se tape ou se colle comme elle vient. La ligne dessous dit ce qui part du Mac, sans coût (Q4). Rien ne part avant « Lire »."],
    ["IA-etapes-lecture", "Mettre en étapes : la lecture en cours", () => scrPage(stepsReading), "CPT-28.14, et la forme de toute lecture d'un texte. Le texte reste à gauche, éteint, comme la photo d'IA1 pendant sa lecture ; à droite la toupie, « Lecture du texte » et combien de temps. Seul « Annuler » reste : il arrête la lecture. Réécrire les étapes, Relecture et Allergènes proposés lisent de la même façon, la toupie au milieu de la feuille."],
    ["IA-etapes-echec", "Mettre en étapes : la lecture échoue, pas de réseau", () => scrPage(stepsFailed), "CPT-28.14. Un échec dit la phrase du cœur à la place du résultat : ce qui s'est passé en gras, ce que ça veut dire dessous, puis « Réessayer » et « Changer le texte », qui revient au champ. Les autres échecs (clé refusée, plus de crédit, Anthropic occupé, réponse refusée, plafond atteint) prennent la même place avec leurs mots."],
    ["IA-recette-texte-champ", "Nouvelle recette depuis un texte : le champ vide", () => scrRec(textField), "CPT-28.16. « Depuis un texte collé » ouvre la feuille sur son champ vide, le curseur dedans, et la ligne de ce qui part. « Lire » reste grisé tant que le champ est vide. Le brouillon lu garde ensuite la mise en page validée, le texte à gauche."],
    ["IA-recette-texte-lecture", "Nouvelle recette depuis un texte : la lecture en cours", () => scrRec(textReading), "CPT-28.16. Comme la photo d'IA1 : le texte collé à gauche, éteint, la toupie et « Lecture de la recette » à droite, « Annuler » seul. Un PDF déposé sur la feuille de la photo se lit de la même façon, l'image de sa page à gauche."],
    ["IA-relire-rien", "Relecture : rien à relever", () => scrPage(reviewNone), "CPT-28.15. Une recette sans point : le sous-titre dit la phrase du cœur, « Rien à relever. », la feuille la répète avec ce qui a été regardé, et « Fermer » seul. La ligne de ce qui part reste sous la liste, comme sur chaque feuille."],
    ["IA-relire-echec", "Relecture : la clé est refusée", () => scrPage(reviewFailed), "CPT-28.15. Une clé refusée ne se règle pas en réessayant : « Ouvrir les Réglages » va à l'onglet Assistant, « Réessayer » relance une fois la clé remplacée."],
    ["IA-palette-comprendre", "La palette avant de comprendre", () => scrRec(palUnderstand), "CPT-28.17. Dès trois mots tapés, une première ligne « Comprendre » suivie de la phrase entre « » attend au-dessus des résultats de la recherche, qui restent comme aujourd'hui et marchent sans réseau (Q11). Son détail dit ce qui part. ⏎ sur elle envoie la phrase ; ↓ puis ⏎ ouvre un résultat sans rien envoyer."],
    ["IA-palette-lecture", "La palette pendant la lecture", () => scrRec(palReading), "CPT-28.17. La ligne devient la lecture, avec sa toupie ; les résultats restent dessous et se choisissent encore. Échap ferme la palette et abandonne la lecture. Une fois lue, la ligne devient « Ce que j'ai compris » comme validé le 2026-12-04, et un second ⏎ le fait."],
    ["IA-palette-pas-compris", "La palette ne sait pas faire", () => scrRec(palNot), "CPT-28.17. Une phrase hors des trois écritures et des quatre filtres (Q12, Q13) : « Ce que j'ai compris » dit la phrase du cœur, « Je ne sais pas encore faire ça depuis la palette. » (« Je ne sais pas encore répondre à ça. » pour une question), sans geste. Les résultats de la recherche restent. Le scénario depuis une phrase (CPT-28.25) a les mêmes états sur Scénarios."],
    ["IA-palette-echec", "La palette : pas de réseau", () => scrRec(palFailed), "CPT-28.17. Un échec prend la même ligne, avec la phrase du cœur ; ⏎ réessaie. Le plafond atteint grise la ligne « Comprendre » avec sa phrase, et la recherche reste."],
    ["IA-demander-fiche", "Demander, avant une question, sur la Fiche technique", askEmpty, "CPT-28.18. « Demander » est dans les deux modes. Sur la Fiche technique, qui n'a pas d'inspecteur, le panneau ouvre une colonne à droite ; en Édition il prend la place du coût, comme validé. Avant une question : le champ, le curseur dedans, une phrase qui dit à quoi il sert et la ligne de ce qui part (décision « What leaves the Mac when a recipe's cost is asked about »). Une question à la fois (Q14)."],
    ["IA-demander-lecture", "Demander, pendant la lecture", askReading, "CPT-28.18. La question reste dans le champ, la toupie dessous. La réponse arrive ensuite comme validé : le texte, la proposition ou « Ce que dit Comptoir », les pistes et les questions suggérées."],
    ["IA-demander-echec", "Demander : une réponse refusée", askFailed, "CPT-28.18. Une réponse qui cite un chiffre que le cœur n'a pas envoyé est refusée (Q15) : la phrase du cœur, « Réessayer ». Rien n'est écrit."],
    ["IA-allergenes-menu", "Articles : « Proposer les allergènes »", () => articles({ over: artMenu(false), pressed: true, sel: "Citron vert" }), "CPT-28.19. Un menu « … » rejoint la barre d'Articles, avant « Nouvel article » ; « Proposer les allergènes » en est le seul élément pour l'instant. La table est celle d'AL M11 (choix 7 d'AL) : « Offre retenue » et « Prix » restent, « Allergènes » et « Pour 100 g » suivent ; l'inspecteur est celui d'AL M3, le citron vert « Pas saisis »."],
    ["IA-allergenes-menu-rien", "Articles : rien à proposer", () => articles({ over: artMenu(true), pressed: true, typed: true }), "CPT-28.19. Quand aucun ingrédient ni produit revendu n'attend ses allergènes (ici le citron vert saisi « aucun », toujours « à compléter » pour ses valeurs, choix 8 d'AL), l'élément est grisé et la phrase dessous dit pourquoi : il n'y a pas de feuille vide à ouvrir. Le plafond atteint le grise de la même façon, avec sa phrase."],
    ["IA-allergenes-lecture", "Allergènes proposés : la lecture en cours", () => articles({ over: allergensReading, sel: "Citron vert" }), "CPT-28.19. La feuille s'ouvre sur sa lecture, le nombre d'articles demandés dans le titre de l'état (le seul pas saisi des données d'exemple, le citron vert), la ligne de ce qui part sous elle. Puis la liste validée, aux mots et dans l'ordre d'AL (« Œufs »)."],
    ["IA-allergenes-echec", "Allergènes proposés : plus de crédit", () => articles({ over: allergensFailed, sel: "Citron vert" }), "CPT-28.19. Un échec prend la place de la liste, avec la phrase du cœur et « Réessayer » ; rien n'est écrit."],
    ["IA-articles-propose", "Articles : la marque « Proposé par l'IA »", () => articles({ proposed: PROPOSED, sel: "Citron vert" }), "CPT-28.8, CPT-28.19 (Q16, Q17). Après « Enregistrer », chaque article écrit d'une proposition porte « Proposé par l'IA » à côté de ses allergènes, dans le ton orange du « Pas saisis » d'AL, et « à vérifier » quand la proposition l'a dit. L'inspecteur le répète et dit comment l'ôter : enregistrer les allergènes depuis « Modifier ». Ici le citron vert, « aucun » proposé et gardé, sur la table d'AL M11 : la marque passe sous ses allergènes dans la colonne étroite, « à vérifier » dessous quand la proposition l'a dit ; ses valeurs restent à saisir, il reste donc compté « à compléter » (choix 8 d'AL)."],
    ["IA-imprimer-propose", "Imprimer une recette dont un article porte la marque", () => onLabelTab(printWarned), "CPT-28.8 (Q16). La feuille « Imprimer » d'AL, sur l'affiche ici et de même sur les étiquettes : un avertissement nomme les articles marqués, « Voir l'article » ouvre le premier, et « Imprimer » reste possible. Le papier ne porte aucune marque : c'est à la personne de vérifier avant d'afficher."],
    ["IA-etiquette-menu", "Un article : « Lire l'étiquette »", () => articles({ over: [artMore, articleMenu] }), "CPT-28.20. Le menu « … » de l'inspecteur d'un ingrédient ou d'un produit revendu prend « Lire l'étiquette » en premier, avant « Fusionner » et « Supprimer » ; pas sur un emballage, qui n'a pas d'allergènes."],
    ["IA-etiquette-photo", "Lire l'étiquette : choisir ou déposer la photo", () => articles({ over: labelDrop }), "CPT-28.20. Comme la feuille de la photo d'une recette (IA1) : déposer, coller avec ⌘V ou « Choisir une photo », l'iPhone par AirDrop, et la ligne de ce qui part. La photo n'est pas gardée (Q18)."],
    ["IA-etiquette-lecture", "Lire l'étiquette : la lecture en cours", () => articles({ over: labelReading }), "CPT-28.20. La photo à gauche, éteinte, la toupie à droite, « Annuler » seul, comme la photo d'une recette."],
    ["IA-etiquette-champs", "Lire l'étiquette : les champs d'AL", () => articles({ over: labelFields }), "CPT-28.20 (Q18). À droite, les champs de la feuille « Modifier » d'AL dans son ordre : « Nom sur l'étiquette » avec ses mots en gras, les quatorze allergènes, les traces, puis les sept valeurs pour 100 g, les deux « dont » en retrait, l'énergie en kcal. Ni marque ni poids net. Les chiffres sont ceux d'AL pour le chocolat noir 64 %. « Enregistrer sur l'article » écrit tout, et « D'après » dit « Étiquette du fournisseur » avec le fournisseur, le paquet et le jour."],
    ["IA-etiquette-echec", "Lire l'étiquette : une photo sans étiquette", () => articles({ over: labelFailed }), "CPT-28.20. La phrase du cœur à la place des champs, et « Choisir une autre photo ». Des valeurs qui ne tiennent pas ensemble laissent leurs champs vides avec « Les valeurs de l'étiquette ne concordent pas, saisis-les. », le reste s'enregistrant."],
    ["IA-plafond-reglages", "Réglages, Assistant : le plafond atteint", capSettings, "CPT-28.13 (Q6). La ligne « Plafond du mois » sous les dépenses, un montant en dollars tapé sur place, vide pour aucun. Atteint, la phrase dessous le dit dans le ton orange. La fenêtre est celle de CPT-38, défilée jusqu'en bas ; la note de ce qui part ajoute que le plafond vide ne limite rien."],
    ["IA-plafond-controles", "Le plafond atteint, sur une recette", capControls, "CPT-28.13 (Q5, Q6). Chaque usage reste visible et grisé : dans le menu « … », la phrase du cœur sous les trois éléments ; « Demander » grisé dans la barre, la même phrase dans sa bulle d'aide au survol. Une facture qui attend le réseau attend comme avant."],
    ["IA-activite-sources", "Activité : les sources des autres usages", activity, "CPT-28.10 (Q7). Chaque écriture d'un usage est de « Ce poste », sa source en tête du détail : « Depuis un texte. », « Depuis un PDF. », « Réécrit par l'IA. », « Depuis la relecture. », « Depuis une phrase de la palette. », « Depuis Demander. », « Depuis les allergènes proposés. », « Depuis une étiquette. », « Depuis le classeur previsionnel-exemple.xlsx. », « Proposé par l'IA. ». L'inspecteur dit « D'où il vient » : pour un classeur, le nom du fichier, seul détail gardé à côté de la source."],
    ["IA-presentation-lecture", "Proposer la présentation : la lecture en cours", () => F.scrExport(true, presReading), "CPT-28.22. Dans la feuille d'export, la partie « Ta présentation » montre l'écriture en cours à la place de la proposition, avec la ligne de ce qui part, sans coût."],
    ["IA-presentation-echec", "Proposer la présentation : une proposition refusée", () => F.scrExport(true, presFailed), "CPT-28.22 (Q15). Une proposition qui cite un chiffre que le cœur n'a pas envoyé, ou qui tutoie le lecteur, est refusée : la phrase du cœur, « Réessayer » et « Garder le mien »."],
    ["IA-relire-previsionnel-rien", "Relire le prévisionnel : rien à relever", () => F.scrSummary(fcNone), "CPT-28.24. Aucune remarque : le sous-titre dit « Rien à relever. », la feuille dit ce qui a été regardé, « Fermer » et « Relire à nouveau ». La ligne de ce qui part reste, sans coût."],
    ["IA-relire-previsionnel-echec", "Relire le prévisionnel : Anthropic occupé", () => F.scrSummary(fcFailed), "CPT-28.24. Un échec à la place des remarques, avec la phrase du cœur et « Réessayer ». La lecture en cours a la toupie au même endroit."],
    ["IA-classeur-depose", "Un classeur déposé sur le prévisionnel vide", () => F.scrEmpty(wbDrop), "CPT-28.28. Comme les factures déposées : un voile sur le contenu, ce que la fenêtre lit, les formats et ce qui se passe ensuite. « Depuis un classeur » ouvre le panneau du système sur les mêmes formats."],
    ["IA-classeur-feuilles", "Le classeur : choisir les feuilles", () => F.scrEmpty(wbChoose), "CPT-28.28 (Q25). Avant la lecture, la liste des feuilles du classeur avec leur nombre de cellules, toutes cochées à l'ouverture ; ici la personne a décoché « Paie ». Seules les feuilles cochées partent ; « Lire 3 feuilles » le redit. « Choisir un autre fichier » revient au panneau du système."],
    ["IA-classeur-lecture", "Le classeur : la lecture en cours", () => F.scrEmpty(wbReading), "CPT-28.28. Les feuilles envoyées à gauche, éteintes, la toupie à droite, « Annuler » seul. Le brouillon s'affiche ensuite comme validé (Previsionnel-ia-import), sans le coût."],
    ["IA-classeur-numbers", "Le classeur : un fichier Numbers", () => F.scrEmpty(wbRefused), "CPT-28.28 (Q19). Un fichier Numbers est refusé avant tout envoi, avec la phrase du cœur et « Choisir un autre fichier ». Un classeur trop grand l'est de même, avec ses limites."],
    ["IA-source-classeur", "La source « Classeur » dans l'inspecteur", () => widen(fromWorkbook.scrSales(sourceMenu)), "CPT-28.29 (Q20, Q24). Une valeur lue d'un classeur dit sa source avec sa feuille et sa cellule, « Classeur, Hypothèses B2 », là où les autres disent la leur. Son menu ne la propose pas : ouvert, il offre les six autres, et en choisir une ôte la cellule."],
  ],
};
