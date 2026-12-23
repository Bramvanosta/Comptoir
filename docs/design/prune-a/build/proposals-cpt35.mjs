// Proposals of the acceptance remark CPT-35: the settings of the venue go to Réglages, in a tab
// Établissement (its name, its time zone, its VAT, the target hourly rate, the production hours, each
// with its history, and the price of the kWh); the page Établissement keeps the hourly cost of the
// workshop in its head with a summary of those settings and a button to Réglages, and gives its
// width to the table of the fixed charges, the charge selected in the inspector; Appareils keeps the
// price of the kWh as a summary in its head. Example data only: Pâtisserie exemple and its figures
// are those of the example data set, a change of the rate on 1 January added to show a future value.
import { X, T, B, sec, isec, field, tf, screen, label, sgroup, srow, glyph, APP, NAV } from "./screens.mjs";

// ---------- the example data ----------
// the fixed charges: name, period, amount, share per month, since, under the name
const CHG = [
  ["Loyer du laboratoire", "par mois", "680,00 €", "680,00 €", "1er sept. 2026"],
  ["Assurance", "par an", "576,00 €", "48,00 €", "1er sept. 2026"],
  ["Expert-comptable", "par an", "1 140,00 €", "95,00 €", "1er sept. 2026"],
  ["Électricité", "par mois", "55,00 €", "55,00 €", "1er sept. 2026", "hors appareils : éclairage, froid"],
  ["Eau", "par mois", "22,00 €", "22,00 €", "1er sept. 2026"],
  ["Abonnements", "par mois", "35,00 €", "35,00 €", "1er sept. 2026", "téléphone, logiciels"],
  ["Banque et terminal", "par mois", "100,00 €", "100,00 €", "1er nov. 2026", "90,00 € par mois avant"],
];
const SELECTED = 6;
const SUMMARY = "20,00 € de l'heure, 115 h par mois, assujettie à la TVA";
const FUTURE = "Le taux horaire passe à 22,00 € le 1er janv. 2027.";

// the button that opens Réglages on the tab Établissement
const toSettings = () => B("Modifier dans les Réglages", { size: "small", icon: "settings" });
const muted = (text, style = {}) => T("span", { className: "pa-muted", style: { fontSize: 12, ...style } }, text);

// ---------- the head of Établissement: the hourly cost of the workshop and the summary ----------
// `cost` is the figure and its sentence, or a sentence alone while it cannot be counted; `summary`
// the settings in one line, `then` what changes later, `warn` when a setting is missing
const venueHead = ({ cost, said, summary, then, warn }) => X("Section", {}, X("Panel", {},
  T("div", { style: { display: "flex", alignItems: "flex-start", gap: 16 } },
    T("div", { style: { flex: 1, minWidth: 0, display: "flex", flexDirection: "column", gap: 6 } },
      T("div", { style: { display: "flex", alignItems: "baseline", gap: 8 } }, label("Coût horaire de l'atelier"), muted("au 21 déc. 2026")),
      cost ? X("Figure", { value: cost, unit: "de l'heure" }) : null,
      T("span", { className: cost ? "pa-muted" : "", style: { fontSize: 13, lineHeight: "18px" } }, said))),
  T("div", { style: { display: "flex", alignItems: "center", gap: 12, marginTop: 14, paddingTop: 12, borderTop: "1px solid var(--line)" } },
    T("div", { style: { flex: 1, minWidth: 0, display: "flex", flexDirection: "column", gap: 2 } },
      T("span", { style: { fontSize: 13, fontWeight: 600, ...(warn ? { color: "var(--warn)" } : {}) } }, summary),
      then ? muted(then) : null),
    toSettings())));

// ---------- the table of the fixed charges ----------
const chargeTable = (sel) => X("Table", {
  columns: ["Charge", { label: "Montant", align: "end" }, { label: "Part par mois", align: "end" }, "Depuis le"],
  rows: CHG.map((c, i) => ({ ...(i === sel ? { selected: true } : {}), cells: [
    { name: { hue: "slate", icon: c[0] === "Électricité" ? "zap" : "house", title: c[0], subtitle: c[5] } },
    { text: c[2], extra: c[1] }, { figure: c[3] }, { text: c[4], tone: "muted" }] })),
  add: "Ajouter une charge" });

