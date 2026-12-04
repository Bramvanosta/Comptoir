// The forecast of milestone M4 redrawn from a forecast a person had made in a spreadsheet (decisions.md, "The
// forecast, redrawn from a spreadsheet", 2026-12-04). Drawn on the canvas page "En cours" until Bram confirms it;
// then it replaces screens-m4.mjs. Rows as in PROPOSALS: [file, title, build, note].
// The model: each sale is forecast the way it is sold (visitors a day times an average basket, pieces per product,
// dated gatherings, or an amount over the year spread by month), on the days the venue is open; its costs come
// from the recipes. The fixed, yearly and starting charges, the investments, a loan and the contributions lead to
// what is left for the person, against the net pay they aim for. Three years, the first month by month.
// forecast(example) draws the screens from any example; EXAMPLE is fictional, in a venue without VAT (Q-1103),
// so no amount says "hors taxes".
import { X, T, NAV, screen, B, sec, isec, field, tf } from "./screens.mjs";

const MONTHS = ["janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc."];
const MONTH = ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"];
const SNAME = { h: "Hiver", e: "Été" };

// ---------- the fictional example ----------
export const EXAMPLE = {
  venue: "Pâtisserie exemple", year: 2027, asOf: "au 4 déc. 2026",
  days: [0, 20, 22, 21, 24, 25, 26, 26, 24, 22, 20, 21],
  season: [null, "h", "h", "h", "e", "e", "e", "e", "e", "h", "h", "h"],
  sales: [
    { key: "salon", kind: "freq", name: "Salon de thé", hue: "copper", icon: "tasse-the", channel: "Salon de thé", card: true, freq: { h: 12, e: 18 }, basket: 7.8, cost: 2.0, minutes: 3,
      basketLines: [["1 boisson chaude", "moyenne de la carte des boissons", "0,42 €"], ["1 pâtisserie", "moyenne de la vitrine", "1,58 €"]], note: "Hypothèse prudente, d'après un sondage exemple" },
    { key: "market", kind: "volumes", name: "Marché du samedi", hue: "green", icon: "store", channel: "Marché", card: false, perMonth: [0, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4], unit: "marché",
      pieces: [["Tartelette citron", 24, 4.8], ["Cookie chocolat noisette", 40, 2.1], ["Financier noisette", 46, 1.5], ["Flan vanille", 20, 4.3]], cost: 78.6, fee: 54.5, hours: 4.5 },
    { key: "orders", kind: "amount", name: "Commandes de fêtes", hue: "blue", icon: "gift", channel: "Commande", card: true, year: 3600, share: [0, 0.04, 0.06, 0.14, 0.14, 0.08, 0.04, 0.02, 0.04, 0.06, 0.08, 0.30], ratio: 0.3, hoursPer100: 1 },
    { key: "brunch", kind: "meet", name: "Brunch du dimanche", hue: "lavender", icon: "egg-fried", channel: "Salon de thé", card: true, price: 25, cost: 7.9, people: { h: 14, e: 26 }, dates: [0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1], hours: 6 },
    { key: "workshop", kind: "meet", name: "Ateliers pâtisserie", hue: "rose", icon: "fouet", channel: "Événement", card: true, price: 30, cost: 6, people: { h: 6, e: 6 }, dates: [0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0], hours: 3 },
    { key: "events", kind: "amount", name: "Événements privés", hue: "lavender", icon: "party-popper", channel: "Événement", card: true, year: 4000, share: [0, 0, 0, 0, 0.15, 0.25, 0.2, 0.15, 0.25, 0, 0, 0], ratio: 0.32, hoursPer100: 1.2,
      what: "mariages, anniversaires, entreprises", note: "Comme l'an passé, à confirmer" },
  ],
  selectedAmount: "events",
  fixed: [["key-round", "Loyer", 400, "Bail exemple"], ["zap", "Électricité et eau", 180, "Estimation"], ["shield-check", "Assurances", 170, "Devis"], ["receipt", "Comptable, caisse, banque", 190, ""], ["ellipsis", "5 autres", 140, ""]],
  fixedChange: { label: "Loyer", from: 400, to: 650, year: 3, text: "la troisième année du bail" },
  yearly: [["CFE", 600, 11], ["Contrôle des extincteurs", 60, 2]],
  cardRate: 0.0175, cardText: "salon, commandes, rendez-vous", cardNote: "Contrat exemple",
  start: [["Dépôt de garantie", 800, "cash", "Rendu en fin de bail"], ["Stock de départ", 600, "cash", ""], ["Frais de création", 250, "charge", ""]],
  invest: [
    ["Aménagement", "house", "Peinture et électricité", 1500, 4000, 1800, "Devis", 10],
    ["Aménagement", "house", "Comptoir et rangements", 800, 2500, 1400, "Devis", 10],
    ["Matériel", "coffee", "Machine à café, d'occasion", 1500, 4500, 2400, "Devis", 5],
    ["Matériel", "refrigerator", "Vitrine réfrigérée, d'occasion", 1000, 3000, 1800, "Devis", 5],
    ["Matériel", "blender", "Lave-vaisselle", 900, 2200, 1900, "Devis", 5],
    ["Matériel", "store", "Vitrine sèche", 150, 600, 400, "À estimer", 5],
    ["Vaisselle", "utensils", "Vaisselle et service", 700, 1800, 1600, "Devis", 3],
    ["Informatique", "printer", "Caisse et imprimante", 300, 1000, 700, "Devis", 3],
    ["Informatique", "cpu", "Ordinateur portable", 400, 1200, 500, "Déjà là en partie", 3],
  ],
  investSelected: 2, investNote: "Moulin intégré, devis exemple du 12 nov.",
  own: 8000, loan: { amount: 10000, rate: 0.04, months: 60 },
  contrib: 0.13, pay: 1500, hours: 115,
  growth: [["+ 8 %", 1.08], ["+ 12 %", 1.12]],
  prudent: { name: "Prudent", f: 0.8, amounts: { events: 3000 } },
  empty: { recipes: "16 sur 17", channels: "4 canaux, 14 prix" },
};

