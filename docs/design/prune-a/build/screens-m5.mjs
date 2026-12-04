// The screens of milestone M5, drawn ahead of its tickets. Rows as in SCREENS: [key, area, title, build, milestone].
// M5: supplier invoices read from a photo or a PDF, feeding the dated prices. The reading is the one the IA page
// proposed (branch claude/ai-in-app-0c0861, "IA-facture"): the model reads, the core matches each line to an
// article and an offer, nothing is written before the person confirms, the offer retained never moves. Every
// screen is a proposal.
import { X, T, NAV, screen, B, sec, isec, field, tf, AICON, ART, TYP, artHead, nsheet, nbtn, glyph, appIcon, BLUE, nfield, FAV } from "./screens.mjs";

// ---------- the frame: Factures under Achats ----------
const navM5 = (articles) => NAV(true).map((g) => (g.id === "ach" ? { ...g, items: [{ ...g.items[0], count: articles }, g.items[1], { id: "fac", label: "Factures", count: 11 }] } : g));
const side = (current, currentItem, articles = 15) => X("Sidebar", { venue: "Pâtisserie exemple", current, ...(currentItem ? { currentItem } : {}), nav: navM5(articles), status: "Assistant exemple connecté", statusDetail: "par le serveur MCP local" });

// ---------- the invoices of November, fictional ----------
// number, supplier, date, lines, amount excluding VAT, state
const FAC = [
  ["Photo du 2 déc.", null, "2 déc.", "", "", "wait"],
  ["EX-2041", "Laiterie exemple", "28 nov.", "5", "152,80 €", "review"],
  ["MX-7713", "Minoterie exemple", "26 nov.", "2", "96,00 €"],
  ["GR-55102", "Grossiste exemple", "24 nov.", "9", "318,45 €"],
  ["EX-2033", "Laiterie exemple", "21 nov.", "4", "131,40 €"],
  ["PR-0912", "Primeur exemple", "19 nov.", "3", "84,20 €"],
  ["EX-2026", "Laiterie exemple", "14 nov.", "4", "118,70 €"],
  ["CH-338", "Chocolatier exemple", "12 nov.", "1", "148,00 €"],
  ["EX-2019", "Laiterie exemple", "7 nov.", "4", "109,50 €"],
  ["PR-0898", "Primeur exemple", "5 nov.", "4", "100,00 €"],
  ["EM-1207", "Emballages exemple", "3 nov.", "2", "25,55 €"],
];
const facTable = X("Table", { columns: ["Facture", "Date", { label: "Lignes", align: "end" }, { label: "Montant HT", align: "end" }, "État"], rows: FAC.map((f) => ({
  ...(f[5] === "review" ? { flagged: true } : {}),
  cells: [{ name: f[1] ? { hue: "slate", icon: "receipt", title: f[0], subtitle: f[1] } : { hue: "grey", icon: "camera", title: f[0], subtitle: "Pas encore lue" } },
    { text: f[2] + " 2026" }, f[3], f[4],
    f[5] === "wait" ? { rate: "Attend le réseau", tone: "warn" } : f[5] === "review" ? { rate: "À relire, 1 ligne à relier", tone: "warn" } : { text: "Enregistrée", tone: "muted" }],
})) });
const facToolbar = X("Toolbar", { title: "Factures", subtitle: "Novembre, 10 factures, 1 à relire" },
  X("PopUpButton", { value: "Tous les fournisseurs" }), X("SearchField", { placeholder: "Chercher une facture", shortcut: "⌘F", width: 200 }), B("Lire une facture…", { variant: "primary", icon: "receipt" }));
const scrFac = (over) => screen({ side: side("ach", "fac"), toolbar: facToolbar, content: facTable, over });
const readMenu = X("ContextMenu", { x: 1000, y: 46, items: [{ label: "Choisir un fichier…", shortcut: "⌘O", highlighted: true }, "-", { label: "Prendre une photo avec l'iPhone" }, { label: "Numériser avec l'iPhone" }] });

