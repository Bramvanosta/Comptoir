// The screens of milestone AL, allergens and nutrition values (decided by Bram on 2026-12-04, from the proposals
// discussed apart): an article's allergens and values; a recipe's, drawn from its components, in the narrow column of
// its technical sheet with a detail for each; a third tab, "Étiquette", with every detail and the label as it prints;
// "Imprimer…" there offers the poster, the window labels and the product labels. Rows: [key, area, title, build, milestone].
// Example data: the tartelette of the reference, 12 pieces of 100 g.
import { X, T, B, screen, sec, isec, field, tf, COMP, STEPS, recipeActions, pop, popHead, label as plabel, ev, NAV } from "./screens.mjs";
import { posterMini, paperBox, INK, FROM, compAlg, A, ALG, algTags, scrArticle, artEdit } from "./ideas-labo.mjs";

const ALLERGENS = [["wheat", "Gluten"], ["egg", "Oeufs"], ["milk", "Lait"], ["nut", "Fruits à coque"]];
const tags = () => T("div", { style: { display: "flex", gap: 6, flexWrap: "wrap" } }, ALLERGENS.map(([i, n]) => X("Tag", { icon: i }, n)));
const PIECE = [["Énergie", "384 kcal"], ["Matières grasses", "20 g"], ["Sucres", "31 g"], ["Sel", "0,15 g"]];
const lines = (rows) => X("Lines", {}, rows.map(([l, v, d]) => X("Line", { label: l, value: v, ...(d ? { detail: d } : {}) })));
const toolbar = (actions, sub = "Tartes et flans, 12 pièces de 100 g par fournée") =>
  X("Toolbar", { history: true, title: "Tartelette citron meringuée", subtitle: sub, hue: "gold", icon: "tartelette" }, actions);
const steps = () => sec("Déroulé", "40 min de travail, 25 min de four, 2 h de repos", X("List", {}, STEPS.map((s, i) => X("StepRow", { number: i + 1, text: s[0], reading: true, tags: s[1].slice(0, 1) }))));
const qrow = (c, base) => X("ListRow", { hue: c[2], icon: c[3], title: c[0].replace(", pour les moules", ""), subtitle: base ? "Voir sa fiche" : c[1], value: c[4], figure: true });

// 1. On the technical sheet, in its narrow column, as the printed sheet has them
const sheetLeft = (more) => T("div", { style: { display: "flex", flexDirection: "column", gap: 32 } },
  sec("Bases à préparer", "3 recettes", X("List", {}, COMP.slice(0, 3).map((c) => qrow(c, true)))),
  sec("À peser", "2 ingrédients", X("List", {}, COMP.slice(3).map((c) => qrow(c)))),
  sec("Allergènes", "4 sur 14", tags(), B("Détail…", { size: "small" })),
  sec("Valeurs", "une pièce de 100 g", lines(PIECE), B("Détail…", { size: "small" })),
  ...(more || []));
const onSheet = (over) => screen({ nav: "rec", item: "tar", toolbar: toolbar(recipeActions(0)), over,
  content: T("div", { style: { display: "grid", gridTemplateColumns: "328px minmax(0, 1fr)", gap: 24, alignItems: "start" } }, sheetLeft(), steps()) });

// 1c. the values' detail, a sheet over the technical sheet: per 100 g and per piece, and what each component brings
const SHEET_X = 232 + 34, SHEET_W = 980;
const BY = [["Crème citron", "600 g", "lavender", "citron", "1 860 kcal"], ["Pâte sucrée", "360 g", "lavender", "rouleau", "1 710 kcal"],
  ["Meringue italienne", "300 g", "lavender", "meringue", "960 kcal"], ["Beurre doux, pour les moules", "10 g", "gold", "beurre", "75 kcal"], ["Citron vert, zestes", "2 pièces", "green", "citron", null]];
const detail = X("Sheet", { x: SHEET_X, width: SHEET_W, hue: "gold", icon: "tartelette", title: "Valeurs nutritionnelles", text: "Tirées des composants, cuisson comprise." },
  X("SheetPart", {}, T("div", { style: { display: "grid", gridTemplateColumns: "minmax(0, 1fr) minmax(0, 1fr)", gap: 28, alignItems: "start" } },
    X("Table", { columns: ["", { label: "Pour 100 g", align: "end" }, { label: "Une pièce", align: "end" }], rows: [
      ["Énergie", "384 kcal", "384 kcal"], ["Matières grasses", "20 g", "20 g"], ["dont saturées", "12 g", "12 g"], ["Glucides", "46 g", "46 g"],
      ["dont sucres", "31 g", "31 g"], ["Protéines", "5,2 g", "5,2 g"], ["Sel", "0,15 g", "0,15 g"]].map((r) => ({ cells: [{ text: r[0] }, { text: r[1], numeric: true }, { text: r[2], numeric: true }] })) }),
    T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } }, T("span", { className: "pa-label" }, "Par composant, une fournée"),
      X("List", {}, BY.map((c) => X("ListRow", { hue: c[2], icon: c[3], badgeSize: 28, title: c[0], subtitle: c[1], ...(c[4] === null ? { subtitleTone: "warn", flagged: true } : {}) },
        c[4] === null ? B("Saisir", { size: "small" }) : X("Rate", {}, c[4]))))))),
  X("Actions", {}, B("Fermer", { variant: "primary" })));

// 1b. the allergens' detail, a sheet over the technical sheet: what the former "Allergènes" tab showed
const algDetail = X("Sheet", { x: SHEET_X, width: SHEET_W, hue: "lavender", icon: "shield-check", title: "Allergènes", text: "Tirés des composants, à jour du 2 déc. 2026." },
  X("SheetPart", {}, T("div", { style: { display: "grid", gridTemplateColumns: "minmax(0, 1fr) minmax(0, 1fr)", gap: 28, alignItems: "start" } },
    T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } }, T("span", { className: "pa-label" }, "Contient, 4"),
      X("List", {}, FROM.map(([k, from, via]) => X("ListRow", { hue: "amber", icon: A[k].icon, badgeSize: 28, title: A[k].name, subtitle: from + ", par " + via }))),
      T("span", { className: "pa-label", style: { marginTop: 12 } }, "Ne contient pas, 10"),
      T("div", { style: { display: "flex", gap: 6, flexWrap: "wrap" } }, ALG.filter(([k]) => !FROM.some(([f]) => f === k)).map(([, ic, n]) => X("Tag", { tone: "outline", icon: ic }, n)))),
    T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } }, T("span", { className: "pa-label" }, "Par composant, 1 à compléter"),
      X("List", {}, compAlg.map((c) => X("ListRow", { hue: c[2], icon: c[3], badgeSize: 28, title: c[0], subtitle: c[1], ...(c[4] === null ? { subtitleTone: "warn", flagged: true } : {}) },
        c[4] === null ? B("Saisir", { size: "small" }) : algTags(c[4]))))))),
  X("Actions", {}, B("Fermer", { variant: "primary" })));

// 2. one third tab, "Étiquette": what a label of the recipe says, allergens and values together
const label = T("div", { style: { width: 236, padding: "14px 14px", boxSizing: "border-box", background: "#fff", color: "#231626", borderRadius: 4, boxShadow: "0 0 0 1px var(--line), 0 2px 8px rgba(0,0,0,.08)", display: "flex", flexDirection: "column", gap: 7, fontSize: 10, lineHeight: "14px" } },
  T("b", { style: { fontSize: 13 } }, "Tartelette citron meringuée"),
  T("span", {}, T("b", {}, "Ingrédients : "), "crème citron (sucre, ", T("b", {}, "oeufs"), ", jus de citron, ", T("b", {}, "beurre"), "), pâte sucrée (", T("b", {}, "farine de blé"), ", ", T("b", {}, "beurre"), ", sucre glace, poudre d'", T("b", {}, "amande"), ", ", T("b", {}, "oeufs"), "), meringue italienne (sucre, blancs d'", T("b", {}, "oeufs"), "), citron vert."),
  T("span", {}, "Pour 100 g : 384 kcal ; matières grasses 20 g dont saturées 12 g ; glucides 46 g dont sucres 31 g ; protéines 5,2 g ; sel 0,15 g."),
  T("span", { style: { color: "#6b5868" } }, "Pâtisserie exemple. À consommer dans les 2 jours."));
const LABEL_W = 236;
const labelTabBar = () => toolbar([X("Segmented", { items: ["Fiche technique", "Édition", "Étiquette"], selected: 2, label: "Vue" }), X("ToolbarSeparator"), B("Imprimer…", { icon: "printer" }), X("IconButton", { icon: "ellipsis", label: "Plus", variant: "default" })]);
// the tab keeps every detail, laid out as the other screens of a recipe: what it contains and its values in the content,
// the label as it prints and what is missing in the inspector
export const onLabelTab = (over) => screen({ nav: "rec", item: "tar", over, toolbar: labelTabBar(),
  content: [
    sec("Allergènes", "4 sur 14, tirés des composants", X("List", {}, FROM.map(([k, from, via]) => X("ListRow", { hue: "amber", icon: A[k].icon, title: A[k].name, subtitle: from + ", par " + via })))),
    sec("Valeurs", "tirées des composants, cuisson comprise", X("Table", { columns: ["", { label: "Pour 100 g", align: "end" }, { label: "Une pièce", align: "end" }], rows: [
      ["Énergie", "384 kcal", "384 kcal"], ["Matières grasses", "20 g", "20 g"], ["Glucides", "46 g", "46 g"], ["dont sucres", "31 g", "31 g"], ["Protéines", "5,2 g", "5,2 g"], ["Sel", "0,15 g", "0,15 g"]].map((r) => ({ cells: [{ text: r[0] }, { text: r[1], numeric: true }, { text: r[2], numeric: true }] })) })),
  ],
  inspector: [
    isec("Étiquette produit", "70 × 42 mm", label),
    isec("Incomplet", "", X("Lines", {}, X("Line", { swatch: "warn", label: "Citron vert", detail: "allergènes et valeurs pas saisis" }, B("Saisir", { size: "small" })))),
    isec("Ne contient pas", "10", T("div", { style: { display: "flex", gap: 6, flexWrap: "wrap" } }, ALG.filter(([k]) => !FROM.some(([f]) => f === k)).map(([, ic, n]) => X("Tag", { tone: "outline", icon: ic }, n)))),
  ] });

// 2b, 2c. "Imprimer…" offers the three: the poster, the window labels (8 to an A4 sheet), the product labels (21 to a sheet).
// A sheet of labels mixes recipes: the recipe of the tab comes first, others are added, each with its number of labels.
const SH = { tar: ["Tartelette citron meringuée", "gold", "tartelette", ["gluten", "oeufs", "lait", "fruits-a-coque"]], flan: ["Flan pâtissier", "gold", "flan", ["gluten", "oeufs", "lait"]],
  sable: ["Sablé breton", "amber", "sable", ["gluten", "oeufs", "lait"]], fin: ["Financier noisette", "amber", "financier", ["oeufs", "lait", "fruits-a-coque"]] };
const fill = (picks) => picks.flatMap(([k, n]) => Array.from({ length: n }, () => k));
const winSheet = (picks) => paperBox({ width: LABEL_W, height: 334, padding: 10, display: "grid", gridTemplateColumns: "1fr 1fr", gridTemplateRows: "repeat(4, 1fr)", gap: 6 },
  fill(picks).map((k) => T("div", { style: { border: "1px dashed #d8cfd5", borderRadius: 3, padding: 6, display: "flex", flexDirection: "column", gap: 5 } }, T("b", { style: { fontSize: 8 } }, SH[k][0]),
    T("div", { style: { display: "flex", gap: 3, flexWrap: "wrap" } }, SH[k][3].map((a) => T("span", { style: { width: 16, height: 16, borderRadius: 8, background: INK, color: "#fff", display: "flex", alignItems: "center", justifyContent: "center" } }, X("Icon", { name: A[a].icon, size: 10 })))))));
const bar = (w) => T("i", { style: { display: "block", height: 2, width: w, background: "#d8cfd5", borderRadius: 1 } });
const prodSheet = (picks) => paperBox({ width: LABEL_W, height: 334, padding: 8, display: "grid", gridTemplateColumns: "repeat(3, 1fr)", gridTemplateRows: "repeat(7, 1fr)", gap: 4 },
  fill(picks).map((k) => T("div", { style: { border: "1px dashed #d8cfd5", borderRadius: 2, padding: "4px 5px", display: "flex", flexDirection: "column", gap: 3, overflow: "hidden" } },
    T("b", { style: { fontSize: 5.5, lineHeight: "7px", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" } }, SH[k][0]), bar("100%"), bar("90%"), bar("70%"), bar("80%"))));
const picksList = (picks, of) => T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } },
  T("div", { style: { display: "flex", justifyContent: "space-between" } }, T("span", { className: "pa-label" }, "Sur la feuille"), T("span", { className: "pa-muted", style: { fontSize: 12 } }, `${picks.reduce((t, [, n]) => t + n, 0)} sur ${of}`)),
  X("List", {}, picks.map(([k, n]) => X("ListRow", { hue: SH[k][1], icon: SH[k][2], badgeSize: 28, title: SH[k][0] }, X("Stepper", { value: String(n) })))),
  T("div", {}, B("Ajouter une recette…", { icon: "plus", size: "small" })));
const FORMATS = ["Affiche", "Étiquettes vitrine", "Étiquettes produit"];
export const printSheet = (sel, preview, side, act) => X("Sheet", { x: 306, width: 900, icon: "printer", hue: "amber", title: "Imprimer", text: "Tartelette citron meringuée" },
  X("SheetPart", {}, T("div", { style: { display: "grid", gridTemplateColumns: LABEL_W + "px minmax(0, 1fr)", gap: 28, alignItems: "start" } },
    T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } }, preview, T("span", { className: "pa-muted", style: { fontSize: 12 } }, sel === 1 ? "A4, 8 étiquettes de 105 × 74 mm" : sel === 2 ? "A4, 21 étiquettes de 70 × 42 mm" : "A4, une recette par page")),
    T("div", { style: { display: "flex", flexDirection: "column", gap: 16 } },
      field("Format", X("Segmented", { items: FORMATS, selected: sel, label: "Format" })), ...side))),
  X("Actions", {}, B("Annuler"), B("Enregistrer en PDF…"), B(act, { variant: "primary" })));
