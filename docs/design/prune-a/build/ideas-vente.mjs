// Ideas of the catalogue no milestone carries yet, drawn to judge them. Rows: [key, idea, title, build, family].
// Family "Vente": the order book and the made-to-order cakes, workshops and brunches, the history of markets,
// the menu of the tea room, the customer file and its loyalty cards. A sixth area of the sidebar, "Ventes",
// holds them. The model drawn, a proposal only:
// - an order is a customer, a pick-up or a delivery at a day and an hour, and lines: a product of the channel
//   Commande at its price, or a made-to-order cake at a price typed by hand; a quote, a deposit, a balance;
// - a made-to-order cake is an entry of a separate list: sizes with prices typed by hand, options, and an
//   optional recipe that gives its cost; its price is never computed;
// - an event costs what it serves (a recipe made beforehand at its full cost, a recipe made during the event at
//   its material cost only), its packaging, and its own time at the target hourly rate with the share of the
//   workshop; its revenue is its places sold.
// Example data only, in line with the reference (Tartelette 3,74 € full cost, 5,50 € on Commande, 6,90 € at
// the tea room, 5,00 € at the market; Fraisier 14,70 €; 20,00 € de l'heure; 9,00 € the workshop hour).
import { X, T, NAV, screen, B, sec, isec, field, tf } from "./screens.mjs";

// ---------- the frame: a sixth area, Ventes ----------
const V_ITEMS = [{ id: "cmd", label: "Commandes", count: 9 }, { id: "mesure", label: "Sur mesure", count: 5 }, { id: "evt", label: "Événements", count: 4 }, { id: "marches", label: "Marchés", count: 12 }, { id: "carte", label: "Carte" }, { id: "clients", label: "Clients", count: 48 }];
const navV = () => {
  const nav = NAV(true).map((g) => ({ ...g }));
  nav.splice(nav.length - 1, 0, { id: "ven", label: "Ventes", icon: "hand-platter", items: V_ITEMS });
  return nav;
};
const side = (item) => X("Sidebar", { venue: "Pâtisserie exemple", current: "ven", currentItem: item, nav: navV(), status: "Assistant exemple connecté", statusDetail: "par le serveur MCP local" });
const bar = (title, subtitle, ...actions) => X("Toolbar", { title, subtitle }, ...actions);
const back = (title, subtitle, hue, icon, ...actions) => X("Toolbar", { history: true, title, subtitle, hue, icon }, ...actions);
const more = X("IconButton", { icon: "ellipsis", label: "Plus", variant: "default" });
const small = (t) => X("Text", { tone: "muted", size: "small" }, t);
const gap = (n, ...kids) => T("div", { style: { marginTop: n } }, ...kids);

// ---------- Carnet de commandes ----------
// [client, what, hour, mode, total TTC, state]
const DAYS = [
  ["Jeudi 3 décembre", "aujourd'hui", [
    ["Entreprise exemple", "40 financiers, 40 cookies", "16:00", "Retrait", "160,00 €", "payee"],
    ["Voisin exemple", "1 fraisier", "18:00", "Retrait", "38,00 €", "retrait"]]],
  ["Vendredi 4 décembre", "", [
    ["Crèche exemple", "60 chouquettes, 16 parts de flan vanille", "9:30", "Livraison", "96,80 €", "retrait"]]],
  ["Samedi 5 décembre", "", [
    ["Client exemple", "24 tartelettes, 1 fraisier, 1 number cake", "10:00", "Retrait", "290,00 €", "acompte"],
    ["Famille exemple", "24 tartelettes", "11:00", "Retrait", "132,00 €", "payee"],
    ["Mariage exemple", "Pièce montée de 80 parts, 60 tartelettes", "14:00", "Livraison", "850,00 €", "acompte"]]],
  ["Dimanche 6 décembre", "", [
    ["Cliente exemple", "1 entremets framboise pistache", "10:30", "Retrait", "48,00 €", "acompte"],
    ["Baptême exemple", "Number cake de 30 parts", "11:00", "Retrait", "170,00 €", "devis"],
    ["Association exemple", "80 cookies", "15:00", "Retrait", "176,00 €", "devis"]]],
];
const state = (s) => s === "payee" ? X("Rate", { tone: "good" }, "payée")
  : s === "acompte" ? X("Rate", {}, "acompte reçu")
  : s === "devis" ? X("Tag", { tone: "warn" }, "devis sans réponse")
  : X("Rate", {}, "à payer");
const orderRow = (o) => X("ListRow", { hue: "blue", icon: o[3] === "Livraison" ? "truck" : "shopping-bag", title: o[0], subtitle: `${o[1]}, ${o[3].toLowerCase()} à ${o[2]}`, value: o[4], ...(o[0] === "Client exemple" ? { selected: true } : {}) }, state(o[5]));
const cmdBar = (view) => bar("Commandes", "9 cette semaine, 2 devis sans réponse",
  X("Segmented", { items: ["Commandes", "Production"], selected: view, label: "Vue" }), X("PopUpButton", { value: "Cette semaine" }), X("ToolbarSeparator"),
  B("Nouvelle commande", { variant: "primary", icon: "plus" }));
