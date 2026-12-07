// The screens of milestone M3, drawn ahead of its tickets. Rows as in SCREENS: [key, area, title, build, milestone].
// The supplier report (epic 15) and the Activity page with undo and the requests to validate (epic 16).
import { X, T, NAV, screen, B, sec, isec, label, ev, field, tf, ART, TYP, AICON } from "./screens.mjs";

// ---------- the frame of M3: Achats gains its report, Activité counts the requests waiting ----------
const navM3 = (pill) => NAV(true).map((g) => g.id === "ach" ? { ...g, items: [...g.items, { id: "rap", label: "Rapport" }] } : g.id === "act" ? { ...g, pill } : g);
const side = (current, item, pill) => X("Sidebar", { venue: "Pâtisserie exemple", current, ...(item ? { currentItem: item } : {}), nav: navM3(pill), status: "Assistant exemple connecté", statusDetail: "par le serveur MCP local" });
const scr = ({ nav, item, pill = 3, toolbar, content, inspector, over }) => screen({ side: side(nav, item, pill), toolbar, content, inspector, over });
const grid = (cols, ...kids) => T("div", { style: { display: "grid", gridTemplateColumns: cols, gap: 16, alignItems: "start" } }, ...kids);
const truck = (title, subtitle) => ({ name: { hue: "slate", icon: "truck", title, ...(subtitle ? { subtitle } : {}) } });

// ---------- the supplier report ----------
// the prices that moved since the 1st of September: article, its icon and hue, supplier, pack, before, after, its date, change, recipes hit, under target
const MOVED = [
  ["Citron jaune", "citron", "gold", "Primeur exemple", "cagette de 5 kg", "2,80 €", "3,20 €", "kg", "17 nov.", "+14,3 %", 2, 0],
  ["Pistache émondée", "pistache", "green", "Grossiste exemple", "sachet de 1 kg", "29,80 €", "32,50 €", "kg", "2 oct.", "+9,1 %", 1, 0],
  ["Chocolat noir 64 %", "chocolat", "copper", "Chocolatier exemple", "sac de 5 kg", "13,90 €", "14,80 €", "kg", "2 oct.", "+6,5 %", 2, 0],
  ["Lait entier", "milk", "blue", "Laiterie exemple", "brique de 1 l", "1,09 €", "1,15 €", "l", "12 nov.", "+5,5 %", 2, 0],
  ["Crème liquide 35 %", "creme", "blue", "Laiterie exemple", "brique de 1 l", "3,90 €", "4,10 €", "l", "12 nov.", "+5,1 %", 5, 1],
  ["Beurre doux 82 %", "beurre", "gold", "Laiterie exemple", "plaque de 1 kg", "8,95 €", "9,40 €", "kg", "12 nov.", "+5,0 %", 6, 0],
  ["Sucre semoule", "sucre", "slate", "Grossiste exemple", "sac de 10 kg", "1,29 €", "1,35 €", "kg", "3 nov.", "+4,7 %", 9, 0],
  ["Framboise surgelée", "framboise", "rose", "Primeur exemple", "carton de 2,5 kg", "8,90 €", "8,40 €", "kg", "17 nov.", "-5,6 %", 1, 0],
];
const movedTable = (rows, withSupplier = true) => X("Table", {
  columns: ["Article", ...(withSupplier ? ["Fournisseur"] : []), { label: "Prix", align: "end" }, { label: "Écart", align: "end" }, { label: "Recettes", align: "end" }],
  rows: rows.map((m) => ({ cells: [
    { name: { hue: m[2], icon: m[1], title: m[0], subtitle: m[4] } },
    ...(withSupplier ? [{ offer: m[3] }] : []),
    { price: m[6], unit: m[7], since: `${m[5]} avant le ${m[8]}` },
    { figure: m[9], ...(m[9][0] === "-" ? { tone: "good" } : {}) },
    m[11] ? { rate: `${m[10]}, dont ${m[11]} sous l'objectif`, tone: "bad" } : { text: String(m[10]) },
  ] })) });

// what is bought from each supplier: name, note, preferred offers, other offers, prices changed, last price
const BOUGHT = [
  ["Grossiste exemple", "Livraison le mardi et le vendredi", 5, 1, 2, "3 nov."],
  ["Laiterie exemple", "Minimum de commande : 60 €", 3, 0, 3, "12 nov."],
  ["Primeur exemple", "Au marché, le jeudi", 2, 0, 2, "17 nov."],
  ["Emballages exemple", "", 2, 0, 0, "8 sept."],
  ["Minoterie exemple", "", 1, 0, 0, "3 nov."],
  ["Chocolatier exemple", "", 1, 0, 1, "2 oct."],
];
const boughtTable = X("Table", {
  columns: ["Fournisseur", { label: "Offres retenues", align: "end" }, { label: "Autres offres", align: "end" }, { label: "Prix changés", align: "end" }, { label: "Dernier prix", align: "end" }],
  rows: BOUGHT.map((b, i) => ({ ...(i === 1 ? { selected: true } : {}), cells: [truck(b[0], b[1] || "Sans note"), { text: String(b[2]) }, b[3] ? { text: String(b[3]) } : { text: "aucune", tone: "muted" }, b[4] ? { text: String(b[4]) } : { text: "aucun", tone: "muted" }, { text: "le " + b[5], tone: "muted" }] })) });

const reportToolbar = X("Toolbar", { title: "Rapport fournisseur", subtitle: "6 fournisseurs, 8 prix changés depuis le 1er sept." },
  X("PopUpButton", { label: "Depuis", value: "le 1er sept. 2026" }), X("SearchField", { placeholder: "Chercher un article", shortcut: "⌘F", width: 200 }));
const cheaper = X("List", {}, X("ListRow", { hue: "gold", icon: "beurre", title: "Beurre doux 82 %", subtitle: "Grossiste exemple, carton de 10 kg : 8,90 € / kg, 5,3 % de moins que l'offre retenue" }, B("Comparer les offres", { size: "small" })));
const scrReport = () => scr({ nav: "ach", item: "rap", toolbar: reportToolbar,
  content: [
    sec("Ce qui s'achète chez chaque fournisseur", "14 offres retenues", boughtTable),
    sec("Moins cher ailleurs", "1", cheaper),
    sec("Prix changés", "8, dont 7 en hausse", movedTable(MOVED)),
  ] });

