// Ideas of the catalogue no milestone carries yet, drawn to judge them. Rows: [key, idea, title, build, family].
// Family "Labo et conformité": allergens, labels, hygiene of the laboratory, the production plan, stock, losses,
// the barcode scanner. A fifth area of the sidebar, Labo, holds Production, Stock, Hygiène, Étiquettes and Pertes;
// the allergens stay where their objects are, on the article and on the recipe.
// The model drawn here, a proposal: a lot is what one delivery brings of one article (the supplier's lot number,
// its use-by date, its quantity), and each batch made gets its own lot (F-0312-02: made on 3 Dec., second of the
// day). Stock is never typed: it goes up with the lines of invoices read (M5) and down with the batches ticked
// as made in the production plan, at the quantities bought of their components; a count now and then corrects
// the gap. A batch takes the lots with the nearest use-by date first. Example data only, in line with the
// reference: the week of 30 Nov. 2026, today Thursday 3 Dec., the market on Saturday.
import { X, T, NAV, screen, B, sec, isec, field, tf } from "./screens.mjs";

// ---------- the frame: a fifth area, Labo ----------
const LABO_ITEMS = [{ id: "prod", label: "Production" }, { id: "stock", label: "Stock", count: 11 }, { id: "hyg", label: "Hygiène", count: 2 }, { id: "etiq", label: "Étiquettes", count: 6 }, { id: "pertes", label: "Pertes" }];
const navLabo = () => {
  const nav = NAV(true).map((g) => ({ ...g }));
  nav.splice(nav.length - 1, 0, { id: "labo", label: "Labo", icon: "chef-hat", items: LABO_ITEMS });
  return nav;
};
const side = (current, currentItem) => X("Sidebar", { venue: "Pâtisserie exemple", current, ...(currentItem ? { currentItem } : {}), nav: navLabo(), status: "Assistant exemple connecté", statusDetail: "par le serveur MCP local" });
const bar = (title, subtitle, ...actions) => X("Toolbar", { title, subtitle }, ...actions);
const muted = (t) => T("span", { className: "pa-muted", style: { fontSize: 12 } }, t);
const row = (gap, ...kids) => T("div", { style: { display: "flex", alignItems: "center", gap, flexWrap: "wrap" } }, ...kids);
const mt = (px, ...kids) => T("div", { style: { marginTop: px } }, ...kids);
// a box to tick by hand, as in the export of M4
const box = (on, dim) => T("span", { style: { width: 16, height: 16, flex: "none", borderRadius: 4, display: "inline-flex", alignItems: "center", justifyContent: "center", ...(on ? { background: "var(--accent)", color: "var(--on-accent)" } : { border: "1px solid var(--line-strong)", background: "var(--surface)" }), ...(dim ? { opacity: 0.38 } : {}) } }, on ? X("Icon", { name: "check", size: 12, strokeWidth: 3 }) : null);
// a markup table on the classes of Table, for cells that hold controls
const th = (t, end, w) => T("th", { className: end ? "is-end" : undefined, style: w ? { width: w } : undefined }, t);
const td = (end, ...kids) => T("td", { className: end ? "is-end" : undefined, style: { padding: "8px 16px" } }, ...kids);
const nameCell = (hue, icon, title, sub) => T("span", { className: "pa-cell-name" }, X("Badge", { hue, icon }), T("span", { className: "pa-row-text" }, T("b", {}, title), sub ? T("small", {}, sub) : null));
// paper: white in both appearances, as the PDF of M5
const INK = "#231626";
const paperBox = (style, ...kids) => T("div", { style: { background: "#fff", color: INK, borderRadius: 4, boxShadow: "0 0 0 1px var(--line), 0 2px 8px rgba(0,0,0,.08)", boxSizing: "border-box", ...style } }, ...kids);

// ---------- the fourteen allergens, as print.mjs has them ----------
const ALG = [["gluten", "wheat", "Gluten"], ["crustaces", "shrimp", "Crustacés"], ["oeufs", "egg", "Oeufs"], ["poissons", "fish", "Poissons"],
  ["arachides", "arachide", "Arachides"], ["soja", "bean", "Soja"], ["lait", "milk", "Lait"], ["fruits-a-coque", "nut", "Fruits à coque"],
  ["celeri", "celeri", "Céleri"], ["moutarde", "moutarde", "Moutarde"], ["sesame", "sesame", "Sésame"], ["sulfites", "sulfites", "Sulfites"],
  ["lupin", "lupin", "Lupin"], ["mollusques", "shell", "Mollusques"]];
const A = Object.fromEntries(ALG.map(([k, i, n]) => [k, { icon: i, name: n }]));
const chips = (on) => T("div", { style: { display: "flex", flexWrap: "wrap", gap: 6 } }, ALG.map(([k, ic, n]) => X("Chip", { hue: on.includes(k) ? "amber" : "grey", icon: ic, selected: on.includes(k) }, n)));
const algTags = (ks) => ks.length ? T("span", { style: { display: "flex", gap: 6, flexWrap: "wrap", justifyContent: "flex-end" } }, ks.map((k) => X("Tag", { icon: A[k].icon }, A[k].name))) : X("Rate", {}, "aucun");

// ======================= Allergènes dans l'app =======================

// ---------- an article's allergens, set on the article ----------
// [name, hue, icon, type, allergens, traces, state]
const ARTA = [
  ["Beurre doux 82 %", "gold", "beurre", "Ingrédient", ["lait"], []],
  ["Crème liquide 35 %", "blue", "creme", "Ingrédient", ["lait"], []],
  ["Farine T55", "slate", "farine", "Ingrédient", ["gluten"], []],
  ["Sucre semoule", "slate", "sucre", "Ingrédient", [], []],
  ["Oeufs entiers liquides", "amber", "egg", "Ingrédient", ["oeufs"], []],
  ["Poudre d'amande", "copper", "amande", "Ingrédient", ["fruits-a-coque"], []],
  ["Pistache émondée", "green", "pistache", "Ingrédient", ["fruits-a-coque"], []],
  ["Chocolat noir 64 %", "copper", "chocolat", "Ingrédient", ["soja", "lait"], ["fruits-a-coque"]],
  ["Lait entier", "blue", "milk", "Ingrédient", ["lait"], []],
  ["Citron vert", "green", "citron", "Ingrédient", null, []],
];
const algTable = X("Table", { columns: ["Article", "Allergènes"], rows: ARTA.map((a) => ({
  ...(a[0] === "Chocolat noir 64 %" ? { selected: true } : {}), ...(a[4] === null ? { flagged: true } : {}),
  cells: [{ name: { hue: a[1], icon: a[2], title: a[0], subtitle: a[3] } },
    a[4] === null ? { rate: "Pas saisis", tone: "warn" } : a[4].length ? { text: a[4].map((k) => A[k].name).join(", ") + (a[5].length ? ", traces de " + a[5].map((k) => A[k].name.toLowerCase()).join(", ") : ""), numeric: false } : { text: "aucun", tone: "muted", numeric: false }],
})) });
const scrArticle = () => screen({ side: side("ach", "art"),
  toolbar: bar("Articles", "15 articles, 1 sans allergènes saisis", X("PopUpButton", { value: "Ingrédients" }), X("SearchField", { placeholder: "Chercher un article", shortcut: "⌘F" }), B("Nouvel article", { variant: "primary", icon: "plus" })),
  content: algTable,
  inspector: [
    X("InspectorHeader", { hue: "copper", icon: "chocolat", title: "Chocolat noir 64 %", tags: ["Ingrédient", "En grammes", "3 recettes"] }),
    isec("Allergènes", "2 sur 14", chips(["soja", "lait"])),
    isec("Traces possibles", "1", row(6, X("Chip", { hue: "amber", icon: "nut", selected: true }, "Fruits à coque"), B("Ajouter", { size: "small", icon: "plus" }))),
    isec("D'après", "", X("Lines", {},
      X("Line", { label: "Étiquette du fournisseur", detail: "Chocolatier exemple, sac de 5 kg", value: "2 déc. 2026" })),
      X("Actions", {}, B("Enregistrer", { variant: "primary" }))),
  ] });

