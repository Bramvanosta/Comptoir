// The screens of milestone S, redrawn on 2026-12-23 on Bram's answers ("The choices of the synchronisation (S)" of
// docs/decisions.md) and shown on the canvas page "En cours" (in-progress.mjs) until he validates them; then they
// become the reference rows of SCREENS_S. S: a synchronisation server, the same core in a server mode, deployed by
// whoever runs it; linked stations share the venue's data, the last write wins per field; the server also serves a
// remote MCP endpoint for an assistant on the web, signed in by OAuth with a code made on a linked station.
// Example data only: Pâtisserie exemple, its two Macs "Mac du comptoir" (this one) and "Mac de l'atelier", the
// server sync.exemple.fr, the codes and keys made up.
import { X, T, NAV, screen, B, sec, isec, label, field, tf, recipeToolbar, recipeGroups, ev, nalert, sgroup, srow, toggle, glyph, popHead, desk, appIcon, BLUE } from "./screens.mjs";

const HERE = "Mac du comptoir";
const OTHER = "Mac de l'atelier";
const SERVER = "sync.exemple.fr";

// ---------- the sidebar's foot: the state of the synchronisation ----------
// the dot sits on the plum of the sidebar in both appearances, so it takes the tones of the dark theme
const DOT = { off: "#f1b862", down: "#ff9368", update: "#ff9368", old: "#ff9368", first: "#f1b862" };
const FOOT = {
  sync: ["Synchronisé", `à 14:20, avec ${SERVER}`],
  off: ["Hors ligne", "3 changements en attente"],
  down: ["Serveur injoignable", "depuis 13:05, 3 changements en attente"],
  update: ["Serveur à mettre à jour", "3 changements en attente"],
  old: ["Poste à mettre à jour", "2 changements en attente"],
  first: ["Envoi au serveur", "1 512 modifications sur 2 310"],
};
const sideS = (current, state = "sync") => T("div", { style: DOT[state] ? { "--status-online": DOT[state] } : {} },
  X("Sidebar", { venue: "Pâtisserie exemple", current, nav: NAV(true), status: FOOT[state][0], statusDetail: FOOT[state][1] }));
const recS = (state, over) => screen({ side: sideS("rec", state), toolbar: recipeToolbar, content: recipeGroups, over });

// ---------- Réglages, with a tab for the synchronisation ----------
// the tabs of today's Réglages (Général, Établissement, Données, Assistant, Mises à jour) and Synchronisation before
// the last; the glyphs are Lucide's cloud and the ones screens.mjs carries
const CLOUD = [["path", { d: "M17.5 19H9a7 7 0 1 1 6.71-9h1.79a4.5 4.5 0 1 1 0 9Z" }]];
const cloud = (size) => T("svg", { width: size, height: size, fill: "none", stroke: "currentColor", strokeWidth: 1.75, strokeLinecap: "round", strokeLinejoin: "round", "aria-hidden": "true", style: { flex: "none" } },
  T("g", { transform: `scale(${size / 24})` }, CLOUD.map(([tag, a]) => T(tag, a))));
const TABS_S = [["Général", "gear"], ["Établissement", null, "store"], ["Données", "database"], ["Assistant", null, "bot"], ["Synchronisation", "cloud"], ["Mises à jour", "refresh"]];
const settingsS = (tab, pane, top = 84) => T("div", { style: { position: "absolute", zIndex: 40, left: "50%", top, width: 640, marginLeft: -320, borderRadius: 16, overflow: "hidden", background: "var(--bg)", boxShadow: "var(--shadow-window)" } },
  T("div", { style: { position: "relative", padding: "12px 0 10px", display: "flex", flexDirection: "column", alignItems: "center", gap: 8, background: "var(--surface)", borderBottom: "1px solid var(--line)" } },
    T("div", { className: "pa-lights", style: { left: 14, top: 14 }, "aria-hidden": "true" }, T("i", {}), T("i", {}), T("i", { style: { background: "var(--line-strong)" } })),
    T("b", { style: { fontSize: 13 } }, tab),
    T("div", { style: { display: "flex", gap: 4 } }, TABS_S.map(([n, g, ic]) => T("div", { style: { width: 96, padding: "5px 0 4px", borderRadius: 8, display: "flex", flexDirection: "column", alignItems: "center", gap: 3, fontSize: 11, ...(n === tab ? { background: "var(--selected)", color: "var(--accent)", fontWeight: 600 } : { color: "var(--muted)" }) } },
      g === "cloud" ? cloud(22) : g ? glyph(g, 22) : X("Icon", { name: ic, size: 22 }), n)))),
  T("div", { style: { padding: 24, display: "flex", flexDirection: "column", gap: 16 } }, pane));