const WIN = [["tar", 2], ["flan", 2], ["sable", 2], ["fin", 2]];
const PROD = [["tar", 12], ["sable", 9]];
const printWindow = printSheet(1, winSheet(WIN), [picksList(WIN, 8),
  field("Imprimante", X("PopUpButton", { icon: "printer", value: "Imprimante du bureau" })),
  field("Feuilles", T("div", { style: { width: 120 } }, X("Stepper", { value: "1" })))], "Imprimer");
const printProduct = printSheet(2, prodSheet(PROD), [picksList(PROD, 21),
  field("Fait le", T("div", { style: { width: 160 } }, tf("4 déc. 2026", { numeric: true }))),
  field("Imprimante", X("PopUpButton", { icon: "printer", value: "Imprimante du bureau" })),
  X("Callout", { tone: "info", compact: true }, T("p", {}, "Tartelette : citron vert, allergènes et valeurs pas saisis."))], "Imprimer");

const printPoster = printSheet(0, posterMini, [
  field("Imprimante", X("PopUpButton", { icon: "printer", value: "Imprimante du bureau" })),
  field("Copies", T("div", { style: { width: 120 } }, X("Stepper", { value: "1" }))),
  field("Couleur", X("Segmented", { items: ["Couleur", "Noir et blanc"], selected: 1, label: "Couleur" }))], "Imprimer");

const A_ = "Allergènes et valeurs";
const SCREENS_AL_FIRST = [
  ["AL-article", A_, "Les allergènes et les valeurs d'un article", () => scrArticle({ nav: "ach", item: "art" }), "AL"],
  ["AL-article-modifier", A_, "Modifier les allergènes et les valeurs d'un article", () => scrArticle({ nav: "ach", item: "art" }, artEdit), "AL"],
  ["AL-fiche", A_, "Sur la fiche technique, les allergènes et les valeurs", () => onSheet(), "AL"],
  ["AL-detail-allergenes", A_, "Le détail des allergènes, par composant", () => onSheet(algDetail), "AL"],
  ["AL-detail-valeurs", A_, "Le détail des valeurs, par composant", () => onSheet(detail), "AL"],
  ["AL-etiquette", A_, "L'onglet Étiquette", () => onLabelTab(), "AL"],
  ["AL-imprimer-affiche", A_, "Imprimer l'affiche des allergènes", () => onLabelTab(printPoster), "AL"],
  ["AL-imprimer-vitrine", A_, "Imprimer les étiquettes vitrine, 8 par feuille", () => onLabelTab(printWindow), "AL"],
  ["AL-imprimer-produit", A_, "Imprimer les étiquettes produit, 21 par feuille", () => onLabelTab(printProduct), "AL"],
];

// ======================= The missing mockups of AL, M1 to M13 =======================
// Drawn on 2026-12-23 on Bram's answers of that day (docs/decisions.md, "The choices of the tickets of AL"), for the
// screens and states the mockups above do not draw (docs/tickets/26-allergens-nutrition-labels/questions-for-bram.md,
// "Missing mockups"). They take the figures of the core's example data as the tickets of epic 26 give them, the three
// recipes renamed (choice 22), "Œufs" as Annex II writes it, and no label ending with an ellipsis. Validated by Bram on
// 2026-12-24 with the thirteen calls of their drawing (docs/decisions.md, "The missing mockups of AL"); each row keeps its
// note on what it shows and which ticket uses it.

// ---------- what the set holds ----------
const AN = (k) => (k === "oeufs" ? "Œufs" : A[k].name);
const atag = (k) => X("Tag", { icon: A[k].icon }, AN(k));
const otag = (k, text) => X("Tag", { tone: "outline", icon: A[k].icon }, text || AN(k));
const wrapRow = (...kids) => T("div", { style: { display: "flex", gap: 6, flexWrap: "wrap", alignItems: "center" } }, ...kids);
const notIn = (ks) => ALG.filter(([k]) => !ks.includes(k)).map(([k]) => k);
const muted = (t, style) => T("span", { className: "pa-muted", style: { fontSize: 12, ...style } }, t);
// a text whose words between ** are bold, as the core writes its runs
const runs = (s) => s.split("**").map((p, i) => (i % 2 ? T("b", {}, p) : p));
const DAY = "30 nov. 2026";
const VENUE = "Pâtisserie exemple";
const SEG3 = ["Fiche technique", "Édition", "Étiquette"];
const actions3 = (mode) => [X("Segmented", { items: SEG3, selected: mode, label: "Vue" }), X("ToolbarSeparator"),
  mode === 1 ? B("Main d'oeuvre", { pressed: true, icon: "hand" }) : B("Imprimer", { icon: "printer" }), X("IconButton", { icon: "ellipsis", label: "Plus", variant: "default" })];
const rbar = (r, mode, sub) => X("Toolbar", { history: true, title: r.name, subtitle: sub || r.sub, hue: r.hue, icon: r.icon }, actions3(mode));
const vtable = (cols, rows) => X("Table", { columns: ["", ...cols.map((c) => ({ label: c, align: "end" }))], rows: rows.map((r) => ({ cells: [{ text: r[0], ...(r[0].startsWith("dont") ? { tone: "muted" } : {}) }, ...r.slice(1).map((v) => ({ text: v, numeric: true }))] })) });
const ROWS7 = ["Énergie", "Matières grasses", "dont saturées", "Glucides", "dont sucres", "Protéines", "Sel"];
const rows7 = (...cols) => ROWS7.map((l, i) => [l, ...cols.map((c) => c[i])]);
const four = (v) => X("Lines", {}, [["Énergie", v[0]], ["Matières grasses", v[1]], ["Sucres", v[4]], ["Sel", v[6]]].map(([l, x]) => X("Line", { label: l, value: x })));

// the recipes, as the example data holds them (CPT-26.15): what brings each allergen, the values, the list, the label
const R = {
  tar: { name: "Tartelette citron meringuée", hue: "gold", icon: "tartelette", item: "tar", sub: "Tartes et flans, 12 pièces de 100 g par fournée",
    has: [["gluten", "Crème citron, pâte sucrée, par farine T55"], ["oeufs", "Crème citron, pâte sucrée, meringue italienne, par oeufs entiers liquides"], ["lait", "Crème citron, pâte sucrée, beurre doux 82 % pour les moules, par beurre doux 82 %"]], traces: [],
    per100: ["494 kcal", "27 g", "16 g", "57 g", "47 g", "6,3 g", "0,13 g"], piece: ["494 kcal", "27 g", "16 g", "57 g", "47 g", "6,3 g", "0,13 g"],
    list: "crème citron (jus de citron, **beurre**, sucre, crème pâtissière vanille (**œufs**, sucre, farine de **blé**), **œufs**), pâte sucrée (farine de **blé**, **beurre**, sucre, **œufs**), meringue italienne (sucre, **œufs**), citron vert, **beurre**",
    decl: "énergie 2 065 kJ / 494 kcal ; matières grasses 27 g, dont acides gras saturés 16 g ; glucides 57 g, dont sucres 47 g ; protéines 6,3 g ; sel 0,13 g" },
  cookie: { name: "Cookie chocolat", hue: "amber", icon: "cookie", item: "bis", sub: "Biscuits, 24 pièces de 55 g par fournée",
    has: [["gluten", "Farine T55"], ["oeufs", "Oeufs entiers liquides"], ["soja", "Chocolat noir 64 %"], ["lait", "Beurre doux 82 %, chocolat noir 64 %"]],
    traces: [["fruits-a-coque", "Chocolat noir 64 %"]],
    per100: ["517 kcal", "33 g", "20 g", "47 g", "25 g", "7,2 g", "0,06 g"], piece: ["285 kcal", "18 g", "11 g", "26 g", "14 g", "4,0 g", "0,03 g"],
    list: "farine de **blé**, chocolat noir 64 % (pâte de cacao, sucre, beurre de cacao, émulsifiant : lécithine de **soja**, **lait** entier en poudre), **beurre**, sucre, **œufs**",
    decl: "énergie 2 157 kJ / 517 kcal ; matières grasses 33 g, dont acides gras saturés 20 g ; glucides 47 g, dont sucres 25 g ; protéines 7,2 g ; sel 0,06 g" },
  pb: { name: "Paris-brest individuel", hue: "copper", icon: "paris-brest", item: "cho", sub: "Choux, 10 pièces par fournée",
    has: [["gluten", "Crème pâtissière vanille, farine T55, par farine T55"], ["oeufs", "Crème pâtissière vanille, oeufs entiers liquides, par oeufs entiers liquides"], ["lait", "Beurre doux 82 %, par beurre doux 82 %"]], traces: [],
    piece: ["621 kcal", "48 g", "27 g", "30 g", "13 g", "17 g", "0,40 g"],
    list: "**œufs**, **beurre**, crème pâtissière vanille (**œufs**, sucre, farine de **blé**), farine de **blé**" },
  cc: { name: "Crème citron", hue: "lavender", icon: "citron", item: "bas", sub: "Bases, 1,5 kg par fournée",
    has: [["gluten", "Crème pâtissière vanille, par farine T55"], ["oeufs", "Crème pâtissière vanille, oeufs entiers liquides, par oeufs entiers liquides"], ["lait", "Beurre doux 82 %, par beurre doux 82 %"]], traces: [],
    per100: ["437 kcal", "29 g", "17 g", "39 g", "37 g", "5,6 g", "0,12 g"],
    list: "jus de citron, **beurre**, sucre, crème pâtissière vanille (**œufs**, sucre, farine de **blé**), **œufs**",
    decl: "énergie 1 822 kJ / 437 kcal ; matières grasses 29 g, dont acides gras saturés 17 g ; glucides 39 g, dont sucres 37 g ; protéines 5,6 g ; sel 0,12 g" },
  the: { name: "Thé vert sencha", hue: "copper", icon: "tasse-the", sub: "Boissons, 1 tasse, sans valeurs nutritionnelles",
    has: [["lait", "Sur demande, par lait entier"]], traces: [], list: "sucre, thé vert en vrac" },
};
const ks = (r) => r.has.map(([k]) => k);

// the product label as the inspector shows it, its text as it prints (CPT-26.9, CPT-26.19)
const labelCard = (r, { decl = true, demand } = {}) => T("div", { style: { width: 236, padding: 14, boxSizing: "border-box", background: "#fff", color: INK, borderRadius: 4, boxShadow: "0 0 0 1px var(--line), 0 2px 8px rgba(0,0,0,.08)", display: "flex", flexDirection: "column", gap: 7, fontSize: 10, lineHeight: "14px" } },
  T("b", { style: { fontSize: 13 } }, r.name),
  T("span", {}, T("b", {}, "Ingrédients : "), ...runs(r.list), "."),
  r.traces.length ? T("span", {}, "Peut contenir : ", r.traces.map(([k]) => AN(k).toLowerCase()).join(", "), ".") : null,
  demand ? T("span", {}, ...runs(demand)) : null,
  decl && r.decl ? T("span", {}, "Pour 100 g : ", r.decl, ".") : null,
  T("span", { style: { color: "#6b5868" } }, `${VENUE}, fait le ${DAY}`));
const noTags = (r) => wrapRow(...notIn(ks(r)).map((k) => otag(k)));

// ---------- M1. The weight of a piece after baking: the yield's form, the column and the tab before it ----------
const box = (on) => T("span", { style: { width: 16, height: 16, flex: "none", borderRadius: 4, display: "inline-flex", alignItems: "center", justifyContent: "center", ...(on ? { background: "var(--accent)", color: "var(--on-accent)" } : { border: "1px solid var(--line-strong)", background: "var(--surface)" }) } }, on ? X("Icon", { name: "check", size: 12, strokeWidth: 3 }) : null);
const check = (on, text, hint) => T("div", { style: { display: "flex", gap: 10, alignItems: "flex-start" } }, T("span", { style: { marginTop: 1 } }, box(on)),
  T("span", { style: { display: "flex", flexDirection: "column", gap: 2 } }, T("span", { style: { fontSize: 13, fontWeight: 600 } }, text), T("span", { className: "pa-hint" }, hint)));
// the form of the yield, opened from the subtitle in Édition (yield-form.tsx), with its two new fields
const yieldPop = (y) => pop(330, 56, 440, popHead("Rendement de la recette"),
  X("FieldGrid", { columns: "0.8fr 1fr 1.2fr", align: "start" }, field("Rendement", tf(y.qty, { align: "end", numeric: true })), field("Unité", X("PopUpButton", { fill: true, value: "Pièces" })), field("Nom d'une pièce", tf(y.noun), "Au pluriel, comme parts ou entremets.")),
  field("Poids d'une pièce après cuisson", T("div", { style: { width: 120 } }, tf(y.weight, { align: "end", numeric: true, ...(y.weight ? { focused: !y.free } : { placeholder: "g" }) })), "Pèse une pièce cuite, une fois. Les valeurs pour 100 g en ont besoin."),
  check(y.free, "Sans valeurs nutritionnelles", "Pour une infusion, dont les valeurs ne se tirent pas des feuilles : ses allergènes seuls, sur l'onglet Étiquette et les étiquettes."),
  X("Actions", {}, B("Annuler"), B("Enregistrer", { variant: "primary" })));