// one supplier: what is bought there and how its prices moved
const chart = (lab, pts, min, max, w = 280) => X("Panel", {}, T("div", { style: { display: "flex", flexDirection: "column", gap: 12 } }, label(lab),
  X("PriceChart", { width: w, height: 132, min, max, days: 90, label: "Le prix de " + lab.toLowerCase() + " depuis septembre", points: pts })));
const P = (day, value, date) => ({ day, value, text: value.toFixed(2).replace(".", ",") + " €", date });
const supToolbarM3 = (title, subtitle) => X("Toolbar", { history: true, title, subtitle, hue: "slate", icon: "truck" }, B("Modifier", { icon: "pencil" }));
const supTable = (rows) => X("Table", {
  columns: ["Article", "Offre", { label: "Prix", align: "end" }, { label: "Depuis le 1er sept.", align: "end" }, { label: "Recettes", align: "end" }],
  rows: rows.map((r) => ({ cells: [{ name: { hue: r[2], icon: r[1], title: r[0], subtitle: r[3] } }, { offer: r[4], detail: r[5] }, { price: r[6], unit: r[7], since: "depuis le " + r[8] }, r[9] ? { figure: r[9] } : { text: "inchangé", tone: "muted" }, { text: String(r[10]) }] })) });
const scrSupplier = () => scr({ nav: "ach", item: "rap",
  toolbar: supToolbarM3("Laiterie exemple", "Minimum de commande : 60 €, 3 offres retenues"),
  content: [
    sec("Ce qui s'achète ici", "3 offres", supTable([
      ["Beurre doux 82 %", "beurre", "gold", "Ingrédient, 2 offres", "Plaque de 1 kg", "retenue, 9,40 € la plaque", "9,40 €", "kg", "12 nov.", "+5,0 %", 6],
      ["Crème liquide 35 %", "creme", "blue", "Ingrédient", "Brique de 1 l", "retenue, 4,10 € la brique", "4,10 €", "l", "12 nov.", "+5,1 %", 5],
      ["Lait entier", "milk", "blue", "Ingrédient", "Brique de 1 l", "retenue, 1,15 € la brique", "1,15 €", "l", "12 nov.", "+5,5 %", 2],
    ])),
    sec("Évolution des prix", "depuis le 1er sept.", grid("repeat(3, minmax(0, 1fr))",
      chart("Beurre doux 82 %", [P(3, 8.95, "4 sept."), P(31, 9.1, "2 oct."), P(72, 9.4, "12 nov.")], 8.85, 9.5),
      chart("Crème liquide 35 %", [P(3, 3.9, "4 sept."), P(72, 4.1, "12 nov.")], 3.85, 4.15),
      chart("Lait entier", [P(3, 1.09, "4 sept."), P(72, 1.15, "12 nov.")], 1.07, 1.17))),
  ] });
const scrSupplierFlat = () => scr({ nav: "ach", item: "rap",
  toolbar: supToolbarM3("Emballages exemple", "Sans note, 2 offres retenues"),
  content: [
    sec("Ce qui s'achète ici", "2 offres", supTable([
      ["Boîte à tartelette", "boite", "blue", "Emballage", "Lot de 100", "retenue, 28,00 € le lot", "0,28 €", "pièce", "8 sept.", null, 1],
      ["Gobelet à emporter", "gobelet", "blue", "Emballage", "Lot de 50", "retenue, 6,00 € le lot", "0,12 €", "pièce", "8 sept.", null, 0],
    ])),
    sec("Évolution des prix", "depuis le 1er sept.", X("EmptyState", { marks: [{ hue: "blue", icon: "boite" }, { hue: "blue", icon: "gobelet" }], title: "Aucun prix n'a changé", text: "Un seul prix par offre, depuis le 8 sept. 2026." })),
  ] });

// the offers of one article compared, and what retaining another changes
const SWITCH = [
  ["Tartelette citron meringuée", "gold", "tartelette", "Tartes et flans", "3,73 €", "pièce", "3,74 €", "40,5 %", "good"],
  ["Financier noisette", "amber", "financier", "Biscuits", "0,70 €", "pièce", "0,71 €", "59,2 %", "good"],
  ["Cookie chocolat noisette", "amber", "cookie", "Biscuits", "0,95 €", "pièce", "0,96 €", "61,4 %", "good"],
  ["Flan vanille", "gold", "flan", "Tartes et flans", "1,91 €", "part", "1,92 €", "52,4 %", "good"],
  ["Pâte sucrée", "lavender", "rouleau", "Bases", "4,53 €", "kg", "4,61 €", null],
  ["Crème citron", "lavender", "citron", "Bases", "10,15 €", "kg", "10,25 €", null],
];
const scrCompare = () => scr({ nav: "ach", item: "art",
  toolbar: X("Toolbar", { history: true, title: "Beurre doux 82 %", subtitle: "Comparer les offres, 2 offres", hue: "gold", icon: "beurre" }, B("Ajouter une offre", { icon: "plus" })),
  content: [
    sec("Offres", "2", X("Table", { columns: ["Fournisseur", "Offre", { label: "Prix", align: "end" }, { label: "Écart", align: "end" }],
      rows: [
        { cells: [truck("Laiterie exemple", "Offre retenue"), { offer: "Plaque de 1 kg", detail: "9,40 € la plaque" }, { price: "9,40 €", unit: "kg", since: "depuis le 12 nov." }, { rate: "Retenue", tone: "good" }] },
        { selected: true, cells: [truck("Grossiste exemple", "Livraison le mardi et le vendredi"), { offer: "Carton de 10 kg", detail: "89,00 € le carton" }, { price: "8,90 €", unit: "kg", since: "depuis le 3 nov." }, { figure: "-5,3 %", tone: "good" }] },
      ] })),
    sec("Si tu retiens Grossiste exemple", "6 recettes", X("Table", { columns: ["Recette", { label: "Coût", align: "end" }, { label: "Salon de thé", align: "end" }],
      rows: SWITCH.map((s) => ({ cells: [{ name: { hue: s[1], icon: s[2], title: s[0], subtitle: s[3] } }, { text: `${s[4]} / ${s[5]}`, extra: s[6] + " avant" }, s[7] ? { figure: s[7], tone: s[8] } : { text: "base", tone: "muted" }] })) })),
  ],
  inspector: [
    X("InspectorHeader", { hue: "slate", icon: "truck", title: "Grossiste exemple", subtitle: "Carton de 10 kg, 8,90 € / kg" }),
    isec("En la retenant", "",
      X("Figure", { value: "0,50 €", unit: "de moins par kg" }),
      T("p", { className: "pa-isec-text" }, "6 recettes moins chères, aucune ne passe sous son objectif."),
      X("Actions", {}, B("Retenir cette offre", { variant: "primary" }))),
    isec("Son prix", "depuis septembre",
      X("PriceChart", { width: 304, height: 132, min: 8.8, max: 9.3, days: 90, label: "Le prix du carton de Grossiste exemple depuis septembre", points: [P(3, 9.2, "4 sept."), P(63, 8.9, "3 nov.")] })),
  ] });

