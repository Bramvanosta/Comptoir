// The screens of Prune A as trees of the design system's components. One tree gives the
// canvas's artboards (x-import markup) and the local review page (React). Example data only.

export const X = (name, props = {}, ...children) => ({ k: "x", name, props, children: children.flat().filter((c) => c !== null && c !== false && c !== undefined) });
export const T = (tag, props = {}, ...children) => ({ k: "t", tag, props, children: children.flat().filter((c) => c !== null && c !== false && c !== undefined) });

// ---------- example data ----------
const CAT = { tar: ["Tartes et flans", "gold", "tarte"], bis: ["Biscuits", "amber", "cookie"], cho: ["Choux", "copper", "chou"], ent: ["Entremets", "rose", "entremets"], bas: ["Bases", "lavender", "layers"] };
// each recipe and article has its own icon from the catalogue (pastry.mjs)
const RICON = { "Tartelette citron meringuée": "tartelette", "Flan vanille": "flan", "Cookie chocolat noisette": "cookie", "Financier noisette": "financier", "Tarte fine aux pommes": "tarte", "Tarte au chocolat": "chocolat", "Sablé breton": "sable", "Madeleine au miel": "madeleine", "Paris-brest individuel": "paris-brest", "Éclair café": "eclair", "Chouquettes": "chou", "Fraisier": "fraise", "Entremets framboise pistache": "entremets", "Pâte sucrée": "rouleau", "Crème citron": "citron", "Meringue italienne": "meringue", "Crème pâtissière vanille": "vanille" };
const AICON = { "Citron vert": ["citron", "green"], "Beurre doux 82 %": ["beurre", "gold"], "Crème liquide 35 %": ["creme", "blue"], "Farine T55": ["farine", "slate"], "Sucre semoule": ["sucre", "slate"], "Oeufs entiers liquides": ["egg", "amber"], "Citron jaune": ["citron", "gold"], "Framboise surgelée": ["framboise", "rose"], "Poudre d'amande": ["amande", "copper"], "Pistache émondée": ["pistache", "green"], "Chocolat noir 64 %": ["chocolat", "copper"], "Lait entier": ["milk", "blue"], "Boîte à tartelette": ["boite", "blue"], "Gobelet à emporter": ["gobelet", "blue"], "Thé vert en vrac": ["the", "green"], "Purée de framboise": ["framboise", "rose"] };
const WATCH = ["À regarder", "signal", "triangle-alert"];
const REC = [
  ["Tartelette citron meringuée", "tar", "12 pièces", "3,74 €", "pièce", 40.3], ["Flan vanille", "tar", "8 parts", "1,92 €", "part", 52.1],
  ["Cookie chocolat noisette", "bis", "24 pièces", "0,96 €", "pièce", 61.0], ["Financier noisette", "bis", "30 pièces", "0,71 €", "pièce", 58.4],
  ["Tarte fine aux pommes", "tar", "8 parts", "1,64 €", "part", 55.6], ["Tarte au chocolat", "tar", "8 parts", "2,31 €", "part", 47.2],
  ["Sablé breton", "bis", "40 pièces", "0,38 €", "pièce", 64.8], ["Madeleine au miel", "bis", "36 pièces", "0,42 €", "pièce", 59.9],
  ["Paris-brest individuel", "cho", "10 pièces", "2,88 €", "pièce", 31.2], ["Éclair café", "cho", "12 pièces", "1,96 €", "pièce", 44.1],
  ["Chouquettes", "cho", "60 pièces", "0,12 €", "pièce", 66.3], ["Fraisier", "ent", "2 entremets", "14,70 €", "entremets", 41.8],
  ["Entremets framboise pistache", "ent", "2 entremets", "21,40 €", "entremets", "inc"],
  ["Pâte sucrée", "bas", "1,2 kg", "4,61 €", "kg", 3], ["Crème citron", "bas", "1,5 kg", "10,25 €", "kg", 1],
  ["Meringue italienne", "bas", "600 g", "4,00 €", "kg", 2], ["Crème pâtissière vanille", "bas", "1,8 kg", "4,10 €", "kg", 2],
];
const pct = (m) => m.toFixed(1).replace(".", ",") + " %";
// Q-1009: green at the target or above, red under it; amber is only for an incomplete cost.
const tone = (m, t) => (m >= t ? "good" : "bad");

// ---------- the frame ----------
const NAV = (pill = true) => [
  { id: "rec", label: "Recettes", icon: "book-open", items: [
    { id: "watch", label: "À regarder", count: 2, hue: "signal" },
    ...Object.entries(CAT).map(([k, c]) => ({ id: k, label: c[0], count: REC.filter((r) => r[1] === k).length, hue: c[1] })),
  ].map((it) => (pill ? it : { id: it.id, label: it.label, hue: it.hue })).filter((it) => pill || it.id !== "watch") },
  { id: "ach", label: "Achats", icon: "shopping-basket", items: [{ id: "art", label: "Articles", count: 15 }, { id: "sup", label: "Fournisseurs", count: 6 }] },
  { id: "ren", label: "Rentabilité", icon: "trending-up", items: [{ id: "chan", label: "Canaux", count: 4 }, { id: "venue", label: "Établissement" }, { id: "app", label: "Appareils", count: 4 }] },
  { id: "act", label: "Activité", icon: "history", ...(pill ? { pill: 1 } : {}) },
];
const sidebar = (current, currentItem, pill = true) => X("Sidebar", { venue: "Pâtisserie exemple", current, ...(currentItem ? { currentItem } : {}), nav: NAV(pill), status: "Assistant exemple connecté", statusDetail: "par le serveur MCP local" });
const screen = ({ nav, item, pill, toolbar, content, inspector, over, win, side }) =>
  X("Window", win || {}, side || sidebar(nav, item, pill), X("Main", {}, toolbar, inspector ? X("Split", {}, X("Content", {}, content), X("Inspector", {}, inspector)) : X("Content", {}, content)), over);

const B = (label, props = {}) => X("Button", props, label);
const sec = (title, meta, body, actions) => X("Section", {}, X("SectionHeader", { title, ...(meta ? { meta } : {}) }, actions), body);
const isec = (title, meta, ...body) => X("InspectorSection", { ...(title ? { title } : {}), ...(meta ? { meta } : {}) }, ...body);
const label = (t) => T("span", { className: "pa-label" }, t);
const field = (lab, control, hint) => X("Field", { label: lab, ...(hint ? { hint } : {}) }, control);
const tf = (value, props = {}) => X("TextField", value ? { value, ...props } : props);

// ---------- recipes ----------
const recipeToolbar = X("Toolbar", { title: "Recettes", subtitle: "17 recettes, 2 à regarder" },
  X("PopUpButton", { label: "Marge sur", value: "Salon de thé" }), X("SearchField", { placeholder: "Chercher une recette", shortcut: "⌘F" }), B("Nouvelle recette", { variant: "primary", icon: "plus" }));
const card = (r) => {
  const c = CAT[r[1]], base = { hue: c[1], icon: RICON[r[0]], name: r[0], batch: r[2], cost: r[3], unit: r[4] };
  if (r[5] === "inc") return X("RecipeCard", { ...base, rate: "incomplet", tone: "warn", foot: "Au moins : la purée de framboise n'a pas de prix", footTone: "warn" });
  if (r[1] === "bas") return X("RecipeCard", { ...base, foot: `Sert dans ${r[5]} recette${r[5] > 1 ? "s" : ""}` });
  return X("RecipeCard", { ...base, rate: pct(r[5]), tone: tone(r[5], 40), margin: r[5], target: 40 });
};
const group = (name, hue, icon, rows) => X("Section", {}, X("SectionHeader", { hue, icon, title: name, meta: `${rows.length} recette${rows.length > 1 ? "s" : ""}` }), X("CardGrid", {}, rows.map(card)));
const recipeGroups = [
  group(WATCH[0], WATCH[1], WATCH[2], REC.filter((r) => r[0] === "Paris-brest individuel" || r[5] === "inc")),
  ...Object.entries(CAT).map(([k, c]) => group(c[0], c[1], c[2], REC.filter((r) => r[1] === k))),
];
const scrRec = (over) => screen({ nav: "rec", toolbar: recipeToolbar, content: recipeGroups, over });

const recipeActions = (mode) => [
  X("Segmented", { items: ["Fiche technique", "Édition"], selected: mode, label: "Vue" }), X("ToolbarSeparator"),
  mode ? B("Main d'oeuvre", { pressed: true, icon: "hand" }) : B("Imprimer", { icon: "printer" }),
  X("IconButton", { icon: "ellipsis", label: "Plus", variant: "default" }),
];
const tartToolbar = (mode, sub) => X("Toolbar", { history: true, title: "Tartelette citron meringuée", subtitle: sub, hue: "gold", icon: "tartelette" }, recipeActions(mode));
const COMP = [["Crème citron", "Recette, base", "lavender", "citron", "600 g", "6,15 €"], ["Pâte sucrée", "Recette, base", "lavender", "rouleau", "360 g", "1,66 €"], ["Meringue italienne", "Recette, base", "lavender", "meringue", "300 g", "1,20 €"], ["Beurre doux, pour les moules", "Ingrédient", "gold", "beurre", "20 g", "0,19 €"], ["Citron vert, zestes", "Ingrédient, 60 % de perte", "green", "citron", "1 pièce", "0,40 €"]];
const compRow = (c, warn) => X("ListRow", { hue: c[2], icon: c[3], title: c[0], subtitle: c[1], value: c[5], ...(warn ? { subtitleTone: "warn", valueTone: "warn" } : {}) },
  X("Stepper", { value: c[4] }), X("IconButton", { icon: "trash-2", label: "Retirer " + c[0] }));
const compList = (rows, warnFirst) => X("List", {}, rows.map((c, i) => compRow(c, warnFirst && i === 0)), X("ListAddRow", { icon: "search", shortcut: "⇧⌘A" }, "Ajouter un article ou une recette"));
const STEPS = [
  ["Abaisser la pâte sucrée à 2,5 mm entre deux feuilles et la laisser reposer 10 minutes au froid. Détailler douze disques de 10 cm, foncer les cercles de 8 cm, araser et piquer le fond.", [{ icon: "hand", label: "Travail 15 min" }, { label: "Main d'oeuvre 5,00 €" }]],
  ["Cuire à blanc à 160 °C, four ventilé, sur plaque perforée, jusqu'à une couleur blonde uniforme. Décercler et laisser refroidir sur grille.", [{ icon: "flame", label: "Four ventilé 25 min" }, { label: "Énergie 0,38 €" }]],
  ["Détendre la crème citron au fouet. Garnir chaque fond à ras bord à la poche, puis lisser à la spatule coudée.", [{ icon: "hand", label: "Travail 10 min" }, { label: "Main d'oeuvre 3,33 €" }]],
  ["Laisser prendre au froid, à 4 °C, sans couvrir, pour que la surface croûte légèrement.", [{ icon: "snowflake", label: "Repos 2 h" }]],
  ["Pocher la meringue italienne en flammes serrées à la douille Saint-Honoré, en partant du bord. Colorer au chalumeau.", [{ icon: "hand", label: "Travail 15 min" }, { label: "Main d'oeuvre 5,00 €" }]],
  ["Au moment de servir, zester le citron vert à la râpe fine au-dessus de chaque tartelette.", []],
];
const stepEditor = X("FieldGrid", { columns: "1fr 1.6fr 1fr" },
  field("Travail", tf("", { placeholder: "min", align: "end" })),
  field("Appareil et durée", T("div", { style: { display: "flex", gap: 6 } }, X("PopUpButton", { icon: "flame", value: "Four ventilé" }), tf("25 min", { align: "end", numeric: true, width: 76 }))),
  field("Repos", tf("", { placeholder: "min", align: "end" })));
const stepList = (steps, open) => X("List", {}, steps.map((s, i) => i === open
  ? X("StepRow", { number: i + 1, text: s[0], selected: true }, stepEditor, X("Text", { tone: "muted", size: "small" }, "Énergie 0,38 € : 6 kW × 25 min × 60 % × 0,25 € le kWh"))
  : X("StepRow", { number: i + 1, text: s[0], tags: s[1] })), X("ListAddRow", { shortcut: "⇧⌘E" }, "Ajouter une étape"));
const CHAN = [
  ["copper", "coffee", "Salon de thé", "Objectif 40 %", "6,90 €", "10 %", "6,27 €", "aucun", "aucun", "3,74 €", "2,53 €", 40.3, 40, "À l'objectif de 40 % dès 6,87 € TTC."],
  ["blue", "shopping-bag", "Commande", "Objectif 35 %", "5,50 €", "5,5 %", "5,21 €", "0,28 €", "aucun", "4,02 €", "1,19 €", 22.8, 35, "Il faudrait 6,54 € TTC pour atteindre 35 %."],
  ["green", "store", "Marché", "Objectif 35 %", "5,00 €", "5,5 %", "4,74 €", "0,28 €", "0,15 €", "4,17 €", "0,57 €", 11.9, 35, "Il faudrait 6,78 € TTC pour atteindre 35 %."],
];
const channels = sec("Par canal", "prix saisis TTC, marge et taux de marque hors taxes", X("ChannelGrid", {},
  CHAN.map((c) => X("ChannelCard", { hue: c[0], icon: c[1], name: c[2], target: c[3], price: c[4], lines: [["TVA", c[5]], ["Prix hors taxes", c[6]], ["Coût de la recette", "3,74 €"], ["Emballage", c[7]], ["Forfait du canal", c[8]]], total: c[9], margin: c[10], rate: pct(c[11]), rateValue: c[11], targetValue: c[12], tone: c[11] >= c[12] ? "good" : "bad", note: c[13] })),
  X("ChannelCard", { hue: "lavender", icon: "calendar", name: "Événement", target: "Objectif 40 %", empty: "Pas vendue sur ce canal.", action: "Lui donner un prix" })));
const costPanel = [
  isec("Coût de revient complet", "",
    X("Figure", { value: "3,74 €", unit: "par pièce" }),
    T("p", { className: "pa-isec-text" }, "44,93 € la fournée de 12 pièces, avant les coûts de chaque canal."),
    T("div", { style: { margin: "16px 0 12px" } }, X("CostStack", { parts: [{ share: 21.4, colour: "seg-1" }, { share: 53.5, colour: "seg-2" }, { share: 1.2, colour: "seg-3" }, { share: 24, colour: "seg-4" }] })),
    X("Lines", {},
      X("Line", { swatch: "seg-1", label: "Matière", detail: "9,60 € la fournée, au prix des offres retenues", value: "0,80 €" }),
      X("Line", { swatch: "seg-2", label: "Main d'oeuvre", detail: "1 h 12 de travail à 20,00 € de l'heure", value: "2,00 €" }),
      X("Line", { swatch: "seg-3", label: "Énergie", detail: "four ventilé, plaque à induction et batteur", value: "0,04 €" }),
      X("Line", { swatch: "seg-4", label: "Part de l'atelier", detail: "1 h 12 à 9,00 € de l'heure, le coût de l'atelier", value: "0,90 €" }),
      X("Line", { label: "Par pièce", value: "3,74 €", total: true }))),
  isec("Les temps", "", X("Lines", {},
    X("Line", { label: "Travail", detail: "13,33 € la fournée", value: "40 min" }),
    X("Line", { label: "Four ventilé", detail: "0,38 € d'énergie", value: "25 min" }),
    X("Line", { label: "Repos", detail: "non compté", value: "2 h" }))),
];
const scrPage = (over) => screen({ nav: "rec", item: "tar", toolbar: tartToolbar(1, "Tartes et flans, 12 pièces par fournée, vendue sur 3 canaux"),
  content: [sec("Composants", "5", compList(COMP)), channels, sec("Étapes", "6, avec 40 min de travail, 25 min de four et 2 h de repos", stepList(STEPS, 1))],
  inspector: costPanel, over });

const scrSheet = () => {
  const qrow = (c, base) => X("ListRow", { hue: c[2], icon: c[3], title: c[0].replace(", pour les moules", ""), subtitle: base ? "Voir sa fiche" : c[1], value: c[4], figure: true });
  const left = T("div", { style: { display: "flex", flexDirection: "column", gap: 32 } },
    sec("Bases à préparer", "3 recettes", X("List", {}, COMP.slice(0, 3).map((c) => qrow(c, true)))),
    sec("À peser", "2 ingrédients", X("List", {}, COMP.slice(3).map((c) => qrow(c)))));
  const right = sec("Déroulé", "40 min de travail, 25 min de four, 2 h de repos", X("List", {}, STEPS.map((s, i) => X("StepRow", { number: i + 1, text: s[0], reading: true, tags: s[1].slice(0, 1) }))));
  return screen({ nav: "rec", item: "tar", toolbar: tartToolbar(0, "Tartes et flans, 12 pièces par fournée"),
    content: T("div", { style: { display: "grid", gridTemplateColumns: "328px minmax(0, 1fr)", gap: 24, alignItems: "start" } }, left, right) });
};