// ---------- a recipe's allergens, drawn from its components and bases ----------
const algToolbar = X("Toolbar", { history: true, title: "Tartelette citron meringuée", subtitle: "Tartes et flans, 4 allergènes sur 14", hue: "gold", icon: "tartelette" },
  X("Segmented", { items: ["Fiche technique", "Édition", "Allergènes"], selected: 2, label: "Vue" }), X("ToolbarSeparator"), B("Imprimer", { icon: "printer" }), X("IconButton", { icon: "ellipsis", label: "Plus", variant: "default" }));
// which component brings each allergen: print.mjs, "allergens" of the tartelette
const FROM = [["gluten", "Pâte sucrée", "farine T55"], ["oeufs", "Pâte sucrée, crème citron, meringue italienne", "oeufs entiers liquides"], ["lait", "Crème citron, beurre pour les moules", "beurre doux 82 %"], ["fruits-a-coque", "Pâte sucrée", "poudre d'amande"]];
const compAlg = [["Crème citron", "Base", "lavender", "citron", ["oeufs", "lait"]], ["Pâte sucrée", "Base", "lavender", "rouleau", ["gluten", "oeufs", "fruits-a-coque"]], ["Meringue italienne", "Base", "lavender", "meringue", ["oeufs"]], ["Beurre doux, pour les moules", "Ingrédient", "gold", "beurre", ["lait"]], ["Citron vert, zestes", "Ingrédient, allergènes pas saisis", "green", "citron", null]];
const scrRecipe = (over) => screen({ side: side("rec", "tar"), toolbar: algToolbar, over,
  content: [
    sec("Contient", "4, tirés des composants", X("List", {}, FROM.map(([k, from, via]) => X("ListRow", { hue: "amber", icon: A[k].icon, title: A[k].name, subtitle: from + ", par " + via })))),
    sec("Par composant", "5, dont 1 à compléter", X("List", {}, compAlg.map((c) => X("ListRow", { hue: c[2], icon: c[3], badgeSize: 28, title: c[0], subtitle: c[1], ...(c[4] === null ? { subtitleTone: "warn", flagged: true } : {}) },
      c[4] === null ? B("Saisir", { size: "small" }) : algTags(c[4]))))),
  ],
  inspector: [
    isec("Allergènes", "à jour du 2 déc. 2026", X("Figure", { value: "4", unit: "sur 14" }),
      mt(12, row(6, ...FROM.map(([k]) => X("Tag", { icon: A[k].icon }, A[k].name))))),
    isec("Ne contient pas", "10", row(6, ...ALG.filter(([k]) => !FROM.some(([f]) => f === k)).map(([, ic, n]) => X("Tag", { tone: "outline", icon: ic }, n)))),
    isec("Incomplet", "", X("Lines", {}, X("Line", { swatch: "warn", label: "Citron vert", detail: "allergènes pas saisis" }, B("Saisir", { size: "small" })))),
    isec("Sur papier", "", T("div", { style: { display: "flex", flexDirection: "column", gap: 8, alignItems: "flex-start" } },
      B("Imprimer l'affiche…", { icon: "printer" }), B("Imprimer des étiquettes…", { icon: "sticker" }))),
  ] });

// ---------- printing the poster or the labels from the app ----------
const posterMini = paperBox({ width: 236, height: 334, padding: "14px 14px 10px", display: "flex", flexDirection: "column", fontSize: 8, overflow: "hidden" },
  T("div", { style: { display: "flex", justifyContent: "space-between", fontSize: 6.5, fontWeight: 700, letterSpacing: ".08em", textTransform: "uppercase", color: "#6b5868" } }, T("span", {}, "Pâtisserie exemple"), T("span", {}, "Allergènes")),
  T("div", { style: { display: "flex", alignItems: "center", gap: 8, marginTop: 14 } }, X("Badge", { hue: "gold", icon: "tartelette", size: 30 }),
    T("b", { className: "pa-display", style: { fontSize: 15, lineHeight: "17px" } }, "Tartelette citron meringuée")),
  T("div", { style: { marginTop: 14, fontSize: 6.5, fontWeight: 700, letterSpacing: ".08em", textTransform: "uppercase", color: "#6b5868" } }, "Contient"),
  T("div", { style: { display: "grid", gridTemplateColumns: "1fr 1fr", gap: 8, marginTop: 8 } }, FROM.map(([k, from]) => T("div", { style: { display: "flex", alignItems: "center", gap: 6 } },
    T("span", { style: { width: 28, height: 28, borderRadius: 14, background: INK, color: "#fff", display: "flex", alignItems: "center", justifyContent: "center", flex: "none" } }, X("Icon", { name: A[k].icon, size: 16 })),
    T("span", { style: { display: "flex", flexDirection: "column", minWidth: 0 } }, T("b", { style: { fontSize: 8.5, whiteSpace: "nowrap" } }, A[k].name), T("span", { style: { fontSize: 6, color: "#6b5868", lineHeight: "8px" } }, from.split(",")[0]))))),
  T("div", { style: { marginTop: "auto", fontSize: 6.5, fontWeight: 700, letterSpacing: ".08em", textTransform: "uppercase", color: "#6b5868" } }, "Ne contient pas"),
  T("div", { style: { display: "flex", flexWrap: "wrap", gap: 3, marginTop: 5 } }, ALG.filter(([k]) => !FROM.some(([f]) => f === k)).map(([, ic, n]) => T("span", { style: { display: "inline-flex", alignItems: "center", gap: 2, border: "1px solid #d8cfd5", borderRadius: 8, padding: "1px 4px", fontSize: 6 } }, X("Icon", { name: ic, size: 7 }), n))),
  T("div", { style: { borderTop: "1px solid #e4dce1", marginTop: 10, paddingTop: 5, fontSize: 5.5, color: "#6b5868" } }, "À jour du 2 déc. 2026, imprimée le 3 déc. 2026"));
const algPrint = X("Sheet", { x: 386, width: 740, icon: "printer", hue: "amber", title: "Imprimer les allergènes", text: "Tartelette citron meringuée" },
  X("SheetPart", {}, T("div", { style: { display: "grid", gridTemplateColumns: "236px minmax(0, 1fr)", gap: 24, alignItems: "start" } },
    posterMini,
    T("div", { style: { display: "flex", flexDirection: "column", gap: 16 } },
      field("Format", X("Segmented", { items: ["Affiche A4", "Étiquettes, 8 par feuille"], selected: 0, label: "Format" })),
      field("Recettes", T("div", { style: { display: "flex", flexWrap: "wrap", gap: 6 } },
        X("Chip", { hue: "gold", icon: "tartelette", selected: true }, "Tartelette citron meringuée"), X("Chip", { icon: "plus" }, "Ajouter"))),
      X("FieldGrid", { columns: "1fr 96px" }, field("Imprimante", X("PopUpButton", { icon: "printer", value: "Imprimante du bureau" })), field("Copies", X("Stepper", { value: "1" }))),
      field("Couleur", X("Segmented", { items: ["Couleur", "Noir et blanc"], selected: 1, label: "Couleur" })),
      X("Callout", { tone: "info", compact: true }, T("p", {}, "Citron vert : allergènes pas saisis."))))),
  X("Actions", {}, B("Annuler"), B("Enregistrer en PDF…"), B("Imprimer", { variant: "primary" })));
const scrAlgPrint = () => scrRecipe(algPrint);

// ======================= Étiquettes =======================
// [product, hue, icon, format, pack, weight, keeps, last printed]
const LAB = [
  ["Sablé breton", "amber", "sable", "Épicerie", "sachet de 10", "200 g", "30 jours", "aujourd'hui"],
  ["Financier noisette", "amber", "financier", "Épicerie", "sachet de 6", "210 g", "10 jours", "28 nov."],
  ["Madeleine au miel", "amber", "madeleine", "Épicerie", "sachet de 8", "240 g", "10 jours", "28 nov."],
  ["Cookie chocolat noisette", "amber", "cookie", "Épicerie", "sachet de 3", "180 g", "15 jours", "21 nov."],
  ["Tartelette citron meringuée", "gold", "tartelette", "À emporter", "boîte à tartelette", "110 g", "1 jour", "2 déc."],
  ["Flan vanille", "gold", "flan", "À emporter", "part", "130 g", "2 jours", "2 déc."],
];
const labToolbar = (sub) => bar("Étiquettes", sub || "6 produits, 2 formats", X("Segmented", { items: ["Tous", "Épicerie", "À emporter"], selected: 0, label: "Format" }), X("ToolbarSeparator"),
  B("Imprimante", { icon: "printer" }), B("Imprimer…", { variant: "primary", icon: "sticker" }));
