// Proposals of the acceptance of 0.3.0-rc.1. CPT-6: changing what an article is dosed in, from the
// "Se dose en" of its conversions, through a sheet that says what follows: the offers and the lines of
// recipes that still convert stay as typed, the others take a value or stay empty, the cost said
// incomplete before confirming; an article sold on a channel keeps the refusal of Q-1102.
// Example data only: Œufs exemple and its suppliers are fictional.
import { X, T, B, sec, isec, field, tf, screen, NAV, ART, TYP, AICON, CAT, RICON } from "./screens.mjs";
import { mpop, sysFocus } from "./proposals-rc5.mjs";

// ---------- the article, in Articles ----------
const EGG = ["egg", "amber"];
const eggTable = (unit) => X("Table", { columns: ["Article", "Offre retenue", { label: "Prix", align: "end" }], rows: [ART[0], ART[1], ["Œufs exemple"], ...ART.slice(2, 10).filter((a) => a[0] !== "Oeufs entiers liquides")].map((a) => {
  const t = TYP[a[6] || "ing"];
  const egg = a[0] === "Œufs exemple";
  const [icon, hue] = egg ? EGG : AICON[a[0]] || [t[2], t[1]];
  return { ...(egg ? { selected: true } : {}), cells: [{ name: { hue, icon, title: a[0], subtitle: t[0] + (egg ? ", 2 offres" : "") } },
    egg ? { offer: "Grossiste exemple", detail: "carton de 3 kg" } : a[1] ? { offer: a[1], detail: a[2] } : { rate: "Aucune offre", tone: "warn" },
    egg ? (unit === "pièce" ? { price: "0,28 €", unit: "pièce", since: "depuis le 2 déc." } : { price: "5,60 €", unit: "kg", since: "depuis le 2 déc." }) : a[3] ? { price: a[3], unit: a[4], since: "depuis le " + a[5] } : ""] };
}) });
const eggToolbar = X("Toolbar", { title: "Articles", subtitle: "15 articles, 1 sans prix" }, X("PopUpButton", { value: "Tous les types" }), X("SearchField", { placeholder: "Chercher un article", shortcut: "⌘F" }), B("Nouvel article", { variant: "primary", icon: "plus" }));
// the inspector of the article, dosed in grams or in pieces
const eggInspector = (inPieces) => [
  X("InspectorHeader", { hue: EGG[1], icon: EGG[0], title: "Œufs exemple", tags: ["Ingrédient", inPieces ? "En pièces" : "En grammes", "3 recettes"] }),
  isec("Prix de l'offre retenue", "",
    X("Figure", { value: inPieces ? "0,28 €" : "5,60 €", unit: inPieces ? "/ pièce" : "/ kg" }),
    T("p", { className: "pa-isec-text" }, "Grossiste exemple, le carton de 3 kg, depuis le 2 déc. 2026")),
  isec("Offres", "2",
    X("List", {}, X("ListRow", { hue: "slate", icon: "truck", title: "Grossiste exemple", subtitle: "Carton de 3 kg à 16,80 €", selected: true }, X("Rate", { tone: "good" }, "Retenue")),
      X("ListRow", { hue: "slate", icon: "truck", title: "Ferme exemple", subtitle: "Plateau de 30 pièces, 7,1 % de plus" }, B("Retenir", { size: "small" })))),
  isec("Sert dans", "3 recettes", X("Lines", {}, ["Flan vanille", "Madeleine au miel", "Pâte sucrée"].map((n) => X("Line", { label: n }, X("Icon", { name: "chevron-right", size: 14 }))))),
];
const eggScreen = (over, inPieces = false) => screen({ nav: "ach", item: "art", toolbar: eggToolbar, content: eggTable(inPieces ? "pièce" : "kg"), inspector: eggInspector(inPieces), over });

// ---------- 1. the popover of the conversions, with what the article is dosed in on top ----------
const weightField = (value, placeholder) => T("div", { style: { display: "flex", gap: 8, alignItems: "center" } },
  T("div", { style: { flex: 1 } }, value ? tf(value, { align: "end", numeric: true }) : tf("", { placeholder, align: "end" })), X("Segmented", { items: ["g", "kg"], size: "small", label: "Unité" }));
