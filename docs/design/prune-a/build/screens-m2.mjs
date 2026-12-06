// The screens of milestone M2, drawn ahead of its tickets. Rows as in SCREENS: [key, area, title, build, milestone].
// Example data only, carried on from screens.mjs: a rate of 20 € de l'heure, a workshop at 9 € de l'heure, a kWh at 0,25 €.
import { X, T, CAT, RICON, REC, WATCH, pct, tone, NAV, screen, B, sec, isec, label, field, tf, card, COMP, compList, STEPS, CHAN, costPanel, PROD, CHG, figureHead, APP, recipeActions, pop, popHead, prop } from "./screens.mjs";

// ---------- the frame ----------
// the sidebar with some counts changed: { itemId: count }
const side = (current, currentItem, counts = {}) => X("Sidebar", { venue: "Pâtisserie exemple", current, ...(currentItem ? { currentItem } : {}), status: "Assistant exemple connecté", statusDetail: "par le serveur MCP local",
  nav: NAV(true).map((g) => (g.items ? { ...g, items: g.items.map((it) => (it.id in counts ? { ...it, count: counts[it.id] } : it)) } : g)) });
// a page scrolled down by `by` points: its content moved up inside the column, which clips it
const scrolled = (by, ...kids) => T("div", { style: { flex: "none", marginTop: -by, display: "flex", flexDirection: "column", gap: 32 } }, ...kids);
// a line struck through: the labour removed from a total stays in view
const struck = (line) => T("div", { style: { textDecoration: "line-through", color: "var(--muted)" } }, line);
const labourBtn = (on) => B("Main d'oeuvre", { icon: "hand", ...(on ? { pressed: true } : {}) });
const pageActions = (labour = true) => [X("Segmented", { items: ["Fiche technique", "Édition"], selected: 1, label: "Vue" }), X("ToolbarSeparator"), labourBtn(labour), X("IconButton", { icon: "ellipsis", label: "Plus", variant: "default" })];
const tartBar = (title, sub, labour) => X("Toolbar", { history: true, title, subtitle: sub, hue: "gold", icon: "tartelette" }, pageActions(labour));
const TART_SUB = "Tartes et flans, 12 pièces par fournée, vendue sur 3 canaux";

// ---------- the list of recipes on a channel ----------
// Marché: target 35 %; the full cost on the channel adds the box and the flat amount (PROD of screens.mjs)
const MARCHE = Object.fromEntries(PROD.filter((p) => p[1] !== "Revendu tel quel").map((p) => [p[0], [p[8], p[10]]]));
const cardOn = (r) => {
  const c = CAT[r[1]], base = { hue: c[1], icon: RICON[r[0]], name: r[0], batch: r[2], unit: r[4] };
  if (r[5] === "inc" || r[1] === "bas") return card(r);
  const s = MARCHE[r[0]];
  if (!s) return X("RecipeCard", { ...base, cost: r[3], foot: "Pas vendue ici" });
  return X("RecipeCard", { ...base, cost: s[0], rate: pct(s[1]), tone: tone(s[1], 35), margin: s[1], target: 35 });
};
const groupOn = (name, hue, icon, rows, make) => X("Section", {}, X("SectionHeader", { hue, icon, title: name, meta: `${rows.length} recette${rows.length > 1 ? "s" : ""}` }), X("CardGrid", {}, rows.map(make)));
const listBar = (channel, sub) => X("Toolbar", { title: "Recettes", subtitle: sub },
  channel ? X("PopUpButton", { label: "Marge sur", value: channel }) : null, channel ? labourBtn(true) : null, channel ? X("ToolbarSeparator") : null,
  X("SearchField", { placeholder: "Chercher une recette", shortcut: "⌘F", width: 232 }), B("Nouvelle recette", { variant: "primary", icon: "plus" }));
const scrMarche = () => screen({ nav: "rec", toolbar: listBar("Marché", "17 recettes, 2 à regarder sur Marché"),
  content: [
    groupOn(WATCH[0], WATCH[1], WATCH[2], REC.filter((r) => r[0] === "Tartelette citron meringuée" || r[5] === "inc"), cardOn),
    ...Object.entries(CAT).map(([k, c]) => groupOn(c[0], c[1], c[2], REC.filter((r) => r[1] === k), cardOn)),
  ] });

// no channel yet: the tiles keep their cost, a note invites to create one (Q-1104)
const cardBare = (r) => {
  const c = CAT[r[1]];
  if (r[5] === "inc" || r[1] === "bas") return card(r);
  return X("RecipeCard", { hue: c[1], icon: RICON[r[0]], name: r[0], batch: r[2], cost: r[3], unit: r[4], foot: "Sur aucun canal" });
};
const scrNoChannel = () => screen({ side: side("rec", null, { watch: 1 }), toolbar: listBar(null, "17 recettes, 1 à regarder"),
  content: [
    X("Callout", { tone: "info", compact: true }, T("div", { style: { display: "flex", alignItems: "center", gap: 12 } },
      T("p", { style: { flex: 1 } }, "Pas encore de canal de vente : les marges s'affichent dès qu'une recette a un prix sur un canal."),
      B("Créer un canal", { size: "small", icon: "plus" }))),
    groupOn(WATCH[0], WATCH[1], WATCH[2], REC.filter((r) => r[5] === "inc"), cardBare),
    ...Object.entries(CAT).map(([k, c]) => groupOn(c[0], c[1], c[2], REC.filter((r) => r[1] === k), cardBare)),
  ] });