// ---------- the inspector: the charge selected ----------
const lineTools = (what) => T("span", { style: { display: "inline-flex", gap: 2, marginLeft: 8 } },
  X("IconButton", { icon: "pencil", label: `Corriger ${what}`, size: "small" }), X("IconButton", { icon: "trash-2", label: `Retirer ${what}`, size: "small" }));
const chargeInspector = [
  X("InspectorHeader", { hue: "slate", icon: "house", title: "Banque et terminal", subtitle: "100,00 € par mois depuis le 1er nov. 2026" }),
  isec("La charge", "", field("Nom", tf("Banque et terminal"))),
  isec("Montants", "2",
    X("Lines", {},
      X("Line", { label: "100,00 € par mois", detail: "depuis le 1er nov. 2026" }, lineTools("100,00 € par mois")),
      X("Line", { label: "90,00 € par mois", detail: "du 1er sept. au 31 oct.", detailTone: "muted" }, lineTools("90,00 € par mois")))),
  isec("Changer à partir d'une date", "",
    X("FieldGrid", { columns: "1fr auto" }, field("Montant", tf("", { placeholder: "0,00 €", align: "end" })),
      field("Période", T("div", {}, X("Segmented", { items: ["par mois", "par an"], size: "small", label: "Période" })))),
    T("div", { style: { marginTop: 10 } }, field("À partir du", tf("1er janv. 2027", { numeric: true }), "Les mois d'avant gardent leur montant.")),
    X("Actions", {}, B("Ajouter le montant", { size: "small" }))),
  isec("", "", T("div", {}, B("Supprimer la charge", { size: "small", icon: "trash-2" }))),
];

const venueToolbar = (subtitle) => X("Toolbar", { title: "Établissement", subtitle }, B("Nouvelle charge", { icon: "plus" }));

// ---------- 1. Établissement: the head, the table, the charge selected ----------
const scrCharges = () => screen({ nav: "ren", item: "venue", toolbar: venueToolbar("7 charges fixes, 1 035,00 € par mois"),
  content: [
    venueHead({ cost: "9,00 €", said: "1 035,00 € de charges fixes par mois ÷ 115 h de production. Chaque recette en porte sa part pour son temps de travail.", summary: SUMMARY, then: FUTURE }),
    sec("Charges fixes", "1 035,00 € par mois", chargeTable(SELECTED)),
  ],
  inspector: chargeInspector });

// ---------- 2. Établissement on a new station: no charge, the settings to give ----------
// a new station: no name yet under Comptoir
const sideNew = X("Sidebar", { current: "ren", currentItem: "venue", nav: NAV(false), status: "Assistant exemple connecté", statusDetail: "par le serveur MCP local" });
const scrChargesEmpty = () => screen({ side: sideNew, toolbar: venueToolbar("Ce que coûtent une heure de travail et une heure d'atelier"),
  content: [
    venueHead({ said: "Il se compte une fois les heures de production données : les charges fixes du mois divisées par ces heures.", summary: "Taux horaire cible et heures de production à donner, assujettie à la TVA", warn: true }),
    sec("Charges fixes", "", X("Panel", {}, X("EmptyState", { marks: [{ hue: "slate", icon: "house" }, { hue: "slate", icon: "zap" }, { hue: "slate", icon: "receipt" }],
      title: "Pas encore de charge fixe",
      text: "Le loyer, l'assurance, l'expert-comptable : ce que tu paies chaque mois ou chaque année, que tu produises ou non. Chaque recette en porte sa part pour son temps de travail." },
      T("div", { style: { marginTop: 16 } }, B("Ajouter une charge", { variant: "primary", icon: "plus" }))))),
  ] });