const dosePop = mpop(946, 136, 310,
  T("b", { style: { fontFamily: "var(--font-display)", fontWeight: 800, fontSize: 16, lineHeight: "20px", marginBottom: 4 } }, "Conversions de l'article"),
  field("Se dose en", T("div", {}, sysFocus(X("Segmented", { items: ["Grammes", "Pièces", "Litres"], selected: 0, label: "Se dose en" }))),
    "Une autre unité montre d'abord ce qui change dans ses offres et ses recettes."),
  T("hr", { style: { border: 0, borderTop: "1px solid var(--menu-line)", margin: "4px 0" } }),
  field("Poids d'une pièce", weightField("50")),
  field("Poids d'un litre", weightField("", "facultatif")),
  T("div", { style: { display: "flex", justifyContent: "flex-end", gap: 8, marginTop: 6 } }, B("Annuler"), B("Enregistrer", { variant: "primary" })));
const scrDosePop = () => eggScreen(dosePop);

// ---------- 2. the sheet "Doser Œufs exemple en pièces" ----------
// a row of the sheet: what is touched, what it holds, and on the right what becomes of it
const drow = ({ hue, icon, title, sub, subTone }, ...end) => T("div", { className: "pa-row", style: { minHeight: 44, paddingTop: 6, paddingBottom: 6 } },
  X("Badge", { hue, icon, size: 28 }),
  T("div", { className: "pa-row-text" }, T("b", {}, title), sub ? T("small", subTone ? { className: "is-" + subTone } : {}, sub) : null),
  end.length ? T("div", { className: "pa-row-end" }, end) : null);
const converts = (text = "se convertit") => X("Tag", { icon: "check" }, text);
// the value typed where nothing converts, in the new unit, as the converted one is said: "soit 60 pièces"
const typed = (value, opts = {}) => T("div", { style: { display: "flex", alignItems: "center", gap: 8, fontSize: 12 } },
  T("span", { className: "pa-muted" }, "soit"), tf(value, { align: "end", numeric: true, width: 56, ...opts }), T("span", { style: { width: 40 } }, "pièces"));
const RECIPE_CAT = { "Flan vanille": "tar", "Madeleine au miel": "bis", "Pâte sucrée": "bas" };
const recipe = (name) => ({ hue: CAT[RECIPE_CAT[name]][1], icon: RICON[name], title: name });
const OFFER = { hue: "slate", icon: "truck" };
// a part of the sheet, divided as SheetPart draws it, a little tighter so that the sheet holds in the window
const part = (lab, ...kids) => T("div", { className: "pa-sheet-part", style: { marginTop: 14, paddingTop: 12 } }, T("div", { className: "pa-label", style: { marginBottom: 8 } }, lab), ...kids);

// the weight the change needs, known or to give
const weightPart = (known) => T("div", { style: { marginTop: 16 } },
  T("div", { style: { display: "grid", gridTemplateColumns: "220px minmax(0, 1fr)", columnGap: 16, alignItems: "end" } },
    field("Poids d'une pièce", known ? weightField("50") : T("div", { style: { display: "flex", gap: 8, alignItems: "center" } }, T("div", { style: { flex: 1 } }, tf("", { placeholder: "inconnu", align: "end" })), X("Segmented", { items: ["g", "kg"], size: "small", label: "Unité" }))),
    T("span", { className: "pa-hint", style: { paddingBottom: 6 } }, known
      ? "Ce que l'article tient déjà. Il convertit ce qui reste en grammes."
      : "Sans lui, donne une valeur en pièces à chaque ligne en grammes.")));

const sheetA = X("Sheet", { x: 426, width: 660, hue: EGG[1], icon: EGG[0], title: "Doser Œufs exemple en pièces", text: "Ce qui se convertit reste tel que tu l'as saisi." },
  weightPart(true),
  part("Offres",
    X("List", {},
      drow({ ...OFFER, title: "Grossiste exemple", sub: "Carton de 3 kg à 16,80 €, soit 60 pièces" }, converts()),
      drow({ ...OFFER, title: "Ferme exemple", sub: "Plateau de 30 pièces à 9,00 €" }, converts("déjà en pièces")))),
  part("Recettes",
    X("List", {},
      drow({ ...recipe("Flan vanille"), sub: "400 g, soit 8 pièces" }, converts()),
      drow({ ...recipe("Madeleine au miel"), sub: "200 g, soit 4 pièces" }, converts()),
      drow({ ...recipe("Pâte sucrée"), sub: "50 g, soit 1 pièce" }, converts()))),
  part("Ce que ça change",
    X("Lines", {}, X("Line", { label: "Prix de l'offre retenue", before: "5,60 € / kg", value: "0,28 € / pièce" })),
    T("p", { style: { marginTop: 6 } }, "Aucun coût ne change : chaque quantité garde son poids.")),
  X("Actions", {}, B("Annuler"), B("Doser en pièces", { variant: "primary" })));

