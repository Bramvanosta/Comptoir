// The screens of the mobile application, drawn ahead of its tickets. Rows as in SCREENS: [key, area, title, build, milestone].
// Each scene is one 1280 by 800 artboard: the desk's wall holding three iPhones (390 by 844 points, scaled), each a
// screen of the same flow with its caption. The phones take the window's theme, as the desk does. Example data only.
import { X, T, B, WALL, desk, glyph, appIcon, COMP, STEPS } from "./screens.mjs";

// ---------- the phone ----------
const PW = 390, PH = 844, BEZEL = 11, K = 0.72;
const statusBar = (offline) => T("div", { style: { height: 54, flex: "none", position: "relative", display: "flex", alignItems: "center", justifyContent: "space-between", padding: "6px 30px 0 46px", fontSize: 16, fontWeight: 600, color: "var(--fg)" } },
  T("span", { className: "pa-num" }, "9:41"),
  T("span", { style: { position: "absolute", left: "50%", top: 11, width: 124, height: 36, marginLeft: -62, borderRadius: 18, background: "#000" } }),
  T("span", { style: { display: "flex", alignItems: "center", gap: 6 } },
    T("span", { style: { display: "flex", ...(offline ? { opacity: 0.3 } : {}) } }, glyph("wifi", 18)),
    T("span", { style: { display: "flex" } }, glyph("battery", 24))));
const home = T("span", { style: { position: "absolute", left: "50%", bottom: 8, width: 134, height: 5, marginLeft: -67, borderRadius: 3, background: "var(--fg)", zIndex: 5 } });
const TABS = [["book-open", "Recettes"], ["shopping-basket", "Achats"], ["trending-up", "Rentabilité"], ["history", "Activité"]];
const tabBar = (on) => T("div", { style: { flex: "none", height: 84, display: "flex", padding: "7px 8px 0", background: "var(--surface)", borderTop: "1px solid var(--line)" } },
  ...TABS.map(([icon, lab], i) => T("div", { style: { flex: 1, display: "flex", flexDirection: "column", alignItems: "center", gap: 3, fontSize: 10.5, fontWeight: 600, color: i === on ? "var(--accent)" : "var(--muted)" } },
    X("Icon", { name: icon, size: 25, strokeWidth: i === on ? 2.2 : 1.75 }), lab)));
// the body of a screen, set a size larger than the desktop's 13 points, as iOS reads at arm's length
const SPACER = T("div", { style: { flex: 1 } });
const body = (...kids) => T("div", { style: { flex: 1, minHeight: 0, overflow: "hidden", padding: "0 16px", zoom: 1.18, display: "flex", flexDirection: "column", gap: 14 } },
  ...kids.flat().map((k) => (k === SPACER || (k.props && k.props.style && k.props.style.flex === 1) ? k : T("div", { style: { flex: "none" } }, k))));
const big = (title, sub) => T("div", { style: { padding: "6px 2px 2px" } },
  T("div", { className: "pa-display", style: { fontSize: 29, lineHeight: "34px" } }, title), sub ? T("div", { className: "pa-muted", style: { fontSize: 12.5, marginTop: 2 } }, sub) : null);