// ---------- the recipe page: channels ----------
const chanCard = (c, o) => X("ChannelCard", { hue: c[0], icon: c[1], name: c[2], target: c[3], price: c[4],
  lines: [["TVA", c[5]], ["Prix hors taxes", c[6]], ["Coût de la recette", o.cost], ["Emballage", c[7]], ["Forfait du canal", c[8]]],
  total: o.total, margin: o.margin, rate: o.rate, rateValue: o.value, targetValue: c[12], tone: o.tone, note: o.note });
const EVENT = X("ChannelCard", { hue: "lavender", icon: "calendar", name: "Événement", target: "Objectif 40 %", empty: "Pas vendue sur ce canal.", action: "Lui donner un prix" });
const chanSec = (cards, meta = "prix saisis TTC, marge et taux de marque hors taxes") => sec("Par canal", meta, X("ChannelGrid", {}, cards));
const stepsSec = (open, meta) => sec("Étapes", meta || "6, avec 40 min de travail à 13,33 €, 25 min de four à 0,38 € et 2 h de repos", stepList2(STEPS, open));
const stepList2 = (steps, open, editor) => X("List", {}, steps.map((s, i) => i === open ? editor : X("StepRow", { number: i + 1, text: s[0], tags: s[1] })), X("ListAddRow", { shortcut: "⇧⌘E" }, "Ajouter une étape"));

// labour off: the line struck through, the total and the cards recomputed (CPT-14.3 AC2, CPT-14.8)
const NOLAB = [
  { cost: "1,74 €", total: "1,74 €", margin: "4,53 €", rate: "72,3 %", value: 72.3, tone: "good", note: "À l'objectif de 40 % dès 3,19 € TTC." },
  { cost: "1,74 €", total: "2,02 €", margin: "3,19 €", rate: "61,3 %", value: 61.3, tone: "good", note: "À l'objectif de 35 % dès 3,28 € TTC." },
  { cost: "1,74 €", total: "2,17 €", margin: "2,57 €", rate: "54,2 %", value: 54.2, tone: "good", note: "À l'objectif de 35 % dès 3,53 € TTC." },
];
const panelNoLabour = [
  isec("Coût de revient complet", "sans main d'oeuvre",
    X("Figure", { value: "1,74 €", unit: "par pièce" }),
    T("p", { className: "pa-isec-text" }, "20,93 € la fournée de 12 pièces, avant les coûts de chaque canal."),
    T("div", { style: { margin: "16px 0 12px" } }, X("CostStack", { parts: [{ share: 46, colour: "seg-1" }, { share: 2.3, colour: "seg-3" }, { share: 51.7, colour: "seg-4" }] })),
    X("Lines", {},
      X("Line", { swatch: "seg-1", label: "Matière", detail: "9,60 € la fournée, au prix des offres retenues", value: "0,80 €" }),
      struck(X("Line", { swatch: "seg-2", label: "Main d'oeuvre", detail: "1 h 12 de travail, hors du coût", value: "2,00 €" })),
      X("Line", { swatch: "seg-3", label: "Énergie", detail: "four ventilé, plaque à induction et batteur", value: "0,04 €" }),
      X("Line", { swatch: "seg-4", label: "Part de l'atelier", detail: "1 h 12 à 9,00 € de l'heure, le coût de l'atelier", value: "0,90 €" }),
      X("Line", { label: "Par pièce", value: "1,74 €", total: true }))),
  isec("Les temps", "", X("Lines", {},
    X("Line", { label: "Travail", detail: "hors du coût", value: "40 min" }),
    X("Line", { label: "Four ventilé", detail: "0,38 € d'énergie", value: "25 min" }),
    X("Line", { label: "Repos", detail: "non compté", value: "2 h" }))),
];
const scrNoLabour = () => screen({ nav: "rec", item: "tar", toolbar: tartBar("Tartelette citron meringuée", TART_SUB, false),
  content: scrolled(392, X("Section", {}, X("SectionHeader", { title: "Composants", meta: "5" }), compList(COMP)),
    chanSec([...CHAN.map((c, i) => chanCard(c, NOLAB[i])), EVENT], "sans main d'oeuvre, prix saisis TTC")),
  inspector: panelNoLabour });

// the tart's cards as they are, for the screens that keep them
const FULL = CHAN.map((c) => ({ cost: "3,74 €", total: c[9], margin: c[10], rate: pct(c[11]), value: c[11], tone: c[11] >= c[12] ? "good" : "bad", note: c[13] }));
const tartCards = CHAN.map((c, i) => chanCard(c, FULL[i]));