const sheetB = X("Sheet", { x: 426, width: 660, hue: EGG[1], icon: EGG[0], title: "Doser Œufs exemple en pièces", text: "Ce qui se convertit reste tel que tu l'as saisi." },
  weightPart(false),
  part("Offres",
    X("List", {},
      drow({ ...OFFER, title: "Grossiste exemple", sub: "Carton de 3 kg à 16,80 €" }, typed("60")),
      drow({ ...OFFER, title: "Ferme exemple", sub: "Plateau de 30 pièces à 9,00 €" }, converts("déjà en pièces")))),
  part("Recettes",
    X("List", {},
      drow({ ...recipe("Flan vanille"), sub: "400 g" }, typed("8")),
      drow({ ...recipe("Madeleine au miel"), sub: "200 g" }, typed("4")),
      drow({ ...recipe("Pâte sucrée"), sub: "50 g, rien de saisi : coût incomplet", subTone: "warn" }, typed("", { focused: true })))),
  part("Ce que ça change",
    X("Lines", {}, X("Line", { label: "Prix de l'offre retenue", before: "5,60 € / kg", value: "0,28 € / pièce" })),
    T("div", { style: { marginTop: 10 } }, X("Callout", { tone: "warn", compact: true, title: "2 recettes auront un coût incomplet", icon: "triangle-alert" },
      T("p", {}, "Pâte sucrée, sans quantité en pièces, et Tartelette citron meringuée, qui l'utilise.")))),
  X("Actions", {}, B("Annuler"), B("Doser en pièces", { variant: "primary" })));

// blocked: the article sold on a channel would leave pieces, which Q-1102 refuses
const sheetC = X("Sheet", { x: 426, width: 660, hue: EGG[1], icon: EGG[0], title: "Doser Œufs exemple en grammes", text: "Ses offres et ses recettes se compteraient ensuite en grammes." },
  X("SheetPart", {}, X("Callout", { tone: "warn", title: "Vendu sur le canal Marché", icon: "store" },
    T("p", {}, "Œufs exemple s'y vend 0,45 € la pièce. Sur un canal, un article se vend en pièces seulement : retire-le de Marché, puis reviens changer son dosage."),
    T("div", { style: { marginTop: 12 } }, B("Ouvrir Marché", { size: "small", icon: "store" })))),
  X("Actions", {}, B("Annuler"), B("Doser en grammes", { variant: "primary", disabled: true })));

// the invoices still to review that hold the article (CPT-6, 2026-12-23): named with their supplier and
// their day, each opened from the sheet; recorded later, their line is checked in the new unit
const INVOICE = { hue: "slate", icon: "receipt" };
const sheetD = X("Sheet", { x: 426, width: 660, hue: EGG[1], icon: EGG[0], title: "Doser Œufs exemple en pièces", text: "Ce qui se convertit reste tel que tu l'as saisi." },
  weightPart(true),
  part("Offres",
    X("List", {},
      drow({ ...OFFER, title: "Grossiste exemple", sub: "Carton de 3 kg à 16,80 €, soit 60 pièces" }, converts()),
      drow({ ...OFFER, title: "Ferme exemple", sub: "Plateau de 30 pièces à 9,00 €" }, converts("déjà en pièces")))),
  part("Factures à relire",
    X("List", {},
      drow({ ...INVOICE, title: "Facture GR-55140", sub: "Grossiste exemple, 18 déc. 2026. Sa ligne se compte en pièces." }, B("Ouvrir", { size: "small" })),
      drow({ ...INVOICE, title: "Facture sans numéro", sub: "Ferme exemple, 20 déc. 2026. Il lui faut un format en pièces.", subTone: "warn" }, B("Ouvrir", { size: "small" }))),
    T("p", { style: { marginTop: 6 } }, "Elles restent à relire : chaque ligne est vérifiée de nouveau à l'enregistrement.")),
  part("Ce que ça change",
    X("Lines", {}, X("Line", { label: "Prix de l'offre retenue", before: "5,60 € / kg", value: "0,28 € / pièce" }))),
  X("Actions", {}, B("Annuler"), B("Doser en pièces", { variant: "primary" })));

