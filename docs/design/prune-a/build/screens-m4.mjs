// The screens of milestone M4, the forecast, redrawn from a forecast a person had made in a spreadsheet and
// confirmed by Bram on 2026-12-04 (decisions.md, "The forecast, redrawn from a spreadsheet"; epic 27).
// Rows as in SCREENS: [key, area, title, build, milestone].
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
  venue: "Pâtisserie exemple", brand: { color: "#5b2350", icon: "cupcake" }, year: 2027, asOf: "au 4 déc. 2026",
  days: [0, 20, 22, 21, 24, 25, 26, 26, 24, 22, 20, 21],
  season: [null, "h", "h", "h", "e", "e", "e", "e", "e", "h", "h", "h"],
  sales: [
    { key: "salon", kind: "freq", name: "Salon de thé", hue: "copper", icon: "tasse-the", channel: "Salon de thé", freq: { h: 12, e: 18 }, basket: 7.8, cost: 2.0, minutes: 3, source: "Sondage",
      basketLines: [["1 boisson chaude", "moyenne des boissons", 3.2, 0.42], ["1 pâtisserie", "moyenne de la vitrine", 4.6, 1.58]], note: "Hypothèse prudente, d'après un sondage exemple auprès de 80 passants du quartier. L'été compte la terrasse ; à revoir après trois mois d'ouverture" },
    { key: "market", kind: "volumes", name: "Marché du samedi", hue: "green", icon: "store", channel: "Marché", perMonth: [0, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4], unit: "marché",
      pieces: [["Tartelette citron", 24, 4.8], ["Cookie chocolat noisette", 40, 2.1], ["Financier noisette", 46, 1.5], ["Flan vanille", 20, 4.3]], cost: 78.6, fee: 54.5, hours: 4.5, source: "Estimé", note: "D'après deux marchés d'essai" },
    { key: "orders", kind: "amount", name: "Commandes de fêtes", hue: "blue", icon: "gift", channel: "Commande", year: 3600, share: [0, 0.04, 0.06, 0.14, 0.14, 0.08, 0.04, 0.02, 0.04, 0.06, 0.08, 0.30], ratio: 0.3, hoursPer100: 1, source: "Mesuré", last: { amount: 3600 } },
    { key: "brunch", kind: "meet", name: "Brunch du dimanche", hue: "lavender", icon: "egg-fried", channel: "Salon de thé", price: 25, cost: 7.9, people: { h: 14, e: 26 }, dates: [0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1], hours: 6, source: "Estimé", formula: "Brunch exemple", helper: { cost: 70, label: "Extra du brunch", text: "une personne en salle, 5 h" } },
    { key: "workshop", kind: "meet", name: "Ateliers pâtisserie", hue: "rose", icon: "fouet", channel: "Événement", price: 30, cost: 6, people: { h: 6, e: 6 }, dates: [0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0], hours: 3, source: "Estimé", formula: "Atelier exemple" },
    { key: "events", kind: "amount", name: "Événements privés", hue: "lavender", icon: "party-popper", channel: "Événement", year: 4000, share: [0, 0, 0, 0, 0.15, 0.25, 0.2, 0.15, 0.25, 0, 0, 0], ratio: 0.32, hoursPer100: 1.2,
      what: "mariages, anniversaires, entreprises", note: "Comme l'an passé, à confirmer", source: "Mesuré",
      last: { amount: 3800, share: [0, 0, 0, 0, 0.13, 0.26, 0.21, 0.13, 0.27, 0, 0, 0] } },
  ],
  selectedAmount: "events",
  // each charge: the range found, the amount kept and where it comes from, like an investment
  fixed: [
    { icon: "key-round", label: "Loyer", low: 400, high: 400, kept: 400, status: "Contrat", note: "Bail exemple" },
    { icon: "zap", label: "Électricité et eau", low: 120, high: 240, kept: 180, status: "À estimer", note: "D'après un local voisin" },
    { icon: "shield-check", label: "Assurances", low: 150, high: 190, kept: 170, status: "Devis", note: "Deux devis exemple" },
    { icon: "receipt", label: "Comptable, caisse, banque", low: 160, high: 220, kept: 190, status: "Devis", note: "" },
    { icon: "ellipsis", label: "5 autres", low: 100, high: 180, kept: 140, status: "À estimer", note: "" },
  ],
  fixedChange: { label: "Loyer", from: 400, to: 650, year: 3, text: "la troisième année du bail" },
  yearly: [["CFE", 600, 11, "tax"], ["Contrôle des extincteurs", 60, 2]],
  // the charges that follow the sales: a rate on some of them, or on all
  shares: [
    { icon: "receipt-euro", label: "Carte bancaire", rate: 0.0175, on: ["salon", "orders", "brunch", "workshop", "events"], text: "salon, commandes, rendez-vous", note: "Contrat exemple" },
    { icon: "sparkles", label: "Hygiène et entretien", rate: 0.01, on: "all", text: "hors recettes, toutes les ventes", note: "Estimation" },
  ],
  // the people paid: hours by month at an hourly cost with its contributions; a helper per gathering sits on the sale
  staff: [{ icon: "user", label: "Renfort d'été", text: "un saisonnier, 15 h par semaine", hours: [0, 0, 0, 0, 0, 0, 65, 65, 0, 0, 0, 0], rate: 17.5, status: "Estimé", note: "Coût horaire exemple, cotisations comprises" }],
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
    ["Informatique", "cpu", "Ordinateur portable", 400, 1200, 500, "Estimé", 3],
  ],
  investSelected: 2, investNote: "Moulin intégré, devis exemple du 12 nov.",
  own: 8000,
  // loans start their payments the month after opening, or after a deferral; aids come in cash in their month
  loans: [
    { icon: "coins", label: "Emprunt bancaire", amount: 10000, rate: 0.04, months: 60, defer: 0, note: "Proposition exemple" },
    { icon: "hand", label: "Prêt d'honneur", amount: 4000, rate: 0, months: 48, defer: 6, note: "Sans intérêt, à ton nom, réseau d'accompagnement exemple" },
  ],
  grants: [{ icon: "gift", label: "Aide à la création", amount: 1500, month: 3, note: "Aide régionale exemple" }],
  contrib: 0.13, pay: 1500, hours: 115,
  // each year against the one before
  growth: [["+ 8 %", 1.08], ["+ 5 %", 1.05]],
  prudent: { name: "Prudent", f: 0.8, amounts: { events: 3000 } },
  // the other scenarios beside the base, after the prudent one
  more: [{ name: "Ambitieux", f: 1.15, amounts: {} }],
  empty: { recipes: "16 sur 17", channels: "4 canaux, 14 prix" },
  // the recipe of 16 sur 17 left incomplete: a sale whose cost lacks an article with no price
  incomplete: { sale: "orders", the: "les commandes de fêtes", of: "des commandes de fêtes", recipe: "l'entremets framboise pistache", article: "Purée de framboise", theArticle: "la purée de framboise" },
  // what the person writes for the bank, fictional
  project: { place: "un local de 40 m² en centre-ville, exemple", opening: "février 2027", status: "entreprise individuelle, micro-entreprise", activity: "salon de thé et pâtisserie, marché, commandes, brunchs et ateliers",
    text: ["Un salon de thé et une pâtisserie de quartier, ouverts du mercredi au dimanche, avec une vitrine qui change chaque semaine.",
      "Le marché du samedi fait connaître la maison avant l'ouverture ; les commandes de fêtes, le brunch du dimanche et les ateliers remplissent les jours calmes.",
      "Ce dossier est un exemple fictif : tous les chiffres en sont inventés."] },
};

