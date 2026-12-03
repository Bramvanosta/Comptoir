// The screens of milestone M4, the forecast, drawn ahead of its tickets. Rows as in SCREENS: [key, area, title, build, milestone].
// The model proposed: the volumes a person expects to sell, per product, channel and month, priced at the selling
// prices of the channels and costed with the costs the application computes (material, packaging, energy, flat
// amount of a channel). What is left after the fixed charges is what pays the person; it is read against the
// target hourly rate over the production hours. Example data only, in line with the reference (1 035 € of fixed
// charges a month, 115 h of production, 20 € de l'heure, the Tartelette at 3,74 € of full cost).
import { X, T, NAV, screen, B, sec, isec, field, tf } from "./screens.mjs";

// ---------- the frame: the sidebar with a fifth area ----------
const PREV_ITEMS = [{ id: "mois", label: "Mois type" }, { id: "vol", label: "Volumes", count: 11 }, { id: "annee", label: "L'année" }, { id: "treso", label: "Trésorerie" }, { id: "scen", label: "Scénarios", count: 3 }];
const navM4 = (empty) => {
  const nav = NAV(true).map((g) => ({ ...g }));
  const prev = { id: "prev", label: "Prévisionnel", icon: "coins", items: empty ? PREV_ITEMS.slice(0, 1).map(({ count, ...it }) => it) : PREV_ITEMS };
  nav.splice(nav.length - 1, 0, prev);
  return nav;
};
const side = (item, empty) => X("Sidebar", { venue: "Pâtisserie exemple", current: "prev", ...(item ? { currentItem: item } : {}), nav: navM4(empty), status: "Assistant exemple connecté", statusDetail: "par le serveur MCP local" });
const scenarioPick = (value = "Base") => X("PopUpButton", { label: "Scénario", value });
const exportBtn = B("Exporter", { icon: "download" });
const bar = (title, subtitle, ...actions) => X("Toolbar", { title, subtitle }, ...actions);
const num = (t, props = {}) => T("span", { className: "pa-num", ...props }, t);

// ---------- the example forecast: a typical month of 2027 ----------
// [product, hue, icon, salon, commande, marché, CA HT a month]
const VOL = [
  ["Tartelette citron meringuée", "gold", "tartelette", 160, 80, 120, "1 989 €"],
  ["Flan vanille", "gold", "flan", 100, null, 80, "688 €"],
  ["Éclair café", "copper", "eclair", 120, null, null, "458 €"],
  ["Fraisier", "rose", "fraise", null, 16, null, "576 €"],
  ["Cookie chocolat noisette", "amber", "cookie", null, null, 200, "418 €"],
  ["Financier noisette", "amber", "financier", null, null, 260, "395 €"],
  ["Limonade 33 cl", "blue", "cup-soda", 90, null, 70, "469 €"],
];
const CH = [["copper", "coffee", "Salon de thé"], ["blue", "shopping-bag", "Commande"], ["green", "store", "Marché"], ["lavender", "calendar", "Événement"]];

// the income statement of a month
const statement = (opts = {}) => X("Lines", {},
  X("Line", { label: "Chiffre d'affaires", detail: opts.caDetail || "1 280 pièces et 16 entremets, hors taxes", value: opts.ca || "4 994 €" }),
  X("Line", { swatch: "seg-1", label: "Matière, emballages et énergie", detail: opts.matDetail || "au coût des recettes, invendus compris", value: opts.mat || "− 1 213 €", ...(opts.matTone ? { valueTone: opts.matTone } : {}) }),
  X("Line", { swatch: "seg-3", label: "Forfaits des canaux", detail: "0,15 € par pièce au marché", value: "− 110 €" }),
  X("Line", { label: "Marge sur coûts variables", detail: opts.ratio || "73,5 % du chiffre d'affaires", value: opts.contrib || "3 671 €", total: true }),
  X("Line", { swatch: "seg-4", label: "Charges fixes", detail: "celles de l'établissement", value: "− 1 035 €" }),
  X("Line", { swatch: "seg-4", label: "Emplacements de marché", detail: "4 marchés à 35 €", value: "− 140 €" }),
  X("Line", { label: opts.restLabel || "Reste pour te payer", value: opts.rest || "2 496 €", total: true, ...(opts.restTone ? { valueTone: opts.restTone } : {}) }));

