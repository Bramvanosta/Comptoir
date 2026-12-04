// The milestone V, sales and accounts, drawn with Bram on 2026-12-04 (decisions.md, "Sales and accounts,
// milestone V"). Shown on the canvas page "En cours" until he confirms it. Comptoir keeps every sale from
// every book (the till of the tea room, the orders, the markets), at whatever precision is at hand; the
// payments and the spending; ties them to the bank statement and the cash counted; and says what is missing
// before the month goes to the accountant. It takes no payment (the till is SumUp, outside), writes no quote
// or invoice (the accountant's tool does) and keeps no accounts.
// Example data only, fictional, in line with the reference: the Tartelette at 5,00 € at the market,
// 5,50 € on Commande, 6,90 € at the tea room; SumUp's card fee at 1,75 %.
import { X, T, NAV, screen, B, sec, isec, field, tf } from "./screens.mjs";

// ---------- the frame: two areas, Ventes and Comptes ----------
const NAV_V = [{ id: "cmd", label: "Commandes", count: 9 }, { id: "marches", label: "Marchés", count: 12 }, { id: "salon", label: "Salon de thé" }, { id: "clients", label: "Clients", count: 48 }];
const NAV_C = [{ id: "mois", label: "Le mois" }, { id: "banque", label: "Banque", count: 3 }, { id: "especes", label: "Espèces" }, { id: "depenses", label: "Dépenses", count: 23 }];
const navV = () => {
  const nav = NAV(true).map((g) => ({ ...g }));
  nav.unshift({ id: "dash", label: "Tableau de bord", icon: "house" });
  nav.splice(nav.length - 1, 0, { id: "ven", label: "Ventes", icon: "hand-platter", items: NAV_V }, { id: "cpt", label: "Comptes", icon: "euro", items: NAV_C });
  return nav;
};
const side = (current, item) => X("Sidebar", { venue: "Pâtisserie exemple", current, currentItem: item, nav: navV(), status: "Assistant exemple connecté", statusDetail: "par le serveur MCP local" });
const bar = (title, subtitle, ...actions) => X("Toolbar", { title, subtitle }, ...actions);
const back = (title, subtitle, hue, icon, ...actions) => X("Toolbar", { history: true, title, subtitle, hue, icon }, ...actions);
const more = X("IconButton", { icon: "ellipsis", label: "Plus", variant: "default" });
const small = (t) => X("Text", { tone: "muted", size: "small" }, t);
const gap = (n, ...kids) => T("div", { style: { marginTop: n } }, ...kids);
const end = (label, width) => ({ label, align: "end", ...(width ? { width } : {}) });
const MONO = "ui-monospace, Menlo, monospace";
const HAND = "'Bradley Hand', 'Segoe Print', 'Comic Sans MS', cursive";
// a text area: the field of TextField, several lines high
const area = (text, focused) => T("div", { className: "pa-field" + (focused ? " is-focused" : ""), style: { height: "auto", minHeight: 96, alignItems: "flex-start", padding: "8px 10px", whiteSpace: "normal", lineHeight: "19px" } }, text);
// what the assistant takes from a sentence or a photo, and what it proposes: said, then estimated
const said = X("Tag", {}, "dit");
const guessed = X("Tag", { tone: "warn" }, "estimé");

// ---------- Le mois: every book, every payment, and what is missing ----------
const BOOKS = [
  ["copper", "coffee", "Salon de thé", "Caisse SumUp, 26 jours, importée le 1er déc.", "6 412,40 €", { rate: "complet", tone: "good" }],
  ["blue", "shopping-bag", "Commandes", "14 commandes, 1 paiement à rapprocher", "2 184,60 €", { rate: "1 point", tone: "warn" }],
  ["green", "store", "Marchés", "4 marchés saisis sur 5", "2 582,40 €", { rate: "1 point", tone: "warn" }],
];
const MEANS = [
  ["Carte", "SumUp, frais de 1,75 % déduits", "7 840,20 €", "7 703,00 € reçus", "good"],
  ["Espèces", "caisse et marchés", "1 920,60 €", "20,00 € d'écart", "warn"],
  ["Virements", "commandes", "1 260,60 €", "64,00 € sans commande", "warn"],
  ["Chèques", "remis le 30 nov.", "158,00 €", "remis", "good"],
];
const TODO = [
  ["green", "store", "Marché du samedi 28 nov., pas saisi", "208,68 € de carte sur le relevé l'attendent", "Saisir"],
  ["signal", "coins", "Espèces : 20,00 € de moins que prévu", "Compté 514,60 €, attendu 534,60 €", "Expliquer"],
  ["signal", "euro", "Virement de 64,00 € du 18 nov.", "Aucune commande en face", "Associer"],
  ["blue", "shopping-bag", "Ticket de caisse du 21 nov., 203,00 €", "Le solde de la commande Client exemple ?", "C'est le même"],
];
const monthBar = () => bar("Novembre 2026", "11 179,40 € de ventes, 4 points à régler", X("PopUpButton", { value: "Novembre" }), X("ToolbarSeparator"), B("Exporter pour le comptable…", { variant: "primary", icon: "download" }));
const monthInspector = [
  isec("Novembre", "TTC", X("Figure", { value: "11 179,40 €", unit: "de ventes" }),
    gap(16, X("Lines", {},
      X("Line", { swatch: "seg-1", label: "Dont TVA collectée", detail: "5,5 %, 10 % et 20 %", value: "812,36 €" }),
      X("Line", { swatch: "seg-2", label: "Dépenses", detail: "23 dépenses", value: "4 286,50 €" })))),
  isec("Rapproché", "", X("Lines", {},
    X("Line", { label: "Banque", detail: "61 lignes sur 64", value: "3 à associer", valueTone: "warn" }),
    X("Line", { label: "Espèces", detail: "compté le 30 nov.", value: "− 20,00 €", valueTone: "warn" }),
    X("Line", { label: "Carnets", detail: "salon, commandes, marchés", value: "1 manque", valueTone: "warn" }))),
  isec("Pour le prévisionnel", "", X("Lines", {},
    X("Line", { label: "Ventes pièce par pièce", value: "81 %" }),
    X("Line", { label: "Réparties par l'assistant", value: "12 %" }),
    X("Line", { label: "Total seul", value: "7 %" })),
    gap(8, small("Plus c'est précis, plus le prévisionnel l'est."))),
];
const scrMonth = (over) => screen({ side: side("cpt", "mois"), toolbar: monthBar(), over,
  content: [
    sec("Ce qui manque", "4", X("List", {}, TODO.map((t, i) => X("ListRow", { hue: t[0], icon: t[1], badgeSize: 28, title: t[2], subtitle: t[3], flagged: i < 3 }, B(t[4], { size: "small" }))))),
    sec("Les carnets", "ventes TTC", X("Table", { columns: ["Carnet", end("Ventes"), end("État", "120px")],
      rows: BOOKS.map((b) => ({ cells: [{ name: { hue: b[0], icon: b[1], title: b[2], subtitle: b[3] } }, { text: b[4] }, b[5]] })) })),
    sec("Les paiements", "attendu, puis retrouvé", X("Table", { columns: ["Moyen", end("Attendu"), end("Retrouvé", "180px")],
      rows: MEANS.map((m) => ({ cells: [{ name: { hue: "slate", icon: m[0] === "Espèces" ? "coins" : m[0] === "Carte" ? "receipt-euro" : "euro", title: m[0], subtitle: m[1] } }, { text: m[2] }, { rate: m[3], tone: m[4] }] })) })),
  ],
  inspector: monthInspector });

// the export of the month for the accountant
const exportSheet = X("Sheet", { x: 330, width: 620, hue: "slate", icon: "download", title: "Exporter novembre", text: "Pour ton comptable, qui fait les comptes et les déclarations." },
  X("SheetPart", { label: "Ce que l'export contient" }, X("Lines", {},
    X("Line", { label: "Les ventes", detail: "par jour, par carnet et par moyen de paiement", value: "Excel" }),
    X("Line", { label: "La TVA collectée", detail: "par taux", value: "Excel" }),
    X("Line", { label: "Les dépenses", detail: "avec la TVA déductible", value: "Excel" }),
    X("Line", { label: "La banque et les espèces", detail: "chaque ligne avec ce qui l'explique", value: "Excel" }))),
  X("SheetPart", { divided: true }, X("Callout", { tone: "warn", icon: "triangle-alert", title: "4 points ouverts", compact: true }, "L'export reste possible : une note les nomme pour ton comptable.")),
  X("SheetPart", { divided: true }, X("FieldGrid", { columns: "auto 1fr", align: "center" },
    field("Clôturer novembre", X("Segmented", { items: ["Après l'export", "Pas encore"], selected: 1, label: "Clôturer" })),
    small("Un mois clôturé ne change plus ; une correction va dans le mois en cours."))),
  X("Actions", {}, B("Annuler"), B("Exporter", { variant: "primary" })));

// ---------- Marchés: what was brought, what was sold, at whatever precision ----------
// [date, weather, brought, sold, unsold rate and tone, takings, precision]
// [date, market, weather, brought, sold, unsold, sales, precision]; the weather is fetched for the place and the day
const MK = [
  ["Samedi 28 nov.", "Marché exemple du samedi", "pluie, 6°", "262", "", null, "212,40 € en carte", "pas saisi"],
  ["Dimanche 22 nov.", "Marché de Noël exemple", "sec, 4°", "366", "344", [6, "good"], "897,00 €", "pièce par pièce"],
  ["Samedi 21 nov.", "Marché exemple du samedi", "sec, 9°", "296", "268", [9, "good"], "612,80 €", "réparti"],
  ["Samedi 14 nov.", "Marché exemple du samedi", "sec, 11°", "", "", null, "641,00 €", "total seul"],
  ["Samedi 7 nov.", "Marché exemple du samedi", "pluie, 8°", "240", "190", [21, "warn"], "431,60 €", "réparti"],
];
const precision = (p) => p === "pas saisi" || p === "à saisir" ? { rate: p, tone: "warn" } : { text: p, tone: p === "total seul" ? "muted" : undefined, numeric: false };
// À venir: the markets planned, prepared or not; Passés: those held, entered at any precision
const marketsBar = (view = "past", sub = "Novembre, 5 marchés, 1 à saisir", month = "Novembre") => bar("Marchés", view === "past" ? sub : "5 à venir, 1 préparé",
  X("Segmented", { items: ["À venir", "Passés", "Tout"], selected: view === "past" ? 1 : 0, label: "Marchés" }), ...(view === "past" ? [X("PopUpButton", { value: month })] : []), X("ToolbarSeparator"),
  view === "past" ? B("Saisir un marché", { variant: "primary", icon: "plus" }) : B("Prévoir un marché", { variant: "primary", icon: "calendar" }));