const scrInc = () => {
  const rows = [["Purée de framboise", "Ingrédient, aucune offre", "rose", "framboise", "400 g", "manque"], ["Crème liquide 35 %", "Ingrédient", "blue", "creme", "500 g", "2,05 €"], ["Pistache émondée", "Ingrédient", "green", "pistache", "120 g", "3,90 €"], ["Sucre semoule", "Ingrédient", "slate", "sucre", "150 g", "0,20 €"], ["Pâte sucrée", "Recette, base", "lavender", "rouleau", "360 g", "1,66 €"]];
  const steps = [["Mixer la purée de framboise avec le sucre, chauffer à 40 °C et incorporer la gélatine.", [{ icon: "hand", label: "Travail 15 min" }]], ["Monter la crème liquide mousseuse et l'incorporer en trois fois.", [{ icon: "hand", label: "Travail 15 min" }]], ["Cuire le fond de pâte sucrée garni de pistache au four à sole, 35 min à 170 °C.", [{ icon: "triangle-alert", label: "Four à sole 35 min, non relié", tone: "warn" }]]];
  return screen({ nav: "rec", item: "ent",
    toolbar: X("Toolbar", { history: true, title: "Entremets framboise pistache", subtitle: "Entremets, 2 entremets par fournée, coût incomplet", hue: "rose", icon: "entremets" }, recipeActions(1)),
    content: [sec("Composants", "5, dont 1 sans prix", compList(rows, true)), sec("Étapes", "3", stepList(steps, -1)),
      sec("Par canal", "", X("Callout", { tone: "info" }, T("p", {}, "Les prix et les marges sur les canaux s'affichent dès que le coût est complet. Rien n'est perdu : les prix déjà saisis restent.")))],
    inspector: [
      isec("Coût de revient", "incomplet",
        X("Callout", { title: "Au moins 21,40 € par entremets" }, T("p", {}, "Deux choses manquent pour un coût complet. Les marges par canal attendent qu'elles soient réglées.")),
        T("div", { style: { marginTop: 16 } }, X("Lines", {},
          X("Line", { swatch: "warn", label: "Purée de framboise", detail: "aucune offre, donc aucun prix" }, B("Donner un prix", { size: "small" })),
          X("Line", { swatch: "warn", label: "« Four à sole », étape 3", detail: "relié à aucun appareil" }, B("Relier", { size: "small" }))))),
      isec("Ce qui est déjà compté", "", X("Lines", {},
        X("Line", { label: "Matière connue", detail: "sans la purée de framboise", value: "14,10 €" }),
        X("Line", { label: "Main d'oeuvre", detail: "30 min à 20,00 € de l'heure, par entremets", value: "4,80 €" }),
        X("Line", { label: "Énergie", detail: "le four à sole manque", value: "0,00 €" }),
        X("Line", { label: "Part de l'atelier", detail: "30 min à 9,00 € de l'heure", value: "2,50 €" }),
        X("Line", { label: "Au moins, par entremets", value: "21,40 €", total: true }))),
    ] });
};

const scrEmpty = () => screen({ nav: "rec", pill: false,
  toolbar: X("Toolbar", { title: "Recettes", subtitle: "Aucune recette" }, B("Nouvelle recette", { variant: "primary", icon: "plus" })),
  content: X("EmptyState", { marks: Object.values(CAT).map((c) => ({ hue: c[1], icon: c[2] })), title: "Pas encore de recette", text: "Une recette prend son coût dans les prix des articles que tu achètes. Le plus simple est de commencer par eux, ou de reprendre les données d'un autre poste." },
    X("Actions", {}, B("Nouvelle recette", { variant: "primary", icon: "plus" }), B("Importer des données…", { icon: "download" })),
    X("List", {}, [["Les articles et leurs prix", "Achats, Articles"], ["L'établissement", "taux horaire, heures de production, charges fixes"], ["Les appareils", "four, plaques, batteur, et le prix du kWh"], ["Les canaux", "salon de thé, commandes, marchés"]]
      .map((s, i) => X("ListRow", { number: i + 1, title: s[0], subtitle: s[1] }, B("Commencer", { size: "small" }))))) });

// ---------- purchasing ----------
const ART = [["Citron vert", null], ["Beurre doux 82 %", "Laiterie exemple", "plaque de 1 kg", "9,40 €", "kg", "12 nov."], ["Crème liquide 35 %", "Laiterie exemple", "brique de 1 l", "4,10 €", "l", "12 nov."], ["Farine T55", "Minoterie exemple", "sac de 25 kg", "0,92 €", "kg", "3 nov."], ["Sucre semoule", "Grossiste exemple", "sac de 10 kg", "1,35 €", "kg", "3 nov."], ["Oeufs entiers liquides", "Grossiste exemple", "bidon de 2 kg", "4,60 €", "kg", "20 oct."], ["Citron jaune", "Primeur exemple", "cagette de 5 kg", "3,20 €", "kg", "17 nov."], ["Framboise surgelée", "Primeur exemple", "carton de 2,5 kg", "8,40 €", "kg", "17 nov."], ["Poudre d'amande", "Grossiste exemple", "sac de 1 kg", "11,20 €", "kg", "20 oct."], ["Pistache émondée", "Grossiste exemple", "sachet de 1 kg", "32,50 €", "kg", "2 oct."], ["Chocolat noir 64 %", "Chocolatier exemple", "sac de 5 kg", "14,80 €", "kg", "2 oct."], ["Lait entier", "Laiterie exemple", "brique de 1 l", "1,15 €", "l", "12 nov."], ["Boîte à tartelette", "Emballages exemple", "lot de 100", "0,28 €", "pièce", "8 sept.", "emb"], ["Gobelet à emporter", "Emballages exemple", "lot de 50", "0,12 €", "pièce", "8 sept.", "emb"], ["Thé vert en vrac", "Grossiste exemple", "sachet de 1 kg", "38,00 €", "kg", "8 sept.", "rev"]];
const TYP = { ing: ["Ingrédient", "green", "leaf"], emb: ["Emballage", "blue", "package"], rev: ["Revendu tel quel", "copper", "coffee"] };
const artTable = X("Table", { columns: ["Article", "Offre retenue", { label: "Prix", align: "end" }], rows: ART.map((a, i) => {
  const t = TYP[a[6] || "ing"];
  return { ...(i === 1 ? { selected: true } : {}), cells: [{ name: { hue: (AICON[a[0]] || [0, t[1]])[1], icon: (AICON[a[0]] || [t[2]])[0], title: a[0], subtitle: t[0] + (i === 1 ? ", 2 offres" : "") } }, a[1] ? { offer: a[1], detail: a[2] } : { rate: "Aucune offre", tone: "warn" }, a[3] ? { price: a[3], unit: a[4], since: "depuis le " + a[5] } : ""] };
}) });
const artInspector = [
  X("InspectorHeader", { hue: "gold", icon: "beurre", title: "Beurre doux 82 %", tags: ["Ingrédient", "En grammes", "6 recettes"] }),
  isec("Prix de l'offre retenue", "",
    X("Figure", { value: "9,40 €", unit: "/ kg" }),
    T("p", { className: "pa-isec-text", style: { marginBottom: 16 } }, "Laiterie exemple, la plaque de 1 kg, depuis le 12 nov. 2026"),
    X("PriceChart", { width: 304, height: 132, min: 8.85, max: 9.5, days: 87, label: "Le prix du beurre depuis septembre", points: [{ day: 0, value: 8.95, text: "8,95 €", date: "4 sept." }, { day: 28, value: 9.1, text: "9,10 €", date: "2 oct." }, { day: 69, value: 9.4, text: "9,40 €", date: "12 nov." }] }),
    T("div", { style: { marginTop: 16 } }, X("FieldGrid", { columns: "1fr 1fr" }, field("À partir du", tf("30 nov. 2026", { numeric: true })), field("Nouveau prix HT", tf("", { placeholder: "0,00 €", align: "end" })))),
    X("Actions", {}, B("Enregistrer", { variant: "primary" }))),
  isec("Offres", "2",
    X("List", {}, X("ListRow", { hue: "slate", icon: "truck", title: "Laiterie exemple", subtitle: "Plaque de 1 kg à 9,40 €", selected: true }, X("Rate", { tone: "good" }, "Retenue")),
      X("ListRow", { hue: "slate", icon: "truck", title: "Grossiste exemple", subtitle: "Carton de 10 kg, 5,3 % de moins" }, B("Retenir", { size: "small" }))),
    X("Actions", { align: "start" }, B("Ajouter une offre", { size: "small", icon: "plus" }))),
  isec("Sert dans", "6 recettes", X("Lines", {}, ["Tartelette citron meringuée", "Financier noisette", "Pâte sucrée", "Crème citron", "Flan vanille", "Cookie chocolat noisette"]
    .map((n) => X("Line", { label: n }, X("Icon", { name: "chevron-right", size: 14 }))))),
];
const artToolbar = X("Toolbar", { title: "Articles", subtitle: "15 articles, 1 sans prix" }, X("PopUpButton", { value: "Tous les types" }), X("SearchField", { placeholder: "Chercher un article", shortcut: "⌘F" }), B("Nouvel article", { variant: "primary", icon: "plus" }));
const scrArt = (over) => screen({ nav: "ach", item: "art", toolbar: artToolbar, content: artTable, inspector: artInspector, over });

const SUPS = [["Grossiste exemple", "Livraison le mardi et le vendredi", 6], ["Laiterie exemple", "Minimum de commande : 60 €", 3], ["Primeur exemple", "Au marché, le jeudi", 2], ["Emballages exemple", "", 2], ["Minoterie exemple", "", 1], ["Chocolatier exemple", "", 1]];
const scrSup = () => screen({ nav: "ach", item: "sup",
  toolbar: X("Toolbar", { title: "Fournisseurs", subtitle: "6 fournisseurs" }, X("SearchField", { placeholder: "Chercher un fournisseur", shortcut: "⌘F" }), B("Nouveau fournisseur", { variant: "primary", icon: "plus" })),
  content: X("List", {}, SUPS.map((s, i) => X("ListRow", { hue: "slate", icon: "truck", title: s[0], subtitle: s[1] || "Sans note", ...(i === 0 ? { selected: true } : {}) }, X("Rate", {}, `${s[2]} offre${s[2] > 1 ? "s" : ""}`)))),
  inspector: [
    X("InspectorHeader", { hue: "slate", icon: "truck", title: "Grossiste exemple", subtitle: "Livraison le mardi et le vendredi" }),
    isec("Le fournisseur", "", X("FieldGrid", {}, field("Nom", tf("Grossiste exemple")), field("Note", tf("Livraison le mardi et le vendredi"))), X("Actions", {}, B("Enregistrer", { variant: "primary" }))),
    isec("Ce qui s'achète ici", "6 offres", X("Lines", {}, [["Sucre semoule", "1,35 € / kg", "retenue"], ["Oeufs entiers liquides", "4,60 € / kg", "retenue"], ["Poudre d'amande", "11,20 € / kg", "retenue"], ["Pistache émondée", "32,50 € / kg", "retenue"], ["Thé vert en vrac", "38,00 € / kg", "retenue"], ["Beurre doux 82 %", "8,90 € / kg", "5,3 % moins cher, pas retenue"]]
      .map((l) => X("Line", { label: l[0], detail: l[2], ...(l[2] === "retenue" ? {} : { detailTone: "good" }), value: l[1] })))),
  ] });

// ---------- profitability ----------
const PROD = [["Tartelette citron meringuée", "Tartes et flans", "gold", "tartelette", "5,00 €", "5,5 %", "Boîte à tartelette", "0,28 €", "4,17 €", "0,57 €", 11.9], ["Flan vanille", "Tartes et flans", "gold", "flan", "3,80 €", "5,5 %", "", "", "2,07 €", "1,53 €", 42.5], ["Cookie chocolat noisette", "Biscuits", "amber", "cookie", "2,20 €", "5,5 %", "Sachet kraft", "0,05 €", "1,16 €", "0,93 €", 44.4], ["Financier noisette", "Biscuits", "amber", "financier", "1,60 €", "5,5 %", "", "", "0,86 €", "0,66 €", 43.3], ["Limonade 33 cl", "Revendu tel quel", "blue", "cup-soda", "3,00 €", "5,5 %", "", "", "1,25 €", "1,59 €", 56.0]];
const scrChan = () => screen({ nav: "ren", item: "chan",
  toolbar: X("Toolbar", { title: "Canaux", subtitle: "4 canaux de vente" }, X("Segmented", { items: ["Salon de thé", "Commande", "Marché", "Événement"], selected: 2, label: "Canal" }), X("ToolbarSeparator"), B("Nouveau canal", { icon: "plus" })),
  content: [
    sec("Réglages du canal Marché", "", X("Panel", {},
      X("FieldGrid", { columns: "1.3fr 1fr 1fr 1fr" }, field("Nom", tf("Marché")), field("TVA par défaut", tf("5,5 %", { numeric: true })), field("Forfait par pièce", tf("0,15 €", { numeric: true })), field("Objectif de taux de marque", tf("35 %", { numeric: true }))),
      T("div", { style: { marginTop: 16 } }, X("Text", { tone: "muted", size: "small" }, "La TVA par défaut s'applique à chaque produit du canal, qui peut en avoir une autre. Le forfait couvre ce que coûte chaque pièce vendue ici, une commission de paiement par exemple ; les frais fixes d'un marché iront au prévisionnel.")))),
    sec("Produits vendus sur ce canal", "5, dont 1 sous l'objectif", X("Table", {
      columns: ["Produit", { label: "Prix TTC", align: "end" }, { label: "TVA", align: "end" }, "Emballage", { label: "Coût complet", align: "end" }, { label: "Marge", align: "end" }, { label: "Taux de marque", align: "end" }],
      rows: PROD.map((p) => ({ ...(p[10] < 35 ? { flagged: true } : {}), cells: [{ name: { hue: p[2], icon: p[3], title: p[0], subtitle: p[1] } }, { text: p[4] }, { text: p[5], tone: "muted" }, p[6] ? { text: p[6], extra: p[7], numeric: false } : { text: "aucun", tone: "muted" }, { text: p[8] }, { text: p[9] }, { figure: pct(p[10]), tone: tone(p[10], 35) }] })),
      add: "Vendre une recette ou un article revendu sur ce canal", addIcon: "search" }),
      X("Segmented", { size: "small", items: [{ label: "Avec main d'oeuvre", icon: "hand" }, "Sans"], label: "Main d'oeuvre" })),
  ] });

const CHG = [["house", "Loyer du laboratoire", "depuis le 1er sept. 2026", "680,00 €"], ["house", "Assurance", "576,00 € par an", "48,00 €"], ["house", "Expert-comptable", "1 140,00 € par an", "95,00 €"], ["zap", "Électricité", "hors appareils : éclairage, froid", "55,00 €"], ["house", "Eau", "depuis le 1er sept. 2026", "22,00 €"], ["house", "Abonnements", "téléphone, logiciels", "35,00 €"], ["euro", "Banque et terminal", "depuis le 1er nov., 90 € avant", "100,00 €"]];
const figureHead = (lab, value, unit, hue, icon) => T("div", { style: { display: "flex", alignItems: "flex-start", gap: 16 } },
  T("div", { style: { flex: 1, display: "flex", flexDirection: "column", gap: 6 } }, label(lab), X("Figure", { value, unit })), X("Badge", { hue, icon, size: 44 }));
