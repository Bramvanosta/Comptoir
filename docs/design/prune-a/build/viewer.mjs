// Writes the viewer of Prune A: every screen of the reference, milestone by milestone, rendered once with the components of the design
// system, shown live in a 1280 by 800 window on a Mac desk, in light or dark. One standalone page.
// Usage: node viewer.mjs <out dir>   (writes index.html and idees.html)
import { readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { REFERENCE, MILESTONES } from "./reference.mjs";
import { IDEAS, FAMILIES } from "./ideas.mjs";
import { join } from "node:path";

const here = new URL(".", import.meta.url).pathname;
const require = createRequire(here + "../../../../node_modules/.pnpm/react-dom@19.3.1_react@19.3.1/node_modules/react-dom/package.json");
const React = require("react");
const { renderToStaticMarkup } = require("react-dom/server");
const system = here + "../system/project/";

// the components, as the canvas loads them: a classic script that reads window.React and sets window.Prune
globalThis.window = { React };
new Function("window", readFileSync(system + "components/bundle.js", "utf8"))(globalThis.window);
const Prune = globalThis.window.Prune;
const el = (node) => {
  if (typeof node === "string" || typeof node === "number") return node;
  const kids = node.children.map(el);
  if (node.k === "x") return React.createElement(Prune[node.name], node.props, ...kids);
  return React.createElement(node.tag, node.props, ...kids);
};

const esc = (s) => String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
const MILESTONE_NAMES = { M1: "M1, recettes et coût matière", M2: "M2, coût complet et marges", M3: "M3, fournisseurs et contrôle", S: "S, synchronisation", M4: "M4, prévisionnel", AL: "AL, allergènes", M5: "M5, lecture des factures", Mobile: "Mobile" };
// one page of the viewer: rows grouped first (a milestone, or a family of ideas), then by area
function viewer({ rows, GROUPS, NAMES, first, heading, lede, nav }) {
const screens = rows.map(([key, area, title, build, ms]) => ({ key, area, title, ms, html: renderToStaticMarkup(el(build())) }));
const areas = [...new Set(screens.map((s) => s.ms + "|" + s.area))].map((x) => x.split("|"));

const APPLE = "M10.6 8c0-1.8 1.5-2.7 1.6-2.8-.9-1.3-2.2-1.4-2.7-1.5-1.1-.1-2.2.7-2.8.7-.6 0-1.5-.7-2.4-.6C3 3.8 1.9 4.5 1.3 5.6 0 7.8 1 11.1 2.2 12.9c.6.9 1.3 1.9 2.3 1.8.9 0 1.3-.6 2.4-.6s1.4.6 2.4.6 1.6-.9 2.2-1.8c.7-1 1-2 1-2.1 0 0-1.9-.7-1.9-2.8zM8.8 2.6c.5-.6.8-1.4.7-2.2-.7 0-1.6.5-2.1 1.1-.5.5-.9 1.4-.8 2.2.8 0 1.6-.4 2.2-1.1z";
// the menus of CPT-18.10, the menu bar in French
const MENUS = ["Fichier", "Édition", "Présentation", "Fenêtre", "Aide"];

return `<!doctype html>
<html lang="fr">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${heading}</title>
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Bricolage+Grotesque:opsz,wght@12..96,600..800&display=swap">
<style>
${readFileSync(system + "tokens.css", "utf8")}
${readFileSync(system + "components/bundle.css", "utf8")}
/* the page around the mockups: always dark, so the window is what one looks at */
html { color-scheme: dark; }
body { margin: 0; background: #170e17; color: #f1e6ec; font: 15px/1.45 -apple-system, BlinkMacSystemFont, "Helvetica Neue", sans-serif; }
.vw { max-width: 1440px; margin: 0 auto; padding: 28px 24px 64px; }
.vw h1 { font: 800 30px/1.1 "Bricolage Grotesque", -apple-system, sans-serif; letter-spacing: -.02em; margin: 0 0 4px; }
.pages { display: flex; gap: 18px; margin: 0 0 18px; font-size: 14px; }
.pages a { color: #f3a6bd; text-decoration: none; }
.pages a:hover { text-decoration: underline; }
.pages b { color: #f1e6ec; }
.vw .lede { color: #b9a6b3; margin: 0 0 22px; }
.ctl { display: grid; grid-template-columns: 110px minmax(0, 1fr); gap: 10px 16px; align-items: start; margin-bottom: 18px; }
.ctl > span { color: #b9a6b3; padding-top: 10px; }
.seg { display: flex; flex-wrap: wrap; gap: 2px; border: 1px solid #3a2a39; border-radius: 12px; padding: 4px; background: #21151f; justify-self: start; }
.seg i { font-style: normal; color: #8f7b8a; font-size: 13px; padding: 0 6px 0 10px; align-self: center; }
.seg button { font: inherit; font-size: 15px; border: 0; background: none; color: #f1e6ec; padding: 8px 12px; border-radius: 8px; cursor: pointer; }
.seg button:hover { background: #2e1f2c; }
.seg button[aria-pressed="true"] { background: #f3d6e3; color: #2a1730; font-weight: 700; }
.seg button:focus-visible, .th:focus-visible { outline: 2px solid #f0b23c; outline-offset: 2px; }
.stage { position: relative; width: 100%; border-radius: 14px; overflow: hidden; background: #21151f; }
.desk { width: 1360px; height: 900px; position: absolute; left: 0; top: 0; transform-origin: 0 0; overflow: hidden; background: linear-gradient(140deg, #ecc9d4 0%, #cdb7e0 46%, #f4dac4 100%); }
.desk.dk { background: linear-gradient(140deg, #2b1531 0%, #131026 52%, #3a1d2a 100%); }
.osbar { position: absolute; left: 0; right: 0; top: 0; height: 26px; display: flex; align-items: center; gap: 20px; padding: 0 18px; font: 13px/1 -apple-system, BlinkMacSystemFont, sans-serif; color: #1d1d1f; background: rgba(255, 255, 255, .45); backdrop-filter: blur(20px); }
.dk .osbar { color: #f2f2f4; background: rgba(24, 16, 28, .45); }
.osbar svg { width: 13px; height: 15px; display: block; }
.osbar .r { margin-left: auto; }
.desk .slot { position: absolute; left: 40px; top: 60px; width: 1280px; height: 800px; border-radius: 12px; box-shadow: 0 0 0 .5px rgba(0, 0, 0, .3), 0 22px 60px rgba(30, 10, 30, .35); }
.cap { display: flex; justify-content: space-between; gap: 16px; margin-top: 12px; color: #b9a6b3; }
.cap b { color: #f3a6bd; }
.hint { font-size: 13px; color: #8f7b8a; }
.vw h2 { font: 800 22px/1.2 "Bricolage Grotesque", -apple-system, sans-serif; margin: 40px 0 6px; }
.sheet { display: grid; grid-template-columns: repeat(auto-fill, minmax(240px, 1fr)); gap: 14px; margin-top: 12px; }
.th[hidden] { display: none; }
.th { border: 1px solid #3a2a39; border-radius: 12px; background: #21151f; padding: 7px; cursor: pointer; text-align: left; font: inherit; color: inherit; }
.th[aria-pressed="true"] { border-color: #f3d6e3; }
.th .stage { border-radius: 8px; aspect-ratio: 1360 / 900; }
.th span { display: block; padding: 7px 3px 2px; font-size: 14px; font-weight: 600; }
.th small { display: block; color: #8f7b8a; font-weight: 400; font-size: 12.5px; }
@media (max-width: 700px) { .ctl { grid-template-columns: minmax(0, 1fr); } .ctl > span { padding-top: 0; } }
</style>
</head>
<body>
<main class="vw">
  <nav class="pages">${nav}</nav>
  <h1>${heading}</h1>
  <p class="lede">${lede}</p>
  <div class="ctl">
    <span>${first}</span>
    <div class="seg" id="ms">${GROUPS.map((m) => `<button type="button" data-m="${esc(m)}">${esc(NAMES[m] || m)}</button>`).join("")}</div>
    <span>Domaine</span>
    <div class="seg" id="area">${areas.map(([m, a]) => `<button type="button" data-m="${esc(m)}" data-a="${esc(a)}">${esc(a)}</button>`).join("")}</div>
    <span>Écran</span>
    <div class="seg" id="pick">${screens.map((s, n) => `<button type="button" data-n="${n}" data-m="${esc(s.ms)}" data-a="${esc(s.area)}">${esc(s.title)}</button>`).join("")}</div>
    <span>Apparence</span>
    <div class="seg" id="look"><button type="button" data-t="light">Clair</button><button type="button" data-t="dark">Sombre</button></div>
  </div>
  <div class="stage" id="big"></div>
  <div class="cap"><span id="cap"></span><span class="hint">← et → pour passer d'un écran à l'autre</span></div>
  <h2>Tous les écrans du jalon</h2>
  <div class="sheet" id="sheet">${screens.map((s, n) => `<button type="button" class="th" data-n="${n}"><div class="stage"></div><span>${esc(s.title)}<small>${esc(s.ms)}, ${esc(s.area)}</small></span></button>`).join("")}</div>
</main>
${screens.map((s, n) => `<template id="s${n}">${s.html}</template>`).join("\n")}
<script>
const SCREENS = ${JSON.stringify(screens.map(({ key, area, title, ms }) => ({ key, area, title, ms })))};
const BAR = ${JSON.stringify(`<div class="osbar"><svg viewBox="0 0 13 15"><path fill="currentColor" d="${APPLE}"/></svg><b>Comptoir</b>${MENUS.map((m) => `<span>${m}</span>`).join("")}<span class="r">jeu. 3 déc.  14:20</span></div>`)};
const OWN_BAR = /^(Menus-|Donnees-illisibles|Mobile-)/;
const state = { n: 0, theme: matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light" };
const desk = (n, theme) => {
  const d = document.createElement("div");
  d.className = "desk" + (theme === "dark" ? " dk" : "");
  // a screen that draws the menu bar itself, or the desk alone, takes the place of the desk's own bar
  d.innerHTML = (OWN_BAR.test(SCREENS[n].key) ? "" : BAR) + '<div class="slot"></div>';
  const slot = d.querySelector(".slot");
  slot.append(document.getElementById("s" + n).content.cloneNode(true));
  slot.querySelectorAll(".pa-window").forEach((w) => w.setAttribute("data-theme", theme));
  return d;
};
const fit = (stage) => { const k = stage.clientWidth / 1360, d = stage.querySelector(".desk"); if (d) d.style.transform = "scale(" + k + ")"; stage.style.height = 900 * k + "px"; };
const big = document.getElementById("big"), sheet = document.getElementById("sheet");
function show() {
  big.replaceChildren(desk(state.n, state.theme)); fit(big);
  const s = SCREENS[state.n];
  document.getElementById("cap").innerHTML = "<b>" + s.ms + ", " + s.area + "</b>, " + s.title + (state.theme === "dark" ? ", sombre" : ", clair");
  document.querySelectorAll("#pick button, #sheet .th").forEach((b) => b.setAttribute("aria-pressed", String(+b.dataset.n === state.n)));
  document.querySelectorAll("#ms button").forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.m === s.ms)));
  document.querySelectorAll("#area button").forEach((b) => { b.hidden = b.dataset.m !== s.ms; b.setAttribute("aria-pressed", String(b.dataset.a === s.area)); });
  document.querySelectorAll("#pick button").forEach((b) => { b.hidden = b.dataset.a !== s.area || b.dataset.m !== s.ms; });
  document.querySelectorAll("#look button").forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.t === state.theme)));
  sheet.querySelectorAll(".th").forEach((b) => { b.hidden = SCREENS[+b.dataset.n].ms !== s.ms; });
  sheet.querySelectorAll(".th .stage").forEach((st) => { st.dataset.drawn = ""; st.replaceChildren(); });
  io.disconnect(); sheet.querySelectorAll(".th .stage").forEach((st) => io.observe(st));
  history.replaceState(null, "", "#" + s.key + (state.theme === "dark" ? "-sombre" : ""));
}
// thumbnails are drawn when they come into view: forty live windows at once would be heavy
const io = new IntersectionObserver((entries) => entries.forEach((e) => {
  if (!e.isIntersecting || e.target.dataset.drawn) return;
  e.target.dataset.drawn = "1"; e.target.append(desk(+e.target.parentElement.dataset.n, state.theme)); fit(e.target);
}), { rootMargin: "200px" });
document.getElementById("pick").addEventListener("click", (e) => { const b = e.target.closest("button"); if (b) { state.n = +b.dataset.n; show(); } });
sheet.addEventListener("click", (e) => { const b = e.target.closest(".th"); if (b) { state.n = +b.dataset.n; show(); big.scrollIntoView({ behavior: "smooth", block: "center" }); } });
document.getElementById("ms").addEventListener("click", (e) => { const b = e.target.closest("button"); if (b) { state.n = SCREENS.findIndex((x) => x.ms === b.dataset.m); show(); } });
document.getElementById("area").addEventListener("click", (e) => { const b = e.target.closest("button"); if (b) { state.n = SCREENS.findIndex((x) => x.ms === b.dataset.m && x.area === b.dataset.a); show(); } });
document.getElementById("look").addEventListener("click", (e) => { const b = e.target.closest("button"); if (b) { state.theme = b.dataset.t; show(); } });
addEventListener("keydown", (e) => {
  if (e.target.closest("input, textarea")) return;
  if (e.key === "ArrowRight") { state.n = (state.n + 1) % SCREENS.length; show(); }
  if (e.key === "ArrowLeft") { state.n = (state.n + SCREENS.length - 1) % SCREENS.length; show(); }
});
addEventListener("resize", () => { fit(big); sheet.querySelectorAll(".th .stage").forEach(fit); });
const h = location.hash.slice(1), dark = h.endsWith("-sombre"), key = dark ? h.slice(0, -7) : h, at = SCREENS.findIndex((s) => s.key === key);
if (at >= 0) { state.n = at; state.theme = dark ? "dark" : "light"; }
show();
</script>
</body>
</html>
`;
}

// two pages: the reference (index.html), and the ideas no milestone carries yet (idees.html)
const out = process.argv[2];
if (!out) { console.error("usage: node viewer.mjs <out dir>"); process.exit(1); }
const NAV = (here) => [["index.html", "La référence"], ["idees.html", "Idées futures"]].map(([f, t]) => f === here ? `<b>${t}</b>` : `<a href="${f}">${t}</a>`).join("");
const pages = [
  ["index.html", { rows: REFERENCE, GROUPS: MILESTONES, NAMES: MILESTONE_NAMES, first: "Jalon", heading: "Comptoir, les écrans", lede: "Prune A, la référence des maquettes. Chaque écran en vraie grandeur dans une fenêtre de Mac : on survole, on fait défiler.", nav: NAV("index.html") }],
  ["idees.html", { rows: IDEAS, GROUPS: FAMILIES, NAMES: {}, first: "Famille", heading: "Comptoir, idées futures", lede: "Des idées du catalogue qu'aucun jalon ne porte encore, dessinées pour en juger. Rien n'est décidé.", nav: NAV("idees.html") }],
];
for (const [file, opts] of pages) {
  const html = viewer(opts);
  writeFileSync(join(out, file), html);
  console.log(`viewer: ${file}, ${opts.rows.length} screens, ${Math.round(html.length / 1024)} KB`);
}