const crow = (hue, icon, title, sub, qty, cost, tone) => X("ListRow", { hue, icon, title, subtitle: sub, value: cost, ...(tone ? { subtitleTone: tone } : {}) }, X("Stepper", { value: qty }), X("IconButton", { icon: "trash-2", label: "Retirer " + title }));
const PB_COMP = [["lavender", "vanille", "Crème pâtissière vanille", "Recette, base", "360 g", "1,48 €"], ["gold", "beurre", "Beurre doux 82 %", "Ingrédient", "450 g", "4,23 €"], ["slate", "farine", "Farine T55", "Ingrédient", "200 g", "0,18 €"], ["amber", "egg", "Oeufs entiers liquides", "Ingrédient", "850 g", "3,91 €"]];
const PB_STEPS = [["Porter le beurre à ébullition avec l'eau, dessécher la farine, puis incorporer les oeufs.", [{ icon: "hand", label: "Travail 15 min" }]],
  ["Pocher dix couronnes et les cuire à 170 °C, four ventilé, sans ouvrir la porte.", [{ icon: "flame", label: "Four ventilé 40 min" }]],
  ["Couper les couronnes refroidies et les garnir de crème pâtissière.", [{ icon: "hand", label: "Travail 8 min" }]]];
const pbEdit = (over) => screen({ nav: "rec", item: "cho", toolbar: rbar(R.pb, 1, "Choux, 10 pièces par fournée, vendue sur 2 canaux"), over,
  content: [sec("Composants", "4", X("List", {}, PB_COMP.map((c) => crow(...c)), X("ListAddRow", { icon: "search", shortcut: "⇧⌘A" }, "Ajouter un article ou une recette"))),
    sec("Étapes", "3, avec 33 min de travail et 40 min de four", X("List", {}, PB_STEPS.map((s, i) => X("StepRow", { number: i + 1, text: s[0], tags: s[1] }))))],
  inspector: [isec("Coût de revient complet", "", X("Figure", { value: "2,88 €", unit: "par pièce" }), T("p", { className: "pa-isec-text" }, "28,77 € la fournée de 10 pièces, avant les coûts de chaque canal."))] });

// the narrow column of the technical sheet, for any recipe: its bases, what to weigh, its allergens and its values
const qrow2 = ([hue, icon, title, sub, qty]) => X("ListRow", { hue, icon, title, subtitle: sub, value: qty, figure: true });
const column = ({ bases = [], weigh, alg, values }) => T("div", { style: { display: "flex", flexDirection: "column", gap: 32 } },
  bases.length ? sec("Bases à préparer", `${bases.length} recette${bases.length > 1 ? "s" : ""}`, X("List", {}, bases.map(qrow2))) : null,
  sec("À peser", `${weigh.length} ingrédient${weigh.length > 1 ? "s" : ""}`, X("List", {}, weigh.map(qrow2))),
  sec("Allergènes", alg.meta, T("div", { style: { display: "flex", flexDirection: "column", gap: 10 } }, ...alg.body), B("Détail", { size: "small" })),
  sec("Valeurs", values.meta, T("div", { style: { display: "flex", flexDirection: "column", gap: 10 } }, ...values.body), B("Détail", { size: "small" })));
const sheetScreen = (r, col, steps, meta, over) => screen({ nav: "rec", item: r.item, toolbar: rbar(r, 0), over,
  content: T("div", { style: { display: "grid", gridTemplateColumns: "328px minmax(0, 1fr)", gap: 24, alignItems: "start" } }, col,
    sec("Déroulé", meta, X("List", {}, steps.map((s, i) => X("StepRow", { number: i + 1, text: s[0], reading: true, tags: s[1].slice(0, 1) }))))) });
const warnLine = (lab, detail, act) => X("Lines", {}, X("Line", { swatch: "warn", label: lab, detail }, B(act || "Saisir", { size: "small" })));
const pbColumn = column({ bases: [["lavender", "vanille", "Crème pâtissière vanille", "Voir sa fiche", "360 g"]],
  weigh: [["amber", "egg", "Oeufs entiers liquides", "Ingrédient", "850 g"], ["gold", "beurre", "Beurre doux 82 %", "Ingrédient", "450 g"], ["slate", "farine", "Farine T55", "Ingrédient", "200 g"]],
  alg: { meta: "3 sur 14", body: [wrapRow(...ks(R.pb).map(atag))] },
  values: { meta: "une pièce", body: [four(R.pb.piece), warnLine("Pour 100 g", "poids d'une pièce après cuisson à saisir")] } });
const pbSheet = () => sheetScreen(R.pb, pbColumn, PB_STEPS, "33 min de travail, 40 min de four");

// the tab Étiquette, for any recipe: its allergens and traces, its values, and in the inspector the label and what is missing
const algList = (r) => X("List", {}, r.has.map(([k, from]) => X("ListRow", { hue: "amber", icon: A[k].icon, title: AN(k), subtitle: from })));
const labelTab = (r, { values, inspector, over, sub }) => screen({ nav: "rec", item: r.item, over, toolbar: rbar(r, 2, sub),
  content: [
    sec("Allergènes", `${r.has.length} sur 14, tirés des composants`, algList(r)),
    r.traces.length ? sec("Peut contenir", `${r.traces.length}, les traces de ses composants`, X("List", {}, r.traces.map(([k, from]) => X("ListRow", { hue: "grey", icon: A[k].icon, title: AN(k), subtitle: from })))) : null,
    values,
  ], inspector });
const pbTab = () => labelTab(R.pb, {
  values: sec("Valeurs", "tirées des composants, cuisson comprise ; pour 100 g, le poids après cuisson manque", vtable(["Une pièce"], rows7(R.pb.piece))),
  inspector: [isec("Étiquette produit", "70 × 42,3 mm", labelCard(R.pb)),
    isec("Incomplet", "", warnLine("Poids après cuisson à saisir", "les valeurs pour 100 g l'attendent, l'étiquette les imprime sans")),
    isec("Ne contient pas", "11", noTags(R.pb))] });

// ---------- M2. The sheet "Modifier": the name on the label, its marks and its list, and the source of the values ----------
const chips2 = (on) => T("div", { style: { display: "flex", flexWrap: "wrap", gap: 6 } }, ALG.map(([k, ic]) => X("Chip", { hue: on.includes(k) ? "amber" : "grey", icon: ic, selected: on.includes(k) }, AN(k))));
const area = (text, { placeholder, focused } = {}) => T("div", { className: "pa-field" + (text ? "" : " is-placeholder") + (focused ? " is-focused" : ""), style: { height: "auto", minHeight: 28, padding: "5px 10px", whiteSpace: "normal", lineHeight: "18px" } }, text || placeholder);
const preview = (text, tone) => T("div", { style: { display: "flex", gap: 8, alignItems: "baseline", fontSize: 12, lineHeight: "17px" } }, T("span", { className: "pa-label", style: { flex: "none" } }, "Sur l'étiquette"),
  T("span", { style: tone ? { color: "var(--" + tone + ")" } : {} }, ...runs(text)));
const VALS = (v) => [["Énergie", v[0]], ["Matières grasses", v[1]], ["dont saturées", v[2]], ["Glucides", v[3]], ["dont sucres", v[4]], ["Protéines", v[5]], ["Sel", v[6]]];
const valueFields = (v, hint) => T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } }, plabel("Valeurs pour 100 g"),
  ...VALS(v).map(([l, x]) => T("div", { style: { display: "grid", gridTemplateColumns: "minmax(0, 1fr) 104px", alignItems: "center", gap: 12 } },
    T("span", { style: { fontSize: 13, ...(l.startsWith("dont") ? { paddingLeft: 12, color: "var(--muted)" } : {}) } }, l), tf(x, { numeric: true, align: "end", ...(x ? {} : { placeholder: l === "Énergie" ? "kcal" : "g" }) }))),
  hint ? T("span", { className: "pa-hint" }, hint) : null);
const MARKS = "Mets entre astérisques les mots à mettre en gras, les allergènes. Un article fait de plusieurs ingrédients recopie la liste que son fournisseur imprime.";
const editSheet = ({ hue, icon, title, name, nameHint, prev, on, kinds, traces, values, valuesHint, source, sourceHint, algHint }) => X("Sheet", { x: 290, width: 940, hue, icon, title, text: "Le nom sur l'étiquette, les allergènes et les valeurs pour 100 g." },
  X("SheetPart", {}, T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } }, field("Nom sur l'étiquette", name, nameHint), prev)),
  X("SheetPart", { divided: true }, T("div", { style: { display: "grid", gridTemplateColumns: "minmax(0, 1fr) 280px", gap: 32, alignItems: "start" } },
    T("div", { style: { display: "flex", flexDirection: "column", gap: 16 } },
      field("Allergènes", kinds ? T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } }, chips2(on), ...kinds) : chips2(on), algHint),
      field("Traces possibles", wrapRow(...traces.map((k) => X("Chip", { hue: "amber", icon: A[k].icon, selected: true }, AN(k))), B("Ajouter", { size: "small", icon: "plus" }))),
      field("D'après", X("PopUpButton", { value: source }), sourceHint)),
    valueFields(values, valuesHint))),
  X("Actions", {}, B("Annuler"), B("Enregistrer", { variant: "primary" })));
const CHOCO = ["565", "41", "25", "38", "34", "8,1", "0,02"];
const CHOCO_LIST = "chocolat noir 64 % (pâte de cacao, sucre, beurre de cacao, émulsifiant : lécithine de *soja*, *lait* entier en poudre)";
const editChoco = editSheet({ hue: "copper", icon: "chocolat", title: "Chocolat noir 64 %", name: area(CHOCO_LIST, { focused: true }), nameHint: MARKS,
  prev: preview("chocolat noir 64 % (pâte de cacao, sucre, beurre de cacao, émulsifiant : lécithine de **soja**, **lait** entier en poudre)"),
  on: ["soja", "lait"], traces: ["fruits-a-coque"], values: CHOCO.map((v, i) => v + (i ? " g" : " kcal")), source: "Étiquette du fournisseur", sourceHint: `Chocolatier exemple, sac de 5 kg, l'offre retenue le jour de l'enregistrement` });
const editChocoPlain = editSheet({ hue: "copper", icon: "chocolat", title: "Chocolat noir 64 %", name: area("chocolat noir 64 %", { focused: true }), nameHint: MARKS,
  prev: T("div", { style: { display: "flex", flexDirection: "column", gap: 6 } }, preview("chocolat noir 64 % (**soja**, **lait**)"),
    X("Callout", { tone: "info", compact: true }, T("p", {}, "Aucun mot entre astérisques : ses allergènes suivent son nom entre parenthèses, en gras. Les recettes qui l'utilisent le disent à compléter sur leur onglet Étiquette, tant que son nom ne les nomme pas."))),
  on: ["soja", "lait"], traces: ["fruits-a-coque"], values: CHOCO.map((v, i) => v + (i ? " g" : " kcal")), source: "Étiquette du fournisseur", sourceHint: "Chocolatier exemple, sac de 5 kg, l'offre retenue le jour de l'enregistrement" });
const SOURCES = [{ label: "Étiquette du fournisseur", highlighted: true }, { label: "Fiche technique du fournisseur" }, { label: "Table de référence" }, { label: "Estimé" }];
const editLime = editSheet({ hue: "green", icon: "citron", title: "Citron vert", name: area("", { placeholder: "Citron vert" }), nameHint: MARKS + " Vide, l'étiquette dit son nom.",
  prev: preview("citron vert"), on: [], traces: [], values: ["", "", "", "", "", "", ""], valuesHint: "Les sept ensemble, ou aucune. 0 est une valeur.",
  algHint: "Aucun allumé à l'enregistrement : il n'en contient aucun. Tant qu'il n'est pas enregistré, il est à compléter.", source: "Étiquette du fournisseur", sourceHint: "Primeur exemple, filet de 1 kg, l'offre retenue le jour de l'enregistrement" });