const scrDoseConverts = () => eggScreen(sheetA);
const scrDoseInvoices = () => eggScreen(sheetD);
const scrDoseMissing = () => eggScreen(sheetB);
const scrDoseBlocked = () => eggScreen(sheetC, true);

// ---------- 3. the banner after the change ----------
const doneBanner = X("UndoBanner", { icon: "scale" }, "Œufs exemple se dose en pièces. 2 offres et 3 recettes ajustées.");
const scrDoseDone = () => eggScreen(doneBanner, true);

// ---------- CPT-2: "Ou le créer", prefilled from the reading of the line ----------
// The reading proposes, for each line, the article it would create: a name that keeps what tells the
// product apart (dimensions, percentage, variety) without its pack, a type, what it is dosed in, the
// format and the container of the pack, the supplier's reference. Each field so proposed carries the
// sparkles of the recipe draft ("Interprété par l'IA") until it is edited. Example data only: Grossiste
// exemple and its invoice GR-55140 are fictional.
const navInv = NAV(true).map((g) => (g.id === "ach" ? { ...g, items: [{ ...g.items[0], count: 15 }, g.items[1], { id: "fac", label: "Factures", count: 12 }] } : g));
export const sideInv = X("Sidebar", { venue: "Pâtisserie exemple", current: "ach", currentItem: "fac", nav: navInv, status: "Assistant exemple connecté", statusDetail: "par le serveur MCP local" });
export const MONO = "ui-monospace, Menlo, monospace";
// the mark of the recipe draft (apps/web/src/photo/draft-step.tsx, InterpretedMark): the sparkles, 14, lavender
export const mark = () => T("span", { role: "img", "aria-label": "Interprété par l'IA", style: { display: "inline-flex", verticalAlign: -2, color: "var(--hue-lavender)" } }, X("Icon", { name: "sparkles", size: 14 }));
// a field whose label carries the mark when the reading proposed its value
export const mfield = (lab, ai, control, hint, hintTone) => T("div", { className: "pa-labelled" },
  T("span", { className: "pa-label", style: { display: "flex", alignItems: "center", gap: 6 } }, lab, ai ? mark() : null), control,
  hint ? T("span", { className: "pa-hint", style: hintTone ? { color: "var(--" + hintTone + ")" } : undefined }, hint) : null);

// the lines of the invoice: label as printed, quantity, unit price, VAT, the article proposed
const INV = [
  { label: "Boîte pâtissière exemple - REF@ : 20x20x8cm, blanche, : paquet de 50", qty: "1", unit: "12,40 €", vat: "20 %",
    name: "Boîte pâtissière blanche 20x20x8 cm", type: 1, dose: 1, size: "50", sizeUnit: "pièces", container: "paquet", note: "Réf. REF@", price: "0,25 € / pièce", icon: ["boite", "blue"] },
  { label: "FARINE T65 EXEMPLE SAC 25KG", qty: "1", unit: "21,50 €", vat: "5,5 %",
    name: "Farine T65 exemple", type: 0, dose: 0, size: "25", sizeUnit: "kg", container: "sac", price: "0,86 € / kg", icon: ["farine", "slate"] },
  { label: "BEURRE DOUX 82% PLAQUE 1KG X10", qty: "10", unit: "9,20 €", vat: "5,5 %",
    name: "Beurre doux 82 %", type: 0, dose: 0, size: "1", sizeUnit: "kg", container: "plaque", price: "9,20 € / kg", icon: ["beurre", "gold"] },
  { label: "THE VERT SENCHA EXEMPLE VRAC 100G", qty: "1", unit: "8,40 €", vat: "5,5 %",
    name: "Thé vert sencha exemple", type: -1, dose: 0, size: "100", sizeUnit: "g", container: "sachet", price: "84,00 € / kg", icon: ["the", "green"] },
  { label: "FARINE T65 EXEMPLE SAC 1KG X10", qty: "10", unit: "1,10 €", vat: "5,5 %",
    name: "Farine T65 exemple", type: 0, dose: 0, size: "1", sizeUnit: "kg", container: "sac", price: "1,10 € / kg", icon: ["farine", "slate"] },
  { label: "Frais de port", qty: "1", unit: "9,90 €", vat: "20 %", charge: true },
];
const qtyOf = (l) => T("span", { className: "pa-muted pa-num", style: { fontSize: 12 } }, `${l.qty} × ${l.unit}`);
// a row of the list: to link (flagged), or marked to create, its article said with its price per unit
const invRow = (l, i, sel, created) => created.includes(i)
  ? X("ListRow", { hue: l.icon[1], icon: l.icon[0], badgeSize: 28, title: l.name, subtitle: `« ${l.label} », ${l.container} de ${l.size} ${l.sizeUnit}` }, qtyOf(l), X("Tag", {}, "créé"), T("b", { className: "pa-num" }, l.price))
  : X("ListRow", { hue: "signal", icon: "triangle-alert", badgeSize: 28, title: `« ${l.label} »`, subtitle: l.charge ? "Ressemble à des frais" : "Aucun article reconnu", subtitleTone: "warn", flagged: sel !== i, selected: sel === i }, qtyOf(l), B("Relier", { size: "small" }));