// ---------- the computation ----------
const sumOf = (a) => a.reduce((x, y) => x + y, 0);
const piecesValue = (s) => sumOf(s.pieces.map((p) => p[1] * p[2]));
function saleMonth(EX, s, i, f, amounts) {
  const se = EX.season[i];
  if (s.kind === "freq") { const c = se ? EX.days[i] * s.freq[se] * f : 0; return { ca: c * s.basket, mat: c * s.cost, fee: 0, hours: c * s.minutes / 60, clients: c }; }
  if (s.kind === "volumes") { const n = s.perMonth[i] * f; return { ca: n * piecesValue(s), mat: n * s.cost, fee: n * s.fee, hours: n * s.hours }; }
  if (s.kind === "amount") { const ca = (amounts[s.key] ?? s.year) * f * s.share[i]; return { ca, mat: ca * s.ratio, fee: 0, hours: ca / 100 * s.hoursPer100 }; }
  const d = se ? s.dates[i] : 0, p = d * s.people[se || "h"] * f;
  return { ca: p * s.price, mat: p * s.cost, fee: 0, hours: d * s.hours };
}
function year(EX, { f = 1, amounts = {}, startBalance = 0, loanLeft, first = true, rentRise = 0 } = {}) {
  const L = EX.loan, m = L ? L.rate / 12 : 0;
  const payment = L ? (L.amount * m) / (1 - Math.pow(1 + m, -L.months)) : 0;
  let left = loanLeft ?? (L ? L.amount : 0);
  const fixedM = sumOf(EX.fixed.map((r) => r[2]));
  const yearlyM = sumOf(EX.yearly.map((y) => y[1])) / 12;
  const startCharge = sumOf(EX.start.filter((s) => s[2] === "charge").map((s) => s[1]));
  const startCash = sumOf(EX.start.map((s) => s[1]));
  const investKept = sumOf(EX.invest.map((r) => r[5]));
  const amort = sumOf(EX.invest.filter((r) => r[7]).map((r) => r[5] / r[7])) / 12;
  const rows = MONTHS.map((_, i) => {
    const per = Object.fromEntries(EX.sales.map((s) => [s.key, saleMonth(EX, s, i, f, amounts)]));
    const ca = sumOf(Object.values(per).map((p) => p.ca));
    const card = EX.cardRate * sumOf(EX.sales.filter((s) => s.card).map((s) => per[s.key].ca));
    const mat = sumOf(Object.values(per).map((p) => p.mat)), fees = sumOf(Object.values(per).map((p) => p.fee)) + card;
    const variable = mat + fees;
    let interest = 0, capital = 0;
    if (L && left > 0.01 && (!first || i >= 1)) { interest = left * m; capital = payment - interest; left -= capital; }
    const fixed = fixedM + (i >= 1 ? rentRise : 0);
    const start = first && i === 0 ? startCharge : 0;
    const result = ca - variable - fixed - yearlyM - start - amort - interest;
    const contrib = ca * EX.contrib, net = result - contrib;
    const hours = sumOf(Object.values(per).map((p) => p.hours));
    const yearlyPaid = sumOf(EX.yearly.filter((y) => y[2] === i).map((y) => y[1]));
    const draw = first && i === 0 ? 0 : EX.pay;
    const startFlows = first && i === 0 ? EX.own + (L ? L.amount : 0) - investKept - startCash : 0;
    const cashOut = variable + fixed + yearlyPaid + contrib + interest + capital + draw;
    return { i, per, ca, card, mat, fees, variable, fixed, yearly: yearlyM, start, amort, interest, capital, result, contrib, net, hours, yearlyPaid, draw, startFlows, cashIn: ca, cashOut, clients: sumOf(Object.values(per).map((p) => p.clients || 0)) };
  });
  let bal = startBalance;
  for (const r of rows) { r.open = bal; bal += r.startFlows + r.cashIn - r.cashOut; r.close = bal; }
  const sum = (k) => sumOf(rows.map((r) => r[k]));
  const sale = (key) => sumOf(rows.map((r) => r.per[key].ca));
  const saleCost = (key) => sumOf(rows.map((r) => r.per[key].mat + r.per[key].fee)) + (EX.sales.find((s) => s.key === key).card ? EX.cardRate * sale(key) : 0);
  return { rows, sum, sale, saleCost, loanLeft: left, close: bal, payment, investKept, startCash, startCharge };
}

// ---------- formatting ----------
const n0 = (v) => String(Math.round(Math.abs(v))).replace(/\B(?=(\d{3})+(?!\d))/g, " ");
const eur = (v) => (Math.round(v) < 0 ? "− " : "") + n0(v) + " €";
const neg = (v) => "− " + n0(v) + " €";
const eur2 = (v) => (v < 0 ? "− " : "") + Math.abs(v).toFixed(2).replace(".", ",").replace(/\B(?=(\d{3})+(?!\d))/g, " ") + " €";
const pct = (v, d = 1) => (v * 100).toFixed(d).replace(".", ",").replace(",0 ", " ") + " %";
const pct0 = (v) => String(Math.round(v * 10000) / 100).replace(".", ",") + " %";
const num = (v) => (Math.round(v) < 0 ? "− " : "") + n0(v);
const tnum = (t, props = {}) => T("span", { className: "pa-num", ...props }, t);
const mon = (i) => MONTHS[i].replace(".", "");

