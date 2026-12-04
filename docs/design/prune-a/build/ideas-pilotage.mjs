// Ideas of the catalogue no milestone carries yet, drawn to judge them. Rows: [key, idea, title, build, family].
// Family "Coûts et pilotage". Where each lives: a drink is a recipe of a category "Boissons" (Recettes); a set
// menu is a product of the area Rentabilité (item "Formules"); two versions and the real times sit on a recipe's
// page; real sales, the till and the real cash extend the forecast of M4 (area Prévisionnel, item "Ventes réelles"
// and the Trésorerie item with a plan and a real view). Figures agree with the reference and M4: 1 035 € of fixed
// charges, 20 € de l'heure, 9 € de l'heure d'atelier, the Tartelette at 3,74 € and 40,3 % on Salon de thé.
import { X, T, NAV, screen, B, sec, isec, field, tf, label, STEPS, pct, tone } from "./screens.mjs";

const FAM = "Coûts et pilotage";
const num = (t, props = {}) => T("span", { className: "pa-num", ...props }, t);
const fmt = (n) => (n < 0 ? "− " : "") + String(Math.abs(n)).replace(/\B(?=(\d{3})+(?!\d))/g, " ");
const signed = (n) => (n < 0 ? "− " : "+ ") + String(Math.abs(n)).replace(/\B(?=(\d{3})+(?!\d))/g, " ");

// ---------- the frame: the reference's sidebar with what these ideas add ----------
// Recettes gets a category "Boissons", Rentabilité an item "Formules", and the area Prévisionnel of M4 an item
// "Ventes réelles".
const PREV_ITEMS = [{ id: "mois", label: "Mois type" }, { id: "vol", label: "Volumes", count: 11 }, { id: "annee", label: "L'année" }, { id: "treso", label: "Trésorerie" }, { id: "reel", label: "Ventes réelles" }, { id: "scen", label: "Scénarios", count: 3 }];
const navIdeas = () => {
  const nav = NAV(true).map((g) => ({ ...g, items: g.items ? [...g.items] : undefined }));
  const rec = nav.find((g) => g.id === "rec");
  rec.items.splice(rec.items.length - 1, 0, { id: "boi", label: "Boissons", count: 4, hue: "green" });
  nav.find((g) => g.id === "ren").items.splice(1, 0, { id: "form", label: "Formules", count: 2 });
  nav.splice(nav.length - 1, 0, { id: "prev", label: "Prévisionnel", icon: "coins", items: PREV_ITEMS });
  return nav;
};
const side = (current, item, nav = navIdeas()) => X("Sidebar", { venue: "Pâtisserie exemple", current, ...(item ? { currentItem: item } : {}), nav, status: "Assistant exemple connecté", statusDetail: "par le serveur MCP local" });
// The sidebar of M2: Recettes with its category "Boissons", nothing of the later ideas.
const navM2 = () => {
  const nav = NAV(true).map((g) => ({ ...g, items: g.items ? [...g.items] : undefined }));
  const rec = nav.find((g) => g.id === "rec");
  rec.items.splice(rec.items.length - 1, 0, { id: "boi", label: "Boissons", count: 4, hue: "green" });
  return nav;
};
const bar = (title, subtitle, ...actions) => X("Toolbar", { title, subtitle }, ...actions);

// ---------- Coût d'une tasse: a drink is a recipe of one cup ----------
// [name, icon, cost a cup, rate on Salon de thé]
const DRINKS = [["Thé vert sencha", "tasse-the", "0,66 €", 83.9], ["Café crème", "coffee", "1,09 €", 65.7], ["Chocolat chaud", "chocolat-chaud", "1,63 €", 57.3], ["Matcha latte", "matcha", "1,60 €", 64.8]];
const drinkCard = (d) => X("RecipeCard", { hue: "green", icon: d[1], name: d[0], batch: "1 tasse", cost: d[2], unit: "tasse", rate: pct(d[3]), tone: tone(d[3], 40), margin: d[3], target: 40 });
const scrDrinks = (nav) => screen({ side: side("rec", "boi", nav),
  toolbar: X("Toolbar", { title: "Boissons", subtitle: "4 recettes d'une tasse" },
    X("PopUpButton", { label: "Marge sur", value: "Salon de thé" }), X("SearchField", { placeholder: "Chercher une recette", shortcut: "⌘F" }), B("Nouvelle recette", { variant: "primary", icon: "plus" })),
  content: [
    X("Section", {}, X("SectionHeader", { hue: "green", icon: "tasse-the", title: "Boissons", meta: "4 recettes" }), X("CardGrid", {}, DRINKS.map(drinkCard))),
    sec("Ce qu'il y a dans une tasse", "", X("Table", {
      columns: ["Boisson", { label: "Matière", align: "end" }, { label: "Travail", align: "end" }, { label: "Coût complet", align: "end" }, { label: "Prix TTC", align: "end" }, { label: "Taux de marque", align: "end" }],
      rows: [
        ["Thé vert sencha", "tasse-the", "4 g de feuilles, 1 sucre", "0,16 €", "1 min", "0,66 €", "4,50 €", 83.9],
        ["Café crème", "coffee", "8 g de café, 12 cl de lait", "0,32 €", "1 min 30", "1,09 €", "3,50 €", 65.7],
        ["Chocolat chaud", "chocolat-chaud", "25 g de chocolat, 20 cl de lait", "0,61 €", "2 min", "1,63 €", "4,20 €", 57.3],
        ["Matcha latte", "matcha", "3 g de matcha, 20 cl de lait", "0,59 €", "2 min", "1,60 €", "5,00 €", 64.8],
      ].map((r) => ({ cells: [{ name: { hue: "green", icon: r[1], title: r[0], subtitle: r[2] } }, { text: r[3] }, { text: r[4], tone: "muted" }, { text: r[5] }, { text: r[6] }, { figure: pct(r[7]), tone: tone(r[7], 40) }] })) })),
  ] });