const labTable = (sel = 0) => X("Table", { columns: ["Produit", { label: "Format", width: "112px" }, { label: "Poids net", align: "end" }, { label: "Se garde", align: "end" }, { label: "Imprimée", align: "end" }],
  rows: LAB.map((l, i) => ({ ...(i === sel ? { selected: true } : {}), cells: [{ name: { hue: l[1], icon: l[2], title: l[0], subtitle: l[4] } }, { text: l[3], numeric: false }, { text: l[5] }, { text: l[6] }, { text: l[7], tone: "muted" }] })),
  add: "Faire l'étiquette d'une recette", addIcon: "search" });
// the label as the thermal printer prints it: 58 by 40 mm, black only, the allergens in bold
const thermal = (scale = 5) => paperBox({ width: 58 * scale, height: 40 * scale, padding: `${2.4 * scale}px ${2.6 * scale}px`, fontSize: 1.62 * scale, lineHeight: `${2.15 * scale}px`, color: "#111", display: "flex", flexDirection: "column", fontFamily: "-apple-system, BlinkMacSystemFont, sans-serif" },
  T("div", { style: { display: "flex", justifyContent: "space-between", alignItems: "baseline", gap: 6 } },
    T("b", { className: "pa-display", style: { fontSize: 3.4 * scale, lineHeight: `${3.8 * scale}px`, color: "#111" } }, "Sablé breton"), T("span", { style: { fontSize: 1.5 * scale } }, "Biscuit pur beurre")),
  T("div", { style: { marginTop: 1.2 * scale } }, "Ingrédients : farine de ", T("b", {}, "blé"), ", beurre (", T("b", {}, "lait"), "), sucre, ", T("b", {}, "oeufs"), ", sel."),
  T("div", { style: { marginTop: 0.8 * scale } }, "Conserver à l'abri de la chaleur et de l'humidité."),
  T("div", { style: { marginTop: "auto", display: "flex", justifyContent: "space-between", alignItems: "flex-end", gap: 8 } },
    T("div", {}, T("div", {}, "À consommer de préférence avant le"), T("b", { style: { fontSize: 2.2 * scale } }, "02/01/2027"), T("div", {}, "Lot F-0312-02")),
    T("div", { style: { textAlign: "right" } }, T("div", {}, "Poids net"), T("b", { style: { fontSize: 3 * scale, lineHeight: `${3.2 * scale}px` } }, "200 g"))),
  T("div", { style: { borderTop: "1px solid #111", marginTop: 0.8 * scale, paddingTop: 0.5 * scale, fontSize: 1.35 * scale } }, "Pâtisserie exemple, 1 rue exemple, 00000 Ville exemple"));
const scrLabels = () => screen({ side: side("labo", "etiq"), toolbar: labToolbar(), content: labTable(0),
  inspector: [
    X("InspectorHeader", { hue: "amber", icon: "sable", title: "Sablé breton", subtitle: "Épicerie, sachet de 10, 200 g" }),
    isec("Aperçu", "58 × 40 mm", thermal(5)),
    isec("", "", X("Lines", {},
      X("Line", { label: "Ingrédients", detail: "tirés de la recette, par poids", value: "5" }),
      X("Line", { label: "Allergènes", detail: "en gras", value: "3" }),
      X("Line", { label: "Imprimante", detail: "Imprimante d'étiquettes exemple", value: "prête" })),
      X("Actions", {}, B("Modifier"), B("Imprimer…", { variant: "primary" }))),
  ] });

// ---------- composing a label from a recipe ----------
const ING = [["Farine T55", "slate", "farine", "38 %", "farine de blé", ["gluten"]], ["Beurre doux 82 %", "gold", "beurre", "30 %", "beurre", ["lait"]], ["Sucre semoule", "slate", "sucre", "21 %", "sucre", []], ["Oeufs entiers liquides", "amber", "egg", "10 %", "oeufs", ["oeufs"]], ["Sel fin", "slate", "sel", "1 %", "sel", []]];
const scrLabelEdit = () => screen({ side: side("labo", "etiq"),
  toolbar: X("Toolbar", { history: true, title: "Étiquette Sablé breton", subtitle: "Épicerie, tirée de la recette Sablé breton", hue: "amber", icon: "sable" }, B("Imprimer…", { icon: "sticker" }), B("Enregistrer", { variant: "primary" })),
  content: [
    sec("Ce qui est imprimé", "", X("Panel", {},
      X("FieldGrid", { columns: "1fr 1fr 0.6fr" }, field("Nom", tf("Sablé breton")), field("Dénomination", tf("Biscuit pur beurre", { focused: true })), field("Poids net", tf("200 g", { numeric: true, align: "end" }))),
      mt(16, X("FieldGrid", { columns: "auto 0.6fr" },
        field("Date", X("Segmented", { items: ["À consommer jusqu'au", "De préférence avant"], selected: 1, size: "small", label: "Date" })),
        field("Durée", tf("30 jours", { numeric: true, align: "end" })))),
      mt(16, field("Conserver", tf("à l'abri de la chaleur et de l'humidité"))))),
    sec("Ingrédients", "5, par poids décroissant", X("List", {}, ING.map((g) => X("ListRow", { hue: g[1], icon: g[2], badgeSize: 28, title: g[0], subtitle: g[3] + " de la recette" },
      T("div", { style: { width: 150 } }, tf(g[4], { width: "100%" })), T("div", { style: { width: 120, display: "flex", justifyContent: "flex-end" } }, algTags(g[5])))))),
  ],
  inspector: [
    isec("Aperçu", "58 × 40 mm, à l'échelle", thermal(5)),
    isec("Le lot", "", X("Lines", {},
      X("Line", { label: "Numéro", detail: "celui de la fournée", value: "F-0312-02" }),
      X("Line", { label: "Date", detail: "fait le 3 déc., plus 30 jours", value: "2 janv. 2027" }))),
  ] });

// ---------- printing on the label printer ----------
const labPrint = X("Sheet", { x: 406, width: 700, icon: "sticker", hue: "amber", title: "Imprimer des étiquettes", text: "Sablé breton, sachet de 200 g" },
  X("SheetPart", {}, T("div", { style: { display: "grid", gridTemplateColumns: "minmax(0, 1fr) 290px", gap: 24, alignItems: "start" } },
    T("div", { style: { display: "flex", flexDirection: "column", gap: 16 } },
      field("Fournée", X("PopUpButton", { icon: "layers", value: "F-0312-02, aujourd'hui, 40 pièces" })),
      X("FieldGrid", { columns: "1fr 1fr" }, field("Étiquettes", X("Stepper", { value: "4" })), field("Fait le", tf("3 déc. 2026", { numeric: true }))),
      field("Imprimante", T("div", { style: { display: "flex", alignItems: "center", gap: 8 } }, T("div", { style: { flex: 1 } }, X("PopUpButton", { icon: "printer", value: "Imprimante d'étiquettes exemple" })), X("Rate", { tone: "good" }, "prête")))),
    T("div", {}, thermal(5), mt(8, muted("Rouleau de 58 × 40 mm, 312 étiquettes restantes"))))),
  X("Actions", {}, B("Annuler"), B("Imprimer 4 étiquettes", { variant: "primary" })));
const scrLabelPrint = () => screen({ side: side("labo", "etiq"), toolbar: labToolbar(), content: labTable(0), over: labPrint });

// ---------- the label printer ----------
const printerSheet = X("Sheet", { x: 486, width: 540, icon: "printer", hue: "slate", title: "Imprimante d'étiquettes", text: "Une imprimante thermique, sans encre." },
  X("SheetPart", { label: "Trouvées" }, X("List", {},
    X("ListRow", { hue: "slate", icon: "printer", badgeSize: 28, title: "Imprimante d'étiquettes exemple", subtitle: "USB, rouleau de 58 mm", selected: true }, X("Rate", { tone: "good" }, "choisie")),
    X("ListRow", { hue: "slate", icon: "printer", badgeSize: 28, title: "Imprimante exemple BT", subtitle: "Bluetooth, rouleau de 40 mm" }, B("Choisir", { size: "small" })))),
  X("SheetPart", { divided: true, label: "Le rouleau" }, X("FieldGrid", { columns: "1fr 1fr" },
    field("Format", X("PopUpButton", { value: "58 × 40 mm" })),
    field("Étiquettes par rouleau", tf("500", { numeric: true, align: "end" }))),
    mt(16, field("Noirceur", X("Segmented", { items: ["Claire", "Normale", "Foncée"], selected: 1, size: "small", label: "Noirceur" })))),
  X("Actions", {}, B("Imprimer un essai"), T("span", { style: { flex: 1 } }), B("Annuler"), B("Enregistrer", { variant: "primary" })));
