// Writes the Design canvas of Prune A: its screens in light and dark, the comparison with today's web
// version and the variants B and C, the icon catalogue and the printed sheet; then project/canvas.json.
// Usage: node canvas.mjs <out-root> <design-system-url> <design-system-version> <assets.json>
// assets.json maps each screenshot's name (b-rec, c-page, recipes-list…) to its asset id on the canvas.
import { mkdirSync, writeFileSync, readFileSync, rmSync } from "node:fs";
import { SCREENS, COMPARED_SCREENS, AI_SCREENS, X, T } from "./screens.mjs";
import { REFERENCE } from "./reference.mjs";
import { IDEAS, FAMILIES } from "./ideas.mjs";
import { PROPOSALS } from "./proposals.mjs";
import { IN_PROGRESS } from "./in-progress.mjs";
import { SCREENS_IA_MORE } from "./screens-ia-missing.mjs";
import { CATALOGUE } from "./pastry.mjs";
import { PRINT_CSS, FILES as PRINT_FILES, paginated } from "./print.mjs";

const [root, dsUrl, dsVersion, assetsFile] = process.argv.slice(2);
if (!root || !dsUrl || !assetsFile) { console.error("usage: node canvas.mjs <out-root> <design-system-url> <version> <assets.json>"); process.exit(1); }
const ASSET = JSON.parse(readFileSync(assetsFile, "utf8"));
const blob = (name) => { if (!ASSET[name]) throw new Error("no asset " + name); return "/_blob/" + ASSET[name]; };
const FONT = "https://fonts.googleapis.com/css2?family=Bricolage+Grotesque:opsz,wght@12..96,600..800&display=swap";
const W = 1280, H = 800, GAP = 80, ROW = 120, TITLE = 240, PER_ROW = 4;

// the comparison's notes and decision table, as written for prune.html on 2026-12-02
const prune = readFileSync(new URL("../../mac-proposals/prune.html", import.meta.url), "utf8");
const QN = JSON.parse(/const QN=(\{.*?\});\n/s.exec(prune)[1]);
const DT = JSON.parse(/const DT=(\[.*?\]);\n/s.exec(prune)[1]);
const plain = (s) => s.replace(/<b>(.*?)<\/b>/g, "$1").replace(/<[^>]+>/g, "");

const esc = (s) => String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
const kebab = (k) => k.replace(/[A-Z]/g, (c) => "-" + c.toLowerCase());
const unitless = new Set(["flex", "fontWeight", "lineHeight", "opacity", "zIndex"]);
const css = (o) => Object.entries(o).map(([k, v]) => `${kebab(k)}: ${typeof v === "number" && !unitless.has(k) ? v + "px" : v}`).join("; ");

function serialise(tree, theme) {
  const vals = { yes: true };
  let n = 0;
  const hole = (v) => { if (v === true) return "{{yes}}"; const key = "p" + n++; vals[key] = v; return `{{${key}}}`; };
  const out = (node, depth) => {
    const pad = "  ".repeat(depth);
    if (typeof node === "string" || typeof node === "number") return pad + esc(node);
    if (node.k === "x") {
      const props = node.name === "Window" ? { theme, ...node.props } : node.props;
      const attrs = Object.entries(props).map(([k, v]) => ` ${kebab(k)}="${typeof v === "string" ? esc(v) : hole(v)}"`).join("");
      const open = `${pad}<x-import component-from-global-scope="Prune.${node.name}"${attrs}>`;
      if (!node.children.length) return open + "</x-import>";
      if (node.children.length === 1 && typeof node.children[0] === "string") return open + esc(node.children[0]) + "</x-import>";
      return open + "\n" + node.children.map((c) => out(c, depth + 1)).join("\n") + `\n${pad}</x-import>`;
    }
    // an attribute set to nothing is left out, as React leaves it out
    const attrs = Object.entries(node.props).filter(([, v]) => v !== undefined && v !== null && v !== false).map(([k, v]) => k === "style" ? ` style="${esc(css(v))}"` : ` ${k === "className" ? "class" : kebab(k)}="${esc(v)}"`).join("");
    const open = `${pad}<${node.tag}${attrs}>`;
    if (["img", "br"].includes(node.tag)) return open;
    if (!node.children.length) return open + `</${node.tag}>`;
    if (node.children.every((c) => typeof c === "string")) return open + node.children.map(esc).join("") + `</${node.tag}>`;
    return open + "\n" + node.children.map((c) => out(c, depth + 1)).join("\n") + `\n${pad}</${node.tag}>`;
  };
  return { markup: out(tree, 0), vals };
}

