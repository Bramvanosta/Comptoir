// Writes the data of the icon package, packages/icons/src, from this reference: the catalogue
// (catalogue.json, which the core reads, and icons.ts, which the interface reads, with the path data
// of every icon of icons.json), the drawings of the icons of the catalogue (drawings.json, which the
// core draws the venue's logo of the dossier with, CPT-27.16) and the motions (motions.css, from
// bundle.css and MOVES).
// Run from the root of the repository: node docs/design/prune-a/build/icons-package.mjs
// With --check it writes nothing, and fails with the file that differs from what it would write.
import { readFileSync, writeFileSync } from "node:fs";
import { CATALOGUE, MOVES, OWN } from "./pastry.mjs";

const here = new URL(".", import.meta.url);
const out = new URL("../../../../packages/icons/src/", import.meta.url);
const icons = JSON.parse(readFileSync(new URL("icons.json", here), "utf8"));
const bundle = readFileSync(new URL("bundle.css", here), "utf8");
const isCheck = process.argv.includes("--check");
const HEADER = "Written by `pnpm icons:write` from docs/design/prune-a/build, never by hand.";

// The words of a French name, without accents or capitals: what the grid of the catalogue is
// searched with until the lexicon of the core (CPT-25.7) adds its own.
const wordsOf = (name) =>
  name
    .normalize("NFD")
    .replace(/[̀-ͯ]/g, "")
    .toLowerCase()
    .split(/[^a-z0-9]+/)
    .filter((word) => word.length > 1);

// Words an icon also answers to beyond those of its name, by its name in the catalogue: the
// lexicon of the core finds it by them (decisions.md, "The gaps of the redesign follow the
// recommendation"; gaps.md, G-25.23-10 and G-25.24-3).
const ALSO = {
  "Noisette, noix": ["graine", "pavot"],
  Croissant: ["viennoiserie"],
  // the names an appliance is given (acceptance of 0.3.0-rc.3, CPT-39)
  "Plaque de cuisson": ["induction", "vitroceramique"],
  Froid: ["refrigerateur", "frigo"],
  "Machine à café": ["expresso", "percolateur"],
};

const catalogue = CATALOGUE.flatMap(([group, items]) =>
  items.map(([key, name, hue, motion]) => {
    if (!icons[key]) throw new Error(`the catalogue names ${key}, which icons.json does not draw`);
    return { key, name, group, hue, keywords: [...wordsOf(name), ...(ALSO[name] ?? [])], motion: OWN[key] ? "own" : motion };
  }),
);

// Each part an icon moves on its own carries the class of its move (icons.json: pa-m-<move>).
const elements = Object.fromEntries(
  Object.entries(icons).map(([key, parts]) => [
    key,
    parts.map(([tag, { className, ...attributes }]) => [
      tag,
      className === undefined ? attributes : { ...attributes, className: className.replace(/^pa-m-/, "icon-m-") },
    ]),
  ]),
);

const ts = `// ${HEADER}
// The path data of Lucide's icons is Lucide's (ISC licence, LICENSE-lucide beside this package).

/** What an icon draws: an element of SVG and its attributes, on a grid of 24 points. */
export type IconElement = readonly [string, Readonly<Record<string, string | number>>];

/** The icons the package draws, by their key. */
export const ICONS = ${JSON.stringify(elements, null, 1)} as const satisfies Record<string, readonly IconElement[]>;

/** The catalogue a recipe or an article takes its icon from, in its nine groups. */
export const CATALOGUE_ENTRIES = ${JSON.stringify(catalogue, null, 1)} as const;
`;

// The motions: each group motion plays on the whole icon, each own move on its parts, once, when
// what holds the icon is hovered, and only when the system does not ask to reduce motion.
const HOLDER = "[data-icon-holder]:hover .icon";
const keyframes = [...bundle.matchAll(/@keyframes pa-(hop|sway|tilt|shake|pop) \{(.*)\}\n/g)].map(
  ([, name, frames]) => `@keyframes icon-${name} {${frames}}`,
);
const timings = Object.fromEntries(
  [...bundle.matchAll(/\[data-motion="(hop|sway|tilt|shake)"\] \{ animation: pa-\1 ([^;]+);/g)].map(([, name, timing]) => [name, timing]),
);
const pop = /\.pa-badge:hover > \.pa-icon, [^{]+\{ animation: pa-pop ([^;]+);/.exec(bundle)?.[1];
if (keyframes.length !== 5 || Object.keys(timings).length !== 4 || !pop) throw new Error("bundle.css no longer holds the motions of the icons");
const css = `/* The motions of the icons. ${HEADER}
   An icon plays its motion once when what holds it ([data-icon-holder]) is hovered: the motion of
   its group on the whole icon, or its own moves on its parts, and none when the system asks to
   reduce motion. */
.icon[data-motion] {
  transform-origin: 50% 75%;
}
${Object.entries(MOVES)
  .map(([move, [box, origin]]) => `.icon .icon-m-${move} {\n  transform-box: ${box === "fill" ? "fill-box" : "view-box"};\n  transform-origin: ${origin};\n}`)
  .join("\n")}
@media (prefers-reduced-motion: no-preference) {
  ${HOLDER}[data-motion] {
    animation: icon-pop ${pop};
  }
${Object.entries(timings)
  .map(([name, timing]) => `  ${HOLDER}[data-motion="${name}"] {\n    animation: icon-${name} ${timing};\n  }`)
  .join("\n")}
  ${HOLDER}[data-motion="own"] {
    animation: none;
  }
${Object.entries(MOVES)
  .map(([move, [, , , timing]]) => `  ${HOLDER} .icon-m-${move} {\n    animation: icon-m-${move} ${timing};\n  }`)
  .join("\n")}
}
${keyframes.join("\n")}
${Object.entries(MOVES)
  .map(([move, [, , frames]]) => `@keyframes icon-m-${move} { ${frames} }`)
  .join("\n")}
`;

// The elements of each icon of the catalogue, without the classes of their moves: what the core
// draws on its grid of 24 points.
const drawings = Object.fromEntries(
  catalogue.map(({ key }) => [key, icons[key].map(([tag, { className, ...attributes }]) => [tag, attributes])]),
);

const files = {
  "catalogue.json": `${JSON.stringify(catalogue, null, 2)}\n`,
  "drawings.json": `${JSON.stringify(drawings)}\n`,
  "icons.ts": ts,
  "motions.css": css,
};
const stale = [];
for (const [name, text] of Object.entries(files)) {
  const file = new URL(name, out);
  if (!isCheck) writeFileSync(file, text);
  else if (readFileSync(file, "utf8") !== text) stale.push(name);
}
for (const name of stale) console.log(`packages/icons/src/${name}: this file is not what docs/design/prune-a/build writes: run \`pnpm icons:write\``);
process.exitCode = stale.length === 0 ? 0 : 1;