// a market that comes back proposes its next date; Préparer adds it, every Saturday from then on, and opens its preparation
const nextMarket = X("Callout", { tone: "info", icon: "store", title: "Samedi 5 déc., Marché exemple du samedi ?" }, T("div", { style: { display: "flex", alignItems: "center", gap: 12 } },
  T("span", { style: { flex: 1 } }, "Tu y es chaque samedi depuis le 12 sept. Pluie annoncée, 7°."),
  B("Pas ce samedi", { size: "small" }), B("Préparer", { size: "small", variant: "primary" })));
const scrMarkets = (over, rows = MK, bar = marketsBar(), propose = false) => screen({ side: side("ven", "marches"), toolbar: bar, over,
  content: [...(propose ? [nextMarket] : []), X("Table", { columns: ["Marché", "Météo", end("Apporté"), end("Vendu"), end("Invendus"), end("Ventes TTC"), "Précision"],
    rows: rows.map((m, i) => ({ ...(i === 0 ? { flagged: true } : {}), cells: [{ name: { hue: "green", icon: "store", title: m[0], subtitle: m[1] } },
      { text: m[2], numeric: false, tone: m[2].startsWith("pluie") ? undefined : "muted" }, m[3] ? { text: m[3] } : "", m[4] ? { text: m[4] } : "", m[5] ? { rate: m[5][0] + " %", tone: m[5][1] } : "", m[6] ? { text: m[6] } : "", precision(m[7])] })),
    add: "Saisir un marché" })] });

// the markets to come: planned once or coming back, prepared or not, one cancelled
// the prepared one: 45 + 30 + 60 + 55 + 30 = 220 pieces, 646,00 € if everything goes
const UPCOMING = [
  ["Samedi 5 déc.", "Marché exemple du samedi, chaque samedi", "pluie annoncée, 7°", "220", "646,00 €", ["préparé", "good"]],
  ["Samedi 12 déc.", "Marché exemple du samedi, chaque samedi", "", "", "", ["à préparer"]],
  ["Dimanche 13 déc.", "Marché de Noël exemple", "", "", "", ["à préparer"]],
  ["Samedi 19 déc.", "Marché exemple du samedi, chaque samedi", "", "", "", ["à préparer"]],
  ["Samedi 26 déc.", "Marché exemple du samedi, fermé entre les fêtes", "", "", "", ["annulé", "muted"]],
];
const scrMarketsUpcoming = (over) => screen({ side: side("ven", "marches"), toolbar: marketsBar("upcoming"), over,
  content: X("Table", { columns: ["Marché", "Météo", end("Apporté"), end("Ventes attendues"), "État"],
    rows: UPCOMING.map((m, i) => ({ ...(i === 0 ? { selected: true } : {}), cells: [{ name: { hue: m[5][0] === "annulé" ? "grey" : "green", icon: "store", title: m[0], subtitle: m[1] } },
      m[2] ? { text: m[2], numeric: false } : { text: "pas encore annoncée", tone: "muted", numeric: false }, m[3] ? { text: m[3] } : "", m[4] ? { text: m[4] } : "",
      m[5][1] === "good" ? { rate: m[5][0], tone: "good" } : { text: m[5][0], tone: m[5][1] === "muted" ? "muted" : undefined, numeric: false }] })),
    add: "Prévoir un marché" }) });
// a market planned: its place (the address gives the weather), its day, whether it comes back, its pitch fee
const newMarket = X("Sheet", { x: 330, width: 560, hue: "green", icon: "store", title: "Prévoir un marché", text: "Il apparaît dans les marchés à venir, prêt à préparer." },
  X("SheetPart", { label: "Le marché" }, X("FieldGrid", { columns: "1fr 1fr" },
    field("Nom", tf("Marché de Noël exemple", { focused: true })), field("Adresse", tf("Place exemple, Ville exemple")),
    field("Jour", tf("dim. 20 déc. 2026", { numeric: true })), field("Horaires", tf("9:00 à 18:00", { numeric: true })))),
  X("SheetPart", { divided: true, label: "Revient" }, X("Segmented", { items: ["Une fois", "Chaque semaine", "Chaque mois"], selected: 0, label: "Revient" })),
  X("SheetPart", { divided: true, label: "Emplacement" }, X("FieldGrid", { columns: "1fr 1fr", align: "end" },
    field("Prix", tf("25,00 €", { align: "end", numeric: true })), field("Payé en", X("PopUpButton", { fill: true, value: "Espèces" }))),
    gap(8, small("Noté en dépense le jour du marché. L'adresse sert à la météo."))),
  X("Actions", {}, B("Annuler"), B("Prévoir", { variant: "primary" })));
// the day after a prepared market: it waits to be entered, what was brought taken from its preparation
const MK_AFTER = [["Samedi 5 déc.", "Marché exemple du samedi", "pluie, 7°", "220", "", null, "", "à saisir"], ...MK];

// brought, then the sales as the person has them: a photo of the book, a sentence, or piece by piece
const BROUGHT = [["gold", "tartelette", "Tartelette citron meringuée", "40"], ["gold", "flan", "Flan vanille, la part", "40"], ["amber", "financier", "Financier noisette", "60"], ["amber", "cookie", "Cookie chocolat noisette", "72"], ["blue", "cup-soda", "Limonade 33 cl", "50"]];
// how = "phrase" (a sentence), "photo" (the pages of the book added), "planned" (a prepared market whose date has passed)
const pageThumb = (n, rot) => T("div", { style: { width: 86, height: 112, borderRadius: 6, transform: `rotate(${rot}deg)`, boxShadow: "0 0 0 1px var(--line), 0 2px 6px rgba(0,0,0,.1)", backgroundColor: "#fffdf6", backgroundImage: "linear-gradient(#dfe6f0 1px, transparent 1px), linear-gradient(90deg, #dfe6f0 1px, transparent 1px)", backgroundSize: "11px 11px", padding: 8, boxSizing: "border-box", display: "flex", flexDirection: "column", gap: 5 } },
  ...[70, 85, 60, 90, 75, 55, 80].map((w) => T("i", { style: { display: "block", height: 2, width: w + "%", background: "#23324a", opacity: 0.55, borderRadius: 1 } })), T("small", { style: { marginTop: "auto", fontSize: 9, color: "#5e4c5b" } }, "page " + n));