const drinkRow = (title, sub, hue, icon, qty, value, extra) => X("ListRow", { hue, icon, title, subtitle: sub, ...(value ? { value } : {}) },
  extra, X("Stepper", { value: qty }), X("IconButton", { icon: "trash-2", label: "Retirer " + title }));
const scrCup = (nav) => screen({ side: side("rec", "boi", nav),
  toolbar: X("Toolbar", { history: true, title: "Thé vert sencha", subtitle: "Boissons, 1 tasse par fournée, vendue sur 2 canaux", hue: "green", icon: "tasse-the" },
    X("Segmented", { items: ["Fiche technique", "Édition"], selected: 1, label: "Vue" }), X("ToolbarSeparator"), X("IconButton", { icon: "ellipsis", label: "Plus", variant: "default" })),
  content: [
    sec("Composants", "3", X("List", {},
      drinkRow("Thé vert en vrac", "Article revendu tel quel", "green", "the", "4 g", "0,15 €"),
      drinkRow("Sucre semoule", "Ingrédient, 1 morceau", "slate", "sucre", "5 g", "0,01 €"),
      drinkRow("Lait entier", "Ingrédient, sur demande, hors coût", "blue", "milk", "2 cl", "0,02 €"),
      X("ListAddRow", { icon: "search", shortcut: "⇧⌘A" }, "Ajouter un article ou une recette"))),
    sec("Par canal", "prix saisis TTC, marge et taux de marque hors taxes", X("ChannelGrid", {},
      X("ChannelCard", { hue: "copper", icon: "coffee", name: "Salon de thé", target: "Objectif 40 %", price: "4,50 €", lines: [["TVA", "10 %"], ["Prix hors taxes", "4,09 €"], ["Coût de la recette", "0,66 €"], ["Emballage", "aucun"], ["Forfait du canal", "aucun"]], total: "0,66 €", margin: "3,43 €", rate: "83,9 %", rateValue: 83.9, targetValue: 40, tone: "good", note: "La tasse est dans les charges fixes." }),
      X("ChannelCard", { hue: "green", icon: "store", name: "Marché", target: "Objectif 35 %", price: "3,50 €", lines: [["TVA", "10 %"], ["Prix hors taxes", "3,18 €"], ["Coût de la recette", "0,66 €"], ["Gobelet à emporter", "0,12 €"], ["Forfait du canal", "0,15 €"]], total: "0,93 €", margin: "2,25 €", rate: "70,8 %", rateValue: 70.8, targetValue: 35, tone: "good", note: "À l'objectif de 35 % dès 1,57 € TTC." }))),
    sec("Étapes", "2, avec 1 min de travail et 2 min de bouilloire", X("List", {},
      X("StepRow", { number: 1, text: "Chauffer l'eau à 80 °C, pas plus, pour ne pas brûler les feuilles.", tags: [{ icon: "flame", label: "Bouilloire 2 min" }, { label: "Énergie 0,02 €" }] }),
      X("StepRow", { number: 2, text: "Infuser 3 minutes dans la théière, retirer les feuilles et servir avec le sucre à part.", tags: [{ icon: "hand", label: "Travail 1 min" }, { label: "Main d'oeuvre 0,33 €" }] }),
      X("ListAddRow", { shortcut: "⇧⌘E" }, "Ajouter une étape"))),
  ],
  inspector: [
    isec("Coût de revient complet", "",
      X("Figure", { value: "0,66 €", unit: "par tasse" }),
      T("p", { className: "pa-isec-text" }, "Avant les coûts de chaque canal."),
      T("div", { style: { margin: "16px 0 12px" } }, X("CostStack", { parts: [{ share: 24.2, colour: "seg-1" }, { share: 50, colour: "seg-2" }, { share: 3.1, colour: "seg-3" }, { share: 22.7, colour: "seg-4" }] })),
      X("Lines", {},
        X("Line", { swatch: "seg-1", label: "Matière", detail: "4 g de feuilles à 38,00 € le kg", value: "0,16 €" }),
        X("Line", { swatch: "seg-2", label: "Main d'oeuvre", detail: "1 min à 20,00 € de l'heure", value: "0,33 €" }),
        X("Line", { swatch: "seg-3", label: "Énergie", detail: "bouilloire, 2 kW", value: "0,02 €" }),
        X("Line", { swatch: "seg-4", label: "Part de l'atelier", detail: "1 min à 9,00 € de l'heure", value: "0,15 €" }),
        X("Line", { label: "Par tasse", value: "0,66 €", total: true }))),
    isec("Les temps", "", X("Lines", {},
      X("Line", { label: "Travail", detail: "0,33 € la tasse", value: "1 min" }),
      X("Line", { label: "Bouilloire", detail: "0,02 € d'énergie", value: "2 min" }),
      X("Line", { label: "Infusion", detail: "non comptée", value: "3 min" }))),
  ] });