const orderDays = DAYS.map(([d, meta, rows]) => sec(d, [meta, `${rows.length} commande${rows.length > 1 ? "s" : ""}`].filter(Boolean).join(", "), X("List", {}, rows.map(orderRow))));
const weekInspector = [
  isec("Cette semaine", "TTC", X("Figure", { value: "1 960,80 €", unit: "9 commandes" }),
    gap(16, X("Lines", {},
      X("Line", { swatch: "good", label: "Encaissé", detail: "2 payées, 3 acomptes", value: "648,40 €" }),
      X("Line", { swatch: "seg-2", label: "À encaisser", detail: "au retrait ou à la livraison", value: "966,40 €" }),
      X("Line", { swatch: "warn", label: "Devis sans réponse", detail: "2, comptés à part", value: "346,00 €" })))),
  isec("À faire", "", X("List", {},
    X("ListRow", { hue: "signal", icon: "triangle-alert", badgeSize: 28, title: "Baptême exemple", subtitle: "Devis du 24 nov." }, B("Relancer", { size: "small" })),
    X("ListRow", { hue: "signal", icon: "triangle-alert", badgeSize: 28, title: "Association exemple", subtitle: "Devis du 1er déc." }, B("Relancer", { size: "small" })))),
];
const scrOrders = (over) => screen({ side: side("cmd"), toolbar: cmdBar(0), content: orderDays, inspector: weekInspector, over });

// one order: a customer, lines of the channel Commande and a made-to-order cake at a price typed by hand
const scrOrder = () => screen({ side: side("cmd"),
  toolbar: back("Client exemple", "Commande du 26 nov., retrait samedi 5 déc. à 10:00", "blue", "shopping-bag", B("Imprimer le devis", { icon: "printer" }), more),
  content: [
    sec("Ce qui est commandé", "3 lignes, prix TTC", X("List", {},
      X("ListRow", { hue: "gold", icon: "tartelette", title: "Tartelette citron meringuée", subtitle: "5,50 € la pièce, prix du canal Commande", value: "132,00 €" }, X("Stepper", { value: "24" })),
      X("ListRow", { hue: "rose", icon: "fraise", title: "Fraisier", subtitle: "38,00 € l'entremets, prix du canal Commande", value: "38,00 €" }, X("Stepper", { value: "1" })),
      X("ListRow", { hue: "rose", icon: "cake", title: "Number cake, 20 parts", subtitle: "Sur mesure, chiffre 40, vanille fruits rouges" }, X("Tag", {}, "prix à la main"), T("div", { style: { width: 96 } }, tf("120,00 €", { align: "end", numeric: true }))),
      X("ListAddRow", { icon: "search" }, "Ajouter une recette ou un gâteau sur mesure"))),
    sec("Retrait ou livraison", "", X("Panel", {}, X("FieldGrid", { columns: "auto 1fr 0.6fr", align: "end" },
      field("Mode", X("Segmented", { items: ["Retrait", "Livraison"], label: "Mode" })),
      field("Jour", tf("sam. 5 déc. 2026", { numeric: true })),
      field("Heure", tf("10:00", { numeric: true }))))),
    sec("Note", "", X("Panel", {}, field("Pour le gâteau", tf("Écrire « Joyeux anniversaire », bougies à part")))),
  ],
  inspector: [
    X("InspectorHeader", { hue: "slate", icon: "user", title: "Client exemple", subtitle: "3e commande, client depuis sept. 2026" }),
    isec("À payer", "TTC", X("Figure", { value: "290,00 €" }),
      gap(16, X("Lines", {},
        X("Line", { label: "Devis", detail: "envoyé le 26 nov.", value: "accepté" }),
        X("Line", { label: "Acompte, 30 %", detail: "reçu le 27 nov., virement", value: "87,00 €", valueTone: "good" }),
        X("Line", { label: "Reste au retrait", value: "203,00 €", total: true }))),
      X("Actions", {}, B("Encaisser le solde", { variant: "primary" }))),
    isec("Marge de la commande", "hors taxes", X("Lines", {},
      X("Line", { label: "Chiffre d'affaires", value: "274,88 €" }),
      X("Line", { label: "Coût complet", detail: "tartelettes, boîtes, fraisier", value: "111,18 €" }),
      X("Line", { label: "Number cake", detail: "aucune recette reliée", value: "sans coût", valueTone: "warn" }),
      X("Line", { label: "Au plus", value: "163,70 €", total: true })),
      gap(12, X("Actions", { align: "start" }, B("Relier une recette", { size: "small" })))),
  ] });