// an article whose price rose, and the recipes it hits (proposed)
const ART3 = [["Citron vert", "citron", "green", null], ["Beurre doux 82 %", "beurre", "gold", "Laiterie exemple", "plaque de 1 kg", "9,40 €", "kg", "12 nov."], ["Crème liquide 35 %", "creme", "blue", "Laiterie exemple", "brique de 1 l", "4,10 €", "l", "12 nov."], ["Farine T55", "farine", "slate", "Minoterie exemple", "sac de 25 kg", "0,92 €", "kg", "3 nov."], ["Sucre semoule", "sucre", "slate", "Grossiste exemple", "sac de 10 kg", "1,35 €", "kg", "3 nov."], ["Oeufs entiers liquides", "egg", "amber", "Grossiste exemple", "bidon de 2 kg", "4,60 €", "kg", "20 oct."], ["Citron jaune", "citron", "gold", "Primeur exemple", "cagette de 5 kg", "3,20 €", "kg", "17 nov."], ["Framboise surgelée", "framboise", "rose", "Primeur exemple", "carton de 2,5 kg", "8,40 €", "kg", "17 nov."], ["Poudre d'amande", "amande", "copper", "Grossiste exemple", "sac de 1 kg", "11,20 €", "kg", "20 oct."], ["Pistache émondée", "pistache", "green", "Grossiste exemple", "sachet de 1 kg", "32,50 €", "kg", "2 oct."]];
const artTable3 = X("Table", { columns: ["Article", "Offre retenue", { label: "Prix", align: "end" }], rows: ART3.map((a, i) => ({ ...(i === 2 ? { selected: true } : {}),
  cells: [{ name: { hue: a[2], icon: a[1], title: a[0], subtitle: "Ingrédient" + (i === 1 ? ", 2 offres" : "") } }, a[3] ? { offer: a[3], detail: a[4] } : { rate: "Aucune offre", tone: "warn" }, a[5] ? { price: a[5], unit: a[6], since: "depuis le " + a[7] } : ""] })) });
const scrRise = () => scr({ nav: "ach", item: "art",
  toolbar: X("Toolbar", { title: "Articles", subtitle: "15 articles, 1 sans prix" }, X("PopUpButton", { value: "Tous les types" }), X("SearchField", { placeholder: "Chercher un article", shortcut: "⌘F" }), B("Nouvel article", { variant: "primary", icon: "plus" })),
  content: artTable3,
  inspector: [
    X("InspectorHeader", { hue: "blue", icon: "creme", title: "Crème liquide 35 %", tags: ["Ingrédient", "En litres", "5 recettes"] }),
    isec("Prix de l'offre retenue", "",
      X("Figure", { value: "4,10 €", unit: "/ l" }),
      T("p", { className: "pa-isec-text", style: { marginBottom: 16 } }, "Laiterie exemple, la brique de 1 l, depuis le 12 nov. 2026, 5,1 % de plus"),
      X("PriceChart", { width: 304, height: 132, min: 3.85, max: 4.15, days: 90, label: "Le prix de la crème depuis septembre", points: [P(3, 3.9, "4 sept."), P(72, 4.1, "12 nov.")] })),
    isec("Ce que la hausse a changé", "5 recettes", X("Lines", {},
      X("Line", { label: "Paris-brest individuel", detail: "par pièce", before: "2,85 €", value: "2,88 €" }),
      X("Line", { label: "Éclair café", detail: "par pièce", before: "1,94 €", value: "1,96 €" }),
      X("Line", { label: "Flan vanille", detail: "par part", before: "1,89 €", value: "1,92 €" }),
      X("Line", { label: "Crème pâtissière vanille", detail: "par kg", before: "4,03 €", value: "4,10 €" }),
      X("Line", { label: "Entremets framboise pistache", detail: "au moins, par entremets", before: "21,20 €", value: "21,40 €" })),
      T("div", { style: { marginTop: 16 } }, X("Callout", { tone: "warn", compact: true }, T("p", {}, "Paris-brest individuel passe de 31,6 % à 31,2 % sur le salon de thé, sous l'objectif de 40 %.")))),
  ] });