const scrVenue = () => screen({ nav: "ren", item: "venue",
  toolbar: X("Toolbar", { title: "Établissement", subtitle: "Ce que coûtent une heure de travail et une heure d'atelier" }),
  content: [
    sec("L'établissement", "", X("Panel", {}, X("FieldGrid", {},
      field("Nom", tf("Pâtisserie exemple")),
      field("Fuseau horaire", X("PopUpButton", { icon: "globe", value: "Europe/Paris, heure de Paris" }), "Il dit quel jour on est : un prix daté de demain attend minuit pour compter."),
      field("TVA", T("div", {}, X("Segmented", { items: ["Assujettie à la TVA", "Sans TVA"], label: "TVA" })))))),
    sec("Le travail", "", X("Panel", {}, figureHead("Taux horaire cible", "20,00 €", "de l'heure", "rose", "hand"),
      T("div", { style: { marginTop: 16 } }, X("Lines", {}, X("Line", { label: "20,00 € de l'heure", value: "depuis le 1er nov. 2026" }), X("Line", { label: "18,00 € de l'heure", value: "du 1er sept. au 31 oct.", valueTone: "muted" }))),
      T("div", { style: { marginTop: 12 } }, X("Text", { tone: "muted", size: "small" }, "Ce que vaut une heure de ton travail. Ce n'est pas un salaire : c'est ce que chaque minute de travail d'une étape coûte à la recette."))),
      B("Changer à partir d'une date", { size: "small" })),
    sec("Les heures de production", "", X("Panel", {}, figureHead("Heures de production", "115 h", "par mois en moyenne", "slate", "clock"),
      T("div", { style: { marginTop: 16 } }, X("Callout", { tone: "info", compact: true }, T("p", {}, "30 h par semaine × 46 semaines travaillées ÷ 12 mois. Les semaines de fermeture ne produisent rien, mais le loyer court quand même : elles comptent dans le coût de l'atelier."))),
      T("div", { style: { marginTop: 12 } }, X("Lines", {}, X("Line", { label: "30 h par semaine, 46 semaines par an", value: "depuis le 1er sept. 2026" })))),
      B("Changer à partir d'une date", { size: "small" })),
  ],
  inspector: [
    isec("Coût horaire de l'atelier", "au 1er déc. 2026", X("Figure", { value: "9,00 €", unit: "de l'heure" }), T("p", { className: "pa-isec-text" }, "1 035 € de charges fixes par mois ÷ 115 h de production. Chaque recette en porte sa part pour son temps de travail.")),
    isec("Charges fixes", "1 035 € par mois", X("List", {}, CHG.map((c) => X("ListRow", { hue: "slate", icon: c[0], badgeSize: 28, title: c[1], subtitle: c[2], value: c[3] })), X("ListAddRow", {}, "Ajouter une charge"))),
  ] });

const APP = [["flame", "Four ventilé", "Sert dans 8 recettes", "6 kW", 60], ["cooking-pot", "Plaque à induction", "Sert dans 5 recettes", "3,5 kW", 100], ["blend", "Batteur mélangeur", "Sert dans 6 recettes", "0,8 kW", 100], ["snowflake", "Cellule de refroidissement", "Ne sert dans aucune recette", "1,2 kW", 100]];
const scrApp = () => screen({ nav: "ren", item: "app",
  toolbar: X("Toolbar", { title: "Appareils", subtitle: "4 appareils dont l'énergie se compte à l'étape" }, B("Nouvel appareil", { icon: "plus" })),
  content: [
    sec("Nommés dans des étapes, sans appareil", "1", X("Callout", {},
      T("div", { style: { display: "flex", alignItems: "center", gap: 12 } },
        T("div", { className: "pa-row-text" }, T("b", { style: { fontSize: 13 } }, "« Four à sole »"), T("small", {}, "Étape 3 de Entremets framboise pistache, 35 min")),
        B("Relier à un appareil", { size: "small" }), B("Créer cet appareil", { size: "small", variant: "primary" })),
      T("p", {}, "Une étape nomme son appareil librement. Un nom qui ne correspond à aucun appareil rend la recette incomplète jusqu'à ce qu'il soit relié ou créé."))),
    sec("Appareils", "la puissance de la plaque signalétique", X("List", {},
      APP.map((a) => X("ListRow", { hue: "signal", icon: a[0], title: a[1], subtitle: a[2] },
        X("Rate", {}, a[3]),
        T("div", { style: { width: 112 } }, X("MarginBar", { value: a[4], max: 100, tone: "signal", label: `Utilisation ${a[4]} %` })),
        T("span", { className: "pa-num pa-muted", style: { width: 40, textAlign: "right" } }, `${a[4]} %`),
        X("IconButton", { icon: "ellipsis", label: "Plus" }))),
      X("ListFormRow", {}, T("div", { style: { flex: 1 } }, X("FieldGrid", { columns: "2fr 1fr 1fr auto", align: "end" },
        field("Nouvel appareil", tf("", { placeholder: "Nom" })), field("Puissance", tf("", { placeholder: "kW", align: "end" })), field("Utilisation", tf("100 %", { align: "end", numeric: true })), B("Ajouter", { variant: "primary" })))))),
  ],
  inspector: [
    isec("Prix du kWh", "depuis le 1er août 2026", X("Figure", { value: "0,25 €", unit: "le kWh, hors taxes" }),
      T("div", { style: { marginTop: 16 } }, X("FieldGrid", { columns: "1fr 1fr" }, field("À partir du", tf("1er déc. 2026", { numeric: true })), field("Nouveau prix", tf("", { placeholder: "0,00 €", align: "end" })))),
      X("Actions", {}, B("Enregistrer", { variant: "primary" }))),
    isec("Comment se compte l'énergie d'une étape", "",
      X("Text", {}, "Puissance × durée de l'étape × utilisation × prix du kWh."),
      T("div", { style: { margin: "12px 0" } }, X("Callout", { tone: "info", compact: true }, T("p", {}, "La cuisson à blanc des tartelettes : 6 kW × 25 min × 60 % × 0,25 € = 0,38 € pour la fournée."))),
      X("Text", { tone: "muted", size: "small" }, "L'utilisation dit quelle part du temps l'appareil tire sa pleine puissance : un four chaud ne chauffe pas en continu. Seuls les appareils principaux sont ici ; le reste de l'électricité est dans les charges fixes.")),
  ] });

// ---------- activity ----------
const ev = (hue, icon, actor, verb, object, detail, time, selected) => X("EventRow", { hue, icon, actor, verb, object, detail, time, ...(selected ? { selected: true } : {}) });
const scrAct = () => screen({ nav: "act",
  toolbar: X("Toolbar", { title: "Activité", subtitle: "Ce qui a changé, du plus récent au plus ancien" }, X("Segmented", { items: ["Tout", "Ce poste", "Assistant exemple", "Système"], label: "Qui" }), X("SearchField", { placeholder: "Chercher", shortcut: "⌘F", width: 160 })),
  content: [
    sec("À valider", "1", X("List", { accent: true }, X("RequestRow", { hue: "blue", icon: "bot", actor: "Assistant exemple", verb: "demande de supprimer la recette", object: "Tarte fine aux pommes", detail: "8 parts par fournée, vendue sur 2 canaux. Demandé à 15:40." }, B("Refuser", { size: "small" }), B("Valider", { size: "small", variant: "primary" })))),
    sec("Aujourd'hui", "", X("List", {},
      ev("blue", "bot", "Assistant exemple", "a ajouté un prix à", "Farine T55", "Minoterie exemple, sac de 25 kg : 0,92 € devient 0,98 € le kg, à partir du 1er déc.", "14:20"),
      ev("blue", "bot", "Assistant exemple", "a ajouté un prix à", "Beurre doux 82 %", "Laiterie exemple, plaque de 1 kg : 9,10 € devient 9,40 €.", "14:12"),
      ev("blue", "bot", "Assistant exemple", "a créé la recette", "Financier noisette", "8 composants, 5 étapes.", "14:10"),
      ev("slate", "user", "Ce poste", "a modifié", "Tartelette citron meringuée", "Crème citron : 550 g devient 600 g.", "11:32", true))),
    sec("Hier", "", X("List", {},
      ev("slate", "user", "Ce poste", "a créé l'article", "Citron vert", "Ingrédient, se dose en grammes.", "17:45"),
      ev("slate", "user", "Ce poste", "a supprimé une étape de", "Flan vanille", "Étape 4 : « Laisser tiédir avant de démouler. »", "17:20"),
      ev("grey", "cpu", "Système", "a importé", "les données d'un autre poste", "142 objets, une copie de l'ancien contenu gardée.", "09:02"))),
  ],
  inspector: [
    X("InspectorHeader", { hue: "gold", icon: "tartelette", title: "Tartelette citron meringuée", subtitle: "Modifiée par ce poste aujourd'hui à 11:32" }),
    isec("Le changement", "", X("List", {}, X("ListRow", { hue: "lavender", icon: "citron", title: "Crème citron", subtitle: "quantité" }, X("Change", { before: "550 g", after: "600 g" })))),
    isec("Ce que ça change", "", X("Lines", {},
      X("Line", { label: "Coût par pièce", before: "3,52 €", value: "3,74 €" }),
      X("Line", { label: "Salon de thé", before: "43,9 %", value: "40,3 %", valueTone: "good" }),
      X("Line", { label: "Marché", before: "16,5 %", value: "11,9 %", valueTone: "bad" })),
      X("Actions", {}, B("Annuler ce changement"))),
  ] });

// ---------- gestures ----------
const palette = X("CommandPalette", { query: "tar", hints: ["↑ ↓ pour choisir", "⏎ pour ouvrir", "⌘⏎ dans une nouvelle fenêtre"], groups: [
  { title: "Recettes", items: [{ hue: "gold", icon: "tartelette", label: "Tartelette citron meringuée", detail: "Ouvrir", shortcut: "⏎", highlighted: true }, { hue: "gold", icon: "tarte", label: "Tartes et flans", detail: "catégorie, 4 recettes" }] },
  { title: "Articles", items: [{ hue: "blue", icon: "boite", label: "Boîte à tartelette", detail: "0,28 € / pièce" }] },
  { title: "Commandes", items: [{ icon: "plus", label: "Nouvelle recette", shortcut: "⌘N" }, { icon: "shopping-basket", label: "Saisir un nouveau prix", shortcut: "⌥⌘P" }] },
] });
const ctxMenu = X("ContextMenu", { x: 600, y: 236, items: [{ label: "Ouvrir", shortcut: "⏎" }, { label: "Ouvrir dans une nouvelle fenêtre", shortcut: "⌘⏎" }, { label: "Fiche technique", shortcut: "⌘E" }, "-", { label: "Dupliquer", shortcut: "⌘D", highlighted: true }, { label: "Imprimer la fiche…", shortcut: "⌘P" }, { label: "Changer de catégorie ›" }, "-", { label: "Supprimer…", shortcut: "⌘⌫" }] });
const undo = X("UndoBanner", {}, "Beurre doux 82 % retiré de la recette");
const delSheet = X("Sheet", { x: 526, width: 460, hue: "red", icon: "trash-2", title: "Supprimer Tartelette citron meringuée ?", text: "Ses 6 étapes et ses prix sur 3 canaux partent avec elle. Elle ne sert dans aucune autre recette. Édition, Annuler la remet telle quelle." },
  X("Actions", {}, B("Annuler"), B("Supprimer", { variant: "danger" })));
const newSheet = X("Sheet", { x: 436, width: 640, title: "Nouvel article", text: "Un ingrédient, un emballage ou un article revendu tel quel. Sa première offre peut attendre." },
  X("SheetPart", {}, X("FieldGrid", {}, field("Nom", tf("Crème fraîche épaisse", { focused: true })),
    T("div", { style: { display: "flex", gap: 24 } }, field("Type", X("Segmented", { items: ["Ingrédient", "Emballage", "Revendu tel quel"], label: "Type" })), field("Se dose en", X("Segmented", { items: ["Grammes", "Pièces", "Litres"], label: "Se dose en" }))))),
  X("SheetPart", { divided: true, label: "Première offre, facultative" }, X("FieldGrid", { columns: "1.2fr 1fr 0.7fr" },
    field("Fournisseur", X("PopUpButton", { fill: true, value: "Laiterie exemple" })), field("Conditionnement", tf("pot de 1 kg")), field("Prix HT", tf("4,80 €", { align: "end", numeric: true })))),
  X("Actions", {}, B("Annuler"), B("Créer l'article", { variant: "primary" })));

// ---------- the states of M1 ----------
// a popover of the window: a surface over the page, at a point of the window
const pop = (x, y, w, ...kids) => T("div", { style: { position: "absolute", zIndex: 30, left: x, top: y, width: w, padding: 16, boxSizing: "border-box", borderRadius: 12, background: "var(--surface)", boxShadow: "var(--shadow-sheet)", display: "flex", flexDirection: "column", gap: 12 } }, ...kids);
const popHead = (title, meta) => T("div", { className: "pa-head", style: { marginBottom: 0 } }, T("b", {}, title), meta ? T("span", {}, meta) : null);
// a field the core refused, with the refusal under it
const refused = (lab, value, text, props = {}) => X("Field", { label: lab },
  T("div", { style: { "--line-strong": "var(--bad)", "--accent": "var(--bad)", "--selected": "var(--bad-soft)" } }, tf(value, { focused: true, ...props })),
  T("span", { className: "pa-hint", style: { color: "var(--bad)" } }, text));

const newRecipe = X("Sheet", { x: 516, width: 480, title: "Nouvelle recette", text: "Son nom et ce qu'elle donne." },
  X("SheetPart", {}, X("FieldGrid", {}, field("Nom", tf("Tarte amandine", { focused: true })),
    X("FieldGrid", { columns: "0.8fr 1fr 1.2fr" }, field("Rendement", tf("8", { align: "end", numeric: true })), field("Unité", X("PopUpButton", { fill: true, value: "Pièces" })), field("Nom d'une pièce", tf("parts"), "Au pluriel")))),
  X("Actions", {}, B("Annuler"), B("Créer la recette", { variant: "primary" })));

// the adder of components: the field under the components, its proposals and the dosing of a new ingredient
const prop = (hue, icon, title, detail, value, on) => T("div", { className: "pa-row", style: { minHeight: 0, padding: "8px 10px", borderRadius: 8, ...(on ? { background: "var(--selected)" } : {}) } },
  X("Badge", { hue, icon, size: 28 }), T("div", { className: "pa-row-text" }, T("b", {}, title), T("small", {}, detail)), value ? T("span", { className: "pa-row-value pa-muted" }, value) : null);
const adderList = (row) => X("List", {}, COMP.map((c) => compRow(c)), row);
const adderPage = (row, over) => screen({ nav: "rec", item: "tar", toolbar: tartToolbar(1, "Tartes et flans, 12 pièces par fournée, vendue sur 3 canaux"),
  content: [sec("Composants", "5", adderList(row)), channels], inspector: costPanel, over });
const scrAdder = () => adderPage(X("ListFormRow", {}, X("Icon", { name: "search", size: 16 }), T("div", { style: { flex: 1 } }, tf("cit", { focused: true }))),
  pop(300, 464, 420,
    T("div", { style: { display: "flex", gap: 6 } }, X("Chip", { selected: true, count: 3 }, "Tout"), X("Chip", { count: 2 }, "Ingrédients"), X("Chip", { count: 1 }, "Mes recettes")),
    T("div", { style: { display: "flex", flexDirection: "column", gap: 2, margin: "0 -6px" } },
      prop("gold", "citron", "Citron jaune", "Ingrédient", "3,20 € / kg", true),
      prop("green", "citron", "Citron vert", "Ingrédient, déjà dans la recette", "sans prix"),
      prop("lavender", "citron", "Crème citron", "Recette, déjà dans la recette", "10,25 € / kg")),
    T("div", { className: "pa-hint", style: { display: "flex", gap: 14 } }, T("span", {}, "↑ ↓ pour choisir"), T("span", {}, "⏎ pour doser"), T("span", {}, "⇥ pour les types"))));
const scrAdderNew = () => adderPage(X("ListFormRow", {},
  X("Badge", { hue: "green", icon: "leaf", size: 32 }), T("div", { className: "pa-row-text" }, T("b", {}, "Citron confit"), T("small", {}, "Un nouvel ingrédient")),
  tf("40", { focused: true, align: "end", numeric: true, width: 72 }), X("PopUpButton", { value: "g", width: 64 }), B("Annuler"), B("Ajouter", { variant: "primary" })));
const scrAdderCreate = () => adderPage(X("ListFormRow", {}, X("Icon", { name: "search", size: 16 }), T("div", { style: { flex: 1 } }, tf("Citron confit", { focused: true }))),
  pop(300, 464, 420,
    T("div", { className: "pa-muted", style: { fontSize: 12 } }, "Aucune proposition"),
    T("div", { style: { margin: "0 -6px" } }, T("div", { className: "pa-row", style: { minHeight: 0, padding: "8px 10px", borderRadius: 8, background: "var(--selected)" } },
      X("Icon", { name: "plus", size: 16 }), T("div", { className: "pa-row-text" }, T("b", {}, "Créer l'article « Citron confit »"), T("small", {}, "Un nouvel ingrédient, en grammes")), X("Kbd", {}, "⏎")))));

