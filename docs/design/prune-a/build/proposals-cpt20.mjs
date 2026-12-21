// Proposals of the acceptance remark CPT-20: the reading of an invoice fills the right boxes. The
// article is the generic product, an existing one of the station whenever one fits; what changes its
// use (a type of flour, a size of box, a percentage of chocolate) is a variant, existing or new; the
// brand, the range and the label are details of the offer; the reference of the supplier goes into its
// note. Packaging too: a croissant bag stays one article, its size in the note, while a cake box has a
// variant per size. Example data only: Grossiste exemple, Marque exemple and the invoice GR-55210 are
// fictional.
import { X, T, B, sec, isec, field, tf, screen } from "./screens.mjs";
import { sideInv, MONO, mark, mfield } from "./proposals-rc3.mjs";

// ---------- the invoice ----------
// each line: as printed, quantity, unit price, VAT, and what the reading proposes for it
const FARINE = ["farine", "slate"];
const CHOC = ["chocolat", "copper"];
const BOX = ["boite", "blue"];
const box = (n, size, unit, price) => ({ label: `BOITE GATEAU CARREE BLANCHE ${size.replace(" x ", "X0").replace(" cm", "")} PAQ 50 REF BX-${n}`, qty: "1", unit, vat: "20 %", icon: BOX,
  article: "Boîte gâteau carrée", variant: size, pack: "paquet de 50", price, note: `Blanche, réf. BX-${n}` });
const L = [
  { label: "FARINE T55 MARQUE EXEMPLE SAC 25KG", qty: "1", unit: "21,50 €", vat: "5,5 %", icon: FARINE, article: "Farine exemple", variant: "T55", pack: "sac de 25 kg", price: "0,86 € / kg" },
  { label: "FARINE T65 MARQUE EXEMPLE SAC 25KG", qty: "1", unit: "22,75 €", vat: "5,5 %", icon: FARINE, article: "Farine exemple", variant: "T65", pack: "sac de 25 kg", price: "0,91 € / kg" },
  { label: "COUVERTURE NOIRE 70% MARQUE EXEMPLE PISTOLES CARTON 5KG", qty: "1", unit: "92,50 €", vat: "5,5 %", icon: CHOC, article: "Chocolat noir exemple", variant: "70 %", pack: "carton de 5 kg", price: "18,50 € / kg" },
  { label: "MASCARPONE MARQUE EXEMPLE GAMME EXEMPLE BIO POT 500G REF MS-5012", qty: "6", unit: "3,40 €", vat: "5,5 %", icon: ["creme", "amber"], article: "Mascarpone", pack: "pot de 500 g", price: "6,80 € / kg" },
  { label: "PECAN CERNEAUX EXTRA SAC 1KG", qty: "1", unit: "21,00 €", vat: "5,5 %", icon: ["nut", "copper"], article: "Cerneaux de pécan", pack: "sac de 1 kg", price: "21,00 € / kg" },
  box("1808", "18 x 8 cm", "11,50 €", "0,23 € / pièce"),
  box("2008", "20 x 8 cm", "12,50 €", "0,25 € / pièce"),
  box("2208", "22 x 8 cm", "14,00 €", "0,28 € / pièce"),
  box("2408", "24 x 8 cm", "15,50 €", "0,31 € / pièce"),
  box("2608", "26 x 8 cm", "17,00 €", "0,34 € / pièce"),
  { label: "SAC CROISSANT KRAFT 12X25 CARTON 1000 REF SC-1225", qty: "1", unit: "18,00 €", vat: "20 %", icon: ["shopping-bag", "blue"], article: "Sac croissant", pack: "carton de 1 000", price: "0,02 € / pièce" },
];
const named = (l) => (l.variant ? `${l.article}, ${l.variant}` : l.article);
const qtyOf = (l) => T("span", { className: "pa-muted pa-num", style: { fontSize: 12 } }, `${l.qty} × ${l.unit}`);