// ---------- Formules: a set menu sold on a channel, made of choices among recipes ----------
const choice = (title, sub, hue, icon, value, top) => X("ListRow", { hue, icon, title, subtitle: sub, value, ...(top ? { selected: true } : {}) });
const scrMenu = () => screen({ side: side("ren", "form"),
  toolbar: X("Toolbar", { history: true, title: "Formule goûter", subtitle: "Une boisson et une pâtisserie au choix", hue: "copper", icon: "hand-platter" },
    B("Dupliquer", { icon: "layers" }), X("IconButton", { icon: "ellipsis", label: "Plus", variant: "default" })),
  content: [
    T("div", { style: { display: "grid", gridTemplateColumns: "minmax(0, 1fr) minmax(0, 1fr)", gap: 16 } },
      sec("Une boisson", "au choix parmi 3", X("List", {},
        choice("Thé vert sencha", "Boissons", "green", "tasse-the", "0,66 €"),
        choice("Café crème", "Boissons", "green", "coffee", "1,09 €"),
        choice("Chocolat chaud", "le plus cher", "green", "chocolat-chaud", "1,63 €", true),
        X("ListAddRow", { icon: "search" }, "Ajouter un choix"))),
      sec("Une pâtisserie", "au choix parmi 3", X("List", {},
        choice("Tartelette citron meringuée", "le plus cher", "gold", "tartelette", "3,74 €", true),
        choice("Flan vanille", "Tartes et flans", "gold", "flan", "1,92 €"),
        choice("Éclair café", "Choux", "copper", "eclair", "1,96 €"),
        X("ListAddRow", { icon: "search" }, "Ajouter un choix")))),
    sec("Par canal", "au choix le plus cher", X("ChannelGrid", {},
      X("ChannelCard", { hue: "copper", icon: "coffee", name: "Salon de thé", target: "Objectif 40 %", price: "9,50 €", lines: [["TVA", "10 %"], ["Prix hors taxes", "8,64 €"], ["Boisson, au plus", "1,63 €"], ["Pâtisserie, au plus", "3,74 €"], ["Emballage", "aucun"]], total: "5,37 €", margin: "3,27 €", rate: "37,8 %", rateValue: 37.8, targetValue: 40, tone: "warn", note: "À l'objectif de 40 % dès 9,85 € TTC." }),
      X("ChannelCard", { hue: "lavender", icon: "calendar", name: "Événement", target: "Objectif 40 %", empty: "Pas vendue sur ce canal.", action: "Lui donner un prix" }))),
  ],
  inspector: [
    isec("Coût de la formule", "par formule",
      X("Figure", { value: "5,37 €", unit: "au plus" }),
      T("p", { className: "pa-isec-text" }, "2,58 € au moins."),
      T("div", { style: { marginTop: 16 } }, label("Compter sur")),
      T("div", { style: { marginTop: 6 } }, X("Segmented", { size: "small", items: ["Le choix le plus cher", "Le mélange prévu"], selected: 0, label: "Compter sur" }))),
    isec("Selon le choix", "Salon de thé", X("Lines", {},
      X("Line", { label: "Chocolat chaud et tartelette", detail: "le plus cher, 5,37 €", value: "37,8 %", valueTone: "warn" }),
      X("Line", { label: "Thé vert et tartelette", detail: "4,40 €", value: "49,1 %", valueTone: "good" }),
      X("Line", { label: "Thé vert et flan", detail: "le moins cher, 2,58 €", value: "70,1 %", valueTone: "good" }))),
    isec("Séparément", "", X("Lines", {},
      X("Line", { label: "Thé vert sencha", value: "4,50 €" }),
      X("Line", { label: "Tartelette citron meringuée", value: "6,90 €" }),
      X("Line", { label: "Séparément", value: "11,40 €", total: true }),
      X("Line", { label: "Remise de la formule", detail: "16,7 %", value: "1,90 €" }))),
  ] });