// the popover of the category of a recipe
const HUES = ["gold", "amber", "copper", "rose", "lavender", "green", "blue", "slate"];
const catRow = ([k, c], i) => T("div", { className: "pa-row", style: { minHeight: 0, padding: "6px 8px", gap: 10, borderRadius: 8, ...(k === "tar" ? { background: "var(--selected)" } : {}) } },
  T("span", { className: "pa-muted", style: { display: "flex" } }, X("Icon", { name: "grip-vertical", size: 14 })), X("Badge", { hue: c[1], icon: c[2], size: 24 }),
  k === "bis" ? T("div", { style: { flex: 1 } }, tf("Biscuits secs", { focused: true })) : T("div", { className: "pa-row-text" }, T("b", {}, c[0])),
  k === "tar" ? X("Icon", { name: "check", size: 16 }) : k === "bis" ? null : X("IconButton", { icon: "pencil", label: "Renommer " + c[0], size: "small" }));
const swatch = (hue, on) => T("span", { className: "pa-hue-" + hue, style: { width: 20, height: 20, borderRadius: 10, background: "var(--h)", boxShadow: on ? "0 0 0 2px var(--surface), 0 0 0 4px var(--h)" : "none" } });
const catPop = pop(606, 50, 340,
  popHead("Catégorie de la recette"),
  T("div", { style: { display: "flex", flexDirection: "column", gap: 2, margin: "0 -8px" } }, Object.entries(CAT).map(catRow)),
  T("div", { style: { borderTop: "1px solid var(--line)", paddingTop: 12, display: "flex", flexDirection: "column", gap: 12 } },
    label("Nouvelle catégorie"), tf("Viennoiseries"),
    T("div", { style: { display: "flex", gap: 10, alignItems: "center" } }, HUES.map((h, i) => swatch(h, i === 1))),
    T("div", { style: { display: "flex", gap: 6, flexWrap: "wrap" } }, ["croissant", "brioche", "pain-au-chocolat", "chausson", "baguette", "gaufre", "crepe", "scone"].map((ic, i) =>
      T("span", { className: i === 0 ? "pa-hue-amber" : "", style: { width: 30, height: 30, borderRadius: 7, display: "flex", alignItems: "center", justifyContent: "center", ...(i === 0 ? { background: "var(--h)", color: "#fff" } : { background: "var(--surface-sunken)", color: "var(--muted)" }) } }, X("Icon", { name: ic, size: 18 })))),
    X("Actions", { }, B("Créer", { variant: "primary" }))));
const scrCat = () => screen({ nav: "rec", item: "tar",
  toolbar: X("Toolbar", { history: true, title: "Tartelette citron meringuée", subtitle: "12 pièces par fournée, vendue sur 3 canaux", hue: "gold", icon: "tartelette" }, X("Chip", { hue: "gold", icon: "tarte", selected: true }, "Tartes et flans"), X("ToolbarSeparator"), recipeActions(1)),
  content: [sec("Composants", "5", compList(COMP)), channels], inspector: costPanel, over: catPop });

// the menu "…" of the recipe page
const recipeMenu = X("ContextMenu", { x: 1000, y: 46, items: [{ label: "Dupliquer", shortcut: "⌘D", highlighted: true }, "-", { label: "Supprimer la recette…", shortcut: "⌘⌫" }] });

// the article: its conversions, a price corrected, an offer added, a deletion refused
const unitField = (value, placeholder) => T("div", { style: { display: "flex", gap: 8, alignItems: "center" } },
  T("div", { style: { flex: 1 } }, value ? tf(value, { focused: true, align: "end", numeric: true }) : tf("", { placeholder, align: "end" })), X("Segmented", { items: ["g", "kg"], size: "small", label: "Unité" }));
const conversions = pop(960, 136, 300,
  popHead("Conversions de l'article"),
  field("Poids d'une pièce", unitField("250")),
  field("Poids d'un litre", unitField("", "facultatif")),
  X("Actions", {}, B("Annuler"), B("Enregistrer", { variant: "primary" })));
const priceFix = [T("span", { style: { position: "absolute", zIndex: 29, left: 1033, top: 412, width: 12, height: 12, borderRadius: 8, border: "2px solid var(--accent)", background: "var(--surface)" } }), pop(940, 440, 300,
  popHead("Prix du 2 oct. 2026"),
  field("Montant HT", tf("9,05 €", { focused: true, align: "end", numeric: true })),
  T("div", { style: { display: "flex", justifyContent: "space-between" } }, B("Supprimer ce prix", { variant: "plain", icon: "trash-2" }), B("Enregistrer", { variant: "primary" })))];
const artHead = X("InspectorHeader", { hue: "gold", icon: "beurre", title: "Beurre doux 82 %", tags: ["Ingrédient", "En grammes", "6 recettes"] });
const offerForm = [
  isec("Offres", "2",
    X("List", {}, X("ListRow", { hue: "slate", icon: "truck", title: "Laiterie exemple", subtitle: "Plaque de 1 kg à 9,40 €", selected: true }, X("Rate", { tone: "good" }, "Retenue")),
      X("ListRow", { hue: "slate", icon: "truck", title: "Grossiste exemple", subtitle: "Carton de 10 kg, 5,3 % de moins" }, B("Retenir", { size: "small" })),
      X("ListFormRow", {}, T("div", { style: { flex: 1, display: "flex", flexDirection: "column", gap: 12 } },
        label("Nouvelle offre"),
        field("Fournisseur", X("PopUpButton", { value: "Primeur exemple" })),
        X("FieldGrid", { columns: "0.8fr 0.7fr 1.2fr" }, field("Taille", tf("250", { align: "end", numeric: true })), field("Unité", X("PopUpButton", { fill: true, value: "g" })), field("Conditionnement", tf("plaquette", { focused: true }))),
        T("span", { className: "pa-hint" }, "Comme plaque, sac ou carton."),
        X("Actions", {}, B("Annuler", { size: "small" }), B("Ajouter l'offre", { size: "small", variant: "primary" })))))),
  isec("Sert dans", "6 recettes", X("Lines", {}, ["Tartelette citron meringuée", "Financier noisette", "Pâte sucrée"].map((n) => X("Line", { label: n }, X("Icon", { name: "chevron-right", size: 14 }))))),
];
const scrOffer = () => screen({ nav: "ach", item: "art", toolbar: artToolbar, content: artTable, inspector: [artHead, ...offerForm] });
const USES = ["Tartelette citron meringuée", "Financier noisette", "Pâte sucrée", "Crème citron", "Flan vanille", "Cookie chocolat noisette"];
const delRefused = X("Sheet", { x: 526, width: 460, hue: "signal", icon: "triangle-alert", title: "Beurre doux 82 % ne peut pas être supprimé", text: "Ces 6 recettes l'utilisent." },
  X("SheetPart", {}, X("Lines", {}, USES.map((n) => X("Line", { label: n, tight: true }, X("Icon", { name: "chevron-right", size: 14 }))))),
  X("Actions", {}, B("OK", { variant: "primary" })));
const priceRefused = [artHead,
  isec("Prix de l'offre retenue", "",
    X("Figure", { value: "9,40 €", unit: "/ kg" }),
    T("p", { className: "pa-isec-text", style: { marginBottom: 16 } }, "Laiterie exemple, la plaque de 1 kg, depuis le 12 nov. 2026"),
    X("PriceChart", { width: 304, height: 132, min: 8.85, max: 9.5, days: 87, label: "Le prix du beurre depuis septembre", points: [{ day: 0, value: 8.95, text: "8,95 €", date: "4 sept." }, { day: 28, value: 9.1, text: "9,10 €", date: "2 oct." }, { day: 69, value: 9.4, text: "9,40 €", date: "12 nov." }] }),
    T("div", { style: { marginTop: 16 } }, X("FieldGrid", { columns: "1fr 1fr", align: "start" }, field("À partir du", tf("3 déc. 2026", { numeric: true })), refused("Nouveau prix HT", "1.234", "Une virgule avant les centimes, comme 9,40.", { align: "end" }))),
    X("Actions", {}, B("Enregistrer", { variant: "primary" })))];

const newSupplier = X("Sheet", { x: 526, width: 460, title: "Nouveau fournisseur" },
  X("SheetPart", {}, X("FieldGrid", {}, field("Nom", tf("Fromagerie exemple", { focused: true })), field("Note", tf("", { placeholder: "Facultative" })))),
  X("Actions", {}, B("Annuler"), B("Créer le fournisseur", { variant: "primary" })));
const supToolbar = X("Toolbar", { title: "Fournisseurs", subtitle: "6 fournisseurs" }, X("SearchField", { placeholder: "Chercher un fournisseur", shortcut: "⌘F" }), B("Nouveau fournisseur", { variant: "primary", icon: "plus" }));
const scrSupNew = () => screen({ nav: "ach", item: "sup", toolbar: supToolbar,
  content: X("List", {}, SUPS.map((s) => X("ListRow", { hue: "slate", icon: "truck", title: s[0], subtitle: s[1] || "Sans note" }, X("Rate", {}, `${s[2]} offre${s[2] > 1 ? "s" : ""}`)))), over: newSupplier });

// the empty screens: a station without data, whose navigation counts nothing
const emptySide = (current, currentItem) => X("Sidebar", { venue: "Pâtisserie exemple", current, ...(currentItem ? { currentItem } : {}), status: "Assistant exemple connecté", statusDetail: "par le serveur MCP local",
  nav: NAV(false).map((g) => (g.items ? { ...g, items: g.items.map(({ count, ...it }) => it) } : g)) });
const scrArtEmpty = () => screen({ side: emptySide("ach", "art"),
  toolbar: X("Toolbar", { title: "Articles", subtitle: "Aucun article" }, B("Nouvel article", { variant: "primary", icon: "plus" })),
  content: X("EmptyState", { marks: Object.values(TYP).map((t) => ({ hue: t[1], icon: t[2] })), title: "Pas encore d'article", text: "Un ingrédient, un emballage ou un article revendu tel quel." },
    X("Actions", {}, B("Nouvel article", { variant: "primary", icon: "plus" }), B("Importer des données…", { icon: "download" }))) });
const scrSupEmpty = () => screen({ side: emptySide("ach", "sup"),
  toolbar: X("Toolbar", { title: "Fournisseurs", subtitle: "Aucun fournisseur" }, B("Nouveau fournisseur", { variant: "primary", icon: "plus" })),
  content: X("EmptyState", { marks: [{ hue: "slate", icon: "truck" }], title: "Pas encore de fournisseur", text: "Son nom, et une note si tu veux." },
    X("Actions", {}, B("Nouveau fournisseur", { variant: "primary", icon: "plus" }))) });

// Activité as M1 ships it: read only, the actors of a station
const actToolbar = (sub) => X("Toolbar", { title: "Activité", subtitle: sub });
const ACTORS = [["Tout", null, null, 9], ["Ce poste", "slate", "user", 5], ["Autre poste 00b2", "grey", "user", 2], ["Assistant exemple", "blue", "bot", 2]];
const scrActM1 = () => screen({ nav: "act", pill: false, toolbar: actToolbar("Ce qui a changé, du plus récent au plus ancien"),
  content: [
    T("div", { style: { display: "flex", gap: 8 } }, ACTORS.map((a, i) => X("Chip", { selected: i === 0, count: a[3], ...(a[1] ? { hue: a[1], icon: a[2] } : {}) }, a[0]))),
    sec("Aujourd'hui", "", X("List", {},
      ev("blue", "bot", "Assistant exemple", "a ajouté un prix à", "Beurre doux 82 %", "Laiterie exemple, plaque de 1 kg : 9,10 € devient 9,40 €.", "14:12"),
      ev("blue", "bot", "Assistant exemple", "a créé la recette", "Financier noisette", "8 composants, 5 étapes.", "14:10"),
      ev("slate", "user", "Ce poste", "a modifié", "Tartelette citron meringuée", "Crème citron : 550 g devient 600 g.", "11:32"),
      ev("slate", "user", "Ce poste", "a créé l'article", "Citron vert", "Ingrédient, en grammes.", "11:05"))),
    sec("Lundi 30 novembre", "", X("List", {},
      ev("grey", "user", "Autre poste 00b2", "a ajouté une offre de Primeur exemple à", "Framboise surgelée", "Carton de 2,5 kg.", "17:45"),
      ev("grey", "user", "Autre poste 00b2", "a supprimé une étape de", "Flan vanille", "Étape 4 : « Laisser tiédir avant de démouler. »", "17:20"),
      ev("slate", "user", "Ce poste", "a créé le fournisseur", "Primeur exemple", "Au marché, le jeudi.", "09:02"))),
    T("div", { style: { display: "flex", justifyContent: "center", marginTop: 8 } }, B("Voir les modifications plus anciennes")),
  ] });
const scrActEmpty = () => screen({ side: emptySide("act"), toolbar: actToolbar("Aucune modification"),
  content: X("EmptyState", { marks: [{ hue: "slate", icon: "user" }, { hue: "blue", icon: "bot" }, { hue: "grey", icon: "history" }], title: "Rien n'a encore changé", text: "Chaque création, modification ou suppression s'écrira ici, avec son auteur et l'heure." }) });

// a list that did not load
const scrLoadFailed = () => screen({ nav: "rec", side: X("Sidebar", { venue: "Pâtisserie exemple", current: "rec", nav: NAV(false).map((g) => (g.id === "rec" ? { ...g, items: [] } : g)), status: "Assistant exemple connecté", statusDetail: "par le serveur MCP local" }),
  toolbar: X("Toolbar", { title: "Recettes" }, B("Nouvelle recette", { variant: "primary", icon: "plus" })),
  content: X("EmptyState", { marks: [{ hue: "red", icon: "triangle-alert" }], title: "Les recettes n'ont pas pu être chargées", text: "" },
    X("Actions", {}, B("Réessayer", { variant: "primary" }))) });
const scrFieldRefused = () => screen({ nav: "ach", item: "art", toolbar: artToolbar, content: artTable, inspector: priceRefused });

// ---------- the Mac around the window ----------
// the desktop: the whole artboard, the window's tokens kept for light and dark
const WALL = "linear-gradient(155deg, var(--hue-rose-soft) 0%, var(--hue-lavender-soft) 40%, var(--hue-lavender) 100%)";
const desk = (...kids) => X("Window", {}, T("div", { style: { position: "absolute", inset: 0, zIndex: 6, display: "block", background: WALL, overflow: "hidden", borderRadius: 12 } }, ...kids));
// a path of an icon the catalogue does not hold, drawn at 24 px and scaled, without a viewBox
const GLYPH = {
  gear: [["path", { d: "M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z" }], ["circle", { cx: 12, cy: 12, r: 3 }]],
  database: [["ellipse", { cx: 12, cy: 5, rx: 9, ry: 3 }], ["path", { d: "M3 5V19A9 3 0 0 0 21 19V5" }], ["path", { d: "M3 12A9 3 0 0 0 21 12" }]],
  refresh: [["path", { d: "M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8" }], ["path", { d: "M21 3v5h-5" }], ["path", { d: "M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16" }], ["path", { d: "M8 16H3v5" }]],
  folder: [["path", { d: "M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z" }]],
  copy: [["rect", { width: 14, height: 14, x: 8, y: 8, rx: 2 }], ["path", { d: "M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2" }]],
  wifi: [["path", { d: "M12 20h.01" }], ["path", { d: "M2 8.82a15 15 0 0 1 20 0" }], ["path", { d: "M5 12.86a10 10 0 0 1 14 0" }], ["path", { d: "M8.5 16.43a5 5 0 0 1 7 0" }]],
  battery: [["rect", { width: 16, height: 10, x: 2, y: 7, rx: 2 }], ["path", { d: "M22 11v2" }], ["path", { d: "M6 11v2M10 11v2M14 11v2" }]],
  doc: [["path", { d: "M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z" }], ["path", { d: "M14 2v4a2 2 0 0 0 2 2h4" }]],
};
const glyph = (name, size = 16) => T("svg", { width: size, height: size, fill: "none", stroke: "currentColor", strokeWidth: 1.75, strokeLinecap: "round", strokeLinejoin: "round", "aria-hidden": "true", style: { flex: "none" } },
  T("g", { transform: `scale(${size / 24})` }, GLYPH[name].map(([tag, a]) => T(tag, a))));