// the break-even: a ruler of the monthly revenue, the two thresholds marked, the forecast filled
const ruler = ({ value, fill, marks, max = 6000, tone = "good" }) => {
  const at = (v) => (v / max) * 100 + "%";
  return T("div", { style: { position: "relative", padding: "30px 0 26px" } },
    T("div", { style: { position: "relative", height: 14, borderRadius: 7, background: "var(--track)", overflow: "hidden" } },
      T("i", { style: { position: "absolute", left: 0, top: 0, bottom: 0, width: at(fill), background: `var(--${tone})`, borderRadius: 7 } })),
    T("div", { className: "pa-num", style: { position: "absolute", top: 4, left: at(fill), transform: "translateX(-100%)", fontSize: 12, fontWeight: 700, color: `var(--${tone})`, whiteSpace: "nowrap" } }, value),
    ...marks.map(([v, text]) => [
      T("i", { style: { position: "absolute", top: 26, left: at(v), width: 2, height: 22, marginLeft: -1, background: "var(--fg)", borderRadius: 1 } }),
      T("span", { className: "pa-num", style: { position: "absolute", top: 52, left: at(v), transform: "translateX(-50%)", fontSize: 12, color: "var(--muted)", whiteSpace: "nowrap" } }, text)]));
};
const breakEven = (opts = {}) => sec("Seuil de rentabilité", "chiffre d'affaires hors taxes par mois", X("Panel", {},
  ruler({ value: opts.value || "4 994 € prévus", fill: opts.fill || 4994, tone: opts.tone || "good", marks: opts.marks || [[1598, "1 598 € sans te payer"], [4727, "4 727 € en te payant 20 € de l'heure"]] }),
  T("div", { style: { marginTop: 8 } }, X("Text", { tone: "muted", size: "small" }, opts.note || "Au-dessus du seuil de 267 € par mois, soit 5,6 %."))));

const channelTable = (rows) => X("Table", {
  columns: ["Canal", { label: "Chiffre d'affaires", align: "end" }, { label: "Coûts variables", align: "end" }, { label: "Marge", align: "end" }],
  rows: rows.map((r) => ({ cells: [{ name: { hue: r[0], icon: r[1], title: r[2], subtitle: r[3] } }, r[5] ? { text: r[5] } : { text: "aucun volume", tone: "muted" }, { text: r[6] }, r[7] ? { figure: r[7], tone: "good" } : ""] })) });
const CH_ROWS = [
  ["copper", "coffee", "Salon de thé", "470 pièces, 5 % d'invendus", "470", "2 132 €", "460 €", "1 672 €"],
  ["blue", "shopping-bag", "Commande", "96 pièces, sans invendu", "96", "993 €", "239 €", "754 €"],
  ["green", "store", "Marché", "730 pièces, 10 % d'invendus", "730", "1 869 €", "625 €", "1 244 €"],
  ["lavender", "calendar", "Événement", "pas de volume", "aucune", "", "", null],
];

const restsOn = (complete = true) => isec("Sur quoi il repose", "au 3 déc. 2026", X("Lines", {},
  X("Line", { label: "Coûts complets", detail: complete ? "7 produits, tous complets" : "8 produits, 1 incomplet", ...(complete ? {} : {}), value: complete ? "à jour" : "1 manque", ...(complete ? {} : { valueTone: "warn" }) }),
  X("Line", { label: "Charges fixes", detail: "7 charges, Établissement", value: "1 035 €" }),
  X("Line", { label: "Taux horaire cible", detail: "Établissement", value: "20,00 €" }),
  X("Line", { label: "Heures de production", detail: "par mois en moyenne", value: "115 h" }),
  X("Line", { label: "Prix de vente", detail: "ceux des canaux", value: "11 prix" })));
