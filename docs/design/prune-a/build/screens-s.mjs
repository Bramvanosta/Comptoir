// The screens of milestone S, drawn ahead of its tickets. Rows as in SCREENS: [key, area, title, build, milestone].
// S: a synchronisation server, the same core in a server mode, deployed by whoever runs it; a second station
// shares the data, the last write wins; the server also serves a remote MCP endpoint for an assistant on the web
// (docs/decisions.md, "A desktop application", "The assistant from ChatGPT on the web"). Every screen is a proposal.
import { X, T, NAV, screen, B, sec, isec, label, tf, recipeToolbar, recipeGroups, ACTORS, ev, nalert, sgroup, srow, toggle, TABS, glyph, popHead } from "./screens.mjs";

// ---------- the sidebar's foot: the state of the synchronisation ----------
// the dot sits on the plum of the sidebar in both appearances, so it takes the tones of the dark theme
const DOT = { off: "#f1b862", down: "#ff9368" };
const FOOT = {
  sync: ["Synchronisé", "à 14:20, avec sync.exemple.fr"],
  off: ["Hors ligne", "3 changements en attente"],
  down: ["Serveur injoignable", "depuis 13:05, 3 changements en attente"],
};
const sideS = (current, currentItem, state = "sync", pill = true) => T("div", { style: DOT[state] ? { "--status-online": DOT[state] } : {} },
  X("Sidebar", { venue: "Pâtisserie exemple", current, ...(currentItem ? { currentItem } : {}), nav: NAV(pill), status: FOOT[state][0], statusDetail: FOOT[state][1] }));
const recS = (state, over) => screen({ side: sideS("rec", null, state), toolbar: recipeToolbar, content: recipeGroups, over });

// ---------- the settings, with a tab for the synchronisation ----------
// as `settings` of screens.mjs, one tab more; the glyphs are Lucide's cloud and the ones screens.mjs carries
const CLOUD = [["path", { d: "M17.5 19H9a7 7 0 1 1 6.71-9h1.79a4.5 4.5 0 1 1 0 9Z" }]];
const cloud = (size) => T("svg", { width: size, height: size, fill: "none", stroke: "currentColor", strokeWidth: 1.75, strokeLinecap: "round", strokeLinejoin: "round", "aria-hidden": "true", style: { flex: "none" } },
  T("g", { transform: `scale(${size / 24})` }, CLOUD.map(([tag, a]) => T(tag, a))));
const TABS_S = [...TABS.slice(0, 3), ["Synchronisation", "cloud"], TABS[3]];
const settingsS = (tab, pane, top = 96) => T("div", { style: { position: "absolute", zIndex: 40, left: "50%", top, width: 620, marginLeft: -310, borderRadius: 16, overflow: "hidden", background: "var(--bg)", boxShadow: "var(--shadow-window)" } },
  T("div", { style: { position: "relative", padding: "12px 0 10px", display: "flex", flexDirection: "column", alignItems: "center", gap: 8, background: "var(--surface)", borderBottom: "1px solid var(--line)" } },
    T("div", { className: "pa-lights", style: { left: 14, top: 14 }, "aria-hidden": "true" }, T("i", {}), T("i", {}), T("i", { style: { background: "var(--line-strong)" } })),
    T("b", { style: { fontSize: 13 } }, tab),
    T("div", { style: { display: "flex", gap: 4 } }, TABS_S.map(([n, g, ic]) => T("div", { style: { width: 100, padding: "5px 0 4px", borderRadius: 8, display: "flex", flexDirection: "column", alignItems: "center", gap: 3, fontSize: 11, ...(n === tab ? { background: "var(--selected)", color: "var(--accent)", fontWeight: 600 } : { color: "var(--muted)" }) } },
      g === "cloud" ? cloud(22) : g ? glyph(g, 22) : X("Icon", { name: ic, size: 22 }), n)))),
  T("div", { style: { padding: 24, display: "flex", flexDirection: "column", gap: 16 } }, pane));

const dot = (c) => T("span", { style: { width: 8, height: 8, borderRadius: 4, background: c, flex: "none" } });
const mono = (text) => T("span", { className: "pa-num", style: { fontFamily: "ui-monospace, Menlo, monospace", fontSize: 12 } }, text);
const head = (text, ...end) => T("div", { style: { display: "flex", alignItems: "center", justifyContent: "space-between", marginBottom: -8 } }, label(text), ...end);
const badge = (hue, icon) => X("Badge", { hue, icon, size: 28 });