// a row of the list. Still to link: the line as printed, and under it what the reading proposes (the
// article, its variant, what Relier does). Linked: the article and its variant, the pack read, what
// linking did, the price per unit.
const DONE = { offer: "offre ajoutée", variant: "variante créée", variants: "variantes créées", created: "créé" };
const row = (i, state, sel) => {
  const l = L[i];
  if (DONE[state]) return X("ListRow", { hue: l.icon[1], icon: l.icon[0], badgeSize: 28, title: named(l), subtitle: `« ${l.label} », ${l.pack}` }, qtyOf(l), X("Tag", {}, DONE[state]), T("b", { className: "pa-num" }, l.price));
  // a proposal carries the sparkles of the reading; a hesitation the warning, as a line without article today
  const unsure = state.startsWith("Ressemble");
  return X("ListRow", { hue: unsure ? "signal" : "lavender", icon: unsure ? "triangle-alert" : "sparkles", badgeSize: 28, title: `« ${l.label} »`, subtitle: state, subtitleTone: unsure ? "warn" : undefined, flagged: sel !== i, selected: sel === i }, qtyOf(l), B("Relier", { size: "small" }));
};
// what the reading proposes, said in the list before the line is linked
const P = {
  0: "Farine exemple, T55 : une offre de plus",
  1: "Farine exemple : nouvelle variante T65",
  2: "Chocolat noir exemple : des variantes à créer",
  3: "Nouvel article : Mascarpone",
  4: "Ressemble à Noix de pécan exemple",
  5: "Nouvel article : Boîte gâteau carrée, 18 x 8 cm",
  6: "Boîte gâteau carrée (ligne 6) : nouvelle variante 20 x 8 cm",
  7: "Boîte gâteau carrée (ligne 6) : nouvelle variante 22 x 8 cm",
  8: "Boîte gâteau carrée (ligne 6) : nouvelle variante 24 x 8 cm",
  9: "Boîte gâteau carrée (ligne 6) : nouvelle variante 26 x 8 cm",
  10: "Nouvel article : Sac croissant",
};
// the page of the invoice; `states` gives each line its state (a proposal by default), `by` scrolls the content
const invPage = ({ sel, states = {}, by = 0, inspector }) => {
  const left = L.filter((_, i) => !DONE[states[i]]).length;
  return screen({ side: sideInv,
    toolbar: X("Toolbar", { history: true, title: "Facture GR-55210", subtitle: `Grossiste exemple, 14 déc. 2026, ${left} lignes à relier`, hue: "slate", icon: "receipt" },
      X("IconButton", { icon: "ellipsis", label: "Plus", variant: "default" }), B("Enregistrer la facture", { variant: "primary", disabled: true })),
    content: [
      T("div", { style: { marginTop: -by } }, sec("La facture", "", X("Panel", {}, X("FieldGrid", { columns: "1.3fr 0.9fr 1.1fr 0.9fr" },
        field("Fournisseur", X("PopUpButton", { fill: true, value: "Grossiste exemple" })), field("Numéro", tf("GR-55210")),
        field("Prix valables à partir du", tf("14 déc. 2026", { numeric: true })), field("Montant HT", tf("266,65 €", { numeric: true, align: "end" })))))),
      sec("Lignes", String(L.length), X("List", {}, L.map((_, i) => row(i, states[i] || P[i], sel)))),
    ],
    inspector });
};

// ---------- the inspector ----------
// an inspector taller than the window, drawn scrolled by `by` points
const scrolled = (by, ...parts) => T("div", { style: { display: "flex", flexDirection: "column", gap: 24, marginTop: -by } }, ...parts);
const linePart = (i) => isec(`Ligne ${i + 1}`, "",
  T("div", { style: { fontFamily: MONO, fontSize: 12, lineHeight: "17px", padding: "8px 10px", borderRadius: 8, background: "var(--surface-sunken)", boxShadow: "0 0 0 1px var(--line)" } }, L[i].label),
  T("div", { style: { marginTop: 12 } }, X("FieldGrid", { columns: "1fr 1fr 1fr" },
    field("Quantité", tf(L[i].qty, { numeric: true, align: "end" })), field("Prix unitaire HT", tf(L[i].unit, { numeric: true, align: "end" })), field("TVA", tf(L[i].vat, { numeric: true, align: "end" })))));