// giving a price on a channel where the recipe is not sold: price, VAT and packaging, the margin as it would be
const giveSheet = X("Sheet", { x: 476, width: 560, hue: "lavender", icon: "calendar", title: "Vendre sur Événement", text: "Tartelette citron meringuée, objectif 40 %" },
  X("SheetPart", {}, X("FieldGrid", { columns: "1fr 1fr" },
    field("Prix de vente TTC", tf("7,50 €", { focused: true, align: "end", numeric: true })),
    field("TVA", X("PopUpButton", { fill: true, value: "10 %, celle du canal" })),
    field("Emballage", X("PopUpButton", { fill: true, icon: "boite", value: "Boîte à tartelette" })),
    field("Par pièce", tf("1", { align: "end", numeric: true })))),
  X("SheetPart", { divided: true }, X("Lines", {},
    X("Line", { label: "Prix hors taxes", value: "6,82 €", tight: true }),
    X("Line", { label: "Coût de la recette", value: "3,74 €", tight: true }),
    X("Line", { label: "Emballage", detail: "0,28 € la boîte", value: "0,28 €", tight: true }),
    X("Line", { label: "Forfait du canal", value: "aucun", tight: true }),
    X("Line", { label: "Coût complet", value: "4,02 €", total: true, tight: true }),
    X("Line", { label: "Marge", value: "2,80 €" }),
    X("Line", { label: "Taux de marque", detail: "objectif 40 %", value: "41,0 %", valueTone: "good" }))),
  X("Actions", {}, B("Annuler"), B("Vendre sur Événement", { variant: "primary" })));
const scrGive = () => screen({ nav: "rec", item: "tar", toolbar: tartBar("Tartelette citron meringuée", TART_SUB, true),
  content: scrolled(392, X("Section", {}, X("SectionHeader", { title: "Composants", meta: "5" }), compList(COMP)), chanSec([...tartCards, EVENT])),
  inspector: costPanel, over: giveSheet });

// the copy of a sold recipe opens on its page, sold where the original is, at the same prices (CPT-13.6, Q-1107)
const scrCopy = () => screen({ side: side("rec", "tar", { tar: 5 }), toolbar: tartBar("Tartelette citron meringuée (copie)", TART_SUB, true),
  content: scrolled(392, X("Section", {}, X("SectionHeader", { title: "Composants", meta: "5" }), compList(COMP)), chanSec([...tartCards, EVENT])),
  inspector: costPanel });

// a setting of the venue missing: every recipe incomplete the same way, its margins "au plus"
const NOKWH = [
  { cost: "au moins 3,70 €", total: "au moins 3,70 €", margin: "2,57 €", rate: "41,0 %", value: 41.0, tone: "warn", note: "Marge au plus : le coût est incomplet." },
  { cost: "au moins 3,70 €", total: "au moins 3,98 €", margin: "1,23 €", rate: "23,7 %", value: 23.7, tone: "warn", note: "Marge au plus : le coût est incomplet." },
  { cost: "au moins 3,70 €", total: "au moins 4,13 €", margin: "0,61 €", rate: "12,9 %", value: 12.9, tone: "warn", note: "Marge au plus : le coût est incomplet." },
];
const panelNoKwh = [
  isec("Coût de revient", "incomplet",
    X("Callout", { title: "Au moins 3,70 € par pièce" }, T("p", {}, "Le prix du kWh manque : l'énergie de chaque recette n'est pas comptée.")),
    T("div", { style: { marginTop: 16 } }, X("Lines", {},
      X("Line", { swatch: "warn", label: "Prix du kWh", detail: "réglage de l'établissement, non saisi" }, B("Le saisir", { size: "small" }))))),
  isec("Ce qui est déjà compté", "", X("Lines", {},
    X("Line", { swatch: "seg-1", label: "Matière", detail: "9,60 € la fournée, au prix des offres retenues", value: "0,80 €" }),
    X("Line", { swatch: "seg-2", label: "Main d'oeuvre", detail: "1 h 12 de travail à 20,00 € de l'heure", value: "2,00 €" }),
    X("Line", { swatch: "warn", label: "Énergie", detail: "le prix du kWh manque", value: "0,00 €" }),
    X("Line", { swatch: "seg-4", label: "Part de l'atelier", detail: "1 h 12 à 9,00 € de l'heure", value: "0,90 €" }),
    X("Line", { label: "Au moins, par pièce", value: "3,70 €", total: true }))),
];
const scrNoKwh = () => screen({ side: side("rec", "tar", { watch: 17 }), toolbar: tartBar("Tartelette citron meringuée", "Tartes et flans, 12 pièces par fournée, coût incomplet", true),
  content: scrolled(392, X("Section", {}, X("SectionHeader", { title: "Composants", meta: "5" }), compList(COMP)),
    chanSec([...CHAN.map((c, i) => chanCard(c, NOKWH[i])), EVENT], "marges au plus, le coût est incomplet")),
  inspector: panelNoKwh });