// the application's icon: the receipt on the prune square (src-tauri/icons)
const ZIG = "polygon(0 0, 100% 0, 100% 90%, 87.5% 100%, 75% 90%, 62.5% 100%, 50% 90%, 37.5% 100%, 25% 90%, 12.5% 100%, 0 90%)";
const appIcon = (s = 64) => T("div", { style: { width: s, height: s, flex: "none", borderRadius: s * 0.23, background: "#3a1840", boxShadow: "0 1px 2px rgba(0,0,0,.25), inset 0 0 0 0.5px rgba(255,255,255,.12)", display: "flex", alignItems: "center", justifyContent: "center" } },
  T("div", { style: { width: s * 0.34, height: s * 0.42, boxSizing: "border-box", padding: `${s * 0.07}px ${s * 0.05}px`, background: "#fbf4f1", borderRadius: s * 0.03, clipPath: ZIG, display: "flex", flexDirection: "column", gap: s * 0.035 } },
    ...[[80, "#3a1840"], [55, "#3a1840"], [80, "#3a1840"], [100, "#d2557d"]].map(([w, c]) => T("i", { style: { display: "block", width: w + "%", height: s * 0.035, borderRadius: s, background: c } }))));
// a native button of macOS 26: a capsule, the default one filled with the system's accent
const BLUE = "#0a6ff0";
const nbtn = (labelText, kind) => T("div", { style: { flex: 1, height: 28, padding: "0 14px", borderRadius: 14, display: "flex", alignItems: "center", justifyContent: "center", whiteSpace: "nowrap", fontSize: 13, fontWeight: 500, ...(kind === "default" ? { background: BLUE, color: "#fff" } : { background: "var(--menu-line)", color: kind === "danger" ? "#e5302a" : "var(--menu-fg)" }) } }, labelText);
const GLASS = { background: "var(--menu)", WebkitBackdropFilter: "blur(40px) saturate(1.8)", backdropFilter: "blur(40px) saturate(1.8)", color: "var(--menu-fg)", boxShadow: "0 0 0 0.5px rgba(0,0,0,.2), 0 20px 60px rgba(0,0,0,.35)" };
// an alert of macOS 26: centred, the icon above, the buttons as capsules
const nalert = ({ title, text, buttons, top = 200, width = 280, stack }) => T("div", { style: { position: "absolute", zIndex: 40, left: "50%", top, width, marginLeft: -width / 2, boxSizing: "border-box", padding: "22px 18px 18px", borderRadius: 26, ...GLASS, display: "flex", flexDirection: "column", alignItems: "center", textAlign: "center", gap: 10 } },
  appIcon(64), T("b", { style: { fontSize: 13, lineHeight: "17px", fontWeight: 700, marginTop: 4 } }, title),
  text ? T("p", { style: { margin: 0, fontSize: 11, lineHeight: "15px", whiteSpace: "pre-line", overflowWrap: "anywhere" } }, text) : null,
  T("div", { style: { display: "flex", flexDirection: stack ? "column" : "row", gap: 8, width: "100%", marginTop: 8 } }, buttons.map((b) => nbtn(b[0], b[1]))));

// the save panel and the open panel of the system, as sheets of the window
const nfield = (text, w, focused) => T("div", { style: { width: w, height: 24, boxSizing: "border-box", padding: "0 8px", display: "flex", alignItems: "center", borderRadius: 7, background: "var(--surface)", fontSize: 13, color: "var(--menu-fg)", boxShadow: focused ? `0 0 0 3px ${BLUE}55, inset 0 0 0 1px ${BLUE}` : "inset 0 0 0 1px var(--menu-line)", whiteSpace: "nowrap", overflow: "hidden" } }, text);
const npop = (text, w, icon) => T("div", { style: { width: w, height: 24, boxSizing: "border-box", padding: "0 6px 0 8px", display: "flex", alignItems: "center", gap: 6, borderRadius: 7, background: "var(--surface)", boxShadow: "inset 0 0 0 1px var(--menu-line), 0 1px 1px rgba(0,0,0,.06)", fontSize: 13 } },
  icon ? T("span", { style: { color: BLUE, display: "flex" } }, glyph(icon, 15)) : null, T("span", { style: { flex: 1 } }, text), X("Icon", { name: "chevrons-up-down", size: 12 }));
const nrow = (lab, control) => T("div", { style: { display: "flex", alignItems: "center", gap: 8 } }, T("span", { style: { width: 120, textAlign: "right", fontSize: 13 } }, lab), control);
const nsheet = (w, top, ...kids) => T("div", { style: { position: "absolute", zIndex: 40, left: "50%", top, width: w, marginLeft: -w / 2, boxSizing: "border-box", borderRadius: 20, ...GLASS, overflow: "hidden" } }, ...kids);
const savePanel = nsheet(480, 64,
  T("div", { style: { padding: "20px 24px 0", display: "flex", flexDirection: "column", gap: 10 } },
    T("b", { style: { textAlign: "center", fontSize: 13, fontWeight: 700, marginBottom: 4 } }, "Exporter les données"),
    nrow("Enregistrer sous :", nfield("Comptoir 2026-12-03.comptoir", 260, true)),
    nrow("Tags :", nfield("", 260)),
    nrow("Où :", npop("Documents", 260, "folder"))),
  T("div", { style: { display: "flex", justifyContent: "flex-end", gap: 8, padding: 20 } }, T("div", { style: { width: 100, display: "flex" } }, nbtn("Annuler")), T("div", { style: { width: 120, display: "flex" } }, nbtn("Enregistrer", "default"))));
const FAV = [["Récents", "clock"], ["Bureau", "house"], ["Documents", "folder", true], ["Téléchargements", "download"]];
const FILES = [["Comptoir 2026-12-01.comptoir", "1 déc. 2026 à 18:04", "412 Ko", true, true], ["Comptoir 2026-11-24.comptoir", "24 nov. 2026 à 17:51", "398 Ko", true], ["Comptoir 2026-11-17.comptoir", "17 nov. 2026 à 18:12", "371 Ko", true], ["Factures", "2 déc. 2026 à 09:30", "", false, false, true], ["Notes de recettes.txt", "28 nov. 2026 à 21:15", "4 Ko", false]];
const openPanel = nsheet(760, 64,
  T("div", { style: { display: "flex", height: 420 } },
    T("div", { style: { width: 176, padding: "16px 10px", boxSizing: "border-box", background: "var(--menu-line)", display: "flex", flexDirection: "column", gap: 2, fontSize: 13 } },
      T("span", { style: { fontSize: 11, fontWeight: 700, color: "var(--menu-muted)", padding: "0 8px 6px" } }, "Favoris"),
      FAV.map(([n, ic, on]) => T("div", { style: { display: "flex", alignItems: "center", gap: 8, height: 26, padding: "0 8px", borderRadius: 6, ...(on ? { background: "var(--menu-line)" } : {}) } },
        T("span", { style: { color: BLUE, display: "flex" } }, GLYPH[ic] ? glyph(ic, 15) : X("Icon", { name: ic, size: 15 })), n))),
    T("div", { style: { flex: 1, display: "flex", flexDirection: "column", minWidth: 0 } },
      T("div", { style: { display: "flex", alignItems: "center", gap: 10, padding: "12px 16px", borderBottom: "1px solid var(--menu-line)" } },
        X("Icon", { name: "chevron-left", size: 16 }), T("span", { style: { opacity: 0.35, display: "flex" } }, X("Icon", { name: "chevron-right", size: 16 })),
        T("b", { style: { flex: 1, fontSize: 13, fontWeight: 700 } }, "Importer des données"), nfield("Rechercher", 160)),
      T("div", { style: { display: "flex", padding: "6px 16px", fontSize: 11, color: "var(--menu-muted)", borderBottom: "1px solid var(--menu-line)" } }, T("span", { style: { flex: 1 } }, "Nom"), T("span", { style: { width: 170 } }, "Date de modification"), T("span", { style: { width: 60, textAlign: "right" } }, "Taille")),
      T("div", { style: { flex: 1, padding: "4px 8px" } }, FILES.map(([n, d, sz, ok, on, dir]) => T("div", { style: { display: "flex", alignItems: "center", gap: 8, height: 26, padding: "0 8px", borderRadius: 6, fontSize: 13, ...(on ? { background: BLUE, color: "#fff" } : {}), ...(ok || dir ? {} : { opacity: 0.4 }) } },
        T("span", { style: { display: "flex", color: on ? "#fff" : dir ? BLUE : "var(--menu-muted)" } }, dir ? glyph("folder", 15) : ok ? appIcon(16) : glyph("doc", 15)),
        T("span", { style: { flex: 1 } }, n), T("span", { style: { width: 170, fontSize: 12, opacity: 0.8 } }, d), T("span", { style: { width: 60, textAlign: "right", fontSize: 12, opacity: 0.8 } }, sz)))),
      T("div", { style: { display: "flex", justifyContent: "flex-end", gap: 8, padding: 16, borderTop: "1px solid var(--menu-line)" } }, T("div", { style: { width: 100, display: "flex" } }, nbtn("Annuler")), T("div", { style: { width: 100, display: "flex" } }, nbtn("Ouvrir", "default"))))));

// the menu bar of macOS above the window, its menus open side by side under their titles
const mItem = (it) => it === "-" ? T("hr", {}) : T("div", { className: "pa-menu-item" + (it[2] === "on" ? " is-on" : ""), ...(it[2] === "off" ? { style: { opacity: 0.38 } } : {}) }, it[0], it[1] ? T("span", {}, it[1]) : null);
const MBY = 30;
const menuScreen = (cols, appWin) => desk(
  T("div", { style: { position: "absolute", left: 0, right: 0, top: 0, height: MBY, display: "flex", alignItems: "center", fontSize: 13, color: "var(--menu-fg)", background: "var(--menu)", WebkitBackdropFilter: "blur(30px)", backdropFilter: "blur(30px)", boxShadow: "0 0.5px 0 var(--menu-line)" } },
    T("span", { style: { position: "absolute", left: 18, fontSize: 15, fontFamily: "-apple-system, system-ui", fontWeight: 600 } }, ""),
    cols.map((c) => T("span", { style: { position: "absolute", left: c.x + 2, height: 22, top: 4, padding: "0 9px", borderRadius: 6, display: "flex", alignItems: "center", background: "var(--menu-line)", fontWeight: c.bold ? 700 : 500 } }, c.title)),
    T("span", { style: { position: "absolute", right: 16, fontWeight: 500 } }, cols[cols.length - 1].x + cols[cols.length - 1].w > 1110 ? null : "Jeu. 3 déc. 14:20")),
  T("div", { style: { position: "absolute", left: 40, top: MBY + 22, width: 1200, height: 800 - MBY - 34 } }, appWin),
  cols.map((c) => T("div", { className: "pa-menu", role: "menu", style: { left: c.x, top: MBY + 3, width: c.w } }, c.items.map(mItem), c.search ? T("div", { style: { padding: "2px 6px 4px" } }, T("div", { className: "pa-field", style: { height: 24, fontSize: 12, color: "var(--menu-muted)", background: "transparent", borderColor: "var(--menu-line)" } }, X("Icon", { name: "search", size: 13 }), "Rechercher")) : null)));
const menuApp = () => screen({ nav: "rec", toolbar: recipeToolbar, content: recipeGroups, win: { width: 1200, height: 800 - MBY - 34 } });
const cols = (list, x0 = 44, gap = 12) => { let x = x0; return list.map((c) => { const o = { ...c, x }; x += c.w + gap; return o; }); };
// as specified: src-tauri/src/menu.rs, CPT-18.10 and the imports of CPT-21.2
const MENUS_M1 = cols([
  { title: "Comptoir", bold: true, w: 184, items: [["À propos de Comptoir"], "-", ["Masquer Comptoir", "⌘H"], ["Masquer les autres", "⌥⌘H"], ["Tout afficher"], "-", ["Quitter Comptoir", "⌘Q"]] },
  { title: "Fichier", w: 184, items: [["Exporter les données…"], ["Importer des données…"], "-", ["Fermer la fenêtre", "⌘W"]] },
  { title: "Édition", w: 176, items: [["Annuler", "⌘Z"], ["Rétablir", "⇧⌘Z"], "-", ["Couper", "⌘X"], ["Copier", "⌘C"], ["Coller", "⌘V"], ["Tout sélectionner", "⌘A"]] },
  { title: "Présentation", w: 144, items: [["Plein écran", "⌃⌘F"]] },
  { title: "Fenêtre", w: 132, items: [["Réduire", "⌘M"], ["Zoom"]] },
  { title: "Aide", w: 170, items: [], search: true },
]);
// proposed: docs/design/mac-proposals/index.html, "La barre des menus proposée"
const MENUS_P1 = cols([
  { title: "Comptoir", bold: true, w: 200, items: [["À propos de Comptoir"], ["Rechercher les mises à jour…"], "-", ["Réglages…", "⌘,"], "-", ["Masquer Comptoir", "⌘H"], ["Masquer les autres", "⌥⌘H"], ["Tout afficher"], "-", ["Quitter Comptoir", "⌘Q"]] },
  { title: "Fichier", w: 256, items: [["Nouvelle recette", "⌘N"], ["Nouvel article", "⇧⌘N"], ["Nouvelle fenêtre", "⌥⌘N"], ["Aller à…", "⌘K"], "-", ["Fermer la fenêtre", "⌘W"], "-", ["Exporter les données…"], ["Importer des données…"], "-", ["Imprimer la fiche technique…", "⌘P"]] },
  { title: "Recette", w: 226, items: [["Ajouter un composant", "⇧⌘A"], ["Ajouter une étape", "⇧⌘E"], ["Monter", "⌥⌘↑"], ["Descendre", "⌥⌘↓"], "-", ["Donner un prix sur un canal…"], ["Ajouter un emballage…"]] },
  { title: "Article", w: 250, items: [["Saisir un nouveau prix…", "⌥⌘P", "off"], ["Ajouter une offre…", "⌥⌘O", "off"], ["Retenir cette offre", "", "off"], "-", ["Voir les recettes qui l'utilisent", "", "off"]] },
  { title: "Aide", w: 196, items: [["Aide de Comptoir"], ["Raccourcis clavier", "⌘/"], ["Brancher un assistant…"]], search: true },
]);
const MENUS_P2 = cols([
  { title: "Édition", w: 344, items: [["Annuler la suppression de Crème citron", "⌘Z"], ["Rétablir", "⇧⌘Z"], "-", ["Couper", "⌘X"], ["Copier", "⌘C"], ["Coller", "⌘V"], ["Dupliquer", "⌘D"], ["Supprimer", "⌘⌫"], ["Tout sélectionner", "⌘A"], "-", ["Rechercher", "⌘F"]] },
  { title: "Présentation", w: 300, items: [["Recettes", "⌘1"], ["Achats", "⌘2"], ["Rentabilité", "⌘3"], ["Activité", "⌘4"], "-", ["Fiche technique ou édition", "⌘E"], ["✓ Avec la main d'oeuvre", "⇧⌘L"], ["Marge sur le canal ›"], "-", ["Masquer la barre latérale", "⌃⌘S"], ["Masquer l'inspecteur", "⌥⌘I"], "-", ["Plein écran", "⌃⌘F"]] },
  { title: "Fenêtre", w: 296, items: [["Réduire", "⌘M"], ["Zoom"], "-", ["Afficher l'onglet suivant", "⌃⇥"], ["Fusionner toutes les fenêtres"], "-", ["Tout ramener au premier plan"]] },
], 44);

// the About window, the update offered at start, the data the application cannot open
const about = T("div", { style: { position: "absolute", zIndex: 40, left: "50%", top: 190, width: 280, marginLeft: -140, boxSizing: "border-box", padding: "40px 24px 24px", borderRadius: 16, ...GLASS, display: "flex", flexDirection: "column", alignItems: "center", textAlign: "center", gap: 6 } },
  T("div", { className: "pa-lights", style: { left: 14, top: 14 }, "aria-hidden": "true" }, T("i", {}), T("i", { style: { background: "var(--menu-line)" } }), T("i", { style: { background: "var(--menu-line)" } })),
  appIcon(96), T("b", { style: { fontSize: 15, marginTop: 10 } }, "Comptoir"), T("span", { style: { fontSize: 11, color: "var(--menu-muted)" } }, "Version 0.1.0 (12)"),
  T("span", { style: { fontSize: 11, color: "var(--menu-muted)", marginTop: 10 } }, "© 2026 Exemple"));
const dataRefused = nalert({ top: 230, width: 300, title: "Comptoir ne peut pas ouvrir ses données.", text: "Une version plus récente de Comptoir les a écrites (schéma 9, cette version connaît jusqu'au schéma 7). Mets Comptoir à jour pour les ouvrir.\n\nDossier : ~/Library/Application Support/Comptoir", buttons: [["Quitter", "default"]] });