// a new order, as a sheet over the list
const newOrder = X("Sheet", { x: 386, width: 560, hue: "blue", icon: "shopping-bag", title: "Nouvelle commande" },
  X("SheetPart", {}, X("FieldGrid", { columns: "1.4fr 1fr 0.6fr" },
    field("Client", X("PopUpButton", { icon: "user", value: "Cliente exemple", width: "100%" })),
    field("Le", tf("ven. 11 déc. 2026", { numeric: true })),
    field("À", tf("17:00", { numeric: true }))),
    gap(12, X("Segmented", { items: ["Retrait", "Livraison"], label: "Mode" }))),
  X("SheetPart", { divided: true, label: "Ce qui est commandé" }, X("List", {},
    X("ListRow", { hue: "copper", icon: "paris-brest", badgeSize: 28, title: "Paris-brest individuel", subtitle: "4,80 € la pièce", value: "28,80 €" }, X("Stepper", { value: "6" })),
    X("ListRow", { hue: "rose", icon: "buche", badgeSize: 28, title: "Bûche, 8 parts", subtitle: "Sur mesure" }, T("div", { style: { width: 88 } }, tf("42,00 €", { align: "end", numeric: true, focused: true }))),
    X("ListAddRow", { icon: "search" }, "Ajouter une recette ou un gâteau sur mesure"))),
  X("SheetPart", { divided: true }, X("FieldGrid", { columns: "1fr 1fr", align: "end" },
    field("Acompte", tf("30 %", { align: "end", numeric: true })),
    X("Lines", {}, X("Line", { label: "Total TTC", value: "70,80 €", total: true, tight: true }), X("Line", { label: "Acompte", value: "21,24 €", tight: true })))),
  X("Actions", {}, B("Annuler"), B("Enregistrer le devis"), B("Créer la commande", { variant: "primary" })));

// what the orders ask of production this week: confirmed orders only, rounded up to whole batches
const PRODN = [
  ["Tartelette citron meringuée", "gold", "tartelette", "", "", "84", "", "84", "7 de 12"],
  ["Financier noisette", "amber", "financier", "40", "", "", "", "40", "2 de 30"],
  ["Cookie chocolat noisette", "amber", "cookie", "40", "", "", "", "40", "2 de 24"],
  ["Chouquettes", "copper", "chou", "", "60", "", "", "60", "1 de 60"],
  ["Flan vanille", "gold", "flan", "", "16", "", "", "16", "2 de 8"],
  ["Fraisier", "rose", "fraise", "1", "", "", "", "1", "1 de 2"],
  ["Entremets framboise pistache", "rose", "entremets", "", "", "", "1", "1", "1 de 2"],
];
const end = (label) => ({ label, align: "end" });
const prodTable = X("Table", {
  columns: ["Recette", end("Jeu."), end("Ven."), end("Sam."), end("Dim."), end("Fournées")],
  rows: PRODN.map((p, i) => ({ ...(i === 0 ? { selected: true } : {}), cells: [{ name: { hue: p[1], icon: p[2], title: p[0] } }, ...p.slice(3, 7).map((v) => (v ? { text: v } : "")), { text: p[8], numeric: false }] })) });
const scrProduction = () => screen({ side: side("cmd"), toolbar: cmdBar(1),
  content: [
    sec("Par recette", "commandes confirmées, sans les 2 devis", prodTable),
    sec("Sur mesure", "2", X("List", {},
      X("ListRow", { hue: "rose", icon: "cake", title: "Number cake, 20 parts", subtitle: "Client exemple, samedi 10:00" }, X("Tag", { tone: "warn" }, "aucune recette")),
      X("ListRow", { hue: "rose", icon: "chou", title: "Pièce montée, 80 parts", subtitle: "Mariage exemple, samedi 14:00" }, X("Rate", {}, "240 chouquettes")))),
  ],
  inspector: [
    isec("Le travail", "cette semaine", X("Figure", { value: "10 h 45", unit: "sans le sur mesure" }),
      gap(12, X("MarginBar", { value: 10.75, max: 26.5, tone: "signal", label: "10 h 45 sur 26 h 30" })),
      gap(8, small("Sur 26 h 30 de production, du jeudi au dimanche."))),
    isec("Bases à préparer", "pour les tartelettes", X("Lines", {},
      X("Line", { label: "Pâte sucrée", detail: "7 fois 360 g", value: "2,52 kg" }),
      X("Line", { label: "Crème citron", detail: "7 fois 600 g", value: "4,20 kg" }),
      X("Line", { label: "Meringue italienne", detail: "7 fois 300 g", value: "2,10 kg" }))),
    isec("", "", X("Actions", { align: "start" }, B("Imprimer", { icon: "printer" }))),
  ] });

