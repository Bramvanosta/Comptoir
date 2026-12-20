import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { afterEach, describe, expect, it } from "vitest";
import { CheckFault } from "../architecture/fault.ts";
import { aWorkspace, removeWorkspaces } from "../architecture/testing/workspace-builder.ts";
import { checkBundle } from "./bundle.ts";

// Examples, on a fictional case: the files of a built interface, as Vite names them.
const BUNDLE = "dist";
const SCRIPT = "assets/index-Ex4mp1e.js";
const STYLESHEET = "assets/index-Ex4mp1e.css";
const HAD_SCRIPT =
  'const dishes=["Flan exemple","Tarte exemple"];export const last=dishes[dishes.length-1];export const known=dishes.includes("Flan exemple");\n';
const HAD_STYLESHEET = ".menu{display:grid;gap:8px}.menu a{margin-left:4px}\n";
const PAGE = "index.html";
const pageWith = (...head: readonly string[]) =>
  [
    "<!doctype html>",
    '<html lang="fr">',
    "  <head>",
    `    <script defer src="/${SCRIPT}"></script>`,
    `    <link rel="stylesheet" href="/${STYLESHEET}">`,
    ...head.map((line) => `    ${line}`),
    "  </head>",
    '  <body><div id="root"></div></body>',
    "</html>",
    "",
  ].join("\n");

async function aBundle(files: ReadonlyMap<string, string>, folder = BUNDLE): Promise<string> {
  let workspace = aWorkspace()
    .withFile("package.json", JSON.stringify({ browserslist: "safari >= 13.1" }))
    .withFile(`${folder}/${PAGE}`, pageWith());
  for (const [file, text] of files) {
    workspace = workspace.withFile(`${folder}/${file}`, text);
  }
  return workspace.write();
}