// what Relier keeps and what it creates: "existe" outlined, "nouvelle" on green
const chip = (text, isNew) => T("span", { className: "pa-tag" + (isNew ? "" : " is-outline"), style: isNew ? { background: "var(--hue-green-soft)", color: "var(--hue-green-ink)" } : { height: 20 } }, text);
// a line of the proposal: what it is, its value (text or a control), its status
const prow = (key, value, status) => T("div", { style: { display: "grid", gridTemplateColumns: "58px minmax(0, 1fr) auto", columnGap: 8, alignItems: "center", padding: "8px 0", borderTop: "1px solid var(--line)" } },
  T("span", { className: "pa-label", style: { display: "flex", alignItems: "center", gap: 4 } }, key), T("div", { style: { fontSize: 13, minWidth: 0 } }, value), status || T("span", {}));
// the variant: its label and status on a line, its menu under them on the whole width
const vrow = (value, status) => T("div", { style: { padding: "8px 0", borderTop: "1px solid var(--line)" } },
  T("div", { style: { display: "flex", alignItems: "center", justifyContent: "space-between", marginBottom: 6 } }, T("span", { className: "pa-label" }, "Variante"), status), popv(value));
const two = (a, ...more) => T("div", {}, T("span", { style: { display: "block" } }, a), ...more.map((b) => T("span", { className: "pa-muted", style: { display: "block", fontSize: 12 } }, b)));
// a detail of the offer read from the line, as a tag with the sparkles
const dtag = (text) => T("span", { style: { display: "inline-flex", alignItems: "center", gap: 4, padding: "1px 7px", borderRadius: 999, background: "var(--surface-sunken)", border: "1px solid var(--line)", fontSize: 11, lineHeight: "16px" } }, text);
const detailsRow = (items) => prow(T("span", { style: { display: "inline-flex", gap: 4, alignItems: "center" } }, "Détails", mark()), T("div", { style: { display: "flex", flexWrap: "wrap", gap: 4 } }, items.map(dtag)));
// the card of the proposal: the article on top, then the variant, the offer and its details, then Relier
const pcard = ({ icon, title, sub, subTone, rows, action = B("Relier", { size: "small", variant: "primary" }) }) => T("div", { className: "pa-list", style: { padding: "12px 14px 12px" } },
  T("div", { style: { display: "flex", alignItems: "center", gap: 10, paddingBottom: 10 } }, X("Badge", { hue: icon[1], icon: icon[0], size: 28 }),
    T("div", { style: { flex: 1, minWidth: 0 } }, T("b", { style: { display: "block", fontSize: 13 } }, title), T("small", { style: { display: "block", fontSize: 12, color: subTone ? `var(--${subTone})` : "var(--muted)" } }, sub))),
  ...rows,
  action ? T("div", { style: { display: "flex", justifyContent: "flex-end", gap: 8, paddingTop: 10, borderTop: "1px solid var(--line)" } }, action) : null);
const hint = (text) => T("span", { className: "pa-hint", style: { display: "block", marginTop: 8 } }, text);
const search = () => T("div", { style: { marginTop: 12 } }, X("SearchField", { placeholder: "Chercher un autre article", width: 304 }));
const linkPart = (...kids) => isec("Relier à un article", "", ...kids);
// "Ou le créer", closed when the reading found the article: it opens prefilled from the line
const createClosed = () => isec("Ou le créer", "", T("div", { style: { display: "flex", alignItems: "center", gap: 8 } }, B("Créer un autre article", { size: "small", icon: "plus" })),
  hint("Le formulaire s'ouvre prérempli depuis la ligne."));
const popv = (value, ai = true) => T("div", { style: { display: "flex", alignItems: "center", gap: 6 } }, T("div", { style: { flex: 1, minWidth: 0 } }, X("PopUpButton", { fill: true, value })), ai ? mark() : null);

