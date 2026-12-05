// Proposals of the acceptance of 0.1.0-rc.5, from the trial of the assistant on real recipes
// (docs/decisions.md, "The trial of the assistant on real recipes"): B, the note and the details
// of an offer; E, a price older than a number of days. Example data only.
import { X, T, B, sec, isec, field, tf, pop, popHead, screen, artHead, artToolbar, ART, TYP, AICON, settings, scrRec, sgroup, srow, PANES, tartToolbar, compRow, COMP, channels, stepList, STEPS, costPanel } from "./screens.mjs";

// ---------- B: the note and the details of an offer ----------
const CHOC = X("InspectorHeader", { hue: "copper", icon: "chocolat", title: "Chocolat noir 64 %", tags: ["Ingrédient", "En grammes", "4 recettes"] });
const chocPrice = isec("Prix de l'offre retenue", "",
  X("Figure", { value: "13,95 €", unit: "/ kg" }),
  T("p", { className: "pa-isec-text" }, "Supermarché exemple, le sachet de 1 kg, depuis le 20 nov. 2026"));
// a subtitle on several lines: the pack and its price, the details, the note
const lines = (...parts) => parts.filter(Boolean).map((p) => (typeof p === "string" ? T("span", { style: { display: "block" } }, p) : p));
const details = (text, link) => T("span", { style: { display: "flex", alignItems: "center", gap: 6 } }, text, link ? X("Icon", { name: "globe", size: 12 }) : null);
// a row of an offer, as ListRow draws it, its subtitle on several lines
const orow = ({ title, sub, below, selected, focused }, ...end) => T("div", { className: "pa-row is-top" + (selected ? " is-selected" : ""), style: focused ? { boxShadow: "inset 0 0 0 2px var(--focus)" } : {} },
  X("Badge", { hue: "slate", icon: "truck", size: 32 }),
  T("div", { className: "pa-row-text", style: { whiteSpace: "normal" } }, T("b", { style: { whiteSpace: "normal" } }, title),
    T("div", { style: { display: "flex", alignItems: "flex-start", gap: 12 } },
      T("small", { style: { flex: 1, minWidth: 0, whiteSpace: "normal" } }, sub),
      T("div", { className: "pa-row-end", style: { flex: "none" } }, end)),
    below ? T("small", { style: { whiteSpace: "normal", marginTop: 4 } }, below) : null));
