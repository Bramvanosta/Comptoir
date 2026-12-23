// The logo and the colour of the venue (CPT-27.25), validated by Bram on 2026-12-23 with the eight colours as
// they are (decisions.md, "The choices of the tickets of M4", choice 20, and "The logo and the colour of the venue"): the row "Logo et couleur" of Réglages, tab
// Établissement, under the name, as the export sheet (`Previsionnel-export-pdf`) calls it "ta fiche
// Établissement"; its "Changer…" opens a popover with the grid of the catalogue, searched, as a recipe's
// icon is chosen (CPT-25.24, the grid by the groups of the catalogue of 0.1.0-rc.6), and the eight colours
// of the set. The logo is an icon of the catalogue in white on the venue's colour; a venue with neither
// shows the first letter of its name on the plum. Example data only: Pâtisserie exemple and its cupcake.
import { X, T, B, srow } from "./screens.mjs";
import { CATALOGUE } from "./pastry.mjs";
import { venueSettingsWith } from "./proposals-cpt35.mjs";

// The colours of a venue, as the tokens `venue-<key>` hold them, in the order the popover offers them: each
// with its name, said under the pointer and to assistive technology.
export const VENUE_COLOURS = [["plum", "Prune"], ["raspberry", "Framboise"], ["brick", "Brique"], ["caramel", "Caramel"], ["olive", "Olive"], ["forest", "Sapin"], ["teal", "Canard"], ["navy", "Marine"]];
const colourOf = (key) => `var(--venue-${key})`;

// The logo: the icon in white on the colour, or the first letter of the name when the venue has no icon,
// in Bricolage Grotesque, as the head of the dossier draws it (`Previsionnel-pdf-couverture`).
const logo = (size, { icon, letter, colour }) => T("span", { role: "img", "aria-label": icon ? "Logo : cupcake, prune" : `Logo : ${letter}, prune`, style: { width: size, height: size, flex: "none", borderRadius: size / 2, display: "inline-flex", alignItems: "center", justifyContent: "center", background: colourOf(colour), color: "#fff", fontFamily: "var(--font-display)", fontWeight: 800, fontSize: size * 0.5, lineHeight: 1, letterSpacing: "-0.02em" } },
  icon ? X("Icon", { name: icon, size: Math.round(size * 0.55) }) : letter);
// The colour on its own, as the export sheet draws it beside the logo.
const square = (colour) => T("span", { style: { width: 22, height: 22, flex: "none", borderRadius: 6, background: colourOf(colour) } });

// The row: what the logo is for, then the logo, its colour and "Changer…".
const logoRow = (mark, { said, pressed } = {}) => srow("Logo et couleur", said || "En tête du dossier PDF : sa couverture, un filet sur chaque page et ses graphiques",
  T("span", { style: { display: "inline-flex", alignItems: "center", gap: 8 } }, logo(28, mark), square(mark.colour)),
  T("span", pressed ? { style: { borderRadius: 6, boxShadow: "inset 0 0 0 100px rgba(44, 26, 46, 0.08)" } } : {}, B("Changer…", { size: "small" })));

// ---------- the popover: the grid of the catalogue, searched, then the colours ----------
// the material of the menu, as the popovers of an icon (proposals-rc5.mjs, `mpop`)
const MENU = { background: "rgba(247, 243, 246, 0.86)", backdropFilter: "blur(30px) saturate(1.8)", boxShadow: "0 0 0 0.5px rgba(0, 0, 0, 0.25), 0 12px 34px rgba(0, 0, 0, 0.24)", color: "#1d1d1f" };
const SYSTEM_BLUE = "#0a68d8";
const MENU_MUTED = "#6e6e73";
const search = () => T("div", { style: { display: "flex", alignItems: "center", gap: 6, height: 28, padding: "0 8px", boxSizing: "border-box", borderRadius: 6, background: "var(--surface)", border: `1px solid ${SYSTEM_BLUE}`, boxShadow: `0 0 0 3px rgba(10, 104, 216, 0.35)` } },
  T("span", { style: { display: "flex", color: MENU_MUTED } }, X("Icon", { name: "search", size: 14 })),
  T("span", { style: { fontSize: 13, color: MENU_MUTED } }, "Chercher une icône"));
const groupName = (name) => T("div", { style: { gridColumn: "1 / -1", padding: "6px 4px 4px", fontSize: 11, fontWeight: 600, lineHeight: "14px", color: MENU_MUTED } }, name);
// a cell of the grid: the icon in its badge of 28 in the hue of the catalogue; the venue's own ringed in
// the blue of the system, as the one Return chooses
const cell = ([key, , hue], current) => T("div", { style: { height: 34, display: "flex", alignItems: "center", justifyContent: "center", borderRadius: 8, ...(current ? { background: "rgba(10, 104, 216, 0.12)" } : {}) } },
  T("span", { style: { display: "inline-flex", borderRadius: 8, ...(current ? { boxShadow: `0 0 0 2px ${SYSTEM_BLUE}` } : {}) } }, X("Badge", { hue, icon: key, size: 28 })));
const grid = (current) => T("div", { style: { height: 296, overflow: "hidden", margin: "0 -6px", padding: "0 6px" } },
  CATALOGUE.slice(0, 3).map(([group, items]) => T("div", { style: { display: "grid", gridTemplateColumns: "repeat(9, minmax(0, 1fr))", rowGap: 2 } },
    groupName(group), items.map((item) => cell(item, item[0] === current)))));