const dot = (c) => T("span", { style: { width: 8, height: 8, borderRadius: 4, background: c, flex: "none" } });
const mono = (text, size = 12) => T("span", { className: "pa-num", style: { fontFamily: "ui-monospace, Menlo, monospace", fontSize: size } }, text);
const head = (text, ...end) => T("div", { style: { display: "flex", alignItems: "center", justifyContent: "space-between", marginBottom: -8 } }, label(text), ...end);
const badge = (hue, icon) => X("Badge", { hue, icon, size: 28 });
const hint = (text) => T("span", { className: "pa-hint" }, text);
// a bar of progress, on the tokens: its track, then what is done in plum
const progress = (share) => T("div", { role: "progressbar", "aria-valuenow": Math.round(share * 100), style: { height: 6, borderRadius: 3, background: "var(--track)", overflow: "hidden" } },
  T("div", { style: { width: `${share * 100}%`, height: "100%", borderRadius: 3, background: "var(--accent)" } }));

// ---------- not linked: the station alone, then its name, the address and the key of a server ----------
const paneAlone = (filled) => [
  sgroup([badge("slate", "user"), ...srow("Ce poste", "Seul sur ses données")]),
  head("Se relier à un serveur"),
  sgroup(srow("Nom de ce poste", "Ce que les autres postes et Activité diront", tf(HERE, { width: 280 })),
    srow("Adresse du serveur", null, tf(filled ? `https://${SERVER}` : "", { width: 280, ...(filled ? {} : { placeholder: "https://", focused: true }) })),
    srow("Clé du poste", "Donnée par le serveur ou par un poste relié", tf(filled ? "K7Q4-M2XD-9HFA-PL3E" : "", { width: 280, ...(filled ? { focused: true } : { placeholder: "Colle ou tape la clé" }) }))),
  X("Actions", {}, B("Se relier", { variant: "primary", ...(filled ? {} : { disabled: true }) })),
];

// ---------- linked: the server, the stations that share the data ----------
const serverRow = (detail = "Relié, synchronisé aujourd'hui à 14:20", tone = "var(--status-online)") => srow(SERVER, detail, dot(tone));
const stations = (other = true) => [
  head("Postes", hint(other ? "2" : "1")),
  sgroup([badge("slate", "user"), ...srow(HERE, "Ce poste", B("Renommer", { size: "small" }))],
    ...(other ? [[badge("grey", "user"), ...srow(OTHER, "Vu aujourd'hui à 14:18", B("Retirer", { size: "small" }))]] : []),
    srow("Ajouter un poste", "Un autre Mac, ou plus tard un téléphone", B("Clé pour un autre poste", { size: "small", icon: "plus" }))),
];
const paneLinked = [
  sgroup(serverRow("Relié, synchronisé aujourd'hui à 14:20. À chaque changement, et toutes les 5 minutes")),
  ...stations(),
  T("div", { style: { display: "flex", justifyContent: "space-between" } }, B("Se délier"), B("Synchroniser maintenant")),
];

// ---------- a key for the next station: as text and as a QR code ----------
// the QR code is an image: dark on white in both appearances, so that it reads (as the menu's of ideas-vente.mjs)
const QR = (() => {
  const n = 25;
  const inFinder = (x, y) => { for (const [a, b] of [[0, 0], [n - 7, 0], [0, n - 7]]) { if (x >= a && x < a + 7 && y >= b && y < b + 7) { const i = x - a, j = y - b; return i === 0 || i === 6 || j === 0 || j === 6 || (i >= 2 && i <= 4 && j >= 2 && j <= 4); } } return null; };
  const cells = [];
  for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) {
    const f = inFinder(x, y);
    const on = f === null ? ((x * 11 + y * 5 + x * y * 7) % 9) < 4 : f;
    cells.push(T("i", { style: { background: on ? "#1b1220" : "transparent" } }));
  }
  return T("div", { role: "img", "aria-label": "QR code de la clé", style: { width: 132, height: 132, flex: "none", padding: 10, boxSizing: "border-box", background: "#ffffff", border: "1px solid var(--line)", borderRadius: 10, display: "grid", gridTemplateColumns: `repeat(${n}, 1fr)`, gridTemplateRows: `repeat(${n}, 1fr)` } }, ...cells);
})();
const keySheet = X("Sheet", { x: 330, width: 620, hue: "slate", icon: "key-round", title: "Une clé pour un autre poste", text: `Sur l'autre Mac : Réglages, Synchronisation, puis tape-la avec l'adresse ${SERVER}. Sur un téléphone, scanne le code.` },
  X("SheetPart", {}, T("div", { style: { display: "flex", gap: 20, alignItems: "center" } }, QR,
    T("div", { style: { flex: 1, minWidth: 0, display: "flex", flexDirection: "column", gap: 10 } },
      label("La clé"),
      T("div", { style: { display: "flex", gap: 8, alignItems: "center" } },
        T("div", { style: { flex: 1, borderRadius: 8, background: "var(--surface-sunken)", boxShadow: "0 0 0 1px var(--line)", padding: "8px 12px" } }, mono("R2WN-6TJC-Q8VB-4KME", 15)),
        B("Copier", { size: "small" })),
      hint("Valable encore 9 min, pour un seul poste. Elle ne se montre qu'ici."),
    ))),
  X("Actions", {}, B("Annuler la clé"), B("OK", { variant: "primary" })));