const hoursSec = isec("Le temps de travail", "",
  X("Figure", { value: "61,5 h", unit: "sur 115 h par mois", size: "medium" }),
  T("div", { style: { margin: "12px 0 8px" } }, X("MarginBar", { value: 61.5, max: 115, tone: "signal", label: "61,5 h de travail sur 115 h" })),
  X("Text", { tone: "muted", size: "small" }, "Le travail des étapes de tes recettes, pour ces volumes. Il reste 53,5 h."));

// ---------- the typical month ----------
const scrMonth = () => screen({ side: side("mois"),
  toolbar: bar("Mois type", "2027, scénario de base", scenarioPick(), X("ToolbarSeparator"), exportBtn),
  content: [
    sec("Un mois type", "en euros hors taxes", X("Panel", {}, statement())),
    breakEven(),
    sec("Par canal", "", channelTable(CH_ROWS)),
  ],
  inspector: [
    isec("Reste pour te payer", "par mois",
      X("Figure", { value: "2 496 €" }),
      T("div", { style: { display: "flex", alignItems: "center", gap: 8, marginTop: 10 } }, X("Rate", { tone: "good" }, "21,70 € de l'heure"), X("Text", { tone: "muted", size: "small" }, "sur 115 h, objectif 20,00 €"))),
    hoursSec,
    restsOn(),
  ] });

// ---------- the first forecast ----------
const emptyNav = () => X("Sidebar", { venue: "Pâtisserie exemple", current: "prev", nav: navM4(true), status: "Assistant exemple connecté", statusDetail: "par le serveur MCP local" });
const ready = (title, sub, value, tone, action) => X("ListRow", { icon: tone === "warn" ? "triangle-alert" : "circle-check", title, subtitle: sub, ...(tone === "warn" ? { subtitleTone: "warn" } : {}) },
  action ? B(action, { size: "small" }) : X("Rate", { tone: "good" }, value));
const scrEmpty = () => screen({ side: emptyNav(),
  toolbar: bar("Prévisionnel", "Aucun prévisionnel"),
  content: X("EmptyState", { marks: CH.map((c) => ({ hue: c[0], icon: c[1] })), title: "Pas encore de prévisionnel", text: "Il part des coûts de tes recettes, de tes charges et de tes canaux. Tu n'ajoutes que ce que tu penses vendre." },
    X("Actions", {}, B("Commencer le prévisionnel 2027", { variant: "primary", icon: "plus" })),
    X("List", {},
      ready("Recettes au coût complet", "16 sur 17", "", "warn", "Voir la recette incomplète"),
      ready("Canaux et prix de vente", "4 canaux, 11 prix", "prêt"),
      ready("Charges fixes", "1 035 € par mois", "prêt"),
      ready("Heures de production", "115 h par mois, 20,00 € de l'heure", "prêt"))) });

// ---------- the volumes ----------
const cellIn = (v, on) => v == null
  ? T("span", { className: "pa-muted", style: { fontSize: 12 } }, "pas vendu")
  : T("div", { style: { display: "inline-block", width: 64 } }, tf(String(v), { align: "end", numeric: true, ...(on ? { focused: true } : {}) }));