// ---------- M3, M11. The articles: the table with its prices and its allergens, and the inspector of an article not typed or typed "aucun" ----------
// [name, hue, icon, type, supplier, pack, price, unit, since, allergens (null: not typed, undefined: packaging), traces, kcal]
const ARTS = [
  ["Beurre doux 82 %", "gold", "beurre", "Ingrédient, 2 offres", "Laiterie exemple", "plaque de 1 kg", "9,40 €", "kg", "12 nov.", ["lait"], [], "745"],
  ["Boîte à tartelette", "blue", "boite", "Emballage", "Emballages exemple", "lot de 100", "0,28 €", "pièce", "8 sept.", undefined],
  ["Café en grains", "copper", "coffee", "Ingrédient", "Grossiste exemple", "sachet de 1 kg", "25,00 €", "kg", "3 nov.", [], [], "350"],
  ["Chocolat en poudre", "copper", "chocolat", "Ingrédient", "Chocolatier exemple", "sac de 1 kg", "16,24 €", "kg", "3 nov.", [], ["lait"], "400"],
  ["Chocolat noir 64 %", "copper", "chocolat", "Ingrédient", "Chocolatier exemple", "sac de 5 kg", "14,80 €", "kg", "2 oct.", ["soja", "lait"], ["fruits-a-coque"], "565"],
  ["Citron jaune", "gold", "citron", "Ingrédient", "Primeur exemple", "cagette de 5 kg", "3,20 €", "kg", "17 nov.", [], [], "29"],
  ["Citron vert", "green", "citron", "Ingrédient", "Primeur exemple", "filet de 1 kg", "2,00 €", "kg", "17 nov.", null],
  ["Farine T55", "slate", "farine", "Ingrédient", "Minoterie exemple", "sac de 25 kg", "0,92 €", "kg", "3 nov.", ["gluten"], [], "349"],
  ["Gobelet à emporter", "blue", "gobelet", "Emballage", "Emballages exemple", "lot de 100", "0,12 €", "pièce", "3 nov.", undefined],
  ["Lait entier", "blue", "milk", "Ingrédient", "Laiterie exemple", "brique de 1 l", "1,00 €", "l", "17 nov.", ["lait"], [], "65"],
  ["Limonade 33 cl", "copper", "limonade", "Revendu tel quel", "Grossiste exemple", "pack de 24", "1,10 €", "pièce", "3 nov.", [], [], "40"],
  ["Oeufs entiers liquides", "amber", "egg", "Ingrédient", "Grossiste exemple", "bidon de 2 kg", "4,60 €", "kg", "20 oct.", ["oeufs"], [], "140"],
  ["Purée de framboise", "rose", "framboise", "Ingrédient", null, null, null, null, null, [], [], "50"],
  ["Sachet kraft", "blue", "package", "Emballage", "Emballages exemple", "lot de 500", "0,05 €", "pièce", "8 sept.", undefined],
  ["Sucre semoule", "slate", "sucre", "Ingrédient", "Grossiste exemple", "sac de 10 kg", "1,35 €", "kg", "3 nov.", [], [], "400"],
  ["Thé matcha", "green", "matcha", "Ingrédient", "Grossiste exemple", "boîte de 100 g", "130,00 €", "kg", "3 nov.", [], [], "320"],
  ["Thé vert en vrac", "green", "the", "Revendu tel quel", "Grossiste exemple", "sachet de 1 kg", "38,00 €", "kg", "8 sept.", [], [], "290"],
];
const algCell = (a, nm = AN) => a[9] === undefined ? "" : a[9] === null ? { rate: "Pas saisis", tone: "warn" }
  : a[9].length ? { text: [a[9].map((k, i) => (i ? nm(k).toLowerCase() : nm(k))).join(", "), ...(a[10].length ? ["traces de " + a[10].map((k) => AN(k).toLowerCase()).join(", ")] : [])].join(", "), numeric: false }
  : a[10].length ? { text: "Traces de " + a[10].map((k) => AN(k).toLowerCase()).join(", "), numeric: false } : { text: "aucun", tone: "muted", numeric: false };
const artTable2 = (sel, narrow, nm) => X("Table", { columns: ["Article", { label: "Offre retenue", ...(narrow ? { width: "146px" } : {}) }, { label: "Prix", align: "end", ...(narrow ? { width: "100px" } : {}) }, { label: "Allergènes", ...(narrow ? { width: "118px" } : {}) }, { label: "Pour 100 g", align: "end", ...(narrow ? { width: "84px" } : {}) }], rows: ARTS.map((a) => ({
  ...(a[0] === sel ? { selected: true } : {}), ...(a[9] === null ? { flagged: true } : {}),
  cells: [{ name: { hue: a[1], icon: a[2], title: a[0], subtitle: a[3] } }, a[4] ? { offer: a[4], detail: a[5] } : { rate: "Aucune offre", tone: "warn" },
    a[6] ? { price: a[6], unit: a[7] } : "", algCell(a, nm), a[11] ? { text: a[11] + " kcal", numeric: true } : ""] })) });
const artBar = X("Toolbar", { title: "Articles", subtitle: "17 articles, 1 sans prix, 1 à compléter" }, X("PopUpButton", { value: "Tous les types" }), X("SearchField", { placeholder: "Chercher un article", shortcut: "⌘F", width: 180 }), B("Nouvel article", { variant: "primary", icon: "plus" }));
const sideArt = X("Sidebar", { venue: VENUE, current: "ach", currentItem: "art", nav: NAV(true).map((g) => (g.id === "ach" ? { ...g, items: g.items.map((it) => (it.id === "art" ? { ...it, count: 17 } : it)) } : g)), status: "Assistant exemple connecté", statusDetail: "par le serveur MCP local" });
// beside the inspector the five columns close up: tighter cells, the names wrap, the prices never do
const NARROW_CSS = ".al-narrow .pa-table{table-layout:fixed}.al-narrow .pa-table th,.al-narrow .pa-table td{padding-left:8px;padding-right:8px}.al-narrow .pa-table th:first-child,.al-narrow .pa-table td:first-child{padding-left:14px}.al-narrow .pa-table td:nth-child(3){white-space:nowrap}.al-narrow .pa-row-text>b,.al-narrow .pa-row-text>small{white-space:normal}";
const artScreen = (sel, inspector, over, nm) => screen({ side: sideArt, toolbar: artBar, content: T("div", { className: "al-narrow" }, T("style", {}, NARROW_CSS), artTable2(sel, true, nm)), inspector, over });
const per100 = (v) => X("Lines", {}, [["Énergie", "", v[0]], ["Matières grasses", "dont saturées " + v[2], v[1]], ["Glucides", "dont sucres " + v[4], v[3]], ["Protéines", "", v[5]], ["Sel", "", v[6]]].map(([l, d, x]) => X("Line", { label: l, ...(d ? { detail: d } : {}), value: x })));
const inspLime = [X("InspectorHeader", { hue: "green", icon: "citron", title: "Citron vert", tags: ["Ingrédient", "En grammes", "1 recette"] }),
  isec("Allergènes", "", X("Rate", { tone: "warn" }, "Pas saisis"), T("p", { className: "pa-isec-text", style: { marginTop: 8 } }, "Pas encore dit, ce qui n'est pas « aucun ». La tartelette citron meringuée reste incomplète tant qu'il ne l'est pas.")),
  isec("Valeurs pour 100 g", "", X("Rate", { tone: "warn" }, "Pas saisis")),
  isec("", "", X("Actions", { align: "start" }, B("Modifier", { variant: "primary" })))];
const inspSugar = [X("InspectorHeader", { hue: "slate", icon: "sucre", title: "Sucre semoule", tags: ["Ingrédient", "En grammes", "9 recettes"] }),
  isec("Allergènes", "aucun sur 14", T("p", { className: "pa-isec-text" }, "Ne contient aucun des 14, ni trace.")),
  isec("Valeurs pour 100 g", "", per100(["400 kcal", "0 g", "0 g", "100 g", "100 g", "0 g", "0 g"])),
  isec("D'après", "", X("Lines", {}, X("Line", { label: "Étiquette du fournisseur", detail: "Grossiste exemple, sac de 10 kg", value: DAY })), X("Actions", {}, B("Modifier"))) ];
const inspChoco = [X("InspectorHeader", { hue: "copper", icon: "chocolat", title: "Chocolat noir 64 %", tags: ["Ingrédient", "En grammes", "2 recettes"] }),
  isec("Allergènes", "2 sur 14", wrapRow(atag("soja"), atag("lait"), otag("fruits-a-coque", "traces de fruits à coque"))),
  isec("Valeurs pour 100 g", "", per100(["565 kcal", "41 g", "25 g", "38 g", "34 g", "8,1 g", "0,02 g"])),
  isec("D'après", "", X("Lines", {}, X("Line", { label: "Étiquette du fournisseur", detail: "Chocolatier exemple, sac de 5 kg", value: DAY })), X("Actions", {}, B("Modifier")))];

// ---------- M4, M5. The traces of a recipe, and the narrow column of a recipe incomplete or with no allergen ----------
const CK_STEPS = [["Crémer le beurre avec le sucre, ajouter les oeufs, la farine, puis le chocolat concassé.", [{ icon: "hand", label: "Travail 15 min" }]],
  ["Bouler la pâte en pièces de 75 g sur les plaques.", [{ icon: "hand", label: "Travail 12 min" }]],
  ["Cuire à 175 °C, four ventilé, en gardant le coeur moelleux.", [{ icon: "flame", label: "Four ventilé 12 min" }]]];
const CK_WEIGH = [["gold", "beurre", "Beurre doux 82 %", "Ingrédient", "330 g"], ["slate", "sucre", "Sucre semoule", "Ingrédient", "200 g"], ["slate", "farine", "Farine T55", "Ingrédient", "400 g"], ["amber", "egg", "Oeufs entiers liquides", "Ingrédient", "200 g"], ["copper", "chocolat", "Chocolat noir 64 %", "Ingrédient", "350 g"]];
const traceLine = (r) => wrapRow(muted("Peut contenir"), ...r.traces.map(([k]) => otag(k)));
const ckColumn = column({ weigh: CK_WEIGH, alg: { meta: "4 sur 14", body: [wrapRow(...ks(R.cookie).map(atag)), traceLine(R.cookie)] }, values: { meta: "une pièce de 55 g", body: [four(R.cookie.piece)] } });
const ckSheet = (over) => sheetScreen(R.cookie, ckColumn, CK_STEPS, "27 min de travail, 12 min de four", over);
const algDetail2 = (r, { complete = true, by }) => X("Sheet", { x: SHEET_X, width: SHEET_W, hue: "lavender", icon: "shield-check", title: "Allergènes", text: `Tirés des composants, à jour du ${DAY}.` },
  X("SheetPart", {}, T("div", { style: { display: "grid", gridTemplateColumns: "minmax(0, 1fr) minmax(0, 1fr)", gap: 28, alignItems: "start" } },
    T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } }, plabel(`Contient, ${r.has.length}`),
      X("List", {}, r.has.map(([k, from]) => X("ListRow", { hue: "amber", icon: A[k].icon, badgeSize: 28, title: AN(k), subtitle: from }))),
      r.traces.length ? T("span", { className: "pa-label", style: { marginTop: 12 } }, `Peut contenir, ${r.traces.length}`) : null,
      r.traces.length ? X("List", {}, r.traces.map(([k, from]) => X("ListRow", { hue: "grey", icon: A[k].icon, badgeSize: 28, title: AN(k), subtitle: from }))) : null,
      T("span", { className: "pa-label", style: { marginTop: 12 } }, `Ne contient pas, ${notIn([...ks(r), ...r.traces.map(([k]) => k)]).length}`),
      wrapRow(...notIn([...ks(r), ...r.traces.map(([k]) => k)]).map((k) => otag(k)))),
    T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } }, plabel(complete ? "Par composant, tous saisis" : "Par composant, 1 à compléter"),
      X("List", {}, by.map(([hue, icon, title, sub, on, tr]) => X("ListRow", { hue, icon, badgeSize: 28, title, subtitle: sub },
        T("span", { style: { display: "flex", gap: 6, flexWrap: "wrap", justifyContent: "flex-end", maxWidth: 190 } }, ...(on.length ? on.map(atag) : [X("Rate", {}, "aucun")]), ...(tr || []).map((k) => otag(k, "traces de " + AN(k).toLowerCase()))))))))),
  X("Actions", {}, B("Fermer", { variant: "primary" })));
const ckDetail = algDetail2(R.cookie, { by: [["gold", "beurre", "Beurre doux 82 %", "Ingrédient", ["lait"]], ["slate", "sucre", "Sucre semoule", "Ingrédient", []], ["slate", "farine", "Farine T55", "Ingrédient", ["gluten"]], ["amber", "egg", "Oeufs entiers liquides", "Ingrédient", ["oeufs"]], ["copper", "chocolat", "Chocolat noir 64 %", "Ingrédient", ["soja", "lait"], ["fruits-a-coque"]]] });

// M5: the tartelette incomplete, as the set has it, and a base with no allergen (an example recipe added for the state)
const tarColumn = column({ bases: COMP.slice(0, 3).map((c) => [c[2], c[3], c[0], "Voir sa fiche", c[4]]),
  weigh: [["gold", "beurre", "Beurre doux", "Ingrédient", "20 g"], ["green", "citron", "Citron vert", "Ingrédient", "1 pièce"]],
  alg: { meta: "3 sur 14, incomplets", body: [wrapRow(...ks(R.tar).map(atag)), warnLine("Citron vert", "allergènes et valeurs pas saisis")] },
  values: { meta: "une pièce de 100 g, sans le citron vert", body: [four(R.tar.piece)] } });
const tarSheet = (over) => sheetScreen(R.tar, tarColumn, STEPS, "40 min de travail, 25 min de four, 2 h de repos", over);
const COULIS = { name: "Coulis de framboise", hue: "lavender", icon: "framboise", item: "bas", sub: "Bases, 450 g par fournée", has: [], traces: [] };
const coulisColumn = column({ weigh: [["rose", "framboise", "Purée de framboise", "Ingrédient", "400 g"], ["slate", "sucre", "Sucre semoule", "Ingrédient", "80 g"]],
  alg: { meta: "aucun sur 14", body: [T("span", { style: { fontSize: 13 } }, "Ne contient aucun des 14, ni trace.")] },
  values: { meta: "pour 100 g", body: [four(["113 kcal", "< 0,5 g", "0 g", "27 g", "27 g", "0,9 g", "0 g"])] } });
const coulisSheet = () => sheetScreen(COULIS, coulisColumn, [["Chauffer la purée de framboise avec le sucre jusqu'au frémissement.", [{ icon: "hand", label: "Travail 5 min" }]], ["Mixer, passer au chinois et refroidir au froid.", [{ icon: "hand", label: "Travail 5 min" }]]], "10 min de travail");

// ---------- the sheet "Imprimer", for any recipe and format ----------
const printSheet2 = (r, formats, sel, preview, caption, side) => X("Sheet", { x: 306, width: 900, icon: "printer", hue: "amber", title: "Imprimer", text: r.name },
  X("SheetPart", {}, T("div", { style: { display: "grid", gridTemplateColumns: LABEL_W + "px minmax(0, 1fr)", gap: 28, alignItems: "start" } },
    T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } }, preview, ...(Array.isArray(caption) ? caption : [muted(caption)])),
    T("div", { style: { display: "flex", flexDirection: "column", gap: 16 } }, field("Format", X("Segmented", { items: formats, selected: sel, label: "Format" })), ...side))),
  X("Actions", {}, B("Annuler"), B("Enregistrer en PDF"), B("Imprimer", { variant: "primary" })));
