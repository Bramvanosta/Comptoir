import { spawnSync } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { afterEach, describe, expect, it } from "vitest";
import { checkScripts } from "./check-scripts.ts";
import { aScriptRepository, removeScriptRepositories } from "./testing/script-repository.ts";

// Examples, on a fictional case: production code of the interface, each file with one feature
// Safari 13.1 lacks, and the same file written with what it has.
const LAST_DISH = "apps/web/src/menu/last-dish.ts";
const SORTED_PRICES = "apps/web/src/menu/sorted-prices.ts";
const LABEL = "packages/ui/src/badge/has-label.ts";
const ONE = "apps/web/src/menu/one.ts";
const START = "apps/web/src/menu/start.ts";
const COPY = "apps/web/src/menu/copy.ts";
const NEW_ID = "packages/ui/src/badge/new-id.ts";
const WATCH = "packages/ui/src/badge/watch.ts";
const NAME = "apps/web/src/menu/name.ts";
const SHARED = "apps/web/src/menu/shared.ts";
const DIALOG = "packages/ui/src/dialog/dialog.ts";
const DECLARED = "apps/web/src/menu/declared.ts";
const GLOBALS = "apps/web/src/menu/globals.d.ts";
const LEGACY = "packages/ui/src/badge/legacy.js";

const DIALOG_LACKING = [
  "export const clear = (element: HTMLElement) => element.replaceChildren();",
  'export const open = () => document.querySelector("dialog")?.showModal();',
  "export const shut = (element: HTMLElement) => {\n  element.inert = true;\n};",
  "export const stop = (signal: AbortSignal) => signal.throwIfAborted();",
].join("\n");
const DIALOG_HAD = [
  'export const clear = (element: HTMLElement) => {\n  element.textContent = "";\n};',
  'export const open = () => document.querySelector("dialog")?.setAttribute("open", "");',
  'export const shut = (element: HTMLElement) => element.setAttribute("aria-hidden", "true");',
  "export const stop = (signal: AbortSignal) => signal.aborted;",
].join("\n");

const LACKING: ReadonlyMap<string, string> = new Map([
  [LAST_DISH, "export const lastDish = (dishes: readonly string[]) => dishes.at(-1);\n"],
  [SORTED_PRICES, "export const sorted = (prices: readonly number[]) => prices.toSorted();\n"],
  [LABEL, 'export const hasLabel = (props: object) => Object.hasOwn(props, "label");\n'],
  [ONE, "export const one = 1n;\n"],
  [START, "export {};\nawait Promise.resolve();\n"],
  [COPY, "export const copy = (menu: object) => structuredClone(menu);\n"],
  [NEW_ID, "export const newId = () => crypto.randomUUID();\n"],
  [SHARED, "export const shared = new SharedArrayBuffer(8);\n"],
  [DIALOG, `${DIALOG_LACKING}\n`],
  [
    DECLARED,
    "declare const crypto: { randomUUID(): string };\n\nexport const newId = () => crypto.randomUUID();\n",
  ],
  [GLOBALS, "declare function structuredClone<T>(value: T): T;\n"],
  [LEGACY, "export const legacy = 1;\n"],
]);

const HAD: ReadonlyMap<string, string> = new Map([
  [
    LAST_DISH,
    "export const lastDish = (dishes: readonly string[]) => dishes[dishes.length - 1];\n",
  ],
  [SORTED_PRICES, "export const sorted = (prices: readonly number[]) => [...prices].sort();\n"],
  [
    LABEL,
    'export const hasLabel = (props: object) => Object.prototype.hasOwnProperty.call(props, "label");\n',
  ],
  [ONE, "export const one = 1;\n"],
  [START, "export const start = async () => {\n  await Promise.resolve();\n};\n"],
  [COPY, "export const copy = (menu: object) => ({ ...menu });\n"],
  [NEW_ID, "export const newId = () => String(Date.now());\n"],
  [SHARED, "export const shared = new ArrayBuffer(8);\n"],
  [DIALOG, `${DIALOG_HAD}\n`],
  // An import attribute, which Vite reads at the build: nothing of it reaches the browser.
  [
    NAME,
    'import menu from "./menu.json" with { type: "json" };\n\nexport const name = menu.name;\n',
  ],
  ["apps/web/src/menu/menu.json", '{ "name": "Example" }\n'],
  [
    WATCH,
    "export const watch = (element: Element) => {\n  const observer = new ResizeObserver(() => undefined);\n  observer.observe(element);\n  return observer;\n};\n",
  ],
]);

const BY_HAND =
  "is declared by hand, which hides from the check what the browser has: take the types of the DOM";

