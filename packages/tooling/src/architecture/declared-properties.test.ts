import { describe, expect, it } from "vitest";
import { findUndeclaredProperties } from "./declared-properties.ts";

// Examples, on a fictional case.
const TOKENS = "packages/ui/src/tokens.css";
const PAGE = "apps/web/src/page.css";
const LAYER = "packages/ui/src/layer/layer.ts";

const messagesOf = (stylesheets: Record<string, string>, scripts: Record<string, string> = {}) =>
  findUndeclaredProperties(
    new Map(Object.entries(stylesheets)),
    new Map(Object.entries(scripts)),
  ).map(({ file, line, message }) => `${file}:${line}: ${message}`);

describe("a custom property a stylesheet reads", () => {
  it("CPT-25.1 AC2: is refused with its file, its line and its name when no stylesheet declares it", () => {
    expect(
      messagesOf({
        [TOKENS]: ":root {\n  --bg: #fbf4f1;\n}\n",
        [PAGE]: "body {\n  background: var(--bg);\n  color: var(--text-14);\n}\n",
      }),
    ).toEqual([
      `${PAGE}:3: --text-14 is read but declared nowhere: name a token of packages/ui/src/tokens.css`,
    ]);
  });

  it("CPT-25.1 AC2: is taken when a stylesheet other than the tokens declares it", () => {
    expect(
      messagesOf({
        [TOKENS]: ":root {\n  --hue-gold: #d9b310;\n}\n",
        [PAGE]: ".badge {\n  --badge-ink: var(--hue-gold);\n  color: var(--badge-ink);\n}\n",
      }),
    ).toEqual([]);
  });

  it("CPT-25.1 AC2: is taken when a script sets it on an element, named as a string", () => {
    expect(
      messagesOf(
        { [PAGE]: ".list {\n  max-width: var(--available-width);\n}\n" },
        { [LAYER]: 'const AVAILABLE_WIDTH = "--available-width";\n' },
      ),
    ).toEqual([]);
  });

  it("CPT-25.1 AC2: is refused when a script only speaks of it in a comment", () => {
    expect(
      messagesOf(
        { [PAGE]: ".tile {\n  color: var(--cat-gold);\n}\n" },
        { [LAYER]: "/** The colour of a category, the token `--cat-gold`. */\n" },
      ),
    ).toEqual([
      `${PAGE}:2: --cat-gold is read but declared nowhere: name a token of packages/ui/src/tokens.css`,
    ]);
  });
});
