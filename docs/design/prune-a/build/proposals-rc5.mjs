// Proposals of the acceptance of 0.1.0-rc.5, from the trial of the assistant on real recipes
// (docs/decisions.md, "The trial of the assistant on real recipes"): B, the note and the details
// of an offer; E, a price older than a number of days. Example data only.
import { X, T, B, sec, isec, field, tf, pop, popHead, screen, artHead, artToolbar, ART, TYP, AICON, settings, scrRec, sgroup, srow, PANES, tartToolbar, compRow, COMP, channels, stepList, STEPS } from "./screens.mjs";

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
const offersList = (open) => isec("Offres", "3",
  X("List", {}, OFFERS.map(([name, sub, below], i) => orow({ title: name, sub, below, selected: i === 0, focused: i === open },
    i === 0 ? X("Rate", { tone: "good" }, "Retenue") : B("Retenir", { size: "small" }), more(name)))),
  X("Actions", { align: "start" }, B("Ajouter une offre", { size: "small", icon: "plus" })));
const artContent = X("Table", { columns: ["Article", "Offre retenue", { label: "Prix", align: "end" }], rows: [ART[0], ART[1], ART.find((a) => a[0] === "Chocolat noir 64 %"), ...ART.slice(2, 10)].map((a) => {
  const t = TYP[a[6] || "ing"];
  const chosen = a[0] === "Chocolat noir 64 %";
  return { ...(chosen ? { selected: true } : {}), cells: [{ name: { hue: (AICON[a[0]] || [0, t[1]])[1], icon: (AICON[a[0]] || [t[2]])[0], title: a[0], subtitle: t[0] + (chosen ? ", 3 offres" : "") } },
    chosen ? { offer: "Supermarché exemple", detail: "sachet de 1 kg" } : a[1] ? { offer: a[1], detail: a[2] } : { rate: "Aucune offre", tone: "warn" },
    chosen ? { price: "13,95 €", unit: "kg", since: "depuis le 20 nov." } : a[3] ? { price: a[3], unit: a[4], since: "depuis le " + a[5] } : ""] };
}) });
const offerMenu = X("ContextMenu", { x: 1000, y: 468, items: [{ label: "Modifier l'offre…", highlighted: true }, { label: "Ouvrir la page du produit" }, "-", { label: "Supprimer l'offre" }] });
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

// rows as PROPOSALS: [file, title, build, note, width, height]
export const RC5_PROPOSALS = [
  ["Offre-menu", "B. Le « … » d'une offre", scrOfferMenu, "Le détail d'une offre sous son prix : marque, gamme, label, lien (icône), note entre guillemets. La corbeille passe dans le « … », avec Modifier et Ouvrir la page du produit.", 1280, 800],
  ["Offre-modifier", "B. Modifier une offre", scrOfferEdit, "Un popover, comme le prix à corriger : le conditionnement, la marque, la gamme, le label en texte libre, le lien et la note, tous facultatifs.", 1280, 800],
  ["Prix-ancien-article", "E. Un prix ancien, dans Articles", scrOldArticle, "La liste dit « ancien, du 28 juil. » à la place de « depuis le ». L'inspecteur l'explique et propose « Le prix n'a pas changé », qui relève le même prix à la date du jour.", 1280, 800],
  ["Prix-ancien-recette", "E. Un prix ancien, dans une recette", scrOldRecipe, "Le coût reste complet. La ligne le dit, une base le compte, l'inspecteur liste les prix anciens avec « Relever ».", 1280, 800],
  ["Prix-ancien-reglage", "E. Le seuil, dans Réglages", scrOldSettings, "90 jours par défaut, dans Général.", 1280, 800],
];