// ---------- "Ou le créer", with the variant and the details of the offer ----------
const TYPES = ["Ingrédient", "Emballage", "Revendu tel quel"];
const DOSES = ["Grammes", "Pièces", "Litres"];
const subhead = (text) => T("div", { className: "pa-label", style: { marginTop: 6, paddingTop: 10, borderTop: "1px solid var(--line)", color: "var(--fg)", fontWeight: 700 } }, text);
// the details: closed, a summary of what was read; open, the four fields
const detailsClosed = (summary) => T("div", { style: { display: "flex", alignItems: "flex-start", gap: 6, padding: "8px 10px", borderRadius: 6, background: "var(--surface-sunken)", boxShadow: "inset 0 0 0 1px var(--line)" } },
  T("span", { style: { paddingTop: 1 } }, X("Icon", { name: "chevron-right", size: 14 })),
  T("div", { style: { flex: 1, minWidth: 0 } }, T("b", { style: { display: "flex", alignItems: "center", gap: 6, fontSize: 13 } }, "Détails de l'offre", mark()),
    T("span", { className: "pa-muted", style: { display: "block", fontSize: 12, marginTop: 2 } }, summary)));
const detailsOpen = ({ brand, range, label, note }) => T("div", { style: { display: "grid", gridRowGap: 10 } },
  T("div", { style: { display: "flex", alignItems: "center", gap: 6 } }, X("Icon", { name: "chevron-down", size: 14 }), T("b", { style: { fontSize: 13 } }, "Détails de l'offre")),
  T("div", { style: { display: "grid", gridTemplateColumns: "minmax(0, 1fr) minmax(0, 1fr)", gridColumnGap: 12, gridRowGap: 10 } },
    mfield("Marque", !!brand, tf(brand || "", brand ? {} : { placeholder: "facultatif" })), mfield("Gamme", !!range, tf(range || "", range ? {} : { placeholder: "facultatif" })),
    mfield("Label", !!label, tf(label || "", label ? {} : { placeholder: "bio, AOP" })), mfield("Note", !!note, tf(note || "", note ? {} : { placeholder: "facultatif" }))));
const createForm = ({ l, type, dose, size, sizeUnit, container, variant, variantHint, details, open }) => isec("Ou le créer", "",
  T("div", { className: "pa-hint", style: { display: "flex", alignItems: "center", gap: 6, marginBottom: 12 } }, mark(), "Interprété par l'IA depuis la ligne, à relire"),
  T("div", { style: { display: "grid", gridTemplateColumns: "minmax(0, 1fr)", gridRowGap: 10 } },
    mfield("Nom de l'article", true, tf(l.article), "Le produit, sans marque ni taille."),
    mfield("Type", true, T("div", {}, X("Segmented", { items: TYPES, size: "small", label: "Type", selected: type }))),
    mfield("Se dose en", true, T("div", {}, X("Segmented", { items: DOSES, size: "small", label: "Se dose en", selected: dose }))),
    mfield("Variante", !!variant, tf(variant || "", variant ? {} : { placeholder: "aucune" }), variantHint),
    subhead("Première offre, chez Grossiste exemple"),
    T("div", { style: { display: "grid", gridTemplateColumns: "minmax(0, 1.5fr) minmax(0, 1fr)", gridColumnGap: 12 } },
      mfield("Format", true, T("div", { style: { display: "flex", gap: 8 } }, T("div", { style: { width: 64 } }, tf(size, { numeric: true, align: "end" })), X("PopUpButton", { fill: true, value: sizeUnit }))),
      mfield("Contenant", true, tf(container))),
    open ? detailsOpen(details) : detailsClosed(details.summary)),
  T("div", { style: { marginTop: 14 } }, X("Lines", {}, X("Line", { label: "Prix de la première offre", detail: `${l.pack}, ${l.qty} × ${l.unit}`, value: l.price }))),
  X("Actions", {}, B("Laisser la ligne"), B("Créer et relier", { variant: "primary" })));

// ---------- 1. existing article, existing variant: one offer more ----------
const scr1 = () => invPage({ sel: 0, inspector: scrolled(0, linePart(0),
  linkPart(pcard({ icon: FARINE, title: "Farine exemple", sub: "Dans tes articles, 3 variantes", rows: [
    vrow("T55", chip("existe")),
    prow("Offre", two("Grossiste exemple", "sac de 25 kg", "0,86 € / kg"), chip("nouvelle", true)),
    detailsRow(["Marque exemple"])] }),
    hint("Une offre de plus pour T55, 0,06 € de moins par kg que Minoterie exemple, qui reste retenue."), search()),
  createClosed()) });