const printer = () => field("Imprimante", X("PopUpButton", { icon: "printer", value: "Imprimante du bureau" }));
const narrow = (lab, v) => field(lab, T("div", { style: { width: 120 } }, X("Stepper", { value: v })));
const kick = (t, style) => T("div", { style: { fontSize: 6.5, fontWeight: 700, letterSpacing: ".08em", textTransform: "uppercase", color: "#6b5868", ...style } }, t);
const posterOf = (r) => paperBox({ width: 236, height: 334, padding: "12px 12px 8px", display: "flex", flexDirection: "column", fontSize: 8, overflow: "hidden" },
  T("div", { style: { display: "flex", justifyContent: "space-between" } }, kick(VENUE), kick("Allergènes")),
  T("div", { style: { display: "flex", alignItems: "center", gap: 8, marginTop: 8 } }, X("Badge", { hue: r.hue, icon: r.icon, size: 28 }),
    T("div", {}, kick("Biscuits"), T("b", { className: "pa-display", style: { fontSize: 15, lineHeight: "17px" } }, r.name))),
  kick("Contient", { marginTop: 8 }),
  T("div", { style: { display: "grid", gridTemplateColumns: "1fr 1fr", gap: 6, marginTop: 6 } }, r.has.map(([k, from]) => T("div", { style: { display: "flex", alignItems: "center", gap: 6 } },
    T("span", { style: { width: 24, height: 24, borderRadius: 6, background: INK, color: "#fff", display: "flex", alignItems: "center", justifyContent: "center", flex: "none" } }, X("Icon", { name: A[k].icon, size: 14 })),
    T("span", { style: { display: "flex", flexDirection: "column", minWidth: 0 } }, T("b", { style: { fontSize: 8.5, whiteSpace: "nowrap" } }, AN(k)), T("span", { style: { fontSize: 6, color: "#6b5868", lineHeight: "8px" } }, from.split(", par")[0]))))),
  kick("Peut contenir", { marginTop: 8 }),
  T("div", { style: { display: "flex", gap: 6, marginTop: 6 } }, r.traces.map(([k, from]) => T("div", { style: { display: "flex", alignItems: "center", gap: 6 } },
    T("span", { style: { width: 24, height: 24, borderRadius: 6, border: "1.5px dashed " + INK, color: INK, display: "flex", alignItems: "center", justifyContent: "center", flex: "none", boxSizing: "border-box" } }, X("Icon", { name: A[k].icon, size: 14 })),
    T("span", { style: { display: "flex", flexDirection: "column" } }, T("b", { style: { fontSize: 8.5 } }, AN(k)), T("span", { style: { fontSize: 6, color: "#6b5868" } }, "traces possibles, " + from.split(", par")[0].toLowerCase()))))),
  kick("Ne contient pas", { marginTop: 8 }),
  T("div", { style: { display: "flex", flexWrap: "wrap", gap: 2, marginTop: 4 } }, notIn([...ks(r), ...r.traces.map(([k]) => k)]).map((k) => T("span", { style: { display: "inline-flex", alignItems: "center", gap: 2, border: "1px solid #d8cfd5", borderRadius: 6, padding: "0 3px", fontSize: 5.5, lineHeight: "9px" } }, X("Icon", { name: A[k].icon, size: 6 }), AN(k)))),
  T("div", { style: { borderTop: "1px solid #e4dce1", marginTop: "auto", paddingTop: 5, fontSize: 5.5, color: "#6b5868" } }, `${VENUE}, allergènes de ${r.name}, à jour du ${DAY}. Imprimée le ${DAY}`));
const FORMATS2 = ["Affiche", "Étiquettes vitrine", "Étiquettes produit"];
const ckPoster = printSheet2(R.cookie, FORMATS2, 0, posterOf(R.cookie), "A4, une recette par page", [printer(), narrow("Copies", "1"),
  field("Couleur", X("Segmented", { items: ["Couleur", "Noir et blanc"], selected: 1, label: "Couleur" }))]);

// ---------- M6, M8. The sheets of labels: adding a recipe, more than a sheet, a label that does not fit ----------
const SH2 = { tar: R.tar, cookie: R.cookie, flan: { name: "Flan vanille", hue: "gold", icon: "flan", has: [["gluten"], ["oeufs"]], traces: [] }, long: { name: "Recette longue exemple", hue: "rose", icon: "entremets", has: [], traces: [] },
  mid: { name: "Recette mi-longue exemple", hue: "rose", icon: "entremets", has: [], traces: [] } };
const fill2 = (picks) => picks.flatMap(([k, n]) => Array.from({ length: n }, () => k));
const winMini = (k, nm = AN) => T("div", { style: { border: "1px dashed #d8cfd5", borderRadius: 3, padding: 6, display: "flex", flexDirection: "column", gap: 3, overflow: "hidden" } }, T("b", { style: { fontSize: 6.5, lineHeight: "8px" } }, SH2[k].name),
  ...SH2[k].has.map(([a]) => T("span", { style: { display: "flex", alignItems: "center", gap: 3, fontSize: 5.5, fontWeight: 700 } }, X("Icon", { name: A[a].icon, size: 7 }), nm(a))));
const winSheet2 = (picks, nm) => paperBox({ width: LABEL_W, height: 334, padding: "2px 0 0", display: "grid", gridTemplateColumns: "1fr 1fr", gridTemplateRows: "repeat(4, 1fr)", gap: 0 },
  [...fill2(picks).map((k) => winMini(k, nm)), ...Array.from({ length: 8 - fill2(picks).length }, () => T("div", { style: { border: "1px dashed #ece6ea", borderRadius: 3 } }))]);
const prodMini = (k) => T("div", { style: { border: "1px dashed #d8cfd5", borderRadius: 2, padding: "4px 5px", display: "flex", flexDirection: "column", gap: 3, overflow: "hidden" } },
  T("b", { style: { fontSize: 5.5, lineHeight: "7px", whiteSpace: "nowrap", overflow: "hidden" } }, SH2[k].name), bar("100%"), bar("90%"), bar("70%"), bar("80%"));
const prodSheet2 = (picks) => paperBox({ width: LABEL_W, height: 334, padding: "1px 0 0", display: "grid", gridTemplateColumns: "repeat(3, 1fr)", gridTemplateRows: "repeat(7, 1fr)", gap: 0 }, fill2(picks).slice(0, 21).map(prodMini));
const picks2 = (picks, count, rows) => T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } },
  T("div", { style: { display: "flex", justifyContent: "space-between" } }, plabel("Sur la feuille"), muted(count)),
  X("List", {}, picks.map(([k, n, flag, plain]) => X("ListRow", { hue: SH2[k].hue, icon: SH2[k].icon, badgeSize: 28, title: SH2[k].name, ...(flag ? { subtitle: flag, ...(plain ? {} : { subtitleTone: "warn", flagged: true }) } : {}) }, X("Stepper", { value: String(n) })))),
  T("div", {}, B("Ajouter une recette", { icon: "plus", size: "small" })), ...(rows || []));
// the popover of "Ajouter une recette": every recipe of the station, those on the sheet left out (choice 32)
const ADD = [["gold", "flan", "Flan vanille", "Tartes et flans"], ["amber", "cookie", "Cookie chocolat", "Biscuits"], ["amber", "financier", "Financier", "Biscuits"], ["copper", "paris-brest", "Paris-brest individuel", "Choux"],
  ["rose", "entremets", "Entremets framboise", "Entremets"], ["copper", "tasse-the", "Thé vert sencha", "Boissons"], ["copper", "coffee", "Café crème", "Boissons"]];
const addPop = pop(612, 330, 320, X("SearchField", { placeholder: "Chercher une recette", width: "100%" }),
  T("div", { style: { display: "flex", flexDirection: "column", gap: 2, margin: "0 -8px" } }, ADD.map(([hue, icon, t, d], i) => T("div", { className: "pa-row", style: { minHeight: 0, padding: "6px 10px", gap: 10, borderRadius: 8, ...(i === 1 ? { background: "var(--selected)" } : {}) } },
    X("Badge", { hue, icon, size: 24 }), T("div", { className: "pa-row-text" }, T("b", {}, t), T("small", {}, d))))),
  muted("Et 7 autres, dont les 4 bases. La tartelette, déjà sur la feuille, n'y est pas."));
const winAdd = printSheet2(R.tar, FORMATS2, 1, winSheet2([["tar", 1]]), "A4, 8 étiquettes de 105 × 74 mm", [picks2([["tar", 1]], "1 sur 8"), printer(), narrow("Feuilles", "1")]);
const prodTwo = printSheet2(R.tar, FORMATS2, 2, prodSheet2([["tar", 12], ["cookie", 24]]),
  [muted("A4, 21 étiquettes de 70 × 42,3 mm"), T("div", { style: { display: "flex", alignItems: "center", justifyContent: "space-between" } }, X("IconButton", { icon: "chevron-left", label: "Feuille précédente", size: "small", dim: true }), T("span", { style: { fontSize: 12, fontWeight: 600 } }, "Feuille 1 sur 2"), X("IconButton", { icon: "chevron-right", label: "Feuille suivante", size: "small" }))],
  [picks2([["tar", 12], ["cookie", 24]], "36 sur 42, 2 feuilles"), field("Fait le", T("div", { style: { width: 160 } }, tf(DAY, { numeric: true }))), printer(),
    X("Callout", { tone: "info", compact: true }, T("p", {}, "Tartelette : citron vert, allergènes et valeurs pas saisis. Ses étiquettes impriment ce qui est connu."))]);
const prodLong = printSheet2(R.tar, FORMATS2, 2, prodSheet2([["tar", 12], ["cookie", 9]]), "A4, 21 étiquettes de 70 × 42,3 mm",
  [picks2([["tar", 12], ["cookie", 9], ["long", 0, "ne tient pas sur l'étiquette"]], "21 sur 21"), field("Fait le", T("div", { style: { width: 160 } }, tf(DAY, { numeric: true }))), printer(),
    X("Callout", { tone: "info", compact: true }, T("p", {}, "Recette longue exemple : son étiquette ne tient pas en 70 × 42,3 mm sans réduire le texte sous 1,2 mm de hauteur de x. Elle n'est pas imprimée."), T("p", {}, "Tartelette : citron vert, allergènes et valeurs pas saisis."))]);

// ---------- M7. The labels at their size: the window label of 105 × 74 mm, the product label of 70 × 42,3 mm ----------
// Drawn in millimetres: shown at their size, then enlarged. The product label's text is at 6,8 pt, an x-height of
// 1,22 mm with the system font (0,508 of its size, measured), the least of article 13(2) of Regulation (EU) 1169/2011.
const PAPER_FONT = "-apple-system, BlinkMacSystemFont, \"Helvetica Neue\", Arial, sans-serif";
const mmKick = (t) => T("div", { style: { fontSize: "6.8pt", fontWeight: 700, letterSpacing: ".08em", textTransform: "uppercase", color: "#5e4c5b" } }, t);
const mmPill = (k, out, name = AN(k)) => T("span", { style: { display: "inline-flex", alignItems: "center", gap: "1.6mm", height: "8.4mm", padding: "0 3mm 0 2.2mm", borderRadius: "4.2mm", border: out ? "0.35mm dashed #5e4c5b" : "0.5mm solid " + INK, fontSize: "11.5pt", fontWeight: out ? 500 : 700, boxSizing: "border-box" } },
  X("Icon", { name: A[k].icon, size: 20 }), name);
const winLabel = (r, zoom = 1, nm = AN) => T("div", { style: { zoom, width: "105mm", height: "74mm", boxSizing: "border-box", padding: "6mm 6mm 5mm", background: "#fff", color: INK, fontFamily: PAPER_FONT, display: "flex", flexDirection: "column", gap: "2.6mm", boxShadow: "0 0 0 1px #cdbfc6", borderRadius: "2mm", overflow: "hidden" } },
  T("div", { style: { display: "flex", alignItems: "center", gap: "2.6mm" } }, X("Badge", { hue: r.hue, icon: r.icon, size: 38 }), T("b", { className: "pa-display", style: { fontSize: "17pt", lineHeight: 1.05 } }, r.name)),
  mmKick("Contient"), T("div", { style: { display: "flex", flexWrap: "wrap", gap: "2mm" } }, ks(r).map((k) => mmPill(k, false, nm(k)))),
  r.traces.length ? mmKick("Peut contenir") : null, r.traces.length ? T("div", { style: { display: "flex", flexWrap: "wrap", gap: "2mm" } }, r.traces.map(([k]) => mmPill(k, true))) : null);
const prodLabel = (r, zoom = 1) => T("div", { style: { zoom, width: "70mm", height: "42.3mm", boxSizing: "border-box", padding: "2.2mm 2.5mm", background: "#fff", color: INK, fontFamily: PAPER_FONT, fontSize: "6.8pt", lineHeight: 1.16, display: "flex", flexDirection: "column", gap: "0.9mm", boxShadow: "0 0 0 1px #cdbfc6", borderRadius: "1.5mm", overflow: "hidden" } },
  T("b", { style: { fontSize: "8.6pt", lineHeight: 1.1 } }, r.name),
  T("span", {}, T("b", {}, "Ingrédients : "), ...runs(r.list), "."),
  r.traces.length ? T("span", {}, "Peut contenir : ", r.traces.map(([k]) => AN(k).toLowerCase()).join(", "), ".") : null,
  T("span", {}, "Pour 100 g : ", r.decl, "."),
  T("span", { style: { marginTop: "auto", color: "#5e4c5b" } }, `${VENUE}, fait le ${DAY}`));
