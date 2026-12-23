// Proposals of the acceptance of 0.3.0-rc.3, second round:
//   CPT-38. Réglages, Assistant: the row "Ce mois-ci" says what it counts. It becomes "Dépenses de
//     lecture par IA", the month's spending and readings in its sentence, and a disclosure that
//     opens on the last twelve months as bars, the current month in raspberry; one note under the
//     section, what leaves the Mac. The window is the one of the application, 600 by 520, its pane
//     scrolled to its end.
//   CPT-39. Appareils aligned with Établissement: the price of the kWh in the head as today, the
//     appliances as a table like the fixed charges, the appliance selected shown and changed in the
//     inspector, "Ajouter un appareil" under the table opening the new appliance in the inspector,
//     as "Ajouter une charge" does; without an appliance, an empty state and no inspector. Each
//     appliance carries its icon, as a recipe or an article does: in its row, and in the head of
//     the inspector, whose badge opens the grid of the catalogue.
// Example data only: the appliances, their recipes and the kWh at 0,25 € are those of the example
// data set (src-tauri/crates/example-data); the spending by month is made up for the example.
import { X, T, B, sec, isec, field, tf, screen, label, sgroup, srow, toggle, glyph, NAV, scrRec } from "./screens.mjs";

const muted = (text, style = {}) => T("span", { className: "pa-muted", style: { fontSize: 12, ...style } }, text);

// ---------- CPT-38. Réglages, Assistant ----------
const TABS = [["Général", "gear"], ["Établissement", null, "store"], ["Données", "database"], ["Assistant", null, "bot"], ["Mises à jour", "refresh"]];
// the window Réglages as tauri.conf.json opens it, 600 by 520, its toolbar fixed and its pane
// scrolled to its end, the overlay scroller at its right
export const settingsWindow = (tab, body) => T("div", { style: { position: "absolute", zIndex: 40, left: "50%", top: 120, width: 600, height: 520, marginLeft: -300, borderRadius: 16, overflow: "hidden", background: "var(--bg)", boxShadow: "var(--shadow-window)", display: "flex", flexDirection: "column" } },
  T("div", { style: { flex: "none", position: "relative", padding: "12px 0 10px", display: "flex", flexDirection: "column", alignItems: "center", gap: 8, background: "var(--surface)", borderBottom: "1px solid var(--line)" } },
    T("div", { className: "pa-lights", style: { left: 14, top: 14 }, "aria-hidden": "true" }, T("i", {}), T("i", {}), T("i", { style: { background: "var(--line-strong)" } })),
    T("b", { style: { fontSize: 13 } }, tab),
    T("div", { style: { display: "flex", gap: 4 } }, TABS.map(([n, g, ic]) => T("div", { style: { width: 92, padding: "5px 0 4px", borderRadius: 8, display: "flex", flexDirection: "column", alignItems: "center", gap: 3, fontSize: 11, ...(n === tab ? { background: "var(--selected)", color: "var(--accent)", fontWeight: 600 } : { color: "var(--muted)" }) } },
      g ? glyph(g, 22) : X("Icon", { name: ic, size: 22 }), n)))),
  T("div", { style: { position: "relative", flex: 1, minHeight: 0, overflow: "hidden", display: "flex", flexDirection: "column", justifyContent: "flex-end" } },
    T("div", { style: { padding: 24, display: "flex", flexDirection: "column", gap: 16 } }, body),
    T("i", { style: { position: "absolute", right: 3, bottom: 6, width: 6, height: 150, borderRadius: 3, background: "rgba(0, 0, 0, .28)" } })));

// a section of the pane: its label, a control at its end, then what it holds
export const spart = (lab, end, ...body) => T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } },
  T("div", { style: { display: "flex", alignItems: "center", justifyContent: "space-between" } }, label(lab), end), ...body);
const hint = (text) => T("span", { className: "pa-hint" }, text);