export function forecast(EX) {
  const Y1 = year(EX);
  const Y2 = year(EX, { f: EX.growth[0][1], startBalance: Y1.close, loanLeft: Y1.loanLeft, first: false });
  const rise = EX.fixedChange && EX.fixedChange.year === 3 ? EX.fixedChange.to - EX.fixedChange.from : 0;
  const Y3 = year(EX, { f: EX.growth[1][1], startBalance: Y2.close, loanLeft: Y2.loanLeft, first: false, rentRise: rise });
  const PR = year(EX, { f: EX.prudent.f, amounts: EX.prudent.amounts || {} });
  const Y = EX.year;
  const CA1 = Y1.sum("ca"), VAR1 = Y1.sum("variable"), MAT1 = Y1.sum("mat"), FEES1 = Y1.sum("fees");
  const MARGIN1 = CA1 - VAR1;
  const FIX1 = Y1.sum("fixed"), YEARLY1 = Y1.sum("yearly"), AMORT1 = Y1.sum("amort"), INT1 = Y1.sum("interest");
  const RESULT1 = Y1.sum("result"), CONTRIB1 = Y1.sum("contrib"), NET1 = Y1.sum("net"), NETM = NET1 / 12;
  const CHARGES1 = FIX1 + YEARLY1 + Y1.startCharge + AMORT1 + INT1;
  const RATE = MARGIN1 / CA1 - EX.contrib;
  const BE0 = CHARGES1 / RATE, BEPAY = (CHARGES1 + 12 * EX.pay) / RATE;
  const low = (y) => y.rows.reduce((a, r) => (r.close < a.close ? r : a));
  const LOW = low(Y1), PR_LOW = low(PR);
  const BUSY = Y1.rows.reduce((a, r) => (r.hours > a.hours ? r : a));
  const OPEN = sumOf(EX.days), OPENM = EX.days.filter((d) => d).length;
  const closed = EX.days.map((d, i) => (d ? null : MONTH[i])).filter(Boolean);
  const closedText = closed.length ? `${closed.join(", ")} fermé` : "ouvert toute l'année";

  // ---------- the frame ----------
  const ITEMS = [{ id: "synth", label: "Synthèse" }, { id: "ventes", label: "Ventes", count: EX.sales.length }, { id: "annee", label: "L'année" }, { id: "charges", label: "Charges" }, { id: "invest", label: "Investissements", count: EX.invest.length }, { id: "treso", label: "Trésorerie" }, { id: "ans", label: "Sur 3 ans" }, { id: "scen", label: "Scénarios", count: 1 }];
  const navNext = (empty) => { const nav = NAV(true).map((g) => ({ ...g })); nav.splice(nav.length - 1, 0, { id: "prev", label: "Prévisionnel", icon: "coins", items: empty ? [] : ITEMS }); return nav; };
  const side = (item, empty) => X("Sidebar", { venue: EX.venue, current: "prev", ...(item ? { currentItem: item } : {}), nav: navNext(empty), status: "Assistant exemple connecté", statusDetail: "par le serveur MCP local" });
  const bar = (title, subtitle, ...actions) => X("Toolbar", { title, subtitle }, ...actions);
  const tools = () => [X("PopUpButton", { label: "Scénario", value: "Base" }), X("ToolbarSeparator"), B("Exporter", { icon: "download" })];

  const KIND = { freq: "Fréquentation × panier", volumes: "Volumes par produit", meet: "Rendez-vous", amount: "Montant sur l'année" };
  const when = (arr) => { const on = arr.map((v, i) => (v ? i : -1)).filter((i) => i >= 0); return on.length >= 11 ? "chaque mois ouvert" : on.length === 0 ? "aucun mois" : `de ${MONTH[on[0]]} à ${MONTH[on[on.length - 1]]}`; };
  const subtitle = (s) => {
    if (s.kind === "freq") return `${s.freq.h} clients par jour l'hiver, ${s.freq.e} l'été, panier de ${eur2(s.basket)}`;
    if (s.kind === "volumes") return `${Math.max(...s.perMonth)} par mois, ${sumOf(s.pieces.map((p) => p[1]))} pièces par ${s.unit}`;
    if (s.kind === "amount") { const top = s.share.indexOf(Math.max(...s.share)); return `${eur(s.year)} sur l'année, surtout en ${MONTH[top]}`; }
    const ppl = s.people.h === s.people.e ? `${s.people.h} personnes` : `${s.people.h} l'hiver, ${s.people.e} l'été`;
    const w = when(s.dates);
    return `${w === "chaque mois ouvert" ? "Chaque mois" : `${Math.max(...s.dates)} par mois ${w}`}, ${ppl}, à ${eur(s.price)}`;
  };
  const note = (text) => isec("Note", "", tf(text, { width: "100%" }), X("Text", { tone: "muted", size: "small" }, "Reprise dans l'export, avec l'hypothèse."));

  // ---------- 1. the first forecast ----------
  const ready = (title, sub, value, warn, action) => X("ListRow", { icon: warn ? "triangle-alert" : "circle-check", title, subtitle: sub, ...(warn ? { subtitleTone: "warn" } : {}) },
    action ? B(action, { size: "small" }) : X("Rate", { tone: "good" }, value));
  const scrEmpty = () => screen({ side: side(null, true),
    toolbar: bar("Prévisionnel", "Aucun prévisionnel"),
    content: X("EmptyState", { marks: EX.sales.slice(0, 4).map((s) => ({ hue: s.hue, icon: s.icon })), title: "Pas encore de prévisionnel", text: "Il part des coûts de tes recettes, de tes canaux et de tes charges. Tu ajoutes ce que tu penses vendre, tes investissements et ce que tu veux te verser." },
      X("Actions", {}, B(`Commencer le prévisionnel ${Y}`, { variant: "primary", icon: "plus" })),
      X("List", {},
        ready("Recettes au coût complet", EX.empty.recipes, "", true, "Voir la recette incomplète"),
        ready("Canaux et prix de vente", EX.empty.channels, "prêt"),
        ready("Charges fixes", `${eur(sumOf(EX.fixed.map((r) => r[2])))} par mois`, "prêt"),
        ready("Sans TVA", "franchise en base, dans Établissement", "prêt"),
        ready("Tes cotisations et ta rémunération", "un taux et un montant net à donner", "", true, "Les donner"))) });

  // ---------- 2. the summary of the first year ----------
  const statement = () => X("Lines", {},
    X("Line", { label: "Chiffre d'affaires", detail: `${EX.sales.length} ventes sur ${OPENM} mois ouverts`, value: eur(CA1) }),
    X("Line", { swatch: "seg-1", label: "Matière, emballages et énergie", detail: "au coût des recettes, invendus compris", value: neg(MAT1) }),
    X("Line", { swatch: "seg-3", label: "Frais des canaux", detail: `emplacements, forfaits, carte ${pct0(EX.cardRate)}`, value: neg(FEES1) }),
    X("Line", { label: "Marge sur coûts variables", detail: pct(MARGIN1 / CA1) + " du chiffre d'affaires", value: eur(MARGIN1), total: true }),
    X("Line", { swatch: "seg-4", label: "Charges fixes et annuelles", detail: "celles de l'établissement, " + EX.yearly.map((y) => y[0]).join(", "), value: neg(FIX1 + YEARLY1) }),
    X("Line", { swatch: "seg-4", label: "Démarrage, amortissements, intérêts", detail: `${eur(Y1.investKept)} d'investissements${EX.loan ? ", l'emprunt" : ""}`, value: neg(Y1.startCharge + AMORT1 + INT1) }),
    X("Line", { label: "Résultat avant cotisations", value: eur(RESULT1), total: true }),
    X("Line", { swatch: "seg-2", label: "Cotisations", detail: `${pct0(EX.contrib)} du chiffre d'affaires, le taux que tu as donné`, value: neg(CONTRIB1) }),
    X("Line", { label: "Ce qui te reste", detail: `${eur(NETM)} par mois en moyenne`, value: eur(NET1), total: true, ...(NETM < EX.pay ? { valueTone: "warn" } : {}) }));
  const ruler = ({ value, fill, marks, max, tone }) => {
    const at = (v) => Math.min(100, (v / max) * 100) + "%";
    return T("div", { style: { position: "relative", padding: "30px 0 26px" } },
      T("div", { style: { position: "relative", height: 14, borderRadius: 7, background: "var(--track)", overflow: "hidden" } },
        T("i", { style: { position: "absolute", left: 0, top: 0, bottom: 0, width: at(fill), background: `var(--${tone})`, borderRadius: 7 } })),
      T("div", { className: "pa-num", style: { position: "absolute", top: 4, left: at(fill), transform: "translateX(-100%)", fontSize: 12, fontWeight: 700, color: `var(--${tone})`, whiteSpace: "nowrap" } }, value),
      ...marks.map(([v, text], k) => [
        T("i", { style: { position: "absolute", top: 26, left: at(v), width: 2, height: 22, marginLeft: -1, background: "var(--fg)", borderRadius: 1 } }),
        T("span", { className: "pa-num", style: { position: "absolute", top: 52, left: at(v), transform: k === 0 ? "translateX(-50%)" : "translateX(-70%)", fontSize: 12, color: "var(--muted)", whiteSpace: "nowrap" } }, text)]));
  };
  const max = Math.ceil(Math.max(CA1, BEPAY) * 1.15 / 10000) * 10000;
  const breakEven = () => sec("Seuil de rentabilité", "chiffre d'affaires sur l'année", X("Panel", {},
    ruler({ value: `${eur(CA1)} prévus`, fill: CA1, max, tone: CA1 >= BEPAY ? "good" : "warn", marks: [[BE0, `${eur(BE0)} sans te verser`], [BEPAY, `${eur(BEPAY)} pour ${eur(EX.pay)} net par mois`]] }),
    T("div", { style: { marginTop: 8 } }, X("Text", { tone: "muted", size: "small" }, CA1 >= BEPAY ? `Au-dessus du seuil de ${eur(CA1 - BEPAY)} sur l'année.` : `Il manque ${eur(BEPAY - CA1)} de ventes sur l'année pour te verser ${eur(EX.pay)} par mois.`))));
  const salesTable = () => X("Table", {
    columns: ["Vente", { label: "Chiffre d'affaires", align: "end" }, { label: "Coûts variables", align: "end" }, { label: "Marge", align: "end" }],
    rows: EX.sales.map((s) => { const ca = Y1.sale(s.key), v = Y1.saleCost(s.key); return { cells: [{ name: { hue: s.hue, icon: s.icon, title: s.name, subtitle: KIND[s.kind] } }, { text: eur(ca) }, { text: eur(v) }, { figure: ca ? pct((ca - v) / ca, 0) : "–", tone: "good" }] }; }) });
  const hoursSec = () => EX.hours ? isec("Le temps de travail", "le mois le plus chargé",
    X("Figure", { value: `${Math.round(BUSY.hours)} h`, unit: `en ${MONTH[BUSY.i]}, sur ${EX.hours} h`, size: "medium" }),
    T("div", { style: { margin: "12px 0 8px" } }, X("MarginBar", { value: Math.min(BUSY.hours, EX.hours), max: EX.hours, tone: "signal", label: `${Math.round(BUSY.hours)} h de travail sur ${EX.hours} h` })),
    X("Text", { tone: "muted", size: "small" }, "Le travail des étapes de tes recettes et de tes rendez-vous, sans le service en salle.")) : null;
  const restsOn = () => isec("Sur quoi il repose", EX.asOf, X("Lines", {},
    X("Line", { label: "Coûts", detail: EX.costsDetail || "au coût complet des recettes", value: EX.costsValue || "à jour", ...(EX.costsValue ? { valueTone: "warn" } : {}) }),
    X("Line", { label: "Statut", detail: "sans TVA, Établissement", value: "franchise" }),
    X("Line", { label: "Cotisations", detail: "sur le chiffre d'affaires", value: pct0(EX.contrib) }),
    X("Line", { label: "Rémunération visée", detail: "net par mois", value: eur(EX.pay) }),
    X("Line", { label: "Jours d'ouverture", detail: closedText, value: `${OPEN} jours` })));
  const scrSummary = () => screen({ side: side("synth"),
    toolbar: bar(`Synthèse ${Y}`, "La première année, scénario de base", ...tools()),
    content: [sec("La première année", "en euros, sans TVA", X("Panel", {}, statement())), breakEven(), sec("Par vente", "", salesTable())],
    inspector: [
      isec("Ce qui te reste", "par mois en moyenne",
        X("Figure", { value: eur(NETM) }),
        T("div", { style: { display: "flex", alignItems: "center", gap: 8, marginTop: 10 } }, X("Rate", { tone: NETM >= EX.pay ? "good" : "warn" }, NETM >= EX.pay ? `${eur(NETM - EX.pay)} au-dessus` : `${eur(EX.pay - NETM)} sous l'objectif`), X("Text", { tone: "muted", size: "small" }, `objectif ${eur(EX.pay)} net`)),
        T("p", { className: "pa-isec-text" }, `${EX.hours ? `Soit ${eur2(NETM / EX.hours)} de l'heure sur ${EX.hours} h. ` : ""}Les amortissements sont comptés, ils ne sortent pas du compte.`)),
      hoursSec(), restsOn(),
    ] });

  // ---------- 3. the sales ----------
  const salesList = (selKey) => X("List", {},
    ...EX.sales.map((s) => X("ListRow", { hue: s.hue, icon: s.icon, title: s.name, subtitle: subtitle(s), ...(s.key === selKey ? { selected: true } : {}) },
      X("Tag", { tone: "outline" }, KIND[s.kind]), tnum(eur(Y1.sale(s.key)), { style: { minWidth: 76, textAlign: "right", fontWeight: 600 } }))),
    X("ListAddRow", { icon: "plus" }, "Ajouter une vente"));
  const salesBar = () => bar("Ventes", `${eur(CA1)} prévus sur ${Y}`, ...tools());
  const FREQ = EX.sales.find((s) => s.kind === "freq");
  const scrSales = (over) => screen({ side: side("ventes"), over, toolbar: salesBar(),
    content: [sec("Ce que tu penses vendre", "chacune à sa façon", salesList(FREQ.key))],
    inspector: [
      X("InspectorHeader", { hue: FREQ.hue, icon: FREQ.icon, title: FREQ.name, subtitle: "Fréquentation × panier moyen" }),
      isec("Clients par jour ouvert", "", X("FieldGrid", { columns: "1fr 1fr" }, field("Hiver", tf(String(FREQ.freq.h), { align: "end", numeric: true, focused: true })), field("Été", tf(String(FREQ.freq.e), { align: "end", numeric: true }))),
        T("p", { className: "pa-isec-text" }, `${n0(Y1.sum("clients"))} clients sur les ${OPEN} jours ouverts de l'année.`)),
      isec("Le panier type", `${eur2(FREQ.basket)} en moyenne`, X("Lines", {},
        ...FREQ.basketLines.map(([a, b, c]) => X("Line", { label: a, detail: b, value: c })),
        X("Line", { label: "Coût du panier", detail: `${pct(FREQ.cost / FREQ.basket)} du panier, ${FREQ.minutes} min de travail`, value: eur2(FREQ.cost), total: true }))),
      note(FREQ.note),
    ] });
  const AM = EX.sales.find((s) => s.key === EX.selectedAmount);
  const shareBars = (shares) => T("div", { style: { display: "grid", gridTemplateColumns: "repeat(12, 1fr)", gap: 4, alignItems: "end", height: 96 } },
    ...shares.map((v, i) => T("div", { style: { display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "flex-end", height: "100%", gap: 4 } },
      T("i", { style: { width: 12, height: Math.max(2, (v / Math.max(...shares)) * 70), background: v ? "var(--seg-1)" : "var(--track)", borderRadius: 3 } }),
      T("span", { style: { fontSize: 10, color: "var(--muted)" } }, MONTHS[i].slice(0, 1).toUpperCase()))));
  const topMonths = AM.share.map((v, i) => [v, i]).filter(([v]) => v).sort((a, b) => b[0] - a[0]).slice(0, 5).sort((a, b) => a[1] - b[1]);
  const scrSalesAmount = () => screen({ side: side("ventes"), toolbar: salesBar(),
    content: [sec("Ce que tu penses vendre", "chacune à sa façon", salesList(AM.key))],
    inspector: [
      X("InspectorHeader", { hue: AM.hue, icon: AM.icon, title: AM.name, subtitle: `Montant sur l'année, canal ${AM.channel}` }),
      isec("Sur l'année", "", X("FieldGrid", { columns: "1fr" }, field("Montant", tf(eur(AM.year), { align: "end", numeric: true, focused: true }))),
        T("p", { className: "pa-isec-text" }, `Pour ce qui se vend sans produit fixé à l'avance : ${AM.what}.`)),
      isec("Réparti par mois", "", shareBars(AM.share), T("div", { style: { marginTop: 10 } }, X("Lines", {},
        ...topMonths.map(([v, i]) => X("Line", { tight: true, label: MONTH[i], detail: pct(v, 0), value: eur(AM.year * v) }))))),
      isec("Son coût", "", X("Lines", {}, X("Line", { label: "Coûts variables", detail: `d'après les produits du canal ${AM.channel}`, value: pct(AM.ratio, 0) }))),
      note(AM.note),
    ] });
  const KINDS = [["user", "Fréquentation × panier", "des clients par jour, un panier type"], ["store", "Volumes par produit", "des pièces par marché ou par mois"], ["calendar", "Rendez-vous", "des dates, des participants, un prix"], ["euro", "Montant sur l'année", "réparti par mois"]];
  const kind = (k, on) => T("div", { className: "pa-row", style: { minHeight: 0, padding: "10px 12px", gap: 10, borderRadius: 8, border: "1px solid " + (on ? "var(--accent)" : "var(--line)"), ...(on ? { background: "var(--selected)" } : {}) } },
    X("Icon", { name: k[0], size: 16 }), T("div", { className: "pa-row-text" }, T("b", {}, k[1]), T("small", {}, k[2])));
  const NS = EX.newSale || { name: "Goûter des enfants", channel: "Salon de thé", icon: "tasse-the", formula: "Goûter exemple", formulaCost: "2,10 € par personne", price: "8,00 €", dates: "2", people: "10" };
  const newSale = X("Sheet", { x: 456, width: 620, title: "Ajouter une vente", text: "Elle se prévoit comme elle se vend." },
    X("SheetPart", {}, X("FieldGrid", { columns: "1.4fr 1fr" }, field("Nom", tf(NS.name, { focused: true })), field("Canal", X("PopUpButton", { icon: NS.icon, value: NS.channel })))),
    X("SheetPart", { divided: true, label: "Comment elle se prévoit" },
      T("div", { style: { display: "grid", gridTemplateColumns: "1fr 1fr", gap: 8 } }, KINDS.map((k, i) => kind(k, i === 2))),
      T("div", { style: { marginTop: 16 } }, X("FieldGrid", { columns: "1.3fr 0.9fr 0.8fr 0.8fr" },
        field("Formule", X("PopUpButton", { icon: "cupcake", value: NS.formula }), NS.formulaCost),
        field("Prix par personne", tf(NS.price, { align: "end", numeric: true })),
        field("Dates par mois", tf(NS.dates, { align: "end", numeric: true })),
        field("Participants", tf(NS.people, { align: "end", numeric: true }))))),
    X("Actions", {}, B("Annuler"), B("Ajouter", { variant: "primary" })));

  // ---------- 4. the year ----------
  const ytd = (kids) => T("td", { className: "is-end", style: { padding: "8px 5px" } }, kids);
  const yRow = (lab, sub, cells, opts = {}) => T("tr", {},
    T("td", { style: { padding: "8px 14px" } }, T("span", { className: "pa-row-text" }, T("b", { style: opts.total ? {} : { fontWeight: 500 } }, lab), sub ? T("small", {}, sub) : null)),
    ...cells.map((c, i) => ytd(opts.input ? T("div", {}, tf(String(c), { align: "end", numeric: true, width: "100%", ...(i === opts.focus ? { focused: true } : {}) })) : T(opts.total ? "b" : "span", { className: "pa-num " + (typeof c === "number" && Math.round(c) < 0 && opts.redBelow ? "pa-bad" : ""), style: { fontSize: 12, ...(opts.muted ? { color: "var(--muted)" } : {}) } }, typeof c === "number" ? (Math.round(c) === 0 ? "–" : num(c)) : c))));
  const yTable = (head, rows) => T("div", { className: "pa-list" }, T("table", { className: "pa-table", style: { tableLayout: "fixed" } },
    T("thead", {}, T("tr", {}, T("th", { style: { width: 172 } }, head), ...MONTHS.map((m) => T("th", { className: "is-end", style: { padding: "0 5px" } }, m)))),
    T("tbody", {}, ...rows)));
  const col = (k) => Y1.rows.map((r) => r[k]);
  const scrYear = () => screen({ side: side("annee"),
    toolbar: bar(`L'année ${Y}`, `${eur(CA1)} de chiffre d'affaires, ${eur(NET1)} pour toi`, ...tools()),
    content: [sec("Mois par mois", "en euros, selon les jours ouverts et la saison", yTable("Calendrier et ventes", [
      yRow("Jours ouverts", closedText, EX.days, { input: true, focus: 7 }),
      yRow("Saison", "", EX.season.map((s) => (s ? SNAME[s] : "fermé")), { muted: true }),
      ...EX.sales.map((s) => yRow(s.name, "", Y1.rows.map((r) => r.per[s.key].ca))),
      yRow("Chiffre d'affaires", "", col("ca"), { total: true }),
      yRow("Coûts variables", "", col("variable").map((v) => -v)),
      yRow("Charges", "et amortissements", Y1.rows.map((r) => -(r.fixed + r.yearly + r.start + r.amort + r.interest))),
      yRow("Cotisations", pct0(EX.contrib) + " du chiffre", col("contrib").map((v) => -v)),
      yRow("Ce qui te reste", "objectif " + eur(EX.pay), col("net"), { total: true, redBelow: true }),
    ]))] });

  // ---------- 5. the charges ----------
  const chargeTable = (rows) => X("Table", { columns: ["Charge", "Quand", { label: "Montant", align: "end" }, "Note"],
    rows: rows.map((r) => ({ ...(r.selected ? { selected: true } : {}), cells: [{ name: { hue: r.hue || "slate", icon: r.icon, title: r.title, ...(r.sub ? { subtitle: r.sub } : {}) } }, { text: r.when, tone: "muted" }, { text: r.value, ...(r.warn ? { tone: "warn" } : {}) }, { text: r.note || "", tone: "muted" }] })) });
  const FC = EX.fixedChange;
  const scrCharges = () => screen({ side: side("charges"),
    toolbar: bar("Charges", `${eur(FIX1 + YEARLY1)} par an, hors démarrage`, ...tools()),
    content: [
      sec("Chaque mois", "celles de l'établissement", chargeTable(EX.fixed.map((r, k) => ({ icon: r[0], title: r[1], when: "chaque mois", value: eur(r[2]), note: r[3], warn: r[4], selected: FC && r[1] === FC.label, sub: FC && r[1] === FC.label ? `${eur(FC.to)} dès févr. ${Y + FC.year - 1}` : r[5] })))),
      sec("Chaque année", "payées dans leur mois", chargeTable(EX.yearly.map(([t, v, m]) => ({ icon: "calendar", title: t, when: `en ${MONTH[m]}`, value: eur(v) })))),
      sec("En part des ventes", "", chargeTable([{ hue: "blue", icon: "receipt-euro", title: "Carte bancaire", sub: EX.cardText, when: "à chaque vente", value: pct0(EX.cardRate), note: EX.cardNote }])),
      sec("Au démarrage", `en ${MONTH[0]} ${Y}`, chargeTable(EX.start.map(([t, v, k, n]) => ({ hue: "amber", icon: k === "cash" ? "package" : "file-text", title: t, when: k === "cash" ? "trésorerie seulement" : "charge de l'année 1", value: v ? eur(v) : "à estimer", warn: !v, note: n })))),
    ],
    inspector: [
      ...(FC ? [X("InspectorHeader", { hue: "slate", icon: "key-round", title: FC.label, subtitle: "Charge fixe de l'établissement" }),
        isec("Le montant", "par mois", X("Lines", {},
          X("Line", { label: `Depuis janv. ${Y}`, value: eur(FC.from) }),
          X("Line", { label: `Dès févr. ${Y + FC.year - 1}`, detail: FC.text, before: eur(FC.from), value: eur(FC.to) })))] : []),
      isec("Toi", "", X("Lines", {},
        X("Line", { label: "Cotisations", detail: "sur le chiffre d'affaires", value: pct0(EX.contrib) }),
        X("Line", { label: "Rémunération visée", detail: "net par mois", value: eur(EX.pay) }),
        X("Line", { label: "Prélèvements", detail: `dès février ${Y}`, value: eur(EX.pay) })),
        T("p", { className: "pa-isec-text" }, "Comptoir ne décide aucun taux : celui-ci vient de toi ou de ton comptable.")),
    ] });

  // ---------- 6. the investments ----------
  const HUE = { Matériel: "copper", Aménagement: "slate", Vaisselle: "rose", Informatique: "blue" };
  const INV_LOW = sumOf(EX.invest.map((r) => r[3])), INV_HIGH = sumOf(EX.invest.map((r) => r[4])), INV_KEPT = Y1.investKept;
  const toEst = EX.invest.filter((r) => r[6] === "À estimer").length;
  const NEEDS = INV_KEPT + Y1.startCash;
  const SI = EX.invest[EX.investSelected];
  const scrInvest = () => screen({ side: side("invest"),
    toolbar: bar("Investissements", `${eur(INV_KEPT)} retenus, entre ${eur(INV_LOW)} et ${eur(INV_HIGH)}`, ...tools()),
    content: [
      sec("Ce que tu achètes", `${EX.invest.length} postes${toEst ? `, ${toEst} à estimer` : ""}`, X("Table", {
        columns: ["Poste", { label: "Fourchette", align: "end" }, { label: "Retenu", align: "end" }, { label: "Amorti", align: "end" }],
        rows: EX.invest.map((r, i) => ({ ...(i === EX.investSelected ? { selected: true } : {}), cells: [{ name: { hue: HUE[r[0]] || "slate", icon: r[1], title: r[2], subtitle: `${r[0]}, ${r[6].toLowerCase()}` } }, { text: `${n0(r[3])} à ${eur(r[4])}`, tone: "muted" }, r[6] === "À estimer" ? { text: r[5] ? eur(r[5]) : "–", tone: "warn" } : { text: r[5] ? eur(r[5]) : "–" }, { text: r[7] ? `${r[7]} ans` : "–", tone: "muted" }] })),
        add: "Ajouter un investissement" })),
      sec("Comment tu le finances", "", X("Panel", {}, X("Lines", {},
        X("Line", { label: "Investissements", detail: "ceux retenus", value: eur(INV_KEPT) }),
        X("Line", { label: "Démarrage", detail: EX.start.map((s) => s[0].toLowerCase()).join(", "), value: eur(Y1.startCash) }),
        X("Line", { label: "Besoins", value: eur(NEEDS), total: true }),
        X("Line", { swatch: "seg-1", label: "Apport", detail: EX.ownDetail || "le tien", value: eur(EX.own) }),
        ...(EX.loan ? [X("Line", { swatch: "seg-3", label: "Emprunt", detail: `${pct0(EX.loan.rate)} sur ${EX.loan.months / 12} ans, ${eur2(Y1.payment)} par mois`, value: eur(EX.loan.amount) })] : [X("Line", { swatch: "seg-3", label: "Emprunt", detail: "aucun", value: "0 €" })]),
        X("Line", { label: "Reste sur le compte au départ", value: eur(EX.own + (EX.loan ? EX.loan.amount : 0) - NEEDS), total: true })))),
    ],
    inspector: [
      X("InspectorHeader", { hue: HUE[SI[0]] || "slate", icon: SI[1], title: SI[2], subtitle: SI[0] }),
      isec("Le montant", "", X("FieldGrid", { columns: "1fr 1fr" }, field("Basse", tf(eur(SI[3]), { align: "end", numeric: true })), field("Haute", tf(eur(SI[4]), { align: "end", numeric: true }))),
        T("div", { style: { marginTop: 12 } }, X("FieldGrid", { columns: "1fr 1fr" }, field("Retenu", tf(eur(SI[5]), { align: "end", numeric: true, focused: true })), field("Statut", X("PopUpButton", { value: SI[6] }))))),
      isec("Amortissement", "", X("FieldGrid", { columns: "1fr 1fr" }, field("Sur", tf(`${SI[7]} ans`, { align: "end", numeric: true })), field("Par an", tf(eur(SI[5] / SI[7]), { align: "end", numeric: true }))),
        T("p", { className: "pa-isec-text" }, "Compté dans le résultat, pas dans la trésorerie. Laisse vide pour ne pas l'amortir.")),
      note(EX.investNote),
    ] });

  // ---------- 7. the cash plan ----------
  const scrCash = () => screen({ side: side("treso"),
    toolbar: bar(`Trésorerie ${Y}`, "Ce qui reste sur le compte à chaque fin de mois", ...tools()),
    content: [
      X("Callout", { ...(LOW.close < 0 ? {} : { tone: "info" }), title: LOW.close < 0 ? `Sous zéro fin ${MONTH[LOW.i]}` : `Au plus bas fin ${MONTH[LOW.i]} : ${eur(LOW.close)}` },
        T("p", {}, LOW.close < 0 ? `Au plus bas, ${eur(LOW.close)}. Les mois d'hiver ne couvrent pas tes ${eur(EX.pay)} de prélèvement.` : `Les mois d'hiver ne couvrent pas tes ${eur(EX.pay)} de prélèvement ; l'été les rattrape.`)),
      sec("Mois par mois", "en euros", yTable("Le compte", [
        yRow("Début du mois", "", col("open"), { redBelow: true }),
        yRow("Démarrage", EX.loan ? "apport, emprunt, achats" : "apport, achats", col("startFlows")),
        yRow("Ventes encaissées", "", col("cashIn")),
        yRow("Coûts variables", "", col("variable").map((v) => -v)),
        yRow("Charges payées", "", Y1.rows.map((r) => -(r.fixed + r.yearlyPaid))),
        yRow("Cotisations", "", col("contrib").map((v) => -v)),
        ...(EX.loan ? [yRow("Emprunt", "échéance", Y1.rows.map((r) => -(r.interest + r.capital)))] : []),
        yRow("Tes prélèvements", "", col("draw").map((v) => -v)),
        yRow("Fin du mois", "", col("close"), { total: true, redBelow: true }),
      ])),
    ],
    inspector: null });

  // ---------- 8. three years ----------
  const YEARS = [[String(Y), Y1], [String(Y + 1), Y2], [String(Y + 2), Y3]];
  const y3Row = (lab, f, opts = {}) => ({ cells: [{ text: lab }, ...YEARS.map(([, y]) => (opts.figure ? { figure: eur(f(y)), tone: f(y) >= EX.pay ? "good" : "warn" } : { text: eur(f(y)), ...(opts.red && f(y) < 0 ? { tone: "bad" } : {}) }))] });
  const threeTable = (all) => X("Table", { columns: ["", ...YEARS.map(([y]) => ({ label: y, align: "end" }))],
    rows: all ? [
      y3Row("Chiffre d'affaires", (y) => y.sum("ca")),
      y3Row("Coûts variables", (y) => -y.sum("variable")),
      y3Row("Charges fixes, annuelles, démarrage", (y) => -(y.sum("fixed") + y.sum("yearly") + y.sum("start"))),
      y3Row("Amortissements", (y) => -y.sum("amort")),
      y3Row("Intérêts", (y) => -y.sum("interest")),
      y3Row("Cotisations", (y) => -y.sum("contrib")),
      y3Row("Ce qui te reste", (y) => y.sum("net")),
      y3Row(`Par mois, objectif ${eur(EX.pay)}`, (y) => y.sum("net") / 12, { figure: true }),
      y3Row("Trésorerie en fin d'année", (y) => y.close, { red: true }),
    ] : [y3Row("Chiffre d'affaires", (y) => y.sum("ca")), y3Row("Ce qui te reste", (y) => y.sum("net")), y3Row("Trésorerie en fin d'année", (y) => y.close, { red: true })] });
  const threeBar = () => bar("Sur 3 ans", `${Y} à ${Y + 2}, la première mois par mois`, ...tools());
  const scr3Years = () => screen({ side: side("ans"), toolbar: threeBar(),
    content: [
      sec("Ce que tu fais évoluer", "", X("Panel", {}, X("FieldGrid", { columns: "1fr 1fr 1fr" },
        field(`${Y + 1}, clients et volumes`, tf(EX.growth[0][0], { align: "end", numeric: true, focused: true })),
        field(`${Y + 2}, clients et volumes`, tf(EX.growth[1][0], { align: "end", numeric: true })),
        field("Charges datées", tf(FC ? `${FC.label} à ${eur(FC.to)} dès févr. ${Y + FC.year - 1}` : "aucune"))))),
      sec("Année par année", "en euros", threeTable(true)),
    ],
    inspector: null });

  // ---------- 9. a scenario ----------
  const cmp = (lab, a, b, better = 1) => { const d = b - a; return { cells: [{ text: lab }, { text: eur(a) }, { text: eur(b) }, { text: Math.round(d) === 0 ? "aucun" : (d > 0 ? "+ " : "− ") + eur(Math.abs(d)), tone: Math.round(d) === 0 ? "muted" : d * better > 0 ? "good" : "bad" }] }; };
  const PRM = PR.sum("net") / 12;
  const changes = [
    ...(EX.prudent.f !== 1 ? [X("ListRow", { hue: EX.sales[0].hue, icon: "trending-up", title: "Toutes les ventes", subtitle: "clients, volumes, participants" }, X("Change", { before: "100 %", after: pct(EX.prudent.f, 0), tone: EX.prudent.f > 1 ? "good" : "bad" }), X("IconButton", { icon: "trash-2", label: "Retirer ce changement" }))] : []),
    ...Object.entries(EX.prudent.amounts || {}).map(([k, v]) => { const s = EX.sales.find((x) => x.key === k); return X("ListRow", { hue: s.hue, icon: s.icon, title: s.name, subtitle: "montant sur l'année" }, X("Change", { before: eur(s.year), after: eur(v), tone: v > s.year ? "good" : "bad" }), X("IconButton", { icon: "trash-2", label: "Retirer ce changement" })); }),
  ];
  const scrScenario = () => screen({ side: side("scen"),
    toolbar: bar("Scénarios", "1 scénario à côté de la base", X("Segmented", { items: ["Base", EX.prudent.name], selected: 1, label: "Scénario" }), X("ToolbarSeparator"), B("Nouveau scénario", { icon: "plus" })),
    content: [
      sec("Ce qui change", `${changes.length} changement${changes.length > 1 ? "s" : ""}`, X("List", {}, ...changes, X("ListAddRow", {}, "Ajouter un changement"))),
      sec("Comparé à la base", "la première année", X("Table", { columns: ["", { label: "Base", align: "end" }, { label: EX.prudent.name, align: "end" }, { label: "Écart", align: "end" }],
        rows: [cmp("Chiffre d'affaires", CA1, PR.sum("ca")), cmp("Coûts variables", VAR1, PR.sum("variable"), -1), cmp("Cotisations", CONTRIB1, PR.sum("contrib"), -1), cmp("Ce qui te reste, par mois", NETM, PRM), cmp("Trésorerie au plus bas", LOW.close, PR_LOW.close)] })),
    ],
    inspector: [
      isec("Ce qui te reste", `par mois, ${EX.prudent.name.toLowerCase()}`, X("Figure", { value: eur(PRM) }),
        T("div", { style: { display: "flex", alignItems: "center", gap: 8, marginTop: 10 } }, X("Rate", { tone: PRM >= EX.pay ? "good" : "bad" }, PRM >= EX.pay ? `${eur(PRM - EX.pay)} au-dessus` : `${eur(EX.pay - PRM)} sous l'objectif`))),
      isec("La trésorerie", EX.prudent.name.toLowerCase(), X("Lines", {}, X("Line", { label: `Au plus bas, fin ${MONTH[PR_LOW.i]}`, value: eur(PR_LOW.close), ...(PR_LOW.close < 0 ? { valueTone: "bad" } : {}) })),
        T("p", { className: "pa-isec-text" }, "Avec les mêmes prélèvements. Le scénario dit combien baisser, ou combien emprunter de plus.")),
    ] });

  // ---------- 10. the export ----------
  const box = (on) => T("span", { style: { width: 16, height: 16, flex: "none", borderRadius: 4, display: "flex", alignItems: "center", justifyContent: "center", ...(on ? { background: "var(--accent)", color: "var(--on-accent)" } : { border: "1px solid var(--line-strong)", background: "var(--surface)" }) } }, on ? X("Icon", { name: "check", size: 12, strokeWidth: 3 }) : null);
  const check = (on, text, sub) => T("div", { style: { display: "flex", alignItems: "flex-start", gap: 10, padding: "6px 0" } }, T("span", { style: { paddingTop: 1 } }, box(on)), T("div", { className: "pa-row-text" }, T("b", { style: { fontWeight: 500 } }, text), sub ? T("small", {}, sub) : null));
  const exportSheet = X("Sheet", { x: 466, width: 540, icon: "download", title: "Exporter le prévisionnel", text: "Un classeur Excel, une feuille par partie, pour ton comptable ou ta banque." },
    X("SheetPart", { label: "Les parties" }, T("div", { style: { display: "grid", gridTemplateColumns: "1fr 1fr", columnGap: 16 } },
      check(true, "Compte de résultat", "3 ans, la première mois par mois"), check(true, "Plan de trésorerie", `les 12 mois de ${Y}`),
      check(true, "Plan de financement", "investissements, apport, emprunt"), check(true, "Seuil de rentabilité"),
      check(true, "Hypothèses et leurs notes", "ventes, calendrier, charges"), check(false, "Coûts complets des recettes", "le détail de chaque recette"))),
    X("SheetPart", { divided: true, label: "Les scénarios" }, T("div", { style: { display: "grid", gridTemplateColumns: "1fr 1fr", columnGap: 16 } }, check(true, "Base"), check(true, EX.prudent.name))),
    X("Actions", {}, B("Annuler"), B("Exporter…", { variant: "primary" })));
  const scrExport = () => screen({ side: side("ans"), over: exportSheet, toolbar: threeBar(), content: [sec("Année par année", "en euros", threeTable(false))], inspector: null });

  return {
    figures: { Y1, Y2, Y3, PR, CA1, NET1, NETM, BE0, BEPAY, LOW, PR_LOW, BUSY, NEEDS },
    screens: [
      ["Prev2-vide", "Premier prévisionnel", scrEmpty, "Le statut et les cotisations s'ajoutent à ce qu'il faut avant de commencer. Sans TVA (franchise), rien ne dit « hors taxes »."],
      ["Prev2-synthese", "Synthèse de la première année", scrSummary, "Remplace le mois type : l'année 1 entière, jusqu'aux cotisations et à « Ce qui te reste », comparé à la rémunération nette visée. Le seuil se lit sur l'année. Les amortissements et les intérêts entrent dans le résultat."],
      ["Prev2-ventes", "Les ventes, chacune à sa façon", () => scrSales(), "Choix 1 : chaque vente se prévoit comme elle se vend. Le salon par fréquentation × panier ; le panier type est fait de produits, donc son coût et son temps viennent des recettes. Une note dit d'où vient l'hypothèse (choix 10)."],
      ["Prev2-ventes-montant", "Une vente en montant sur l'année", scrSalesAmount, "Choix 3 : ce qui se vend sans produit fixé (mariages, entreprises) est un montant sur l'année, réparti par mois ; son coût suit les produits de son canal."],
      ["Prev2-vente-nouvelle", "Ajouter une vente", () => scrSales(newSale), "Les quatre façons : fréquentation × panier, volumes par produit, rendez-vous (dates × participants × prix, avec une formule de recettes pour le coût), montant sur l'année."],
      ["Prev2-annee", "L'année mois par mois", scrYear, "Choix 2 : le calendrier remplace le % du mois type. Les jours ouverts de chaque mois (un mois fermé, les demi-journées comptées), la saison qui donne la fréquentation, puis chaque vente et ce qui te reste, mois par mois."],
      ["Prev2-charges", "Les charges", scrCharges, "Choix 5 : les charges de l'établissement, celles de chaque année payées dans leur mois, celles en part des ventes (carte bancaire), celles du démarrage. Une charge datée change de montant (le loyer). Choix 6 : tes cotisations et ta rémunération visée, des montants que tu donnes."],
      ["Prev2-investissements", "Investissements et financement", scrInvest, "Choix 4 et 9 : chaque poste avec sa fourchette, le montant retenu, son statut et sa durée d'amortissement ; puis les besoins, l'apport et l'emprunt (montant, taux, durée, échéance calculée)."],
      ["Prev2-tresorerie", "Plan de trésorerie", scrCash, "Le démarrage le premier mois (apport, emprunt, achats, dépôt), puis chaque mois : ventes, coûts, charges payées dans leur mois, cotisations, échéance et prélèvements. Sans TVA, pas de ligne de TVA ; un établissement qui la paie aurait la TVA versée (choix 8)."],
      ["Prev2-trois-ans", "Sur 3 ans", scr3Years, "Choix 7 : trois années, la première mois par mois, les suivantes par une évolution en % et les charges datées. C'est ce que demande une banque."],
      ["Prev2-scenario", "Un scénario prudent", scrScenario, "Les scénarios restent : une copie de la base avec ce qu'elle change, ici moins de clients et moins d'événements, comparée ligne à ligne."],
      ["Prev2-export", "Exporter le prévisionnel", scrExport, "L'export suit le dossier d'une banque : compte de résultat sur 3 ans, plan de trésorerie, plan de financement, seuil et hypothèses avec leurs notes."],
    ],
  };
}

export const FORECAST_NEXT = forecast(EXAMPLE).screens;