// ---------- the recipe page: the steps and their appliance (CPT-11.7) ----------
const editor = (number, text, appliance, minutes, extra, warn) => X("StepRow", { number, text, selected: true },
  X("FieldGrid", { columns: "0.8fr 2fr 0.8fr" },
    field("Travail", tf("", { placeholder: "min", align: "end" })),
    field("Appareil et durée", T("div", { style: { display: "flex", gap: 6 } },
      warn ? T("div", { style: { flex: 1, minWidth: 0, "--line-strong": "var(--warn)" } }, X("PopUpButton", { icon: "triangle-alert", value: appliance }))
        : T("div", { style: { flex: 1, minWidth: 0 } }, X("PopUpButton", { icon: "flame", value: appliance })),
      tf(minutes, { align: "end", numeric: true, width: 76 }))),
    field("Repos", tf("", { placeholder: "min", align: "end" }))),
  extra);
const energyText = X("Text", { tone: "muted", size: "small" }, "Énergie 0,38 € : 6 kW × 25 min × 60 % × 0,25 € le kWh");
const tartSteps = (ed) => sec("Étapes", "6, avec 40 min de travail à 13,33 €, 25 min de four à 0,38 € et 2 h de repos", stepList2(STEPS, 1, ed));
const appRow = (a, on) => prop("signal", a[0], a[1], `${a[3]}, ${a[4]} % d'utilisation`, on ? "choisi" : null, on);
const chooser = pop(480, 404, 380,
  tf("", { placeholder: "Chercher ou créer un appareil", focused: true }),
  T("div", { style: { display: "flex", flexDirection: "column", gap: 2, margin: "0 -6px" } }, APP.map((a, i) => appRow(a, i === 0))),
  T("div", { className: "pa-hint", style: { display: "flex", gap: 14 } }, T("span", {}, "↑ ↓ pour choisir"), T("span", {}, "⏎ pour retenir")));
const scrStepChoose = () => screen({ nav: "rec", item: "tar", toolbar: tartBar("Tartelette citron meringuée", TART_SUB, true),
  content: scrolled(1290, X("Section", {}, X("SectionHeader", { title: "Composants", meta: "5" }), compList(COMP)), chanSec([...tartCards, EVENT]),
    tartSteps(editor(2, STEPS[1][0], "Four ventilé", "25 min", energyText))),
  inspector: costPanel, over: chooser });

// the entremets: step 3 names an appliance the venue does not have (CPT-11.7 AC3, AC4)
const ENT_STEPS = [["Mixer la purée de framboise avec le sucre, chauffer à 40 °C et incorporer la gélatine.", [{ icon: "hand", label: "Travail 15 min" }, { label: "Main d'oeuvre 5,00 €" }]],
  ["Monter la crème liquide mousseuse et l'incorporer en trois fois.", [{ icon: "hand", label: "Travail 15 min" }, { label: "Main d'oeuvre 5,00 €" }]],
  ["Cuire le fond de pâte sucrée garni de pistache au four à sole, 35 min à 170 °C.", []]];
const unknownNote = X("Callout", { compact: true }, T("p", {}, "« Four à sole » n'est pas un appareil de l'établissement : l'énergie de cette étape n'est pas comptée."),
  T("div", { style: { display: "flex", gap: 8, marginTop: 10 } }, B("Choisir l'appareil", { size: "small" }), B("Créer « Four à sole »", { size: "small", variant: "primary" })));
const entComps = [["Purée de framboise", "Ingrédient, aucune offre", "rose", "framboise", "400 g", "manque"], ["Crème liquide 35 %", "Ingrédient", "blue", "creme", "500 g", "2,05 €"], ["Pistache émondée", "Ingrédient", "green", "pistache", "120 g", "3,90 €"], ["Sucre semoule", "Ingrédient", "slate", "sucre", "150 g", "0,20 €"], ["Pâte sucrée", "Recette, base", "lavender", "rouleau", "360 g", "1,66 €"]];
const entInspector = [
  isec("Coût de revient", "incomplet",
    X("Callout", { title: "Au moins 21,40 € par entremets" }, T("p", {}, "Deux choses manquent pour un coût complet.")),
    T("div", { style: { marginTop: 16 } }, X("Lines", {},
      X("Line", { swatch: "warn", label: "Purée de framboise", detail: "aucune offre, donc aucun prix" }, B("Donner un prix", { size: "small" })),
      X("Line", { swatch: "warn", label: "« Four à sole », étape 3", detail: "appareil inconnu" }, B("Relier", { size: "small" }))))),
  isec("Ce qui est déjà compté", "", X("Lines", {},
    X("Line", { label: "Matière connue", detail: "sans la purée de framboise", value: "14,10 €" }),
    X("Line", { label: "Main d'oeuvre", detail: "30 min à 20,00 € de l'heure, par entremets", value: "4,80 €" }),
    X("Line", { label: "Énergie", detail: "sans l'étape 3, dont l'appareil est inconnu", value: "0,00 €" }),
    X("Line", { label: "Part de l'atelier", detail: "30 min à 9,00 € de l'heure", value: "2,50 €" }),
    X("Line", { label: "Au moins, par entremets", value: "21,40 €", total: true }))),
];
const entPage = (ed, over) => screen({ nav: "rec", item: "ent",
  toolbar: X("Toolbar", { history: true, title: "Entremets framboise pistache", subtitle: "Entremets, 2 entremets par fournée, coût incomplet", hue: "rose", icon: "entremets" }, recipeActions(1)),
  content: scrolled(250, sec("Composants", "5, dont 1 sans prix", compList(entComps, true)),
    sec("Étapes", "3, avec 30 min de travail à 10,00 € et 35 min d'appareil inconnu", stepList2(ENT_STEPS, 2, ed))),
  inspector: entInspector, over });