const note = (text) => T("span", { style: { display: "block", fontStyle: "italic" } }, `« ${text} »`);
const more = (name) => X("IconButton", { icon: "ellipsis", label: `Plus, l'offre de ${name}`, size: "small" });
const OFFERS = [
  ["Supermarché exemple", lines("Sachet de 1 kg à 13,95 €"), lines(details("Marque exemple, Dessert 64 %"))],
  ["Épicerie fine exemple", lines("Seau de 3 kg à 52,62 €", T("span", { style: { display: "block", color: "var(--warn)" } }, "3,59 € de plus par kg (25,7 %)")), lines(details("Marque exemple, Inaya 65 %, pistoles, bio", true), note("Épuisé en décembre"))],
  ["Grossiste exemple", lines("Carton de 5 kg à 74,00 €", T("span", { style: { display: "block", color: "var(--warn)" } }, "0,85 € de plus par kg (6,1 %)")), null],
];
// the card of an offer, redrawn: its actions on the line of its name, what it says below on the
// whole width of the card, the unit price on the right of the pack, the details as tags
const tag = (text) => T("span", { style: { display: "inline-block", padding: "1px 7px", borderRadius: 999, background: "var(--surface-sunken)", border: "1px solid var(--line)", fontSize: 11, lineHeight: "16px", color: "var(--fg)" } }, text);
const ocard = ({ name, pack, unit, more: diff, tags, link, note: said, selected, focused }) => T("div", { className: "pa-row is-top" + (selected ? " is-selected" : ""), style: { display: "block", ...(focused ? { boxShadow: "inset 0 0 0 2px var(--focus)" } : {}) } },
  T("div", { style: { display: "flex", alignItems: "center", gap: 10 } },
    T("b", { style: { flex: 1, minWidth: 0, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" } }, name),
    selected ? X("Rate", { tone: "good" }, "Retenue") : B("Retenir", { size: "small" }), more(name)),
  T("div", { style: { marginTop: 8, display: "flex", flexDirection: "column", gap: 4, fontSize: 12, color: "var(--muted)" } },
    T("div", { style: { display: "flex", justifyContent: "space-between", gap: 12 } }, T("span", {}, pack), T("b", { className: "pa-num", style: { color: "var(--fg)", fontWeight: 600 } }, unit)),
    diff ? T("span", { style: { color: "var(--warn)" } }, diff) : null,
    tags || link ? T("div", { style: { display: "flex", flexWrap: "wrap", alignItems: "center", gap: 4, marginTop: 4 } }, (tags || []).map(tag), link ? T("span", { style: { display: "inline-flex", alignItems: "center", gap: 4, marginLeft: 4, color: "var(--muted)" } }, X("Icon", { name: "globe", size: 12 }), "Page du produit") : null) : null,
    said ? T("div", { style: { display: "flex", gap: 6, alignItems: "flex-start", marginTop: 4, padding: "6px 8px", borderRadius: 6, background: "var(--surface-sunken)", color: "var(--fg)" } }, X("Icon", { name: "pencil", size: 12 }), T("span", {}, said)) : null));
const OFFER_CARDS = [
  { name: "Supermarché exemple", pack: "Sachet de 1 kg à 13,95 €", unit: "13,95 € / kg", tags: ["Marque exemple", "Dessert 64 %"] },
  { name: "Épicerie fine exemple", pack: "Seau de 3 kg à 52,62 €", unit: "17,54 € / kg", more: "3,59 € de plus par kg (25,7 %)", tags: ["Marque exemple", "Inaya 65 %, pistoles", "bio"], link: true, note: "Épuisé en décembre" },
  { name: "Grossiste exemple", pack: "Carton de 5 kg à 74,00 €", unit: "14,80 € / kg", more: "0,85 € de plus par kg (6,1 %)" },
];
const offersList = (open) => isec("Offres", "3",
  X("List", {}, OFFER_CARDS.map((o, i) => ocard({ ...o, selected: i === 0, focused: i === open }))),
  X("Actions", { align: "start" }, B("Ajouter une offre", { size: "small", icon: "plus" })));
const artContent = X("Table", { columns: ["Article", "Offre retenue", { label: "Prix", align: "end" }], rows: [ART[0], ART[1], ART.find((a) => a[0] === "Chocolat noir 64 %"), ...ART.slice(2, 10)].map((a) => {
  const t = TYP[a[6] || "ing"];
  const chosen = a[0] === "Chocolat noir 64 %";
  return { ...(chosen ? { selected: true } : {}), cells: [{ name: { hue: (AICON[a[0]] || [0, t[1]])[1], icon: (AICON[a[0]] || [t[2]])[0], title: a[0], subtitle: t[0] + (chosen ? ", 3 offres" : "") } },
    chosen ? { offer: "Supermarché exemple", detail: "sachet de 1 kg" } : a[1] ? { offer: a[1], detail: a[2] } : { rate: "Aucune offre", tone: "warn" },
    chosen ? { price: "13,95 €", unit: "kg", since: "depuis le 20 nov." } : a[3] ? { price: a[3], unit: a[4], since: "depuis le " + a[5] } : ""] };
}) });
const offerMenu = X("ContextMenu", { x: 1000, y: 540, items: [{ label: "Modifier l'offre…", highlighted: true }, { label: "Ouvrir la page du produit" }, "-", { label: "Supprimer l'offre" }] });
// a popover on the material of the menu (docs/decisions.md, entry 29 of the acceptance): the translucent
// ground of the menu, its shadow, a radius of 8, padded 14, no arrow; each label on the left of its field,
// right-aligned, as macOS lays out a form; a field focused in the blue of the system
const MENU = { background: "rgba(247, 243, 246, 0.86)", backdropFilter: "blur(30px) saturate(1.8)", boxShadow: "0 0 0 0.5px rgba(0, 0, 0, 0.25), 0 12px 34px rgba(0, 0, 0, 0.24)", color: "#1d1d1f" };
const mpop = (x, y, w, ...kids) => T("div", { style: { position: "absolute", zIndex: 30, left: x, top: y, width: w, padding: 14, boxSizing: "border-box", borderRadius: 8, ...MENU, display: "flex", flexDirection: "column", gap: 8 } }, ...kids);
const beside = (lab, control, hint) => T("div", { style: { display: "grid", gridTemplateColumns: "112px minmax(0, 1fr)", columnGap: 8, alignItems: "center" } },
  T("span", { style: { textAlign: "right", fontSize: 13 } }, lab), control,
  hint ? T("span", { className: "pa-hint", style: { gridColumn: 2, marginTop: 2 } }, hint) : null);
const sysFocus = (node) => T("div", { style: { "--accent": "#0a68d8", "--focus": "#0a68d8" } }, node);
const offerPop = mpop(510, 286, 400,
  T("b", { style: { fontSize: 13, marginBottom: 4 } }, "Offre de Épicerie fine exemple"),
  beside("Conditionnement", T("div", { style: { display: "grid", gridTemplateColumns: "56px 64px minmax(0, 1fr)", gap: 6 } }, tf("3", { align: "end", numeric: true }), X("PopUpButton", { fill: true, value: "kg" }), tf("seau"))),
  beside("Marque", sysFocus(tf("Marque exemple", { focused: true }))),
  beside("Gamme", tf("Inaya 65 %, pistoles")),
  beside("Label", tf("bio"), "Bio, Label Rouge, AOP… Un texte libre."),
  beside("Page du produit", tf("https://epicerie-exemple.fr/inaya-65")),
  beside("Note", tf("Épuisé en décembre")),
  T("div", { style: { display: "flex", justifyContent: "flex-end", gap: 8, marginTop: 6 } }, B("Annuler"), B("Enregistrer", { variant: "primary" })));
const scrOfferMenu = () => screen({ nav: "ach", item: "art", toolbar: artToolbar, content: artContent, inspector: [CHOC, chocPrice, offersList(1)], over: offerMenu });
const scrOfferEdit = () => screen({ nav: "ach", item: "art", toolbar: artToolbar, content: artContent, inspector: [CHOC, chocPrice, offersList(1)], over: offerPop });

// ---------- E: a price older than a number of days ----------
const OLD = "Prix de plus de 90 jours";
const oldArtToolbar = X("Toolbar", { title: "Articles", subtitle: "15 articles, 1 sans prix, 2 anciens" }, X("PopUpButton", { value: "Tous les types" }), X("SearchField", { placeholder: "Chercher un article", shortcut: "⌘F" }), B("Nouvel article", { variant: "primary", icon: "plus" }));
const OLDS = { "Farine T55": "2 juin", "Chocolat noir 64 %": "28 juil." };
// the chocolate moved up so that its row shows, selected
const ART_SHOWN = [ART[0], ART[1], ART.find((a) => a[0] === "Chocolat noir 64 %"), ...ART.slice(2).filter((a) => a[0] !== "Chocolat noir 64 %")];
const oldTable = X("Table", { columns: ["Article", "Offre retenue", { label: "Prix", align: "end" }], rows: ART_SHOWN.map((a) => {
  const t = TYP[a[6] || "ing"];
  const old = OLDS[a[0]];
  return { ...(a[0] === "Chocolat noir 64 %" ? { selected: true } : {}), cells: [{ name: { hue: (AICON[a[0]] || [0, t[1]])[1], icon: (AICON[a[0]] || [t[2]])[0], title: a[0], subtitle: t[0] } },
    a[1] ? { offer: a[1], detail: a[2] } : { rate: "Aucune offre", tone: "warn" },
    a[3] ? (old ? { price: a[3], unit: a[4], since: "ancien, du " + old } : { price: a[3], unit: a[4], since: "depuis le " + a[5] }) : ""] };
}) });
const oldInspector = [
  X("InspectorHeader", { hue: "copper", icon: "chocolat", title: "Chocolat noir 64 %", tags: ["Ingrédient", "En grammes", "4 recettes"] }),
  isec("Prix de l'offre retenue", "",
    X("Figure", { value: "14,80 €", unit: "/ kg" }),
    T("p", { className: "pa-isec-text" }, "Chocolatier exemple, le sac de 5 kg, depuis le 28 juil. 2026"),
    T("div", { style: { margin: "12px 0 16px" } }, X("Callout", { tone: "warn", compact: true, title: OLD, icon: "clock" }, T("p", {}, "Relevé il y a 130 jours. Saisis le prix du jour, même s'il n'a pas changé : les recettes cesseront de le signaler."))),
    X("FieldGrid", { columns: "1fr 1fr" }, field("À partir du", tf("5 déc. 2026", { numeric: true })), field("Nouveau prix HT", tf("", { placeholder: "0,00 €", align: "end", focused: true }))),
    X("Actions", {}, B("Le prix n'a pas changé"), B("Enregistrer", { variant: "primary" }))),
  isec("Offres", "1",
    X("List", {}, orow({ title: "Chocolatier exemple", sub: lines("Sac de 5 kg à 74,00 €", T("span", { style: { display: "block", color: "var(--warn)" } }, "Prix du 28 juil. 2026, ancien")), selected: true }, X("Rate", { tone: "good" }, "Retenue")))),
];
const scrOldArticle = () => screen({ nav: "ach", item: "art", toolbar: oldArtToolbar, content: oldTable, inspector: oldInspector });

// the recipe: its line says the price is old, the cost stays whole and says which prices are old
const OLD_COMP = [["Crème citron", "Recette, base", "lavender", "citron", "600 g", "6,15 €"], ["Pâte sucrée", "Recette, base, 1 prix ancien", "lavender", "rouleau", "360 g", "1,66 €"], ["Meringue italienne", "Recette, base", "lavender", "meringue", "300 g", "1,20 €"], ["Chocolat noir 64 %, copeaux", "Ingrédient, prix du 28 juil.", "copper", "chocolat", "40 g", "0,59 €"], ["Citron vert, zestes", "Ingrédient, 60 % de perte", "green", "citron", "1 pièce", "0,40 €"]];
const oldCompList = X("List", {}, OLD_COMP.map((c, i) => X("ListRow", { hue: c[2], icon: c[3], title: c[0], subtitle: c[1], value: c[5], ...(i === 1 || i === 3 ? { subtitleTone: "warn" } : {}) },
  X("Stepper", { value: c[4] }), X("IconButton", { icon: "trash-2", label: "Retirer " + c[0] }))), X("ListAddRow", { icon: "search", shortcut: "⇧⌘A" }, "Ajouter un article ou une recette"));
const oldCost = [
  isec("Coût de revient complet", "",
    X("Figure", { value: "3,76 €", unit: "par pièce" }),
    T("p", { className: "pa-isec-text" }, "45,12 € la fournée de 12 pièces, avant les coûts de chaque canal."),
    T("div", { style: { margin: "16px 0 12px" } }, X("CostStack", { parts: [{ share: 21.6, colour: "seg-1" }, { share: 53.3, colour: "seg-2" }, { share: 1.2, colour: "seg-3" }, { share: 23.9, colour: "seg-4" }] })),
    X("Lines", {},
      X("Line", { swatch: "seg-1", label: "Matière", detail: "9,79 € la fournée, au prix des offres retenues", value: "0,82 €" }),
      X("Line", { swatch: "seg-2", label: "Main d'oeuvre", detail: "1 h 12 de travail à 20,00 € de l'heure", value: "2,00 €" }),
      X("Line", { swatch: "seg-3", label: "Énergie", detail: "four ventilé, plaque à induction et batteur", value: "0,04 €" }),
      X("Line", { swatch: "seg-4", label: "Part de l'atelier", detail: "1 h 12 à 9,00 € de l'heure, le coût de l'atelier", value: "0,90 €" }),
      X("Line", { label: "Par pièce", value: "3,76 €", total: true }))),
  isec("Prix anciens", "2",
    X("Lines", {},
      X("Line", { swatch: "warn", label: "Chocolat noir 64 %", detail: "du 28 juil., il y a 130 jours" }, B("Relever", { size: "small" })),
      X("Line", { swatch: "warn", label: "Farine T55, dans la pâte sucrée", detail: "du 2 juin, il y a 186 jours" }, B("Relever", { size: "small" }))),
    T("p", { className: "pa-isec-text", style: { marginTop: 8 } }, "Le coût les compte tels quels. Un prix devient ancien après 90 jours, réglable dans Réglages.")),
];
const scrOldRecipe = () => screen({ nav: "rec", item: "tar", toolbar: tartToolbar(1, "Tartes et flans, 12 pièces par fournée, 2 prix anciens"),
  content: [sec("Composants", "5, dont 2 avec un prix ancien", oldCompList), channels, sec("Étapes", "6", stepList(STEPS.slice(0, 3), 1))], inspector: oldCost });

// Réglages, Général: the number of days, beside the appearance
const daysField = T("div", { style: { width: 120, display: "flex", alignItems: "center", gap: 8 } }, T("div", { style: { width: 64 } }, tf("90", { align: "end", numeric: true, focused: true })), T("span", {}, "jours"));
const scrOldSettings = () => scrRec(settings("Général", [...PANES["Général"],
  sgroup(srow("Un prix devient ancien après", "Les articles, leurs offres et les recettes le signalent ensuite, jusqu'au prochain prix relevé.", daysField))]));

// ---------- A: the offer an ingredient of a recipe is costed at ----------
// a line of a component as ListRow draws it, its subtitle holding the offer as a pop-up in the text:
// shown under the pointer and on the line selected when the preferred offer counts, always when one
// is chosen, with a pin
const offerIn = (text, { pinned, open, warn } = {}) => T("span", { style: { display: "inline-flex", alignItems: "center", gap: 3, padding: "0 4px", margin: "0 -4px", borderRadius: 4, ...(open ? { background: "var(--selected)", color: "var(--fg)" } : {}), ...(warn ? { color: "var(--warn)" } : {}) } },
  pinned ? X("Icon", { name: "lock", size: 11 }) : null, T("span", { style: { textDecoration: "underline dotted", textUnderlineOffset: 3 } }, text), X("Icon", { name: "chevron-down", size: 11 }));
// the details of the offer that counts, under the subtitle of the line: its tags, then its note
const offerDetails = (tags, said) => T("div", { style: { display: "flex", flexWrap: "wrap", alignItems: "center", gap: 4, marginTop: 6 } },
  tags.map(tag), said ? T("span", { style: { display: "inline-flex", alignItems: "center", gap: 4, marginLeft: 4, fontSize: 12, color: "var(--muted)" } }, X("Icon", { name: "pencil", size: 11 }), said) : null);
const crow = (c, sub, { hover, warn, details } = {}) => T("div", { className: "pa-row" + (hover ? " is-selected" : "") + (details ? " is-top" : "") },
  X("Badge", { hue: c[2], icon: c[3], size: 32 }),
  T("div", { className: "pa-row-text", style: { whiteSpace: "normal" } }, T("b", {}, c[0]), T("small", warn ? { className: "is-warn" } : {}, sub), details || null),
  T("div", { className: "pa-row-end" }, X("Stepper", { value: c[4] }), X("IconButton", { icon: "trash-2", label: "Retirer " + c[0] })),
  T("span", { className: "pa-row-value" + (warn ? " is-warn" : "") }, c[5]));
const CHOC_LINE = ["Chocolat noir 64 %, copeaux", "", "copper", "chocolat", "40 g", "0,56 €"];
const pinnedComp = (state) => X("List", {},
  COMP.slice(0, 3).map((c) => compRow(c)),
  state === "menu" ? crow(CHOC_LINE, ["Ingrédient, ", offerIn("offre retenue", { open: true })], { hover: true })
    : crow([...CHOC_LINE.slice(0, 5), "0,70 €"], ["Ingrédient, ", offerIn("Épicerie fine exemple", { pinned: true })], { details: offerDetails(["Marque exemple", "Inaya 65 %, pistoles", "bio"], "Épuisé en décembre") }),
  state === "menu" ? compRow(COMP[4])
    : crow(["Citron vert, zestes", "", "green", "citron", "1 pièce", "manque"], ["Ingrédient, ", offerIn("Primeur exemple, sans prix", { pinned: true, warn: true })], { warn: true }),
  X("ListAddRow", { icon: "search", shortcut: "⇧⌘A" }, "Ajouter un article ou une recette"));
// the menu of the offers, as macOS draws a pop-up's: the article's preferred offer first, then each
// offer with its unit price
const mitem = (label, price, { on, checked, detail } = {}) => T("div", { style: { display: "flex", alignItems: "flex-start", gap: 16, padding: "3px 10px", borderRadius: 5, ...(on ? { background: "#0a68d8", color: "#fff" } : {}) } },
  T("span", { style: { width: 12 } }, checked ? "✓" : ""),
  T("span", { style: { flex: 1, minWidth: 0 } }, T("span", { style: { display: "block", whiteSpace: "nowrap" } }, label), detail ? T("span", { style: { display: "block", fontSize: 11, opacity: on ? 0.9 : 0.6 } }, detail) : null),
  T("span", { className: "pa-num", style: { opacity: on ? 1 : 0.6 } }, price));
const offerChoice = T("div", { style: { position: "absolute", zIndex: 30, left: 372, top: 346, width: 420, padding: 5, borderRadius: 8, ...MENU, fontSize: 13, display: "flex", flexDirection: "column" } },
  mitem("L'offre retenue de l'article", "13,95 € / kg", { checked: true, detail: "Supermarché exemple aujourd'hui" }),
  T("hr", { style: { border: 0, borderTop: "1px solid rgba(0, 0, 0, 0.12)", margin: "5px 10px" } }),
  mitem("Supermarché exemple, sachet de 1 kg", "13,95 € / kg", { detail: "Marque exemple, Dessert 64 %" }),
  mitem("Épicerie fine exemple, seau de 3 kg", "17,54 € / kg", { on: true, detail: "Marque exemple, Inaya 65 %, pistoles, bio. « Épuisé en décembre »" }),
  mitem("Grossiste exemple, carton de 5 kg", "14,80 € / kg"));
const pinnedCost = [
  isec("Coût de revient complet", "",
    X("Figure", { value: "Incomplet" }),
    T("p", { className: "pa-isec-text" }, "L'offre choisie pour le citron vert n'a pas de prix. Le coût ne prend jamais une autre offre à sa place."),
    T("div", { style: { margin: "12px 0" } }, X("Callout", { tone: "warn", compact: true, title: "Citron vert, offre sans prix", icon: "triangle-alert" }, T("p", {}, "Donne un prix à l'offre de Primeur exemple, ou reviens à l'offre retenue de l'article."))),
    X("Lines", {},
      X("Line", { swatch: "seg-1", label: "Matière", detail: "au prix des offres retenues, 2 offres choisies sur la recette", value: "manque" }),
      X("Line", { swatch: "seg-2", label: "Main d'oeuvre", detail: "1 h 12 de travail à 20,00 € de l'heure", value: "2,00 €" }))),
];
const scrPinMenu = () => screen({ nav: "rec", item: "tar", toolbar: tartToolbar(1, "Tartes et flans, 12 pièces par fournée, vendue sur 3 canaux"),
  content: [sec("Composants", "5", pinnedComp("menu")), channels], inspector: costPanel, over: offerChoice });
const scrPinned = () => screen({ nav: "rec", item: "tar", toolbar: tartToolbar(1, "Tartes et flans, 12 pièces par fournée, coût incomplet"),
  content: [sec("Composants", "5, dont 2 sur une offre choisie", pinnedComp("pinned")), channels], inspector: pinnedCost });

// the technical sheet: what is weighed says the offer chosen and its details, which the cook reads
const scrPinnedSheet = () => {
  const qrow = (c, sub) => X("ListRow", { hue: c[2], icon: c[3], title: c[0], subtitle: sub, value: c[4], figure: true });
  const left = T("div", { style: { display: "flex", flexDirection: "column", gap: 32 } },
    sec("Bases à préparer", "3 recettes", X("List", {}, COMP.slice(0, 3).map((c) => qrow(c, "Voir sa fiche")))),
    sec("À peser", "2 ingrédients", X("List", {},
      T("div", { className: "pa-row is-top" }, X("Badge", { hue: "copper", icon: "chocolat", size: 32 }),
        T("div", { className: "pa-row-text", style: { whiteSpace: "normal" } }, T("b", {}, "Chocolat noir 64 %, copeaux"), T("small", {}, "Épicerie fine exemple"), offerDetails(["Marque exemple", "Inaya 65 %, pistoles", "bio"])),
        T("span", { className: "pa-row-figure" }, "40 g")),
      qrow(COMP[4], "Ingrédient"))));
  const right = sec("Déroulé", "40 min de travail, 25 min de four, 2 h de repos", X("List", {}, STEPS.map((st, i) => X("StepRow", { number: i + 1, text: st[0], reading: true, tags: st[1].slice(0, 1) }))));
  return screen({ nav: "rec", item: "tar", toolbar: tartToolbar(0, "Tartes et flans, 12 pièces par fournée"),
    content: T("div", { style: { display: "grid", gridTemplateColumns: "328px minmax(0, 1fr)", gap: 24, alignItems: "start" } }, left, right) });
};

// rows as PROPOSALS: [file, title, build, note, width, height]
export const RC5_PROPOSALS = [
  ["Offre-menu", "B. La carte d'une offre, redessinée", scrOfferMenu, "Le nom et ses actions sur une ligne ; dessous, sur toute la largeur : le conditionnement et son prix, le prix au kilo à droite, l'écart, les détails en étiquettes, le lien, la note dans un encart. La corbeille passe dans le « … », avec Modifier et Ouvrir la page du produit.", 1280, 800],
  ["Offre-modifier", "B. Modifier une offre", scrOfferEdit, "Un popover, comme le prix à corriger : le conditionnement, la marque, la gamme, le label en texte libre, le lien et la note, tous facultatifs.", 1280, 800],
  ["Offre-recette-choix", "A. Choisir l'offre d'un ingrédient", scrPinMenu, "Sous le pointeur ou sur la ligne choisie, le sous-titre propose « offre retenue ⌄ ». Le menu donne l'offre retenue de l'article, puis chaque offre avec son prix au kilo et ses détails.", 1280, 800],
  ["Offre-recette-choisie", "A. Une offre choisie, et une sans prix", scrPinned, "Une offre choisie reste écrite sur la ligne, avec un cadenas, ses détails et sa note dessous. Si elle n'a pas de prix, la ligne et le coût le disent : jamais d'autre offre à sa place.", 1280, 800],
  ["Offre-recette-fiche", "A. L'offre choisie sur la fiche technique", scrPinnedSheet, "À peser dit l'offre choisie et ses détails : on sait quel chocolat sortir. La note de l'offre, utile aux achats, reste en édition.", 1280, 800],
  ["Prix-ancien-article", "E. Un prix ancien, dans Articles", scrOldArticle, "La liste dit « ancien, du 28 juil. » à la place de « depuis le ». L'inspecteur l'explique et propose « Le prix n'a pas changé », qui relève le même prix à la date du jour.", 1280, 800],
  ["Prix-ancien-recette", "E. Un prix ancien, dans une recette", scrOldRecipe, "Le coût reste complet. La ligne le dit, une base le compte, l'inspecteur liste les prix anciens avec « Relever ».", 1280, 800],
  ["Prix-ancien-reglage", "E. Le seuil, dans Réglages", scrOldSettings, "90 jours par défaut, dans Général.", 1280, 800],
];