const toLink = (created) => INV.length - created.length;
// an inspector taller than the window, drawn scrolled by `by` points, as the person sees it once at its foot
const scrolled = (by, ...parts) => T("div", { style: { display: "flex", flexDirection: "column", gap: 24, marginTop: -by } }, ...parts);
const invPage = (sel, created, inspector) => screen({ side: sideInv,
  toolbar: X("Toolbar", { history: true, title: "Facture GR-55140", subtitle: `Grossiste exemple, 4 déc. 2026, ${toLink(created)} lignes à relier`, hue: "slate", icon: "receipt" },
    X("IconButton", { icon: "ellipsis", label: "Plus", variant: "default" }), B("Enregistrer la facture", { variant: "primary", disabled: true })),
  content: [
    sec("La facture", "", X("Panel", {}, X("FieldGrid", { columns: "1.3fr 0.9fr 1.1fr 0.9fr" },
      field("Fournisseur", X("PopUpButton", { fill: true, value: "Grossiste exemple" })), field("Numéro", tf("GR-55140")),
      field("Prix valables à partir du", tf("4 déc. 2026", { numeric: true })), field("Montant HT", tf("155,20 €", { numeric: true, align: "end" }))))),
    sec("Lignes", String(INV.length), X("List", {}, INV.map((l, i) => invRow(l, i, sel, created)))),
  ],
  inspector });

// the part of the line: its label as printed, then what to correct
const linePart = (i, ...after) => isec(`Ligne ${i + 1}`, "",
  T("div", { style: { fontFamily: MONO, fontSize: 12, lineHeight: "17px", padding: "8px 10px", borderRadius: 8, background: "var(--surface-sunken)", boxShadow: "0 0 0 1px var(--line)" } }, INV[i].label),
  T("div", { style: { marginTop: 12 } }, X("FieldGrid", { columns: "1fr 1fr 1fr" },
    field("Quantité", tf(INV[i].qty, { numeric: true, align: "end" })), field("Prix unitaire HT", tf(INV[i].unit, { numeric: true, align: "end" })), field("TVA", tf(INV[i].vat, { numeric: true, align: "end" })))),
  ...after);
// "Relier à un article": the article proposed on top when it exists or another line creates it, then the search
const linkPart = (top) => isec("Relier à un article", "",
  top ? T("div", { style: { marginBottom: 12 } }, X("List", {}, X("ListRow", { hue: top.icon[1], icon: top.icon[0], badgeSize: 28, title: top.title, subtitle: top.sub }, B("Relier", { size: "small", variant: "primary" }))),
    T("span", { className: "pa-hint", style: { display: "block", marginTop: 8 } }, top.hint)) : null,
  X("SearchField", { placeholder: "Chercher un article", width: 304 }));