const scrStepUnknown = () => entPage(editor(3, ENT_STEPS[2][0], "Four à sole", "35 min", unknownNote, true));
const creator = pop(458, 548, 380,
  T("div", { style: { margin: "0 -6px" } }, T("div", { className: "pa-row", style: { minHeight: 0, padding: "8px 10px", borderRadius: 8, background: "var(--selected)" } },
    X("Icon", { name: "plus", size: 16 }), T("div", { className: "pa-row-text" }, T("b", {}, "Créer l'appareil « Four à sole »"), T("small", {}, "Aucun appareil de ce nom")))),
  X("FieldGrid", { columns: "1fr 1fr" }, field("Puissance", tf("9 kW", { focused: true, align: "end", numeric: true })), field("Utilisation", tf("100 %", { align: "end", numeric: true }))),
  X("Text", { tone: "muted", size: "small" }, "Énergie de l'étape : 9 kW × 35 min × 100 % × 0,25 € = 1,31 €"),
  X("Actions", {}, B("Annuler"), B("Créer", { variant: "primary" })));
const scrStepCreate = () => entPage(X("StepRow", { number: 3, text: ENT_STEPS[2][0], selected: true },
  X("FieldGrid", { columns: "0.8fr 2fr 0.8fr" },
    field("Travail", tf("", { placeholder: "min", align: "end" })),
    field("Appareil et durée", T("div", { style: { display: "flex", gap: 6 } }, T("div", { style: { flex: 1, minWidth: 0 } }, tf("Four à sole", { focused: true })), tf("35 min", { align: "end", numeric: true, width: 76 }))),
    field("Repos", tf("", { placeholder: "min", align: "end" })))), creator);

// ---------- Rentabilité: the venue ----------
const venueContent = [
  sec("L'établissement", "", X("Panel", {}, X("FieldGrid", {},
    field("Nom", tf("Pâtisserie exemple")),
    field("Fuseau horaire", X("PopUpButton", { icon: "globe", value: "Europe/Paris, heure de Paris" })),
    field("TVA", T("div", {}, X("Segmented", { items: ["Assujettie à la TVA", "Sans TVA"], label: "TVA" })))))),
  sec("Le travail", "", X("Panel", {}, figureHead("Taux horaire cible", "20,00 €", "de l'heure", "rose", "hand"),
    T("div", { style: { marginTop: 16 } }, X("Lines", {}, X("Line", { label: "20,00 € de l'heure", value: "depuis le 1er nov. 2026" }), X("Line", { label: "18,00 € de l'heure", value: "du 1er sept. au 31 oct.", valueTone: "muted" })))),
    B("Changer à partir d'une date", { size: "small" })),
  sec("Les heures de production", "", X("Panel", {}, figureHead("Heures de production", "115 h", "par mois en moyenne", "slate", "clock"),
    T("div", { style: { marginTop: 16 } }, X("Lines", {}, X("Line", { label: "30 h par semaine, 46 semaines par an", value: "depuis le 1er sept. 2026" })))),
    B("Changer à partir d'une date", { size: "small" })),
];
const workshop = (charges, rate) => isec("Coût horaire de l'atelier", "au 1er déc. 2026", X("Figure", { value: rate, unit: "de l'heure" }), T("p", { className: "pa-isec-text" }, `${charges} de charges fixes par mois ÷ 115 h de production.`));
const chargeRows = CHG.map((c) => X("ListRow", { hue: "slate", icon: c[0], badgeSize: 28, title: c[1], subtitle: c[2], value: c[3] }));
const venueBar = X("Toolbar", { title: "Établissement", subtitle: "Ce que coûtent une heure de travail et une heure d'atelier" });

// a fixed charge typed per year, shown per month
const chargeForm = X("ListFormRow", {}, T("div", { style: { flex: 1, display: "flex", flexDirection: "column", gap: 12 } },
  label("Nouvelle charge"),
  field("Nom", tf("Entretien des machines", { focused: true })),
  X("FieldGrid", { columns: "1fr auto", align: "end" }, field("Montant", tf("420,00 €", { align: "end", numeric: true })), X("Segmented", { items: ["par mois", "par an"], selected: 1, size: "small", label: "Période" })),
  field("À partir du", tf("1er déc. 2026", { numeric: true }), "35,00 € par mois"),
  X("Actions", {}, B("Annuler", { size: "small" }), B("Ajouter la charge", { size: "small", variant: "primary" }))));