// ---------- 2. existing article, new variant ----------
const scr2 = () => invPage({ sel: 1, states: { 0: "offer" }, inspector: scrolled(0, linePart(1),
  linkPart(pcard({ icon: FARINE, title: "Farine exemple", sub: "Dans tes articles, 3 variantes : T45, T55, T80", rows: [
    vrow("Nouvelle variante : T65", chip("nouvelle", true)),
    prow("Offre", two("Grossiste exemple", "sac de 25 kg", "0,91 € / kg"), chip("nouvelle", true)),
    detailsRow(["Marque exemple"])] }),
    hint("Relier crée la variante T65 avec cette offre, sa retenue. Le menu propose aussi T45, T55 et T80."), search()),
  createClosed()) });

// ---------- 3. existing article without variants, the line implies one ----------
// a choice drawn as two options, the first chosen: the reading proposes it
const radio = (on) => T("span", { style: { flex: "none", width: 16, height: 16, marginTop: 1, borderRadius: 8, boxSizing: "border-box", border: on ? "5px solid var(--accent)" : "1px solid var(--line-strong)", background: "var(--surface)" } });
const option = (on, title, ...body) => T("div", { style: { display: "flex", gap: 10, padding: "10px 12px", borderRadius: 8, border: on ? "1px solid var(--accent)" : "1px solid var(--line)", background: on ? "var(--selected)" : "var(--surface)" } },
  radio(on), typeof title === "object" && title.icon ? X("Badge", { hue: title.icon[1], icon: title.icon[0], size: 28 }) : null, T("div", { style: { flex: 1, minWidth: 0, fontSize: 12, lineHeight: "17px" } }, T("b", { style: { display: "block", fontSize: 13, marginBottom: 2 } }, title.text || title), ...body));
const scr3 = () => invPage({ sel: 2, states: { 0: "offer", 1: "variant" }, inspector: scrolled(150, linePart(2),
  linkPart(pcard({ icon: CHOC, title: "Chocolat noir exemple", sub: "Dans tes articles, sans variante, 2 offres", rows: [
    T("div", { style: { display: "grid", gridRowGap: 8, padding: "10px 0", borderTop: "1px solid var(--line)" } },
      T("span", { style: { fontSize: 12, display: "flex", gap: 6, alignItems: "center" } }, mark(), "La ligne dit 70 %, qui change l'usage."),
      option(true, "Créer des variantes",
        T("span", { className: "pa-muted", style: { display: "block" } }, "Cette offre va dans 70 %. Tes 2 offres vont dans :"),
        T("div", { style: { display: "flex", alignItems: "center", gap: 6, marginTop: 6 } }, T("div", { style: { width: 96 } }, tf("64 %")), mark()),
        T("span", { className: "pa-muted", style: { display: "block", marginTop: 6 } }, "Lu dans leurs détails : Dessert 64 %. Les recettes gardent leur prix.")),
      option(false, "Garder sans variante",
        T("span", { className: "pa-muted", style: { display: "block" } }, "Une offre de plus ; 70 % va dans sa gamme."))),
    prow("Offre", two("Grossiste exemple", "carton de 5 kg", "18,50 € / kg"), chip("nouvelle", true)),
    detailsRow(["Marque exemple", "Couverture, pistoles"])],
    action: B("Créer les variantes et relier", { size: "small", variant: "primary" }) }), search()),
  createClosed()) });

// ---------- 4. a new article, without variant, its details read ----------
const MASC = { l: L[3], type: 0, dose: 0, size: "500", sizeUnit: "g", container: "pot", variantHint: "Rien sur la ligne ne change l'usage.",
  details: { brand: "Marque exemple", range: "Gamme exemple", label: "bio", note: "Réf. MS-5012" } };
const scr4 = () => invPage({ sel: 3, states: { 0: "offer", 1: "variant", 2: "variants" }, inspector: scrolled(250, linePart(3),
  linkPart(hint("Aucun de tes articles ne ressemble à cette ligne."), search()),
  createForm({ ...MASC, open: true })) });