// ---------- Activité: the requests to validate ----------
const actTb = (sub) => X("Toolbar", { title: "Activité", subtitle: sub }, X("Segmented", { items: ["Tout", "Ce poste", "Assistant exemple", "Système"], label: "Qui" }), X("SearchField", { placeholder: "Chercher", shortcut: "⌘F", width: 160 }));
const REQ = {
  del: ["demande de supprimer la recette", "Tarte fine aux pommes", "8 parts par fournée, vendue sur 2 canaux. Demandé à 15:40."],
  bulk: ["propose de changer 6 prix de", "Grossiste exemple", "Sucre semoule, oeufs entiers liquides, poudre d'amande et 3 autres, à partir du 1er déc. Demandé à 15:52."],
  recipe: ["propose de créer la recette", "Tarte amandine", "7 composants dont 2 nouveaux articles, 4 étapes. Demandé à 16:05."],
};
const req = (k, on) => {
  const row = X("RequestRow", { hue: "blue", icon: "bot", actor: "Assistant exemple", verb: REQ[k][0], object: REQ[k][1], detail: REQ[k][2] },
    B("Refuser", { size: "small" }), B("Valider", { size: "small", variant: "primary" }));
  return on ? T("div", { style: { background: "var(--selected)" } }, row) : row;
};
const waiting = (keys, on) => sec("À valider", String(keys.length), X("List", { accent: true }, keys.map((k) => req(k, k === on))));
// a single price is applied at once (Q-209): it is in the journal, not among the requests
const today = (...extra) => sec("Aujourd'hui", "", X("List", {}, ...extra,
  ev("blue", "bot", "Assistant exemple", "a ajouté un prix à", "Farine T55", "Minoterie exemple, sac de 25 kg : 0,92 € devient 0,98 € le kg, à partir du 1er déc.", "14:20"),
  ev("blue", "bot", "Assistant exemple", "a ajouté un prix à", "Beurre doux 82 %", "Laiterie exemple, plaque de 1 kg : 9,10 € devient 9,40 €.", "14:12"),
  ev("blue", "bot", "Assistant exemple", "a créé la recette", "Financier noisette", "8 composants, 5 étapes.", "14:10"),
  ev("slate", "user", "Ce poste", "a modifié", "Tartelette citron meringuée", "Crème citron : 550 g devient 600 g.", "11:32")));
const ALL = ["del", "bulk", "recipe"];

const scrRequests = () => scr({ nav: "act", toolbar: actTb("3 demandes à valider"), content: [waiting(ALL), today()] });

const decide = (...buttons) => X("Actions", {}, ...buttons);
const scrReqDelete = () => scr({ nav: "act", toolbar: actTb("3 demandes à valider"), content: [waiting(ALL, "del"), today()],
  inspector: [
    X("InspectorHeader", { hue: "gold", icon: "tarte", title: "Tarte fine aux pommes", subtitle: "Suppression demandée par Assistant exemple à 15:40" }),
    isec("Ce qui part avec elle", "", X("Lines", {},
      X("Line", { label: "Composants", value: "5" }),
      X("Line", { label: "Étapes", value: "4" }),
      X("Line", { label: "Prix sur les canaux", detail: "Salon de thé, Commande", value: "2" }),
      X("Line", { label: "Sert dans", value: "aucune recette" }))),
    isec("", "", X("Text", { tone: "muted", size: "small" }, "Validée, la suppression s'annule ici."),
      decide(B("Refuser"), B("Supprimer", { variant: "danger" }))),
  ] });

const BULK = [["Sucre semoule", "sucre", "slate", "sac de 10 kg", "1,35 €", "1,41 €"], ["Oeufs entiers liquides", "egg", "amber", "bidon de 2 kg", "4,60 €", "4,75 €"], ["Poudre d'amande", "amande", "copper", "sac de 1 kg", "11,20 €", "11,90 €"], ["Pistache émondée", "pistache", "green", "sachet de 1 kg", "32,50 €", "33,80 €"], ["Thé vert en vrac", "the", "green", "sachet de 1 kg", "38,00 €", "39,50 €"], ["Beurre doux 82 %", "beurre", "gold", "carton de 10 kg, pas retenue", "8,90 €", "9,05 €"]];
const scrReqBulk = () => scr({ nav: "act", toolbar: actTb("3 demandes à valider"), content: [waiting(ALL, "bulk"), today()],
  inspector: [
    X("InspectorHeader", { hue: "slate", icon: "truck", title: "6 prix de Grossiste exemple", subtitle: "Proposés par Assistant exemple à 15:52, à partir du 1er déc." }),
    isec("Les prix", "6, le kg", X("Lines", {}, BULK.map((b) => X("Line", { label: b[0], detail: b[3], before: b[4], value: b[5], tight: true })))),
    isec("Ce que ça change", "11 recettes", X("Lines", {},
      X("Line", { label: "Financier noisette", detail: "la plus touchée, par pièce", before: "0,71 €", value: "0,74 €" }))),
    isec("", "", X("Text", { tone: "muted", size: "small" }, "Se valide ou se refuse en entier."),
      decide(B("Refuser"), B("Valider les 6 prix", { variant: "primary" }))),
  ] });

const NEWREC = [["Pâte sucrée", "rouleau", "lavender", "Recette, base", "360 g"], ["Beurre doux 82 %", "beurre", "gold", "Ingrédient", "120 g"], ["Sucre semoule", "sucre", "slate", "Ingrédient", "120 g"], ["Poudre d'amande", "amande", "copper", "Ingrédient", "120 g"], ["Oeufs entiers liquides", "egg", "amber", "Ingrédient", "100 g"], ["Poire au sirop", "poire", "green", "Nouvel article, sans offre", "400 g", true], ["Amandes effilées", "amande", "copper", "Nouvel article, sans offre", "30 g", true]];
const scrReqRecipe = () => scr({ nav: "act", toolbar: actTb("3 demandes à valider"), content: [waiting(ALL, "recipe"), today()],
  inspector: [
    X("InspectorHeader", { hue: "gold", icon: "tarte", title: "Tarte amandine", subtitle: "Proposée par Assistant exemple à 16:05", tags: ["Tartes et flans", "8 parts"] }),
    isec("Composants", "7, dont 2 nouveaux articles", X("List", {}, NEWREC.map((c) => X("ListRow", { hue: c[2], icon: c[1], badgeSize: 28, title: c[0], subtitle: c[3], value: c[4], ...(c[5] ? { subtitleTone: "warn" } : {}) })))),
    isec("Étapes", "4, avec 35 min de travail et 40 min de four", X("Lines", {},
      ["Foncer les cercles de pâte sucrée", "Crémer le beurre, le sucre et l'amande, puis les oeufs", "Garnir, poser les demi-poires, parsemer d'amandes", "Cuire 40 min à 170 °C, four ventilé"].map((s, i) => X("Line", { label: `${i + 1}. ${s}`, tight: true })))),
    isec("Coût de revient", "incomplet", X("Figure", { value: "au moins 0,92 €", unit: "par part" }),
      T("p", { className: "pa-isec-text" }, "Poire au sirop et amandes effilées n'ont pas de prix.")),
    isec("", "", X("Text", { tone: "muted", size: "small" }, "Se valide ou se refuse en entier."),
      decide(B("Refuser"), B("Créer la recette", { variant: "primary" }))),
  ] });