const navBar = (back, title, action) => T("div", { style: { flex: "none", height: 44, display: "flex", alignItems: "center", padding: "0 20px 0 10px", gap: 2, position: "relative", fontSize: 17 } },
  T("span", { style: { display: "flex", alignItems: "center", color: "var(--accent)", zIndex: 1 } }, X("Icon", { name: "chevron-left", size: 26 }), back),
  T("b", { style: { position: "absolute", left: 90, right: 90, textAlign: "center", fontWeight: 600, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" } }, title),
  T("span", { style: { marginLeft: "auto", color: "var(--accent)", fontWeight: 600, display: "flex" } }, action || ""));
const head = (t, meta) => T("div", { className: "pa-head", style: { margin: "4px 2px -6px" } }, T("b", { style: { fontSize: 15 } }, t), meta ? T("span", {}, meta) : null);
const phone = (caption, ...screenKids) => T("div", { style: { display: "flex", flexDirection: "column", alignItems: "center", gap: 18 } },
  T("div", { style: { width: (PW + 2 * BEZEL) * K, height: (PH + 2 * BEZEL) * K, position: "relative", flex: "none" } },
    T("div", { style: { position: "absolute", left: 0, top: 0, width: PW + 2 * BEZEL, height: PH + 2 * BEZEL, padding: BEZEL, boxSizing: "border-box", transform: `scale(${K})`, transformOrigin: "0 0", borderRadius: 66, background: "#141216", boxShadow: "inset 0 0 0 2px #3b3740, 0 40px 80px rgba(40, 10, 50, 0.32)" } },
      T("div", { className: "pa", style: { position: "relative", width: PW, height: PH, borderRadius: 55, overflow: "hidden", background: "var(--bg)", display: "flex", flexDirection: "column" } }, ...screenKids, home))),
  T("div", { style: { width: 280, height: 36, textAlign: "center", fontSize: 13, lineHeight: "18px", fontWeight: 600, color: "var(--fg)" } }, caption));
const scene = (...phones) => desk(T("div", { className: "pa", style: { position: "absolute", inset: 0, display: "flex", alignItems: "center", justifyContent: "center", gap: 64, paddingTop: 4, background: WALL } }, ...phones));

// ---------- small parts ----------
const row = (props, ...end) => X("ListRow", props, ...end);
const tick = (on) => T("span", { style: { width: 26, height: 26, flex: "none", borderRadius: 13, display: "flex", alignItems: "center", justifyContent: "center", ...(on ? { background: "var(--good)", color: "var(--surface)" } : { border: "2px solid var(--line-strong)" }) } }, on ? X("Icon", { name: "check", size: 15, strokeWidth: 3 }) : null);
const pill = (text, tone) => T("div", { style: { display: "flex", alignItems: "center", gap: 8, padding: "9px 12px", borderRadius: 10, fontSize: 12.5, fontWeight: 600, background: `var(--${tone}-soft)`, color: `var(--${tone})` } }, ...text);
const wide = (label, props = {}) => T("div", { style: { display: "flex" } }, T("div", { style: { flex: 1, display: "flex", flexDirection: "column" } }, X("Button", { ...props, size: "regular" }, label)));
const keypad = T("div", { style: { flex: "none", background: "var(--surface-sunken)", borderTop: "1px solid var(--line)", padding: "8px 6px 34px", display: "grid", gridTemplateColumns: "repeat(3, 1fr)", gap: 7 } },
  ...["1", "2", "3", "4", "5", "6", "7", "8", "9", ",", "0", "⌫"].map((k) => T("div", { style: { height: 46, borderRadius: 8, display: "flex", alignItems: "center", justifyContent: "center", fontSize: 24, background: k === "," || k === "⌫" ? "transparent" : "var(--surface)", boxShadow: k === "," || k === "⌫" ? "none" : "var(--shadow-control)", color: "var(--fg)" } }, k)));

// ---------- the technical sheet at the bench ----------
const R = [["Tartelette citron meringuée", "gold", "tartelette", "12 pièces"], ["Flan vanille", "gold", "flan", "8 parts"], ["Tarte fine aux pommes", "gold", "tarte", "8 parts"], ["Tarte au chocolat", "gold", "chocolat", "8 parts"]];
const B2 = [["Cookie chocolat noisette", "amber", "cookie", "24 pièces"], ["Financier noisette", "amber", "financier", "30 pièces"], ["Sablé breton", "amber", "sable", "40 pièces"]];
const recipes = () => [statusBar(), body(big("Recettes", "17 recettes"), X("SearchField", { placeholder: "Chercher une recette", width: "100%" }),
  head("Tartes et flans", "4"), X("List", {}, R.map((r) => row({ hue: r[1], icon: r[2], title: r[0], subtitle: r[3] }, X("Icon", { name: "chevron-right", size: 16 })))),
  head("Biscuits", "4"), X("List", {}, B2.map((r) => row({ hue: r[1], icon: r[2], title: r[0], subtitle: r[3] }, X("Icon", { name: "chevron-right", size: 16 }))))), tabBar(0)];
const sheet = () => [statusBar(), navBar("Recettes", ""), body(
  T("div", { style: { display: "flex", alignItems: "center", gap: 12 } }, X("Badge", { hue: "gold", icon: "tartelette", size: 44 }),
    T("div", { className: "pa-row-text" }, T("div", { className: "pa-display", style: { fontSize: 20, lineHeight: "24px" } }, "Tartelette citron meringuée"))),
  X("Segmented", { items: ["Fiche", "Coûts"], selected: 0, label: "Vue" }),
  T("div", { style: { display: "flex", alignItems: "center", justifyContent: "space-between" } }, T("span", { className: "pa-label" }, "Pour"), X("Stepper", { value: "24 pièces" })),
  head("À peser", "5"),
  X("List", {}, COMP.map((c, i) => row({ hue: c[2], icon: c[3], title: c[0].replace(", pour les moules", "").replace(", zestes", ""), subtitle: c[1].startsWith("Recette") ? "Base, voir sa fiche" : "Ingrédient", value: ["1,2 kg", "720 g", "600 g", "40 g", "2 pièces"][i], figure: true }))),
  wide("Commencer les étapes", { variant: "primary", icon: "list-ordered" })), tabBar(0)];
const step = (n, text, state, tags) => T("div", { className: "pa-row is-top", style: { gap: 12, padding: "14px 14px", ...(state === "now" ? { background: "var(--selected)" } : {}) } },
  state === "done" ? tick(true) : T("span", { className: "pa-step-n is-large", style: state === "next" ? { background: "var(--selected)", color: "var(--fg)" } : {} }, n),
  T("div", { className: "pa-step-body" }, T("div", { className: "pa-step-text is-reading", style: { fontSize: state === "now" ? 17 : 14.5, lineHeight: state === "now" ? "25px" : "22px", ...(state === "done" ? { color: "var(--muted)", textDecoration: "line-through" } : {}) } }, text), tags || null));
const steps = () => [statusBar(), navBar("Fiche", "Étape 2 sur 6"), body(
  X("List", {},
    step(1, "Abaisser la pâte sucrée à 2,5 mm, foncer les cercles de 8 cm, piquer.", "done"),
    step(2, STEPS[1][0], "now", T("div", { className: "pa-tags" }, X("Tag", { icon: "timer" }, "Four ventilé, reste 12:40"))),
    step(3, STEPS[2][0], "next")),
  SPACER,
  T("div", { style: { display: "flex", gap: 10, paddingBottom: 30 } }, T("div", { style: { flex: 1, display: "flex", flexDirection: "column" } }, B("Précédente")), T("div", { style: { flex: 2, display: "flex", flexDirection: "column" } }, B("Étape faite", { variant: "primary", icon: "check" }))))];
const scnSheet = () => scene(phone("Chercher une recette", ...recipes()), phone("Ce qu'il faut peser, pour deux fournées", ...sheet()), phone("Les étapes en grand, cochées une à une", ...steps()));

// ---------- the margins on the go ----------
const M = [["Tartelette citron meringuée", "gold", "tartelette", "3,74 €", "40,3 %", "good"], ["Paris-brest individuel", "copper", "paris-brest", "2,88 €", "31,2 %", "bad"], ["Flan vanille", "gold", "flan", "1,92 €", "52,1 %", "good"], ["Éclair café", "copper", "eclair", "1,96 €", "44,1 %", "good"], ["Fraisier", "rose", "fraise", "14,70 €", "41,8 %", "good"], ["Entremets framboise pistache", "rose", "entremets", "au moins 21,40 €", "incomplet", "warn"]];
const margins = () => [statusBar(), body(big("Recettes", "Marge sur Salon de thé"),
  X("Segmented", { items: ["Salon de thé", "Commande", "Marché"], selected: 0, label: "Canal", size: "small" }),
  X("List", {}, M.map((m) => row({ hue: m[1], icon: m[2], title: m[0], subtitle: m[5] === "warn" ? m[3] : m[3] + " par pièce", ...(m[5] === "warn" ? { subtitleTone: "warn" } : {}) }, X("Rate", { tone: m[5] }, m[4]))))), tabBar(0)];
const costs = () => [statusBar(), navBar("Recettes", ""), body(
  T("div", { style: { display: "flex", alignItems: "center", gap: 12 } }, X("Badge", { hue: "gold", icon: "tartelette", size: 44 }),
    T("div", { className: "pa-display", style: { fontSize: 20, lineHeight: "24px" } }, "Tartelette citron meringuée")),
  X("Segmented", { items: ["Fiche", "Coûts"], selected: 1, label: "Vue" }),
  T("div", {}, T("span", { className: "pa-label" }, "Coût de revient complet"), T("div", { style: { marginTop: 4 } }, X("Figure", { value: "3,74 €", unit: "par pièce" }))),
  X("CostStack", { parts: [{ share: 21.4, colour: "seg-1" }, { share: 53.5, colour: "seg-2" }, { share: 1.2, colour: "seg-3" }, { share: 24, colour: "seg-4" }] }),
  X("Lines", {},
    X("Line", { swatch: "seg-1", label: "Matière", value: "0,80 €" }),
    X("Line", { swatch: "seg-2", label: "Main d'oeuvre", detail: "6 min à 20,00 € de l'heure", value: "2,00 €" }),
    X("Line", { swatch: "seg-3", label: "Énergie", value: "0,04 €" }),
    X("Line", { swatch: "seg-4", label: "Part de l'atelier", detail: "6 min à 9,00 € de l'heure", value: "0,90 €" }))), tabBar(0)];
const chan = (hue, icon, name, price, rate, tone, note) => row({ hue, icon, title: name, subtitle: price, ...(note ? {} : {}) }, X("Rate", { tone }, rate));
const perChannel = () => [statusBar(), navBar("Recettes", "Par canal"), body(
  T("div", { className: "pa-muted", style: { fontSize: 12.5, padding: "0 2px" } }, "Prix TTC, taux de marque hors taxes, objectif du canal"),
  X("List", {},
    chan("copper", "coffee", "Salon de thé", "6,90 €, objectif 40 %", "40,3 %", "good"),
    chan("blue", "shopping-bag", "Commande", "5,50 €, objectif 35 %", "22,8 %", "bad"),
    chan("green", "store", "Marché", "5,00 €, objectif 35 %", "11,9 %", "bad"),
    row({ hue: "lavender", icon: "calendar", title: "Événement", subtitle: "Pas vendue sur ce canal" })),
  X("Callout", { title: "Marché sous l'objectif" }, T("p", {}, "Il faudrait 6,78 € TTC pour atteindre 35 %."))), tabBar(0)];
const scnMargins = () => scene(phone("Le taux de marque de chaque recette, canal par canal", ...margins()), phone("Ce que coûte une pièce", ...costs()), phone("Ce qu'elle laisse sur chaque canal", ...perChannel()));

// ---------- a price seen at the market ----------
const search = () => [statusBar(true), body(big("Achats", "15 articles"), X("SearchField", { placeholder: "Chercher un article", value: "citr", width: "100%" }),
  X("List", {},
    row({ hue: "gold", icon: "citron", title: "Citron jaune", subtitle: "Primeur exemple, cagette de 5 kg", value: "3,20 € / kg" }),
    row({ hue: "green", icon: "citron", title: "Citron vert", subtitle: "Aucune offre", subtitleTone: "warn" }, X("Icon", { name: "chevron-right", size: 16 }))),
  SPACER,
  pill([X("Icon", { name: "triangle-alert", size: 15 }), "Hors réseau, tout reste sur ce téléphone"], "warn"), T("div", { style: { height: 6 } })), tabBar(1)];
const typing = () => [statusBar(true), navBar("Achats", "Nouveau prix", "Enregistrer"), body(
  T("div", { style: { display: "flex", alignItems: "center", gap: 12 } }, X("Badge", { hue: "gold", icon: "citron", size: 40 }),
    T("div", { className: "pa-row-text" }, T("b", { style: { fontSize: 15 } }, "Citron jaune"), T("small", {}, "Primeur exemple, cagette de 5 kg"))),
  T("div", { style: { padding: "18px 16px", borderRadius: 12, background: "var(--surface)", border: "1px solid var(--line)", display: "flex", flexDirection: "column", gap: 4 } },
    T("span", { className: "pa-label" }, "Prix HT, le kg"),
    T("div", { style: { display: "flex", alignItems: "baseline", gap: 6 } }, T("b", { className: "pa-display pa-num", style: { fontSize: 40, lineHeight: "46px" } }, "3,60 €"), T("span", { style: { width: 2, height: 34, background: "var(--accent)", alignSelf: "center" } })),
    T("span", { className: "pa-muted", style: { fontSize: 12 } }, "Avant : 3,20 € depuis le 17 nov.")),
  X("Lines", {}, X("Line", { label: "À partir du", value: "aujourd'hui, 3 déc." }))), keypad];
const changed = () => [statusBar(true), navBar("Achats", "Citron jaune"), body(
  pill([X("Icon", { name: "circle-check", size: 15 }), "Prix enregistré sur ce téléphone"], "good"),
  T("div", {}, T("span", { className: "pa-label" }, "Prix de l'offre retenue"), T("div", { style: { marginTop: 4 } }, X("Figure", { value: "3,60 €", unit: "/ kg" }))),
  head("Ce que ça change", ""),
  X("Panel", {}, X("Lines", {},
    X("Line", { label: "Crème citron", detail: "le kg", before: "10,25 €", value: "10,41 €" }),
    X("Line", { label: "Tartelette", detail: "coût complet", before: "3,74 €", value: "3,75 €" }),
    X("Line", { label: "Marché", detail: "taux de la tartelette", before: "11,9 %", value: "11,8 %", valueTone: "bad" }))),
  SPACER,
  pill([X("Icon", { name: "clock", size: 15 }), "Envoyé au Mac dès que le réseau revient"], "warn"), T("div", { style: { height: 6 } })), tabBar(1)];
const scnPrice = () => scene(phone("Au marché, l'article retrouvé", ...search()), phone("Le prix vu, tapé tout de suite", ...typing()), phone("Ce qu'il change, même hors réseau", ...changed()));

// ---------- synchronisation and offline ----------
// on the phone an event row names its object, the section above it says who
const ev = (hue, icon, obj, detail, time) => row({ hue, icon, title: obj, subtitle: detail }, T("span", { className: "pa-row-time" }, time));
const pending = () => [statusBar(true), body(big("Activité", "3 modifications en attente"),
  pill([X("Icon", { name: "clock", size: 15 }), "Hors réseau depuis 14:05"], "warn"),
  head("Ce téléphone, à envoyer", "3"),
  X("List", {},
    ev("gold", "citron", "Citron jaune", "3,20 € devient 3,60 € le kg", "14:12"),
    ev("rose", "framboise", "Framboise surgelée", "8,40 € devient 8,90 € le kg", "14:15"),
    ev("amber", "miel", "Miel de fleurs", "nouvelle offre, Primeur exemple", "14:20"))), tabBar(3)];
const syncState = () => [statusBar(), navBar("Activité", "Synchronisation"), body(
  T("div", { style: { display: "flex", flexDirection: "column", alignItems: "center", gap: 8, padding: "18px 0 6px" } },
    T("span", { style: { width: 56, height: 56, borderRadius: 28, display: "flex", alignItems: "center", justifyContent: "center", background: "var(--good-soft)", color: "var(--good)" } }, glyph("refresh", 28)),
    T("div", { className: "pa-display", style: { fontSize: 20 } }, "À jour"),
    T("div", { className: "pa-muted", style: { fontSize: 12.5 } }, "Synchronisé à 16:42")),
  X("List", {},
    row({ icon: "arrow-right", title: "3 envoyées", subtitle: "les prix et l'offre de cet après-midi" }),
    row({ icon: "download", title: "2 reçues", subtitle: "du Mac de l'atelier" })),
  head("Ce téléphone", ""),
  X("List", {},
    row({ hue: "slate", icon: "house", title: "Serveur exemple", subtitle: "relié depuis le 1er déc." }),
    row({ hue: "slate", icon: "key-round", title: "Données sur ce téléphone", subtitle: "17 recettes, 15 articles, 4 canaux" }))), tabBar(3)];
const received = () => [statusBar(), body(big("Activité", "Aujourd'hui"),
  head("Mac de l'atelier", "2"),
  X("List", {},
    ev("gold", "tartelette", "Tartelette citron meringuée", "crème citron : 550 g devient 600 g", "16:30"),
    ev("gold", "beurre", "Beurre doux 82 %", "9,10 € devient 9,40 € le kg", "15:02")),
  X("Callout", { title: "Changé des deux côtés", icon: "triangle-alert" },
    T("p", {}, "Framboise surgelée : 8,90 € ici à 14:15, 8,70 € sur le Mac à 15:40. Le plus récent reste, 8,70 €.")),
  head("Ce téléphone", "plus tôt"),
  X("List", {}, ev("gold", "citron", "Citron jaune", "3,20 € devient 3,60 € le kg", "14:12"))), tabBar(3)];
const scnSync = () => scene(phone("Hors réseau, ce qui attend", ...pending()), phone("Le réseau revenu, tout est parti", ...syncState()), phone("Ce que le Mac a changé, le plus récent gagne", ...received()));

// ---------- the first launch: linking the phone ----------
const welcome = () => [statusBar(), body(
  T("div", { style: { flex: 1, display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center", gap: 14, textAlign: "center" } },
    appIcon(76),
    T("div", { className: "pa-display", style: { fontSize: 28, lineHeight: "32px", marginTop: 6 } }, "Comptoir"),
    T("div", { className: "pa-muted", style: { fontSize: 14, lineHeight: "20px", maxWidth: 250 } }, "Relie ce téléphone aux données de ton Mac.")),
  T("div", { style: { display: "flex", flexDirection: "column", gap: 10, paddingBottom: 40 } },
    wide("Scanner le code du Mac", { variant: "primary", icon: "camera" }), wide("Saisir l'adresse du serveur")))];
const scan = () => [statusBar(), navBar("Retour", "Scanner"), T("div", { style: { flex: 1, position: "relative", background: "#0e0b10", display: "flex", alignItems: "center", justifyContent: "center" } },
  T("div", { style: { width: 230, height: 230, position: "relative" } },
    ...[[0, 0, "Top", "Left"], [0, 1, "Top", "Right"], [1, 0, "Bottom", "Left"], [1, 1, "Bottom", "Right"]].map(([b, r, v, h]) => T("i", { style: { position: "absolute", [b ? "bottom" : "top"]: 0, [r ? "right" : "left"]: 0, width: 44, height: 44, ["border" + v]: "4px solid #fff", ["border" + h]: "4px solid #fff", [`border${v}${h}Radius`]: 18 } })),
    T("div", { style: { position: "absolute", inset: 46, display: "grid", gridTemplateColumns: "repeat(7, 1fr)", gap: 4, opacity: 0.9 } },
      ...Array.from({ length: 49 }, (_, i) => T("i", { style: { background: [0, 1, 2, 5, 7, 9, 12, 14, 16, 18, 19, 22, 24, 27, 29, 31, 33, 35, 36, 38, 40, 41, 44, 46, 47, 48].includes(i) ? "#fff" : "transparent", borderRadius: 2 } })))),
  T("div", { style: { position: "absolute", left: 24, right: 24, bottom: 56, padding: "12px 14px", borderRadius: 14, background: "rgba(255,255,255,0.14)", color: "#fff", fontSize: 13.5, lineHeight: "19px", textAlign: "center" } },
    "Sur le Mac : Réglages, Données, Relier un téléphone."))];
const linked = () => [statusBar(), body(
  T("div", { style: { flex: 1, display: "flex", flexDirection: "column", justifyContent: "center", gap: 16 } },
    T("div", { style: { display: "flex", flexDirection: "column", alignItems: "center", gap: 10, textAlign: "center" } },
      T("span", { style: { width: 56, height: 56, borderRadius: 28, display: "flex", alignItems: "center", justifyContent: "center", background: "var(--good-soft)", color: "var(--good)" } }, X("Icon", { name: "check", size: 28, strokeWidth: 2.5 })),
      T("div", { className: "pa-display", style: { fontSize: 22 } }, "Pâtisserie exemple"),
      T("div", { className: "pa-muted", style: { fontSize: 13 } }, "Tout est sur ce téléphone, même sans réseau.")),
    X("List", {},
      row({ hue: "gold", icon: "book-open", title: "17 recettes", subtitle: "fiches et coûts" }),
      row({ hue: "green", icon: "shopping-basket", title: "15 articles", subtitle: "6 fournisseurs" }),
      row({ hue: "blue", icon: "store", title: "4 canaux", subtitle: "prix et objectifs" }))),
  T("div", { style: { paddingBottom: 40, display: "flex", flexDirection: "column" } }, wide("Commencer", { variant: "primary" })))];
const scnLink = () => scene(phone("Le premier lancement", ...welcome()), phone("Le code affiché par le Mac", ...scan()), phone("Les données reçues, gardées sur le téléphone", ...linked()));

export const SCREENS_MOBILE = [
  ["Mobile-premier-lancement", "Mobile", "Relier le téléphone, proposé", scnLink, "Mobile"],
  ["Mobile-fiche", "Mobile", "La fiche technique à l'établi, proposé", scnSheet, "Mobile"],
  ["Mobile-marges", "Mobile", "Les marges en déplacement, proposé", scnMargins, "Mobile"],
  ["Mobile-prix-marche", "Mobile", "Un prix vu au marché, proposé", scnPrice, "Mobile"],
  ["Mobile-synchronisation", "Mobile", "Hors réseau et synchronisation, proposé", scnSync, "Mobile"],
];