// ---------- 3. Appareils: the price of the kWh summarised in the head ----------
const kwhHead = X("Panel", {}, T("div", { style: { display: "flex", alignItems: "center", gap: 12 } },
  X("Badge", { hue: "signal", icon: "zap", size: 32 }),
  T("div", { style: { flex: 1, minWidth: 0, display: "flex", flexDirection: "column", gap: 2 } },
    T("span", { style: { fontSize: 13, fontWeight: 600 } }, "Prix du kWh : 0,25 €, hors taxes"), muted("depuis le 1er août 2026, dans Réglages, Établissement")),
  toSettings()));
const scrAppliances = () => screen({ nav: "ren", item: "app",
  toolbar: X("Toolbar", { title: "Appareils", subtitle: "4 appareils dont l'énergie se compte à l'étape" }, B("Nouvel appareil", { icon: "plus" })),
  content: [
    kwhHead,
    sec("Nommés dans des étapes, sans appareil", "1", X("Callout", {},
      T("div", { style: { display: "flex", alignItems: "center", gap: 12 } },
        T("div", { className: "pa-row-text" }, T("b", { style: { fontSize: 13 } }, "« Four à sole »"), T("small", {}, "Étape 3 de Entremets framboise pistache, 35 min")),
        B("Relier à un appareil", { size: "small" }), B("Créer cet appareil", { size: "small", variant: "primary" })),
      T("p", {}, "Une étape nomme son appareil librement. Un nom qui ne correspond à aucun appareil rend la recette incomplète jusqu'à ce qu'il soit relié ou créé."))),
    sec("Appareils", "la puissance de la plaque signalétique", X("List", {},
      APP.map((a) => X("ListRow", { hue: "signal", icon: a[0], title: a[1], subtitle: a[2] },
        X("Rate", {}, a[3]),
        T("div", { style: { width: 112 } }, X("MarginBar", { value: a[4], max: 100, tone: "signal", label: `Utilisation ${a[4]} %` })),
        T("span", { className: "pa-num pa-muted", style: { width: 40, textAlign: "right" } }, `${a[4]} %`),
        X("IconButton", { icon: "ellipsis", label: "Plus" }))),
      X("ListAddRow", {}, "Nouvel appareil"))),
  ],
  inspector: [
    isec("Comment se compte l'énergie d'une étape", "",
      X("Text", {}, "Puissance × durée de l'étape × utilisation × prix du kWh."),
      T("div", { style: { margin: "12px 0" } }, X("Callout", { tone: "info", compact: true }, T("p", {}, "La cuisson à blanc des tartelettes : 6 kW × 25 min × 60 % × 0,25 € = 0,38 € pour la fournée."))),
      X("Text", { tone: "muted", size: "small" }, "L'utilisation dit quelle part du temps l'appareil tire sa pleine puissance : un four chaud ne chauffe pas en continu. Seuls les appareils principaux sont ici ; le reste de l'électricité est dans les charges fixes.")),
  ] });

// ---------- 4. Réglages, the tab Établissement ----------
const TABS = [["Général", "gear"], ["Établissement", null, "store"], ["Données", "database"], ["Assistant", null, "bot"], ["Mises à jour", "refresh"]];
// the window Réglages as screens.mjs draws it, with the tab Établissement, higher to hold its pane
const settingsWindow = (tab, body, top) => T("div", { style: { position: "absolute", zIndex: 40, left: "50%", top, width: 620, marginLeft: -310, borderRadius: 16, overflow: "hidden", background: "var(--bg)", boxShadow: "var(--shadow-window)" } },
  T("div", { style: { position: "relative", padding: "12px 0 10px", display: "flex", flexDirection: "column", alignItems: "center", gap: 8, background: "var(--surface)", borderBottom: "1px solid var(--line)" } },
    T("div", { className: "pa-lights", style: { left: 14, top: 14 }, "aria-hidden": "true" }, T("i", {}), T("i", {}), T("i", { style: { background: "var(--line-strong)" } })),
    T("b", { style: { fontSize: 13 } }, tab),
    T("div", { style: { display: "flex", gap: 4 } }, TABS.map(([n, g, ic]) => T("div", { style: { width: 92, padding: "5px 0 4px", borderRadius: 8, display: "flex", flexDirection: "column", alignItems: "center", gap: 3, fontSize: 11, ...(n === tab ? { background: "var(--selected)", color: "var(--accent)", fontWeight: 600 } : { color: "var(--muted)" }) } },
      g ? glyph(g, 22) : X("Icon", { name: ic, size: 22 }), n)))),
  T("div", { style: { padding: "18px 24px 22px", display: "flex", flexDirection: "column", gap: 12 } }, body));
