// Proposals of the acceptance of 0.3.0-rc.3. CPT-43: the "Par canal" section of a recipe. The sold
// channels sat on rows of two cards, which took the height of the page, and an unsold channel took a whole
// dashed card to say it was not sold. Approved direction: the sold channels in a carousel of two cards,
// moved by the arrows at the right end of the title line, "1 et 2 sur 3" beside them, the arrows disabled
// at the ends; the unsold channels in one discreet line under the carousel, "Pas vendue en ...", with
// "Lui donner un prix" for each. The carousel moves by one card, so its last page is always full.
// Example data only: the tart and its channels are those of the reference (screens.mjs).
import { X, T, B, sec, screen, tartToolbar, compList, COMP, costPanel, CHAN, pct, stepList, STEPS } from "./screens.mjs";

// a page scrolled down by `by` points, as in screens-m2.mjs: "Par canal" near the top
const scrolled = (by, ...kids) => T("div", { style: { flex: "none", marginTop: -by, display: "flex", flexDirection: "column", gap: 32 } }, ...kids);

const card = (c) => X("ChannelCard", { hue: c[0], icon: c[1], name: c[2], target: c[3], price: c[4],
  lines: [["TVA", c[5]], ["Prix hors taxes", c[6]], ["Coût de la recette", "3,74 €"], ["Emballage", c[7]], ["Forfait du canal", c[8]]],
  total: c[9], margin: c[10], rate: pct(c[11]), rateValue: c[11], targetValue: c[12], tone: c[11] >= c[12] ? "good" : "bad", note: c[13] });

// a French list of names: "A", "A et B", "A, B et C"
const frList = (names) => names.length < 2 ? names.join("") : names.slice(0, -1).join(", ") + " et " + names[names.length - 1];

// the arrows and where the carousel is: shown only when the sold channels do not fit in two cards
const pager = (first, count) => count <= 2 ? null : [
  X("Text", { tone: "muted", size: "small" }, `${first + 1} et ${first + 2} sur ${count}`),
  T("div", { style: { display: "flex", gap: 4 } },
    X("IconButton", { icon: "chevron-left", label: "Canaux précédents", size: "small", variant: "default", dim: first === 0 }),
    X("IconButton", { icon: "chevron-right", label: "Canaux suivants", size: "small", variant: "default", dim: first + 2 >= count })),
];

// the unsold channels: one line, the button for each
const unsold = (names) => names.length ? T("div", { style: { display: "flex", alignItems: "center", flexWrap: "wrap", gap: 8, marginTop: 12 } },
  T("div", { style: { marginRight: 4 } }, X("Text", { tone: "muted", size: "small" }, `Pas vendue en ${frList(names)}.`)),
  names.map((n) => B(names.length > 1 ? `Lui donner un prix en ${n}` : "Lui donner un prix", { size: "small", icon: "plus" }))) : null;

const channels = (sold, first, notSold) => X("Section", {},
  X("SectionHeader", { title: "Par canal", meta: "prix saisis TTC, marge et taux de marque hors taxes" }, pager(first, sold.length)),
  X("ChannelGrid", {}, sold.slice(first, first + 2).map(card)),
  unsold(notSold));

const page = (sold, first, notSold) => () => screen({ nav: "rec", item: "tar",
  toolbar: tartToolbar(1, `Tartes et flans, 12 pièces par fournée, vendue sur ${sold.length} canal${sold.length > 1 ? "aux" : ""}`),
  content: scrolled(362, sec("Composants", "5", compList(COMP)), channels(sold, first, notSold),
    sec("Étapes", "6, avec 40 min de travail, 25 min de four et 2 h de repos", stepList(STEPS, -1))),
  inspector: costPanel });

// rows as PROPOSALS: [file, title, build, note, width, height]
export const RC3_3_PROPOSALS = [
  ["Recette-canaux-carrousel", "CPT-43. Les canaux vendus en carrousel", page(CHAN, 0, ["Événement"]),
    "Les canaux où la recette est vendue tiennent sur une rangée de deux cartes de même hauteur. Les flèches au bout de la ligne du titre font défiler d'une carte, « 1 et 2 sur 3 » dit où on en est ; la flèche de gauche est grisée sur la première page. Le canal où elle n'est pas vendue n'a plus de carte : une ligne discrète sous le carrousel le nomme, avec « Lui donner un prix ».", 1280, 800],
  ["Recette-canaux-page-2", "CPT-43. La dernière page du carrousel", page(CHAN, 1, ["Événement"]),
    "Après un clic sur la flèche de droite, le carrousel montre Commande et Marché, « 2 et 3 sur 3 ». Il avance d'une carte, pour que la dernière page en ait toujours deux. La flèche de droite est grisée au bout, celle de gauche revient.", 1280, 800],
  ["Recette-canaux-un-seul", "CPT-43. Un seul canal vendu", page(CHAN.slice(0, 1), 0, ["Commande"]),
    "Vendue sur un seul canal, la recette n'a ni flèches ni compte : la carte garde sa largeur d'une demi-rangée, comme dans le carrousel. La ligne en dessous nomme le canal où elle n'est pas vendue. Avec plusieurs, elle les nomme ensemble, « Pas vendue en Commande et Événement », avec un bouton pour chacun.", 1280, 800],
];