// ---------- Gâteaux sur mesure: a separate list, prices typed by hand ----------
const MESURE = [
  ["Number cake", "cake", "10, 20 ou 30 parts", "dès 65,00 €", null, "oui"],
  ["Pièce montée", "chou", "40 à 120 parts", "6,50 € la part", "Chouquettes", "oui"],
  ["Layer cake fruits rouges", "fraise", "8 à 20 parts", "dès 48,00 €", "Fraisier", "oui"],
  ["Bûche", "buche", "6 ou 8 parts", "dès 36,00 €", "Entremets framboise pistache", "décembre"],
  ["Gâteau à étages", "entremets", "sur devis", "sur devis", null, "non"],
];
const scrMesure = () => screen({ side: side("mesure"),
  toolbar: bar("Sur mesure", "5 gâteaux, prix à la main", X("SearchField", { placeholder: "Chercher", shortcut: "⌘F", width: 160 }), B("Nouveau gâteau", { variant: "primary", icon: "plus" })),
  content: X("Table", { columns: ["Gâteau", end("Prix TTC"), "Recette du coût", "Vitrine"],
    rows: MESURE.map((m, i) => ({ ...(i === 0 ? { selected: true } : {}), cells: [{ name: { hue: "rose", icon: m[1], title: m[0], subtitle: m[2] } }, { text: m[3] }, m[4] ? { text: m[4], numeric: false } : { rate: "aucune recette", tone: "warn" }, m[5] === "non" ? { text: "non", tone: "muted", numeric: false } : { text: m[5], numeric: false }] })),
    add: "Nouveau gâteau sur mesure" }),
  inspector: [
    X("InspectorHeader", { hue: "rose", icon: "cake", title: "Number cake", subtitle: "Commandé 3 fois en 2026" }),
    isec("Prix à la main", "TTC, par taille", X("List", {},
      ...[["10 parts", "65,00 €"], ["20 parts", "120,00 €"], ["30 parts", "170,00 €"]].map(([s, p], i) => X("ListRow", { title: s }, T("div", { style: { width: 96 } }, tf(p, { align: "end", numeric: true, ...(i === 1 ? { focused: true } : {}) })))),
      X("ListAddRow", {}, "Ajouter une taille"))),
    isec("Options", "", T("div", { style: { display: "flex", flexWrap: "wrap", gap: 6 } },
      X("Chip", { selected: true }, "Vanille fruits rouges"), X("Chip", {}, "Chocolat"), X("Chip", {}, "Citron"), X("Chip", {}, "Fleurs, 8,00 €"), X("Chip", { icon: "plus" }, "Option"))),
    isec("Coût", "", X("Lines", {}, X("Line", { label: "Recette", detail: "aucune, donc aucune marge" }, B("Relier", { size: "small" }))),
      gap(8, X("Lines", {}, X("Line", { label: "Sur la vitrine", detail: "affiché" }, B("Voir", { size: "small", icon: "globe" }))))),
  ] });

// ---------- Ateliers et brunchs ----------
const fill = (n, of, tone) => T("div", { style: { display: "flex", alignItems: "center", gap: 10 } },
  T("div", { style: { width: 88 } }, X("MarginBar", { value: n, max: of, tone: tone || "signal", label: `${n} sur ${of}` })),
  T("span", { className: "pa-num pa-muted", style: { width: 48, fontSize: 12 } }, `${n} sur ${of}`));
const evRow = (e, sel) => X("ListRow", { hue: "lavender", icon: e[1], title: e[0], subtitle: e[2], value: e[3], ...(sel ? { selected: true } : {}) },
  fill(e[4], e[5]), T("div", { style: { width: 112, display: "flex", justifyContent: "flex-end" } }, e[6] ? X("Rate", { tone: e[7] }, e[6]) : X("Tag", { tone: "warn" }, e[8])));
const EVENTS = [
  ["Atelier tartelettes citron", "chef-hat", "Samedi 12 déc., 14:00, 45,00 € la place", "225,00 €", 5, 6, "23,4 %", "bad"],
  ["Brunch de décembre", "utensils", "Dimanche 20 déc., 10:30, 28,00 € le couvert", "532,00 €", 19, 24, "35,9 %", "warn"],
  ["Atelier choux", "chef-hat", "Samedi 9 janv., 14:00, 55,00 € la place", "330,00 €", 6, 6, "41,2 %", "good"],
  ["Brunch de janvier", "utensils", "Dimanche 24 janv., 10:30, 28,00 € le couvert", "112,00 €", 4, 24, null, null, "rentable dès 10"],
];
const PAST = [
  ["Atelier macarons", "chef-hat", "Samedi 21 nov.", "330,00 €", 6, 6, "38,5 %", "warn"],
  ["Brunch de novembre", "utensils", "Dimanche 22 nov.", "616,00 €", 22, 24, "40,9 %", "good"],
];
const scrEvents = () => screen({ side: side("evt"),
  toolbar: bar("Événements", "4 à venir, objectif 40 %", X("Segmented", { items: ["Tout", "Ateliers", "Brunchs"], label: "Type" }), X("ToolbarSeparator"), B("Nouvel événement", { variant: "primary", icon: "plus" })),
  content: [
    sec("À venir", "places vendues, taux de marque", X("List", {}, EVENTS.map((e, i) => evRow(e, i === 0)))),
    sec("Passés", "novembre", X("List", {}, PAST.map((e) => evRow(e)))),
  ] });