// the spending of the last twelve months, in dollars as Anthropic bills them, and the readings;
// reading by AI turned on in May, nothing read in August, December running
const MONTHS = ["janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc."];
const FULL = ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"];
const SPENT = [0, 0, 0, 0, 0.22, 0.31, 0.29, 0, 0.56, 0.69, 0.51, 0.52];
const READS = [0, 0, 0, 0, 2, 2, 2, 0, 4, 5, 4, 4];
const usd = (v) => "environ " + v.toFixed(2).replace(".", ",") + " $";
const readings = (n) => `${n} lecture${n > 1 ? "s" : ""}`;
const NOW = 11;

// the bars: one hue for the months, raspberry for the current one, labelled with its amount; the
// others say theirs on hover; a month without a reading keeps a stub on the baseline
const BAR_H = 64;
const bars = (hover) => {
  const top = Math.max(...SPENT);
  return T("div", { style: { position: "relative", padding: "28px 0 0" } },
    T("div", { role: "img", "aria-label": "Dépenses de lecture par IA, mois par mois", style: { display: "grid", gridTemplateColumns: "repeat(12, 1fr)", gap: 2, alignItems: "end", height: BAR_H + 18, borderBottom: "1px solid var(--line)" } },
      SPENT.map((v, i) => T("div", { style: { position: "relative", display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "flex-end", height: "100%", gap: 4, ...(i === hover ? { background: "var(--hover, rgba(0, 0, 0, .04))", borderRadius: "4px 4px 0 0" } : {}) } },
        i === NOW ? T("span", { className: "pa-num", style: { fontSize: 11, fontWeight: 600, color: "var(--fg)", whiteSpace: "nowrap" } }, v.toFixed(2).replace(".", ",") + " $") : null,
        T("i", { style: { display: "block", width: 18, height: v ? Math.max(3, (v / top) * BAR_H) : 2, borderRadius: v ? "4px 4px 0 0" : 1, background: v ? (i === NOW ? "var(--raspberry)" : "var(--seg-1)") : "var(--line-strong)" } })))),
    T("div", { style: { display: "grid", gridTemplateColumns: "repeat(12, 1fr)", gap: 2, marginTop: 4 } },
      MONTHS.map((m, i) => T("span", { style: { textAlign: "center", fontSize: 10, lineHeight: "14px", color: i === NOW ? "var(--fg)" : "var(--muted)", fontWeight: i === NOW ? 600 : 400 } }, m))),
    hover === undefined ? null : T("div", { style: { position: "absolute", left: `calc(${(hover + 0.5) / 12 * 100}% - 78px)`, top: 0, width: 156, boxSizing: "border-box", padding: "6px 9px", borderRadius: 6, background: "var(--surface)", boxShadow: "var(--shadow-menu)", fontSize: 11, lineHeight: "15px", textAlign: "center" } },
      T("b", {}, FULL[hover] + " 2026"), T("div", { className: "pa-num" }, `${usd(SPENT[hover])}, ${readings(READS[hover])}`)));
};

const TOTAL = SPENT.reduce((a, b) => a + b, 0), COUNT = READS.reduce((a, b) => a + b, 0);
// the row of the spending, closed or opened on its months
const spendingRow = (open, hover) => {
  const row = srow("Dépenses de lecture par IA", `Décembre : ${usd(SPENT[NOW])}, ${readings(READS[NOW])}, la dernière hier à 11:38`,
    X("IconButton", { icon: open ? "chevron-down" : "chevron-right", label: open ? "Masquer les mois" : "Afficher les 12 derniers mois", size: "small" }));
  if (!open) return row;
  return [T("div", { style: { flex: 1, minWidth: 0, display: "flex", flexDirection: "column" } },
    T("div", { style: { display: "flex", alignItems: "center", gap: 12 } }, ...row),
    T("div", { style: { marginTop: 14, display: "flex", flexDirection: "column", gap: 8 } },
      bars(hover),
      T("span", { className: "pa-hint pa-num" }, `${usd(TOTAL)} sur 12 mois, ${readings(COUNT)}`)))];
};