const th = (t, end, w) => T("th", { className: end ? "is-end" : undefined, style: w ? { width: w } : undefined }, t);
const td = (end, ...kids) => T("td", { className: end ? "is-end" : undefined, style: { padding: "8px 16px" } }, ...kids);
const volTable = T("div", { className: "pa-list" }, T("table", { className: "pa-table" },
  T("thead", {}, T("tr", {}, th("Produit"), ...CH.slice(0, 3).map((c) => th(c[2], true, 96)), th("Par mois", true, 84))),
  T("tbody", {},
    ...VOL.map((v, i) => T("tr", { className: i === 0 ? "is-selected" : undefined },
      td(false, T("span", { className: "pa-cell-name" }, X("Badge", { hue: v[1], icon: v[2] }), T("span", { className: "pa-row-text" }, T("b", {}, v[0])))),
      td(true, cellIn(v[3], i === 0)), td(true, cellIn(v[4])), td(true, cellIn(v[5])), td(true, num(v[6])))),
    T("tr", {}, td(false, T("span", { className: "pa-row-text" }, T("b", {}, "Invendus"), T("small", {}, "part de ce qui est produit"))),
      td(true, cellIn("5 %")), td(true, cellIn("0 %")), td(true, cellIn("10 %")), td(true, "")),
    T("tr", {}, td(false, T("span", { className: "pa-row-text" }, T("b", {}, "Total"))),
      td(true, num("470")), td(true, num("96")), td(true, num("730")), td(true, T("b", { className: "pa-num" }, "4 994 €"))))),
  X("ListAddRow", { icon: "search" }, "Ajouter un produit ou un canal"));
const scrVolumes = () => screen({ side: side("vol"),
  toolbar: bar("Volumes", "Ce que tu penses vendre en un mois type", scenarioPick(), X("ToolbarSeparator"), exportBtn),
  content: [sec("Par produit et par canal", "pièces par mois", volTable)],
  inspector: [
    X("InspectorHeader", { hue: "gold", icon: "tartelette", title: "Tartelette citron meringuée", subtitle: "Tartes et flans, 3,74 € par pièce" }),
    isec("Ce qu'elle rapporte", "par mois", X("Lines", {},
      X("Line", { label: "Salon de thé", detail: "160 à 6,27 € hors taxes", value: "1 003 €" }),
      X("Line", { label: "Commande", detail: "80 à 5,21 € hors taxes", value: "417 €" }),
      X("Line", { label: "Marché", detail: "120 à 4,74 € hors taxes", value: "569 €" }),
      X("Line", { label: "Chiffre d'affaires", value: "1 989 €", total: true }),
      X("Line", { label: "Marge sur coûts variables", detail: "après matière, boîtes et forfaits", value: "1 594 €" }))),
    isec("Ce qu'il faut produire", "", X("Figure", { value: "382", unit: "pièces par mois", size: "medium" }),
      T("p", { className: "pa-isec-text" }, "32 fournées de 12, dont 16 pièces d'invendus. 38 h de travail.")),
  ] });