// a sheet of Réglages drops from under its tabs: the window's head ends 103 points under its top
const overSettings = (sheet, top = 84) => T("div", { style: { position: "absolute", zIndex: 50, left: 0, right: 0, top: top + 103 - 60 } }, sheet);

// ---------- the first station fills an empty server ----------
const paneFirst = (done) => [
  sgroup(serverRow(done ? "Relié, synchronisé aujourd'hui à 09:04" : "Relié, premier envoi en cours", done ? "var(--status-online)" : DOT.off)),
  done
    ? X("Callout", { tone: "info", compact: true, icon: "check", title: "Le serveur a les données de ce poste" },
      T("p", {}, "15 articles, 17 recettes, 4 canaux, l'établissement et son prévisionnel, et les 2 310 modifications du journal. Un autre poste qui se relie prendra ces données."))
    : T("div", { style: { display: "flex", flexDirection: "column", gap: 8, padding: "14px 16px", borderRadius: 10, background: "var(--surface)", boxShadow: "0 0 0 1px var(--line)" } },
      T("div", { style: { display: "flex", justifyContent: "space-between" } }, T("b", {}, "Premier envoi au serveur"), hint("1 512 sur 2 310 modifications")),
      progress(0.65),
      hint("Le serveur était vide : il prend tout ce poste, le journal compris. Tu peux continuer à travailler.")),
  ...stations(false),
];

// ---------- the foot opened: what waits for the server ----------
const WAIT = [["gold", "beurre", "Beurre doux 82 %", "nouveau prix, 13:12"], ["gold", "tartelette", "Tartelette citron meringuée", "modifiée, 13:40"], ["green", "citron", "Citron vert", "créé, 13:52"]];
const waitList = T("div", { style: { display: "flex", flexDirection: "column", gap: 2, margin: "0 -6px" } }, WAIT.map(([hue, icon, t, d]) =>
  T("div", { className: "pa-row", style: { minHeight: 0, padding: "6px 8px", gap: 10 } }, X("Badge", { hue, icon, size: 24 }), T("div", { className: "pa-row-text" }, T("b", {}, t), T("small", {}, d)))));
// a popover of the foot, above it: the `pop` of screens.mjs, held by its bottom
const footPop = (title, meta, text, ...actions) => T("div", { style: { position: "absolute", zIndex: 30, left: 12, bottom: 72, width: 300, padding: 16, boxSizing: "border-box", borderRadius: 12, background: "var(--surface)", boxShadow: "var(--shadow-sheet)", display: "flex", flexDirection: "column", gap: 12 } }, popHead(title, meta), label("En attente, 3"), waitList,
  hint(text), X("Actions", {}, ...actions));
const offPop = footPop("Hors ligne", "depuis 13:05", "Gardés sur ce poste, envoyés au retour du réseau.", B("Réessayer", { size: "small" }));
const downPop = footPop("Serveur injoignable", SERVER, "Le réseau marche, le serveur ne répond pas. Gardés sur ce poste.", B("Réglages", { size: "small" }), B("Réessayer", { size: "small", variant: "primary" }));
const updatePop = footPop("Le serveur doit être mis à jour", SERVER, "Ce poste a une version plus récente des données que le serveur. Tes changements restent ici et partent dès qu'il est à jour.", B("Comment faire", { size: "small" }));

// ---------- the application to update: Réglages says it, the foot too ----------
const paneOld = [
  sgroup(serverRow("Relié, en attente depuis 08:40", DOT.down)),
  X("Callout", { tone: "warn", icon: "refresh-cw", title: "Ce poste doit être mis à jour" },
    T("p", {}, "Le serveur a une version plus récente des données que ce poste. Tu travailles comme d'habitude ; tes 2 changements partent dès que ce poste est à jour."),
    X("Actions", { align: "start" }, B("Rechercher la mise à jour", { size: "small", variant: "primary" }))),
  ...stations(),
];

// ---------- Activité, across stations ----------
const actTb = (sub) => X("Toolbar", { title: "Activité", subtitle: sub }, X("Segmented", { items: ["Tout", "Ce poste", OTHER, "Assistant exemple"], label: "Qui" }), X("SearchField", { placeholder: "Chercher", shortcut: "⌘F", width: 160 }));
const scrAct = (content, inspector, over) => screen({ side: sideS("act"), toolbar: actTb("Ce qui a changé, du plus récent au plus ancien"), content, inspector, over });
const linkedEv = ev("grey", "cpu", "Système", "a relié ce poste à", SERVER, "Les données du serveur ont remplacé celles de ce poste. Une copie gardée.", "09:02");