// ---------- Deux versions d'une recette ----------
const vrow = (title, sub, hue, icon, value, tone) => X("ListRow", { hue, icon, title, subtitle: sub, value, ...(tone ? { subtitleTone: tone } : {}) });
const scrVersions = () => screen({ side: side("rec", "tar"),
  toolbar: X("Toolbar", { history: true, title: "Tartelette citron meringuée", subtitle: "Deux versions côte à côte", hue: "gold", icon: "tartelette" },
    X("PopUpButton", { label: "Comparer à", value: "Fonds achetés" }), X("ToolbarSeparator"), B("Nouvelle version", { icon: "plus" })),
  content: [
    T("div", { style: { display: "grid", gridTemplateColumns: "minmax(0, 1fr) minmax(0, 1fr)", gap: 16 } },
      sec("Actuelle", "3,74 € par pièce", X("List", {},
        vrow("Crème citron", "600 g", "lavender", "citron", "6,15 €"),
        vrow("Pâte sucrée", "360 g, retirée dans l'autre", "lavender", "rouleau", "1,66 €", "warn"),
        vrow("Meringue italienne", "300 g", "lavender", "meringue", "1,20 €"),
        vrow("Beurre doux", "20 g, retiré dans l'autre", "gold", "beurre", "0,19 €", "warn"),
        vrow("Citron vert", "1 pièce", "green", "citron", "0,40 €"))),
      sec("Fonds achetés", "3,33 € par pièce", X("List", {},
        vrow("Crème citron", "600 g", "lavender", "citron", "6,15 €"),
        vrow("Fonds de tartelette", "12 pièces, ajoutés", "amber", "tartelette", "4,56 €", "good"),
        vrow("Meringue italienne", "300 g", "lavender", "meringue", "1,20 €"),
        vrow("Citron vert", "1 pièce", "green", "citron", "0,40 €")))),
    sec("Écarts", "par pièce", X("Table", {
      columns: ["", { label: "Actuelle", align: "end" }, { label: "Fonds achetés", align: "end" }, { label: "Écart", align: "end" }],
      rows: [
        ["Matière", "0,80 €", "1,03 €", "+ 0,23 €", "bad"],
        ["Travail, la fournée", "1 h 12", "57 min", "− 15 min", "good"],
        ["Main d'oeuvre", "2,00 €", "1,58 €", "− 0,42 €", "good"],
        ["Énergie", "0,04 €", "0,01 €", "− 0,03 €", "good"],
        ["Part de l'atelier", "0,90 €", "0,71 €", "− 0,19 €", "good"],
        ["Coût complet", "3,74 €", "3,33 €", "− 0,41 €", "good"],
      ].map((r) => ({ cells: [{ text: r[0], numeric: false }, { text: r[1] }, { text: r[2] }, { text: r[3], tone: r[4] }] })) })),
  ],
  inspector: [
    isec("Fonds achetés", "par pièce",
      X("Figure", { value: "3,33 €" }),
      T("div", { style: { marginTop: 10 } }, X("Change", { before: "3,74 €", after: "3,33 €", tone: "good" }))),
    isec("Taux de marque", "", X("Lines", {},
      X("Line", { label: "Salon de thé", detail: "objectif 40 %", before: "40,3 %", value: "46,9 %", valueTone: "good" }),
      X("Line", { label: "Commande", detail: "objectif 35 %", before: "22,8 %", value: "30,7 %", valueTone: "bad" }),
      X("Line", { label: "Marché", detail: "objectif 35 %", before: "11,9 %", value: "20,7 %", valueTone: "bad" }))),
    isec("Garder une version", "",
      X("Text", { tone: "muted", size: "small" }, "L'autre reste dans l'historique de la recette."),
      X("Actions", { align: "start" }, B("Garder l'actuelle"), B("Garder Fonds achetés", { variant: "primary" }))),
  ] });

// ---------- Temps réel: the time a batch really took, against the recipe's ----------
// planned work of the steps of the Tartelette (15, 10, 15 min), the average real time over 4 batches
const REAL = { 0: ["15 min", "18 min", "warn"], 2: ["10 min", "11 min", "warn"], 4: ["15 min", "17 min", "warn"] };
const realSteps = (open) => X("List", {}, STEPS.map((s, i) => {
  const r = REAL[i];
  if (!r) return X("StepRow", { number: i + 1, text: s[0], tags: s[1].slice(0, 1) });
  return X("StepRow", { number: i + 1, text: s[0], ...(open === i ? { selected: true } : {}) },
    T("div", { className: "pa-tags" }, X("Tag", { icon: "hand", tone: "outline" }, "Travail prévu " + r[0]), X("Tag", { icon: "timer", tone: r[2] }, "Réel " + r[1] + " en moyenne")));
}));
const realPanel = [
  isec("Temps réels", "4 fournées",
    X("Figure", { value: "46 min", unit: "de travail, prévu 40 min", size: "medium" }),
    T("div", { style: { marginTop: 16 } }, X("Lines", {},
      X("Line", { label: "2 déc.", detail: "12 pièces", value: "47 min" }),
      X("Line", { label: "28 nov.", detail: "12 pièces", value: "45 min" }),
      X("Line", { label: "25 nov.", detail: "12 pièces", value: "48 min" }),
      X("Line", { label: "21 nov.", detail: "12 pièces", value: "44 min" })))),
  isec("En reprenant les temps réels", "", X("Lines", {},
    X("Line", { label: "Coût complet", detail: "par pièce", before: "3,74 €", value: "3,98 €" }),
    X("Line", { label: "Salon de thé", detail: "objectif 40 %", before: "40,3 %", value: "36,5 %", valueTone: "bad" })),
    X("Actions", { align: "start" }, B("Ignorer"), B("Reprendre les temps réels", { variant: "primary" }))),
];
const timeToolbar = (pressed) => X("Toolbar", { history: true, title: "Tartelette citron meringuée", subtitle: "Tartes et flans, 12 pièces par fournée", hue: "gold", icon: "tartelette" },
  X("Segmented", { items: ["Fiche technique", "Édition"], selected: 1, label: "Vue" }), X("ToolbarSeparator"),
  B("Chronométrer une fournée", { icon: "timer", ...(pressed ? { pressed: true } : {}) }), X("IconButton", { icon: "ellipsis", label: "Plus", variant: "default" }));