// a request refused: it leaves the list and stays in the journal (proposed)
const refusedEv = ev("slate", "user", "Ce poste", "a refusé de supprimer", "Tarte fine aux pommes", "Demandé par Assistant exemple à 15:40. Rien n'a changé.", "15:44", true);
const scrReqRefused = () => scr({ nav: "act", pill: 2, toolbar: actTb("2 demandes à valider"),
  content: [waiting(["bulk", "recipe"]), today(refusedEv)],
  inspector: [
    X("InspectorHeader", { hue: "gold", icon: "tarte", title: "Tarte fine aux pommes", subtitle: "Suppression refusée par ce poste à 15:44" }),
    isec("La demande", "", X("Lines", {},
      X("Line", { label: "Demandée par", detail: "à 15:40", value: "Assistant exemple" }),
      X("Line", { label: "Refusée par", detail: "à 15:44", value: "Ce poste" }),
      X("Line", { label: "Ce qui a changé", value: "rien" }))),
    isec("", "", X("Actions", { align: "start" }, B("Ouvrir la recette", { icon: "chevron-right" }))),
  ] });

// ---------- Activité: undo ----------
const butterInspector = (subtitle, before, after, lines, actions) => [
  X("InspectorHeader", { hue: "gold", icon: "beurre", title: "Beurre doux 82 %", subtitle }),
  isec("Le changement", "", X("List", {}, X("ListRow", { hue: "slate", icon: "truck", title: "Prix", subtitle: "Laiterie exemple" }, X("Change", { before, after })))),
  isec("Ce que ça change", "6 recettes", X("Lines", {}, lines.map((l) => X("Line", { label: l[0], detail: l[1], before: l[2], value: l[3] })))),
  isec("", "", actions),
];
const BUTTER_UNDO = [["Tartelette citron meringuée", "par pièce", "3,74 €", "3,73 €"], ["Financier noisette", "par pièce", "0,71 €", "0,70 €"], ["Pâte sucrée", "par kg", "4,61 €", "4,56 €"], ["Crème citron", "par kg", "10,25 €", "10,19 €"]];
const butterEv = (sel, tag) => X("EventRow", { hue: "blue", icon: "bot", actor: "Assistant exemple", verb: "a ajouté un prix à", object: "Beurre doux 82 %", detail: "Laiterie exemple, plaque de 1 kg : 9,10 € devient 9,40 €.", time: "14:12", ...(sel ? { selected: true } : {}) }, tag ? X("Tag", {}, tag) : null);
const todayWith = (first, butter) => sec("Aujourd'hui", "", X("List", {}, first, butter,
  ev("blue", "bot", "Assistant exemple", "a créé la recette", "Financier noisette", "8 composants, 5 étapes.", "14:10"),
  ev("slate", "user", "Ce poste", "a modifié", "Tartelette citron meringuée", "Crème citron : 550 g devient 600 g.", "11:32")));
const undoSheet = X("Sheet", { x: 526, width: 460, hue: "blue", icon: "history", title: "Annuler ce changement ?", text: "Le prix de 9,40 € du 12 nov. est retiré : 9,10 € redevient le prix actuel de Beurre doux 82 %. 6 recettes changent de coût." },
  X("Actions", {}, B("Garder"), B("Annuler le changement", { variant: "primary" })));
const scrUndoAsk = () => scr({ nav: "act", pill: 1, toolbar: actTb("1 demande à valider"),
  content: [waiting(["bulk"]), todayWith(null, butterEv(true))],
  inspector: butterInspector("Ajouté par Assistant exemple aujourd'hui à 14:12", "9,10 €", "9,40 €", BUTTER_UNDO.map((l) => [l[0], l[1], l[3], l[2]]), X("Actions", {}, B("Annuler ce changement"))),
  over: undoSheet });
const scrUndone = () => scr({ nav: "act", pill: 1, toolbar: actTb("1 demande à valider"),
  content: [waiting(["bulk"]), todayWith(ev("slate", "user", "Ce poste", "a annulé un changement de", "Beurre doux 82 %", "Le prix de 9,40 € est retiré, 9,10 € redevient le prix actuel.", "14:31", true), butterEv(false, "Annulé"))],
  inspector: butterInspector("Annulé par ce poste aujourd'hui à 14:31", "9,40 €", "9,10 €", BUTTER_UNDO, X("Actions", {}, B("Rétablir le changement"))),
  over: X("UndoBanner", { icon: "history", action: "Rétablir", shortcut: "⇧⌘Z" }, "Changement de Assistant exemple annulé") });