// a drop on the window: the list under a veil, two files under the pointer
const docGlyph = (size, color) => T("span", { style: { display: "flex", color } }, glyph("doc", size));
const drop = [
  T("div", { style: { position: "absolute", zIndex: 20, left: 248, top: 68, right: 16, bottom: 16, borderRadius: 12, border: "2px dashed var(--accent)", background: "var(--selected)", opacity: 0.96, display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center", gap: 12 } },
    X("Badge", { hue: "slate", icon: "receipt", size: 44 }),
    T("b", { className: "pa-display", style: { fontSize: 20 } }, "Dépose pour lire 2 factures"),
    T("span", { className: "pa-hint" }, "PDF ou photo"),
    // what leaves the Mac is said before it leaves, as for the photo of a recipe (epic 24)
    T("span", { className: "pa-hint", style: { maxWidth: 420, textAlign: "center" } }, "Elles partent chez Anthropic pour être lues, avec les noms de tes articles et de tes fournisseurs. Environ 2 centimes la facture.")),
  T("div", { style: { position: "absolute", zIndex: 21, left: 790, top: 520, display: "flex", flexDirection: "row", alignItems: "flex-end" } },
    T("div", { style: { width: 44, height: 56, borderRadius: 6, background: "var(--surface)", boxShadow: "var(--shadow-float)", display: "flex", alignItems: "center", justifyContent: "center", transform: "rotate(-6deg)" } }, docGlyph(26, "var(--muted)")),
    T("div", { style: { width: 44, height: 56, marginLeft: -24, borderRadius: 6, background: "var(--surface)", boxShadow: "var(--shadow-float)", display: "flex", alignItems: "center", justifyContent: "center", transform: "rotate(4deg)" } }, docGlyph(26, "var(--muted)")),
    T("span", { style: { marginLeft: -10, marginBottom: 44, minWidth: 20, height: 20, borderRadius: 10, background: "#e5302a", color: "#fff", fontSize: 12, fontWeight: 700, display: "flex", alignItems: "center", justifyContent: "center" } }, "2")),
];

// the open panel of the system, on the folder of invoices: as `openPanel` of screens.mjs
const PDFS = [["facture-laiterie-EX-2041.pdf", "28 nov. 2026 à 16:02", "212 Ko", true, true], ["IMG_0412.HEIC", "2 déc. 2026 à 08:47", "2,1 Mo", true, true], ["facture-minoterie-MX-7713.pdf", "26 nov. 2026 à 11:20", "96 Ko", true], ["facture-grossiste-GR-55102.pdf", "24 nov. 2026 à 09:14", "188 Ko", true], ["Comptoir 2026-12-01.comptoir", "1 déc. 2026 à 18:04", "412 Ko", false]];
const openInvoices = nsheet(760, 64,
  T("div", { style: { display: "flex", height: 420 } },
    T("div", { style: { width: 176, padding: "16px 10px", boxSizing: "border-box", background: "var(--menu-line)", display: "flex", flexDirection: "column", gap: 2, fontSize: 13 } },
      T("span", { style: { fontSize: 11, fontWeight: 700, color: "var(--menu-muted)", padding: "0 8px 6px" } }, "Favoris"),
      FAV.map(([n, ic, on]) => T("div", { style: { display: "flex", alignItems: "center", gap: 8, height: 26, padding: "0 8px", borderRadius: 6, ...(on ? { background: "var(--menu-line)" } : {}) } },
        T("span", { style: { color: BLUE, display: "flex" } }, ["clock", "house", "download"].includes(ic) ? X("Icon", { name: ic, size: 15 }) : glyph(ic, 15)), n))),
    T("div", { style: { flex: 1, display: "flex", flexDirection: "column", minWidth: 0 } },
      T("div", { style: { display: "flex", alignItems: "center", gap: 10, padding: "12px 16px", borderBottom: "1px solid var(--menu-line)" } },
        X("Icon", { name: "chevron-left", size: 16 }), T("span", { style: { opacity: 0.35, display: "flex" } }, X("Icon", { name: "chevron-right", size: 16 })),
        T("b", { style: { flex: 1, fontSize: 13, fontWeight: 700 } }, "Factures"), nfield("Rechercher", 160)),
      T("div", { style: { display: "flex", padding: "6px 16px", fontSize: 11, color: "var(--menu-muted)", borderBottom: "1px solid var(--menu-line)" } }, T("span", { style: { flex: 1 } }, "Nom"), T("span", { style: { width: 170 } }, "Date de modification"), T("span", { style: { width: 60, textAlign: "right" } }, "Taille")),
      T("div", { style: { flex: 1, padding: "4px 8px" } }, PDFS.map(([n, d, sz, ok, on]) => T("div", { style: { display: "flex", alignItems: "center", gap: 8, height: 26, padding: "0 8px", borderRadius: 6, fontSize: 13, ...(on ? { background: BLUE, color: "#fff" } : {}), ...(ok ? {} : { opacity: 0.4 }) } },
        T("span", { style: { display: "flex", color: on ? "#fff" : "var(--menu-muted)" } }, ok ? glyph("doc", 15) : appIcon(16)),
        T("span", { style: { flex: 1 } }, n), T("span", { style: { width: 170, fontSize: 12, opacity: 0.8 } }, d), T("span", { style: { width: 60, textAlign: "right", fontSize: 12, opacity: 0.8 } }, sz)))),
      T("div", { style: { display: "flex", justifyContent: "flex-end", gap: 8, padding: 16, borderTop: "1px solid var(--menu-line)" } }, T("div", { style: { width: 100, display: "flex" } }, nbtn("Annuler")), T("div", { style: { width: 100, display: "flex" } }, nbtn("Lire", "default"))))));

// ---------- an invoice read ----------
const MONO = "ui-monospace, Menlo, monospace";
const PAPER = [["BEURRE DX 82% PLQ 1KG X10", "96,00"], ["CREME LIQ 35% UHT 1L X6", "24,90"], ["LAIT ENTIER 1L X12", "13,80"], ["MASCARPONE 500G X4", "13,60"], ["PARTICIPATION LIVRAISON", "4,50"]];
// the PDF as Aperçu shows it: white in both appearances
const pline = (a, b, props = {}) => T("div", { style: { display: "flex", justifyContent: "space-between", gap: 8, padding: "1px 4px", margin: "0 -4px", borderRadius: 3, ...props } }, T("span", {}, a), T("span", {}, b));
const paper = T("div", { style: { background: "#fffdf9", color: "#2b2326", borderRadius: 6, boxShadow: "0 0 0 1px var(--line), 0 2px 8px rgba(0,0,0,.08)", padding: "16px 16px 14px", fontFamily: MONO, fontSize: 10, lineHeight: "15px" } },
  T("b", { style: { fontSize: 11 } }, "LAITERIE EXEMPLE"), T("div", {}, "Facture EX-2041"), T("div", { style: { marginBottom: 10 } }, "Date : 28/11/2026"),
  T("div", { style: { borderTop: "1px solid #d8d0d0", paddingTop: 6, display: "flex", flexDirection: "column" } }, PAPER.map(([a, b], i) => pline(a, b, i === 3 ? { background: "#fbe3ea" } : {}))),
  T("div", { style: { borderTop: "1px solid #d8d0d0", marginTop: 6, paddingTop: 6 } }, pline("TOTAL HT", "152,80", { fontWeight: 700 }), pline("TVA 5,5 %", "8,40"), pline("TOTAL TTC", "161,20")));

const qty = (t) => T("span", { className: "pa-muted pa-num", style: { fontSize: 12 } }, t);
const rowLine = (n, sel) => [
  X("ListRow", { hue: "gold", icon: "beurre", badgeSize: 28, title: "Beurre doux 82 %", subtitle: "« BEURRE DX 82% PLQ 1KG X10 », plaque de 1 kg", selected: sel === 0 }, qty("10 plaques"), X("Change", { before: "9,40 €", after: "9,60 €", tone: "bad" })),
  X("ListRow", { hue: "blue", icon: "creme", badgeSize: 28, title: "Crème liquide 35 %", subtitle: "« CREME LIQ 35% UHT 1L X6 », brique de 1 l" }, qty("6 briques"), X("Change", { before: "4,10 €", after: "4,15 €", tone: "bad" })),
  X("ListRow", { hue: "blue", icon: "milk", badgeSize: 28, title: "Lait entier", subtitle: "« LAIT ENTIER 1L X12 », brique de 1 l" }, qty("12 briques"), X("Rate", {}, "inchangé, 1,15 €")),
  n === "created"
    ? X("ListRow", { hue: "blue", icon: "creme", badgeSize: 28, title: "Mascarpone 40 %", subtitle: "« MASCARPONE 500G X4 », pot de 500 g" }, qty("4 pots"), X("Tag", {}, "créé"), T("b", { className: "pa-num" }, "6,80 € / kg"))
    : X("ListRow", { hue: "signal", icon: "triangle-alert", badgeSize: 28, title: "« MASCARPONE 500G X4 »", subtitle: "Aucun article reconnu", subtitleTone: "warn", flagged: sel !== 3, selected: sel === 3 }, qty("4 × 3,40 €"), B("Relier…", { size: "small" })),
  X("ListRow", { hue: "grey", icon: "truck", badgeSize: 28, title: "Participation livraison", subtitle: "Pas un article" }, qty("4,50 €"), X("Rate", {}, "laissée")),
];
const readPage = (sel, inspector) => screen({ side: side("ach", "fac"),
  toolbar: X("Toolbar", { history: true, title: "Facture EX-2041", subtitle: "Laiterie exemple, 28 nov. 2026, 1 ligne à relier", hue: "slate", icon: "receipt" },
    X("IconButton", { icon: "ellipsis", label: "Plus", variant: "default" }), B("Enregistrer 2 prix", { variant: "primary" })),
  content: [
    sec("La facture", "", X("Panel", {}, X("FieldGrid", { columns: "1.3fr 0.9fr 1.1fr 0.9fr" },
      field("Fournisseur", X("PopUpButton", { fill: true, value: "Laiterie exemple" })), field("Numéro", tf("EX-2041")),
      field("Prix valables à partir du", tf("28 nov. 2026", { numeric: true })), field("Montant HT", tf("152,80 €", { numeric: true, align: "end" }))))),
    sec("Lignes", "5, dont 2 hausses", T("div", {}, X("List", {}, rowLine(null, sel)),
      T("div", { style: { marginTop: 12 } }, X("Lines", {}, X("Line", { label: "Total des lignes", detail: "égal au montant de la facture", detailTone: "good", value: "152,80 €" }))))),
  ],
  inspector });
const fileInspector = [
  isec("Le fichier", "facture-laiterie-EX-2041.pdf", paper),
  isec("", "", X("Lines", {}, X("Line", { label: "Lue", detail: "par Anthropic, à ta demande", value: "aujourd'hui à 14:38" }), X("Line", { label: "Pages", value: "1" }), X("Line", { label: "Ce qui est parti", detail: "la facture, les noms de tes articles et de tes fournisseurs", value: "2 centimes" })),
    X("Actions", {}, B("Ouvrir dans Aperçu"))),
];
// a line not recognised: link it to an article, or create the article with its first offer
const unknownInspector = [
  isec("Ligne 4", "", T("div", { style: { fontFamily: MONO, fontSize: 12, padding: "8px 10px", borderRadius: 8, background: "var(--surface-sunken)", boxShadow: "0 0 0 1px var(--line)" } }, "MASCARPONE 500G X4"),
    T("div", { style: { marginTop: 12 } }, X("Lines", {}, X("Line", { label: "Quantité", value: "4 pots de 500 g" }), X("Line", { label: "Prix unitaire HT", detail: "soit 6,80 € le kg", value: "3,40 €" })))),
  isec("Relier à un article", "", X("SearchField", { placeholder: "Chercher un article", value: "mascarpone", width: 304 }),
    T("span", { className: "pa-hint", style: { display: "block", marginTop: 8 } }, "Aucun article de ce nom.")),
  isec("Ou le créer", "",
    X("FieldGrid", {}, field("Nom", tf("Mascarpone 40 %", { focused: true })),
      field("Type", X("Segmented", { items: ["Ingrédient", "Emballage", "Revendu"], size: "small", label: "Type" })),
      field("Se dose en", X("Segmented", { items: ["Grammes", "Pièces", "Litres"], size: "small", label: "Se dose en" }))),
    T("div", { style: { marginTop: 16 } }, X("Lines", {}, X("Line", { label: "Première offre", detail: "Laiterie exemple, pot de 500 g", value: "6,80 € / kg" }))),
    X("Actions", {}, B("Créer et relier", { variant: "primary" }))),
];
// a price that rose: what it changes, and what stays
const priceInspector = [
  X("InspectorHeader", { hue: "gold", icon: "beurre", title: "Beurre doux 82 %", subtitle: "Laiterie exemple, plaque de 1 kg, l'offre retenue" }),
  isec("Le nouveau prix", "à partir du 28 nov. 2026", X("Figure", { value: "9,60 €", unit: "/ kg" }),
    T("div", { style: { marginTop: 12 } }, X("Lines", {}, X("Line", { label: "Prix précédent", detail: "depuis le 12 nov. 2026", value: "9,40 €" }), X("Line", { label: "Hausse", value: "2,1 %", valueTone: "bad" })))),
  isec("Ce que ça change", "6 recettes", X("Lines", {},
    X("Line", { label: "Tartelette citron meringuée", detail: "par pièce", before: "3,74 €", value: "3,75 €" }),
    X("Line", { label: "Financier noisette", detail: "par pièce", before: "0,71 €", value: "0,72 €" }),
    X("Line", { label: "Pâte sucrée", detail: "par kg", before: "4,61 €", value: "4,66 €" }),
    X("Line", { label: "Tartelette au Marché", detail: "objectif 35 %", before: "11,9 %", value: "11,7 %", valueTone: "bad" }),
    X("Line", { label: "3 autres recettes", detail: "moins d'un centime" }))),
  isec("Moins cher ailleurs", "", X("List", {}, X("ListRow", { hue: "slate", icon: "truck", badgeSize: 28, title: "Grossiste exemple", subtitle: "8,90 € / kg, carton de 10 kg" }, B("Voir", { size: "small" })))),
];

// ---------- the prices recorded, dated by the invoice ----------
const NEW = { "Beurre doux 82 %": ["9,60 €", "28 nov."], "Crème liquide 35 %": ["4,15 €", "28 nov."], "Mascarpone 40 %": ["6,80 €", "28 nov."] };
const ARTS = [...ART.slice(0, 3), ["Mascarpone 40 %", "Laiterie exemple", "pot de 500 g", "6,80 €", "kg", "28 nov.", null, true], ...ART.slice(3)];
const artTableM5 = X("Table", { columns: ["Article", "Offre retenue", { label: "Prix", align: "end" }], rows: ARTS.map((a) => {
  const t = TYP[a[6] || "ing"], n = NEW[a[0]], ic = a[7] ? ["creme", "blue"] : AICON[a[0]] || [t[2], t[1]];
  return { ...(a[0] === "Beurre doux 82 %" ? { selected: true } : {}), cells: [{ name: { hue: ic[1], icon: ic[0], title: a[0], subtitle: t[0] + (a[0] === "Beurre doux 82 %" ? ", 2 offres" : a[7] ? ", nouveau" : "") } },
    a[1] ? { offer: a[1], detail: a[2] } : { rate: "Aucune offre", tone: "warn" },
    a[3] ? { price: n ? n[0] : a[3], unit: a[4], since: "depuis le " + (n ? n[1] + ", facture EX-2041" : a[5]) } : ""] };
}) });
const savedInspector = [artHead,
  isec("Prix de l'offre retenue", "",
    X("Figure", { value: "9,60 €", unit: "/ kg" }),
    T("p", { className: "pa-isec-text", style: { marginBottom: 16 } }, "Laiterie exemple, la plaque de 1 kg, depuis le 28 nov. 2026"),
    X("PriceChart", { width: 304, height: 132, min: 8.85, max: 9.7, days: 90, label: "Le prix du beurre depuis septembre", points: [{ day: 0, value: 8.95, text: "8,95 €", date: "4 sept." }, { day: 28, value: 9.1, text: "9,10 €", date: "2 oct." }, { day: 69, value: 9.4, text: "9,40 €", date: "12 nov." }, { day: 85, value: 9.6, text: "9,60 €", date: "28 nov." }] })),
  isec("D'où vient ce prix", "", X("Lines", {},
    X("Line", { label: "Facture EX-2041", detail: "Laiterie exemple, 28 nov. 2026" }, X("Icon", { name: "chevron-right", size: 14 })),
    X("Line", { label: "Enregistré par", value: "Ce poste, à 14:40" }))),
];
const artToolbarM5 = X("Toolbar", { title: "Articles", subtitle: "16 articles, 1 sans prix" }, X("PopUpButton", { value: "Tous les types" }), X("SearchField", { placeholder: "Chercher un article", shortcut: "⌘F" }), B("Nouvel article", { variant: "primary", icon: "plus" }));
const scrSaved = () => screen({ side: side("ach", "art", 16), toolbar: artToolbarM5, content: artTableM5, inspector: savedInspector,
  over: X("UndoBanner", { icon: "check" }, "3 prix enregistrés depuis la facture EX-2041") });

// ---------- real spending per supplier, from the invoices read ----------
// supplier, invoices in November, amount, share of the month
const SPEND = [["Laiterie exemple", 4, "512,40 €", 39.9], ["Grossiste exemple", 1, "318,45 €", 24.8], ["Primeur exemple", 2, "184,20 €", 14.3], ["Chocolatier exemple", 1, "148,00 €", 11.5], ["Minoterie exemple", 1, "96,00 €", 7.5], ["Emballages exemple", 1, "25,55 €", 2.0]];
const share = (v) => v.toFixed(1).replace(".", ",") + " %";
const scrSpend = () => screen({ side: side("ach", "sup"),
  toolbar: X("Toolbar", { title: "Fournisseurs", subtitle: "6 fournisseurs, 1 284,60 € d'achats en novembre" },
    X("Segmented", { items: ["Novembre", "3 mois", "12 mois"], selected: 0, label: "Période" }), X("ToolbarSeparator"), B("Nouveau fournisseur", { variant: "primary", icon: "plus" })),
  content: [
    sec("Achats de novembre", "hors taxes, d'après 10 factures lues", T("div", {}, X("List", {},
      SPEND.map((s, i) => X("ListRow", { hue: "slate", icon: "truck", title: s[0], subtitle: `${s[1]} facture${s[1] > 1 ? "s" : ""}`, ...(i === 0 ? { selected: true } : {}) },
        T("div", { style: { width: 140 } }, X("MarginBar", { value: s[3], max: 50, tone: "signal", label: `Part du mois ${share(s[3])}` })),
        T("span", { className: "pa-num pa-muted", style: { width: 52, textAlign: "right" } }, share(s[3])),
        T("span", { className: "pa-row-figure", style: { width: 112, textAlign: "right" } }, s[2])))),
      T("div", { style: { marginTop: 12 } }, X("Lines", {}, X("Line", { label: "Total", value: "1 284,60 €", total: true }))))),
  ],
  inspector: [
    X("InspectorHeader", { hue: "slate", icon: "truck", title: "Laiterie exemple", subtitle: "Minimum de commande : 60 €" }),
    isec("Achats de novembre", "", X("Figure", { value: "512,40 €", unit: "hors taxes" }), T("p", { className: "pa-isec-text" }, "4 factures, 39,9 % des achats du mois.")),
    isec("Par mois", "", X("Lines", {}, X("Line", { label: "Novembre", value: "512,40 €" }), X("Line", { label: "Octobre", value: "468,90 €" }), X("Line", { label: "Septembre", value: "420,80 €" }), X("Line", { label: "Sur 3 mois", value: "1 402,10 €", total: true }))),
    isec("Ce qui s'y achète le plus", "novembre", X("Lines", {},
      X("Line", { label: "Beurre doux 82 %", detail: "28 plaques", value: "268,80 €" }),
      X("Line", { label: "Crème liquide 35 %", detail: "27 briques", value: "112,05 €" }),
      X("Line", { label: "Lait entier", detail: "63 briques", value: "72,45 €" }),
      X("Line", { label: "Le reste", detail: "2 articles et la livraison", value: "59,10 €" }))),
  ] });

const M = (key, title, build) => [key, "Factures", title + ", proposé", build, "M5"];
export const SCREENS_M5 = [
  M("M5-factures", "Factures, lire une facture", () => scrFac(readMenu)),
  M("M5-deposer", "Déposer une facture sur la fenêtre", () => scrFac(drop)),
  M("M5-ouvrir", "Choisir le fichier", () => scrFac(openInvoices)),
  M("M5-lecture", "La facture lue, ligne par ligne", () => readPage(-1, fileInspector)),
  M("M5-ligne-inconnue", "Une ligne à relier ou créer", () => readPage(3, unknownInspector)),
  M("M5-hausse", "Un prix en hausse et ce qu'il change", () => readPage(0, priceInspector)),
  M("M5-prix-enregistres", "Les prix enregistrés à la date de la facture", scrSaved),
  M("M5-depenses", "Les achats réels par fournisseur", scrSpend),
];