// ---------- the year ----------
const MONTHS = ["janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc."];
const SEASON = ["70 %", "80 %", "90 %", "100 %", "110 %", "110 %", "100 %", "25 %", "100 %", "100 %", "100 %", "140 %"];
const CA = [3495, 3995, 4494, 4994, 5493, 5493, 4994, 1248, 4994, 4994, 4994, 6991];
const VAR = [926, 1058, 1191, 1323, 1455, 1455, 1323, 331, 1323, 1323, 1323, 1852];
const FIX = [1175, 1175, 1175, 1175, 1175, 1175, 1175, 1035, 1175, 1175, 1175, 1175];
const REST = [1394, 1761, 2129, 2496, 2863, 2863, 2496, -117, 2496, 2496, 2496, 3964];
const CUM = [1394, 3156, 5284, 7780, 10643, 13505, 16001, 15883, 18379, 20875, 23370, 27334];
const fmt = (n) => (n < 0 ? "− " : "") + String(Math.abs(n)).replace(/\B(?=(\d{3})+(?!\d))/g, " ");
// columns of bars, one per month, on a baseline; negative values hang under it
const bars = (series, { max, min = 0, height = 150, tone = (v) => (v < 0 ? "bad" : "seg-1"), labels = true, second }) => {
  const span = max - min, zero = (max / span) * height;
  return T("div", { style: { display: "grid", gridTemplateColumns: "180px repeat(12, minmax(0, 1fr))", alignItems: "end" } },
    T("div", { style: { height: height + 22, display: "flex", flexDirection: "column", justifyContent: "flex-end", gap: 8, paddingBottom: 26 } },
      ...(second ? [T("span", { style: { display: "flex", alignItems: "center", gap: 8, fontSize: 12, color: "var(--muted)" } }, T("i", { style: { width: 10, height: 10, borderRadius: 3, background: "var(--seg-4)" } }), second[0])] : []),
      T("span", { style: { display: "flex", alignItems: "center", gap: 8, fontSize: 12, color: "var(--muted)" } }, T("i", { style: { width: 10, height: 10, borderRadius: 3, background: "var(--seg-1)" } }), labels)),
    ...series.map((v, i) => T("div", { style: { position: "relative", height: height + 22, borderBottom: "0" } },
      second ? T("i", { style: { position: "absolute", left: "calc(50% - 14px)", width: 12, bottom: 22 + height - zero, height: (second[1][i] / span) * height, background: "var(--seg-4)", borderRadius: "3px 3px 0 0" } }) : null,
      T("i", { style: { position: "absolute", left: second ? "calc(50% + 2px)" : "calc(50% - 10px)", width: second ? 12 : 20, ...(v >= 0 ? { bottom: 22 + height - zero, height: (v / span) * height, borderRadius: "3px 3px 0 0" } : { top: zero, height: (-v / span) * height, borderRadius: "0 0 3px 3px" }), background: `var(--${tone(v)})` } }),
      T("i", { style: { position: "absolute", left: 0, right: 0, top: zero, height: 1, background: "var(--line-strong)" } }),
      T("span", { style: { position: "absolute", bottom: 0, left: 0, right: 0, textAlign: "center", fontSize: 12, color: "var(--muted)" } }, MONTHS[i]))));
};
const ytd = (end, kids, props = {}) => T("td", { className: end ? "is-end" : undefined, style: { padding: "9px 6px", ...(props.style || {}) } }, kids);
const yearRow = (lab, sub, cells, opts = {}) => T("tr", {},
  T("td", { style: { padding: "9px 16px" } }, T("span", { className: "pa-row-text" }, T("b", { style: opts.total ? {} : { fontWeight: 500 } }, lab), sub ? T("small", {}, sub) : null)),
  ...cells.map((c, i) => ytd(true, opts.input ? T("div", {}, tf(c, { align: "end", numeric: true, width: "100%", ...(i === 7 ? { focused: true } : {}) })) : T(opts.total ? "b" : "span", { className: "pa-num " + (opts.tone ? opts.tone(c) : ""), style: { fontSize: 12.5 } }, typeof c === "number" ? fmt(c) : c))));
const yearTable = (rows) => T("div", { className: "pa-list" }, T("table", { className: "pa-table", style: { tableLayout: "fixed" } },
  T("thead", {}, T("tr", {}, T("th", { style: { width: 180 } }, "En euros hors taxes"), ...MONTHS.map((m) => T("th", { className: "is-end", style: { padding: "0 6px" } }, m)))),
  T("tbody", {}, ...rows)));
const scrYear = (over) => screen({ side: side("annee"), over,
  toolbar: bar("L'année 2027", "56 179 € de chiffre d'affaires, 27 334 € pour te payer", scenarioPick(), X("ToolbarSeparator"), exportBtn),
  content: [
    sec("Mois par mois", "le mois type, selon la saison", X("Panel", {}, bars(REST, { max: 7000, min: -500, height: 140, labels: "Reste pour te payer", second: ["Chiffre d'affaires", CA] }))),
    yearTable([
      yearRow("Saison", "part du mois type", SEASON, { input: true }),
      yearRow("Chiffre d'affaires", "", CA),
      yearRow("Coûts variables", "", VAR),
      yearRow("Charges fixes", "sans marché en août", FIX),
      yearRow("Reste pour te payer", "", REST, { total: true, tone: (v) => (v < 0 ? "pa-bad" : "") }),
      yearRow("Cumul", "", CUM, {}),
    ]),
  ] });