const desk = (title, sub, ...kids) => T("div", { className: "pa", style: { width: 1280, height: 800, boxSizing: "border-box", padding: "28px 32px", background: "#e9e4e6", color: "var(--fg)", display: "flex", flexDirection: "column", gap: 18, overflow: "hidden" } },
  T("div", {}, T("b", { className: "pa-display", style: { fontSize: 22 } }, title), T("div", { className: "pa-muted", style: { fontSize: 13, marginTop: 4 } }, sub)), ...kids);
const cap = (t, el) => T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } }, muted(t, { fontWeight: 600 }), el);
const winSize = () => desk("Étiquette vitrine, 105 × 74 mm", "Deux par quatre sur une feuille A4, sans marge sur les côtés, 0,5 mm en haut. Le nom, chaque allergène par son icône et son nom, les traces ; pas de lignes de date.",
  T("div", { style: { display: "flex", gap: 36, alignItems: "flex-start" } },
    cap("Agrandie 2 fois", winLabel(R.cookie, 2)),
    T("div", { style: { display: "flex", flexDirection: "column", gap: 18 } }, cap("À sa taille, à l'impression", winLabel(R.cookie)), cap("À sa taille, la tartelette", winLabel(R.tar)))));
const prodSize = (r, other, otherName) => desk(`Étiquette produit, 70 × 42,3 mm : ${r.name}`, "Trois par sept sur une feuille A4, sans marge sur les côtés, 0,45 mm en haut. Texte à 6,8 pt, 1,22 mm de hauteur de x, jamais réduit ; les allergènes en gras dans la liste ; la déclaration avec les mots de l'annexe XV.",
  T("div", { style: { display: "flex", gap: 36, alignItems: "flex-start" } },
    cap("Agrandie 3 fois", prodLabel(r, 3)),
    T("div", { style: { display: "flex", flexDirection: "column", gap: 18 } }, cap("À sa taille, à l'impression", prodLabel(r)), cap(`À sa taille, ${otherName}`, prodLabel(other)))));

// the tab of the tartelette as the set has it, behind the sheets of labels
const tarTab = (over) => labelTab(R.tar, { over,
  values: sec("Valeurs", "tirées des composants, cuisson comprise", vtable(["Pour 100 g", "Une pièce"], rows7(R.tar.per100, R.tar.piece))),
  inspector: [isec("Étiquette produit", "70 × 42,3 mm", labelCard(R.tar)), isec("Incomplet", "", warnLine("Citron vert", "allergènes et valeurs pas saisis")),
    isec("Ne contient pas", "11, sous réserve de Citron vert", noTags(R.tar))] });

// ---------- M9, M13. The tab of a recipe complete, of a base whose yield is a weight, of a recipe without values ----------
const ckTab = (over) => labelTab(R.cookie, { over,
  values: sec("Valeurs", "tirées des composants, cuisson comprise", vtable(["Pour 100 g", "Une pièce"], rows7(R.cookie.per100, R.cookie.piece))),
  inspector: [isec("Étiquette produit", "70 × 42,3 mm", labelCard(R.cookie)), isec("Ne contient pas", "9", wrapRow(...notIn([...ks(R.cookie), "fruits-a-coque"]).map((k) => otag(k))))] });
const ccTab = () => labelTab(R.cc, {
  values: sec("Valeurs", "pour 100 g de ce qu'elle donne, tirées des composants, cuisson comprise", vtable(["Pour 100 g"], rows7(R.cc.per100))),
  inspector: [isec("Étiquette produit", "70 × 42,3 mm", labelCard(R.cc)), isec("Ne contient pas", "11", noTags(R.cc))] });
const theTab = () => labelTab(R.the, {
  values: sec("Valeurs", "aucune", X("Callout", { tone: "info" }, T("p", {}, "Sans valeurs nutritionnelles, comme marqué dans son rendement : une infusion se vend servie, ses valeurs ne se tirent pas de ses feuilles. Son onglet et ses étiquettes donnent ses allergènes seuls.")), B("Modifier", { size: "small" })),
  inspector: [isec("Étiquette produit", "70 × 42,3 mm", labelCard(R.the, { decl: false, demand: "Servi avec du **lait** sur demande." })), isec("Ne contient pas", "13", noTags(R.the))] });
const THE_COMP = [["green", "the", "Thé vert en vrac", "Revendu tel quel", "4 g", "0,15 €"], ["slate", "sucre", "Sucre semoule", "Ingrédient, 1 morceau", "5 g", "0,01 €"], ["blue", "milk", "Lait entier", "Ingrédient, sur demande, hors coût", "20 ml", "0,02 €"]];
const theEdit = () => screen({ nav: "rec", toolbar: rbar(R.the, 1, "Boissons, 1 tasse, vendue sur 2 canaux"), over: yieldPop({ qty: "1", noun: "tasse", weight: "", free: true }),
  content: [sec("Composants", "3", X("List", {}, THE_COMP.map((c) => crow(...c)), X("ListAddRow", { icon: "search", shortcut: "⇧⌘A" }, "Ajouter un article ou une recette"))),
    sec("Étapes", "2, avec 1 min de travail et 3 min de repos", X("List", {}, [["Chauffer l'eau à 80 °C, pas plus, pour ne pas brûler les feuilles.", [{ icon: "flame", label: "Bouilloire 2 min" }]], ["Infuser 3 minutes dans la théière, retirer les feuilles et servir avec le sucre à part.", [{ icon: "hand", label: "Travail 1 min" }]]].map((s, i) => X("StepRow", { number: i + 1, text: s[0], tags: s[1] }))))],
  inspector: [isec("Coût de revient complet", "", X("Figure", { value: "0,66 €", unit: "par tasse" }), T("p", { className: "pa-isec-text" }, "Le lait offert sur demande n'y est pas."))] });

// ---------- M10. Activité: the lines of a change of an article's allergens, traces, values or name on the label ----------
const actBar = X("Toolbar", { title: "Activité", subtitle: "Ce qui a changé, du plus récent au plus ancien" }, X("Segmented", { items: ["Tout", "Ce poste", "Assistant exemple", "Système"], label: "Qui" }), X("SearchField", { placeholder: "Chercher", shortcut: "⌘F", width: 160 }));
const scrActAl = () => screen({ nav: "act", toolbar: actBar,
  content: [sec("Aujourd'hui", "", X("List", {},
    ev("slate", "user", "Ce poste", "a modifié l'article", "Citron vert", "Allergènes : pas saisis devient aucun. Valeurs pour 100 g : 30 kcal, d'après une table de référence.", "14:05", true),
    ev("slate", "user", "Ce poste", "a modifié l'article", "Chocolat noir 64 %", "Nom sur l'étiquette : chocolat noir 64 % devient chocolat noir 64 % (pâte de cacao, sucre, beurre de cacao, émulsifiant : lécithine de soja, lait entier en poudre).", "11:20"),
    ev("slate", "user", "Ce poste", "a modifié l'article", "Chocolat noir 64 %", "Traces : fruits à coque ajouté.", "11:18"),
    ev("slate", "user", "Ce poste", "a modifié l'article", "Farine T55", "Allergènes : gluten. Valeurs pour 100 g : 349 kcal, d'après l'étiquette du fournisseur.", "09:40")))],
  inspector: [X("InspectorHeader", { hue: "green", icon: "citron", title: "Citron vert", subtitle: "Modifié par ce poste aujourd'hui à 14:05" }),
    isec("Le changement", "", X("List", {},
      X("ListRow", { icon: "shield-check", title: "Allergènes" }, X("Change", { before: "pas saisis", after: "aucun" })),
      X("ListRow", { icon: "leaf", title: "Valeurs", subtitle: "pour 100 g" }, X("Change", { before: "pas saisies", after: "30 kcal" })),
      X("ListRow", { icon: "file-text", title: "D'après" }, X("Change", { before: "rien", after: "Table de référence" })))),
    isec("Ce que ça change", "1 recette", X("Lines", {},
      X("Line", { label: "Tartelette citron meringuée", detail: "allergènes", before: "incomplets", value: "complets" }),
      X("Line", { label: "Tartelette citron meringuée", detail: "énergie pour 100 g", before: "494 kcal", value: "496 kcal" }))),
    isec("", "", X("Actions", {}, B("Annuler ce changement")))] });

// ---------- M12. "Imprimer" on the technical sheet: its printer, and the layout "Fiche technique" or "Dossier" ----------
const ficheMini = paperBox({ width: 236, height: 334, padding: 12, display: "flex", flexDirection: "column", gap: 6, fontSize: 6, overflow: "hidden" },
  T("div", { style: { display: "flex", alignItems: "center", gap: 6, paddingBottom: 5, borderBottom: "1.5px solid #3a1f3d" } }, X("Badge", { hue: "gold", icon: "tartelette", size: 20 }), T("b", { className: "pa-display", style: { fontSize: 10 } }, R.tar.name)),
  T("div", { style: { display: "grid", gridTemplateColumns: "72px 1fr", gap: 8, flex: 1 } },
    T("div", { style: { display: "flex", flexDirection: "column", gap: 4 } }, kick("Bases à préparer"), bar("100%"), bar("90%"), bar("80%"), kick("À peser", { marginTop: 6 }), bar("90%"), bar("70%"), kick("Allergènes", { marginTop: 6 }),
      T("div", { style: { display: "flex", flexWrap: "wrap", gap: 2 } }, ks(R.tar).map((k) => T("span", { style: { display: "inline-flex", alignItems: "center", gap: 2, border: "1px solid " + INK, borderRadius: 6, padding: "1px 3px", fontSize: 5.5, fontWeight: 700 } }, X("Icon", { name: A[k].icon, size: 6 }), AN(k))))),
    T("div", { style: { display: "flex", flexDirection: "column", gap: 4 } }, kick("Déroulé"), ...[1, 2, 3, 4, 5, 6].map((n) => T("div", { style: { display: "flex", gap: 4, alignItems: "flex-start" } },
      T("span", { style: { width: 9, height: 9, borderRadius: 5, background: "#3a1f3d", color: "#fff", fontSize: 5, display: "flex", alignItems: "center", justifyContent: "center", flex: "none" } }, String(n)),
      T("div", { style: { flex: 1, display: "flex", flexDirection: "column", gap: 2 } }, bar("100%"), bar("85%"), n % 2 ? bar("60%") : null))), kick("Notes", { marginTop: 6 }))));
const dossierMini = paperBox({ width: 236, height: 334, padding: 14, display: "flex", flexDirection: "column", gap: 6, fontSize: 6, overflow: "hidden" },
  T("div", { style: { display: "flex", justifyContent: "space-between" } }, kick(VENUE), kick("Fiche technique")),
  T("div", { style: { marginTop: 18 } }, X("Badge", { hue: "gold", icon: "tartelette", size: 28 })), kick("Tartes et flans"),
  T("b", { className: "pa-display", style: { fontSize: 17, lineHeight: "18px" } }, R.tar.name), muted("12 pièces par fournée", { fontSize: 7 }),
  T("div", { style: { display: "grid", gridTemplateColumns: "repeat(4, 1fr)", borderTop: "1.5px solid #3a1f3d", marginTop: 8, paddingTop: 4 } }, [["3 h 05", "en tout"], ["40 min", "travail"], ["25 min", "four"], ["2 h", "repos"]].map(([a, b]) => T("div", {}, T("b", { className: "pa-display", style: { fontSize: 9 } }, a), T("div", { style: { fontSize: 5, color: "#6b5868" } }, b)))),
  T("div", { style: { display: "flex", height: 9, border: "1px solid #3a1f3d", borderRadius: 2, overflow: "hidden", marginTop: 8 } }, [[3.9, "#3a1f3d"], [5, "#f0c98a"], [3.2, "#3a1f3d"], [11, "#dfe6f5"], [3.9, "#3a1f3d"]].map(([w, c]) => T("div", { style: { flex: w, background: c, borderRight: "1px solid #3a1f3d" } }))),
  T("div", { style: { display: "grid", gridTemplateColumns: "1fr 1fr", gap: 8, marginTop: 10 } }, T("div", {}, kick("Il faut d'abord"), bar("90%"), T("div", { style: { height: 3 } }), bar("70%"), T("div", { style: { height: 3 } }), bar("80%")),
    T("div", {}, kick("Allergènes"), T("div", { style: { display: "flex", flexWrap: "wrap", gap: 2, marginTop: 3 } }, ks(R.tar).map((k) => T("span", { style: { display: "inline-flex", alignItems: "center", gap: 2, border: "1px solid " + INK, borderRadius: 6, padding: "1px 3px", fontSize: 5.5, fontWeight: 700 } }, X("Icon", { name: A[k].icon, size: 6 }), AN(k)))))));
const FORMATS_SHEET = ["Fiche technique", "Dossier"];
const sheetPrint = (sel) => printSheet2(R.tar, FORMATS_SHEET, sel, sel ? dossierMini : ficheMini, sel ? "A4, 5 pages : la couverture, la mise en place, le déroulé sur deux pages, les allergènes" : "A4, une page",
  [printer(), narrow("Copies", "1"), field("Couleur", X("Segmented", { items: ["Couleur", "Noir et blanc"], selected: 1, label: "Couleur" })),
    X("Callout", { tone: "info", compact: true }, T("p", {}, sel ? "Citron vert, allergènes pas saisis : la page des allergènes dit « À saisir » pour les onze autres, pas « Non »." : "Citron vert, allergènes pas saisis : la fiche imprime ses trois allergènes, sans ce qu'elle ne contient pas."))]);