// ---------- 5. one new article, five variants, over five lines ----------
const scr5 = () => invPage({ sel: 6, by: 240, states: { 0: "offer", 1: "variant", 2: "variants", 3: "created", 5: "created" }, inspector: scrolled(0, linePart(6),
  linkPart(pcard({ icon: BOX, title: "Boîte gâteau carrée", sub: "Créé par la ligne 6, avec 18 x 8 cm", rows: [
    vrow("Nouvelle variante : 20 x 8 cm", chip("nouvelle", true)),
    prow("Offre", two("Grossiste exemple", "paquet de 50", "0,25 € / pièce"), chip("nouvelle", true)),
    detailsRow(["Note : blanche, réf. BX-2008"])] }),
    hint("Les lignes 8 à 10 ajoutent de même 22, 24 et 26 x 8 cm."), search()),
  createClosed()) });

// ---------- 6. the reading hesitates: the person chooses ----------
const PECAN = { l: L[4], type: 0, dose: 0, size: "1", sizeUnit: "kg", container: "sac", variant: "", details: { summary: "Gamme : extra" } };
// two options, neither chosen; Relier waits for the choice, the form below opens with the second
const scr6 = () => invPage({ sel: 4, states: { 0: "offer", 1: "variant", 2: "variants", 3: "created" }, inspector: scrolled(150, linePart(4),
  linkPart(
    T("span", { style: { fontSize: 12, display: "flex", gap: 6, alignItems: "center", marginBottom: 10 } }, mark(), "La lecture hésite. Choisis ce que dit la ligne."),
    T("div", { style: { display: "grid", gridRowGap: 8 } },
      option(false, { icon: ["nut", "copper"], text: "Noix de pécan exemple" },
        T("span", { className: "pa-muted", style: { display: "block" } }, "Dans tes articles, sans variante. Le même produit : une offre de plus, sac de 1 kg, 21,00 € / kg.")),
      option(false, { icon: ["nut", "copper"], text: "Un nouvel article" },
        T("span", { className: "pa-muted", style: { display: "block" } }, "Cerneaux de pécan, prérempli ci-dessous depuis la ligne, gamme « extra » dans les détails."))),
    X("Actions", {}, B("Relier", { variant: "primary", disabled: true })),
    hint("Relier attend ton choix."), search()),
  createForm({ ...PECAN, variantHint: null })) });

// ---------- 7. the form itself, on the line that creates the boxes ----------
const scr7 = () => invPage({ sel: 5, by: 240, states: { 0: "offer", 1: "variant", 2: "variants", 3: "created" }, inspector: scrolled(196, linePart(5),
  linkPart(hint("Aucun de tes articles ne ressemble à cette ligne."), search()),
  createForm({ l: L[5], type: 1, dose: 1, size: "50", sizeUnit: "pièces", container: "paquet", variant: "18 x 8 cm",
    variantHint: "Ce qui change l'usage : une taille, un pourcentage, un type. Les lignes 7 à 10 ajoutent les autres tailles.",
    details: { summary: "Note : blanche, réf. BX-1808" } })) });

// ---------- 8. the list once read: what each line became; a bag stays without variant ----------
const scr8 = () => invPage({ sel: 10, by: 160, states: { 0: "offer", 1: "variant", 2: "variants", 3: "created", 5: "created", 6: "variant", 7: "variant", 8: "variant", 9: "variant" }, inspector: scrolled(196, linePart(10),
  linkPart(hint("Aucun de tes articles ne ressemble à cette ligne."), search()),
  createForm({ l: L[10], type: 1, dose: 1, size: "1000", sizeUnit: "pièces", container: "carton", variant: "",
    variantHint: "Aucune : la taille d'un sac ne change pas son usage, elle va dans la note.",
    details: { summary: "Gamme : kraft ; note : 12 x 25 cm, réf. SC-1225" } })) });