const scrPrinter = () => screen({ side: side("labo", "etiq"), toolbar: labToolbar(), content: labTable(0), over: printerSheet });

// ======================= Hygiène du labo =======================
const hygBar = (sel, sub) => bar("Hygiène", sub, X("Segmented", { items: ["Températures", "Nettoyage", "Lots"], selected: sel, label: "Registre" }), X("ToolbarSeparator"), B("Exporter le registre", { icon: "download" }));
// [name, place, source, range, value, time, tone]
const FRIDGES = (alert) => [
  ["Frigo 1", "laboratoire", "sonde, toutes les 15 min", "0 à 4 °C", "3,2 °C", "15:45", "good"],
  ["Frigo 2", "laboratoire", "à la main", "0 à 4 °C", "3,8 °C", "14:00", "good"],
  ["Congélateur", "laboratoire", "sonde, toutes les 15 min", "−18 °C ou moins", "−20,4 °C", "15:45", "good"],
  alert ? ["Vitrine du salon", "salon de thé", "à la main", "0 à 4 °C", "7,8 °C", "15:10", "bad"] : ["Vitrine du salon", "salon de thé", "à la main", "0 à 4 °C", "3,1 °C", "14:05", "good"],
];
const fridgeList = (alert, sel = 0) => X("List", {}, FRIDGES(alert).map((f, i) => X("ListRow", { hue: f[0] === "Congélateur" ? "lavender" : "blue", icon: f[0] === "Congélateur" ? "thermometer-snowflake" : f[0].startsWith("Vitrine") ? "store" : "refrigerator", title: f[0], subtitle: `${f[1][0].toUpperCase() + f[1].slice(1)}, ${f[2]}, ${f[3]}`, selected: i === sel, ...(f[6] === "bad" ? { flagged: true } : {}) },
  muted(f[5]), X("Rate", { tone: f[6] }, f[4]))));
// the readings of the day: a probe fills its column, a hand reading is typed
const rd = (v, tone) => v === "" ? T("span", {}) : v === "in" ? T("div", { style: { display: "inline-block", width: 76 } }, tf("", { placeholder: "°C", align: "end", focused: true })) : T("span", { className: "pa-num" + (tone ? " pa-" + tone : "") }, v);
const readings = (alert) => T("div", { className: "pa-list" }, T("table", { className: "pa-table" },
  T("thead", {}, T("tr", {}, th("Jeudi 3 déc."), th("8:00", true, 92), th("12:00", true, 92), th("16:00", true, 92), th("19:00", true, 92))),
  T("tbody", {},
    T("tr", {}, td(false, T("b", {}, "Frigo 1"), " ", muted("sonde")), td(true, rd("2,8 °C")), td(true, rd("3,4 °C")), td(true, rd("3,2 °C")), td(true, rd(""))),
    T("tr", {}, td(false, T("b", {}, "Frigo 2")), td(true, rd("3,1 °C")), td(true, rd("3,8 °C")), td(true, rd(alert ? "" : "in")), td(true, rd(""))),
    T("tr", {}, td(false, T("b", {}, "Congélateur"), " ", muted("sonde")), td(true, rd("−20,1 °C")), td(true, rd("−20,6 °C")), td(true, rd("−20,4 °C")), td(true, rd(""))),
    T("tr", { className: alert ? "is-flagged" : undefined }, td(false, T("b", {}, "Vitrine du salon")), td(true, rd("2,9 °C")), td(true, rd("3,1 °C")), td(true, alert ? rd("7,8 °C", "bad") : rd("")), td(true, rd(""))))));
const PROBE = [[0, 2.8, "2,8 °C", "lun."], [24, 3.1, "3,1 °C", "mar."], [48, 2.6, "2,6 °C", "mer."], [72, 3.2, "3,2 °C", "jeu."]];
const scrTemps = () => screen({ side: side("labo", "hyg"), toolbar: hygBar(0, "4 appareils de froid, tous dans leur plage"),
  content: [sec("Maintenant", "", fridgeList(false)), sec("Relevés du jour", "1 à faire", readings(false))],
  inspector: [
    X("InspectorHeader", { hue: "blue", icon: "refrigerator", title: "Frigo 1", subtitle: "Laboratoire, sonde, 0 à 4 °C" }),
    isec("La semaine", "de 2,1 à 3,6 °C", X("PriceChart", { width: 304, height: 132, min: 0, max: 4, days: 84, label: "La température du frigo 1 cette semaine", points: PROBE.map(([day, value, text, date]) => ({ day, value, text, date })) })),
    isec("La sonde", "", X("Lines", {},
      X("Line", { label: "Sonde exemple, Bluetooth", detail: "pile à 64 %", value: "reliée" }),
      X("Line", { label: "Relevés", detail: "toutes les 15 min", value: "96 par jour" }),
      X("Line", { label: "Hors plage", detail: "au-delà de 30 min", value: "alerte" }))),
  ] });

// ---------- a reading out of range ----------
const scrTempAlert = () => screen({ side: side("labo", "hyg"), toolbar: hygBar(0, "1 relevé hors plage"),
  content: [
    X("Callout", { title: "Vitrine du salon à 7,8 °C à 15:10" }, T("p", {}, "Au-dessus de 4 °C. Note ce que tu as fait.")),
    sec("Maintenant", "", fridgeList(true, 3)), sec("Relevés du jour", "", readings(true)),
  ],
  inspector: [
    X("InspectorHeader", { hue: "blue", icon: "store", title: "Vitrine du salon", subtitle: "Salon de thé, à la main, 0 à 4 °C" }),
    isec("Hors plage", "15:10", X("Figure", { value: "7,8 °C", unit: "3,8 °C de trop" })),
    isec("Ce que tu as fait", "",
      T("div", { style: { display: "flex", flexDirection: "column", gap: 6 } }, ...[["Porte fermée, réglage vérifié", true], ["Produits mis au frigo 2", true], ["Produits jetés", false]].map(([t, on]) => T("div", { style: { display: "flex", alignItems: "center", gap: 10 } }, box(on), T("span", {}, t)))),
      mt(16, X("FieldGrid", { columns: "1fr 1fr" }, field("Contrôle à", tf("15:40", { numeric: true })), field("Température", tf("3,9 °C", { numeric: true, align: "end", focused: true })))),
      mt(16, field("Note", tf("Porte restée ouverte pendant la livraison"))),
      X("Actions", {}, B("Enregistrer", { variant: "primary" }))),
  ] });