function page(title, tree, theme, w = W, h = H) {
  const { markup, vals } = serialise(tree, theme);
  const json = JSON.stringify(vals, null, 2).replace(/<\//g, "<\\/").split("\n").join("\n    ");
  return `<!doctype html>
<html lang="fr">
<head>
  <meta charset="utf-8">
  <title>${esc(title)}</title>
  <script src="./support.js"></script>
  <link rel="stylesheet" href="ds/prune/tokens.css">
  <link rel="stylesheet" href="ds/prune/components/bundle.css">
  <script src="ds/prune/components/bundle.js"></script>
</head>
<body>
<x-dc>
<helmet>
  <style> body { margin: 0; } </style>
  <link rel="stylesheet" href="${FONT}">
</helmet>
${markup}
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"$preview":{"width":${w},"height":${h}}}'>
class Component extends DCLogic {
  renderVals() {
    return ${json};
  }
}
</script>
</body>
</html>
`;
}

// an artboard of plain markup, for the printed sheets: an A4 page at 96 dpi
const A4W = 794, A4H = 1123;
const raw = (title, markup, style = PRINT_CSS, w = A4W, h = A4H, font = FONT) => `<!doctype html>
<html lang="fr">
<head>
  <meta charset="utf-8">
  <title>${esc(title)}</title>
  <script src="./support.js"></script>
  <link rel="stylesheet" href="ds/prune/tokens.css">
</head>
<body>
<x-dc>
<helmet>
  <style> body { margin: 0; } ${style} </style>
  <link rel="stylesheet" href="${esc(font)}">
</helmet>
${markup}
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"$preview":{"width":${w},"height":${h}}}'>
class Component extends DCLogic {}
</script>
</body>
</html>
`;

// a screenshot of B or C, or a crop of today's web version under a plain title bar
const shot = (name, alt) => T("div", { style: { width: W, height: H, overflow: "hidden", background: "#fff" } }, T("img", { src: blob(name), alt, width: W, height: H, style: { display: "block" } }));
const TODAY = { rec: ["recipes-list", 772], page: ["recipe-editing", 772], inc: ["recipe-incomplete", 772], art: ["article-offers", 636], sup: ["suppliers-list", 590], chan: ["profitability-channels", 772], venue: ["profitability-venue", 772], app: ["profitability-appliances", 736], act: ["activity-list", 679] };
const todayH = (k) => 28 + Math.round(TODAY[k][1] * W / 1178);
const today = (k, alt) => T("div", { style: { width: W, height: todayH(k), overflow: "hidden", background: "#fff", borderRadius: 12 } },
  T("div", { style: { height: 28, display: "flex", alignItems: "center", gap: 8, padding: "0 12px", background: "#ececec", borderBottom: "1px solid #d6d6d6", boxSizing: "border-box" } },
    ...["var(--traffic-close)", "var(--traffic-minimise)", "var(--traffic-zoom)"].map((c) => T("span", { style: { width: 12, height: 12, borderRadius: 6, background: c } }))),
  T("img", { src: blob(TODAY[k][0]), alt, width: W, height: todayH(k) - 28, style: { display: "block" } }));

// the screens, by the key prune.html gives them
const KEYS = ["rec", "page", "sheet", "inc", "empty", "art", "sup", "chan", "venue", "app", "act", "pal", "ctx", "undo", "del", "new"];
const COMPARED = [["rec", "Recettes"], ["page", "Recette en édition"], ["inc", "Coût incomplet"], ["art", "Articles"], ["sup", "Fournisseurs"], ["chan", "Canaux"], ["venue", "Établissement"], ["app", "Appareils"], ["act", "Activité"]];
const VNAME = { T: "Aujourd'hui", B: "B. Prune Carte", C: "C. Prune Mi-chemin", A: "A. Prune" };

const project = root + "/project";
rmSync(root, { recursive: true, force: true });
mkdirSync(project, { recursive: true });
const boards = {}, order = [], notes = {};
const add = (path, html, board) => { writeFileSync(`${project}/${path}`, html); boards[path] = board; order.push(path); };
const now = new Date().toISOString().replace(/\.\d+Z$/, "Z");

// ---------- page Historique: the name and the logo, then how A was chosen over today's web version, B and C ----------
const BRAND_W = 1240, BRAND_H = 8240;
const brand = readFileSync(new URL("../../../../mockups/brand.html", import.meta.url), "utf8");
const brandStyle = /<style>([\s\S]*?)<\/style>/.exec(brand)[1];
const brandBody = brand.slice(brand.indexOf("<body>") + 6, brand.indexOf('<h2 id="reponse">'));
let HY = 0;
{
  const pg = "historique";
  notes["historique-title"] = { x: 0, y: 0, text: "Le nom et le logo", kind: "title1", page: pg, maxW: BRAND_W };
  add("Historique-nom-logo.dc.html", raw("Le nom et le logo", brandBody, brandStyle, BRAND_W, BRAND_H, /<link rel="stylesheet" href="([^"]+)">/.exec(brand)[1]), { x: 0, y: TITLE, w: BRAND_W, h: BRAND_H, title: "La séance du nom et du logo", page: pg, radius: 12 });
  notes["historique-nom-decide"] = { x: BRAND_W + GAP, y: TITLE, w: 620, page: pg, fill: "green", size: "m", text: "Décidé le 2 déc. 2026 : le nom reste Comptoir, et le logo est le concept 4, « Le ticket », un ticket de comptoir aux lignes de coûts et au total framboise, sur la tuile prune." };
  HY = TITLE + BRAND_H + ROW;
}
{
  const pg = "historique", Y0 = HY;
  const span = PER_ROW * W + (PER_ROW - 1) * GAP;
  notes["comparer-title"] = { x: 0, y: Y0, text: "Aujourd'hui, B, C et A, écran par écran", kind: "title1", page: pg, maxW: span };
  const tableH = 940;
  const cell = { padding: "14px 16px", borderBottom: "1px solid var(--line)", verticalAlign: "top", textAlign: "left" };
  const table = T("div", { className: "pa", style: { width: 2640, height: tableH, boxSizing: "border-box", padding: 40, background: "var(--bg)", display: "flex", flexDirection: "column", gap: 24 } },
    T("div", { style: { display: "flex", flexDirection: "column", gap: 6 } },
      T("span", { className: "pa-display", style: { fontSize: 26, lineHeight: "32px" } }, "Les quatre versions en un tableau"),
      T("span", { className: "pa-muted", style: { fontSize: 14 } }, "Ce que chaque version change, de la fenêtre au travail qu'elle demande. Les écrans suivent, une rangée par écran.")),
    T("table", { style: { width: "100%", borderCollapse: "collapse", background: "var(--surface)", border: "1px solid var(--line)", borderRadius: 10, fontSize: 14, lineHeight: "20px" } },
      T("thead", {}, T("tr", {}, T("th", { style: { ...cell, width: 260, background: "var(--surface-sunken)" } }, ""), ...["T", "B", "C", "A"].map((v) => T("th", { style: { ...cell, background: "var(--surface-sunken)", fontWeight: 700 } }, VNAME[v])))),
      T("tbody", {}, ...DT.map((r) => T("tr", {}, T("th", { style: { ...cell, fontWeight: 600, color: "var(--muted)" } }, r[0]), ...r.slice(1).map((c) => T("td", { style: cell }, c)))))));
  add("Comparer-tableau.dc.html", page("Les quatre versions en un tableau", table, "light", 2640, tableH), { x: 0, y: Y0 + TITLE, w: 2640, h: tableH, title: "Les quatre versions en un tableau", page: pg, radius: 12 });
  notes["comparer-avis"] = { x: 2640 + GAP, y: Y0 + TITLE, w: 640, page: pg, fill: "orange", size: "m", text: "Pour donner ton avis : un commentaire sur un écran, ou sur ce tableau. Dis ce que tu gardes de chaque version (le cadre de A, les cartes de B, la police de C…). On en tire la version définitive, qui remplacera A sur les pages Clair et Sombre." };
  notes["comparer-colonnes"] = { x: 2640 + GAP + 640 + GAP, y: Y0 + TITLE, w: 640, page: pg, fill: "gray", size: "m", text: "Dans chaque rangée, de gauche à droite : aujourd'hui (la version web, capture des maquettes validées), B. Prune Carte, C. Prune Mi-chemin et A. Prune. B et C sont des captures de prune.html ; A est construit avec le design system, ses commandes sont de vrais composants." };
  notes["historique-choix"] = { x: 2640 + GAP, y: Y0 + TITLE + 520, w: 1360, page: pg, fill: "green", size: "m", text: "Décidé le 2 déc. 2026 : on reste sur A, Prune. Ce qui suit garde la trace de la comparaison : la version web d'aujourd'hui, B et C ne sont plus des pistes." };
  let y = Y0 + TITLE + tableH + ROW + TITLE;
  const scr = Object.fromEntries(COMPARED_SCREENS.map((s, i) => [KEYS[i], s]));
  for (const [k, label] of COMPARED) {
    const rowH = Math.max(H, todayH(k));
    notes[`comparer-${k}`] = { x: 0, y: y - TITLE, text: label, kind: "title1", page: pg, maxW: span };
    const cols = [
      [`Comparer-${k}-aujourdhui.dc.html`, `${VNAME.T}, ${label}`, page(`${VNAME.T}, ${label}`, today(k, `${label}, la version web d'aujourd'hui`), "light", W, todayH(k)), todayH(k)],
      [`Comparer-${k}-b.dc.html`, `${VNAME.B}, ${label}`, page(`${VNAME.B}, ${label}`, shot("b-" + k, `${label}, variante B`), "light"), H],
      [`Comparer-${k}-c.dc.html`, `${VNAME.C}, ${label}`, page(`${VNAME.C}, ${label}`, shot("c-" + k, `${label}, variante C`), "light"), H],
      [`Comparer-${k}-a.dc.html`, `${VNAME.A}, ${label}`, page(`${VNAME.A}, ${label}`, scr[k][3](), "light"), H],
    ];
    cols.forEach(([path, title, html, h], i) => add(path, html, { x: i * (W + GAP), y, w: W, h, title, page: pg, radius: 12 }));
    notes[`comparer-${k}-notes`] = { x: span + GAP, y, w: 560, page: pg, fill: "gray", size: "s", text: QN[k].map(plain).join("\n\n") };
    y += rowH + ROW + TITLE;
  }
  HY = y;
}

// ---------- pages of whole sets: A in light and dark, then B and C ----------
function grid(pg, suffix, fileOf, build, y0 = 0, list = SCREENS, label = "") {
  let lastArea = null, row = -1, col = 0, y = 0;
  if (label) { notes[`${pg}-${suffix}-label`] = { x: 0, y: y0, text: label, kind: "title1", page: pg, maxW: PER_ROW * W + (PER_ROW - 1) * GAP }; y0 += TITLE; }
  list.forEach(([file, area, name], i) => {
    if ((area !== lastArea && area !== "Rentabilité" && area !== "Activité") || col === PER_ROW) {
      row++; col = 0; lastArea = area;
      y = y0 + row * (H + ROW + TITLE) + TITLE;
      notes[`${pg}-${suffix}-${row}`] = { x: 0, y: y - TITLE, text: area === "Rentabilité" ? "Rentabilité et activité" : area, kind: "title1", page: pg, maxW: PER_ROW * W + (PER_ROW - 1) * GAP };
    }
    add(fileOf(file, i), build(i, name + suffix), { x: col * (W + GAP), y, w: W, h: H, title: name + suffix, page: pg, radius: 12 });
    col++;
  });
  return y0 + (row + 1) * (H + ROW + TITLE);
}
grid("clair", "", (f, i) => (i === 0 ? "Main.dc.html" : `${f}.dc.html`), (i, t) => page(t, SCREENS[i][3](), "light"));
grid("sombre", " (sombre)", (f) => `${f}-sombre.dc.html`, (i, t) => page(t, SCREENS[i][3](), "dark"));
// the later milestones, drawn ahead of their tickets: one block per milestone, in light
{
  const later = REFERENCE.filter((r) => !SCREENS.includes(SCREENS.find((s) => s[0] === r[0])));
  const NAMES = { M2: "M2, coût complet et marges", M3: "M3, fournisseurs et contrôle de l'assistant", M4: "M4, prévisionnel", AL: "AL, allergènes et dossier imprimé", M5: "M5, lecture des factures", S: "S, synchronisation", Mobile: "Mobile" };
  let y = 0;
  for (const m of Object.keys(NAMES)) {
    const list = later.filter((r) => r[4] === m);
    if (list.length) y = grid("jalons", ` (${m})`, (f) => `${f}.dc.html`, (i, t) => page(t, list[i][3](), "light"), y, list, NAMES[m]) + TITLE;
  }
}
// the ideas no milestone carries yet, apart from the reference: one block per family, in light
{
  let y = 0;
  notes["idees-avertissement"] = { x: 0, y: 0, w: 1280, page: "idees", fill: "orange", size: "m", text: "Des idées du catalogue qu'aucun jalon ne porte encore, dessinées pour en juger. Rien n'est décidé : commente un écran pour dire ce que tu gardes, ce qui irait dans un jalon, ce qui part." };
  y = 260;
  for (const f of FAMILIES) {
    const list = IDEAS.filter((r) => r[4] === f);
    if (list.length) y = grid("idees", ` (${f})`, (x) => `Idee-${x}.dc.html`, (i, t) => page(t, list[i][3](), "light"), y, list, f) + TITLE;
  }
}
// B and C were drawn for the first sixteen screens only, in the order of KEYS
const FIRST = COMPARED_SCREENS;
HY = grid("historique", ", B", (f) => `B-${f}.dc.html`, (i, t) => page(t, shot("b-" + KEYS[i], t), "light"), HY, FIRST, "B. Prune Carte, tous les écrans");
grid("historique", ", C", (f) => `C-${f}.dc.html`, (i, t) => page(t, shot("c-" + KEYS[i], t), "light"), HY, FIRST, "C. Prune Mi-chemin, tous les écrans");

// ---------- page Icônes ----------
{
  const pg = "icones";
  const cols = 8, tileH = 122, gap = 8, head = 40, secGap = 32, pad = 40;
  const height = pad * 2 + 72 + CATALOGUE.reduce((a, [, it]) => a + head + Math.ceil(it.length / cols) * (tileH + gap) - gap, 0) + secGap * CATALOGUE.length;
  const sheet = (theme) => T("div", { className: "pa", "data-theme": theme, style: { width: W, height, boxSizing: "border-box", padding: pad, background: "var(--bg)", color: "var(--fg)", display: "flex", flexDirection: "column", gap: secGap } },
    T("div", { style: { display: "flex", flexDirection: "column", gap: 6, height: 40 } },
      T("span", { className: "pa-display", style: { fontSize: 26, lineHeight: "32px" } }, "Les icônes de Comptoir"),
      T("span", { className: "pa-muted", style: { fontSize: 14 } }, "Survole une icône pour la voir bouger. Les noms en gris sont ceux à donner au composant.")),
    ...CATALOGUE.map(([group, items]) => X("Section", {}, X("SectionHeader", { title: group, meta: `${items.length} icônes` }),
      X("IconGrid", { columns: cols }, items.map(([icon, label, hue]) => X("IconTile", { icon, label, hue }))))));
  notes["icones-title"] = { x: 0, y: 0, text: "Les icônes : une par recette, par article, par outil", kind: "title1", page: pg, maxW: 2 * W + GAP };
  add("Icones.dc.html", page("Les icônes", sheet("light"), "light", W, height), { x: 0, y: TITLE, w: W, h: height, title: "Le catalogue", page: pg, radius: 12 });
  add("Icones-sombre.dc.html", page("Les icônes (sombre)", sheet("dark"), "dark", W, height), { x: W + GAP, y: TITLE, w: W, h: height, title: "Le catalogue (sombre)", page: pg, radius: 12 });
  notes["icones-mouvements"] = { x: 2 * (W + GAP), y: TITLE, w: 560, page: pg, fill: "gray", size: "m", text: "Les mouvements, au survol seulement et une seule fois :\n\nhop, ce qui cuit (les pâtisseries) : un petit saut.\nsway, ce qui pousse (les fruits) : un balancement.\ntilt, ce qui se pèse (l'épicerie) : il penche.\nshake, ce qui se manie (les ustensiles) : il s'agite.\npop, ce qui se sert ou s'emballe : il gonfle.\n\nCertaines ont un mouvement à elles : les fouets du batteur tournent, la vapeur de la tasse monte, le sablier se retourne, la balance s'enfonce, la flamme vacille, la crêpe saute, la couronne de la galette se soulève, le sel se renverse, le coeur bat. Chacune des 177 icônes a désormais le sien, les 14 allergènes compris. Le dessin peut sortir de son cadre de 24 points en bougeant : il n'est jamais coupé.\n\nRien ne bouge quand le Mac demande de réduire les animations." };
  notes["icones-ajouter"] = { x: 2 * (W + GAP), y: TITLE + 820, w: 560, page: pg, fill: "orange", size: "m", text: "Il en manque une ? Dis laquelle en commentaire : elle se dessine sur la même grille, en quelques traits qui se lisent à 16 points." };
}

// ---------- page Impression ----------
{
  const pg = "impression", G = 60, span = 10 * A4W + 9 * G;
  notes["impression-title"] = { x: 0, y: 0, text: "La fiche technique sur papier", kind: "title1", page: pg, maxW: span };
  const ROWS = [["fiche-tartelette", "La fiche, une recette courte"], ["fiche-entremets", "La fiche, une recette de 20 étapes"], ["dossier-tartelette", "Le dossier, une recette courte"],
    ["dossier-entremets", "Le dossier, une recette de 20 étapes"], ["allergenes-affiche", "Les allergènes, en affiche"], ["allergenes-etiquettes", "Les allergènes, en étiquettes"]];
  let y = TITLE, widest = 0;
  for (const [name, label] of ROWS) {
    const [title, build] = PRINT_FILES[name];
    notes[`impression-${name}`] = { x: 0, y: y - TITLE + 40, text: label, kind: "title1", page: pg, maxW: span };
    let x = 0;
    for (const bw of [false, true]) {
      paginated(title, build(bw)).forEach((html, n, all) => {
        const t = `${label}${all.length > 1 ? `, page ${n + 1}` : ""}${bw ? ", noir et blanc" : ""}`;
        add(`Print-${name}${bw ? "-nb" : ""}-${n + 1}.dc.html`, raw(t, html), { x, y, w: A4W, h: A4H, title: t, page: pg, radius: 4 });
        x += A4W + G;
      });
      x += 2 * G;
    }
    widest = Math.max(widest, x);
    y += A4H + ROW + TITLE;
  }
  notes["impression-regles"] = { x: widest + 2 * G, y: TITLE, w: 620, page: pg, fill: "gray", size: "m", text: "Deux mises en page, choisies au moment d'imprimer.\n\nLa fiche, pour un classeur : la mise en place dans la colonne étroite, le déroulé dans la large. Une recette longue continue sur une deuxième page, en pleine largeur.\n\nLe dossier : une page de garde, puis une page par groupe, la mise en place, le déroulé (sur autant de pages qu'il faut), les allergènes.\n\nLe texte ne rapetisse jamais. Une étape n'est jamais coupée entre deux pages. Les notes prennent la place qui reste, réglées tous les 7,4 mm.\n\nSur papier, jamais de coûts." };
  notes["impression-nb"] = { x: widest + 2 * G, y: TITLE + 760, w: 620, page: pg, fill: "gray", size: "m", text: "En noir et blanc, rien ne repose sur la couleur seule : chaque couleur a un mot ou une icône à côté, les fonds restent clairs, et sur la frise travail, four et repos se distinguent par plein, hachures et points. Un allergène présent est une case pleine marquée « Contient »." };
  notes["impression-allergenes"] = { x: widest + 2 * G, y: 4 * (A4H + ROW + TITLE) + TITLE, w: 620, page: pg, fill: "gray", size: "m", text: "Les allergènes viennent des ingrédients de la recette et de ses bases. L'affiche se met près du comptoir ; les étiquettes, huit par feuille A4 (99,1 sur 67,7 mm), se datent au stylo." };
}

// ---------- page IA: a proposal of AI inside the application, each screen with its note ----------
{
  const pg = "ia", NOTE = 520, PAIR = W + GAP + NOTE + 2 * GAP;
  notes["ia-title"] = { x: 0, y: 0, text: "L'IA dans Comptoir : une proposition, pas une décision", kind: "title1", page: pg, maxW: 2 * PAIR };
  notes["ia-principe"] = { x: 0, y: TITLE - 40, w: 2 * PAIR - 2 * GAP, page: pg, fill: "orange", size: "m", text: "Le principe : l'IA lit et propose, le cœur Rust rattache, calcule et n'écrit qu'après ta confirmation. Les appels partent du cœur, avec ta clé, et seulement après un geste. Commente un écran pour dire ce que tu gardes." };
  let y = TITLE + 200;
  [...AI_SCREENS, ...SCREENS_IA_MORE].forEach(([file, title, build, note, w, h], i) => {
    const x = (i % 2) * PAIR;
    add(`${file}.dc.html`, page(title, build(), "light", w, h), { x, y, w, h, title, page: pg, radius: 12 });
    notes[`ia-${file}`] = { x: x + W + GAP, y, w: NOTE, page: pg, fill: "gray", size: "s", text: note };
    if (i % 2 === 1) y += 800 + ROW + 80;
  });
}

// ---------- page "À discuter": proposals drawn apart, each with its note, before they go into the reference ----------
if (PROPOSALS.length) {
  const pg = "propositions", NOTE = 520, PAIR = W + GAP + NOTE + 2 * GAP;
  notes["prop-title"] = { x: 0, y: 0, text: "À discuter : des propositions à part, avant de les reporter dans les écrans", kind: "title1", page: pg, maxW: 2 * PAIR };
  let y = TITLE;
  PROPOSALS.forEach(([file, title, build, note, w, h], i) => {
    const x = (i % 2) * PAIR;
    add(`${file}.dc.html`, page(title, build(), "light", w, h), { x, y, w, h, title, page: pg, radius: 12 });
    notes[`prop-${file}`] = { x: x + W + GAP, y, w: NOTE, page: pg, fill: "gray", size: "s", text: note };
    if (i % 2 === 1 || i === PROPOSALS.length - 1) y += 800 + ROW + 80;
  });
}

// ---------- page "En cours": screens being redrawn with Bram, each block with its note, before they replace a milestone's ----------
if (IN_PROGRESS.length) {
  const pg = "en-cours", NOTE = 520, PAIR = W + GAP + NOTE + 2 * GAP;
  let y = 0;
  for (const block of IN_PROGRESS) {
    notes[`encours-${block.id}-title`] = { x: 0, y, text: block.title, kind: "title1", page: pg, maxW: 2 * PAIR };
    notes[`encours-${block.id}-intro`] = { x: 0, y: y + TITLE - 40, w: 2 * PAIR - 2 * GAP, page: pg, fill: "orange", size: "m", text: block.intro };
    y += TITLE + 200;
    block.rows.forEach(([file, title, build, note], i) => {
      const x = (i % 2) * PAIR;
      add(`${file}.dc.html`, page(title, build(), "light"), { x, y, w: W, h: H, title, page: pg, radius: 12 });
      notes[`encours-${file}`] = { x: x + W + GAP, y, w: NOTE, page: pg, fill: "gray", size: "s", text: note };
      if (i % 2 === 1 || i === block.rows.length - 1) y += H + ROW + 80;
    });
    y += TITLE;
  }
}

writeFileSync(`${project}/canvas.json`, JSON.stringify({
  v: 3, createdOnFiles: { v: 1, at: now }, title: "Comptoir, Prune A, les écrans",
  launch: { view: "canvas", page: IN_PROGRESS.length ? "en-cours" : PROPOSALS.length ? "propositions" : "jalons" },
  pages: [...(IN_PROGRESS.length ? [{ id: "en-cours", name: "En cours" }] : []), ...(PROPOSALS.length ? [{ id: "propositions", name: "À discuter" }] : []), { id: "ia", name: "IA" }, { id: "clair", name: "A, clair" }, { id: "sombre", name: "A, sombre" }, { id: "icones", name: "Icônes" }, { id: "jalons", name: "Jalons suivants" }, { id: "idees", name: "Idées futures" }, { id: "impression", name: "Impression" }, { id: "historique", name: "Historique" }],
  boards, order, notes,
  designSystems: [{ title: "Comptoir, Prune A", namespace: "prune", artifact: dsUrl, version: dsVersion || null, copiedAt: now }],
}, null, 2) + "\n");
console.log(`canvas: ${order.length} artboards in ${project}`);