// an entry that can no longer be undone: the same value changed since (proposed)
const scrUndoBlocked = () => scr({ nav: "act", pill: 1, toolbar: actTb("1 demande à valider"),
  content: [waiting(["bulk"]), sec("Aujourd'hui", "", X("List", {},
    ev("slate", "user", "Ce poste", "a modifié", "Tartelette citron meringuée", "Crème citron : 600 g devient 650 g.", "15:02"),
    ev("blue", "bot", "Assistant exemple", "a ajouté un prix à", "Beurre doux 82 %", "Laiterie exemple, plaque de 1 kg : 9,10 € devient 9,40 €.", "14:12"),
    ev("slate", "user", "Ce poste", "a modifié", "Tartelette citron meringuée", "Crème citron : 550 g devient 600 g.", "11:32", true)))],
  inspector: [
    X("InspectorHeader", { hue: "gold", icon: "tartelette", title: "Tartelette citron meringuée", subtitle: "Modifiée par ce poste aujourd'hui à 11:32" }),
    isec("Le changement", "", X("List", {}, X("ListRow", { hue: "lavender", icon: "citron", title: "Crème citron", subtitle: "quantité" }, X("Change", { before: "550 g", after: "600 g" })))),
    isec("", "",
      X("Callout", { tone: "info", compact: true, title: "Ne s'annule plus", icon: "lock" }, T("p", {}, "Crème citron a changé depuis, à 15:02. Annule d'abord ce changement-là."))),
  ] });

// ---------- the screens drawn with Bram on 2026-12-07 for CPT-15.1, 15.13, 16.20 and 16.21 ----------
// ---------- Articles: the list, with "Beurre doux", an article read from a photo that is the butter again ----------
const ARTS = [...ART.slice(0, 2), ["Beurre doux", null, null, null, null, null, "ing", "photo"], ...ART.slice(2)];
const artRows = (selected) => X("Table", { columns: ["Article", "Offre retenue", { label: "Prix", align: "end" }], rows: ARTS.map((a) => {
  const t = TYP[a[6] || "ing"];
  const [icon, hue] = AICON[a[0]] || (a[0] === "Beurre doux" ? ["beurre", "gold"] : [t[2], t[1]]);
  const subtitle = t[0] + (a[0] === "Beurre doux 82 %" || a[0] === "Citron jaune" ? ", 2 offres" : a[7] ? ", lu sur une photo" : "");
  return { ...(a[0] === selected ? { selected: true } : {}), cells: [{ name: { hue, icon, title: a[0], subtitle } }, a[1] ? { offer: a[1], detail: a[2] } : { rate: "Aucune offre", tone: "warn" }, a[3] ? { price: a[3], unit: a[4], since: "depuis le " + a[5] } : ""] };
}) });
const artTb = X("Toolbar", { title: "Articles", subtitle: "16 articles, 2 sans prix" }, X("PopUpButton", { value: "Tous les types" }), X("SearchField", { placeholder: "Chercher un article", shortcut: "⌘F" }), B("Nouvel article", { variant: "primary", icon: "plus" }));
const articles = (selected, inspector, over) => scr({ nav: "ach", item: "art", toolbar: artTb, content: artRows(selected), inspector, over });

// the butter, its two offers and "Comparer les offres" under them
const butter = [
  X("InspectorHeader", { hue: "gold", icon: "beurre", title: "Beurre doux 82 %", tags: ["Ingrédient", "En grammes", "6 recettes"] }),
  isec("Prix de l'offre retenue", "",
    X("Figure", { value: "9,40 €", unit: "/ kg" }),
    T("p", { className: "pa-isec-text" }, "Laiterie exemple, la plaque de 1 kg, depuis le 12 nov. 2026")),
  isec("Offres", "2",
    X("List", {}, X("ListRow", { hue: "slate", icon: "truck", title: "Laiterie exemple", subtitle: "Plaque de 1 kg à 9,40 €", selected: true }, X("Rate", { tone: "good" }, "Retenue")),
      X("ListRow", { hue: "slate", icon: "truck", title: "Grossiste exemple", subtitle: "Carton de 10 kg, 5,3 % de moins" }, B("Retenir", { size: "small" }))),
    X("Actions", { align: "start" }, B("Ajouter une offre", { size: "small", icon: "plus" }), B("Comparer les offres", { size: "small", icon: "scale" }))),
  isec("Sert dans", "6 recettes", X("Lines", {}, ["Tartelette citron meringuée", "Financier noisette", "Pâte sucrée", "Crème citron", "Flan vanille", "Cookie chocolat noisette"]
    .map((n) => X("Line", { label: n }, X("Icon", { name: "chevron-right", size: 14 }))))),
];

// the lemon, with an offer of limes added to it by mistake
const lemon = [
  X("InspectorHeader", { hue: "gold", icon: "citron", title: "Citron jaune", tags: ["Ingrédient", "En grammes", "2 recettes"] }),
  isec("Prix de l'offre retenue", "",
    X("Figure", { value: "3,20 €", unit: "/ kg" }),
    T("p", { className: "pa-isec-text" }, "Primeur exemple, la cagette de 5 kg, depuis le 17 nov. 2026")),
  isec("Offres", "2",
    X("List", {}, X("ListRow", { hue: "slate", icon: "truck", title: "Primeur exemple", subtitle: "Cagette de 5 kg à 16,00 €" }, X("Rate", { tone: "good" }, "Retenue")),
      X("ListRow", { hue: "slate", icon: "truck", title: "Primeur exemple", subtitle: "Filet de citrons verts de 1 kg à 6,20 €", selected: true }, X("IconButton", { icon: "ellipsis", label: "Plus" }))),
    X("Actions", { align: "start" }, B("Ajouter une offre", { size: "small", icon: "plus" }), B("Comparer les offres", { size: "small", icon: "scale" }))),
  isec("Sert dans", "2 recettes", X("Lines", {}, ["Crème citron", "Tartelette citron meringuée"].map((n) => X("Line", { label: n }, X("Icon", { name: "chevron-right", size: 14 }))))),
];
const offerMenu = X("ContextMenu", { x: 996, y: 518, items: [{ label: "Retenir cette offre" }, { label: "Modifier l'offre…" }, "-", { label: "Déplacer vers un autre article…", highlighted: true }, "-", { label: "Supprimer l'offre…" }] });
const moveSheet = X("Sheet", { x: 436, width: 560, hue: "slate", icon: "truck", title: "Déplacer l'offre de Primeur exemple", text: "Filet de 1 kg à 6,20 €. Elle part avec son prix vers l'article que tu choisis." },
  X("SheetPart", {}, X("FieldGrid", {}, field("Vers l'article", X("PopUpButton", { fill: true, icon: "citron", value: "Citron vert" }), "Un article qui se dose en grammes, comme son filet de 1 kg."))),
  X("SheetPart", { divided: true, label: "Ce qui change" }, X("Lines", {},
    X("Line", { label: "Citron vert", detail: "sans offre jusqu'ici", value: "la retient, 6,20 € / kg" }),
    X("Line", { label: "Citron jaune", detail: "garde son offre retenue", value: "3,20 € / kg" }),
    X("Line", { label: "Tartelette citron meringuée", detail: "son zeste de citron vert", value: "a maintenant un coût" }))),
  X("Actions", {}, B("Annuler"), B("Déplacer", { variant: "primary" })));