// ---------- the cleaning plan of the week ----------
const DAYS = ["Lun. 30", "Mar. 1", "Mer. 2", "Jeu. 3", "Ven. 4", "Sam. 5"];
// [task, how often, days planned (0 to 5), days done]
const CLEAN = [
  ["Plans de travail et éviers", "chaque jour", [0, 1, 2, 3, 4, 5], [0, 1, 2, 3]],
  ["Sols du laboratoire", "chaque jour", [0, 1, 2, 3, 4, 5], [0, 1, 2]],
  ["Batteur, robot et ustensiles", "chaque jour", [0, 1, 2, 3, 4, 5], [0, 1, 2, 3]],
  ["Vitrine du salon", "chaque jour", [1, 2, 3, 4, 5], [1, 2]],
  ["Frigos, joints et clayettes", "le lundi", [0], [0]],
  ["Four et plaques", "le mercredi", [2], [2]],
  ["Hotte et filtres", "le vendredi", [4], []],
  ["Poubelles et bacs", "le mardi et le vendredi", [1, 4], [1]],
];
const cleanHead = T("thead", {}, T("tr", {}, th("Tâche"), ...DAYS.map((d, i) => T("th", { style: { width: 70, textAlign: "center", ...(i === 3 ? { color: "var(--fg)" } : {}) } }, d))));
const cleanCell = (c, i) => T("td", { style: { textAlign: "center", padding: "8px 0" } }, c[2].includes(i) ? box(c[3].includes(i), i > 3) : null);
const cleanRow = (c, r) => T("tr", { className: r === 1 ? "is-selected" : undefined }, td(false, T("span", { className: "pa-row-text" }, T("b", {}, c[0]), T("small", {}, c[1]))), ...DAYS.map((_, i) => cleanCell(c, i)));
const cleanTable = T("div", { className: "pa-list" }, T("table", { className: "pa-table" }, cleanHead, T("tbody", {}, ...CLEAN.map(cleanRow))), X("ListAddRow", {}, "Ajouter une tâche"));
const scrClean = () => screen({ side: side("labo", "hyg"), toolbar: hygBar(1, "Semaine du 30 nov., 2 tâches à faire aujourd'hui"),
  content: [sec("La semaine", "16 faites sur 28", cleanTable)],
  inspector: [
    X("InspectorHeader", { hue: "blue", icon: "droplets", title: "Sols du laboratoire", subtitle: "Chaque jour, en fin de production" }),
    isec("Comment", "", X("Lines", {},
      X("Line", { label: "Produit", detail: "Détergent désinfectant exemple", value: "2 %" }),
      X("Line", { label: "Temps de contact", value: "5 min" }),
      X("Line", { label: "Rinçage", value: "à l'eau claire" }))),
    isec("Aujourd'hui", "", T("div", { style: { display: "flex", alignItems: "center", gap: 10 } }, box(false), T("span", {}, "Fait")),
      mt(12, field("Note", tf("", { placeholder: "Facultatif" })))),
    isec("Les derniers jours", "", X("Lines", {},
      X("Line", { label: "Mer. 2 déc.", value: "17:40" }), X("Line", { label: "Mar. 1 déc.", value: "18:05" }), X("Line", { label: "Lun. 30 nov.", value: "17:55" }))),
  ] });

// ---------- lot traceability ----------
// a lot of an ingredient, then each batch it went into, directly or through a base
const TRACE = [
  ["F-3011-01", "Lun. 30 nov.", "Pâte sucrée", "lavender", "rouleau", "1 fournée, 1,2 kg", "300 g", "en base"],
  ["F-0112-02", "Mar. 1 déc.", "Chouquettes", "copper", "chou", "1 fournée, 60 pièces", "250 g", "Salon de thé, vendue"],
  ["F-0212-01", "Mer. 2 déc.", "Tartelette citron meringuée", "gold", "tartelette", "par la pâte sucrée F-3011-01", "", "Salon de thé, vendue"],
  ["F-0212-02", "Mer. 2 déc.", "Tartelette citron meringuée", "gold", "tartelette", "par la pâte sucrée F-3011-01", "", "Commande, vendue"],
  ["F-0212-04", "Mer. 2 déc.", "Flan vanille", "gold", "flan", "1 fournée, 8 parts", "40 g", "Salon de thé, vendue"],
  ["F-0312-01", "Jeu. 3 déc.", "Pâte sucrée", "lavender", "rouleau", "1 fournée, 1,2 kg", "300 g", "en base"],
  ["F-0312-02", "Jeu. 3 déc.", "Sablé breton", "amber", "sable", "1 fournée, 40 pièces", "240 g", "Salon de thé et épicerie"],
];
const scrLots = () => screen({ side: side("labo", "hyg"),
  toolbar: bar("Hygiène", "Lot L-2611-04, dans 7 fournées", X("Segmented", { items: ["Températures", "Nettoyage", "Lots"], selected: 2, label: "Registre" }), X("ToolbarSeparator"), X("SearchField", { placeholder: "Lot ou fournée", value: "L-2611-04", width: 180 }), B("Exporter", { icon: "download" })),
  content: [sec("Où il est allé", "7 fournées, 1,13 kg", X("Table", {
    columns: ["Fournée", "Recette", { label: "Utilisé", align: "end" }, "Où elle est"],
    rows: TRACE.map((t, i) => ({ ...(i === 5 ? { selected: true } : {}), cells: [{ offer: t[0], detail: t[1] }, { name: { hue: t[3], icon: t[4], title: t[2], subtitle: t[5] } }, t[6] ? { text: t[6] } : { text: "par la base", tone: "muted", numeric: false }, { text: t[7], tone: t[7].includes("vendue") ? "muted" : undefined, numeric: false }] })) }))],
  inspector: [
    X("InspectorHeader", { hue: "gold", icon: "beurre", title: "Beurre doux 82 %", subtitle: "Lot L-2611-04", tags: ["Laiterie exemple"] }),
    isec("Le lot", "", X("Lines", {},
      X("Line", { label: "Reçu le", detail: "facture EX-2041, 10 plaques de 1 kg", value: "28 nov. 2026" }),
      X("Line", { label: "À consommer jusqu'au", value: "20 déc. 2026" }),
      X("Line", { label: "Utilisé", detail: "5 fournées, 2 autres par la pâte sucrée", value: "1,13 kg" }),
      X("Line", { label: "Reste", detail: "en théorie", value: "8,87 kg", total: true })),
      X("Actions", { align: "start" }, B("Ouvrir la facture EX-2041", { size: "small" }))),
  ] });

// ======================= Plan de production =======================
// [recipe, hue, icon, batch, per day Mon to Sat, for]
const PLAN = [
  ["Pâte sucrée", "lavender", "rouleau", "1,2 kg", [1, 0, 0, 1, 0, 0], "2,4 kg"],
  ["Crème citron", "lavender", "citron", "1,5 kg", [0, 1, 0, 1, 0, 0], "3 kg"],
  ["Meringue italienne", "lavender", "meringue", "600 g", [0, 0, 1, 0, 2, 0], "1,8 kg"],
  ["Crème pâtissière vanille", "lavender", "vanille", "1,8 kg", [0, 1, 0, 0, 1, 0], "3,6 kg"],
  ["Tartelette citron meringuée", "gold", "tartelette", "12 pièces", [0, 0, 2, 0, 3, 0], "60 pièces"],
  ["Flan vanille", "gold", "flan", "8 parts", [0, 0, 1, 0, 2, 0], "24 parts"],
  ["Éclair café", "copper", "eclair", "12 pièces", [0, 0, 1, 0, 0, 1], "24 pièces"],
  ["Chouquettes", "copper", "chou", "60 pièces", [0, 1, 0, 1, 0, 1], "180 pièces"],
  ["Fraisier", "rose", "fraise", "2 entremets", [0, 0, 0, 0, 2, 0], "4 entremets"],
  ["Cookie chocolat noisette", "amber", "cookie", "24 pièces", [0, 0, 0, 0, 2, 0], "48 pièces"],
  ["Financier noisette", "amber", "financier", "30 pièces", [0, 0, 0, 1, 1, 0], "60 pièces"],
  ["Sablé breton", "amber", "sable", "40 pièces", [0, 0, 0, 1, 0, 0], "40 pièces"],
];
const prodBar = (sel, sub, ...extra) => bar("Production", sub, X("Segmented", { items: ["Semaine", "Aujourd'hui", "Courses"], selected: sel, label: "Vue" }), X("ToolbarSeparator"), ...extra);
const cnt = (n, past, today) => n ? T("span", { className: "pa-num", style: { display: "inline-flex", minWidth: 24, height: 22, alignItems: "center", justifyContent: "center", borderRadius: 6, fontWeight: 700, ...(today ? { background: "var(--accent)", color: "var(--on-accent)" } : { background: "var(--surface-sunken)", boxShadow: "0 0 0 1px var(--line)" }), ...(past ? { opacity: 0.5 } : {}) } }, String(n)) : muted("");
const weekTable = T("div", { className: "pa-list" }, T("table", { className: "pa-table" },
  T("thead", {}, T("tr", {}, th("Fournées"), ...DAYS.map((d, i) => T("th", { style: { width: 58, padding: 0, textAlign: "center", ...(i === 3 ? { color: "var(--fg)" } : {}) } }, d)))),
  T("tbody", {}, PLAN.map((p, r) => T("tr", { className: r === 4 ? "is-selected" : undefined },
    T("td", { style: { padding: "6px 16px" } }, nameCell(p[1], p[2], p[0], `${p[3]} par fournée`)),
    ...p[4].map((n, i) => T("td", { style: { textAlign: "center", padding: "6px 0" } }, cnt(n, i < 3, i === 3))))))));