// "Ou le créer", prefilled (or not) from the reading
const TYPES = ["Ingrédient", "Emballage", "Revendu tel quel"];
const DOSES = ["Grammes", "Pièces", "Litres"];
const UNIT_OF = { pièces: "pièces", kg: "kg", g: "g" };
const createPart = (l, { name = true, ai = true, typeHint, empty } = {}) => {
  const m = ai && !empty;
  return isec("Ou le créer", "",
    m ? T("div", { className: "pa-hint", style: { display: "flex", alignItems: "center", gap: 6, marginBottom: 12 } }, mark(), "Interprété par l'IA depuis la ligne, à relire") : null,
    T("div", { style: { display: "grid", gridTemplateColumns: "minmax(0, 1fr)", gridRowGap: 10 } },
      mfield("Nom", m && name, tf(name && !empty ? l.name : "", name && !empty ? {} : { placeholder: "Nom de l'article" })),
      mfield("Type", m && l.type >= 0, T("div", {}, X("Segmented", { items: TYPES, size: "small", label: "Type", selected: empty ? -1 : l.type })), typeHint, typeHint ? "warn" : undefined),
      mfield("Se dose en", m, T("div", {}, X("Segmented", { items: DOSES, size: "small", label: "Se dose en", selected: empty ? -1 : l.dose }))),
      T("div", { style: { display: "grid", gridTemplateColumns: "minmax(0, 1.5fr) minmax(0, 1fr)", gridColumnGap: 12 } },
        mfield("Format", m, T("div", { style: { display: "flex", gap: 8 } }, T("div", { style: { width: 64 } }, tf(empty ? "" : l.size, { numeric: true, align: "end" })), X("PopUpButton", { fill: true, value: empty ? "g" : UNIT_OF[l.sizeUnit] }))),
        mfield("Contenant", m, tf(empty ? "" : l.container, empty ? { placeholder: "sac, pot" } : {}))),
      l.note && !empty ? mfield("Note de l'offre", m, tf(l.note)) : null),
    T("div", { style: { marginTop: 14 } }, X("Lines", {}, X("Line", { label: "Première offre", detail: empty ? "Grossiste exemple" : `Grossiste exemple, ${l.container} de ${l.size} ${l.sizeUnit}`, value: empty ? "" : l.price }))),
    X("Actions", {}, empty ? null : B("Laisser la ligne"), B("Créer et relier", { variant: "primary" })));
};

// 1. a packaging line, every field proposed
const scrPrefilled = () => invPage(0, [], scrolled(80, linePart(0), linkPart(), createPart(INV[0])));
// 2. the butter proposed is already an article: Relier on top, the name of the form left empty
const scrExisting = () => invPage(2, [0, 1], scrolled(80, linePart(2),
  linkPart({ icon: ["beurre", "gold"], title: "Beurre doux 82 %", sub: "Déjà dans tes articles", hint: "Une offre de plus : plaque de 1 kg, 9,20 € / kg." }),
  createPart(INV[2], { name: false })));
// 3. the flour in 1 kg, whose article line 2 creates: Relier makes it its second offer
const scrCreatedByLine = () => invPage(4, [0, 1], scrolled(80, linePart(4),
  linkPart({ icon: ["farine", "slate"], title: "Farine T65 exemple", sub: "Créé par la ligne 2", hint: "Sa deuxième offre : sac de 1 kg, 1,10 € / kg." }),
  createPart(INV[4], { name: false })));
// 4. the reading could not tell the type: none chosen, asked before creating
const scrTypeUnsure = () => invPage(3, [0, 1], [linePart(3), linkPart(),
  createPart(INV[3], { typeHint: "Choisis un type avant « Créer et relier »." })]);
// 5. a charge: said, nothing proposed, "Laisser la ligne" beside
const scrCharge = () => invPage(5, [0, 1], [
  linePart(5, T("div", { style: { marginTop: 14 } }, X("Callout", { tone: "info", compact: true },
    T("div", { style: { display: "flex", alignItems: "center", gap: 8 } }, T("span", { style: { flex: 1 } }, "Ressemble à des frais : laisse la ligne."), B("Laisser la ligne", { size: "small" }))))),
  linkPart(), createPart(INV[5], { empty: true })]);