const scrTimes = () => screen({ side: side("rec", "tar"), toolbar: timeToolbar(false),
  content: [sec("Étapes", "40 min de travail prévues, 46 min réelles", realSteps())], inspector: realPanel });

const timeLine = (n, text, planned, value, focused) => T("div", { style: { display: "grid", gridTemplateColumns: "24px minmax(0, 1fr) 96px 80px", alignItems: "center", gap: 12, padding: "8px 0", borderTop: n > 1 ? "1px solid var(--line)" : "0" } },
  T("span", { className: "pa-step-n is-soft" }, n), T("div", { className: "pa-row-text" }, T("b", {}, text)),
  T("span", { className: "pa-muted pa-num", style: { fontSize: 12, textAlign: "right" } }, "prévu " + planned),
  tf(value, { align: "end", numeric: true, ...(focused ? { focused: true } : {}) }));
const batchSheet = X("Sheet", { x: 300, width: 560, icon: "timer", hue: "gold", title: "Fournée du 3 déc.", text: "Le travail de chaque étape, mesuré." },
  X("SheetPart", {}, X("FieldGrid", { columns: "1fr 1fr" }, field("Pièces faites", tf("12", { align: "end", numeric: true })), field("Commencée à", tf("14 h 05", { numeric: true })))),
  X("SheetPart", { divided: true, label: "Temps de travail" },
    timeLine(1, "Abaisser, foncer, piquer", "15 min", "17 min"),
    timeLine(3, "Garnir de crème citron", "10 min", "12 min"),
    timeLine(5, "Pocher la meringue, colorer", "15 min", "", true)),
  X("Actions", {}, B("Annuler"), B("Enregistrer la fournée", { variant: "primary" })));
const scrTimesBatch = () => screen({ side: side("rec", "tar"), toolbar: timeToolbar(true),
  content: [sec("Étapes", "40 min de travail prévues, 46 min réelles", realSteps(4))], inspector: realPanel, over: batchSheet });

// ---------- Ventes réelles: what was sold, against the forecast of M4 ----------
const MONTHS = ["janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc."];
const CA = [3495, 3995, 4494, 4994, 5493, 5493, 4994, 1248, 4994, 4994, 4994, 6991];
const CA_REAL = [3120, 3870, 4710, 4880, 5640];
const GAP = CA_REAL.map((v, i) => v - CA[i]);
// two bars a month on a baseline: the plan (seg-4) and the real (seg-1); a month with no real value has one bar
const pairs = (plan, real, { max, min = 0, height, names }) => {
  const span = max - min, zero = (max / span) * height;
  const barAt = (v, left, colour) => v == null ? null : T("i", { style: { position: "absolute", left, width: 12, ...(v >= 0 ? { bottom: 22 + height - zero, height: (v / span) * height, borderRadius: "3px 3px 0 0" } : { top: zero, height: (-v / span) * height, borderRadius: "0 0 3px 3px" }), background: `var(--${v < 0 ? "bad" : colour})` } });
  const key = (colour, text) => T("span", { style: { display: "flex", alignItems: "center", gap: 8, fontSize: 12, color: "var(--muted)" } }, T("i", { style: { width: 10, height: 10, borderRadius: 3, background: `var(--${colour})` } }), text);
  return T("div", { style: { display: "grid", gridTemplateColumns: "150px repeat(12, minmax(0, 1fr))", alignItems: "end" } },
    T("div", { style: { height: height + 22, display: "flex", flexDirection: "column", justifyContent: "flex-end", gap: 8, paddingBottom: 26 } }, key("seg-4", names[0]), key("seg-1", names[1])),
    ...plan.map((v, i) => T("div", { style: { position: "relative", height: height + 22 } },
      barAt(v, "calc(50% - 14px)", "seg-4"), barAt(real[i], "calc(50% + 2px)", "seg-1"),
      T("i", { style: { position: "absolute", left: 0, right: 0, top: zero, height: 1, background: "var(--line-strong)" } }),
      T("span", { style: { position: "absolute", bottom: 0, left: 0, right: 0, textAlign: "center", fontSize: 12, color: "var(--muted)" } }, MONTHS[i]))));
};
const ytd = (kids) => T("td", { className: "is-end", style: { padding: "9px 6px" } }, kids);
const yearRow = (lab, sub, cells, opts = {}) => T("tr", {},
  T("td", { style: { padding: "9px 16px" } }, T("span", { className: "pa-row-text" }, T("b", { style: opts.total ? {} : { fontWeight: 500 } }, lab), sub ? T("small", {}, sub) : null)),
  ...MONTHS.map((_, i) => {
    const c = cells[i];
    if (c == null || c === "") return ytd("");
    const text = typeof c === "number" ? (opts.signed ? signed(c) : fmt(c)) : c;
    return ytd(T(opts.total ? "b" : "span", { className: "pa-num " + (opts.tone ? opts.tone(c) : ""), style: { fontSize: 12.5 } }, text));
  }));