// the bar of the groups under the grid: the first icon of each, the group in view pressed
const groupBar = () => T("div", { style: { display: "flex", justifyContent: "space-between", paddingTop: 6, borderTop: "1px solid rgba(0, 0, 0, 0.1)" } },
  CATALOGUE.map(([group, items], i) => T("span", { title: group, style: { width: 26, height: 24, display: "flex", alignItems: "center", justifyContent: "center", borderRadius: 5, ...(i === 0 ? { background: SYSTEM_BLUE, color: "#fff" } : { color: MENU_MUTED }) } }, X("Icon", { name: items[0][0], size: 14 }))));
// a colour of the set, round, the venue's own ringed and checked
const swatch = ([key, name], on) => T("span", { title: name, "aria-label": name, style: { width: 26, height: 26, flex: "none", borderRadius: 13, display: "inline-flex", alignItems: "center", justifyContent: "center", background: colourOf(key), color: "#fff", ...(on ? { boxShadow: `0 0 0 2px #fff, 0 0 0 4px ${colourOf(key)}` } : {}) } },
  on ? X("Icon", { name: "check", size: 14, strokeWidth: 2.5 }) : null);
const colours = (current) => T("div", { style: { display: "flex", flexDirection: "column", gap: 8, paddingTop: 10, borderTop: "1px solid rgba(0, 0, 0, 0.1)" } },
  T("div", { style: { display: "flex", alignItems: "baseline", justifyContent: "space-between" } },
    T("span", { style: { fontSize: 11, fontWeight: 600, color: MENU_MUTED } }, "Couleur"),
    T("span", { style: { fontSize: 11, color: MENU_MUTED } }, VENUE_COLOURS.find(([key]) => key === current)[1])),
  T("div", { style: { display: "flex", justifyContent: "space-between", padding: "0 4px" } }, VENUE_COLOURS.map((c) => swatch(c, c[0] === current))),
  T("span", { style: { fontSize: 11, lineHeight: "14px", color: MENU_MUTED } }, "Foncée, pour le blanc du logo ; imprimée en noir et blanc, elle reste un gris foncé."));
const popover = (x, y, mark) => T("div", { style: { position: "absolute", zIndex: 45, left: x, top: y, width: 348, padding: 14, boxSizing: "border-box", borderRadius: 10, ...MENU, display: "flex", flexDirection: "column", gap: 8 } },
  search(), grid(mark.icon), groupBar(), colours(mark.colour));

// ---------- the three states ----------
const CUPCAKE = { icon: "cupcake", colour: "plum" };
const scrRow = () => venueSettingsWith(logoRow(CUPCAKE));
const scrOpen = () => venueSettingsWith(logoRow(CUPCAKE, { pressed: true }), { over: popover(564, 240, CUPCAKE) });
const scrNeither = () => venueSettingsWith(logoRow({ letter: "P", colour: "plum" }, { said: "Sans logo, la première lettre du nom, sur la prune." }));

// a block of the canvas page "En cours" (in-progress.mjs): rows [file, title, build, note]
export const VENUE_LOGO = {
  id: "logo-etablissement",
  title: "CPT-27.25. Le logo et la couleur de l'établissement",
  intro: "À valider avant de construire la ligne (décision 20 des choix des tickets de M4). La ligne « Logo et couleur » se place dans Réglages, onglet Établissement, sous le nom : c'est la fiche Établissement que nomme la feuille d'export. Le logo est une icône du catalogue en blanc sur la couleur de l'établissement ; « Changer… » ouvre la grille du catalogue, cherchée comme l'icône d'une recette, et les huit couleurs. Chacune est assez foncée pour le blanc à 4,5:1 au moins, et son gris imprimé en noir et blanc l'est aussi contre le blanc du papier.",
  rows: [
    ["Reglages-etablissement-logo", "La ligne « Logo et couleur »", scrRow, "Sous le nom, enregistrée comme lui. À droite, le logo tel que le dossier l'imprime (le cupcake en blanc sur la prune), sa couleur, et « Changer… ». Les données d'exemple prennent le cupcake sur la prune."],
    ["Reglages-etablissement-logo-choix", "Changer le logo et la couleur", scrOpen, "Un popover sous « Changer… », sur la matière des menus comme celui de l'icône d'une recette : le champ « Chercher une icône », la grille du catalogue par ses groupes avec leur barre, le cupcake de l'établissement cerclé. Puis les huit couleurs : Prune, Framboise, Brique, Caramel, Olive, Sapin, Canard, Marine, chacune nommée sous le pointeur. Un choix, d'icône ou de couleur, se voit aussitôt sur la ligne et le popover reste ouvert ; Échap ou un clic dehors le ferme. Chaque choix est un changement de l'établissement, dans Activité et défait par ⌘Z."],
    ["Reglages-etablissement-sans-logo", "Un établissement sans logo ni couleur", scrNeither, "Un établissement gardé avant ce ticket, ou nouveau : la première lettre de son nom, sur la prune, ici « P ». Sans nom non plus, l'icône de la boutique. Le dossier l'imprime ainsi."],
  ],
};