const AL_MORE = [
  ["AL-M1-rendement", "M1. Le poids d'une pièce après cuisson, dans le rendement", () => pbEdit(yieldPop({ qty: "10", noun: "pièces", weight: "70 g" })), "M1, pour CPT-26.23. En Édition, le sous-titre ouvre le formulaire du rendement d'aujourd'hui ; il gagne « Poids d'une pièce après cuisson » sous le nombre de pièces, pour un rendement en pièces seulement, et « Sans valeurs nutritionnelles » (M13). Ici le Paris-brest, qui n'en a pas dans les données d'exemple : 70 g saisis, à l'enregistrement le sous-titre dit « 10 pièces de 70 g par fournée »."],
  ["AL-M1-colonne", "M1. La colonne de la fiche avant le poids après cuisson", () => pbSheet(), "M1, pour CPT-26.7. Le Paris-brest : ses valeurs pour une pièce sont données (621 kcal), celles pour 100 g attendent le poids après cuisson, dit sous les quatre lignes avec « Saisir », qui ouvre le formulaire du rendement."],
  ["AL-M1-onglet", "M1. L'onglet Étiquette avant le poids après cuisson", () => pbTab(), "M1, pour CPT-26.9. Le tableau des valeurs n'a que la colonne « Une pièce », avec ses sept lignes ; « Incomplet » dit « Poids après cuisson à saisir » et son « Saisir » ouvre le formulaire du rendement. L'étiquette produit imprime ce qui est connu : sans la déclaration pour 100 g."],
  ["AL-M2-nom-etiquette", "M2. Le nom sur l'étiquette, ses mots en gras et sa liste", () => artScreen("Chocolat noir 64 %", inspChoco, editChoco), "M2, pour CPT-26.4. En haut de la feuille « Modifier », « Nom sur l'étiquette » : les mots entre astérisques s'impriment en gras, et un article fait de plusieurs ingrédients recopie la liste de son fournisseur. Dessous, la ligne telle que l'étiquette l'imprimera. « D'après » choisit la source des valeurs ; pour l'étiquette ou la fiche du fournisseur, le cœur garde le fournisseur et le conditionnement de l'offre retenue ce jour-là."],
  ["AL-M2-premiere-saisie", "M2. Un article saisi pour la première fois, et la source", () => artScreen("Citron vert", inspLime, [editLime, X("ContextMenu", { x: 314, y: 562, items: SOURCES })]), "M2, pour CPT-26.4. Le citron vert, pas encore saisi : le nom sur l'étiquette vide prend son nom, aucune puce allumée à l'enregistrement veut dire « aucun », les sept valeurs ensemble ou aucune. Le menu de « D'après » ouvert : les quatre sources."],
  ["AL-M2-nom-sans-marque", "M2. Un nom qui ne nomme pas ses allergènes", () => artScreen("Chocolat noir 64 %", inspChoco, editChocoPlain), "M2, pour CPT-26.4 et CPT-26.8. Le chocolat sans mot entre astérisques : l'étiquette ajoute ses allergènes entre parenthèses, en gras, « chocolat noir 64 % (soja, lait) », et la feuille dit que les recettes qui l'utilisent le diront à compléter."],
  ["AL-M3-pas-saisi", "M3. L'inspecteur d'un article pas saisi", () => artScreen("Citron vert", inspLime), "M3, pour CPT-26.3. Le citron vert : « Pas saisis » sous « Allergènes » et sous « Valeurs pour 100 g », dans le ton à surveiller, ce qui n'est pas « aucun » ; pas de « D'après » ; « Modifier » ouvre la feuille de M2. Le tableau est celui de M11."],
  ["AL-M3-aucun", "M3. L'inspecteur d'un article saisi « aucun »", () => artScreen("Sucre semoule", inspSugar), "M3, pour CPT-26.3. Le sucre semoule : « aucun sur 14 », ni trace, ses valeurs, d'où elles viennent et le jour, le 30 nov. 2026 des données d'exemple."],
  ["AL-M4-fiche", "M4. Les traces d'une recette, sur la fiche technique", () => ckSheet(), "M4, pour CPT-26.7. Le cookie : ses quatre allergènes, puis « Peut contenir » et « Fruits à coque » en contour, tiré des traces du chocolat noir 64 %, moins ce qu'il contient. Ses valeurs pour une pièce de 55 g."],
  ["AL-M4-detail", "M4. Les traces dans le détail des allergènes", () => ckSheet(ckDetail), "M4, pour CPT-26.7. « Peut contenir, 1 » entre « Contient » et « Ne contient pas », avec le composant qui l'apporte ; par composant, les traces du chocolat en contour. Le cookie est complet : « Ne contient pas, 9 » sans réserve."],
  ["AL-M4-affiche", "M4. Les traces sur l'affiche", () => ckTab(ckPoster), "M4, pour CPT-26.10. L'affiche du cookie : « Peut contenir » sous « Contient », chaque trace dans une case en pointillés, ce qui se lit en noir et blanc. Les étiquettes vitrine et produit les impriment aussi (M7)."],
  ["AL-M5-incomplete", "M5. La colonne d'une recette incomplète", () => tarSheet(), "M5, pour CPT-26.7. La tartelette des données d'exemple : 3 allergènes, « incomplets », et le citron vert à saisir dans la colonne même, avec « Saisir » qui ouvre sa feuille « Modifier » sur la recette. Ses valeurs sont dites sans le citron vert."],
  ["AL-M5-sans-allergene", "M5. La colonne d'une recette sans allergène", () => coulisSheet(), "M5, pour CPT-26.7. Aucune recette des données d'exemple n'en est une : « Coulis de framboise », une base ajoutée pour l'état, faite de la purée de framboise et du sucre. « aucun sur 14 » et une phrase, plutôt qu'une liste vide ; ses valeurs pour 100 g, avec « < 0,5 g » et « 0 g » (choix 17)."],
  ["AL-M6-ajouter", "M6. Ajouter une recette à une feuille d'étiquettes", () => tarTab([winAdd, addPop]), "M6, pour CPT-26.11 et CPT-26.12. La tartelette commence à une étiquette vitrine (choix 28), « 1 sur 8 ». « Ajouter une recette » ouvre un popover qui cherche toutes les recettes du poste, celles déjà sur la feuille en moins ; choisie, une recette s'ajoute à la liste avec son compteur."],
  ["AL-M7-vitrine", "M7. L'étiquette vitrine à sa taille", () => winSize(), "M7, pour CPT-26.11. 105 × 74 mm : le nom, « Contient » avec chaque allergène par son icône et son nom, « Peut contenir » en pointillés ; ni date ni lieu. Le cookie agrandi 2 fois, puis le cookie et la tartelette à leur taille d'impression."],
  ["AL-M7-produit-cookie", "M7. L'étiquette produit à sa taille, le cookie", () => prodSize(R.cookie, R.tar, "la tartelette"), "M7, pour CPT-26.12. 70 × 42,3 mm, texte à 6,8 pt, soit 1,22 mm de hauteur de x avec la police du système (mesurée à 0,508 de son corps), au-dessus des 1,2 mm de l'article 13(2). La liste du ticket, les allergènes en gras, la liste du chocolat entre parenthèses ; « Peut contenir » ; la déclaration en kJ et kcal avec « dont acides gras saturés » ; « Pâtisserie exemple, fait le 30 nov. 2026 »."],
  ["AL-M7-produit-tartelette", "M7. L'étiquette produit à sa taille, la tartelette", () => prodSize(R.tar, R.cookie, "le cookie"), "M7, pour CPT-26.12. La plus longue des données d'exemple : la crème citron avec la crème pâtissière entre parenthèses dans ses parenthèses (choix 24). Elle tient avec de la place sous la déclaration."],
  ["AL-M8-deux-feuilles", "M8. Plus d'étiquettes qu'une feuille", () => tarTab(prodTwo), "M8, pour CPT-26.11 et CPT-26.12. 12 tartelettes et 24 cookies : « 36 sur 42, 2 feuilles ». L'aperçu montre une feuille à la fois, « Feuille 1 sur 2 » avec ses flèches ; l'impression part toujours de la première étiquette (choix 31)."],
  ["AL-M8-ne-tient-pas", "M8. Une étiquette produit qui ne tient pas", () => tarTab(prodLong), "M8, pour CPT-26.12. « Recette longue exemple », trente articles aux noms longs, la recette des tests : sa ligne est signalée, « ne tient pas sur l'étiquette », son compteur à 0, et l'encadré le dit avant d'imprimer. Le texte n'est jamais réduit (choix 30)."],
  ["AL-M9-complete", "M9. L'onglet Étiquette d'une recette complète", () => ckTab(), "M9, pour CPT-26.9. Le cookie : pas d'« Incomplet », « Peut contenir » après les allergènes, le tableau à sept lignes pour 100 g et pour une pièce de 55 g, l'étiquette avec la déclaration en kJ et kcal comme elle s'imprime."],
  ["AL-M9-base", "M9. L'onglet Étiquette d'une base en poids", () => ccTab(), "M9, pour CPT-26.9. La crème citron, 1,5 kg par fournée : la colonne « Pour 100 g » seule, 437 kcal, pas de pièce (choix 15) ; son étiquette avec la crème pâtissière entre parenthèses."],
  ["AL-M10-activite", "M10. Activité : un article saisi", () => scrActAl(), "M10, pour CPT-26.17. Un changement d'article dit chaque champ sur sa ligne : « Allergènes », « Traces », « Valeurs pour 100 g », « Nom sur l'étiquette », comme les autres champs. L'inspecteur dit ce que ça change aux recettes qui l'utilisent. Le citron vert est saisi ici avec des valeurs d'exemple."],
  ["AL-M11-articles", "M11. Le tableau des articles, ses prix et ses allergènes", () => screen({ side: sideArt, toolbar: artBar, content: artTable2(null) }), "M11, pour CPT-26.3. Les dix-sept articles des données d'exemple : « Offre retenue » et « Prix » restent, « Allergènes » et « Pour 100 g » suivent (choix 7). Un emballage n'a ni l'un ni l'autre ; la purée de framboise n'a pas d'offre ; le citron vert est signalé « Pas saisis » et compté « à compléter » dans le sous-titre (choix 8)."],
  ["AL-M12-fiche", "M12. Imprimer la fiche technique", () => tarSheet(sheetPrint(0)), "M12, pour CPT-26.13. « Imprimer » de la fiche ouvre la feuille « Imprimer » de l'onglet Étiquette, ses formats « Fiche technique » et « Dossier » : l'aperçu de la page, l'imprimante, les copies, la couleur. L'encadré dit ce que la recette incomplète n'imprime pas (choix 11)."],
  ["AL-M12-dossier", "M12. Imprimer le dossier", () => tarSheet(sheetPrint(1)), "M12, pour CPT-26.21. Le format « Dossier » : l'aperçu de la couverture et le nombre de pages. Sans « Matériel » (choix 36)."],
  ["AL-M13-rendement", "M13. Une recette marquée sans valeurs nutritionnelles", () => theEdit(), "M13, pour CPT-26.23. Le thé vert sencha, marqué dans les données d'exemple : la case cochée dans le formulaire du rendement. Le poids après cuisson reste vide, il ne sert à rien sans valeurs."],
  ["AL-M13-onglet", "M13. L'onglet Étiquette d'une recette sans valeurs", () => theTab(), "M13, pour CPT-26.9. Ses allergènes seuls : le lait, « sur demande », par le lait entier (choix 9). À la place des valeurs, une phrase et « Modifier », qui ouvre le rendement. L'étiquette produit n'a pas de déclaration ; elle dit le lait servi sur demande, hors de la liste des ingrédients."],
];

// ======================= The reading of R412 and Annex V: the kinds of gluten and nuts, the paper without "Ne contient pas", the short declaration =======================
// Drawn on 2026-12-24 on Bram's decisions of that day (docs/decisions.md, "The reading of the Code de la consommation and of
// Annex V"): an article holding gluten says its cereals and one holding nuts its nuts, from the lists of Annex II points 1 and
// 8; the poster and the window labels print "Gluten (blé)"; no paper says what a recipe does not contain; a product label
// that does not fit tries the short declaration of article 30(5)(b) before it stays at 0. Shown on the canvas page "En cours"
// (in-progress.mjs) until Bram validates them; each row names the screen it replaces.
const CEREALS = ["Blé", "Seigle", "Orge", "Avoine", "Épeautre", "Kamut"];
// the kinds of the example data: the farine T55 brings blé, so does every recipe that holds it
const KINDS = { gluten: ["blé"] };
const KN = (k) => (KINDS[k] ? `${AN(k)} (${KINDS[k].join(", ")})` : AN(k));
const kindRow = (lab, items, on) => T("div", { style: { display: "flex", flexWrap: "wrap", gap: 6, alignItems: "center", padding: "8px 10px", borderRadius: 8, background: "var(--surface-sunken)" } },
  T("span", { className: "pa-label", style: { marginRight: 4 } }, lab), ...items.map((t) => X("Chip", { selected: on.includes(t) }, t)));
const FARINE = ["349 kcal", "1,2 g", "0,2 g", "72 g", "1,5 g", "10 g", "0 g"];
const editFarine = editSheet({ hue: "slate", icon: "farine", title: "Farine T55", name: area("farine de *blé*", { focused: true }), nameHint: MARKS, prev: preview("farine de **blé**"),
  on: ["gluten"], kinds: [kindRow("Céréales du gluten", CEREALS, ["Blé"])], traces: [], values: FARINE,
  algHint: "Avec le gluten, au moins une céréale, comme l'annexe II les nomme. L'affiche et les étiquettes vitrine impriment « Gluten (blé) » ; les fruits à coque disent les leurs de la même façon.",
  source: "Étiquette du fournisseur", sourceHint: "Minoterie exemple, sac de 25 kg, l'offre retenue le jour de l'enregistrement" });