const yearTable = (head, rows) => T("div", { className: "pa-list" }, T("table", { className: "pa-table", style: { tableLayout: "fixed" } },
  T("thead", {}, T("tr", {}, T("th", { style: { width: 150 } }, head), ...MONTHS.map((m) => T("th", { className: "is-end", style: { padding: "0 6px" } }, m)))),
  T("tbody", {}, ...rows)));
const gapTone = (v) => (v < 0 ? "pa-bad" : "pa-good");
const scrSales = () => screen({ side: side("prev", "reel"),
  toolbar: bar("Ventes réelles 2027", "De janvier à mai, 251 € sous le prévisionnel", X("PopUpButton", { label: "Comparé à", value: "Base" }), X("ToolbarSeparator"), B("Importer…", { icon: "download" }), B("Saisir juin", { variant: "primary", icon: "plus" })),
  content: [
    sec("Mois par mois", "chiffre d'affaires hors taxes", X("Panel", {}, pairs(CA, CA_REAL, { max: 7000, height: 90, names: ["Prévu", "Réel"] }))),
    yearTable("En euros hors taxes", [
      yearRow("Prévu", "", CA),
      yearRow("Réel", "", CA_REAL, { total: true }),
      yearRow("Écart", "", GAP, { signed: true, tone: gapTone }),
    ]),
    sec("Par canal", "de janvier à mai", X("Table", {
      columns: ["Canal", { label: "Prévu", align: "end" }, { label: "Réel", align: "end" }, { label: "Écart", align: "end" }],
      rows: [["copper", "coffee", "Salon de thé", "Caisse exemple", "9 541 €", "9 980 €", 439], ["blue", "shopping-bag", "Commande", "saisi à la main", "4 443 €", "3 850 €", -593], ["green", "store", "Marché", "Caisse exemple", "8 487 €", "8 390 €", -97]]
        .map((c) => ({ cells: [{ name: { hue: c[0], icon: c[1], title: c[2], subtitle: c[3] } }, { text: c[4] }, { text: c[5] }, { text: signed(c[6]) + " €", tone: c[6] < 0 ? "bad" : "good" }] })) })),
  ] });

// May 2027 (season 110 %): [product, hue, icon, planned, sold]
const MAY = [["Tartelette citron meringuée", "gold", "tartelette", 396, 412], ["Flan vanille", "gold", "flan", 198, 176], ["Éclair café", "copper", "eclair", 132, 141], ["Fraisier", "rose", "fraise", 18, 21], ["Cookie chocolat noisette", "amber", "cookie", 220, 205], ["Financier noisette", "amber", "financier", 286, 300], ["Limonade 33 cl", "blue", "cup-soda", 176, 214], ["Thé vert sencha", "green", "tasse-the", null, 230]];
const td = (end, ...kids) => T("td", { className: end ? "is-end" : undefined, style: { padding: "8px 16px" } }, ...kids);
const th = (t, end, w) => T("th", { className: end ? "is-end" : undefined, style: w ? { width: w } : undefined }, t);
const mayTable = T("div", { className: "pa-list" }, T("table", { className: "pa-table" },
  T("thead", {}, T("tr", {}, th("Produit"), th("Prévu", true, 84), th("Vendu", true, 104), th("Écart", true, 84))),
  T("tbody", {}, ...MAY.map((m, i) => T("tr", { className: i === 0 ? "is-selected" : undefined },
    td(false, T("span", { className: "pa-cell-name" }, X("Badge", { hue: m[1], icon: m[2] }), T("span", { className: "pa-row-text" }, T("b", {}, m[0])))),
    td(true, m[3] == null ? T("span", { className: "pa-muted", style: { fontSize: 12, whiteSpace: "nowrap" } }, "pas prévu") : num(String(m[3]))),
    td(true, T("div", { style: { display: "inline-block", width: 72 } }, tf(String(m[4]), { align: "end", numeric: true, ...(i === 0 ? { focused: true } : {}) }))),
    td(true, m[3] == null ? "" : num(signed(m[4] - m[3]), { className: "pa-num " + (m[4] < m[3] ? "pa-bad" : "pa-good") })))))),
  X("ListAddRow", { icon: "search" }, "Ajouter un produit vendu"));