const rateBar = (v, tone) => T("div", { style: { display: "flex", alignItems: "center", gap: 12, marginTop: 12 } },
  X("Rate", { tone }, String(v).replace(".", ",") + " %"), T("div", { style: { flex: 1 } }, X("MarginBar", { value: v, target: 40, max: 60, tone, label: `Taux de marque ${String(v).replace(".", ",")} %, objectif 40 %` })));
// a workshop: what the participants make counts at its material cost only, the time is the event's
const people = [["Client exemple", "1 place, payée le 20 nov.", "payé"], ["Cliente exemple", "1 place, payée le 22 nov.", "payé"], ["Famille exemple", "2 places, payées le 25 nov.", "payé"], ["Voisin exemple", "1 place", null]];
const scrAtelier = () => screen({ side: side("evt"),
  toolbar: back("Atelier tartelettes citron", "Samedi 12 déc., 14:00 à 17:00, 5 places sur 6", "lavender", "chef-hat", B("Imprimer la liste", { icon: "printer" }), more),
  content: [
    sec("Inscriptions", "5 places sur 6", X("List", {},
      people.map((p) => X("ListRow", { hue: "slate", icon: "user", badgeSize: 28, title: p[0], subtitle: p[1] }, p[2] ? X("Rate", { tone: "good" }, p[2]) : X("Tag", { tone: "warn" }, "à payer"))),
      X("ListAddRow", {}, "Inscrire quelqu'un"))),
    sec("Ce qui est fait et servi", "pour 6", X("List", {},
      X("ListRow", { hue: "gold", icon: "tartelette", title: "Tartelette citron meringuée", subtitle: "Faite pendant l'atelier, à la matière seule", value: "19,20 €" }, X("Stepper", { value: "24" })),
      X("ListRow", { hue: "blue", icon: "boite", title: "Boîte à tartelette", subtitle: "Emballage", value: "6,72 €" }, X("Stepper", { value: "24" })),
      X("ListRow", { hue: "green", icon: "the", title: "Thé vert en vrac", subtitle: "Ingrédient", value: "0,91 €" }, X("Stepper", { value: "24 g" })),
      X("ListAddRow", { icon: "search" }, "Ajouter une recette ou un article"))),
    sec("Le temps", "", X("Panel", {}, X("FieldGrid", { columns: "1fr 1fr 1.4fr" },
      field("Préparation", tf("1 h", { align: "end", numeric: true })),
      field("Animation", tf("3 h", { align: "end", numeric: true })),
      field("Appareil et durée", T("div", { style: { display: "flex", gap: 6 } }, X("PopUpButton", { icon: "flame", value: "Four ventilé", width: "100%" }), tf("50 min", { align: "end", numeric: true, width: 76 })))))),
  ],
  inspector: [
    isec("Marge", "à 5 places, hors taxes", X("Figure", { value: "43,91 €", unit: "sur 187,50 €" }),
      rateBar(23.4, "bad"),
      gap(10, T("p", { className: "pa-isec-text" }, T("span", { className: "pa-bad" }, "Il faudrait 57,50 € la place pour atteindre 40 %."))),
      gap(4, small("Complet, à 6 places : 36,2 %."))),
    isec("Coût complet", "143,59 €", X("Lines", {},
            X("Line", { swatch: "seg-1", label: "Matière et emballages", value: "26,83 €" }),
      X("Line", { swatch: "seg-2", label: "Main d'oeuvre", detail: "4 h à 20,00 € de l'heure", value: "80,00 €" }),
      X("Line", { swatch: "seg-4", label: "Part de l'atelier", detail: "4 h à 9,00 € de l'heure", value: "36,00 €" }),
      X("Line", { swatch: "seg-3", label: "Énergie", detail: "four ventilé, 50 min", value: "0,76 €" }),
      X("Line", { label: "Coût complet", value: "143,59 €", total: true }))),
    isec("Prix", "TVA 20 %", X("FieldGrid", { columns: "1fr 1fr" }, field("La place, TTC", tf("45,00 €", { align: "end", numeric: true })), field("Places", tf("6", { align: "end", numeric: true })))),
  ] });

