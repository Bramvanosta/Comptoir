// Proposals to discuss with Bram before they go into the reference or the ideas: each one drawn apart, with its
// note, on the canvas page "À discuter". Rows: [file, title, build, note, width, height].
// First question (2026-12-04): where a recipe's allergens and nutrition values live, without a third and a fourth
// tab beside "Fiche technique" and "Édition". Example data: the tartelette of the reference, 12 pieces of 100 g.
import { X, T, B, screen, sec, field, tf, COMP, STEPS, recipeActions } from "./screens.mjs";
import { posterMini, paperBox, INK, FROM, compAlg, A, ALG, algTags } from "./ideas-labo.mjs";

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
// the tab keeps every detail, as first drawn: allergens, the values, what is missing, and the label as it prints
const onLabelTab = (over) => screen({ nav: "rec", item: "tar", over, toolbar: labelTabBar(),
  content: T("div", { style: { display: "grid", gridTemplateColumns: "minmax(0, 1fr) " + LABEL_W + "px", gap: 32, alignItems: "start" } },
    T("div", { style: { display: "flex", flexDirection: "column", gap: 32 } },
      sec("Allergènes", "4 sur 14, tirés des composants", tags()),
      sec("Valeurs", "tirées des composants, cuisson comprise", X("Table", { columns: ["", { label: "Pour 100 g", align: "end" }, { label: "Une pièce", align: "end" }], rows: [
        ["Énergie", "384 kcal", "384 kcal"], ["Matières grasses", "20 g", "20 g"], ["Glucides", "46 g", "46 g"], ["dont sucres", "31 g", "31 g"], ["Protéines", "5,2 g", "5,2 g"], ["Sel", "0,15 g", "0,15 g"]].map((r) => ({ cells: [{ text: r[0] }, { text: r[1], numeric: true }, { text: r[2], numeric: true }] })) })),
      sec("À compléter", "1", X("Lines", {}, X("Line", { swatch: "warn", label: "Citron vert", detail: "allergènes et valeurs pas saisis" }, B("Saisir", { size: "small" }))))),
    T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } }, T("span", { className: "pa-label" }, "L'étiquette, aperçu"), label)) });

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
const printSheet = (sel, preview, side, act) => X("Sheet", { x: 306, width: 900, icon: "printer", hue: "amber", title: "Imprimer", text: "Tartelette citron meringuée" },
  X("SheetPart", {}, T("div", { style: { display: "grid", gridTemplateColumns: LABEL_W + "px minmax(0, 1fr)", gap: 28, alignItems: "start" } },
    T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } }, preview, T("span", { className: "pa-muted", style: { fontSize: 12 } }, sel === 1 ? "A4, 8 étiquettes de 105 × 74 mm" : "A4, 21 étiquettes de 70 × 42 mm")),
    T("div", { style: { display: "flex", flexDirection: "column", gap: 16 } },
      field("Format", X("Segmented", { items: FORMATS, selected: sel, label: "Format" })), ...side))),
  X("Actions", {}, B("Annuler"), B("Enregistrer en PDF…"), B(act, { variant: "primary" })));
const WIN = [["tar", 2], ["flan", 2], ["sable", 2], ["fin", 2]];
const PROD = [["tar", 12], ["sable", 9]];
const printWindow = printSheet(1, winSheet(WIN), [picksList(WIN, 8),
  X("FieldGrid", { columns: "1fr 96px" }, field("Imprimante", X("PopUpButton", { icon: "printer", value: "Imprimante du bureau" })), field("Feuilles", X("Stepper", { value: "1" })))], "Imprimer");
const printProduct = printSheet(2, prodSheet(PROD), [picksList(PROD, 21),
  X("FieldGrid", { columns: "auto auto" }, field("Fait le", tf("4 déc. 2026", { numeric: true })), field("Imprimante", X("PopUpButton", { icon: "printer", value: "Imprimante du bureau" }))),
  X("Callout", { tone: "info", compact: true }, T("p", {}, "Tartelette : citron vert, allergènes et valeurs pas saisis."))], "Imprimer");

export const PROPOSALS = [
  ["Propose-valeurs-fiche", "1. Sur la fiche technique", () => onSheet(), "Où vivent les allergènes et les valeurs d'une recette, sans 3e ni 4e onglet de données ?\n\nSur la fiche technique, dans sa colonne étroite, sous « À peser », comme sur la fiche imprimée : les allergènes en étiquettes, les valeurs d'une pièce en quatre lignes.\n\nChacun a son « Détail… » (1b, 1c), pour ne rien perdre de l'ancien onglet Allergènes.", 1280, 800],
  ["Propose-allergenes-detail", "1b. Le détail des allergènes", () => onSheet(algDetail), "Ce que montrait l'onglet Allergènes, dans une feuille ouverte par « Détail… » :\n\nce que la recette contient et d'où vient chaque allergène, ce qu'elle ne contient pas, et les allergènes de chaque composant, avec celui à compléter.", 1280, 800],
  ["Propose-valeurs-detail", "1c. Le détail des valeurs", () => onSheet(detail), "La même feuille pour les valeurs : à gauche toutes les valeurs, pour 100 g et pour une pièce ; à droite ce que chaque composant apporte à une fournée, et celui à compléter (compté à zéro).", 1280, 800],
  ["Propose-valeurs-etiquette", "2. L'onglet « Étiquette »", () => onLabelTab(), "Un troisième onglet, « Étiquette », avec tout le détail : les allergènes, les valeurs, ce qui reste à saisir, et l'étiquette du produit telle qu'elle s'imprime.\n\n« Imprimer… » propose les trois : l'affiche des allergènes, les étiquettes vitrine, les étiquettes produit (2b, 2c).", 1280, 800],
  ["Propose-imprimer-vitrine", "2b. Imprimer les étiquettes vitrine", () => onLabelTab(printWindow), "Les étiquettes vitrine, 8 par feuille A4 : la recette de l'onglet d'abord, puis d'autres, chacune avec son nombre d'étiquettes. La feuille se remplit dans l'aperçu, « 8 sur 8 ».\n\nL'affiche se choisit au même endroit, premier format.", 1280, 800],
  ["Propose-imprimer-produit", "2c. Imprimer les étiquettes produit", () => onLabelTab(printProduct), "Les étiquettes produit sont petites aussi : 21 par feuille A4, regroupées de la même façon, plusieurs recettes sur une feuille.\n\nLa date de fabrication s'imprime sur chacune ; ce qui manque à une recette est dit avant d'imprimer.", 1280, 800],
];