// merging "Beurre doux" into "Beurre doux 82 %", from the menu of the article
const photoButter = [
  X("InspectorHeader", { hue: "gold", icon: "beurre", title: "Beurre doux", tags: ["Ingrédient", "En grammes", "1 recette"] }),
  isec("Prix de l'offre retenue", "", X("Callout", { tone: "warn", compact: true }, T("p", {}, "Aucune offre, donc aucun prix. Sablé breton a un coût incomplet."))),
  isec("Sert dans", "1 recette", X("Lines", {}, X("Line", { label: "Sablé breton" }, X("Icon", { name: "chevron-right", size: 14 })))),
];
const mergeSheet = X("Sheet", { x: 436, width: 600, hue: "gold", icon: "beurre", title: "Fusionner Beurre doux", text: "Beurre doux disparaît : ses recettes et ses offres passent à l'article que tu gardes." },
  X("SheetPart", {}, X("FieldGrid", {}, field("Garder", X("PopUpButton", { fill: true, icon: "beurre", value: "Beurre doux 82 %" }), "Du même type, Ingrédient. Ses offres et ses prix restent les siens."))),
  X("SheetPart", { divided: true, label: "Ce que la fusion change" }, X("Lines", {},
    X("Line", { label: "Sablé breton", detail: "Beurre doux devient Beurre doux 82 %", value: "0,38 € / pièce" }),
    X("Line", { label: "Offres reprises", value: "aucune" }),
    X("Line", { label: "Offre retenue", detail: "celle de Beurre doux 82 %", value: "Laiterie exemple" }))),
  X("SheetPart", {}, X("Text", { tone: "muted", size: "small" }, "Une recette qui contient les deux garde ses deux lignes. La fusion s'annule depuis Activité.")),
  X("Actions", {}, B("Annuler"), B("Fusionner", { variant: "primary" })));
const articleMenu = X("ContextMenu", { x: 470, y: 282, items: [{ label: "Renommer…" }, { label: "Changer l'icône…" }, "-", { label: "Fusionner avec un autre article…", highlighted: true }, "-", { label: "Supprimer l'article…", shortcut: "⌘⌫" }] });

// ---------- Activité: a merge asked by the assistant ----------
const mergeRow = (on) => {
  const row = X("RequestRow", { hue: "blue", icon: "bot", actor: "Assistant exemple", verb: "propose de fusionner", object: "Beurre doux", detail: "dans Beurre doux 82 %, 1 recette repointée. Demandé à 16:20." },
    B("Refuser", { size: "small" }), B("Valider", { size: "small", variant: "primary" }));
  return on ? T("div", { style: { background: "var(--selected)" } }, row) : row;
};
const scrMergeRequest = () => scr({ nav: "act", pill: 1, toolbar: actTb("1 demande à valider"),
  content: [sec("À valider", "1", X("List", { accent: true }, mergeRow(true))), today()],
  inspector: [
    X("InspectorHeader", { hue: "gold", icon: "beurre", title: "Beurre doux", subtitle: "Fusion demandée par Assistant exemple à 16:20" }),
    isec("Ce que la fusion change", "", X("Lines", {},
      X("Line", { label: "Devient", value: "Beurre doux 82 %" }),
      X("Line", { label: "Recettes repointées", detail: "Sablé breton", value: "1" }),
      X("Line", { label: "Offres reprises", value: "aucune" }),
      X("Line", { label: "Offre retenue", detail: "celle de Beurre doux 82 %", value: "Laiterie exemple" }))),
    isec("Coût", "", X("Lines", {}, X("Line", { label: "Sablé breton", detail: "par pièce", before: "au moins 0,31 €", value: "0,38 €" }))),
    isec("", "", X("Text", { tone: "muted", size: "small" }, "Validée, la fusion s'annule ici."),
      decide(B("Refuser"), B("Fusionner", { variant: "primary" }))),
  ] });

// ---------- Canaux and Appareils: deleting from the "…" menu ----------
const chanTb = (sel) => X("Toolbar", { title: "Canaux", subtitle: "4 canaux de vente" }, X("Segmented", { items: ["Salon de thé", "Commande", "Marché", "Événement"], selected: sel, label: "Canal" }), X("ToolbarSeparator"), B("Nouveau canal", { icon: "plus" }), X("IconButton", { icon: "ellipsis", label: "Plus", variant: "default" }));
const chanSettings = (name, vat, flat, target) => sec(`Réglages du canal ${name}`, "", X("Panel", {},
  X("FieldGrid", { columns: "1.3fr 1fr 1fr 1fr" }, field("Nom", tf(name)), field("TVA par défaut", tf(vat, { numeric: true })), field("Forfait par pièce", tf(flat, { numeric: true })), field("Objectif de taux de marque", tf(target, { numeric: true })))));
const chanMenu = X("ContextMenu", { x: 1010, y: 46, items: [{ label: "Renommer le canal…" }, "-", { label: "Supprimer le canal…", shortcut: "⌘⌫", highlighted: true }] });
const emptyChannel = [chanSettings("Événement", "10 %", "", "30 %"),
  sec("Produits vendus sur ce canal", "aucun", X("EmptyState", { marks: [{ hue: "rose", icon: "party-popper" }], title: "Rien n'est vendu ici", text: "Vends une recette ou un article revendu tel quel sur ce canal pour voir sa marge." }))];