export const LEAVES = "À chaque lecture que tu demandes, Comptoir envoie à Anthropic le fichier à lire et les noms de tes articles et de tes recettes. Jamais tes prix, tes coûts ni ton journal.";
const assistantPane = (open, hover) => [
  sgroup(srow("Assistant exemple", "Dernière modification : aujourd'hui, 14:12")),
  spart("Noms des assistants", null,
    sgroup(srow("Assistant exemple", "Se déclare Assistant exemple", T("div", { style: { width: 180 } }, tf("Assistant exemple")))),
    hint("Le nom que Comptoir dit de chaque assistant. Vide, il reprend son nom par défaut.")),
  spart("Brancher un assistant", B("Installer dans Claude", { size: "small" }),
    hint("Claude affiche alors son écran d'installation : clique sur Installer."),
    T("span", { className: "pa-hint", style: { fontWeight: 500 } }, "Autre assistant")),
  spart("IA dans Comptoir", null,
    sgroup(srow("Lecture par IA", null, toggle(true)),
      srow("Clé API Anthropic", "Dans le trousseau de ce Mac, se termine par 7Qa2", B("Remplacer", { size: "small" }), B("Retirer", { size: "small" })),
      spendingRow(open, hover)),
    hint(LEAVES)),
];
const scrSpendingClosed = () => scrRec(settingsWindow("Assistant", assistantPane(false)));
const scrSpendingOpen = () => scrRec(settingsWindow("Assistant", assistantPane(true, 9)));

// ---------- CPT-39. Appareils, aligned with Établissement ----------
// the five appliances of the example data set: name, power, utilisation, the recipes it serves in,
// and the icon its name suggests
const APPS = [
  ["Four ventilé", "6 kW", 60, "5 recettes", "four"],
  ["Plaque à induction", "3,5 kW", 100, "5 recettes", "plaque-cuisson"],
  ["Batteur mélangeur", "0,8 kW", 100, "1 recette", "batteur"],
  ["Cellule de refroidissement", "1,2 kW", 100, null, "cellule-refroidissement"],
  ["Bouilloire", "2 kW", 100, "1 recette", "bouilloire"],
];
// the oven's steps, each recipe with the time of its oven and its energy per batch at 0,25 € the kWh
const OVEN = [
  ["Cookie chocolat noisette", "12 min", "0,18 €"],
  ["Financier noisette", "15 min", "0,23 €"],
  ["Flan vanille", "50 min", "0,75 €"],
  ["Paris-brest individuel", "40 min", "0,60 €"],
  ["Tartelette citron meringuée", "25 min", "0,38 €"],
];

// the sidebar, Appareils counting five
const side = (count) => X("Sidebar", { venue: "Pâtisserie exemple", current: "ren", currentItem: "app", status: "Assistant exemple connecté", statusDetail: "par le serveur MCP local",
  nav: NAV().map((n) => n.id === "ren" ? { ...n, items: n.items.map((it) => it.id === "app" ? { ...it, ...(count ? { count } : { count: undefined }) } : it) } : n) });
const toolbar = (subtitle) => X("Toolbar", { title: "Appareils", subtitle }, B("Nouvel appareil", { icon: "plus" }));

// the head as today: the price of the kWh summed up, given in Réglages
const kwhHead = X("Section", {}, X("Panel", {}, T("div", { style: { display: "flex", alignItems: "center", gap: 12 } },
  X("Badge", { hue: "signal", icon: "zap", size: 32 }),
  T("div", { style: { flex: 1, minWidth: 0, display: "flex", flexDirection: "column", gap: 2 } },
    T("span", { style: { fontSize: 13, fontWeight: 600 } }, "Prix du kWh : 0,25 €, hors taxes"), muted("depuis le 1er août 2026, dans Réglages, Établissement")),
  B("Modifier dans les Réglages", { size: "small", icon: "settings" }))));
// the names steps hold without an appliance, as today
const namesWithout = sec("Nommés dans des étapes, sans appareil", "1", X("Callout", {},
  T("div", { style: { display: "flex", alignItems: "center", gap: 12 } },
    T("div", { className: "pa-row-text" }, T("b", { style: { fontSize: 13 } }, "« Four à sole »"), T("small", {}, "Étape 3 de Entremets framboise pistache, 35 min")),
    B("Relier à un appareil", { size: "small" }), B("Créer cet appareil", { size: "small", variant: "primary" })),
  T("p", {}, "Une étape nomme son appareil librement. Un nom qui ne correspond à aucun appareil rend la recette incomplète jusqu'à ce qu'il soit relié ou créé.")));