// the settings, proposed: a window of its own, its panes as the tabs of its toolbar
const TABS = [["Général", "gear"], ["Données", "database"], ["Assistant", null, "bot"], ["Mises à jour", "refresh"]];
const sgroup = (...rows) => T("div", { style: { borderRadius: 10, background: "var(--surface)", boxShadow: "0 0 0 1px var(--line)", display: "flex", flexDirection: "column" } }, rows.map((r, i) => T("div", { style: { display: "flex", alignItems: "center", gap: 12, minHeight: 40, padding: "8px 14px", boxSizing: "border-box", ...(i ? { borderTop: "1px solid var(--line)" } : {}) } }, r)));
const srow = (lab, sub, ...end) => [T("div", { style: { flex: 1, minWidth: 0 } }, T("div", {}, lab), sub ? T("div", { className: "pa-hint", style: { marginTop: 2 } }, sub) : null), ...end];
const toggle = (on) => T("span", { style: { width: 36, height: 20, borderRadius: 10, background: on ? BLUE : "var(--track)", position: "relative", flex: "none" } }, T("i", { style: { position: "absolute", top: 2, left: on ? 18 : 2, width: 16, height: 16, borderRadius: 8, background: "#fff", boxShadow: "0 1px 2px rgba(0,0,0,.3)" } }));
const look = (name, on, bg, fg) => T("div", { style: { display: "flex", flexDirection: "column", alignItems: "center", gap: 6, fontSize: 12 } },
  T("div", { style: { width: 68, height: 44, borderRadius: 8, background: bg, boxShadow: on ? `0 0 0 2px var(--surface), 0 0 0 4px ${BLUE}` : "0 0 0 1px var(--line)", display: "flex", overflow: "hidden" } },
    T("div", { style: { width: 20, background: "#3a1840" } }), T("div", { style: { flex: 1, padding: 6, display: "flex", flexDirection: "column", gap: 4 } }, T("i", { style: { height: 5, width: "70%", borderRadius: 3, background: fg } }), T("i", { style: { height: 5, width: "45%", borderRadius: 3, background: fg } }))),
  T("span", { style: { fontWeight: on ? 600 : 400 } }, name));
const PANES = {
  "Général": [sgroup(srow("Apparence", null, T("div", { style: { display: "flex", gap: 14, padding: "4px 0" } }, look("Automatique", true, "linear-gradient(90deg, #fbf4f1 50%, #1b1220 50%)", "#c9b8c9"), look("Clair", false, "#fbf4f1", "#d9cbd6"), look("Sombre", false, "#1b1220", "#4a3a4e"))))],
  "Données": [sgroup(srow("Dossier des données", "~/Library/Application Support/Comptoir", B("Afficher dans le Finder", { size: "small" }))),
    sgroup(srow("Dernier export", "1er déc. 2026 à 18:04, Comptoir 2026-12-01.comptoir", B("Exporter…", { size: "small" })),
      srow("Importer", "Remplace les données de ce poste", B("Importer…", { size: "small" })))],
  "Assistant": [sgroup(srow("Assistant exemple", "Connecté, dernière demande aujourd'hui à 14:12", T("span", { style: { width: 8, height: 8, borderRadius: 4, background: "var(--status-online)" } }))),
    T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } },
      T("div", { style: { display: "flex", alignItems: "center", justifyContent: "space-between" } }, label("Brancher un assistant"), B("Copier", { size: "small" })),
      T("div", { style: { borderRadius: 10, background: "var(--surface-sunken)", boxShadow: "0 0 0 1px var(--line)", padding: "12px 14px", fontFamily: "ui-monospace, Menlo, monospace", fontSize: 11.5, lineHeight: "17px", whiteSpace: "pre", userSelect: "text" } },
        '"comptoir": {\n  "command": "/Applications/Comptoir.app/Contents/MacOS/comptoir-mcp"\n}'),
      T("span", { className: "pa-hint" }, "Dans la configuration de l'assistant, sous mcpServers.")),
    T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } }, label("IA dans Comptoir"),
      sgroup(srow("Lecture par IA", null, toggle(true)),
        srow("Clé API Anthropic", "Vérifiée aujourd'hui à 9:12, dans le trousseau de ce Mac", B("Remplacer…", { size: "small" }), B("Retirer", { size: "small" })),
        srow("Plafond du mois", "41 lectures en décembre, 0,86 $", tf("10,00 $", { width: 88, align: "end", numeric: true }))),
      T("span", { className: "pa-hint" }, "Part du Mac : la photo ou le texte que tu donnes, les noms de tes articles, le coût d'une recette quand tu la questionnes. Jamais tes marges ni tes charges."))],
  "Mises à jour": [sgroup(srow("Comptoir 0.1.0", "À jour, vérifié aujourd'hui à 09:00", B("Rechercher maintenant", { size: "small" })),
    srow("Rechercher automatiquement", "Une fois par jour, au démarrage", toggle(true)))],
};
const settings = (tab, body = PANES[tab]) => T("div", { style: { position: "absolute", zIndex: 40, left: "50%", top: 96, width: 600, marginLeft: -300, borderRadius: 16, overflow: "hidden", background: "var(--bg)", boxShadow: "var(--shadow-window)" } },
  T("div", { style: { position: "relative", padding: "12px 0 10px", display: "flex", flexDirection: "column", alignItems: "center", gap: 8, background: "var(--surface)", borderBottom: "1px solid var(--line)" } },
    T("div", { className: "pa-lights", style: { left: 14, top: 14 }, "aria-hidden": "true" }, T("i", {}), T("i", {}), T("i", { style: { background: "var(--line-strong)" } })),
    T("b", { style: { fontSize: 13 } }, tab),
    T("div", { style: { display: "flex", gap: 4 } }, TABS.map(([n, g, ic]) => T("div", { style: { width: 84, padding: "5px 0 4px", borderRadius: 8, display: "flex", flexDirection: "column", alignItems: "center", gap: 3, fontSize: 11, ...(n === tab ? { background: "var(--selected)", color: "var(--accent)", fontWeight: 600 } : { color: "var(--muted)" }) } },
      g ? glyph(g, 22) : X("Icon", { name: ic, size: 22 }), n)))),
  T("div", { style: { padding: 24, display: "flex", flexDirection: "column", gap: 16 } }, body));

// the update, proposed for after the redesign (CPT-18.8 offers it by a native dialog until then). Tauri's updater
// answers the version, the current one and the notes of the feed (\`body\`), downloads with its progress, installs
// apart from the download, and leaves the relaunch to the application (v2.tauri.app, "Updater", read on 2026-12-03).
const NOTES = ["Imprimer la fiche technique d'une recette.", "Chercher un article par le nom de son fournisseur.", "Le prix d'une offre à la pièce s'arrondit au centime."];
const pbar = (part) => T("div", { style: { height: 6, borderRadius: 3, background: "var(--track)", overflow: "hidden" } }, T("i", { style: { display: "block", height: "100%", width: part * 100 + "%", borderRadius: 3, background: BLUE } }));
const wbtn = (t, kind) => T("div", { style: { width: kind === "default" ? 180 : 110 } }, nbtn(t, kind));
const updWindow = (state) => T("div", { style: { position: "absolute", zIndex: 40, left: "50%", top: 150, width: 540, marginLeft: -270, borderRadius: 16, overflow: "hidden", background: "var(--surface)", boxShadow: "var(--shadow-window)" } },
  T("div", { style: { position: "relative", height: 28 } }, T("div", { className: "pa-lights", style: { left: 14, top: 10 }, "aria-hidden": "true" }, T("i", {}), T("i", { style: { background: "var(--line-strong)" } }), T("i", { style: { background: "var(--line-strong)" } }))),
  T("div", { style: { display: "flex", gap: 18, padding: "6px 24px 22px" } }, appIcon(64),
    T("div", { style: { flex: 1, minWidth: 0, display: "flex", flexDirection: "column", gap: 12 } },
      T("div", {}, T("b", { style: { fontSize: 15 } }, "Comptoir 0.1.0 est disponible"), T("div", { className: "pa-hint", style: { marginTop: 4 } }, "Tu as la version 0.1.0-rc.2. Tes données restent sur ce Mac.")),
      T("div", { style: { borderRadius: 10, background: "var(--surface-sunken)", boxShadow: "0 0 0 1px var(--line)", padding: "12px 14px", display: "flex", flexDirection: "column", gap: 6 } },
        label("Nouveautés, exemple"), NOTES.map((n) => T("div", { style: { display: "flex", gap: 8 } }, T("span", { className: "pa-muted" }, "•"), T("span", {}, n)))),
      state === "offer" ? T("div", { style: { display: "flex", justifyContent: "flex-end", gap: 8 } }, wbtn("Plus tard"), wbtn("Installer et redémarrer", "default"))
        : T("div", { style: { display: "flex", flexDirection: "column", gap: 6 } }, pbar(state === "install" ? 1 : 0.39),
          T("span", { className: "pa-hint pa-num" }, state === "install" ? "Installation, Comptoir redémarre dans un instant." : "Téléchargement, 7,2 Mo sur 18,4 Mo")))));
// downloaded at start without a word, installed when Comptoir quits or now from the foot of the sidebar
const sideNoStatus = (current) => X("Sidebar", { venue: "Pâtisserie exemple", current, nav: NAV(true) });
const readyCard = T("div", { style: { position: "absolute", zIndex: 40, left: 12, bottom: 12, width: 208, boxSizing: "border-box", padding: "10px 12px", borderRadius: 10, background: "rgba(255,255,255,.1)", color: "#fbf4f1", display: "flex", flexDirection: "column", gap: 8, fontSize: 12 } },
  T("div", { style: { display: "flex", gap: 8, alignItems: "center" } }, glyph("refresh", 14), T("b", {}, "Comptoir 0.1.0 est prêt")),
  T("span", { style: { opacity: 0.75, lineHeight: "16px" } }, "Il s'installe quand tu quittes Comptoir."),
  T("div", { style: { display: "flex", gap: 6 } }, T("span", { style: { padding: "3px 10px", borderRadius: 6, background: "#fbf4f1", color: "#3a1840", fontWeight: 600 } }, "Redémarrer"), T("span", { style: { padding: "3px 10px", borderRadius: 6, boxShadow: "inset 0 0 0 1px rgba(251,244,241,.4)" } }, "Nouveautés")));
const updPaneAvailable = [sgroup(srow("Comptoir 0.1.0 est disponible", "Tu as la 0.1.0-rc.2, vérifié aujourd'hui à 09:00", B("Installer et redémarrer", { size: "small", variant: "primary" }))),
  T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } }, label("Nouveautés, exemple"), sgroup(...NOTES.map((n) => [T("span", {}, n)]))),
  sgroup(srow("Rechercher automatiquement", "Une fois par jour, au démarrage", toggle(true)))];

// the sixteen screens first drawn, which the comparison with B, C and today's version puts side by side
const COMPARED = ["Recettes", "Recette-edition", "Recette-fiche", "Recette-incomplete", "Recettes-vide", "Articles", "Fournisseurs", "Canaux", "Etablissement", "Appareils", "Activite", "Geste-aller-a", "Geste-clic-droit", "Geste-annuler", "Geste-supprimer", "Geste-nouvel-article"];

const D = "/Users/exemple/Documents/";
export const SCREENS = [
  ["Recettes", "Recettes", "Liste", () => scrRec()],
  ["Recette-edition", "Recettes", "Édition", () => scrPage()],
  ["Recette-fiche", "Recettes", "Fiche technique", scrSheet],
  ["Recette-incomplete", "Recettes", "Coût incomplet", scrInc],
  ["Recettes-vide", "Recettes", "Premier lancement", scrEmpty],
  ["Recette-nouvelle", "Recettes", "Nouvelle recette", () => scrRec(newRecipe)],
  ["Recette-composant", "Recettes", "Ajouter un composant", scrAdder],
  ["Recette-composant-creer", "Recettes", "Ajouter un composant inconnu", scrAdderCreate],
  ["Recette-composant-doser", "Recettes", "Doser l'ingrédient créé", scrAdderNew],
  ["Recette-categorie", "Recettes", "Catégorie de la recette", scrCat],
  ["Recette-menu", "Recettes", "Menu de la recette", () => scrPage(recipeMenu)],
  ["Recettes-non-chargees", "Recettes", "Liste non chargée", scrLoadFailed],
  ["Articles", "Achats", "Articles", () => scrArt()],
  ["Fournisseurs", "Achats", "Fournisseurs", scrSup],
  ["Articles-vide", "Achats", "Articles, aucun", scrArtEmpty],
  ["Fournisseurs-vide", "Achats", "Fournisseurs, aucun", scrSupEmpty],
  ["Article-conversions", "Achats", "Conversions de l'article", () => scrArt(conversions)],
  ["Article-prix-corrige", "Achats", "Corriger un prix", () => scrArt(priceFix)],
  ["Article-prix-refuse", "Achats", "Prix refusé sur son champ", scrFieldRefused],
  ["Article-offre", "Achats", "Ajouter une offre", scrOffer],
  ["Article-suppression-refusee", "Achats", "Suppression refusée", () => scrArt(delRefused)],
  ["Fournisseur-nouveau", "Achats", "Nouveau fournisseur", scrSupNew],
  ["Canaux", "Rentabilité", "Canaux", scrChan, "M2"],
  ["Etablissement", "Rentabilité", "Établissement", scrVenue, "M2"],
  ["Appareils", "Rentabilité", "Appareils", scrApp, "M2"],
  ["Activite", "Activité", "Activité en M3, à valider et annuler", scrAct, "M3"],
  ["Activite-M1", "Activité", "Activité en M1, en lecture", scrActM1],
  ["Activite-vide", "Activité", "Activité, rien encore", scrActEmpty],
  ["Geste-aller-a", "Gestes", "Aller à… (⌘K)", () => scrRec(palette)],
  ["Geste-clic-droit", "Gestes", "Clic droit", () => scrRec(ctxMenu)],
  ["Geste-annuler", "Gestes", "Annuler", () => scrPage(undo)],
  ["Geste-supprimer", "Gestes", "Supprimer", () => scrPage(delSheet)],
  ["Geste-nouvel-article", "Gestes", "Nouvel article", () => scrArt(newSheet)],
  ["Menus-M1", "Mac", "Barre des menus, M1", () => menuScreen(MENUS_M1, menuApp())],
  ["Menus-proposes-1", "Mac", "Barre des menus proposée : Fichier, Recette, Article", () => menuScreen(MENUS_P1, menuApp())],
  ["Menus-proposes-2", "Mac", "Barre des menus proposée : Édition, Présentation, Fenêtre", () => menuScreen(MENUS_P2, menuApp())],
  ["A-propos", "Mac", "À propos de Comptoir", () => scrRec(about)],
  ["Export-enregistrer", "Mac", "Exporter : où enregistrer", () => scrRec(savePanel)],
  ["Export-fait", "Mac", "Exporter : fait", () => scrRec(nalert({ title: "Les données sont exportées.", text: "Le fichier est enregistré :\n" + D + "Comptoir 2026-12-03.comptoir", buttons: [["OK", "default"]] }))],
  ["Export-echec", "Mac", "Exporter : échec", () => scrRec(nalert({ title: "L'export des données a échoué.", text: "Le disque du dossier " + D + " est plein.\n\nAucun fichier n'a été écrit.", buttons: [["OK", "default"]] }))],
  ["Import-ouvrir", "Mac", "Importer : choisir le fichier", () => scrRec(openPanel)],
  ["Import-refuse", "Mac", "Importer : fichier refusé", () => scrRec(nalert({ title: "Ce fichier n'a pas été importé.", text: "Ce fichier a été exporté par une version plus récente de Comptoir (format 2, cette version lit jusqu'au format 1). Mets Comptoir à jour pour l'importer.\n\nTes données n'ont pas changé.", buttons: [["OK", "default"]] }))],
  ["Import-confirmer", "Mac", "Importer : remplacer les données", () => scrRec(nalert({ title: "Remplacer les données de ce poste ?", text: "15 articles, 17 recettes et 312 modifications seront remplacés par ceux du fichier. Une copie de ce poste est gardée.", buttons: [["Remplacer", "danger"], ["Annuler", "default"]] }))],
  ["Mise-a-jour", "Mac", "Mise à jour disponible", () => scrRec(nalert({ title: "Une mise à jour est disponible", text: "Comptoir 0.1.0-rc.2 est prêt à être installé. L'application redémarrera.", buttons: [["Installer et redémarrer", "default"], ["Plus tard"]], stack: true }))],
  ["Mise-a-jour-proposee", "Mac", "Mise à jour, proposé : ses nouveautés", () => scrRec(updWindow("offer"))],
  ["Mise-a-jour-telechargement", "Mac", "Mise à jour, proposé : téléchargement", () => scrRec(updWindow("download"))],
  ["Mise-a-jour-installation", "Mac", "Mise à jour, proposé : installation", () => scrRec(updWindow("install"))],
  ["Mise-a-jour-prete", "Mac", "Mise à jour, proposé : prête, en arrière-plan", () => screen({ nav: "rec", toolbar: recipeToolbar, content: recipeGroups, side: sideNoStatus("rec"), over: readyCard })],
  ["Mise-a-jour-echec", "Mac", "Mise à jour : échec", () => scrRec(nalert({ title: "La mise à jour n'a pas pu être installée.", text: "Sa signature n'est pas reconnue.\n\nComptoir et tes données n'ont pas changé.", buttons: [["OK", "default"]] }))],
  ["Mise-a-jour-applications", "Mac", "Mise à jour : hors du dossier Applications", () => scrRec(nalert({ title: "Pour être mis à jour, Comptoir doit être dans le dossier Applications.", text: "Glisse Comptoir dans le dossier Applications, puis ouvre-le depuis là.", buttons: [["Afficher dans le Finder"], ["OK", "default"]], stack: true }))],
  ["Donnees-illisibles", "Mac", "Données illisibles au démarrage", () => desk(dataRefused)],
  ["Reglages-general", "Mac", "Réglages, proposé : Général", () => scrRec(settings("Général"))],
  ["Reglages-donnees", "Mac", "Réglages, proposé : Données", () => scrRec(settings("Données"))],
  ["Reglages-assistant", "Mac", "Réglages, proposé : Assistant", () => scrRec(settings("Assistant"))],
  ["Reglages-mises-a-jour", "Mac", "Réglages, proposé : Mises à jour", () => scrRec(settings("Mises à jour"))],
  ["Reglages-mise-a-jour-disponible", "Mac", "Réglages, proposé : une mise à jour disponible", () => scrRec(settings("Mises à jour", updPaneAvailable))],
];
// the sixteen of the comparison, in their first order: the canvas maps them to B and C by position
export const COMPARED_SCREENS = COMPARED.map((k) => SCREENS.find((s) => s[0] === k));

