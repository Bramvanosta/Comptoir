import { afterEach, describe, expect, it } from "vitest";
import { CheckFault } from "../architecture/fault.ts";
import { checkScripts } from "./check-scripts.ts";
import { findShowingInterfaceFindings } from "./showing-interface.ts";
import { aScriptRepository, removeScriptRepositories } from "./testing/script-repository.ts";

// Examples, on a fictional case: production code of the interface that computes or formats what
// only the core may, and test code that does the same.
const WHOLE = "export const whole = (cents: number) =>\n  new Intl.NumberFormat().format(cents);\n";
const EXACT = "export const exact = (cents: string) =>\n  BigInt(cents) * BigInt(cents);\n";

const PRICE = "apps/web/src/menu/price.ts";
const WHOLE_PRICE = "packages/ui/src/badge/whole-price.ts";
const EXACT_PRICE = "apps/web/src/menu/exact-price.tsx";
const WRITTEN = "packages/ui/src/badge/written.ts";
const WRITING = [
  "export const viaGlobal = globalThis.Intl;",
  "export const viaWindow = window.Intl;",
  'export const amount = (cents: number) => cents.toLocaleString("fr");',
  'export const day = (date: Date) => date.toLocaleDateString("fr");',
  'export const time = (date: Date) => date.toLocaleTimeString("fr");',
  'export const upper = (name: string) => name.toLocaleUpperCase("fr");',
  'export const lower = (name: string) => name.toLocaleLowerCase("fr");',
  "export const order = (left: string, right: string) => left.localeCompare(right);",
  "export const exact = (cents: string) => globalThis.BigInt(cents);",
].join("\n");
const ONLY_SHOWS =
  "The interface only shows what the core answers: the core computes, orders and writes every value it shows.";

describe("the production code of the interface, which only shows", () => {
  afterEach(removeScriptRepositories);

  it("AC3: refuses the globals BigInt and Intl, with the file, the line and the rule", async () => {
    const root = await aScriptRepository(
      new Map([
        [WHOLE_PRICE, WHOLE],
        [EXACT_PRICE, EXACT],
      ]),
    );
    expect(await checkScripts(root)).toEqual([
      `${EXACT_PRICE}:2: TS2583: Cannot find name 'BigInt'. Do you need to change your target library? Try changing the 'lib' compiler option to 'es2020' or later.`,
      `${EXACT_PRICE}:2: TS2583: Cannot find name 'BigInt'. Do you need to change your target library? Try changing the 'lib' compiler option to 'es2020' or later.`,
      `${EXACT_PRICE}:2: compat: BigInt is not supported in Safari 13.1`,
      `${EXACT_PRICE}:2: compat: BigInt is not supported in Safari 13.1`,
      `${EXACT_PRICE}:2: lint/style/noRestrictedGlobals: Do not use the global variable BigInt.`,
      `${EXACT_PRICE}:2: lint/style/noRestrictedGlobals: Do not use the global variable BigInt.`,
      `${WHOLE_PRICE}:2: lint/style/noRestrictedGlobals: Do not use the global variable Intl.`,
    ]);
  });

  it("AC3: refuses Intl and BigInt held by an object, and the members that write or order by a language", async () => {
    const root = await aScriptRepository(new Map([[WRITTEN, `${WRITING}\n`]]));
    const found = await findShowingInterfaceFindings(root);
    // One finding on each of the nine lines: Intl twice, the six members, BigInt.
    expect(found.map(({ line, message }) => `${line} ${message}`)).toEqual(
      [1, 2, 3, 4, 5, 6, 7, 8, 9].map((line) => `${line} plugin: ${ONLY_SHOWS}`),
    );
  });

  it("refuses a comment that would turn off one of its rules or its plugin, which a rule of another group leaves alone", async () => {
    const suppressed = [
      "// biome-ignore-all lint: an example",
      "// biome-ignore lint/style/noRestrictedGlobals: an example",
      "export const whole = new Intl.NumberFormat();",
      "// biome-ignore lint/plugin: an example",
      "export const order = (left: string, right: string) => left.localeCompare(right);",
      "// biome-ignore lint/a11y/noNoninteractiveTabindex: an example",
      "export const kept = 1;",
    ].join("\n");
    const root = await aScriptRepository(
      new Map([
        [WRITTEN, `${suppressed}\n`],
        ["packages/ui/src/badge/written.test.ts", `${suppressed}\n`],
      ]),
    );
    const found = await findShowingInterfaceFindings(root);
    expect(found.map(({ file, line, message }) => `${file}:${line}: ${message}`)).toEqual(
      [
        [1, "lint"],
        [2, "lint/style/noRestrictedGlobals"],
        [4, "lint/plugin"],
      ].map(
        ([line, category]) =>
          `${WRITTEN}:${line}: suppression: a comment that would turn off ${category}, which this check does not read: the interface only shows what the core answers.`,
      ),
    );
  });

  it("AC3: passes test code that does the same", async () => {
    const root = await aScriptRepository(
      new Map([
        ["apps/web/src/menu/main.ts", "export const main = 1;\n"],
        ["packages/ui/src/badge/whole-price.test-d.ts", WHOLE],
        ["apps/web/src/menu/testing/exact-price.ts", EXACT],
        ["packages/ui/src/badge/testing/a-badge.tsx", WHOLE],
        ["packages/ui/src/badge/written.test.ts", `${WRITING}\n`],
      ]),
    );
    expect(await checkScripts(root)).toEqual([]);
  });

  it("refuses a diagnostic of Biome it does not expect, a file it cannot parse", async () => {
    const root = await aScriptRepository(new Map([[PRICE, "export const price = ;\n"]]));
    await expect(Promise.resolve().then(() => findShowingInterfaceFindings(root))).rejects.toThrow(
      new CheckFault(
        `${PRICE}:1: parse: Expected an expression, or an assignment but instead found ';'.`,
      ),
    );
  });
});