// a brunch: a menu per cover, recipes made beforehand at their full cost, and the covers it takes
const MENU = [
  ["gold", "flan", "Flan vanille", "Recette, coût complet", "1 part", "1,92 €"],
  ["amber", "financier", "Financier noisette", "Recette, coût complet", "2 pièces", "1,42 €"],
  ["gold", "tartelette", "Tartelette citron meringuée", "Recette, coût complet", "1 pièce", "3,74 €"],
  ["amber", "egg", "Oeufs entiers liquides", "Ingrédient", "100 g", "0,46 €"],
  ["blue", "milk", "Lait entier", "Ingrédient", "20 cl", "0,23 €"],
  ["green", "the", "Thé vert en vrac", "Ingrédient", "4 g", "0,15 €"],
];
const scrBrunch = () => screen({ side: side("evt"),
  toolbar: back("Brunch de décembre", "Dimanche 20 déc., 10:30 à 13:30, 19 couverts sur 24", "lavender", "utensils", B("Inscriptions", { icon: "user" }), more),
  content: [
    sec("Par couvert", "7,92 €", X("List", {},
      MENU.map((m) => X("ListRow", { hue: m[0], icon: m[1], badgeSize: 28, title: m[2], subtitle: m[3], value: m[5] }, X("Stepper", { value: m[4] }))),
      X("ListAddRow", { icon: "search" }, "Ajouter une recette ou un article"))),
    sec("Le temps", "5 h 30", X("Panel", {}, X("FieldGrid", { columns: "1fr 1fr 1fr" },
      field("Mise en place", tf("1 h 30", { align: "end", numeric: true })),
      field("Service", tf("3 h", { align: "end", numeric: true })),
      field("Rangement", tf("1 h", { align: "end", numeric: true }))))),
  ],
  inspector: [
    isec("Marge", "à 19 couverts, hors taxes", X("Figure", { value: "173,66 €", unit: "sur 483,64 €" }), rateBar(35.9, "warn")),
    isec("Combien de couverts", "", X("Lines", {},
      X("Line", { label: "Sans perte", value: "dès 10" }),
      X("Line", { label: "Objectif de 40 %", value: "dès 22" }),
      X("Line", { label: "Complet, à 24", value: "42,8 %", valueTone: "good" })),
      gap(8, small("28,00 € le couvert TTC, TVA 10 %."))),
    isec("Coût complet", "309,98 €", X("Lines", {},
      X("Line", { swatch: "seg-1", label: "Ce qui est servi", detail: "7,92 € par couvert", value: "150,48 €" }),
      X("Line", { swatch: "seg-2", label: "Main d'oeuvre", detail: "5 h 30 à 20,00 € de l'heure", value: "110,00 €" }),
      X("Line", { swatch: "seg-4", label: "Part de l'atelier", detail: "5 h 30 à 9,00 € de l'heure", value: "49,50 €" }),
      X("Line", { label: "Coût complet", value: "309,98 €", total: true }))),
  ] });

// ---------- Historique des marchés ----------
const MK = [
  ["Marché exemple du samedi", "Samedi 28 nov., pluie", "212", [19, "warn"], "599,20 €"],
  ["Marché de Noël exemple", "Dimanche 22 nov., sec", "344", [6, "good"], "812,20 €"],
  ["Marché exemple du samedi", "Samedi 21 nov., sec", "268", [9, "good"], "612,80 €"],
  ["Marché exemple du samedi", "Samedi 14 nov., sec", "281", [7, "good"], "641,00 €"],
  ["Marché exemple du samedi", "Samedi 7 nov., pluie", "190", [21, "warn"], "431,60 €"],
  ["Marché exemple du samedi", "Samedi 31 oct., sec", "259", [10, "good"], "590,20 €"],
];
const sold = (name, n, of, ca, note, tone) => X("Line", { label: name, detail: note || `${n} sur ${of}`, ...(tone ? { detailTone: tone } : {}), value: ca });
const scrMarkets = () => screen({ side: side("marches"),
  toolbar: bar("Marchés", "12 marchés depuis septembre", X("PopUpButton", { value: "Tous les marchés" }), X("ToolbarSeparator"), B("Saisir un marché", { icon: "plus" })),
  content: X("Table", { columns: ["Marché", end("Pièces vendues"), end("Invendus"), end("Ventes TTC")],
    rows: MK.map((m, i) => ({ ...(i === 0 ? { selected: true } : {}), cells: [{ name: { hue: "green", icon: "store", title: m[0], subtitle: m[1] } }, { text: m[2] }, { rate: m[3][0] + " %", tone: m[3][1] }, { text: m[4] }] })),
    add: "Saisir les ventes d'un marché" }),
  inspector: [
    X("InspectorHeader", { hue: "green", icon: "store", title: "Samedi 28 nov.", subtitle: "Marché exemple du samedi, pluie" }),
    isec("Vendu sur apporté", "212 sur 262", X("Lines", {},
      sold("Tartelette citron meringuée", 34, 40, "170,00 €"),
      sold("Flan vanille", 22, 40, "83,60 €", "22 sur 40, 18 invendus", "warn"),
      sold("Financier noisette", 60, 60, "96,00 €", "60 sur 60, épuisé à 10:40", "good"),
      sold("Cookie chocolat noisette", 48, 72, "105,60 €", "48 sur 72, 24 invendus", "warn"),
      sold("Limonade 33 cl", 48, 50, "144,00 €"))),
    isec("Lecture", "Assistant exemple, 12 marchés",
      T("div", { style: { display: "flex", gap: 12, alignItems: "flex-start" } }, X("Badge", { hue: "blue", icon: "bot", size: 28 }),
        T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } },
          X("Text", {}, "Les samedis de pluie, tu vends 25 % de moins. Apporte 15 flans et 20 cookies de moins."),
          X("Text", {}, "Les financiers manquent 4 samedis sur 5, avant 11:00. 20 de plus se vendraient."))),
      gap(12, X("Actions", { align: "start" }, B("Demander", { size: "small", icon: "sparkles" })))),
  ] });

