// Proposals of the acceptance of 0.3.0-rc.1. CPT-6: changing what an article is dosed in, from the
// "Se dose en" of its conversions, through a sheet that says what follows: the offers and the lines of
// recipes that still convert stay as typed, the others take a value or stay empty, the cost said
// incomplete before confirming; an article sold on a channel keeps the refusal of Q-1102.
// Example data only: Œufs exemple and its suppliers are fictional.
import { X, T, B, isec, field, tf, screen, ART, TYP, AICON, CAT, RICON } from "./screens.mjs";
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

const scrDoseConverts = () => eggScreen(sheetA);
const scrDoseMissing = () => eggScreen(sheetB);
const scrDoseBlocked = () => eggScreen(sheetC, true);

// ---------- 3. the banner after the change ----------
const doneBanner = X("UndoBanner", { icon: "scale" }, "Œufs exemple se dose en pièces. 2 offres et 3 recettes ajustées.");
const scrDoseDone = () => eggScreen(doneBanner, true);

// rows as PROPOSALS: [file, title, build, note, width, height]
export const RC3_PROPOSALS = [
  ["Dosage-conversions", "CPT-6. Se dose en, dans les conversions", scrDosePop, "Le tag « En grammes » ouvre les conversions de l'article. « Se dose en » vient en tête : Grammes, Pièces, Litres. Choisir une autre unité n'enregistre rien, elle ouvre la feuille qui dit ce qui change.", 1280, 800],
  ["Dosage-convertit", "CPT-6. Doser en pièces, tout se convertit", scrDoseConverts, "Le poids d'une pièce est connu : il est repris en tête, modifiable, enregistré avec le changement. Les offres et les lignes de recettes restent telles que tu les as saisies et se convertissent, la valeur en pièces dite à côté. Le prix de l'offre retenue passe au prix par pièce ; aucun coût ne change.", 1280, 800],
  ["Dosage-poids-manquant", "CPT-6. Doser en pièces, sans poids d'une pièce", scrDoseMissing, "Sans le poids, ce qui est en grammes ne se convertit pas : chaque ligne prend sa valeur en pièces, ou reste vide. Une ligne vide rend son coût incomplet, dit avant de confirmer, avec les recettes qui l'utilisent. Donner le poids en tête remplit les lignes.", 1280, 800],
  ["Dosage-bloque", "CPT-6. Un article vendu reste en pièces", scrDoseBlocked, "Q-1102 : sur un canal, seul ce qui se compte en pièces se vend. La feuille nomme le canal et y mène ; « Doser en grammes » reste grisé.", 1280, 800],
  ["Dosage-fait", "CPT-6. Après le changement", scrDoseDone, "Le bandeau dit ce qui a suivi, avec Annuler ; l'article dit « En pièces » et son prix par pièce. Activité écrit « Dosage de Œufs exemple : grammes, puis pièces ».", 1280, 800],
];
