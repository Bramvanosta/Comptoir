// The technical sheet on paper. Two layouts: the "fiche", tight, for a binder, and the "dossier", a
// cover then one page per group. Plus the allergens alone, as a poster or as labels. No costs on
// paper (Q-409). Readability first: the type never shrinks, a long method continues on the next
// page. Every colour has a second sign beside it (a word, an icon, a pattern), so a black and white
// print reads the same. Pages are A4 boxes; PAGINATE moves what does not fit onto a page of its own.
// Run: node docs/design/prune-a/build/print.mjs <out dir>
import { readFileSync, writeFileSync, mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { tmpdir } from "node:os";
import { join } from "node:path";

const here = new URL(".", import.meta.url).pathname;
const ICONS = JSON.parse(readFileSync(here + "icons.json", "utf8"));
const esc = (s) => String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

export const icon = (name, size = 14) => `<svg class="pr-i" width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${(ICONS[name] || []).map(([t, a]) => `<${t} ${Object.entries(a).filter(([k]) => k !== "className").map(([k, v]) => `${k}="${esc(v)}"`).join(" ")}/>`).join("")}</svg>`;
const badge = (hue, name, size) => `<span class="pr-badge" style="--h-soft:var(--hue-${hue}-soft);--h-ink:var(--hue-${hue}-ink);width:${size}px;height:${size}px;border-radius:${Math.round(size * 0.28)}px">${icon(name, Math.round(size * 0.58))}</span>`;

// The fourteen allergens of the regulation, in its order.
export const ALLERGENS = [["gluten", "wheat", "Gluten"], ["crustaces", "shrimp", "Crustacés"], ["oeufs", "egg", "Œufs"], ["poissons", "fish", "Poissons"],
  ["arachides", "arachide", "Arachides"], ["soja", "bean", "Soja"], ["lait", "milk", "Lait"], ["fruits-a-coque", "nut", "Fruits à coque"],
  ["celeri", "celeri", "Céleri"], ["moutarde", "moutarde", "Moutarde"], ["sesame", "sesame", "Sésame"], ["sulfites", "sulfites", "Sulfites"],
  ["lupin", "lupin", "Lupin"], ["mollusques", "shell", "Mollusques"]];
const A = Object.fromEntries(ALLERGENS.map(([k, i, n]) => [k, { icon: i, name: n }]));

// Fictional recipes, as the screens of Prune A have them. A step: [text, [[icon, tag]], minutes, kind].
const W = "work", O = "oven", Z = "rest";
export const RECIPES = {
  tartelette: {
    name: "Tartelette citron meringuée", category: "Tartes et flans", hue: "gold", icon: "tartelette", batch: "12 pièces par fournée",
    times: [["hand", "Travail", "40 min"], ["four", "Four ventilé", "25 min", "à 160 °C"], ["snowflake", "Repos", "2 h", "à 4 °C"]], total: "3 h 05",
    bases: [["citron", "lavender", "Crème citron", "600 g"], ["rouleau", "lavender", "Pâte sucrée", "360 g"], ["meringue", "lavender", "Meringue italienne", "300 g"]],
    weigh: [["beurre", "gold", "Beurre doux", "20 g", "pour les moules"], ["citron", "green", "Citron vert", "1 pièce", "zestes"]],
    tools: [["cercle", "12 cercles de 8 cm"], ["plaque-four", "Plaque perforée"], ["poche", "Poche, douille Saint-Honoré"], ["spatule-coudee", "Spatule coudée"], ["chalumeau", "Chalumeau"], ["four", "Four ventilé"]],
    allergens: [["gluten", "pâte sucrée"], ["oeufs", "pâte sucrée, crème citron, meringue"], ["lait", "beurre, crème citron"], ["fruits-a-coque", "amande de la pâte sucrée"]],
    kinds: { gluten: ["blé"], "fruits-a-coque": ["amandes"] },
    steps: [
      ["Abaisser la pâte sucrée à 2,5 mm entre deux feuilles et la laisser reposer 10 minutes au froid. Détailler douze disques de 10 cm, foncer les cercles de 8 cm, araser et piquer le fond.", [["hand", "Travail 15 min"]], 15, W],
      ["Cuire à blanc à 160 °C, four ventilé, sur plaque perforée, jusqu'à une couleur blonde uniforme. Décercler et laisser refroidir sur grille.", [["four", "Four ventilé 25 min"]], 25, O],
      ["Détendre la crème citron au fouet. Garnir chaque fond à ras bord à la poche, puis lisser à la spatule coudée.", [["hand", "Travail 10 min"]], 10, W],
      ["Laisser prendre au froid, à 4 °C, sans couvrir, pour que la surface croûte légèrement.", [["snowflake", "Repos 2 h"]], 120, Z],
      ["Pocher la meringue italienne en flammes serrées à la douille Saint-Honoré, en partant du bord. Colorer au chalumeau.", [["hand", "Travail 15 min"]], 15, W],
      ["Au moment de servir, zester le citron vert à la râpe fine au-dessus de chaque tartelette.", [], 0, W],
    ],
  },
  entremets: {
    name: "Entremets framboise pistache", category: "Entremets", hue: "rose", icon: "entremets", batch: "2 entremets de 18 cm, 8 parts chacun",
    times: [["hand", "Travail", "1 h 50"], ["four", "Four ventilé", "22 min", "à 170 °C"], ["snowflake", "Repos", "19 h", "dont une nuit au grand froid"]], total: "21 h 12, sur deux jours",
    bases: [["rouleau", "lavender", "Sablé breton amande", "360 g"], ["pistache", "lavender", "Biscuit pistache", "480 g"], ["framboise", "lavender", "Crémeux framboise", "520 g"], ["pistache", "lavender", "Mousse pistache", "1 kg"], ["framboise", "lavender", "Glaçage miroir rouge", "400 g"]],
    weigh: [["framboise", "rose", "Framboises fraîches", "250 g", "décor"], ["pistache", "green", "Pistaches concassées", "30 g", "décor"]],
    tools: [["cercle", "2 cercles de 16 cm"], ["cercle", "2 cercles de 18 cm, rhodoïd"], ["plaque-four", "Plaque et tapis"], ["thermometer", "Thermomètre"], ["mixeur-plongeant", "Mixeur plongeant"], ["poche", "Poche"], ["spatule-coudee", "Spatule coudée"], ["thermometer-snowflake", "Surgélateur"], ["four", "Four ventilé"]],
    allergens: [["gluten", "sablé, biscuit"], ["oeufs", "sablé, biscuit, crémeux"], ["lait", "sablé, crémeux, mousse"], ["fruits-a-coque", "pistache, amande"]],
    kinds: { gluten: ["blé"], "fruits-a-coque": ["amandes", "pistaches"] },
    steps: [
      ["Abaisser le sablé breton à 4 mm entre deux feuilles. Détailler deux disques de 16 cm et les poser sur tapis.", [["hand", "Travail 10 min"]], 10, W],
      ["Cuire les disques à 170 °C, four ventilé, jusqu'à une couleur dorée. Laisser refroidir sur grille.", [["four", "Four ventilé 14 min"]], 14, O],
      ["Étaler le biscuit pistache sur plaque, à 1 cm d'épaisseur régulière.", [["hand", "Travail 10 min"]], 10, W],
      ["Cuire à 170 °C sans le dessécher : il doit rester souple au toucher.", [["four", "Four ventilé 8 min"]], 8, O],
      ["Détailler deux disques de biscuit de 16 cm. Garder les chutes pour le décor.", [["hand", "Travail 5 min"]], 5, W],
      ["Filmer le fond de deux cercles de 16 cm et poser un disque de biscuit au fond de chacun.", [["hand", "Travail 5 min"]], 5, W],
      ["Chauffer le crémeux framboise à 45 °C et en couler 260 g sur chaque biscuit.", [["hand", "Travail 10 min"]], 10, W],
      ["Bloquer au grand froid jusqu'à ce que le crémeux soit pris.", [["snowflake", "Repos 1 h à -30 °C"]], 60, Z],
      ["Chemiser deux cercles de 18 cm de rhodoïd et les poser sur une plaque filmée.", [["hand", "Travail 5 min"]], 5, W],
      ["Monter la mousse pistache au dernier moment, à 28 °C : souple et brillante.", [["hand", "Travail 15 min"]], 15, W],
      ["Couler 250 g de mousse dans chaque cercle et la monter sur les bords à la spatule.", [["hand", "Travail 5 min"]], 5, W],
      ["Démouler les inserts et les enfoncer dans la mousse, crémeux vers le bas.", [["hand", "Travail 5 min"]], 5, W],
      ["Compléter de mousse jusqu'à 3 mm du bord et lisser.", [["hand", "Travail 5 min"]], 5, W],
      ["Poser le disque de sablé et appuyer pour le mettre à niveau.", [["hand", "Travail 5 min"]], 5, W],
      ["Surgeler les entremets une nuit.", [["snowflake", "Repos 12 h"]], 720, Z],
      ["Chauffer le glaçage miroir à 35 °C et le lisser au mixeur plongeant, sans incorporer d'air.", [["hand", "Travail 10 min"]], 10, W],
      ["Démouler les entremets surgelés et les poser sur une grille au-dessus d'un bac.", [["hand", "Travail 5 min"]], 5, W],
      ["Glacer en une seule fois, du centre vers les bords, et lisser d'un passage de spatule.", [["hand", "Travail 5 min"]], 5, W],
      ["Poser sur carton. Décorer de framboises fraîches, de pistaches concassées et des chutes de biscuit émiettées.", [["hand", "Travail 10 min"]], 10, W],
      ["Laisser décongeler au froid avant de servir.", [["snowflake", "Repos 6 h à 4 °C"]], 360, Z],
    ],
  },
};
// More recipes for a sheet of labels: name, icon, hue, allergens, the kinds of their gluten and nuts.
const WHEAT = { gluten: ["blé"] }, HAZEL = { gluten: ["blé"], "fruits-a-coque": ["noisettes"] };
const LABELS = [["Flan vanille", "flan", "gold", ["gluten", "oeufs", "lait"], WHEAT], ["Cookie chocolat noisette", "cookie", "amber", ["gluten", "oeufs", "lait", "fruits-a-coque", "soja"], HAZEL],
  ["Financier noisette", "financier", "amber", ["gluten", "oeufs", "lait", "fruits-a-coque"], HAZEL], ["Sablé breton", "sable", "amber", ["gluten", "oeufs", "lait"], WHEAT],
  ["Madeleine au miel", "madeleine", "amber", ["gluten", "oeufs", "lait"], WHEAT], ["Éclair café", "eclair", "copper", ["gluten", "oeufs", "lait"], WHEAT]];
// An allergen as every paper prints it, the fiche, the dossier, the poster and the labels: gluten with its cereals, nuts with
// their kinds, as Annex II names them ("Gluten (blé)", "Fruits à coque (amandes)"; docs/decisions.md, "The reading of the
// Code de la consommation and of Annex V").
const named = (k, kinds = {}) => (kinds[k] ? `${A[k].name} (${kinds[k].join(", ")})` : A[k].name);
const VENUE = "Pâtisserie exemple", UPDATED = "2 déc. 2026", PRINTED = "3 déc. 2026";

export const PRINT_CSS = `
.pr-page { width: 210mm; height: 297mm; box-sizing: border-box; padding: 11mm 12mm 9mm; background: #fff; color: #231626; display: flex; flex-direction: column; overflow: hidden; position: relative;
  font: 10.5pt/1.42 -apple-system, BlinkMacSystemFont, "Helvetica Neue", Arial, sans-serif; -webkit-print-color-adjust: exact; print-color-adjust: exact; break-after: page; }
.pr-page.pr-bw { filter: grayscale(1); }
.pr-page * { box-sizing: border-box; }
.pr-i { flex: none; display: block; }
.pr-badge { display: inline-flex; align-items: center; justify-content: center; flex: none; background: var(--h-soft); color: var(--h-ink); box-shadow: inset 0 0 0 1px rgba(35, 22, 38, .14); }
.pr-display { font-family: "Bricolage Grotesque", -apple-system, sans-serif; font-weight: 800; letter-spacing: -0.01em; }
.pr-kicker { font-size: 8pt; font-weight: 700; letter-spacing: .08em; text-transform: uppercase; color: #6b5868; }
.pr-muted { color: #5e4c5b; }
.pr-pill { display: inline-flex; align-items: center; gap: 5px; height: 22px; padding: 0 9px 0 7px; border: 1px solid #b9a6b3; border-radius: 11px; font-size: .86em; font-weight: 600; white-space: nowrap; }
.pr-pill b { font-weight: 700; }
.pr-box { width: 11px; height: 11px; border: 1.2px solid #6b5868; border-radius: 2.5px; flex: none; }
.pr-h { display: flex; align-items: baseline; justify-content: space-between; gap: 8px; border-bottom: 1.5px solid #3a1f3d; padding-bottom: 3px; margin-bottom: 6px; }
.pr-h h2 { margin: 0; font-size: 12pt; }
.pr-h span { font-size: 8.5pt; color: #5e4c5b; }
.pr-row { display: flex; align-items: center; gap: 8px; padding: 5px 0; border-bottom: 1px solid #e6dbdf; }
.pr-row:last-child { border-bottom: 0; }
.pr-row .pr-name { flex: 1; min-width: 0; font-weight: 600; }
.pr-row .pr-name small { display: block; font-weight: 400; font-size: 8.5pt; color: #5e4c5b; }
.pr-row .pr-qty { font-weight: 700; font-variant-numeric: tabular-nums; white-space: nowrap; }
.pr-step { display: grid; grid-template-columns: 24px minmax(0, 1fr); gap: 2px 9px; padding: 7px 0; border-bottom: 1px solid #e6dbdf; break-inside: avoid; }
.pr-step:last-child { border-bottom: 0; }
.pr-step .pr-n { width: 22px; height: 22px; border-radius: 11px; border: 1.5px solid #3a1f3d; color: #3a1f3d; display: flex; align-items: center; justify-content: center; font-weight: 800; font-size: 10pt; font-family: "Bricolage Grotesque", -apple-system, sans-serif; }
.pr-step p { margin: 1px 0 0; }
.pr-step .pr-tags { grid-column: 2; display: flex; gap: 6px; margin-top: 3px; }
.pr-tools { display: flex; flex-wrap: wrap; gap: 5px 6px; }
.pr-foot { margin-top: auto; padding-top: 6px; border-top: 1px solid #d9cbd2; display: flex; justify-content: space-between; gap: 12px; font-size: 7.5pt; color: #5e4c5b; white-space: nowrap; flex: none; }
.pr-foot span:first-child { overflow: hidden; text-overflow: ellipsis; }
/* notes: ruled every 28 px, a whole number of pixels, so every line prints the same */
.pr-notes { border: 1px solid #d9cbd2; border-radius: 6px; padding: 6px 9px 0; display: flex; flex-direction: column; overflow: hidden; min-height: 25mm; }
.pr-notes .pr-lines { flex: 1; min-height: 0; overflow: hidden; }
.pr-notes .pr-lines i { display: block; height: 28px; border-bottom: 1px solid #e0d3d9; }
.pr-flow { min-height: 0; overflow: hidden; }
/* allergens */
.pr-alg { display: flex; flex-wrap: wrap; gap: 5px 6px; }
.pr-alg .pr-pill { border-color: #3a1f3d; border-width: 1.4px; }
/* a pill named with its kinds wraps inside its column rather than leave it */
.pr-alg .pr-pill { max-width: 100%; box-sizing: border-box; white-space: normal; height: auto; min-height: 22px; padding-top: 3px; padding-bottom: 3px; line-height: 1.2; }
.pr-agrid { display: grid; grid-template-columns: repeat(2, 1fr); gap: 0 10mm; }
.pr-a-cell { display: flex; align-items: center; gap: 12px; padding: 9px 0; border-bottom: 1px solid #e6dbdf; }
.pr-a-mark { width: 40px; height: 40px; border-radius: 11px; flex: none; display: flex; align-items: center; justify-content: center; border: 1.5px solid #cdbfc6; color: #a6949f; }
.pr-a-cell.on .pr-a-mark { background: #3a1f3d; border-color: #3a1f3d; color: #fff; }
.pr-a-cell .pr-a-name { font-weight: 700; }
.pr-a-cell small { display: block; font-size: .8em; color: #5e4c5b; font-weight: 400; }
.pr-a-state { margin-left: auto; font-weight: 800; font-size: .85em; letter-spacing: .04em; text-transform: uppercase; }
/* fiche */
.pr-s-head { display: flex; align-items: center; gap: 12px; padding-bottom: 8px; border-bottom: 2px solid #3a1f3d; flex: none; }
.pr-s-head .pr-title { flex: 1; min-width: 0; }
.pr-s-head h1 { margin: 1px 0 0; font-size: 21pt; line-height: 1.05; }
.pr-s-times { display: flex; flex-direction: column; gap: 4px; align-items: flex-end; }
.pr-s-body { flex: 1; min-height: 0; display: grid; grid-template-columns: 64mm minmax(0, 1fr); grid-template-rows: minmax(0, 1fr); gap: 7mm; margin-top: 9px; }
.pr-s-body section + section { margin-top: 12px; }
.pr-s-right { display: flex; flex-direction: column; }
.pr-s-right .pr-notes, .pr-cont .pr-notes { flex: 1; margin-top: 8px; }
.pr-cont-head { display: flex; align-items: center; gap: 10px; padding-bottom: 6px; border-bottom: 2px solid #3a1f3d; margin-bottom: 8px; flex: none; }
.pr-cont-head h1 { margin: 0; font-size: 14pt; flex: 1; }
.pr-cont { flex: 1; display: flex; flex-direction: column; }
/* dossier */
.pr-a { font-size: 12pt; line-height: 1.45; padding: 14mm 15mm 10mm; }
.pr-a .pr-h h2 { font-size: 16pt; }
.pr-a .pr-row { padding: 9px 0; gap: 11px; }
.pr-a .pr-row .pr-qty { font-size: 14pt; }
.pr-a .pr-box { width: 14px; height: 14px; }
.pr-a .pr-step { grid-template-columns: 34px minmax(0, 1fr); gap: 3px 12px; padding: 12px 0; }
.pr-a .pr-step .pr-n { width: 30px; height: 30px; border-radius: 15px; font-size: 13pt; }
.pr-a .pr-pill { height: 26px; font-size: .84em; border-radius: 13px; padding: 0 11px 0 8px; }
.pr-a .pr-foot { font-size: 8.5pt; }
.pr-a .pr-notes { margin-top: 8mm; flex: 1; }
.pr-a .pr-notes .pr-lines i { height: 34px; }
.pr-cover-top { display: flex; justify-content: space-between; align-items: baseline; }
.pr-cover-id { margin-top: 18mm; display: flex; flex-direction: column; gap: 10px; }
.pr-cover-id h1 { margin: 10px 0 0; font-size: 40pt; line-height: 1; }
.pr-cover-id .pr-batch { font-size: 15pt; color: #5e4c5b; }
.pr-facts { display: grid; grid-template-columns: repeat(4, 1fr); margin-top: 12mm; border-top: 2px solid #3a1f3d; border-bottom: 1px solid #d9cbd2; }
.pr-facts div { padding: 10px 12px 12px 0; display: flex; flex-direction: column; gap: 4px; }
.pr-facts div + div { padding-left: 12px; border-left: 1px solid #e6dbdf; }
.pr-facts b { font-family: "Bricolage Grotesque", -apple-system, sans-serif; font-weight: 800; font-size: 20pt; line-height: 1.05; }
.pr-facts span { font-size: 9.5pt; color: #5e4c5b; display: flex; align-items: center; gap: 5px; }
.pr-line { margin-top: 10mm; }
.pr-line-bar { display: flex; height: 22px; border: 1.2px solid #3a1f3d; border-radius: 4px; overflow: hidden; }
.pr-line-bar > div { border-right: 1.2px solid #3a1f3d; display: flex; align-items: center; justify-content: center; font-size: 8.5pt; font-weight: 800; font-family: "Bricolage Grotesque", -apple-system, sans-serif; overflow: hidden; white-space: nowrap; min-width: 0; }
.pr-line-bar > div:last-child { border-right: 0; }
.pr-seg-work { background: #3a1f3d; color: #fff; }
.pr-seg-oven { background: repeating-linear-gradient(135deg, #f0c98a 0 4px, #fff 4px 7px); color: #231626; }
.pr-seg-rest { background: radial-gradient(#b9c8e8 1.2px, #fff 1.4px) 0 0 / 6px 6px; color: #231626; }
.pr-legend { display: flex; gap: 16px; margin-top: 7px; font-size: 9.5pt; color: #5e4c5b; }
.pr-legend i { display: inline-block; width: 16px; height: 10px; border: 1px solid #3a1f3d; border-radius: 2px; vertical-align: -1px; margin-right: 5px; }
.pr-cover-cols { display: grid; grid-template-columns: 1fr 1fr; gap: 10mm; margin-top: 10mm; }
/* poster and labels */
.pr-poster h1 { margin: 6px 0 0; font-size: 34pt; line-height: 1.02; }
.pr-poster .pr-big { display: grid; grid-template-columns: repeat(2, 1fr); gap: 7mm; margin-top: 6mm; }
.pr-poster .pr-big.pr-one { grid-template-columns: 1fr; }
.pr-poster .pr-big > div { display: flex; flex-direction: column; align-items: flex-start; gap: 14px; border: 2.5px solid #3a1f3d; border-radius: 18px; padding: 8mm; min-height: 62mm; }
.pr-poster .pr-big .pr-a-mark { width: 104px; height: 104px; border-radius: 26px; background: #3a1f3d; border-color: #3a1f3d; color: #fff; }
.pr-poster .pr-big b { font-family: "Bricolage Grotesque", -apple-system, sans-serif; font-size: 30pt; font-weight: 800; display: block; line-height: 1.1; }
.pr-poster .pr-big small { font-size: 12pt; color: #5e4c5b; display: block; margin-top: 4px; }
.pr-labels { padding: 13mm 4.65mm; }
.pr-labels-grid { display: grid; grid-template-columns: repeat(2, 99.1mm); grid-template-rows: repeat(4, 67.7mm); column-gap: 2.5mm; }
.pr-label { border: 1px dashed #cdbfc6; border-radius: 3mm; padding: 4.5mm 5mm; display: flex; flex-direction: column; gap: 2.4mm; overflow: hidden; font-size: 9pt; line-height: 1.3; }
.pr-label header { display: flex; align-items: center; gap: 8px; }
.pr-label h3 { margin: 0; font-size: 14pt; line-height: 1.05; }
.pr-label .pr-alg { gap: 5px; }
.pr-label .pr-alg .pr-pill { height: 27px; padding: 0 10px 0 7px; font-size: 10pt; gap: 6px; border-width: 1.6px; }
.pr-label .pr-dates { margin-top: auto; display: grid; grid-template-columns: 1fr 1fr; gap: 6px; font-size: 8pt; color: #5e4c5b; }
.pr-label .pr-dates span { border-bottom: 1px solid #b9a6b3; padding-bottom: 9px; }
`;

// Runs in the page before printing: a flowing list that overflows its page moves its last items, one by
// one, onto a page of its own (made from the template the page names); then every document counts its
// pages for the footers. Nothing shrinks.
export const PAGINATE = `(() => {
  const over = (el) => el.scrollHeight > el.clientHeight + 1;
  for (const page of [...document.querySelectorAll(".pr-page[data-flow]")]) {
    let cur = page;
    for (let guard = 0; guard < 20; guard++) {
      const box = cur.querySelector(".pr-flow"), list = box.querySelector(".pr-items"), notes = box.querySelector(".pr-notes");
      if (notes) notes.style.display = "none";
      const moved = [];
      while (over(box) && list.children.length > 1) { moved.unshift(list.lastElementChild); list.lastElementChild.remove(); }
      if (notes) { notes.style.display = ""; if (over(box)) notes.remove(); }
      if (!moved.length) break;
      const next = document.getElementById(cur.dataset.flow).content.firstElementChild.cloneNode(true);
      next.querySelector(".pr-items").append(...moved);
      cur.after(next); cur = next;
    }
  }
  for (const doc of new Set([...document.querySelectorAll(".pr-page")].map((p) => p.dataset.doc))) {
    const pages = [...document.querySelectorAll('.pr-page[data-doc="' + doc + '"]')];
    pages.forEach((p, i) => { const n = p.querySelector(".pr-pageno"); if (n) n.textContent = "page " + (i + 1) + " sur " + pages.length; });
  }
  document.querySelectorAll("template").forEach((t) => t.remove());
  document.documentElement.dataset.paginated = "yes";
  if (location.hash === "#export") { const pre = document.createElement("pre"); pre.id = "pr-export"; pre.textContent = JSON.stringify([...document.querySelectorAll(".pr-page")].map((p) => p.outerHTML)); document.body.append(pre); }
})();`;

const pill = ([ic, label, value]) => `<span class="pr-pill">${icon(ic, 13)}${esc(label)}${value ? ` <b>${esc(value)}</b>` : ""}</span>`;
const row = ([ic, hue, name, qty, note], size, box = true) => `<div class="pr-row">${box ? `<span class="pr-box"></span>` : ""}${badge(hue, ic, size)}<span class="pr-name">${esc(name)}${note ? `<small>${esc(note)}</small>` : ""}</span><span class="pr-qty">${esc(qty)}</span></div>`;
const step = ([text, tags], i) => `<div class="pr-step"><span class="pr-n">${i + 1}</span><p>${esc(text)}</p>${tags.length ? `<div class="pr-tags">${tags.map(([ic, l]) => pill([ic, l])).join("")}</div>` : ""}</div>`;
const head = (title, meta) => `<div class="pr-h"><h2 class="pr-display">${esc(title)}</h2><span>${esc(meta || "")}</span></div>`;
const foot = (r, what) => `<div class="pr-foot"><span>${esc(VENUE)}, ${esc(r.name)}, ${what} à jour du ${esc(UPDATED)}</span><span>Imprimée le ${esc(PRINTED)}, <span class="pr-pageno">page 1 sur 1</span></span></div>`;
const tools = (r, size) => `<div class="pr-tools">${r.tools.map(([ic, l]) => `<span class="pr-pill" style="${size ? `height:${size}px;border-radius:${size / 2}px` : ""}">${icon(ic, 13)}${esc(l)}</span>`).join("")}</div>`;
const notes = () => `<div class="pr-notes"><div class="pr-kicker">Notes</div><div class="pr-lines">${"<i></i>".repeat(40)}</div></div>`;
const contains = (r) => `<div class="pr-alg">${r.allergens.map(([k]) => `<span class="pr-pill">${icon(A[k].icon, 13)}${esc(named(k, r.kinds))}</span>`).join("")}</div>`;
const cls = (b, extra = "") => `pr-page${extra}${b ? " pr-bw" : ""}`;
const nSteps = (r) => `${r.steps.length} étapes`;

// The fiche: a binder sheet. What to prepare in the narrow column, the method in the wide one; a long
// method continues on a second page, full width.
export function fiche(key, b = false) {
  const r = RECIPES[key], doc = `fiche-${key}${b ? "-nb" : ""}`;
  return `<template id="${doc}-cont"><section class="${cls(b)}" data-doc="${doc}">
  <div class="pr-cont-head">${badge(r.hue, r.icon, 30)}<h1 class="pr-display">${esc(r.name)}</h1><span class="pr-kicker">Déroulé, suite</span></div>
  <div class="pr-cont pr-flow"><div class="pr-items"></div>${notes()}</div>
  ${foot(r, "fiche")}
</section></template>
<section class="${cls(b)}" data-doc="${doc}" data-flow="${doc}-cont">
  <div class="pr-s-head">${badge(r.hue, r.icon, 54)}<div class="pr-title"><div class="pr-kicker">${esc(r.category)}, fiche technique</div><h1 class="pr-display">${esc(r.name)}</h1><div class="pr-muted">${esc(r.batch)}, ${esc(r.total)} du début à la fin</div></div>
    <div class="pr-s-times">${r.times.map(([i, l, v, x]) => pill([i, l, x && x.startsWith("à") ? `${v} ${x}` : v])).join("")}</div></div>
  <div class="pr-s-body">
    <div>
      <section>${head("Bases à préparer", `${r.bases.length} fiches à part`)}${r.bases.map((x) => row(x, 22)).join("")}</section>
      <section>${head("À peser", `${r.weigh.length} ingrédients`)}${r.weigh.map((x) => row(x, 22)).join("")}</section>
      <section>${head("Matériel")}${tools(r)}</section>
      <section>${head("Allergènes", `${r.allergens.length} sur 14`)}${contains(r)}</section>
    </div>
    <div class="pr-s-right pr-flow"><section>${head("Déroulé", nSteps(r))}<div class="pr-items">${r.steps.map(step).join("")}</div></section>${notes()}</div>
  </div>
  ${foot(r, "fiche")}
</section>`;
}

// The timeline of the cover: consecutive steps of one kind make one segment, its width the square root
// of its minutes so a night in the cold does not crush the rest.
function timeline(r) {
  const runs = [];
  r.steps.forEach((s, i) => { if (!s[2]) return; const last = runs.at(-1); if (last && last.kind === s[3] && last.to === i - 1) { last.to = i; last.min += s[2]; } else runs.push({ kind: s[3], from: i, to: i, min: s[2] }); });
  return runs.map((x) => `<div class="pr-seg-${x.kind}" style="flex:${Math.sqrt(x.min).toFixed(2)}">${x.from === x.to ? x.from + 1 : `${x.from + 1} à ${x.to + 1}`}</div>`).join("");
}

// what the recipe contains, each with what brings it; no paper says what a recipe does not contain (decided on 2026-12-24)
const allergenGrid = (r) => `<div class="pr-agrid">${ALLERGENS.filter(([k]) => r.allergens.some(([a]) => a === k)).map(([k, ic]) => { const hit = r.allergens.find(([a]) => a === k);
  return `<div class="pr-a-cell on"><span class="pr-a-mark">${icon(ic, 22)}</span><span><span class="pr-a-name">${esc(named(k, r.kinds))}</span><small>${esc(hit[1])}</small></span><span class="pr-a-state">Contient</span></div>`; }).join("")}</div>`;

// The dossier: a cover, then one page per group: the mise en place, the method (on as many pages as it
// needs), the allergens.
export function dossier(key, b = false) {
  const r = RECIPES[key], doc = `dossier-${key}${b ? "-nb" : ""}`, pg = cls(b, " pr-a");
  const facts = [["hourglass", "Du début à la fin", r.total.split(",")[0], r.total.split(",")[1]], ...r.times];
  const cover = `<section class="${pg}" data-doc="${doc}">
  <div class="pr-cover-top"><span class="pr-kicker">${esc(VENUE)}</span><span class="pr-kicker">Fiche technique</span></div>
  <div class="pr-cover-id">${badge(r.hue, r.icon, 112)}<div class="pr-kicker" style="margin-top:8px">${esc(r.category)}</div><h1 class="pr-display">${esc(r.name)}</h1><div class="pr-batch">${esc(r.batch)}</div></div>
  <div class="pr-facts">${facts.map(([ic, l, v, x]) => `<div><span>${icon(ic, 13)}${esc(l)}</span><b>${esc(v)}</b>${x ? `<span>${esc(x.trim())}</span>` : ""}</div>`).join("")}</div>
  <div class="pr-line"><div class="pr-kicker" style="margin-bottom:6px">Le déroulé en un coup d'oeil, ${nSteps(r)}</div><div class="pr-line-bar">${timeline(r)}</div>
    <div class="pr-legend"><span><i class="pr-seg-work"></i>Travail</span><span><i class="pr-seg-oven"></i>Four</span><span><i class="pr-seg-rest"></i>Repos</span><span>Les chiffres sont les étapes</span></div></div>
  <div class="pr-cover-cols">
    <section>${head("Il faut d'abord", `${r.bases.length} bases`)}${r.bases.map(([ic, h, n, q]) => row([ic, h, n, q, "sa fiche à part"], 28, false)).join("")}</section>
    <section>${head("Allergènes", `${r.allergens.length} sur 14`)}${contains(r)}</section>
  </div>
  ${foot(r, "dossier")}
</section>`;
  const prep = `<section class="${pg}" data-doc="${doc}">
  <div class="pr-kicker">${esc(r.name)}, mise en place</div>
  <section style="margin-top:6mm">${head("Bases à préparer", "chacune a sa fiche")}${r.bases.map((x) => row(x, 34)).join("")}</section>
  <section style="margin-top:9mm">${head("À peser", r.batch.split(",")[0])}${r.weigh.map((x) => row(x, 34)).join("")}</section>
  <section style="margin-top:9mm">${head("Matériel", "à sortir avant de commencer")}${tools(r, 30)}</section>
  ${notes()}
  ${foot(r, "dossier")}
</section>`;
  const sum = r.times.map(([, l, v]) => `${l.toLowerCase().replace("four ventilé", "four")} ${v}`).join(", ");
  const methodPage = (title, items) => `<section class="${pg}" data-doc="${doc}"${items ? ` data-flow="${doc}-cont"` : ""}>
  <div class="pr-kicker">${esc(r.name)}, déroulé</div>
  <div class="pr-flow" style="flex:1;display:flex;flex-direction:column;margin-top:6mm">${head(title, items ? `${nSteps(r)}, ${sum}` : "")}<div class="pr-items">${items}</div>${notes()}</div>
  ${foot(r, "dossier")}
</section>`;
  const algs = `<section class="${pg}" data-doc="${doc}">
  <div class="pr-kicker">${esc(r.name)}, allergènes</div>
  <section style="margin-top:6mm">${head("Allergènes", `${r.allergens.length} sur 14`)}${allergenGrid(r)}</section>
  <p class="pr-muted" style="margin-top:8mm;font-size:10pt">Tirés des ingrédients de la recette et de ses bases. À relire à chaque changement de fournisseur.</p>
  ${foot(r, "dossier")}
</section>`;
  return `<template id="${doc}-cont">${methodPage("Déroulé, suite", "")}</template>\n${cover}\n${prep}\n${methodPage("Déroulé", r.steps.map(step).join(""))}\n${algs}`;
}

// The allergens alone, as a poster to put up by the counter: what the recipe contains, never what it does not.
export function poster(key, b = false) {
  const r = RECIPES[key];
  return `<section class="${cls(b, " pr-a pr-poster")}" data-doc="affiche-${key}${b ? "-nb" : ""}">
  <div class="pr-cover-top"><span class="pr-kicker">${esc(VENUE)}</span><span class="pr-kicker">Allergènes</span></div>
  <div style="margin-top:14mm;display:flex;align-items:center;gap:16px">${badge(r.hue, r.icon, 72)}<div><div class="pr-kicker">${esc(r.category)}</div><h1 class="pr-display">${esc(r.name)}</h1></div></div>
  <div class="pr-kicker" style="margin-top:14mm">Contient</div>
  <div class="pr-big${r.allergens.length === 1 ? " pr-one" : ""}">${r.allergens.map(([k, src]) => `<div><span class="pr-a-mark">${icon(A[k].icon, 60)}</span><span><b>${esc(named(k, r.kinds))}</b><small>${esc(src)}</small></span></div>`).join("")}</div>
  <div class="pr-foot"><span>${esc(VENUE)}, allergènes de ${esc(r.name)}, à jour du ${esc(UPDATED)}</span><span>Imprimée le ${esc(PRINTED)}</span></div>
</section>`;
}

// The allergens as labels: eight to an A4 sheet of 99.1 by 67.7 mm labels, with lines to date by hand.
export function labels(b = false) {
  const all = [...Object.values(RECIPES).map((r) => [r.name, r.icon, r.hue, r.allergens.map(([k]) => k), r.kinds]), ...LABELS];
  return `<section class="${cls(b, " pr-labels")}" data-doc="etiquettes${b ? "-nb" : ""}"><div class="pr-labels-grid">${all.slice(0, 8).map(([name, ic, hue, ks, kinds]) => `<div class="pr-label">
  <header>${badge(hue, ic, 34)}<h3 class="pr-display">${esc(name)}</h3></header>
  <div class="pr-kicker" style="font-size:7pt">Contient</div><div class="pr-alg">${ks.map((k) => `<span class="pr-pill">${icon(A[k].icon, 16)}${esc(named(k, kinds))}</span>`).join("")}</div>
  <div class="pr-dates"><span>Fait le</span><span>À consommer avant le</span></div>
</div>`).join("")}</div></section>`;
}

export const doc = (title, pages) => `<!doctype html>
<html lang="fr" data-theme="light"><head><meta charset="utf-8"><title>${esc(title)}</title>
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Bricolage+Grotesque:opsz,wght@12..96,600..800&amp;display=swap">
<style>${readFileSync(here + "../system/project/tokens.css", "utf8")}
@page { size: A4; margin: 0; }
html, body { margin: 0; background: #e9e4e6; }
body { display: flex; flex-direction: column; align-items: center; gap: 8mm; padding: 8mm 0; }
@media print { html, body { background: none; } body { display: block; padding: 0; } }
${PRINT_CSS}</style></head><body>
${pages.join("\n")}
<script>document.fonts.ready.then(() => { ${PAGINATE} });</script>
</body></html>
`;

// The pages of a document once paginated, as Chrome lays them out: for the canvas, which shows each page
// as an artboard of its own.
export function paginated(title, pages, chrome = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome") {
  const dir = mkdtempSync(join(tmpdir(), "comptoir-print-")), file = join(dir, "doc.html");
  writeFileSync(file, doc(title, pages));
  const out = execFileSync(chrome, ["--headless=new", `--user-data-dir=${join(dir, "chrome")}`, "--virtual-time-budget=6000", "--dump-dom", `file://${file}#export`], { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] });
  rmSync(dir, { recursive: true, force: true });
  const json = /<pre id="pr-export">([\s\S]*?)<\/pre>/.exec(out)[1].replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&quot;/g, '"').replace(/&amp;/g, "&");
  return JSON.parse(json);
}