const scrWeek = () => screen({ side: side("labo", "prod"), toolbar: prodBar(0, "Semaine du 30 nov., 29 fournées, 24 h de travail sur 26,5 h", X("PopUpButton", { value: "30 nov. au 5 déc." }), B("Tirer de la demande")),
  content: [weekTable],
  inspector: [
    X("InspectorHeader", { hue: "gold", icon: "tartelette", title: "Tartelette citron meringuée", subtitle: "5 fournées, 60 pièces" }),
    isec("Pour", "60 pièces", X("Lines", {},
      X("Line", { label: "Salon de thé", detail: "mer. au dim., 6 par jour en moyenne", value: "30" }),
      X("Line", { label: "Commandes", detail: "2 commandes, ven. et sam.", value: "10" }),
      X("Line", { label: "Marché", detail: "sam. 5 déc., prévu au mois type", value: "20" }))),
    isec("Ce qu'il faut avant", "", X("Lines", {},
      X("Line", { label: "Pâte sucrée", detail: "lun. et jeu.", value: "1,8 kg" }),
      X("Line", { label: "Crème citron", detail: "mar. et jeu.", value: "3 kg" }),
      X("Line", { label: "Meringue italienne", detail: "le jour même", value: "1,5 kg" }))),
    isec("Le temps", "", X("Figure", { value: "24 h", unit: "sur 26,5 h cette semaine", size: "medium" }),
      mt(12, X("MarginBar", { value: 24, max: 26.5, tone: "signal", label: "24 h de travail sur 26,5 h" }))),
  ] });

// ---------- today, in order ----------
// [recipe, hue, icon, what, for, work, state]
const TODAY = [
  ["Pâte sucrée", "lavender", "rouleau", "1 fournée, 1,2 kg", "les tartelettes de vendredi", "25 min", "done", "F-0312-01"],
  ["Sablé breton", "amber", "sable", "1 fournée, 40 pièces", "le salon de thé et l'épicerie", "35 min", "done", "F-0312-02"],
  ["Crème citron", "lavender", "citron", "1 fournée, 1,5 kg", "les tartelettes de vendredi", "30 min", "now"],
  ["Financier noisette", "amber", "financier", "1 fournée, 30 pièces", "le marché de samedi", "40 min", "todo"],
  ["Chouquettes", "copper", "chou", "1 fournée, 60 pièces", "le salon de thé", "45 min", "todo"],
];
const scrToday = () => screen({ side: side("labo", "prod"), toolbar: prodBar(1, "Jeudi 3 déc., 5 fournées, 2 faites", B("Imprimer", { icon: "printer" })),
  content: [sec("Dans l'ordre", "2 h 55 de travail", X("List", {}, TODAY.map((t, i) => X("ListRow", { number: i + 1, title: t[0], subtitle: `${t[3]}, pour ${t[4]}`, selected: t[6] === "now" },
    muted(t[5]), t[7] ? X("Tag", {}, t[7]) : null, t[6] === "done" ? X("Rate", { tone: "good" }, "faite") : B("Faite", { size: "small", icon: "check", ...(t[6] === "now" ? { variant: "primary" } : {}) }))),
    X("ListAddRow", { icon: "search" }, "Ajouter une fournée")))],
  inspector: [
    X("InspectorHeader", { hue: "lavender", icon: "citron", title: "Crème citron", subtitle: "1 fournée, 1,5 kg, 30 min de travail" }),
    isec("À sortir", "pour 1 fournée", X("Lines", {},
      X("Line", { label: "Citron jaune", detail: "lot L-2711-01", value: "640 g" }),
      X("Line", { label: "Sucre semoule", value: "380 g" }),
      X("Line", { label: "Oeufs entiers liquides", detail: "lot L-2611-07", value: "420 g" }),
      X("Line", { label: "Beurre doux 82 %", detail: "lot L-2611-04", value: "400 g" }))),
    isec("Une fois faite", "", X("Lines", {},
      X("Line", { label: "Stock", detail: "les 4 articles, aux quantités achetées", value: "sortis" }),
      X("Line", { label: "Lot", detail: "celui de la fournée", value: "F-0312-03" }))),
  ] });

// ---------- the shopping list drawn from the plan ----------
// [article, hue, icon, need, in stock, to buy, amount]
const SHOP = [
  ["Laiterie exemple", "minimum de commande 60 €", "32,65 €", [
    ["Crème liquide 35 %", "blue", "creme", "7,8 l", "2 l", "6 briques de 1 l", "24,60 €"],
    ["Lait entier", "blue", "milk", "10,8 l", "4 l", "7 briques de 1 l", "8,05 €"]]],
  ["Grossiste exemple", "livraison le mardi et le vendredi", "43,10 €", [
    ["Sucre semoule", "slate", "sucre", "9,8 kg", "3,2 kg", "1 sac de 10 kg", "13,50 €"],
    ["Oeufs entiers liquides", "amber", "egg", "4,8 kg", "1,1 kg", "2 bidons de 2 kg", "18,40 €"],
    ["Poudre d'amande", "copper", "amande", "1,3 kg", "0,4 kg", "1 sac de 1 kg", "11,20 €"]]],
  ["Primeur exemple", "au marché, le jeudi", "16,00 €", [
    ["Citron jaune", "gold", "citron", "4,2 kg", "0,8 kg", "1 cagette de 5 kg", "16,00 €"]]],
];
const scrShop = () => screen({ side: side("labo", "prod"), toolbar: prodBar(2, "Pour vendredi et samedi, 3 fournisseurs, 91,75 €", B("Copier"), B("Imprimer", { icon: "printer" })),
  content: SHOP.map(([sup, note, total, rows]) => X("Section", {}, X("SectionHeader", { hue: "slate", icon: "truck", title: sup, meta: `${total}, ${note}` }),
    X("Table", { columns: ["Article", { label: "Besoin", align: "end", width: "80px" }, { label: "En stock", align: "end", width: "80px" }, { label: "À acheter", width: "150px" }, { label: "Montant HT", align: "end", width: "100px" }],
      rows: rows.map((r, i) => ({ ...(sup === "Laiterie exemple" && i === 0 ? { selected: true } : {}), cells: [{ name: { hue: r[1], icon: r[2], title: r[0] } }, { text: r[3] }, { text: r[4], tone: "muted" }, { text: r[5], numeric: false }, { text: r[6] }] })) }))),
  inspector: [
    X("InspectorHeader", { hue: "blue", icon: "creme", title: "Crème liquide 35 %", subtitle: "Laiterie exemple, brique de 1 l à 4,10 €" }),
    isec("Le besoin", "7,8 l", X("Lines", {},
      X("Line", { label: "Flan vanille", detail: "2 fournées, ven.", value: "1,60 l" }),
      X("Line", { label: "Fraisier", detail: "2 fournées, ven.", value: "1,20 l" }),
      X("Line", { label: "Crème pâtissière vanille", detail: "1 fournée, ven.", value: "0,50 l" }),
      X("Line", { label: "Et 4 autres fournées", value: "4,50 l" }),
      X("Line", { label: "Moins le stock", detail: "en théorie", value: "− 2,00 l" }),
      X("Line", { label: "À acheter", detail: "arrondi à la brique", value: "6 briques", total: true }))),
    isec("Laiterie exemple", "", X("Callout", { compact: true }, T("p", {}, "Il manque 27,35 € pour le minimum de commande.")),
      X("Actions", { align: "start" }, B("Avancer le beurre de lundi", { size: "small" }))),
  ] });