// a change written over by another station, per field
const overInspector = [
  X("InspectorHeader", { hue: "gold", icon: "tartelette", title: "Tartelette citron meringuée", subtitle: `Modifiée par ${OTHER} à 11:35` }),
  isec("Le changement", "", X("List", {}, X("ListRow", { hue: "lavender", icon: "citron", title: "Crème citron", subtitle: "quantité" }, X("Change", { before: "550 g", after: "580 g" })))),
  isec("Écrit par-dessus", "la dernière écriture gagne", X("Lines", {},
    X("Line", { label: "Ce poste", detail: "11:32, reçu par le serveur à 11:33", value: "600 g", valueTone: "muted" }),
    X("Line", { label: OTHER, detail: "11:35, hors ligne, reçu à 11:41", value: "580 g" }),
    X("Line", { label: "Reste", value: "580 g", total: true })),
    X("Actions", {}, B("Remettre 600 g"))),
  isec("Ce que ça change", "", X("Lines", {},
    X("Line", { label: "Coût par pièce", before: "3,74 €", value: "3,70 €" }),
    X("Line", { label: "Salon de thé", before: "40,3 %", value: "41,0 %", valueTone: "good" }))),
];
const scrActOver = () => scrAct([
  sec("Aujourd'hui", "", X("List", {},
    ev("blue", "bot", "Assistant exemple", "a ajouté un prix à", "Beurre doux 82 %", "Laiterie exemple, plaque de 1 kg : 9,10 € devient 9,40 €.", "14:12"),
    ev("grey", "user", OTHER, "a modifié", "Tartelette citron meringuée", "Crème citron : 550 g devient 580 g. Écrit hors ligne, reçu à 11:41.", "11:35", true),
    X("EventRow", { hue: "slate", icon: "user", actor: "Ce poste", verb: "a modifié", object: "Tartelette citron meringuée", detail: "Crème citron : 550 g devient 600 g.", time: "11:32" }, X("Tag", { tone: "warn" }, "écrit par-dessus à 11:41")),
    ev("slate", "user", "Ce poste", "a créé l'article", "Citron vert", "Ingrédient, en grammes.", "11:05"))),
  sec("Lundi 30 novembre", "", X("List", {},
    ev("grey", "user", OTHER, "a ajouté une offre de Primeur exemple à", "Framboise surgelée", "Carton de 2,5 kg.", "17:45"), linkedEv)),
], overInspector);

// a write not kept: a place taken, one price per offer and per day
const keptOut = X("EventRow", { hue: "slate", icon: "user", actor: "Ce poste", verb: "a ajouté un prix à", object: "Beurre doux 82 %", detail: "Laiterie exemple, plaque de 1 kg : 9,30 € le 12 déc. Écrit hors ligne.", time: "10:52", selected: true }, X("Tag", { tone: "warn" }, "pas gardé"));
const scrActNotKept = () => scrAct([
  sec("Aujourd'hui", "", X("List", {},
    ev("grey", "cpu", "Système", "n'a pas gardé un changement de", "ce poste", "Le prix de 9,30 € de Beurre doux 82 % : un autre prix existe ce jour-là.", "11:41"),
    ev("grey", "user", OTHER, "a ajouté un prix à", "Beurre doux 82 %", "Laiterie exemple, plaque de 1 kg : 9,10 € devient 9,40 €, le 12 déc.", "10:58"),
    keptOut,
    ev("slate", "user", "Ce poste", "a créé l'article", "Citron vert", "Ingrédient, en grammes.", "10:05"))),
  sec("Lundi 30 novembre", "", X("List", {}, linkedEv)),
], [
  X("InspectorHeader", { hue: "gold", icon: "beurre", title: "Beurre doux 82 %", subtitle: "Prix ajouté par ce poste à 10:52, hors ligne" }),
  isec("", "", X("Callout", { tone: "warn", compact: true, icon: "triangle-alert", title: "Pas gardé" },
    T("p", {}, `Laiterie exemple a déjà un prix le 12 déc. pour la plaque de 1 kg, ajouté par ${OTHER} à 10:58 et reçu par le serveur avant le tien. Une offre a un seul prix par jour.`))),
  isec("Les deux prix", "le 12 déc.", X("Lines", {},
    X("Line", { label: "Ce poste", detail: "10:52, reçu à 11:41", value: "9,30 €", valueTone: "muted" }),
    X("Line", { label: OTHER, detail: "10:58, reçu à 11:02", value: "9,40 €" }),
    X("Line", { label: "Reste", value: "9,40 €", total: true }))),
  isec("", "", X("Text", { tone: "muted", size: "small" }, "Le tien n'a rien changé, sur aucun poste. Pour le garder, change le prix du 12 déc."),
    X("Actions", { align: "start" }, B("Mettre 9,30 € le 12 déc."))),
]);