const scrCharge = () => screen({ nav: "ren", item: "venue", toolbar: venueBar, content: venueContent,
  inspector: scrolled(330, T("div", {}, workshop("1 035 €", "9,00 €")), T("div", {}, isec("Charges fixes", "1 035 € par mois", X("List", {}, chargeRows, chargeForm)))) });

// the target hourly rate changed from a date, its history corrected or removed in place
const rateSheet = X("Sheet", { x: 466, width: 580, hue: "rose", icon: "hand", title: "Changer le taux horaire cible", text: "Les jours d'avant gardent leur taux." },
  X("SheetPart", {}, X("FieldGrid", { columns: "1fr 1fr" },
    field("À partir du", tf("1er janv. 2027", { numeric: true })),
    field("Taux horaire", tf("21,00 €", { focused: true, align: "end", numeric: true })))),
  X("SheetPart", { divided: true, label: "Historique" }, X("Lines", {},
    X("Line", { label: "20,00 € de l'heure", detail: "depuis le 1er nov. 2026" }, X("IconButton", { icon: "pencil", label: "Corriger", size: "small" }), X("IconButton", { icon: "trash-2", label: "Retirer", size: "small" })),
    X("Line", { label: "18,00 € de l'heure", detail: "du 1er sept. au 31 oct." }, X("IconButton", { icon: "pencil", label: "Corriger", size: "small" }), X("IconButton", { icon: "trash-2", label: "Retirer", size: "small" })))),
  X("Actions", {}, B("Annuler"), B("Enregistrer", { variant: "primary" })));
const venueInspector = [workshop("1 035 €", "9,00 €"), isec("Charges fixes", "1 035 € par mois", X("List", {}, chargeRows, X("ListAddRow", {}, "Ajouter une charge")))];
const scrRate = () => screen({ nav: "ren", item: "venue", toolbar: venueBar, content: venueContent, inspector: venueInspector, over: rateSheet });

// ---------- Rentabilité: the channels ----------
const CHANS = ["Salon de thé", "Commande", "Marché", "Événement"];
const chanBar = (items, selected, sub = `${items.length} canaux de vente`) => X("Toolbar", { title: "Canaux", subtitle: sub },
  X("Segmented", { items, selected, label: "Canal" }), X("ToolbarSeparator"), B("Nouveau canal", { icon: "plus" }));
const settings = (name, cols, ...fields) => sec(`Réglages du canal ${name}`, "", X("Panel", {}, X("FieldGrid", { columns: cols }, ...fields)));
const prodCols = (vat) => ["Produit", { label: vat ? "Prix TTC" : "Prix", align: "end" }, ...(vat ? [{ label: "TVA", align: "end" }] : []), "Emballage", { label: "Coût complet", align: "end" }, { label: "Marge", align: "end" }, { label: "Taux de marque", align: "end" }];
const labourSeg = X("Segmented", { size: "small", items: [{ label: "Avec main d'oeuvre", icon: "hand" }, "Sans"], label: "Main d'oeuvre" });
const prodRow = (p, vat) => ({ ...(p.flag ? { flagged: true } : {}), cells: [{ name: { hue: p.hue, icon: p.icon, title: p.name, subtitle: p.sub } }, { text: p.price }, ...(vat ? [{ text: p.vat, tone: "muted" }] : []),
  p.pack ? { text: p.pack, extra: p.packPrice, numeric: false } : { text: "aucun", tone: "muted" }, { text: p.cost }, { text: p.margin }, p.rateText ? { text: p.rateText, tone: "warn" } : { figure: pct(p.rate), tone: tone(p.rate, 35) }] });

// a new channel: its name, then its settings open on the page (CPT-13.5 AC5)
const newChannel = X("Sheet", { x: 526, width: 460, title: "Nouveau canal" },
  X("SheetPart", {}, field("Nom", tf("Traiteur", { focused: true }))),
  X("Actions", {}, B("Annuler"), B("Créer le canal", { variant: "primary" })));
const marcheSettings = settings("Marché", "1.3fr 1fr 1fr 1fr", field("Nom", tf("Marché")), field("TVA par défaut", tf("5,5 %", { numeric: true })), field("Forfait par pièce", tf("0,15 €", { numeric: true })), field("Objectif de taux de marque", tf("35 %", { numeric: true })));
const MARCHE_P = PROD.map((p) => ({ name: p[0], sub: p[1], hue: p[2], icon: p[3], price: p[4], vat: p[5], pack: p[6], packPrice: p[7], cost: p[8], margin: p[9], rate: p[10], flag: p[10] < 35 }));
const scrNewChannel = () => screen({ nav: "ren", item: "chan", toolbar: chanBar(CHANS, 2),
  content: [marcheSettings, sec("Produits vendus sur ce canal", "5, dont 1 sous l'objectif", X("Table", { columns: prodCols(true), rows: MARCHE_P.map((p) => prodRow(p, true)), add: "Vendre une recette ou un article revendu sur ce canal", addIcon: "search" }), labourSeg)],
  over: newChannel });