// ======================= Stock =======================
// [article, hue, icon, counted on 2 Nov., in, out, now, unit]
const STOCK = [
  ["Beurre doux 82 %", "gold", "beurre", "4,0", "+ 40,0", "− 35,1", "8,9", "kg"],
  ["Crème liquide 35 %", "blue", "creme", "3,5", "+ 18,0", "− 19,5", "2,0", "l"],
  ["Farine T55", "slate", "farine", "12,0", "+ 25,0", "− 22,5", "14,5", "kg"],
  ["Sucre semoule", "slate", "sucre", "4,2", "+ 20,0", "− 21,0", "3,2", "kg"],
  ["Oeufs entiers liquides", "amber", "egg", "2,0", "+ 12,0", "− 12,9", "1,1", "kg"],
  ["Poudre d'amande", "copper", "amande", "1,1", "+ 2,0", "− 2,7", "0,4", "kg"],
  ["Chocolat noir 64 %", "copper", "chocolat", "2,6", "+ 5,0", "− 4,5", "3,1", "kg"],
  ["Lait entier", "blue", "milk", "6,0", "+ 24,0", "− 26,0", "4,0", "l"],
  ["Citron jaune", "gold", "citron", "0,5", "+ 10,0", "− 9,7", "0,8", "kg"],
  ["Pistache émondée", "green", "pistache", "0,9", "", "− 0,3", "0,6", "kg"],
  ["Framboise surgelée", "rose", "framboise", "2,5", "", "− 0,6", "1,9", "kg"],
];
const stockToolbar = bar("Stock", "Tiré des factures et des fournées faites, compté le 2 nov.", X("SearchField", { placeholder: "Chercher un article", shortcut: "⌘F", width: 200 }), X("ToolbarSeparator"), B("Réception", { icon: "package-open" }), B("Compter", { variant: "primary", icon: "scale" }));
const stockTable = X("Table", { columns: ["Article", { label: "Compté le 2 nov.", align: "end" }, { label: "Factures", align: "end" }, { label: "Fournées", align: "end" }, { label: "En stock", align: "end" }],
  rows: STOCK.map((s, i) => ({ ...(i === 0 ? { selected: true } : {}), cells: [{ name: { hue: s[1], icon: s[2], title: s[0] } }, { text: `${s[3]} ${s[7]}`, tone: "muted" }, s[4] ? { text: `${s[4]} ${s[7]}` } : { text: "aucune", tone: "muted", numeric: false }, { text: `${s[5]} ${s[7]}` }, { figure: `${s[6]} ${s[7]}` }] })) });
const scrStock = (over) => screen({ side: side("labo", "stock"), toolbar: stockToolbar, content: stockTable, over,
  inspector: [
    X("InspectorHeader", { hue: "gold", icon: "beurre", title: "Beurre doux 82 %", subtitle: "Laiterie exemple, plaque de 1 kg" }),
    isec("En stock", "en théorie", X("Figure", { value: "8,9 kg" }), mt(16, X("Lines", {},
      X("Line", { label: "Compté le 2 nov.", value: "4,0 kg" }),
      X("Line", { label: "Factures", detail: "4 factures de Laiterie exemple", value: "+ 40,0 kg" }),
      X("Line", { label: "Fournées faites", detail: "41 fournées, aux quantités achetées", value: "− 35,1 kg" })))),
    isec("Compter", "", X("FieldGrid", { columns: "1fr 1fr" }, field("Compté aujourd'hui", tf("8,6 kg", { numeric: true, align: "end", focused: true })), field("Écart", tf("− 0,3 kg", { numeric: true, align: "end" }))),
      mt(12, X("Text", { tone: "muted", size: "small" }, "− 2,82 € au prix de l'offre retenue")),
      X("Actions", {}, B("Enregistrer le comptage", { variant: "primary" }))),
    isec("Derniers mouvements", "", X("Lines", {},
      X("Line", { label: "Sablé breton", detail: "jeu. 3 déc., F-0312-02", value: "− 0,24 kg" }),
      X("Line", { label: "Pâte sucrée", detail: "jeu. 3 déc., F-0312-01", value: "− 0,30 kg" }),
      X("Line", { label: "Facture EX-2041", detail: "sam. 28 nov., 10 plaques", value: "+ 10,0 kg" }))),
  ] });

// ======================= Douchette =======================
const SCAN = [
  ["Beurre doux 82 %", "gold", "beurre", "L-2611-04", "20 déc. 2026", "10 plaques"],
  ["Crème liquide 35 %", "blue", "creme", "L-2611-09", "14 déc. 2026", "6 briques"],
];
const scanSheet = X("Sheet", { x: 466, width: 580, icon: "package-open", hue: "slate", title: "Réception", text: "Laiterie exemple, facture EX-2041" },
  X("SheetPart", {}, tf("", { placeholder: "Scanne un carton", focused: true, width: "100%" }),
    mt(12, X("List", {},
      ...SCAN.map((s) => X("ListRow", { hue: s[1], icon: s[2], badgeSize: 28, title: s[0], subtitle: `Lot ${s[3]}, jusqu'au ${s[4]}` }, muted(s[5]), X("Rate", { tone: "good" }, "scanné"))),
      X("ListRow", { hue: "blue", icon: "milk", badgeSize: 28, title: "Lait entier", subtitle: "12 briques" }, X("Rate", {}, "à scanner")),
      X("ListRow", { hue: "blue", icon: "creme", badgeSize: 28, title: "Mascarpone 40 %", subtitle: "4 pots" }, X("Rate", {}, "à scanner"))))),
  X("Actions", {}, B("Annuler"), B("Enregistrer 2 lots", { variant: "primary" })));
const scrScan = () => scrStock(scanSheet);

// ======================= Pertes et invendus =======================
// [day, channel, hue, icon, made, sold, unsold, value, share, planned]
const LOSS = [
  ["Sam. 28 nov.", "Marché", "green", "store", "182", "161", "21", "32,16 €", 11.5, 10],
  ["Ven. 27 nov.", "Salon de thé", "copper", "coffee", "64", "61", "3", "4,10 €", 4.7, 5],
  ["Jeu. 26 nov.", "Salon de thé", "copper", "coffee", "58", "55", "3", "3,60 €", 5.2, 5],
  ["Mer. 25 nov.", "Salon de thé", "copper", "coffee", "52", "50", "2", "2,30 €", 3.8, 5],
  ["Sam. 21 nov.", "Marché", "green", "store", "176", "160", "16", "17,80 €", 9.1, 10],
  ["Ven. 20 nov.", "Salon de thé", "copper", "coffee", "62", "59", "3", "3,90 €", 4.8, 5],
  ["Jeu. 19 nov.", "Salon de thé", "copper", "coffee", "55", "49", "6", "8,20 €", 10.9, 5],
];
const share = (v) => v.toFixed(1).replace(".", ",") + " %";
const scrLoss = () => screen({ side: side("labo", "pertes"),
  toolbar: bar("Pertes et invendus", "Novembre, 7,4 % d'invendus, 142,60 € au coût complet", X("Segmented", { items: ["Par jour", "Par produit"], selected: 0, label: "Vue" }), X("ToolbarSeparator"), X("PopUpButton", { value: "Novembre" })),
  content: X("Table", { columns: ["Jour", { label: "Faites", align: "end" }, { label: "Vendues", align: "end" }, { label: "Invendues", align: "end" }, { label: "Au coût complet", align: "end" }, { label: "Part", align: "end" }],
    rows: LOSS.map((l, i) => ({ ...(i === 0 ? { selected: true } : {}), ...(l[8] > l[9] + 3 ? { flagged: true } : {}), cells: [{ name: { hue: l[2], icon: l[3], title: l[0], subtitle: l[1] } }, { text: l[4], tone: "muted" }, { text: l[5] }, { text: l[6] }, { text: l[7] }, { figure: share(l[8]), tone: l[8] <= l[9] ? "good" : l[8] <= l[9] + 3 ? "warn" : "bad" }] })) }),
  inspector: [
    X("InspectorHeader", { hue: "green", icon: "store", title: "Marché du 28 nov.", subtitle: "182 pièces faites, 10 % prévus" }),
    isec("Invendues", "", X("Figure", { value: "21", unit: "pièces, 11,5 %" })),
    isec("Ce qu'elles sont devenues", "", X("Lines", {},
      X("Line", { label: "Financier noisette", detail: "8, au salon le lendemain", value: "5,68 €" }),
      X("Line", { label: "Cookie chocolat noisette", detail: "6, données", value: "5,76 €" }),
      X("Line", { label: "Tartelette citron meringuée", detail: "4, jetées", value: "14,96 €" }),
      X("Line", { label: "Flan vanille", detail: "3 parts, jetées", value: "5,76 €" }),
      X("Line", { label: "Au coût complet", value: "32,16 €", total: true }))),
    isec("Les faites", "", X("Lines", {}, X("Line", { label: "D'après le plan de production", detail: "fournées cochées faites", value: "182" }),
      X("Line", { label: "Invendues", detail: "comptées à la fin du marché", value: "21" }))),
  ] });

