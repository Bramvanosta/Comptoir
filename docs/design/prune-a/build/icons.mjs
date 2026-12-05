// Reads the Lucide icons Comptoir uses out of a lucide-react package and writes them, with the drawn
// ones, as data for the design system's Icon component and the icon package (icons-package.mjs). The
// workspace has not held lucide-react since CPT-25.2: give the folder of the package unpacked outside
// the repository, at the version the others were read from (1.74.0).
// Run: node docs/design/prune-a/build/icons.mjs <lucide-react dir>
import { readFileSync, writeFileSync } from "node:fs";
import { DRAWN, LUCIDE_FOOD, OWN } from "./pastry.mjs";
const dir = process.argv[2];
const names = ["book-open","shopping-basket","trending-up","history","search","plus","minus","panel-right","chevrons-up-down","chevron-left","chevron-right","chevron-down","ellipsis","leaf","package","coffee","layers","citrus","cookie","egg","cake-slice","triangle-alert","trash-2","printer","truck","grip-vertical","shopping-bag","store","calendar","flame","cooking-pot","blend","snowflake","bot","user","cpu","house","zap","euro","globe","hand","clock","scale","download","check","arrow-right","x","corner-down-left","pencil","circle-check","sparkles","key-round","camera","receipt","settings","lock","clipboard-paste","list-ordered","shield-check","file-text","copy","image","loader-circle","sliders-horizontal","terminal","database","refresh-cw"];
const out = {};
for (const n of [...names, ...LUCIDE_FOOD.filter((x) => !names.includes(x))]) {
  let t = readFileSync(`${dir}/dist/esm/icons/${n}.mjs`, "utf8");
  // an alias (history is rotate-ccw-clock) re-exports another file
  const alias = /export \{ default \} from '\.\/([a-z0-9-]+)\.mjs'/.exec(t);
  if (alias) t = readFileSync(`${dir}/dist/esm/icons/${alias[1]}.mjs`, "utf8");
  const m = /const __iconData = (\{[\s\S]*?\n\});\n/.exec(t);
  if (!m) throw new Error(n);
  const node = Function(`return ${m[1]}`)().node;
  out[n] = node.map(([tag, a]) => { const { key, ...rest } = a; return [tag, rest]; });
}
Object.assign(out, DRAWN);
// the parts an icon moves on its own carry the class of their move (bundle.css: pa-m-<move>)
for (const [name, moves] of Object.entries(OWN)) {
  if (!out[name]) throw new Error("no icon " + name);
  out[name] = out[name].map(([tag, a]) => [tag, { ...a }]);
  for (const [parts, move] of moves) for (const i of parts === "*" ? out[name].keys() : parts) out[name][i][1].className = "pa-m-" + move;
}
writeFileSync(new URL("./icons.json", import.meta.url), JSON.stringify(out));
console.log(Object.keys(out).length);