// ---------- the cash plan ----------
const CASH_END = [5084, 4536, 754, 940, 1493, 2045, 2231, -197, -11, 175, 360, 2014];
const CASH_START = [6000, 5084, 4536, 754, 940, 1493, 2045, 2231, -197, -11, 175, 360];
const neg = (v) => (v < 0 ? "pa-bad" : "");
const scrCash = () => screen({ side: side("treso"),
  toolbar: bar("Trésorerie 2027", "Ce qui reste sur le compte à chaque fin de mois", scenarioPick(), X("ToolbarSeparator"), exportBtn),
  content: [
    X("Callout", { title: "Sous zéro fin août et fin septembre" }, T("p", {}, "La fermeture d'août suit l'achat de la vitrine en mars. Au plus bas : − 197 € fin août.")),
    sec("Fin de mois", "", X("Panel", {}, bars(CASH_END, { max: 6000, min: -1000, height: 120, labels: "Trésorerie" }))),
    yearTable([
      yearRow("Début du mois", "", CASH_START, { tone: neg }),
      yearRow("Reste pour te payer", "", REST, { tone: neg }),
      yearRow("Tes prélèvements", "", Array(12).fill(-2000)),
      yearRow("Emprunt", "", Array(12).fill(-310)),
      yearRow("Investissements", "", [0, 0, -3600, 0, 0, 0, 0, 0, 0, 0, 0, 0].map((v) => (v ? v : ""))),
      yearRow("Fin du mois", "", CASH_END, { total: true, tone: neg }),
    ]),
  ],
  inspector: null });

// ---------- a scenario compared with the base ----------
const SCEN = ["Base", "Prudent", "Beurre + 15 %", "Tartelette à 5,80 € au marché"];
const scenBar = (selected) => bar("Scénarios", "3 scénarios à côté de la base", X("Segmented", { items: SCEN, selected, label: "Scénario" }), X("ToolbarSeparator"), B("Nouveau scénario", { icon: "plus" }));
const cmpTable = X("Table", {
  columns: ["Par mois", { label: "Base", align: "end" }, { label: "Beurre + 15 %", align: "end" }, { label: "Écart", align: "end" }],
  rows: [
    ["Chiffre d'affaires", "4 994 €", "4 994 €", "aucun"],
    ["Coûts variables", "1 323 €", "1 387 €", "+ 64 €"],
    ["Marge sur coûts variables", "73,5 %", "72,2 %", "− 1,3 point"],
    ["Reste pour te payer", "2 496 €", "2 432 €", "− 64 €"],
    ["De l'heure, sur 115 h", "21,70 €", "21,15 €", "− 0,55 €"],
    ["Seuil en te payant", "4 727 €", "4 811 €", "+ 84 €"],
    ["Sur l'année", "27 334 €", "26 646 €", "− 688 €"],
  ].map((r, i) => ({ cells: [{ text: r[0], numeric: false }, { text: r[1] }, { text: r[2], ...(i === 3 ? {} : {}) }, { text: r[3], tone: r[3] === "aucun" ? "muted" : i === 0 ? undefined : "bad" }] })) });