// rows as PROPOSALS: [file, title, build, note, width, height]
export const RC3_PROPOSALS = [
  ["Dosage-conversions", "CPT-6. Se dose en, dans les conversions", scrDosePop, "Le tag « En grammes » ouvre les conversions de l'article. « Se dose en » vient en tête : Grammes, Pièces, Litres. Choisir une autre unité n'enregistre rien, elle ouvre la feuille qui dit ce qui change.", 1280, 800],
  ["Dosage-convertit", "CPT-6. Doser en pièces, tout se convertit", scrDoseConverts, "Le poids d'une pièce est connu : il est repris en tête, modifiable, enregistré avec le changement. Les offres et les lignes de recettes restent telles que tu les as saisies et se convertissent, la valeur en pièces dite à côté. Le prix de l'offre retenue passe au prix par pièce ; aucun coût ne change.", 1280, 800],
  ["Dosage-poids-manquant", "CPT-6. Doser en pièces, sans poids d'une pièce", scrDoseMissing, "Sans le poids, ce qui est en grammes ne se convertit pas : chaque ligne prend sa valeur en pièces, ou reste vide. Une ligne vide rend son coût incomplet, dit avant de confirmer, avec les recettes qui l'utilisent. Donner le poids en tête remplit les lignes.", 1280, 800],
  ["Dosage-factures", "CPT-6. Doser en pièces, des factures à relire", scrDoseInvoices, "Décidé le 23 déc. 2026 : une facture encore à relire dont une ligne est reliée à l'article est nommée, avec son fournisseur et son jour, et s'ouvre de la feuille. Elle reste à relire ; à son enregistrement, sa ligne est vérifiée dans la nouvelle unité : elle se convertit avec les poids de l'article, sinon l'enregistrement est refusé en disant ce qui manque.", 1280, 800],
  ["Dosage-bloque", "CPT-6. Un article vendu reste en pièces", scrDoseBlocked, "Q-1102 : sur un canal, seul ce qui se compte en pièces se vend. La feuille nomme le canal et y mène ; « Doser en grammes » reste grisé.", 1280, 800],
  ["Dosage-fait", "CPT-6. Après le changement", scrDoseDone, "Le bandeau dit ce qui a suivi, avec Annuler ; l'article dit « En pièces » et son prix par pièce. Activité écrit « Dosage de Œufs exemple : grammes, puis pièces ».", 1280, 800],
  ["Ligne-prefillee", "CPT-2. Une ligne d'emballage, préremplie depuis sa lecture", scrPrefilled, "La lecture propose l'article à créer : le nom garde ce qui distingue le produit (les dimensions : une autre taille est un autre article) et laisse le conditionnement ; le type, le dosage, le format et le contenant du paquet ; la référence du fournisseur va dans la note de l'offre. Chaque champ proposé porte les étincelles du brouillon de recette, « Interprété par l'IA », jusqu'à ce que tu le modifies. Le prix par pièce de la première offre est celui de Comptoir.", 1280, 800],
  ["Ligne-deja-dans-tes-articles", "CPT-2. L'article proposé existe déjà", scrExisting, "Le nom proposé est celui d'un de tes articles, sans offre de ce fournisseur : il vient en tête de « Relier à un article », avec Relier, et le format lu. Le nom de « Ou le créer » reste vide, pour ne pas créer un doublon.", 1280, 800],
  ["Ligne-creee-par-une-autre", "CPT-2. Deux lignes pour le même nouvel article", scrCreatedByLine, "La ligne 2 crée Farine T65 exemple en sac de 25 kg. La ligne 5, en sac de 1 kg, la propose en tête avec Relier : elle devient sa deuxième offre, avec son propre format. Pas une variante : une variante est une autre forme du produit que la recette choisit.", 1280, 800],
  ["Ligne-type-incertain", "CPT-2. La lecture ne sait pas le type", scrTypeUnsure, "Thé en vrac : ingrédient d'une recette ou revendu tel quel. Aucun type n'est coché ni marqué ; la consigne dit d'en choisir un avant « Créer et relier », qui le redemande sinon. Le reste est proposé.", 1280, 800],
  ["Ligne-frais", "CPT-2. Des frais de port", scrCharge, "Une ligne qui ressemble à des frais n'a pas de proposition : le message le dit dans la ligne, « Laisser la ligne » à côté. Le formulaire reste vide, pour le cas où ce serait un article.", 1280, 800],
];