// a section of the pane: its label, a button at its end, then its group
const spart = (lab, end, group) => T("div", { style: { display: "flex", flexDirection: "column", gap: 6 } },
  T("div", { style: { display: "flex", alignItems: "center", justifyContent: "space-between" } }, label(lab), end), group);
const change = () => B("Changer à partir d'une date", { size: "small" });
// the value of today at the end of the first row, as the page drew it under its figure
const today = (value, unit) => T("span", { style: { whiteSpace: "nowrap" } }, T("b", { className: "pa-display pa-num", style: { fontSize: 17 } }, value), " ", muted(unit));
// a value of the history: what it is, the days it holds, muted when past, a tag when still to come
const hist = (value, held, { past, coming } = {}) => [T("span", { className: "pa-num", style: { flex: 1, fontSize: 12, ...(past ? { color: "var(--muted)" } : {}) } }, value),
  coming ? X("Tag", { icon: "clock" }, "à venir") : null, muted(held, { whiteSpace: "nowrap" })];
// a group whose first row is the setting and the others its history, tighter
const hgroup = (first, ...rest) => T("div", { style: { borderRadius: 10, background: "var(--surface)", boxShadow: "0 0 0 1px var(--line)", display: "flex", flexDirection: "column" } },
  T("div", { style: { display: "flex", alignItems: "center", gap: 12, minHeight: 40, padding: "8px 14px", boxSizing: "border-box" } }, first),
  rest.map((r) => T("div", { style: { display: "flex", alignItems: "center", gap: 8, minHeight: 28, padding: "4px 14px", boxSizing: "border-box", borderTop: "1px solid var(--line)" } }, r)));
// `logo`, the row "Logo et couleur" under the name (CPT-27.25), when it is drawn
const venuePaneWith = (logo, name = "Pâtisserie exemple") => [
  sgroup(
    srow("Nom", "Dans la barre latérale et en tête des fiches imprimées.", T("div", { style: { width: 220 } }, tf(name))),
    ...(logo ? [logo] : []),
    srow("Fuseau horaire", "Il dit quel jour on est : un prix daté de demain attend minuit pour compter.", X("PopUpButton", { icon: "globe", value: "Europe/Paris, heure de Paris" })),
    srow("TVA", null, X("Segmented", { items: ["Assujettie à la TVA", "Sans TVA"], size: "small", label: "TVA" }))),
  spart("Le travail", change(), hgroup(
    srow("Taux horaire cible", "Ce que vaut une heure de ton travail : chaque minute d'une étape le coûte à la recette.", today("20,00 €", "de l'heure")),
    hist("22,00 € de l'heure", "à partir du 1er janv. 2027", { coming: true }),
    hist("20,00 € de l'heure", "depuis le 1er nov. 2026"),
    hist("18,00 € de l'heure", "du 1er sept. au 31 oct.", { past: true }))),
  spart("Les heures de production", change(), hgroup(
    srow("Heures de production", "30 h par semaine × 46 semaines ÷ 12 mois.", today("115 h", "par mois")),
    hist("30 h par semaine, 46 semaines par an", "depuis le 1er sept. 2026"))),
  spart("L'énergie", change(), hgroup(
    srow("Prix du kWh", "Hors taxes, celui de ton contrat. L'énergie de chaque étape le compte.", today("0,25 €", "le kWh")),
    hist("0,25 € le kWh", "depuis le 1er août 2026"),
    hist("0,22 € le kWh", "du 1er janv. au 31 juil.", { past: true }))),
];
const venuePane = venuePaneWith(null);
const scrSettings = () => screen({ nav: "ren", item: "venue", toolbar: venueToolbar("7 charges fixes, 1 035,00 € par mois"),
  content: [venueHead({ cost: "9,00 €", said: "1 035,00 € de charges fixes par mois ÷ 115 h de production. Chaque recette en porte sa part pour son temps de travail.", summary: SUMMARY, then: FUTURE }),
    sec("Charges fixes", "1 035,00 € par mois", chargeTable(SELECTED))],
  inspector: chargeInspector,
  over: [T("div", { style: { position: "absolute", inset: 0, zIndex: 39, background: "rgba(20, 10, 20, .12)" } }), settingsWindow("Établissement", venuePane, 14)] });