// ---------- nutrition values: an article's per 100 g, a recipe's drawn from its components ----------
// [name, hue, icon, kcal per 100 g, or null when not typed]
const NUT = [["Beurre doux 82 %", "gold", "beurre", "745"], ["Crème liquide 35 %", "blue", "creme", "337"], ["Farine T55", "slate", "farine", "349"],
  ["Sucre semoule", "slate", "sucre", "400"], ["Oeufs entiers liquides", "amber", "egg", "140"], ["Poudre d'amande", "copper", "amande", "612"],
  ["Pistache émondée", "green", "pistache", "598"], ["Chocolat noir 64 %", "copper", "chocolat", "565"], ["Lait entier", "blue", "milk", "65"], ["Citron vert", "green", "citron", null]];
const nutTable = X("Table", { columns: ["Article", { label: "Pour 100 g", align: "end" }], rows: NUT.map((a) => ({
  ...(a[0] === "Chocolat noir 64 %" ? { selected: true } : {}), ...(a[3] === null ? { flagged: true } : {}),
  cells: [{ name: { hue: a[1], icon: a[2], title: a[0], subtitle: "Ingrédient" } }, a[3] === null ? { rate: "Pas saisies", tone: "warn" } : { text: a[3] + " kcal", numeric: true }],
})) });
const per100 = (rows) => X("Lines", {}, rows.map(([l, d, v]) => X("Line", { label: l, ...(d ? { detail: d } : {}), value: v })));
const scrNutArticle = () => screen({ side: side("ach", "art"),
  toolbar: bar("Articles", "15 articles, 1 sans valeurs saisies", X("PopUpButton", { value: "Ingrédients" }), X("SearchField", { placeholder: "Chercher un article", shortcut: "⌘F" }), B("Nouvel article", { variant: "primary", icon: "plus" })),
  content: nutTable,
  inspector: [
    X("InspectorHeader", { hue: "copper", icon: "chocolat", title: "Chocolat noir 64 %", tags: ["Ingrédient", "En grammes", "3 recettes"] }),
    isec("Valeurs pour 100 g", "", X("Figure", { value: "565", unit: "kcal" }), mt(12, per100([["Matières grasses", "dont saturées 25 g", "41 g"], ["Glucides", "dont sucres 34 g", "38 g"], ["Protéines", "", "8,1 g"], ["Sel", "", "0,02 g"]]))),
    isec("D'après", "", X("Lines", {}, X("Line", { label: "Étiquette du fournisseur", detail: "Chocolatier exemple, sac de 5 kg", value: "2 déc. 2026" })),
      X("Actions", {}, B("Lire l'étiquette…", { icon: "camera" }), B("Modifier"))),
  ] });

const nutToolbar = X("Toolbar", { history: true, title: "Tartelette citron meringuée", subtitle: "Tartes et flans, 12 pièces de 85 g par fournée", hue: "gold", icon: "tartelette" },
  X("Segmented", { items: ["Fiche technique", "Édition", "Allergènes", "Valeurs"], selected: 3, label: "Vue" }), X("ToolbarSeparator"), B("Imprimer", { icon: "printer" }), X("IconButton", { icon: "ellipsis", label: "Plus", variant: "default" }));
// what each component brings to one batch: [name, kind, hue, icon, kcal, or null]
const NUTC = [["Pâte sucrée", "Base, 360 g", "lavender", "rouleau", "1 710 kcal"], ["Crème citron", "Base, 420 g", "lavender", "citron", "1 290 kcal"],
  ["Meringue italienne", "Base, 240 g", "lavender", "meringue", "820 kcal"], ["Beurre doux, pour les moules", "Ingrédient, 10 g", "gold", "beurre", "75 kcal"], ["Citron vert, zestes", "Ingrédient, 2 pièces", "green", "citron", null]];
const scrNutRecipe = () => screen({ side: side("rec", "tar"), toolbar: nutToolbar,
  content: [
    sec("Pour 100 g", "tirées des composants, cuisson comprise", per100([["Énergie", "", "380 kcal"], ["Matières grasses", "dont saturées 11 g", "19 g"], ["Glucides", "dont sucres 31 g", "46 g"], ["Protéines", "", "5,2 g"], ["Sel", "", "0,15 g"]])),
    sec("Par composant", "5, dont 1 à compléter", X("List", {}, NUTC.map((c) => X("ListRow", { hue: c[2], icon: c[3], badgeSize: 28, title: c[0], subtitle: c[1], ...(c[4] === null ? { subtitleTone: "warn", flagged: true } : {}) },
      c[4] === null ? B("Saisir", { size: "small" }) : X("Rate", {}, c[4]))))),
  ],
  inspector: [
    isec("Une pièce", "85 g", X("Figure", { value: "323", unit: "kcal" }), mt(12, per100([["Matières grasses", "", "16 g"], ["Sucres", "", "26 g"], ["Sel", "", "0,13 g"]]))),
    isec("Incomplet", "", X("Lines", {}, X("Line", { swatch: "warn", label: "Citron vert", detail: "valeurs pas saisies, comptées à zéro" }, B("Saisir", { size: "small" })))),
    isec("Sur papier", "", T("div", { style: { display: "flex", flexDirection: "column", gap: 8, alignItems: "flex-start" } }, B("Imprimer des étiquettes…", { icon: "sticker" }))),
  ] });

export const IDEAS_LABO = [
  ["Labo-allergenes-article", "Allergènes", "Les allergènes d'un article, idée", scrArticle, "Labo et conformité"],
  ["Labo-allergenes-recette", "Allergènes", "Les allergènes d'une recette, tirés de ses composants, idée", scrRecipe, "Labo et conformité"],
  ["Labo-allergenes-imprimer", "Allergènes", "Imprimer l'affiche ou les étiquettes, idée", scrAlgPrint, "Labo et conformité"],
  ["Labo-nutrition-article", "Valeurs nutritionnelles", "Les valeurs d'un article pour 100 g, idée", scrNutArticle, "Labo et conformité"],
  ["Labo-nutrition-recette", "Valeurs nutritionnelles", "Les valeurs d'une recette, tirées de ses composants, idée", scrNutRecipe, "Labo et conformité"],
  ["Labo-etiquettes", "Étiquettes", "Les étiquettes des produits, idée", scrLabels, "Labo et conformité"],
  ["Labo-etiquette-composer", "Étiquettes", "Une étiquette tirée d'une recette, idée", scrLabelEdit, "Labo et conformité"],
  ["Labo-etiquettes-imprimer", "Étiquettes", "Imprimer sur l'imprimante d'étiquettes, idée", scrLabelPrint, "Labo et conformité"],
  ["Labo-etiquettes-imprimante", "Étiquettes", "L'imprimante d'étiquettes, idée", scrPrinter, "Labo et conformité"],
  ["Labo-hygiene-temperatures", "Hygiène du labo", "Les températures du froid, idée", scrTemps, "Labo et conformité"],
  ["Labo-hygiene-hors-plage", "Hygiène du labo", "Un relevé hors plage, idée", scrTempAlert, "Labo et conformité"],
  ["Labo-hygiene-nettoyage", "Hygiène du labo", "Le plan de nettoyage de la semaine, idée", scrClean, "Labo et conformité"],
  ["Labo-hygiene-lots", "Hygiène du labo", "La traçabilité d'un lot, idée", scrLots, "Labo et conformité"],
  ["Labo-production-semaine", "Plan de production", "Le plan de la semaine, idée", scrWeek, "Labo et conformité"],
  ["Labo-production-jour", "Plan de production", "Les fournées du jour, dans l'ordre, idée", scrToday, "Labo et conformité"],
  ["Labo-production-courses", "Plan de production", "La liste de courses tirée du plan, idée", scrShop, "Labo et conformité"],
  ["Labo-stock", "Stock", "Le stock tiré des factures et des fournées, idée", scrStock, "Labo et conformité"],
  ["Labo-pertes", "Pertes et invendus", "Les invendus par jour et par marché, idée", scrLoss, "Labo et conformité"],
  ["Labo-douchette", "Douchette", "Scanner les lots à la réception, idée", scrScan, "Labo et conformité"],
];
export { posterMini, paperBox, INK, FROM, compAlg, A, ALG, algTags };