// ---------- AI inside the application (docs/product/analyses/2026-12-03-ai-in-app.md) ----------
// A proposal to answer, not a decision. The model reads and proposes; the core matches, computes and
// writes only once the person confirms. Each entry: file, title, build, the note beside it, width, height.
const SHEET_X = 232 + 34, SHEET_W = 980;
const paper = (name, lines) => T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } },
  label(name),
  T("div", { style: { padding: 20, borderRadius: 10, border: "1px solid var(--line)", background: "var(--surface-sunken)", fontFamily: "'Bradley Hand', 'Noteworthy', cursive", fontSize: 15, lineHeight: "26px", color: "var(--fg)", transform: "rotate(-0.6deg)" } },
    lines.map((l) => T("div", {}, l))));

const newMenu = X("ContextMenu", { x: 1000, y: 46, items: [{ label: "Recette vide", shortcut: "⌘N" }, "-", { label: "Depuis une photo ou un PDF…", shortcut: "⇧⌘N", highlighted: true }, { label: "Depuis un texte collé…" }] });

const comp = (hue, icon, title, qty, sub, create) => X("ListRow", { hue, icon, badgeSize: 28, title, ...(sub ? { subtitle: sub } : {}), ...(create ? { subtitleTone: "warn" } : {}), value: qty }, create ? X("Tag", { tone: "warn" }, "à créer") : null);
const importSheet = X("Sheet", { x: SHEET_X, width: SHEET_W, hue: "lavender", icon: "camera", title: "Nouvelle recette depuis une photo", text: "Relis avant de créer." },
  X("SheetPart", {}, T("div", { style: { display: "grid", gridTemplateColumns: "280px minmax(0, 1fr)", gap: 28, alignItems: "start" } },
    paper("fiche-cake-citron.jpg", ["Cake citron pavot (2 cakes)", "250 g farine", "200 g sucre", "150 g beurre fondu", "4 oeufs (200 g)", "zestes 2 citrons", "20 g pavot", "", "blanchir oeufs + sucre, zestes", "farine, pavot, puis beurre", "cuire 45 min à 165, four ventilé"]),
    T("div", { style: { display: "flex", flexDirection: "column", gap: 16 } },
      X("FieldGrid", { columns: "2fr 1fr 1fr" }, field("Nom", tf("Cake citron pavot")), field("Catégorie", X("PopUpButton", { fill: true, value: "Biscuits" })), field("Une fournée donne", tf("2 cakes"))),
      T("div", {}, T("div", { className: "pa-label", style: { marginBottom: 8 } }, "Composants, 6"), X("List", {},
        comp("slate", "farine", "Farine T55", "250 g"),
        comp("slate", "sucre", "Sucre semoule", "200 g"),
        comp("gold", "beurre", "Beurre doux 82 %", "150 g"),
        comp("amber", "egg", "Oeufs entiers liquides", "200 g"),
        comp("gold", "citron", "Citron jaune", "2 pièces"),
        comp("slate", "nut", "Graines de pavot", "20 g", null, true))),
      T("div", {}, T("div", { className: "pa-label", style: { marginBottom: 8 } }, "Étapes, 3"), X("Lines", {},
        X("Line", { label: "Blanchir les oeufs et le sucre, ajouter les zestes", value: "Travail 10 min" }),
        X("Line", { label: "Incorporer la farine et le pavot, puis le beurre fondu", value: "Travail 10 min" }),
        X("Line", { label: "Cuire à 165 °C", value: "Four ventilé 45 min" })))))),
  X("Actions", {}, B("Annuler"), B("Créer la recette", { variant: "primary" })));

const line = (hue, icon, title, sub, end, tone) => X("ListRow", { hue, icon, badgeSize: 28, title, subtitle: sub, ...(tone ? { subtitleTone: tone } : {}) }, end, X("IconButton", { icon: "x", label: "Laisser cette ligne" }));
const invoiceSheet = X("Sheet", { x: SHEET_X, width: SHEET_W, hue: "slate", icon: "receipt", title: "Lire une facture", text: "Facture EX-2041 du 28 nov. 2026, 5 lignes." },
  X("SheetPart", {}, X("FieldGrid", { columns: "1fr 1fr 2fr" }, field("Fournisseur", X("PopUpButton", { fill: true, value: "Laiterie exemple" })), field("Prix valables à partir du", tf("28 nov. 2026", { numeric: true })), T("div"))),
  X("SheetPart", { divided: true, label: "Lignes de la facture" }, X("List", {},
    line("gold", "beurre", "Beurre doux 82 %", "« BEURRE DX 82% PLQ 1KG X10 »", X("Change", { before: "9,40 €", after: "9,60 €", tone: "bad" })),
    line("blue", "creme", "Crème liquide 35 %", "« CREME LIQ 35% UHT 1L X6 »", X("Change", { before: "4,05 €", after: "4,15 €", tone: "bad" })),
    line("blue", "milk", "Lait entier", "« LAIT ENTIER 1L X12 »", X("Rate", {}, "inchangé")),
    line("blue", "creme", "Mascarpone 40 %", "« MASCARPONE 500G X4 »", T("span", { className: "pa-change" }, X("Tag", { tone: "warn" }, "à créer"), T("b", { className: "pa-num" }, "6,80 € / kg"))),
    X("ListRow", { hue: "grey", icon: "truck", badgeSize: 28, title: "Participation livraison", subtitle: "« PARTICIPATION LIVRAISON »" }, X("Rate", {}, "laissée")))),
  X("Actions", {}, B("Annuler"), B("Enregistrer 3 prix", { variant: "primary" })));
const scrSupInvoice = () => screen({ nav: "ach", item: "sup",
  toolbar: X("Toolbar", { title: "Fournisseurs", subtitle: "6 fournisseurs" }, X("SearchField", { placeholder: "Chercher un fournisseur", shortcut: "⌘F" }), B("Lire une facture…", { icon: "receipt" }), B("Nouveau fournisseur", { variant: "primary", icon: "plus" })),
  content: X("List", {}, SUPS.map((s, i) => X("ListRow", { hue: "slate", icon: "truck", title: s[0], subtitle: s[1] || "Sans note", ...(i === 0 ? { selected: true } : {}) }, X("Rate", {}, `${s[2]} offre${s[2] > 1 ? "s" : ""}`)))),
  over: invoiceSheet });

const stepsSheet = X("Sheet", { x: SHEET_X, width: SHEET_W, hue: "lavender", icon: "list-ordered", title: "Mettre en étapes", text: "Relis avant d'ajouter." },
  X("SheetPart", {}, T("div", { style: { display: "grid", gridTemplateColumns: "280px minmax(0, 1fr)", gap: 28, alignItems: "start" } },
    T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } }, label("Ce que tu as tapé"), X("Panel", {}, X("Text", {}, "abaisser la pâte sucrée 2,5 mm, 10 min au froid. foncer les cercles de 8. cuire à blanc 25 min four ventilé 160. garnir de crème citron à ras. 2 h au froid. pocher la meringue et chalumeau"))),
    X("List", {},
      X("StepRow", { number: 1, text: "Abaisser la pâte sucrée à 2,5 mm et la laisser reposer 10 minutes au froid. Foncer les cercles de 8 cm.", tags: [{ icon: "hand", label: "Travail 15 min" }, { icon: "snowflake", label: "Repos 10 min" }] }),
      X("StepRow", { number: 2, text: "Cuire à blanc à 160 °C.", tags: [{ icon: "flame", label: "Four ventilé 25 min" }] }),
      X("StepRow", { number: 3, text: "Garnir chaque fond de crème citron, à ras bord.", tags: [{ label: "Ajouter un temps", tone: "outline" }] }),
      X("StepRow", { number: 4, text: "Laisser prendre au froid.", tags: [{ icon: "snowflake", label: "Repos 2 h" }] }),
      X("StepRow", { number: 5, text: "Pocher la meringue et la colorer au chalumeau.", tags: [{ tone: "warn", icon: "triangle-alert", label: "« Chalumeau », relié à aucun appareil" }] })))),
  X("Actions", {}, B("Annuler"), B("Ajouter à la suite"), B("Remplacer les 6 étapes", { variant: "primary" })));

const sentence = X("CommandPalette", { query: "le beurre passe à 9,60 chez laiterie exemple", hints: ["⏎ pour le faire", "⌘Z pour l'annuler"], groups: [
  { title: "Ce que j'ai compris", items: [{ icon: "sparkles", label: "Nouveau prix : Beurre doux 82 %", detail: "9,60 € le kg chez Laiterie exemple", shortcut: "⏎", highlighted: true }] },
  { title: "Articles", items: [{ hue: "gold", icon: "beurre", label: "Beurre doux 82 %", detail: "Ouvrir" }] },
  { title: "Fournisseurs", items: [{ hue: "slate", icon: "truck", label: "Laiterie exemple", detail: "Ouvrir" }] },
] });
const question = X("CommandPalette", { query: "quelles recettes sont sous 30 % au marché", hints: ["⏎ pour voir la liste"], groups: [
  { title: "Ce que j'ai compris", items: [{ icon: "sparkles", label: "Recettes vendues au Marché, taux de marque sous 30 %", detail: "2 recettes", shortcut: "⏎", highlighted: true }] },
  { title: "Recettes", items: [{ hue: "copper", icon: "paris-brest", label: "Paris-brest individuel", detail: "11,9 % au Marché" }, { hue: "gold", icon: "tartelette", label: "Tartelette citron meringuée", detail: "27,4 % au Marché" }] },
] });

const scrActIa = () => screen({ nav: "act",
  toolbar: X("Toolbar", { title: "Activité", subtitle: "Ce qui a changé, du plus récent au plus ancien" }, X("Segmented", { items: ["Tout", "Ce poste", "Assistant exemple", "Système"], label: "Qui" }), X("SearchField", { placeholder: "Chercher", shortcut: "⌘F", width: 160 })),
  content: [
    sec("Aujourd'hui", "", X("List", {},
      ev("slate", "user", "Ce poste", "a créé la recette", "Cake citron pavot", "Depuis une photo.", "15:02", true),
      ev("slate", "user", "Ce poste", "a ajouté 3 prix de", "Laiterie exemple", "Depuis la facture EX-2041.", "14:40"),
      ev("blue", "bot", "Assistant exemple", "a ajouté un prix à", "Farine T55", "Minoterie exemple, 0,92 € devient 0,98 € le kg.", "14:12"),
      ev("slate", "user", "Ce poste", "a modifié", "Tartelette citron meringuée", "Crème citron : 550 g devient 600 g.", "11:32"))),
  ],
  inspector: [
    X("InspectorHeader", { hue: "amber", icon: "cake", title: "Cake citron pavot", subtitle: "Créée par ce poste aujourd'hui à 15:02" }),
    isec("D'où elle vient", "", X("Lines", {},
      X("Line", { label: "Source", value: "fiche-cake-citron.jpg" }),
      X("Line", { label: "Corrigé avant de créer", value: "1 quantité" }))),
  ] });

const textSheet = X("Sheet", { x: SHEET_X, width: SHEET_W, hue: "lavender", icon: "clipboard-paste", title: "Nouvelle recette depuis un texte", text: "Relis avant de créer." },
  X("SheetPart", {}, T("div", { style: { display: "grid", gridTemplateColumns: "280px minmax(0, 1fr)", gap: 28, alignItems: "start" } },
    T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } }, label("Texte collé"), X("Panel", {}, X("Text", {}, "Sablés citron, pour 30 pièces. 200 g de farine, 120 g de beurre froid, 80 g de sucre, le zeste d'un citron, une pincée de fleur de sel. Sabler farine et beurre, ajouter sucre et zeste, former un boudin. 1 h au frigo. Détailler, cuire 14 min à 160 °C chaleur tournante."))),
    T("div", { style: { display: "flex", flexDirection: "column", gap: 16 } },
      X("FieldGrid", { columns: "2fr 1fr 1fr" }, field("Nom", tf("Sablé citron")), field("Catégorie", X("PopUpButton", { fill: true, value: "Biscuits" })), field("Une fournée donne", tf("30 pièces"))),
      T("div", {}, T("div", { className: "pa-label", style: { marginBottom: 8 } }, "Composants, 5"), X("List", {},
        comp("slate", "farine", "Farine T55", "200 g"),
        comp("gold", "beurre", "Beurre doux 82 %", "120 g"),
        comp("slate", "sucre", "Sucre semoule", "80 g"),
        comp("gold", "citron", "Citron jaune", "1 pièce"),
        comp("slate", "sucre", "Fleur de sel", "2 g", null, true))),
      T("div", {}, T("div", { className: "pa-label", style: { marginBottom: 8 } }, "Étapes, 4"), X("Lines", {},
        X("Line", { label: "Sabler la farine et le beurre froid", value: "Travail 5 min" }),
        X("Line", { label: "Ajouter le sucre et le zeste, former un boudin", value: "Travail 10 min" }),
        X("Line", { label: "Laisser durcir au froid", value: "Repos 1 h" }),
        X("Line", { label: "Détailler et cuire à 160 °C", value: "Four ventilé 14 min" })))))),
  X("Actions", {}, B("Annuler"), B("Créer la recette", { variant: "primary" })));

const point = (hue, icon, title, sub, fix) => X("ListRow", { hue, icon, badgeSize: 28, title, subtitle: sub, subtitleTone: "warn" }, B(fix, { size: "small" }), X("IconButton", { icon: "x", label: "Ignorer" }));
const reviewSheet = X("Sheet", { x: SHEET_X, width: SHEET_W, hue: "lavender", icon: "shield-check", title: "Relecture", text: "4 points." },
  X("SheetPart", {}, X("List", {},
    point("grey", "hand", "Étape 6", "Zester 12 tartelettes, sans temps de travail", "Ajouter Travail 5 min"),
    point("grey", "snowflake", "Étape 4", "« 2 h au froid » sans temps de repos", "Ajouter Repos 2 h"),
    point("green", "citron", "Citron vert", "Rendement de 100 %, sans perte", "Passer à 90 %"),
    point("grey", "file-text", "Étape 5", "« merinque »", "Corriger"))),
  X("Actions", {}, B("Fermer"), B("Tout appliquer", { variant: "primary" })));

