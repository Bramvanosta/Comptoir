// Takes a screenshot of screens of the reference, as they render with the components, to check them.
// Usage: node shot.mjs <out dir> [dark] <key> [<key> ...]   (a screen of the reference, an idea or an AI screen; writes <out dir>/<key>[-sombre].png, 1280 by 800)
import { readFileSync, writeFileSync, mkdtempSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { REFERENCE } from "./reference.mjs";
import { IDEAS } from "./ideas.mjs";
import { AI_SCREENS } from "./screens.mjs";
import { SCREENS_IA_MORE } from "./screens-ia-missing.mjs";
import { PROPOSALS } from "./proposals.mjs";
import { IN_PROGRESS } from "./in-progress.mjs";

const here = new URL(".", import.meta.url).pathname;
const require = createRequire(here + "../../../../node_modules/.pnpm/react-dom@19.3.1_react@19.3.1/node_modules/react-dom/package.json");
const React = require("react");
const { renderToStaticMarkup } = require("react-dom/server");
const system = here + "../system/project/";
globalThis.window = { React };
new Function("window", readFileSync(system + "components/bundle.js", "utf8"))(globalThis.window);
const Prune = globalThis.window.Prune;
const el = (node) => {
  if (typeof node === "string" || typeof node === "number") return node;
  const kids = node.children.map(el);
  return node.k === "x" ? React.createElement(Prune[node.name], node.props, ...kids) : React.createElement(node.tag, node.props, ...kids);
};

const [out, ...rest] = process.argv.slice(2);
const dark = rest[0] === "dark";
const keys = dark ? rest.slice(1) : rest;
if (!out || !keys.length) { console.error("usage: node shot.mjs <out dir> [dark] <key> [<key> ...]"); process.exit(1); }
const css = readFileSync(system + "tokens.css", "utf8") + readFileSync(system + "components/bundle.css", "utf8");
const dir = mkdtempSync(join(tmpdir(), "prune-shot-"));
const chrome = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
for (const key of keys) {
  const row = [...REFERENCE, ...IDEAS, ...[...AI_SCREENS, ...SCREENS_IA_MORE, ...PROPOSALS, ...IN_PROGRESS.flatMap((b) => b.rows)].map(([k, t, b]) => [k, "", t, b])].find((r) => r[0] === key);
  if (!row) { console.error(`shot: no screen ${key}`); process.exitCode = 1; continue; }
  const body = renderToStaticMarkup(el(row[3]()));
  const html = `<!doctype html><html lang="fr"><head><meta charset="utf-8"><link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Bricolage+Grotesque:opsz,wght@12..96,600..800&display=swap"><style>${css} html,body{margin:0;width:1280px;height:800px;overflow:hidden;background:#888}</style></head><body>${body}<script>document.querySelectorAll(".pa-window").forEach((w)=>w.setAttribute("data-theme","${dark ? "dark" : "light"}"))</script></body></html>`;
  const file = join(dir, key + ".html");
  writeFileSync(file, html);
  const png = join(out, key + (dark ? "-sombre" : "") + ".png");
  execFileSync(chrome, ["--headless=new", `--user-data-dir=${join(dir, "chrome")}`, "--hide-scrollbars", "--window-size=1280,800", "--virtual-time-budget=4000", `--screenshot=${png}`, `file://${file}`], { stdio: "ignore" });
}