const scenContent = [
  sec("Ce qui change", "1 changement", X("List", {},
    X("ListRow", { hue: "gold", icon: "beurre", title: "Beurre doux 82 %", subtitle: "Laiterie exemple, à partir du 1er mars 2027" }, X("Change", { before: "9,40 €", after: "10,81 €", tone: "bad" }), X("IconButton", { icon: "trash-2", label: "Retirer ce changement" })),
    X("ListAddRow", {}, "Ajouter un changement"))),
  sec("Comparé à la base", "", cmpTable),
];
const scrScenario = (over) => screen({ side: side("scen"), toolbar: scenBar(2), content: scenContent, over,
  inspector: [
    isec("Reste pour te payer", "par mois", X("Figure", { value: "2 432 €" }),
      T("div", { style: { display: "flex", alignItems: "center", gap: 8, marginTop: 10 } }, X("Rate", { tone: "good" }, "21,15 € de l'heure"), X("Text", { tone: "muted", size: "small" }, "64 € de moins que la base"))),
    isec("Recettes touchées", "6", X("Lines", {},
      ...[["Tartelette citron meringuée", "3,74 €", "3,80 €"], ["Financier noisette", "0,71 €", "0,77 €"], ["Cookie chocolat noisette", "0,96 €", "1,01 €"], ["Éclair café", "1,96 €", "2,00 €"], ["Flan vanille", "1,92 €", "1,94 €"], ["Fraisier", "14,70 €", "14,92 €"]]
        .map((r) => X("Line", { label: r[0], detail: "coût complet", before: r[1], value: r[2] })))),
  ] });

// ---------- a new scenario ----------
const KINDS = [["euro", "Un prix d'achat", "un article, à partir d'une date"], ["store", "Un prix de vente", "un produit sur un canal"], ["scale", "Des volumes", "en plus ou en moins"], ["calendar", "Un canal", "ses volumes et ses frais"]];
const kind = (k, on) => T("div", { className: "pa-row", style: { minHeight: 0, padding: "10px 12px", gap: 10, borderRadius: 8, border: "1px solid " + (on ? "var(--accent)" : "var(--line)"), ...(on ? { background: "var(--selected)" } : {}) } },
  X("Icon", { name: k[0], size: 16 }), T("div", { className: "pa-row-text" }, T("b", {}, k[1]), T("small", {}, k[2])));
const newScenario = X("Sheet", { x: 456, width: 600, title: "Nouveau scénario", text: "Une copie de la base, avec ce que tu changes." },
  X("SheetPart", {}, X("FieldGrid", { columns: "1.4fr 1fr" }, field("Nom", tf("Un événement par mois", { focused: true })), field("Part de", X("PopUpButton", { value: "Base", width: "100%" })))),
  X("SheetPart", { divided: true, label: "Premier changement" },
    T("div", { style: { display: "grid", gridTemplateColumns: "1fr 1fr", gap: 8 } }, KINDS.map((k, i) => kind(k, i === 3))),
    T("div", { style: { marginTop: 16 } }, X("FieldGrid", { columns: "1.2fr 0.8fr 0.8fr 0.8fr" },
      field("Canal", X("PopUpButton", { icon: "calendar", value: "Événement", width: "100%" })),
      field("Par mois", tf("1", { align: "end", numeric: true })),
      field("Tartelettes", tf("40", { align: "end", numeric: true })),
      field("Frais fixes", tf("60,00 €", { align: "end", numeric: true }))))),
  X("Actions", {}, B("Annuler"), B("Créer le scénario", { variant: "primary" })));
const scrScenarioNew = () => scrScenario(newScenario);

// ---------- a missing cost ----------
const scrIncomplete = () => screen({ side: side("mois"),
  toolbar: bar("Mois type", "2027, scénario de base, 1 coût incomplet", scenarioPick(), X("ToolbarSeparator"), exportBtn),
  content: [
    X("Callout", { title: "Au plus 2 706 € pour te payer" },
      T("div", { style: { display: "flex", alignItems: "center", gap: 12 } },
        T("p", { style: { flex: 1 } }, "Entremets framboise pistache, 6 par mois en commande : la purée de framboise n'a pas de prix, son coût est compté sans elle."),
        B("Donner un prix", { size: "small" }))),
    sec("Un mois type", "en euros hors taxes", X("Panel", {}, statement({ caDetail: "1 280 pièces et 22 entremets, hors taxes", ca: "5 289 €", mat: "au moins − 1 298 €", matDetail: "sans la purée de framboise", matTone: "warn", ratio: "au plus 73,4 % du chiffre d'affaires", contrib: "au plus 3 881 €", restLabel: "Reste pour te payer, au plus", rest: "2 706 €", restTone: "warn" }))),
    breakEven({ value: "5 289 € prévus", fill: 5289, tone: "warn", note: "Le seuil attend le coût de l'entremets." }),
  ],
  inspector: [
    isec("Reste pour te payer", "incomplet",
      X("Figure", { value: "2 706 €", unit: "au plus" }),
      T("div", { style: { marginTop: 16 } }, X("Lines", {},
        X("Line", { swatch: "warn", label: "Purée de framboise", detail: "aucune offre, donc aucun prix" }, B("Donner un prix", { size: "small" }))))),
    hoursSec,
    restsOn(false),
  ] });