// an article made distinct: two "Beurre doux" created apart, the second renamed, merged with the merge of M3
const DISTINCT = [
  ev("grey", "cpu", "Système", "a renommé", "Beurre doux (2)", `Ce poste et ${OTHER} ont créé « Beurre doux » chacun de leur côté. Celui de ce poste est arrivé second.`, "11:41"),
  ev("grey", "user", OTHER, "a créé l'article", "Beurre doux", "Ingrédient, en grammes. Reçu à 10:20.", "10:15"),
];
const distinctRow = (sel) => X("EventRow", { hue: "slate", icon: "user", actor: "Ce poste", verb: "a créé l'article", object: "Beurre doux", detail: "Ingrédient, en grammes, une offre de Laiterie exemple. Écrit hors ligne.", time: "10:31", ...(sel ? { selected: true } : {}) }, X("Tag", {}, "devenu Beurre doux (2)"));
const distinctInspector = [
  X("InspectorHeader", { hue: "gold", icon: "beurre", title: "Beurre doux (2)", tags: ["Ingrédient", "En grammes", "1 recette"] }),
  isec("", "", X("Callout", { tone: "info", compact: true, title: "Un nom pris" },
    T("p", {}, `${OTHER} avait déjà créé « Beurre doux », reçu par le serveur avant celui-ci. Rien n'est perdu : celui de ce poste garde son offre et sa recette sous le nom « Beurre doux (2) ».`))),
  isec("Les deux articles", "", X("Lines", {},
    X("Line", { label: "Beurre doux", detail: `de ${OTHER}, 1 offre`, value: "Sablé breton" }),
    X("Line", { label: "Beurre doux (2)", detail: "de ce poste, 1 offre", value: "Financier noisette" }))),
  isec("", "", X("Text", { tone: "muted", size: "small" }, "C'est le même beurre ? Fusionne-les : les recettes et les offres passent à celui que tu gardes."),
    X("Actions", { align: "start" }, B("Renommer"), B("Fusionner", { variant: "primary" }))),
];
const scrActDistinct = () => scrAct([sec("Aujourd'hui", "", X("List", {}, DISTINCT[0], distinctRow(true), DISTINCT[1])), sec("Lundi 30 novembre", "", X("List", {}, linkedEv))], distinctInspector);
const mergeSheet = X("Sheet", { x: 436, width: 600, hue: "gold", icon: "beurre", title: "Fusionner Beurre doux (2)", text: "Beurre doux (2) disparaît : ses recettes et ses offres passent à l'article que tu gardes." },
  X("SheetPart", {}, X("FieldGrid", {}, field("Garder", X("PopUpButton", { fill: true, icon: "beurre", value: "Beurre doux" }), "Du même type, Ingrédient. Ses offres et ses prix restent les siens."))),
  X("SheetPart", { divided: true, label: "Ce que la fusion change" }, X("Lines", {},
    X("Line", { label: "Financier noisette", detail: "Beurre doux (2) devient Beurre doux", value: "0,71 € / pièce" }),
    X("Line", { label: "Offres reprises", detail: "Laiterie exemple, plaque de 1 kg", value: "1" }),
    X("Line", { label: "Offre retenue", detail: "celle de Beurre doux", value: "Laiterie exemple" }))),
  X("SheetPart", {}, X("Text", { tone: "muted", size: "small" }, "La fusion part vers le serveur et les autres postes comme tout changement. Elle s'annule depuis Activité.")),
  X("Actions", {}, B("Annuler"), B("Fusionner", { variant: "primary" })));
const scrActMerge = () => scrAct([sec("Aujourd'hui", "", X("List", {}, DISTINCT[0], distinctRow(true), DISTINCT[1])), sec("Lundi 30 novembre", "", X("List", {}, linkedEv))], distinctInspector, mergeSheet);

// undoing a write of another station: today's sheet, with what an undo across stations adds
const otherPrice = (sel, tag) => X("EventRow", { hue: "grey", icon: "user", actor: OTHER, verb: "a ajouté un prix à", object: "Beurre doux 82 %", detail: "Laiterie exemple, plaque de 1 kg : 9,10 € devient 9,40 €.", time: "14:12", ...(sel ? { selected: true } : {}) }, tag ? X("Tag", {}, tag) : null);
const undoOtherSheet = X("Sheet", { x: 526, width: 460, hue: "grey", icon: "history", title: `Annuler ce changement de ${OTHER} ?`, text: "Le prix de 9,40 € du 12 nov. est retiré : 9,10 € redevient le prix actuel de Beurre doux 82 %. 6 recettes changent de coût." },
  X("SheetPart", {}, X("Text", { tone: "muted", size: "small" }, `L'annulation part vers le serveur et ${OTHER}. Si ce prix a changé là-bas entre-temps, elle n'est pas gardée et Activité le dit.`)),
  X("Actions", {}, B("Garder"), B("Annuler le changement", { variant: "primary" })));
const scrActUndoOther = () => scrAct([sec("Aujourd'hui", "", X("List", {},
  otherPrice(true),
  ev("blue", "bot", "Assistant exemple", "a créé la recette", "Financier noisette", "8 composants, 5 étapes.", "14:10"),
  ev("slate", "user", "Ce poste", "a modifié", "Tartelette citron meringuée", "Crème citron : 550 g devient 600 g.", "11:32"))), sec("Lundi 30 novembre", "", X("List", {}, linkedEv))], [
  X("InspectorHeader", { hue: "gold", icon: "beurre", title: "Beurre doux 82 %", subtitle: `Ajouté par ${OTHER} aujourd'hui à 14:12` }),
  isec("Le changement", "", X("List", {}, X("ListRow", { hue: "slate", icon: "truck", title: "Prix", subtitle: "Laiterie exemple" }, X("Change", { before: "9,10 €", after: "9,40 €" })))),
  isec("", "", X("Actions", {}, B("Annuler ce changement"))),
], undoOtherSheet);

