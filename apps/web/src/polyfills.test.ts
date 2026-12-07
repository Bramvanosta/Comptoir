import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { runInNewContext } from "node:vm";
import { describe, expect, it } from "vitest";

// What the build writes at the top of the script of the application (classic-script.ts).
const POLYFILLS = readFileSync(fileURLToPath(new URL("../polyfills.js", import.meta.url)), "utf8");

// The WebKit of High Sierra: what the polyfills install is taken away before they run.
const AS_ON_HIGH_SIERRA = `
  delete Array.prototype.flat;
  delete Array.prototype.flatMap;
  delete Object.fromEntries;
  delete Promise.allSettled;
  delete String.prototype.replaceAll;
  delete Intl.PluralRules;
  var window = globalThis;
`;

/** Runs `code` after the polyfills, in a context that lacks what they install. */
function onHighSierra(code: string): unknown {
  return runInNewContext(`${AS_ON_HIGH_SIERRA}${POLYFILLS};(${code})`, {});
}

describe("the polyfills of the WebKit of High Sierra", () => {
  it("flatten an array to a depth, and map then flatten one level", () => {
    expect(onHighSierra("JSON.stringify([1, [2, [3, [4]]]].flat())")).toBe("[1,2,[3,[4]]]");
    expect(onHighSierra("JSON.stringify([1, [2, [3]]].flat(2))")).toBe("[1,2,3]");
    expect(onHighSierra("JSON.stringify([1, 2].flatMap((n) => [n, [n * 10]]))")).toBe(
      "[1,[10],2,[20]]",
    );
  });

  it("build an object from its entries", () => {
    expect(onHighSierra('JSON.stringify(Object.fromEntries(new Map([["a", 1], ["b", 2]])))')).toBe(
      '{"a":1,"b":2}',
    );
  });

  it("settle every promise, kept or refused", async () => {
    const settled = onHighSierra(
      'Promise.allSettled([1, Promise.reject("no")]).then((all) => JSON.stringify(all))',
    );
    await expect(settled).resolves.toBe(
      '[{"status":"fulfilled","value":1},{"status":"rejected","reason":"no"}]',
    );
  });

  it("replace every occurrence of a text, its special characters taken as they are", () => {
    expect(onHighSierra('"1.5 + 1.5".replaceAll(".", ",")')).toBe("1,5 + 1,5");
    expect(onHighSierra('"a-b-c".replaceAll(/-/g, (dash) => dash + dash)')).toBe("a--b--c");
    expect(() => onHighSierra('"a-b".replaceAll(/-/, "+")')).toThrow(
      "replaceAll must be called with a global RegExp",
    );
  });

  it("run a microtask after the current task", async () => {
    const order = onHighSierra(
      'new Promise((done) => { const seen = []; window.queueMicrotask(() => { seen.push("micro"); done(seen.join(" ")); }); seen.push("task"); })',
    );
    await expect(order).resolves.toBe("task micro");
  });

  it("take one for 0 and 1 in French, for 1 alone otherwise", () => {
    expect(
      onHighSierra(
        'JSON.stringify([0, 1, 1.5, 2].map((n) => new Intl.PluralRules("fr").select(n)))',
      ),
    ).toBe('["one","one","one","other"]');
    expect(
      onHighSierra('JSON.stringify([0, 1, 2].map((n) => new Intl.PluralRules("en").select(n)))'),
    ).toBe('["other","one","other"]');
  });

  it("leave what the WebKit has as it is", () => {
    expect(
      runInNewContext(
        `var window = globalThis; var own = Array.prototype.flat;${POLYFILLS};Array.prototype.flat === own`,
        {},
      ),
    ).toBe(true);
  });
});