// not linked: the station alone, the address and the key of a server
const paneAlone = (filled) => [
  sgroup([badge("slate", "user"), ...srow("Ce poste", "Poste 7f3a, seul sur ses données")]),
  head("Se relier à un serveur"),
  sgroup(srow("Adresse", null, tf(filled ? "https://sync.exemple.fr" : "", { width: 280, ...(filled ? {} : { placeholder: "https://", focused: true }) })),
    srow("Clé du poste", "Donnée par le serveur", tf(filled ? "••••••••••••••••••••" : "", { width: 280, ...(filled ? { focused: true } : { placeholder: "Colle la clé" }) }))),
  X("Actions", {}, B("Se relier", { variant: "primary", ...(filled ? {} : { disabled: true }) })),
];
// linked: the server, the stations that share the data
const paneLinked = [
  sgroup(srow("sync.exemple.fr", "Relié, synchronisé aujourd'hui à 14:20", dot("var(--status-online)")),
    srow("Synchroniser automatiquement", "À chaque changement, et toutes les 5 minutes", toggle(true))),
  head("Postes", T("span", { className: "pa-hint" }, "2")),
  sgroup([badge("slate", "user"), ...srow("Ce poste", "Poste 7f3a, ce Mac", T("span", { className: "pa-hint" }, "maintenant"))],
    [badge("grey", "user"), ...srow("Autre poste 00b2", "Vu aujourd'hui à 14:18", B("Retirer…", { size: "small" }))]),
  T("div", { style: { display: "flex", justifyContent: "space-between" } }, B("Se délier…"), B("Synchroniser maintenant")),
];

// ---------- the foot opened: what waits for the server ----------
const WAIT = [["gold", "beurre", "Beurre doux 82 %", "nouveau prix, 13:12"], ["gold", "tartelette", "Tartelette citron meringuée", "modifiée, 13:40"], ["green", "citron", "Citron vert", "créé, 13:52"]];
const waitList = T("div", { style: { display: "flex", flexDirection: "column", gap: 2, margin: "0 -6px" } }, WAIT.map(([hue, icon, t, d]) =>
  T("div", { className: "pa-row", style: { minHeight: 0, padding: "6px 8px", gap: 10 } }, X("Badge", { hue, icon, size: 24 }), T("div", { className: "pa-row-text" }, T("b", {}, t), T("small", {}, d)))));
// a popover of the foot, above it: the `pop` of screens.mjs, held by its bottom
const footPop = (title, meta, hint, ...actions) => T("div", { style: { position: "absolute", zIndex: 30, left: 12, bottom: 72, width: 300, padding: 16, boxSizing: "border-box", borderRadius: 12, background: "var(--surface)", boxShadow: "var(--shadow-sheet)", display: "flex", flexDirection: "column", gap: 12 } }, popHead(title, meta), label("En attente, 3"), waitList,
  T("span", { className: "pa-hint" }, hint), X("Actions", {}, ...actions));
const offPop = footPop("Hors ligne", "depuis 13:05", "Gardés sur ce poste, envoyés au retour du réseau.", B("Réessayer", { size: "small" }));
const downPop = footPop("Serveur injoignable", "sync.exemple.fr", "Le réseau marche, le serveur ne répond pas. Gardés sur ce poste.", B("Réglages…", { size: "small" }), B("Réessayer", { size: "small", variant: "primary" }));

// ---------- Activité: a change written over by another station ----------
const scrActOver = () => screen({ side: sideS("act"),
  toolbar: X("Toolbar", { title: "Activité", subtitle: "Ce qui a changé, du plus récent au plus ancien" }),
  content: [
    T("div", { style: { display: "flex", gap: 8 } }, ACTORS.map((a, i) => X("Chip", { selected: i === 0, count: a[3], ...(a[1] ? { hue: a[1], icon: a[2] } : {}) }, a[0]))),
    sec("Aujourd'hui", "", X("List", {},
      ev("blue", "bot", "Assistant exemple", "a ajouté un prix à", "Beurre doux 82 %", "Laiterie exemple, plaque de 1 kg : 9,10 € devient 9,40 €.", "14:12"),
      ev("grey", "user", "Autre poste 00b2", "a modifié", "Tartelette citron meringuée", "Crème citron : 550 g devient 580 g. Écrit hors ligne, reçu à 11:41.", "11:35", true),
      X("EventRow", { hue: "slate", icon: "user", actor: "Ce poste", verb: "a modifié", object: "Tartelette citron meringuée", detail: "Crème citron : 550 g devient 600 g.", time: "11:32" }, X("Tag", { tone: "warn" }, "remplacé à 11:41")),
      ev("slate", "user", "Ce poste", "a créé l'article", "Citron vert", "Ingrédient, en grammes.", "11:05"))),
    sec("Lundi 30 novembre", "", X("List", {},
      ev("grey", "user", "Autre poste 00b2", "a ajouté une offre de Primeur exemple à", "Framboise surgelée", "Carton de 2,5 kg.", "17:45"),
      ev("grey", "cpu", "Système", "a relié ce poste à", "sync.exemple.fr", "Les données du serveur ont remplacé celles de ce poste. Une copie gardée.", "09:02"))),
  ],
  inspector: [
    X("InspectorHeader", { hue: "gold", icon: "tartelette", title: "Tartelette citron meringuée", subtitle: "Modifiée par Autre poste 00b2 à 11:35" }),
    isec("Le changement", "", X("List", {}, X("ListRow", { hue: "lavender", icon: "citron", title: "Crème citron", subtitle: "quantité" }, X("Change", { before: "550 g", after: "580 g" })))),
    isec("Écrit par-dessus", "la dernière écriture gagne", X("Lines", {},
      X("Line", { label: "Ce poste", detail: "11:32, reçu par le serveur à 11:33", value: "600 g", valueTone: "muted" }),
      X("Line", { label: "Autre poste 00b2", detail: "11:35, hors ligne, reçu à 11:41", value: "580 g" }),
      X("Line", { label: "Reste", value: "580 g", total: true })),
      X("Actions", {}, B("Remettre 600 g"))),
    isec("Ce que ça change", "", X("Lines", {},
      X("Line", { label: "Coût par pièce", before: "3,74 €", value: "3,70 €" }),
      X("Line", { label: "Salon de thé", before: "40,3 %", value: "41,0 %", valueTone: "good" }))),
  ] });