describe("the built interface read against Safari 13.1", () => {
  afterEach(removeWorkspaces);

  it("AC1: passes a bundle that uses only what Safari 13.1 has", async () => {
    const root = await aBundle(
      new Map([
        [SCRIPT, HAD_SCRIPT],
        [STYLESHEET, HAD_STYLESHEET],
      ]),
    );
    expect(await checkBundle(root, BUNDLE)).toEqual([]);
  });

  it.each([
    [
      "a BigInt literal",
      SCRIPT,
      "export const cents=1250n;\n",
      `${BUNDLE}/${SCRIPT}: browser support: BigInt (safari 13.1 requires 14)`,
    ],
    [
      "a call of Array.prototype.at",
      SCRIPT,
      'export const last=["Flan exemple","Tarte exemple"].at(-1);\n',
      `${BUNDLE}/${SCRIPT}: browser support: ArrayPrototypeAt (safari 13.1 requires 15.4)`,
    ],
    [
      "a flex gap",
      STYLESHEET,
      ".menu{display:flex;gap:8px}\n",
      `${BUNDLE}/${STYLESHEET}:1: browser support: css.properties.gap.flex_context is not in safari 13.1 (added in 14.1)`,
    ],
  ])("AC1: refuses %s, naming the file and the feature", async (_what, file, text, said) => {
    const root = await aBundle(
      new Map([
        [SCRIPT, HAD_SCRIPT],
        [STYLESHEET, HAD_STYLESHEET],
        [file, text],
      ]),
    );
    expect(await checkBundle(root, BUNDLE)).toEqual([said]);
  });

  it("AC1: reads every script of the bundle, in its folders", async () => {
    const chunk = "assets/menu/chunk-Ex4mp1e.mjs";
    const root = await aBundle(
      new Map([
        [SCRIPT, HAD_SCRIPT],
        [chunk, "export const cents=1250n;\n"],
      ]),
    );
    expect(await checkBundle(root, BUNDLE)).toEqual([
      `${BUNDLE}/${chunk}: browser support: BigInt (safari 13.1 requires 14)`,
    ]);
  });

  it("reads a bundle whose folder is named with what a pattern would read, as `(` and `[`", async () => {
    const folder = "dist (example) [1]";
    const root = await aBundle(
      new Map([
        [SCRIPT, "export const cents=1250n;\n"],
        [STYLESHEET, HAD_STYLESHEET],
      ]),
      folder,
    );
    expect(await checkBundle(root, folder)).toEqual([
      `${folder}/${SCRIPT}: browser support: BigInt (safari 13.1 requires 14)`,
    ]);
  });

  it.each([
    ["script", "<script>window.example = 1;</script>"],
    ["style", "<style>.menu{display:flex;gap:8px}</style>"],
  ])("refuses an inline %s of a page, which no check reads", async (tag, block) => {
    const root = await aBundle(
      new Map([
        [SCRIPT, HAD_SCRIPT],
        [STYLESHEET, HAD_STYLESHEET],
        [PAGE, pageWith(block)],
      ]),
    );
    expect(await checkBundle(root, BUNDLE)).toEqual([
      `${BUNDLE}/${PAGE}:6: browser support: inline ${tag}, which the check of the bundle does not read: the build writes it to a file`,
    ]);
  });

  it("refuses a page that loads a module, which the WebKit of High Sierra refuses from the desktop application", async () => {
    const root = await aBundle(
      new Map([
        [SCRIPT, HAD_SCRIPT],
        [STYLESHEET, HAD_STYLESHEET],
        [
          PAGE,
          pageWith('<script type="module" crossorigin src="/assets/chunk-Ex4mp1e.js"></script>'),
        ],
      ]),
    );
    expect(await checkBundle(root, BUNDLE)).toEqual([
      `${BUNDLE}/${PAGE}:6: browser support: a module, which Safari 13.1 does not load from the tauri:// scheme of the desktop application: the build writes a classic script (apps/web/classic-script.ts)`,
    ]);
  });

  it("names a script it cannot parse, with its line", async () => {
    const root = await aBundle(new Map([[SCRIPT, "export const a=1;\nexport const =;\n"]]));
    expect(await checkBundle(root, BUNDLE)).toEqual([
      expect.stringMatching(new RegExp(`^${BUNDLE}/${SCRIPT}:2: `)),
    ]);
  });

  it("stops when there is no bundle", async () => {
    const root = await aWorkspace()
      .withFile("package.json", JSON.stringify({ browserslist: "safari >= 13.1" }))
      .write();
    await expect(checkBundle(root, BUNDLE)).rejects.toThrow(
      new CheckFault(`${BUNDLE}: no bundle there: the build of the interface writes it`),
    );
  });
});

const MANIFEST = fileURLToPath(new URL("../../../../package.json", import.meta.url));
const CHECK_ALL = fileURLToPath(new URL("../../../../scripts/check-all.sh", import.meta.url));

describe("the command of the check of the bundle", () => {
  it("AC1: runs in `pnpm check`, which CI runs on every push", () => {
    const manifest: unknown = JSON.parse(readFileSync(MANIFEST, "utf8"));
    expect(manifest).toMatchObject({
      scripts: {
        check: "sh scripts/check-all.sh",
        "check:bundle":
          "sh scripts/quiet.sh node packages/tooling/src/browser-support/bundle-main.ts",
      },
    });
    expect(readFileSync(CHECK_ALL, "utf8")).toContain("pnpm --silent check:bundle");
  });
});

const TAURI_CONFIGURATION = fileURLToPath(
  new URL("../../../../src-tauri/tauri.conf.json", import.meta.url),
);

describe("the desktop application", () => {
  it("AC3: asks macOS 10.13 at least, which the bundler writes as LSMinimumSystemVersion", () => {
    const configuration: unknown = JSON.parse(readFileSync(TAURI_CONFIGURATION, "utf8"));
    expect(configuration).toHaveProperty(["bundle", "macOS", "minimumSystemVersion"], "10.13");
  });
});