// the table of the appliances, as the Table of Prune A draws the fixed charges, its utilisation
// with the bar of today; `sel` the row selected, `adding` the row that adds while it is used
const appTable = (sel, adding) => T("div", { className: "pa-list" },
  T("table", { className: "pa-table" },
    T("thead", {}, T("tr", {}, T("th", {}, "Appareil"), T("th", { className: "is-end" }, "Puissance"), T("th", { style: { width: 168 } }, "Utilisation"), T("th", {}, "Sert dans"))),
    T("tbody", {}, APPS.map((a, i) => T("tr", { className: i === sel ? "is-selected" : undefined },
      T("td", {}, T("span", { className: "pa-cell-name" }, X("Badge", { hue: "signal", icon: a[4] }), T("span", { className: "pa-row-text" }, T("b", {}, a[0])))),
      T("td", { className: "is-end" }, T("span", { className: "pa-num" }, a[1])),
      T("td", {}, T("div", { style: { display: "flex", alignItems: "center", gap: 10 } },
        T("div", { style: { width: 104 } }, X("MarginBar", { value: a[2], max: 100, tone: "signal", label: `Utilisation ${a[2]} %` })),
        T("span", { className: "pa-num" }, `${a[2]} %`))),
      T("td", {}, a[3] ? a[3] : T("span", { className: "pa-muted" }, "aucune recette")))))),
  T("div", { className: "pa-row is-add", style: { borderTop: "1px solid var(--line)", ...(adding ? { background: "var(--selected)" } : {}) } }, X("Icon", { name: "plus", size: 16 }), T("span", {}, "Ajouter un appareil")));

const UTIL_HINT = "La part du temps où il tire sa pleine puissance.";
// the inspector: the appliance selected, changed in place as a charge is; its badge, its icon,
// opens the grid of the catalogue as the badge of a recipe or an article does
const appInspector = [
  X("InspectorHeader", { hue: "signal", icon: "four", title: "Four ventilé", subtitle: "6 kW à 60 %, sert dans 5 recettes" }),
  isec("L'appareil", "",
    field("Nom", tf("Four ventilé")),
    T("div", { style: { marginTop: 10 } }, X("FieldGrid", { columns: "1fr 1fr" },
      field("Puissance", tf("6 kW", { align: "end", numeric: true })),
      field("Utilisation", tf("60 %", { align: "end", numeric: true }), UTIL_HINT))),
    T("div", { style: { marginTop: 12 } }, X("Callout", { tone: "info", compact: true }, T("p", {}, "Une heure de marche : 6 kW × 60 % = 3,6 kWh, soit 0,90 € à 0,25 € le kWh. Chaque étape qui le nomme en paie sa durée.")))),
  isec("Sert dans", "5 recettes, par fournée", X("Lines", {}, OVEN.map(([r, t, e]) => X("Line", { label: r, value: `${t}, ${e}` })))),
  isec("", "", T("div", {}, B("Supprimer l'appareil", { size: "small", icon: "trash-2" }))),
];
// the new appliance, in the inspector as a new charge is: the flame until it is added, its name
// then suggesting its icon, as the name of an article does
const newInspector = [
  X("InspectorHeader", { hue: "signal", icon: "flame", title: "Nouvel appareil" }),
  isec("", "",
    field("Nom", tf("", { focused: true })),
    T("div", { style: { marginTop: 10 } }, X("FieldGrid", { columns: "1fr 1fr" },
      field("Puissance", tf("", { placeholder: "kW", align: "end", numeric: true }), "Celle de sa plaque signalétique."),
      field("Utilisation", tf("100 %", { align: "end", numeric: true }), UTIL_HINT))),
    X("Actions", {}, B("Annuler", { size: "small" }), B("Ajouter l'appareil", { size: "small", variant: "primary" }))),
];

const SUBTITLE = "5 appareils dont l'énergie se compte à l'étape";
const scrAppTable = () => screen({ side: side(5), toolbar: toolbar(SUBTITLE),
  content: [kwhHead, namesWithout, sec("Appareils", "la puissance de la plaque signalétique", appTable(0))],
  inspector: appInspector });