// ---------- the assistant on the web, through the server ----------
const local = sgroup(srow("Sur ce Mac", "Assistant exemple, par le serveur MCP local", dot("var(--status-online)")));
const paneWeb = (key) => [
  local,
  head("Sur le web, par sync.exemple.fr"),
  sgroup(srow("Adresse", null, mono("https://sync.exemple.fr/mcp"), B("Copier", { size: "small" })),
    srow("Écritures à valider", "Elles attendent dans Activité, « À valider »", toggle(true))),
  head("Clés", T("span", { className: "pa-hint" }, key ? "2" : "1")),
  sgroup(...[
    [badge("blue", "bot"), ...srow("Assistant web exemple", "Créée le 2 déc., dernière demande aujourd'hui à 10:05", B("Révoquer…", { size: "small" }))],
    key ? [badge("blue", "key-round"), T("div", { style: { flex: 1, minWidth: 0, display: "flex", flexDirection: "column", gap: 8, padding: "4px 0" } },
      T("div", {}, "Assistant exemple, au bureau"),
      T("div", { style: { display: "flex", gap: 8, alignItems: "center" } },
        T("div", { style: { flex: 1, borderRadius: 8, background: "var(--surface-sunken)", boxShadow: "0 0 0 1px var(--line)", padding: "6px 10px" } }, mono("cpt_exemple_4f9a2c71e0b8d35a")),
        B("Copier", { size: "small", variant: "primary" })),
      T("span", { className: "pa-hint" }, "Montrée une seule fois."))] : null,
    key ? null : srow("Nouvelle clé", null, B("Créer une clé…", { size: "small", icon: "plus" }))].filter(Boolean)),
  // the AI settings of the Assistant tab (screens.mjs, PANES), folded to one row here
  head("IA dans Comptoir"),
  sgroup(srow("Lecture par IA", "Clé API dans le trousseau de ce Mac, 41 lectures en décembre", toggle(true))),
];

const S = (key, title, build) => [key, "Synchronisation", title + ", proposé", build, "S"];
export const SCREENS_S = [
  S("S-reglages-seul", "Réglages, Synchronisation : ce poste seul", () => recS("sync", settingsS("Synchronisation", paneAlone(false)))),
  S("S-relier", "Se relier à un serveur", () => recS("sync", settingsS("Synchronisation", paneAlone(true)))),
  S("S-rejoindre", "Rejoindre : remplacer les données de ce poste", () => recS("sync", [settingsS("Synchronisation", paneAlone(true)),
    nalert({ top: 230, width: 300, title: "Remplacer les données de ce poste par celles du serveur ?", text: "Le serveur a 15 articles et 17 recettes, venus d'Autre poste 00b2. Les 2 articles de ce poste seront remplacés. Une copie de ce poste est gardée.", buttons: [["Remplacer", "danger"], ["Annuler", "default"]] })])),
  S("S-reglages-relie", "Réglages, Synchronisation : relié, deux postes", () => recS("sync", settingsS("Synchronisation", paneLinked))),
  S("S-delier", "Se délier du serveur", () => recS("sync", [settingsS("Synchronisation", paneLinked),
    nalert({ top: 230, width: 300, title: "Se délier de sync.exemple.fr ?", text: "Ce poste garde ses données, mais ne reçoit plus celles d'Autre poste 00b2.", buttons: [["Se délier", "danger"], ["Annuler", "default"]] })])),
  S("S-hors-ligne", "Hors ligne, changements en attente", () => recS("off", offPop)),
  S("S-injoignable", "Serveur injoignable", () => recS("down", downPop)),
  S("S-activite-ecrase", "Activité : un changement écrit par-dessus", scrActOver),
  S("S-assistant-web", "Réglages, Assistant : sur le web, par le serveur", () => recS("sync", settingsS("Assistant", paneWeb(false)))),
  S("S-assistant-web-cle", "Réglages, Assistant : une clé créée", () => recS("sync", settingsS("Assistant", paneWeb(true)))),
];