// ---------- the computation ----------
const sumOf = (a) => a.reduce((x, y) => x + y, 0);
const piecesValue = (s) => sumOf(s.pieces.map((p) => p[1] * p[2]));
function saleMonth(EX, s, i, f, amounts) {
  const se = EX.season[i];
  if (s.kind === "freq") { const c = se ? EX.days[i] * s.freq[se] * f : 0; return { ca: c * s.basket, mat: c * s.cost, fee: 0, hours: c * s.minutes / 60, clients: c }; }
  if (s.kind === "volumes") {
    const n = s.perMonth[i] * f, ca = n * (s.mode === "amount" ? s.perUnit : piecesValue(s));
    return { ca, mat: s.mode === "amount" ? ca * s.ratio : n * s.cost, fee: n * s.fee, hours: n * s.hours };
  }
  if (s.kind === "amount") { const ca = (amounts[s.key] ?? s.year) * f * s.share[i]; return { ca, mat: ca * s.ratio, fee: 0, hours: ca / 100 * s.hoursPer100 }; }
  const d = se ? s.dates[i] : 0, p = d * s.people[se || "h"] * f;
  return { ca: p * s.price, mat: p * s.cost, fee: 0, hours: d * s.hours };
}
// a loan month by month from the opening month (0): payments start the month after, or after its deferral
export function schedule(L) {
  const m = L.rate / 12, n = L.months, wait = 1 + (L.defer || 0);
  const payment = m ? (L.amount * m) / (1 - Math.pow(1 + m, -n)) : L.amount / n;
  const months = []; let left = L.amount;
  for (let g = 0; g < wait + n; g++) {
    const interest = g >= wait ? left * m : 0, capital = g >= wait ? payment - interest : 0;
    left -= capital; months.push({ interest, capital, left: Math.max(0, left) });
  }
  return { L, payment, months, wait };
}
const onSale = (sh, key) => sh.on === "all" || sh.on.includes(key);
function year(EX, { f = 1, amounts = {}, startBalance = 0, k = 0, rentRise = 0 } = {}) {
  const first = k === 0;
  const loans = (EX.loans || []).map(schedule);
  const fixedM = sumOf(EX.fixed.map((r) => r.kept));
  const yearlyM = sumOf(EX.yearly.map((y) => y[1])) / 12;
  const startCharge = sumOf(EX.start.filter((s) => s[2] === "charge").map((s) => s[1]));
  const startCash = sumOf(EX.start.map((s) => s[1]));
  const investKept = sumOf(EX.invest.map((r) => r[5]));
  const amort = sumOf(EX.invest.filter((r) => r[7]).map((r) => r[5] / r[7])) / 12;
  const rows = MONTHS.map((_, i) => {
    const per = Object.fromEntries(EX.sales.map((s) => [s.key, saleMonth(EX, s, i, f, amounts)]));
    const ca = sumOf(Object.values(per).map((p) => p.ca));
    const shares = sumOf(EX.shares.map((sh) => sh.rate * sumOf(EX.sales.filter((s) => onSale(sh, s.key)).map((s) => per[s.key].ca))));
    const mat = sumOf(Object.values(per).map((p) => p.mat)), fees = sumOf(Object.values(per).map((p) => p.fee)) + shares;
    const variable = mat + fees;
    const due = loans.map((l) => l.months[12 * k + i] || { interest: 0, capital: 0 });
    const interest = sumOf(due.map((d) => d.interest)), capital = sumOf(due.map((d) => d.capital));
    const staff = sumOf((EX.staff || []).map((p) => p.hours[i] * p.rate)) + sumOf(EX.sales.filter((s) => s.helper && EX.season[i]).map((s) => s.dates[i] * s.helper.cost));
    const fixed = fixedM + (i >= 1 ? rentRise : 0);
    const start = first && i === 0 ? startCharge : 0;
    const result = ca - variable - fixed - staff - yearlyM - start - amort - interest;
    const contrib = ca * EX.contrib, net = result - contrib;
    const hours = sumOf(Object.values(per).map((p) => p.hours));
    const yearlyPaid = sumOf(EX.yearly.filter((y) => y[2] === i).map((y) => y[1]));
    const draw = first && i === 0 ? 0 : EX.pay;
    const startFlows = first && i === 0 ? EX.own + sumOf(loans.map((l) => l.L.amount)) - investKept - startCash : 0;
    const grant = first ? sumOf((EX.grants || []).filter((g) => g.month === i).map((g) => g.amount)) : 0;
    const cashOut = variable + fixed + staff + yearlyPaid + contrib + interest + capital + draw;
    return { i, per, ca, shares, mat, fees, variable, fixed, staff, yearly: yearlyM, start, amort, interest, capital, result, contrib, net, hours, yearlyPaid, draw, startFlows, grant, cashIn: ca, cashOut, clients: sumOf(Object.values(per).map((p) => p.clients || 0)) };
  });
  let bal = startBalance;
  for (const r of rows) { r.open = bal; bal += r.startFlows + r.grant + r.cashIn - r.cashOut; r.close = bal; }
  const sum = (key) => sumOf(rows.map((r) => r[key]));
  const sale = (key) => sumOf(rows.map((r) => r.per[key].ca));
  const saleCost = (key) => sumOf(rows.map((r) => r.per[key].mat + r.per[key].fee)) + sumOf(EX.shares.filter((sh) => onSale(sh, key)).map((sh) => sh.rate)) * sale(key);
  return { rows, sum, sale, saleCost, loans, close: bal, investKept, startCash, startCharge };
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
  const Y2 = year(EX, { f: EX.growth[0][1], startBalance: Y1.close, k: 1 });
  const rise = EX.fixedChange && EX.fixedChange.year === 3 ? EX.fixedChange.to - EX.fixedChange.from : 0;
  const Y3 = year(EX, { f: EX.growth[0][1] * EX.growth[1][1], startBalance: Y2.close, k: 2, rentRise: rise });
  const PR = year(EX, { f: EX.prudent.f, amounts: EX.prudent.amounts || {} });
  const Y = EX.year;
  const CA1 = Y1.sum("ca"), VAR1 = Y1.sum("variable"), MAT1 = Y1.sum("mat"), FEES1 = Y1.sum("fees");
  const MARGIN1 = CA1 - VAR1;
  const FIX1 = Y1.sum("fixed"), STAFF1 = Y1.sum("staff"), YEARLY1 = Y1.sum("yearly"), AMORT1 = Y1.sum("amort"), INT1 = Y1.sum("interest");
  const RESULT1 = Y1.sum("result"), CONTRIB1 = Y1.sum("contrib"), NET1 = Y1.sum("net"), NETM = NET1 / 12;
  const CHARGES1 = FIX1 + STAFF1 + YEARLY1 + Y1.startCharge + AMORT1 + INT1;
  const RATE = MARGIN1 / CA1 - EX.contrib;
  const BE0 = CHARGES1 / RATE, BEPAY = (CHARGES1 + 12 * EX.pay) / RATE;
  const low = (y) => y.rows.reduce((a, r) => (r.close < a.close ? r : a));
  const LOW = low(Y1), PR_LOW = low(PR);
  // every scenario beside the base, the prudent one first
  const SCS = [EX.prudent, ...(EX.more || [])].map((sc, i) => { const yr = i ? year(EX, { f: sc.f, amounts: sc.amounts || {} }) : PR; return { ...sc, Y: yr, low: low(yr) }; });
  const scWhat = (sc) => [sc.f !== 1 ? `toutes les ventes à ${pct(sc.f, 0)}` : "", ...Object.entries(sc.amounts || {}).map(([k, v]) => `${lower(EX.sales.find((x) => x.key === k).name)} à ${eur(v)}`)].filter(Boolean).join(", ");
  const BUSY = Y1.rows.reduce((a, r) => (r.hours > a.hours ? r : a));
  const OPEN = sumOf(EX.days), OPENM = EX.days.filter((d) => d).length;
  const closed = EX.days.map((d, i) => (d ? null : MONTH[i])).filter(Boolean);
  const closedText = closed.length ? `${closed.join(", ")} fermé` : "ouvert toute l'année";
  const LOANS = Y1.loans, GRANTS = EX.grants || [], STAFF = EX.staff || [], HELPERS = EX.sales.filter((s) => s.helper);
  const LOAN_SUM = sumOf(LOANS.map((l) => l.L.amount)), GRANT_SUM = sumOf(GRANTS.map((g) => g.amount));
  const lower = (t) => t[0].toLowerCase() + t.slice(1);
  const firstDue = (l) => `${MONTH[l.wait % 12]} ${Y + Math.floor(l.wait / 12)}`;
  const loanDetail = (l) => `${l.L.rate ? pct0(l.L.rate) : "sans intérêt"} sur ${l.L.months / 12} ans, ${eur(l.payment)} par mois${l.wait > 1 ? ` dès ${firstDue(l)}` : ""}`;
  const staffNames = [...STAFF.map((p) => lower(p.label)), ...HELPERS.map((s) => lower(s.helper.label))].join(", ");

  // ---------- the frame ----------
  const ITEMS = [{ id: "synth", label: "Synthèse" }, { id: "ventes", label: "Ventes", count: EX.sales.length }, { id: "annee", label: "L'année" }, { id: "charges", label: "Charges" }, { id: "invest", label: "Investissements", count: EX.invest.length }, { id: "fin", label: "Financement" }, { id: "treso", label: "Trésorerie" }, { id: "ans", label: "Sur 3 ans" }, { id: "scen", label: "Scénarios", count: 1 + (EX.more || []).length }];
  const navNext = (empty) => { const nav = NAV(true).map((g) => ({ ...g })); nav.splice(nav.length - 1, 0, { id: "prev", label: "Prévisionnel", icon: "coins", items: empty ? [] : ITEMS }); return nav; };
  const side = (item, empty) => X("Sidebar", { venue: EX.venue, current: "prev", ...(item ? { currentItem: item } : {}), nav: navNext(empty), status: "Assistant exemple connecté", statusDetail: "par le serveur MCP local" });
  const bar = (title, subtitle, ...actions) => X("Toolbar", { title, subtitle }, ...actions);
  const tools = () => [X("PopUpButton", { label: "Scénario", value: "Base" }), X("ToolbarSeparator"), B("Exporter", { icon: "download" })];

  const KIND = { freq: "Fréquentation × panier", volumes: "Par marché", meet: "Rendez-vous", amount: "Montant sur l'année" };
  const when = (arr) => { const on = arr.map((v, i) => (v ? i : -1)).filter((i) => i >= 0); return on.length >= 11 ? "chaque mois ouvert" : on.length === 0 ? "aucun mois" : `de ${MONTH[on[0]]} à ${MONTH[on[on.length - 1]]}`; };
  const subtitle = (s) => {
    if (s.kind === "freq") return `${s.freq.h} clients par jour l'hiver, ${s.freq.e} l'été, panier de ${eur2(s.basket)}`;
    if (s.kind === "volumes") return `${Math.max(...s.perMonth)} par mois, ${s.mode === "amount" ? `${eur2(s.perUnit)} par ${s.unit}` : `${sumOf(s.pieces.map((p) => p[1]))} pièces par ${s.unit}`}`;
    if (s.kind === "amount") { const top = s.share.indexOf(Math.max(...s.share)); return `${eur(s.year)} sur l'année, surtout en ${MONTH[top]}`; }
    const ppl = s.people.h === s.people.e ? `${s.people.h} personnes` : `${s.people.h} l'hiver, ${s.people.e} l'été`;
    const w = when(s.dates);
    return `${w === "chaque mois ouvert" ? "Chaque mois" : `${Math.max(...s.dates)} par mois ${w}`}, ${ppl}, à ${eur(s.price)}`;
  };
  // a text over several lines: the context of an assumption is worth more than a word
  const area = (text, hint) => T("div", { style: { minHeight: 76, padding: "8px 10px", border: "1px solid var(--line-strong)", borderRadius: 8, background: "var(--surface)", fontSize: 13, lineHeight: 1.45, whiteSpace: "pre-wrap", color: text ? "var(--fg)" : "var(--muted)" } }, text || hint);
  // every assumption says where it comes from (its source) and why (its note); both go to the export
  const note = (text, source) => isec(source ? "D'où ça vient" : "Note", "", ...(source ? [T("div", { style: { marginBottom: 10 } }, X("FieldGrid", { columns: "1fr 1fr" }, field("Source", X("PopUpButton", { value: source }))))] : []),
    area(text, "D'où vient ce chiffre, ce qui pourrait le faire bouger, ce qu'il reste à vérifier."), X("Text", { tone: "muted", size: "small" }, "Reprise dans l'export, avec l'hypothèse."));

  // ---------- 1. the first forecast ----------
  const ready = (title, sub, value, warn, action) => X("ListRow", { icon: warn ? "triangle-alert" : "circle-check", title, subtitle: sub, ...(warn ? { subtitleTone: "warn" } : {}) },
    action ? B(action, { size: "small" }) : X("Rate", { tone: "good" }, value));
  const scrEmpty = (over) => screen({ side: side(null, true), over,
    toolbar: bar("Prévisionnel", "Aucun prévisionnel"),
    content: X("EmptyState", { marks: EX.sales.slice(0, 4).map((s) => ({ hue: s.hue, icon: s.icon })), title: "Pas encore de prévisionnel", text: "Il part des coûts de tes recettes, de tes canaux et de tes charges. Tu ajoutes ce que tu penses vendre, tes investissements et ce que tu veux te verser." },
      X("Actions", {}, B("Depuis un classeur…", { icon: "file-text" }), B(`Commencer le prévisionnel ${Y}`, { variant: "primary", icon: "plus" })),
      X("List", {},
        ready("Recettes au coût complet", EX.empty.recipes, "", true, "Voir la recette incomplète"),
        ready("Canaux et prix de vente", EX.empty.channels, "prêt"),
        ready("Charges fixes", `${eur(sumOf(EX.fixed.map((r) => r.kept)))} par mois`, "prêt"),
        ready("Sans TVA", "franchise en base, dans Établissement", "prêt"),
        ready("Tes cotisations et ta rémunération", "un taux et un montant net à donner", "", true, "Les donner"))) });

  // ---------- 2. the summary of the first year ----------
  const INC = EX.incomplete, INC_SALE = INC && EX.sales.find((s) => s.key === INC.sale);
  const atMost = (inc, text) => (inc ? `au plus ${text}` : text);
  const up = (t) => t[0].toUpperCase() + t.slice(1);
  const incWhat = () => `${up(INC.the)} suivent les produits du canal ${INC_SALE.channel}, dont ${INC.recipe} ; ${INC.theArticle} n'a pas de prix. Leur coût est compté sans elle.`;
  const missing = () => X("Line", { swatch: "warn", label: INC.article, detail: "aucune offre, donc aucun prix" }, B("Donner un prix", { size: "small" }));
  const statement = (inc) => X("Lines", {},
    X("Line", { label: "Chiffre d'affaires", detail: `${EX.sales.length} ventes sur ${OPENM} mois ouverts`, value: eur(CA1) }),
    X("Line", { swatch: "seg-1", label: "Matière, emballages et énergie", detail: inc ? `sans ${INC.theArticle} ${INC.of}` : "au coût des recettes, invendus compris", value: inc ? `au moins ${neg(MAT1)}` : neg(MAT1), ...(inc ? { valueTone: "warn" } : {}) }),
    X("Line", { swatch: "seg-3", label: "Frais des canaux", detail: ["emplacements", ...EX.shares.map((sh) => `${lower(sh.label)} ${pct0(sh.rate)}`)].join(", "), value: neg(FEES1) }),
    X("Line", { label: "Marge sur coûts variables", detail: atMost(inc, pct(MARGIN1 / CA1)) + " du chiffre d'affaires", value: atMost(inc, eur(MARGIN1)), total: true }),
    X("Line", { swatch: "seg-4", label: "Charges fixes et annuelles", detail: "celles de l'établissement, " + EX.yearly.map((y) => y[0]).join(", "), value: neg(FIX1 + YEARLY1) }),
    ...(STAFF1 ? [X("Line", { swatch: "seg-4", label: "Personnel", detail: staffNames + ", cotisations comprises", value: neg(STAFF1) })] : []),
    X("Line", { swatch: "seg-4", label: "Démarrage, amortissements, intérêts", detail: `${eur(Y1.investKept)} d'investissements${LOANS.some((l) => l.L.rate) ? ", les intérêts" : ""}`, value: neg(Y1.startCharge + AMORT1 + INT1) }),
    X("Line", { label: "Résultat avant cotisations", value: atMost(inc, eur(RESULT1)), total: true }),
    X("Line", { swatch: "seg-2", label: "Cotisations", detail: `${pct0(EX.contrib)} du chiffre d'affaires, le taux que tu as donné`, value: neg(CONTRIB1) }),
    X("Line", { label: inc ? "Ce qui te reste, au plus" : "Ce qui te reste", detail: `${eur(NETM)} par mois en moyenne`, value: eur(NET1), total: true, ...(inc || NETM < EX.pay ? { valueTone: "warn" } : {}) }));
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
  const breakEven = (inc) => sec("Seuil de rentabilité", "chiffre d'affaires sur l'année", X("Panel", {},
    ruler({ value: `${eur(CA1)} prévus`, fill: CA1, max, tone: inc ? "warn" : CA1 >= BEPAY ? "good" : "warn", marks: [[BE0, `${inc ? "au moins " : ""}${eur(BE0)} sans te verser`], [BEPAY, `${inc ? "au moins " : ""}${eur(BEPAY)} pour ${eur(EX.pay)} net par mois`]] }),
    T("div", { style: { marginTop: 8 } }, X("Text", { tone: "muted", size: "small" }, inc ? `Le seuil attend le coût de ${INC.recipe} : sans lui, il ne peut qu'être plus haut.` : CA1 >= BEPAY ? `Au-dessus du seuil de ${eur(CA1 - BEPAY)} sur l'année.` : `Il manque ${eur(BEPAY - CA1)} de ventes sur l'année pour te verser ${eur(EX.pay)} par mois.`))));
  const salesTable = (inc) => X("Table", {
    columns: ["Vente", { label: "Chiffre d'affaires", align: "end" }, { label: "Coûts variables", align: "end" }, { label: "Marge", align: "end" }],
    rows: EX.sales.map((s) => { const ca = Y1.sale(s.key), v = Y1.saleCost(s.key); return { cells: [{ name: { hue: s.hue, icon: s.icon, title: s.name, subtitle: KIND[s.kind] } }, { text: eur(ca) }, { text: eur(v) }, inc && s.key === INC.sale ? { figure: `au plus ${pct((ca - v) / ca, 0)}`, tone: "warn" } : { figure: ca ? pct((ca - v) / ca, 0) : "–", tone: "good" }] }; }) });
  const hoursSec = () => EX.hours ? isec("Le temps de travail", "le mois le plus chargé",
    X("Figure", { value: `${Math.round(BUSY.hours)} h`, unit: `en ${MONTH[BUSY.i]}, sur ${EX.hours} h`, size: "medium" }),
    T("div", { style: { margin: "12px 0 8px" } }, X("MarginBar", { value: Math.min(BUSY.hours, EX.hours), max: EX.hours, tone: "signal", label: `${Math.round(BUSY.hours)} h de travail sur ${EX.hours} h` })),
    X("Text", { tone: "muted", size: "small" }, "Le travail des étapes de tes recettes et de tes rendez-vous, sans le service en salle.")) : null;
  const MEASURED = sumOf(EX.sales.filter((s) => s.source === "Mesuré").map((s) => Y1.sale(s.key)));
  const FIRM_SRC = ["Contrat", "Devis", "Mesuré"];
  const FIX_ALL = sumOf(EX.fixed.map((r) => r.kept)) + sumOf(EX.invest.map((r) => r[5])) / 12;
  const FIRM = sumOf(EX.fixed.filter((r) => FIRM_SRC.includes(r.status)).map((r) => r.kept)) + sumOf(EX.invest.filter((r) => FIRM_SRC.includes(r[6])).map((r) => r[5])) / 12;
  const restsOn = (inc) => isec("Sur quoi il repose", EX.asOf, X("Lines", {},
    inc ? X("Line", { label: "Coûts", detail: `${EX.empty.recipes} recettes au coût complet`, value: "1 manque", valueTone: "warn" }) :
    X("Line", { label: "Coûts", detail: EX.costsDetail || "au coût complet des recettes", value: EX.costsValue || "à jour", ...(EX.costsValue ? { valueTone: "warn" } : {}) }),
    X("Line", { label: "Statut", detail: "sans TVA, Établissement", value: "franchise" }),
    X("Line", { label: "Ventes mesurées", detail: "sur tes ventes passées", value: pct(MEASURED / CA1, 0) }),
    X("Line", { label: "Dépenses sur devis ou contrat", detail: "charges et investissements", value: pct(FIRM / FIX_ALL, 0), ...(FIRM / FIX_ALL < 0.5 ? { valueTone: "warn" } : {}) }),
    X("Line", { label: "Jours d'ouverture", detail: closedText, value: `${OPEN} jours` })));
  // with an incomplete cost the figures are bounds: the costs at least, the margin and what is left at most
  const incCallout = (compact) => X("Callout", { tone: "warn", compact: true, ...(compact ? {} : { title: `Au plus ${eur(NETM)} par mois pour toi` }) }, T("div", { style: { display: "flex", alignItems: "center", gap: 12 } },
    T("p", { style: { flex: 1 } }, incWhat()), B("Donner un prix", { size: "small" })));
  const scrSummary = (over, inc) => screen({ side: side("synth"), over,
    toolbar: bar(`Synthèse ${Y}`, `La première année, scénario de base${inc ? ", 1 coût incomplet" : ""}`, B("Relire", { icon: "shield-check", ...(over ? { pressed: true } : {}) }), ...tools()),
    content: [...(inc ? [incCallout()] : []), sec("La première année", "en euros, sans TVA", X("Panel", {}, statement(inc))), breakEven(inc), sec("Par vente", "", salesTable(inc))],
    inspector: [
      isec("Ce qui te reste", inc ? "par mois en moyenne, incomplet" : "par mois en moyenne",
        X("Figure", { value: eur(NETM), ...(inc ? { unit: "au plus" } : {}) }),
        inc ? T("div", { style: { marginTop: 10 } }, X("Lines", {}, missing())) :
        T("div", { style: { display: "flex", alignItems: "center", gap: 8, marginTop: 10 } }, X("Rate", { tone: NETM >= EX.pay ? "good" : "warn" }, NETM >= EX.pay ? `${eur(NETM - EX.pay)} au-dessus` : `${eur(EX.pay - NETM)} sous l'objectif`), X("Text", { tone: "muted", size: "small" }, `objectif ${eur(EX.pay)} net`)),
        T("p", { className: "pa-isec-text" }, inc ? `Comparé à l'objectif de ${eur(EX.pay)} net une fois le prix donné.` : `${EX.hours ? `Soit ${eur2(NETM / EX.hours)} de l'heure sur ${EX.hours} h. ` : ""}Les amortissements sont comptés, ils ne sortent pas du compte.`)),
      hoursSec(), restsOn(inc),
    ] });

  // ---------- 3. the sales ----------
  const salesList = (selKey, over, inc) => X("List", {},
    ...EX.sales.map((s) => (over && over.key === s.key ? over : s)).map((s) => X("ListRow", { hue: s.hue, icon: s.icon, title: s.name, subtitle: subtitle(s), ...(s.key === selKey ? { selected: true } : {}) },
      inc && s.key === INC.sale ? X("Tag", { tone: "warn" }, "Coût incomplet") : X("Tag", { tone: "outline" }, KIND[s.kind]), tnum(eur(Y1.sale(s.key)), { style: { minWidth: 76, textAlign: "right", fontWeight: 600 } }))),
    X("ListAddRow", { icon: "plus" }, "Ajouter une vente"));
  const salesBar = () => bar("Ventes", `${eur(CA1)} prévus sur ${Y}`, ...tools());
  const FREQ = EX.sales.find((s) => s.kind === "freq");
  const scrSales = (over) => screen({ side: side("ventes"), over, toolbar: salesBar(),
    content: [sec("Ce que tu penses vendre", "chacune à sa façon", salesList(FREQ.key))],
    inspector: [
      X("InspectorHeader", { hue: FREQ.hue, icon: FREQ.icon, title: FREQ.name, subtitle: "Fréquentation × panier moyen" }),
      isec("Clients par jour ouvert", "", X("FieldGrid", { columns: "1fr 1fr" }, field("Hiver", tf(String(FREQ.freq.h), { align: "end", numeric: true, focused: true })), field("Été", tf(String(FREQ.freq.e), { align: "end", numeric: true }))),
        T("p", { className: "pa-isec-text" }, `${n0(Y1.sum("clients"))} clients sur les ${OPEN} jours ouverts de l'année.`)),
      isec("Le panier type", "des produits de la carte", X("Lines", {},
        ...FREQ.basketLines.map(([a, b, price, cost]) => X("Line", { label: a, detail: typeof cost === "number" ? `${b}, coût ${eur2(cost)}` : b, value: typeof price === "number" ? eur2(price) : "à donner" })),
        X("Line", { label: "Panier moyen", detail: `coût ${eur2(FREQ.cost)}, ${FREQ.minutes} min de travail`, value: eur2(FREQ.basket), total: true })),
        T("div", { style: { marginTop: 10 } }, B("Changer le panier", { size: "small" }))),
      note(FREQ.note, FREQ.source),
    ] });
  const AMS = EX.sales.find((s) => s.key === EX.selectedAmount);
  const shareBars = (shares) => T("div", { style: { display: "grid", gridTemplateColumns: "repeat(12, 1fr)", gap: 4, alignItems: "end", height: 96 } },
    ...shares.map((v, i) => T("div", { style: { display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "flex-end", height: "100%", gap: 4 } },
      T("i", { style: { width: 12, height: Math.max(2, (v / Math.max(...shares)) * 70), background: v ? "var(--seg-1)" : "var(--track)", borderRadius: 3 } }),
      T("span", { style: { fontSize: 10, color: "var(--muted)" } }, MONTHS[i].slice(0, 1).toUpperCase()))));
  const monthGrid = (vals, fmt, focus) => X("FieldGrid", { columns: "repeat(6, 1fr)" }, ...vals.map((v, i) => field(mon(i), tf(v ? fmt(v) : "", { align: "end", numeric: true, ...(i === focus ? { focused: true } : {}) }))));
  const pctCell = (v) => String(Math.round(v * 100));
  const scrSalesAmount = (inc) => { const AM = inc ? INC_SALE : AMS; return screen({ side: side("ventes"), toolbar: salesBar(),
    content: [sec("Ce que tu penses vendre", "chacune à sa façon", salesList(AM.key, null, inc))],
    inspector: [
      X("InspectorHeader", { hue: AM.hue, icon: AM.icon, title: AM.name, subtitle: `Montant sur l'année, canal ${AM.channel}` }),
      isec("Sur l'année", AM.what, X("FieldGrid", { columns: "1fr 1fr" }, field(String(Y), tf(eur(AM.year), { align: "end", numeric: true, focused: true })), field(`${Y - 1}, pour mémoire`, tf(AM.last ? eur(AM.last.amount) : "", { align: "end", numeric: true })))),
      isec("Réparti par mois", "en % de l'année", monthGrid(AM.share, pctCell),
        T("div", { style: { display: "flex", alignItems: "center", justifyContent: "space-between", marginTop: 10 } }, X("Text", { tone: "muted", size: "small" }, `total ${pct(sumOf(AM.share), 0)}`), ...(AM.last && AM.last.share ? [B(`Reprendre ${Y - 1}`, { size: "small" })] : []))),
      isec("Son coût", inc ? "incomplet" : "", X("Lines", {}, X("Line", { label: "Coûts variables", detail: inc ? `d'après les produits du canal ${AM.channel}, sans ${INC.theArticle}` : `d'après les produits du canal ${AM.channel}`, value: inc ? `au moins ${pct(AM.ratio, 0)}` : pct(AM.ratio, 0), ...(inc ? { valueTone: "warn" } : {}) }),
        ...(inc ? [missing()] : []),
        X("Line", { label: "Travail", detail: "pour 100 € vendus", value: `${String(AM.hoursPer100).replace(".", ",")} h` }))),
      note(AM.note, AM.source),
    ] }); };
  const MEET = EX.sales.find((s) => s.kind === "meet" && s.helper) || EX.sales.find((s) => s.kind === "meet");
  const scrSalesMeet = () => screen({ side: side("ventes"), toolbar: salesBar(),
    content: [sec("Ce que tu penses vendre", "chacune à sa façon", salesList(MEET.key))],
    inspector: [
      X("InspectorHeader", { hue: MEET.hue, icon: MEET.icon, title: MEET.name, subtitle: `Rendez-vous, canal ${MEET.channel}` }),
      isec("Chaque date", "le prix par personne, les participants", X("FieldGrid", { columns: "1fr 1fr 1fr" }, field("Prix", tf(eur2(MEET.price), { align: "end", numeric: true })), field("Hiver", tf(String(MEET.people.h), { align: "end", numeric: true })), field("Été", tf(String(MEET.people.e), { align: "end", numeric: true }))),
        T("div", { style: { marginTop: 12 } }, field("Formule", X("PopUpButton", { icon: "cupcake", value: MEET.formula || "Formule" }), `${eur2(MEET.cost)} par personne, ${MEET.hours} h de travail par date`))),
      isec("Les dates", "par mois", monthGrid(MEET.dates.map((d, i) => (EX.season[i] ? d : 0)), String, 5)),
      isec("L'extra", "à chaque date", X("FieldGrid", { columns: "1fr 1fr" }, field("Coût par date", tf(MEET.helper ? eur(MEET.helper.cost) : "", { align: "end", numeric: true }))),
        T("p", { className: "pa-isec-text" }, MEET.helper ? `${MEET.helper.text}. Compté dans le personnel.` : "Si quelqu'un t'aide à chaque date. Compté dans le personnel.")),
      note(MEET.note, MEET.source),
    ] });
  // a sale by market: product by product, or one amount per market when the stall changes from week to week
  const VOL0 = EX.sales.find((s) => s.kind === "volumes");
  const asAmount = (v) => ({ ...v, mode: "amount", perUnit: v.perUnit ?? piecesValue(v), ratio: v.ratio ?? v.cost / piecesValue(v) });
  const VOL = VOL0;
  const scrSalesVolumes = (mode) => {
    const V = mode === "amount" ? asAmount(VOL0) : { ...VOL0, mode: "pieces" };
    const unitCap = V.unit[0].toUpperCase() + V.unit.slice(1);
    const how = V.mode === "amount"
      ? [X("FieldGrid", { columns: "1fr 1fr" }, field(`Montant par ${V.unit}`, tf(eur2(V.perUnit), { align: "end", numeric: true, focused: true })), field("Coûts variables", tf(pct(V.ratio, 0), { align: "end", numeric: true }), "ceux du canal")),
        T("div", { style: { marginTop: 12 } }, X("Lines", {},
          X("Line", { label: "Ventes", value: eur2(V.perUnit) }),
          X("Line", { label: "Coûts variables", detail: pct(V.ratio, 0), value: eur2(-V.perUnit * V.ratio) }),
          X("Line", { label: "Emplacement", detail: `frais du canal ${V.channel}`, value: eur2(-V.fee) })))]
      : [T("div", { style: { display: "grid", gridTemplateColumns: "1fr 64px 64px", gap: "8px 10px", alignItems: "center" } },
          ...V.pieces.flatMap((p, k) => [T("span", { style: { fontSize: 13 } }, p[0]), tf(String(p[1]), { align: "end", numeric: true, ...(k === 0 ? { focused: true } : {}) }), tnum(eur2(p[2]), { style: { textAlign: "right", fontSize: 12, color: "var(--muted)" } })])),
        T("div", { style: { marginTop: 10 } }, B("Ajouter un produit", { size: "small", icon: "plus" })),
        T("div", { style: { marginTop: 12 } }, X("Lines", {},
          X("Line", { label: "Ventes", detail: `${sumOf(V.pieces.map((p) => p[1]))} pièces`, value: eur2(piecesValue(V)) }),
          X("Line", { label: "Coût des recettes", value: eur2(-V.cost) }),
          X("Line", { label: "Emplacement", detail: `frais du canal ${V.channel}`, value: eur2(-V.fee) })))];
    return screen({ side: side("ventes"), toolbar: salesBar(),
      content: [sec("Ce que tu penses vendre", "chacune à sa façon", salesList(V.key, V))],
      inspector: [
        X("InspectorHeader", { hue: V.hue, icon: V.icon, title: V.name, subtitle: `Par ${V.unit}, canal ${V.channel}` }),
        isec(`Par ${V.unit}`, V.mode === "amount" ? "ce que rapporte le stand" : `aux prix du canal ${V.channel}`,
          T("div", { style: { marginBottom: 12 } }, X("Segmented", { items: ["Produit par produit", `Montant par ${V.unit}`], selected: V.mode === "amount" ? 1 : 0, label: "Comment" })), ...how),
        isec(`${unitCap}s`, "par mois", monthGrid(V.perMonth, String)),
        note(V.note, V.source),
      ] });
  };
  const KINDS = [["user", "Fréquentation × panier", "des clients par jour, un panier type"], ["store", "Par marché", "produit par produit, ou un montant par marché"], ["calendar", "Rendez-vous", "des dates, des participants, un prix"], ["euro", "Montant sur l'année", "réparti par mois"]];
  const kind = (k, on) => T("div", { className: "pa-row", style: { minHeight: 0, padding: "10px 12px", gap: 10, borderRadius: 8, border: "1px solid " + (on ? "var(--accent)" : "var(--line)"), ...(on ? { background: "var(--selected)" } : {}) } },
    X("Icon", { name: k[0], size: 16 }), T("div", { className: "pa-row-text" }, T("b", {}, k[1]), T("small", {}, k[2])));
  const NS = EX.newSale || { name: "Goûter des enfants", channel: "Salon de thé", icon: "tasse-the", formula: "Goûter exemple", formulaCost: "2,10 € par personne", price: "8,00 €", dates: "2", people: "10" };
  const newSale = X("Sheet", { x: 456, width: 620, title: "Ajouter une vente", text: "Elle se prévoit comme elle se vend." },
    X("SheetPart", {}, X("FieldGrid", { columns: "1.4fr 1fr" }, field("Nom", tf(NS.name, { focused: true })), field("Canal", X("PopUpButton", { icon: NS.icon, value: NS.channel, fill: true })))),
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
      yRow("Saison", "hiver ou été", EX.season.map((s) => (s ? SNAME[s] : "–")), { input: true }),
      ...EX.sales.map((s) => yRow(s.name, "", Y1.rows.map((r) => r.per[s.key].ca))),
      yRow("Chiffre d'affaires", "", col("ca"), { total: true }),
      yRow("Coûts variables", "", col("variable").map((v) => -v)),
      ...(STAFF1 ? [yRow("Personnel", "", col("staff").map((v) => -v))] : []),
      yRow("Charges", "et amortissements", Y1.rows.map((r) => -(r.fixed + r.yearly + r.start + r.amort + r.interest))),
      yRow("Cotisations", pct0(EX.contrib) + " du chiffre", col("contrib").map((v) => -v)),
      yRow("Ce qui te reste", "objectif " + eur(EX.pay), col("net"), { total: true, redBelow: true }),
    ]))] });

  // ---------- 5. the charges ----------
  const chargeTable = (rows, add) => X("Table", { columns: ["Charge", { label: "Fourchette", align: "end" }, { label: "Retenu", align: "end" }, "Note"],
    rows: rows.map((r) => ({ ...(r.selected ? { selected: true } : {}), cells: [{ name: { hue: r.hue || "slate", icon: r.icon, title: r.title, ...(r.sub ? { subtitle: r.sub } : {}) } }, { text: r.range || "", tone: "muted" }, { text: r.value, ...(r.warn ? { tone: "warn" } : {}) }, { text: r.note || "", tone: "muted" }] })), ...(add ? { add } : {}) });
  const FC = EX.fixedChange;
  const SEL = EX.fixed.find((r) => FC && r.label === FC.label) || EX.fixed[0];
  const rangeOf = (r) => (r.low === r.high ? "" : `${n0(r.low)} à ${eur(r.high)}`);
  const monthsOf = (arr) => { const on = arr.map((v, i) => (v ? MONTH[i] : null)).filter(Boolean); return on.length > 2 ? `de ${on[0]} à ${on[on.length - 1]}` : on.join(" et "); };
  const SP = STAFF[0];
  const scrCharges = (down) => screen({ side: side("charges"),
    toolbar: bar("Charges", `${eur(FIX1 + STAFF1 + YEARLY1)} par an, hors démarrage`, ...tools()),
    content: down ? chargesLower(true) : [
      sec("Chaque mois", "celles de l'établissement", chargeTable(EX.fixed.map((r) => ({ icon: r.icon, title: r.label, sub: FC && r.label === FC.label ? `${lower(r.status)}, ${eur(FC.to)} dès févr. ${Y + FC.year - 1}` : lower(r.status), range: rangeOf(r), value: r.kept ? eur(r.kept) : "à estimer", warn: r.status === "À estimer", note: r.note, selected: r === SEL })))),
      sec("Chaque année", "payées dans leur mois", chargeTable(EX.yearly.map(([t, v, m]) => ({ icon: "calendar", title: t, sub: `en ${MONTH[m]}`, value: eur(v) })))),
      ...chargesLower(false),
    ],
    inspector: down && SP ? staffInspector() : chargeInspector() });
  const chargesLower = (sel) => [
      sec("Toi", "ce que tu donnes, Comptoir ne décide aucun taux", chargeTable([
        { hue: "rose", icon: "receipt", title: "Cotisations", sub: "sur le chiffre d'affaires, de toi ou de ton comptable", value: pct0(EX.contrib), note: "" },
        { hue: "rose", icon: "euro", title: "Rémunération visée", sub: `net par mois, prélevée dès ${MONTH[1]} ${Y}`, value: eur(EX.pay) },
        ...(EX.hours ? [{ hue: "rose", icon: "clock", title: "Ton temps", sub: "par mois, pour lire la charge de travail", value: `${EX.hours} h` }] : []),
      ])),
      sec("Le personnel", "cotisations comprises", chargeTable([
        ...STAFF.map((p) => ({ hue: "copper", icon: p.icon, title: p.label, sub: `${p.text}, ${monthsOf(p.hours)}`, value: `${eur2(p.rate)} de l'heure`, selected: sel && p === SP })),
        ...HELPERS.map((s) => ({ hue: s.hue, icon: s.icon, title: s.helper.label, sub: `${s.helper.text}, à chaque date`, value: `${eur(s.helper.cost)} par date` })),
      ], "Ajouter une personne")),
      sec("En part des ventes", "", chargeTable(EX.shares.map((sh) => ({ hue: "blue", icon: sh.icon, title: sh.label, sub: sh.text, value: pct0(sh.rate), note: sh.note })))),
      sec("Au démarrage", `en ${MONTH[0]} ${Y}`, chargeTable(EX.start.map(([t, v, k, n]) => ({ hue: "amber", icon: k === "cash" ? "package" : "file-text", title: t, sub: k === "cash" ? "trésorerie seulement" : "charge de l'année 1", value: v ? eur(v) : "à estimer", warn: !v, note: n })))),
  ];
  const staffInspector = () => [
    X("InspectorHeader", { hue: "copper", icon: SP.icon, title: SP.label, subtitle: "Personnel, à l'heure" }),
    isec("Le coût", "cotisations comprises", X("FieldGrid", { columns: "1fr 1fr" }, field("De l'heure", tf(eur2(SP.rate), { align: "end", numeric: true })), field("Source", X("PopUpButton", { value: SP.status || "À estimer", fill: true })))),
    isec("Les heures", "par mois", X("FieldGrid", { columns: "repeat(6, 1fr)" }, ...SP.hours.map((h, i) => field(mon(i), tf(h ? String(h) : "", { align: "end", numeric: true, ...(i === 6 ? { focused: true } : {}) })))),
      T("div", { style: { marginTop: 12 } }, X("Lines", {}, X("Line", { label: "Sur l'année", detail: `${sumOf(SP.hours)} h`, value: eur(sumOf(SP.hours) * SP.rate), total: true })))),
    note(SP.note),
  ];
  const chargeInspector = () => [
      X("InspectorHeader", { hue: "slate", icon: SEL.icon, title: SEL.label, subtitle: "Charge de chaque mois" }),
      isec("Le montant", "par mois", X("FieldGrid", { columns: "1fr 1fr" }, field("Basse", tf(eur(SEL.low), { align: "end", numeric: true })), field("Haute", tf(eur(SEL.high), { align: "end", numeric: true }))),
        T("div", { style: { marginTop: 12 } }, X("FieldGrid", { columns: "1fr 1fr" }, field("Retenu", tf(eur(SEL.kept), { align: "end", numeric: true, focused: true })), field("Source", X("PopUpButton", { value: SEL.status, fill: true }))))),
      // a dated change: from a month on, the charge takes another amount; added here, read again in "Sur 3 ans"
      isec("Dans le temps", "si le montant change", ...(FC && SEL.label === FC.label ? [
        T("div", { style: { display: "grid", gridTemplateColumns: "1fr 1fr auto", gap: 8, alignItems: "end" } },
          field("À partir de", X("PopUpButton", { value: `févr. ${Y + FC.year - 1}`, fill: true })),
          field("Montant", tf(eur(FC.to), { align: "end", numeric: true })),
          X("IconButton", { icon: "trash-2", label: "Retirer ce changement" })),
        T("p", { className: "pa-isec-text" }, `${eur(FC.from)} jusque-là, ${FC.text}.`)] : []),
        T("div", { style: { marginTop: 10 } }, B("Ajouter un changement", { size: "small", icon: "plus" }))),
      note(SEL.note),
    ];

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
    ],
    inspector: [
      X("InspectorHeader", { hue: HUE[SI[0]] || "slate", icon: SI[1], title: SI[2], subtitle: SI[0] }),
      isec("Le montant", "", X("FieldGrid", { columns: "1fr 1fr" }, field("Basse", tf(eur(SI[3]), { align: "end", numeric: true })), field("Haute", tf(eur(SI[4]), { align: "end", numeric: true }))),
        T("div", { style: { marginTop: 12 } }, X("FieldGrid", { columns: "1fr 1fr" }, field("Retenu", tf(eur(SI[5]), { align: "end", numeric: true, focused: true })), field("Source", X("PopUpButton", { value: SI[6], fill: true }))))),
      isec("Amortissement", "", X("FieldGrid", { columns: "1fr 1fr" }, field("Sur", tf(`${SI[7]} ans`, { align: "end", numeric: true })), field("Par an", T("div", { className: "pa-num", style: { height: 28, display: "flex", alignItems: "center", fontWeight: 600 } }, eur(SI[5] / SI[7])))),
        T("p", { className: "pa-isec-text" }, "Compté dans le résultat, pas dans la trésorerie. Laisse vide pour ne pas l'amortir.")),
      note(EX.investNote),
    ] });

  // ---------- 7. the financing ----------
  const SL = LOANS[EX.loanSelected ?? LOANS.length - 1];
  const START_LEFT = EX.own + LOAN_SUM - NEEDS;
  const scrFinancing = () => screen({ side: side("fin"),
    toolbar: bar("Financement", `${eur(NEEDS)} de besoins au départ`, ...tools()),
    content: [
      sec("Ce qui le paie", "apport, prêts et aides", X("List", {},
        X("ListRow", { hue: "green", icon: "user", title: "Apport", subtitle: EX.ownDetail || "le tien" }, tnum(eur(EX.own), { style: { fontWeight: 600 } })),
        ...LOANS.map((l) => X("ListRow", { hue: "blue", icon: l.L.icon, title: l.L.label, subtitle: loanDetail(l), ...(l === SL ? { selected: true } : {}) }, tnum(eur(l.L.amount), { style: { fontWeight: 600 } }))),
        ...GRANTS.map((g) => X("ListRow", { hue: "lavender", icon: g.icon, title: g.label, subtitle: `versée en ${MONTH[g.month]}, rien à rembourser` }, tnum(eur(g.amount), { style: { fontWeight: 600 } }))),
        X("ListAddRow", { icon: "plus" }, "Ajouter un prêt ou une aide"))),
      sec("Au départ", "", X("Panel", {}, X("Lines", {},
        X("Line", { label: "Apport et prêts", value: eur(EX.own + LOAN_SUM) }),
        X("Line", { label: "Investissements", detail: "ceux retenus", value: neg(INV_KEPT) }),
        X("Line", { label: "Démarrage", detail: EX.start.map((s) => s[0].toLowerCase()).join(", "), value: neg(Y1.startCash) }),
        X("Line", { label: "Reste sur le compte au départ", value: eur(START_LEFT), total: true, ...(START_LEFT < 0 ? { valueTone: "bad" } : {}) }),
        ...GRANTS.map((g) => X("Line", { label: g.label, detail: `versée en ${MONTH[g.month]}`, value: "+ " + eur(g.amount) }))))),
    ],
    inspector: SL ? [
      X("InspectorHeader", { hue: "blue", icon: SL.L.icon, title: SL.L.label, subtitle: SL.L.rate ? "Prêt avec intérêts" : "Prêt sans intérêt" }),
      isec("Le prêt", "", X("FieldGrid", { columns: "1fr 1fr" }, field("Montant", tf(eur(SL.L.amount), { align: "end", numeric: true })), field("Taux", tf(pct0(SL.L.rate), { align: "end", numeric: true }))),
        T("div", { style: { marginTop: 12 } }, X("FieldGrid", { columns: "1fr 1fr" }, field("Durée", tf(`${SL.L.months} mois`, { align: "end", numeric: true })), field("Différé", tf(`${SL.L.defer || 0} mois`, { align: "end", numeric: true, focused: true }))))),
      isec("Ce qu'il coûte", "", X("Lines", {},
        X("Line", { label: "Par mois", detail: `dès ${firstDue(SL)}`, value: eur2(SL.payment) }),
        X("Line", { label: "Intérêts sur la durée", value: eur(sumOf(SL.months.map((m) => m.interest))) })),
        T("p", { className: "pa-isec-text" }, "Le capital remboursé sort du compte sans être une charge ; seuls les intérêts entrent dans le résultat.")),
      note(SL.L.note),
    ] : [isec("Un prêt ou une aide", "", T("p", { className: "pa-isec-text" }, "Un emprunt bancaire, un prêt d'honneur ou une aide à la création s'ajoute ici, avec son montant, son taux, sa durée et son différé."))] });

  // ---------- 8. the cash plan ----------
  const scrCash = () => screen({ side: side("treso"),
    toolbar: bar(`Trésorerie ${Y}`, "Ce qui reste sur le compte à chaque fin de mois", ...tools()),
    content: [
      X("Callout", { ...(LOW.close < 0 ? {} : { tone: "info" }), title: LOW.close < 0 ? `Sous zéro fin ${MONTH[LOW.i]}` : `Au plus bas fin ${MONTH[LOW.i]} : ${eur(LOW.close)}` },
        T("p", {}, LOW.close < 0 ? `Au plus bas, ${eur(LOW.close)}. Les mois d'hiver ne couvrent pas tes ${eur(EX.pay)} de prélèvement.` : `Les mois d'hiver ne couvrent pas tes ${eur(EX.pay)} de prélèvement ; l'été les rattrape.`)),
      sec("Mois par mois", "en euros", yTable("Le compte", [
        yRow("Début du mois", "", col("open"), { redBelow: true }),
        yRow("Démarrage", LOANS.length ? "apport, prêts, achats" : "apport, achats", col("startFlows")),
        ...(GRANTS.length ? [yRow("Aides", "", col("grant"))] : []),
        yRow("Ventes encaissées", "", col("cashIn")),
        yRow("Coûts variables", "", col("variable").map((v) => -v)),
        ...(STAFF1 ? [yRow("Personnel", "", col("staff").map((v) => -v))] : []),
        yRow("Charges payées", "", Y1.rows.map((r) => -(r.fixed + r.yearlyPaid))),
        yRow("Cotisations", "", col("contrib").map((v) => -v)),
        ...(LOANS.length ? [yRow("Prêts", "échéances", Y1.rows.map((r) => -(r.interest + r.capital)))] : []),
        yRow("Tes prélèvements", "", col("draw").map((v) => -v)),
        yRow("Fin du mois", "", col("close"), { total: true, redBelow: true }),
      ])),
    ],
    inspector: null });

  // ---------- 9. three years ----------
  const YEARS = [[String(Y), Y1], [String(Y + 1), Y2], [String(Y + 2), Y3]];
  const y3Row = (lab, f, opts = {}) => ({ cells: [{ text: lab }, ...YEARS.map(([, y]) => (opts.figure ? { figure: eur(f(y)), tone: f(y) >= EX.pay ? "good" : "warn" } : { text: eur(f(y)), ...(opts.red && f(y) < 0 ? { tone: "bad" } : {}) }))] });
  const threeTable = (all) => X("Table", { columns: ["", ...YEARS.map(([y]) => ({ label: y, align: "end" }))],
    rows: all ? [
      y3Row("Chiffre d'affaires", (y) => y.sum("ca")),
      y3Row("Coûts variables", (y) => -y.sum("variable")),
      ...(STAFF1 ? [y3Row("Personnel", (y) => -y.sum("staff"))] : []),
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
      sec("Ce que tu fais évoluer", "", X("Panel", {}, X("FieldGrid", { columns: "180px 180px 1fr" },
        field(`Ventes ${Y + 1}, sur ${Y}`, tf(EX.growth[0][0], { align: "end", numeric: true, focused: true, width: 96 })),
        field(`Ventes ${Y + 2}, sur ${Y + 1}`, tf(EX.growth[1][0], { align: "end", numeric: true, width: 96 })),
        field("Charges datées", T("div", { style: { minHeight: 28, display: "flex", alignItems: "center", fontSize: 13 } }, FC ? `${FC.label} à ${eur(FC.to)} dès févr. ${Y + FC.year - 1}` : "aucune"), "se changent dans Charges")))),
      sec("Année par année", "en euros", threeTable(true)),
    ],
    inspector: null });

  // ---------- 10. a scenario ----------
  const cmp = (lab, a, b, better = 1) => { const d = b - a; return { cells: [{ text: lab }, { text: eur(a) }, { text: eur(b) }, { text: Math.round(d) === 0 ? "aucun" : (d > 0 ? "+ " : "− ") + eur(Math.abs(d)), tone: Math.round(d) === 0 ? "muted" : d * better > 0 ? "good" : "bad" }] }; };
  const PRM = PR.sum("net") / 12;
  const changes = [
    ...(EX.prudent.f !== 1 ? [X("ListRow", { hue: EX.sales[0].hue, icon: "trending-up", title: "Toutes les ventes", subtitle: "clients, volumes, participants" }, X("Change", { before: "100 %", after: pct(EX.prudent.f, 0), tone: EX.prudent.f > 1 ? "good" : "bad" }), X("IconButton", { icon: "trash-2", label: "Retirer ce changement" }))] : []),
    ...Object.entries(EX.prudent.amounts || {}).map(([k, v]) => { const s = EX.sales.find((x) => x.key === k); return X("ListRow", { hue: s.hue, icon: s.icon, title: s.name, subtitle: "montant sur l'année" }, X("Change", { before: eur(s.year), after: eur(v), tone: v > s.year ? "good" : "bad" }), X("IconButton", { icon: "trash-2", label: "Retirer ce changement" })); }),
  ];
  const scrScenario = (over) => screen({ side: side("scen"), over,
    toolbar: bar("Scénarios", `${SCS.length} scénario${SCS.length > 1 ? "s" : ""} à côté de la base`, X("Segmented", { items: ["Base", ...SCS.map((sc) => sc.name)], selected: 1, label: "Scénario" }), X("ToolbarSeparator"), B("Nouveau scénario", { icon: "plus" })),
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

  // ---------- 11. the export ----------
  const box = (on) => T("span", { style: { width: 16, height: 16, flex: "none", borderRadius: 4, display: "flex", alignItems: "center", justifyContent: "center", ...(on ? { background: "var(--accent)", color: "var(--on-accent)" } : { border: "1px solid var(--line-strong)", background: "var(--surface)" }) } }, on ? X("Icon", { name: "check", size: 12, strokeWidth: 3 }) : null);
  const check = (on, text, sub) => T("div", { style: { display: "flex", alignItems: "flex-start", gap: 10, padding: "6px 0" } }, T("span", { style: { paddingTop: 1 } }, box(on)), T("div", { className: "pa-row-text" }, T("b", { style: { fontWeight: 500 } }, text), sub ? T("small", {}, sub) : null));
  const headPart = () => X("SheetPart", { divided: true, label: "L'en-tête" }, T("div", { style: { display: "flex", alignItems: "center", gap: 12 } },
    logo(36), T("div", { className: "pa-row-text", style: { flex: 1 } }, T("b", { style: { fontWeight: 500 } }, EX.venue), T("small", {}, "Le logo et la couleur de ta fiche Établissement")),
    T("span", { style: { width: 22, height: 22, borderRadius: 6, background: (EX.brand || {}).color || "#5b2350" } }), B("Changer…", { size: "small" })));
  const proposed = () => {
    const P1 = PJ.activity ? PJ.activity[0].toUpperCase() + PJ.activity.slice(1) : EX.venue;
    return `${P1}${PJ.place ? `, dans ${PJ.place.replace(/, exemple$/, "")}` : ""}${PJ.opening ? `, ouverture en ${PJ.opening}` : ""}. ${EX.sales.length} façons de vendre, dont ${lower(EX.sales.slice().sort((a, b) => Y1.sale(b.key) - Y1.sale(a.key))[0].name)} pour ${pct(Math.max(...EX.sales.map((x) => Y1.sale(x.key))) / CA1, 0)} du chiffre d'affaires. ${eur(CA1)} la première année, ${pct(MEASURED / CA1, 0)} mesurés sur l'an passé ; une rémunération de ${eur(NETM)} par mois, ${eur(P[2].net / 12)} la troisième année.`;
  };
  // The four facts of the project under "Ta présentation" (choice 23 of "The choices of the tickets of M4", gap
  // G-27.16-2), validated by Bram on 2026-12-23: what page 2 of the dossier sets beside the text, each a short line, optional. A label
  // on the left and its field, as page 2 lists them; the opening's field narrower. Empty, a field says what
  // to give, or for the activity and the opening what the dossier writes without it, as page 2 does.
  const factsOf = (filled) => {
    const row = (label, value, placeholder, width) => [T("span", { style: { fontSize: 13, color: "var(--muted)", whiteSpace: "nowrap" } }, label),
      T("div", { style: { minWidth: 0, ...(width ? { width } : {}) } }, tf(filled ? value : "", { placeholder, label }))];
    return T("div", { style: { display: "grid", gridTemplateColumns: "auto minmax(0, 1fr)", alignItems: "center", gap: "8px 14px", marginTop: 14 } },
      ...row("Activité", PJ.activity, EX.sales.map((s) => lower(s.name)).join(", ")),
      ...row("Lieu", PJ.place, "Où, en quelques mots : un local, un quartier, un marché"),
      ...row("Ouverture", PJ.opening, `${MONTH[EX.days.findIndex((d) => d)]} ${Y}`, 180),
      ...row("Statut", PJ.status, "Ta forme juridique et ton régime"));
  };
  // facts: undefined as validated; "top" or "foot" the sheet with the facts, no higher than the window under
  // the toolbar, a margin from its edge, what it holds scrolled under its head to its top or its foot, as the
  // application's sheet does (acceptance of 0.3.0-rc.2, CPT-26); "empty" at its top, every field empty.
  const exportSheet = (pdf, ai, inc, facts) => X("Sheet", { x: 466, width: 540, icon: "download", title: "Exporter le prévisionnel", text: pdf ? "Un dossier PDF en A4 paysage, pour une banque, une mairie ou un partenaire : les chiffres et les hypothèses écrites." : "Un classeur Excel, une feuille par partie, pour ton comptable." },
    // scrolled to its foot, what it holds passes under the head 20 points below its text
    ...(facts ? [...(facts === "foot" ? [T("div", { style: { height: 20 } })] : []),
      T("div", { style: { maxHeight: 800 - 60 - 16 - 24 - 70 - 24 - (facts === "foot" ? 20 : 0), overflow: "hidden", display: "flex", flexDirection: "column", justifyContent: facts === "foot" ? "flex-end" : "flex-start", margin: "0 -24px", padding: "0 24px" } },
        T("div", { style: { flex: "none" } }, ...exportParts(pdf, ai, inc, facts)))] : exportParts(pdf, ai, inc)));
  const exportParts = (pdf, ai, inc, facts) => [
    X("SheetPart", {}, X("Segmented", { items: ["Classeur Excel", "Dossier PDF"], selected: pdf ? 1 : 0, label: "Format" })),
    ...(inc ? [X("SheetPart", {}, X("Callout", { tone: "warn", compact: true, title: "Un coût manque" }, T("div", { style: { display: "flex", alignItems: "center", gap: 12 } },
      T("p", { style: { flex: 1 } }, `${up(INC.the)} sont comptées sans ${INC.theArticle}, qui n'a pas de prix. ${pdf ? "Le dossier" : "Le classeur"} le dit en note de ${pdf ? "la couverture" : "la synthèse"} et de chaque chiffre qu'il touche.`), B("Donner un prix", { size: "small" }))))] : []),
    ...(pdf ? [headPart()] : []),
    // ai: true for the proposal drawn, or a part of the sheet in its place (screens-ia-missing.mjs)
    ...(pdf && ai ? [ai.k ? ai : X("SheetPart", { divided: true, label: "Ta présentation" },
      T("div", { style: { padding: "10px 12px", borderRadius: 8, background: "var(--hue-lavender-soft, var(--surface-sunken))", border: "1px solid var(--line)", display: "flex", flexDirection: "column", gap: 8 } },
        T("div", { style: { display: "flex", alignItems: "center", gap: 6, fontSize: 12, fontWeight: 600 } }, X("Icon", { name: "sparkles", size: 14 }), "Proposition, à relire"),
        T("div", { style: { fontSize: 13, lineHeight: 1.5 } }, proposed()),
        T("div", { style: { display: "flex", gap: 8 } }, B("Utiliser ce texte", { size: "small", variant: "primary" }), B("Une autre", { size: "small" }), B("Garder le mien", { size: "small" }))),
      X("Text", { tone: "muted", size: "small" }, "Écrite d'après ta fiche Établissement et tes hypothèses ; ses chiffres viennent de Comptoir. Part chez Anthropic : ce résumé, pas tes recettes. Moins d'un centime."))] : []),
    ...(pdf && !ai ? [X("SheetPart", { divided: true, label: "Ta présentation" }, T("div", { style: { minHeight: 64, padding: "8px 10px", border: "1px solid var(--line-strong)", borderRadius: 8, background: "var(--surface)", fontSize: 13, color: (EX.project || {}).text ? "var(--fg)" : "var(--muted)" } }, (EX.project || {}).text ? EX.project.text[0] : "Ce que tu fais, pour qui, où, et pourquoi ça marchera."), T("div", { style: { display: "flex", alignItems: "center", gap: 10 } }, X("Text", { tone: "muted", size: "small" }, "Reprise en page 2 du dossier."), T("span", { style: { flex: 1 } }), B("Proposer un texte", { size: "small", icon: "sparkles" })), ...(facts ? [factsOf(facts !== "empty")] : []))] : []),
    pdf && ai ? X("SheetPart", { divided: true, label: "Les pages" }, T("div", { style: { display: "flex", alignItems: "center", gap: 10 } }, X("Text", {}, `Les ${PAGES} pages`), T("span", { style: { flex: 1 } }), B("Choisir…", { size: "small" }))) :
    pdf ? X("SheetPart", { divided: true, label: "Les pages" }, T("div", { style: { display: "grid", gridTemplateColumns: "1fr 1fr", columnGap: 16 } },
      check(true, "Couverture", "les chiffres clés"), check(true, "Le projet", "ta présentation"),
      check(true, "Les ventes", "une par une, puis mois par mois"), check(true, "Hypothèses", "écrites, avec leurs sources"),
      check(true, "Les charges", "fourchettes et sources"), check(true, "Compte de résultat et seuil", "3 ans"),
      check(true, "Plan de trésorerie", `les 12 mois de ${Y}`), check(true, "Financement", "plan, investissements, prêts"),
      check(true, "Scénarios et sensibilité", `base, ${SCS.map((sc) => lower(sc.name)).join(", ")}, ventes ± 10 et 20 %`))) :
    X("SheetPart", { divided: true, label: "Les parties" }, T("div", { style: { display: "grid", gridTemplateColumns: "1fr 1fr", columnGap: 16 } },
      check(true, "Synthèse"), check(true, "Hypothèses et leurs notes", "ventes, calendrier, charges"),
      check(true, "Compte de résultat", "3 ans"), check(true, "Plan de trésorerie", `les 12 mois de ${Y}`),
      check(true, "Plan de financement", "3 ans"), check(true, "Seuil de rentabilité"),
      check(true, "Investissements et amortissements"), check(true, "Prêts", "les échéanciers"),
      check(false, "Coûts complets des recettes", "le détail de chaque recette"))),
    ...(pdf ? [] : [X("SheetPart", { divided: true, label: "Les scénarios" }, T("div", { style: { display: "grid", gridTemplateColumns: "1fr 1fr", columnGap: 16 } }, check(true, "Base"), ...SCS.map((sc) => check(true, sc.name))))]),
    X("Actions", {}, B("Annuler"), B("Exporter…", { variant: "primary" }))];
  const scrExport = (pdf, ai, inc, facts) => screen({ side: side("ans"), over: exportSheet(pdf, ai, inc, facts), toolbar: threeBar(), content: [sec("Année par année", "en euros", threeTable(false))], inspector: null });

  // ---------- 12. the exported workbook, sheet by sheet ----------
  // A spreadsheet drawn plainly, as the file opens: the column letters, the row numbers, the tabs of the sheets.
  const FILE = `Prévisionnel ${Y}, ${EX.venue}.xlsx`;
  const TABS = ["Synthèse", "Hypothèses", "Compte de résultat", `Trésorerie ${EX.year}`, `Trésorerie ${EX.year + 1}`, `Trésorerie ${EX.year + 2}`, "Plan de financement", "Seuil", "Investissements", "Prêts"];
  const fx = (v) => (typeof v === "number" ? (Math.round(v) === 0 ? "–" : (Math.round(v) < 0 ? "−" : "") + n0(v)) : v);
  const LETTERS = "ABCDEFGHIJKLMNOP";
  // rows: [kind, ...cells]; kind: title, sub, head, row, total, section, note, gap
  // Drawn as a designed workbook: no gridlines in the sheet, only the rules of its tables; a band for the head, a tinted total,
  // the figures right-aligned under a right-aligned head; what is typed (the hypotheses) in blue, what is computed in black,
  // as finance sheets do; a figure that tells of trouble under zero in red with its minus sign; text that has room spills over.
  const xl = (tab, widths, rows, cell = "A1", formula = "", opts = {}) => {
    const grid = "40px " + widths.map((w) => w + "px").join(" ") + " 1fr";
    const INKX = "#3d2338", RULE = "#ebe6ea";
    const isFig = (v) => typeof v === "number" || /^[−–+]? ?[\d ]*\d(,\d+)?( %| €| ans)?$|^–$/.test(String(v));
    const figCol = widths.map((_, j) => j > 0 && rows.some(([k, ...c]) => (k === "row" || k === "total") && c[j] !== undefined && c[j] !== "" && isFig(c[j])));
    const lineStyle = (kind) => ({ title: { fontWeight: 700, fontSize: 17, color: INKX }, sub: { color: "#6b6670" },
      head: { background: "#efe7ec", fontWeight: 700, color: INKX, borderBottom: `1.5px solid ${INKX}` },
      section: { fontWeight: 700, color: INKX, background: "#f8f4f7", borderBottom: `1px solid ${RULE}` },
      row: { borderBottom: `1px solid ${RULE}` }, total: { fontWeight: 700, background: "#f8f4f7", borderTop: `1px solid ${INKX}`, borderBottom: `1px solid ${RULE}` },
      note: { color: "#6b6670", fontStyle: "italic" } }[kind] || {});
    const cellEl = (v, j, kind, r, cells) => {
      const spill = !isFig(v) && cells.slice(j + 1).every((c) => c === undefined || c === null || c === "");
      const watch = typeof v === "number" && Math.round(v) < 0 && (WATCH.has(cells[0]) || (opts.watchCols || []).includes(j));
      return T("div", { style: { padding: "0 8px", height: 22, lineHeight: "22px", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis",
        textAlign: j > 0 && (figCol[j] && (kind === "head" || isFig(v))) ? "right" : "left", fontVariantNumeric: "tabular-nums", ...lineStyle(kind),
        ...(kind === "row" && (opts.inputs || []).includes(j) && v !== "" && v !== undefined ? { color: "#1f4fb4" } : {}),
        ...(watch ? { color: BAD } : {}),
        ...(spill && v ? { overflow: "visible", textOverflow: "clip", position: "relative", zIndex: 1 } : {}),
        ...(r === 0 && j === 0 ? { outline: "2px solid #1d7a46", outlineOffset: -2 } : {}) } }, v === undefined || v === null ? "" : fx(v)); };
    const body = rows.map((r, i) => {
      const [kind, ...cells] = r;
      const full = widths.map((_, j) => cells[j]);
      return [T("div", { style: { background: "#f3f2f4", color: "#7a7680", fontSize: 11, textAlign: "center", height: 22, lineHeight: "22px", borderRight: "1px solid #d5d3d7" } }, String(i + 1)), ...full.map((v, j) => cellEl(v, j, kind, i, full)), T("div")];
    }).flat();
    const filler = Array.from({ length: Math.max(0, 30 - rows.length) }, (_, k) => [T("div", { style: { background: "#f3f2f4", color: "#7a7680", fontSize: 11, textAlign: "center", height: 22, lineHeight: "22px", borderRight: "1px solid #d5d3d7" } }, String(rows.length + k + 1)), ...widths.map(() => T("div", { style: { height: 22 } })), T("div")]).flat();
    return T("div", { className: "pa", style: { width: 1280, height: 800, background: "#fff", display: "flex", flexDirection: "column", fontSize: 12.5, color: "#1f1b22", overflow: "hidden", fontFamily: "-apple-system, BlinkMacSystemFont, 'Helvetica Neue', sans-serif" } },
      T("div", { style: { height: 38, flex: "none", display: "flex", alignItems: "center", padding: "0 14px", gap: 8, background: "#ecebee", borderBottom: "1px solid #d5d3d7" } },
        ...["#ff5f57", "#febc2e", "#28c840"].map((c) => T("i", { style: { width: 12, height: 12, borderRadius: 6, background: c } })),
        T("span", { style: { flex: 1, textAlign: "center", fontWeight: 600, color: "#3a363d" } }, FILE), T("span", { style: { width: 52 } })),
      T("div", { style: { height: 30, flex: "none", display: "flex", alignItems: "center", gap: 10, padding: "0 10px", borderBottom: "1px solid #d5d3d7", color: "#3a363d" } },
        T("span", { style: { width: 60, padding: "2px 6px", border: "1px solid #d5d3d7", borderRadius: 4, background: "#fff" } }, cell),
        T("i", { style: { fontStyle: "italic", color: "#7a7680" } }, "fx"), T("span", {}, formula || (rows[0] ? String(rows[0][1]) : ""))),
      T("div", { style: { flex: 1, overflow: "hidden" } },
        T("div", { style: { display: "grid", gridTemplateColumns: grid } },
          T("div", { style: { background: "#f3f2f4", height: 22, borderRight: "1px solid #d5d3d7", borderBottom: "1px solid #d5d3d7" } }),
          ...widths.map((_, j) => T("div", { style: { background: "#f3f2f4", color: "#7a7680", fontSize: 11, textAlign: "center", height: 22, lineHeight: "22px", borderRight: "1px solid #d5d3d7", borderBottom: "1px solid #d5d3d7" } }, LETTERS[j])),
          T("div", { style: { background: "#f3f2f4", borderBottom: "1px solid #d5d3d7" } }),
          ...body, ...filler)),
      T("div", { style: { height: 30, flex: "none", display: "flex", alignItems: "stretch", gap: 2, padding: "0 10px", background: "#f3f2f4", borderTop: "1px solid #d5d3d7", fontSize: 12 } },
        ...TABS.map((t) => T("span", { style: { display: "flex", alignItems: "center", padding: "0 12px", ...(t === tab ? { background: "#fff", fontWeight: 700, color: "#3d2338", borderBottom: "2px solid #3d2338" } : { color: "#5a5660" }) } }, t))));
  };

  // the yearly figures, in the order of an income statement
  const isTax = (y) => y[3] === "tax";
  const per = (y) => {
    const months = y.rows.length;
    const taxes = sumOf(EX.yearly.filter(isTax).map((t) => t[1]));
    const external = y.sum("fixed") + y.sum("yearly") - taxes + y.sum("start") + y.sum("fees");
    const caf = y.sum("result") - y.sum("contrib") + y.sum("amort");
    return { ca: y.sum("ca"), mat: y.sum("mat"), external, staff: y.sum("staff"), taxes, contrib: y.sum("contrib"), amort: y.sum("amort"), interest: y.sum("interest"), result: y.sum("result"), net: y.sum("net"), caf, capital: y.sum("capital"), draw: y.sum("draw"), close: y.close, months };
  };
  const P = [per(Y1), per(Y2), per(Y3)];
  const yrs = [String(Y), String(Y + 1), String(Y + 2)];
  const share = (v, i) => pct(v / P[i].ca, 1);

  const xSummary = () => xl("Synthèse", [300, 130, 130, 130, 320], [
    ["title", `Prévisionnel ${Y} à ${Y + 2}, ${EX.venue}`],
    ["sub", `Établi ${EX.asOf.replace("au ", "le ")}, scénario de base. Sans TVA (franchise en base).`],
    ["gap"],
    ["head", "En bref", ...yrs, "Lecture"],
    ["row", "Chiffre d'affaires", ...P.map((p) => p.ca), `${EX.sales.length} ventes, ${OPENM} mois ouverts la première année`],
    ["row", "Résultat après cotisations", ...P.map((p) => p.net), "la rémunération de l'exploitant"],
    ["row", "Par mois", ...P.map((p) => p.net / 12), `objectif ${eur(EX.pay)} net`],
    ["row", "Capacité d'autofinancement", ...P.map((p) => p.caf), "résultat et amortissements"],
    ["row", "Trésorerie en fin d'année", ...P.map((p) => p.close), ""],
    ["gap"],
    ["head", "Le démarrage", "Montant", "", "", ""],
    ["row", "Investissements", INV_KEPT],
    ["row", "Dépôt, stock, frais de création", Y1.startCash],
    ["row", "Apport", EX.own],
    ...(LOANS.length ? LOANS.map((l) => ["row", l.L.label, l.L.amount, "", "", loanDetail(l)]) : [["row", "Emprunt", 0]]),
    ...GRANTS.map((g) => ["row", g.label, g.amount, "", "", `versée en ${MONTH[g.month]}`]),
    ["gap"],
    ["head", "Seuil de rentabilité", String(Y), "", "", ""],
    ["row", "Sans rémunération", BE0, "", "", "chiffre d'affaires sur l'année"],
    ["row", `Avec ${eur(EX.pay)} de rémunération par mois`, BEPAY],
    ["gap"],
    ["head", "Les scénarios", "Base", ...SCS.map((sc) => sc.name), ...Array(Math.max(0, 3 - SCS.length)).fill("")],
    ["row", "Chiffre d'affaires", CA1, ...SCS.map((sc) => sc.Y.sum("ca"))],
    ["row", "Résultat après cotisations", NET1, ...SCS.map((sc) => sc.Y.sum("net"))],
    ["row", "Trésorerie au plus bas", LOW.close, ...SCS.map((sc) => sc.low.close)],
  ]);

  const hyp = [];
  for (const s of EX.sales) {
    hyp.push(["section", s.name, "", "", s.source || "", KIND[s.kind]]);
    if (s.kind === "freq") hyp.push(["row", "Clients par jour, hiver", s.freq.h, "clients", "", s.note || ""], ["row", "Clients par jour, été", s.freq.e, "clients"], ["row", "Panier moyen", eur2(s.basket), "par client"], ["row", "Coût du panier", eur2(s.cost), "d'après les recettes"]);
    if (s.kind === "volumes") hyp.push(["row", `${s.unit[0].toUpperCase() + s.unit.slice(1)}s par mois`, Math.max(...s.perMonth), "", "", s.note || ""], ...(s.mode === "amount" ? [["row", `Montant par ${s.unit}`, eur(s.perUnit), "", "", ""], ["row", "Coûts variables", pct(s.ratio, 0), "du montant"]] : s.pieces.map((p) => ["row", p[0], p[1], `pièces à ${eur2(p[2])}`])));
    if (s.kind === "amount") hyp.push(["row", "Montant sur l'année", eur(s.year), "réparti par mois", "", [s.last ? `${eur(s.last.amount)} en ${Y - 1}` : "", s.note || ""].filter(Boolean).join(". ")], ["row", "Coûts variables", pct(s.ratio, 0), "du montant"]);
    if (s.kind === "meet") hyp.push(["row", "Prix par personne", eur2(s.price), ""], ["row", "Participants, hiver et été", `${s.people.h} et ${s.people.e}`, "par date"], ["row", "Dates", sumOf(s.dates), "sur l'année"]);
  }
  const xHyp = () => xl("Hypothèses", [270, 110, 200, 100, 340], [
    ["title", "Hypothèses"],
    ["sub", "Chaque valeur avec sa source (mesuré, contrat, devis, sondage, estimé) et sa note."],
    ["head", "Hypothèse", "Valeur", "Unité", "Source", "Note"],
    ["section", "Calendrier"], ["row", "Jours ouverts", OPEN, "jours", "", closedText],
    ...hyp,
    ["section", "Charges"],
    ...EX.fixed.map((r) => ["row", r.label, eur(r.kept), r.low === r.high ? "par mois" : `par mois, de ${n0(r.low)} à ${eur(r.high)}`, r.status, r.note || ""]),
    ...STAFF.map((p) => ["row", p.label, eur2(p.rate), `de l'heure, ${sumOf(p.hours)} h sur l'année`, p.status || "", p.note || ""]),
    ...HELPERS.map((s) => ["row", s.helper.label, eur(s.helper.cost), "par date", "", s.helper.text]),
    ...EX.shares.map((sh) => ["row", sh.label, pct0(sh.rate), sh.on === "all" ? "de toutes les ventes" : "de certaines ventes", "", sh.note || ""]),
    ["section", "L'exploitant"], ["row", "Cotisations", pct0(EX.contrib), "du chiffre d'affaires", "", "le taux donné"], ["row", "Rémunération visée", eur(EX.pay), "net par mois"],
  ], "E6", (EX.sales[0].source || ""), { inputs: [1] });

  const xIncome = () => xl("Compte de résultat", [300, 110, 70, 110, 70, 110, 70], [
    ["title", "Compte de résultat"],
    ["sub", "En euros, sans TVA. Les années 2 et 3 : " + EX.growth.map((g) => g[0]).join(" puis ") + " de ventes, chaque année sur la précédente."],
    ["head", "", yrs[0], "%", yrs[1], "%", yrs[2], "%"],
    ...EX.sales.map((s) => ["row", s.name, ...[Y1, Y2, Y3].flatMap((y, i) => [y.sale(s.key), share(y.sale(s.key), i)])]),
    ["total", "Chiffre d'affaires", ...P.flatMap((p) => [p.ca, "100 %"])],
    ["row", "Achats consommés", ...P.flatMap((p, i) => [-p.mat, share(p.mat, i)])],
    ["total", "Marge brute", ...P.flatMap((p, i) => [p.ca - p.mat, share(p.ca - p.mat, i)])],
    ["row", "Charges externes", ...P.flatMap((p, i) => [-p.external, share(p.external, i)])],
    ["row", "Impôts et taxes", ...P.flatMap((p, i) => [-p.taxes, share(p.taxes, i)])],
    ...(STAFF1 ? [["row", "Charges de personnel", ...P.flatMap((p, i) => [-p.staff, share(p.staff, i)])]] : []),
    ["row", "Cotisations de l'exploitant", ...P.flatMap((p, i) => [-p.contrib, share(p.contrib, i)])],
    ["total", "Excédent brut d'exploitation", ...P.flatMap((p, i) => [p.caf + p.interest, share(p.caf + p.interest, i)])],
    ["row", "Dotations aux amortissements", ...P.flatMap((p, i) => [-p.amort, share(p.amort, i)])],
    ["total", "Résultat d'exploitation", ...P.flatMap((p, i) => [p.net + p.interest, share(p.net + p.interest, i)])],
    ["row", "Charges financières", ...P.flatMap((p, i) => [-p.interest, share(p.interest, i)])],
    ["total", "Résultat de l'exercice", ...P.flatMap((p, i) => [p.net, share(p.net, i)])],
    ["gap"],
    ["row", "Capacité d'autofinancement", ...P.flatMap((p) => [p.caf, ""])],
    ["note", "Les cotisations suivent le taux donné ; l'impôt sur le revenu n'est pas compté."],
  ], "B9", "=SOMME(B4:B" + (3 + EX.sales.length) + ")");

  const cashRows = [
    ["Début du mois", (r) => r.open], ["Démarrage", (r) => r.startFlows], ...(GRANTS.length ? [["Aides", (r) => r.grant]] : []), ["Ventes encaissées", (r) => r.cashIn], ["Coûts variables", (r) => -r.variable],
    ...(STAFF1 ? [["Personnel", (r) => -r.staff]] : []), ["Charges payées", (r) => -(r.fixed + r.yearlyPaid)], ["Cotisations", (r) => -r.contrib], ...(LOANS.length ? [["Échéances des prêts", (r) => -(r.interest + r.capital)]] : []),
    ["Prélèvements", (r) => -r.draw]];
  const xCash = (y, k) => () => xl(`Trésorerie ${Y + k}`, [170, ...MONTHS.map(() => 70), 84], [
    ["title", `Plan de trésorerie ${Y + k}`],
    ["sub", k ? `En euros, mois par mois. Le compte part de la fin ${Y + k - 1} ; les ventes ${EX.growth[k - 1][0]} sur l'année d'avant.` : "En euros, mois par mois. Les charges de l'année sont payées dans leur mois."],
    ["head", "", ...MONTHS, "Total"],
    ...cashRows.map(([l, f], j) => ["row", l, ...y.rows.map(f), j === 0 ? "" : sumOf(y.rows.map(f))]),
    ["total", "Fin du mois", ...y.rows.map((r) => r.close), ""],
  ], "N" + (cashRows.length + 4), "=M" + (cashRows.length + 4));

  const cashStart = sumOf(EX.start.filter((s) => s[2] === "cash").map((s) => s[1]));
  const fin = [
    { inv: INV_KEPT, start: cashStart, cap: P[0].capital, draw: P[0].draw, own: EX.own, loans: LOANS.map((l) => l.L.amount), grant: GRANT_SUM, caf: P[0].caf },
    { inv: 0, start: 0, cap: P[1].capital, draw: P[1].draw, own: 0, loans: LOANS.map(() => 0), grant: 0, caf: P[1].caf },
    { inv: 0, start: 0, cap: P[2].capital, draw: P[2].draw, own: 0, loans: LOANS.map(() => 0), grant: 0, caf: P[2].caf },
  ];
  const need = (f) => f.inv + f.start + f.cap + f.draw, res = (f) => f.own + sumOf(f.loans) + f.grant + f.caf;
  let acc = 0;
  const closes = fin.map((f) => (acc += res(f) - need(f)));
  const xFinancing = () => xl("Plan de financement", [320, 120, 120, 120], [
    ["title", "Plan de financement"],
    ["sub", "Les besoins et ce qui les paie, année par année."],
    ["head", "Besoins", ...yrs],
    ["row", "Investissements", ...fin.map((f) => f.inv)],
    ["row", "Dépôt de garantie et stock de départ", ...fin.map((f) => f.start)],
    ["row", "Remboursement des prêts", ...fin.map((f) => f.cap)],
    ["row", "Prélèvements", ...fin.map((f) => f.draw)],
    ["total", "Total des besoins", ...fin.map(need)],
    ["gap"],
    ["head", "Ressources", ...yrs],
    ["row", "Apport", ...fin.map((f) => f.own)],
    ...(LOANS.length ? LOANS.map((l, k) => ["row", l.L.label, ...fin.map((f) => f.loans[k])]) : [["row", "Emprunt", 0, 0, 0]]),
    ...(GRANTS.length ? [["row", GRANTS.length > 1 ? "Aides" : GRANTS[0].label, ...fin.map((f) => f.grant)]] : []),
    ["row", "Capacité d'autofinancement", ...fin.map((f) => f.caf)],
    ["total", "Total des ressources", ...fin.map(res)],
    ["gap"],
    ["total", "Variation de trésorerie", ...fin.map((f) => res(f) - need(f))],
    ["row", "Trésorerie en fin d'année", ...closes],
  ], "B4", "=Investissements!C" + (EX.invest.length + 4));

  let cum = 0;
  const reach = Y1.rows.find((r) => (cum += r.ca) >= BE0);
  const xBreakEven = () => xl("Seuil", [340, 130, 380], [
    ["title", `Seuil de rentabilité ${Y}`],
    ["sub", "Le chiffre d'affaires qui couvre les charges, puis la rémunération visée."],
    ["head", "", "Montant", "Lecture"],
    ["row", "Chiffre d'affaires prévu", CA1],
    ["row", "Coûts variables", -VAR1, pct(VAR1 / CA1) + " du chiffre d'affaires"],
    ["row", "Taux de marge, cotisations déduites", pct(RATE), "ce qui reste de chaque euro vendu"],
    ["row", "Charges fixes, amortissements, intérêts", -CHARGES1],
    ["total", "Seuil sans rémunération", BE0, reach ? `atteint fin ${MONTH[reach.i]}` : "pas atteint dans l'année"],
    ["row", `Rémunération visée, ${eur(EX.pay)} par mois`, -12 * EX.pay],
    ["total", "Seuil avec la rémunération visée", BEPAY, CA1 >= BEPAY ? `dépassé de ${eur(CA1 - BEPAY)}` : `il manque ${eur(BEPAY - CA1)}`],
  ], "B8", "=B7/B6");

  const xInvest = () => xl("Investissements", [320, 100, 100, 60, 100, 100, 100, 110], [
    ["title", "Investissements et amortissements"],
    ["sub", "Le montant retenu de chaque poste, amorti en ligne droite à partir de janvier."],
    ["head", "Poste", "Basse", "Retenu", "Durée", yrs[0], yrs[1], yrs[2], "Reste à amortir"],
    ...EX.invest.map((r) => { const d = r[7] && r[5] ? r[5] / r[7] : 0; return ["row", `${r[2]} (${r[0].toLowerCase()})`, r[3], r[5], r[7] ? `${r[7]} ans` : "", d, d, d, r[5] - 3 * d]; }),
    ["total", "Total", INV_LOW, INV_KEPT, "", AMORT1, AMORT1, AMORT1, INV_KEPT - 3 * AMORT1],
  ], "F4", "=C4/5");

  const loanRows = LOANS.flatMap((l) => {
    const out = [["section", l.L.label, "", "", "", "", "", loanDetail(l)]];
    for (let yr = 0; yr * 12 < l.months.length; yr++) {
      const part = l.months.slice(yr * 12, yr * 12 + 12), n = part.filter((m) => m.capital).length;
      if (n) out.push(["row", String(Y + yr), n, sumOf(part.map((m) => m.interest + m.capital)), sumOf(part.map((m) => m.interest)), sumOf(part.map((m) => m.capital)), part[part.length - 1].left]);
    }
    out.push(["total", "Total", sumOf(out.slice(1).map((r) => r[2])), sumOf(out.slice(1).map((r) => r[3])), sumOf(out.slice(1).map((r) => r[4])), sumOf(out.slice(1).map((r) => r[5])), ""], ["gap"]);
    return out;
  });
  const xLoan = () => xl("Prêts", [160, 90, 120, 110, 110, 130, 300], [
    ["title", "Prêts"],
    ["sub", LOANS.length ? "Chaque prêt année par année : échéances, intérêts, capital et restant dû." : "Aucun prêt."],
    ["head", "Année", "Échéances", "Payé", "Intérêts", "Capital", "Restant dû", ""],
    ...loanRows,
    ...GRANTS.map((g) => ["note", `${g.label} : ${eur(g.amount)} versés en ${MONTH[g.month]} ${Y}, rien à rembourser.`]),
  ], "C6", LOANS.length ? "=12*" + eur2(LOANS[0].payment).replace(" €", "") : "");
  const SHEETS = [
    ["Previsionnel-xl-synthese", "Export, la synthèse", xSummary, "La première feuille, pour qui lit vite : les trois années, le démarrage, le seuil et les scénarios. Le nom du fichier dit l'année et l'établissement."],
    ["Previsionnel-xl-hypotheses", "Export, les hypothèses", xHyp, "Choix 10 : chaque hypothèse avec sa valeur, son unité et sa note, vente par vente. C'est la feuille que la banque questionne."],
    ["Previsionnel-xl-resultat", "Export, le compte de résultat", xIncome, "Les trois années dans la forme qu'attend un comptable : marge brute, charges externes, impôts et taxes, cotisations, excédent brut, amortissements, résultat, capacité d'autofinancement. Chaque chiffre en part du chiffre d'affaires."],
    ["Previsionnel-xl-tresorerie", "Export, le plan de trésorerie", xCash(Y1, 0), "Les douze mois de la première année, comme l'écran Trésorerie, avec un total par ligne."],
    ["Previsionnel-xl-tresorerie-2", "Export, la trésorerie de l'année 2", xCash(Y2, 1), "Une feuille par année, la même forme : les trois années mois par mois, pour la banque qui les demande."],
    ["Previsionnel-xl-financement", "Export, le plan de financement", xFinancing, "Ce qui manquait aux maquettes : les besoins (investissements, dépôt, stock, remboursement, prélèvements) et les ressources (apport, emprunt, capacité d'autofinancement) sur trois ans."],
    ["Previsionnel-xl-seuil", "Export, le seuil de rentabilité", xBreakEven, "Le calcul du seuil, ligne à ligne, et le mois où il est atteint."],
    ["Previsionnel-xl-investissements", "Export, les amortissements", xInvest, "Chaque investissement, sa durée et sa dotation de chaque année."],
    ["Previsionnel-xl-emprunt", "Export, les prêts", xLoan, "Chaque prêt année par année (l'emprunt bancaire, le prêt d'honneur et son différé) : intérêts, capital et restant dû. Les aides en note."],
  ];

  // ---------- 13. the dossier in PDF, for the bank ----------
  // A4 landscape pages, as a PDF viewer shows them: the twelve months and the three years fit across; the
  // assumptions are written out as sentences, each with its source.
  const PW = 1123, PH = 794, PAGES = 13;
  // The venue's logo and colour, from Établissement. The colour is dark enough to print as a dark grey, and
  // nothing says a thing by colour alone: a black and white print reads the same.
  const BR = EX.brand || {};
  const ACC = BR.color || "#5b2350", TINT = BR.tint || "#f4edf2", INK = "#241c27", SOFT = "#5d5563";
  const MARK = BR.mark || EX.venue.split(/\s+/).map((w) => w[0]).join("").slice(0, 2).toUpperCase();
  const logo = (size, inverse) => T("span", { style: { width: size, height: size, flex: "none", borderRadius: size / 2, display: "inline-flex", alignItems: "center", justifyContent: "center", background: inverse ? "#fff" : ACC, color: inverse ? ACC : "#fff", fontFamily: "var(--font-display)", fontWeight: 800, fontSize: size * 0.36, letterSpacing: "-0.02em" } },
    BR.icon ? X("Icon", { name: BR.icon, size: Math.round(size * 0.5) }) : MARK);
  const disp = { fontFamily: "var(--font-display)", fontWeight: 800, letterSpacing: "-0.02em", color: INK };
  const LEAD = {};
  // offset: pages added before this one by parts that went on; total: pages added in the whole dossier
  const EXTRA = { offset: 0, total: 0, lead: null };
  const page = (n, title, ...body) => T("div", { className: "pa", style: { width: 1280, height: 800, background: "#52565b", display: "flex", alignItems: "center", justifyContent: "center", overflow: "hidden" } },
    T("div", { style: { width: PW, height: PH - 20, transform: "scale(0.99)", background: "#fff", boxShadow: "0 4px 18px rgba(0,0,0,.35)", boxSizing: "border-box", padding: "34px 54px 28px", display: "flex", flexDirection: "column", color: INK, fontSize: 13.5, lineHeight: 1.5 } },
      T("div", { style: { display: "flex", alignItems: "center", gap: 10, paddingBottom: 10, marginBottom: 18, borderBottom: `2px solid ${ACC}` } },
        logo(26), T("b", { style: { fontSize: 13 } }, EX.venue), T("span", { style: { flex: 1 } }), T("span", { style: { fontSize: 12, color: SOFT } }, `Dossier prévisionnel ${Y} à ${Y + 2}`)),
      T("div", { style: { display: "flex", alignItems: "baseline", gap: 14, marginBottom: LEAD[n] && !title.endsWith("(suite)") ? 8 : 18 } }, T("span", { style: { ...disp, fontSize: 15, color: ACC } }, String(n + EXTRA.offset).padStart(2, "0")), T("span", { style: { ...disp, fontSize: 27 } }, title)),
      LEAD[n] && !title.endsWith("(suite)") ? T("div", { style: { fontSize: 16, lineHeight: 1.45, color: INK, borderLeft: `4px solid ${ACC}`, padding: "2px 0 2px 14px", marginBottom: 20, maxWidth: 860 } }, EXTRA.lead || LEAD[n]) : null,
      T("div", { style: { flex: 1, minHeight: 0, display: "flex", flexDirection: "column", gap: 18 } }, ...body),
      T("div", { style: { display: "flex", justifyContent: "space-between", fontSize: 11, color: SOFT, paddingTop: 8 } }, T("span", {}, `Établi ${EX.asOf.replace("au ", "le ")}, scénario de base, sans TVA`), T("span", {}, `${n + EXTRA.offset} sur ${PAGES + EXTRA.total}`))));
  const cellS = (j, kind) => ({ padding: "6px 10px", fontVariantNumeric: "tabular-nums", whiteSpace: "nowrap", ...(kind === "total" ? { fontWeight: 700, borderTop: `1.5px solid ${INK}` } : { borderTop: "1px solid #e6e1e5" }), ...(kind === "sub" ? { color: SOFT } : {}) });
  // rows: [kind, label, ...values]; kind: row, total, sub
  const isNum = (c) => typeof c === "number" || /^[−–+-]? ?[\d ]*\d(,\d+)?( %| €| ans)?$|^–$/.test(String(c));
  // a figure that tells of trouble when it is under zero: the cash, the result, the pay. Red with its minus sign, so it
  // still reads in black and white; a charge is negative by nature and stays black
  const WATCH = new Set(["Fin du mois", "Trésorerie au plus bas", "Trésorerie en fin d'année", "Trésorerie fin d'année", "Résultat de l'exercice", "Rémunération par mois", "Rémunération, par mois", "Par mois", "Résultat après cotisations"]);
  const BAD = "#b3261e";
  // columns sized on what they hold: a column of figures as wide as its longest figure (or the longest word of its head),
  // a short text column as wide as its text; the label, or the long text when there is one, takes what is left
  const ptab = (head, rows, oneLine) => {
    const right = head.map((_, j) => j > 0 && rows.every((r) => r[j + 1] === "" || r[j + 1] == null || isNum(r[j + 1])));
    const text = (c, j) => String(j === 0 ? c : fx(c) ?? "");
    const long = head.map((h, j) => Math.max(0, ...rows.map((r) => text(r[j + 1] ?? "", j).length)));
    const word = head.map((h) => Math.max(0, ...String(h).split(" ").map((w) => w.length)));
    const flexCols = head.map((_, j) => !right[j] && long[j] > 24);
    if (!flexCols.some(Boolean)) flexCols[0] = true;
    const natural = (j) => Math.max(long[j] * (right[j] ? 7.6 : 7), word[j] * 7.8) + 22;
    // the months, or the years, side by side share one width, so the columns stay even
    const series = (h) => MONTHS.includes(h) || /^\d{4}$/.test(String(h));
    const even = Math.max(0, ...head.map((h, j) => (series(h) ? natural(j) : 0)));
    const width = (j) => flexCols[j] ? undefined : `${Math.ceil(series(head[j]) ? even : natural(j))}px`;
    return T("table", { style: { width: "100%", borderCollapse: "collapse", tableLayout: "fixed", fontSize: 12.5 } },
    T("colgroup", {}, ...head.map((_, j) => T("col", { style: { width: width(j) } }))),
    T("thead", {}, T("tr", {}, ...head.map((h, j) => T("th", { style: { padding: "5px 10px", textAlign: right[j] ? "right" : "left", background: TINT, color: INK, fontWeight: 700, borderBottom: `1.5px solid ${ACC}` } }, h)))),
    T("tbody", {}, ...rows.map(([kind, ...cells]) => T("tr", {}, ...cells.map((c, j) => T("td", { style: { ...cellS(j, kind), textAlign: right[j] ? "right" : "left", ...(right[j] ? {} : { whiteSpace: oneLine || !flexCols[j] ? "nowrap" : "normal" }), ...(typeof c === "number" && Math.round(c) < 0 && (WATCH.has(cells[0]) || WATCH.has(head[j])) ? { color: BAD } : {}) } }, j === 0 ? c : fx(c))))))); };
  // a source: a filled tag when it is firm, an outlined one when it is estimated, so it reads in black and white too
  const chip = (src) => T("span", { style: { display: "inline-block", fontSize: 10.5, fontWeight: 700, padding: "0 7px", borderRadius: 4, marginLeft: 8, verticalAlign: "1px", ...(FIRM_SRC.includes(src) ? { background: ACC, color: "#fff", border: `1px solid ${ACC}` } : { color: ACC, border: `1px solid ${ACC}` }) } }, src);
  const kpi = (label, value, sub) => T("div", { style: { flex: 1, padding: "12px 16px", borderTop: `3px solid ${ACC}`, background: TINT } },
    T("div", { style: { fontSize: 12, color: SOFT } }, label), T("div", { style: { ...disp, fontSize: 28, margin: "2px 0" } }, value), T("div", { style: { fontSize: 12, color: SOFT } }, sub));
  const h3 = (t) => T("div", { style: { ...disp, fontSize: 16, margin: "0 0 6px" } }, t);
  const topMonth = (arr) => MONTH[arr.indexOf(Math.max(...arr))];
  const sentence = (s) => {
    const ca = eur(Y1.sale(s.key));
    if (s.kind === "freq") return `${s.freq.h} clients par jour ouvert l'hiver, ${s.freq.e} l'été, pour un panier moyen de ${eur2(s.basket)} : ${ca} sur l'année.`;
    if (s.kind === "volumes") return `${Math.max(...s.perMonth)} ${s.unit}s par mois, ${s.mode === "amount" ? `${eur2(s.perUnit)} par ${s.unit}` : `${sumOf(s.pieces.map((p) => p[1]))} pièces par ${s.unit} pour ${eur(piecesValue(s))}`} : ${ca} sur l'année.`;
    if (s.kind === "amount") return `${eur(s.year)} sur l'année${s.last ? ` (${eur(s.last.amount)} en ${Y - 1})` : ""}, surtout en ${topMonth(s.share)}.`;
    return `${sumOf(s.dates.map((d, i) => (EX.season[i] ? d : 0)))} dates, ${s.people.h === s.people.e ? `${s.people.h} personnes` : `${s.people.h} personnes l'hiver, ${s.people.e} l'été`}, à ${eur(s.price)} : ${ca} sur l'année.`;
  };
  const para = (title, text, src, nt) => T("div", { style: { breakInside: "avoid", marginBottom: 12 } }, T("b", {}, title), src ? chip(src) : null, T("div", {}, String(text).replace(/(\d) (?=[\d%€])/g, "$1\u00a0"), nt ? T("i", { style: { color: SOFT } }, ` ${nt}.`) : null));

  const pCover = () => T("div", { className: "pa", style: { width: 1280, height: 800, background: "#52565b", display: "flex", alignItems: "center", justifyContent: "center", overflow: "hidden" } },
    T("div", { style: { width: PW, height: PH - 20, transform: "scale(0.99)", background: "#fff", boxShadow: "0 4px 18px rgba(0,0,0,.35)", display: "grid", gridTemplateColumns: "400px 1fr", color: INK, fontSize: 13.5 } },
      T("div", { style: { background: ACC, color: "#fff", padding: "48px 40px 34px", display: "flex", flexDirection: "column" } },
        T("div", { style: { width: 96, height: 96, borderRadius: 48, background: "#fff", display: "flex", alignItems: "center", justifyContent: "center", color: ACC } }, BR.icon ? X("Icon", { name: BR.icon, size: 48 }) : T("span", { style: { ...disp, color: ACC, fontSize: 36 } }, MARK)),
        T("div", { style: { flex: 1 } }),
        T("div", { style: { fontSize: 13, textTransform: "uppercase", letterSpacing: "0.1em", opacity: 0.85 } }, "Dossier prévisionnel"),
        T("div", { style: { ...disp, color: "#fff", fontSize: 44, lineHeight: 1.05, margin: "10px 0 14px" } }, EX.venue),
        T("div", { style: { fontSize: 16, lineHeight: 1.45 } }, `${Y} à ${Y + 2}`, T("br"), PJ.activity ? lower(PJ.activity[0].toUpperCase() + PJ.activity.slice(1)).replace(/^./, (c) => c.toUpperCase()) : EX.sales.map((s) => lower(s.name)).join(", ")),
        T("div", { style: { fontSize: 12, marginTop: 26, opacity: 0.85 } }, `Établi ${EX.asOf.replace("au ", "le ")}`)),
      T("div", { style: { padding: "48px 48px 34px", display: "flex", flexDirection: "column", gap: 16 } },
        T("div", { style: { ...disp, fontSize: 18 } }, "L'essentiel"),
        T("div", { style: { display: "grid", gridTemplateColumns: "1fr 1fr", gap: 14 } },
          kpi(`Chiffre d'affaires ${Y}`, eur(CA1), `${EX.sales.length} ventes, ${OPEN} jours ouverts`),
          kpi("Rémunération, par mois", eur(NETM), `après cotisations, ${eur(EX.pay)} visés`),
          kpi("Besoins au départ", eur(NEEDS), `apport ${eur(EX.own)}${LOAN_SUM ? `, prêts ${eur(LOAN_SUM)}` : ""}`),
          kpi("Trésorerie au plus bas", eur(LOW.close), `fin ${MONTH[LOW.i]} ${Y}`)),
        T("div", { style: { ...disp, fontSize: 18, marginTop: 10 } }, "Sur quoi il repose"),
        T("div", { style: { display: "grid", gridTemplateColumns: "auto 1fr", gap: "6px 18px", fontSize: 14 } },
          T("b", {}, pct(MEASURED / CA1, 0)), T("span", {}, "des ventes mesurées sur l'an passé"),
          T("b", {}, pct(FIRM / FIX_ALL, 0)), T("span", {}, "des dépenses sur devis ou contrat"),
          T("b", {}, eur(BE0)), T("span", {}, `de seuil de rentabilité, ${eur(BEPAY)} avec la rémunération visée`)),
        T("div", { style: { ...disp, fontSize: 18, marginTop: 10 } }, "Sur trois ans"),
        ptab(["", ...yrs], [["row", "Chiffre d'affaires", ...P.map((p) => p.ca)], ["row", "Rémunération, par mois", ...P.map((p) => p.net / 12)], ["row", "Trésorerie en fin d'année", ...P.map((p) => p.close)]]),
        T("div", { style: { flex: 1 } }),
        T("div", { style: { fontSize: 12, color: SOFT, borderTop: "1px solid #e6e1e5", paddingTop: 10 } }, "Sommaire : le projet, les ventes, les hypothèses, les charges, le compte de résultat, la trésorerie, le financement, les scénarios."))));
  const half = Math.ceil(EX.sales.length / 2);
  const cols = (...c) => T("div", { style: { display: "grid", gridTemplateColumns: "1fr 1fr", columnGap: 48, alignItems: "start", fontSize: 13.5 } }, ...c.map((k) => T("div", {}, ...k)));
  const pAssumptions = () => page(5, "Les hypothèses, les ventes", cols(
    EX.sales.slice(0, half).map((s) => para(s.name, sentence(s), s.source, s.note)),
    EX.sales.slice(half).map((s) => para(s.name, sentence(s), s.source, s.note))));
  const pAssumptions2 = () => page(6, "Les hypothèses, le calendrier et les charges", cols([
    T("div", {}, h3("Le calendrier"), para("Jours ouverts", `${OPEN} jours sur l'année, ${closedText}. L'hiver de ${MONTH[EX.season.indexOf("h", 1)]} à ${MONTH[EX.season.indexOf("e") - 1]} et d'${MONTH[EX.season.lastIndexOf("e", 11) + 1]} à ${MONTH[11]}, l'été de ${MONTH[EX.season.indexOf("e")]} à ${MONTH[EX.season.lastIndexOf("e")]}.`)),
    h3("Les charges"),
    para("Chaque mois", `${eur(sumOf(EX.fixed.map((r) => r.kept)))} : ${EX.fixed.map((r) => `${lower(r.label)} ${eur(r.kept)}`).join(", ")}.${FC ? ` ${FC.label} à ${eur(FC.to)} dès février ${Y + FC.year - 1}.` : ""}`, `${EX.fixed.filter((r) => FIRM_SRC.includes(r.status)).length} sur ${EX.fixed.length} sur devis ou contrat`),
    ...(STAFF.length || HELPERS.length ? [para("Personnel", [...STAFF.map((p) => `${lower(p.label)}, ${sumOf(p.hours)} h à ${eur2(p.rate)} de l'heure cotisations comprises`), ...HELPERS.map((s) => `${lower(s.helper.label)}, ${eur(s.helper.cost)} par date`)].join(" ; ") + ".")] : []),
    ], [
    T("div", { style: { height: 30 } }),
    para("En part des ventes", EX.shares.map((sh) => `${lower(sh.label)} ${pct0(sh.rate)} ${sh.on === "all" ? "de toutes les ventes" : `(${sh.text})`}`).join(", ") + "."),
    para("Cotisations et rémunération", `Cotisations à ${pct0(EX.contrib)} du chiffre d'affaires, le taux donné. Rémunération visée de ${eur(EX.pay)} net par mois, prélevée dès février.`),
    para("Les années 2 et 3", `Ventes ${EX.growth[0][0]} en ${Y + 1}, ${EX.growth[1][0]} en ${Y + 2}, chaque année sur la précédente.`)]));
  // the statement on the left, the break-even figures stacked on its right: under it they went past the foot
  const pIncome = () => page(8, "Compte de résultat et seuil",
    T("div", { style: { display: "grid", gridTemplateColumns: "1fr 300px", gap: 32, alignItems: "start" } },
    ptab(["", ...yrs], [
      ["row", "Chiffre d'affaires", ...P.map((p) => p.ca)],
      ["row", "Achats consommés", ...P.map((p) => -p.mat)],
      ["row", "Charges externes", ...P.map((p) => -p.external)],
      ["row", "Impôts et taxes", ...P.map((p) => -p.taxes)],
      ...(STAFF1 ? [["row", "Charges de personnel", ...P.map((p) => -p.staff)]] : []),
      ["row", "Cotisations de l'exploitant", ...P.map((p) => -p.contrib)],
      ["total", "Excédent brut d'exploitation", ...P.map((p) => p.caf + p.interest)],
      ["row", "Dotations aux amortissements", ...P.map((p) => -p.amort)],
      ["row", "Charges financières", ...P.map((p) => -p.interest)],
      ["total", "Résultat de l'exercice", ...P.map((p) => p.net)],
      ["sub", "Par mois", ...P.map((p) => p.net / 12)],
      ["row", "Capacité d'autofinancement", ...P.map((p) => p.caf)],
    ]),
    T("div", { style: { display: "flex", flexDirection: "column", gap: 14 } },
      kpi("Seuil sans rémunération", eur(BE0), reach ? `atteint fin ${MONTH[reach.i]} ${Y}` : "pas atteint dans l'année"),
      kpi(`Seuil avec ${eur(EX.pay)} par mois`, eur(BEPAY), CA1 >= BEPAY ? `dépassé de ${eur(CA1 - BEPAY)}` : `il manque ${eur(BEPAY - CA1)}`),
      kpi("Taux de marge", pct(RATE), "cotisations déduites"))));
  const pCash = () => page(9, `Plan de trésorerie ${Y}`,
    ptab(["", ...MONTHS, "Total"], [
      ...cashRows.slice(1).map(([l, f]) => ["row", l, ...Y1.rows.map(f), sumOf(Y1.rows.map(f))]),
      ["total", "Fin du mois", ...Y1.rows.map((r) => r.close), ""],
    ], true));
  const TOP = Y1.rows.reduce((b, r, i) => (r.close > Y1.rows[b].close ? i : b), 0);
  const pCashCurve = () => page(10, "Le compte en fin de mois",
    cashCurve(250),
    T("div", { style: { display: "flex", gap: 16 } },
      kpi("Au plus bas", eur(LOW.close), `fin ${MONTH[LOW.i]} ${Y}`),
      kpi("Au plus haut", eur(Y1.rows[TOP].close), `fin ${MONTH[TOP]} ${Y}`),
      kpi("En fin d'année", eur(Y1.close), `après ${eur(sumOf(Y1.rows.map((r) => r.draw)))} de prélèvements`)));
  // the two following years, month by month but in brief: what comes in, what goes out, the account at the end of each month
  const flows = (y) => { const cols = y.rows.map((r) => cashRows.slice(1).map(([, f]) => f(r)));
    return [["row", "Encaissements", ...cols.map((c) => sumOf(c.filter((v) => v > 0))), sumOf(cols.flat().filter((v) => v > 0))],
      ["row", "Décaissements", ...cols.map((c) => sumOf(c.filter((v) => v < 0))), sumOf(cols.flat().filter((v) => v < 0))],
      ["total", "Fin du mois", ...y.rows.map((r) => r.close), ""]]; };
  const pCashNext = () => page(11, `Trésorerie ${Y + 1} et ${Y + 2}`,
    ...[Y2, Y3].map((y, k) => T("div", {}, h3(String(Y + 1 + k)), ptab(["", ...MONTHS, "Total"], flows(y), true))),
    T("div", { style: { fontSize: 11.5, color: "#4a4450" } }, "Le détail de chaque ligne, mois par mois, est dans le classeur Excel, une feuille par année."));
  const pFinancing = () => page(12, "Financement",
    T("div", { style: { display: "grid", gridTemplateColumns: "1fr 1fr", gap: 32 } },
      T("div", {}, h3("Plan de financement"), ptab(["", ...yrs], [
        ["row", "Investissements", ...fin.map((f) => f.inv)], ["row", "Dépôt et stock", ...fin.map((f) => f.start)],
        ["row", "Remboursement des prêts", ...fin.map((f) => f.cap)], ["row", "Prélèvements", ...fin.map((f) => f.draw)],
        ["total", "Besoins", ...fin.map(need)],
        ["row", "Apport", ...fin.map((f) => f.own)], ...LOANS.map((l, k) => ["row", l.L.label, ...fin.map((f) => f.loans[k])]),
        ...(GRANTS.length ? [["row", "Aides", ...fin.map((f) => f.grant)]] : []), ["row", "Capacité d'autofinancement", ...fin.map((f) => f.caf)],
        ["total", "Ressources", ...fin.map(res)],
        ["total", "Trésorerie en fin d'année", ...closes],
      ]),
        // the terms of each loan under the plan, where its row is: a table of their own would push the page over
        LOANS.length ? T("div", { style: { fontSize: 11.5, color: "#4a4450", marginTop: 8, lineHeight: 1.5 } }, ...LOANS.map((l) => T("div", {}, `${l.L.label} : ${eur(l.L.amount)}, ${l.L.rate ? `${pct0(l.L.rate)} sur` : "sans intérêt sur"} ${l.L.months / 12} ans, ${eur2(l.payment)} par mois.`))) : null),
      T("div", {}, h3("Investissements"), ptab(["", "Retenu", "Amorti"], [
        ...EX.invest.filter((r) => r[5]).map((r) => ["row", r[2], r[5], r[7] ? `${r[7]} ans` : ""]),
        ["total", "Total", INV_KEPT, ""],
      ]))));
  // the richer pages: the project, the sales, the charges, the scenarios
  const PJ = EX.project || {};
  const legend = (items) => T("div", { style: { display: "flex", flexWrap: "wrap", gap: "4px 14px", fontSize: 10.5, color: "#4a4450", marginTop: 6 } },
    ...items.map(([hue, label]) => T("span", { style: { display: "inline-flex", alignItems: "center", gap: 5 } }, T("i", { style: { width: 9, height: 9, borderRadius: 2, background: `var(--hue-${hue})` } }), label)));
  const caChart = (h = 190) => {
    const top = Math.max(...Y1.rows.map((r) => r.ca)) || 1;
    return T("div", {}, T("div", { style: { display: "grid", gridTemplateColumns: "repeat(12, 1fr)", gap: 12, alignItems: "end", height: h, borderBottom: `1.5px solid ${INK}` } },
      ...Y1.rows.map((r) => T("div", { style: { display: "flex", flexDirection: "column", justifyContent: "flex-end", height: "100%" } },
        T("span", { style: { fontSize: 11.5, color: INK, textAlign: "center", fontVariantNumeric: "tabular-nums", marginBottom: 3 } }, r.ca ? n0(r.ca) : "fermé"),
        T("i", { style: { height: (r.ca / top) * (h - 24), background: ACC } })))),
      T("div", { style: { display: "grid", gridTemplateColumns: "repeat(12, 1fr)", gap: 12, fontSize: 11.5, color: SOFT, textAlign: "center", marginTop: 4 } }, ...MONTHS.map((m) => T("span", {}, m))));
  };
  // solid for the base, then dashed, then dotted: the lines read apart in black and white
  const DASH = [undefined, "7 5", "2 4", "10 4 2 4"];
  // one line: its figures above its points. Several: no figure on the lines, where they would cross;
  // a row of figures per line under the months instead, its stroke drawn before its name
  const cashCurve = (h = 150, series = [["", Y1]]) => {
    const w = 1000, vs = series.map(([, y]) => y.rows.map((r) => r.close)), all = vs.flat(), one = vs.length === 1;
    const lo = Math.min(0, ...all), hi = Math.max(...all) || 1, rowH = 19, H = h + (one ? 0 : 8 + vs.length * rowH);
    const L = one ? 40 : Math.max(120, ...series.map(([name]) => 64 + String(name).length * 7.2)), x = (i) => L + (i / 11) * (w - 90 - L), y = (val) => 22 + (1 - (val - lo) / (hi - lo)) * (h - 42);
    const fig = (val) => (val < 0 ? "−" : "") + n0(val);
    // the names at the end of the lines, at least 15 apart so they never overlap
    const ends = vs.map((v) => y(v[11])), order = ends.map((_, i) => i).sort((a, b) => ends[a] - ends[b]);
    order.forEach((i, k) => { if (k && ends[i] < ends[order[k - 1]] + 15) ends[i] = ends[order[k - 1]] + 15; });
    return T("svg", { width: "100%", viewBox: `0 0 ${w} ${H}`, style: { display: "block" } },
      T("line", { x1: L, x2: w - 90, y1: y(0), y2: y(0), stroke: SOFT, strokeDasharray: "2 3" }), T("text", { x: L - 6, y: y(0) + 4, fontSize: 11, fill: SOFT, textAnchor: "end" }, "0"),
      ...vs.flatMap((v, s) => [
        T("polyline", { points: v.map((val, i) => `${x(i)},${y(val)}`).join(" "), fill: "none", stroke: ACC, strokeWidth: s ? 2 : 3, strokeDasharray: DASH[s] }),
        ...v.map((val, k) => T("circle", { cx: x(k), cy: y(val), r: s ? 3 : 3.5, fill: s || val < 0 ? "#fff" : ACC, stroke: ACC, strokeWidth: 2 })),
        ...(one ? v.map((val, k) => T("text", { x: x(k), y: y(val) - 9, textAnchor: "middle", fontSize: 12, fill: val < 0 ? BAD : INK }, fig(val))) : []),
        // one line: its name at its end; several: the legend under the months names them, whatever their length
        one && series[s][0] ? T("text", { x: x(11) + 12, y: ends[s] + 4, fontSize: 12, fontWeight: 700, fill: INK }, series[s][0]) : null]),
      ...MONTHS.map((m, k) => T("text", { x: x(k), y: h - 4, textAnchor: "middle", fontSize: 11.5, fill: SOFT }, m)),
      ...(one ? [] : vs.flatMap((v, s) => { const ry = h + 8 + s * rowH + 13; return [
        T("line", { x1: 0, x2: w, y1: ry - 14, y2: ry - 14, stroke: "#e4dde2" }),
        ...v.map((val, k) => T("text", { x: x(k), y: ry, textAnchor: "middle", fontSize: 11.5, fontWeight: s ? 400 : 700, fill: val < 0 ? BAD : INK }, fig(val))),
        T("line", { x1: 0, x2: 22, y1: ry - 4, y2: ry - 4, stroke: ACC, strokeWidth: s ? 2 : 3, strokeDasharray: DASH[s] }),
        T("text", { x: 28, y: ry, fontSize: 11.5, fontWeight: 700, fill: INK }, series[s][0])]; })));
  };
  const facts = (rows) => T("div", { style: { display: "grid", gridTemplateColumns: "auto 1fr", gap: "7px 16px", fontSize: 13.5, background: TINT, padding: "14px 18px", alignSelf: "start" } }, ...rows.flatMap(([a, b]) => [T("span", { style: { color: SOFT } }, a), T("b", { style: { fontWeight: 600 } }, b)]));
  const pProject = () => page(2, "Le projet",
    T("div", { style: { display: "grid", gridTemplateColumns: "1.4fr 1fr", gap: 40 } },
      T("div", { style: { fontSize: 15, lineHeight: 1.55 } }, ...(PJ.text ? PJ.text.map((t) => T("p", { style: { margin: "0 0 8px" } }, t)) : [T("p", { style: { color: "#9b8f98", fontStyle: "italic", margin: 0 } }, "La présentation, écrite à l'export : ce que tu fais, pour qui, où, et pourquoi ça marchera.")])),
      facts([
        ["Activité", PJ.activity || EX.sales.map((s) => lower(s.name)).join(", ")], ["Lieu", PJ.place || "à donner"], ["Ouverture", PJ.opening || `${MONTH[EX.days.findIndex((d) => d)]} ${Y}`],
        ["Statut", PJ.status || "à donner"], ["TVA", "franchise en base, sans TVA"], ["Jours ouverts", `${OPEN} par an, ${closedText}`],
        ["Personnel", STAFF.length || HELPERS.length ? [...STAFF, ...HELPERS.map((s) => s.helper)].map((p) => lower(p.label)).join(", ") : "aucun"],
        ["Rémunération visée", `${eur(EX.pay)} net par mois`]])),
    T("div", {}, h3(`Le chiffre d'affaires de ${Y}, mois par mois`), caChart()));
  const pSales = () => page(3, "Les ventes",
    ptab(["Vente", "Comment", "Hypothèse", "Chiffre d'affaires", "Part", "Marge", "Source"],
      [...EX.sales.map((s) => { const ca = Y1.sale(s.key), v = Y1.saleCost(s.key); return ["row", s.name, KIND[s.kind], subtitle(s), ca, pct(ca / CA1, 0), ca ? pct((ca - v) / ca, 0) : "–", s.source || ""]; }),
        ["total", "Total", "", "", CA1, "100 %", pct(MARGIN1 / CA1, 0), ""]]));
  // what does not fit goes on: a part that does not fit moves to the next page, under the title and "(suite)"; a
  // table longer than what is left breaks between two rows, its head repeated, its total on the last part. The heights
  // are those of the page: a heading 26, a table head 29, a row 31.5, 18 between two parts, and 20 kept free above the foot
  const ROOM = (lead) => (lead ? 515 : 575);
  const paginate = (n, title, parts) => {
    const pages = [[]]; let used = 0, budget = ROOM(LEAD[n]);
    const turn = () => { pages.push([]); used = 0; budget = ROOM(false); };
    const put = (el, h) => { used += (pages.at(-1).length ? 18 : 0) + h; pages.at(-1).push(el); };
    for (const part of parts) {
      if (!part.table) { if (pages.at(-1).length && used + 18 + part.h > budget) turn(); put(part.el, part.h); continue; }
      let rows = part.rows, first = true;
      while (rows.length) {
        const room = budget - used - (pages.at(-1).length ? 18 : 0) - 26 - 29, fit = Math.floor(room / 31.5);
        const all = rows.length + (part.total ? 1 : 0) <= fit;
        // a table that would keep less than half of itself here, and fits whole on the next page, goes there whole
        const whole = Math.floor((ROOM(false) - 26 - 29) / 31.5) >= rows.length + (part.total ? 1 : 0);
        if (!all && pages.at(-1).length && (fit < 3 || (whole && fit < Math.ceil(rows.length / 2)))) { turn(); continue; }
        // never fewer than three rows carried over alone
        const keep = all ? rows.length : Math.max(1, Math.min(fit, rows.length - 3));
        const take = rows.slice(0, keep), last = take.length === rows.length;
        put(T("div", {}, h3(first ? part.title : `${part.title}, suite`), ptab(part.head, [...take, ...(last && part.total ? [part.total] : [])], part.oneLine)), 26 + 29 + 31.5 * (take.length + (last && part.total ? 1 : 0)));
        rows = rows.slice(take.length); first = false;
      }
    }
    return pages.map((body, i) => page(n + i, i ? `${title} (suite)` : title, ...body));
  };
  const SALES_LIST = EX.sales.map((s) => ({ name: s.name, months: Y1.rows.map((r) => r.per[s.key].ca), ca: Y1.sale(s.key), m: Y1.sale(s.key) - Y1.saleCost(s.key) }));
  const salesMonthParts = (list) => {
    const top = Math.max(...list.map((x) => x.ca)) || 1, monthsTotal = MONTHS.map((_, k) => list.reduce((t, x) => t + x.months[k], 0));
    return [
      // the legend beside the heading and the bars closer together: the table under them keeps its room
      { h: 26 + list.length * 24.5, el: T("div", {}, T("div", { style: { display: "flex", alignItems: "baseline", gap: 24 } }, h3("Ce que rapporte chaque vente, et ce qu'il en reste"),
        T("div", { style: { display: "flex", gap: 18, fontSize: 11.5, color: SOFT } },
          T("span", {}, T("i", { style: { display: "inline-block", width: 12, height: 10, background: ACC, marginRight: 6 } }), "la marge"),
          T("span", {}, T("i", { style: { display: "inline-block", width: 12, height: 10, border: `1.5px solid ${ACC}`, boxSizing: "border-box", marginRight: 6 } }), "les ingrédients et les parts des ventes"))),
        T("div", { style: { display: "grid", gridTemplateColumns: "max-content 1fr", gap: "6px 16px", alignItems: "center" } },
          ...list.slice().sort((a, b) => b.ca - a.ca).flatMap((x) => [T("span", { style: { fontSize: 13 } }, x.name), T("div", { style: { display: "flex", alignItems: "center", gap: 10 } },
            T("div", { style: { width: `${(x.ca / top) * 78}%`, height: 16, display: "flex", border: `1.5px solid ${ACC}`, boxSizing: "border-box" } }, T("i", { style: { width: `${x.ca ? (x.m / x.ca) * 100 : 0}%`, background: ACC } })),
            T("span", { style: { fontSize: 12.5, whiteSpace: "nowrap", fontVariantNumeric: "tabular-nums" } }, `${eur(x.ca)}, dont ${eur(x.m)} de marge`))]))) },
      { table: true, title: "Mois par mois", head: ["", ...MONTHS, "Total"], oneLine: true,
        rows: list.map((x) => ["row", x.name, ...x.months, x.ca]), total: ["total", "Chiffre d'affaires", ...monthsTotal, list.reduce((t, x) => t + x.ca, 0)] },
    ];
  };
  const pSalesMonths = () => paginate(4, "Les ventes, mois par mois", salesMonthParts(SALES_LIST));
  // an example that does not fit: twelve sales, six more drawn from the first six, to show the page going on
  const MORE_SALES = ["Goûters d'anniversaire", "Plateaux pour les bureaux", "Glaces de l'été", "Livraisons à vélo", "Cours en visio", "Coffrets de fin d'année"]
    .map((name, i) => { const b = SALES_LIST[i], f = [0.35, 0.22, 0.4, 0.3, 0.25, 0.45][i]; return { name, months: b.months.map((v) => Math.round(v * f)), ca: Math.round(b.ca * f), m: Math.round(b.m * f) }; });
  const pOverflow = (i) => () => { const all = [...SALES_LIST, ...MORE_SALES], ca = all.reduce((t, x) => t + x.ca, 0), m = all.reduce((t, x) => t + x.m, 0);
    EXTRA.lead = `${eur(m)} de marge sur ${eur(ca)} de ventes, soit ${pct(m / ca, 0)}, en douze ventes.`;
    EXTRA.total = 1; const out = paginate(4, "Les ventes, mois par mois", salesMonthParts(all))[i]; EXTRA.lead = null; EXTRA.total = 0; return out; };
  // the charges go on to a second page when their table is longer than the page: its head repeated, the total at the end
  const pCharges = () => {
    const rows = [...EX.fixed.map((r) => ["row", r.label, r.low === r.high ? "" : `${n0(r.low)} à ${n0(r.high)}`, r.kept, 12 * r.kept, r.status]),
      ...EX.yearly.map(([t, v, m]) => ["row", `${t}, en ${MONTH[m]}`, "", "", v, ""])];
    const total = ["total", "Total", "", sumOf(EX.fixed.map((r) => r.kept)), FIX1 + YEARLY1, ""];
    const fc = FC ? T("div", { style: { fontSize: 11.5, color: "#4a4450", marginTop: 6 } }, `${FC.label} à ${eur(FC.to)} par mois dès février ${Y + FC.year - 1}, ${FC.text}.`) : null;
    const room = Math.floor((ROOM(LEAD[7]) - 26 - 29 - (FC ? 24 : 0)) / 31.5), fit = Math.min(room - 1, rows.length - 3);
    const head = ["", "Fourchette", "Mois", "An", "Source"];
    const right = T("div", {}, h3("Le personnel"), STAFF.length || HELPERS.length ? ptab(["", "Coût", "Par an"], [
        ...STAFF.map((p) => ["row", `${p.label}, ${sumOf(p.hours)} h`, `${eur2(p.rate)} de l'heure`, sumOf(p.hours) * p.rate]),
        ...HELPERS.map((s) => ["row", s.helper.label, `${eur(s.helper.cost)} par date`, sumOf(s.dates.map((d, i) => (EX.season[i] ? d : 0))) * s.helper.cost]),
      ]) : T("div", { style: { fontSize: 12 } }, "Aucun."),
        T("div", { style: { height: 12 } }), h3("En part des ventes"), ptab(["", "Taux", "Sur"], EX.shares.map((sh) => ["row", sh.label, pct0(sh.rate), sh.on === "all" ? "toutes les ventes" : sh.text])),
        T("div", { style: { height: 12 } }), h3("Au démarrage"), ptab(["", "Montant"], EX.start.map(([t, v]) => ["row", t, v || "à estimer"])));
    const grid = (...cols) => T("div", { style: { display: "grid", gridTemplateColumns: "1.25fr 1fr", gap: 36 } }, ...cols);
    if (rows.length + 1 <= room) return page(7, "Les charges", grid(T("div", {}, h3("Chaque mois et chaque année"), ptab(head, [...rows, total]), fc), right));
    return [page(7, "Les charges", grid(T("div", {}, h3("Chaque mois et chaque année"), ptab(head, rows.slice(0, fit))), right)),
      page(8, "Les charges (suite)", grid(T("div", {}, h3("Chaque mois et chaque année, suite"), ptab(head, [...rows.slice(fit), total]), fc), T("div")))];
  };
  const sens = [0.8, 0.9, 1, 1.1, 1.2].map((f) => { const y = f === 1 ? Y1 : year(EX, { f }); return [f, y.sum("ca"), y.sum("net") / 12, Math.min(...y.rows.map((r) => r.close))]; });
  // the two tables, then the curve; the curve goes on to the next page when the tables leave it too little room
  const pScenarios = () => {
    const headLines = Math.max(1, ...SCS.map((sc) => Math.ceil(sc.name.length / 11)));
    const tables = T("div", { style: { display: "grid", gridTemplateColumns: "1fr 1fr", gap: 32 } },
      T("div", {}, h3(SCS.length > 1 ? "La base et les scénarios" : `Base et ${lower(SCS[0].name)}`), ptab(["", "Base", ...SCS.map((sc) => sc.name)], [
        ["row", "Chiffre d'affaires", CA1, ...SCS.map((sc) => sc.Y.sum("ca"))], ["row", "Coûts variables", -VAR1, ...SCS.map((sc) => -sc.Y.sum("variable"))], ["row", "Cotisations", -CONTRIB1, ...SCS.map((sc) => -sc.Y.sum("contrib"))],
        ["total", "Rémunération par mois", NETM, ...SCS.map((sc) => sc.Y.sum("net") / 12)], ["row", "Trésorerie au plus bas", LOW.close, ...SCS.map((sc) => sc.low.close)]], true),
        T("div", { style: { fontSize: 11.5, color: "#4a4450", marginTop: 6 } }, ...SCS.map((sc) => T("div", {}, `${sc.name} : ${scWhat(sc)}.`)))),
      T("div", {}, h3("Si les ventes varient"), ptab(["Ventes", "Chiffre d'affaires", "Rémunération par mois", "Trésorerie au plus bas"],
        sens.map(([f, ca, nm, lo]) => [f === 1 ? "total" : "row", f === 1 ? "Base" : (f > 1 ? "+ " : "− ") + Math.round(Math.abs(f - 1) * 100) + " %", ca, nm, lo])),
        T("div", { style: { fontSize: 11.5, color: "#4a4450", marginTop: 6 } }, "Clients, volumes, participants et montants varient ensemble ; les charges restent les mêmes.")));
    // the base and at least one scenario: always the rows of figures under the curve; 135 high, so that the five rows
    // of the sensitivity leave it on the page
    const h = 135, curveH = 26 + h + 8 + (SCS.length + 1) * 19;
    return paginate(13, "Scénarios et sensibilité", [
      { h: Math.max(26 + 11 + headLines * 18 + 5 * 31.5 + SCS.length * 18 + 6, 26 + 47 + 5 * 31.5 + 40), el: tables },
      { h: curveH, el: T("div", {}, h3(SCS.length > 1 ? "Le compte en fin de mois, scénario par scénario" : `Le compte en fin de mois, base et ${lower(SCS[0].name)}`), cashCurve(h, [["Base", Y1], ...SCS.map((sc) => [sc.name, sc.Y])])) },
    ]);
  };
  const firmCount = EX.fixed.filter((r) => FIRM_SRC.includes(r.status)).length;
  const src = (k) => EX.sales.filter((s) => s.source === k).length;
  Object.assign(LEAD, {
    3: `${EX.sales.slice().sort((a, b) => Y1.sale(b.key) - Y1.sale(a.key))[0].name} fait ${pct(Math.max(...EX.sales.map((s) => Y1.sale(s.key))) / CA1, 0)} du chiffre d'affaires${MEASURED ? ` ; ${pct(MEASURED / CA1, 0)} des ventes sont mesurées sur l'an passé` : ""}.`,
    4: `${eur(MARGIN1)} de marge sur ${eur(CA1)} de ventes, soit ${pct(MARGIN1 / CA1, 0)} ; mai à septembre font ${pct(sumOf(Y1.rows.slice(4, 9).map((r) => r.ca)) / CA1, 0)} de l'année.`,
    5: (() => { const parts = [[src("Mesuré"), "mesurée", "mesurées"], [src("Sondage"), "d'après un sondage", "d'après un sondage"], [src("Estimé"), "estimée", "estimées"]].filter(([k]) => k);
      return parts.length ? `Chaque chiffre dit d'où il vient : ${parts.map(([k, one, many]) => `${k} vente${k > 1 ? "s" : ""} ${k > 1 ? many : one}`).join(", ")}.` : "Chaque vente dit comment elle est calculée ; leurs sources restent à donner."; })(),
    6: `${OPEN} jours ouverts sur l'année ; cotisations à ${pct0(EX.contrib)} du chiffre d'affaires et ${eur(EX.pay)} de rémunération visée par mois.`,
    7: `${eur(sumOf(EX.fixed.map((r) => r.kept)))} de charges chaque mois, dont ${firmCount} sur ${EX.fixed.length} sur devis ou contrat.`,
    8: `${eur(NETM)} de rémunération par mois la première année, ${eur(P[2].net / 12)} la troisième ; sans rémunération, le seuil est ${reach ? `atteint fin ${MONTH[reach.i]}` : "pas atteint la première année"}.`,
    9: LOW.close < 0 ? `Le compte passe sous zéro fin ${MONTH[LOW.i]} (${eur(LOW.close)}) : il faut ${eur(-LOW.close)} de plus au départ.` : `Le compte ne passe jamais sous zéro ; au plus bas, ${eur(LOW.close)} fin ${MONTH[LOW.i]}.`,
    11: (() => { const lows = [Y2, Y3].map((y, k) => { const lo = y.rows.reduce((b, r, i) => (r.close < y.rows[b].close ? i : b), 0); return [y.rows[lo].close, lo, Y + 1 + k]; }).sort((a, b) => a[0] - b[0])[0];
      return `${eur(Y2.close)} sur le compte fin ${Y + 1}, ${eur(Y3.close)} fin ${Y + 2} ; au plus bas, ${eur(lows[0])} fin ${MONTH[lows[1]]} ${lows[2]}.`; })(),
    10: `De ${eur(LOW.close)} au plus bas à ${eur(Y1.rows[TOP].close)} au plus haut : les mois d'été remontent le compte, l'hiver le fait redescendre.`,
    12: `${eur(NEEDS)} de besoins au départ, couverts par ${eur(EX.own)} d'apport${LOAN_SUM ? ` et ${eur(LOAN_SUM)} de prêts` : ""}${GRANT_SUM ? `, puis ${eur(GRANT_SUM)} d'aide` : ""}.`,
    13: (() => {
      if (LOW.close < 0) { const up = sens.find(([f]) => f > 1); return `Le compte passe sous zéro dès la base ; ${up && up[3] >= 0 ? "10 % de ventes en plus le gardent au-dessus" : "même 10 % de ventes en plus ne suffisent pas"}.`; }
      const drop = sens.filter(([f, , , lo]) => f < 1 && lo < 0).map(([f]) => f);
      if (!drop.length) return "Même avec 20 % de ventes en moins, la trésorerie reste au-dessus de zéro.";
      const first = Math.round((1 - Math.max(...drop)) * 100);
      return first > 10 ? `La trésorerie tient avec 10 % de ventes en moins ; à ${first} % de moins, elle passe sous zéro.` : `Avec ${first} % de ventes en moins, la trésorerie passe déjà sous zéro.`; })(),
  });
  const DEMO = [
    ["Previsionnel-pdf-debord", "PDF, quand ça ne tient pas", pOverflow(0), "Un exemple à douze ventes. Ce qui ne tient pas continue sur la page suivante : une partie entière passe à la suite, un tableau trop long se coupe entre deux lignes, son en-tête répété et son total à la fin. Aucun texte ne rétrécit, une ligne ne se coupe jamais."],
    ["Previsionnel-pdf-debord-suite", "PDF, la page suivante", pOverflow(1), "La suite porte le titre de la page et « (suite) », sans la phrase d'en-tête ; le dossier compte une page de plus."],
  ];
  // a page may give several when a part goes on: each comes out as its own board, numbered in the run of the dossier
  const expandPdf = (list) => {
    const run = () => { const out = []; let off = 0;
      for (const [k, t, fn, note] of list) {
        EXTRA.offset = off; const r = fn(), all = Array.isArray(r) ? r : [r];
        all.forEach((el, i) => out.push([i ? `${k}-suite${i > 1 ? i : ""}` : k, i ? `${t}, suite` : t, () => el, i ? "Ce qui ne tenait pas sur la page précédente." : note]));
        off += all.length - 1;
      }
      EXTRA.offset = 0; return { out, added: off }; };
    EXTRA.total = run().added; const { out } = run(); EXTRA.total = 0; return out;
  };
  const PDF = [
    ["Previsionnel-pdf-couverture", "PDF, la couverture", pCover, "Le dossier pour la banque, en A4 paysage, treize pages : la couverture dit l'essentiel en quatre chiffres, et sur quoi il repose (la part mesurée)."],
    ["Previsionnel-pdf-projet", "PDF, le projet", pProject, "La présentation que la personne écrit à l'export, ce qu'il faut savoir du projet, et le chiffre d'affaires de chaque mois par vente."],
    ["Previsionnel-pdf-ventes", "PDF, les ventes", pSales, "Chaque vente : comment elle se prévoit, son hypothèse, sa part, sa marge et sa source."],
    ["Previsionnel-pdf-ventes-mois", "PDF, les ventes mois par mois", pSalesMonths, "La suite des ventes : ce que chacune rapporte et ce qu'il en reste, puis chaque mois."],
    ["Previsionnel-pdf-hypotheses", "PDF, les hypothèses", pAssumptions, "Les hypothèses écrites en phrases, chacune avec sa source et sa note : ce que la banque lit pour croire les chiffres."],
    ["Previsionnel-pdf-hypotheses-charges", "PDF, les hypothèses du calendrier et des charges", pAssumptions2, "La suite des hypothèses : le calendrier, les charges, le personnel, les parts des ventes, les cotisations et les années 2 et 3."],
    ["Previsionnel-pdf-charges", "PDF, les charges", pCharges, "Chaque charge avec sa fourchette, son montant et sa source ; le personnel, les parts des ventes, le démarrage, les cotisations et la rémunération."],
    ["Previsionnel-pdf-resultat", "PDF, le compte de résultat", pIncome, "Les trois années et le seuil."],
    ["Previsionnel-pdf-tresorerie", "PDF, la trésorerie", pCash, "Les douze mois tiennent sur la largeur, c'est la raison du paysage ; la courbe du compte suit, sur sa page."],
    ["Previsionnel-pdf-tresorerie-courbe", "PDF, le compte en fin de mois", pCashCurve, "La suite de la trésorerie : la courbe du compte, en grand, avec son plus bas, son plus haut et la fin d'année."],
    ["Previsionnel-pdf-tresorerie-suivantes", "PDF, la trésorerie des années 2 et 3", pCashNext, "Les deux années suivantes, mois par mois, en bref : ce qui entre, ce qui sort et le compte en fin de mois. Le détail ligne à ligne est dans l'Excel, une feuille par année."],
    ["Previsionnel-pdf-financement", "PDF, le financement", pFinancing, "Le plan de financement, avec sous lui les conditions de chaque prêt, et les investissements retenus."],
    ["Previsionnel-pdf-scenarios", "PDF, scénarios et sensibilité", pScenarios, "La base et chaque scénario côte à côte, une colonne et une ligne de la courbe chacun (pleine, tirets, pointillés), puis ce que deviennent le revenu et la trésorerie si les ventes varient de 20 % en dessous à 20 % au-dessus."],
  ];

  // ---------- 14. the assistant in the forecast ----------
  // Four uses (epic 28 rules): nothing leaves the Mac without a gesture, and the sheet says what leaves and what it
  // costs; the model reads and proposes, Comptoir computes every figure; what is kept goes through the usual commands.
  const AIX = 232 + 34, AIW = 980;
  const xlMini = (file, rows, tabs) => T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } }, T("div", { className: "pa-label" }, file),
    T("div", { style: { border: "1px solid var(--line)", borderRadius: 8, overflow: "hidden", background: "#fff", color: "#1d1d1f", fontSize: 11.5 } },
      T("table", { style: { width: "100%", borderCollapse: "collapse", tableLayout: "fixed" } },
        T("thead", {}, T("tr", {}, ...["", "A", "B", "C"].map((c, j) => T("th", { style: { width: j === 0 ? 22 : j === 1 ? "52%" : "auto", background: "#f1f1f3", color: "#6e6e73", fontWeight: 500, padding: "3px 6px", borderRight: "1px solid #e3e3e6", borderBottom: "1px solid #e3e3e6", textAlign: "center" } }, c)))),
        T("tbody", {}, ...rows.map(([a, b, c, warn], i) => T("tr", {}, T("td", { style: { background: "#f1f1f3", color: "#6e6e73", textAlign: "center", borderRight: "1px solid #e3e3e6", padding: "3px 0" } }, i + 1),
          ...[a, b, c].map((v, j) => T("td", { style: { padding: "3px 6px", borderRight: "1px solid #ececef", borderBottom: "1px solid #ececef", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis", textAlign: j === 1 ? "right" : "left", fontWeight: i === 0 ? 700 : 400, ...(warn && j === 1 ? { background: "#fdf0d8", boxShadow: "inset 0 0 0 1.5px #d08a12" } : {}) } }, v)))))),
      T("div", { style: { display: "flex", gap: 2, padding: "4px 6px", background: "#f1f1f3", borderTop: "1px solid #e3e3e6", fontSize: 11 } }, ...tabs.map((t, k) => T("span", { style: { padding: "2px 8px", borderRadius: 4, ...(k === 0 ? { background: "#fff", fontWeight: 600 } : { color: "#6e6e73" }) } }, t)))));
  const read = (icon, title, sub, n) => X("ListRow", { icon, badgeSize: 28, title: `${title}, ${sub}` }, X("Rate", { tone: "good" }, n));
  const flag = (icon, title, sub, fix) => X("ListRow", { icon, badgeSize: 28, title, subtitle: sub, subtitleTone: "warn" }, B(fix, { size: "small" }), X("IconButton", { icon: "x", label: "Garder comme dans le classeur" }));
  const L0 = LOANS[0], FIXY = FIX1 + YEARLY1;
  const importSheet = () => X("Sheet", { x: AIX, width: AIW, hue: "lavender", icon: "file-text", title: "Nouveau prévisionnel depuis un classeur", text: "Relis avant de créer. Le classeur part chez Anthropic, environ 5 centimes ; ses formules ne sont pas reprises, Comptoir recalcule tout." },
    X("SheetPart", {}, T("div", { style: { display: "grid", gridTemplateColumns: "300px minmax(0, 1fr)", gap: 28, alignItems: "start" } },
      xlMini("previsionnel-exemple.xlsx", [
        ["Hypothèses", "", ""], ["Salon, clients par jour", "12 / 18", "hiver / été"], ["Panier moyen", "7,80", ""], ["Marché, pièces", "130", "4 par mois"],
        ["Loyer", "400", "par mois"], ["Électricité", "180", "par mois"], ["Emballages", "2 %", "des ventes"], ["Total des charges", n0(FIXY - 200), "par an", true],
        ...(L0 ? [["Emprunt", n0(L0.L.amount), "4 %, 60 mois"], ["Échéance", "190", "par mois", true]] : []), ["Ventes de janvier", "1 650", "", true]], ["Hypothèses", "Trésorerie", "Résultat"]),
      T("div", { style: { display: "flex", flexDirection: "column", gap: 16 } },
        T("div", {}, T("div", { className: "pa-label", style: { marginBottom: 8 } }, "Ce que j'ai lu"), X("List", {},
          read("store", "Ventes", "chacune à sa façon", `${EX.sales.length}`),
          read("receipt", "Charges", "fixes, annuelles et en part des ventes", `${EX.fixed.length + EX.yearly.length + EX.shares.length}`),
          read("package", "Investissements", "avec leur durée", `${EX.invest.length}`),
          read("coins", "Apport, prêts et aides", "avec taux et durée", `${1 + LOANS.length + GRANTS.length}`))),
        T("div", {}, T("div", { className: "pa-label", style: { marginBottom: 8 } }, "À regarder, 4"), X("List", {},
          flag("receipt", "Total des charges", `Le classeur écrit ${eur(FIXY - 200)}, ses lignes font ${eur(FIXY)}`, "Garder les lignes"),
          ...(L0 ? [flag("coins", L0.L.label, `190 € tapés à la main, ${eur2(L0.payment)} calculés`, "Garder le calcul")] : []),
          flag("calendar", "Ventes de janvier", "1 650 € de ventes un mois où tu es fermé", "Laisser fermé"),
          flag("package", "Emballages, 2 % des ventes", "Déjà dans le coût de tes recettes", "Ne pas compter"))),
        X("Text", { tone: "muted", size: "small" }, "Chaque valeur garde sa cellule comme source ; ce qui manque reste « à estimer ».")))),
    X("Actions", {}, B("Annuler"), B("Créer le brouillon", { variant: "primary" })));

  // the review: remarks found in the forecast, each with its usual gesture; none changes a figure by itself
  const remark = (icon, title, sub, fix) => X("ListRow", { icon, badgeSize: 28, title, subtitle: sub, subtitleTone: "warn" }, B(fix, { size: "small" }), X("IconButton", { icon: "x", label: "Ignorer" }));
  const EST = EX.fixed.find((r) => r.status === "À estimer" && r.low !== r.high);
  const AGAIN = EX.sales.find((x) => x.kind === "amount" && x.last && /an pass/.test(x.note || "") && x.last.amount !== x.year);
  const BIG = EX.sales.slice().sort((a, b) => Y1.sale(b.key) - Y1.sale(a.key))[0];
  const remarks = [
    AGAIN && remark(AGAIN.icon, AGAIN.name, `La note dit « ${lower(AGAIN.note)} » : ${eur(AGAIN.last.amount)} l'an passé, ${eur(AGAIN.year)} prévus`, `Mettre ${eur(AGAIN.last.amount)}`),
    EST && remark(EST.icon, EST.label, `Encore à estimer, de ${eur(EST.low)} à ${eur(EST.high)} ; ${eur(EST.kept)} retenus`, "Ajouter un devis"),
    BIG && BIG.source !== "Mesuré" && remark(BIG.icon, BIG.name, `${pct(Y1.sale(BIG.key) / CA1, 0)} du chiffre d'affaires, sur un${BIG.source === "Sondage" ? " sondage" : "e estimation"}`, "Voir le scénario prudent"),
    remark("trending-up", `Ventes ${EX.growth[0][0]} en ${Y + 1}`, "Sans note : le lecteur du dossier demandera pourquoi", "Ajouter une note"),
  ].filter(Boolean);
  const reviewSheet = () => X("Sheet", { x: AIX, width: AIW, hue: "lavender", icon: "shield-check", title: "Relire le prévisionnel", text: `${remarks.length} remarques. Des remarques, pas des corrections : aucun chiffre ne change sans toi.` },
    X("SheetPart", {}, X("List", {}, ...remarks)),
    X("SheetPart", { divided: true }, X("Text", { tone: "muted", size: "small" }, "Part chez Anthropic : les hypothèses, leurs sources et leurs notes, et les totaux calculés par Comptoir. Pas tes recettes ni tes fournisseurs. Environ 2 centimes.")),
    X("Actions", {}, B("Fermer"), B("Relire à nouveau")));

  // ask: a sentence becomes a scenario; Comptoir computes what it gives
  const AMEET = EX.sales.find((x) => x.kind === "meet");
  const ASKED = AMEET && year({ ...EX, sales: EX.sales.map((x) => (x === AMEET ? { ...x, dates: x.dates.map((d) => (d ? 2 * d : 0)) } : x)) });
  const askPalette = () => X("CommandPalette", { query: `et si je fais deux ${lower(AMEET.name).split(" ")[0]}s par mois ?`, hints: ["⏎ pour créer le scénario", "⌘Z pour l'annuler"], groups: [
    { title: "Ce que j'ai compris", items: [{ icon: "sparkles", label: `Nouveau scénario : ${AMEET.name}, 2 dates par mois`, detail: `${eur(NETM)} → ${eur(ASKED.sum("net") / 12)} par mois`, shortcut: "⏎", highlighted: true }] },
    { title: "Ventes", items: [{ hue: AMEET.hue, icon: AMEET.icon, label: AMEET.name, detail: "Ouvrir" }] },
    { title: "Scénarios", items: SCS.map((sc) => ({ icon: "trending-up", label: sc.name, detail: "Ouvrir" })) },
  ] });

  return {
    figures: { Y1, Y2, Y3, PR, CA1, NET1, NETM, BE0, BEPAY, LOW, PR_LOW, BUSY, NEEDS },
    // the screens' frames, for the states drawn apart (screens-ia-missing.mjs)
    parts: { scrEmpty, scrSummary, scrSales, scrExport },
    screens: [
      ["Previsionnel-vide", "Premier prévisionnel", scrEmpty, "Le statut et les cotisations s'ajoutent à ce qu'il faut avant de commencer. Sans TVA (franchise), rien ne dit « hors taxes »."],
      ["Previsionnel-synthese", "Synthèse de la première année", scrSummary, "Remplace le mois type : l'année 1 entière, jusqu'aux cotisations et à « Ce qui te reste », comparé à la rémunération nette visée. Le seuil se lit sur l'année. Les amortissements et les intérêts entrent dans le résultat."],
      ["Previsionnel-ventes", "Les ventes, chacune à sa façon", () => scrSales(), "Choix 1 : chaque vente se prévoit comme elle se vend. Le salon par fréquentation × panier ; le panier type est fait de produits, donc son coût et son temps viennent des recettes. Une note dit d'où vient l'hypothèse (choix 10)."],
      ["Previsionnel-ventes-montant", "Une vente en montant sur l'année", scrSalesAmount, "Choix 3 : ce qui se vend sans produit fixé (mariages, entreprises) est un montant sur l'année, réparti par mois ; son coût suit les produits de son canal."],
      ["Previsionnel-ventes-rdv", "Une vente en rendez-vous", scrSalesMeet, "Le brunch : un prix, les participants l'hiver et l'été, la formule de recettes qui donne le coût, les dates de chaque mois (zéro quand c'est fermé) et l'extra payé à chaque date, compté dans le personnel."],
      ...(VOL ? [["Previsionnel-ventes-volumes", "Une vente par marché, produit par produit", () => scrSalesVolumes("pieces"), "Le marché, première façon : les pièces de chaque produit par marché, aux prix du canal ; le coût des recettes et l'emplacement ; le nombre de marchés de chaque mois."],
        ["Previsionnel-ventes-volumes-montant", "Une vente par marché, en montant", () => scrSalesVolumes("amount"), "Seconde façon, au choix à tout moment : ce que rapporte un marché en tout, quand le stand change d'une semaine à l'autre. Les coûts variables suivent les produits du canal, comme un montant sur l'année."]] : []),
      ["Previsionnel-vente-nouvelle", "Ajouter une vente", () => scrSales(newSale), "Les quatre façons : fréquentation × panier, volumes par produit, rendez-vous (dates × participants × prix, avec une formule de recettes pour le coût), montant sur l'année."],
      ["Previsionnel-annee", "L'année mois par mois", scrYear, "Choix 2 : le calendrier remplace le % du mois type. Les jours ouverts de chaque mois (un mois fermé, les demi-journées comptées), la saison qui donne la fréquentation, puis chaque vente et ce qui te reste, mois par mois."],
      ["Previsionnel-charges", "Les charges", () => scrCharges(false), "Choix 5 : les charges de l'établissement, celles de chaque année payées dans leur mois, le personnel, celles en part des ventes, celles du démarrage. Comme un investissement, chaque charge a sa fourchette, le montant retenu et son statut (devis, contrat, à estimer). Le personnel : des heures par mois à un coût horaire cotisations comprises, ou un extra à chaque date d'un rendez-vous. En part des ventes : un taux sur certaines ventes (la carte) ou sur toutes (emballages et hygiène hors recettes). Une charge datée change de montant (le loyer)."],
      ["Previsionnel-charges-personnel", "Le personnel et les parts des ventes", () => scrCharges(true), "La même page plus bas. Une personne payée à l'heure : son coût horaire cotisations comprises et ses heures de chaque mois, ici un renfort l'été. L'extra d'un rendez-vous se paie à chaque date. Les parts des ventes : la carte sur certaines ventes, les emballages et l'hygiène sur toutes."],
      ["Previsionnel-investissements", "Investissements", scrInvest, "Choix 4 : chaque poste avec sa fourchette, le montant retenu, son statut et sa durée d'amortissement."],
      ["Previsionnel-financement", "Financement", scrFinancing, "Choix 9 : les besoins au départ, puis ce qui les paie : l'apport, chaque prêt (emprunt bancaire, prêt d'honneur, avec son taux, sa durée et son différé) et chaque aide, versée dans son mois. Le reste sur le compte au départ."],
      ["Previsionnel-tresorerie", "Plan de trésorerie", scrCash, "Le démarrage le premier mois (apport, prêts, achats, dépôt), l'aide dans son mois, puis chaque mois : ventes, coûts, personnel, charges payées dans leur mois, cotisations, échéances et prélèvements. Sans TVA, pas de ligne de TVA ; un établissement qui la paie aurait la TVA versée (choix 8)."],
      ["Previsionnel-trois-ans", "Sur 3 ans", scr3Years, "Choix 7 : trois années, la première mois par mois, les suivantes par une évolution en % et les charges datées. C'est ce que demande une banque."],
      ["Previsionnel-scenario", "Un scénario prudent", scrScenario, "Les scénarios restent : une copie de la base avec ce qu'elle change, ici moins de clients et moins d'événements, comparée ligne à ligne."],
      ["Previsionnel-export", "Exporter le prévisionnel", () => scrExport(false), "L'export suit le dossier d'une banque : compte de résultat sur 3 ans, plan de trésorerie, plan de financement, seuil et hypothèses avec leurs notes."],
      ["Previsionnel-export-pdf", "Exporter le dossier PDF", () => scrExport(true, false, false, "top"), "Le même export, au format PDF : un dossier en A4 paysage pour la banque, ses pages au choix. L'Excel reste pour le comptable.\n\nSous « Ta présentation », les quatre faits que la page 2 du dossier met à côté du texte : l'activité, le lieu, l'ouverture et le statut, chacun une ligne courte, aucun obligatoire (validés par Bram le 2026-12-23, CPT-27.16)."],
      ["Previsionnel-export-pdf-faits-vides", "Le projet, les champs vides", () => scrExport(true, false, false, "empty"), "Vides, l'activité et l'ouverture disent ce que le dossier écrit sans elles : les ventes, le premier mois ouvert. Le lieu et le statut disent quoi donner."],
      ["Previsionnel-export-pdf-faits-pied", "La feuille défilée jusqu'en bas", () => scrExport(true, false, false, "foot"), "La feuille, plus haute que la fenêtre, défile sous son titre comme toutes les feuilles (recette de 0.3.0-rc.2) : en bas, les pages, « Annuler » et « Exporter »."],
      ...(INC ? [["Previsionnel-incomplet", "Un coût manque", () => scrSummary(null, true), "Une vente dont une recette n'a pas de prix : ici les commandes de fêtes, dont le coût suit les produits du canal Commande, et l'entremets framboise pistache sans prix de purée de framboise. Le prévisionnel ne bloque pas : il compte sans elle et le dit. Les coûts sont « au moins », la marge, le résultat et ce qui te reste « au plus », en orange ; le seuil ne peut qu'être plus haut. « Donner un prix » en haut et dans l'inspecteur."],
        ["Previsionnel-ventes-incomplet", "Une vente au coût incomplet", () => scrSalesAmount(true), "Dans Ventes, la vente porte « Coût incomplet » à la place de sa façon ; son inspecteur dit ce qui manque, avec « Donner un prix »."],
        ["Previsionnel-export-incomplet", "Exporter avec un coût incomplet", () => scrExport(true, false, true, "top"), "L'export reste possible : la feuille dit ce qui manque, avec « Donner un prix », et le dossier comme le classeur le disent en note."]] : []),
      ["Previsionnel-ia-import", "IA : un prévisionnel depuis un classeur", () => scrEmpty(importSheet()), "Usage 1 de l'assistant dans le prévisionnel. « Depuis un classeur… » sur le prévisionnel vide : un classeur Excel ou Numbers devient un brouillon.\n\nÀ gauche le classeur, à droite ce qui en est lu et ce qui ne tient pas : un total qui ne fait pas la somme de ses lignes, une échéance tapée à la main, des ventes un mois fermé, une charge déjà comptée dans les recettes. Chaque point a son geste ; une croix garde la valeur du classeur.\n\nLes formules ne sont pas reprises : Comptoir recalcule tout. Chaque valeur garde sa cellule comme source.\n\nCe qui part : le classeur. Environ 5 centimes."],
      ["Previsionnel-ia-relire", "IA : relire le prévisionnel", () => scrSummary(reviewSheet()), "Usage 2. « Relire » dans la barre : des remarques, pas des corrections. Une note qui contredit son chiffre, une charge encore à estimer, une grosse vente sur une estimation, une hausse sans note.\n\nChaque remarque ouvre le geste habituel ; une croix l'ignore. L'IA ne juge pas si le projet est bon."],
      ["Previsionnel-ia-texte", "IA : proposer la présentation", () => scrExport(true, true), "Usage 3. Dans l'export PDF, « Proposer un texte » écrit la présentation de la page 2 d'après la fiche Établissement et les hypothèses. Ses chiffres viennent de Comptoir. Une autre proposition, ou garder le sien.\n\nL'en-tête du dossier : le logo et la couleur de la fiche Établissement."],
      ...(AMEET ? [["Previsionnel-ia-demander", "IA : demander un scénario", () => scrScenario(askPalette()), "Usage 4. ⌘K, une phrase : elle devient un scénario, à côté de la base. La première ligne dit ce qui va se faire et ce que ça donne, calculé par Comptoir ; ⏎ crée le scénario par la même commande qu'à la main, ⌘Z le défait.\n\nCe qui part : la phrase et le nom des ventes. Une fraction de centime."]] : []),
      ...SHEETS,
      ...expandPdf(PDF),
      // shown with the example only: a case of its own, not a page of the dossier
      ...(EX === EXAMPLE ? DEMO : []),
    ],
  };
}

export const SCREENS_M4 = forecast(EXAMPLE).screens.map(([key, title, build]) => [key, "Prévisionnel", title, build, "M4"]);