// ---------- the assistant on the web: the accesses granted by OAuth, and the code of the consent ----------
const local = sgroup(srow("Sur ce Mac", "Assistant exemple, par le serveur MCP local", dot("var(--status-online)")));
const codeBox = T("div", { style: { display: "flex", flexDirection: "column", gap: 8, flex: 1, minWidth: 0, padding: "4px 0" } },
  T("div", {}, "Code pour donner un accès"),
  T("div", { style: { display: "flex", gap: 12, alignItems: "center" } },
    T("div", { className: "pa-num", style: { fontFamily: "var(--font-display)", fontWeight: 800, fontSize: 30, letterSpacing: "0.08em", lineHeight: 1 } }, "482 913"),
    B("Copier", { size: "small" })),
  hint("Tape-le sur la page de Comptoir que l'assistant t'ouvre. Valable encore 9 min, une fois."));
const paneWeb = (code) => [
  local,
  head(`Sur le web, par ${SERVER}`),
  sgroup(srow("Adresse à donner à l'assistant", null, mono(`https://${SERVER}/mcp`), B("Copier", { size: "small" })),
    srow("Écritures à valider", "Les suppressions et les changements en lot de l'assistant attendent dans Activité, « À valider », comme pour tout assistant")),
  head("Accès donnés", hint("1")),
  sgroup([badge("blue", "bot"), ...srow("ChatGPT", "Donné le 2 déc. sur ce poste, dernière demande aujourd'hui à 10:05", B("Révoquer", { size: "small" }))],
    code ? [badge("blue", "key-round"), codeBox] : srow("Donner un accès", "L'assistant te demandera un code de ce poste", B("Donner un code", { size: "small", icon: "plus" }))),
  head("IA dans Comptoir"),
  sgroup(srow("Lecture par IA", "Clé API dans le trousseau de ce Mac, 41 lectures en décembre", toggle(true))),
];

// ---------- the server's page of consent, in French, opened by the assistant in a browser ----------
const browser = (...page) => desk(T("div", { style: { position: "absolute", left: 120, top: 40, width: 1040, height: 700, borderRadius: 12, overflow: "hidden", background: "var(--bg)", boxShadow: "var(--shadow-window)", display: "flex", flexDirection: "column" } },
  T("div", { style: { height: 52, flex: "none", display: "flex", alignItems: "center", gap: 16, padding: "0 16px", background: "var(--surface)", borderBottom: "1px solid var(--line)" } },
    T("div", { className: "pa-lights", style: { position: "static" }, "aria-hidden": "true" }, T("i", {}), T("i", {}), T("i", {})),
    T("div", { style: { flex: 1, display: "flex", justifyContent: "center" } },
      T("div", { style: { width: 460, height: 30, borderRadius: 8, background: "var(--surface-sunken)", display: "flex", alignItems: "center", justifyContent: "center", gap: 6, fontSize: 13, color: "var(--muted)" } }, X("Icon", { name: "lock", size: 12 }), SERVER))),
  T("div", { className: "pa", style: { flex: 1, display: "flex", alignItems: "center", justifyContent: "center" } },
    T("div", { style: { width: 440, padding: 32, boxSizing: "border-box", borderRadius: 16, background: "var(--surface)", boxShadow: "0 0 0 1px var(--line)", display: "flex", flexDirection: "column", gap: 18 } }, ...page))));
const consentHead = (title, text) => [T("div", { style: { display: "flex", alignItems: "center", gap: 12 } }, appIcon(44), T("div", {}, T("b", { style: { fontSize: 15 } }, "Comptoir"), T("div", { className: "pa-hint" }, `Pâtisserie exemple, ${SERVER}`))),
  T("h1", { style: { margin: 0, fontFamily: "var(--font-display)", fontWeight: 800, fontSize: 22, lineHeight: "28px" } }, title), T("p", { style: { margin: 0, lineHeight: "19px" } }, text)];
const digit = (d, on) => T("div", { className: "pa-num", style: { width: 44, height: 52, borderRadius: 8, background: "var(--surface)", boxShadow: on ? `0 0 0 3px ${BLUE}55, inset 0 0 0 1px ${BLUE}` : "inset 0 0 0 1px var(--line-strong)", display: "flex", alignItems: "center", justifyContent: "center", fontFamily: "var(--font-display)", fontWeight: 800, fontSize: 24 } }, d);
const scrConsent = () => browser(...consentHead("ChatGPT demande l'accès aux données de ton établissement", "Il pourra lire tes recettes, tes achats, tes coûts et ton prévisionnel, et y écrire. Ses suppressions et ses changements en lot attendront ta validation dans Activité."),
  T("div", { style: { display: "flex", alignItems: "center", gap: 8, padding: "8px 12px", borderRadius: 8, background: "var(--surface-sunken)" } }, X("Icon", { name: "lock", size: 14 }),
    T("span", {}, "Après ton accord, tu reviens sur ", T("b", {}, "chatgpt.com"))),
  T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } }, label("Code d'un poste relié"),
    T("div", { style: { display: "flex", gap: 8 } }, ["4", "8", "2", "9", "", ""].map((d, i) => digit(d, i === 4))),
    hint("Sur un Mac relié : Réglages, Assistant, « Donner un code ». Il vaut 10 minutes.")),
  T("div", { style: { display: "flex", justifyContent: "flex-end", gap: 8 } }, B("Refuser"), B("Autoriser", { variant: "primary", disabled: true })));
