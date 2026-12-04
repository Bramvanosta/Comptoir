// Proposals to discuss with Bram before they go into the reference or the ideas: each one drawn apart, with its
// note, on the canvas page "À discuter". Rows: [file, title, build, note, width, height].
// First question (2026-12-04): where a recipe's allergens and nutrition values live, without a third and a fourth
// tab beside "Fiche technique" and "Édition". Example data: the tartelette of the reference, 12 pieces of 100 g.
import { X, T, B, screen, sec, COMP, STEPS, recipeActions } from "./screens.mjs";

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
  sec("Allergènes", "4 sur 14", tags()),
  sec("Valeurs", "une pièce de 100 g", lines(PIECE), B("Détail…", { size: "small" })),
  ...(more || []));
const onSheet = (over) => screen({ nav: "rec", item: "tar", toolbar: toolbar(recipeActions(0)), over,
  content: T("div", { style: { display: "grid", gridTemplateColumns: "328px minmax(0, 1fr)", gap: 24, alignItems: "start" } }, sheetLeft(), steps()) });

// 1b. the detail, a sheet over the technical sheet: per 100 g and per piece, and what each component brings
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

// 2. one third tab, "Étiquette": what a label of the recipe says, allergens and values together
const label = T("div", { style: { width: 300, padding: "16px 18px", boxSizing: "border-box", background: "#fff", color: "#231626", borderRadius: 4, boxShadow: "0 0 0 1px var(--line), 0 2px 8px rgba(0,0,0,.08)", display: "flex", flexDirection: "column", gap: 8, fontSize: 11, lineHeight: "15px" } },
  T("b", { style: { fontSize: 14 } }, "Tartelette citron meringuée"),
  T("span", {}, T("b", {}, "Ingrédients : "), "crème citron (sucre, ", T("b", {}, "oeufs"), ", jus de citron, ", T("b", {}, "beurre"), "), pâte sucrée (", T("b", {}, "farine de blé"), ", ", T("b", {}, "beurre"), ", sucre glace, poudre d'", T("b", {}, "amande"), ", ", T("b", {}, "oeufs"), "), meringue italienne (sucre, blancs d'", T("b", {}, "oeufs"), "), citron vert."),
  T("span", {}, "Pour 100 g : 384 kcal ; matières grasses 20 g dont saturées 12 g ; glucides 46 g dont sucres 31 g ; protéines 5,2 g ; sel 0,15 g."),
  T("span", { style: { color: "#6b5868" } }, "Pâtisserie exemple. À consommer dans les 2 jours."));
const onLabelTab = () => screen({ nav: "rec", item: "tar",
  toolbar: toolbar([X("Segmented", { items: ["Fiche technique", "Édition", "Étiquette"], selected: 2, label: "Vue" }), X("ToolbarSeparator"), B("Imprimer", { icon: "printer" }), X("IconButton", { icon: "ellipsis", label: "Plus", variant: "default" })]),
  content: T("div", { style: { display: "grid", gridTemplateColumns: "minmax(0, 1fr) 300px", gap: 32, alignItems: "start" } },
    T("div", { style: { display: "flex", flexDirection: "column", gap: 32 } },
      sec("Allergènes", "4 sur 14, tirés des composants", tags()),
      sec("Valeurs", "tirées des composants, cuisson comprise", X("Table", { columns: ["", { label: "Pour 100 g", align: "end" }, { label: "Une pièce", align: "end" }], rows: [
        ["Énergie", "384 kcal", "384 kcal"], ["Matières grasses", "20 g", "20 g"], ["Glucides", "46 g", "46 g"], ["dont sucres", "31 g", "31 g"], ["Protéines", "5,2 g", "5,2 g"], ["Sel", "0,15 g", "0,15 g"]].map((r) => ({ cells: [{ text: r[0] }, { text: r[1], numeric: true }, { text: r[2], numeric: true }] })) })),
      sec("À compléter", "1", X("Lines", {}, X("Line", { swatch: "warn", label: "Citron vert", detail: "allergènes et valeurs pas saisis" }, B("Saisir", { size: "small" }))))),
    T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } }, T("span", { className: "pa-label" }, "L'étiquette, aperçu"), label)) });

export const PROPOSALS = [
  ["Propose-valeurs-fiche", "1. Sur la fiche technique, recommandé", () => onSheet(), "Où vivent les allergènes et les valeurs d'une recette, sans 3e ni 4e onglet ?\n\nProposition 1, recommandée : sur la fiche technique, dans sa colonne étroite, sous « À peser », comme sur la fiche imprimée. Les allergènes en étiquettes, les valeurs d'une pièce en quatre lignes (énergie, matières grasses, sucres, sel).\n\nDeux onglets seulement, comme aujourd'hui. On les voit à l'établi sans rien chercher. « Détail… » ouvre le reste (1b).", 1280, 800],
  ["Propose-valeurs-detail", "1b. Le détail, par-dessus la fiche", () => onSheet(detail), "Le détail ne prend pas de place sur la fiche : une feuille, ouverte par « Détail… ».\n\nÀ gauche, toutes les valeurs, pour 100 g et pour une pièce. À droite, ce que chaque composant apporte à une fournée, et celui à compléter (le citron vert, compté à zéro).\n\nLes allergènes ont le même détail : la base ou l'ingrédient qui apporte chacun.", 1280, 800],
  ["Propose-valeurs-etiquette", "2. Un seul onglet de plus, « Étiquette »", onLabelTab, "Proposition 2 : un troisième onglet, « Étiquette », qui réunit tout ce qu'une étiquette dit : les allergènes, les valeurs et la liste des ingrédients, avec l'aperçu.\n\nPlus complet, mais un onglet de plus, qu'on n'ouvre qu'au moment d'étiqueter. Il irait avec l'idée des étiquettes du labo.\n\nLes deux peuvent coexister : le résumé sur la fiche (1), l'étiquette ailleurs (Labo, Étiquettes).", 1280, 800],
];