const scrEmptyChannel = () => screen({ side: side("ren", "chan", { chan: 5 }), toolbar: chanBar([...CHANS, "Traiteur"], 4),
  content: [
    settings("Traiteur", "1.3fr 1fr 1fr 1fr", field("Nom", tf("Traiteur")), field("TVA par défaut", tf("10 %", { focused: true, numeric: true })), field("Forfait par pièce", tf("", { placeholder: "0,00 €" })), field("Objectif de taux de marque", tf("", { placeholder: "%" }))),
    sec("Produits vendus sur ce canal", "aucun", X("List", {}, X("ListAddRow", { icon: "search" }, "Vendre une recette ou un article revendu sur ce canal"))),
  ] });

// an article resold as it is put on sale on Commande: it costs its purchase price, nothing else here
const COMMANDE_P = [
  { name: "Tartelette citron meringuée", sub: "Tartes et flans", hue: "gold", icon: "tartelette", price: "5,50 €", vat: "5,5 %", pack: "Boîte à tartelette", packPrice: "0,28 €", cost: "4,02 €", margin: "1,19 €", rate: 22.8, flag: true },
  { name: "Paris-brest individuel", sub: "Choux", hue: "copper", icon: "paris-brest", price: "4,80 €", vat: "5,5 %", pack: "Boîte à tartelette", packPrice: "0,28 €", cost: "3,16 €", margin: "1,39 €", rate: 30.5, flag: true },
  { name: "Entremets framboise pistache", sub: "Entremets, coût incomplet", hue: "rose", icon: "entremets", price: "48,00 €", vat: "5,5 %", pack: "Boîte à entremets", packPrice: "1,20 €", cost: "au moins 22,60 €", margin: "au plus 22,90 €", rateText: "au plus 50,3 %", flag: true },
  { name: "Flan vanille", sub: "Tartes et flans", hue: "gold", icon: "flan", price: "3,80 €", vat: "5,5 %", cost: "1,92 €", margin: "1,68 €", rate: 46.7 },
];
const sellPop = pop(256, 268, 440,
  popHead("Vendre sur Commande"),
  T("div", { style: { margin: "0 -6px" } }, prop("blue", "cup-soda", "Limonade 33 cl", "Revendu tel quel, 1,10 € la pièce", null, true)),
  T("div", { style: { borderTop: "1px solid var(--line)", paddingTop: 12, display: "flex", flexDirection: "column", gap: 12 } },
    X("FieldGrid", { columns: "1fr 1fr" }, field("Prix de vente TTC", tf("3,50 €", { focused: true, align: "end", numeric: true })), field("TVA", X("PopUpButton", { fill: true, value: "5,5 %, celle du canal" }))),
    X("Lines", {}, X("Line", { label: "Coût complet", detail: "son prix d'achat, sans main d'oeuvre ni atelier", value: "1,10 €", tight: true })),
    X("Actions", {}, B("Annuler"), B("Vendre sur Commande", { variant: "primary" }))));
const scrSellArticle = () => screen({ nav: "ren", item: "chan", toolbar: chanBar(CHANS, 1),
  content: [
    settings("Commande", "1.3fr 1fr 1fr 1fr", field("Nom", tf("Commande")), field("TVA par défaut", tf("5,5 %", { numeric: true })), field("Forfait par pièce", tf("", { placeholder: "0,00 €" })), field("Objectif de taux de marque", tf("35 %", { numeric: true }))),
    sec("Produits vendus sur ce canal", "4, dont 3 à regarder", X("Table", { columns: prodCols(true), rows: COMMANDE_P.map((p) => prodRow(p, true)), add: "lim", addIcon: "search" }), labourSeg),
  ], over: sellPop });

// a venue not subject to VAT: no VAT anywhere, margins on the price typed (Q-1103)
const MARCHE_HT = [[5, "0,83 €", 16.6], [3.8, "1,73 €", 45.5], [2.2, "1,04 €", 47.3], [1.6, "0,74 €", 46.3], [3, "1,75 €", 58.3]];
const scrNoVat = () => screen({ nav: "ren", item: "chan", toolbar: chanBar(CHANS, 2),
  content: [
    settings("Marché", "1.3fr 1fr 1fr", field("Nom", tf("Marché")), field("Forfait par pièce", tf("0,15 €", { numeric: true })), field("Objectif de taux de marque", tf("35 %", { numeric: true }))),
    sec("Produits vendus sur ce canal", "5, dont 1 sous l'objectif", X("Table", { columns: prodCols(false), rows: MARCHE_P.map((p, i) => prodRow({ ...p, margin: MARCHE_HT[i][1], rate: MARCHE_HT[i][2], flag: MARCHE_HT[i][2] < 35 }, false)), add: "Vendre une recette ou un article revendu sur ce canal", addIcon: "search" }), labourSeg),
  ] });