const OLD = ["abaisser pate 2,5 mm 10 min froid, détailler 12 disques foncer cercles 8 cm",
  "cuire a blanc 160 ventilé, decercler",
  "creme citron detendue, garnir a ras, lisser",
  "au froid 4°",
  "meringue douille st honoré + chalumeau",
  "zeste citron vert au service"];
const rewriteSheet = X("Sheet", { x: SHEET_X, width: SHEET_W, hue: "lavender", icon: "pencil", title: "Réécrire les étapes", text: "Relis avant de remplacer." },
  X("SheetPart", {}, X("List", {}, STEPS.slice(0, 5).map((s, i) =>
    X("StepRow", { number: i + 1, text: s[0] }, T("div", { style: { textDecoration: "line-through", color: "var(--fg-muted)", fontSize: 13 } }, OLD[i]))))),
  X("Actions", {}, B("Annuler"), B("Remplacer les 5 étapes", { variant: "primary" })));

const allergen = (hue, icon, title, tags, check) => X("ListRow", { hue, icon, badgeSize: 28, title },
  T("span", { style: { display: "flex", gap: 6 } }, tags.length ? tags.map((t) => X("Tag", {}, t)) : X("Rate", {}, "aucun"), check ? X("Tag", { tone: "warn" }, "à vérifier") : null));
const allergenSheet = X("Sheet", { x: SHEET_X, width: SHEET_W, hue: "lavender", icon: "shield-check", title: "Allergènes proposés", text: "Vérifie sur les étiquettes." },
  X("SheetPart", {}, X("List", {},
    allergen("gold", "beurre", "Beurre doux 82 %", ["Lait"]),
    allergen("blue", "creme", "Crème liquide 35 %", ["Lait"]),
    allergen("slate", "farine", "Farine T55", ["Gluten"]),
    allergen("amber", "egg", "Oeufs entiers liquides", ["Oeufs"]),
    allergen("amber", "nut", "Poudre d'amande", ["Fruits à coque"]),
    allergen("green", "pistache", "Pistache émondée", ["Fruits à coque"]),
    allergen("copper", "chocolat", "Chocolat noir 64 %", ["Lait", "Soja"], true),
    allergen("blue", "milk", "Lait entier", ["Lait"]),
    allergen("slate", "sucre", "Sucre semoule", []))),
  X("Actions", {}, B("Annuler"), B("Enregistrer", { variant: "primary" })));

// a supplier's label read into the article: what it holds, its allergens and traces, its pack, its values
export const labelPhoto = T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } }, label("etiquette-chocolat.jpg"),
  T("div", { style: { padding: "16px 18px", borderRadius: 10, border: "1px solid var(--line)", background: "#f7f1e8", color: "#2a1d14", fontSize: 11.5, lineHeight: "16px", transform: "rotate(-0.8deg)", display: "flex", flexDirection: "column", gap: 8 } },
    T("b", { style: { fontSize: 14, letterSpacing: ".02em" } }, "CHOCOLAT NOIR 64 % CACAO"), T("span", {}, "Pistoles de couverture, sac de 5 kg. Chocolatier exemple."),
    T("span", {}, T("b", {}, "Ingrédients : "), "fèves de cacao, sucre, beurre de cacao, matière grasse de ", T("b", {}, "lait"), ", émulsifiant : lécithine de ", T("b", {}, "soja"), ", extrait naturel de vanille. Peut contenir des traces de ", T("b", {}, "fruits à coque"), "."),
    T("span", {}, "Valeurs nutritionnelles pour 100 g : énergie 2 350 kJ / 565 kcal ; matières grasses 41 g dont acides gras saturés 25 g ; glucides 38 g dont sucres 34 g ; protéines 8,1 g ; sel 0,02 g."),
    T("span", { style: { opacity: 0.7 } }, "À conserver entre 14 et 18 °C. Lot 2611-B.")));
const readChip = (icon, name) => X("Chip", { hue: "amber", icon, selected: true }, name);
const labelSheet = X("Sheet", { x: SHEET_X, width: SHEET_W, hue: "copper", icon: "chocolat", title: "Lire l'étiquette", text: "Chocolat noir 64 %. Relis avant d'enregistrer." },
  X("SheetPart", {}, T("div", { style: { display: "grid", gridTemplateColumns: "300px minmax(0, 1fr)", gap: 28, alignItems: "start" } }, labelPhoto,
    T("div", { style: { display: "flex", flexDirection: "column", gap: 16 } },
      field("Composition", X("Text", {}, "Fèves de cacao, sucre, beurre de cacao, matière grasse de lait, lécithine de soja, extrait naturel de vanille.")),
      X("FieldGrid", { columns: "1fr 1fr" },
        field("Allergènes", T("div", { style: { display: "flex", gap: 6, flexWrap: "wrap" } }, readChip("bean", "Soja"), readChip("milk", "Lait"))),
        field("Traces possibles", T("div", { style: { display: "flex", gap: 6, flexWrap: "wrap" } }, readChip("nut", "Fruits à coque")))),
      X("FieldGrid", { columns: "2fr 1fr" }, field("Marque", tf("Chocolatier exemple")), field("Poids net", tf("5 kg", { numeric: true }))),
      T("div", {}, T("div", { className: "pa-label", style: { marginBottom: 8 } }, "Pour 100 g"), X("Lines", {},
        X("Line", { label: "Énergie", value: "565 kcal" }), X("Line", { label: "Matières grasses", detail: "dont saturées 25 g", value: "41 g" }),
        X("Line", { label: "Glucides", detail: "dont sucres 34 g", value: "38 g" }), X("Line", { label: "Protéines", value: "8,1 g" }), X("Line", { label: "Sel", value: "0,02 g" })))))),
  X("Actions", {}, B("Annuler"), B("Enregistrer sur l'article", { variant: "primary" })));

export const askToolbar = X("Toolbar", { history: true, title: "Tartelette citron meringuée", subtitle: "Tartes et flans, 12 pièces par fournée, vendue sur 3 canaux", hue: "gold", icon: "tartelette" },
  B("Demander", { icon: "sparkles", pressed: true }), ...recipeActions(1));
const askField = (q) => tf(q, { focused: true, width: "100%" });
const scrAsk = (inspector) => screen({ nav: "rec", item: "tar", toolbar: askToolbar,
  content: [sec("Composants", "5", compList(COMP)), channels, sec("Étapes", "6", stepList(STEPS, -1))], inspector });
const askReplace = [
  isec("Demander", "", askField("Par quoi remplacer le citron vert ?"),
    T("p", { className: "pa-isec-text", style: { marginTop: 12 } }, "Le zeste de citron jaune, plus doux, garde la même note.")),
  isec("Proposition", "", X("List", {},
    X("ListRow", { hue: "gold", icon: "citron", badgeSize: 28, title: "Citron jaune", subtitle: "1 pièce, au lieu du citron vert" })),
    X("Lines", {}, X("Line", { label: "Par pièce" }, X("Change", { before: "3,74 €", after: "3,73 €", tone: "good" }))),
    T("div", { style: { display: "flex", flexDirection: "column", gap: 8, marginTop: 12 } },
      B("Remplacer dans cette recette", { variant: "primary" }), B("Créer une variante"))),
];
const askCost = [
  isec("Demander", "", askField("Comment baisser le coût de cette recette ?"),
    T("p", { className: "pa-isec-text", style: { marginTop: 12 } }, "Surtout le temps : 1 h 12 par fournée fait 2,90 € des 3,74 €. La crème citron fait les deux tiers de la matière."),
    T("div", { style: { display: "flex", flexWrap: "wrap", gap: 6, marginTop: 12 } }, X("Chip", {}, "Qu'est-ce qui me coûte cher ?"), X("Chip", {}, "Et au marché ?"))),
  isec("Ce que dit Comptoir", "par pièce", X("Lines", {},
    X("Line", { swatch: "seg-2", label: "Main d'oeuvre", detail: "53,5 %", value: "2,00 €", tight: true }),
    X("Line", { swatch: "seg-4", label: "Part de l'atelier", detail: "24,1 %", value: "0,90 €", tight: true }),
    X("Line", { swatch: "seg-1", label: "Matière", detail: "21,4 %", value: "0,80 €", tight: true }),
    X("Line", { swatch: "seg-3", label: "Énergie", detail: "1,1 %", value: "0,04 €", tight: true }))),
  isec("Pistes", "", X("List", {},
    X("ListRow", { hue: "gold", icon: "beurre", badgeSize: 28, title: "Beurre à 8,90 €", subtitle: "Grossiste exemple" }, B("Retenir", { size: "small" })),
    X("ListRow", { hue: "grey", icon: "layers", badgeSize: 28, title: "Fournée de 24", subtitle: "Même pochage" }, B("Essayer", { size: "small" })))),
];

export const AI_SCREENS = [
  ["IA-reglages", "Réglages, Assistant", () => scrRec(settings("Assistant")), "Les Réglages (⌘,), onglet Assistant : le connecteur MCP, puis l'IA dans Comptoir.\n\nDésactivée par défaut. Pour l'activer : ta clé API Anthropic, collée une fois. Comptoir la range dans le trousseau du Mac et ne la montre plus en entier.\n\nUn compte du mois et un plafond, faits par le cœur. Aucun modèle n'est nommé : le choix est fait par Comptoir.\n\nSans clé ou sans réseau, les boutons d'IA restent grisés, avec une phrase qui dit pourquoi.", 1280, 800],
  ["IA-nouvelle-recette-menu", "Nouvelle recette, trois façons", () => scrRec(newMenu), "« Nouvelle recette » s'ouvre sur un menu : vide comme aujourd'hui, depuis une photo ou un PDF, depuis un texte collé (IA-recette-texte).\n\nOn peut aussi déposer une photo sur la liste des recettes.", 1280, 800],
  ["IA-recette-photo", "Recette depuis une photo", () => scrRec(importSheet), "Usage 1, le premier recommandé.\n\nLa photo à gauche, ce qui en est lu à droite. Le cœur rattache chaque ligne à un article existant ; ce qu'il ne trouve pas est « à créer », en orange.\n\nAucun prix ne vient de la photo : les coûts viennent de tes offres.\n\nCoût : environ 3 centimes. La photo part chez Anthropic et n'est pas gardée par Comptoir.", 1280, 800],
  ["IA-facture", "Facture en prix", scrSupInvoice, "Usage 2, le moyen du M5.\n\nChaque ligne de la facture devient un prix daté d'une offre de ce fournisseur. Ce qui n'est pas un article (la livraison) est laissé de côté. Une croix retire une ligne.\n\nL'offre retenue ne bouge pas : tu choisis toujours toi-même.\n\nCoût : 2 à 4 centimes la page.", 1280, 800],
  ["IA-etapes", "Mettre en étapes", () => scrPage(stepsSheet), "Usage 3.\n\nUn texte tapé vite, ou dicté au plan de travail, devient des étapes avec leurs temps. L'IA n'invente pas de durée : l'étape 3 reste « Ajouter un temps ».\n\nUn appareil inconnu reste à relier, avec le même avertissement qu'aujourd'hui.\n\nCoût : une fraction de centime.", 1280, 800],
  ["IA-palette-action", "La palette comprend une phrase", () => scrRec(sentence), "Usage 4.\n\n⌘K, une phrase. La première ligne dit en entier ce qui va se faire ; ⏎ le fait, par la même commande qu'à la main, et ⌘Z le défait.\n\nLa recherche habituelle reste dessous et marche sans réseau.", 1280, 800],
  ["IA-palette-question", "La palette répond par une liste", () => scrRec(question), "Une question devient un filtre. L'IA ne lit pas tes marges : elle traduit la phrase, et c'est Comptoir qui trouve les recettes et écrit les taux.", 1280, 800],
  ["IA-activite", "Activité, d'où vient un changement", scrActIa, "Le journal garde la personne qui a confirmé (« Ce poste ») et dit d'où vient le contenu : une photo, une facture.\n\nL'« Assistant exemple » reste l'acteur du connecteur MCP, qui écrit sans feuille.", 1280, 800],
  ["IA-recette-texte", "Recette depuis un texte", () => scrRec(textSheet), "Une recette collée depuis un mail, une note ou un site devient une recette entière : nom, fournée, composants, étapes et leurs temps.\n\nComme pour la photo : le cœur rattache chaque ligne à un article, ce qu'il ne trouve pas est « à créer ».\n\nCoût : une fraction de centime. Le texte part chez Anthropic.", 1280, 800],
  ["IA-relire", "Relire une recette", () => scrPage(reviewSheet), "Dans le menu Plus d'une recette, « Relire ».\n\nDes points, pas des réécritures : une étape sans temps, un repos sans temps, une perte qui semble oubliée, une faute. Chacun a son correctif, fait par la commande habituelle ; une croix l'ignore.\n\nL'IA ne juge ni le coût ni la marge.", 1280, 800],
  ["IA-reecrire", "Réécrire les étapes", () => scrPage(rewriteSheet), "Les étapes tapées vite, réécrites en phrases de fiche technique. L'ancien texte reste barré dessous.\n\nLes temps, appareils et repos ne bougent pas : seul le texte change. ⌘Z remet l'ancien.", 1280, 800],
  ["IA-allergenes", "Allergènes proposés", () => scrArt(allergenSheet), "Depuis Articles, pour les articles sans allergènes saisis. La liste est celle des 14 allergènes réglementaires.\n\nUne proposition, jamais une vérité : l'étiquette du fournisseur fait foi. « À vérifier » quand le produit varie selon la marque.\n\nLes recettes en héritent par le cœur, pas par l'IA.", 1280, 800],
  ["IA-etiquette", "Lire une étiquette", () => scrArt(labelSheet), "Depuis un article, « Lire l'étiquette… » : une photo de l'étiquette du produit ou du fournisseur.\n\nCe qu'elle dit remplit l'article : la composition, les allergènes et les traces (gras sur l'étiquette, donc lus sans deviner), la marque et le poids net, les valeurs pour 100 g. Rien n'est enregistré sans ta relecture, et l'étiquette reste la source citée dans « D'après ».\n\nLes valeurs pour 100 g servent la fiche et l'étiquette du jalon AL.", 1280, 800],
  ["IA-demander-remplacer", "Demander : remplacer un ingrédient", () => scrAsk(askReplace), "« Demander » ouvre un panneau à la place du coût, sur une recette.\n\nUne question, une réponse courte et une proposition. Le coût après remplacement est calculé par Comptoir, pas par l'IA.\n\nRemplacer dans la recette, ou créer une variante qui garde l'originale.", 1280, 800],
  ["IA-demander-cout", "Demander : le coût", () => scrAsk(askCost), "L'IA ne calcule rien : elle reçoit les chiffres du cœur (la décomposition, les offres des autres fournisseurs) et dit où regarder.\n\nChaque piste a son geste : retenir l'offre moins chère, essayer une fournée de 24 en variante. Les chiffres affichés viennent tous de Comptoir.\n\nCe qui part du Mac pour ces questions : la recette et ses coûts. Ça se dit dans les Réglages.", 1280, 800],
];

// the helpers and the example data, for the screens of the later milestones (screens-*.mjs)
export { CAT, RICON, AICON, WATCH, REC, pct, tone, NAV, sidebar, screen, B, sec, isec, label, field, tf, recipeToolbar, card, group, recipeGroups, scrRec, recipeActions, tartToolbar, COMP, compRow, compList, STEPS, stepEditor, stepList, CHAN, channels, costPanel, scrPage, scrSheet, scrInc, scrEmpty, ART, TYP, artTable, artInspector, artToolbar, scrArt, SUPS, scrSup, PROD, scrChan, CHG, figureHead, scrVenue, APP, scrApp, ev, scrAct, palette, ctxMenu, undo, delSheet, newSheet, pop, popHead, refused, newRecipe, prop, adderList, adderPage, scrAdder, scrAdderNew, scrAdderCreate, HUES, catRow, swatch, catPop, scrCat, recipeMenu, unitField, conversions, priceFix, artHead, offerForm, scrOffer, USES, delRefused, priceRefused, newSupplier, supToolbar, scrSupNew, emptySide, scrArtEmpty, scrSupEmpty, actToolbar, ACTORS, scrActM1, scrActEmpty, scrLoadFailed, scrFieldRefused, WALL, desk, GLYPH, glyph, ZIG, appIcon, BLUE, nbtn, GLASS, nalert, nfield, npop, nrow, nsheet, savePanel, FAV, FILES, openPanel, mItem, MBY, menuScreen, menuApp, cols, MENUS_M1, MENUS_P1, MENUS_P2, about, dataRefused, TABS, sgroup, srow, toggle, look, PANES, settings, D };