const scrChannelMenu = () => scr({ nav: "ren", item: "chan", toolbar: chanTb(3), content: emptyChannel, over: chanMenu });
const scrChannelDeleted = () => scr({ nav: "ren", item: "chan", toolbar: X("Toolbar", { title: "Canaux", subtitle: "3 canaux de vente" }, X("Segmented", { items: ["Salon de thé", "Commande", "Marché"], selected: 2, label: "Canal" }), X("ToolbarSeparator"), B("Nouveau canal", { icon: "plus" }), X("IconButton", { icon: "ellipsis", label: "Plus", variant: "default" })),
  content: [chanSettings("Marché", "5,5 %", "0,15 €", "35 %")],
  over: X("UndoBanner", { icon: "trash-2", action: "Annuler", shortcut: "⌘Z" }, "Canal Événement supprimé") });
const chanRefused = X("Sheet", { x: 526, width: 460, hue: "signal", icon: "triangle-alert", title: "Marché ne peut pas être supprimé", text: "Ces 5 produits y sont vendus. Retire-les du canal d'abord." },
  X("SheetPart", {}, X("Lines", {}, ["Tartelette citron meringuée", "Flan vanille", "Cookie chocolat noisette", "Financier noisette", "Limonade 33 cl"].map((n) => X("Line", { label: n, tight: true }, X("Icon", { name: "chevron-right", size: 14 }))))),
  X("Actions", {}, B("OK", { variant: "primary" })));
const scrChannelRefused = () => scr({ nav: "ren", item: "chan", toolbar: chanTb(2), content: [chanSettings("Marché", "5,5 %", "0,15 €", "35 %")], over: chanRefused });

const APPS = [["flame", "Four ventilé", "Sert dans 8 recettes", "6 kW", 60], ["cooking-pot", "Plaque à induction", "Sert dans 5 recettes", "3,5 kW", 100], ["blend", "Batteur mélangeur", "Sert dans 6 recettes", "0,8 kW", 100], ["snowflake", "Cellule de refroidissement", "Ne sert dans aucune recette", "1,2 kW", 100]];
const appMenu = X("ContextMenu", { x: 975, y: 338, items: [{ label: "Modifier l'appareil…" }, "-", { label: "Supprimer l'appareil…", shortcut: "⌘⌫", highlighted: true }] });
const scrApplianceMenu = () => scr({ nav: "ren", item: "app",
  toolbar: X("Toolbar", { title: "Appareils", subtitle: "4 appareils dont l'énergie se compte à l'étape" }, B("Nouvel appareil", { icon: "plus" })),
  content: [sec("Appareils", "la puissance de la plaque signalétique", X("List", {},
    APPS.map((a, i) => X("ListRow", { hue: "signal", icon: a[0], title: a[1], subtitle: a[2], ...(i === 3 ? { selected: true } : {}) },
      X("Rate", {}, a[3]),
      T("div", { style: { width: 112 } }, X("MarginBar", { value: a[4], max: 100, tone: "signal", label: `Utilisation ${a[4]} %` })),
      T("span", { className: "pa-num pa-muted", style: { width: 40, textAlign: "right" } }, `${a[4]} %`),
      X("IconButton", { icon: "ellipsis", label: "Plus" })))))],
  over: appMenu });

export const SCREENS_M3 = [
  ["Rapport-fournisseur", "Achats", "Rapport fournisseur, sous Achats", scrReport, "M3"],
  ["Rapport-un-fournisseur", "Achats", "Un fournisseur : ce qui s'achète et ses prix", scrSupplier, "M3"],
  ["Rapport-prix-inchanges", "Achats", "Un fournisseur sans prix changé", scrSupplierFlat, "M3"],
  ["Article-comparer-offres", "Achats", "Comparer les offres d'un article", scrCompare, "M3"],
  ["Article-hausse", "Achats", "Une hausse et les recettes touchées", scrRise, "M3"],
  ["Activite-demandes", "Activité", "Trois demandes à valider, le compteur", scrRequests, "M3"],
  ["Activite-demande-suppression", "Activité", "Demande de suppression", scrReqDelete, "M3"],
  ["Activite-demande-lot", "Activité", "Demande de changement en lot", scrReqBulk, "M3"],
  ["Activite-demande-recette", "Activité", "Demande de création d'une recette", scrReqRecipe, "M3"],
  ["Activite-demande-refusee", "Activité", "Demande refusée", scrReqRefused, "M3"],
  ["Activite-annuler", "Activité", "Annuler un changement", scrUndoAsk, "M3"],
  ["Activite-annule", "Activité", "Changement annulé", scrUndone, "M3"],
  ["Activite-plus-annulable", "Activité", "Changement qui ne s'annule plus", scrUndoBlocked, "M3"],
  ["Article-comparer-bouton", "Achats", "Article, « Comparer les offres »", () => articles("Beurre doux 82 %", butter), "M3"],
  ["Article-offre-menu", "Achats", "Une offre, son menu « … »", () => articles("Citron jaune", lemon, offerMenu), "M3"],
  ["Article-deplacer-offre", "Achats", "Déplacer une offre vers un autre article", () => articles("Citron jaune", lemon, moveSheet), "M3"],
  ["Article-fusionner", "Achats", "Fusionner deux articles", () => articles("Beurre doux", photoButter, mergeSheet), "M3"],
  ["Article-menu-fusion", "Achats", "Le menu de l'article", () => articles("Beurre doux", photoButter, articleMenu), "M3"],
  ["Activite-demande-fusion", "Activité", "Demande de fusion de l'assistant", scrMergeRequest, "M3"],
  ["Canal-menu-supprimer", "Rentabilité", "Supprimer un canal", scrChannelMenu, "M3"],
  ["Canal-supprime", "Rentabilité", "Canal supprimé, son bandeau", scrChannelDeleted, "M3"],
  ["Canal-suppression-refusee", "Rentabilité", "Un canal qui vend encore", scrChannelRefused, "M3"],
  ["Appareil-menu-supprimer", "Rentabilité", "Supprimer un appareil", scrApplianceMenu, "M3"],
];