// rows as PROPOSALS: [file, title, build, note, width, height]
export const CPT20_PROPOSALS = [
  ["Lecture-offre-en-plus", "CPT-20. L'article et sa variante existent : une offre de plus", scr1, "La ligne « FARINE T55 MARQUE EXEMPLE » est lue comme Farine exemple, variante T55, deux choses de tes articles, et une offre nouvelle de Grossiste exemple, sa marque dans ses détails. Relier n'ajoute que l'offre ; la retenue de T55 ne change pas. La variante est un menu : tu peux en choisir une autre. Dans la liste, la ligne dit ce que la lecture propose avant d'être reliée. « Ou le créer » reste fermé : il s'ouvre prérempli.", 1280, 800],
  ["Lecture-nouvelle-variante", "CPT-20. L'article existe, la variante est nouvelle", scr2, "Farine exemple a T45, T55 et T80 ; la ligne dit T65. La lecture propose l'article et « Nouvelle variante : T65 » ; Relier crée la variante avec l'offre, qui en est la retenue. Les recettes qui demandent de la farine, toute variante, gardent leur prix. La ligne 1, reliée, dit « offre ajoutée » ; celle-ci dit ce qu'elle va créer.", 1280, 800],
  ["Lecture-premieres-variantes", "CPT-20. L'article n'a pas de variante, la ligne en suppose une", scr3, "Chocolat noir exemple n'a pas de variante et 2 offres ; la ligne dit 70 %. Une fois des variantes, chaque offre doit en nommer une : la lecture propose de créer 70 % pour cette offre et de mettre les 2 offres existantes ensemble dans une première variante, nommée d'après leurs détails (64 %), comme « Des variantes pour la farine » le fait déjà. Les recettes demandent toute variante et gardent leur prix. L'autre choix garde l'article sans variante, 70 % dans la gamme de l'offre.", 1280, 800],
  ["Lecture-nouvel-article", "CPT-20. Un nouvel article, ses détails lus", scr4, "Rien ne ressemble à la ligne : la lecture propose Mascarpone, le produit seul. La marque, la gamme et le label vont dans les détails de l'offre, la référence du fournisseur dans sa note ; aucune variante. Les détails sont ici ouverts ; chaque champ lu porte les étincelles jusqu'à ce que tu le modifies.", 1280, 800],
  ["Lecture-variantes-d-une-facture", "CPT-20. Cinq lignes, un article, cinq variantes", scr5, "Cinq tailles de boîte : la ligne 6 crée Boîte gâteau carrée et sa variante 18 x 8 cm. Les lignes 7 à 10 proposent cet article, « créé par la ligne 6 », chacune avec sa nouvelle variante et son offre. Dans la liste, chaque ligne dit sa variante à créer. La couleur, blanche, n'est pas une variante : elle va dans la note avec la référence.", 1280, 800],
  ["Lecture-hesite", "CPT-20. La lecture hésite entre un de tes articles et un nouveau", scr6, "Les cerneaux ressemblent à Noix de pécan exemple sans certitude : la ligne le dit en orange dans la liste et en tête de l'inspecteur. Aucun bouton n'est principal : « C'est le même, relier » ajoute une offre à Noix de pécan exemple, « Créer et relier » crée Cerneaux de pécan, prérempli. Tu choisis.", 1280, 800],
  ["Lecture-formulaire", "CPT-20. Le formulaire « Ou le créer »", scr7, "L'article d'abord (nom, type, dosage), puis sa variante, puis la première offre : format, contenant et ses détails. Les détails sont repliés sous « Détails de l'offre », avec ce que la lecture a lu en une ligne et les étincelles ; ouverts, ils montrent Marque, Gamme, Label et Note. Le nom dit le produit sans marque ni taille ; la variante dit ce qui change l'usage.", 1280, 800],
  ["Lecture-liste", "CPT-20. La liste une fois lue, et un sac sans variante", scr8, "Chaque ligne reliée dit son article et sa variante, puis ce que Relier a fait : « offre ajoutée », « variante créée », « variantes créées », « créé ». La ligne des pécans attend ton choix. Le sac à croissants est un nouvel article sans variante : sa taille ne change pas son usage, elle va dans la note avec la référence ; le kraft va dans la gamme.", 1280, 800],
];