const scrConsentDone = () => browser(...consentHead("Accès donné à ChatGPT", "Tu peux revenir à ChatGPT. L'accès apparaît dans Réglages, Assistant, sur chaque poste relié, et s'y révoque."),
  X("Callout", { tone: "info", compact: true, icon: "check", title: "Ce que ChatGPT écrit" }, T("p", {}, "Chaque écriture est dans Activité, au nom de ChatGPT, et s'annule comme les autres.")));

// ---------- the screens of S, validated by Bram on 2026-12-23 ----------
const settingsScreen = (tab, pane, state = "sync") => () => recS(state, settingsS(tab, pane));
const SYNCHRONISATION = {
  id: "synchronisation",
  title: "S. La synchronisation",
  intro: "Redessinés le 23 déc. sur tes réponses (« Oui, tes recos ») : la dernière écriture gagne par champ ; une écriture qui casse une règle est ajustée quand elle peut, sinon refusée et dite ; un poste se relie par une clé faite sur un poste relié ; un poste qui rejoint prend les données du serveur, une copie gardée ; une seule version des données ; ChatGPT entre par OAuth avec un code de six chiffres. Les postes ont un nom tapé (« Mac du comptoir », « Mac de l'atelier », exemples) au lieu de « Autre poste 00b2 ». Les huit écrans gardés de l'étude le sont, noms à part ; les autres sont nouveaux ou redessinés. Une fois validés, ils deviennent la référence du jalon S et les tickets de l'épopée 22 s'y appuient.",
  rows: [
    ["S-reglages-seul", "Réglages, Synchronisation : ce poste seul", settingsScreen("Synchronisation", paneAlone(false)), "Gardé, avec un champ de plus : le nom de ce poste, le nom du Mac par défaut, que les autres postes et Activité diront. L'adresse est à taper, la clé à coller."],
    ["S-relier", "Se relier à un serveur", settingsScreen("Synchronisation", paneAlone(true)), "Gardé. La clé vient du serveur pour le premier poste (il l'écrit une fois à son premier démarrage), d'un poste relié pour les suivants. Elle vaut dix minutes et une fois."],
    ["S-premier-envoi", "Le premier poste remplit le serveur", settingsScreen("Synchronisation", paneFirst(false), "first"), "Nouveau. Le serveur est vide : le premier poste lui envoie toutes ses données, le journal compris, en un export. La barre compte les modifications du journal ; on continue à travailler pendant ce temps, le pied de la barre latérale dit « Envoi au serveur »."],
    ["S-premier-envoi-fini", "Le serveur rempli", settingsScreen("Synchronisation", paneFirst(true)), "Nouveau. Ce que le serveur a reçu, compté ; ce poste est seul sur le serveur jusqu'à ce qu'un autre s'y relie."],
    ["S-rejoindre", "Rejoindre : remplacer les données de ce poste", () => recS("sync", [settingsS("Synchronisation", paneAlone(true)),
      nalert({ top: 230, width: 300, title: "Remplacer les données de ce poste par celles du serveur ?", text: `Le serveur a 15 articles et 17 recettes, venus de ${OTHER}. Les 2 articles de ce poste seront remplacés. Une copie de ce poste est gardée.`, buttons: [["Remplacer", "danger"], ["Annuler", "default"]] })]),
      "Gardé, le poste nommé. Comme un import : la confirmation compte ce qui est remplacé, une copie du poste est gardée, l'établissement et le prévisionnel du serveur restent."],
    ["S-reglages-relie", "Réglages, Synchronisation : relié, deux postes", settingsScreen("Synchronisation", paneLinked), "Gardé, les postes par leur nom ; « Renommer » sur ce poste, « Retirer » sur un autre (il ne peut plus échanger, ses données restent sur lui). Nouvelle ligne « Ajouter un poste » qui fait la clé du suivant. Plus d'interrupteur « Synchroniser automatiquement » (question 13 du second tour) : un poste relié synchronise toujours, à chaque changement et toutes les 5 minutes ; « Synchroniser maintenant » reste."],
    ["S-cle-poste", "Une clé pour un autre poste", () => recS("sync", [settingsS("Synchronisation", paneLinked), overSettings(keySheet)]), "Nouveau. Une feuille sur Réglages : la clé en texte et en QR code pour le téléphone de Mobile, valable dix minutes et une fois, montrée une seule fois. « Annuler la clé » la rend inutilisable tout de suite."],
    ["S-delier", "Se délier du serveur", () => recS("sync", [settingsS("Synchronisation", paneLinked),
      nalert({ top: 230, width: 300, title: `Se délier de ${SERVER} ?`, text: `Ce poste garde ses données, mais ne reçoit plus celles de ${OTHER}. Ses changements en attente restent sur lui.`, buttons: [["Se délier", "danger"], ["Annuler", "default"]] })]),
      "Gardé, le poste nommé."],
    ["S-hors-ligne", "Hors ligne, changements en attente", () => recS("off", offPop), "Gardé. Tout marche hors ligne ; le pied dit ce qui attend, envoyé au retour du réseau."],
    ["S-injoignable", "Serveur injoignable", () => recS("down", downPop), "Gardé."],
    ["S-serveur-a-mettre-a-jour", "Le serveur à mettre à jour", () => recS("update", updatePop), "Nouveau. Ce poste a été mis à jour avec une nouvelle version des données, pas encore le serveur : les échanges s'arrêtent, rien ne se perd, ce poste continue. « Comment faire » ouvre la page de la doc qui met le serveur à jour."],
    ["S-poste-a-mettre-a-jour", "Ce poste à mettre à jour", settingsScreen("Synchronisation", paneOld, "old"), "Nouveau. L'inverse : le serveur est plus récent que ce poste. Le pied de la barre latérale dit « Poste à mettre à jour », Réglages le dit avec « Rechercher la mise à jour », qui lance celle des Mises à jour."],
    ["S-activite-ecrase", "Activité : un changement écrit par-dessus", () => scrActOver(), "Gardé, par champ, les postes nommés, la barre d'outils d'Activité de M3 avec « Qui » par poste. « Remettre 600 g » est un nouveau changement de ce poste, qui part comme les autres."],
    ["S-activite-non-gardee", "Activité : une écriture pas gardée", () => scrActNotKept(), "Nouveau. Deux prix de la même offre le même jour, faits hors ligne : le second arrivé n'est pas gardé (une place prise). Ce poste l'annule de lui-même, Activité le dit avec pourquoi, avec les mots du cœur, et propose de mettre ce prix à la place, ce qui est un nouveau changement. Même forme pour un cycle de recettes et pour un changement d'une recette supprimée entre-temps."],
    ["S-activite-distinct", "Activité : un article rendu distinct", () => scrActDistinct(), "Nouveau. Deux « Beurre doux » créés hors ligne sur deux Macs : le second arrivé est gardé sous « Beurre doux (2) », rien n'est perdu. L'inspecteur dit pourquoi et offre « Renommer » et « Fusionner »."],
    ["S-activite-fusion", "Fusionner l'article rendu distinct", () => scrActMerge(), "Nouveau, sur la fusion de M3 : la feuille part avec l'article à garder déjà choisi. La fusion est un changement comme un autre, sur tous les postes."],
    ["S-activite-annuler-autre", "Annuler un changement d'un autre poste", () => scrActUndoOther(), "Nouveau, la feuille d'aujourd'hui avec une phrase de plus : l'annulation part vers les autres postes, et n'est pas gardée si ce prix y a changé entre-temps (Activité le dirait comme une écriture pas gardée)."],
    ["S-assistant-web", "Réglages, Assistant : sur le web, par le serveur", settingsScreen("Assistant", paneWeb(false)), "Redessiné. Plus de clé à coller : ChatGPT entre par OAuth. On lui donne l'adresse ; il ouvre une page du serveur qui demande un code de ce poste. Les accès donnés sont listés et se révoquent ici, sur n'importe quel poste relié. Plus d'interrupteur « Écritures à valider » (question 7 du second tour) : une ligne de texte dit que les suppressions et les changements en lot attendent dans Activité, Q-209 valant pour tout assistant."],
    ["S-assistant-web-code", "Réglages, Assistant : un code donné", settingsScreen("Assistant", paneWeb(true)), "Redessiné. Six chiffres, dix minutes, une fois. Il ne sert qu'à la page du serveur, jamais ailleurs."],
    ["S-consentement", "La page du serveur qui demande le code", scrConsent, "Nouveau. Servie par le serveur, en français, dans le navigateur que l'assistant ouvre. Elle dit qui demande (le nom de son document d'identité), l'hôte où le navigateur revient après l'accord (ici chatgpt.com ; un hôte de la machine seule est signalé), ce que l'assistant pourra faire, demande le code ; « Autoriser » s'active aux six chiffres, « Refuser » renvoie un refus à l'assistant. Un mauvais code le dit sous les cases ; après cinq essais, la page attend un quart d'heure."],
    ["S-consentement-fait", "L'accès donné", scrConsentDone, "Nouveau. La page renvoie ensuite d'elle-même à ChatGPT."],
  ],
};

// the reference rows of milestone S, validated by Bram on 2026-12-23 ("Oui, tes recos"); the page "En cours" no longer
// holds them, so that no artboard of the canvas is written twice
export const SCREENS_S = SYNCHRONISATION.rows.map(([key, title, build]) => [key, "Synchronisation", title, build, "S"]);