const mayBar = () => X("Toolbar", { history: true, title: "Mai 2027", subtitle: "Ventes réelles, en pièces" },
  X("Segmented", { items: ["Salon de thé", "Commande", "Marché", "Tous"], selected: 3, label: "Canal" }), X("ToolbarSeparator"), B("Importer de la caisse…", { icon: "download" }));
const mayPanel = [
  isec("Chiffre d'affaires", "mai, hors taxes",
    X("Figure", { value: "5 640 €" }),
    T("div", { style: { display: "flex", alignItems: "center", gap: 8, marginTop: 10 } }, X("Rate", { tone: "good" }, "+ 147 €"), X("Text", { tone: "muted", size: "small" }, "sur 5 493 € prévus"))),
  isec("Par canal", "", X("Lines", {},
    X("Line", { label: "Salon de thé", detail: "Caisse exemple", before: "2 345 €", value: "2 512 €" }),
    X("Line", { label: "Commande", detail: "saisi à la main", before: "1 092 €", value: "1 048 €", valueTone: "bad" }),
    X("Line", { label: "Marché", detail: "Caisse exemple", before: "2 056 €", value: "2 080 €" }))),
];
const scrSalesMonth = (over) => screen({ side: side("prev", "reel"), toolbar: mayBar(), over,
  content: [sec("Par produit", "tous les canaux", mayTable)], inspector: mayPanel });

// ---------- Caisse: what a till's export brings, its products tied to Comptoir's ----------
const TILL = [
  ["TARTELETTE CITRON", 412, "gold", "tartelette", "Tartelette citron meringuée"],
  ["FLAN VANILLE PART", 176, "gold", "flan", "Flan vanille"],
  ["THE VERT", 230, "green", "tasse-the", "Thé vert sencha"],
  ["FORMULE GOUTER", 64, "copper", "hand-platter", "Formule goûter"],
  ["LIMONADE", 214, "blue", "cup-soda", "Limonade 33 cl"],
  ["CARTE CADEAU", 3, null, "x", "Ne pas compter"],
  ["CHOUQUETTES 100G", 38, null, "triangle-alert", null],
];
const tillTable = T("div", { className: "pa-list" }, T("table", { className: "pa-table" },
  T("thead", {}, T("tr", {}, th("Article de la caisse"), th("Vendus", true, 70), th("Produit dans Comptoir", false, 260))),
  T("tbody", {}, ...TILL.map((r) => T("tr", { className: r[4] ? undefined : "is-flagged" },
    T("td", { style: { padding: "8px 16px" } }, T("span", { className: "pa-num", style: { fontWeight: 500 } }, r[0])),
    T("td", { className: "is-end", style: { padding: "8px 16px" } }, num(String(r[1]))),
    T("td", { style: { padding: "6px 16px" } }, X("PopUpButton", { fill: true, icon: r[4] ? (r[2] ? r[3] : "x") : "triangle-alert", value: r[4] || "Choisir un produit" })))),
    T("tr", {}, T("td", { colSpan: 3, style: { padding: "9px 16px" } }, X("Text", { tone: "muted", size: "small" }, "Et 25 articles déjà reliés"))))));
const tillSheet = X("Sheet", { x: 304, width: 640, hue: "slate", icon: "receipt-euro", title: "Importer les ventes de la caisse", text: "Caisse exemple, mai 2027, 1 486 tickets." },
  X("SheetPart", {}, X("FieldGrid", { columns: "1fr 1fr" },
    field("Terminal du salon", X("PopUpButton", { fill: true, icon: "coffee", value: "Salon de thé" })),
    field("Terminal mobile", X("PopUpButton", { fill: true, icon: "store", value: "Marché" })))),
  X("SheetPart", { divided: true, label: "Articles de la caisse, 1 à relier" }, tillTable),
  X("Actions", {}, B("Annuler"), B("Importer 4 592 €", { variant: "primary" })));
const scrTill = () => scrSalesMonth(tillSheet);

// ---------- Trésorerie réelle: the account, month by month, against the cash plan of M4 ----------
const PLAN_END = [5084, 4536, 754, 940, 1493, 2045, 2231, -197, -11, 175, 360, 2014];
const IN = [3120, 3870, 4710, 4880, 5640];
const BUY = [-850, -1020, -1240, -1300, -1480];
const FIXED = [-1175, -1175, -1175, -1175, -1175];
const LOAN = [-310, -310, -310, -310, -310];
const DRAW = [-2000, -2000, -2000, -2000, -2000];
const INV = [0, 0, -3600, 0, 0];
const END = (() => { let c = 6000; return IN.map((v, i) => (c = c + v + BUY[i] + FIXED[i] + LOAN[i] + DRAW[i] + INV[i])); })();
const END_GAP = END.map((v, i) => v - PLAN_END[i]);
const neg = (v) => (v < 0 ? "pa-bad" : "");
const cashBar = () => bar("Trésorerie 2027", "Fin mai 188 € sous le plan, fin août vers − 385 € à ce rythme",
  X("Segmented", { items: ["Plan", "Réel"], selected: 1, label: "Vue" }), X("ToolbarSeparator"), B("Importer un relevé…", { icon: "download" }));