// ---------- the export ----------
const box = (on) => T("span", { style: { width: 16, height: 16, flex: "none", borderRadius: 4, display: "flex", alignItems: "center", justifyContent: "center", ...(on ? { background: "var(--accent)", color: "var(--on-accent)" } : { border: "1px solid var(--line-strong)", background: "var(--surface)" }) } }, on ? X("Icon", { name: "check", size: 12, strokeWidth: 3 }) : null);
const check = (on, text, sub) => T("div", { style: { display: "flex", alignItems: "flex-start", gap: 10, padding: "6px 0" } }, T("span", { style: { paddingTop: 1 } }, box(on)), T("div", { className: "pa-row-text" }, T("b", { style: { fontWeight: 500 } }, text), sub ? T("small", {}, sub) : null));
const exportSheet = X("Sheet", { x: 466, width: 520, icon: "download", title: "Exporter le prévisionnel", text: "Un classeur Excel, une feuille par partie." },
  X("SheetPart", { label: "Les parties" }, T("div", { style: { display: "grid", gridTemplateColumns: "1fr 1fr", columnGap: 16 } },
    check(true, "Compte de résultat", "les 12 mois de 2027"), check(true, "Plan de trésorerie", "les 12 mois de 2027"),
    check(true, "Seuil de rentabilité"), check(true, "Hypothèses", "volumes, prix, coûts, charges"),
    check(false, "Coûts complets des recettes", "le détail de chaque recette"))),
  X("SheetPart", { divided: true, label: "Les scénarios" }, T("div", { style: { display: "grid", gridTemplateColumns: "1fr 1fr", columnGap: 16 } },
    check(true, "Base"), check(true, "Prudent"), check(false, "Beurre + 15 %"), check(false, "Tartelette à 5,80 € au marché"))),
  X("Actions", {}, B("Annuler"), B("Exporter…", { variant: "primary" })));
const scrExport = () => scrYear(exportSheet);

export const SCREENS_M4 = [
  ["Previsionnel-vide", "Prévisionnel", "Premier prévisionnel, proposé", scrEmpty, "M4"],
  ["Previsionnel", "Prévisionnel", "Mois type et seuil de rentabilité, proposé", scrMonth, "M4"],
  ["Previsionnel-volumes", "Prévisionnel", "Volumes par produit et par canal, proposé", scrVolumes, "M4"],
  ["Previsionnel-annee", "Prévisionnel", "L'année mois par mois, proposé", scrYear, "M4"],
  ["Previsionnel-tresorerie", "Prévisionnel", "Plan de trésorerie, proposé", scrCash, "M4"],
  ["Previsionnel-scenario", "Prévisionnel", "Un scénario comparé à la base, proposé", scrScenario, "M4"],
  ["Previsionnel-scenario-nouveau", "Prévisionnel", "Nouveau scénario, proposé", scrScenarioNew, "M4"],
  ["Previsionnel-incomplet", "Prévisionnel", "Un coût manque, proposé", scrIncomplete, "M4"],
  ["Previsionnel-export", "Prévisionnel", "Exporter le prévisionnel, proposé", scrExport, "M4"],
];
