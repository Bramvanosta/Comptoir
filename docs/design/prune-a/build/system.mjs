// Writes the design system "Comptoir, Prune A" under docs/design/prune-a/system/project/.
// Run: node docs/design/prune-a/build/system.mjs
import { mkdirSync, readFileSync, writeFileSync, rmSync } from "node:fs";
import { dirname } from "node:path";
import { tokens } from "./tokens.mjs";
import { COMPONENTS } from "./components.mjs";

const here = new URL(".", import.meta.url).pathname;
const out = here + "../system/project/";
rmSync(here + "../system", { recursive: true, force: true });
const write = (p, s) => { mkdirSync(dirname(out + p), { recursive: true }); writeFileSync(out + p, s); };
const TITLE = tokens.name;
const FONT_LINK = '<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Bricolage+Grotesque:opsz,wght@12..96,600..800&amp;display=swap">';

// ---------- tokens.json and the first tokens.css, laid out as the page compiles it ----------
write("tokens.json", JSON.stringify(tokens, null, 2) + "\n");
const themes = tokens.color.themes.map((t) => t.id);
const val = (t, th) => (typeof t.value === "string" ? t.value : t.value[th] ?? t.value[themes[0]]);
let css = `/* ${TITLE}, generated from tokens.json */\n`;
css += `:root, [data-theme="${themes[0]}"] {\n` + [...tokens.color.tokens, ...tokens.shadow.tokens].map((t) => `  --${t.name}: ${val(t, themes[0])};`).join("\n") + "\n}\n";
for (const th of themes.slice(1)) {
  css += `[data-theme="${th}"] {\n` + [...tokens.color.tokens, ...tokens.shadow.tokens].filter((t) => typeof t.value !== "string" && t.value[th] && t.value[th] !== t.value[themes[0]]).map((t) => `  --${t.name}: ${t.value[th]};`).join("\n") + "\n}\n";
}
css += ":root {\n" + [...tokens.spacing.tokens, ...tokens.radius.tokens, ...tokens.size.tokens].map((t) => `  --${t.name}: ${t.value};`).join("\n") + "\n" +
  Object.entries(tokens.type.families).map(([k, v]) => `  --font-${k}: ${v};`).join("\n") + "\n}\n";
for (const g of tokens.type.groups) for (const s of g.styles) {
  css += `.${s.name} { font-family: var(--font-${s.family || g.family}); font-size: ${s.fontSize}; line-height: ${s.lineHeight}; font-weight: ${s.fontWeight};${s.letterSpacing ? ` letter-spacing: ${s.letterSpacing};` : ""} }\n`;
}
write("tokens.css", css);

// ---------- the bundle ----------
const icons = readFileSync(here + "icons.json", "utf8");
const { MOTION, MOVES } = await import("./pastry.mjs");
const src = readFileSync(here + "bundle.src.js", "utf8").replace("__ICONS__", icons).replace("__MOTION__", JSON.stringify(MOTION));
const header = `/* @ds-bundle: ${JSON.stringify({ format: 4, namespace: "Prune", components: COMPONENTS.map((c) => ({ name: c.name })) })} */\n`;
if (/<\/script|<!--/i.test(src)) throw new Error("bundle.js holds </script or <!--");
write("components/bundle.js", header + src);
// the icons' own moves, played once when what holds the icon is hovered, as the group motions are
const HOVER = [".pa-badge:hover > .pa-icon", ".pa-row:hover .pa-badge > .pa-icon", ".pa-card:hover .pa-badge > .pa-icon", ".pa-icon-tile:hover .pa-badge > .pa-icon", ".pa-toolbar > .pa-badge:hover > .pa-icon", ".pa-channel:hover .pa-badge > .pa-icon"];
const own = Object.entries(MOVES).map(([m, [box, origin, frames, timing]]) =>
  `.pa-icon .pa-m-${m} { transform-box: ${box === "fill" ? "fill-box" : "view-box"}; transform-origin: ${origin}; }\n@keyframes pa-m-${m} { ${frames} }\n` +
  `@media (prefers-reduced-motion: no-preference) { ${HOVER.map((s) => s + " .pa-m-" + m).join(", ")} { animation: pa-m-${m} ${timing}; } }`).join("\n");
const ownOff = `@media (prefers-reduced-motion: no-preference) { ${HOVER.map((s) => s + '[data-motion="own"]').join(", ")} { animation: none; } }`;
write("components/bundle.css", readFileSync(here + "bundle.css", "utf8") + "\n/* the icons' own moves, from pastry.mjs (MOVES) */\n" + ownOff + "\n" + own + "\n");

// ---------- types, guidelines, previews ----------
write("components/index.d.ts", readFileSync(here + "index.d.ts", "utf8"));
for (const c of COMPONENTS) {
  write(`components/${c.name}/README.md`, `# ${c.name}\n\n${c.readme.trim()}\n`);
  write(`components/${c.name}/preview.html`, `<!-- @dsCard group="${c.group}" height=${c.height}${c.width ? ` width=${c.width}` : ""} -->
<!doctype html>
<html lang="fr">
<head><meta charset="utf-8"><title>${c.name}</title>${FONT_LINK}</head>
<body style="margin:0">
<div id="root"></div>
<script>
  var P = window.Prune, h = React.createElement, F = React.Fragment;
  var view = ${c.preview.trim()};
  ReactDOM.createRoot(document.getElementById("root")).render(view);
</script>
</body>
</html>
`);
}

// ---------- the brand book ----------
write("README.md", readFileSync(here + "README.md", "utf8"));

// ---------- the cover ----------
write("components/Cover/preview.html", readFileSync(here + "cover.html", "utf8").replace("__FONT__", FONT_LINK));

// ---------- the index, written last when sent ----------
const now = new Date().toISOString().replace(/\.\d+Z$/, "Z");
write("design-system.json", JSON.stringify({
  v: 3, layout: "files", createdOnFiles: { v: 1, at: process.env.CREATED_AT || now }, title: TITLE, namespace: "Prune",
  libraries: [{ name: "react", version: "18" }, { name: "react-dom", version: "18" }],
  sections: {}, groups: [], assetGroups: {}, blobs: {}, docs: { readme: "project/README.md", sections: [] },
  lastChange: { by: "Claude", at: now, via: "Claude Code", note: process.env.NOTE || "The tokens, components and screens of Prune A." },
}, null, 2) + "\n");
console.log("system:", COMPONENTS.length, "components");