const scrCashReal = (over) => screen({ side: side("prev", "treso"), toolbar: cashBar(), over,
  content: [
    sec("Fin de mois", "", X("Panel", {}, pairs(PLAN_END, END, { max: 6000, min: -1000, height: 80, names: ["Plan", "Réel"] }))),
    yearTable("Sur le compte", [
      yearRow("Encaissements", "", IN),
      yearRow("Achats", "", BUY),
      yearRow("Charges fixes", "", FIXED),
      yearRow("Emprunt", "", LOAN),
      yearRow("Tes prélèvements", "", DRAW),
      yearRow("Investissements", "", INV.map((v) => v || "")),
      yearRow("Fin du mois", "", END, { total: true, tone: neg }),
      yearRow("Au plan", "", PLAN_END, { tone: neg }),
      yearRow("Écart", "", END_GAP, { signed: true, tone: gapTone }),
    ]),
  ] });

// a bank statement, each line put in a row of the cash plan
const STMT = [
  ["Remises carte", "31 lignes", "+ 4 487,20 €", "Encaissements"],
  ["Virements de clients", "9 lignes, les commandes", "+ 1 152,80 €", "Encaissements"],
  ["Laiterie exemple", "2 lignes", "− 412,60 €", "Achats"],
  ["Grossiste exemple", "3 lignes", "− 688,30 €", "Achats"],
  ["Bailleur exemple", "Loyer du laboratoire", "− 680,00 €", "Charges fixes"],
  ["Échéance de prêt", "Banque exemple", "− 310,00 €", "Emprunt"],
  ["Virement à ton compte", "", "− 2 000,00 €", "Tes prélèvements"],
  ["Retrait d'espèces", "1 ligne", "− 120,00 €", null],
];
const stmtTable = T("div", { className: "pa-list" }, T("table", { className: "pa-table" },
  T("thead", {}, T("tr", {}, th("Ligne du relevé"), th("Montant", true, 120), th("Ligne du plan", false, 200))),
  T("tbody", {}, ...STMT.map((r) => T("tr", { className: r[3] ? undefined : "is-flagged" },
    T("td", { style: { padding: "7px 16px" } }, T("span", { className: "pa-row-text" }, T("b", { style: { fontWeight: 500 } }, r[0]), r[1] ? T("small", {}, r[1]) : null)),
    T("td", { className: "is-end", style: { padding: "7px 16px" } }, num(r[2], { className: "pa-num " + (r[2].startsWith("+") ? "pa-good" : "") })),
    T("td", { style: { padding: "6px 16px" } }, X("PopUpButton", { ...(r[3] ? {} : { icon: "triangle-alert" }), value: r[3] || "À classer", fill: true })))))));
const stmtSheet = X("Sheet", { x: 280, width: 720, hue: "slate", icon: "euro", title: "Relevé de mai", text: "Banque exemple, 58 lignes, de 630 € à 1 305 €." },
  X("SheetPart", { label: "Lignes regroupées, 1 à classer" }, stmtTable),
  X("Actions", {}, B("Annuler"), B("Reporter sur mai", { variant: "primary" })));
const scrCashStatement = () => scrCashReal(stmtSheet);

// The drinks moved to milestone M2 on 2026-12-04 (screens-m2.mjs), drawn here with the sidebar of M2.
export const drinksM2 = () => scrDrinks(navM2());
export const cupM2 = () => scrCup(navM2());

export const IDEAS_PILOTAGE = [
  ["Pilotage-formule", "Formules", "Formule goûter, ses choix et sa marge, idée", scrMenu, FAM],
  ["Pilotage-versions", "Deux versions d'une recette", "Deux versions de la tartelette, idée", scrVersions, FAM],
  ["Pilotage-temps-reels", "Temps réel", "Temps réels et temps prévus, idée", scrTimes, FAM],
  ["Pilotage-temps-fournee", "Temps réel", "Chronométrer une fournée, idée", scrTimesBatch, FAM],
  ["Pilotage-ventes-reelles", "Ventes réelles", "Ventes réelles et prévisionnel, idée", scrSales, FAM],
  ["Pilotage-ventes-mois", "Ventes réelles", "Les ventes d'un mois, saisies, idée", () => scrSalesMonth(), FAM],
  ["Pilotage-caisse", "Caisse", "Importer et relier les ventes de la caisse, idée", scrTill, FAM],
  ["Pilotage-tresorerie-reelle", "Trésorerie réelle", "Trésorerie réelle et plan, idée", () => scrCashReal(), FAM],
  ["Pilotage-releve", "Trésorerie réelle", "Classer un relevé de banque, idée", scrCashStatement, FAM],
];