const inspFarine = [X("InspectorHeader", { hue: "slate", icon: "farine", title: "Farine T55", tags: ["Ingrédient", "En grammes", "6 recettes"] }),
  isec("Allergènes", "1 sur 14", wrapRow(X("Tag", { icon: A.gluten.icon }, KN("gluten")))),
  isec("Valeurs pour 100 g", "", per100(FARINE)),
  isec("D'après", "", X("Lines", {}, X("Line", { label: "Étiquette du fournisseur", detail: "Minoterie exemple, sac de 25 kg", value: DAY })), X("Actions", {}, B("Modifier")))];

// the poster without "Ne contient pas", its allergens named with their kinds, "Peut contenir" only when the recipe has traces
const bigMark = (k, out) => T("span", { style: { width: 24, height: 24, borderRadius: 6, boxSizing: "border-box", display: "flex", alignItems: "center", justifyContent: "center", flex: "none", ...(out ? { border: "1.5px dashed " + INK, color: INK } : { background: INK, color: "#fff" }) } }, X("Icon", { name: A[k].icon, size: 14 }));
const posterKinds = (r, category) => paperBox({ width: 236, height: 334, padding: "12px 12px 8px", display: "flex", flexDirection: "column", fontSize: 8, overflow: "hidden" },
  T("div", { style: { display: "flex", justifyContent: "space-between" } }, kick(VENUE), kick("Allergènes")),
  T("div", { style: { display: "flex", alignItems: "center", gap: 8, marginTop: 10 } }, X("Badge", { hue: r.hue, icon: r.icon, size: 28 }),
    T("div", {}, kick(category), T("b", { className: "pa-display", style: { fontSize: 15, lineHeight: "17px" } }, r.name))),
  kick("Contient", { marginTop: 12 }),
  T("div", { style: { display: "grid", gridTemplateColumns: "1fr 1fr", gap: 8, marginTop: 6 } }, r.has.map(([k, from]) => T("div", { style: { display: "flex", alignItems: "center", gap: 6 } }, bigMark(k),
    T("span", { style: { display: "flex", flexDirection: "column", minWidth: 0 } }, T("b", { style: { fontSize: 8.5, whiteSpace: "nowrap" } }, KN(k)), T("span", { style: { fontSize: 6, color: "#6b5868", lineHeight: "8px" } }, from.split(", par")[0]))))),
  r.traces.length ? kick("Peut contenir", { marginTop: 12 }) : null,
  r.traces.length ? T("div", { style: { display: "flex", gap: 6, marginTop: 6 } }, r.traces.map(([k, from]) => T("div", { style: { display: "flex", alignItems: "center", gap: 6 } }, bigMark(k, true),
    T("span", { style: { display: "flex", flexDirection: "column" } }, T("b", { style: { fontSize: 8.5 } }, AN(k)), T("span", { style: { fontSize: 6, color: "#6b5868" } }, "traces possibles, " + from.split(", par")[0].toLowerCase()))))) : null,
  T("div", { style: { borderTop: "1px solid #e4dce1", marginTop: "auto", paddingTop: 5, fontSize: 5.5, color: "#6b5868" } }, `${VENUE}, allergènes de ${r.name}, à jour du ${DAY}. Imprimée le ${DAY}`));
const colour = () => field("Couleur", X("Segmented", { items: ["Couleur", "Noir et blanc"], selected: 1, label: "Couleur" }));
const tarPoster = printSheet2(R.tar, FORMATS2, 0, posterKinds(R.tar, "Tartes et flans"), "A4, une recette par page", [printer(), narrow("Copies", "1"), colour(),
  X("Callout", { tone: "info", compact: true }, T("p", {}, "Tartelette : citron vert, allergènes pas saisis. L'affiche imprime les trois allergènes connus."))]);
const ckPosterKinds = printSheet2(R.cookie, FORMATS2, 0, posterKinds(R.cookie, "Biscuits"), "A4, une recette par page", [printer(), narrow("Copies", "1"), colour()]);

// the window label with its kinds, and the sheet of window labels started on the tartelette
const winSizeKinds = () => desk("Étiquette vitrine, 105 × 74 mm", "Deux par quatre sur une feuille A4, sans marge sur les côtés, 0,5 mm en haut. Le nom, « Contient » avec chaque allergène par son icône et son nom, la céréale du gluten entre parenthèses, les traces ; pas de lignes de date.",
  T("div", { style: { display: "flex", gap: 36, alignItems: "flex-start" } },
    cap("Agrandie 2 fois", winLabel(R.cookie, 2, KN)),
    T("div", { style: { display: "flex", flexDirection: "column", gap: 18 } }, cap("À sa taille, à l'impression", winLabel(R.cookie, 1, KN)), cap("À sa taille, la tartelette", winLabel(R.tar, 1, KN)))));
const winAddKinds = printSheet2(R.tar, FORMATS2, 1, winSheet2([["tar", 1]], KN), "A4, 8 étiquettes de 105 × 74 mm", [picks2([["tar", 1]], "1 sur 8"), printer(), narrow("Feuilles", "1")]);

// the product label that tries the short declaration of article 30(5)(b): energy, fat, saturates, sugars, salt
const MID = { ...SH2.mid,
  list: "biscuit joconde (poudre d'**amande**, sucre glace, **œufs**, farine de **blé**, **beurre**), mousse au chocolat (chocolat noir 64 % (pâte de cacao, sucre, beurre de cacao, émulsifiant : lécithine de **soja**, **lait** entier en poudre), crème (**lait**), **œufs**, sucre), insert framboise (framboise, sucre, pectine), praliné (**noisettes**, sucre), glaçage (sucre, crème (**lait**), sirop de glucose, cacao maigre en poudre, gélatine)",
  decl: "énergie 1 684 kJ / 403 kcal ; matières grasses 24 g, dont acides gras saturés 13 g ; sucres 31 g ; sel 0,11 g" };
const prodShort = printSheet2(R.tar, FORMATS2, 2, prodSheet2([["tar", 12], ["mid", 9]]), "A4, 21 étiquettes de 70 × 42,3 mm",
  [picks2([["tar", 12], ["mid", 9, "avec la déclaration courte", true], ["long", 0, "ne tient pas sur l'étiquette"]], "21 sur 21"), field("Fait le", T("div", { style: { width: 160 } }, tf(DAY, { numeric: true }))), printer(),
    X("Callout", { tone: "info", compact: true }, T("p", {}, "Recette mi-longue exemple : avec toute sa déclaration, elle ne tient pas. Elle s'imprime avec la déclaration courte : énergie, matières grasses, acides gras saturés, sucres et sel."),
      T("p", {}, "Recette longue exemple : même avec la déclaration courte, son étiquette ne tient pas sans réduire le texte sous 1,2 mm de hauteur de x. Elle n'est pas imprimée."))]);
const prodSizeShort = () => desk("Étiquette produit, 70 × 42,3 mm : la déclaration courte", "Quand la déclaration complète ne tient pas, l'étiquette essaie la déclaration courte de l'article 30(5)(b) : l'énergie, les matières grasses, les acides gras saturés, les sucres et le sel. Le texte reste à 6,8 pt, jamais réduit.",
  T("div", { style: { display: "flex", gap: 36, alignItems: "flex-start" } },
    cap("Agrandie 3 fois", prodLabel(MID, 3)),
    T("div", { style: { display: "flex", flexDirection: "column", gap: 18 } }, cap("À sa taille, à l'impression", prodLabel(MID)))));

// "Imprimer" on the technical sheet: its callout no longer speaks of what the paper does not contain
const sheetPrintKinds = (sel) => printSheet2(R.tar, FORMATS_SHEET, sel, sel ? dossierMini : ficheMini, sel ? "A4, 5 pages : la couverture, la mise en place, le déroulé sur deux pages, les allergènes" : "A4, une page",
  [printer(), narrow("Copies", "1"), colour(),
    X("Callout", { tone: "info", compact: true }, T("p", {}, sel ? "Citron vert, allergènes pas saisis : la page des allergènes imprime les trois connus." : "Citron vert, allergènes pas saisis : la fiche imprime les trois allergènes connus."))]);

const AL_READING_ROWS = [
  ["AL-R-modifier-cereales", "R1. Les céréales du gluten, dans « Modifier »", () => artScreen("Farine T55", inspFarine, editFarine, KN), "Pour CPT-26.1 et CPT-26.4, nouvel état de M2. La farine T55 : « Gluten » allumé, une rangée apparaît dessous, « Céréales du gluten », avec les six de l'annexe II (blé, seigle, orge, avoine, épeautre, kamut), « Blé » choisi. Les fruits à coque ont la même rangée, « Fruits à coque » avec les huit (amandes, noisettes, noix, noix de cajou, noix de pécan, noix du Brésil, pistaches, noix de macadamia), qu'aucun article des données d'exemple ne contient. Le gluten ou les fruits à coque allumés sans rien de choisi : « Enregistrer » est refusé sur la rangée. Les traces n'en demandent pas."],
  ["AL-R-inspecteur-cereales", "R1. Les céréales dans l'inspecteur et le tableau", () => artScreen("Farine T55", inspFarine, undefined, KN), "Pour CPT-26.3, nouvel état de M3 et M11. L'inspecteur de la farine T55 dit « Gluten (blé) » sous « Allergènes », et sa ligne du tableau « Gluten (blé) ». Les écrans d'une recette (fiche, détail, onglet Étiquette) gardent « Gluten » sans parenthèses."],
  ["AL-R-affiche", "R2. L'affiche, sans « Ne contient pas »", () => tarTab(tarPoster), "Pour CPT-26.10, remplace AL-imprimer-affiche. La tartelette des données d'exemple : « Contient » avec « Gluten (blé) », « Œufs » et « Lait », puis le pied. « Ne contient pas » ne s'imprime plus, la recette complète ou non ; il reste sur les écrans. L'encadré dit encore le citron vert pas saisi."],
  ["AL-R-affiche-traces", "R2. L'affiche d'une recette avec des traces", () => ckTab(ckPosterKinds), "Pour CPT-26.10, remplace AL-M4-affiche. Le cookie : « Gluten (blé) », « Œufs », « Soja », « Lait », puis « Peut contenir » « Fruits à coque » en pointillés, sans céréale ni sorte pour une trace. Plus de liste des neuf qu'il ne contient pas."],
  ["AL-R-vitrine", "R3. L'étiquette vitrine, « Gluten (blé) »", () => winSizeKinds(), "Pour CPT-26.11, remplace AL-M7-vitrine. 105 × 74 mm : le cookie et la tartelette, « Gluten (blé) » dans sa pastille ; le reste comme M7."],
  ["AL-R-ajouter", "R3. Ajouter une recette, l'aperçu avec la céréale", () => tarTab([winAddKinds, addPop]), "Pour CPT-26.11 et CPT-26.12, remplace AL-M6-ajouter. Seul l'aperçu change : l'étiquette de la tartelette dit « Gluten (blé) »."],
  ["AL-R-declaration-courte", "R4. Une étiquette produit qui tient avec la déclaration courte", () => tarTab(prodShort), "Pour CPT-26.12, remplace AL-M8-ne-tient-pas. « Recette mi-longue exemple », une recette des tests : avec toute sa déclaration elle ne tient pas, avec la déclaration courte de l'article 30(5)(b) elle tient ; sa ligne le dit sans être signalée, son compteur à 9. « Recette longue exemple » ne tient même pas ainsi : signalée, à 0, comme avant. L'encadré dit les deux."],
  ["AL-R-produit-court", "R4. L'étiquette produit avec la déclaration courte, à sa taille", () => prodSizeShort(), "Pour CPT-26.12, nouvel état de M7. « Pour 100 g : énergie 1 684 kJ / 403 kcal ; matières grasses 24 g, dont acides gras saturés 13 g ; sucres 31 g ; sel 0,11 g. », les mots de l'annexe XV, « sucres » seul sans les glucides. Sa déclaration complète, « glucides 40 g, dont sucres 31 g ; protéines 6,8 g » en plus, ne tient pas avec cette liste."],
  ["AL-R-fiche", "R5. Imprimer la fiche technique, l'encadré", () => tarSheet(sheetPrintKinds(0)), "Pour CPT-26.13, remplace AL-M12-fiche. Seul l'encadré change : « la fiche imprime les trois allergènes connus ». Aucun papier ne dit ce qu'une recette ne contient pas."],
  ["AL-R-dossier", "R5. Imprimer le dossier, l'encadré", () => tarSheet(sheetPrintKinds(1)), "Pour CPT-26.21, remplace AL-M12-dossier. L'encadré : « la page des allergènes imprime les trois connus ». La page des allergènes du dossier ne donne plus les quatorze avec « Non » : elle donne ceux que la recette contient, comme l'affiche (page « Impression »)."],
];
export const AL_READING = {
  id: "al-lecture-r412",
  title: "AL. La lecture de R412 et de l'annexe V : les écrans à valider",
  intro: "Dessinés le 24 déc. sur tes décisions du jour (« Oui, tes recos ») : le gluten dit ses céréales et les fruits à coque leurs sortes, « Gluten (blé) » sur l'affiche et les étiquettes vitrine ; « Ne contient pas » quitte le papier et reste à l'écran ; une étiquette produit qui ne tient pas essaie la déclaration courte avant de rester à 0. Chaque écran dit celui qu'il remplace. La page « Impression » porte l'affiche, les étiquettes vitrine et la page des allergènes du dossier redessinées. Une fois validés, ils remplacent ceux de la référence d'AL.",
  rows: AL_READING_ROWS,
};

export const SCREENS_AL = [...SCREENS_AL_FIRST, ...AL_MORE.map(([key, title, build]) => [key, A_, title, build, "AL"])];