describe("the scripts of the interface read against Safari 13.1", () => {
  afterEach(removeScriptRepositories);

  it("AC1, AC2: refuses each built-in, literal, top-level await and Web API Safari 13.1 lacks, with its file, its line and its feature", async () => {
    const refused = await checkScripts(await aScriptRepository(LACKING));
    expect(refused).toEqual([
      `${LAST_DISH}:1: TS2339: Property 'at' does not exist on type 'readonly string[]'.`,
      `${ONE}:1: TS2737: BigInt literals are not available when targeting lower than ES2020.`,
      `${SHARED}:1: TS2583: Cannot find name 'SharedArrayBuffer'. Do you need to change your target library? Try changing the 'lib' compiler option to 'es2017' or later.`,
      `${SORTED_PRICES}:1: TS2339: Property 'toSorted' does not exist on type 'readonly number[]'.`,
      `${START}:2: TS1378: Top-level 'await' expressions are only allowed when the 'module' option is set to 'es2022', 'esnext', 'system', 'node16', 'node18', 'node20', 'nodenext', or 'preserve', and the 'target' option is set to 'es2017' or higher.`,
      `${LABEL}:1: TS2550: Property 'hasOwn' does not exist on type 'ObjectConstructor'. Do you need to change your target library? Try changing the 'lib' compiler option to 'es2022' or later.`,
      `${COPY}:1: compat: structuredClone is not supported in Safari 13.1`,
      `${DECLARED}:1: declared: crypto ${BY_HAND}`,
      `${GLOBALS}:1: declared: structuredClone ${BY_HAND}`,
      `${LABEL}:1: compat: Object.hasOwn() is not supported in Safari 13.1`,
      `${NEW_ID}:1: compat: Crypto.randomUUID() is not supported in Safari 13.1`,
      `${NEW_ID}:1: member: Crypto.randomUUID is not supported in Safari 13.1 (added in 15.4)`,
      `${DIALOG}:1: member: Element.replaceChildren is not supported in Safari 13.1 (added in 14)`,
      `${DIALOG}:2: member: HTMLDialogElement.showModal is not supported in Safari 13.1 (added in 15.4)`,
      `${DIALOG}:4: member: HTMLElement.inert is not supported in Safari 13.1 (added in 15.5)`,
      `${DIALOG}:6: member: AbortSignal.throwIfAborted is not supported in Safari 13.1 (added in 15.4)`,
      `${LEGACY}:1: a file of JavaScript in the interface, which the checks of the scripts do not read: write it in TypeScript`,
    ]);
  });

  it("AC1, AC2: passes the same files written with what Safari 13.1 has, ResizeObserver among them", async () => {
    expect(await checkScripts(await aScriptRepository(HAD))).toEqual([]);
  });

  it("AC1: passes test code that uses what Safari 13.1 lacks", async () => {
    const tests = new Map([
      [LAST_DISH, HAD.get(LAST_DISH) ?? ""],
      ["apps/web/src/menu/last-dish.test.ts", LACKING.get(LAST_DISH) ?? ""],
      ["packages/ui/src/badge/testing/a-badge.ts", LACKING.get(COPY) ?? ""],
      ["apps/web/src/menu/one.test-d.ts", LACKING.get(ONE) ?? ""],
      ["packages/ui/src/badge/has-label.test-d.ts", LACKING.get(LABEL) ?? ""],
      ["packages/ui/src/dialog/dialog.test.ts", `${DIALOG_LACKING}\n`],
    ]);
    expect(await checkScripts(await aScriptRepository(tests))).toEqual([]);
  });

  it("AC1, AC2: passes an installed package the interface imports, which is not its code", async () => {
    const installed = new Map([
      [
        "apps/web/src/menu/menu.ts",
        'import { lastDish } from "example-dishes";\n\nexport const menu = lastDish;\n',
      ],
      [
        "apps/web/src/node_modules/example-dishes/package.json",
        JSON.stringify({ name: "example-dishes", types: "./index.ts" }),
      ],
      [
        "apps/web/src/node_modules/example-dishes/index.ts",
        `${LACKING.get(LAST_DISH) ?? ""}${LACKING.get(COPY) ?? ""}`,
      ],
    ]);
    expect(await checkScripts(await aScriptRepository(installed))).toEqual([]);
  });
});

const MAIN = fileURLToPath(new URL("./scripts-main.ts", import.meta.url));
const MANIFEST = fileURLToPath(new URL("../../../../package.json", import.meta.url));
const CHECK_ALL = fileURLToPath(new URL("../../../../scripts/check-all.sh", import.meta.url));

/** What `pnpm check:scripts` runs, in a repository: its exit code and what it prints. */
function runCheck(root: string): { status: number | null; output: string } {
  const run = spawnSync(process.execPath, [MAIN], { cwd: root, encoding: "utf8" });
  return { status: run.status, output: `${run.stdout}${run.stderr}` };
}

describe("the command of the check of the scripts", () => {
  afterEach(removeScriptRepositories);

  it("AC1: fails and prints one line per refusal, with its file, its line and its feature", async () => {
    const root = await aScriptRepository(new Map([[LAST_DISH, LACKING.get(LAST_DISH) ?? ""]]));
    expect(runCheck(root)).toEqual({
      status: 1,
      output: `${LAST_DISH}:1: TS2339: Property 'at' does not exist on type 'readonly string[]'.\n`,
    });
  });

  it("passes in silence when it finds nothing", async () => {
    const root = await aScriptRepository(new Map([[LAST_DISH, HAD.get(LAST_DISH) ?? ""]]));
    expect(runCheck(root)).toEqual({ status: 0, output: "" });
  });

  it("AC4: runs in `pnpm check`, as `pnpm check:scripts` runs it", () => {
    const manifest: unknown = JSON.parse(readFileSync(MANIFEST, "utf8"));
    expect(manifest).toMatchObject({
      scripts: {
        check: "sh scripts/check-all.sh",
        "check:scripts":
          "sh scripts/quiet.sh node packages/tooling/src/browser-support/scripts-main.ts",
      },
    });
    expect(readFileSync(CHECK_ALL, "utf8")).toContain("pnpm --silent check:scripts");
  });

  it("CPT-23.18 AC2: has no allowlist, so that a finding fails it", () => {
    const manifest: unknown = JSON.parse(readFileSync(MANIFEST, "utf8"));
    expect(manifest).not.toHaveProperty(["scripts", "scripts:allowlist"]);
    expect(manifest).not.toHaveProperty(["scripts", "stylesheets:allowlist"]);
    expect(readdirSync(fileURLToPath(new URL(".", import.meta.url)))).not.toContainEqual(
      expect.stringContaining("allowlist"),
    );
  });
});