// ---------- Carte du salon de thé ----------
// the QR code is an image of the shared menu: dark on white in both appearances, so that it reads
const QR = (() => {
  const n = 25, finder = (x, y) => [[0, 0], [n - 7, 0], [0, n - 7]].some(([a, b]) => x >= a && x < a + 7 && y >= b && y < b + 7);
  const inFinder = (x, y) => { for (const [a, b] of [[0, 0], [n - 7, 0], [0, n - 7]]) { if (x >= a && x < a + 7 && y >= b && y < b + 7) { const i = x - a, j = y - b; return i === 0 || i === 6 || j === 0 || j === 6 || (i >= 2 && i <= 4 && j >= 2 && j <= 4); } } return null; };
  const cells = [];
  for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) {
    const on = finder(x, y) ? inFinder(x, y) : ((x * 7 + y * 13 + x * y * 3) % 7) < 3;
    cells.push(T("i", { style: { background: on ? "#1b1220" : "transparent" } }));
  }
  return T("div", { role: "img", "aria-label": "QR code de la carte", style: { width: 150, height: 150, padding: 12, background: "#ffffff", border: "1px solid var(--line)", borderRadius: 10, display: "grid", gridTemplateColumns: `repeat(${n}, 1fr)`, gridTemplateRows: `repeat(${n}, 1fr)` } }, ...cells);
})();
// [name, hue, icon, subtitle, price TTC, rate, tone, season]
const PAT = [
  ["Tartelette citron meringuée", "gold", "tartelette", "Tartes et flans", "6,90 €", "40,3 %", "good"],
  ["Flan vanille", "gold", "flan", "Tartes et flans", "4,50 €", "53,1 %", "good"],
  ["Éclair café", "copper", "eclair", "Choux", "4,80 €", "55,1 %", "good"],
  ["Paris-brest individuel", "copper", "paris-brest", "Choux", "5,20 €", "39,1 %", "warn"],
  ["Tarte fine aux pommes", "gold", "tarte", "Tartes et flans", "5,20 €", "65,3 %", "good", "automne et hiver"],
];
const BOI = [
  ["Thé vert, la théière", "green", "theiere", "4,50 €", null, null],
  ["Chocolat chaud", "copper", "chocolat-chaud", "4,80 €", null, null, "hiver"],
  ["Café", "copper", "coffee", "2,20 €"],
  ["Limonade 33 cl", "blue", "cup-soda", "3,50 €"],
];
const menuRow = (m) => X("ListRow", { hue: m[1], icon: m[2], title: m[0], subtitle: m[3], value: m[4], figure: true }, m[7] ? X("Tag", {}, m[7]) : null, X("Rate", { tone: m[6] }, m[5]));
const drinkRow = (d, off) => X("ListRow", { hue: off ? "grey" : d[1], icon: d[2], title: d[0], ...(off ? { subtitle: off } : {}), value: d[3], figure: true }, d[6] ? X("Tag", {}, d[6]) : null);
const scrCarte = () => screen({ side: side("carte"),
  toolbar: bar("Carte", "Salon de thé, hiver 2026", X("Segmented", { items: ["Hiver", "Printemps", "Été", "Automne"], selected: 0, label: "Saison" }), X("ToolbarSeparator"), B("Ajouter à la carte", { icon: "plus" })),
  content: [
    sec("Pâtisseries", "5, prix TTC, taux de marque du salon", X("List", {}, PAT.map(menuRow))),
    sec("Thés et boissons", "4", X("List", {}, BOI.map((d) => drinkRow(d)))),
    sec("Hors saison", "2", X("List", {},
      drinkRow(["Citronnade maison", "gold", "limonade", "4,00 €"], "été"),
      drinkRow(["Tarte aux fraises", "rose", "fraise", "5,80 €"], "printemps et été"))),
  ],
  inspector: [
    isec("La carte partagée", "mise à jour aujourd'hui",
      T("div", { style: { display: "flex", justifyContent: "center", padding: "4px 0 16px" } }, QR),
      X("Lines", {}, X("Line", { label: "Lien", value: "carte.exemple.fr" }), X("Line", { label: "Image", detail: "A5, pour le comptoir", value: "PNG" })),
      gap(12, X("Actions", { align: "start" }, B("Copier le lien", { size: "small" }), B("Exporter l'image", { size: "small", icon: "download" })))),
    isec("Ce qui change en hiver", "", X("Lines", {},
      X("Line", { label: "Entrent", detail: "chocolat chaud, tarte fine", value: "2" }),
      X("Line", { label: "Sortent", detail: "citronnade, tarte aux fraises", value: "2" }))),
  ] });