const scrAppNew = () => screen({ side: side(5), toolbar: toolbar(SUBTITLE),
  content: [kwhHead, namesWithout, sec("Appareils", "la puissance de la plaque signalétique", appTable(undefined, true))],
  inspector: newInspector });
const scrAppEmpty = () => screen({ side: side(0), toolbar: toolbar("Les appareils dont l'énergie se compte à l'étape"),
  content: [kwhHead,
    sec("Appareils", "", X("Panel", {}, X("EmptyState", { marks: [{ hue: "signal", icon: "four" }, { hue: "signal", icon: "plaque-cuisson" }, { hue: "signal", icon: "batteur" }],
      title: "Pas encore d'appareil",
      text: "Le four, la plaque, le batteur : ce qui tire de l'électricité le temps d'une étape. Chaque recette en paie l'énergie : puissance × durée de l'étape × utilisation × prix du kWh." },
      T("div", { style: { marginTop: 16 } }, B("Ajouter un appareil", { variant: "primary", icon: "plus" })))))] });

// rows as PROPOSALS: [file, title, build, note, width, height]
export const RC3_2_PROPOSALS = [
  ["Reglages-depenses-ia-ferme", "CPT-38. Réglages, Assistant : les dépenses de lecture par IA, fermées", scrSpendingClosed, "La ligne « Ce mois-ci » devient « Dépenses de lecture par IA » : le mois, son montant et ses lectures dans sa phrase, plus de chiffre seul à droite. Le chevron ouvre les 12 derniers mois ; fermé par défaut. Sous la section, une seule note : ce qui part chez Anthropic. La fenêtre fait 600 sur 520, sa sous-fenêtre défile jusqu'à la section.", 1280, 800],
  ["Reglages-depenses-ia-ouvert", "CPT-38. Réglages, Assistant : les 12 derniers mois", scrSpendingOpen, "Ouverte, la ligne montre une barre par mois, de janvier à décembre, le mois en cours en framboise avec son montant ; les autres disent le leur au survol, avec leurs lectures (ici octobre). Un mois sans lecture garde un trait sur la ligne de base. Dessous, le total : environ 3,10 $ sur 12 mois, 23 lectures.", 1280, 800],
  ["Appareils-table", "CPT-39. Appareils comme Établissement : la table et l'appareil choisi", scrAppTable, "La tête garde le prix du kWh et « Modifier dans les Réglages », puis les noms sans appareil. Les appareils passent en table, comme les charges fixes : Appareil, Puissance, Utilisation avec sa barre, Sert dans. Chaque appareil porte son icône, comme une recette ou un article ; son badge dans l'inspecteur ouvre la grille du catalogue pour en choisir une autre. Le premier est choisi à l'ouverture. L'inspecteur le montre et le modifie : nom, puissance et utilisation enregistrés en sortant du champ, ce que coûte une heure de son énergie, les recettes où il sert avec sa durée et son coût par fournée, et sa suppression (⌘⌫ et le bandeau Annuler, comme une charge).", 1280, 800],
  ["Appareils-nouveau", "CPT-39. Appareils : Ajouter un appareil", scrAppNew, "« Ajouter un appareil » sous la table, ou « Nouvel appareil » dans la barre, ouvre le nouvel appareil dans l'inspecteur, comme « Ajouter une charge » : son nom (le focus), sa puissance, son utilisation à 100 % par défaut, Annuler et « Ajouter l'appareil ». Une fois ajouté, il prend l'icône que son nom propose, la flamme sinon, et il est choisi dans la table. Le formulaire de trois champs au pied de la liste disparaît.", 1280, 800],
  ["Appareils-vide", "CPT-39. Appareils sans appareil", scrAppEmpty, "Comme Établissement : avec des appareils, l'un est toujours choisi, et « Comment se compte l'énergie d'une étape » passe dans l'inspecteur de l'appareil (« Son énergie »). Sans appareil, pas d'inspecteur : un état vide dit ce qu'est un appareil et la formule, avec « Ajouter un appareil ».", 1280, 800],
];