// ---------- Rentabilité: the appliances ----------
// an appliance name typed in M1 that matches none, linked to an appliance of the venue
const appContent = [
  sec("Nommés dans des étapes, sans appareil", "1", X("Callout", {},
    T("div", { style: { display: "flex", alignItems: "center", gap: 12 } },
      T("div", { className: "pa-row-text" }, T("b", { style: { fontSize: 13 } }, "« Four à sole »"), T("small", {}, "Étape 3 de Entremets framboise pistache, 35 min")),
      B("Relier à un appareil", { size: "small", pressed: true }), B("Créer cet appareil", { size: "small", variant: "primary" })))),
  sec("Appareils", "la puissance de la plaque signalétique", X("List", {},
    APP.map((a) => X("ListRow", { hue: "signal", icon: a[0], title: a[1], subtitle: a[2] },
      X("Rate", {}, a[3]),
      T("div", { style: { width: 112 } }, X("MarginBar", { value: a[4], max: 100, tone: "signal", label: `Utilisation ${a[4]} %` })),
      T("span", { className: "pa-num pa-muted", style: { width: 40, textAlign: "right" } }, `${a[4]} %`),
      X("IconButton", { icon: "ellipsis", label: "Plus" }))))),
];
const linkMenu = X("ContextMenu", { x: 600, y: 152, items: [{ label: "Four ventilé", shortcut: "6 kW", highlighted: true }, { label: "Plaque à induction", shortcut: "3,5 kW" }, { label: "Batteur mélangeur", shortcut: "0,8 kW" }, { label: "Cellule de refroidissement", shortcut: "1,2 kW" }] });
const scrLink = () => screen({ nav: "ren", item: "app",
  toolbar: X("Toolbar", { title: "Appareils", subtitle: "4 appareils dont l'énergie se compte à l'étape" }, B("Nouvel appareil", { icon: "plus" })),
  content: appContent,
  inspector: [isec("Prix du kWh", "depuis le 1er août 2026", X("Figure", { value: "0,25 €", unit: "le kWh, hors taxes" }))],
  over: linkMenu });

import { drinksM2, cupM2 } from "./ideas-pilotage.mjs";
import { scrPhotoAppliances, scrPhotoLink } from "./photo-appliances.mjs";

export const SCREENS_M2 = [
  ["Recettes-marge-marche", "Recettes", "Liste, marge sur Marché", scrMarche, "M2"],
  ["Recettes-sans-canal", "Recettes", "Liste, aucun canal", scrNoChannel, "M2"],
  ["Recette-sans-main-oeuvre", "Recettes", "Édition, sans main d'oeuvre", scrNoLabour, "M2"],
  ["Recette-donner-un-prix", "Recettes", "Donner un prix sur un canal", scrGive, "M2"],
  ["Recette-copie-vendue", "Recettes", "Copie d'une recette vendue", scrCopy, "M2"],
  ["Recette-reglage-manquant", "Recettes", "Coût incomplet, prix du kWh manquant", scrNoKwh, "M2"],
  ["Recette-etape-appareil", "Recettes", "Étape, choisir l'appareil", scrStepChoose, "M2"],
  ["Recette-etape-inconnu", "Recettes", "Étape, appareil inconnu", scrStepUnknown, "M2"],
  ["Recette-etape-creer-appareil", "Recettes", "Étape, créer l'appareil", scrStepCreate, "M2"],
  ["Rentabilite-charge-nouvelle", "Rentabilité", "Ajouter une charge fixe", scrCharge, "M2"],
  ["Rentabilite-taux-date", "Rentabilité", "Changer le taux horaire à partir d'une date", scrRate, "M2"],
  ["Rentabilite-canal-nouveau", "Rentabilité", "Nouveau canal", scrNewChannel, "M2"],
  ["Rentabilite-canal-vide", "Rentabilité", "Canal sans produit", scrEmptyChannel, "M2"],
  ["Rentabilite-canal-article", "Rentabilité", "Vendre un article revendu tel quel", scrSellArticle, "M2"],
  ["Rentabilite-canaux-sans-tva", "Rentabilité", "Canaux, établissement sans TVA", scrNoVat, "M2"],
  ["Rentabilite-appareil-relier", "Rentabilité", "Relier un nom à un appareil", scrLink, "M2"],
  ["Photo-appareils", "Recettes", "Photo, les appareils de l'établissement", scrPhotoAppliances, "M2"],
  ["Photo-appareil-relier", "Recettes", "Photo, relier l'appareil inconnu", scrPhotoLink, "M2"],
  ["Boissons", "Recettes", "Les boissons, une recette par tasse", drinksM2, "M2"],
  ["Boisson-tasse", "Recettes", "Le thé vert, son coût et sa marge par canal", cupM2, "M2"],
];