const addTile = T("div", { style: { width: 86, height: 112, borderRadius: 6, border: "1.5px dashed var(--line-strong)", display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center", gap: 6, color: "var(--muted)", fontSize: 11, textAlign: "center" } }, X("Icon", { name: "camera", size: 18 }), "Ajouter");
const entry = (how = "phrase") => X("Sheet", { x: 330, width: 620, hue: "green", icon: "store", title: how === "planned" ? "Samedi 5 déc." : "Samedi 28 nov.", text: how === "planned" ? "Marché exemple du samedi, préparé le 3 déc." : "Marché exemple du samedi. Rien n'est obligatoire." },
  X("SheetPart", { label: how === "planned" ? "Apporté, repris de la préparation" : "Apporté" }, X("List", {},
    (how === "planned" ? PREP.map((p) => [p[0], p[1], p[2], p[3]]) : BROUGHT).map((b) => X("ListRow", { hue: b[0], icon: b[1], badgeSize: 28, title: b[2] }, X("Stepper", { value: b[3] }))),
    X("ListAddRow", { icon: "search" }, "Ajouter un produit"))),
  X("SheetPart", { divided: true, label: "Vendu" },
    X("Segmented", { items: ["Photo du carnet", "Une phrase", "Pièce par pièce"], selected: how === "photo" ? 0 : how === "planned" ? 2 : 1, label: "Comment" }),
    how === "photo"
      ? [gap(12, T("div", { style: { display: "flex", gap: 12, alignItems: "center" } }, pageThumb(1, -2), pageThumb(2, 1.5), pageThumb(3, -1), addTile,
          T("div", { style: { flex: 1, display: "flex", flexDirection: "column", gap: 8, alignItems: "flex-start" } }, small("Par AirDrop depuis ton téléphone, ou glissées ici."), B("Choisir…", { size: "small" })))),
        gap(10, small("Les photos partent chez Anthropic avec tes produits et leurs prix, environ 1 centime la page."))]
      : how === "planned"
        ? gap(10, small("Tu saisiras ce qui reste de chaque produit à l'étape suivante."))
        : [gap(12, area("Tout vendu sauf une quinzaine de flans et 20 cookies. 212,40 € en carte, à peu près 340 € en espèces, un chèque de 18 €.", true)),
          gap(8, small("Le texte part chez Anthropic avec tes produits et leurs prix, pour moins d'un centime."))]),
  how === "planned"
    ? X("Actions", {}, B("N'a pas eu lieu"), T("span", { style: { flex: 1 } }), B("Annuler"), B("Continuer", { variant: "primary" }))
    : X("Actions", {}, B("Annuler"), B(how === "photo" ? "Lire 3 pages" : "Lire", { variant: "primary", icon: "sparkles" })));
const entrySheet = entry("phrase");

// the reading: the takings, then a split proposed from what was brought, each line said or estimated
// 40 × 5,00 + 25 × 3,80 + 60 × 1,60 + 52 × 2,20 + 22 × 3,00 = 571,40 € = 212,40 + 341,00 + 18,00
const SPLIT = [
  ["gold", "tartelette", "Tartelette citron meringuée", "40", "40", "5,00 €", "200,00 €", "tout vendu"],
  ["gold", "flan", "Flan vanille, la part", "40", "25", "3,80 €", "95,00 €", "15 invendus"],
  ["amber", "financier", "Financier noisette", "60", "60", "1,60 €", "96,00 €", "tout vendu"],
  ["amber", "cookie", "Cookie chocolat noisette", "72", "52", "2,20 €", "114,40 €", "20 invendus"],
  ["blue", "cup-soda", "Limonade 33 cl", "50", "22", "3,00 €", "66,00 €", null],
];
const td = (end, ...kids) => T("td", { className: end ? "is-end" : undefined, style: { padding: "7px 16px" } }, ...kids);
const th = (t, end, w) => T("th", { className: end ? "is-end" : undefined, style: w ? { width: w } : undefined }, t);
// as the lines of an invoice read in M5: one row per product, what was said or estimated, then the total checked
const qty = (t) => T("span", { className: "pa-muted pa-num", style: { fontSize: 12 } }, t);
const soldRows = SPLIT.map((r) => X("ListRow", { hue: r[0], icon: r[1], badgeSize: 28, title: r[2], subtitle: `${r[3]} apportés, ${r[7] || "réparti pour tomber juste"}`, ...(r[7] ? {} : { subtitleTone: "warn", flagged: true, selected: true }) },
  r[7] ? said : guessed, qty(r[5]), T("div", { style: { width: 64 } }, tf(r[4], { align: "end", numeric: true, ...(r[7] ? {} : { focused: true }) })), T("b", { className: "pa-num", style: { width: 76, textAlign: "right" } }, r[6])));
// the sales book: one line per sale, as Bram keeps it at the market. Prices of the Marché channel.
// [n, what, paid, amount, read: true or the doubt, the line as written]; the photo shows all six, the table three
const BOOK = [
  ["1", "2 tartelettes", "Carte", "10,00 €", true, "1  2 tartel   CB 10"],
  ["2", "1 flan, 1 limonade", "Espèces", "6,80 €", true, "2  flan + limo   esp 6,80"],
  ["3", "4 financiers", "Espèces", "6,40 €", true, "3  4 financ   esp 6,40"],
  ["4", "1 tartelette, 2 cookies", "Carte", "9,40 €", true, "4  tartel + 2 cook   CB 9,40"],
  ["5", "3 tartelettes, 1 limonade", "Chèque", "18,00 €", true, "5  3 tartel + limo   chq 18"],
  ["6", "2 cookies", "Espèces", "4,40 €", "« 4,? », lu d'après les prix", "6  2 cook   esp 4,?"],
];
const bookTable = T("div", { className: "pa-list" }, T("table", { className: "pa-table" },
  T("thead", {}, T("tr", {}, th("Vente"), th("Payé", false, 110), th("Montant", true, 100))),
  T("tbody", {}, ...BOOK.filter((b) => !["2", "3", "4"].includes(b[0])).map((b) => T("tr", { className: b[4] === true ? undefined : "is-flagged is-selected" },
    T("td", { style: { padding: "7px 16px" } }, T("span", { className: "pa-row-text" }, T("b", { style: { fontWeight: 500 } }, b[1]), T("small", { className: b[4] === true ? undefined : "pa-warn" }, b[4] === true ? "vente " + b[0] : "vente " + b[0] + ", " + b[4]))),
    td(false, b[2]), td(true, T("span", { className: "pa-num" }, b[3])))),
    T("tr", {}, T("td", { colSpan: 3, style: { padding: "9px 16px" } }, small("Et 81 autres ventes, toutes lues"))))));
// per product, counted from the sales: 40 × 5,00 + 25 × 3,80 + 60 × 1,60 + 52 × 2,20 + 22 × 3,00 = 571,40 €
// nothing as bare text on the background: rows in a list, totals in a card
const totalRow = (title, value) => X("ListRow", { title, subtitle: "égal à l'encaissé", subtitleTone: "good" }, T("b", { className: "pa-num", style: { width: 76, textAlign: "right" } }, value));
const byProduct = X("List", {}, ...SPLIT.map((r) => X("ListRow", { hue: r[0], icon: r[1], badgeSize: 28, title: r[2], subtitle: `${r[4]} sur ${r[3]} apportés` }, qty(r[5]), T("b", { className: "pa-num", style: { width: 76, textAlign: "right" } }, r[6]))),
  totalRow("Total des 84 ventes", "571,40 €"));
// the book's page, as photographed: handwriting on squared paper
const bookLine = (t) => T("div", { style: { fontFamily: HAND, fontSize: 15, lineHeight: "22px", color: "#23324a" } }, t);
const bookPhoto = T("div", { style: { transform: "rotate(-1.5deg)", borderRadius: 6, padding: "14px 16px", boxShadow: "0 0 0 1px var(--line), 0 2px 8px rgba(0,0,0,.08)", backgroundColor: "#fffdf6", backgroundImage: "linear-gradient(#dfe6f0 1px, transparent 1px), linear-gradient(90deg, #dfe6f0 1px, transparent 1px)", backgroundSize: "22px 22px" } },
  bookLine("Sam 28/11, marché"), ...BOOK.map((b) => bookLine(b[5])));
const readingBar = (from) => back("Samedi 28 nov.", from === "photo" ? "Marché exemple du samedi, lu sur la photo du carnet" : "Marché exemple du samedi, lu dans ta phrase", "green", "store", more, B("Garder", { variant: "primary" }));
const readingContent = (from) => from === "photo" ? [
  sec("Les ventes", "84, une par ligne du carnet, 3 pages", bookTable),
  sec("Par produit", "compté sur les ventes", byProduct),
] : [
  sec("Encaissé", "3 moyens de paiement", X("List", {},
    X("ListRow", { hue: "slate", icon: "receipt-euro", badgeSize: 28, title: "Carte", subtitle: "Retrouvé chez SumUp, remis le 29 nov.", subtitleTone: "good", value: "212,40 €" }),
    X("ListRow", { hue: "slate", icon: "coins", badgeSize: 28, title: "Espèces", subtitle: from === "photo" ? "« esp 341 »" : "« à peu près 340 € »", ...(from === "photo" ? { value: "341,00 €" } : { subtitleTone: "warn" }) }, from === "photo" ? null : T("div", { style: { width: 96 } }, tf("341,00 €", { align: "end", numeric: true }))),
    X("ListRow", { hue: "slate", icon: "euro", badgeSize: 28, title: "Chèque", subtitle: "1 chèque", value: "18,00 €" }))),
  sec("Ce qui s'est vendu", "réparti sur ce que tu as apporté, aux prix du canal Marché", X("List", {}, soldRows, totalRow("Total des ventes", "571,40 €"))),
];
const questions = (from) => isec("Questions", "Assistant exemple",
  T("div", { style: { display: "flex", flexDirection: "column", gap: 14 } },
    T("div", { style: { display: "flex", gap: 10, alignItems: "flex-start" } }, X("Badge", { hue: "blue", icon: "bot", size: 28 }),
      T("div", { style: { display: "flex", flexDirection: "column", gap: 8, flex: 1 } }, X("Text", {}, "Il restait combien de limonades ? 28 font tomber le total juste."), tf("28", { align: "end", numeric: true, width: 72 }))),
    T("div", { style: { display: "flex", gap: 10, alignItems: "flex-start" } }, X("Badge", { hue: "blue", icon: "bot", size: 28 }),
      T("div", { style: { display: "flex", flexDirection: "column", gap: 8, flex: 1 } }, X("Text", {}, from === "photo" ? "Les espèces : 341 € comptés, c'est bien ça ?" : "Les espèces : 341,00 € pour que tout tombe juste. Tu les as comptées ?"), X("Segmented", { items: ["Oui, 341 €", "Autre montant"], selected: 0, size: "small", label: "Espèces" })))),
  gap(12, small("Ce que tu ne précises pas reste estimé, et le prévisionnel le sait.")));
// product by product, without the sales: what was brought, what was left, the takings; no count of sales, so no basket
// 40 × 5,00 + 38 × 3,80 + 121 × 1,60 + 95 × 2,20 + 50 × 3,00 = 897,00 € = 584,40 + 296,60 + 16,00
const PIECES = [["gold", "tartelette", "Tartelette citron meringuée", "40", "40", "5,00 €", "200,00 €"], ["gold", "flan", "Flan vanille, la part", "45", "38", "3,80 €", "144,40 €"], ["amber", "financier", "Financier noisette", "130", "121", "1,60 €", "193,60 €"], ["amber", "cookie", "Cookie chocolat noisette", "100", "95", "2,20 €", "209,00 €"], ["blue", "cup-soda", "Limonade 33 cl", "51", "50", "3,00 €", "150,00 €"]];
const scrPieces = () => screen({ side: side("ven", "marches"),
  toolbar: back("Dimanche 22 nov.", "Marché de Noël exemple, pièce par pièce", "green", "store", more, B("Garder", { variant: "primary" })),
  content: [
    sec("Ce qui s'est vendu", "apporté, puis vendu, aux prix du canal Marché", X("List", {},
      ...PIECES.map((r) => X("ListRow", { hue: r[0], icon: r[1], badgeSize: 28, title: r[2], subtitle: `${r[3]} apportés, ${+r[3] - +r[4] ? +r[3] - +r[4] + " invendus" : "tout vendu"}` },
        qty(r[5]), T("div", { style: { width: 64 } }, tf(r[4], { align: "end", numeric: true })), T("b", { className: "pa-num", style: { width: 76, textAlign: "right" } }, r[6]))),
      totalRow("Total des ventes", "897,00 €"))),
    sec("Encaissé", "3 moyens de paiement", X("List", {},
      X("ListRow", { hue: "slate", icon: "receipt-euro", badgeSize: 28, title: "Carte", subtitle: "Retrouvé chez SumUp, remis le 23 nov.", subtitleTone: "good", value: "584,40 €" }),
      X("ListRow", { hue: "slate", icon: "coins", badgeSize: 28, title: "Espèces", subtitle: "comptées le soir" }, T("div", { style: { width: 96 } }, tf("296,60 €", { align: "end", numeric: true }))),
      X("ListRow", { hue: "slate", icon: "euro", badgeSize: 28, title: "Chèque", subtitle: "1 chèque" }, T("div", { style: { width: 96 } }, tf("16,00 €", { align: "end", numeric: true }))))),
  ],
  inspector: [
    isec("Le marché", "", X("Lines", {},
      X("Line", { label: "Vendu", detail: "sur 366 apportés", value: "344" }),
      X("Line", { label: "Invendus", value: "22, soit 6 %" }),
      X("Line", { label: "Ventes", value: "897,00 €" }),
      X("Line", { label: "Panier moyen", detail: "sans le nombre de ventes", value: "inconnu", valueTone: "muted" }))),
  ] });
const scrReading = (from) => screen({ side: side("ven", "marches"), toolbar: readingBar(from), content: readingContent(from),
  inspector: from === "photo"
    ? [isec("La photo", "IMG_0533.HEIC à 0535, par AirDrop", bookPhoto),
      isec("Le marché", "", X("Lines", {},
        X("Line", { label: "Ventes", value: "84" }),
        X("Line", { label: "Panier moyen", value: "6,80 €" }),
        X("Line", { label: "Carte", detail: "retrouvé chez SumUp", detailTone: "good", value: "212,40 €" }),
        X("Line", { label: "Espèces", value: "341,00 €" }),
        X("Line", { label: "Chèque", value: "18,00 €" }))),
      isec("Question", "Assistant exemple", T("div", { style: { display: "flex", gap: 10, alignItems: "flex-start" } }, X("Badge", { hue: "blue", icon: "bot", size: 28 }),
        T("div", { style: { display: "flex", flexDirection: "column", gap: 8, flex: 1 } }, X("Text", {}, "Vente 6, « 4,? » : 2 cookies font 4,40 €, c'est bien ça ?"), X("Segmented", { items: ["Oui, 4,40 €", "Autre montant"], selected: 0, size: "small", label: "Vente 6" }))))]
    : [questions(from)] });
// what leaves the Mac is said once, in the sheet before "Lire" (decisions.md, "What leaves the Mac when a recipe's cost is asked about"), not again after

// ---------- Salon de thé: the till's export, its articles tied to products ----------
const TILL_MONTHS = [
  ["Novembre 2026", "export du 1er déc., CSV", "562 tickets", "6 412,40 €", { rate: "importé", tone: "good" }],
  ["Octobre 2026", "export du 2 nov., CSV", "598 tickets", "6 880,10 €", { rate: "importé", tone: "good" }],
  ["Septembre 2026", "export du 1er oct., CSV", "471 tickets", "5 230,70 €", { rate: "importé", tone: "good" }],
];
const tillList = X("Table", { columns: ["Mois", end("Tickets"), end("Ventes TTC"), end("", "110px")],
  rows: TILL_MONTHS.map((m, i) => ({ ...(i === 0 ? { selected: true } : {}), cells: [{ name: { hue: "copper", icon: "receipt-euro", title: m[0], subtitle: m[1] } }, { text: m[2] }, { text: m[3] }, m[4]] })), add: "Importer un export de la caisse" });
const TILL = [
  ["TARTELETTE CITRON", "212", "tartelette", "gold", "Tartelette citron meringuée"],
  ["FLAN PART", "141", "flan", "gold", "Flan vanille, la part"],
  ["THE VERT THEIERE", "188", "theiere", "green", "Thé vert sencha"],
  ["CHOCOLAT CHAUD", "96", "chocolat-chaud", "copper", "Chocolat chaud"],
  ["SOLDE COMMANDE", "3", "shopping-bag", "blue", "Paiement d'une commande"],
  ["BUCHE NOEL 6P", "2", null, null, null],
];
const tillTable = T("div", { className: "pa-list" }, T("table", { className: "pa-table" },
  T("thead", {}, T("tr", {}, th("Article de la caisse"), th("Vendus", true, 70), th("Dans Comptoir", false, 270))),
  T("tbody", {}, ...TILL.map((r) => T("tr", { className: r[4] ? undefined : "is-flagged" },
    T("td", { style: { padding: "7px 16px" } }, T("span", { className: "pa-num", style: { fontWeight: 500, fontFamily: MONO, fontSize: 12 } }, r[0])),
    td(true, T("span", { className: "pa-num" }, r[1])),
    T("td", { style: { padding: "6px 16px" } }, X("PopUpButton", { fill: true, icon: r[4] ? r[2] : "triangle-alert", value: r[4] || "Choisir un produit" })))),
    T("tr", {}, T("td", { colSpan: 3, style: { padding: "9px 16px" } }, small("Et 31 articles déjà reliés"))))));
const tillSheet = X("Sheet", { x: 320, width: 640, hue: "copper", icon: "receipt-euro", title: "Importer l'export de la caisse", text: "SumUp, du 1er au 30 nov., 562 tickets, 6 412,40 € TTC." },
  X("SheetPart", { label: "Payé" }, X("Lines", {},
    X("Line", { label: "Carte", value: "5 015,80 €" }), X("Line", { label: "Espèces", value: "1 238,60 €" }), X("Line", { label: "Chèques", value: "158,00 €" }))),
  X("SheetPart", { divided: true, label: "Articles de la caisse, 1 à relier" }, tillTable),
  X("SheetPart", { divided: true }, small("Un solde de commande payé à la caisse est rattaché à sa commande, pour ne pas compter deux fois.")),
  X("Actions", {}, B("Annuler"), B("Importer 6 412,40 €", { variant: "primary" })));
const scrTill = () => screen({ side: side("ven", "salon"),
  toolbar: bar("Salon de thé", "Les ventes de la caisse, mois par mois", X("PopUpButton", { value: "2026" }), X("ToolbarSeparator"), B("Importer…", { variant: "primary", icon: "download" })),
  content: tillList, over: tillSheet });

// ---------- Banque: each line of the statement tied to what explains it ----------
const BANK = [
  ["2 nov.", "SUMUP PAYOUT", "+ 241,80 €", "Ventes carte du 1er nov.", "salon, 246,11 € moins 1,75 %", true],
  ["9 nov.", "VERSEMENT ESPECES", "+ 500,00 €", "Espèces remises", "caisse du salon", true],
  ["12 nov.", "PRLV ELECTRICITE EXEMPLE", "− 142,30 €", "Dépense, énergie", "Électricité exemple", true],
  ["18 nov.", "VIR M FAMILLE EXEMPLE", "+ 64,00 €", null, "proposé : commande Famille exemple", false],
  ["24 nov.", "CB GROSSISTE EXEMPLE", "− 335,96 €", "Facture GR-55102", "Achats, lue le 24 nov.", true],
  ["27 nov.", "VIR CLIENT EXEMPLE", "+ 87,00 €", "Commande Client exemple", "acompte de 30 %", true],
  ["29 nov.", "SUMUP PAYOUT", "+ 208,68 €", null, "marché du 28 nov., pas saisi", false],
];
const bankTable = T("div", { className: "pa-list" }, T("table", { className: "pa-table" },
  T("thead", {}, T("tr", {}, th("Ligne du relevé"), th("Montant", true, 110), th("Ce qui l'explique", false, 300))),
  T("tbody", {}, ...BANK.map((r, i) => T("tr", { className: (r[5] === false ? "is-flagged" : "") + (i === 3 ? " is-selected" : "") || undefined },
    T("td", { style: { padding: "7px 16px" } }, T("span", { className: "pa-row-text" }, T("b", { style: { fontWeight: 500, fontFamily: MONO, fontSize: 12 } }, r[1]), T("small", {}, r[0]))),
    td(true, T("span", { className: "pa-num " + (r[2].startsWith("+") ? "pa-good" : "") }, r[2])),
    T("td", { style: { padding: "7px 16px" } }, r[3]
      ? T("span", { className: "pa-row-text" }, T("b", { style: { fontWeight: 500 } }, r[3]), T("small", { className: r[5] === "warn" ? "pa-warn" : undefined }, r[4]))
      : T("span", { className: "pa-row-text" }, T("b", { style: { fontWeight: 500 }, className: "pa-bad" }, "À associer"), T("small", {}, r[4]))))),
    T("tr", {}, T("td", { colSpan: 3, style: { padding: "9px 16px" } }, small("Et 57 autres lignes en novembre, dont 1 à associer"))))));
// the source of a line: the statement it came from, shown as Aperçu shows it, the line marked
const STMT = [["16/11", "CB LAITERIE EXEMPLE", "-48,20"], ["17/11", "VERSEMENT ESPECES", "+500,00"], ["18/11", "VIR M FAMILLE EXEMPLE", "+64,00"], ["19/11", "SUMUP PAYOUT", "+187,42"]];
const stmtLine = (r, mark) => T("div", { style: { display: "grid", gridTemplateColumns: "40px 1fr auto", columnGap: 8, padding: "1px 4px", margin: "0 -4px", borderRadius: 3, ...(mark ? { background: "#fbe3ea" } : {}) } }, ...r.map((c) => T("span", {}, c)));
const statement = T("div", { style: { background: "#fffdf9", color: "#2b2326", borderRadius: 6, boxShadow: "0 0 0 1px var(--line), 0 2px 8px rgba(0,0,0,.08)", padding: "14px 16px 12px", fontFamily: MONO, fontSize: 10, lineHeight: "15px" } },
  T("b", { style: { fontSize: 11 } }, "BANQUE EXEMPLE"), T("div", { style: { marginBottom: 8 } }, "Relevé du 01/11 au 30/11/2026"),
  T("div", { style: { borderTop: "1px solid #d8d0d0", paddingTop: 6 } }, ...STMT.map((r, i) => stmtLine(r, i === 2))));
const scrBank = () => screen({ side: side("cpt", "banque"),
  // every line of every statement imported, in one list: filtered by month and by what is left to tie
  toolbar: bar("Banque", "Banque exemple, 3 lignes à associer", X("Segmented", { items: ["Tout", "À associer"], selected: 0, label: "Lignes" }), X("PopUpButton", { value: "Novembre" }), X("SearchField", { placeholder: "Chercher", shortcut: "⌘F", width: 150 }), X("ToolbarSeparator"), B("Importer un relevé…", { variant: "primary", icon: "download" })),
  content: [sec("Novembre", "64 lignes, solde 8 412,55 € au 30 nov.", bankTable)],
  inspector: [
    X("InspectorHeader", { hue: "slate", icon: "euro", title: "+ 64,00 €", subtitle: "VIR M FAMILLE EXEMPLE, 18 nov." }),
    // the tie is the assistant's proposal, said as one: who proposes, why, and one click to keep it
    isec("Proposé", "Assistant exemple", T("div", { style: { display: "flex", gap: 10, alignItems: "flex-start" } }, X("Badge", { hue: "blue", icon: "bot", size: 28 }),
      X("Text", {}, "Sûrement le solde de la commande de Famille exemple : même nom, 64,00 € restaient à payer au retrait du 21 nov.")),
      gap(12, X("List", {},
        X("ListRow", { hue: "blue", icon: "shopping-bag", badgeSize: 28, title: "Famille exemple", subtitle: "Solde, 64,00 €" }, B("Associer", { size: "small", variant: "primary" }))))),
    isec("Ou bien", "", X("FieldGrid", {}, field("Ce que c'est", X("PopUpButton", { fill: true, value: "Une vente sans commande" })), field("Note", tf("")))),
    isec("La source", "releve-novembre.pdf, importé le 2 déc.", statement, gap(10, X("Actions", { align: "start" }, B("Ouvrir dans Aperçu", { size: "small" })))),
  ] });

// ---------- Espèces: the cash, from the float to the count ----------
const scrCash = () => screen({ side: side("cpt", "especes"),
  toolbar: bar("Espèces", "Novembre, compté le 30 nov., 20,00 € d'écart", X("PopUpButton", { value: "Novembre" }), X("ToolbarSeparator"), B("Compter la caisse", { variant: "primary", icon: "coins" })),
  // drawn like a market read: what came in and went out, one row each, in a list; the count below it
  content: [
    sec("Entré et sorti", "de la caisse au relevé", X("List", {},
      X("ListRow", { hue: "slate", icon: "coins", badgeSize: 28, title: "Fond de caisse", subtitle: "au 1er nov.", value: "150,00 €" }),
      X("ListRow", { hue: "green", icon: "store", badgeSize: 28, title: "Salon de thé", subtitle: "export de la caisse", value: "+ 1 238,60 €" }),
      X("ListRow", { hue: "green", icon: "store", badgeSize: 28, title: "Marchés", subtitle: "4 saisis", value: "+ 682,00 €" }),
      // the cash spending in one row: each one stays in Dépenses, where it is marked "espèces"
      X("ListRow", { hue: "slate", icon: "receipt", badgeSize: 28, title: "Dépenses en espèces", subtitle: "3 dépenses, le détail est dans Dépenses", value: "− 36,00 €" }),
      ...[["9 nov.", "9 nov."], ["16 nov.", "17 nov."], ["23 nov.", "24 nov."]].map(([d, f]) =>
        X("ListRow", { hue: "slate", icon: "euro", badgeSize: 28, title: "Remis à la banque, " + d, subtitle: "retrouvé sur le relevé le " + f, subtitleTone: "good", value: "− 500,00 €" })),
      // the count closes the list, as the total of a market closes its products
      X("ListRow", { title: "Attendu au 30 nov.", subtitle: "fond, entrées et sorties" }, T("b", { className: "pa-num" }, "534,60 €")),
      X("ListRow", { title: "Compté au 30 nov.", subtitle: "à la fermeture" }, T("b", { className: "pa-num" }, "514,60 €")),
      X("ListRow", { title: "Écart", subtitle: "à expliquer", subtitleTone: "warn", flagged: true }, T("b", { className: "pa-num pa-warn" }, "− 20,00 €")))),
  ],
  inspector: [
    isec("L'écart", "", X("Figure", { value: "− 20,00 €" }),
      gap(12, X("FieldGrid", {}, field("Ce qui l'explique", X("PopUpButton", { fill: true, value: "Choisir" })), field("Note", tf("Monnaie rendue au marché ?", { focused: true })))),
      X("Actions", {}, B("Noter l'écart", { variant: "primary" }))),
    isec("Marché du 28 nov.", "pas encore saisi", small("Ses espèces ne sont pas encore dans l'attendu ; l'écart changera une fois saisi."), gap(8, X("Actions", { align: "start" }, B("Saisir", { size: "small" })))),
  ] });

// ---------- Dépenses: each with its category, its VAT and its bank line ----------
// The proofs are a setting, off by default; off, nothing mentions them (decisions.md, "Sales and accounts, milestone V").
// [date, who, category, amount TTC, VAT, how it was paid, found: true on the statement, "cash" from the till, false not yet]
// A cash expense has no bank line: it leaves the till, and the cash screen counts it out in one row.
const SPEND = [
  ["28 nov.", "Laiterie exemple", "Achats", "161,20 €", "8,40 €", "CB", true],
  ["26 nov.", "Minoterie exemple", "Achats", "101,28 €", "5,28 €", "Virement", true],
  ["24 nov.", "Grossiste exemple", "Achats", "335,96 €", "17,51 €", "CB", true],
  ["21 nov.", "Placier exemple", "Emplacement", "12,00 €", "", "Espèces", "cash"],
  ["12 nov.", "Électricité exemple", "Énergie", "142,30 €", "23,72 €", "Prélèvement", true],
  ["5 nov.", "Bailleur exemple", "Loyer", "680,00 €", "", "Virement", true],
  ["3 nov.", "Emballages exemple", "Emballages", "30,66 €", "5,11 €", "Chèque", false],
];
const scrSpend = () => screen({ side: side("cpt", "depenses"),
  toolbar: bar("Dépenses", "Novembre, 23 dépenses, 4 286,50 € TTC", X("PopUpButton", { value: "Novembre" }), X("PopUpButton", { value: "Catégories" }), X("PopUpButton", { value: "Règlements" }), X("SearchField", { placeholder: "Chercher", shortcut: "⌘F", width: 150 }), X("ToolbarSeparator"), X("IconButton", { icon: "receipt", label: "Lire une facture", variant: "default" }), B("Nouvelle dépense", { variant: "primary", icon: "plus" })),
  content: X("Table", { columns: ["Dépense", end("TTC"), end("TVA"), "Réglée", "Relevé"],
    rows: SPEND.map((s, i) => ({ ...(i === 4 ? { selected: true } : {}), cells: [{ name: { hue: "slate", icon: "receipt", title: s[1], subtitle: `${s[0]}, ${s[2].toLowerCase()}` } }, { text: s[3] }, s[4] ? { text: s[4] } : "", { text: s[5], numeric: false },
      s[6] === "cash" ? { text: "caisse", tone: "muted", numeric: false } : s[6] ? { rate: "associée", tone: "good" } : { text: "pas encore débité", tone: "muted", numeric: false }] })),
    add: "Nouvelle dépense" }),
  inspector: [
    X("InspectorHeader", { hue: "slate", icon: "receipt", title: "Électricité exemple", subtitle: "Prélevé le 12 nov., 142,30 € TTC" }),
    isec("Dépense", "", X("FieldGrid", { columns: "1fr 1fr" },
      field("Catégorie", X("PopUpButton", { fill: true, value: "Énergie" })), field("TVA", tf("23,72 €", { align: "end", numeric: true })),
      field("Réglée", X("PopUpButton", { fill: true, value: "Prélèvement" }))),
      gap(12, field("Note", tf("Abonnement et consommation d'octobre")))),
    isec("Le relevé", "", X("Lines", {}, X("Line", { label: "PRLV ELECTRICITE EXEMPLE", detail: "12 nov.", detailTone: "good", value: "− 142,30 €" }))),
  ] });

// ---------- Commandes: the order without quote or invoice, its payments noted and tied ----------
const scrOrder = () => screen({ side: side("ven", "cmd"),
  toolbar: back("Client exemple", "Commande du 26 nov., retrait samedi 5 déc. à 10:00", "blue", "shopping-bag", more),
  content: [
    sec("Ce qui est commandé", "3 lignes, prix TTC", X("List", {},
      X("ListRow", { hue: "gold", icon: "tartelette", title: "Tartelette citron meringuée", subtitle: "5,50 € la pièce, prix du canal Commande", value: "132,00 €" }, X("Stepper", { value: "24" })),
      X("ListRow", { hue: "rose", icon: "fraise", title: "Fraisier", subtitle: "38,00 € l'entremets, prix du canal Commande", value: "38,00 €" }, X("Stepper", { value: "1" })),
      X("ListRow", { hue: "rose", icon: "cake", title: "Number cake, 20 parts", subtitle: "chiffre 40, vanille fruits rouges" }, X("Tag", {}, "prix à la main"), T("div", { style: { width: 96 } }, tf("120,00 €", { align: "end", numeric: true }))),
      X("ListAddRow", { icon: "search" }, "Ajouter une recette ou un article"))),
    sec("Retrait ou livraison", "", X("Panel", {}, X("FieldGrid", { columns: "auto 1fr 0.6fr", align: "end" },
      field("Mode", X("Segmented", { items: ["Retrait", "Livraison"], label: "Mode" })),
      field("Jour", tf("sam. 5 déc. 2026", { numeric: true })),
      field("Heure", tf("10:00", { numeric: true }))))),
    sec("Devis et facture", "dans l'outil de ton comptable", X("Panel", {}, X("FieldGrid", { columns: "1fr 1fr" },
      field("Devis", tf("D-2026-041")), field("Facture", tf("", { placeholder: "Son numéro, une fois faite" }))))),
  ],
  inspector: [
    X("InspectorHeader", { hue: "slate", icon: "user", title: "Client exemple", subtitle: "3e commande, 412 points" }),
    isec("Paiements", "290,00 € TTC", X("Lines", {},
      X("Line", { label: "Acompte, virement", detail: "27 nov., retrouvé sur le relevé", detailTone: "good", value: "87,00 €" }),
      X("Line", { label: "Reste", detail: "au retrait", value: "203,00 €", total: true })),
      gap(12, X("FieldGrid", { columns: "1fr 1fr", align: "end" }, field("Payé en", X("PopUpButton", { fill: true, value: "À la caisse" })), field("Le", tf("sam. 5 déc.", { numeric: true })))),
      X("Actions", {}, B("Noter le paiement", { variant: "primary" })),
      gap(8, small("Payé à la caisse, le ticket est rattaché à la commande à l'import."))),
    isec("Marge de la commande", "hors taxes", X("Lines", {},
      X("Line", { label: "Chiffre d'affaires", value: "274,88 €" }),
      X("Line", { label: "Coût complet", detail: "tartelettes, boîtes, fraisier", value: "111,18 €" }),
      X("Line", { label: "Number cake", detail: "aucune recette reliée", value: "sans coût", valueTone: "warn" }),
      X("Line", { label: "Au plus", value: "163,70 €", total: true }))),
  ] });

// ---------- Commandes: the list, what is coming first ----------
// [client, what, pick-up, TTC, paid: [text, tone]]
const ORDERS = [
  ["Client exemple", "number cake, 24 tartelettes, fraisier", "sam. 5 déc., 10:00", "290,00 €", ["acompte 87,00 €", "good"]],
  ["Entreprise exemple", "60 financiers, 40 cookies", "mer. 9 déc., livraison", "184,00 €", ["à payer", "muted"]],
  ["Mariage exemple", "pièce montée, 120 choux", "sam. 12 déc., 15:00", "540,00 €", ["acompte 162,00 €", "good"]],
  ["Cliente exemple", "bûche 8 parts", "jeu. 24 déc., 11:00", "48,00 €", ["payée", "good"]],
  ["Voisin exemple", "1 fraisier", "jeu. 24 déc., 16:00", "38,00 €", ["à payer", "muted"]],
];
const scrOrders = () => screen({ side: side("ven", "cmd"),
  toolbar: bar("Commandes", "5 à venir, 2 à payer", X("Segmented", { items: ["À venir", "Passées", "Toutes"], selected: 0, label: "Commandes" }), X("PopUpButton", { value: "Tous les paiements" }), X("SearchField", { placeholder: "Client", shortcut: "⌘F", width: 150 }), X("ToolbarSeparator"), B("Nouvelle commande", { variant: "primary", icon: "plus" })),
  content: X("Table", { columns: ["Commande", "Retrait ou livraison", end("TTC"), "Payé"],
    rows: ORDERS.map((o, i) => ({ ...(i === 0 ? { selected: true } : {}), cells: [{ name: { hue: "blue", icon: "shopping-bag", title: o[0], subtitle: o[1] } }, { text: o[2], numeric: false }, { text: o[3] }, o[4][1] === "good" ? { rate: o[4][0], tone: "good" } : { text: o[4][0], tone: "muted", numeric: false }] })),
    add: "Nouvelle commande" }) });

// ---------- Clients: a simple file, points added by hand, a card later ----------
const CLIENTS = [
  ["Client exemple", "412", "3", "aujourd'hui"],
  ["Cliente exemple", "480", "1", "hier"],
  ["Voisin exemple", "96", "1", "28 nov."],
  ["Famille exemple", "264", "2", "21 nov."],
  ["Entreprise exemple", "", "4", "30 nov."],
  ["Mariage exemple", "", "1", "15 oct."],
];
const scrClients = () => screen({ side: side("ven", "clients"),
  toolbar: bar("Clients", "48 clients, 31 avec des points", X("PopUpButton", { value: "Tous les clients" }), X("SearchField", { placeholder: "Chercher un client", shortcut: "⌘F", width: 200 }), B("Nouveau client", { variant: "primary", icon: "plus" })),
  content: X("Table", { columns: ["Client", end("Points"), end("Commandes"), end("Dernière visite")],
    rows: CLIENTS.map((c, i) => ({ ...(i === 0 ? { selected: true } : {}), cells: [{ name: { hue: "slate", icon: "user", title: c[0] } }, c[1] ? { text: c[1] } : { text: "sans points", tone: "muted", numeric: false }, { text: c[2] }, { text: c[3], numeric: false }] })),
    add: "Nouveau client" }),
  inspector: [
    X("InspectorHeader", { hue: "slate", icon: "user", title: "Client exemple", subtitle: "Depuis sept. 2026" }),
    isec("Points", "1 point par euro, 500 points : 5,00 € offerts", X("Figure", { value: "412", unit: "points" }),
      gap(12, X("MarginBar", { value: 412, max: 500, tone: "signal", label: "412 sur 500" })),
      gap(12, X("FieldGrid", { columns: "1fr auto", align: "end" }, field("Ticket du jour", tf("18,40 €", { align: "end", numeric: true, focused: true })), B("Ajouter 18 points", { variant: "primary" }))),
      gap(8, small("Par une carte sans contact, plus tard."))),
    isec("Commandes", "3", X("Lines", {},
      X("Line", { label: "Samedi 5 déc.", detail: "number cake, tartelettes", value: "290,00 €" }),
      X("Line", { label: "12 oct.", detail: "1 fraisier", value: "38,00 €" }),
      X("Line", { label: "20 sept.", detail: "24 tartelettes", value: "132,00 €" }))),
    isec("Contact", "", X("FieldGrid", {}, field("E-mail", tf("client@exemple.fr")), field("Note", tf("Retrait plutôt le matin"))),
      gap(8, small("D'accord pour être enregistré, le 12 sept. 2026."))),
  ] });

// ---------- Tableau de bord: all the data, the year against the year before ----------
// 2026 to November: 101 029,40 € = salon 62 140,00 + commandes 20 310,00 + marchés 18 579,40; 2025 to November: 90 750,00 €
const Y26 = [7120, 7480, 8260, 8940, 9610, 9880, 10420, 8150, 9730, 10260, 11179.4, null];
const Y25 = [6410, 6720, 7350, 7980, 8540, 8910, 9260, 7640, 8820, 9140, 9980, 12460];
const MON = ["janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc."];
const tile = (label, value, change, tone, was) => X("Panel", {}, T("div", { style: { display: "flex", flexDirection: "column", gap: 4 } },
  small(label), T("b", { className: "pa-num", style: { fontSize: 20, fontWeight: 650 } }, value),
  T("div", { style: { display: "flex", gap: 8, alignItems: "center", whiteSpace: "nowrap" } }, X("Rate", { tone }, change), small(was))));
const yearChart = () => {
  const top = 12500, h = 110;
  const bar = (v, style) => T("i", { style: { width: 10, height: v ? (v / top) * h : 0, borderRadius: "3px 3px 0 0", ...style } });
  return X("Panel", {}, T("div", {},
    T("div", { style: { display: "flex", gap: 16, fontSize: 11.5, marginBottom: 10 }, className: "pa-muted" },
      T("span", {}, T("i", { style: { display: "inline-block", width: 10, height: 10, borderRadius: 2, background: "var(--accent)", marginRight: 6 } }), "2026"),
      T("span", {}, T("i", { style: { display: "inline-block", width: 10, height: 10, borderRadius: 2, background: "var(--hue-grey-soft)", boxShadow: "inset 0 0 0 1.5px var(--hue-grey)", marginRight: 6 } }), "2025")),
    T("div", { style: { display: "grid", gridTemplateColumns: "repeat(12, 1fr)", alignItems: "end", height: h, borderBottom: "1px solid var(--line)" } },
      ...MON.map((_, i) => T("div", { style: { display: "flex", justifyContent: "center", alignItems: "flex-end", gap: 3, height: "100%" } },
        bar(Y25[i], { background: "var(--hue-grey-soft)", boxShadow: "inset 0 0 0 1.5px var(--hue-grey)" }), bar(Y26[i], { background: "var(--accent)" })))),
    T("div", { style: { display: "grid", gridTemplateColumns: "repeat(12, 1fr)", fontSize: 11, textAlign: "center", marginTop: 6 }, className: "pa-muted" }, ...MON.map((m) => T("span", {}, m)))));
};
const DASH_BOOKS = [
  ["copper", "receipt-euro", "Salon de thé", "62 140,00 €", "55 980,00 €", "+ 11 %", "11,40 € le ticket"],
  ["blue", "shopping-bag", "Commandes", "20 310,00 €", "16 450,00 €", "+ 23 %", "162,00 € la commande"],
  ["green", "store", "Marchés", "18 579,40 €", "18 320,00 €", "+ 1 %", "6,80 € la vente"],
];
const scrDash = (over, look) => screen({ side: side("dash"), over,
  toolbar: bar("Tableau de bord", "De janvier à novembre, face à 2025", X("PopUpButton", { value: "2026" }), X("PopUpButton", { value: "Face à 2025" }), X("PopUpButton", { value: "Tous les carnets" })),
  content: [
    T("div", { style: { display: "grid", gridTemplateColumns: "repeat(3, 1fr)", gap: 12, marginBottom: 8 } },
      tile("Ventes, janvier à novembre", "101 029,40 €", "+ 11 %", "good", "2025 : 90 750 €"),
      tile("Novembre", "11 179,40 €", "+ 12 %", "good", "2025 : 9 980 €"),
      tile("Marge sur coût complet", "37 %", "+ 2 points", "good", "2025 : 35 %")),
    sec("Ventes par mois", "TTC", yearChart()),
    sec("Par carnet", "janvier à novembre", X("Table", { columns: ["Carnet", end("2026"), end("2025"), end("Évolution"), end("Panier moyen")],
      rows: DASH_BOOKS.map((b) => ({ cells: [{ name: { hue: b[0], icon: b[1], title: b[2] } }, { text: b[3] }, { text: b[4], tone: "muted" }, { rate: b[5], tone: "good" }, { text: b[6], numeric: false }] })) })),
  ],
  // one inspector, the assistant's: it reads the month, then lists what it spots and the prices to look at again;
  // "Voir" or a price opens the detail in the same inspector (Encours-V-x-regarder)
  inspector: look || [
    isec("Le mois lu", "Assistant exemple", T("div", { style: { display: "flex", gap: 10, alignItems: "flex-start" } }, X("Badge", { hue: "blue", icon: "bot", size: 28 }),
      X("Text", {}, "Ton meilleur mois : + 12 % sur novembre 2025, porté par les commandes. Les marchés baissent sous la pluie."))),
    isec("À regarder", "4 points", X("List", {},
      X("ListRow", { hue: "signal", icon: "coins", badgeSize: 28, title: "Espèces", subtitle: "3e mois d'écart de suite" }, B("Voir", { size: "small" })),
      X("ListRow", { hue: "signal", icon: "receipt", badgeSize: 28, title: "Grossiste exemple", subtitle: "3 fois l'habitude" }, B("Voir", { size: "small" })),
      X("ListRow", { hue: "gold", icon: "tartelette", badgeSize: 28, title: "Tartelette, marché", subtitle: "vendue en entier" }, B("5,50 € ?", { size: "small" })),
      X("ListRow", { hue: "gold", icon: "flan", badgeSize: 28, title: "Flan, la part", subtitle: "marge sous 35 %", subtitleTone: "warn" }, B("4,20 € ?", { size: "small" })))),
    isec("Face au prévisionnel", "janvier à novembre", X("Lines", {},
      X("Line", { label: "Prévu", value: "98 000,00 €" }),
      X("Line", { label: "Réel", detail: "+ 3 %", detailTone: "good", value: "101 029,40 €" }))),
    isec("Ce qui bouge", "face à 2025", X("Lines", {},
      X("Line", { label: "Number cake", detail: "14 commandes, 6 en 2025", detailTone: "good", value: "+ 133 %" }),
      X("Line", { label: "Panier moyen au salon", detail: "10,80 € en 2025", detailTone: "good", value: "+ 6 %" }))),
  ] });

// ---------- The ideas Bram kept on 2026-12-04, part of the milestone ----------
// prepare a market: what to bring, proposed from the markets before it and the weather announced
// 45 × 5,00 + 30 × 3,80 + 60 × 1,60 + 55 × 2,20 + 30 × 3,00 = 646,00 € if everything goes
const PREP = [
  ["gold", "tartelette", "Tartelette citron meringuée", "45", "vendue en entier 6 marchés sur 6", "40 le 28 nov."],
  ["gold", "flan", "Flan vanille, la part", "30", "15 invendus sous la pluie le 28 nov.", "40 le 28 nov."],
  ["amber", "financier", "Financier noisette", "60", "vendu en entier 5 marchés sur 6", "60 le 28 nov."],
  ["amber", "cookie", "Cookie chocolat noisette", "55", "20 invendus le 28 nov.", "72 le 28 nov."],
  ["blue", "cup-soda", "Limonade 33 cl", "30", "peu vendue par temps froid", "50 le 28 nov."],
];
const scrPrepare = () => screen({ side: side("ven", "marches"),
  toolbar: back("Samedi 5 déc.", "Marché exemple du samedi, à préparer", "green", "store", B("Imprimer la liste", { icon: "printer" }), B("Garder", { variant: "primary" })),
  content: [
    sec("À apporter", "proposé d'après les marchés passés et la météo", X("List", {},
      ...PREP.map((p) => X("ListRow", { hue: p[0], icon: p[1], badgeSize: 28, title: p[2], subtitle: p[4] }, qty(p[5]), X("Stepper", { value: p[3] }))),
      X("ListRow", { title: "Ventes attendues", subtitle: "aux prix du canal Marché, si tout part comme prévu" }, T("b", { className: "pa-num", style: { width: 76, textAlign: "right" } }, "646,00 €")))),
  ],
  inspector: [
    isec("La météo", "annoncée le 3 déc.", X("Lines", {},
      X("Line", { label: "Samedi 5 déc.", detail: "pluie l'après-midi", detailTone: "warn", value: "7°" })),
      gap(8, small("Le lieu et la date du marché partent chez le service météo."))),
    isec("Marchés comparables", "", X("Lines", {},
      X("Line", { label: "Samedi 28 nov.", detail: "pluie, 6°", value: "571,40 €" }),
      X("Line", { label: "Samedi 7 nov.", detail: "pluie, 8°", value: "431,60 €" }),
      X("Line", { label: "Samedi 6 déc. 2025", detail: "sec, 5°", value: "702,00 €" }))),
    isec("Pourquoi", "Assistant exemple", T("div", { style: { display: "flex", gap: 10, alignItems: "flex-start" } }, X("Badge", { hue: "blue", icon: "bot", size: 28 }),
      X("Text", {}, "Sous la pluie, tes marchés font un quart de moins, surtout sur les flans et les boissons. Les tartelettes partent quoi qu'il arrive : j'en ajoute 5.")),
      gap(10, small("Comptoir calcule les quantités ; l'assistant les explique."))),
  ] });

// a question asked in a sentence, ⌘K: the assistant reads the question, Comptoir finds the figures
const askSales = X("CommandPalette", { query: "combien de tartelettes au marché en novembre ?", hints: ["⏎ pour ouvrir", "⌘C pour copier la réponse"], groups: [
  { title: "La réponse", items: [{ hue: "gold", icon: "tartelette", label: "186 tartelettes, 930,00 €", detail: "3 marchés détaillés sur 4 saisis, novembre", highlighted: true }] },
  { title: "Pour comparer", items: [{ hue: "gold", icon: "tartelette", label: "152 tartelettes en novembre 2025", detail: "+ 22 %" }] },
  { title: "Ouvrir", items: [{ hue: "green", icon: "store", label: "Les marchés de novembre", detail: "Marchés" }] },
] });

// the spending made from bank lines: category proposed from the spendings before, VAT computed
const PROPOSED = [["3 déc.", "Fournitures exemple", "Emballages", "27,40 €", "4,57 €"], ["2 déc.", "Quincaillerie exemple", "Entretien", "18,90 €", "3,15 €"]];
const scrSpendProposed = () => screen({ side: side("cpt", "depenses"),
  toolbar: bar("Dépenses", "Décembre, 2 catégories proposées", X("PopUpButton", { value: "Décembre" }), X("PopUpButton", { value: "Catégories" }), X("PopUpButton", { value: "Règlements" }), X("SearchField", { placeholder: "Chercher", shortcut: "⌘F", width: 150 }), X("ToolbarSeparator"), B("Nouvelle dépense", { variant: "primary", icon: "plus" })),
  content: X("Table", { columns: ["Dépense", end("TTC"), end("TVA"), "Catégorie"],
    rows: [...PROPOSED.map((p, i) => ({ ...(i === 0 ? { selected: true } : {}), cells: [{ name: { hue: "slate", icon: "receipt", title: p[1], subtitle: `${p[0]}, CB, venue du relevé` } }, { text: p[3] }, { text: p[4] }, { rate: p[2] + ", proposée", tone: "warn" }] })),
      { cells: [{ name: { hue: "slate", icon: "receipt", title: "Laiterie exemple", subtitle: "1er déc., virement" } }, { text: "96,40 €" }, { text: "5,03 €" }, { text: "Achats", numeric: false }] }],
    add: "Nouvelle dépense" }),
  inspector: [
    X("InspectorHeader", { hue: "slate", icon: "receipt", title: "Fournitures exemple", subtitle: "CB du 3 déc., 27,40 €" }),
    isec("Proposé", "Assistant exemple", T("div", { style: { display: "flex", gap: 10, alignItems: "flex-start" } }, X("Badge", { hue: "blue", icon: "bot", size: 28 }),
      X("Text", {}, "Emballages, comme tes 4 dépenses passées chez Fournitures exemple.")),
      gap(12, X("FieldGrid", { columns: "1fr 1fr" }, field("Catégorie", X("PopUpButton", { fill: true, value: "Emballages" })), field("TVA à 20 %", tf("4,57 €", { align: "end", numeric: true })))),
      X("Actions", {}, B("Garder", { variant: "primary" }))),
  ] });

// what the assistant spots, and the prices to look at again: Comptoir computes, the assistant points and explains
// one point opened from "À regarder": the price of the tartelette at the market, the figures by Comptoir, the reading by the assistant
// at 5,00 € and a full cost of 2,90 €, the margin is 42 %; at 5,50 €, 47 %
const dashLook = [
  X("InspectorHeader", { hue: "gold", icon: "tartelette", title: "Tartelette, marché", subtitle: "Prix à revoir, 1 sur 4 à regarder" }),
  isec("Pourquoi", "Assistant exemple", T("div", { style: { display: "flex", gap: 10, alignItems: "flex-start" } }, X("Badge", { hue: "blue", icon: "bot", size: 28 }),
    X("Text", {}, "Vendue en entier à chacun de tes 6 derniers marchés, souvent avant midi. À 5,50 €, elle reste sous le prix des commandes."))),
  isec("Les chiffres", "calculés par Comptoir", X("Lines", {},
    X("Line", { label: "Prix au marché", value: "5,00 €" }),
    X("Line", { label: "Coût complet", value: "2,90 €" }),
    X("Line", { label: "Marge", detail: "à 5,50 € : 47 %", detailTone: "good", value: "42 %" }),
    X("Line", { label: "Prix en commande", value: "5,50 €" }))),
  isec("Le prix au marché", "rien ne change sans toi", X("Actions", { align: "start" }, B("Garder 5,00 €"), B("Passer à 5,50 €", { variant: "primary" }))),
];

export const SALES_BLOCK = {
  id: "ventes",
  title: "Ventes et comptes, jalon V",
  intro: "Le jalon V, après la synchronisation et avant le mobile. Comptoir garde chaque vente de chaque carnet (la caisse du salon, les commandes, les marchés), avec la précision que tu as ; les paiements et les dépenses ; il les relie au relevé de banque et aux espèces comptées, et dit ce qui manque avant d'envoyer le mois au comptable. Il n'encaisse rien (la caisse, c'est SumUp), ne fait ni devis ni facture (l'outil de ton comptable) et ne tient pas les comptes. Le tableau de bord réunit les chiffres ; l'assistant lit, propose et explique, Comptoir calcule chaque chiffre. Tout passe aussi par MCP. Commente un écran pour dire ce que tu gardes.",
  rows: [
    ["Encours-V-tableau", "Le tableau de bord", scrDash, "Toutes les données en un endroit : l'année face à la précédente, mois par mois et carnet par carnet, le réel face au prévisionnel, le panier moyen, ce qui monte et ce qui baisse. Le panneau est celui de l'assistant : il lit le mois et liste ce qui est à regarder ; Comptoir calcule chaque chiffre. Filtré par année, par année de comparaison et par carnet."],
    ["Encours-V-x-regarder", "Un point à regarder, ouvert", () => scrDash(null, dashLook), "Le tableau de bord n'a qu'un panneau, celui de l'assistant : le mois lu, puis « À regarder », qui réunit ce qui sort de l'habitude (un écart d'espèces qui revient, une dépense trois fois plus grosse) et les prix à revoir (un produit toujours vendu en entier, une marge sous l'objectif). Un point s'ouvre dans ce même panneau : pourquoi, les chiffres de Comptoir, et le choix, qui reste le tien."],
    ["Encours-V-x-question", "Une question en une phrase", () => scrDash(askSales), "⌘K, une question sur les ventes : l'assistant comprend la phrase, Comptoir trouve les chiffres et les compare à l'an passé. La même question passe par MCP depuis l'assistant."],
    ["Encours-V-mois", "Le mois et ce qui manque", () => scrMonth(), "Le mois réunit les trois carnets, les paiements attendus et ceux retrouvés sur le relevé et dans la caisse. « Ce qui manque » liste ce qui empêche un mois complet ; rien ne bloque. Un doublon possible (un ticket de caisse qui paie une commande) est proposé, pas décidé. La précision des ventes nourrit le prévisionnel (M4, source « mesuré »)."],
    ["Encours-V-export", "Exporter le mois", () => scrMonth(exportSheet), "L'export pour le comptable : ventes, TVA collectée par taux, dépenses avec la TVA déductible, banque et espèces. Les points ouverts partent dans une note. Clôturer un mois le fige ; une correction va dans le mois en cours."],
    ["Encours-V-x-meteo", "Les marchés passés, et le prochain proposé", () => scrMarkets(null, MK, marketsBar(), true), "Chaque marché garde la météo de son lieu et de son jour, prise d'un service en ligne : un marché sous la pluie se compare aux marchés sous la pluie. Un marché qui revient propose sa prochaine date ; « Préparer » l'ajoute, chaque samedi désormais, et ouvre sa préparation."],
    ["Encours-V-marches-avenir", "Les marchés à venir", () => scrMarketsUpcoming(), "Les marchés prévus, une fois ou chaque semaine, préparés ou non ; un marché annulé reste visible, barré de son état. « Passés » montre ceux qui ont eu lieu, à saisir ou saisis."],
    ["Encours-V-marche-prevoir", "Prévoir un marché", () => scrMarketsUpcoming(newMarket), "Son nom, son adresse (pour la météo), son jour et ses horaires, s'il revient chaque semaine ou chaque mois, le prix de l'emplacement, noté en dépense le jour venu. Un marché qui revient sans avoir été prévu est proposé dans « Passés »."],
    ["Encours-V-x-preparer", "Préparer un marché", scrPrepare, "Ce qu'il faut apporter, proposé d'après les marchés comparables (même météo, même saison, l'an passé) et les invendus. Comptoir calcule les quantités et les ventes attendues ; l'assistant dit pourquoi. La liste s'imprime pour le labo."],
    ["Encours-V-marche-passe", "Un marché préparé, une fois passé", () => scrMarkets(entry("planned"), MK_AFTER, marketsBar("past", "6 marchés, 2 à saisir", "Depuis novembre")), "Le lendemain, le marché préparé passe dans « Passés », à saisir. Ce qui a été apporté est repris de la préparation, à corriger. « N'a pas eu lieu » le garde, sans vente, pour le prévisionnel et la météo."],
    ["Encours-V-marche-pieces", "Un marché pièce par pièce", scrPieces, "Le cas entre les deux : pas le détail des ventes, mais ce qui a été apporté et ce qui reste de chaque produit, et ce qui a été encaissé. Comptoir calcule les ventes aux prix du canal Marché et vérifie qu'elles tombent sur l'encaissé. Sans le nombre de ventes, pas de panier moyen."],
    ["Encours-V-marche-saisie", "Saisir un marché", () => scrMarkets(entrySheet), "Ce qui a été apporté d'abord, pour savoir ce qui reste. Puis ce qui s'est vendu, comme tu l'as : une photo du carnet, une phrase, ou pièce par pièce. Rien n'est obligatoire ; un marché peut n'avoir qu'un total. Jamais sur le téléphone au marché : tout se fait ici, après."],
    ["Encours-V-marche-phrase", "Un marché lu dans une phrase", () => scrReading("phrase"), "L'assistant retrouve la carte chez SumUp, répartit le reste sur ce qui a été apporté aux prix du canal Marché, et pose ses questions. Chaque ligne dit si elle vient de ta phrase ou d'une estimation ; Comptoir calcule chaque chiffre."],
    ["Encours-V-marche-photos", "Ajouter les photos du carnet", () => scrMarkets(entry("photo")), "Les pages du carnet arrivent par AirDrop, glissées sur la feuille ou choisies dans un dossier. Ce qui part chez Anthropic est dit avant « Lire »."],
    ["Encours-V-marche-photo", "Un marché lu sur la photo du carnet", () => scrReading("photo"), "Le carnet de ventes, une ligne par vente (ce qui est vendu, comment c'est payé, le montant), photographié et arrivé par AirDrop comme dans IA1. Chaque vente est gardée : les produits se comptent sur les ventes, et le marché a son nombre de ventes et son panier moyen. Une ligne mal lue est proposée d'après les prix, et demandée. La photo est gardée avec le marché."],
    ["Encours-V-caisse", "Importer l'export de la caisse", scrTill, "L'export de SumUp, un mois ou plus, en CSV ; son API plus tard si elle le permet. Chaque article de la caisse est relié une fois à un produit. Un solde de commande payé à la caisse est rattaché à sa commande, pour ne pas compter deux fois."],
    ["Encours-V-commandes", "Les commandes", scrOrders, "Les commandes à venir d'abord, puis les passées ; filtrées par paiement (à payer, acompte, payée) et cherchées par client."],
    ["Encours-V-commande", "Une commande et ses paiements", scrOrder, "La commande ne fait plus de devis : son numéro et celui de la facture viennent de l'outil du comptable. Les paiements sont notés, pas encaissés, et retrouvés sur le relevé ou dans la caisse."],
    ["Encours-V-clients", "Clients et points", scrClients, "Un fichier client simple : ses commandes, ses points, son contact et son accord pour être enregistré. Les points s'ajoutent à la main dès le début, par une carte sans contact plus tard."],
    ["Encours-V-banque", "Associer le relevé", scrBank, "Toutes les lignes de tous les relevés importés (CSV, OFX ou PDF, aucune connexion à la banque), filtrées par mois et par « à associer ». Chaque ligne garde sa source : le relevé d'où elle vient, en aperçu, la ligne marquée. Chaque ligne est associée à ce qui l'explique : les versements SumUp aux ventes carte (frais déduits), les virements aux commandes, les prélèvements aux dépenses, les versements d'espèces à la caisse. Ce qui reste, l'assistant le propose en disant pourquoi ; rien n'est associé sans toi."],
    ["Encours-V-especes", "Les espèces", scrCash, "Du fond de caisse au compte : ce qui est entré (caisse, marchés), ce qui est sorti (les dépenses payées en espèces en une ligne, chaque remise à la banque), ce qui devrait rester, ce qui a été compté. Un écart s'explique par une note."],
    ["Encours-V-depenses", "Les dépenses", scrSpend, "Chaque dépense avec sa catégorie, sa TVA et comment elle est réglée : CB, virement, prélèvement ou chèque, retrouvés sur le relevé (un chèque pas encore débité attend), ou espèces, sorties de la caisse. Chaque dépense reste ici ; l'écran Espèces n'en montre que le total. Les factures lues en M5 deviennent des dépenses. Les justificatifs sont une option des réglages, désactivée par défaut : désactivée, aucun écran ne les mentionne, celui-ci compris."],
    ["Encours-V-x-depenses", "Les dépenses classées", scrSpendProposed, "Une ligne du relevé sans dépense en face devient une dépense ; l'assistant propose sa catégorie d'après les dépenses passées, Comptoir calcule la TVA. Rien n'est gardé sans toi."],
  ],
};