// ---------- Fidélité: the customer file, cards read by NFC ----------
const CLIENTS = [
  ["Client exemple", "7 sur 10", "3", "aujourd'hui"],
  ["Cliente exemple", "10 sur 10", "1", "hier"],
  ["Voisin exemple", "2 sur 10", "1", "28 nov."],
  ["Famille exemple", null, "2", "21 nov."],
  ["Entreprise exemple", null, "4", "30 nov."],
  ["Mariage exemple", null, "1", "15 oct."],
];
const stamps = (n, of) => T("div", { style: { display: "grid", gridTemplateColumns: "repeat(5, 28px)", gap: 8 } },
  Array.from({ length: of }, (_, i) => i < n ? X("Badge", { hue: "copper", icon: "coffee", size: 28 })
    : T("span", { style: { width: 28, height: 28, boxSizing: "border-box", borderRadius: 8, border: "1.5px dashed var(--line-strong)" } })));
const scrClients = () => screen({ side: side("clients"),
  toolbar: bar("Clients", "48 clients, 31 cartes", X("SearchField", { placeholder: "Chercher un client", shortcut: "⌘F", width: 200 }), B("Nouveau client", { variant: "primary", icon: "plus" })),
  content: [
    X("List", { accent: true }, X("ListRow", { hue: "blue", icon: "tag", title: "Carte lue : Client exemple", subtitle: "Lecteur du comptoir, à 14:18" }, B("Ajouter un tampon", { size: "small", variant: "primary" }))),
    sec("Clients", "48", X("Table", { columns: ["Client", "Carte", end("Commandes"), end("Dernière visite")],
      rows: CLIENTS.map((c, i) => ({ ...(i === 0 ? { selected: true } : {}), cells: [{ name: { hue: "slate", icon: "user", title: c[0] } }, c[1] ? (c[1] === "10 sur 10" ? { rate: "10 sur 10, offert", tone: "good" } : { text: c[1] }) : { text: "sans carte", tone: "muted", numeric: false }, { text: c[2] }, { text: c[3], numeric: false }] })) })),
  ],
  inspector: [
    X("InspectorHeader", { hue: "slate", icon: "user", title: "Client exemple", subtitle: "Depuis sept. 2026", tags: ["Carte 04A1", "3 commandes"] }),
    isec("Fidélité", "un tampon par visite", stamps(7, 10), gap(12, small("Encore 3 : une pâtisserie offerte."))),
    isec("Commandes", "3", X("Lines", {},
      X("Line", { label: "Samedi 5 déc.", detail: "number cake, tartelettes", value: "290,00 €" }),
      X("Line", { label: "12 oct.", detail: "1 fraisier", value: "38,00 €" }),
      X("Line", { label: "20 sept.", detail: "24 tartelettes", value: "132,00 €" }))),
    isec("Contact", "", X("FieldGrid", {}, field("E-mail", tf("client@exemple.fr")), field("Note", tf("Retrait plutôt le matin"))), X("Actions", {}, B("Enregistrer", { variant: "primary" }))),
  ] });

export const IDEAS_VENTE = [
  ["Vente-commandes", "Carnet de commandes", "Commandes de la semaine, idée", () => scrOrders(), "Vente"],
  ["Vente-commande", "Carnet de commandes", "Une commande, idée", scrOrder, "Vente"],
  ["Vente-commande-nouvelle", "Carnet de commandes", "Nouvelle commande, idée", () => scrOrders(newOrder), "Vente"],
  ["Vente-commandes-production", "Carnet de commandes", "Ce que les commandes demandent, idée", scrProduction, "Vente"],
  ["Vente-sur-mesure", "Gâteaux sur mesure", "Gâteaux sur mesure, prix à la main, idée", scrMesure, "Vente"],
  ["Vente-evenements", "Ateliers et brunchs", "Événements à venir, idée", scrEvents, "Vente"],
  ["Vente-atelier", "Ateliers et brunchs", "Un atelier, inscriptions et marge, idée", scrAtelier, "Vente"],
  ["Vente-brunch", "Ateliers et brunchs", "Un brunch, coût par couvert, idée", scrBrunch, "Vente"],
  ["Vente-marches", "Historique des marchés", "Marchés passés et lecture, idée", scrMarkets, "Vente"],
  ["Vente-carte", "Carte du salon de thé", "Carte de saison et carte partagée, idée", scrCarte, "Vente"],
  ["Vente-clients", "Fidélité", "Fichier client et cartes NFC, idée", scrClients, "Vente"],
];