// The files: each a document of its own, in colour; then the same in black and white.
export const FILES = {
  "fiche-tartelette": ["Tartelette citron meringuée, fiche", (b) => [fiche("tartelette", b)]],
  "fiche-entremets": ["Entremets framboise pistache, fiche", (b) => [fiche("entremets", b)]],
  "dossier-tartelette": ["Tartelette citron meringuée, dossier", (b) => [dossier("tartelette", b)]],
  "dossier-entremets": ["Entremets framboise pistache, dossier", (b) => [dossier("entremets", b)]],
  "allergenes-affiche": ["Tartelette citron meringuée, allergènes", (b) => [poster("tartelette", b)]],
  "allergenes-etiquettes": ["Allergènes, étiquettes", (b) => [labels(b)]],
};

if (process.argv[1] && process.argv[1].endsWith("print.mjs")) {
  const out = process.argv[2];
  if (!out) { console.error("usage: node print.mjs <out dir>"); process.exit(1); }
  mkdirSync(out, { recursive: true });
  for (const [name, [title, pages]] of Object.entries(FILES)) {
    writeFileSync(`${out}/${name}.html`, doc(title, pages(false)));
    writeFileSync(`${out}/${name}-nb.html`, doc(`${title}, noir et blanc`, pages(true)));
  }
}