// Réglages on the tab Établissement over the page, as `Reglages-etablissement` draws it, with the row
// "Logo et couleur" under the name and what floats over the window (a popover), for CPT-27.25
export const venueSettingsWith = (logo, { name, over } = {}) => screen({ nav: "ren", item: "venue", toolbar: venueToolbar("7 charges fixes, 1 035,00 € par mois"),
  content: [venueHead({ cost: "9,00 €", said: "1 035,00 € de charges fixes par mois ÷ 115 h de production. Chaque recette en porte sa part pour son temps de travail.", summary: SUMMARY, then: FUTURE }),
    sec("Charges fixes", "1 035,00 € par mois", chargeTable(SELECTED))],
  inspector: chargeInspector,
  over: [T("div", { style: { position: "absolute", inset: 0, zIndex: 39, background: "rgba(20, 10, 20, .12)" } }), settingsWindow("Établissement", venuePaneWith(logo, name), 14), ...(over ? [over] : [])] });

// rows as PROPOSALS: [file, title, build, note, width, height]
export const CPT35_PROPOSALS = [
  ["Etablissement-charges", "CPT-35. Établissement : le coût de l'atelier en tête, les charges en grand", scrCharges, "En tête, le coût horaire de l'atelier, puis les réglages en une ligne et « Modifier dans les Réglages », qui ouvre Réglages sur l'onglet Établissement. Une valeur à venir se dit sous le résumé, en une phrase. La colonne principale est la table des charges fixes : la période va dans le montant, la part par mois est le chiffre qui compte. L'inspecteur montre la charge choisie, la première à l'ouverture : son nom, ses montants, un montant à partir d'une date et sa suppression, ce que la ligne ouverte en place faisait. Au clavier : flèches dans la table, Tab vers l'inspecteur, ⌘⌫ supprime la charge avec le bandeau Annuler, ⌘, ouvre Réglages.", 1280, 800],
  ["Etablissement-vide", "CPT-35. Établissement sur un nouveau poste", scrChargesEmpty, "Sans nom, sans charge et sans réglage. Le coût de l'atelier dit pourquoi il manque ; le résumé dit en orange ce qui reste à donner et le bouton mène où le donner. La table laisse la place à un état vide avec « Ajouter une charge ». Sans charge, pas d'inspecteur. Le nom se donne dans Réglages : la page de bienvenue des recettes pourrait l'ajouter à « Par où commencer ». Les données d'exemple remplissent tout, comme aujourd'hui.", 1280, 800],
  ["Appareils-kwh-resume", "CPT-35. Appareils : le prix du kWh en résumé", scrAppliances, "Le prix du kWh passe dans Réglages ; la page le résume en tête, avec le jour d'où il compte et le même bouton. Sans prix, la ligne le dit en orange. L'inspecteur garde « Comment se compte l'énergie d'une étape » ; un appareil se modifie toujours dans sa ligne.", 1280, 800],
  ["Reglages-etablissement", "CPT-35. Réglages, l'onglet Établissement", scrSettings, "Un onglet entre Général et Données. D'abord le nom, le fuseau horaire et la TVA, enregistrés en sortant du champ comme aujourd'hui. Puis le taux horaire cible, les heures de production et le prix du kWh : la valeur du jour, son historique, une valeur à venir marquée « à venir », et « Changer à partir d'une date », qui ouvre la feuille d'aujourd'hui avec ses corrections. La page derrière suit dès qu'un réglage change.", 1280, 800],
];
